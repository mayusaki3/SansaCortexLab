#!/usr/bin/env python3
"""RT-T05-07-B: static comparison of pinned base and changed checkouts.

Usage: python3 static-review.py BASE_ROOT CURRENT_ROOT
Verify exact approved names, preservation of old numbered test bodies,
preparation gate AST and fixed/shared inputs, plus checker linkage.
No Rust execution, compilation, CI, or product coverage measurement.
"""
from pathlib import Path
import ast
import hashlib
import json
import re
import subprocess
import sys

if len(sys.argv) != 3:
    raise SystemExit("usage: static-review.py BASE_ROOT CURRENT_ROOT")
base, work = map(Path, sys.argv[1:])
rel = Path("verification/runtime/contract-tests-i01-i06")
test = rel / "tests/integration_i01_i06.rs"
gate = rel / "verify-preimplementation.py"
checks = rel / "tests/checks.rs"
plan = Path("docs/runtime/test-fr-reinforcement-plan.md")
index = rel / "case-index.json"


def check(condition, label):
    """Reject a mismatch immediately; never emit a partial static PASS."""
    if not condition:
        raise AssertionError(label)
    print("PASS:", label)


def names(source):
    """Discover numbered Rust test declarations, independently of the gate."""
    return re.findall(r"(?m)^#\[test\]\s*\nfn (rt_[a-z0-9_]+)\(", source)


def definition(source, name):
    """Extract a known top-level function (one-line or column-zero closing)."""
    m = re.search(r"(?m)^(?:pub )?fn " + re.escape(name) + r"\(", source)
    if m is None:
        raise AssertionError(f"missing function {name}")
    line_end = source.find("\n", m.start())
    if source[m.start():line_end].rstrip().endswith("}"):
        return source[m.start():line_end]
    end = re.search(r"(?m)^}", source[line_end:])
    if end is None:
        raise AssertionError(f"missing closing delimiter {name}")
    return source[m.start():line_end+end.end()]


def gate_ast(source):
    """Remove only the allowed REINFORCEMENT assignment value from the AST."""
    tree = ast.parse(source)
    values = {}
    for node in tree.body:
        if isinstance(node, ast.Assign) and len(node.targets)==1 and isinstance(node.targets[0], ast.Name):
            name = node.targets[0].id
            if name in ("HARNESS", "REINFORCEMENT", "COUNTS"):
                values[name] = ast.literal_eval(node.value)
                if name == "REINFORCEMENT":
                    node.value = ast.Constant(None)
    return tree, values


def raw(path, root):
    """Read exact file bytes, without newline conversion."""
    return (root/path).read_bytes()


old, new = (raw(test, root).decode("utf-8") for root in (base, work))
o, n = names(old), names(new)
old_prod = [name for name in o if name.startswith("rt_i")]
new_prod = [name for name in n if name.startswith("rt_i")]
old_h = [name for name in o if name.startswith("rt_t04_h")]
new_h = [name for name in n if name.startswith("rt_t04_h")]
check(len(old_prod)==74 and old_prod==new_prod, "74 product names/order unchanged")
check(all(definition(old,name)==definition(new,name) for name in old_prod), "74 existing product test bodies byte-identical")
check(len(old_h)==107 and new_h[:107]==old_h, "107 existing H names/order retained")
check(all(definition(old,name)==definition(new,name) for name in old_h), "107 existing H test bodies byte-identical")
check([item["name"] for item in json.loads(raw(index,base))]==new_prod, "I case-index ordered names match")
rows = re.findall(r"(?m)^\| RT-T04-H(\d+) \| (FR\d+) \| `(rt_t04_h[^ `]+)` \| .*? \| (受理|拒否: [^\n]+) \|$", raw(plan,base).decode("utf-8"))
expected=[name for _,_,name,_ in rows]
check([int(number) for number,_,_,_ in rows]==list(range(108,141)), "33 approved consecutive H108-H140 names")
check([sum(fr==k for _,fr,_,_ in rows) for k in ("FR01","FR02","FR03")]==[12,8,13], "approved FR01/02/03 counts 12/8/13")
check(sum(v=="受理" for _,_,_,v in rows)==10 and sum(v.startswith("拒否:") for _,_,_,v in rows)==23, "approved 10 positive / 23 negative names")
check(new_h==old_h+expected and len(n)==len(set(n))==214, "74 product + 6 fixture + 101 old reinforcement + 33 new = 214 exact names")
g0,g1=(raw(gate,root).decode("utf-8") for root in (base,work))
t0,d0=gate_ast(g0);t1,d1=gate_ast(g1)
check(d0["HARNESS"]==d1["HARNESS"] and len(d1["HARNESS"])==6 and d0["COUNTS"]==d1["COUNTS"], "fixture/family definitions unchanged")
check(len(d0["REINFORCEMENT"])==101 and d1["REINFORCEMENT"]==d0["REINFORCEMENT"]+expected and len(d1["REINFORCEMENT"])==134, "gate exact reinforcement names (101+33)")
check(new_h==d1["HARNESS"]+d1["REINFORCEMENT"], "source H and full gate name sets match")
check(ast.dump(t0)==ast.dump(t1), "gate AST identical except REINFORCEMENT")
compile(g1,str(gate),"exec")
print("PASS: Python gate syntax (not executed)")
unchanged = [
    rel/".gitignore",rel/"Cargo.toml",rel/"Cargo.lock",index,rel/"tests/target.rs",
    rel/"tests/unix_fixture.rs",rel/"fixture_process.py",rel/"t04-request.json",rel/"verify-unit-coverage.py",
    Path(".github/workflows/runtime-test-integration.yml"),
    Path("verification/runtime/contract-tests/tests/support/mod.rs"),
    Path("verification/runtime/contract-tests/tests/support/target.rs"),
    Path("verification/runtime/contract-tests-u09-u27/tests/contract.rs"),
    *(Path(f"verification/runtime/{folder}/case-index.json") for folder in ("contract-tests","contract-tests-u09-u27","contract-tests-a01-a23")),
    *(Path(f"verification/runtime/build-preparation/p04-evidence/{name}.json") for name in ("full","partial")),
    Path("docs/runtime/test-spec.md"),Path("docs/runtime/internal-contract.md"),Path("docs/runtime/backend-design.md"),
]
for path in unchanged:
    a,b=raw(path,base),raw(path,work)
    check(a==b,f"unchanged: {path} sha256={hashlib.sha256(a).hexdigest()}")
indexes=[rel/"case-index.json"]+[Path(f"verification/runtime/{folder}/case-index.json") for folder in ("contract-tests","contract-tests-u09-u27","contract-tests-a01-a23")]
inventory=[item["name"] for path in indexes for item in json.loads(raw(path,work))]
check(len(inventory)==len(set(inventory))==796,"796 product-index names unique and unchanged")
old_files={p.relative_to(base) for p in (base/rel).rglob("*") if p.is_file()}
new_files={p.relative_to(work) for p in (work/rel).rglob("*") if p.is_file()}
check(old_files==new_files,"I crate file inventory unchanged")
changed={p for p in old_files if raw(p,base)!=raw(p,work)}
check(changed=={test,rel/"tests/contract.rs",checks,gate},"only four approved I test/gate source files changed")
for path in sorted(changed):
    print(f"SHA256: {path} {hashlib.sha256(raw(path,work)).hexdigest()}")
    result=subprocess.run(["git","diff","--no-index","--check",str(base/path),str(work/path)],capture_output=True,text=True)
    check(result.returncode in (0,1) and not result.stdout and not result.stderr,f"git diff --check: {path}")
# Text-level linkage proves that the helpers are not detached controls.
# The checker/fixture behaviour still requires the fixed runner.
chk=raw(checks,work).decode("utf-8")
for fn,source,tokens in [
    ("verify_normal",new,["checks::route_result(","checks::activity_release_result("]),
    ("failure",new,["checks::route_result(","checks::activity_release_result(","checks::delivery_result(&o)"]),
    ("route_result",chk,["delivery_result(o)"]),
    ("os_case",new,["checks::os_lifecycle_result("]),
    ("os_lifecycle_result",chk,['"os.abnormal.forbidden"','"os.interim.forbidden"',"count(pred)!=1"]),
    ("wire_case",new,["checks::wire_journal_result("]),
    ("wire_journal_result",chk,['"wire.journal.operation"','"wire.journal.duplicate"','"wire.journal.missing"','"wire.journal.order"',"wire_write_result(","wire_receive_result(","wire_status_result("]),
    ("delivery_mutation",new,["checks::route_result(","Err(reason)"]),
    ("extra_os_control",new,["checks::os_lifecycle_result(","Err(reason)"]),
    ("wire_journal_mutation",new,["c.verify()","Err(reason)"]),
]:
    check(all(t in definition(source,fn) for t in tokens),f"static shared-checker linkage: {fn}")
print("STATIC ONLY: no Rust compilation, test collection/execution, CI, product coverage or real socket/OS/model execution.")
