# Ombra Chromium Patches

Self-contained Chromium `159.0.8154.58` ([UPSTREAM_REVISION](UPSTREAM_REVISION)) patch series, Rust crates, branding assets, GN build configurations, and patch-application / verification tooling.

Licensed under [AGPL-3.0-only](../LICENSE) (or a separate [Commercial License](../COMMERCIAL-LICENSE.md)). Runtime mouse trajectories live in [`cursory-rs/`](../cursory-rs/README.md) (`LGPL-3.0-or-later`). Upstream attributions are recorded in [CREDITS.md](CREDITS.md) and [NOTICE](../NOTICE).

## Layout

```text
patch/
├── UPSTREAM_REVISION          # Pinned Chromium version (159.0.8154.58)
├── CREDITS.md                 # Upstream and third-party attributions
├── patches/
│   ├── series                 # Ordered list of 56 active patches
│   ├── README.md              # Per-patch catalog and seed model
│   └── *.patch                # Unified diffs (-p1) applied on top of ungoogled overlays
├── crates/
│   ├── ombra-humanize/        # Rust humanize planner crate (compiled by patch 135)
│   └── ombra-captcha/         # Optional Rust captcha detector/events crate (compiled by patch 970)
├── assets/branding/           # Ombra icons and assets installed by apply-branding.py
├── config/
│   ├── pins.env               # Pinned ungoogled-chromium / overlay tags and SHA-256 checksums
│   ├── args.linux.gn          # GN args for Linux x64
│   ├── args.mac.gn            # GN args for macOS arm64
│   └── args.win.gn            # GN args for Windows x64 cross-build
└── scripts/
    ├── verify_patches.py      # 3-layer patch-integrity gate (series, reverse-apply, binary markers)
    ├── patch_markers.json     # Per-patch binary markers and runtime witnesses
    ├── apply-branding.py      # Installs assets/branding/ into Chromium src
    ├── linux/                 # Linux/Windows base fetch & patch application pipeline
    └── mac/                   # macOS sync, quilt patch workflow & reset pipeline
```

## Patch Stack Order

Patches are applied in four layers:

1. **Upstream Chromium** at [UPSTREAM_REVISION](UPSTREAM_REVISION) (`159.0.8154.58`).
2. **ungoogled-chromium** (`UG_TAG` in [config/pins.env](config/pins.env)), excluding `0019-disable-battery-status-service.patch`.
3. **ungoogled-chromium-windows** overlay (`UGW_TAG` in [config/pins.env](config/pins.env)).
4. **Ombra series** ([patches/series](patches/series)), followed by branding installation ([scripts/apply-branding.py](scripts/apply-branding.py)) and linking/copying `crates/ombra-humanize` and `crates/ombra-captcha` into `src/ombra/*/crate`.

## Quick Verification (No Chromium Tree Needed)

Verify series/files/manifest consistency (Layer 0):

```bash
python3 patch/scripts/verify_patches.py
```

Run the patch-tooling unit tests:

```bash
python3 -m unittest discover -s patch/scripts/linux/tests -p "test_*.py" -v
python3 -m unittest discover -s patch/scripts/mac/tests -p "test_*.py" -v
```

Run the Rust crate unit tests (including full `cursory-rs` C ABI integration):

```bash
(cd cursory-rs && cargo test --locked --release)
(cd patch/crates/ombra-humanize && cargo test --locked --release)
(cd patch/crates/ombra-captcha && cargo test --locked --release)
```

## Building and Installing `cursory-rs` (`libcursory`)

Patch `135-ombra-humanize.patch` loads `cursory-rs` dynamically at run time (LGPL-3.0-or-later). If the shared library is not installed beside the built browser, Chromium still runs but falls back to simplified pointer movement instead of Cursory trajectories.

- **macOS** (set `@rpath` install name so no build path is embedded):
  ```bash
  (cd cursory-rs && RUSTFLAGS="-C link-arg=-Wl,-install_name,@rpath/libcursory.dylib" cargo build --release --locked --lib)
  cp cursory-rs/target/release/libcursory.dylib \
    "$OUT/Ombra.app/Contents/Frameworks/Ombra Framework.framework/Versions/$(cat patch/UPSTREAM_REVISION)/Libraries/"
  ```
- **Linux** (place beside the `ombra` executable):
  ```bash
  (cd cursory-rs && cargo build --release --locked --lib)
  cp cursory-rs/target/release/libcursory.so "$OUT/"
  ```
- **Windows** (native or cross-compiled for `x86_64-pc-windows-msvc`; place beside `ombra.exe` and `chrome.dll`):
  ```bash
  (cd cursory-rs && cargo build --release --locked --lib)
  cp cursory-rs/target/release/cursory.dll "$OUT/"
  ```

## Linux Desktop Integration & Packaging

Patches `246-application-branding.patch` and `247-ombra-native-identity.patch` standardize the Linux desktop identifier on `ombra` (`ombra.desktop` and icon name `ombra`). When building DEB, RPM, or AppImage packages from these patches, install the desktop entry at `/usr/share/applications/ombra.desktop` with `Icon=ombra`, `StartupWMClass=Ombra`, and executable `/usr/bin/ombra` so window grouping, icons, and default-browser registration match the binary.

## Applying Patches on Linux (for Linux x64 & Windows x64 Builds)

Prerequisites: `bash`, `git`, `curl`, `tar`, `xz`, GNU `patch`, `python3`, `unzip`, `gperf`.

```bash
# Optional: override workspace directory (default: $HOME/ombra-build)
export OMBRA_BUILD="$HOME/ombra-build"

# 1. Download verified Chromium tarball, ungoogled overlays, toolchain, and snapshot base
bash patch/scripts/linux/fetch.sh

# 2. Reset to base, apply patches/series, install branding, copy crates, and run verify_patches.py
bash patch/scripts/linux/apply.sh
```

## Applying Patches on macOS

Prerequisites: Chromium checkout with `depot_tools` (`CHROMIUM_ROOT`, default `$HOME/chromium`), Homebrew `gpatch` and `quilt` (`brew install gpatch quilt`).

```bash
# Optional: override Chromium root directory (default: $HOME/chromium)
export CHROMIUM_ROOT="$HOME/chromium"

# 1. Sync Chromium checkout to UPSTREAM_REVISION and clone pinned ungoogled overlays
bash patch/scripts/mac/sync.sh

# 2. Reset tree, apply ungoogled overlays + patches/series (quilt), install branding, link crates, verify
bash patch/scripts/mac/apply.sh
```

## External Upstream Dependencies

Applying the patch series fetches only pinned upstream open-source sources verified by commit/tag or SHA-256 in [config/pins.env](config/pins.env):

- Chromium source & toolchain (`storage.googleapis.com`, `chromium.googlesource.com`, `chrome-infra-packages.appspot.com`)
- `ungoogled-software/ungoogled-chromium` (`UG_TAG`)
- `ungoogled-software/ungoogled-chromium-windows` (`UGW_TAG`)
