"""Shared synthetic fixtures. No test may authenticate to Azure or push to GitHub."""
from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace

import pytest

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parents[2]
REQUEST_REL = "verification/azure/vm-execution/request.json"
RELEASE_REL = "verification/azure/vm-execution/release.json"
SECRET_SENTINEL = "SYNTHETIC_SECRET_DO_NOT_PRINT"
CLIENT = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
TENANT = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
SUB = "cccccccc-cccc-4ccc-8ccc-cccccccccccc"
RG = "rg-sansacortexlab-dev"
VM = "vm-sansacortexlab-cpu"
SHA = "1" * 40
BEFORE = "2" * 40
RUN = "123456789"
ENVIRONMENT = {
    "os_id": "ubuntu", "os_version": "24.04", "machine": "x86_64",
    "logical_cpus": 2, "memory_bytes": 7 * 2**30,
    "root_free_bytes": 60000000000, "effective_uid": 0,
}
CONFIG = {
    "AZURE_CLIENT_ID": CLIENT, "AZURE_TENANT_ID": TENANT,
    "AZURE_SUBSCRIPTION_ID": SUB, "AZURE_RESOURCE_GROUP": RG,
    "AZURE_CPU_VM_NAME": VM,
}


def request(number=1):
    """Create synthetic requested sequence number, not a repository request."""
    return {"schema_version": 1, "request_id": f"AZ-05-{number:03d}"}


def release(number=1, commit=SHA, **overrides):
    """Create an illustrative prior-clear record; not real approval evidence."""
    return {
        "schema_version": 1, "request_id": request(number)["request_id"],
        "request_commit": commit, "run_id": RUN, "disposition": "CLEAR",
        "basis": "RESULT", "confirmed_at": "2026-12-23T00:00:00Z", **overrides,
    }


def account():
    """Return a synthetic account response."""
    return {"id": SUB, "tenantId": TENANT,
            "user": {"name": CLIENT, "type": "servicePrincipal"}}


def vm_info():
    """Return a synthetic, contract-matching VM response."""
    return {
        "id": f"/subscriptions/{SUB}/resourceGroups/{RG}/providers/Microsoft.Compute/virtualMachines/{VM}",
        "name": VM, "location": "japaneast", "provisioningState": "Succeeded",
        "hardwareProfile": {"vmSize": "Standard_B2ms"},
        "storageProfile": {"osDisk": {"osType": "Linux"}, "imageReference": {
            "publisher": "Canonical", "offer": "ubuntu-24_04-lts",
            "sku": "server", "version": "24.04.202612110",
        }},
    }


def power(state="deallocated", ready=True):
    """Return an instance-view response with one power and agent status."""
    return {"instanceView": {
        "statuses": [{"code": "ProvisioningState/succeeded"}, {"code": f"PowerState/{state}"}],
        "vmAgent": {"statuses": [{"code": "ProvisioningState/succeeded" if ready else "ProvisioningState/creating"}]},
    }}


def frame_payload(**overrides):
    """Build the fixed probe object before framing."""
    return {"schema_version": 1, "status": "OK", **ENVIRONMENT, **overrides}


def frame(payload):
    """Encode a synthetic guest-output frame as the approved three lines."""
    return "SCL_PROBE_V1_BEGIN\n" + json.dumps(payload, separators=(",", ":")) + "\nSCL_PROBE_V1_END\n"


def wrapped(payload=None, stdout=None, stderr=""):
    """Produce a synthetic Action Run Command response, not an Azure observation."""
    if stdout is None:
        stdout = frame(frame_payload() if payload is None else payload)
    return {"value": [{"code": "ProvisioningState/succeeded", "level": "Info",
                      "message": f"Enable succeeded: \n[stdout]\n{stdout}\n[stderr]\n{stderr}"}]}


def write_json(path, value):
    """Write fixture JSON to an explicitly provided temporary path."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")
    return path


def result_fixture(**overrides):
    """Create synthetic expected result; independent of the production code."""
    return {
        "schema_version": 1, "request_id": "AZ-05-001", "request_commit": SHA,
        "run_id": RUN, "run_attempt": 1, "started_at": "2026-12-23T00:00:00Z",
        "finished_at": "2026-12-23T00:03:00Z", "verification": "PASS",
        "release": "CONFIRMED", "next_request": "CLEAR", "execution_status": "PASS",
        "initial_power": "deallocated", "final_power": "deallocated",
        "operations": dict.fromkeys(("start", "probe", "deallocate"), "COMPLETED"),
        "phases": [{"phase": phase, "status": "PASS", "reason": "NONE"}
                   for phase in ("PRECHECK", "STARTING", "VERIFYING", "CLEANUP")],
        "environment": dict(ENVIRONMENT), "diagnostics": [], **overrides,
    }


@pytest.fixture
def input_environment(tmp_path):
    """Provide only synthetic settings, trusted event metadata and temp files."""
    event = {"before": BEFORE, "after": SHA, "ref": "refs/heads/develop",
             "forced": False, "created": False, "deleted": False}
    event_path = write_json(tmp_path / "event.json", event)
    summary = tmp_path / "summary.md"
    summary.touch()
    env = {**CONFIG, "GITHUB_REPOSITORY": "mayusaki3/SansaCortexLab",
           "GITHUB_REF": "refs/heads/develop", "GITHUB_EVENT_NAME": "push",
           "GITHUB_SHA": SHA, "GITHUB_RUN_ID": RUN, "GITHUB_RUN_ATTEMPT": "1",
           "GITHUB_EVENT_PATH": str(event_path), "GITHUB_STEP_SUMMARY": str(summary),
           "SCL_JOB_START": "1000", "PREFLIGHT_OUTCOME": "success", "OIDC_OUTCOME": "success"}
    return env, event


@pytest.fixture
def verify(monkeypatch):
    """Load the actual future implementation using an isolated module name."""
    path = ROOT / "verify.py"
    if not path.is_file():
        pytest.fail("AZ-05-06 target not yet implemented: verify.py", pytrace=False)
    spec = importlib.util.spec_from_file_location("scl_vm_execution_verify", path)
    module = importlib.util.module_from_spec(spec)
    monkeypatch.setitem(sys.modules, spec.name, module)
    spec.loader.exec_module(module)
    return module


@pytest.fixture
def context(verify, input_environment):
    """Construct a validated context via the target interface."""
    env, event = input_environment
    return verify.load_context(env, event)


@pytest.fixture
def clock(monkeypatch, verify):
    """Deterministic monotonic clock and advancing sleep (no real waiting)."""
    class Clock:
        """Record requested sleeps and expose synthetic elapsed time."""
        now = 1000.0
        sleeps = []

        def monotonic(self):
            return self.now

        def sleep(self, seconds):
            assert seconds >= 0
            self.sleeps.append(seconds)
            self.now += seconds

    value = Clock()
    value.sleeps = []
    monkeypatch.setattr(verify.time, "monotonic", value.monotonic)
    monkeypatch.setattr(verify.time, "sleep", value.sleep)
    return value


@pytest.fixture(autouse=True)
def forbid_live_commands(monkeypatch, tmp_path):
    """Fail closed on subprocesses except local Git and the checked probe script.

    Individual CLI tests replace subprocess.run with synthetic responses.
    """
    original = subprocess.run

    def guarded(argv, *args, **kwargs):
        assert isinstance(argv, (list, tuple)) and argv, "Only argv arrays allowed"
        assert not kwargs.get("shell"), "Shell subprocess prohibited"
        command = Path(argv[0]).name
        if command == "git":
            # Only local repository fixture operations and read-only inspection.
            cwd = Path(kwargs.get("cwd") or Path.cwd()).resolve()
            assert cwd.is_relative_to(tmp_path.resolve()), "Git outside temporary repo prohibited"
            assert not {"push", "fetch", "pull", "clone", "remote", "ls-remote"} & set(argv)
        elif command == "bash":
            assert list(argv) in (["bash", "-n", str(ROOT / "probe.sh")],
                                  ["bash", str(ROOT / "probe.sh")])
        else:
            pytest.fail(f"Unmocked subprocess prohibited: {command}")
        return original(argv, *args, **kwargs)

    monkeypatch.setattr(subprocess, "run", guarded)


@pytest.fixture
def mock_cli(monkeypatch, verify):
    """Mock subprocess.run and record exact CLI argv and keyword arguments."""
    calls = []
    responses = []

    def run(argv, **kwargs):
        calls.append((argv, kwargs))
        assert Path(argv[0]).name == "az", "Unexpected command in CLI unit test"
        assert responses, "Unplanned Azure call"
        outcome = responses.pop(0)
        if isinstance(outcome, BaseException):
            raise outcome
        return SimpleNamespace(returncode=outcome[0], stdout=outcome[1], stderr=outcome[2])

    monkeypatch.setattr(verify.subprocess, "run", run)
    return SimpleNamespace(calls=calls, responses=responses)


@pytest.fixture(autouse=True)
def preserve_real_requests():
    """Assert test isolation from the repository's actual request/release files."""
    paths = [ROOT / "request.json", ROOT / "release.json"]
    before = [p.read_bytes() if p.exists() else None for p in paths]
    yield
    assert [p.read_bytes() if p.exists() else None for p in paths] == before
