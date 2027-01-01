#!/usr/bin/env python3
"""Patch-integrity release gate for Ombra Chromium.

Ombra's stealth behavior lives in `patches/`, applied on top of a pinned Chromium.
A patch that silently fails to apply, gets dropped on an incremental rebuild, or is left
out of a stale committed set does NOT crash the browser: it still launches and runs, just
**less stealthy**. That failure is invisible to any "does it start?" smoke test, so it must
be caught by an explicit, release-blocking gate. This is that gate.

WHY THREE LAYERS — "applied" means three different things, and each fails independently:

  Layer 1  APPLIED TO SOURCE   The whole `patches/series` peels off the build tree that produced
                               the binary, last patch first, on a scratch copy of the files it
                               touches (`patch -R`). If every patch's exact hunks are present, each
                               reverses; if not, one is missing or was mangled. Sequential, so it
                               also holds for layered patches that edit the same file.
                               Zero-maintenance: the patch files are the
                               spec, so a newly added patch is covered automatically. Catches a
                               silently-rejected/dropped patch at build time, and a stale
                               committed `patches/` that no longer reproduces the built tree.
  Layer 2  COMPILED INTO BINARY Each patch's required marker string(s) are present in the shipped
                               chrome / chrome.dll. Catches "source is right but the binary is
                               stale" — an incremental build that didn't recompile the touched
                               translation unit, the wrong out-dir, or dead-code elimination.
  Layer 3  EFFECTIVE AT RUNTIME A behavioral witness per surface actually observes the effect.
                               Catches "compiled in but broken." Recorded per patch in
                               scripts/patch_markers.json.

Any failure exits non-zero, so apply scripts and CI abort.

Usage:
  # Layer 0 (series/manifest integrity) always runs.
  # Layer 1 — against the build tree (run right after applying patches):
  python3 patch/scripts/verify_patches.py --tree /path/to/chromium/src --target linux
  # Layer 2 — against a shipped binary, build directory, or release zip
  # (on Windows, Chromium code lives in chrome.dll, not ombra.exe):
  python3 patch/scripts/verify_patches.py --binary out/Ombra
  python3 patch/scripts/verify_patches.py --binary out/Ombra/chrome.dll
  python3 patch/scripts/verify_patches.py --binary ombra-159.0.8154.58-windows-x64.zip
  # Both:
  python3 patch/scripts/verify_patches.py --tree <src> --target windows --binary <out-dir-or-chrome.dll>

Stdlib only. Exit 0 = every checked layer clean; exit 1 = a patch is not correctly applied.
"""

from __future__ import annotations

import argparse
import json
import mmap
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PATCHES_DIR = ROOT / "patches"
SERIES = PATCHES_DIR / "series"
MANIFEST = ROOT / "scripts" / "patch_markers.json"
UPSTREAM_REVISION = ROOT / "UPSTREAM_REVISION"

# Windows-only in EFFECT: scripts/linux/apply.sh applies every patch for both targets (one
# tree builds both binaries since Chromium 150), but these only touch Windows resource/toolchain
# files, so a Linux binary carries none of their markers (Layer 2 skips them for Linux). Kept here
# as the source of truth for the gate; the manifest's per-patch `windows_only` is cross-checked
# against it.
WINDOWS_ONLY = {"900-windows-build-fixes.patch"}

_GHA = bool(os.environ.get("GITHUB_ACTIONS"))


def err(msg: str) -> None:
    print(f"{'::error::' if _GHA else 'ERROR: '}{msg}")


def note(msg: str) -> None:
    print(f"{'::notice::' if _GHA else '  '}{msg}")


def die(msg: str) -> None:
    """Setup/usage error — stop immediately (distinct from a patch-integrity failure)."""
    err(msg)
    sys.exit(2)


def read_series() -> list[str]:
    if not SERIES.is_file():
        die(f"series file not found: {SERIES}")
    out: list[str] = []
    for line in SERIES.read_text(encoding="utf-8").splitlines():
        name = line.split("#", 1)[0].strip()
        if name:
            out.append(name)
    return out


# --------------------------------------------------------------------------- Layer 0
def layer0_integrity(series: list[str], manifest: dict | None) -> list[str]:
    """Series <-> patch files <-> manifest consistency. Needs no tree or binary, so it always
    runs — it catches an orphan patch (a .patch file not in series never applies) or a patch
    with no recorded witness (which would slip past Layers 2/3)."""
    fails: list[str] = []

    # duplicates in series
    seen: set[str] = set()
    for p in series:
        if p in seen:
            fails.append(f"[series] '{p}' listed more than once")
        seen.add(p)

    # every series entry exists as a file
    for p in series:
        if not (PATCHES_DIR / p).is_file():
            fails.append(f"[series] '{p}' is listed but patches/{p} does not exist")

    # every *.patch file is in series (an orphan silently never applies)
    on_disk = {p.name for p in PATCHES_DIR.glob("*.patch")}
    for p in sorted(on_disk - set(series)):
        fails.append(f"[series] patches/{p} exists but is NOT listed in series (it will never be applied)")

    # manifest completeness: every series patch must have a witness entry, and the manifest
    # must not reference a patch that no longer exists. This is what forces a new patch to
    # ship with a marker/witness instead of silently escaping Layers 2/3.
    if manifest is not None:
        entries = manifest.get("patches", {})
        for p in series:
            if p not in entries:
                fails.append(f"[manifest] '{p}' has no witness entry in {MANIFEST.name} "
                             f"(add its markers/runtime witness)")
        for p in sorted(set(entries) - set(series)):
            fails.append(f"[manifest] {MANIFEST.name} references '{p}' which is not in series")
        # cross-check windows_only agreement
        for p, e in entries.items():
            declared = bool(e.get("windows_only"))
            expected = p in WINDOWS_ONLY
            if declared != expected:
                fails.append(f"[manifest] '{p}' windows_only={declared} disagrees with the gate's "
                             f"WINDOWS_ONLY set ({expected})")

    if not fails:
        n = len(series)
        note(f"Layer 0 OK: {n} patches, series<->files consistent"
             + ("; manifest complete" if manifest is not None else "; (no manifest loaded)"))
    return fails


# --------------------------------------------------------------------------- Layer 1
def _patch_bin() -> str:
    from shutil import which
    exe = which("patch")
    if not exe:
        die("`patch` not found on PATH — Layer 1 (reverse-apply) needs GNU patch")
    return exe


def _touched_files(patch_path: Path) -> list[str]:
    """Repo-relative (-p1) paths a unified diff touches, read from its '--- '/'+++ ' header PAIRS
    only (a removed content line can itself start with '--- ')."""
    lines = patch_path.read_text(encoding="utf-8", errors="replace").splitlines()
    out: list[str] = []
    for a, b in zip(lines, lines[1:]):
        if a.startswith("--- ") and b.startswith("+++ "):
            for name in (a[4:], b[4:]):
                name = name.split("\t")[0].strip()
                if name != "/dev/null":
                    out.append(name[2:] if name.startswith(("a/", "b/")) else name)
    return out


def layer1_source(tree: Path, target: str, series: list[str]) -> list[str]:
    """Peel the whole series off the build tree, last patch first, on a scratch copy of every file
    the series touches (`patch -R`). If the committed series is exactly what produced the tree,
    every patch reverses cleanly; a missing, mangled or out-of-date patch fails.

    Sequential, not per-patch: a layered stack (a later patch editing a file an earlier one also
    changed, e.g. 955 on top of 002/070) cannot be reverse-applied one patch at a time against the
    final tree, because the later edit sits on the earlier patch's context. Peeling in reverse
    order handles that and stays exact. The tree itself is never modified. Both targets apply the
    whole series since Chromium 150 (scripts/linux/apply.sh), so `target` no longer changes
    which patches are peeled."""
    if not tree.is_dir():
        die(f"--tree {tree} is not a directory")
    patch = _patch_bin()
    fails: list[str] = []
    files = sorted({f for p in series for f in _touched_files(PATCHES_DIR / p)})
    with tempfile.TemporaryDirectory(prefix="cc-layer1-") as td:
        scratch = Path(td)
        for f in files:
            src = tree / f
            if src.is_file():
                dst = scratch / f
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src, dst)
        for p in reversed(series):
            proc = subprocess.run(
                [patch, "-p1", "-R", "-f", "--fuzz=0", "--no-backup-if-mismatch", "-i", str(PATCHES_DIR / p),
                 "-d", str(scratch)],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
            )
            if proc.returncode != 0:
                reason = "missing or mangled in the tree"
                out = proc.stdout or ""
                if "can't find file" in out or "No file to patch" in out:
                    reason = "target file(s) absent"
                elif "Unreversed patch detected" in out:
                    reason = "hunks do not match (tree diverged from the committed patch)"
                elif "FAILED" in out:
                    bad = [ln for ln in out.splitlines() if "FAILED" in ln]
                    reason = "hunk mismatch: " + "; ".join(bad[:3])
                fails.append(f"[source] {p} does NOT reverse-apply cleanly -> {reason}")
    if fails:
        fails.append("[source] (peeled last-to-first: the FIRST entry above is where peeling broke; "
                     "entries after it may only be failing as a consequence)")
    else:
        note(f"Layer 1 OK: all {len(series)} patches peel off {tree} cleanly in reverse series "
             f"order ({len(files)} files, target={target})")
    return fails


# --------------------------------------------------------------------------- Layer 2
def _iter_binaries(binary: Path) -> list[tuple[str, Path, "tempfile.TemporaryDirectory | None"]]:
    """Yield (label, path, tmpdir_keepalive) for each scannable binary. A .zip is expanded to a
    temp dir and its chrome/chrome.exe/chrome.dll members are scanned; a dir is scanned for the
    same; a plain file is scanned directly."""
    out: list[tuple[str, Path, object]] = []
    names = ("ombra", "ombra.exe", "Ombra Framework", "chrome", "chrome.exe", "chrome.dll", "Chromium Framework")
    if binary.is_file() and binary.suffix.lower() == ".zip":
        td = tempfile.TemporaryDirectory(prefix="cc-verify-")
        with zipfile.ZipFile(binary) as z:
            for m in z.namelist():
                base = os.path.basename(m)
                if base in names:
                    z.extract(m, td.name)
                    out.append((base, Path(td.name) / m, td))
        if not out:
            die(f"--binary {binary} (zip) has no Ombra or supported legacy engine binary")
        return out
    if binary.is_dir():
        for n in names:
            f = binary / n
            if f.is_file():
                out.append((n, f, None))
        if not out:  # nested layout (e.g. some extractors keep an archive subdir) — search
            for n in names:
                found = next(iter(binary.rglob(n)), None)
                if found:
                    out.append((n, found, None))
        if not out:
            die(f"--binary {binary} (dir) has no Ombra or supported legacy engine binary")
        return out
    if binary.is_file():
        return [(binary.name, binary, None)]
    die(f"--binary {binary} not found")
    return out  # unreachable


def _present(paths: list[Path], needle: str) -> bool:
    if not needle:
        return False
    # Windows native registration literals compile as UTF-16LE wchar_t strings.
    encoded = (needle.encode("utf-8"), needle.encode("utf-16-le"))
    for path in paths:
        try:
            with open(path, "rb") as fh:
                with mmap.mmap(fh.fileno(), 0, access=mmap.ACCESS_READ) as mm:
                    if any(mm.find(value) != -1 for value in encoded):
                        return True
        except (ValueError, OSError):
            # empty file / mmap failure -> fall back to a chunked scan
            try:
                data = path.read_bytes()
                if any(value in data for value in encoded):
                    return True
            except OSError:
                pass
    return False


def layer2_binary(binary: Path, manifest: dict, series: list[str], target: str | None) -> list[str]:
    """Verify the binary matches UPSTREAM_REVISION and carries patch markers:
    - every string in `required_markers` MUST be present (prevents stale/rebranded artifacts
      from passing via generic fallback markers);
    - when `markers` is non-empty, at least one marker must be present.
    Patches with neither `markers` nor `required_markers` are runtime-only (Layer 3)."""
    scans = _iter_binaries(binary)
    paths = [p for (_lbl, p, _td) in scans]
    labels = ", ".join(sorted({lbl for (lbl, _p, _td) in scans}))

    # infer target from what we're scanning, unless overridden
    if target is None:
        target = "windows" if any(lbl.endswith((".dll", ".exe")) for (lbl, _p, _td) in scans) else "linux"

    entries = manifest.get("patches", {})
    fails: list[str] = []

    if UPSTREAM_REVISION.is_file():
        expected_version = UPSTREAM_REVISION.read_text(encoding="utf-8").strip()
        if expected_version and not _present(paths, expected_version):
            fails.append(
                f"[binary] version mismatch: expected Chromium {expected_version} (from UPSTREAM_REVISION) "
                f"not found in {labels}"
            )

    verified = runtime_only = skipped = 0
    for p in series:
        e = entries.get(p, {})
        if target != "windows" and (p in WINDOWS_ONLY or e.get("windows_only")):
            skipped += 1
            continue
        markers = [m.get("string", "") if isinstance(m, dict) else str(m) for m in e.get("markers", [])]
        markers = [m for m in markers if m]
        required = [m.get("string", "") if isinstance(m, dict) else str(m) for m in e.get("required_markers", [])]
        required = [m for m in required if m]
        if not markers and not required:
            runtime_only += 1
            continue
        missing_req = [m for m in required if not _present(paths, m)]
        if missing_req:
            fails.append(f"[binary] {p}: missing required marker(s) in {labels} ({missing_req})")
            continue
        if markers and not any(_present(paths, m) for m in markers):
            fails.append(f"[binary] {p}: NONE of its markers are present in {labels} "
                         f"({markers[:4]}) — the patch did not compile into the binary")
            continue
        verified += 1
    if fails and len(paths) == 1 and paths[0].suffix.lower() == ".exe" and (paths[0].parent / "chrome.dll").is_file():
        fails.append("[binary] hint: on Windows most Chromium code lives in chrome.dll; "
                     "pass the build directory, release .zip, or chrome.dll instead of the thin .exe launcher")
    if not fails:
        note(f"Layer 2 OK: {verified} patches verified in {labels}; "
             f"{runtime_only} runtime-only; {skipped} windows-only skipped")
    return fails


# --------------------------------------------------------------------------- main
def main() -> None:
    ap = argparse.ArgumentParser(description="Ombra patch-integrity release gate")
    ap.add_argument("--tree", type=Path, help="build source tree to reverse-apply patches against (Layer 1)")
    ap.add_argument("--target", choices=("windows", "linux", "mac"),
                    help="build target for --tree (which patches to expect); required with --tree")
    ap.add_argument("--binary", type=Path,
                    help="shipped chrome/chrome.dll, a dir of them, or the release .zip (Layer 2)")
    ap.add_argument("--binary-target", choices=("windows", "linux", "mac"),
                    help="override target inference for --binary")
    args = ap.parse_args()

    if not args.tree and not args.binary:
        # Layer 0 alone is still useful (CI on every push), but warn it's not a full gate.
        note("no --tree/--binary given: running Layer 0 (integrity) only")

    manifest: dict | None = None
    if MANIFEST.is_file():
        try:
            manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            die(f"{MANIFEST} is not valid JSON: {exc}")
    elif args.binary:
        die(f"--binary needs the marker manifest {MANIFEST} (run the release runbook's witness step)")

    series = read_series()
    fails: list[str] = []

    fails += layer0_integrity(series, manifest)

    if args.tree:
        if not args.target:
            die("--tree requires --target windows|linux|mac (which patch set to expect)")
        fails += layer1_source(args.tree, args.target, series)

    if args.binary:
        assert manifest is not None
        fails += layer2_binary(args.binary, manifest, series, args.binary_target)

    print()
    if fails:
        err(f"PATCH INTEGRITY FAILED — {len(fails)} problem(s); release BLOCKED:")
        for f in fails:
            print(f"    - {f}")
        print("\nDo NOT ship until every layer is clean.")
        sys.exit(1)
    print("OK: patch integrity verified — every checked layer is clean.")


if __name__ == "__main__":
    main()
