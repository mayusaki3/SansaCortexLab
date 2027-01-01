#!/usr/bin/env python3
"""Verify RT-T02 discovery and intentionally blocked results, not Runtime PASS.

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
HARNESS = ["rt_t02_h01_router_fixture","rt_t02_h02_cycle_fixture","rt_t02_h03_response_fixture","rt_t02_h04_scenario_fixture","rt_t02_h05_clock_fixture","rt_t02_h06_alternate_fixture"]
# Separate reinforcement controls from the historical six fixture controls.
REINFORCEMENT = [
    "rt_t02_h07_c16_01_valid_registration",
    "rt_t02_h08_c04_01_wrong_execution",
    "rt_t02_h09_c04_02_wrong_activity",
    "rt_t02_h10_c04_03_wrong_artifact_id",
    "rt_t02_h11_c04_04_wrong_request",
    "rt_t02_h12_c04_05_wrong_creator",
    "rt_t02_h13_c04_06_wrong_kind",
    "rt_t02_h14_c04_07_wrong_text",
    "rt_t02_h15_c04_08_wrong_target",
    "rt_t02_h16_c06_01_lost_g",
    "rt_t02_h17_c06_02_changed_g",
    "rt_t02_h18_c06_03_reregistered_g",
    "rt_t02_h19_c06_04_b_delivered",
    "rt_t02_h20_c06_05_late_registration",
    "rt_t02_h21_c06_06_missing_acceptance",
    "rt_t02_h22_c06_07_early_registration",
    "rt_t02_h23_c06_08_missing_snapshot",
    "rt_t02_h24_c06_09_wrong_accept_operation",
    "rt_t02_h25_c06_10_mutation",
    "rt_t02_h26_c06_11_removal",
    "rt_t02_h27_c06_12_b_accepted",
    "rt_t02_h28_c06_13_b_not_skipped",
    "rt_t02_h29_c06_14_duplicate_id_event",
]
COUNTS = {"U09":19,"U10":10,"U11":10,"U12":10,"U13":14,"U14":4,"U15":8,"U16":4,"U17":1,"U18":2,"U19":31,"U20":11,"U21":38,"U22":17,"U23":10,"U24":3,"U25":16,"U26":5,"U27":5}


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
    controls = HARNESS + REINFORCEMENT
    require(Counter(evidence_rows(log)) == Counter((n, "ok") for n in controls),
            "fixture control result rows differ")
    require(f"{len(controls)} passed; 0 failed; 0 ignored" in log, "fixture/control total mismatch")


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
    """RT-T02-06: verify that superficially failed logs do not pass the gate."""
    name = "rt_u09_001_control"
    valid = (f"test {name} ... FAILED\n\n---- {name} stdout ----\n"
             f"thread '{name}' panicked at tests/support/target.rs:1:1:\n"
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
    print("RT-T02-04/05/06 PASS: collection, fixture, blocked-evidence gate only")


if __name__ == "__main__":
    main()
