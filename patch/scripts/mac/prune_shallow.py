#!/usr/bin/env python3
"""Drop clean shallow dependency repositories whose pinned revision changes (sync.sh step 4).

Dependencies cloned with --no-history cannot be moved to another revision cheaply: a plain
fetch in a shallow repository pulls that repository's whole history. Removing such a
repository makes gclient re-clone it shallow at the new revision instead.

A repository is removed only when all of these hold: it is shallow, src's tree at the target
revision pins it (repositories nested inside another dependency are not pinned there and
are left alone), its pinned revision differs from HEAD, and `git status` runs and reports
nothing — including changes inside nested repositories, which gclient's
diff.ignoreSubmodules=dirty would otherwise hide. A failing `git status` keeps the repository.
"""
from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Callable


def git(repo: Path, *args: str) -> str:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.strip()


def nested_git_dirs(src: Path) -> list[Path]:
    """`.git` directories of repositories under src, not descending into them or into src/out."""
    found: list[Path] = []
    for root, dirs, _files in os.walk(src):
        here = Path(root)
        if here == src:
            dirs[:] = [d for d in dirs if d not in (".git", "out")]
            continue
        if ".git" in dirs:
            found.append(here / ".git")
            dirs[:] = []  # the repository's own tree belongs to it
    return sorted(found)


def pinned_revision(src: Path, rev: str, rel: str) -> str | None:
    """The gitlink commit src's tree at rev records for rel, or None if it records none."""
    parts = git(src, "ls-tree", rev, "--", rel).split()
    return parts[2] if len(parts) >= 3 and parts[1] == "commit" else None


def is_clean(repo: Path) -> bool | None:
    """True/False from `git status`, or None when git status itself fails."""
    try:
        return git(repo, "status", "--porcelain", "--ignore-submodules=none") == ""
    except subprocess.CalledProcessError:
        return None


def prune(src: Path, rev: str, remove: Callable[[Path], object] = shutil.rmtree) -> list[str]:
    """Remove the qualifying repositories; returns their paths relative to src."""
    removed: list[str] = []
    for gitdir in nested_git_dirs(src):
        repo = gitdir.parent
        rel = repo.relative_to(src).as_posix()
        if not (gitdir / "shallow").is_file():
            continue
        want = pinned_revision(src, rev, rel)
        if want is None:
            continue
        if want == git(repo, "rev-parse", "HEAD"):
            continue
        clean = is_clean(repo)
        if clean is None:
            print(f"keep (git status failed): {rel}")
            continue
        if not clean:
            print(f"keep (local changes): {rel}")
            continue
        print(f"re-clone (shallow, revision changes): {rel}")
        remove(repo)
        removed.append(rel)
    return removed


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--src", type=Path, required=True, help="Chromium src checkout")
    ap.add_argument("--rev", required=True, help="commit whose tree pins the dependencies")
    ap.add_argument("--dry-run", action="store_true", help="only report what would be removed")
    args = ap.parse_args(argv)
    prune(args.src.resolve(), args.rev, remove=(lambda _p: None) if args.dry_run else shutil.rmtree)
    return 0


if __name__ == "__main__":
    sys.exit(main())
