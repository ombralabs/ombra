"""Tests for scripts/mac/reset.py. Run: "$PY" -m unittest discover -s scripts/mac/tests -v"""
from __future__ import annotations

import datetime
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import reset  # noqa: E402

GIT_ENV = {
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.com",
    "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.com",
}
TAG = "150.0.0.1"


def sh(repo: Path, *args: str) -> str:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.strip()


def init_repo(path: Path, files: dict[str, str]) -> Path:
    path.mkdir(parents=True, exist_ok=True)
    sh(path, "init", "-q")
    for rel, text in files.items():
        (path / rel).parent.mkdir(parents=True, exist_ok=True)
        (path / rel).write_text(text)
    sh(path, "add", "-A")
    sh(path, "commit", "-q", "-m", "init")
    return path


class GitTestCase(unittest.TestCase):
    def setUp(self):
        env = mock.patch.dict(os.environ, GIT_ENV)
        env.start()
        self.addCleanup(env.stop)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name).resolve()

    def make_checkout(self) -> Path:
        """src with a nested dependency repo registered as a gitlink (like Chromium's DEPS),
        an ignored out/, quilt's .pc excluded the way apply.sh does it, and the pinned tag."""
        src = init_repo(self.tmp / "src", {"a.txt": "a\n", "dir/b.txt": "b\n", ".gitignore": "/out/\n"})
        init_repo(src / "v8", {"src/api.cc": "api\n"})
        sh(src, "-c", "advice.addEmbeddedRepo=false", "add", "v8")
        sh(src, "commit", "-q", "-m", "add v8")
        sh(src, "tag", TAG)
        with open(src / ".git/info/exclude", "a") as f:
            f.write("/.pc/\n")
        return src


class PatchPathsTest(unittest.TestCase):
    def test_headers_with_timestamps_and_diff_lines(self):
        text = ("diff -u --recursive a/x/y.cc b/x/y.cc\n"
                "--- a/x/y.cc\t2026-07-20 15:12:24.965716946 +0000\n"
                "+++ b/x/y.cc\t2026-07-20 15:12:24.985717035 +0000\n"
                "@@ -1 +1 @@\n-old\n+new\n")
        self.assertEqual(reset.patch_paths(text), {"x/y.cc"})

    def test_created_and_deleted_files(self):
        text = ("--- /dev/null\n+++ b/new/file.h\n@@ -0,0 +1 @@\n+x\n"
                "--- a/gone.cc\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n")
        self.assertEqual(reset.patch_paths(text), {"new/file.h", "gone.cc"})

    def test_removed_line_starting_with_dashes_is_not_a_header(self):
        text = "--- a/s.sql\n+++ b/s.sql\n@@ -1,2 +1 @@\n--- old comment\n keep\n"
        self.assertEqual(reset.patch_paths(text), {"s.sql"})


class ReadSeriesTest(GitTestCase):
    def test_skips_comments_blanks_and_options(self):
        d = self.tmp / "patches"
        d.mkdir()
        for name in ("one.patch", "two.patch"):
            (d / name).write_text("")
        (d / "series").write_text("# header\n\none.patch\ntwo.patch -p1  # note\n")
        self.assertEqual(reset.read_series(d), [d / "one.patch", d / "two.patch"])

    def test_listed_but_missing_file_raises(self):
        d = self.tmp / "patches"
        d.mkdir()
        (d / "series").write_text("ghost.patch\n")
        with self.assertRaises(FileNotFoundError):
            reset.read_series(d)


class TouchedReposTest(GitTestCase):
    def test_maps_paths_to_innermost_repo(self):
        src = self.make_checkout()
        repos = reset.touched_repos(src, ["a.txt", "v8/src/api.cc", "v8/src/new/dir/file.cc", "brand_new/x.cc"])
        self.assertEqual(repos, [src, src / "v8"])


class BackupTest(GitTestCase):
    def test_backup_restores_modified_deleted_new_and_binary_files(self):
        src = self.make_checkout()
        (src / "a.txt").write_text("changed\n")
        (src / "dir/b.txt").unlink()
        (src / "new.txt").write_text("new\n")
        (src / "logo.bin").write_bytes(bytes(range(256)))
        dest = self.tmp / "backup" / "src.diff"
        self.assertTrue(reset.backup_repo(src, dest))
        reset.reset_src(src, TAG)
        sh(src, "apply", str(dest))
        self.assertEqual((src / "a.txt").read_text(), "changed\n")
        self.assertFalse((src / "dir/b.txt").exists())
        self.assertEqual((src / "new.txt").read_text(), "new\n")
        self.assertEqual((src / "logo.bin").read_bytes(), bytes(range(256)))

    def test_clean_repo_writes_nothing(self):
        src = self.make_checkout()
        dest = self.tmp / "backup" / "src.diff"
        self.assertFalse(reset.backup_repo(src, dest))
        self.assertFalse(dest.parent.exists())


class ResetTest(GitTestCase):
    def test_reset_src_returns_to_tag_keeps_ignored_and_nested_repos(self):
        src = self.make_checkout()
        tag_commit = sh(src, "rev-parse", f"{TAG}^{{commit}}")
        (src / "a.txt").write_text("later\n")
        sh(src, "commit", "-q", "-am", "later")
        (src / "stray.txt").write_text("x\n")
        (src / "out").mkdir()
        (src / "out/obj.o").write_text("o\n")
        (src / ".pc").mkdir()
        (src / ".pc/applied-patches").write_text("p\n")
        (src / "v8/src/api.cc").write_text("dep edit\n")
        reset.reset_src(src, TAG)
        self.assertEqual(sh(src, "rev-parse", "HEAD"), tag_commit)
        self.assertEqual((src / "a.txt").read_text(), "a\n")
        self.assertFalse((src / "stray.txt").exists())
        self.assertTrue((src / "out/obj.o").exists())
        self.assertFalse((src / ".pc").exists())
        self.assertEqual((src / "v8/src/api.cc").read_text(), "dep edit\n")  # deps: reset_dep's job

    def test_reset_dep_discards_edits_and_untracked(self):
        src = self.make_checkout()
        dep = src / "v8"
        (dep / "src/api.cc").write_text("dep edit\n")
        (dep / "src/new.cc").write_text("n\n")
        reset.reset_dep(dep)
        self.assertEqual((dep / "src/api.cc").read_text(), "api\n")
        self.assertFalse((dep / "src/new.cc").exists())


class BackupDirTest(GitTestCase):
    def test_same_second_gets_a_new_directory(self):
        fixed = datetime.datetime(2026, 10, 2, 12, 0, 0)
        with mock.patch.object(reset, "_now", return_value=fixed):
            first = reset.new_backup_dir(self.tmp)
            first.mkdir()
            second = reset.new_backup_dir(self.tmp)
        self.assertEqual(first.name, "20261002-120000")
        self.assertEqual(second.name, "20261002-120000-2")


class MainTest(GitTestCase):
    def setUp(self):
        super().setUp()
        self.src = self.make_checkout()
        self.patches = self.tmp / "patches"
        self.patches.mkdir()
        (self.patches / "010-dep.patch").write_text(
            "--- a/v8/src/api.cc\n+++ b/v8/src/api.cc\n@@ -1 +1 @@\n-api\n+patched\n")
        (self.patches / "series").write_text("010-dep.patch\n")
        self.backups = self.tmp / "backups"

    def run_main(self, *extra: str) -> int:
        return reset.main(["--src", str(self.src), "--tag", TAG, "--backup-root", str(self.backups),
                           "--patch-dir", str(self.patches), *extra])

    def test_backs_up_then_cleans_src_and_touched_dep(self):
        (self.src / "a.txt").write_text("mine\n")
        (self.src / "v8/src/api.cc").write_text("mine too\n")
        self.assertEqual(self.run_main(), 0)
        [backup] = list(self.backups.iterdir())
        self.assertEqual(sorted(p.name for p in backup.iterdir()), ["src.diff", "v8.diff"])
        self.assertIn("mine too", (backup / "v8.diff").read_text())
        self.assertEqual((self.src / "a.txt").read_text(), "a\n")
        self.assertEqual((self.src / "v8/src/api.cc").read_text(), "api\n")

    def test_clean_tree_creates_no_backup_dir(self):
        self.assertEqual(self.run_main(), 0)
        self.assertFalse(self.backups.exists())

    def test_patch_dir_without_series_is_skipped(self):
        self.assertEqual(self.run_main("--patch-dir", str(self.tmp / "not-cloned-yet")), 0)

    def test_series_with_missing_patch_is_an_error(self):
        (self.patches / "series").write_text("010-dep.patch\nghost.patch\n")
        self.assertEqual(self.run_main(), 2)

    def test_missing_tag_is_an_error_and_touches_nothing(self):
        (self.src / "a.txt").write_text("mine\n")
        rc = reset.main(["--src", str(self.src), "--tag", "999.0.0.0", "--backup-root", str(self.backups)])
        self.assertEqual(rc, 2)
        self.assertEqual((self.src / "a.txt").read_text(), "mine\n")

    def test_not_a_git_checkout_is_an_error(self):
        rc = reset.main(["--src", str(self.tmp / "nowhere"), "--tag", TAG, "--backup-root", str(self.backups)])
        self.assertEqual(rc, 2)


if __name__ == "__main__":
    unittest.main()
