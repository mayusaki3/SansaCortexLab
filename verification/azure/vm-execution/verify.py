"""Fixed, bounded Azure CPU VM verification; see contract.md."""
from __future__ import annotations

import datetime as dt
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parent
REPO_ROOT = ROOT.parents[2]
REQUEST_PATH = ROOT / "request.json"
RELEASE_PATH = ROOT / "release.json"
RESULT_PATH = ROOT / "result.json"
PROBE_PATH = ROOT / "probe.sh"
REQUEST_REL = "verification/azure/vm-execution/request.json"
RELEASE_REL = "verification/azure/vm-execution/release.json"
RG = "rg-sansacortexlab-dev"
VM = "vm-sansacortexlab-cpu"
UUID = r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
SHA = r"[0-9a-f]{40}"
RUN = r"[1-9][0-9]{0,19}"
PHASES = ("PRECHECK", "STARTING", "VERIFYING", "CLEANUP")
POWER = ("deallocated", "running", "starting", "stopping", "stopped", "deallocating")
STRINGS = ("os_id", "os_version", "machine")
NUMBERS = {"logical_cpus": 1, "memory_bytes": 1, "root_free_bytes": 0, "effective_uid": 0}
REASONS = frozenset("""INVALID_REQUEST INVALID_CONTEXT INVALID_GATE INVALID_CONFIG AUTH_FAILED
ACCOUNT_MISMATCH VM_MISMATCH AZURE_READ_FAILED INITIAL_POWER_INVALID TIME_BUDGET_EXCEEDED
START_UNKNOWN READY_NOT_CONFIRMED PROBE_UNKNOWN PROBE_READ_FAILED PROBE_VALUE_MISMATCH
DEALLOCATE_UNKNOWN RELEASE_NOT_CONFIRMED INTERNAL_ERROR OUTPUT_ERROR""".split())


class InputError(Exception):
    """Rejected input or execution context, with a fixed reason code."""


class CliError(Exception):
    """Failed Azure operation or read, with a fixed reason and optional power observation."""

    def __init__(self, reason, observed=None):
        super().__init__(reason)
        self.observed = observed


def matches(value, pattern):
    """Return whether a value is a complete matching string."""
    return isinstance(value, str) and re.fullmatch(pattern, value) is not None


def nested(value, *keys):
    """Read nested object fields safely; malformed structures yield None."""
    for key in keys:
        if not isinstance(value, dict):
            return None
        value = value.get(key)
    return value


def pairs(items):
    """Reject duplicate JSON keys, including in nested objects."""
    obj = {}
    for key, value in items:
        if key in obj:
            raise ValueError()
        obj[key] = value
    return obj


def reject_constant(_):
    """Reject nonstandard JSON numeric constants."""
    raise ValueError()


def decode(raw, limit):
    """Decode a bounded strict UTF-8 JSON object or raise ValueError."""
    if isinstance(raw, str):
        raw = raw.encode("utf-8")
    if len(raw) > limit:
        raise ValueError()
    obj = json.loads(raw.decode("utf-8"), object_pairs_hook=pairs, parse_constant=reject_constant)
    if not isinstance(obj, dict):
        raise ValueError()
    return obj


def load_json(path, limit):
    """Load at most limit bytes from a fixed path; sanitize read/parse failures."""
    try:
        with path.open("rb") as source:
            return decode(source.read(limit + 1), limit)
    except (OSError, ValueError, RecursionError):
        raise InputError("INVALID_REQUEST") from None


def sequence(value):
    """Parse a canonical positive request sequence; reject overflow and extra zeros."""
    if not matches(value, r"AZ-05-[0-9]{3,9}"):
        raise ValueError()
    n = int(value[6:])
    if n < 1 or value != f"AZ-05-{n:03d}":
        raise ValueError()
    return n


def version(obj):
    """Strict schema version check, rejecting bool and float."""
    return type(obj.get("schema_version")) is int and obj["schema_version"] == 1


def request_object(obj):
    """Validate the request object independently of its source."""
    if set(obj) != {"schema_version", "request_id"} or not version(obj):
        raise ValueError()
    sequence(obj["request_id"])
    return obj


def release_object(obj):
    """Validate the release evidence schema; the issuer verifies its provenance."""
    if set(obj) != {"schema_version", "request_id", "request_commit", "run_id",
                    "disposition", "basis", "confirmed_at"} or not version(obj):
        raise ValueError()
    sequence(obj["request_id"])
    if not matches(obj["request_commit"], SHA) or obj["disposition"] != "CLEAR":
        raise ValueError()
    if obj["basis"] not in ("RESULT", "RECOVERY"):
        raise ValueError()
    if not matches(obj["run_id"], RUN) and not (obj["basis"] == "RECOVERY" and obj["run_id"] is None):
        raise ValueError()
    if not matches(obj["confirmed_at"], r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z"):
        raise ValueError()
    dt.datetime.strptime(obj["confirmed_at"], "%Y-%m-%dT%H:%M:%SZ")
    return obj


def load_request(path):
    """Read the bounded request and return its validated dictionary."""
    try:
        return request_object(load_json(path, 4096))
    except ValueError:
        raise InputError("INVALID_REQUEST") from None


def load_release(path):
    """Read the bounded release record and return its validated dictionary."""
    try:
        return release_object(load_json(path, 4096))
    except ValueError:
        raise InputError("INVALID_GATE") from None


def load_config(environ):
    """Extract only the three UUIDs and two fixed Azure resource names."""
    result = {}
    for key in ("AZURE_CLIENT_ID", "AZURE_TENANT_ID", "AZURE_SUBSCRIPTION_ID"):
        value = environ.get(key)
        if not matches(value, UUID):
            raise InputError("INVALID_CONFIG")
        result[key] = value.lower()
    for key, expected in (("AZURE_RESOURCE_GROUP", RG), ("AZURE_CPU_VM_NAME", VM)):
        if environ.get(key) != expected:
            raise InputError("INVALID_CONFIG")
        result[key] = expected
    return result


def load_context(environ, event):
    """Verify trusted GitHub push metadata and extract correlation identifiers."""
    if any(environ.get(k) != v for k, v in {
        "GITHUB_REPOSITORY": "mayusaki3/SansaCortexLab", "GITHUB_REF": "refs/heads/develop",
        "GITHUB_EVENT_NAME": "push", "GITHUB_RUN_ATTEMPT": "1",
    }.items()):
        raise InputError("INVALID_CONTEXT")
    sha, run = environ.get("GITHUB_SHA"), environ.get("GITHUB_RUN_ID")
    before = event.get("before")
    if (not matches(sha, SHA) or not matches(run, RUN) or not matches(before, SHA)
            or sha == "0"*40 or before == "0"*40 or event.get("after") != sha
            or event.get("ref") != "refs/heads/develop"
            or any(event.get(k) is not False for k in ("forced", "created", "deleted"))):
        raise InputError("INVALID_CONTEXT")
    return {"request_commit": sha, "before": before, "run_id": run, "run_attempt": 1}


def git(*args):
    """Read trusted local Git history, never issue a remote or mutating command."""
    try:
        result = subprocess.run(["git", *args], cwd=REPO_ROOT, shell=False,
                                capture_output=True, timeout=30, check=True)
        return result.stdout
    except (OSError, subprocess.SubprocessError):
        raise InputError("INVALID_GATE") from None


def exists_at(sha, path):
    """Distinguish absent path from a Git failure; reject non-regular entries."""
    raw = git("ls-tree", sha, "--", path)
    if raw:
        if not raw.startswith((b"100644 blob ", b"100755 blob ")):
            raise ValueError()
        return True
    return False


def check_gate(context, request):
    """Require a one-file, one-parent request commit and matching predecessor evidence."""
    try:
        n = sequence(request["request_id"])
        sha, before = context["request_commit"], context["before"]
        if git("rev-parse", "HEAD").decode().strip() != sha:
            raise ValueError()
        if git("rev-list", "--parents", "-n", "1", sha).decode().split() != [sha, before]:
            raise ValueError()
        diff = git("diff", "--no-renames", "--name-status", before, sha, "--").decode().strip()
        present = exists_at(before, REQUEST_REL)
        if diff != ("M" if present else "A") + "\t" + REQUEST_REL:
            raise ValueError()
        if not exists_at(sha, REQUEST_REL):
            raise ValueError()
        if request_object(decode(git("show", f"{sha}:{REQUEST_REL}"), 4096)) != request:
            raise ValueError()
        if not present:
            if n != 1 or git("log", "--full-history", "--format=%H", before, "--", REQUEST_REL).strip() or exists_at(before, RELEASE_REL):
                raise ValueError()
        else:
            prior = request_object(decode(git("show", f"{before}:{REQUEST_REL}"), 4096))
            if not exists_at(before, RELEASE_REL):
                raise ValueError()
            record = release_object(decode(git("show", f"{before}:{RELEASE_REL}"), 4096))
            previous = git("log", "-1", "--full-history", "--format=%H", before, "--", REQUEST_REL).decode().strip()
            if (sequence(prior["request_id"]) + 1 != n or record["request_id"] != prior["request_id"]
                    or record["request_commit"] != previous):
                raise ValueError()
    except (ValueError, InputError, RecursionError):
        raise InputError("INVALID_GATE") from None


COMMANDS = {"account": ("account", "show"), "vm": ("vm", "show"),
            "power": ("vm", "get-instance-view"), "start": ("vm", "start"),
            "probe": ("vm", "run-command", "invoke"), "deallocate": ("vm", "deallocate")}
LIMITS = {"account": 30, "vm": 30, "power": 30, "start": 240, "probe": 180, "deallocate": 300}
CHANGES = ("start", "deallocate")
CLI_REASONS = {"start": "START_UNKNOWN", "probe": "PROBE_UNKNOWN", "deallocate": "DEALLOCATE_UNKNOWN"}


def build_argv(operation, config):
    """Construct the exact allowlisted Azure CLI argument vector."""
    if operation not in COMMANDS:
        raise InputError("INVALID_CONFIG")
    argv = ["az", *COMMANDS[operation]]
    if operation == "probe":
        argv += ["--command-id", "RunShellScript", "--scripts", "@" + str(PROBE_PATH)]
    if operation != "account":
        argv += ["--resource-group", config["AZURE_RESOURCE_GROUP"], "--name", config["AZURE_CPU_VM_NAME"],
                 "--subscription", config["AZURE_SUBSCRIPTION_ID"]]
    return argv + ["--output", "none" if operation in CHANGES else "json", "--only-show-errors"]


def run_cli(operation, config, deadline):
    """Run one fixed command without shell or raw diagnostic output."""
    argv = build_argv(operation, config)
    timeout = min(LIMITS[operation], deadline - time.monotonic())
    if timeout <= 0:
        raise CliError("TIME_BUDGET_EXCEEDED")
    try:
        result = subprocess.run(argv, capture_output=True, shell=False, timeout=timeout)
        if result.returncode != 0 or time.monotonic() >= deadline:
            raise ValueError()
        if operation in CHANGES:
            return None
        return decode(result.stdout, 1024 * 1024)
    except (OSError, ValueError, subprocess.SubprocessError, RecursionError):
        raise CliError(CLI_REASONS.get(operation, "AZURE_READ_FAILED")) from None


def verify_account(payload, config):
    """Check all expected identity attributes, normalizing identifiers only."""
    for keys, setting in ((("id",), "AZURE_SUBSCRIPTION_ID"), (("tenantId",), "AZURE_TENANT_ID"),
                          (("user", "name"), "AZURE_CLIENT_ID")):
        value = nested(payload, *keys)
        if not matches(value, UUID) or value.lower() != config[setting]:
            raise CliError("ACCOUNT_MISMATCH")
    if nested(payload, "user", "type") != "servicePrincipal":
        raise CliError("ACCOUNT_MISMATCH")


def verify_vm(payload, config):
    """Check fixed resource identity, location, size, OS, image and state."""
    expected_id = f"/subscriptions/{config['AZURE_SUBSCRIPTION_ID']}/resourceGroups/{RG}/providers/Microsoft.Compute/virtualMachines/{VM}"
    value = nested(payload, "id")
    if not isinstance(value, str) or value.lower() != expected_id.lower():
        raise CliError("VM_MISMATCH")
    expected = {("name",): VM, ("location",): "japaneast", ("provisioningState",): "Succeeded",
                ("hardwareProfile", "vmSize"): "Standard_B2ms",
                ("storageProfile", "osDisk", "osType"): "Linux"}
    expected.update({("storageProfile", "imageReference", k): v for k, v in
                     zip(("publisher", "offer", "sku", "version"),
                         ("Canonical", "ubuntu-24_04-lts", "server", "24.04.202612110"))})
    if any(nested(payload, *keys) != value for keys, value in expected.items()):
        raise CliError("VM_MISMATCH")


def codes(payload, keys, prefix):
    """Extract status codes with the required prefix; malformed entries are unknown."""
    statuses = nested(payload, *keys)
    if not isinstance(statuses, list):
        return []
    found = []
    for status in statuses:
        code = nested(status, "code")
        if not isinstance(code, str):
            return []
        if code.startswith(prefix):
            found.append(code[len(prefix):])
    return found


def read_power(payload):
    """Return a single known power state or None."""
    found = codes(payload, ("instanceView", "statuses"), "PowerState/")
    return found[0] if len(found) == 1 and found[0] in POWER else None


def agent_ready(payload):
    """Require an unambiguous successful agent provisioning state."""
    return codes(payload, ("instanceView", "vmAgent", "statuses"), "ProvisioningState/") == ["succeeded"]


def wait_state(config, expected, require_agent, deadline):
    """Retry only reads; return the desired state before deadline or report last observation."""
    observed = None
    while time.monotonic() < deadline:
        try:
            payload = run_cli("power", config, deadline)
            observed = read_power(payload)
            if time.monotonic() < deadline and observed == expected and (not require_agent or agent_ready(payload)):
                return observed
        except CliError:
            pass
        time.sleep(max(0, min(10, deadline - time.monotonic())))
    raise CliError("READY_NOT_CONFIRMED" if require_agent else "RELEASE_NOT_CONFIRMED", observed)


def parse_probe(payload):
    """Validate the Azure wrapper, byte-bounded exact frame, and guest value types."""
    category = "ENVELOPE"
    try:
        items = payload.get("value")
        if not isinstance(items, list) or len(items) != 1 or not isinstance(items[0], dict):
            raise ValueError()
        item = items[0]
        msg = item.get("message")
        if item.get("code") != "ProvisioningState/succeeded" or item.get("level") != "Info" or not isinstance(msg, str):
            raise ValueError()
        category = "MARKERS"
        match = re.fullmatch(r"Enable succeeded:[ \t]*\r?\n\[stdout\]\r?\n(.*?)(\r?\n)\[stderr\]\r?\n\s*", msg, re.S)
        if not match or msg.count("[stdout]") != 1 or msg.count("[stderr]") != 1:
            raise ValueError()
        category = "FRAME"
        frame = re.fullmatch(r"(SCL_PROBE_V1_BEGIN\r?\n([^\r\n]+)\r?\nSCL_PROBE_V1_END)(\r?\n)?(?:\r?\n)*", match[1])
        if frame is None:
            raise ValueError()
        category = "SIZE"
        if len((frame[1] + (frame[3] or match[2])).encode("utf-8")) > 1024:
            raise ValueError()
        category = "SCHEMA"
        obj = decode(frame[2], 1024)
        if not version(obj):
            raise ValueError()
        if obj == {"schema_version": 1, "status": "ERROR", "reason": "PROBE_READ_FAILED"}:
            return obj
        if obj.get("status") != "OK" or set(obj) != {"schema_version", "status", *STRINGS, *NUMBERS}:
            raise ValueError()
        if not all(matches(obj[k], r"[A-Za-z0-9._-]{1,64}") for k in STRINGS):
            raise ValueError()
        if not all(type(obj[k]) is int and lower <= obj[k] < 2**64 for k, lower in NUMBERS.items()):
            raise ValueError()
        return obj
    except (ValueError, RecursionError):
        # Fixed classification only: useful for first live wrapper compatibility check.
        print("PROBE_UNKNOWN: " + category, file=sys.stderr)
        raise CliError("PROBE_UNKNOWN") from None


def evaluate_probe(probe):
    """Evaluate a validated probe without losing valid but mismatching attributes."""
    if probe["status"] == "ERROR":
        return "FAIL", "PROBE_READ_FAILED"
    if (probe["os_id"] == "ubuntu" and probe["os_version"] == "24.04" and probe["machine"] == "x86_64"
            and probe["logical_cpus"] == 2 and 6*2**30 <= probe["memory_bytes"] <= 8*2**30
            and probe["root_free_bytes"] > 0 and probe["effective_uid"] == 0):
        return "PASS", "NONE"
    return "FAIL", "PROBE_VALUE_MISMATCH"


def utc_now():
    """UTC timestamp with second precision."""
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def reason_for(exc):
    """Never expose an exception message outside the fixed reason vocabulary."""
    if isinstance(exc, (InputError, CliError)) and str(exc) in REASONS:
        return str(exc)
    return "INTERNAL_ERROR"


def execute(request, context, config, preflight_outcome, oidc_outcome, job_start):
    """Execute the bounded lifecycle; after start is attempted, always try cleanup."""
    result = {
        "schema_version": 1, "request_id": request["request_id"],
        "request_commit": context["request_commit"], "run_id": context["run_id"],
        "run_attempt": context["run_attempt"], "started_at": utc_now(),
        "finished_at": None, "verification": "NOT_RUN", "release": "NOT_ATTEMPTED",
        "next_request": "RECOVERY_REQUIRED", "execution_status": "FAIL",
        "initial_power": None, "final_power": None,
        "operations": dict.fromkeys(("start", "probe", "deallocate"), "NOT_ATTEMPTED"),
        "phases": [{"phase": p, "status": "SKIP", "reason": "NONE"} for p in PHASES],
        "environment": None, "diagnostics": [],
    }
    operations = result["operations"]
    phase = 0
    # The 23-minute planned window leaves seven minutes against the job hard limit.
    work_end = job_start + 23*60
    prep_end = job_start + 300
    prechecks = False

    def mark(index, status, reason="NONE"):
        """Record the first phase failure and unique fixed diagnostics."""
        target = result["phases"][index]
        if target["status"] != "FAIL":
            target.update(status=status, reason=reason)
        if reason != "NONE" and reason not in result["diagnostics"]:
            result["diagnostics"].append(reason)

    def change(operation, deadline):
        """Mark uncertainty before issuing a non-repeatable operation."""
        operations[operation] = "UNKNOWN"
        response = run_cli(operation, config, deadline)
        return response

    try:
        if preflight_outcome != "success":
            raise InputError("INVALID_GATE")
        check_gate(context, request)
        if oidc_outcome != "success":
            raise CliError("AUTH_FAILED")
        verify_account(run_cli("account", config, prep_end), config)
        verify_vm(run_cli("vm", config, prep_end), config)
        result["initial_power"] = read_power(run_cli("power", config, prep_end))
        if result["initial_power"] != "deallocated":
            raise CliError("INITIAL_POWER_INVALID")
        prechecks = True
        if time.monotonic() >= prep_end:
            raise CliError("TIME_BUDGET_EXCEEDED")
        mark(0, "PASS")
        phase = 1
        start_end = min(time.monotonic() + 300, work_end - 780)
        if time.monotonic() >= start_end:
            raise CliError("TIME_BUDGET_EXCEEDED")
        change("start", start_end)
        operations["start"] = "COMPLETED"
        wait_state(config, "running", True, start_end)
        if time.monotonic() >= start_end:
            raise CliError("READY_NOT_CONFIRMED")
        mark(1, "PASS")
        phase = 2
        probe_end = min(time.monotonic() + 180, work_end - 600)
        if time.monotonic() >= probe_end:
            raise CliError("TIME_BUDGET_EXCEEDED")
        result["verification"] = "FAIL"
        probe = parse_probe(change("probe", probe_end))
        if time.monotonic() >= probe_end:
            raise CliError("PROBE_UNKNOWN")
        operations["probe"] = "COMPLETED"
        if probe["status"] == "OK":
            result["environment"] = {key: probe[key] for key in (*STRINGS, *NUMBERS)}
        status, reason = evaluate_probe(probe)
        result["verification"] = status
        mark(2, status, reason)
    except Exception as exc:
        mark(phase, "FAIL", reason_for(exc))
    finally:
        if operations["start"] != "NOT_ATTEMPTED":
            result["release"] = "UNCONFIRMED"
            # Use remaining hard-limit time if the planned reserve was already exceeded.
            cleanup_end = min(time.monotonic() + 480, job_start + 1800 - 120)
            try:
                change("deallocate", cleanup_end)
                operations["deallocate"] = "COMPLETED"
            except Exception as exc:
                mark(3, "FAIL", reason_for(exc))
            try:
                result["final_power"] = wait_state(config, "deallocated", False, cleanup_end)
                if operations["deallocate"] == "COMPLETED" and time.monotonic() < cleanup_end:
                    result["release"] = "CONFIRMED"
                    mark(3, "PASS")
                else:
                    mark(3, "FAIL", "RELEASE_NOT_CONFIRMED")
            except Exception as exc:
                if isinstance(exc, CliError):
                    result["final_power"] = exc.observed
                mark(3, "FAIL", reason_for(exc))
    # CLEAR is a runner-observed candidate only; issuer must verify job and artifact.
    if prechecks and "INTERNAL_ERROR" not in result["diagnostics"] and (
        operations["start"] == "NOT_ATTEMPTED" or (
            operations["start"] == "COMPLETED" and operations["probe"] != "UNKNOWN"
            and result["release"] == "CONFIRMED")):
        result["next_request"] = "CLEAR"
    if (all(p["status"] == "PASS" for p in result["phases"]) and result["verification"] == "PASS"
            and result["release"] == "CONFIRMED" and result["next_request"] == "CLEAR"):
        result["execution_status"] = "PASS"
    result["finished_at"] = utc_now()
    return result


def write_result(path, result):
    """Write bounded JSON through a same-directory temporary file and atomic replacement."""
    data = (json.dumps(result, ensure_ascii=True, allow_nan=False, indent=2) + "\n").encode("utf-8")
    if len(data) > 32768:
        raise ValueError("OUTPUT_ERROR")
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, prefix=".result-", delete=False) as stream:
            temporary = Path(stream.name)
            stream.write(data)
        os.replace(temporary, path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def write_summary(path, result):
    """Append the correlated, sanitized verification summary before publishing JSON."""
    lines = ["## Azure VM execution: " + result["request_id"], "",
             f"Verification: {result['verification']}; release: {result['release']}; next request: {result['next_request']}",
             "", "| Phase | Status | Reason |", "| --- | --- | --- |"]
    lines += [f"| {p['phase']} | {p['status']} | {p['reason']} |" for p in result["phases"]]
    if result["environment"] is not None:
        lines += ["", "| Environment | Value |", "| --- | --- |"]
        lines += [f"| {key} | {value} |" for key, value in result["environment"].items()]
    with path.open("a", encoding="utf-8") as stream:
        stream.write("\n".join(lines) + "\n")


def prerequisites(environ):
    """Read fixed preflight inputs; reject invalid or inaccessible prerequisites."""
    try:
        context = load_context(environ, load_json(Path(environ["GITHUB_EVENT_PATH"]), 16*1024*1024))
        start = float(environ["SCL_JOB_START"])
        if not math.isfinite(start) or start < 0 or start > time.monotonic():
            raise ValueError()
        summary = Path(environ["GITHUB_STEP_SUMMARY"])
        if not environ["GITHUB_STEP_SUMMARY"] or not summary.is_file() or not os.access(summary, os.W_OK):
            raise ValueError()
        with PROBE_PATH.open("rb") as source:
            source.read(1)
        return context, start, summary
    except (KeyError, ValueError, OSError, InputError):
        raise InputError("INVALID_CONTEXT") from None


def main(argv=None, environ=None):
    """Fixed preflight/run entry points; return contract exit code, no raw diagnostics."""
    argv = sys.argv[1:] if argv is None else argv
    environ = os.environ if environ is None else environ
    if argv not in (["preflight"], ["run"]):
        print("INVALID_CONTEXT", file=sys.stderr)
        return 2
    running = argv == ["run"]
    if running:
        try:
            RESULT_PATH.unlink(missing_ok=True)
        except OSError:
            print("OUTPUT_ERROR", file=sys.stderr)
            return 3
    try:
        request = load_request(REQUEST_PATH)
        context, job_start, summary = prerequisites(environ)
        config = load_config(environ)
        check_gate(context, request)
        if not running:
            if time.monotonic() >= job_start + 300:
                raise InputError("INVALID_CONTEXT")
            return 0
        result = execute(request, context, config, environ.get("PREFLIGHT_OUTCOME"),
                         environ.get("OIDC_OUTCOME"), job_start)
    except InputError as exc:
        print(reason_for(exc), file=sys.stderr)
        return 2
    except Exception:
        print("INTERNAL_ERROR", file=sys.stderr)
        return 3
    try:
        write_summary(summary, result)
        write_result(RESULT_PATH, result)
    except Exception:
        try:
            RESULT_PATH.unlink(missing_ok=True)
        except OSError:
            pass
        print("OUTPUT_ERROR", file=sys.stderr)
        return 3
    if "INTERNAL_ERROR" in result["diagnostics"]:
        return 3
    return 0 if result["execution_status"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
