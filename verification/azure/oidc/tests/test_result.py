"""AZ-04-H O01–O11: result consistency, failure signaling and redaction."""

import importlib
import json
from pathlib import Path
from unittest.mock import patch

import pytest

ROOT = Path(__file__).resolve().parents[1]
REQUEST = {"schema_version": 1, "request_id": "AZ-04-H-001"}
ENV = {
    "AZURE_CLIENT_ID": "11111111-1111-4111-8111-111111111111",
    "AZURE_TENANT_ID": "22222222-2222-4222-8222-222222222222",
    "AZURE_SUBSCRIPTION_ID": "33333333-3333-4333-8333-333333333333",
    "AZURE_RESOURCE_GROUP": "rg-sansacortexlab-dev",
    "AZURE_CPU_VM_NAME": "vm-sansacortexlab-cpu",
    "OIDC_OUTCOME": "success",
}
SECRET = "SYNTHETIC_RAW_TOKEN_DO_NOT_PRINT"
IDS = [f"AZ-04-H-A{i:02d}" for i in range(1, 14)]


@pytest.fixture
def verify(monkeypatch):
    """Load the module under test without invoking its command-line entrypoint."""
    monkeypatch.syspath_prepend(str(ROOT))
    return importlib.import_module("verify")


def rows(statuses=None):
    """Construct 13 synthetic runtime rows with optional status overrides."""
    return [
        {"test_id": test_id, "status": (statuses or {}).get(i, "PASS"),
         "expected": True, "actual": (statuses or {}).get(i, "PASS") == "PASS"}
        for i, test_id in enumerate(IDS, 1)
    ]


@pytest.fixture
def paths(verify, monkeypatch, tmp_path):
    """Redirect fixed program paths to test-only files."""
    request = tmp_path / "request.json"
    request.write_text(json.dumps(REQUEST), encoding="utf-8")
    result = tmp_path / "result.json"
    summary = tmp_path / "summary.md"
    monkeypatch.setattr(verify, "REQUEST_PATH", request)
    monkeypatch.setattr(verify, "RESULT_PATH", result)
    return request, result, summary


def env_for(paths):
    """Return a fake environment with an isolated summary path."""
    return dict(ENV, GITHUB_STEP_SUMMARY=str(paths[2]))


def test_O01_numbering(verify):
    """O01: preserve all 13 distinct runtime test IDs."""
    result = verify.build_result(REQUEST["request_id"], rows())
    assert [row["test_id"] for row in result["tests"]] == IDS


@pytest.mark.parametrize(
    ("overrides", "counts", "state"),
    [
        ({}, (13, 13, 0, 0), "PASS"),
        ({1: "FAIL", 2: "SKIP"}, (13, 11, 1, 1), "FAIL"),
        ({1: "SKIP"}, (13, 12, 0, 1), "FAIL"),
    ],
)
def test_O02_summary_counts(verify, overrides, counts, state):
    """O02: count PASS, FAIL, SKIP exactly; only all PASS succeeds."""
    result = verify.build_result(REQUEST["request_id"], rows(overrides))
    assert result["summary"] == dict(zip(("total", "passed", "failed", "skipped"), counts))
    assert result["status"] == state


def test_O03_json_result(verify, tmp_path):
    """O03: persist the documented JSON schema and no extra fields."""
    result = verify.build_result(REQUEST["request_id"], rows())
    path = tmp_path / "result.json"
    verify.write_result(path, result)
    actual = json.loads(path.read_text(encoding="utf-8"))
    assert actual == result
    assert set(actual) == {"schema_version", "request_id", "status", "summary", "tests"}
    assert actual["schema_version"] == 1
    for row in actual["tests"]:
        assert set(row) == {"test_id", "status", "expected", "actual"}


def test_O04_request_id(verify):
    """O04: result contains the exact validated request identifier."""
    assert verify.build_result("AZ-04-H-1234", rows())["request_id"] == "AZ-04-H-1234"


def test_O05_job_summary(verify, tmp_path):
    """O05: append a readable summary and retain every runtime test ID."""
    path = tmp_path / "summary.md"
    path.write_text("existing\n", encoding="utf-8")
    verify.write_summary(path, verify.build_result(REQUEST["request_id"], rows({1: "FAIL", 2: "SKIP"})))
    summary = path.read_text(encoding="utf-8")
    assert summary.startswith("existing\n")
    for value in [REQUEST["request_id"], "PASS", "FAIL", "SKIP", *IDS]:
        assert value in summary


def test_O07_success_exit(verify, paths):
    """O07: return zero only after successful result and summary output."""
    with patch.object(verify, "execute_verification", return_value=rows()):
        assert verify.main(["run"], env_for(paths)) == 0
    assert json.loads(paths[1].read_text())["status"] == "PASS"
    assert paths[2].exists()


@pytest.mark.parametrize("overrides", [{1: "FAIL"}, {1: "SKIP"}])
def test_O08_failure_exit(verify, paths, overrides):
    """O08: required failed/skipped cases return 1 and publish results."""
    with patch.object(verify, "execute_verification", return_value=rows(overrides)):
        assert verify.main(["run"], env_for(paths)) == 1
    assert json.loads(paths[1].read_text())["status"] == "FAIL"


@pytest.mark.parametrize("mode", ["preflight", "run"])
def test_O08_invalid_input_exit(verify, paths, mode):
    """O08: malformed request exits 2 without any Azure call."""
    paths[0].write_text("{", encoding="utf-8")
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main([mode], env_for(paths)) == 2
    cli.assert_not_called()


def test_O08_invalid_config_exit(verify, paths):
    """O08: missing configuration exits 2 without login or Azure calls."""
    env = env_for(paths)
    del env["AZURE_CLIENT_ID"]
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["preflight"], env) == 2
    cli.assert_not_called()


def test_O07_preflight_no_azure(verify, paths):
    """O07: successful preflight never accesses Azure or writes a result."""
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["preflight"], env_for(paths)) == 0
    cli.assert_not_called()
    assert not paths[1].exists()


@pytest.mark.parametrize("writer", ["write_result", "write_summary"])
def test_O08_output_failure_exit(verify, paths, writer, capsys):
    """O08: failed output is an internal error, never success; no raw exception."""
    with patch.object(verify, "execute_verification", return_value=rows()):
        with patch.object(verify, writer, side_effect=OSError(SECRET)):
            assert verify.main(["run"], env_for(paths)) == 3
    assert SECRET not in str(capsys.readouterr())


@pytest.mark.parametrize("outcome", ["failure", "skipped", "cancelled", ""])
def test_O09_auth_failure_skips_azure(verify, outcome):
    """O09: failed/skipped/canceled or absent login must not invoke Azure CLI."""
    with patch.object(verify, "run_azure_cli") as cli:
        result = verify.execute_verification(REQUEST, verify.load_config(ENV), outcome)
    cli.assert_not_called()
    assert [row["test_id"] for row in result] == IDS
    assert [row["status"] for row in result] == ["FAIL"] + ["SKIP"] * 12


def test_O11_no_raw_credentials(verify, paths, capsys):
    """O11: raw CLI errors and credential identifiers never appear in outputs."""
    env = env_for(paths)
    with patch.object(verify, "run_azure_cli", side_effect=RuntimeError(SECRET)):
        assert verify.main(["run"], env) == 1
    captured = capsys.readouterr()
    combined = captured.out + captured.err + paths[1].read_text() + paths[2].read_text()
    for forbidden in [SECRET, ENV["AZURE_CLIENT_ID"], ENV["AZURE_TENANT_ID"], ENV["AZURE_SUBSCRIPTION_ID"]]:
        assert forbidden not in combined


def test_O08_internal_failure_exit(verify, paths, capsys):
    """O08: an unexpected internal exception is sanitized and returns 3."""
    with patch.object(verify, "execute_verification", side_effect=Exception(SECRET)):
        assert verify.main(["run"], env_for(paths)) == 3
    assert SECRET not in str(capsys.readouterr())


def test_O09_auth_failure_result(verify, paths):
    """O09: end-to-end failure reporting needs no live Azure credentials."""
    env = dict(env_for(paths), OIDC_OUTCOME="failure")
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["run"], env) == 1
    cli.assert_not_called()
    result = json.loads(paths[1].read_text())
    assert result["summary"] == {"total": 13, "passed": 0, "failed": 1, "skipped": 12}


@pytest.mark.parametrize("args", [[], ["unknown"], ["run", "extra"]])
def test_O08_invalid_mode(verify, args):
    """O08: unknown or extra CLI arguments fail before input or Azure access."""
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(args, ENV) == 2
    cli.assert_not_called()


def test_O08_missing_summary(verify, paths):
    """O08: a missing summary destination must not yield success."""
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["run"], ENV) == 2
    cli.assert_not_called()


@pytest.mark.parametrize("bad_rows", [
    [],
    rows()[:-1],
    [dict(rows()[0], status="UNKNOWN")] + rows()[1:],
    [dict(rows()[0], actual=SECRET)] + rows()[1:],
    [dict(rows()[0], test_id=IDS[1])] + rows()[1:],
])
def test_O01_O11_reject_invalid_rows(verify, bad_rows):
    """O01/O11: malformed internal result rows cannot become a passing report."""
    with pytest.raises(ValueError):
        verify.build_result(REQUEST["request_id"], bad_rows)


def test_O08_stale_result_removed(verify, paths):
    """O08: invalid input cannot leave a stale passing artifact in place."""
    paths[1].write_text('{"status":"PASS"}', encoding="utf-8")
    paths[0].write_text("{", encoding="utf-8")
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["run"], env_for(paths)) == 2
    cli.assert_not_called()
    assert not paths[1].exists()


def test_O07_default_entry_arguments(verify, paths, monkeypatch):
    """O07: no-argument API uses process arguments and environment."""
    monkeypatch.setattr(verify.sys, "argv", ["verify.py", "preflight"])
    monkeypatch.setattr(verify.os, "environ", env_for(paths))
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main() == 0
    cli.assert_not_called()


def test_O08_script_entrypoint(verify, monkeypatch):
    """O08: direct execution returns the documented exit code."""
    import runpy
    monkeypatch.setattr(verify.sys, "argv", [str(ROOT / "verify.py")])
    with pytest.raises(SystemExit) as exc:
        runpy.run_path(str(ROOT / "verify.py"), run_name="__main__")
    assert exc.value.code == 2


@pytest.mark.parametrize("mode", ["preflight", "run"])
def test_H6_D01_all_bad_setting_names_without_values(verify, paths, capsys, mode):
    """H6-D01: report every invalid setting, only using allowlisted diagnostics."""
    env = env_for(paths)
    env["AZURE_CLIENT_ID"] = SECRET + "\n::error::untrusted"
    env["AZURE_TENANT_ID"] = ""
    del env["AZURE_SUBSCRIPTION_ID"]
    env["AZURE_RESOURCE_GROUP"] = "--" + SECRET
    env["AZURE_CPU_VM_NAME"] = 123
    env["UNRELATED_SECRET"] = SECRET
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main([mode], env) == 2
    cli.assert_not_called()
    captured = capsys.readouterr()
    assert captured.out == ""
    assert captured.err.splitlines() == [
        "AZURE_CLIENT_ID: FAIL (invalid UUID format)",
        "AZURE_TENANT_ID: FAIL (missing or empty)",
        "AZURE_SUBSCRIPTION_ID: FAIL (missing or empty)",
        "AZURE_RESOURCE_GROUP: FAIL (invalid resource name format)",
        "AZURE_CPU_VM_NAME: FAIL (invalid resource name format)",
    ]
    assert not paths[1].exists()


@pytest.mark.parametrize("key", [
    "AZURE_CLIENT_ID", "AZURE_TENANT_ID", "AZURE_SUBSCRIPTION_ID",
])
def test_H6_D02_each_invalid_uuid(verify, paths, capsys, key):
    """H6-D02: identify each invalid UUID independently without revealing it."""
    env = dict(env_for(paths), **{key: SECRET})
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["preflight"], env) == 2
    cli.assert_not_called()
    captured = capsys.readouterr()
    assert captured.out == ""
    assert captured.err == f"{key}: FAIL (invalid UUID format)\n"


def test_H6_D03_invalid_request_diagnostic(verify, paths, capsys):
    """H6-D03: malformed request diagnostic does not include raw payload or path."""
    paths[0].write_text(SECRET, encoding="utf-8")
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["preflight"], env_for(paths)) == 2
    cli.assert_not_called()
    captured = capsys.readouterr()
    assert captured.out == ""
    assert captured.err == "request.json: FAIL (invalid or missing request)\n"


def test_H6_D04_missing_summary_diagnostic(verify, paths, capsys):
    """H6-D04: missing summary path emits only the fixed field and reason."""
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["run"], ENV) == 2
    cli.assert_not_called()
    captured = capsys.readouterr()
    assert captured.out == ""
    assert captured.err == "GITHUB_STEP_SUMMARY: FAIL (missing or empty)\n"


def test_H6_D05_unknown_validation_error_redacted(verify, paths, capsys):
    """H6-D05: unexpected validation exceptions never reach diagnostic output."""
    with patch.object(verify, "load_config", side_effect=ValueError(SECRET)):
        with patch.object(verify, "run_azure_cli") as cli:
            assert verify.main(["preflight"], env_for(paths)) == 2
    cli.assert_not_called()
    captured = capsys.readouterr()
    assert captured.out == ""
    assert captured.err == "Invalid verification input or configuration\n"


def test_H6_D06_successful_preflight_no_values(verify, paths, capsys):
    """H6-D06: passing validation is silent and neither reads Azure nor writes output."""
    with patch.object(verify, "run_azure_cli") as cli:
        assert verify.main(["preflight"], env_for(paths)) == 0
    cli.assert_not_called()
    captured = capsys.readouterr()
    assert captured.out == captured.err == ""
    assert not paths[1].exists()
