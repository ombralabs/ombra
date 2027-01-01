#!/usr/bin/env python3
"""Install Ombra artwork in Chromium sources or brand a staged macOS app before signing."""
from __future__ import annotations

import argparse
import plistlib
from pathlib import Path


def resources(src: Path, assets: Path) -> list[tuple[Path, Path]]:
    theme = src / "chrome/app/theme"
    chromium = theme / "chromium"
    if not chromium.is_dir():
        raise ValueError(f"Not a Chromium source tree: {src}")
    files = [(assets / "ombra-c-mono.svg", chromium / name)
             for name in ("product_logo.svg", "product_logo_animation.svg")]
    files.append((assets / "ombra-c-white-24.svg", src / "ui/webui/resources/images/chrome_logo_dark.svg"))
    for size in (16, 24, 48, 64, 128, 256):
        files.append((assets / f"{size}.png", chromium / f"product_logo_{size}.png"))
    files.append((assets / "22.png", chromium / "product_logo_22_mono.png"))
    for size in (24, 48, 64, 128, 256):
        files.append((assets / f"{size}.png", chromium / f"linux/product_logo_{size}.png"))
    files.append((assets / "product_logo_32.xpm", chromium / "linux/product_logo_32.xpm"))
    for scale, small, normal in ((100, "16.png", "32.png"), (200, "16@2x.png", "64.png")):
        scaled = theme / f"default_{scale}_percent/chromium"
        files.extend([
            (assets / small, scaled / "product_logo_16.png"),
            (assets / normal, scaled / "product_logo_32.png"),
            (assets / small, scaled / "favicon_password_manager.png"),
        ])
        components = src / f"components/resources/default_{scale}_percent/chromium"
        retina = "" if scale == 100 else "@2x"
        files.extend([
            (assets / f"version-logo{retina}.png", components / "product_logo.png"),
            (assets / f"version-logo-white{retina}.png", components / "product_logo_white.png"),
            (assets / small, components / "favicon_product.png"),
            (assets / f"payment-logo{retina}.png", scaled / "product_logo_name_22.png"),
            (assets / f"payment-logo-white{retina}.png", scaled / "product_logo_name_22_white.png"),
        ])
    files.append((assets / "16.png", theme / "default_100_percent/chromium/linux/product_logo_16.png"))
    for name in ("chromium.ico", "chromium_pdf.ico"):
        files.append((assets / "app.ico", chromium / "win" / name))
    for name, size in (("Logo.png", 600), ("SmallLogo.png", 176)):
        files.append((assets / f"{size}.png", chromium / "win/tiles" / name))
    for destination, size in (
        ("chrome/app/vector_icons/chrome_product.icon", 16),
        ("components/omnibox/browser/vector_icons/chrome_product.icon", 24),
        ("components/omnibox/browser/vector_icons/product_chrome_refresh_old.icon", 15),
        ("components/omnibox/browser/vector_icons/product_old.icon", 32),
        ("components/vector_icons/chromium/product.icon", 24),
        ("components/vector_icons/chromium/product_refresh.icon", 24),
    ):
        files.append((assets / f"ombra-c-{size}.icon", src / destination))
    for name in ("app.icns", "Assets.car"):
        files.append((assets / name, chromium / "mac" / name))
        files.append((assets / name, chromium / "mac/ombra" / name))
    catalog = assets / "AppIcon.xcassets"
    for asset in sorted(catalog.rglob("*")):
        if asset.is_file():
            files.append((asset, chromium / "mac/Assets.xcassets" / asset.relative_to(catalog)))
    return files


def install(src: Path | None, assets: Path, *, check: bool = False, bundle: Path | None = None) -> list[Path]:
    # Read every source first: a missing export must not leave a half-branded source tree.
    if src is None and bundle is None:
        raise ValueError("supply --src, --bundle, or both")
    files = resources(src, assets) if src is not None else []
    prepared = []
    if bundle is not None:
        destination = bundle / "Contents/Resources"
        info = bundle / "Contents/Info.plist"
        if not destination.is_dir() or not info.is_file():
            raise ValueError(f"Not a macOS app bundle: {bundle}")
        raw = info.read_bytes()
        plist = plistlib.loads(raw)
        if not isinstance(plist, dict):
            raise ValueError(f"Expected a plist dictionary in {info}")
        if (plist.get("CFBundleExecutable") != "Ombra"
                or not (bundle / "Contents/MacOS/Ombra").is_file()
                or not (bundle / "Contents/Frameworks/Ombra Framework.framework/Ombra Framework").is_file()
                or (bundle / "Contents/Frameworks/Chromium Framework.framework").exists()):
            raise ValueError(f"A native Ombra build is required; metadata cannot rebrand old Chromium binaries: {bundle}")
        fields = dict(CFBundleDisplayName="Ombra", CFBundleName="Ombra",
                      CFBundleIdentifier="org.ombralabs.ombra", CrProductDirName="Ombra",
                      CFBundleIconFile="app.icns", CFBundleIconName="AppIcon")
        if any(plist.get(key) != value for key, value in fields.items()):
            plist.update(fields)
            fmt = plistlib.FMT_BINARY if raw.startswith(b"bplist") else plistlib.FMT_XML
            prepared.append((plistlib.dumps(plist, fmt=fmt, sort_keys=False), info))
        files.extend((assets / name, destination / name) for name in ("app.icns", "Assets.car"))
    prepared.extend((source.read_bytes(), destination) for source, destination in files)
    changed = [(data, destination) for data, destination in prepared
               if not destination.is_file() or destination.read_bytes() != data]
    if not check:
        for data, destination in changed:
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(data)
    return [destination for _, destination in changed]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--src", type=Path, help="install source artwork in this Chromium checkout")
    parser.add_argument("--assets", type=Path, default=Path(__file__).resolve().parents[1] / "assets/branding")
    parser.add_argument("--check", action="store_true", help="report differences without writing files")
    parser.add_argument("--bundle", type=Path, help="set the displayed name and icons in a macOS app bundle")
    args = parser.parse_args()
    try:
        changed = install(args.src, args.assets, check=args.check, bundle=args.bundle)
    except (OSError, ValueError, plistlib.InvalidFileException) as error:
        parser.error(str(error))
    if args.check:
        for path in changed:
            print(path)
        return 1 if changed else 0
    print(f"Ombra branding: updated {len(changed)} files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
