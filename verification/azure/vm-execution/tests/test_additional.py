"""AZ-05-06 supplementary numbered boundary and failure-path tests (local only)."""
import runpy
import sys
from pathlib import Path

import pytest

from conftest import CONFIG, REQUEST_REL, ROOT, request, result_fixture
from test_gate import history
from test_lifecycle import scenario
from test_result import main_env


def test_C01_nonregular_history(verify, history):
    """AZ-05-06-C01: reject a Git symlink rather than accepting it as request data."""
    h, repo = history
    before, after = h.add_request(1)
    path = repo / REQUEST_REL
    path.unlink()
    path.symlink_to("other")
    h.commit("nonregular request")
    with pytest.raises(ValueError):
        verify.exists_at(h.git("rev-parse", "HEAD"), REQUEST_REL)


@pytest.mark.parametrize("mode", ["absent", "mismatch"])
def test_C02_checkout_content(verify, history, monkeypatch, mode):
    """AZ-05-06-C02: fail closed if committed current file differs or disappears."""
    h, _ = history
    before, after = h.add_request(1)
    if mode == "absent":
        original = verify.exists_at
        monkeypatch.setattr(verify, "exists_at",
                            lambda sha, path: False if sha == after else original(sha, path))
    with pytest.raises(verify.InputError):
        h.gate(before, after, 2 if mode == "mismatch" else 1)


def test_C03_late_clock_before_start(scenario, verify, clock, monkeypatch):
    """AZ-05-06-C03: a stalled runner may lose remaining time between checks."""
    readings = iter([1000, 1600, 1600])
    # Scenario CLI only reads clock.now; no intervening real CLI clock calls.
    monkeypatch.setattr(verify.time, "monotonic", lambda: next(readings))
    result = scenario.execute()
    assert "start" not in scenario.calls
    assert result["next_request"] == "CLEAR"
    assert "TIME_BUDGET_EXCEEDED" in result["diagnostics"]


def test_C04_late_clock_before_probe(scenario, verify, clock, monkeypatch):
    """AZ-05-06-C04: no probe when its cleanup reserve is suddenly unavailable."""
    original = verify.wait_state
    def wait(config, expected, require_agent, deadline):
        if expected == "running":
            # First post-read check is fresh, next clock checks occur after a stall.
            values = iter([1000, 1800, 1800])
            def now():
                value = next(values, 1800)
                clock.now = value
                return value
            monkeypatch.setattr(verify.time, "monotonic", now)
            return "running"
        return original(config, expected, require_agent, deadline)
    monkeypatch.setattr(verify, "wait_state", wait)
    result = scenario.execute()
    assert "probe" not in scenario.calls and "deallocate" in scenario.calls
    assert "TIME_BUDGET_EXCEEDED" in result["diagnostics"]


def test_C05_late_probe(scenario, verify, clock, monkeypatch):
    """AZ-05-06-C05: late probe results cannot establish completion."""
    original = verify.parse_probe
    def parse(payload):
        value = original(payload)
        clock.now += 180
        return value
    monkeypatch.setattr(verify, "parse_probe", parse)
    result = scenario.execute()
    assert result["operations"]["probe"] == "UNKNOWN"
    assert result["next_request"] == "RECOVERY_REQUIRED"
    assert result["release"] == "CONFIRMED"


def test_C06_cleanup_read_internal(scenario, verify, monkeypatch):
    """AZ-05-06-C06: an unexpected release-state read error does not confirm release."""
    original = verify.wait_state
    def wait(config, expected, require_agent, deadline):
        if expected == "deallocated":
            raise RuntimeError("synthetic")
        return original(config, expected, require_agent, deadline)
    monkeypatch.setattr(verify, "wait_state", wait)
    result = scenario.execute()
    assert result["release"] == "UNCONFIRMED"
    assert result["next_request"] == "RECOVERY_REQUIRED"


def test_C07_result_size(verify, tmp_path):
    """AZ-05-06-C07: oversized output creates no artifact."""
    path = tmp_path / "result.json"
    with pytest.raises(ValueError):
        verify.write_result(path, {"oversized": "x"*32768})
    assert not path.exists()


def test_C08_temporary_creation_error(verify, tmp_path):
    """AZ-05-06-C08: unavailable output directory cannot create partial artifact."""
    with pytest.raises(OSError):
        verify.write_result(tmp_path/"missing"/"result.json", result_fixture())


def test_C09_preflight_expired(verify, main_env, clock):
    """AZ-05-06-C09: deadline already elapsed before OIDC login."""
    env, _ = main_env
    clock.now = 1300
    assert verify.main(["preflight"], env) == 2


def test_C10_output_cleanup_error(verify, main_env, monkeypatch):
    """AZ-05-06-C10: an unlink failure after output error remains fatal."""
    env, path = main_env
    original = Path.unlink
    calls = []
    def unlink(p, *args, **kwargs):
        if p == path:
            calls.append(p)
            if len(calls) > 1:
                raise OSError("synthetic")
        return original(p, *args, **kwargs)
    monkeypatch.setattr(Path, "unlink", unlink)
    monkeypatch.setattr(verify, "execute", lambda *_: result_fixture())
    monkeypatch.setattr(verify, "write_result", lambda *_: (_ for _ in ()).throw(OSError()))
    assert verify.main(["run"], env) == 3
    assert not path.exists()


def test_C11_internal_result(verify, main_env, monkeypatch):
    """AZ-05-06-C11: a recorded internal failure maps to exit code 3."""
    env, path = main_env
    result = result_fixture(execution_status="FAIL", diagnostics=["INTERNAL_ERROR"])
    monkeypatch.setattr(verify, "execute", lambda *_: result)
    assert verify.main(["run"], env) == 3
    assert path.exists()


def test_C12_script_entrypoint(monkeypatch, capsys):
    """AZ-05-06-C12: real script dispatch rejects an unsupported command."""
    monkeypatch.setattr(sys, "argv", [str(ROOT/"verify.py"), "unknown"])
    with pytest.raises(SystemExit) as exc:
        runpy.run_path(str(ROOT / "verify.py"), run_name="__main__")
    assert exc.value.code == 2
    assert capsys.readouterr().err.strip() == "INVALID_CONTEXT"
