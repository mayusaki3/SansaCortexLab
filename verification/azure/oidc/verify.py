"""Read-only Azure OIDC verification, isolated from the LLM runtime.

The command-line entrypoint accepts only preflight or run. No supplied
request content can select a command, operation, subscription or VM.
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REQUEST_PATH = ROOT / "request.json"
RESULT_PATH = ROOT / "result.json"
REQUEST_ID = re.compile(r"AZ-04-H-[0-9]{3,}")
UUID_PATTERN = re.compile(r"[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}")
CONFIG_PATTERNS = {
    "AZURE_CLIENT_ID": UUID_PATTERN,
    "AZURE_TENANT_ID": UUID_PATTERN,
    "AZURE_SUBSCRIPTION_ID": UUID_PATTERN,
    "AZURE_RESOURCE_GROUP": re.compile(r"[A-Za-z0-9][A-Za-z0-9_.()-]{0,89}"),
    "AZURE_CPU_VM_NAME": re.compile(r"[A-Za-z0-9][A-Za-z0-9-]{0,63}"),
}
OPERATIONS = {
    "account": ("account", "show"),
    "vm": ("vm", "show"),
    "power": ("vm", "get-instance-view"),
}
TEST_IDS = tuple(f"AZ-04-H-A{i:02d}" for i in range(1, 14))


class InputValidationError(ValueError):
    """Input error whose message contains only fixed, non-sensitive diagnostics."""


def _unique_object(pairs):
    """Return a JSON object, rejecting duplicate keys instead of overwriting."""
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Duplicate JSON field")
        result[key] = value
    return result


def _reject_constant(_value):
    """Reject nonstandard numeric JSON constants (NaN and infinity)."""
    raise ValueError("Invalid JSON constant")


def load_request(path):
    """Read a UTF-8 request at path; return its validated two-field object.

    Raise a sanitized ValueError for unreadable or invalid requests.
    """
    try:
        request = json.loads(
            path.read_text(encoding="utf-8"),
            object_pairs_hook=_unique_object,
            parse_constant=_reject_constant,
        )
        if not isinstance(request, dict) or set(request) != {"schema_version", "request_id"}:
            raise ValueError("Invalid request fields")
        if type(request["schema_version"]) is not int or request["schema_version"] != 1:
            raise ValueError("Invalid schema version")
        if not isinstance(request["request_id"], str) or not REQUEST_ID.fullmatch(request["request_id"]):
            raise ValueError("Invalid request ID")
        return request
    except (OSError, ValueError):
        # Do not expose the path, payload or the parser's diagnostic text.
        raise InputValidationError("request.json: FAIL (invalid or missing request)") from None


def load_config(environ):
    """Extract and validate the five trusted environment settings.

    Return only the permitted keys; report all invalid settings using fixed
    field names and reasons, never values, lengths or fragments.
    """
    config = {}
    diagnostics = []
    for key, pattern in CONFIG_PATTERNS.items():
        value = environ.get(key, "")
        if value == "":
            diagnostics.append(f"{key}: FAIL (missing or empty)")
        elif not isinstance(value, str) or not pattern.fullmatch(value):
            # Only the static key and fixed format category may enter the log.
            reason = "invalid UUID format" if pattern is UUID_PATTERN else "invalid resource name format"
            diagnostics.append(f"{key}: FAIL ({reason})")
        else:
            config[key] = value
    if diagnostics:
        raise InputValidationError("\n".join(diagnostics))
    return config


def run_azure_cli(operation, config):
    """Execute a single allowlisted Azure read operation and return its JSON object.

    Invalid operations raise ValueError; CLI errors and invalid output are
    converted to RuntimeError without exposing raw stdout, stderr or tokens.
    """
    if operation not in OPERATIONS:
        raise ValueError("Operation not permitted")
    argv = ["az", *OPERATIONS[operation]]
    if operation != "account":
        argv += [
            "--resource-group", config["AZURE_RESOURCE_GROUP"],
            "--name", config["AZURE_CPU_VM_NAME"],
            "--subscription", config["AZURE_SUBSCRIPTION_ID"],
        ]
    argv += ["--output", "json", "--only-show-errors"]
    try:
        completed = subprocess.run(
            argv, shell=False, capture_output=True, text=True, timeout=30,
            check=False,
        )
        if completed.returncode != 0:
            raise RuntimeError("Azure read failed")
        payload = json.loads(
            completed.stdout, object_pairs_hook=_unique_object,
            parse_constant=_reject_constant,
        )
        if not isinstance(payload, dict):
            raise RuntimeError("Azure read failed")
        return payload
    except (OSError, ValueError, subprocess.SubprocessError):
        raise RuntimeError("Azure read failed") from None


def _get(payload, *keys):
    """Safely traverse an object; missing or non-object data yields None."""
    for key in keys:
        if not isinstance(payload, dict):
            return None
        payload = payload.get(key)
    return payload


def _row(number, actual):
    """Create a runtime row with no raw Azure value; None denotes a skipped test."""
    if actual is None:
        status = "SKIP"
    else:
        status = "PASS" if actual else "FAIL"
    return {
        "test_id": TEST_IDS[number - 1],
        "status": status,
        "expected": True,
        "actual": actual,
    }


def verify_account(account, config):
    """Return A02–A04: tenant, subscription and service-principal matches."""
    return [
        _row(2, _get(account, "tenantId") == config["AZURE_TENANT_ID"]),
        _row(3, _get(account, "id") == config["AZURE_SUBSCRIPTION_ID"]),
        _row(4, (
            _get(account, "user", "name") == config["AZURE_CLIENT_ID"]
            and _get(account, "user", "type") == "servicePrincipal"
        )),
    ]


def verify_vm(vm, config):
    """Return A06–A11: fixed VM identity, size, OS, image and provisioning checks."""
    return [
        _row(6, _get(vm, "name") == config["AZURE_CPU_VM_NAME"]),
        _row(7, _get(vm, "resourceGroup") == config["AZURE_RESOURCE_GROUP"]),
        _row(8, _get(vm, "hardwareProfile", "vmSize") == "Standard_B2ms"),
        _row(9, _get(vm, "storageProfile", "osDisk", "osType") == "Linux"),
        _row(10, all(
            _get(vm, "storageProfile", "imageReference", key) == value
            for key, value in {
                "publisher": "Canonical", "offer": "ubuntu-24_04-lts",
                "sku": "server", "version": "24.04.202612110",
            }.items()
        )),
        _row(11, _get(vm, "provisioningState") == "Succeeded"),
    ]


def verify_power_state(payload, test_id):
    """Return A12 or A13; exactly one valid deallocated power code is required."""
    statuses = _get(payload, "instanceView", "statuses")
    if not isinstance(statuses, list):
        return _row(test_id, False)
    power_codes = []
    for entry in statuses:
        code = _get(entry, "code")
        if not isinstance(code, str):
            return _row(test_id, False)
        if code.startswith("PowerState/"):
            power_codes.append(code)
    return _row(test_id, power_codes == ["PowerState/deallocated"])


def _read_power(config, number):
    """Read a power observation, converting operational failure to a FAIL row."""
    try:
        return verify_power_state(run_azure_cli("power", config), number)
    except RuntimeError:
        return _row(number, False)


def execute_verification(request, config, oidc_outcome):
    """Return 13 ordered runtime rows for an already validated request.

    Never access Azure after unsuccessful login or an unverified account.
    Always attempt the final power observation after a permitted VM read.
    """
    if oidc_outcome != "success":
        return [_row(1, False)] + [_row(n, None) for n in range(2, 14)]
    try:
        account = run_azure_cli("account", config)
    except RuntimeError:
        return [_row(1, False)] + [_row(n, None) for n in range(2, 14)]
    rows = [_row(1, True), *verify_account(account, config)]
    if any(row["status"] != "PASS" for row in rows):
        return rows + [_row(n, None) for n in range(5, 14)]
    initial = _read_power(config, 12)
    try:
        vm = run_azure_cli("vm", config)
    except RuntimeError:
        rows += [_row(5, False)] + [_row(n, None) for n in range(6, 12)]
    else:
        rows += [_row(5, True), *verify_vm(vm, config)]
    rows += [initial, _read_power(config, 13)]
    return rows


def build_result(request_id, rows):
    """Create an allowed-schema result; reject inconsistent or unsafe rows."""
    if [row["test_id"] for row in rows] != list(TEST_IDS):
        raise ValueError("Invalid result rows")
    for row in rows:
        if (
            set(row) != {"test_id", "status", "expected", "actual"}
            or row["status"] not in ("PASS", "FAIL", "SKIP")
            or row["expected"] is not True
            or (row["actual"] is not None and type(row["actual"]) is not bool)
        ):
            raise ValueError("Invalid result rows")
    counts = {status: sum(row["status"] == status for row in rows)
              for status in ("PASS", "FAIL", "SKIP")}
    return {
        "schema_version": 1,
        "request_id": request_id,
        "status": "PASS" if counts["PASS"] == len(TEST_IDS) else "FAIL",
        "summary": {
            "total": len(rows), "passed": counts["PASS"],
            "failed": counts["FAIL"], "skipped": counts["SKIP"],
        },
        "tests": rows,
    }


def write_result(path, result):
    """Write the structured verification result as UTF-8 JSON."""
    path.write_text(json.dumps(result, indent=2, ensure_ascii=True) + "\n", encoding="utf-8")


def write_summary(path, result):
    """Append a Markdown summary containing only the validated ID and fixed fields."""
    summary = result["summary"]
    lines = [
        "", f"## Azure OIDC verification: {result['request_id']}",
        f"Overall: **{result['status']}**", "",
        f"Total: {summary['total']} | PASS: {summary['passed']} | "
        f"FAIL: {summary['failed']} | SKIP: {summary['skipped']}", "",
        "| Test ID | Status |", "| --- | --- |",
    ]
    lines += [f"| {row['test_id']} | {row['status']} |" for row in result["tests"]]
    with path.open("a", encoding="utf-8") as stream:
        stream.write("\n".join(lines) + "\n")


def main(argv=None, environ=None):
    """Run preflight or verification and return 0, 1, 2 or 3.

    CLI arguments cannot override resource paths or commands. Input errors
    and unexpected failures emit fixed diagnostics only.
    """
    args = sys.argv[1:] if argv is None else argv
    env = os.environ if environ is None else environ
    if args not in (["preflight"], ["run"]):
        print("Invalid verification mode", file=sys.stderr)
        return 2
    try:
        if args == ["run"]:
            # A failed or invalid request must not publish a previous result.
            RESULT_PATH.unlink(missing_ok=True)
        try:
            request = load_request(REQUEST_PATH)
            config = load_config(env)
            if args == ["run"] and not env.get("GITHUB_STEP_SUMMARY"):
                raise InputValidationError("GITHUB_STEP_SUMMARY: FAIL (missing or empty)")
        except InputValidationError as error:
            # Trusted validation errors contain only fixed field names/reasons.
            print(error, file=sys.stderr)
            return 2
        except ValueError:
            # Do not print unexpected exception messages.
            print("Invalid verification input or configuration", file=sys.stderr)
            return 2
        if args == ["preflight"]:
            return 0
        rows = execute_verification(request, config, env.get("OIDC_OUTCOME", ""))
        result = build_result(request["request_id"], rows)
        write_summary(Path(env["GITHUB_STEP_SUMMARY"]), result)
        write_result(RESULT_PATH, result)
        print(f"Azure OIDC verification: {result['status']}")
        return 0 if result["status"] == "PASS" else 1
    except Exception:
        # No raw exception details or Azure credentials may reach workflow logs.
        print("Verification internal or output failure", file=sys.stderr)
        return 3


if __name__ == "__main__":
    sys.exit(main())
