"""AZ-04-H R01–R11: validate request parsing before Azure login."""

import importlib
import json
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
VALID = {"schema_version": 1, "request_id": "AZ-04-H-001"}


@pytest.fixture
def verify(monkeypatch):
    """Return the verification module; an absent implementation is a failure."""
    monkeypatch.syspath_prepend(str(ROOT))
    return importlib.import_module("verify")


def test_R01_valid_request(verify, tmp_path):
    """R01: accept only the documented request object."""
    path = tmp_path / "request.json"
    path.write_text(json.dumps(VALID), encoding="utf-8")
    assert verify.load_request(path) == VALID


@pytest.mark.parametrize(
    ("case", "payload"),
    [
        ("R02", "{"),
        ("R02_duplicate", '{"schema_version":1,"request_id":"AZ-04-H-001","request_id":"AZ-04-H-002"}'),
        ("R02_array", "[]"),
        ("R02_encoding", b"\xff"),
        ("R02_nonfinite", '{"schema_version":NaN,"request_id":"AZ-04-H-001"}'),
        ("R03", None),
        ("R04", '{"request_id":"AZ-04-H-001"}'),
        ("R05", '{"schema_version":2,"request_id":"AZ-04-H-001"}'),
        ("R06", '{"schema_version":"1","request_id":"AZ-04-H-001"}'),
        ("R06_bool", '{"schema_version":true,"request_id":"AZ-04-H-001"}'),
        ("R06_float", '{"schema_version":1.0,"request_id":"AZ-04-H-001"}'),
        ("R07", '{"schema_version":1}'),
        ("R08", '{"schema_version":1,"request_id":""}'),
        ("R09", '{"schema_version":1,"request_id":123}'),
        ("R10", '{"schema_version":1,"request_id":"AZ-04-H-001","command":"anything"}'),
        ("R11", '{"schema_version":1,"request_id":"AZ-04-H-01"}'),
        ("R11_newline", '{"schema_version":1,"request_id":"AZ-04-H-001\n"}'),
        ("R11_shell", '{"schema_version":1,"request_id":"AZ-04-H-001; echo bad"}'),
        ("R11_unicode", '{"schema_version":1,"request_id":"AZ-04-H-００１"}'),
    ],
    ids=lambda value: value if isinstance(value, str) and value.startswith("R") else None,
)
def test_R02_R11_invalid_request(verify, tmp_path, case, payload):
    """R02–R11: invalid data must raise ValueError without exposing input."""
    path = tmp_path / "request.json"
    if isinstance(payload, bytes):
        path.write_bytes(payload)
    elif payload is not None:
        path.write_text(payload, encoding="utf-8")
    with pytest.raises(ValueError):
        verify.load_request(path)


def test_R11_long_id(verify, tmp_path):
    """R11: accept an ASCII numeric suffix longer than three digits."""
    path = tmp_path / "request.json"
    data = dict(VALID, request_id="AZ-04-H-1234")
    path.write_text(json.dumps(data), encoding="utf-8")
    assert verify.load_request(path) == data


def test_R11_escaped_newline(verify, tmp_path):
    """R11: reject a newline in an otherwise well-formed JSON string."""
    path = tmp_path / "request.json"
    path.write_text(json.dumps(dict(VALID, request_id="AZ-04-H-001\n")), encoding="utf-8")
    with pytest.raises(ValueError):
        verify.load_request(path)
