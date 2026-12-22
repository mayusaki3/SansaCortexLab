#!/bin/bash
# Read only the approved guest environment attributes.
python3 - <<'PY'
import json
import os
import re

try:
    # Parse os-release as data, never as shell source.
    fields = {}
    with open("/etc/os-release", encoding="utf-8") as source:
        for line in source:
            key, _, value = line.strip().partition("=")
            if key in ("ID", "VERSION_ID"):
                if key in fields:
                    raise ValueError()
                # Require paired quotes (or an unquoted ASCII token).
                token = re.fullmatch(r"""(["']?)([A-Za-z0-9._-]{1,64})\1""", value)
                if token is None:
                    raise ValueError()
                fields[key] = token[2]
    disk = os.statvfs("/")
    strings = (fields["ID"], fields["VERSION_ID"], os.uname().machine)
    numbers = (os.cpu_count(), os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE"),
               disk.f_bavail * disk.f_frsize, os.geteuid())
    if not all(isinstance(v, str) and re.fullmatch(r"[A-Za-z0-9._-]{1,64}", v) for v in strings):
        raise ValueError()
    if not all(type(v) is int and lower <= v < 2**64 for v, lower in zip(numbers, (1, 1, 0, 0))):
        raise ValueError()
    result = {"schema_version": 1, "status": "OK", "os_id": strings[0],
              "os_version": strings[1], "machine": strings[2], "logical_cpus": numbers[0],
              "memory_bytes": numbers[1], "root_free_bytes": numbers[2], "effective_uid": numbers[3]}
except Exception:
    # Do not disclose the underlying read error or any raw operating system data.
    result = {"schema_version": 1, "status": "ERROR", "reason": "PROBE_READ_FAILED"}
print("SCL_PROBE_V1_BEGIN")
print(json.dumps(result, separators=(",", ":")))
print("SCL_PROBE_V1_END")
PY
