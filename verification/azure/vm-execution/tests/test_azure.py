"""AZ-05-04-A01..A11: allowlisted Azure commands and instance-view validation."""
import json
import subprocess

import pytest

from conftest import CONFIG, RG, VM, SUB, ROOT, SECRET_SENTINEL, account, vm_info, power

OPERATIONS = {
    "account": ["account", "show"], "vm": ["vm", "show"],
    "power": ["vm", "get-instance-view"], "start": ["vm", "start"],
    "probe": ["vm", "run-command", "invoke", "--command-id", "RunShellScript",
              "--scripts", "@" + str(ROOT / "probe.sh")],
    "deallocate": ["vm", "deallocate"],
}


@pytest.mark.parametrize("operation", list(OPERATIONS))
def test_A01_fixed_argv(verify, operation):
    """AZ-05-04-A01: exact allowlisted argv, no options from request data."""
    actual = verify.build_argv(operation, CONFIG)
    expected = ["az", *OPERATIONS[operation]]
    if operation != "account":
        expected += ["--resource-group", RG, "--name", VM, "--subscription", SUB]
    expected += ["--output", "none" if operation in ("start", "deallocate") else "json",
                 "--only-show-errors"]
    # Fixed option order may vary, but full tokens and values must match.
    assert actual[:len(OPERATIONS[operation])+1] == expected[:len(OPERATIONS[operation])+1]
    assert sorted(actual) == sorted(expected)


@pytest.mark.parametrize("operation", ["shell", "delete", "--no-wait", "probe --scripts", ""])
def test_A02_unknown(verify, operation, mock_cli):
    """AZ-05-04-A02: reject operations outside the fixed allowlist."""
    with pytest.raises((verify.InputError, verify.CliError, ValueError)):
        verify.build_argv(operation, CONFIG)
    assert not mock_cli.calls


@pytest.mark.parametrize("operation,limit", [("account",30), ("vm",30), ("power",30),
    ("start",240), ("probe",180), ("deallocate",300)])
def test_A03_deadline(verify, clock, mock_cli, operation, limit):
    """AZ-05-04-A03: deadlines cap subprocess timeout; unknown values never execute."""
    for remaining in (999, 7):
        mock_cli.responses.append((0, "" if operation in ("start","deallocate") else "{}", ""))
        verify.run_cli(operation, CONFIG, clock.now + remaining)
        argv, kwargs = mock_cli.calls[-1]
        assert kwargs.get("shell", False) is False
        assert kwargs["capture_output"] is True
        assert 0 < kwargs["timeout"] <= min(remaining, limit)
    before = len(mock_cli.calls)
    with pytest.raises(verify.CliError):
        verify.run_cli(operation, CONFIG, clock.now)
    assert len(mock_cli.calls) == before


@pytest.mark.parametrize("response", [(1, SECRET_SENTINEL, SECRET_SENTINEL),
    (0, "[1]", ""), (0, "not json", ""), (0, '{"x":1,"x":2}', ""),
    (0, '{"x":NaN}', ""), OSError(SECRET_SENTINEL),
    subprocess.TimeoutExpired("az", 1, output=SECRET_SENTINEL, stderr=SECRET_SENTINEL)])
def test_A04_cli_error(verify, clock, mock_cli, capsys, response):
    """AZ-05-04-A04: sanitized error with no verbatim CLI output."""
    mock_cli.responses.append(response)
    with pytest.raises(verify.CliError) as exc:
        verify.run_cli("account", CONFIG, clock.now + 10)
    captured = capsys.readouterr()
    assert SECRET_SENTINEL not in str(exc.value) + captured.out + captured.err


def mutate(data, path, value):
    """Modify one field without changing the other matching fixture values."""
    node = data
    for key in path[:-1]:
        node = node[key]
    if value is None:
        node.pop(path[-1])
    else:
        node[path[-1]] = value
    return data


@pytest.mark.parametrize("path", [("id",), ("tenantId",), ("user","name"), ("user","type")])
@pytest.mark.parametrize("value", ["wrong", None, False])
def test_A05_account(verify, path, value):
    """AZ-05-04-A05: all account attributes must agree."""
    assert verify.verify_account(account(), CONFIG) is None
    with pytest.raises((verify.InputError, verify.CliError)):
        verify.verify_account(mutate(account(), path, value), CONFIG)


@pytest.mark.parametrize("path", [("id",), ("location",), ("name",), ("provisioningState",),
    ("hardwareProfile","vmSize"), ("storageProfile","osDisk","osType"),
    *[("storageProfile","imageReference",k) for k in ("publisher","offer","sku","version")]])
@pytest.mark.parametrize("value", ["wrong", None, False])
def test_A06_vm(verify, path, value):
    """AZ-05-04-A06: independently falsify each expected VM attribute."""
    assert verify.verify_vm(vm_info(), CONFIG) is None
    with pytest.raises((verify.InputError, verify.CliError)):
        verify.verify_vm(mutate(vm_info(), path, value), CONFIG)


@pytest.mark.parametrize("state", ["deallocated","running","starting","stopping","stopped","deallocating"])
def test_A07_power_known(verify, state):
    """AZ-05-04-A07: return the observed code, not a display label."""
    assert verify.read_power(power(state)) == state


@pytest.mark.parametrize("payload", [{}, power("unknown"),
    {"instanceView":{"statuses":[{"code":"PowerState/running"},{"code":"PowerState/deallocated"}]}},
    {"instanceView":{"statuses":[{"code":None}]}}, {"instanceView":{"statuses":False}}])
def test_A07_power_unknown(verify, payload):
    """AZ-05-04-A07: malformed or ambiguous observation is unknown."""
    assert verify.read_power(payload) is None


@pytest.mark.parametrize("payload", [power("running", False), {},
    {"instanceView":{"vmAgent":{"statuses":[{"code":"ProvisioningState/succeeded"}]*2}}},
    {"instanceView":{"vmAgent":{"statuses":"Ready"}}}])
def test_A08_agent(verify, payload):
    """AZ-05-04-A08: only one explicit successful agent status."""
    assert verify.agent_ready(power("running")) is True
    assert verify.agent_ready(payload) is False


def test_A09_wait_retry(verify, clock, monkeypatch):
    """AZ-05-04-A09: retry reads only, even when agent is not ready."""
    observations = iter([power("running", False), verify.CliError("AZURE_READ_FAILED"), power("running")])
    calls = []
    def read(operation, config, deadline):
        calls.append(operation)
        observed = next(observations)
        if isinstance(observed, Exception):
            raise observed
        return observed
    monkeypatch.setattr(verify, "run_cli", read)
    verify.wait_state(CONFIG, "running", True, clock.now+60)
    assert calls == ["power"]*3
    assert all(0 <= s <= 10 for s in clock.sleeps)


def test_A10_wait_deadline(verify, clock, monkeypatch):
    """AZ-05-04-A10: stop on deadline; no overshooting sleep."""
    calls = []
    def read(operation, config, deadline):
        calls.append(operation)
        return power("stopped")
    monkeypatch.setattr(verify, "run_cli", read)
    with pytest.raises(verify.CliError):
        verify.wait_state(CONFIG, "deallocated", False, clock.now+3)
    assert set(calls) == {"power"} and sum(clock.sleeps) <= 3


@pytest.mark.parametrize("operation", ["start", "deallocate"])
def test_A11_change_completion(verify, clock, mock_cli, operation):
    """AZ-05-04-A11: success needs terminal CLI response, not JSON."""
    mock_cli.responses.extend([(0,"",""), (1,"",""), subprocess.TimeoutExpired("az", 1)])
    assert verify.run_cli(operation, CONFIG, clock.now+30) is None
    for _ in range(2):
        with pytest.raises(verify.CliError):
            verify.run_cli(operation, CONFIG, clock.now+30)
    assert len(mock_cli.calls) == 3


def test_A10_response_after_deadline(verify, clock, monkeypatch):
    """AZ-05-04-A10: state sampled after deadline does not count as success."""
    def delayed(operation, config, deadline):
        clock.now = deadline + 1
        return power("running")
    monkeypatch.setattr(verify, "run_cli", delayed)
    with pytest.raises(verify.CliError):
        verify.wait_state(CONFIG, "running", True, clock.now+3)
