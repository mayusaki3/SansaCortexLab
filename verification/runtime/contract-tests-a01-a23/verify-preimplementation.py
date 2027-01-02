#!/usr/bin/env python3
"""Verify RT-T03 discovery and intentionally blocked results, not Runtime PASS.

Arguments: case-index.json and evidence directory. Read actual cargo outputs;
reject missing, duplicate or unexpected cases and any failure other than the
explicit missing-production-binding marker. Exit nonzero on inconsistency.
"""
from collections import Counter
import json
from pathlib import Path
import re
import sys

MARKER = "RT_BINDING_UNAVAILABLE: product Runtime not implemented"
HARNESS = ["rt_t03_h01_identity_fixture","rt_t03_h02_host_fixture","rt_t03_h03_wire_fixture","rt_t03_h04_recipe_fixture","rt_t03_h05_proof_fixture","rt_t03_h06_timing_measure_fixture"]
# Independent reinforcement controls, distinct from the six historical fixtures.
REINFORCEMENT = [
    "rt_t03_h07_c16_02_full_proof",
    "rt_t03_h08_c01_01_early_ready",
    "rt_t03_h09_c01_02_early_report",
    "rt_t03_h10_c01_03_early_next",
    "rt_t03_h11_c16_03_next_after_report",
    "rt_t03_h12_c01_04_wrong_activity",
    "rt_t03_h13_c01_05_wrong_operation",
    "rt_t03_h14_c01_06_wrong_invocation",
    "rt_t03_h15_c01_07_wrong_scope",
    "rt_t03_h16_c01_08_wrong_report_cause",
    "rt_t03_h17_c01_09_wrong_original_cause",
    "rt_t03_h18_c01_10_inconsistent_operation_journal",
    "rt_t03_h19_c02_01_missing_socket_confirmation",
    "rt_t03_h20_c02_02_missing_reservation_confirmation",
    "rt_t03_h21_c02_03_socket_before_request",
    "rt_t03_h22_c02_04_reservation_before_request",
    "rt_t03_h23_c02_05_partial_before_grace",
    "rt_t03_h24_c02_06_unmatched_raw_proof",
    "rt_t03_h25_c02_07_late_without_restopping",
    "rt_t03_h26_c02_08_mistimed_proof",
    "rt_t03_h27_c02_09_foreign_raw_scope",
    "rt_t03_h28_c02_10_ambiguous_cgroup",
    "rt_t03_h29_c03_01_at_grace",
    "rt_t03_h30_c03_02_after_grace",
    "rt_t03_h31_c16_04_unknown_at_grace",
    "rt_t03_h32_c16_05_late_restop",
    "rt_t03_h33_c07_01_extra_key",
    "rt_t03_h34_c07_02_overwritten_key",
    "rt_t03_h35_c07_03_duplicate_key",
    "rt_t03_h36_c07_04_missing_key",
    "rt_t03_h37_c07_05_credentials",
    "rt_t03_h38_c07_06_proxy",
    "rt_t03_h39_c16_06_exact_environment",
    "rt_t03_h40_c08_01_model_generic_error",
    "rt_t03_h41_c08_02_ram_generic_error",
    "rt_t03_h42_c08_03_disk_generic_error",
    "rt_t03_h43_c08_04_manifest_wrong_error",
    "rt_t03_h44_c08_05_effect_despite_correct_error",
    "rt_t03_h45_c08_06_false_success",
    "rt_t03_h46_c16_07_exact_cause",
    "rt_t03_h47_c16_08_limited_cause",
    "rt_t03_h48_c01_11_early_report_time",
    "rt_t03_h49_c02_11_snapshot_before_completion",
    "rt_t03_h50_cleanup_valid",
    "rt_t03_h51_inflight_arrival",
    "rt_t03_h52_poststop_health",
    "rt_t03_h53_poststop_props",
    "rt_t03_h54_poststop_template",
    "rt_t03_h55_poststop_tokenize",
    "rt_t03_h56_poststop_completion",
    "rt_t03_h57_poststop_create",
    "rt_t03_h58_unjournaled_begin",
]
COUNTS = {"A01":7,"A02":15,"A03":6,"A04":12,"A05":9,"A06":15,"A07":9,"A08":12,"A09":12,"A10":17,"A11":111,"A12":10,"A13":11,"A14":2,"A15":14,"A16":12,"A17":31,"A18":9,"A19":10,"A20":13,"A21":10,"A22":10,"A23":5}


def require(ok, reason):
    """Raise on evidence mismatch; never silently treat failures as PASS."""
    if not ok:
        raise ValueError(reason)


def index_names(index):
    """Validate unique sequential IDs and runner names, return exact cases."""
    names = []
    counters = Counter()
    for item in index:
        family = item["family"]
        require(family in COUNTS, "unknown case family")
        counters[family] += 1
        number = counters[family]
        require(item["id"] == f"RT-{family}-{number:03d}", "case ID mismatch")
        require(re.fullmatch(rf"rt_{family.lower()}_{number:03d}_[a-z0-9_]+",
                             item["name"]), "case name mismatch")
        names.append(item["name"])
    require(dict(counters) == COUNTS and len(set(names)) == len(names),
            "family counts or duplicates differ")
    return names


def evidence_rows(log):
    """Read actual libtest result rows (distinct from the failure summary)."""
    return re.findall(r"^test (rt_[a-z0-9_]+) \.\.\. (ok|FAILED|ignored)$",
                      log, re.MULTILINE)


def check_listing(log, expected):
    """Assert exact discovery; reject missing/unexpected/duplicate tests."""
    names = re.findall(r"^([a-z0-9_:]+): test$", log, re.MULTILINE)
    require(Counter(names) == Counter(expected), "discovered test list differs")
    require(f"{len(expected)} tests, 0 benchmarks" in log, "listing total differs")


def check_harness(log, exit_code):
    """Harness controls alone must execute and pass. Not a product test."""
    require(exit_code == 0, "fixture controls exited nonzero")
    expected = HARNESS + REINFORCEMENT
    require(Counter(evidence_rows(log)) == Counter((n, "ok") for n in expected),
            "fixture control result rows differ")
    require(f"{len(expected)} passed; 0 failed; 0 ignored" in log, "fixture/control total mismatch")


def check_blocked(log, exit_code, expected):
    """Each numbered product test must independently stop on missing binding."""
    require(exit_code == 101, f"unexpected cargo test exit {exit_code}")
    require(Counter(evidence_rows(log)) == Counter((n, "FAILED") for n in expected),
            "blocked test result rows differ")
    require(f"0 passed; {len(expected)} failed; 0 ignored" in log,
            "blocked test count mismatch")
    # Cargo/libtest emits one failure section per test. The marker must be
    # contained in that test's own panic output, not merely somewhere in log.
    sections = re.split(r"^---- (rt_[a-z0-9_]+) stdout ----\s*$", log,
                        flags=re.MULTILINE)
    found = {}
    for k in range(1, len(sections), 2):
        name, content = sections[k], sections[k + 1]
        require(name not in found, f"duplicate panic section {name}")
        # Truncate final failure-name summary before checking panic.
        details = content.split("\nfailures:\n", 1)[0]
        require(details.count(MARKER) == 1 and "panicked at" in details,
                f"non-binding failure for {name}")
        found[name] = True
    require(set(found) == set(expected), "panic sections differ")


def gate_controls():
    """RT-T03-06: verify that superficially failed logs do not pass the gate."""
    name = "rt_a01_001_control"
    valid = (f"test {name} ... FAILED\n\n---- {name} stdout ----\n"
             f"thread '{name}' panicked at tests/target.rs:1:1:\n"
             f"{MARKER}\n\nfailures:\n    {name}\n"
             "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured\n")
    check_blocked(valid, 101, [name])
    invalid = [
        (valid.replace(MARKER, "assertion failed"), 101),
        (valid.replace("... FAILED", "... ok"), 101),
        (valid.replace(f"test {name} ... FAILED\n", ""), 101),
        (valid.replace(MARKER, MARKER + "\n" + MARKER), 101),
        (valid, 0),
        (valid.replace("1 failed", "2 failed"), 101),
    ]
    for log, status in invalid:
        try:
            check_blocked(log, status, [name])
        except ValueError:
            continue
        raise ValueError("gate accepted intentionally invalid evidence")
    return 1 + len(invalid)


def main():
    """Verify evidence and write a summary plus per-test BLOCKED disposition."""
    index_path, evidence = map(Path, sys.argv[1:])
    index = json.loads(index_path.read_text())
    expected = index_names(index)
    check_listing((evidence / "list.log").read_text(), expected + HARNESS + REINFORCEMENT)
    check_harness((evidence / "harness.log").read_text(),
                  int((evidence / "harness.exit").read_text()))
    check_blocked((evidence / "blocked.log").read_text(),
                  int((evidence / "blocked.exit").read_text()), expected)
    controls = gate_controls()
    results = [{"id": item["id"], "name": item["name"],
                "status": "BLOCKED", "reason": "PRODUCT_BINDING_UNAVAILABLE"}
               for item in index]
    summary = {"test_code_collection": "PASS", "fixture_controls": len(HARNESS),
               "reinforcement_controls": len(REINFORCEMENT),
               "gate_controls": controls, "product_tests": len(expected),
               "product_pass": 0, "product_blocked": len(expected),
               "product_assertions_run": 0, "product_coverage": None,
               "family_cases": COUNTS}
    (evidence / "case-results.json").write_text(json.dumps(results, indent=2) + "\n")
    (evidence / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))
    print("RT-T03-04/05/06 PASS: collection, fixture, blocked-evidence gate only")


if __name__ == "__main__":
    main()
