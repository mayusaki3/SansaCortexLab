#!/usr/bin/env python3
"""RT-T05-06-F read-only review: compare approved test inventories and evidence.

Usage: python3 review-audit.py CURRENT_ROOT BLOB_CACHE
CURRENT_ROOT is the pinned develop checkout; BLOB_CACHE contains the Git
blobs fetched at each run's recorded request commit (named by Git blob SHA).
The API tree/run metadata used by the reviewer is in the adjacent JSON files.
Run the exact historical preparation gates only on temporary copies. Never
invoke a product, Rust test binary, cloud VM, model, or systemd.
"""
from collections import Counter, defaultdict
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = Path(sys.argv[1]).resolve()
BLOBS = Path(sys.argv[2]).resolve()
R = ROOT / "verification/runtime"
E = R / "test-first-evidence"
GROUPS = {
    "t01": ("contract-tests", "runtime_u01_u08.rs", 142),
    "t02": ("contract-tests-u09-u27", "runtime_u09_u27.rs", 218),
    "t03-001": ("contract-tests-a01-a23", "backend_a01_a23.rs", 359),
    "t03-002": ("contract-tests-a01-a23", "backend_a01_a23.rs", 360),
    "t04": ("contract-tests-i01-i06", "integration_i01_i06.rs", 71),
    "t05-01": ("contract-tests", "runtime_u01_u08.rs", 142),
    "t05-02": ("contract-tests-u09-u27", "runtime_u09_u27.rs", 218),
    "t05-03": ("contract-tests-a01-a23", "backend_a01_a23.rs", 362),
    "t05-04-first": ("contract-tests-i01-i06", "integration_i01_i06.rs", 74),
    "t05-04": ("contract-tests-i01-i06", "integration_i01_i06.rs", 74),
    "t05-06-c": ("contract-tests-a01-a23", "backend_a01_a23.rs", 362),
    "t05-06-e": ("contract-tests-i01-i06", "integration_i01_i06.rs", 74),
}
LATEST = ("t05-01", "t05-02", "t05-06-c", "t05-06-e")
CASE = r"rt_[uai]\d\d_\d{3}_[a-z0-9_]+"
TEST = r"rt_[a-z0-9_]+"

def require(condition, why):
    """Fail explicitly; python -O must not disable the audit."""
    if not condition:
        raise ValueError(why)

def digest(p):
    """Compute SHA-256 on actual bytes."""
    return hashlib.sha256(p.read_bytes()).hexdigest()

def git_blob(p):
    """Compute the Git SHA-1 object identifier, not file SHA-1."""
    data = p.read_bytes()
    return hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()

def json_read(p):
    return json.loads(p.read_text(encoding="utf-8"))

def safe_relative(name):
    """Reject traversal and absolute paths in manifests."""
    p = PurePosixPath(name.removeprefix("./"))
    require(not p.is_absolute() and bool(p.parts) and ".." not in p.parts,
            f"unsafe relative path {name}")
    return p.as_posix()

def manifest(path):
    """Read a unique SHA-256 file inventory."""
    entries = {}
    for line in path.read_text().splitlines():
        sha, name = line.split("  ", 1)
        name = safe_relative(name)
        require(re.fullmatch(r"[0-9a-f]{64}", sha) and name not in entries,
                f"bad/duplicate manifest row {path}: {name}")
        entries[name] = sha
    return entries

def verify_index(index, expected):
    """Verify full names/IDs, family alignment and uninterrupted numbering."""
    require(len(index) == expected, "case count")
    names, ids = [r["name"] for r in index], [r["id"] for r in index]
    require(len(set(names)) == len(set(ids)) == expected, "duplicate index")
    counts = defaultdict(list)
    for row in index:
        family = row["family"]
        require(row["id"].startswith("RT-" + family + "-")
                and row["name"].startswith(row["id"].lower().replace("-", "_")+"_")
                and re.fullmatch(CASE, row["name"]), f"case identity {row}")
        counts[family].append(int(row["id"].rsplit("-", 1)[1]))
    for family, numbers in counts.items():
        require(numbers == list(range(1, len(numbers)+1)), f"case sequence {family}")
    return names, {k:len(v) for k,v in counts.items()}

def test_names(source):
    """Independent source inventory; do not count non-test helpers."""
    return re.findall(r"(?m)^#\[test\]\s*\nfn (" + TEST + r")\(", source)

def reach(name, functions, visited=None):
    """Conservative textual helper reachability, NOT a Rust compiler call graph."""
    visited = set() if visited is None else visited
    if name in visited:
        return set()
    visited.add(name)
    body = functions[name]
    found = set(re.findall(r"\btarget::(\w+)\s*\(", body))
    for called in re.findall(r"(?<![:.])\b(\w+)\s*\(", body):
        if called in functions:
            found |= reach(called, functions, visited)
    return found

def check_source(index, source, stub):
    """Verify exact tests and reachable explicit missing-binding stubs."""
    expected = [x["name"] for x in index]
    tests = test_names(source)
    require(Counter(n for n in tests if re.fullmatch(CASE,n)) == Counter(expected),
            "source/index test set")
    require(len(set(tests)) == len(tests), "duplicate test function")
    defs = list(re.finditer(r"(?m)^fn (\w+)\(", source))
    functions = {m[1]:source[m.start():defs[i+1].start() if i+1<len(defs) else len(source)]
                 for i,m in enumerate(defs)}
    by_family = defaultdict(set)
    for row in index:
        entries = reach(row["name"], functions)
        require(entries, f"no textual binding {row['name']}")
        by_family[row["family"]] |= entries
    exported = set(re.findall(r"(?m)^pub fn (\w+)\(", stub))
    require(set.union(*by_family.values()) <= exported and "RT_BINDING_UNAVAILABLE" in stub
            and "panic!" in stub, "binding definition mismatch")
    return tests, {k:sorted(v) for k,v in by_family.items()}

def run_gate(script, index, source_evidence, work):
    """Replay the preparation validator against a copy and compare bytes."""
    copy = work / "evidence-copy"
    shutil.copytree(source_evidence, copy)
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    cmd = [sys.executable, str(script), str(index), str(copy)]
    proc = subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=30)
    require(proc.returncode == 0, f"old gate failed {source_evidence.name}: {proc.stderr}")
    if (source_evidence/"coverage-controls.json").exists():
        coverage = script.parent / "verify-unit-coverage.py"
        proc = subprocess.run([sys.executable,str(coverage),"controls",str(work/"calibration/full.json"),
                               str(work/"calibration/partial.json"),str(copy/"coverage-controls.json")],
                              capture_output=True,text=True,env=env,timeout=30)
        require(proc.returncode == 0, f"coverage control replay failed {source_evidence.name}: {proc.stderr}")
    require({p.name for p in copy.iterdir()} == {p.name for p in source_evidence.iterdir()},
            "replay evidence files differ")
    for p in source_evidence.iterdir():
        require(digest(copy/p.name) == digest(p), f"replay changed {source_evidence.name}/{p.name}")

def audit_run(group):
    """Reconcile the request-time Git tree, run metadata, source and logs."""
    name = group["name"]
    folder, src, count = GROUPS[name]
    evidence = E/name
    identity = dict(line.split("=",1) for line in (evidence/"run-identity.txt").read_text().splitlines())
    require(identity == group["id"], f"identity {name}")
    run = group["run"]
    require((run["head"],str(run["id"]),str(run["attempt"]),run["branch"],run["status"],run["conclusion"])
            == (identity["commit"],identity["run_id"],identity["attempt"],"develop","completed","success"),
            f"GitHub Actions run identity {name}")
    require(identity["image_version"]=="20261129.29.1", f"fixed image {name}")
    require("commit-hash: 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25" in (evidence/"rustc.txt").read_text()
            and "host: x86_64-unknown-linux-gnu" in (evidence/"rustc.txt").read_text(), "fixed Rust")
    ep = manifest(evidence/"SHA256SUMS")
    require(set(ep) | {"SHA256SUMS"} == {p.name for p in evidence.iterdir() if p.is_file()},
            f"evidence inventory {name}")
    for file, sha in ep.items():
        require(digest(evidence/file)==sha, f"evidence digest {name}/{file}")
    ip = manifest(evidence/"inputs.sha256")
    require(ip == {x["staged"]:x["sha"] for x in group["files"]}, f"input list {name}")
    current_matches = 0
    with tempfile.TemporaryDirectory(prefix="scl-review-") as tmp:
        work=Path(tmp)
        for f in group["files"]:
            blob=BLOBS/f["blob"]
            require(git_blob(blob)==f["blob"] and digest(blob)==f["sha"], f"request blob {name}/{f['path']}")
            target=work/safe_relative(f["staged"])
            target.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(blob,target)
            cur=ROOT/safe_relative(f["path"])
            current_matches+=int(cur.is_file() and digest(cur)==f["sha"])
        crate=work if folder=="contract-tests" else work/folder
        index_path=crate/"case-index.json"
        index=json_read(index_path)
        names,families=verify_index(index,count)
        source=(crate/"tests"/src).read_text()
        stub=(crate/("tests/support/target.rs" if folder=="contract-tests" else "tests/target.rs")).read_text()
        tests,bindings=check_source(index,source,stub)
        listed=re.findall(r"(?m)^("+TEST+r"): test$",(evidence/"list.log").read_text())
        require(Counter(tests)==Counter(listed), f"source/list exact {name}")
        results=json_read(evidence/"case-results.json")
        require([(x["id"],x["name"]) for x in results] == [(x["id"],x["name"]) for x in index]
                and all(x["status"]=="BLOCKED" and x["reason"]=="PRODUCT_BINDING_UNAVAILABLE" for x in results),
                f"case results {name}")
        summary=json_read(evidence/"summary.json")
        require(summary["product_tests"]==summary["product_blocked"]==count
                and summary["product_pass"]==summary["product_assertions_run"]==0
                and summary["product_coverage"] is None and summary["test_code_collection"]=="PASS"
                and summary["family_cases"]==families, f"summary {name}")
        blocked=(evidence/"blocked.log").read_text()
        require(Counter(re.findall(r"(?m)^test ("+CASE+r") \.\.\. FAILED$",blocked))==Counter(names),
                f"individual blocked rows {name}")
        require(blocked.count("RT_BINDING_UNAVAILABLE")==count and
                (evidence/"blocked.exit").read_text().strip()=="101" and
                (evidence/"harness.exit").read_text().strip()=="0",f"blocked marker and exit {name}")
        harness=[n for n in tests if n not in names]
        require(Counter(re.findall(r"(?m)^test ("+TEST+r") \.\.\. ok$",(evidence/"harness.log").read_text()))
                == Counter(harness),f"harness exact {name}")
        require(len(harness)==summary["fixture_controls"]+summary.get("reinforcement_controls",0),
                f"control count {name}")
        meta=json_read(evidence/"metadata.json")
        require(len(meta["packages"])==1 and not meta["packages"][0]["dependencies"], f"metadata {name}")
        run_gate(crate/"verify-preimplementation.py",index_path,evidence,work)
        if name in LATEST:
            require(current_matches==len(ip),f"current source differs from verified final request {name}")
            require((R/folder/"case-index.json").read_bytes()==index_path.read_bytes()
                    and (R/folder/"tests"/src).read_bytes()==(crate/"tests"/src).read_bytes(),
                    f"current index/source mismatch {name}")
        warnings=[x for x in re.findall(r"generated (\d+) warning", (evidence/"compile.log").read_text())]
        return {"index":index,"results":results,"bindings":bindings,"families":families,
                "inputs":len(ip),"evidence":len(ep),"current_inputs":current_matches,
                "fixtures":summary["fixture_controls"],"reinforcement":summary.get("reinforcement_controls",0),
                "gate":summary["gate_controls"],"warnings":int(warnings[0]) if warnings else 0, "tests":tests}

def check_traceability(families):
    """Check explicit requirement/family references in RT-08; not coverage proof."""
    requirements=(ROOT/"docs/runtime/requirements.md").read_text()
    spec=(ROOT/"docs/runtime/test-spec.md").read_text()
    defined=set(re.findall(r"(?m)^\| RT-([UAI]\d\d) \|",spec))
    require(set(families)==defined and len(defined)==56,"spec family mismatch")
    req=set(re.findall(r"(?m)^\| (RT-R\d\d) \|",requirements))
    trace=re.findall(r"(?m)^\| (RT-R\d\d) [^|]+\| ([^|]+)\|",spec)
    require(len(trace)==12 and {k for k,_ in trace}==req, "requirements trace table")
    for rid, row in trace:
        referenced=set()
        for m in re.finditer(r"([UAI])(\d\d)(?:～(\d\d))?",row):
            start=int(m[2]);end=int(m[3] or m[2])
            referenced|={f"{m[1]}{i:02}" for i in range(start,end+1)}
        require(referenced and referenced<=defined,f"bad trace for {rid}")
        print(f"{rid} existing test families: {','.join(sorted(referenced))}")

def main():
    """Run structural review and replay evidence validators."""
    current=json_read(HERE/"current-blobs.json")
    for f in current:
        require(git_blob(ROOT/safe_relative(f["path"]))==f["blob"],f"current blob {f['path']}")
    groups=json_read(HERE/"run-inputs.json")
    require([g["name"] for g in groups]==list(GROUPS),"missing/unexpected run")
    report={g["name"]:audit_run(g) for g in groups}
    for name,r in report.items():
        print(f"{name}: index/source/list/results/blocked {len(r['index'])}; inputs {r['inputs']} "
              f"(current matches {r['current_inputs']}); evidence {r['evidence']}; "
              f"fixture {r['fixtures']}; reinforcement {r['reinforcement']}; gate {r['gate']}; "
              f"warnings {r['warnings']}; gate replay byte-identical")
    all_ids=set();all_names=set();families={};bindings={}
    for name in LATEST:
        r=report[name]
        ids={x["id"] for x in r["index"]}
        names={x["name"] for x in r["index"]}
        require(not(ids & all_ids or names & all_names or families.keys() & r["families"].keys()),"duplicate group")
        all_ids|=ids;all_names|=names;families.update(r["families"]);bindings.update(r["bindings"])
    require(len(all_ids)==len(all_names)==796 and sum(families.values())==796,"final total")
    added=[]
    for old,new in zip(("t01","t02","t03-002","t04"),LATEST):
        prev=report[old]["results"];now=report[new]["results"]
        require([x for x in now if x in prev]==prev,f"old case disposition changed {old} {new}")
        added.extend(x["id"] for x in now if x not in prev)
    require(added==["RT-A06-014","RT-A06-015","RT-I02-024","RT-I02-025","RT-I02-026"],"added IDs")
    require(report["t05-04-first"]["results"]==report["t05-04"]["results"],"first/final I mismatch")
    require([x for x in report["t03-002"]["results"] if x in report["t03-001"]["results"]]
            ==report["t03-001"]["results"],"A initial history changed")
    # The residual plan names are normative for the added controls.
    plan=(ROOT/"docs/runtime/test-residual-reinforcement-plan.md").read_text()
    for old,new,prefix,lo,hi in (
            ("t05-03","t05-06-c","rt_t03_h",50,58),
            ("t05-04","t05-06-e","rt_t04_h",41,107)):
        require(report[old]["results"]==report[new]["results"],
                f"residual product disposition changed {old} {new}")
        before=set(report[old]["tests"]); after=set(report[new]["tests"])
        added_names=after-before
        approved=set(re.findall(r"`("+prefix+r"\d+_[a-z0-9_]+)`",plan))
        require(before<=after and added_names==approved and len(added_names)==hi-lo+1,
                f"residual control names {new}")
        require({int(re.match(prefix+r"(\d+)_",n)[1]) for n in added_names}==set(range(lo,hi+1)),
                f"residual control numbering {new}")
        print(f"{new}: retained {len(before)} names; exactly {len(added_names)} approved additions")
    require(sum(report[n]["fixtures"] for n in LATEST)==23,"current fixture count")
    require(sum(report[n]["reinforcement"] for n in LATEST)==176,"current reinforcement count")
    require(sum(report[n]["gate"] for n in LATEST)==28,"current gate count")
    cov=json_read(E/"t05-06-e"/"coverage-controls.json")
    require(len(cov["controls"])==19 and len(cov["reinforcement_controls"])==26
            and (E/"t05-06-e"/"coverage-controls.json").read_bytes()==(E/"t05-04"/"coverage-controls.json").read_bytes(),
            "coverage control count or prior disposition changed")
    print("Coverage controls: 19 + 26; identical to T04-003")
    check_traceability(families)
    for family,n in sorted(families.items()):
        print(f"{family} {n:3} {','.join(bindings[family])}")
    for name in {g["run"]["workflow"] for g in groups}:
        raw=(ROOT/name).read_text()
        require("contents: read" in raw and "id-token: write" not in raw and "azure/login" not in raw
                and "az vm " not in raw, f"workflow privileges {name}")
    print("CURRENT FILES:",len(current))
    print("ALL RUNS:",len(report),"inputs",sum(r["inputs"] for r in report.values()),
          "evidence",sum(r["evidence"] for r in report.values()))
    print("LATEST RUNS: input",sum(report[n]["inputs"] for n in LATEST),
          "evidence",sum(report[n]["evidence"] for n in LATEST),
          "fixture",sum(report[n]["fixtures"] for n in LATEST),
          "reinforcement",sum(report[n]["reinforcement"] for n in LATEST),
          "gate",sum(report[n]["gate"] for n in LATEST))
    print("TOTAL: 796 unique cases / 56 specification families; original 791 preserved; additions:",",".join(added))
    print("PASS: structural/evidence review ONLY; no product assertion, semantic approval or coverage measurement.")

if __name__=="__main__":
    main()
