"""Tests for scripts/mac/mtimes.py (scripts/mac/q). Run: "$PY" -m unittest discover -s scripts/mac/tests -v"""
from __future__ import annotations

import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import mtimes  # noqa: E402

BUILD_NS = 1_700_000_000_000_000_000


class MtimesTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.tree = Path(self.tmp.name) / "src"
        self.tree.mkdir()
        self.record = Path(self.tmp.name) / "record.json"
        for name in ("a.h", "b.cc"):
            (self.tree / name).write_text(name)
            os.utime(self.tree / name, ns=(BUILD_NS, BUILD_NS))

    def tearDown(self):
        self.tmp.cleanup()

    def mtime(self, name):
        return (self.tree / name).stat().st_mtime_ns

    def build_file(self, name, mtime_ns):
        path = self.tree / "out" / "Ombra" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("")
        os.utime(path, ns=(mtime_ns, mtime_ns))
        return path

    def test_same_bytes_get_the_build_mtime_back_and_edited_files_keep_theirs(self):
        mtimes.save(self.record, self.tree, ["a.h", "b.cc", "gone.cc"])
        (self.tree / "a.h").write_text("a.h")      # a pop and a push: same bytes, new mtime
        (self.tree / "b.cc").write_text("edited")  # an edit in between
        self.assertEqual(mtimes.restore(self.record, self.tree, complete=False), 1)
        self.assertEqual(self.mtime("a.h"), BUILD_NS)
        self.assertNotEqual(self.mtime("b.cc"), BUILD_NS)
        self.assertTrue(self.record.exists(), "kept until the series is whole again")

    def test_the_first_record_wins_until_the_series_is_whole(self):
        mtimes.save(self.record, self.tree, ["a.h"])
        (self.tree / "a.h").write_text("popped")
        mtimes.save(self.record, self.tree, ["a.h"])  # a second pop
        (self.tree / "a.h").write_text("a.h")
        self.assertEqual(mtimes.restore(self.record, self.tree, complete=True), 1)
        self.assertEqual(self.mtime("a.h"), BUILD_NS)
        self.assertFalse(self.record.exists())

    def test_restore_without_a_record_does_nothing(self):
        self.assertEqual(mtimes.restore(self.record, self.tree, complete=True), 0)

    def assert_a_build_drops_the_record(self, name):
        mtimes.save(self.record, self.tree, ["a.h"])
        (self.tree / "a.h").write_text("a.h")  # a pop and a push: same bytes, new mtime
        self.build_file(name, self.record.stat().st_mtime_ns + 1_000_000_000)  # a build ran after the save
        self.assertEqual(mtimes.restore(self.record, self.tree, complete=False), -1)
        self.assertNotEqual(self.mtime("a.h"), BUILD_NS)
        self.assertFalse(self.record.exists())

    def test_a_ninja_build_while_patches_were_off_drops_the_record_and_restores_nothing(self):
        self.assert_a_build_drops_the_record(".ninja_log")

    def test_a_siso_build_while_patches_were_off_drops_the_record_and_restores_nothing(self):
        self.assert_a_build_drops_the_record("siso_metrics.json")

    def test_the_build_the_record_describes_does_not_stop_the_restore(self):
        mtimes.save(self.record, self.tree, ["a.h"])
        self.build_file(".ninja_log", self.record.stat().st_mtime_ns - 1_000_000_000)  # built before the save
        (self.tree / "a.h").write_text("a.h")
        self.assertEqual(mtimes.restore(self.record, self.tree, complete=False), 1)
        self.assertEqual(self.mtime("a.h"), BUILD_NS)


if __name__ == "__main__":
    unittest.main()
