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
COUNTS = {"A01":7,"A02":15,"A03":6,"A04":12,"A05":9,"A06":13,"A07":9,"A08":12,"A09":12,"A10":16,"A11":111,"A12":10,"A13":11,"A14":2,"A15":14,"A16":12,"A17":31,"A18":9,"A19":10,"A20":13,"A21":10,"A22":10,"A23":5}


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
    require(Counter(evidence_rows(log)) == Counter((n, "ok") for n in HARNESS),
            "fixture control result rows differ")
    require(f"{len(HARNESS)} passed; 0 failed; 0 ignored" in log, "fixture total mismatch")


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
    check_listing((evidence / "list.log").read_text(), expected + HARNESS)
    check_harness((evidence / "harness.log").read_text(),
                  int((evidence / "harness.exit").read_text()))
    check_blocked((evidence / "blocked.log").read_text(),
                  int((evidence / "blocked.exit").read_text()), expected)
    controls = gate_controls()
    results = [{"id": item["id"], "name": item["name"],
                "status": "BLOCKED", "reason": "PRODUCT_BINDING_UNAVAILABLE"}
               for item in index]
    summary = {"test_code_collection": "PASS", "fixture_controls": len(HARNESS),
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
