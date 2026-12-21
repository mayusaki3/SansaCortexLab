"""AZ-04-H A01–A13: mocked read-only Azure CLI and configuration tests."""

import copy
import importlib
import json
import subprocess
from pathlib import Path
from unittest.mock import patch

import pytest

ROOT = Path(__file__).resolve().parents[1]
ENV = {
    "AZURE_CLIENT_ID": "11111111-1111-4111-8111-111111111111",
    "AZURE_TENANT_ID": "22222222-2222-4222-8222-222222222222",
    "AZURE_SUBSCRIPTION_ID": "33333333-3333-4333-8333-333333333333",
    "AZURE_RESOURCE_GROUP": "rg-sansacortexlab-dev",
    "AZURE_CPU_VM_NAME": "vm-sansacortexlab-cpu",
}
ACCOUNT = {
    "tenantId": ENV["AZURE_TENANT_ID"],
    "id": ENV["AZURE_SUBSCRIPTION_ID"],
    "user": {"name": ENV["AZURE_CLIENT_ID"], "type": "servicePrincipal"},
}
VM = {
    "name": ENV["AZURE_CPU_VM_NAME"],
    "resourceGroup": ENV["AZURE_RESOURCE_GROUP"],
    "hardwareProfile": {"vmSize": "Standard_B2ms"},
    "storageProfile": {
        "osDisk": {"osType": "Linux"},
        "imageReference": {
            "publisher": "Canonical", "offer": "ubuntu-24_04-lts",
            "sku": "server", "version": "24.04.202612110",
        },
    },
    "provisioningState": "Succeeded",
}
POWER = {"instanceView": {"statuses": [
    {"code": "ProvisioningState/succeeded"},
    {"code": "PowerState/deallocated"},
]}}
REQUEST = {"schema_version": 1, "request_id": "AZ-04-H-001"}
ROW_IDS = [f"AZ-04-H-A{i:02d}" for i in range(1, 14)]
REDACT = "SYNTHETIC_SECRET_DO_NOT_PRINT"


@pytest.fixture
def verify(monkeypatch):
    """Load the future implementation; no Azure connection is made."""
    monkeypatch.syspath_prepend(str(ROOT))
    return importlib.import_module("verify")


def status(rows, number):
    """Return one runtime test status; require a unique test ID."""
    matches = [row["status"] for row in rows if row["test_id"] == ROW_IDS[number - 1]]
    assert len(matches) == 1
    return matches[0]


def run(verify, responses, outcome="success"):
    """Exercise orchestration with a mocked CLI; return rows and invocation list."""
    with patch.object(verify, "run_azure_cli", side_effect=responses) as cli:
        rows = verify.execute_verification(REQUEST, verify.load_config(ENV), outcome)
    assert [row["test_id"] for row in rows] == ROW_IDS
    return rows, cli.call_args_list


def response_set():
    """Return isolated copies in account, initial power, VM, final power order."""
    return copy.deepcopy([ACCOUNT, POWER, VM, POWER])


def test_A01_all_success_read_only(verify):
    """A01: successful OIDC status and four fixed read calls, in order."""
    rows, calls = run(verify, response_set())
    assert all(row["status"] == "PASS" for row in rows)
    assert [call.args[0] for call in calls] == [
        "account", "power", "vm", "power",
    ]


@pytest.mark.parametrize(
    ("number", "response", "path", "bad"),
    [
        (2, 0, ("tenantId",), "wrong"),
        (3, 0, ("id",), "wrong"),
        (4, 0, ("user", "name"), "wrong"),
        (4, 0, ("user", "type"), "user"),
        (6, 2, ("name",), "wrong"),
        (7, 2, ("resourceGroup",), "wrong"),
        (8, 2, ("hardwareProfile", "vmSize"), "wrong"),
        (9, 2, ("storageProfile", "osDisk", "osType"), "Windows"),
        (10, 2, ("storageProfile", "imageReference", "publisher"), "wrong"),
        (10, 2, ("storageProfile", "imageReference", "offer"), "wrong"),
        (10, 2, ("storageProfile", "imageReference", "sku"), "server-gen1"),
        (10, 2, ("storageProfile", "imageReference", "version"), "latest"),
        (11, 2, ("provisioningState",), "Failed"),
        (12, 1, ("instanceView", "statuses"), [{"code": "PowerState/running"}]),
        (13, 3, ("instanceView", "statuses"), [{"code": "PowerState/running"}]),
        (12, 1, ("instanceView", "statuses"), []),
        (13, 3, ("instanceView", "statuses"), [
            {"code": "PowerState/deallocated"}, {"code": "PowerState/running"}]),
    ],
)
def test_A02_A13_mismatch(verify, number, response, path, bad):
    """A02–A13: each mismatch fails its own case; account mismatch stops VM access."""
    responses = response_set()
    node = responses[response]
    for key in path[:-1]:
        node = node[key]
    node[path[-1]] = bad
    rows, calls = run(verify, responses)
    assert status(rows, number) == "FAIL"
    if response == 0:
        assert len(calls) == 1
        assert all(row["status"] == "SKIP" for row in rows[4:])


def test_A05_failed_vm_read(verify):
    """A05: VM CLI failure fails A05, skips its dependent fields, rechecks power."""
    rows, calls = run(verify, [ACCOUNT, POWER, RuntimeError(REDACT), POWER])
    assert status(rows, 5) == "FAIL"
    assert all(status(rows, n) == "SKIP" for n in range(6, 12))
    assert status(rows, 13) == "PASS"
    assert len(calls) == 4
    assert REDACT not in json.dumps(rows)


@pytest.mark.parametrize("bad", [None, {}, {"instanceView": None}, {"instanceView": {"statuses": None}}])
def test_A12_A13_invalid_power_payload(verify, bad):
    """A12/A13: absent or invalid power state must not be treated as deallocated."""
    rows, _ = run(verify, [ACCOUNT, bad, VM, bad])
    assert status(rows, 12) == "FAIL"
    assert status(rows, 13) == "FAIL"


@pytest.mark.parametrize("key", list(ENV))
def test_A01_config_required(verify, key):
    """A01: every configuration value must be present before login."""
    env = dict(ENV)
    del env[key]
    with pytest.raises(ValueError):
        verify.load_config(env)
    env[key] = ""
    with pytest.raises(ValueError):
        verify.load_config(env)


@pytest.mark.parametrize(
    ("key", "value"),
    [
        ("AZURE_CLIENT_ID", "invalid"),
        ("AZURE_TENANT_ID", "invalid"),
        ("AZURE_SUBSCRIPTION_ID", "invalid"),
        ("AZURE_RESOURCE_GROUP", "--debug"),
        ("AZURE_CPU_VM_NAME", "name; echo bad"),
    ],
)
def test_A01_config_invalid(verify, key, value):
    """A01: reject malformed IDs and unsafe resource names."""
    with pytest.raises(ValueError):
        verify.load_config(dict(ENV, **{key: value}))


@pytest.mark.parametrize(
    ("operation", "command"),
    [
        ("account", ["account", "show"]),
        ("vm", ["vm", "show"]),
        ("power", ["vm", "get-instance-view"]),
    ],
)
def test_A05_fixed_cli(verify, operation, command):
    """A05: subprocess receives only predetermined CLI tokens, without shell."""
    config = verify.load_config(ENV)
    with patch.object(verify.subprocess, "run") as runner:
        runner.return_value = subprocess.CompletedProcess([], 0, '{"safe": true}', "")
        assert verify.run_azure_cli(operation, config) == {"safe": True}
    args, kwargs = runner.call_args
    expected = ["az", *command]
    if operation != "account":
        expected += [
            "--resource-group", ENV["AZURE_RESOURCE_GROUP"],
            "--name", ENV["AZURE_CPU_VM_NAME"],
            "--subscription", ENV["AZURE_SUBSCRIPTION_ID"],
        ]
    expected += ["--output", "json", "--only-show-errors"]
    assert args == (expected,)
    assert kwargs["shell"] is False
    assert kwargs["capture_output"] is True
    assert kwargs["text"] is True
    assert 0 < kwargs["timeout"] <= 30


@pytest.mark.parametrize("error", [
    subprocess.TimeoutExpired(["az"], 1, output=REDACT),
    OSError(REDACT),
    subprocess.CalledProcessError(1, ["az"], stderr=REDACT),
])
def test_A05_cli_exception(verify, error, capsys):
    """A05: CLI failures are sanitized and reported as RuntimeError."""
    with patch.object(verify.subprocess, "run", side_effect=error):
        with pytest.raises(RuntimeError) as exc:
            verify.run_azure_cli("vm", verify.load_config(ENV))
    assert REDACT not in str(exc.value)
    assert REDACT not in str(capsys.readouterr())


@pytest.mark.parametrize("code,stdout", [(1, REDACT), (0, REDACT), (0, "[]"), (0, "null")])
def test_A05_cli_invalid_output(verify, code, stdout):
    """A05: nonzero exit and invalid JSON shape are failures, not diagnostics."""
    with patch.object(verify.subprocess, "run", return_value=subprocess.CompletedProcess([], code, stdout, REDACT)):
        with pytest.raises(RuntimeError) as exc:
            verify.run_azure_cli("vm", verify.load_config(ENV))
    assert REDACT not in str(exc.value)


def test_A05_reject_unlisted_operation(verify):
    """A05: no unknown operation may reach subprocess."""
    with patch.object(verify.subprocess, "run") as runner:
        with pytest.raises(ValueError):
            verify.run_azure_cli("start", verify.load_config(ENV))
        runner.assert_not_called()


@pytest.mark.parametrize("payload", [None, {}, {"user": None}])
def test_A02_A04_invalid_account(verify, payload):
    """A02–A04: incomplete account data cannot authorize any VM reads."""
    rows, calls = run(verify, [payload])
    assert any(status(rows, n) == "FAIL" for n in range(1, 5))
    assert len(calls) == 1
    assert all(row["status"] == "SKIP" for row in rows[4:])


@pytest.mark.parametrize("payload", [None, {}])
def test_A05_A11_invalid_vm(verify, payload):
    """A05–A11: incomplete VM data cannot produce a successful verification."""
    rows, calls = run(verify, [ACCOUNT, POWER, payload, POWER])
    assert any(status(rows, n) == "FAIL" for n in range(5, 12))
    assert status(rows, 13) == "PASS"
    assert len(calls) == 4


@pytest.mark.parametrize("index,number", [(1, 12), (3, 13)])
def test_A12_A13_power_cli_failure(verify, index, number):
    """A12/A13: a failed power-state query produces a failure, without remediation."""
    responses = response_set()
    responses[index] = RuntimeError(REDACT)
    rows, calls = run(verify, responses)
    assert status(rows, number) == "FAIL"
    assert len(calls) == 4
    assert REDACT not in json.dumps(rows)


@pytest.mark.parametrize("bad", [
    {"instanceView": {"statuses": ["PowerState/deallocated"]}},
    {"instanceView": {"statuses": [{"code": None}, {"code": "PowerState/deallocated"}]}},
    {"instanceView": {"statuses": [{"code": "PowerState/deallocated"}, {"code": "PowerState/deallocated"}]}},
])
def test_A12_A13_malformed_status_entries(verify, bad):
    """A12/A13: reject malformed entries and duplicate power codes."""
    rows, _ = run(verify, [ACCOUNT, bad, VM, bad])
    assert status(rows, 12) == status(rows, 13) == "FAIL"


def test_A01_failed_account_read(verify):
    """A01: account query error after OIDC login fails, blocks VM queries."""
    rows, calls = run(verify, [RuntimeError(REDACT)])
    assert status(rows, 1) == "FAIL"
    assert all(row["status"] == "SKIP" for row in rows[1:])
    assert len(calls) == 1
    assert REDACT not in json.dumps(rows)
