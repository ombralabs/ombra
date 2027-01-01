"""Keeps the mtimes `q pop` / `q push` bump for nothing (scripts/mac/q).

quilt rewrites every file of every patch it passes, and puts the same bytes back on the way up;
siso rebuilds by mtime, so a round trip across 951 (ui/gfx/geometry/quad_f.h) costs about two
hours of build. Before the first pop, `save` records sha256 and mtime of every file of the applied
patches; after each pop or push, `restore` puts the recorded mtime back on every file whose
bytes match the record, and drops the record once the whole series is applied again or a build
has run in between.

Usage: mtimes.py save <record.json> <tree> <files…>   (files relative to the tree)
       mtimes.py restore <record.json> <tree> [complete]
"""
from __future__ import annotations

import hashlib
import json
import os
import sys
from pathlib import Path


def digest(path: Path) -> str | None:
    try:
        return hashlib.sha256(path.read_bytes()).hexdigest()
    except FileNotFoundError:
        return None


def save(record: Path, tree: Path, files: list[str]) -> None:
    """Records the files once: a second pop before the series is back must not overwrite the
    mtimes of the build with those of the half-popped tree."""
    if record.exists():
        return
    entries = {}
    for name in files:
        path = tree / name
        if path.is_file():
            entries[name] = [digest(path), path.stat().st_mtime_ns]
    record.write_text(json.dumps(entries))


def restore(record: Path, tree: Path, complete: bool) -> int:
    """Returns how many mtimes went back, or -1 if a build ran after the record was saved (the
    record is dropped, nothing goes back). `complete`: the whole series is applied again."""
    if not record.exists():
        return 0
    # A build while patches were off compiled the unpatched sources: older mtimes put back on the
    # patched files now would make those objects look up to date, i.e. a silently wrong binary.
    saved_ns = record.stat().st_mtime_ns
    for name in (".ninja_log", "siso_metrics.json"):
        log = tree / "out" / "Ombra" / name
        if log.exists() and log.stat().st_mtime_ns > saved_ns:
            record.unlink()
            return -1
    restored = 0
    for name, (sha, mtime_ns) in json.loads(record.read_text()).items():
        path = tree / name
        if path.is_file() and digest(path) == sha and path.stat().st_mtime_ns != mtime_ns:
            os.utime(path, ns=(mtime_ns, mtime_ns))
            restored += 1
    if complete:
        record.unlink()
    return restored


def main(argv: list[str]) -> int:
    command, record, tree = argv[0], Path(argv[1]), Path(argv[2])
    if command == "save":
        save(record, tree, argv[3:])
    elif command == "restore":
        n = restore(record, tree, complete=argv[3:] == ["complete"])
        print("mtimes: a build ran while patches were off — record dropped, touched files rebuild"
              if n < 0 else f"mtimes: {n} file(s) kept their build mtime", file=sys.stderr)
    else:
        raise SystemExit(f"unknown command {command}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
