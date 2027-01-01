"""Branding installation must be complete, idempotent and safe to check without writes."""
from __future__ import annotations

import importlib.util
import plistlib
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("branding", ROOT / "scripts/apply-branding.py")
branding = importlib.util.module_from_spec(spec)
spec.loader.exec_module(branding)


class BrandingTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.src = self.root / "src"
        self.theme = self.src / "chrome/app/theme/chromium"
        self.theme.mkdir(parents=True)
        self.assets = self.root / "branding"
        shutil.copytree(ROOT / "assets/branding", self.assets)

    def bundle(self):
        bundle = self.root / "Ombra.app"
        (bundle / "Contents/Resources").mkdir(parents=True)
        executable = bundle / "Contents/MacOS/Ombra"
        executable.parent.mkdir()
        executable.write_bytes(b"native executable")
        framework = bundle / "Contents/Frameworks/Ombra Framework.framework"
        framework.mkdir(parents=True)
        (framework / "Ombra Framework").write_bytes(b"native framework")
        (bundle / "Contents/Info.plist").write_bytes(plistlib.dumps({"CFBundleExecutable": "Ombra"}))
        return bundle

    def test_icons_reach_native_and_internal_resources_without_rewriting_unchanged_files(self):
        bundle = self.bundle()
        neutral = self.theme / "win/app_list.ico"
        neutral.parent.mkdir()
        neutral.write_bytes(b"neutral launcher glyph")
        changed = branding.install(self.src, self.assets, bundle=bundle)
        self.assertEqual(neutral.read_bytes(), b"neutral launcher glyph")
        self.assertEqual((self.theme / "win/chromium.ico").read_bytes(), (self.assets / "app.ico").read_bytes())
        self.assertEqual((bundle / "Contents/Resources/Assets.car").read_bytes(), (self.assets / "Assets.car").read_bytes())
        for name in ("Assets.car", "app.icns"):
            self.assertEqual((self.theme / "mac/ombra" / name).read_bytes(), (self.assets / name).read_bytes())
        retina = self.src / "chrome/app/theme/default_200_percent/chromium/product_logo_16.png"
        self.assertEqual(retina.read_bytes(), (self.assets / "16@2x.png").read_bytes())
        expected = {
            "components/resources/default_100_percent/chromium/product_logo.png": "version-logo.png",
            "components/resources/default_100_percent/chromium/product_logo_white.png": "version-logo-white.png",
            "components/resources/default_100_percent/chromium/favicon_product.png": "16.png",
            "components/resources/default_200_percent/chromium/product_logo.png": "version-logo@2x.png",
            "components/resources/default_200_percent/chromium/product_logo_white.png": "version-logo-white@2x.png",
            "components/resources/default_200_percent/chromium/favicon_product.png": "16@2x.png",
            "chrome/app/theme/default_100_percent/chromium/product_logo_name_22.png": "payment-logo.png",
            "chrome/app/theme/default_100_percent/chromium/product_logo_name_22_white.png": "payment-logo-white.png",
            "chrome/app/theme/default_200_percent/chromium/product_logo_name_22.png": "payment-logo@2x.png",
            "chrome/app/theme/default_200_percent/chromium/product_logo_name_22_white.png": "payment-logo-white@2x.png",
            "chrome/app/theme/default_100_percent/chromium/favicon_password_manager.png": "16.png",
            "chrome/app/theme/default_200_percent/chromium/favicon_password_manager.png": "16@2x.png",
            "chrome/app/theme/chromium/product_logo_animation.svg": "ombra-c-mono.svg",
            "ui/webui/resources/images/chrome_logo_dark.svg": "ombra-c-white-24.svg",
            "chrome/app/theme/chromium/win/tiles/Logo.png": "600.png",
            "chrome/app/theme/chromium/win/tiles/SmallLogo.png": "176.png",
            "chrome/app/theme/chromium/win/chromium_pdf.ico": "app.ico",
        }
        for destination, source in expected.items():
            self.assertEqual((self.src / destination).read_bytes(), (self.assets / source).read_bytes(), destination)
        vectors = {
            "chrome/app/vector_icons/chrome_product.icon": 16,
            "components/omnibox/browser/vector_icons/chrome_product.icon": 24,
            "components/omnibox/browser/vector_icons/product_chrome_refresh_old.icon": 15,
            "components/omnibox/browser/vector_icons/product_old.icon": 32,
            "components/vector_icons/chromium/product.icon": 24,
            "components/vector_icons/chromium/product_refresh.icon": 24,
        }
        for destination, size in vectors.items():
            self.assertEqual((self.src / destination).read_bytes(),
                             (self.assets / f"ombra-c-{size}.icon").read_bytes(), destination)
        before = {path: path.stat().st_mtime_ns for path in changed}
        self.assertEqual(branding.install(self.src, self.assets, bundle=bundle), [])
        self.assertEqual({path: path.stat().st_mtime_ns for path in changed}, before)

    def test_internal_logo_exports_preserve_upstream_canvas_dimensions(self):
        for prefix, width, height in (("version-logo", 171, 32), ("payment-logo", 97, 22)):
            for white in ("", "-white"):
                for retina, scale in (("", 1), ("@2x", 2)):
                    path = self.assets / f"{prefix}{white}{retina}.png"
                    self.assertTrue(path.is_file(), path)
                    self.assertEqual(struct.unpack(">II", path.read_bytes()[16:24]),
                                     (width * scale, height * scale), path)

    def test_native_bundle_gets_own_identity_without_changing_executable(self):
        bundle = self.bundle()
        resources = bundle / "Contents/Resources"
        info = bundle / "Contents/Info.plist"
        original = {"CFBundleName": "Chromium", "CFBundleDisplayName": "Chromium",
                    "CFBundleExecutable": "Ombra", "CFBundleIdentifier": "org.chromium.Chromium"}
        info.write_bytes(plistlib.dumps(original, fmt=plistlib.FMT_BINARY))
        icon = resources / "app.icns"
        icon.write_bytes(b"old icon")
        cmd = [sys.executable, str(ROOT / "scripts/apply-branding.py"), "--bundle", str(bundle)]

        check = subprocess.run([*cmd, "--check"], capture_output=True, text=True)
        self.assertEqual(check.returncode, 1, check.stderr)
        self.assertIn(str(info), check.stdout)
        self.assertEqual(plistlib.loads(info.read_bytes()), original)
        self.assertEqual(icon.read_bytes(), b"old icon")
        subprocess.run(cmd, check=True, capture_output=True)
        self.assertEqual(plistlib.loads(info.read_bytes()), dict(original, CFBundleName="Ombra",
                         CFBundleDisplayName="Ombra", CFBundleIdentifier="org.ombralabs.ombra",
                         CrProductDirName="Ombra", CFBundleIconFile="app.icns", CFBundleIconName="AppIcon"))
        for name in ("app.icns", "Assets.car"):
            self.assertEqual((resources / name).read_bytes(), (self.assets / name).read_bytes())
        subprocess.run([*cmd, "--check"], check=True, capture_output=True)

    def test_metadata_does_not_turn_an_old_chromium_binary_into_ombra(self):
        bundle = self.bundle()
        info = bundle / "Contents/Info.plist"
        info.write_bytes(plistlib.dumps({"CFBundleExecutable": "Chromium"}))
        with self.assertRaisesRegex(ValueError, "native Ombra"):
            branding.install(self.src, self.assets, bundle=bundle)
        self.assertFalse((self.theme / "product_logo.svg").exists())
        self.assertFalse((bundle / "Contents/Resources/app.icns").exists())

    def test_renamed_executable_with_old_framework_is_rejected_before_writes(self):
        bundle = self.bundle()
        framework = bundle / "Contents/Frameworks/Ombra Framework.framework"
        framework.rename(framework.with_name("Chromium Framework.framework"))
        with self.assertRaisesRegex(ValueError, "native Ombra"):
            branding.install(self.src, self.assets, check=True, bundle=bundle)
        self.assertFalse((self.theme / "product_logo.svg").exists())

    def test_check_only_reports_differences_and_missing_export_prevents_all_writes(self):
        icon = self.theme / "product_logo.svg"
        icon.write_text("original")
        self.assertTrue(branding.install(self.src, self.assets, check=True))
        self.assertEqual(icon.read_text(), "original")
        (self.assets / "Assets.car").unlink()
        with self.assertRaises(FileNotFoundError):
            branding.install(self.src, self.assets)
        self.assertEqual(list(self.theme.rglob("*")), [icon])


if __name__ == "__main__":
    unittest.main()
