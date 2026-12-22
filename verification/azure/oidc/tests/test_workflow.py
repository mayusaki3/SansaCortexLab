"""AZ-04-H S01–S10 and O06/O10: audit the fixed GitHub Actions workflow."""

import re
import subprocess
from pathlib import Path

import pytest
import yaml

ROOT = Path(__file__).resolve().parents[4]
WORKFLOW = ROOT / ".github/workflows/azure-oidc-verification.yml"
VERIFY = "python verification/azure/oidc/verify.py"
REQUEST = "verification/azure/oidc/request.json"
RESULT = "verification/azure/oidc/result.json"
CONFIG = {
    "AZURE_CLIENT_ID": "${{ secrets.AZURE_CLIENT_ID }}",
    "AZURE_TENANT_ID": "${{ secrets.AZURE_TENANT_ID }}",
    "AZURE_SUBSCRIPTION_ID": "${{ secrets.AZURE_SUBSCRIPTION_ID }}",
    "AZURE_RESOURCE_GROUP": "${{ vars.AZURE_RESOURCE_GROUP }}",
    "AZURE_CPU_VM_NAME": "${{ vars.AZURE_CPU_VM_NAME }}",
}
# Parse YAML in a way that preserves the key 'on' as a string.
# PyYAML BaseLoader also represents numeric and Boolean scalars as strings.


@pytest.fixture
def workflow():
    """Read the actual workflow rather than sampling a duplicate fixture."""
    return yaml.load(WORKFLOW.read_text(encoding="utf-8"), Loader=yaml.BaseLoader)


@pytest.fixture
def job(workflow):
    """Select the sole job permitted in the initial verification."""
    assert list(workflow["jobs"]) == ["verify"]
    return workflow["jobs"]["verify"]


@pytest.fixture
def steps(job):
    """Return the fixed ordered steps indexed by their stable IDs."""
    items = job["steps"]
    assert [step["id"] for step in items] == [
        "checkout", "python", "preflight", "login", "verify", "artifact",
    ]
    return {step["id"]: step for step in items}


def action(step, name):
    """Require a full immutable commit SHA for an allowlisted action."""
    assert re.fullmatch(re.escape(name) + r"@[0-9a-f]{40}", step["uses"])


def test_S01_yaml_and_actionlint(workflow):
    """S01: workflow is parseable and passes actual actionlint."""
    assert isinstance(workflow, dict)
    assert subprocess.run(
        ["actionlint", str(WORKFLOW)], cwd=ROOT, capture_output=True, text=True,
        check=False, timeout=30,
    ).returncode == 0


def test_S02_develop_push_only(workflow):
    """S02: no pull request, dispatch, or alternative branch triggers."""
    assert set(workflow["on"]) == {"push"}
    assert workflow["on"]["push"]["branches"] == ["develop"]


def test_S03_request_path_only(workflow):
    """S03: only the request file triggers this initial workflow."""
    assert workflow["on"]["push"] == {"branches": ["develop"], "paths": [REQUEST]}


def test_S04_permissions(workflow, job):
    """S04: constrain token permissions without a job-level override."""
    assert workflow["permissions"] == {"contents": "read", "id-token": "write"}
    assert "permissions" not in job


def test_S05_oidc(steps):
    """S05: login via the dedicated client, tenant and subscription, no password."""
    login = steps["login"]
    action(login, "azure/login")
    assert login["with"] == {
        "client-id": CONFIG["AZURE_CLIENT_ID"],
        "tenant-id": CONFIG["AZURE_TENANT_ID"],
        "subscription-id": CONFIG["AZURE_SUBSCRIPTION_ID"],
    }
    assert login["if"] == "steps.preflight.outcome == 'success'"
    assert steps["verify"]["if"] == "always()"
    assert steps["verify"]["env"]["OIDC_OUTCOME"] == "${{ steps.login.outcome }}"


def test_S06_timeout(job):
    """S06: use a hosted Linux runner, bounded to five minutes."""
    assert job["runs-on"] == "ubuntu-latest"
    assert job["timeout-minutes"] == "5"


def test_S07_concurrency(workflow, job):
    """S07: a fixed concurrency group prevents overlap without canceling active runs."""
    assert workflow["concurrency"] == {
        "group": "sansacortexlab-azure-oidc-verification",
        "cancel-in-progress": "false",
    }
    assert "concurrency" not in job


def test_S08_no_azure_mutation(steps):
    """S08: only fixed program invocations and four allowed actions are present."""
    for key, name in {
        "checkout": "actions/checkout", "python": "actions/setup-python",
        "login": "azure/login", "artifact": "actions/upload-artifact",
    }.items():
        action(steps[key], name)
        assert "run" not in steps[key]
    assert steps["preflight"]["run"].strip() == f"{VERIFY} preflight"
    assert steps["verify"]["run"].strip() == f"{VERIFY} run"
    for key in ("preflight", "verify"):
        assert "uses" not in steps[key]


def test_S09_no_untrusted_command_or_override(workflow, job, steps):
    """S09: do not permit dynamic command inputs, other jobs or external services."""
    assert set(workflow) == {"name", "on", "permissions", "concurrency", "jobs"}
    assert set(job) <= {"name", "runs-on", "timeout-minutes", "steps", "env"}
    assert steps["checkout"]["with"] == {"persist-credentials": "false"}
    assert steps["python"]["with"] == {"python-version": "3.12"}
    for key, step in steps.items():
        assert set(step) <= {"name", "id", "uses", "with", "run", "if", "env"}
        if key not in ("preflight", "verify"):
            assert "env" not in step
    assert "if" not in steps["checkout"]
    assert "if" not in steps["python"]
    assert "if" not in steps["preflight"]


def test_S10_no_secret_output(job, steps):
    """S10: pass only fixed environment bindings and suppress default Azure output."""
    assert job["env"] == {
        "AZURE_CORE_OUTPUT": "none",
        "AZURE_LOGIN_PRE_CLEANUP": "true",
        "AZURE_LOGIN_POST_CLEANUP": "true",
    }
    assert steps["preflight"]["env"] == CONFIG
    assert steps["verify"]["env"] == dict(
        CONFIG, OIDC_OUTCOME="${{ steps.login.outcome }}",
    )
    for key in ("preflight", "verify"):
        assert "${{" not in steps[key]["run"]


def test_O06_artifact(steps):
    """O06: publish exactly the designated JSON, including on test failure."""
    artifact = steps["artifact"]
    action(artifact, "actions/upload-artifact")
    assert artifact["if"] == "always()"
    assert artifact["with"] == {
        "name": "azure-oidc-verification",
        "path": RESULT,
        "if-no-files-found": "error",
    }


def test_O10_login_cleanup(job, steps):
    """O10: enable the official login action's post-job cleanup."""
    action(steps["login"], "azure/login")
    assert job["env"]["AZURE_LOGIN_POST_CLEANUP"] == "true"
