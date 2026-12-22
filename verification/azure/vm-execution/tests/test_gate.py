"""AZ-05-04-G01..G11: history checks in a temporary local Git repository."""
import subprocess

import pytest

from conftest import REQUEST_REL, RELEASE_REL, request, release, write_json


@pytest.fixture
def history(verify, tmp_path, monkeypatch, input_environment):
    """Build an isolated Git repository with no remote, hooks, or real credentials."""
    repo = tmp_path / "repo"
    repo.mkdir()
    monkeypatch.chdir(repo)
    monkeypatch.setattr(verify, "REPO_ROOT", repo)
    monkeypatch.setattr(verify, "REQUEST_PATH", repo / REQUEST_REL)
    monkeypatch.setattr(verify, "RELEASE_PATH", repo / RELEASE_REL)

    class History:
        """Drive local commits and derive actual push context for the test."""

        def git(self, *args):
            return subprocess.run(["git", *args], cwd=repo, check=True,
                                  capture_output=True, text=True).stdout.strip()

        def commit(self, name):
            self.git("add", "-A")
            self.git("commit", "--allow-empty", "-m", name)
            return self.git("rev-parse", "HEAD")

        def add_request(self, n):
            before = self.git("rev-parse", "HEAD")
            write_json(repo / REQUEST_REL, request(n))
            return before, self.commit("synthetic request")

        def gate(self, before, after, n):
            env, event = input_environment
            ctx = verify.load_context({**env, "GITHUB_SHA": after},
                                      {**event, "before": before, "after": after})
            return verify.check_gate(ctx, request(n))

        def prior(self, n=1, **record):
            _, commit = self.add_request(n)
            write_json(repo / RELEASE_REL, release(n, commit, **record))
            self.commit("synthetic clear")
            return commit

    h = History()
    h.git("init", "-b", "develop")
    h.git("config", "user.name", "Synthetic Test")
    h.git("config", "user.email", "test@example.invalid")
    h.git("config", "core.hooksPath", str(repo / "no-hooks"))
    h.commit("base")
    return h, repo


def test_G01_first(verify, history):
    """AZ-05-04-G01: first request with no preceding history."""
    h, _ = history
    assert h.gate(*h.add_request(1), 1) is None


@pytest.mark.parametrize("mode", ["wrong-id", "deleted-history", "orphan-release"])
def test_G02_first_rejected(verify, history, mode):
    """AZ-05-04-G02: missing prior path must not hide history or prior release."""
    h, repo = history
    if mode == "deleted-history":
        h.add_request(1)
        (repo / REQUEST_REL).unlink()
        h.commit("delete prior")
    if mode == "orphan-release":
        write_json(repo / RELEASE_REL, release())
        h.commit("orphan record")
    n = 2 if mode == "wrong-id" else 1
    with pytest.raises(verify.InputError):
        h.gate(*h.add_request(n), n)


def test_G03_next(verify, history):
    """AZ-05-04-G03/G11: two exact sequential requests with separate release."""
    h, _ = history
    before, after = h.add_request(1)
    assert h.gate(before, after, 1) is None
    write_json(history[1] / RELEASE_REL, release(1, after))
    h.commit("prior release")
    assert h.gate(*h.add_request(2), 2) is None


@pytest.mark.parametrize("mode", ["missing", "invalid-json", "wrong-id", "wrong-commit", "blocked"])
def test_G04_reject_prior_evidence(verify, history, mode):
    """AZ-05-04-G04: missing or mismatched prior release."""
    h, repo = history
    _, sha = h.add_request(1)
    path = repo / RELEASE_REL
    if mode == "invalid-json":
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("{")
    elif mode != "missing":
        value = release(1, sha)
        value.update({"wrong-id": {"request_id": "AZ-05-002"},
                      "wrong-commit": {"request_commit": "3"*40},
                      "blocked": {"disposition": "BLOCKED"}}[mode])
        write_json(path, value)
    h.commit("untrusted record")
    with pytest.raises(verify.InputError):
        h.gate(*h.add_request(2), 2)


@pytest.mark.parametrize("n", [1, 2, 4, 999999999])
def test_G05_non_sequential(verify, history, n):
    """AZ-05-04-G05: same/old/skipped numbers, not just first-character checks."""
    h, _ = history
    h.prior(2)
    with pytest.raises(verify.InputError):
        h.gate(*h.add_request(n), n)


@pytest.mark.parametrize("mode", ["other-file", "release-mixed", "rename", "delete"])
def test_G06_mixed_commit(verify, history, mode):
    """AZ-05-04-G05/G06/G11: differences must consist only of request addition/change."""
    h, repo = history
    h.prior()
    before = h.git("rev-parse", "HEAD")
    p = repo / REQUEST_REL
    if mode == "rename":
        p.rename(p.with_name("renamed.json"))
    elif mode == "delete":
        p.unlink()
    else:
        write_json(p, request(2))
        if mode == "other-file":
            (repo / "other.txt").write_text("x")
        else:
            write_json(repo / RELEASE_REL, release(2))
    with pytest.raises(verify.InputError):
        h.gate(before, h.commit("bad change"), 2)


def test_G07_parent_and_checkout(verify, history):
    """AZ-05-04-G07: before must be the sole direct parent; SHA must be checked out."""
    h, _ = history
    initial = h.git("rev-parse", "HEAD")
    h.commit("unrelated empty change")
    before, after = h.add_request(1)
    with pytest.raises(verify.InputError):
        h.gate(initial, after, 1)
    h.git("checkout", before)
    with pytest.raises(verify.InputError):
        h.gate(before, after, 1)


@pytest.mark.parametrize("failure", [OSError("SYNTHETIC_SECRET_DO_NOT_PRINT"),
                                     subprocess.TimeoutExpired("git", 1)])
def test_G08_git_failure(verify, history, monkeypatch, failure):
    """AZ-05-04-G08/G09: command failure cannot be interpreted as absent path."""
    h, _ = history
    before, after = h.add_request(1)
    calls = []

    def fail(argv, **kwargs):
        calls.append((argv, kwargs))
        raise failure

    monkeypatch.setattr(verify.subprocess, "run", fail)
    with pytest.raises(verify.InputError) as exc:
        h.gate(before, after, 1)
    assert "SYNTHETIC_SECRET_DO_NOT_PRINT" not in str(exc.value)
    assert calls and all(c[0][0] == "git" and not c[1].get("shell") for c in calls)


def test_G09_fixed_git_read_commands(verify, history, monkeypatch):
    """AZ-05-04-G09: gate may read history but must not mutate it."""
    h, _ = history
    before, after = h.add_request(1)
    real = subprocess.run
    calls = []

    def spy(argv, **kwargs):
        calls.append(argv)
        assert not kwargs.get("shell")
        return real(argv, **kwargs)

    monkeypatch.setattr(verify.subprocess, "run", spy)
    assert h.gate(before, after, 1) is None
    assert calls
    assert all(a[0] == "git" and not {"add", "commit", "checkout", "reset", "push", "fetch"} & set(a)
               for a in calls)


def test_G10_recovery_record(verify, history):
    """AZ-05-04-G10: valid explicit recovery record may omit run ID."""
    h, _ = history
    h.prior(basis="RECOVERY", run_id=None)
    assert h.gate(*h.add_request(2), 2) is None


def test_G11_max_number(verify, history):
    """AZ-05-04-G05/G11: sequence cannot roll beyond the permitted maximum."""
    h, _ = history
    h.prior(999999999)
    with pytest.raises(verify.InputError):
        h.gate(*h.add_request(1000000000), 1000000000)
