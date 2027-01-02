#!/usr/bin/env python3
"""Verify RT-T04 discovery and intentionally blocked results, not Runtime PASS.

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
HARNESS = ["rt_t04_h01_activity_fixture","rt_t04_h02_unix_get_fixture","rt_t04_h03_unix_split_fixture","rt_t04_h04_extra_request_fixture","rt_t04_h05_body_fixture","rt_t04_h06_interruption_fixture"]
REINFORCEMENT = ['rt_t04_h07_release_valid', 'rt_t04_h08_release_ready_before_proof', 'rt_t04_h09_release_socket_missing', 'rt_t04_h10_release_reservation_missing', 'rt_t04_h11_release_equal_deadline', 'rt_t04_h12_release_after_deadline', 'rt_t04_h13_release_late_stop_missing', 'rt_t04_h14_release_foreign_owner', 'rt_t04_h15_release_next_early', 'rt_t04_h16_release_live_child', 'rt_t04_h17_release_original_cause', 'rt_t04_h18_g_valid', 'rt_t04_h19_g_wrong_activity', 'rt_t04_h20_g_wrong_creator', 'rt_t04_h21_g_wrong_text', 'rt_t04_h22_g_lost', 'rt_t04_h23_g_re_registered', 'rt_t04_h24_g_replaced', 'rt_t04_h25_duplicate_valid', 'rt_t04_h26_duplicate_not_delivered', 'rt_t04_h27_duplicate_accepted', 'rt_t04_h28_duplicate_budget_changed', 'rt_t04_h29_response_wrong_expert_only', 'rt_t04_h30_response_unmutated', 'rt_t04_h31_outer_bound', 'rt_t04_h32_os_valid', 'rt_t04_h33_os_deadline_shifted', 'rt_t04_h34_os_pid_reused', 'rt_t04_h35_os_invocation_changed', 'rt_t04_h36_os_scope_changed', 'rt_t04_h37_duplicate_parent_woken_twice', 'rt_t04_h38_a_failure_b_delivered', 'rt_t04_h39_a_failure_b_budget', 'rt_t04_h40_wrong_cause_generic', 'rt_t04_h41_scheduled_before', 'rt_t04_h42_scheduled_equal', 'rt_t04_h43_scheduled_after', 'rt_t04_h44_no_complete', 'rt_t04_h45_early_extra_proof', 'rt_t04_h46_scheduled_proof_missing', 'rt_t04_h47_unexpected_complete', 'rt_t04_h48_no_supervision_fault', 'rt_t04_h49_wrong_communication_fault', 'rt_t04_h50_owner_not_missing', 'rt_t04_h51_events_not_missing', 'rt_t04_h52_child_not_missing', 'rt_t04_h53_ack_not_observed', 'rt_t04_h54_proof_payload_mismatch', 'rt_t04_h55_accept_before_stimulus', 'rt_t04_h56_late_changes_report', 'rt_t04_h57_a_failure_confirmed', 'rt_t04_h58_a_failure_unknown', 'rt_t04_h59_root_sender', 'rt_t04_h60_root_recipient', 'rt_t04_h61_root_kind', 'rt_t04_h62_root_target', 'rt_t04_h63_root_parent', 'rt_t04_h64_root_deadline', 'rt_t04_h65_root_ref', 'rt_t04_h66_extra_acceptance', 'rt_t04_h67_b_call_event', 'rt_t04_h68_b_infer_event', 'rt_t04_h69_unaccepted_g', 'rt_t04_h70_infer_order', 'rt_t04_h71_release_owner_missing', 'rt_t04_h72_release_trace_missing', 'rt_t04_h73_release_evidence_mismatch', 'rt_t04_h74_unknown_next_begin', 'rt_t04_h75_report_trace_mismatch', 'rt_t04_h76_stop_trace_mismatch', 'rt_t04_h77_edit_before_allocation', 'rt_t04_h78_edit_allocated_candidate', 'rt_t04_h79_report_permuted', 'rt_t04_h80_r2_sender', 'rt_t04_h81_r2_recipient', 'rt_t04_h82_r2_target', 'rt_t04_h83_r2_parent', 'rt_t04_h84_r2_id', 'rt_t04_h85_r2_extra_accept', 'rt_t04_h86_unexpected_candidate', 'rt_t04_h87_candidate_mismatch', 'rt_t04_h88_report_duplicate', 'rt_t04_h89_journal_reordered', 'rt_t04_h90_normal_os_observation', 'rt_t04_h91_abnormal_os_observation', 'rt_t04_h92_child_interim_valid', 'rt_t04_h93_normal_as_abnormal', 'rt_t04_h94_interim_child_identity', 'rt_t04_h95_interim_missing', 'rt_t04_h96_interim_child_dead', 'rt_t04_h97_interim_after_release', 'rt_t04_h98_abnormal_not_delivered', 'rt_t04_h99_declared_oversize_early', 'rt_t04_h100_stream_oversize_valid', 'rt_t04_h101_stream_exact_limit', 'rt_t04_h102_stream_header_only', 'rt_t04_h103_stream_write_only', 'rt_t04_h104_stream_wrong_reason', 'rt_t04_h105_stream_retention_over', 'rt_t04_h106_stream_declared_added', 'rt_t04_h107_stream_payload_mismatch', 'rt_t04_h108_delivery_two_valid', 'rt_t04_h109_delivery_equal_clock', 'rt_t04_h110_delivery_root_only', 'rt_t04_h111_delivery_not_started', 'rt_t04_h112_delivery_before_release', 'rt_t04_h113_delivery_before_trace_complete', 'rt_t04_h114_delivery_after_accept', 'rt_t04_h115_delivery_missing', 'rt_t04_h116_delivery_extra_or_foreign', 'rt_t04_h117_delivery_payload_mismatch', 'rt_t04_h118_delivery_invalid_cursor', 'rt_t04_h119_delivery_forbidden_child', 'rt_t04_h120_os_mode_counts_valid', 'rt_t04_h121_os_normal_abnormal_single', 'rt_t04_h122_os_normal_abnormal_duplicate', 'rt_t04_h123_os_child_abnormal_forbidden', 'rt_t04_h124_os_parent_abnormal_duplicate', 'rt_t04_h125_os_interim_forbidden', 'rt_t04_h126_os_interim_duplicate', 'rt_t04_h127_os_common_cardinality', 'rt_t04_h128_wire_journal_five_valid', 'rt_t04_h129_wire_journal_status_valid', 'rt_t04_h130_wire_journal_close_valid', 'rt_t04_h131_wire_journal_timeout_valid', 'rt_t04_h132_wire_journal_foreign', 'rt_t04_h133_wire_journal_duplicate', 'rt_t04_h134_wire_journal_missing', 'rt_t04_h135_wire_journal_reordered', 'rt_t04_h136_wire_journal_wrong_end', 'rt_t04_h137_wire_journal_false_receipt', 'rt_t04_h138_wire_journal_status_mismatch', 'rt_t04_h139_wire_journal_framing_valid', 'rt_t04_h140_wire_journal_framing_invalid']
COUNTS = {"I01":6,"I02":26,"I03":19,"I04":6,"I05":12,"I06":5}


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
    require(Counter(evidence_rows(log)) == Counter((n, "ok") for n in HARNESS + REINFORCEMENT),
            "fixture control result rows differ")
    require(f"{len(HARNESS)+len(REINFORCEMENT)} passed; 0 failed; 0 ignored" in log, "fixture total mismatch")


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
    """RT-T04-06: verify that superficially failed logs do not pass the gate."""
    name = "rt_i01_001_control"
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
    print("RT-T04-04/05/06 PASS: collection, fixture, blocked-evidence gate only")


if __name__ == "__main__":
    main()
