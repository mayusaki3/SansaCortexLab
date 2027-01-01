#!/usr/bin/env python3
"""RT-I06 future product evidence gate, plus preparation-only controls.

Usage: gate SCOPE APPROVED_SCOPE_SHA SOURCE_ROOT EVIDENCE DRIVER_MANIFEST_SHA
(exit 0 all measured metrics covered,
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
                          ("contract-tests-a01-a23", 362)):
        index = read_json(root / folder / "case-index.json")
        require(len(index) == count, f"{folder}: approved index count mismatch")
        names.extend(row["name"] for row in index)
    require(len(set(names)) == 722 and all(re.fullmatch(r"rt_[ua][0-9]{2}_[0-9]{3}_[a-z0-9_]+", n)
                for n in names), "approved index mismatch")
    return set(names)


def verify_runs(scope, stable, nightly, stable_log, nightly_log):
    """Check stable and instrumented actual libtest rows, not claimed totals."""
    names = scope["unit_cases"]
    require(isinstance(names, list) and len(names) == len(set(names)) and bool(names),
            "empty/duplicate approved test selection")
    require(all(isinstance(n, str) and re.fullmatch(r"[a-zA-Z0-9_:]+", n) for n in names),
            "test identity format")
    require(baseline_names() == set(names),
            "approved baseline omitted or extra cases")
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


def verified_file(root, name, sha):
    """Check canonical path, all ancestors, and actual bytes against pin."""
    require(isinstance(sha, str) and re.fullmatch(r"[0-9a-f]{64}", sha), "invalid SHA-256")
    p = Path(root).resolve()
    for part in relative(name).parts:
        p = p / part
        require(not p.is_symlink(), f"symlink not allowed: {name}")
    require(p.is_file() and digest(p) == sha, f"file hash mismatch: {name}")
    return p


def strict_sources(scope, root):
    """Review the whole supplied checkout, not self-selected src/ roots.
    
    The driver must present a clean checkout of the approved scope with
    all build output outside this directory. Only git metadata is not scanned.
    Non-Rust product sources/build inputs are additional inventoried files;
    every Rust and Cargo file, including other crates/build.rs, is mandatory.
    The approved inventory defines the product/test boundary independently of
    LLVM's reported file list.
    """
    root = Path(root).resolve()
    require(root.is_dir(), "missing source checkout")
    sources, excluded, cargo = scope["sources"], scope["exclusions"], scope["cargo_files"]
    other = scope["other_files"]
    review = scope["source_review"]
    require(isinstance(review, dict) and isinstance(review["review_id"], str)
            and bool(review["review_id"].strip()), "missing independent source review")
    require(isinstance(sources, dict) and bool(sources) and isinstance(excluded, dict)
            and isinstance(cargo, dict) and isinstance(other,dict), "invalid inventory")
    require(not (set(sources) & set(excluded) or set(sources) & set(cargo)
                 or set(excluded) & set(cargo) or set(other) & (set(sources)|set(excluded)|set(cargo))), "overlapping inventory")
    rust, manifests, inventory = set(), set(), set()
    for file in root.rglob("*"):
        name = file.relative_to(root)
        if name.parts[0] == ".git":
            continue
        require(not file.is_symlink(), f"unexpected symlink: {name}")
        if file.is_file(): inventory.add(name.as_posix())
        if file.is_file() and file.suffix == ".rs":
            rust.add(name.as_posix())
        if file.is_file() and file.name in ("Cargo.toml", "Cargo.lock"):
            manifests.add(name.as_posix())
    require(rust == {n for n in sources if n.endswith(".rs")} | set(excluded),
            "whole-checkout Rust inventory differs")
    require(manifests == set(cargo), "whole-checkout Cargo inventory differs")
    require(review["path"] not in set(sources)|set(excluded)|set(cargo)|set(other)
            and inventory == set(sources)|set(excluded)|set(cargo)|set(other)|{review["path"]},
            "whole-checkout file inventory differs")
    for name, entry in other.items():
        require(entry["review_id"] == review["review_id"] and isinstance(entry["reason"],str)
                and bool(entry["reason"].strip()) and entry["kind"] == "non-product",
                f"unreviewed non-product input: {name}")
        verified_file(root,name,entry["sha256"])
    require(scope["manifest"] in cargo and scope["lock"] in cargo,
            "selected manifest/lock not in reviewed inventory")
    require(cargo[scope["manifest"]] == scope["manifest_sha256"]
            and cargo[scope["lock"]] == scope["lock_sha256"], "selected manifest/lock SHA mismatch")
    for name, sha in {**sources, **cargo}.items():
        verified_file(root, name, sha)
    for name, entry in excluded.items():
        require(name.endswith(".rs") and isinstance(entry["reason"], str) and bool(entry["reason"].strip())
                and entry["review_id"] == review["review_id"] and entry["kind"] == "test-only",
                f"unreviewed exclusion: {name}")
        verified_file(root, name, entry["sha256"])
    # The independent source review itself is hashed, not just a boolean. A
    # zero denominator remains invalid even with this record.
    record = verified_file(root, review["path"], review["sha256"])
    review_doc = read_json(record)
    require(review_doc["review_id"] == review["review_id"]
            and review_doc["sources"] == sources and review_doc["exclusions"] == excluded
            and review_doc["cargo_files"] == cargo and review_doc["other_files"] == other
            and review_doc["unmeasured_locations"] == []
            and review_doc["unmeasured_review_complete"] is True,
            "unmeasured or mismatched source review")
    require(scope["unmeasured_locations"] == [], "unresolved unmeasured locations")


RUN_INPUT_KEYS = ("commit", "target", "features", "lock_sha256", "manifest_sha256",
                  "sources", "cargo_files", "other_files", "unit_cases", "tool_hashes")
EVIDENCE_NAMES = {"stable-identity.json", "nightly-identity.json", "stable.log", "nightly.log",
                  "coverage.json", "coverage.txt", "html/index.html", "driver-log.json"}


def gate(scope_path, approved_scope_sha, source_root, evidence, driver_manifest_sha):
    """Require independently pinned approval and driver-run manifest digests.

    These two digests are inputs from outside the measured archive. A caller
    may not use a digest asserted by the archive itself as approval. The
    independent driver records actual checkout, invocation arguments, tool
    identities and completed file hashes before handing them to this gate.
    """
    scope_path, evidence = Path(scope_path), Path(evidence)
    require(re.fullmatch(r"[0-9a-f]{64}", approved_scope_sha or "") is not None
            and digest(scope_path) == approved_scope_sha, "approved scope digest mismatch")
    scope = read_json(scope_path)
    require(re.fullmatch(r"[0-9a-f]{40}", scope["commit"]) is not None
            and bool(scope["target"]) and isinstance(scope["features"], list)
            and len(set(scope["features"])) == len(scope["features"]), "invalid run scope")
    strict_sources(scope, source_root)
    manifest_path = verified_file(evidence, "run-manifest.json", driver_manifest_sha)
    manifest = read_json(manifest_path)
    require(manifest["scope_sha256"] == approved_scope_sha and bool(manifest["run_id"]),
            "run/approval identity mismatch")
    require(all(manifest[k] == scope[k] for k in RUN_INPUT_KEYS), "run inputs mismatch")
    files = manifest["files"]
    require(EVIDENCE_NAMES <= set(files) and all(n in EVIDENCE_NAMES or n.startswith("html/")
            for n in files), "run evidence set incomplete or unexpected")
    actual = set()
    for p in evidence.rglob("*"):
        require(not p.is_symlink(), "symlink in evidence")
        if p.is_file():
            actual.add(p.relative_to(evidence).as_posix())
    require(actual == set(files) | {"run-manifest.json"}, "run archive inventory mismatch")
    for name, sha in files.items():
        require(verified_file(evidence, name, sha).stat().st_size>0, "empty run evidence")
    stable, nightly = (read_json(evidence / name) for name in ("stable-identity.json", "nightly-identity.json"))
    driver = read_json(evidence / "driver-log.json")
    require(driver["run_id"] == manifest["run_id"] and driver["scope_sha256"] == approved_scope_sha
            and driver["checkout_commit"] == scope["commit"], "driver identity mismatch")
    # All invocations (including the report-export commands) have a reviewed
    # argv and actual independently recorded process exit/argv. Each report
    # is associated with the same instrumented invocation ID and checkouts.
    commands = scope["commands"]
    require(set(commands) == {"stable","nightly","raw","html","text"}
            and all(isinstance(argv,list) and argv and all(isinstance(x,str) and x for x in argv)
                    for argv in commands.values()), "invalid approved command list")
    require(set(driver["invocations"]) == set(commands), "driver invocation set mismatch")
    tools=scope["tool_hashes"]
    require(set(tools)=={"stable","nightly"} and all(set(v)>={"rustc","cargo","llvm"} for v in tools.values())
            and "cargo-llvm-cov" in tools["nightly"]
            and tools["nightly"]["cargo-llvm-cov"]==COV_BINARY_SHA
            and all(re.fullmatch(r"[0-9a-f]{64}",sha) for v in tools.values() for sha in v.values())
            and driver["actual_tool_hashes"]==tools, "compiler/LLVM/tool binary identity mismatch")
    ids = set()
    for label, argv in commands.items():
        inv = driver["invocations"][label]
        require(inv["argv"] == argv and inv["exit_code"] == 0
                and inv["run_id"] == manifest["run_id"] and inv["scope_sha256"] == approved_scope_sha
                and isinstance(inv["id"],str) and bool(inv["id"]) and inv["id"] not in ids,
                f"driver invocation mismatch: {label}")
        ids.add(inv["id"])
    for label, rec, log in (("stable",stable,"stable.log"),("nightly",nightly,"nightly.log")):
        require(all(rec[k] == scope[k] for k in RUN_INPUT_KEYS)
                and rec["scope_sha256"] == approved_scope_sha and rec["run_id"] == manifest["run_id"]
                and rec["invocation_id"] == driver["invocations"][label]["id"]
                and rec["argv"] == commands[label] and rec["log_sha256"] == files[log],
                f"unit run identity mismatch: {label}")
    for label, name in (("raw","coverage.json"),("html","html/index.html"),("text","coverage.txt")):
        inv = driver["invocations"][label]
        require(inv["instrumented_invocation_id"] == nightly["invocation_id"]
                and inv["output_sha256"] == files[name], f"cross-run report: {label}")
    verify_runs(scope, stable, nightly, (evidence / "stable.log").read_text(),
                (evidence / "nightly.log").read_text())
    result = analyze(read_json(evidence / "coverage.json"), nightly["source_root"],
                     scope["manifest"], list(scope["sources"]))
    result.update(scope_sha256=approved_scope_sha, driver_manifest_sha256=driver_manifest_sha,
                  unit_cases=len(scope["unit_cases"]),run_id=manifest["run_id"])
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
    # 722 names; synthetic logs are control inputs, not product test results.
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


def strict_controls(full_path):
    """RT-T05-C11–16: independent synthetic approvals and run records.
    
    Each mutation keeps the external approval/run pin fixed unless the
    control explicitly repins the synthetic driver output to exercise a
    deeper semantic comparison. No control is a product measurement.
    """
    results = {}
    with tempfile.TemporaryDirectory(prefix="scl-i06-strict-") as tmp:
        root=Path(tmp)/"checkout";evidence=Path(tmp)/"evidence";root.mkdir();evidence.mkdir()
        (root/"src").mkdir();(root/"tests").mkdir();(evidence/"html").mkdir()
        (root/"src/lib.rs").write_text("synthetic fixture source\n")
        (root/"tests/probe.rs").write_text("synthetic excluded test\n")
        (root/"Cargo.toml").write_text("[package]\nname=\"fixture\"\n")
        (root/"Cargo.lock").write_text("synthetic fixture lock\n")
        def dump(path,value): path.write_text(json.dumps(value,indent=2)+"\n")
        sources={"src/lib.rs":digest(root/"src/lib.rs")}
        cargo={n:digest(root/n) for n in ("Cargo.toml","Cargo.lock")}
        exclusions={"tests/probe.rs":{"sha256":digest(root/"tests/probe.rs"),
                      "reason":"test-only smoke fixture","review_id":"synthetic-review","kind":"test-only"}}
        review={"review_id":"synthetic-review","sources":sources,"exclusions":exclusions,"cargo_files":cargo,
                "other_files":{},"unmeasured_locations":[],"unmeasured_review_complete":True}
        dump(root/"review.json",review)
        names=sorted(baseline_names())
        commands={"stable":["cargo","+1.101.0","test","--lib","--frozen"],
                  "nightly":["cargo","+nightly-2026-12-07","llvm-cov","--branch","--lib","--frozen"],
                  "raw":["cargo","llvm-cov","report","--json"],
                  "html":["cargo","llvm-cov","report","--html"],
                  "text":["cargo","llvm-cov","report"]}
        scope={"commit":"a"*40,"target":"x86_64-unknown-linux-gnu","features":[],
               "lock":"Cargo.lock","manifest":"Cargo.toml","manifest_sha256":cargo["Cargo.toml"],
               "lock_sha256":cargo["Cargo.lock"],"sources":sources,"cargo_files":cargo,"exclusions":exclusions,
               "unit_cases":names,"other_files":{},"tool_hashes":{
                 "stable":{"rustc":"1"*64,"cargo":"2"*64,"llvm":"3"*64},
                 "nightly":{"rustc":"4"*64,"cargo":"5"*64,"llvm":"6"*64,"cargo-llvm-cov":COV_BINARY_SHA}},
               "source_review":{"review_id":"synthetic-review","path":"review.json",
               "sha256":digest(root/"review.json")},"unmeasured_locations":[],"commands":commands}
        scope_path=Path(tmp)/"approved.json";dump(scope_path,scope);approved=digest(scope_path)
        log="\n".join(f"test {n} ... ok" for n in names)+f"\ntest result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured;\n"
        (evidence/"stable.log").write_text(log);(evidence/"nightly.log").write_text(log)
        inputs={k:scope[k] for k in RUN_INPUT_KEYS}
        run_id="synthetic-run"
        identities={}
        for label,toolchain,commit in (("stable",STABLE,STABLE_COMMIT),("nightly",NIGHTLY,NIGHTLY_COMMIT)):
            identities[label]=dict(inputs,toolchain=toolchain,rustc_commit=commit,exit_code=0,mode="unit-only",
                scope_sha256=approved,run_id=run_id,invocation_id=label+"-id",argv=commands[label],
                log_sha256=digest(evidence/(label+".log")))
        nightly=identities["nightly"]
        full=read_json(full_path)
        nightly.update(coverage_tool=TOOL,coverage_binary_sha256=COV_BINARY_SHA,llvm=LLVM,branch=True,
                       source_root=str(PurePosixPath(full["cargo_llvm_cov"]["manifest_path"]).parent))
        for label,record in identities.items(): dump(evidence/(label+"-identity.json"),record)
        dump(evidence/"coverage.json",full)
        (evidence/"coverage.txt").write_text("synthetic text report\n")
        (evidence/"html/index.html").write_text("synthetic HTML report\n")
        driver={"run_id":run_id,"scope_sha256":approved,"checkout_commit":scope["commit"],
                "actual_tool_hashes":scope["tool_hashes"],
                "invocations":{label:dict(id=label+"-id",argv=argv,exit_code=0,run_id=run_id,scope_sha256=approved)
                               for label,argv in commands.items()}}
        for label,name in (("raw","coverage.json"),("html","html/index.html"),("text","coverage.txt")):
            driver["invocations"][label].update(instrumented_invocation_id="nightly-id",output_sha256=digest(evidence/name))
        dump(evidence/"driver-log.json",driver)
        manifest=dict(inputs,scope_sha256=approved,run_id=run_id,
            files={p.relative_to(evidence).as_posix():digest(p) for p in evidence.rglob("*") if p.is_file()})
        dump(evidence/"run-manifest.json",manifest);pin=digest(evidence/"run-manifest.json")
        require(gate(scope_path,approved,root,evidence,pin)["result"]=="PASS","RT-T05-C16 valid gate")
        results["RT-T05-C16_inventory_and_run"]="PASS"
        def invalid(label, fn):
            try: fn()
            except (OSError,ValueError,KeyError,TypeError,IndexError,AttributeError):
                results[label]="INVALID"
            else: raise ValueError(f"{label}: invalid accepted")
        def check(): return gate(scope_path,approved,root,evidence,pin)
        def mutate_file(label,path,data):
            old=path.read_bytes()
            try:
                path.write_bytes(data);invalid(label,check)
            finally: path.write_bytes(old)
        invalid("RT-T05-C11_scope_pin_missing",lambda:gate(scope_path,"",root,evidence,pin))
        invalid("RT-T05-C11_scope_pin_wrong",lambda:gate(scope_path,"0"*64,root,evidence,pin))
        mutate_file("RT-T05-C11_review_changed",root/"review.json",b"{}")
        mutate_file("RT-T05-C11_exclusion_changed",root/"tests/probe.rs",b"modified")
        mutate_file("RT-T05-C12_manifest_changed",root/"Cargo.toml",b"modified")
        mutate_file("RT-T05-C12_lock_changed",root/"Cargo.lock",b"modified")
        # Mutate individual evidence files, repin the independent synthetic
        # manifest to exercise semantic checks rather than hash mismatch only.
        def mutate_record(label,name,edit):
            path=evidence/name;original=path.read_bytes();mp=evidence/"run-manifest.json";old=mp.read_bytes()
            try:
                record=read_json(path);edit(record);dump(path,record)
                m=read_json(mp);m["files"][name]=digest(path);dump(mp,m)
                invalid(label,lambda:gate(scope_path,approved,root,evidence,digest(mp)))
            finally: path.write_bytes(original);mp.write_bytes(old)
        mutate_record("RT-T05-C12_commit_mismatch","stable-identity.json",lambda r:r.update(commit="b"*40))
        mutate_record("RT-T05-C12_features_mismatch","nightly-identity.json",lambda r:r.update(features=["other"]))
        mutate_record("RT-T05-C12_tool_hash_mismatch","driver-log.json",lambda r:r["actual_tool_hashes"]["nightly"].update(rustc="0"*64))
        mutate_record("RT-T05-C12_command_mismatch","driver-log.json",lambda r:r["invocations"]["stable"].update(argv=["other"]))
        mutate_file("RT-T05-C13_stable_log_changed",evidence/"stable.log",b"modified")
        mutate_file("RT-T05-C13_nightly_log_changed",evidence/"nightly.log",b"modified")
        mutate_file("RT-T05-C13_raw_changed",evidence/"coverage.json",b"{}")
        mutate_record("RT-T05-C13_cross_run_report","driver-log.json",lambda r:r["invocations"]["raw"].update(instrumented_invocation_id="another-run"))
        mutate_record("RT-T05-C13_cross_run_nightly","nightly-identity.json",lambda r:r.update(run_id="another-run"))
        invalid("RT-T05-C13_manifest_pin_wrong",lambda:gate(scope_path,approved,root,evidence,"0"*64))
        for label, selected in (("RT-T05-C14_omitted_added_case",[n for n in names if not n.startswith("rt_a06_014_")]),
                ("RT-T05-C14_extra_unit",names+["rt_a99_001_extra"]),
                ("RT-T05-C14_integration_mixed",names+["rt_i01_001_s1_normal"]),
                ("RT-T05-C14_unapproved_qualified_name",["unexpected::"+names[0]]+names[1:])):
            changed=dict(scope,unit_cases=selected)
            invalid(label,lambda:verify_runs(changed,identities["stable"],identities["nightly"],log,log))
        (root/"build.rs").write_text("synthetic build script")
        invalid("RT-T05-C15_build_script_omitted",check);(root/"build.rs").unlink()
        (root/"other").mkdir();(root/"other/lib.rs").write_text("synthetic other crate")
        invalid("RT-T05-C15_other_crate_omitted",check);(root/"other/lib.rs").unlink()
        (root/"helper.py").write_text("synthetic unclassified helper")
        invalid("RT-T05-C15_non_rust_file_omitted",check);(root/"helper.py").unlink()
        # Explicitly repin synthetic approvals to prove missing review details
        # are rejected even when the approval digest is otherwise consistent.
        for label,edit in (("RT-T05-C11_exclusion_reason_missing",lambda r:r["exclusions"]["tests/probe.rs"].update(reason="")),
                           ("RT-T05-C15_unmeasured_unreviewed",lambda r:r.update(unmeasured_locations=["src/lib.rs:1"]))):
            changed=copy.deepcopy(scope);edit(changed);dump(scope_path,changed)
            invalid(label,lambda:gate(scope_path,digest(scope_path),root,evidence,pin))
        dump(scope_path,scope)
    return results


def main():
    try:
        if len(sys.argv)==5 and sys.argv[1]=="controls":
            result=controls(Path(sys.argv[2]),Path(sys.argv[3]))
            result["reinforcement_controls"]=strict_controls(Path(sys.argv[2]))
            Path(sys.argv[4]).write_text(json.dumps(result,indent=2)+"\n")
            print(json.dumps(result,indent=2));return 0
        if len(sys.argv)==7 and sys.argv[1]=="gate":
            result=gate(Path(sys.argv[2]),sys.argv[3],Path(sys.argv[4]),Path(sys.argv[5]),sys.argv[6])
            print(json.dumps(result,indent=2));return 0 if result["result"]=="PASS" else 1
        raise ValueError("usage: gate SCOPE APPROVED_SCOPE_SHA ROOT EVIDENCE DRIVER_MANIFEST_SHA | controls FULL PARTIAL OUTPUT")
    except (OSError,ValueError,KeyError,TypeError,IndexError,AttributeError) as exc:
        print(f"INVALID MEASUREMENT: {exc}",file=sys.stderr);return 2


if __name__=="__main__":
    sys.exit(main())
