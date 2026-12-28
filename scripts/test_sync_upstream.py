"""Exercise the updater with two local repositories and no network access."""
import subprocess
import sys
import tempfile
from pathlib import Path

SYNC = Path(__file__).with_name("sync-upstream.py").resolve()


def git(repo, *args):
    return subprocess.check_output(["git", *args], cwd=repo, text=True).strip()


with tempfile.TemporaryDirectory() as tmp:
    source, app = Path(tmp) / "smooth", Path(tmp) / "smoothx"
    for repo in (source, app):
        repo.mkdir()
        git(repo, "init", "-q", "-b", "main")
        git(repo, "config", "user.name", "Test")
        git(repo, "config", "user.email", "test@example.org")
        (repo / "name").write_bytes(repo.name.encode())
        git(repo, "add", "name")
        git(repo, "commit", "-qm", "Initial snapshot")

    git(app, "remote", "add", "upstream", str(source))
    marker = app / ".smooth-upstream"
    marker.write_text(git(source, "rev-parse", "HEAD"))
    git(app, "add", marker.name)
    git(app, "commit", "-qm", "Record baseline")
    cmd = [sys.executable, str(SYNC)]
    (source / "feature").write_bytes(b"new")
    git(source, "add", "feature")
    git(source, "commit", "-qm", "New feature")
    subprocess.run([*cmd, "--check"], cwd=app, check=True)
    assert not (app / "feature").exists()
    (app / "local").write_bytes(b"unfinished")
    dirty = subprocess.run(cmd, cwd=app, capture_output=True)
    assert dirty.returncode and b"clean main" in dirty.stderr
    (app / "local").unlink()
    subprocess.run(cmd, cwd=app, check=True)
    assert git(app, "branch", "--show-current").startswith("sync/smooth-")
    assert git(app, "show", ":feature") == "new" and git(app, "show", ":name") == "smoothx"
    assert git(app, "show", ":.smooth-upstream") == git(source, "rev-parse", "HEAD")
    git(app, "commit", "-qm", "Import new feature")
    git(app, "switch", "-q", "main")
    git(app, "merge", "-q", "--ff-only", "@{-1}")
    subprocess.run(cmd, cwd=app, check=True)
    assert git(app, "branch", "--show-current") == "main"

    (source / "name").write_bytes(b"upstream change")
    git(source, "commit", "-qam", "Rename upstream")
    conflict = subprocess.run(cmd, cwd=app, capture_output=True)
    assert conflict.returncode and b"Resolve conflicts" in conflict.stderr
    assert git(app, "diff", "--name-only", "--diff-filter=U") == "name"
    assert git(app, "show", "main:name") == "smoothx"
