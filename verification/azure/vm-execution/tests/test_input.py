"""AZ-05-04-J01..J12: strict input/configuration/context validation."""
from pathlib import Path

import pytest

from conftest import CONFIG, SECRET_SENTINEL, SHA, request, release, write_json


@pytest.mark.parametrize("n", [1, 2, 999, 1000, 999999999])
def test_J01_request_valid(verify, tmp_path, n):
    """AZ-05-04-J01: canonical positive integer sequence."""
    assert verify.load_request(write_json(tmp_path / "request.json", request(n))) == request(n)


@pytest.mark.parametrize("bad", ["AZ-05-0", "AZ-05-000", "AZ-05-0001", "AZ-05-01",
                                "AZ-05-1000000000", "AZ-05--01", "AZ-05-１２３",
                                "AZ-05-001\n", "", None, 1, True, []])
def test_J02_request_id_invalid(verify, tmp_path, bad):
    """AZ-05-04-J02: reject noncanonical sequence representations."""
    with pytest.raises(verify.InputError):
        verify.load_request(write_json(tmp_path / "request.json", {**request(), "request_id": bad}))


@pytest.mark.parametrize("bad", [None, 2, True, 1.0, "1"])
def test_J03_version(verify, tmp_path, bad):
    """AZ-05-04-J03: only exact integer 1; None represents missing version."""
    value = request()
    if bad is None:
        del value["schema_version"]
    else:
        value["schema_version"] = bad
    with pytest.raises(verify.InputError):
        verify.load_request(write_json(tmp_path / "request.json", value))


@pytest.mark.parametrize("raw", [b"", b"{}", b"[]", b"null",
    b'{"schema_version":1,"request_id":"AZ-05-001","extra":true}',
    b'{"schema_version":1,"request_id":"AZ-05-001","request_id":"AZ-05-002"}',
    b'{"schema_version":1,"request_id":"AZ-05-001"}{}'])
def test_J04_structure(verify, tmp_path, raw):
    """AZ-05-04-J04: reject missing/extra/duplicate keys and multiple documents."""
    path = tmp_path / "request.json"
    path.write_bytes(raw)
    with pytest.raises(verify.InputError):
        verify.load_request(path)


@pytest.mark.parametrize("raw", [b"\xff", b"\xef\xbb\xbf{}", b'{"a":NaN}', b'{"a":Infinity}'])
def test_J05_encoding(verify, tmp_path, raw):
    """AZ-05-04-J05: strict UTF-8 and JSON."""
    path = tmp_path / "request.json"
    path.write_bytes(raw)
    with pytest.raises(verify.InputError):
        verify.load_request(path)


def test_J05_size_and_missing(verify, tmp_path):
    """AZ-05-04-J05: limit is inclusive; missing/unreadable is not valid."""
    path = tmp_path / "request.json"
    with pytest.raises(verify.InputError):
        verify.load_request(path)
    raw = b'{"schema_version":1,"request_id":"AZ-05-001"}'
    path.write_bytes(raw + b" " * (4096 - len(raw)))
    assert verify.load_request(path) == request()
    path.write_bytes(raw + b" " * (4097 - len(raw)))
    with pytest.raises(verify.InputError):
        verify.load_request(path)
    with pytest.raises(verify.InputError):
        verify.load_request(tmp_path)


@pytest.mark.parametrize("basis,run", [("RESULT", "123"), ("RECOVERY", "123"), ("RECOVERY", None)])
def test_J06_release_valid(verify, tmp_path, basis, run):
    """AZ-05-04-J06/J07: recovery alone may have an unknown run ID."""
    value = release(basis=basis, run_id=run)
    assert verify.load_release(write_json(tmp_path / "release.json", value)) == value


@pytest.mark.parametrize("key,bad", [
    ("schema_version", 1.0), ("request_id", "AZ-05-000"), ("request_commit", "bad"),
    ("request_commit", "A"*40), ("run_id", None), ("run_id", 1), ("run_id", "0"),
    ("run_id", "01"), ("run_id", "9"*21), ("disposition", "BLOCKED"),
    ("basis", "MANUAL"), ("confirmed_at", "2026-02-30T00:00:00Z"),
    ("confirmed_at", "2026-12-23T00:00:00+00:00"), ("unknown", True)])
def test_J07_release_invalid(verify, tmp_path, key, bad):
    """AZ-05-04-J07: reject invalid release evidence."""
    with pytest.raises(verify.InputError):
        verify.load_release(write_json(tmp_path / "release.json", release(**{key: bad})))


@pytest.mark.parametrize("key", list(release()))
def test_J07_release_missing(verify, tmp_path, key):
    """AZ-05-04-J07: all release fields are required."""
    value = release()
    del value[key]
    with pytest.raises(verify.InputError):
        verify.load_release(write_json(tmp_path / "release.json", value))


def test_J07_release_duplicate(verify, tmp_path):
    """AZ-05-04-J07: duplicate release keys cannot override evidence."""
    path = tmp_path / "release.json"
    path.write_text('{"schema_version":1,"schema_version":1}')
    with pytest.raises(verify.InputError):
        verify.load_release(path)


def test_J08_config(verify):
    """AZ-05-04-J08: accepted UUIDs normalize case."""
    values = {k: v.upper() if k.endswith("_ID") else v for k, v in CONFIG.items()}
    assert verify.load_config(values) == CONFIG


@pytest.mark.parametrize("key", list(CONFIG))
@pytest.mark.parametrize("bad", [None, "", False, SECRET_SENTINEL, "--unexpected"])
def test_J09_config_invalid(verify, key, bad, capsys):
    """AZ-05-04-J09: fixed config; never echo invalid values."""
    config = dict(CONFIG)
    if bad is None:
        config.pop(key)
    else:
        config[key] = bad
    with pytest.raises(verify.InputError) as exc:
        verify.load_config(config)
    out = capsys.readouterr()
    assert SECRET_SENTINEL not in str(exc.value) + out.out + out.err


def test_J10_context_valid(verify, input_environment):
    """AZ-05-04-J10: valid GitHub push metadata accepted."""
    env, event = input_environment
    assert verify.load_context(env, event) is not None


@pytest.mark.parametrize("key,bad", [
    ("GITHUB_REPOSITORY", "other/repo"), ("GITHUB_REF", "refs/heads/main"),
    ("GITHUB_EVENT_NAME", "pull_request"), ("GITHUB_SHA", "bad"),
    ("GITHUB_RUN_ID", "0"), ("GITHUB_RUN_ATTEMPT", "2"),
    ("GITHUB_RUN_ATTEMPT", "01")])
def test_J11_context_env_invalid(verify, input_environment, key, bad):
    """AZ-05-04-J11: untrusted workflow context is rejected."""
    env, event = input_environment
    with pytest.raises(verify.InputError):
        verify.load_context({**env, key: bad}, event)


@pytest.mark.parametrize("key,bad", [("before", "0"*40), ("after", "3"*40),
    ("forced", True), ("created", True), ("deleted", True), ("ref", "refs/heads/main")])
def test_J11_context_event_invalid(verify, input_environment, key, bad):
    """AZ-05-04-J11: event and checked revision must agree."""
    env, event = input_environment
    with pytest.raises(verify.InputError):
        verify.load_context(env, {**event, key: bad})


@pytest.mark.parametrize("key", ["SCL_JOB_START", "GITHUB_STEP_SUMMARY"])
def test_J12_missing_preflight_inputs(verify, input_environment, key, monkeypatch, tmp_path):
    """AZ-05-04-J12: missing clock/summary is rejected before Azure."""
    env, event = input_environment
    del env[key]
    monkeypatch.setattr(verify, "REQUEST_PATH", write_json(tmp_path / "request.json", request()))
    monkeypatch.setattr(verify, "PROBE_PATH", tmp_path / "probe.sh")
    (tmp_path / "probe.sh").write_text("#!/bin/bash\n")
    monkeypatch.setattr(verify, "check_gate", lambda *args: None)
    assert verify.main(["preflight"], env) == 2


@pytest.mark.parametrize("mode", ["event-missing","event-invalid","clock-invalid",
                                  "summary-empty","probe-missing"])
def test_J11_J12_preflight_rejects(verify, input_environment, tmp_path, monkeypatch, mode):
    """AZ-05-04-J11/J12: failed context/clock/output/probe prerequisite rejects."""
    env, _ = input_environment
    monkeypatch.setattr(verify, "REQUEST_PATH", write_json(tmp_path/"request.json", request()))
    probe = tmp_path/"probe.sh"
    probe.write_text("#!/bin/bash\n")
    monkeypatch.setattr(verify, "PROBE_PATH", probe)
    monkeypatch.setattr(verify, "check_gate", lambda *_: None)
    if mode == "event-missing":
        Path(env["GITHUB_EVENT_PATH"]).unlink()
    elif mode == "event-invalid":
        Path(env["GITHUB_EVENT_PATH"]).write_text("{")
    elif mode == "clock-invalid":
        env["SCL_JOB_START"] = "NaN"
    elif mode == "summary-empty":
        env["GITHUB_STEP_SUMMARY"] = ""
    else:
        probe.unlink()
    assert verify.main(["preflight"], env) == 2
