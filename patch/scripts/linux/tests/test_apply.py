"""lib.sh: base snapshot, reset, series, crates (small temp tree; BSD or GNU patch)."""
import hashlib
import json
import os
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
LIB = Path(os.environ.get("OMBRA_TEST_LIB") or REPO / "scripts/linux/lib.sh")
STAMP = "ug1 ugw1 151"


def sh(script, cwd=None, check=True):
    r = subprocess.run(["bash", "-c", f"set -e; source {LIB}; {script}"], cwd=cwd, capture_output=True, text=True)
    if check and r.returncode:
        raise AssertionError(f"{script}\n{r.stdout}\n{r.stderr}")
    return r


def diff(name, old, new):
    return f"--- a/{name}\n+++ b/{name}\n@@ -1 +1 @@\n-{old}\n+{new}\n"


class Tree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        t = Path(self.tmp.name)
        self.src, self.patches = t / "src", t / "patches"
        self.patches.mkdir()
        self.files = ["plain.txt", "dep/lib.txt", "gen/ignored.txt"]
        for f in self.files:
            (self.src / f).parent.mkdir(parents=True, exist_ok=True)
            (self.src / f).write_text("old\n")
        (self.src / "dep/.git").mkdir()  # a nested repository: its files must still be tracked
        (self.src / "dep/.git/HEAD").write_text("ref: refs/heads/x\n")
        (self.src / ".gitignore").write_text("gen/\n")
        (self.src / "out/obj").mkdir(parents=True)
        (self.src / "out/obj/a.o").write_text("o\n")
        (self.src / "third_party/llvm-build/bin").mkdir(parents=True)
        (self.src / "third_party/llvm-build/bin/clang").write_text("clang\n")
        (self.src / "third_party/.gitignore").write_text("llvm-build/\n")
        self.snap()

    def snap(self, stamp=STAMP):
        sh(f"snapshot_base {self.src} '{stamp}'")

    def series(self, names):
        (self.patches / "series").write_text("\n".join(names) + "\n")
        for n in names:
            if n.endswith(".patch") and not (self.patches / n).exists():
                (self.patches / n).write_text(diff(n[:-6] + ".txt", "old", "new"))

    def apply(self, names, check=True):
        self.series(names)
        sh(f"reset_tree {self.src}")
        return sh(f"apply_series {self.src} {self.patches}/series {self.patches}", check=check)

    def test_reapplying_without_a_dropped_patch_restores_its_file(self):
        for f in self.files:
            (self.patches / f"{f.replace('/', '_')}.patch").write_text(diff(f, "old", "new"))
        names = [f"{f.replace('/', '_')}.patch" for f in self.files]
        self.apply(names)
        for f in self.files:
            self.assertEqual((self.src / f).read_text(), "new\n", f)
        self.apply(names[:1])
        self.assertEqual((self.src / self.files[0]).read_text(), "new\n")
        for f in self.files[1:]:
            self.assertEqual((self.src / f).read_text(), "old\n", f)
        self.apply([])
        for f in self.files:
            self.assertEqual((self.src / f).read_text(), "old\n", f)

    def test_files_no_patch_touches_keep_their_mtime(self):
        past = time.time() - 1000
        for f in self.files:
            os.utime(self.src / f, (past, past))
        (self.patches / "p.patch").write_text(diff("plain.txt", "old", "new"))
        self.apply(["p.patch"])
        self.apply([])
        for f in self.files[1:]:  # plain.txt was patched, so reset rewrites it
            self.assertAlmostEqual((self.src / f).stat().st_mtime, past, delta=1, msg=f)

    def test_out_survives_a_reset(self):
        self.assertEqual(sh("git ls-files out", cwd=self.src).stdout, "")
        (self.src / "out/obj/a.o").write_text("changed\n")
        (self.src / "out/obj/b.o").write_text("new\n")
        sh(f"reset_tree {self.src}")
        self.assertEqual((self.src / "out/obj/a.o").read_text(), "changed\n")
        self.assertTrue((self.src / "out/obj/b.o").exists())

    def test_tools_placed_before_the_snapshot_survive_a_reset(self):
        sh(f"reset_tree {self.src}")
        self.assertEqual((self.src / "third_party/llvm-build/bin/clang").read_text(), "clang\n")

    def test_line_endings_survive_the_snapshot_and_a_reset(self):
        # the tree's own .gitattributes (text=auto, eol=lf) must not rewrite what the tarball ships
        crlf = b"a\r\nb\r\n"
        (self.src / ".gitattributes").write_text("* text=auto eol=lf\n")
        (self.src / "win.bat").write_bytes(crlf)
        self.snap()
        (self.src / "win.bat").write_bytes(b"changed\n")
        sh(f"reset_tree {self.src}")
        self.assertEqual((self.src / "win.bat").read_bytes(), crlf)

    def test_a_failing_patch_names_itself(self):
        (self.patches / "bad.patch").write_text(diff("plain.txt", "nothing like it", "x"))
        r = self.apply(["bad.patch"], check=False)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("bad.patch", r.stderr)

    def test_base_matches_only_its_own_stamp(self):
        self.assertEqual(sh(f"base_matches {self.src} '{STAMP}'", check=False).returncode, 0)
        self.assertNotEqual(sh(f"base_matches {self.src} 'ug2 ugw1 151'", check=False).returncode, 0)

    def test_crates_land_where_the_tree_has_an_ombra_dir(self):
        repo = Path(self.tmp.name) / "repo"
        for c in ("humanize", "grid", "foo"):
            (repo / f"crates/ombra-{c}/src").mkdir(parents=True)
            (repo / f"crates/ombra-{c}/Cargo.toml").write_text("[package]\n")
            (repo / f"crates/ombra-{c}/src/lib.rs").write_text("\n")
        (repo / "crates/ombra-humanize/data").mkdir()
        (self.src / "ombra/humanize").mkdir(parents=True)
        (self.src / "ombra/grid").mkdir(parents=True)
        sh(f"copy_crates {repo} {self.src}")
        self.assertTrue((self.src / "ombra/humanize/crate/Cargo.toml").exists())
        self.assertTrue((self.src / "ombra/humanize/crate/src/lib.rs").exists())
        self.assertTrue((self.src / "ombra/humanize/crate/data").is_dir())
        self.assertFalse((self.src / "ombra/grid/crate").exists())
        self.assertFalse((self.src / "ombra/foo").exists())


class Fetch(unittest.TestCase):
    def setUp(self):
        import shutil
        import tarfile
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = t = Path(self.tmp.name)
        self.repo, self.work, bin_ = t / "repo", t / "work", t / "bin"
        (self.repo / "scripts").mkdir(parents=True)
        bin_.mkdir()
        shutil.copytree(REPO / "scripts/linux", self.repo / "scripts/linux", ignore=shutil.ignore_patterns("tests"))
        shutil.copytree(REPO / "config", self.repo / "config")
        shutil.copy(REPO / "UPSTREAM_REVISION", self.repo)
        version = (self.repo / "UPSTREAM_REVISION").read_text().strip()
        self.version = version
        self.src = self.work / f"chromium-{version}/src"
        (self.repo / "scripts/linux/toolchain.sh").write_text(f"#!/bin/sh\ntouch {t}/toolchain-ran\nexit 29\n")
        for name in ("ungoogled-chromium", "ungoogled-chromium-windows"):
            (self.work / name / "patches").mkdir(parents=True)
            (self.work / name / "patches/series").write_text("extra/inox-patchset/0019-disable-battery-status-service.patch\n" if name == "ungoogled-chromium" else "")
        ug = self.work / "ungoogled-chromium"
        (ug / "chromium_version.txt").write_text("158.0.8127.36\n")
        (ug / "utils").mkdir()
        (ug / "utils/prune_binaries.py").write_text("pass\n")
        (ug / "pruning.list").write_text("third_party/win_build_output/x.tlb\na/b.bin\n")
        fixture = t / "fixture"
        (fixture / "chrome").mkdir(parents=True)
        (fixture / "chrome/VERSION").write_text("".join(f"{k}={v}\n" for k, v in zip(("MAJOR", "MINOR", "BUILD", "PATCH"), version.split("."))))
        (fixture / "DEPS").write_text("ef82c157125a0490e05f6ea82a7adb1b8e1bad08\n07b94cba474be6cdfd934febdbd0b21ca0524187\n8b1d8893d126547309f1bab8d8232418aa7c7109\n")
        self.archive = t / f"chromium-{version}.tar.xz"
        with tarfile.open(self.archive, "w:xz") as archive:
            archive.add(fixture, arcname=f"chromium-{version}")
        with (self.repo / "config/pins.env").open("a") as pins:
            pins.write(f'\nCHROMIUM_ARCHIVE_SHA256="{hashlib.sha256(self.archive.read_bytes()).hexdigest()}"\n')
        git = bin_ / "git"
        git.write_text('#!/bin/bash\nfor a; do case $a in clone) for l; do :; done; mkdir -p "$l"; printf "%s\\n" "$*" >> "' + str(t / "clone-calls") + '"; exit 0;; fetch|checkout) exit 0;; esac; done\nexec ' + shutil.which("git") + ' "$@"\n')
        git.chmod(0o755)
        self.env = {**os.environ, "OMBRA_BUILD": str(self.work), "OMBRA_CHROMIUM_ARCHIVE": str(self.archive), "PATH": f"{bin_}:{os.environ['PATH']}"}

    def fetch(self):
        return subprocess.run(["bash", "scripts/linux/fetch.sh"], cwd=self.repo, env=self.env, capture_output=True, text=True)

    def test_relative_invocation_uses_the_verified_upstream_archive_not_the_overlay_version(self):
        r = self.fetch()
        self.assertEqual(r.returncode, 29, r.stdout + r.stderr)
        self.assertTrue((self.root / "toolchain-ran").exists())
        self.assertEqual((self.work / "pruning.list").read_text(), "a/b.bin\n")
        self.assertIn(f"PATCH={self.version.split('.')[-1]}", (self.src / "chrome/VERSION").read_text())
        clones = (self.root / "clone-calls").read_text()
        self.assertIn("multimedia-redirection.git", clones)
        self.assertIn("DirectX-Headers.git", clones)

    def test_an_archive_hash_mismatch_preserves_the_existing_source(self):
        self.src.mkdir(parents=True)
        (self.src / "keep.txt").write_text("existing source")
        self.archive.write_bytes(b"corrupt archive")
        r = self.fetch()
        self.assertNotEqual(r.returncode, 0)
        self.assertTrue((self.src / "keep.txt").is_file())
        self.assertEqual((self.src / "keep.txt").read_text(), "existing source")
        self.assertFalse((self.root / "toolchain-ran").exists())


if __name__ == "__main__":
    unittest.main()
