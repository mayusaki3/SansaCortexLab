#!/usr/bin/env python3
"""RT-T05-06-D: compare two checked-out revisions; no CI or Rust execution.

Arguments: BASE_ROOT CURRENT_ROOT. Verify exact product test bodies/names,
approved H names, gate AST/counts, unchanged runner inputs and shared sources.
Exit nonzero on mismatch. This is not Rust compilation or test evidence.
"""
from pathlib import Path
import ast
import hashlib
import json
import re
import sys

if len(sys.argv) != 3:
    raise SystemExit("usage: static-review.py BASE_ROOT CURRENT_ROOT")
base, work = map(Path, sys.argv[1:])
rel = Path("verification/runtime/contract-tests-i01-i06")
test = rel / "tests/integration_i01_i06.rs"
gate = rel / "verify-preimplementation.py"
plan = Path("docs/runtime/test-residual-reinforcement-plan.md")
idx = rel / "case-index.json"


def check(condition, label):
    """Fail immediately rather than produce a successful partial verdict."""
    if not condition:
        raise AssertionError(label)
    print("PASS:", label)


def names(source):
    """Extract independently discovered top-level numbered tests."""
    return re.findall(r"(?m)^#\[test\]\s*\nfn (rt_[a-z0-9_]+)\(", source)


def bodies(source):
    """Existing product tests have a top-level closing brace."""
    return {name: body for body, name in re.findall(r"(?ms)^(fn (rt_i[a-z0-9_]+)\(\)\s*\{.*?^\})", source)}


def assignments(source):
    """Extract the three gate constants and retain the full AST."""
    tree = ast.parse(source)
    values = {}
    for node in tree.body:
        if isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name):
            name = node.targets[0].id
            if name in ("HARNESS", "REINFORCEMENT", "COUNTS"):
                values[name] = ast.literal_eval(node.value)
                if name == "REINFORCEMENT":
                    node.value = ast.Constant(None)
    return tree, values


old = (base / test).read_bytes().decode("utf-8")
new = (work / test).read_bytes().decode("utf-8")
o, n = names(old), names(new)
old_prod = [name for name in o if name.startswith("rt_i")]
new_prod = [name for name in n if name.startswith("rt_i")]
check(len(old_prod) == 74 and old_prod == new_prod, "74 existing product names unchanged")
check(bodies(old) == bodies(new) and len(bodies(old)) == 74, "74 existing product test bodies byte-identical")
check([item["name"] for item in json.loads((base / idx).read_text())] == new_prod, "case-index ordered names match")
rows = re.findall(r"(?m)^\| RT-T04-H(\d+) \| RR\d+ \| `(rt_t04_h[^ `]+)` \| .*? \| (受理|拒否) \|$", (base / plan).read_text())
expected = [name for _, name, _ in rows]
check([int(number) for number, _, _ in rows] == list(range(41,108)), "approved consecutive H41-H107")
check(sum(v == "受理" for _, _, v in rows) == 15 and sum(v == "拒否" for _, _, v in rows) == 52, "approved 15 positive / 52 negative names")
old_h = [name for name in o if name.startswith("rt_t04_h")]
new_h = [name for name in n if name.startswith("rt_t04_h")]
check(len(old_h) == 40 and new_h == old_h + expected and len(n) == len(set(n)) == 181, "6 fixture + 34 prior + 67 added + 74 product = 181 exact names")
g0, g1 = (base/gate).read_text(), (work/gate).read_text()
t0, d0 = assignments(g0)
t1, d1 = assignments(g1)
check(d1["HARNESS"] == d0["HARNESS"] and d1["REINFORCEMENT"] == d0["REINFORCEMENT"] + expected and len(d1["REINFORCEMENT"]) == 101 and d1["COUNTS"] == d0["COUNTS"], "gate exact names and original family counts")
check(ast.dump(t0) == ast.dump(t1), "gate AST unchanged except REINFORCEMENT")
compile(g1, str(gate), "exec")
check(True, "Python gate syntax (not executed)")
unchanged = [
    rel/".gitignore", rel/"Cargo.toml", rel/"Cargo.lock", idx, rel/"tests/target.rs",
    rel/"fixture_process.py", rel/"t04-request.json", rel/"verify-unit-coverage.py",
    Path(".github/workflows/runtime-test-integration.yml"),
    Path("verification/runtime/contract-tests/tests/support/mod.rs"),
    Path("verification/runtime/contract-tests/tests/support/target.rs"),
    Path("verification/runtime/contract-tests-u09-u27/tests/contract.rs"),
    *(Path(f"verification/runtime/{folder}/case-index.json") for folder in ("contract-tests", "contract-tests-u09-u27", "contract-tests-a01-a23")),
    *(Path(f"verification/runtime/build-preparation/p04-evidence/{name}.json") for name in ("full", "partial")),
]
for path in unchanged:
    a, b = (base/path).read_bytes(), (work/path).read_bytes()
    check(a == b, f"unchanged: {path} sha256={hashlib.sha256(a).hexdigest()}")
allowed = {test, rel/"tests/contract.rs", rel/"tests/checks.rs", rel/"tests/unix_fixture.rs", gate}
old_files = {p.relative_to(base) for p in (base/rel).rglob("*") if p.is_file()}
new_files = {p.relative_to(work) for p in (work/rel).rglob("*") if p.is_file()}
check(old_files == new_files, "crate file inventory unchanged")
changed = {p for p in old_files if (base/p).read_bytes() != (work/p).read_bytes()}
check(changed == allowed, "only five approved I test/gate source files changed")
# Check actual product call sites before the numbered tests, not a detached
# helper or control alone. This proves structural linkage, not semantic PASS.
product_helpers = new.split("// Numbered tests follow.", 1)[0]
for call in ("checks::route_result(", "checks::activity_release_result(", "checks::response_result(",
             "checks::disruption_result(", "checks::os_lifecycle_result(", "checks::wire_receive_result(",
             "checks::wire_write_result("):
    check(call in product_helpers, f"product helper linkage: {call}")
check("let record=&report.inference[i]" not in product_helpers and "original=&o.raw_responses" not in product_helpers, "prior position/self-derived original removed")
check("Err(reason)" in new and "disruption_mutation(" in new and "a_mutation(" in new and "edit_mutation(" in new and "os_mutation(" in new and "wire_mutation(" in new, "explicit reason controls use shared validators")
print("STATIC ONLY: no Rust compilation, test collection/execution, CI, product coverage or real OS/model execution.")
