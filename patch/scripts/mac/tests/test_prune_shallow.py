"""Tests for scripts/mac/prune_shallow.py (sync.sh step 4) on temporary git repositories."""
from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prune_shallow  # noqa: E402

GIT_ENV = {
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.com",
    "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.com",
}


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


class PruneTest(unittest.TestCase):
    """src pins dependency `dep` (a shallow clone of `origin`) as a gitlink. `origin` has two
    commits; the shallow clone sits on the first, src's tree is pinned to the second unless a
    test says otherwise."""

    def setUp(self):
        env = mock.patch.dict(os.environ, GIT_ENV)
        env.start()
        self.addCleanup(env.stop)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name).resolve()
        self.origin = init_repo(self.tmp / "origin", {"f.txt": "one\n"})
        self.old = sh(self.origin, "rev-parse", "HEAD")
        self.src = init_repo(self.tmp / "src", {"a.txt": "a\n"})
        subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{self.origin}", str(self.src / "dep")],
                       check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.dep = self.src / "dep"
        self.assertTrue((self.dep / ".git" / "shallow").is_file())
        (self.origin / "f.txt").write_text("two\n")
        sh(self.origin, "commit", "-q", "-am", "two")
        self.new = sh(self.origin, "rev-parse", "HEAD")
        self.pin(self.new)
        self.removed: list[Path] = []

    def pin(self, sha: str) -> None:
        """Record dep as a gitlink at `sha` in src's HEAD tree."""
        sh(self.src, "update-index", "--add", "--cacheinfo", f"160000,{sha},dep")
        sh(self.src, "commit", "-q", "-m", f"pin dep {sha[:7]}")
        self.rev = sh(self.src, "rev-parse", "HEAD")

    def prune(self) -> list[str]:
        return prune_shallow.prune(self.src, self.rev, remove=self.removed.append)

    def test_clean_shallow_dep_with_changed_revision_is_removed(self):
        self.assertEqual(self.prune(), ["dep"])
        self.assertEqual(self.removed, [self.dep])

    def test_dep_already_at_pinned_revision_is_kept(self):
        self.pin(self.old)
        self.assertEqual(self.prune(), [])

    def test_dep_with_local_edit_is_kept(self):
        (self.dep / "f.txt").write_text("mine\n")
        self.assertEqual(self.prune(), [])

    def test_edit_inside_nested_repo_is_seen_despite_ignoresubmodules_dirty(self):
        init_repo(self.dep / "sub", {"s.txt": "s\n"})
        sh(self.dep, "-c", "advice.addEmbeddedRepo=false", "add", "sub")
        sh(self.dep, "commit", "-q", "-m", "add sub")
        sh(self.dep, "config", "diff.ignoreSubmodules", "dirty")   # what gclient sets
        (self.dep / "sub" / "s.txt").write_text("mine\n")
        self.assertEqual(sh(self.dep, "status", "--porcelain"), "")  # invisible by default
        self.assertEqual(self.prune(), [])

    def test_dep_whose_git_status_fails_is_kept(self):
        (self.dep / ".git" / "index").write_bytes(b"garbage")
        self.assertEqual(self.prune(), [])

    def test_full_history_dep_is_kept(self):
        os.remove(self.dep / ".git" / "shallow")
        self.assertEqual(self.prune(), [])

    def test_repo_nested_inside_a_dependency_is_not_pinned_and_kept(self):
        # Like angle/third_party/VK-GL-CTS: a shallow repo recorded as a gitlink in dep's tree.
        subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{self.origin}", str(self.dep / "third_party" / "inner")],
                       check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        sh(self.dep, "-c", "advice.addEmbeddedRepo=false", "add", "third_party/inner")
        sh(self.dep, "commit", "-q", "-m", "add inner")
        self.assertEqual(self.prune(), ["dep"])  # only the pinned one; inner is judged with dep

    def test_out_dir_and_src_itself_are_never_candidates(self):
        subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{self.origin}", str(self.src / "out" / "x")],
                       check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(self.prune(), ["dep"])
        self.assertNotIn(self.src, self.removed)

    def test_main_prints_each_removed_repo(self):
        import contextlib, io
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = prune_shallow.main(["--src", str(self.src), "--rev", self.rev, "--dry-run"])
        self.assertEqual(rc, 0)
        self.assertIn("re-clone (shallow, revision changes): dep", out.getvalue())
        self.assertTrue(self.dep.exists())  # dry run


if __name__ == "__main__":
    unittest.main()
