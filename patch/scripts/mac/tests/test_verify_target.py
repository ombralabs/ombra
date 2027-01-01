"""Tests for verify_patches.py (targets, Layer 2 strict markers/version) and 135 FFI parity."""
from __future__ import annotations

import importlib.util
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PATCH_ROOT = Path(__file__).resolve().parents[3]
VERIFY = PATCH_ROOT / "scripts/verify_patches.py"


def load_verify():
    spec = importlib.util.spec_from_file_location("verify_patches", VERIFY)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def run_verify(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, str(VERIFY), *args], text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE)


class VerifyTargetTest(unittest.TestCase):
    def test_mac_target_is_accepted(self):
        with tempfile.TemporaryDirectory() as tree:
            result = run_verify("--tree", tree, "--target", "mac")
        self.assertNotIn("invalid choice", result.stderr)

    def test_unknown_target_is_still_rejected(self):
        with tempfile.TemporaryDirectory() as tree:
            result = run_verify("--tree", tree, "--target", "android")
        self.assertIn("invalid choice", result.stderr)

    def test_layer2_rejects_wrong_version_and_missing_required_markers(self):
        mod = load_verify()
        expected_version = (PATCH_ROOT / "UPSTREAM_REVISION").read_text(encoding="utf-8").strip()
        manifest = {
            "patches": {
                "065-canvas-bridge.patch": {
                    "markers": ["ombra-canvas-bridge/1", "CanvasBridge"],
                    "required_markers": ["ombra-canvas-bridge/1"],
                },
                "200-in-browser-ai-agent.patch": {
                    "markers": ["agent-llm-url", "Ombra Agent"],
                    "required_markers": ["Ombra Agent"],
                },
            }
        }
        series = list(manifest["patches"].keys())

        with tempfile.TemporaryDirectory() as td:
            stale = Path(td) / "ombra"
            # Has generic markers but old Chromium version and lacks required implementation markers.
            stale.write_bytes(b"158.0.8127.37 CanvasBridge agent-llm-url")
            fails = mod.layer2_binary(stale, manifest, series, "linux")
            self.assertTrue(any("version mismatch" in f for f in fails), fails)
            self.assertTrue(any("065-canvas-bridge.patch" in f and "required marker" in f for f in fails), fails)
            self.assertTrue(any("200-in-browser-ai-agent.patch" in f and "required marker" in f for f in fails), fails)

            fresh = Path(td) / "ombra-fresh"
            fresh.write_bytes(f"{expected_version} ombra-canvas-bridge/1 Ombra Agent".encode("utf-8"))
            self.assertEqual(mod.layer2_binary(fresh, manifest, series, "linux"), [])

    def test_135_humanize_ffi_initializes_all_mouse_context_fields(self):
        """Patch 135's ombra/humanize/ffi.rs must stay compilable against crates/ombra-humanize
        even without patch 970."""
        mouse_rs = (PATCH_ROOT / "crates/ombra-humanize/src/mouse.rs").read_text(encoding="utf-8")
        struct_match = re.search(r"pub struct MouseContext\s*\{(.*?)\n\}", mouse_rs, re.S)
        self.assertIsNotNone(struct_match, "MouseContext struct not found in mouse.rs")
        expected_fields = set(re.findall(r"pub\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*:", struct_match.group(1)))
        self.assertTrue(expected_fields)

        patch_135 = (PATCH_ROOT / "patches/135-ombra-humanize.patch").read_text(encoding="utf-8")
        init_match = re.search(r"\+\s*let context = MouseContext \{(.*?)\n\+\s*\};", patch_135, re.S)
        self.assertIsNotNone(init_match, "MouseContext initializer not found in 135-ombra-humanize.patch")
        init_fields = set(re.findall(r"^\+\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*:", init_match.group(1), re.M))
        self.assertEqual(init_fields, expected_fields, "135-ombra-humanize.patch MouseContext FFI drift")


if __name__ == "__main__":
    unittest.main()
