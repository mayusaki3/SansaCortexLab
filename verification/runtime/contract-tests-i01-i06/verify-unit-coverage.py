#!/usr/bin/env python3
"""RT-I06 future product evidence gate, plus preparation-only controls.

Usage: gate SCOPE SOURCE_ROOT EVIDENCE (exit 0 all measured metrics covered,
1 valid but below 100%, 2 invalid/incomplete evidence). Source inventory is
reviewed separately; it must not be derived from the coverage report.
controls P04_FULL P04_PARTIAL OUTPUT validates the same analyzer using the
recorded P04 calibration, NOT product coverage.
"""
from collections import Counter
from pathlib import Path, PurePosixPath
import copy
import hashlib
import json
import math
import re
import sys
import tempfile

METRICS = ("lines", "regions", "functions", "branches")
TOOL = "0.9.1"
SCHEMA = "3.1.0"
STABLE = "1.101.0"
NIGHTLY = "nightly-2026-12-07"
STABLE_COMMIT = "4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25"
NIGHTLY_COMMIT = "d25cb07212941b71917f49611ea55e2472ac2f40"
LLVM = "23.1.7-rust-1.102.0-nightly"
COV_BINARY_SHA = "d8334c0e109a983ea8ecc25b6146cfebbd295a9a71b4f8027e20a68fa2f1dcd4"


def require(ok, why):
    """Make missing evidence a distinct error, never a pass."""
    if not ok:
        raise ValueError(why)


def unique_pairs(pairs):
    """Reject duplicate JSON object keys in the measurement evidence."""
    out = {}
    for key, value in pairs:
        require(key not in out, "duplicate JSON key")
        out[key] = value
    return out


def read_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8"),
                      object_pairs_hook=unique_pairs,
                      parse_constant=lambda _: (_ for _ in ()).throw(ValueError("nonfinite JSON")))


def digest(path):
    """Incremental file hash; no unbounded read of a source file."""
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for block in iter(lambda: f.read(65536), b""):
            h.update(block)
    return h.hexdigest()


def relative(value):
    """Canonical repository-relative source name; no path traversal."""
    require(isinstance(value, str) and value and "\\" not in value, "invalid path")
    p = PurePosixPath(value)
    require(not p.is_absolute() and value == p.as_posix()
            and all(part not in ("..", ".") for part in p.parts), "invalid relative path")
    return p


def metric(summary, name):
    """Require positive integer denominator; report zero is unresolved."""
    v = summary[name]
    count, covered, pct = v["count"], v["covered"], v["percent"]
    require(type(count) is int and type(covered) is int and count > 0
            and 0 <= covered <= count, f"{name}: invalid denominator or count")
    require(type(pct) in (int, float) and math.isfinite(pct)
            and abs(pct - 100 * covered / count) < 0.01, f"{name}: bad percent")
    if "notcovered" in v:
        require(type(v["notcovered"]) is int and v["notcovered"] == count - covered,
                f"{name}: bad uncovered")
    return {"count": count, "covered": covered, "uncovered": count - covered}


def analyze(report, remote_root, manifest, files):
    """Check exact file set, each metric and branch directions, and totals.

    This strict initial analyzer rejects zero denominators and unsupported
    LLVM branch mappings. Such files need explicit later review, not silent
    removal. It does not establish coverage of decisions LLVM never mapped.
    """
    root = PurePosixPath(remote_root)
    require(root.is_absolute() and ".." not in root.parts, "run source root not absolute")
    require(report["type"] == "llvm.coverage.json.export" and report["version"] == SCHEMA,
            "LLVM export schema mismatch")
    tool = report["cargo_llvm_cov"]
    require(tool["version"] == TOOL and PurePosixPath(tool["manifest_path"]) == root / relative(manifest),
            "coverage tool/manifest mismatch")
    require(len(report["data"]) == 1, "unexpected LLVM data set count")
    data = report["data"][0]
    measured = {}
    expected = set(files)
    require(len(expected) == len(files) and bool(expected), "empty/duplicate expected source set")
    for f in data["files"]:
        filename = PurePosixPath(f["filename"])
        require(filename.is_absolute() and ".." not in filename.parts, "noncanonical measured path")
        name = filename.relative_to(root).as_posix()
        require(name in expected and name not in measured, f"unexpected/duplicate source {name}")
        metrics = {k: metric(f["summary"], k) for k in METRICS}
        require(isinstance(f["segments"], list) and bool(f["segments"]), f"{name}: no segment map")
        branches = f["branches"]
        require(isinstance(branches, list) and len(branches) * 2 == metrics["branches"]["count"],
                f"{name}: branch map/denominator differ")
        locations = []
        for b in branches:
            require(isinstance(b, list) and len(b) >= 6
                    and all(type(n) is int and n > 0 for n in b[:4])
                    and all(type(n) is int and n >= 0 for n in b[4:6]),
                    f"{name}: malformed branch mapping")
            require(tuple(b[:2]) <= tuple(b[2:4]), f"{name}: invalid branch location")
            locations.append({"span": b[:4], "directions": b[4:6]})
        require(sum(n > 0 for b in branches for n in b[4:6]) == metrics["branches"]["covered"],
                f"{name}: raw branch counts differ from summary")
        measured[name] = {"metrics": metrics, "branches": locations}
    require(set(measured) == expected, "missing product source")
    totals = {k: metric(data["totals"], k) for k in METRICS}
    for k in METRICS:
        require(all(totals[k][v] == sum(f["metrics"][k][v] for f in measured.values())
                    for v in ("count", "covered", "uncovered")), f"{k}: total mismatch")
    result = "PASS" if all(v["uncovered"] == 0 for f in measured.values()
                           for v in f["metrics"].values()) else "FAIL"
    return {"result": result, "schema": SCHEMA, "tool": TOOL, "files": measured, "totals": totals}


def baseline_names():
    """Read prior exact numbered indexes; products may add reviewed cases."""
    root = Path(__file__).resolve().parent.parent
    names = []
    for folder, count in (("contract-tests", 142), ("contract-tests-u09-u27", 218),
                          ("contract-tests-a01-a23", 360)):
        index = read_json(root / folder / "case-index.json")
        require(len(index) == count, f"{folder}: approved index count mismatch")
        names.extend(row["name"] for row in index)
    require(len(set(names)) == 720 and all(re.fullmatch(r"rt_[ua][0-9]{2}_[0-9]{3}_[a-z0-9_]+", n)
                for n in names), "approved index mismatch")
    return set(names)


def verify_runs(scope, stable, nightly, stable_log, nightly_log):
    """Check stable and instrumented actual libtest rows, not claimed totals."""
    names = scope["unit_cases"]
    require(isinstance(names, list) and len(names) == len(set(names)) and bool(names),
            "empty/duplicate approved test selection")
    require(all(isinstance(n, str) and re.fullmatch(r"[a-zA-Z0-9_:]+", n) for n in names),
            "test identity format")
    require(baseline_names() <= {n.rsplit("::", 1)[-1] for n in names},
            "approved baseline omitted")
    require(len({n.rsplit("::",1)[-1] for n in names}) == len(names),
            "ambiguous test identity")
    for record, toolchain, commit, log in ((stable, STABLE, STABLE_COMMIT, stable_log),
                                    (nightly, NIGHTLY, NIGHTLY_COMMIT, nightly_log)):
        for key in ("commit", "target", "features", "lock_sha256", "sources"):
            require(record[key] == scope[key], f"run input mismatch: {key}")
        require(record["toolchain"] == toolchain and record["rustc_commit"] == commit,
                "fixed compiler mismatch")
        require(record["exit_code"] == 0 and record["mode"] == "unit-only",
                "test run not successful/unit-only")
        rows = re.findall(r"^test ([a-zA-Z0-9_:]+) \.\.\. (ok|FAILED|ignored)$", log, re.M)
        require(Counter(rows) == Counter((n, "ok") for n in names),
                "actual executed unit test set differs")
        summaries = re.findall(r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured;", log, re.M)
        require(bool(summaries) and all(r[0]=="ok" and r[2:]==("0","0","0") for r in summaries)
                and sum(int(r[1]) for r in summaries) == len(names), "libtest summaries differ")
    require(nightly["coverage_tool"] == TOOL and nightly["coverage_binary_sha256"] == COV_BINARY_SHA
            and nightly["llvm"] == LLVM and nightly["branch"] is True, "instrumentation identity mismatch")


def verify_sources(scope, root):
    """The approved inventory must match an independently scoped source root.

    Source roots and excluded test files must be explicitly reviewed before
    using the gate. Every .rs under those roots is either inventoried or an
    explicitly identified test file; all declared hashes are rechecked.
    """
    root = Path(root).resolve()
    sources = scope["sources"]
    require(isinstance(sources, dict) and bool(sources), "no product inventory")
    discovered = set()
    for folder in scope["source_roots"]:
        f = root / relative(folder)
        require(f.is_dir() and not f.is_symlink() and f.resolve().is_relative_to(root), "invalid source root")
        for p in f.rglob("*.rs"):
            require(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root), "untrusted source")
            discovered.add(p.relative_to(root).as_posix())
    excluded = scope["excluded_test_sources"]
    require(isinstance(excluded, list) and len(excluded) == len(set(excluded))
            and set(excluded) <= discovered and not set(excluded) & set(sources), "invalid test exclusions")
    require(set(sources) == discovered - set(excluded), "inventory differs from source tree")
    for name, sha in sources.items():
        file = root / relative(name)
        require(file.is_file() and digest(file) == sha, f"source hash mismatch: {name}")
    lock = root / relative(scope["lock"])
    require(lock.is_file() and digest(lock) == scope["lock_sha256"], "lock mismatch")
    require((root / relative(scope["manifest"])).is_file(), "manifest missing")


def gate(scope, source_root, evidence):
    """Use actual product source, unit run logs, raw coverage and reports."""
    verify_sources(scope, source_root)
    stable = read_json(evidence / "stable-identity.json")
    nightly = read_json(evidence / "nightly-identity.json")
    verify_runs(scope, stable, nightly, (evidence / "stable.log").read_text(),
                (evidence / "nightly.log").read_text())
    for name in ("coverage.json", "coverage.txt", "html/index.html"):
        require((evidence / name).is_file() and (evidence / name).stat().st_size > 0,
                f"missing report: {name}")
    result = analyze(read_json(evidence / "coverage.json"), nightly["source_root"],
                     scope["manifest"], list(scope["sources"]))
    # A 100% mapped result does not prove LLVM mapped every decision. This
    # explicit unresolved list comes from a separate source review, not LLVM.
    require(scope["unmeasured_source_review_complete"] is True
            and scope["unmeasured_locations"] == [], "unresolved source/decision coverage review")
    return result


def controls(full_path, partial_path):
    """Controls using actual P04 artifact JSON plus intentional mutations."""
    full, partial = read_json(full_path), read_json(partial_path)
    def check(report):
        root = str(PurePosixPath(report["cargo_llvm_cov"]["manifest_path"]).parent)
        return analyze(report, root, "Cargo.toml", ["src/lib.rs"])
    results = {}
    for label, report, expected in (("RT-T04-C01_full_p04",full,"PASS"),
                                     ("RT-T04-C02_partial_p04",partial,"FAIL")):
        actual = check(report)
        require(actual["result"] == expected, label)
        results[label] = actual["result"]
    mutants = []
    def mutant(label, edit):
        bad = copy.deepcopy(full)
        edit(bad["data"][0]);mutants.append((label,bad))
    mutant("RT-T04-C03_missing_file",lambda d:d["files"].clear())
    mutant("RT-T04-C04_duplicate_file",lambda d:d["files"].append(copy.deepcopy(d["files"][0])))
    mutant("RT-T04-C05_zero_branch",lambda d:d["files"][0]["summary"]["branches"].update(count=0,covered=0,percent=0,notcovered=0))
    mutant("RT-T04-C06_branch_map_missing",lambda d:d["files"][0]["branches"].clear())
    mutant("RT-T04-C07_branch_count_contradiction",lambda d:d["files"][0]["branches"][0].__setitem__(4,0))
    mutant("RT-T04-C08_total_mismatch",lambda d:d["totals"]["lines"].update(count=6))
    mutant("RT-T04-C09_other_source",lambda d:d["files"][0].update(filename="/foreign/src/lib.rs"))
    mutant("RT-T04-C10_segment_missing",lambda d:d["files"][0]["segments"].clear())
    for name, bad in mutants:
        try:
            check(bad)
        except (ValueError,KeyError,TypeError):
            results[name] = "INVALID"
        else:
            raise ValueError(f"{name}: invalid accepted")
    # Exercise the exact stable/nightly log selection using current approved
    # 720 names; synthetic logs are control inputs, not product test results.
    names = sorted(baseline_names())
    scope = {"commit": "fixture", "target": "x86_64-unknown-linux-gnu", "features": [],
             "lock_sha256": "fixture", "sources": {"src/lib.rs":"fixture"}, "unit_cases":names}
    inputs={k:scope[k] for k in ("commit","target","features","lock_sha256","sources")}
    stable=dict(inputs,toolchain=STABLE,rustc_commit=STABLE_COMMIT,exit_code=0,mode="unit-only")
    nightly=dict(inputs,toolchain=NIGHTLY,rustc_commit=NIGHTLY_COMMIT,exit_code=0,mode="unit-only",
                 coverage_tool=TOOL,coverage_binary_sha256=COV_BINARY_SHA,llvm=LLVM,branch=True)
    log="\n".join(f"test {n} ... ok" for n in names)+f"\ntest result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured;\n"
    verify_runs(scope,stable,nightly,log,log);results["RT-T04-C11_same_unit_selection"]="PASS"
    for label, bad_nightly,bad_log in (
        ("RT-T04-C12_missing_test",nightly,log.split("\n",1)[1]),
        ("RT-T04-C13_ignored",nightly,log.replace(" ... ok"," ... ignored",1)),
        ("RT-T04-C14_changed_features",dict(nightly,features=["changed"]),log),
        ("RT-T04-C15_no_branch",dict(nightly,branch=False),log),
        ("RT-T04-C16_extra_test",nightly,"test rt_i01_001_s1_normal ... ok\n"+log)):
        try:
            verify_runs(scope,stable,bad_nightly,log,bad_log)
        except ValueError:
            results[label]="INVALID"
        else:
            raise ValueError(f"{label}: invalid accepted")
    # Independently exercise actual source inventory checks using a temporary
    # synthetic file tree. The product must supply its own reviewed inventory.
    with tempfile.TemporaryDirectory(prefix="scl-i06-control-") as tmp:
        root=Path(tmp)
        (root/"src").mkdir()
        (root/"src/lib.rs").write_text("pub fn fixture() {}\n")
        (root/"Cargo.toml").write_text("[package]\nname=\"fixture\"\n")
        (root/"Cargo.lock").write_text("fixture lock\n")
        inventory={"sources":{"src/lib.rs":digest(root/"src/lib.rs")},
                   "source_roots":["src"],"excluded_test_sources":[],
                   "manifest":"Cargo.toml","lock":"Cargo.lock","lock_sha256":digest(root/"Cargo.lock")}
        verify_sources(inventory,root)
        results["RT-T04-C17_inventory_exact"]="PASS"
        (root/"src/omitted.rs").write_text("pub fn omitted() {}\n")
        try:
            verify_sources(inventory,root)
        except ValueError:
            results["RT-T04-C18_inventory_omission"]="INVALID"
        else:
            raise ValueError("RT-T04-C18: omitted source accepted")
        (root/"src/omitted.rs").unlink()
        (root/"src/lib.rs").write_text("changed\n")
        try:
            verify_sources(inventory,root)
        except ValueError:
            results["RT-T04-C19_source_changed"]="INVALID"
        else:
            raise ValueError("RT-T04-C19: changed source accepted")
    return {"preparation_only": True, "baseline_unit_cases":len(names), "controls":results}


def main():
    try:
        if len(sys.argv)==5 and sys.argv[1]=="controls":
            result=controls(Path(sys.argv[2]),Path(sys.argv[3]))
            Path(sys.argv[4]).write_text(json.dumps(result,indent=2)+"\n")
            print(json.dumps(result,indent=2));return 0
        if len(sys.argv)==5 and sys.argv[1]=="gate":
            result=gate(read_json(sys.argv[2]),Path(sys.argv[3]),Path(sys.argv[4]))
            print(json.dumps(result,indent=2));return 0 if result["result"]=="PASS" else 1
        raise ValueError("usage: gate SCOPE ROOT EVIDENCE | controls FULL PARTIAL OUTPUT")
    except (OSError,ValueError,KeyError,TypeError,IndexError,AttributeError) as exc:
        print(f"INVALID MEASUREMENT: {exc}",file=sys.stderr);return 2


if __name__=="__main__":
    sys.exit(main())
