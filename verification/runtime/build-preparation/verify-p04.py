#!/usr/bin/env python3
"""RT-P04: validate the calibration export and separate failure from invalid measurement.

gate: 0 = all four measured metrics covered; 1 = valid measurement, uncovered;
      2 = invalid/missing measurement. compare: validate both known fixture cases.
This is a preparation-only gate, not the future generic product coverage gate.
"""
import copy
import json
import re
import subprocess
import sys
from pathlib import Path

METRICS = ("lines", "regions", "functions", "branches")
NAMES = ("calibration_tests::rt_p04_case_01_true",
         "calibration_tests::rt_p04_case_02_false")


def require(condition, detail):
    """Reject incompatible formats, missing data, or impossible counts."""
    if not condition:
        raise ValueError(detail)


def metric(summary, name):
    """Return integer count, covered, uncovered and the reported percentage."""
    item = summary[name]
    count, covered, percent = item["count"], item["covered"], item["percent"]
    require(type(count) is int and type(covered) is int and count > 0
            and 0 <= covered <= count, f"invalid {name} denominator/count")
    require(type(percent) in (float, int)
            and abs(percent - 100 * covered / count) < 0.01,
            f"inconsistent {name} percentage")
    if "notcovered" in item:
        require(item["notcovered"] == count - covered, f"inconsistent {name} uncovered")
    return {"count": count, "covered": covered, "uncovered": count - covered,
            "percent": percent}


def analyze(report, fixture):
    """Validate one exact fixture source and the known two branch directions."""
    source = (fixture / "src/lib.rs").resolve()
    manifest = (fixture / "Cargo.toml").resolve()
    require(report["type"] == "llvm.coverage.json.export", "unexpected JSON type")
    require(isinstance(report["version"], str) and bool(report["version"]), "missing schema version")
    tool = report["cargo_llvm_cov"]
    require(tool["version"] == "0.9.1" and Path(tool["manifest_path"]).resolve() == manifest,
            "tool or manifest mismatch")
    data = report["data"]
    require(len(data) == 1, "expected exactly one LLVM data entry")
    files = data[0]["files"]
    require(len(files) == 1 and Path(files[0]["filename"]).resolve() == source,
            "measured source set mismatch")
    f = files[0]
    measures = {name: metric(f["summary"], name) for name in METRICS}
    require(measures == {name: metric(data[0]["totals"], name) for name in METRICS},
            "file/total mismatch")
    require(measures["functions"]["count"] == 1, "expected one measured function")
    require(measures["branches"]["count"] == 2, "expected two branch directions")
    branches = f["branches"]
    require(len(branches) == 1 and len(branches[0]) >= 6, "missing/extra branch mapping")
    branch = branches[0]
    line = next(i for i, text in enumerate(source.read_text(encoding="utf-8").splitlines(), 1)
                if text.strip() == "if direction {")
    require(branch[0] == line and branch[2] == line, "branch not mapped to condition")
    counts = branch[4:6]
    require(all(type(n) is int and n >= 0 for n in counts), "invalid branch execution counters")
    require(sum(n > 0 for n in counts) == measures["branches"]["covered"],
            "branch counters/summary disagree")
    passed = all(item["uncovered"] == 0 for item in measures.values())
    return {"schema": report["version"], "tool": tool["version"],
            "source": "src/lib.rs", "metrics": measures,
            "branch_location": branch[:4], "branch_direction_counts": counts,
            "gate": "PASS" if passed else "FAIL"}


def read_json(path):
    """Load a UTF-8 JSON report; malformed input raises an error."""
    return json.loads(path.read_text(encoding="utf-8"))


def verify_tests(log_path, names):
    """Ensure exact tests executed successfully; no ignored/failed tests."""
    log = log_path.read_text(encoding="utf-8")
    actual = re.findall(r"^test (calibration_tests::rt_p04_case_\w+) \.\.\. ok$", log, re.M)
    require(sorted(actual) == sorted(names), f"{log_path.name}: unexpected executed tests")
    require(re.search(rf"test result: ok\. {len(names)} passed; 0 failed; 0 ignored; 0 measured;",
                      log), f"{log_path.name}: unsuccessful test result")


def compare(evidence, work):
    """Verify independent runs, four bad-input controls, and record machine-readable evidence."""
    results = {}
    for label, names in (("partial", NAMES[:1]), ("full", NAMES)):
        fixture = work / label
        report = read_json(evidence / f"{label}.json")
        result = analyze(report, fixture)
        verify_tests(evidence / f"stable-{label}.log", names)
        verify_tests(evidence / f"nightly-{label}.log", names)
        require((evidence / f"{label}-report.txt").stat().st_size > 0, "missing text report")
        require((evidence / f"{label}-html/html/index.html").stat().st_size > 0, "missing HTML report")
        results[label] = result
    a, b = results["partial"], results["full"]
    require(a["gate"] == "FAIL" and sorted(a["branch_direction_counts"]) == [0, 1],
            "partial arm was not detected")
    require(a["metrics"]["lines"]["uncovered"] > 0 and a["metrics"]["regions"]["uncovered"] > 0,
            "partial arm missing line/region not detected")
    require(b["gate"] == "PASS" and b["branch_direction_counts"] == [1, 1],
            "full arms did not cover both directions")
    require(a["branch_location"] == b["branch_location"], "branch mapping changed between runs")
    require(all(a["metrics"][name]["count"] == b["metrics"][name]["count"] for name in METRICS),
            "coverage denominators changed")
    require(a["schema"] == b["schema"], "schema changed between runs")

    # Exercise the actual CLI exit contract on four mutations of the positive report.
    base = read_json(evidence / "full.json")
    controls = {}
    for label in ("zero-denominator", "missing-branches", "missing-file", "total-mismatch"):
        bad = copy.deepcopy(base)
        d = bad["data"][0]
        if label == "zero-denominator":
            for summary in (d["totals"], d["files"][0]["summary"]):
                summary["branches"] = {"count": 0, "covered": 0, "notcovered": 0, "percent": 0}
        elif label == "missing-branches":
            del d["files"][0]["branches"]
        elif label == "missing-file":
            d["files"].clear()
        else:
            d["totals"]["lines"]["count"] += 1
        path = evidence / f"control-{label}.json"
        path.write_text(json.dumps(bad, ensure_ascii=False) + "\n", encoding="utf-8")
        run = subprocess.run([sys.executable, str(Path(__file__).resolve()), "gate", str(path),
                              str(work / "full")], capture_output=True, text=True, check=False)
        require(run.returncode == 2, f"{label}: expected invalid exit 2, got {run.returncode}")
        controls[label] = {"exit": run.returncode, "stderr": run.stderr.strip()}
    results["invalid_controls"] = controls
    (evidence / "calibration-summary.json").write_text(
        json.dumps(results, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("RT-P04-06 PASS: all four invalid-measurement controls exit 2")
    print("RT-P04-07 PASS: same names, denominators, branch location and report formats")


def main():
    """Run the numbered gate or pair verifier; distinguish invalid measurement."""
    try:
        if len(sys.argv) == 4 and sys.argv[1] == "gate":
            result = analyze(read_json(Path(sys.argv[2])), Path(sys.argv[3]))
            print(json.dumps(result, indent=2))
            return 0 if result["gate"] == "PASS" else 1
        if len(sys.argv) == 4 and sys.argv[1] == "compare":
            compare(Path(sys.argv[2]), Path(sys.argv[3]))
            return 0
        raise ValueError("usage: verify-p04.py gate REPORT FIXTURE | compare EVIDENCE WORK")
    except (OSError, ValueError, KeyError, TypeError, IndexError, StopIteration) as exc:
        print(f"INVALID MEASUREMENT: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
