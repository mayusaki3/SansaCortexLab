"""AZ-05-04-P01..P12: guest program, output envelope, and expected values."""
import builtins
import io
import json
import os
import subprocess
from pathlib import Path
from types import SimpleNamespace

import pytest

from conftest import ROOT, ENVIRONMENT, SECRET_SENTINEL, frame, frame_payload, wrapped

PROBE = ROOT / "probe.sh"
ERROR = {"schema_version": 1, "status": "ERROR", "reason": "PROBE_READ_FAILED"}


@pytest.fixture(scope="session")
def probe_source(tmp_path_factory):
    """Extract the exact heredoc body once so coverage uses one stable filename."""
    assert PROBE.is_file(), "AZ-05-06 target missing: probe.sh"
    body = PROBE.read_text().split("<<'PY'\n",1)[1].rsplit("\nPY",1)[0] + "\n"
    extracted = tmp_path_factory.mktemp("probe_source") / "probe_exact.py"
    extracted.write_bytes(body.encode("utf-8"))
    return extracted, compile(extracted.read_bytes(), str(extracted), "exec")


@pytest.fixture
def guest(monkeypatch, capsys, probe_source):
    """Execute the exact guest program with synthetic VM system reads."""
    extracted, source = probe_source
    real_open = builtins.open
    real_read = Path.read_text

    def run(release_text='ID=ubuntu\nVERSION_ID="24.04"\n', cpu=2,
            memory=7*2**30, free=60000000000, uid=0, machine="x86_64"):
        """Patch only guest reads and capture stdout, including explicit error frames."""
        def read_release():
            if isinstance(release_text, Exception):
                raise release_text
            return release_text

        def fake_open(path, *args, **kwargs):
            if str(path) == "/etc/os-release":
                return io.StringIO(read_release())
            return real_open(path, *args, **kwargs)

        def get_value(value):
            if isinstance(value, Exception):
                raise value
            return value

        with monkeypatch.context() as m:
            m.setattr(builtins, "open", fake_open)
            m.setattr(io, "open", fake_open)
            m.setattr(Path, "read_text", lambda p, *a, **k: read_release()
                      if str(p) == "/etc/os-release" else real_read(p, *a, **k))
            m.setattr(os, "uname", lambda: SimpleNamespace(machine=get_value(machine)))
            m.setattr(os, "cpu_count", lambda: get_value(cpu))
            m.setattr(os, "sysconf", lambda key: 1 if key in ("SC_PAGE_SIZE","SC_PAGESIZE")
                      else get_value(memory))
            m.setattr(os, "statvfs", lambda p: SimpleNamespace(f_bavail=get_value(free), f_frsize=1))
            m.setattr(os, "geteuid", lambda: get_value(uid))
            try:
                exec(source, {"__name__": "__main__", "__file__": str(extracted)})
            except SystemExit as exc:
                assert exc.code in (None, 0, 1)
        captured = capsys.readouterr()
        assert SECRET_SENTINEL not in captured.out + captured.err
        assert captured.err == ""
        lines = captured.out.splitlines()
        assert len(lines) == 3 and lines[0] == "SCL_PROBE_V1_BEGIN" and lines[2] == "SCL_PROBE_V1_END"
        assert len(captured.out.encode("utf-8")) <= 1024
        return json.loads(lines[1])

    return run


def test_P01_guest_valid(guest):
    """AZ-05-04-P01: exact guest Python output."""
    assert guest() == frame_payload()


def test_P02_os_release_safe(guest):
    """AZ-05-04-P02: data-only parse and unrelated keys ignored."""
    assert guest(release_text='ID="ubuntu"\nVERSION_ID=24.04\nOTHER=$(echo NO_RUN)\n') == frame_payload()


@pytest.mark.parametrize("release_text", ["ID=ubuntu\n", "ID=ubuntu\nID=other\nVERSION_ID=24.04\n",
                                         OSError(SECRET_SENTINEL)])
def test_P02_os_release_error(guest, release_text):
    """AZ-05-04-P02: malformed or unreadable required data gives fixed error."""
    assert guest(release_text=release_text) == ERROR


@pytest.mark.parametrize("overrides", [{"cpu":None}, {"cpu":0}, {"cpu":True},
    {"memory":OSError(SECRET_SENTINEL)}, {"free":OSError(SECRET_SENTINEL)},
    {"uid":OSError(SECRET_SENTINEL)}, {"machine":"bad machine"}, {"free":-1}])
def test_P03_guest_error(guest, overrides):
    """AZ-05-04-P03: invalid guest reads cannot produce success or leak exceptions."""
    assert guest(**overrides) == ERROR


def test_P04_parse_valid(verify):
    """AZ-05-04-P04: one complete expected Azure envelope."""
    assert verify.parse_probe(wrapped()) == frame_payload()


@pytest.mark.parametrize("payload", [{}, {"value":[]}, {"value":{}}, {"value":[None]},
    {"value":[{},{}]}, {"value":[{"code":"ProvisioningState/failed","level":"Info","message":"x"}]},
    {"value":[{"code":"ProvisioningState/succeeded","level":"Error","message":"x"}]},
    {"value":[{"code":"ProvisioningState/succeeded","level":"Info","message":False}]}])
def test_P05_envelope_invalid(verify, payload):
    """AZ-05-04-P05: absent, ambiguous, or failed service envelope."""
    with pytest.raises(verify.CliError):
        verify.parse_probe(payload)


@pytest.mark.parametrize("change", ["prefix", "stdout", "stderr", "duplicate", "wrong-order", "extra", "nonempty-error"])
def test_P06_wrapper_invalid(verify, change):
    """AZ-05-04-P06: envelope framing is strict; stderr must be empty."""
    payload = wrapped()
    message = payload["value"][0]["message"]
    if change == "prefix":
        message = message.replace("Enable succeeded:", "unknown:")
    elif change == "stdout":
        message = message.replace("[stdout]", "")
    elif change == "stderr":
        message = message.replace("[stderr]", "")
    elif change == "duplicate":
        message = message.replace("[stdout]", "[stdout]\n[stdout]")
    elif change == "wrong-order":
        message = message.replace("[stdout]", "[stderr]").replace("[stderr]", "[stdout]", 1)
        message = "[stderr]\n" + message
    elif change == "extra":
        message = message.replace("SCL_PROBE_V1_END", "SCL_PROBE_V1_END\nextra")
    else:
        message += "error"
    payload["value"][0]["message"] = message
    with pytest.raises(verify.CliError):
        verify.parse_probe(payload)


@pytest.mark.parametrize("stdout", ["", frame(frame_payload())[:-7],
    frame(frame_payload())*2, frame(frame_payload()).replace("SCL_PROBE_V1_BEGIN","BAD")])
def test_P07_truncated_frame(verify, stdout):
    """AZ-05-04-P07: incomplete or duplicate frame is UNKNOWN."""
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(stdout=stdout))


def test_P07_size_and_trailing(verify):
    """AZ-05-04-P07: frame bytes inclusive boundary, wrapper trailing empty line allowed."""
    data = frame_payload()
    base = frame(data)
    body = base.splitlines()
    padded = body[0] + "\n" + body[1] + " "*(1024-len(base.encode())) + "\n" + body[2] + "\n"
    assert len(padded.encode()) == 1024
    assert verify.parse_probe(wrapped(stdout=padded)) == data
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(stdout=padded.replace(body[1], body[1]+" ")))
    assert verify.parse_probe(wrapped(stdout=base+"\n")) == data


@pytest.mark.parametrize("payload", [frame_payload(schema_version=True), frame_payload(status="BAD"),
    frame_payload(logical_cpus=2.0), frame_payload(logical_cpus=True),
    frame_payload(logical_cpus=None), frame_payload(extra="x"),
    {k:v for k,v in frame_payload().items() if k != "memory_bytes"}])
def test_P08_schema(verify, payload):
    """AZ-05-04-P08: exact field set, types and schema."""
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(payload))


@pytest.mark.parametrize("raw", ['{"schema_version":1,"schema_version":1}', '{"x":NaN}'])
def test_P08_duplicate_json(verify, raw):
    """AZ-05-04-P08: duplicate keys and nonstandard numbers rejected."""
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(stdout="SCL_PROBE_V1_BEGIN\n"+raw+"\nSCL_PROBE_V1_END\n"))


@pytest.mark.parametrize("overrides", [{"machine":"a"*65}, {"machine":"a b"},
    {"logical_cpus":0}, {"memory_bytes":-1}, {"effective_uid":2**64}, {"root_free_bytes":-1}])
def test_P09_range_invalid(verify, overrides):
    """AZ-05-04-P09: enforce type, ASCII length and unsigned integer boundaries."""
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(frame_payload(**overrides)))


@pytest.mark.parametrize("overrides", [{"machine":"a"*64}, {"effective_uid":2**64-1}, {"root_free_bytes":0}])
def test_P09_range_valid(verify, overrides):
    """AZ-05-04-P09: values in type bounds are retained even if unexpected."""
    data = frame_payload(**overrides)
    assert verify.parse_probe(wrapped(data)) == data


def test_P10_explicit_error(verify):
    """AZ-05-04-P10: explicit guest ERROR has known terminal status."""
    assert verify.parse_probe(wrapped(ERROR)) == ERROR
    assert verify.evaluate_probe(ERROR) == ("FAIL", "PROBE_READ_FAILED")
    for bad in ({**ERROR, "reason":"OTHER"}, {**ERROR, "extra":True}):
        with pytest.raises(verify.CliError):
            verify.parse_probe(wrapped(bad))


@pytest.mark.parametrize("overrides,status", [({}, "PASS"), ({"os_id":"debian"},"FAIL"),
    ({"os_version":"22.04"},"FAIL"), ({"machine":"aarch64"},"FAIL"),
    ({"logical_cpus":1},"FAIL"), ({"memory_bytes":6*2**30},"PASS"),
    ({"memory_bytes":8*2**30},"PASS"), ({"memory_bytes":6*2**30-1},"FAIL"),
    ({"memory_bytes":8*2**30+1},"FAIL"), ({"root_free_bytes":0},"FAIL"),
    ({"effective_uid":1000},"FAIL")])
def test_P11_evaluation(verify, overrides, status):
    """AZ-05-04-P11: distinguish parsed environment from expected values."""
    assert verify.evaluate_probe(frame_payload(**overrides)) == (
        status, "NONE" if status == "PASS" else "PROBE_VALUE_MISMATCH")


def test_P12_actual_wrapper():
    """AZ-05-04-P12: actual fixed shell wrapper executes locally, without Azure."""
    assert PROBE.is_file(), "AZ-05-06 target missing: probe.sh"
    subprocess.run(["bash","-n",str(PROBE)], check=True, capture_output=True, timeout=5)
    out = subprocess.run(["bash",str(PROBE)], capture_output=True, text=True, timeout=5,
                         env={"PATH":os.defpath, "LC_ALL":"C"})
    assert out.returncode in (0,1) and not out.stderr
    contents = out.stdout.splitlines()
    assert contents[0] == "SCL_PROBE_V1_BEGIN" and contents[-1] == "SCL_PROBE_V1_END"
    assert len(contents) == 3 and len(out.stdout.encode()) <= 1024
    value = json.loads(contents[1])
    assert value["schema_version"] == 1 and value["status"] in ("OK","ERROR")


@pytest.mark.parametrize("release_text", ['ID="ubuntu\nVERSION_ID=24.04\n',
                                          'ID=ubuntu"\nVERSION_ID=24.04\n',
                                          "ID='ubuntu\"\nVERSION_ID=24.04\n"])
def test_C13_guest_quotes(guest, release_text):
    """AZ-05-06-C13: malformed OS release quoting is not valid data."""
    assert guest(release_text=release_text) == ERROR


def test_C14_frame_separators(verify):
    """AZ-05-06-C14: line boundaries must be real newline delimiters."""
    raw = frame(frame_payload()).replace("\n", "\v")
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(stdout=raw))


def test_C15_sanitized_probe_diagnostics(verify, capsys):
    """AZ-05-06-C15: log fixed envelope categories only, not raw Azure data."""
    for payload in ({}, wrapped(stdout="bad"+SECRET_SENTINEL),
                    wrapped(stdout=frame(frame_payload())+"x"*1024),
                    wrapped(frame_payload(machine="bad "+SECRET_SENTINEL))):
        with pytest.raises(verify.CliError):
            verify.parse_probe(payload)
    output = capsys.readouterr().err
    assert "PROBE_UNKNOWN:" in output
    assert SECRET_SENTINEL not in output


def test_C16_crlf_frame_size(verify):
    """AZ-05-06-C16: count actual CRLF bytes at the inclusive frame limit."""
    data = frame_payload()
    base = frame(data).replace("\n", "\r\n")
    lines = base.split("\r\n")
    exact = "\r\n".join([lines[0], lines[1]+" "*(1024-len(base.encode())), lines[2], ""])
    assert len(exact.encode()) == 1024
    assert verify.parse_probe(wrapped(stdout=exact)) == data
    with pytest.raises(verify.CliError):
        verify.parse_probe(wrapped(stdout=exact.replace(lines[1], lines[1]+" ")))
