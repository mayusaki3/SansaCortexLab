#!/usr/bin/env python3
"""RT-P05-03..06: fixed offline llama-server verification (not product code).

Arguments: configuration JSON, source directory, empty build directory,
evidence directory, and expected non-root UID. Errors exit nonzero.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

cfg_path, source, build, evidence = map(Path, sys.argv[1:5])
cfg = json.loads(cfg_path.read_text())
uid = int(sys.argv[5])
evidence.mkdir(parents=True, exist_ok=True)


def require(condition, reason):
    """Reject a violated verification condition, without weakening it."""
    if not condition:
        raise RuntimeError(reason)


def run(name, args, cwd=None):
    """Run an argv command, persist complete combined output, and reject failure."""
    with (evidence / name).open("w") as out:
        result = subprocess.run(args, cwd=cwd, stdout=out, stderr=subprocess.STDOUT)
    value = (evidence / name).read_text(errors="replace")
    if result.returncode:
        print(value[-8000:], flush=True)
        raise RuntimeError(f"{name}: exit {result.returncode}")
    return value


def digest(path):
    """SHA-256 of a file, streaming to avoid a large in-memory copy."""
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def clean_source(suffix):
    """Verify the fixed tree and that tracked/untracked inputs are unchanged."""
    require(run("source-status-" + suffix, ["git", "-C", str(source), "status", "--porcelain", "--untracked-files=all"]).strip() == "", "changed source")
    require(run("source-ignored-" + suffix, ["git", "-C", str(source), "ls-files", "--others", "--ignored", "--exclude-standard"]).strip() == "", "ignored source changes")
    require(run("source-commit-" + suffix, ["git", "-C", str(source), "rev-parse", "HEAD"]).strip() == cfg["source"]["commit"], "commit mismatch")
    require(run("source-tree-" + suffix, ["git", "-C", str(source), "rev-parse", "HEAD^{tree}"]).strip() == cfg["source"]["tree"], "tree mismatch")


def main():
    """Run the offline configure, compile, ELF inspection and CLI smoke."""
    require(os.getuid() == uid != 0 and os.geteuid() == uid, "unexpected privileged identity")
    interfaces = Path("/proc/net/dev").read_text()
    routes = Path("/proc/net/route").read_text()
    (evidence / "isolation.txt").write_text(f"uid={uid}\n{interfaces}\n{routes}")
    links = json.loads(run("net-links.json", ["ip", "-j", "link", "show"]))
    ipv4 = json.loads(run("net-routes-v4.json", ["ip", "-j", "-4", "route", "show", "table", "all"]))
    ipv6 = json.loads(run("net-routes-v6.json", ["ip", "-j", "-6", "route", "show", "table", "all"]))
    require([link["ifname"] for link in links] == ["lo"], "external interface present")
    require([line.split(":")[0].strip() for line in interfaces.splitlines()[2:]] == ["lo"], "external proc interface present")
    require(not ipv4 and not ipv6, "route exists in isolated namespace")
    clean_source("before")
    require(not build.exists(), "build directory already exists")
    compiler = cfg["compiler"]
    opts = {key: "ON" if value else "OFF" for key, value in cfg["options"].items()}
    expected = dict(opts, CMAKE_BUILD_TYPE=cfg["build_type"], CMAKE_GENERATOR=cfg["generator"],
                    CMAKE_C_COMPILER=compiler["c"], CMAKE_CXX_COMPILER=compiler["cxx"],
                    CMAKE_MAKE_PROGRAM=compiler["ninja"],
                    CMAKE_C_FLAGS=cfg["base_flags"], CMAKE_CXX_FLAGS=cfg["base_flags"])
    args = ["/usr/local/bin/cmake", "-S", str(source), "-B", str(build),
            "-G", cfg["generator"]] + [
                "-D" + k + "=" + v for k, v in expected.items() if k != "CMAKE_GENERATOR"]
    (evidence / "configure-argv.json").write_text(json.dumps(args, indent=2) + "\n")
    configure = run("configure.log", args)
    cache = (build / "CMakeCache.txt").read_text()
    (evidence / "CMakeCache.txt").write_text(cache)
    parsed = dict(re.findall(r"^([^#/\n][^:\n]*):[^=\n]+=(.*)$", cache, re.M))
    for key, value in expected.items():
        actual = parsed.get(key)
        if key in ("CMAKE_C_COMPILER", "CMAKE_CXX_COMPILER", "CMAKE_MAKE_PROGRAM"):
            require(actual and Path(actual).resolve() == Path(value).resolve(), f"{key}: {actual}")
        else:
            require(actual == value, f"{key}: {actual} != {value}")
    # Check every generated translation unit plus the exact target command plan.
    plan = (build / "compile_commands.json").read_text()
    (evidence / "compile_commands.json").write_text(plan)
    entries = json.loads(plan)
    allowed = set(shlex.split(cfg["base_flags"]) + cfg["cpu_flags"])
    base = set(shlex.split(cfg["base_flags"]))
    cpu_count = 0
    for entry in entries:
        argv = entry.get("arguments") or shlex.split(entry["command"])
        flags = {s for s in argv if s.startswith("-m")}
        require(flags <= allowed and base <= flags, f"unexpected ISA flags: {entry['file']}: {flags}")
        require(Path(argv[0]).resolve() in {Path(compiler["c"]).resolve(), Path(compiler["cxx"]).resolve()}, f"compiler: {argv[0]}")
        if "ggml-cpu.dir" in entry.get("command", " ".join(argv)):
            cpu_count += 1
            require(set(cfg["cpu_flags"]) <= flags, f"CPU flags absent: {entry['file']}")
    require(cpu_count > 0 and len(entries) > cpu_count, "incomplete compile plan")
    commands = run("target-commands.txt", [compiler["ninja"], "-C", str(build), "-t", "commands", cfg["target"]])
    require("bin/llama-server" in commands, "missing server target")
    # Inspect shell-tokenized flags in the actual target plan as well.
    for line in commands.splitlines():
        unexpected = {s for s in shlex.split(line) if s.startswith("-m")} - allowed
        require(not unexpected, f"unexpected target flags {unexpected}")
    print(f"RT-P05-03 PASS: compile_units={len(entries)} cpu_units={cpu_count}", flush=True)
    build_log = run("build.log", ["/usr/local/bin/cmake", "--build", str(build), "--target", cfg["target"], "--parallel", str(cfg["parallel"])])
    require("UI: embedded 0 assets" in build_log, "UI asset count not confirmed")
    binary = build / "bin" / cfg["target"]
    require(binary.is_file() and os.access(binary, os.X_OK), "missing executable")
    clean_source("after")
    print("RT-P05-04 PASS", flush=True)
    header = run("elf-header.txt", ["readelf", "-h", str(binary)])
    notes = run("elf-notes.txt", ["readelf", "-n", str(binary)])
    dynamic = run("elf-dynamic.txt", ["readelf", "-d", str(binary)])
    run("elf-versions.txt", ["readelf", "--version-info", str(binary)])
    require("Advanced Micro Devices X86-64" in header and "ELF64" in header, "not x86-64 ELF")
    require("x86-64-v4" not in notes, "upper ISA note")
    allowed_libs = {"libc.so.6", "libm.so.6", "libstdc++.so.6", "libgcc_s.so.1", "libpthread.so.0", "libdl.so.2", "librt.so.1", "libatomic.so.1", "ld-linux-x86-64.so.2"}
    needed = re.findall(r"\(NEEDED\).*?\[([^\]]+)\]", dynamic)
    require(set(needed) <= allowed_libs and needed, f"unexpected NEEDED {needed}")
    require("(RPATH)" not in dynamic and "(RUNPATH)" not in dynamic, "embedded library search path")
    linked = run("ldd.txt", ["ldd", str(binary)])
    require("not found" not in linked, "unresolved library")
    libs = []
    for line in linked.splitlines():
        match = re.search(r"(?:=>\s+)?(/\S+)\s+\(", line)
        if match:
            path = Path(match.group(1)).resolve()
            require(path.name in allowed_libs or line.strip().split()[0] in allowed_libs, f"unexpected library {line}")
            libs.append({"path": str(path), "sha256": digest(path)})
    require(libs, "missing resolved libraries")
    run("packages.txt", ["dpkg-query", "-W", "libc6", "libstdc++6", "libgcc-s1", "libatomic1", "binutils", "gcc-13", "g++-13"])
    # Supplementary search for high ISA register/opcode indicators, not full decoding proof.
    with (evidence / "isa-indicators.txt").open("w") as out:
        process = subprocess.Popen(["objdump", "-d", "--no-show-raw-insn", str(binary)], stdout=subprocess.PIPE, text=True)
        count = 0
        for line in process.stdout:
            if re.search(r"%zmm\d+|%k[0-7]\b|%tmm[0-7]\b|\b(?:vpdpbusd|vpdpwssd|vpdpbusds|vpdpwssds|tileloadd|tilestored|tdpbf16ps|tdpbssd|ldtilecfg|tilerelease)\b", line):
                out.write(line)
                count += 1
        require(process.wait() == 0, "objdump error")
    require(count == 0, f"{count} upper ISA indicators")
    print("RT-P05-05 PASS", flush=True)
    version = run("version.txt", [str(binary), "--version"])
    require(cfg["source"]["commit"][:7] in version, "version commit mismatch")
    help_text = run("help.txt", [str(binary), "--help"])
    for flag in ("--model", "--threads", "--ctx-size", "--parallel", "--host", "--port", "--no-webui", "--n-gpu-layers", "--list-devices", "--alias", "--threads-batch", "--device", "--no-context-shift"):
        require(flag in help_text, f"missing CLI option: {flag}")
    devices = run("devices.txt", [str(binary), "--list-devices"])
    require(re.search(r"Available devices:\s*\(none\)", devices), "unexpected offload devices")
    print("RT-P05-06 PASS", flush=True)
    manifest = {"source": cfg["source"], "config_sha256": digest(cfg_path),
                "binary": binary.name, "size": binary.stat().st_size,
                "sha256": digest(binary), "needed": needed, "libraries": libs,
                "compile_units": len(entries), "cpu_units": cpu_count,
                "upper_isa_indicators": count, "version": version.strip(),
                "devices": devices.strip()}
    (evidence / "binary-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps(manifest, indent=2), flush=True)


if __name__ == "__main__":
    main()
