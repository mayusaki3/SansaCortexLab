"""AZ-05-04-W01..W12: static workflow and guest script contracts."""
import ast
import re
from pathlib import Path

import pytest
import yaml

from conftest import ROOT, REPO, REQUEST_REL, CONFIG

WORKFLOW = REPO / ".github/workflows/azure-vm-execution.yml"


@pytest.fixture
def workflow():
    """Parse the actual workflow, using BaseLoader for GitHub's 'on' key."""
    assert WORKFLOW.is_file(), "AZ-05-06 target missing: workflow"
    return yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))


def job(workflow):
    """Select the single verification job regardless of descriptive job name."""
    assert len(workflow["jobs"]) == 1
    return next(iter(workflow["jobs"].values()))


def steps(workflow):
    """Index workflow steps by their required stable identifiers."""
    return {s["id"]: s for s in job(workflow)["steps"]}


def test_W01_trigger(workflow):
    """AZ-05-04-W01: only the fixed develop request push."""
    trigger = workflow.get("on", workflow.get(True))
    assert trigger == {"push": {"branches": ["develop"], "paths": [REQUEST_REL]}}


def test_W02_permissions(workflow):
    """AZ-05-04-W02: one bounded job, least GitHub permissions."""
    assert workflow["permissions"] == {"contents": "read", "id-token": "write"}
    assert job(workflow)["runs-on"] == "ubuntu-latest"
    assert job(workflow)["timeout-minutes"] == 30
    assert "permissions" not in job(workflow)


def test_W03_concurrency(workflow):
    """AZ-05-04-W03: reuse AZ-04 fixed concurrency group."""
    existing = yaml.safe_load((REPO / ".github/workflows/azure-oidc-verification.yml").read_text())
    assert workflow["concurrency"] == existing["concurrency"]
    assert workflow["concurrency"]["cancel-in-progress"] is False


def test_W04_checkout(workflow):
    """AZ-05-04-W04: exact SHA, available history, no persisted token."""
    options = steps(workflow)["checkout"]["with"]
    assert options["fetch-depth"] == 0
    assert options["persist-credentials"] is False
    assert options["ref"] == "${{ github.sha }}"


def test_W05_clock_python(workflow):
    """AZ-05-04-W05: clock captured before checkout, Python 3.12."""
    ordered = job(workflow)["steps"]
    assert ordered[0]["id"] == "clock"
    assert "monotonic" in ordered[0]["run"] and "SCL_JOB_START" in ordered[0]["run"]
    assert str(steps(workflow)["python"]["with"]["python-version"]) == "3.12"


def test_W06_step_order(workflow):
    """AZ-05-04-W06: login only after preflight; run sees both outcomes."""
    s = steps(workflow)
    assert list(s) == ["clock", "checkout", "python", "preflight", "login", "run", "artifact"]
    assert s["login"]["if"] == "steps.preflight.outcome == 'success'"
    assert s["run"]["env"]["PREFLIGHT_OUTCOME"] == "${{ steps.preflight.outcome }}"
    assert s["run"]["env"]["OIDC_OUTCOME"] == "${{ steps.login.outcome }}"


def test_W07_oidc_configuration(workflow):
    """AZ-05-04-W07: no embedded secrets; fixed Azure/login inputs and cleanup."""
    s = steps(workflow)
    for phase in ("preflight", "run"):
        for key in CONFIG:
            scope = "secrets" if key.endswith("_ID") else "vars"
            assert s[phase]["env"][key] == "${{ " + scope + "." + key + " }}"
    for key, value in (("client-id", "AZURE_CLIENT_ID"), ("tenant-id", "AZURE_TENANT_ID"),
                       ("subscription-id", "AZURE_SUBSCRIPTION_ID")):
        assert s["login"]["with"][key] == "${{ secrets." + value + " }}"
    env = job(workflow)["env"]
    assert env["AZURE_CORE_OUTPUT"] == "none"
    assert env["AZURE_LOGIN_PRE_CLEANUP"] == env["AZURE_LOGIN_POST_CLEANUP"] == "true"


def test_W08_artifact(workflow):
    """AZ-05-04-W08: bounded, correlated result only, even on errors."""
    s = steps(workflow)
    assert s["run"]["if"] == s["artifact"]["if"] == "always()"
    assert s["artifact"]["with"]["name"] == "azure-vm-execution"
    assert s["artifact"]["with"]["path"] == "verification/azure/vm-execution/result.json"
    assert s["artifact"]["with"]["if-no-files-found"] == "error"


def test_W09_fixed_entrypoints(workflow):
    """AZ-05-04-W09: fixed execution entrypoints; expressions not in shell source."""
    s = steps(workflow)
    assert s["preflight"]["run"].strip() == "python verification/azure/vm-execution/verify.py preflight"
    assert s["run"]["run"].strip() == "python verification/azure/vm-execution/verify.py run"
    assert {"clock", "preflight", "run"} == {step["id"] for step in s.values() if "run" in step}
    assert all("${{" not in step["run"] for step in s.values() if "run" in step)


def test_W10_sha_and_yaml(workflow):
    """AZ-05-04-W10: existing action identities and complete SHAs."""
    s = steps(workflow)
    for name, identity in (("checkout", "actions/checkout"), ("python", "actions/setup-python"),
                           ("login", "azure/login"), ("artifact", "actions/upload-artifact")):
        assert re.fullmatch(re.escape(identity) + r"@[0-9a-f]{40}", s[name]["uses"])
    assert len([step for step in s.values() if "uses" in step]) == 4
    # actionlint is executed as a separate verification command after implementation.


def test_W11_probe_wrapper():
    """AZ-05-04-W11: only one literal heredoc Python program, no shell input."""
    path = ROOT / "probe.sh"
    assert path.is_file(), "AZ-05-06 target missing: probe.sh"
    source = path.read_text()
    assert re.fullmatch(r"#![^\n]+\n(?:#[^\n]*\n|\n)*(?:set -[eu]+\n)?(?:exec )?python3 - <<'PY'\n[\s\S]+\nPY\n?", source)
    body = source.split("<<'PY'\n", 1)[1].rsplit("\nPY", 1)[0]
    tree = ast.parse(body)
    forbidden_imports = {"subprocess", "socket", "requests", "urllib"}
    forbidden_names = {"eval", "exec", "environ", "system", "popen",
                       "write_text", "write_bytes", "unlink", "mkdir", "chmod"}
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            assert not any(alias.name.split(".")[0] in forbidden_imports for alias in node.names)
        elif isinstance(node, ast.ImportFrom):
            assert (node.module or "").split(".")[0] not in forbidden_imports
        elif isinstance(node, ast.Call):
            name = node.func.id if isinstance(node.func, ast.Name) else (
                node.func.attr if isinstance(node.func, ast.Attribute) else "")
            assert name not in forbidden_names
        elif isinstance(node, ast.Attribute):
            assert node.attr != "environ"



def test_W12_generated_files_ignored():
    """AZ-05-04-W12: generated result excluded; test input files never tracked."""
    ignored = set((ROOT / ".gitignore").read_text().splitlines())
    assert "result.json" in ignored
    assert {"request.json", "release.json"}.isdisjoint(ignored)
