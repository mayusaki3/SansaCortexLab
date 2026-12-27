#!/usr/bin/env python3
"""RT-P02: verify a fixed Cargo lock, archives, source index and OSV evidence.

This is preparation-test code, not SansaCortexLab product logic.
Arguments: evidence directory, isolated CARGO_HOME.
Exit 0 only if validation finishes without an item awaiting review.
"""
import concurrent.futures
import datetime
import hashlib
import json
import re
import sys
import tarfile
import tomllib
import urllib.parse
import urllib.request
from pathlib import Path

DIRECT = {
    "serde": "1.0.230",
    "serde_json": "1.0.157",
    "sha2": "0.11.3",
    "reqwest": "0.13.5",
}
ROOT = "scl-runtime-dependency-probe"
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
TARGET = "x86_64-unknown-linux-gnu"
RUST = (1, 101, 0)
OSV = "https://api.osv.dev/v1"
CONTROL = {"package": {"name": "lz4-sys", "ecosystem": "crates.io"}, "version": "1.9.3"}


def require(condition, message):
    """Reject missing or contradictory evidence without filling defaults."""
    if not condition:
        raise ValueError(message)


def write_json(path, value):
    """Persist machine-readable evidence with stable key ordering."""
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False, sort_keys=True) + "\n",
                    encoding="utf-8")


def sha256_file(path):
    """Calculate the SHA-256 of an actual file without loading it all into RAM."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def request_json(url, payload=None):
    """Fetch only an explicit public HTTPS source; timeout on network failure."""
    body = None if payload is None else json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(url, data=body, headers={
        "User-Agent": "SansaCortexLab-RT-P02/1",
        "Accept": "application/json",
        "Content-Type": "application/json",
    })
    with urllib.request.urlopen(req, timeout=30) as response:
        raw = response.read(16 * 1024 * 1024 + 1)
    require(len(raw) <= 16 * 1024 * 1024, "oversize response")
    return json.loads(raw)


def index_path(name):
    """Return the Cargo registry-specified sparse index path for a crate name."""
    require(re.fullmatch(r"[A-Za-z0-9_-]+", name) is not None, "invalid crate name")
    n = name.lower()
    if len(n) == 1:
        return "1/" + n
    if len(n) == 2:
        return "2/" + n
    if len(n) == 3:
        return "3/" + n[0] + "/" + n
    return n[:2] + "/" + n[2:4] + "/" + n


def registry_entries(name, versions):
    """Read official sparse-index records; compare only exact locked versions."""
    url = "https://index.crates.io/" + index_path(name)
    req = urllib.request.Request(url, headers={"User-Agent": "SansaCortexLab-RT-P02/1"})
    with urllib.request.urlopen(req, timeout=30) as response:
        raw = response.read(16 * 1024 * 1024 + 1)
    require(len(raw) <= 16 * 1024 * 1024, f"oversize index for {name}")
    records = {}
    for line in raw.splitlines():
        obj = json.loads(line)
        if obj.get("vers") in versions:
            require(obj["vers"] not in records, f"duplicate index entry {name}")
            require(obj.get("name", "").lower() == name.lower(), "index name mismatch")
            records[obj["vers"]] = obj
    require(set(records) == versions, f"missing index versions for {name}")
    return name, records


def rust_tuple(value):
    """Parse a numeric Cargo rust-version; unknown format is a review item."""
    if not value:
        return None
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]+){1,2}", value):
        raise ValueError(f"unexpected rust-version {value!r}")
    parts = tuple(int(v) for v in value.split("."))
    return parts + (0,) * (3 - len(parts))


def graph(metadata):
    """Return root and reachable resolved nodes for the supplied Cargo graph."""
    resolve = metadata["resolve"]
    root = resolve["root"]
    nodes = {n["id"]: n for n in resolve["nodes"]}
    pkgs = {p["id"]: p for p in metadata["packages"]}
    require(root in nodes and pkgs[root]["name"] == ROOT, "bad graph root")
    visited, pending = set(), [root]
    while pending:
        node = pending.pop()
        if node in visited:
            continue
        require(node in nodes and node in pkgs, "missing graph node")
        visited.add(node)
        pending.extend(nodes[node]["dependencies"])
    return root, nodes, pkgs, visited


def archive_info(archive, name, version):
    """Inspect archive metadata and license/notice files without extracting code."""
    prefix = f"{name}-{version}/"
    notices = {}
    with tarfile.open(archive, "r:gz") as package:
        members = package.getmembers()
        manifest = package.getmember(prefix + "Cargo.toml")
        require(manifest.isfile() and manifest.size <= 4 * 1024 * 1024, "bad manifest")
        with package.extractfile(manifest) as stream:
            m = tomllib.loads(stream.read().decode("utf-8"))["package"]
        require((m["name"], m["version"]) == (name, version), "archive identity mismatch")
        explicit = m.get("license-file")
        if explicit:
            # Cargo may place a supplied license file at another location in the archive.
            explicit = str(explicit).removeprefix("./")
        for item in members:
            if not item.isfile() or not item.name.startswith(prefix):
                continue
            relative = item.name[len(prefix):]
            base = relative.rsplit("/", 1)[-1].upper()
            if re.match(r"^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE|COPYRIGHT)(?:$|[-_.])", base) or relative == explicit:
                require(item.size <= 4 * 1024 * 1024, f"oversize notice {name}")
                with package.extractfile(item) as stream:
                    digest = hashlib.sha256(stream.read()).hexdigest()
                notices[relative] = digest
    return m.get("license"), explicit, m.get("rust-version"), notices


def main():
    """Execute P02 evidence checks against Cargo-produced local files."""
    evidence, cargo_home = Path(sys.argv[1]), Path(sys.argv[2])
    lock_path = evidence / "Cargo.lock"
    lock = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    packages = lock["package"]
    roots = [p for p in packages if p.get("source") is None]
    require(len(roots) == 1 and roots[0]["name"] == ROOT and roots[0]["version"] == "0.0.0",
            "unexpected local package")
    locked = [p for p in packages if p.get("source") is not None]
    keys = [(p["name"], p["version"]) for p in locked]
    require(len(keys) > len(DIRECT) and len(set(keys)) == len(keys), "bad lock identity")
    for p in locked:
        require(p["source"] == REGISTRY, f"unexpected registry {p['name']}")
        require(re.fullmatch("[a-f0-9]{64}", p.get("checksum", "")) is not None,
                f"bad lock checksum {p['name']}")
    all_meta = json.loads((evidence / "metadata-all.json").read_text())
    target_meta = json.loads((evidence / "metadata-linux.json").read_text())
    root, nodes, pkgs, active = graph(target_meta)
    _, all_nodes, all_pkgs, all_active = graph(all_meta)
    direct = {pkgs[i]["name"]: pkgs[i]["version"] for i in nodes[root]["dependencies"]}
    require(direct == DIRECT, f"unexpected directly resolved dependencies: {direct}")
    active_keys = {(pkgs[i]["name"], pkgs[i]["version"]): i for i in active if i != root}
    require(set(active_keys).issubset(set(keys)), "active graph not in lock")
    request_id = next(i for i in nodes[root]["dependencies"] if pkgs[i]["name"] == "reqwest")
    req_features = set(nodes[request_id]["features"])
    require("blocking" in req_features, "reqwest blocking missing")
    require(not any(x in req_features for x in (
        "default", "default-tls", "native-tls", "rustls", "__tls", "__rustls",
        "http2", "system-proxy")), f"unexpected reqwest feature: {req_features}")
    require("derive" in next(nodes[i]["features"] for i in nodes[root]["dependencies"]
                             if pkgs[i]["name"] == "serde"), "serde derive missing")
    print("RT-P02-02 PASS: direct manifest/lock/graph identities", flush=True)

    by_name = {}
    for name, version in keys:
        by_name.setdefault(name, set()).add(version)
    index = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(registry_entries, name, versions)
                   for name, versions in sorted(by_name.items())]
        for future in concurrent.futures.as_completed(futures):
            name, records = future.result()
            for version, entry in records.items():
                index[(name, version)] = entry
    rows, blockers = [], []
    for p in locked:
        name, version, checksum = p["name"], p["version"], p["checksum"]
        key = name, version
        entry = index[key]
        require(entry.get("cksum") == checksum, f"index checksum mismatch {key}")
        require(isinstance(entry.get("yanked"), bool), f"yank status missing {key}")
        if entry["yanked"]:
            blockers.append(f"yanked: {name} {version}")
        # Isolated CARGO_HOME has only the registry downloaded by cargo fetch.
        archives = list((cargo_home / "registry" / "cache").glob(f"*/{name}-{version}.crate"))
        require(len(archives) == 1, f"missing or ambiguous downloaded archive {key}")
        actual = sha256_file(archives[0])
        require(actual == checksum, f"download checksum mismatch {key}")
        license_id, license_file, msrv, notices = archive_info(archives[0], name, version)
        if not license_id and not license_file:
            blockers.append(f"license declaration missing: {name} {version}")
        if not notices:
            blockers.append(f"license/notice text needs review: {name} {version}")
        node_id = active_keys.get(key)
        actual_msrv = rust_tuple(msrv)
        if node_id and actual_msrv and actual_msrv > RUST:
            blockers.append(f"active crate MSRV exceeds 1.101.0: {name} {version} {msrv}")
        if node_id:
            require(pkgs[node_id].get("license") == license_id,
                    f"active metadata license mismatch {key}")
        rows.append({
            "name": name, "version": version, "registry": p["source"],
            "lock_checksum": checksum, "index_checksum": entry["cksum"],
            "archive_sha256": actual, "yanked": entry["yanked"],
            "active_linux": node_id is not None, "features_linux": nodes[node_id]["features"] if node_id else [],
            "rust_version": msrv, "index_rust_version": entry.get("rust_version"),
            "license": license_id, "license_file": license_file, "notice_sha256": notices,
        })
    rows.sort(key=lambda row: (row["name"], row["version"]))
    index_blockers = [b for b in blockers if b.startswith(("yanked:", "active crate"))]
    license_blockers = [b for b in blockers if b.startswith("license")]
    write_json(evidence / "dependency-manifest.json", {
        "target": TARGET, "lock_sha256": sha256_file(lock_path),
        "direct": DIRECT, "reqwest_features_linux": sorted(req_features),
        "lock_registry_packages": len(rows), "linux_reachable_registry_packages": len(active_keys),
        "all_platform_graph_reachable_packages_including_root": len(all_active),
        "packages": rows,
    })
    print("RT-P02-03 " + ("REVIEW_REQUIRED" if index_blockers else "PASS"), flush=True)
    print("RT-P02-04 " + ("REVIEW_REQUIRED" if license_blockers else "EVIDENCE_COLLECTED"), flush=True)
    queries = [{"package": {"name": r["name"], "ecosystem": "crates.io"},
                "version": r["version"]} for r in rows]
    # Positive control is not part of the dependency findings.
    all_queries = [CONTROL] + queries
    answers = request_json(OSV + "/querybatch", {"queries": all_queries})["results"]
    require(isinstance(answers, list) and len(answers) == len(all_queries), "OSV response count mismatch")
    require(all(isinstance(item, dict) and not item.get("next_page_token") for item in answers),
            "OSV pagination or invalid response; do not report full scan")
    require(bool(answers[0].get("vulns")), "OSV known-positive control returned no findings")
    findings, advisories = [], {}
    for row, query, answer in zip(rows, queries, answers[1:]):
        vulns = answer.get("vulns", [])
        require(isinstance(vulns, list), "invalid OSV result")
        for hit in vulns:
            ident = hit["id"]
            require(isinstance(ident, str) and len(ident) <= 200, "invalid advisory identity")
            if ident not in advisories:
                detail = request_json(OSV + "/vulns/" + urllib.parse.quote(ident, safe=""))
                require(detail.get("id") == ident, "OSV detail identity mismatch")
                advisories[ident] = detail
            findings.append({"name": row["name"], "version": row["version"],
                             "active_linux": row["active_linux"], "id": ident,
                             "withdrawn": advisories[ident].get("withdrawn")})
    write_json(evidence / "osv-evidence.json", {
        "queried_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "source": OSV + "/querybatch", "queries": all_queries, "answers": answers,
        "findings": findings, "advisories": advisories,
    })
    active_findings = [f for f in findings if not f["withdrawn"]]
    for hit in active_findings:
        blockers.append(f"OSV finding: {hit['name']} {hit['version']} {hit['id']}")
    print("RT-P02-05 " + ("REVIEW_REQUIRED" if active_findings else "PASS"), flush=True)
    license_counts = {}
    for row in rows:
        key = row["license"] or ("license-file: " + str(row["license_file"]))
        license_counts[key] = license_counts.get(key, 0) + 1
    summary = {
        "result": "REVIEW_REQUIRED" if blockers else "EVIDENCE_COLLECTED",
        "lock_sha256": sha256_file(lock_path), "registry_packages": len(rows),
        "active_linux_packages": len(active_keys), "inactive_or_other_target": len(rows) - len(active_keys),
        "archive_index_lock_checksums_matched": len(rows),
        "yanked": sum(r["yanked"] for r in rows), "license_counts": license_counts,
        "missing_notice_count": sum(not r["notice_sha256"] for r in rows),
        "osv_queries_excluding_control": len(queries), "nonwithdrawn_findings": len(active_findings),
        "reqwest_features_linux": sorted(req_features), "blockers": blockers,
        "direct": DIRECT,
    }
    write_json(evidence / "summary.json", summary)
    print(json.dumps(summary, ensure_ascii=False, sort_keys=True), flush=True)
    return 1 if blockers else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:
        print(f"RT-P02 evidence verification failed: {exc}", file=sys.stderr)
        sys.exit(2)
