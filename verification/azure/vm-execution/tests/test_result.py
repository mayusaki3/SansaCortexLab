"""AZ-05-04-O01..O10: result contract, output failure and CLI entry point."""
import json
import os
import re
from pathlib import Path

import pytest

from conftest import (CONFIG, ENVIRONMENT, SECRET_SENTINEL, SHA, RUN, result_fixture,
                      request, write_json)
from test_lifecycle import scenario


def test_O01_result_structure(scenario, verify, tmp_path):
    """AZ-05-04-O01: actual result has all fixed fields and exact phase order."""
    result = scenario.execute()
    expected = result_fixture()
    assert set(result) == set(expected)
    for key in expected.keys() - {"started_at","finished_at"}:
        assert result[key] == expected[key], key
    for key in ("started_at","finished_at"):
        assert re.fullmatch(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z", result[key])
    path = tmp_path / "result.json"
    verify.write_result(path, result)
    assert json.loads(path.read_bytes()) == result
    assert path.stat().st_size <= 32768


@pytest.mark.parametrize("start,probe,release,expected", [
    (False,False,False,("PASS","CONFIRMED","CLEAR","PASS")),
    (True,False,False,("NOT_RUN","CONFIRMED","RECOVERY_REQUIRED","FAIL")),
    (False,True,False,("FAIL","CONFIRMED","RECOVERY_REQUIRED","FAIL")),
    (False,False,True,("PASS","UNCONFIRMED","RECOVERY_REQUIRED","FAIL"))])
def test_O02_status_consistency(scenario, verify, start, probe, release, expected):
    """AZ-05-04-O02: results preserve independent verification and release states."""
    if start:
        scenario.start_error = verify.CliError("START_UNKNOWN")
    if probe:
        scenario.probe_error = verify.CliError("PROBE_UNKNOWN")
    if release:
        scenario.deallocate_error = verify.CliError("DEALLOCATE_UNKNOWN")
    result = scenario.execute()
    assert tuple(result[k] for k in ("verification","release","next_request","execution_status")) == expected
    assert set(result["operations"]) == {"start","probe","deallocate"}


def test_O03_phase_reasons(scenario, verify):
    """AZ-05-04-O03: stable reason codes; all failed/skip phases explicit."""
    scenario.start_error = verify.CliError("START_UNKNOWN")
    scenario.deallocate_error = verify.CliError("DEALLOCATE_UNKNOWN")
    result = scenario.execute()
    assert result["phases"][1] == {"phase":"STARTING","status":"FAIL","reason":"START_UNKNOWN"}
    assert result["phases"][2] == {"phase":"VERIFYING","status":"SKIP","reason":"NONE"}
    assert result["phases"][3]["status"] == "FAIL"
    assert result["phases"][3]["reason"] == "DEALLOCATE_UNKNOWN"
    assert len(result["diagnostics"]) == len(set(result["diagnostics"]))


def test_O04_no_sensitive_data(scenario, verify, tmp_path, capsys):
    """AZ-05-04-O04: unvalidated payloads and synthetic secrets never reach output."""
    scenario.probe_result = {"value":[{"message":SECRET_SENTINEL}]}
    result = scenario.execute()
    assert result["environment"] is None
    assert SECRET_SENTINEL not in json.dumps(result)
    verify.write_summary(tmp_path / "summary.md", result)
    assert SECRET_SENTINEL not in (tmp_path / "summary.md").read_text()
    assert SECRET_SENTINEL not in capsys.readouterr().out


def test_O05_summary(verify, tmp_path):
    """AZ-05-04-O05: meaningful correlated, bounded summary."""
    path = tmp_path / "summary.md"
    verify.write_summary(path, result_fixture())
    text = path.read_text()
    for expected in ("AZ-05-001","PRECHECK","STARTING","VERIFYING","CLEANUP",
                     "PASS","CONFIRMED","CLEAR","ubuntu","24.04","x86_64"):
        assert expected in text
    assert all(value not in text for value in CONFIG.values())
    assert "<script>" not in text


@pytest.fixture
def main_env(verify, input_environment, monkeypatch, tmp_path, clock):
    """Redirect all program inputs/outputs to temp files; no live Azure commands."""
    env, event = input_environment
    request_path = write_json(tmp_path/"request.json", request())
    result_path = tmp_path/"result.json"
    probe_path = tmp_path/"probe.sh"
    probe_path.write_text("#!/bin/bash\n")
    monkeypatch.setattr(verify, "REQUEST_PATH", request_path)
    monkeypatch.setattr(verify, "RESULT_PATH", result_path)
    monkeypatch.setattr(verify, "PROBE_PATH", probe_path)
    monkeypatch.setattr(verify, "check_gate", lambda *_: None)
    return env, result_path


def test_O06_output_order(verify, main_env, monkeypatch):
    """AZ-05-04-O06: complete execution including cleanup, then summary, then JSON."""
    env, path = main_env
    events = []
    original_summary = verify.write_summary
    original_result = verify.write_result

    def execute(*args):
        events.extend(["start","probe","deallocate"])
        return result_fixture()

    def summary(*args):
        events.append("summary")
        return original_summary(*args)

    def result(*args):
        events.append("json")
        return original_result(*args)

    monkeypatch.setattr(verify, "execute", execute)
    monkeypatch.setattr(verify, "write_summary", summary)
    monkeypatch.setattr(verify, "write_result", result)
    assert verify.main(["run"], env) == 0
    assert events == ["start","probe","deallocate","summary","json"]
    assert json.loads(path.read_text())["execution_status"] == "PASS"


def test_O07_old_result_cleanup(verify, main_env, monkeypatch):
    """AZ-05-04-O07: discard stale successful output before any Azure call."""
    env, path = main_env
    write_json(path, result_fixture())
    def execute(*args):
        assert not path.exists()
        return result_fixture()
    monkeypatch.setattr(verify, "execute", execute)
    assert verify.main(["run"], env) == 0


def test_O07_unlink_failure(verify, main_env, monkeypatch):
    """AZ-05-04-O07: cannot remove stale result, must not operate on VM."""
    env, path = main_env
    write_json(path, result_fixture())
    original = Path.unlink
    def unlink(p, *args, **kwargs):
        if p == path:
            raise PermissionError(SECRET_SENTINEL)
        return original(p, *args, **kwargs)
    monkeypatch.setattr(Path, "unlink", unlink)
    monkeypatch.setattr(verify, "execute", lambda *_: pytest.fail("Must not execute"))
    assert verify.main(["run"], env) == 3


def test_O07_atomic_failure(verify, tmp_path, monkeypatch):
    """AZ-05-04-O07: failing replacement cannot expose a partial result."""
    path = tmp_path / "result.json"
    def fail(*args, **kwargs):
        raise OSError(SECRET_SENTINEL)
    monkeypatch.setattr(os, "replace", fail)
    monkeypatch.setattr(Path, "replace", fail)
    with pytest.raises((OSError, RuntimeError, ValueError)):
        verify.write_result(path, result_fixture())
    assert not path.exists()


@pytest.mark.parametrize("writer", ["write_summary","write_result"])
def test_O08_output_error(verify, main_env, monkeypatch, capsys, writer):
    """AZ-05-04-O08: output failure is not PASS; no stale artifact or secret."""
    env, path = main_env
    monkeypatch.setattr(verify, "execute", lambda *_: result_fixture())
    def fail(*args):
        raise OSError(SECRET_SENTINEL)
    monkeypatch.setattr(verify, writer, fail)
    assert verify.main(["run"], env) == 3
    assert not path.exists()
    out = capsys.readouterr()
    assert SECRET_SENTINEL not in out.out + out.err


def test_O09_entrypoints(verify, main_env, monkeypatch):
    """AZ-05-04-O09: preflight/run only, success/non-success/failure distinction."""
    env, path = main_env
    assert verify.main(["preflight"], env) == 0
    assert not path.exists()
    assert verify.main(["unknown"], env) == 2
    failed = result_fixture(execution_status="FAIL", verification="FAIL")
    failed["phases"][2] = {"phase":"VERIFYING","status":"FAIL","reason":"PROBE_VALUE_MISMATCH"}
    monkeypatch.setattr(verify, "execute", lambda *_: failed)
    assert verify.main(["run"], env) == 1
    verify.REQUEST_PATH.write_text("{}")
    assert verify.main(["run"], env) == 2
    assert not path.exists()


def test_O09_internal_exception(verify, main_env, monkeypatch):
    """AZ-05-04-O09: unexpected exception maps to code 3, not success."""
    env, path = main_env
    def fail(*args):
        raise RuntimeError(SECRET_SENTINEL)
    monkeypatch.setattr(verify, "execute", fail)
    assert verify.main(["run"], env) == 3
    assert not path.exists()
