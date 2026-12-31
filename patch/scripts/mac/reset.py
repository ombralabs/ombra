#!/usr/bin/env python3
"""Return the Chromium checkout to a pristine pinned state before patching.

Resets `src` to refs/tags/<tag> and every nested git repository (v8, third_party/*/src, ...)
that any patch layer touches. Uncommitted work in those repositories is saved first to
<backup-root>/<timestamp>/<repo>.diff (git-apply-able, binary-safe), so a reset never loses
edits that have not been captured in a patch yet.
"""
from __future__ import annotations

import argparse
import datetime
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Iterable


def git(repo: Path, *args: str) -> bytes:
    """Run git in repo, return stdout; raise CalledProcessError (with stderr) on failure."""
    return subprocess.run(["git", "-C", str(repo), *args], check=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout


def patch_paths(text: str) -> set[str]:
    """Tree-relative paths named by the ---/+++ header pairs of a -p1 unified diff."""
    paths: set[str] = set()
    lines = text.splitlines()
    for line, following in zip(lines, lines[1:]):
        # A removed line that starts with "-- " also reads "--- ...": only a pair is a header.
        if not (line.startswith("--- ") and following.startswith("+++ ")):
            continue
        for header in (line, following):
            name = header[4:].split("\t", 1)[0].strip()
            if name == "/dev/null":
                continue
            if name.startswith(("a/", "b/")):
                name = name[2:]
            paths.add(name)
    return paths


def read_series(patch_dir: Path) -> list[Path]:
    """Patch files listed in patch_dir/series, in order (blank lines and # comments skipped)."""
    patches = []
    for raw in (patch_dir / "series").read_text().splitlines():
        entry = raw.split("#", 1)[0].strip()
        if not entry:
            continue
        name = entry.split()[0]  # quilt allows options after the name, e.g. "x.patch -p1"
        path = patch_dir / name
        if not path.is_file():
            raise FileNotFoundError(f"{patch_dir}/series lists {name}, but that file does not exist")
        patches.append(path)
    return patches


def repo_root(src: Path, rel: str) -> Path:
    """Innermost git repository under src holding rel; a not-yet-created file uses its
    nearest existing parent directory."""
    p = src / rel
    while not p.exists() and p != src:
        p = p.parent
    d = p if p.is_dir() else p.parent
    while d != src and src in d.parents:
        if (d / ".git").exists():
            return d
        d = d.parent
    return src


def touched_repos(src: Path, rel_paths: Iterable[str]) -> list[Path]:
    """src first, then every nested repository that holds one of rel_paths."""
    repos = {src} | {repo_root(src, rel) for rel in rel_paths}
    return sorted(repos, key=lambda r: (r != src, str(r)))


def backup_repo(repo: Path, dest: Path) -> bool:
    """Save uncommitted work (modified, deleted, untracked, binary) as a git-apply-able diff.
    Returns False and writes nothing when the repository is clean."""
    git(repo, "add", "-A")
    diff = git(repo, "diff", "--cached", "--binary", "--ignore-submodules=all", "HEAD")
    if not diff:
        return False
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(diff)
    return True


def reset_src(src: Path, tag: str) -> None:
    """Detach src at the tag and drop untracked files. Ignored files (out/, .sisorc) and
    nested repositories stay; quilt's state goes."""
    git(src, "checkout", "-q", "-f", "--detach", f"refs/tags/{tag}")
    git(src, "clean", "-q", "-f", "-d")
    shutil.rmtree(src / ".pc", ignore_errors=True)


def reset_dep(repo: Path) -> None:
    """gclient keeps dependencies at their DEPS revision: back to HEAD, untracked files dropped."""
    git(repo, "reset", "-q", "--hard", "HEAD")
    git(repo, "clean", "-q", "-f", "-d")


def _now() -> datetime.datetime:
    return datetime.datetime.now()


def new_backup_dir(root: Path) -> Path:
    """root/<YYYYmmdd-HHMMSS>, with a -N suffix if that directory already exists."""
    stamp = _now().strftime("%Y%m%d-%H%M%S")
    candidate, n = root / stamp, 1
    while candidate.exists():
        n += 1
        candidate = root / f"{stamp}-{n}"
    return candidate


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--src", type=Path, required=True, help="Chromium src checkout")
    ap.add_argument("--tag", required=True, help="pinned Chromium version tag")
    ap.add_argument("--backup-root", type=Path, required=True, help="where backups go")
    ap.add_argument("--patch-dir", type=Path, action="append", default=[],
                    help="a patch layer (directory with a series file); repeatable")
    args = ap.parse_args(argv)
    src = args.src.resolve()

    if not (src / ".git").exists():
        print(f"ERROR: {src} is not a git checkout", file=sys.stderr)
        return 2
    try:
        git(src, "rev-parse", "-q", "--verify", f"refs/tags/{args.tag}^{{commit}}")
    except subprocess.CalledProcessError:
        print(f"ERROR: tag {args.tag} is not in {src} — run scripts/mac/sync.sh", file=sys.stderr)
        return 2

    rel_paths: set[str] = set()
    for patch_dir in args.patch_dir:
        if not (patch_dir / "series").is_file():
            print(f"note: {patch_dir} has no series yet — skipped")
            continue
        try:
            series = read_series(patch_dir)
        except FileNotFoundError as e:
            print(f"ERROR: {e}", file=sys.stderr)
            return 2
        for patch in series:
            rel_paths |= patch_paths(patch.read_text(errors="replace"))

    repos = touched_repos(src, rel_paths)
    backup_dir = new_backup_dir(args.backup_root)
    saved = []
    for repo in repos:
        name = "src" if repo == src else str(repo.relative_to(src)).replace("/", "__")
        if backup_repo(repo, backup_dir / f"{name}.diff"):
            saved.append(name)
    for repo in repos[1:]:
        reset_dep(repo)
    reset_src(src, args.tag)

    if saved:
        print(f"backup: {backup_dir} ({', '.join(saved)})")
    print(f"reset: {src} at {args.tag}; {len(repos) - 1} dependency repositories clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
