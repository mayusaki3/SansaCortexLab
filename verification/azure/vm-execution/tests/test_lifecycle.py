"""AZ-05-04-S01..S18: lifecycle scenarios with no live Azure access."""
from types import SimpleNamespace

import pytest

from conftest import CONFIG, account, vm_info, power, wrapped, frame_payload, request


@pytest.fixture
def scenario(verify, context, clock, monkeypatch):
    """Supply synthetic responses according to the current operation."""
    state = SimpleNamespace(calls=[], deadlines=[], initial="deallocated", ready=True,
                            released=True, final_state="stopped", start_error=None, probe_error=None,
                            deallocate_error=None, probe_result=wrapped(),
                            account_value=account(), vm_value=vm_info(),
                            read_error=None, release_read_failures=0)
    monkeypatch.setattr(verify, "check_gate", lambda *_: None)

    def cli(operation, config, deadline):
        state.calls.append(operation)
        state.deadlines.append((operation, clock.now, deadline))
        if operation == "account":
            return state.account_value
        if operation == "vm":
            return state.vm_value
        if operation == "start":
            if state.start_error:
                raise state.start_error
            return None
        if operation == "probe":
            if state.probe_error:
                raise state.probe_error
            return state.probe_result
        if operation == "deallocate":
            if state.deallocate_error:
                raise state.deallocate_error
            return None
        assert operation == "power"
        if "deallocate" in state.calls:
            if state.release_read_failures:
                state.release_read_failures -= 1
                raise verify.CliError("AZURE_READ_FAILED")
            return power("deallocated" if state.released else state.final_state)
        if "start" in state.calls:
            return power("running", state.ready)
        if state.read_error:
            raise state.read_error
        return power(state.initial)

    monkeypatch.setattr(verify, "run_cli", cli)

    def execute(preflight="success", oidc="success", job_start=1000.0):
        return verify.execute(request(), context, CONFIG, preflight, oidc, job_start)

    state.execute = execute
    return state


def mutations(state):
    """Return only the billable/execution-changing call sequence."""
    return [call for call in state.calls if call in ("start","probe","deallocate")]


def check(result, verification, release, next_request):
    """Assert the independent statuses and their combined result."""
    assert (result["verification"], result["release"], result["next_request"]) == (
        verification, release, next_request)
    assert result["execution_status"] == ("PASS" if (verification,release,next_request) ==
                                         ("PASS","CONFIRMED","CLEAR") else "FAIL")


@pytest.mark.parametrize("failure", ["preflight","oidc","account","vm","read"])
def test_S01_precheck(scenario, verify, failure):
    """AZ-05-04-S01: any failed prerequisite prevents all mutations."""
    if failure == "account":
        scenario.account_value = {}
    elif failure == "vm":
        scenario.vm_value = {}
    elif failure == "read":
        scenario.read_error = verify.CliError("AZURE_READ_FAILED")
    result = scenario.execute(preflight="failure" if failure=="preflight" else "success",
                              oidc="failure" if failure=="oidc" else "success")
    check(result, "NOT_RUN","NOT_ATTEMPTED","RECOVERY_REQUIRED")
    assert mutations(scenario) == []


@pytest.mark.parametrize("initial", ["running","stopped","starting","stopping","deallocating","unknown"])
def test_S02_initial_state(scenario, initial):
    """AZ-05-04-S02: never stop an already running or unconfirmed VM."""
    scenario.initial = initial
    check(scenario.execute(),"NOT_RUN","NOT_ATTEMPTED","RECOVERY_REQUIRED")
    assert not mutations(scenario)


def test_S03_success(scenario):
    """AZ-05-04-S03: exactly one start/probe/deallocate and final observation."""
    result = scenario.execute()
    check(result,"PASS","CONFIRMED","CLEAR")
    assert scenario.calls == ["account","vm","power","start","power","probe","deallocate","power"]
    assert result["initial_power"] == result["final_power"] == "deallocated"


@pytest.mark.parametrize("kind", ["cli","timeout","internal"])
def test_S04_start_unknown(scenario, verify, kind):
    """AZ-05-04-S04/S12: start may have reached Azure despite failure."""
    scenario.start_error = (RuntimeError("synthetic") if kind=="internal"
                            else verify.CliError("START_UNKNOWN" if kind=="cli" else "TIME_BUDGET_EXCEEDED"))
    result = scenario.execute()
    check(result,"NOT_RUN","CONFIRMED","RECOVERY_REQUIRED")
    assert mutations(scenario) == ["start","deallocate"]
    assert result["operations"]["start"] == "UNKNOWN"


def test_S05_readiness_timeout(scenario, clock):
    """AZ-05-04-S05: known start with unready agent; no probe."""
    scenario.ready = False
    result = scenario.execute()
    check(result,"NOT_RUN","CONFIRMED","CLEAR")
    assert mutations(scenario) == ["start","deallocate"]
    assert clock.now <= 1300


def test_S06_value_failure(scenario):
    """AZ-05-04-S06: completed probe mismatch is not unknown completion."""
    scenario.probe_result = wrapped(frame_payload(logical_cpus=1))
    result = scenario.execute()
    check(result,"FAIL","CONFIRMED","CLEAR")
    assert result["environment"]["logical_cpus"] == 1
    assert mutations(scenario) == ["start","probe","deallocate"]


def test_S07_explicit_probe_failure(scenario):
    """AZ-05-04-S07: guest ERROR is terminal with verified envelope."""
    scenario.probe_result = wrapped({"schema_version":1,"status":"ERROR","reason":"PROBE_READ_FAILED"})
    check(scenario.execute(),"FAIL","CONFIRMED","CLEAR")


@pytest.mark.parametrize("kind", ["cli","timeout","malformed","truncated","internal"])
def test_S08_probe_unknown(scenario, verify, kind):
    """AZ-05-04-S08/S16: no re-run on uncertain guest completion."""
    if kind in ("malformed","truncated"):
        scenario.probe_result = wrapped(stdout="SCL_PROBE_V1_BEGIN")
    else:
        scenario.probe_error = (RuntimeError("synthetic") if kind=="internal" else
                                verify.CliError("PROBE_UNKNOWN" if kind=="cli" else "TIME_BUDGET_EXCEEDED"))
    result = scenario.execute()
    check(result,"FAIL","CONFIRMED","RECOVERY_REQUIRED")
    assert result["operations"]["probe"] == "UNKNOWN"
    assert mutations(scenario) == ["start","probe","deallocate"]


@pytest.mark.parametrize("kind", ["cli","timeout","internal"])
def test_S09_deallocate_unknown(scenario, verify, kind):
    """AZ-05-04-S09/S16: observed deallocated alone is not a completed operation."""
    scenario.deallocate_error = (RuntimeError("synthetic") if kind=="internal" else
                                 verify.CliError("DEALLOCATE_UNKNOWN" if kind=="cli" else "TIME_BUDGET_EXCEEDED"))
    result = scenario.execute()
    check(result,"PASS","UNCONFIRMED","RECOVERY_REQUIRED")
    assert result["operations"]["deallocate"] == "UNKNOWN"
    assert scenario.calls[-1] == "power" and mutations(scenario) == ["start","probe","deallocate"]


@pytest.mark.parametrize("state", ["stopped","running","starting","stopping","deallocating","unknown"])
def test_S10_final_observation_timeout(scenario, state):
    """AZ-05-04-S10: stopped is not deallocated."""
    scenario.released = False
    scenario.final_state = state
    check(scenario.execute(),"PASS","UNCONFIRMED","RECOVERY_REQUIRED")


@pytest.mark.parametrize("uncertain", [False,True])
def test_S11_release_read_retry(scenario, verify, uncertain):
    """AZ-05-04-S11: transient power read failure doesn't retry Azure mutation."""
    scenario.release_read_failures = 1
    if uncertain:
        scenario.probe_error = verify.CliError("PROBE_UNKNOWN")
    check(scenario.execute(),"FAIL" if uncertain else "PASS","CONFIRMED",
          "RECOVERY_REQUIRED" if uncertain else "CLEAR")
    assert mutations(scenario) == ["start","probe","deallocate"]


def test_S12_before_start_exception(scenario, monkeypatch, verify):
    """AZ-05-04-S12: exception before mutation does not deallocate another session."""
    monkeypatch.setattr(verify, "verify_vm", lambda *_: (_ for _ in ()).throw(RuntimeError("synthetic")))
    result = scenario.execute()
    assert result["execution_status"] == "FAIL" and not mutations(scenario)


@pytest.mark.parametrize("elapsed,allows", [(299,True), (300,False), (301,False)])
def test_S13_preparation_deadline(scenario, clock, elapsed, allows):
    """AZ-05-04-S13: five-minute preparation cutoff."""
    clock.now = 1000+elapsed
    result = scenario.execute()
    assert ("start" in scenario.calls) == allows
    if not allows:
        assert result["execution_status"] == "FAIL"


def test_S14_operation_deadlines(scenario):
    """AZ-05-04-S14: monotonic phase time limits supplied to CLI."""
    scenario.execute()
    limits = {"start":300,"probe":180,"deallocate":480}
    for operation, now, deadline in scenario.deadlines:
        if operation in limits:
            assert 0 < deadline-now <= limits[operation]


def test_S15_no_probe_after_budget(scenario, clock, verify, monkeypatch):
    """AZ-05-04-S15: if time unexpectedly advances, preserve cleanup rather than probe."""
    original = verify.wait_state
    def wait(config, expected, require_agent, deadline):
        if expected == "running":
            clock.now = 2300
            return "running"
        return original(config, expected, require_agent, deadline)
    monkeypatch.setattr(verify, "wait_state", wait)
    result = scenario.execute()
    assert mutations(scenario) == ["start","deallocate"]
    assert result["verification"] == "NOT_RUN" and result["execution_status"] == "FAIL"


def test_S16_cleanup_exception(scenario, verify):
    """AZ-05-04-S16: multiple uncertain operations still yield a bounded failed result."""
    scenario.probe_error = verify.CliError("PROBE_UNKNOWN")
    scenario.deallocate_error = verify.CliError("DEALLOCATE_UNKNOWN")
    check(scenario.execute(),"FAIL","UNCONFIRMED","RECOVERY_REQUIRED")
    assert mutations(scenario) == ["start","probe","deallocate"]
    assert scenario.calls[-1] == "power"


def test_S17_known_no_start(scenario, clock, verify, monkeypatch):
    """AZ-05-04-S17: budget expires after a known good initial observation."""
    original = verify.read_power
    def read(payload):
        value = original(payload)
        clock.now = 1300
        return value
    monkeypatch.setattr(verify, "read_power", read)
    check(scenario.execute(),"NOT_RUN","NOT_ATTEMPTED","CLEAR")
    assert not mutations(scenario)
