"""Read-only RT test-first inventory/evidence audit against a checkout.
Usage: python3 review_audit.py <root>. Does not run tests or modify inputs.
"""
import collections
import hashlib
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(sys.argv[1])
R = ROOT / "verification/runtime"
E = R / "test-first-evidence"
GROUPS = [
    ("contract-tests", "runtime_u01_u08.rs", "t01", 142),
    ("contract-tests-u09-u27", "runtime_u09_u27.rs", "t02", 218),
    ("contract-tests-a01-a23", "backend_a01_a23.rs", "t03-002", 360),
    ("contract-tests-i01-i06", "integration_i01_i06.rs", "t04", 71),
]
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def manifest(path, root):
    """Verify each listed relative file without treating missing files as matches."""
    lines = path.read_text().splitlines()
    for line in lines:
        wanted, rel = line.split(maxsplit=1)
        path2 = root / rel
        # T04 stages P04 calibration reports in a different folder.
        if rel in ("./calibration/full.json", "./calibration/partial.json"):
            path2 = R / "build-preparation/p04-evidence" / pathlib.Path(rel).name
        assert path2.is_file(), str(path2)
        assert sha(path2) == wanted, f"digest mismatch {path2}"
    return len(lines)

def bindings(name, functions, visited=None):
    """Conservative textual helper reachability, not a Rust compiler call graph."""
    visited = set() if visited is None else visited
    if name in visited:
        return set()
    visited.add(name)
    body=functions[name]
    result=set(re.findall(r"\btarget::(\w+)\s*\(",body))
    for called in re.findall(r"(?<![:.])\b(\w+)\s*\(",body):
        if called in functions:
            result |= bindings(called, functions, visited)
    return result

all_ids=set()
all_families={}
rows=[]
for folder, src, evidence, expected in GROUPS:
    crate=R/folder
    er=E/evidence
    index=json.loads((crate/"case-index.json").read_text())
    tests=(crate/"tests"/src).read_text()
    found=list(re.finditer(r"(?m)^fn (\w+)\(", tests))
    fns={m[1]:tests[m.start():found[i+1].start() if i+1<len(found) else len(tests)]
        for i,m in enumerate(found)}
    names={r["name"] for r in index}
    product=set(re.findall(r"(?m)^#\[test\]\s*\nfn (rt_[uai]\d\d_\d{3}_\w+)\(", tests))
    assert len(names)==len(index)==expected and names==product, folder
    ids={r["id"] for r in index}
    assert len(ids)==expected and not (all_ids & ids), folder
    all_ids |= ids
    families=collections.defaultdict(list)
    targetset=collections.defaultdict(set)
    for case in index:
        family=case["family"]
        assert case["name"].startswith(case["id"].lower().replace("-","_")+"_"), case
        families[family].append(int(case["id"].split("-")[-1]))
        reached=bindings(case["name"],fns)
        assert reached, case
        targetset[family]|=reached
    for family, numbers in sorted(families.items()):
        assert numbers==list(range(1,len(numbers)+1)), family
        assert family not in all_families, family
        all_families[family]=len(numbers)
        rows.append({"family":family,"cases":len(numbers),"bindings":sorted(targetset[family])})
    results=json.loads((er/"case-results.json").read_text())
    assert len(results)==expected
    assert {(x["id"],x["name"]) for x in results}=={(x["id"],x["name"]) for x in index}
    assert all(x["status"]=="BLOCKED" and x["reason"]=="PRODUCT_BINDING_UNAVAILABLE" for x in results)
    s=json.loads((er/"summary.json").read_text())
    assert s["product_tests"]==s["product_blocked"]==expected
    assert s["product_pass"]==s["product_assertions_run"]==0 and s["product_coverage"] is None
    assert s["test_code_collection"]=="PASS"
    assert s["family_cases"]=={k:len(v) for k,v in families.items()}
    listed=set(re.findall(r"(?m)^(rt_[uai]\d\d_\d{3}_\w+): test$", (er/"list.log").read_text()))
    assert names==listed, folder
    blocked=(er/"blocked.log").read_text()
    fail=set(re.findall(r"(?m)^test (rt_[uai]\d\d_\d{3}_\w+) \.\.\. FAILED$",blocked))
    assert fail==names, folder
    marker_count=blocked.count("RT_BINDING_UNAVAILABLE")
    assert marker_count==expected, (folder, marker_count)
    assert (er/"blocked.exit").read_text().strip()=="101"
    assert (er/"harness.exit").read_text().strip()=="0"
    num_manifest=manifest(er/"SHA256SUMS",er)
    num_inputs=manifest(er/"inputs.sha256",crate if evidence=="t01" else R)
    stub=crate/("tests/support/target.rs" if evidence=="t01" else "tests/target.rs")
    stubtxt=stub.read_text()
    assert "RT_BINDING_UNAVAILABLE" in stubtxt and "panic!" in stubtxt
    definitions=re.findall(r"(?m)^pub fn (\w+)\(",stubtxt)
    assert set.union(*targetset.values())<=set(definitions)
    print(f"{evidence}: {expected} unique code/index/list/results/blocked; "
          f"{num_manifest} evidence digests, {num_inputs} input digests; "
          f"{len(definitions)} stub entries; no product PASS")
spec=(ROOT/"docs/runtime/test-spec.md").read_text()
spec_families=set(re.findall(r"(?m)^\| RT-([UAI]\d\d) \|",spec))
assert set(all_families)==spec_families
assert len(all_ids)==791 and len(all_families)==56
for row in rows:
    print(f"{row['family']:3} {row['cases']:3} {', '.join(row['bindings'])}")
print("TOTAL: 791 indexed cases / 56 specification families; static evidence consistency only.")
