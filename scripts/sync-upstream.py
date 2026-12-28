"""Import the changes since the last Smooth snapshot without joining Git histories."""
import argparse
import re
import subprocess
from pathlib import Path

SOURCE = "https://github.com/fursonek/smooth"
MARKER = Path(".smooth-upstream")


def git(*args):
    return subprocess.check_output(["git", *args], text=True, encoding="utf-8").strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Show available updates only")
    args = parser.parse_args()
    if not args.check and (git("branch", "--show-current") != "main" or git("status", "--porcelain")):
        raise SystemExit("Start from a clean main branch.")
    base = MARKER.read_text(encoding="ascii").strip()
    if not re.fullmatch("[0-9a-f]{40}", base):
        raise SystemExit("Invalid Smooth commit in .smooth-upstream.")
    if "upstream" not in git("remote").splitlines():
        git("remote", "add", "--no-tags", "-t", "main", "upstream", SOURCE)
    git("fetch", "--no-tags", "upstream", "main")
    tip = git("rev-parse", "FETCH_HEAD")
    if tip == base:
        print(f"Smooth is up to date at {tip[:12]}.")
        return
    if subprocess.run(["git", "merge-base", "--is-ancestor", base, tip]).returncode:
        raise SystemExit("Smooth history diverged. Review the upstream commits manually.")
    print(f"{SOURCE}/compare/{base}...{tip}")
    if args.check:
        return

    # A temporary single-parent commit gives cherry-pick the exact base for a three-way merge.
    delta = git("commit-tree", tip + "^{tree}", "-p", base, "-m", f"Import Smooth through {tip}")
    git("switch", "-c", f"sync/smooth-{tip[:12]}")
    result = subprocess.run(["git", "cherry-pick", "--no-commit", delta])
    if result.returncode and not git("ls-files", "--unmerged"):
        raise SystemExit(result.returncode)
    MARKER.write_bytes((tip + "\n").encode("ascii"))
    git("add", "--", str(MARKER))
    if result.returncode:
        raise SystemExit("Resolve conflicts and stage the resolutions before committing.")
    print("Review the staged changes and run the tests before committing.")


if __name__ == "__main__":
    main()
