#!/usr/bin/env python3
"""Static comparison for RT-T05-06-B. No Rust test, CI or product invocation."""
from pathlib import Path
from collections import Counter
import ast
import re
import json
import sys

if len(sys.argv) != 3:
    raise SystemExit("usage: static-review.py BASE_ROOT CURRENT_ROOT")
base=Path(sys.argv[1])
work=Path(sys.argv[2])
rel=Path("verification/runtime/contract-tests-a01-a23")
test=rel/"tests/backend_a01_a23.rs"
gate=rel/"verify-preimplementation.py"
idx=rel/"case-index.json"
plan=Path("docs/runtime/test-residual-reinforcement-plan.md")
def check(condition, label):
    if not condition: raise AssertionError(label)
    print("PASS:",label)
def names(s): return re.findall(r"(?m)^fn (rt_[a-z0-9_]+)\(",s)
def bodies(s, prefix):
    # The numbered tests are independent top-level functions, so compare
    # source slices up to the next numbered function's documentation marker.
    p=re.compile(r"(?ms)^fn ("+prefix+r"[a-z0-9_]+)\(\)\s*\{.*?^\}")
    return {m[1]:m[0] for m in p.finditer(s)}
old=(base/test).read_bytes().decode("utf-8");new=(work/test).read_bytes().decode("utf-8")
o=names(old);n=names(new)
old_prod=[x for x in o if x.startswith("rt_a")]
new_prod=[x for x in n if x.startswith("rt_a")]
check(len(old_prod)==len(new_prod)==362 and old_prod==new_prod, "362 existing numbered product names unchanged")
check(bodies(old,"rt_a")==bodies(new,"rt_a") and len(bodies(old,"rt_a"))==362, "362 numbered product test bodies byte-identical")
case=json.loads((base/idx).read_text())
check([x["name"] for x in case]==new_prod, "case-index matches 362 source names in order")
check((base/idx).read_bytes()==(work/idx).read_bytes(), "case-index byte-identical")
expected=[m[1] for m in re.finditer(r"(?m)^\| RT-T03-H5[0-8] \| `(rt_t03_h[^ `]+)`",(base/plan).read_text())]
old_h=[x for x in o if x.startswith("rt_t03_h")]
new_h=[x for x in n if x.startswith("rt_t03_h")]
check(len(old_h)==49 and len(new_h)==58 and new_h==old_h+expected and len(set(n))==420, "6 old fixture +43 old controls+9 exact approved controls / total 420")
def assignments(s):
    t=ast.parse(s)
    result={}
    for x in t.body:
        if isinstance(x,ast.Assign) and len(x.targets)==1 and isinstance(x.targets[0],ast.Name) and x.targets[0].id in ("HARNESS","REINFORCEMENT","COUNTS"):
            result[x.targets[0].id]=ast.literal_eval(x.value)
    return t,result
g0=(base/gate).read_text();g1=(work/gate).read_text()
t0,d0=assignments(g0);t1,d1=assignments(g1)
check(d1["HARNESS"]==d0["HARNESS"] and d1["REINFORCEMENT"]==d0["REINFORCEMENT"]+expected and d1["COUNTS"]==d0["COUNTS"],"gate complete names and existing counts")
for t in (t0,t1):
    for x in t.body:
        if isinstance(x,ast.Assign) and len(x.targets)==1 and isinstance(x.targets[0],ast.Name) and x.targets[0].id=="REINFORCEMENT": x.value=ast.Constant(None)
check(ast.dump(t0)==ast.dump(t1),"Python gate AST unchanged except REINFORCEMENT list")
compile(g1,str(gate),"exec")
check(True,"Python gate syntax (not executed)")
unchanged=[rel/"tests/target.rs",rel/"tests/fixtures.rs",rel/"Cargo.toml",rel/"Cargo.lock",rel/"t03-request.json",Path(".github/workflows/runtime-test-backend.yml")]
for p in unchanged:
    check((base/p).read_bytes()==(work/p).read_bytes(),f"unchanged: {p}")
check("verify_operation_journal(&obs.calls,&obs.operation_starts,&obs.release_trace)?" in new and "verify_operation_journal(&obs.decision.calls,&obs.operation_starts,&obs.release_trace)" in new,"full journal check reached from cleanup and session")
check("CleanupStarted" in new and "HttpFinished" in new and "next_created!=next.is_some()" in new,"explicit boundary, correlated terminal arrival and actual next creation present")
check("let calls:Vec<&Call>=obs.calls.iter().filter" not in new,"old filtered call projection removed")
print("STATIC ONLY: Rust compile and all Rust controls, fixed runner and product coverage NOT RUN")
