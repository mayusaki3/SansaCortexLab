#!/usr/bin/env python3
"""I04 fixture only. Fixed non-networking parent and child, finite life.

Run later only under the approved dedicated test unit and nonprivileged user.
No path, PID, executable, command, signal target or duration is accepted from
input. The fixture itself never invokes systemd or changes a cgroup.
"""
import json
import os
import sys
import time


def main():
    """Report real process identities, then idle for at most 20 seconds."""
    if sys.argv[1:] or os.geteuid() == 0:
        return 2
    child = os.fork()
    if child == 0:
        time.sleep(20)
        os._exit(0)
    print(json.dumps({"parent_pid": os.getpid(), "child_pid": child}), flush=True)
    time.sleep(20)
    os.waitpid(child, 0)
    return 0


if __name__ == "__main__":
    sys.exit(main())
