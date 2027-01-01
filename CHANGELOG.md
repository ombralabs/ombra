# Changelog

All notable changes to the SDK contract, the SDK sources, and the shared documentation are recorded here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [Semantic Versioning](https://semver.org/), with the pre-1.0 rules described in [docs/versioning.md](docs/versioning.md).

## [Unreleased]

### Added

- C# / .NET 8+ SDK (`Ombra` `0.2.0`, Alpha, contract `>=0.2,<0.3`, engine range `>=151.0.7922.108,<159`, verified build `158.0.8127.37-3`) in `sdks/dotnet/` with `Microsoft.Playwright` (`>=1.60.0,<2.0.0`) CDP attachment, Ed25519 + SHA-256 GitHub Releases binary management, persistent profile locking, loopback SOCKS5/HTTP/HTTPS proxy relay, `MobileViewport`, browser-level `Ombra` CDP controls, and GitHub Packages NuGet publishing workflow.
- Existing Python and Node.js SDK implementations, package metadata, build tooling, and regression tests are now included in this repository.
- Repository scaffold for the Ombra SDK monorepo: eight language directories, a machine-readable manifest, and an idiomatic layout per ecosystem.
- English and Russian root READMEs with the drop-in Playwright/Puppeteer positioning, the `launch()` quick start, the SDK matrix, and the stealth design rules.
- `docs/architecture.md` — launcher and CDP-bridge boundaries, the launch sequence, trust boundaries, and failure modes.
- `docs/sdk-contract.md` — the v0.1 launch contract: options, native return types, binary resolution, profiles and seed persistence, proxy relay, humanize switches, errors, and stealth invariants.
- `docs/stealth-checkup.md` and its Russian translation — layers, targets, gates, status model, runbook, per-signal checklist, reporting, CI, and triage.
- `docs/versioning.md` — SDK, engine, and automation-client compatibility, tag conventions, support window, and compatibility matrix.
- JSON Schemas for launch options, binary info, and the conformance report.
- Language-neutral conformance cases for a basic launch, profile locking, and stealth invariants.
- `tools/check_repo.py` — structure, manifest, JSON, and local-link validation for CI.

### Changed

- Relicensed the repository, SDKs (`sdks/`), examples, docs, tooling, and Ombra Chromium engine builds from split `Apache-2.0` / `PolyForm-Noncommercial-1.0.0` to **GNU Affero General Public License v3.0 only (`AGPL-3.0-only`)** with an optional commercial license (`COMMERCIAL-LICENSE.md`). Removed `LICENSE-NONCOMMERCIAL`, added `CLA.md`, and updated `NOTICE` with upstream attributions.
- Ombra Desktop (`desktop/` and `docs/desktop/`) moved to a dedicated public repository [`ombralabs/manager`](https://github.com/ombralabs/manager) under the GNU General Public License v3.0 only (`GPL-3.0-only`).
- README translations moved to `translations/<locale>/README.md`. Find each language in the [root README](README.md).
- The SDK is a launcher and CDP bridge, not a control-plane client. It spawns the engine, connects Playwright/Puppeteer/chromedp/Ferrum/chromiumoxide, and returns the native browser object.
- The root README and SDK READMEs use `launch()` as the only entry point; the earlier profile-management quick start was removed.

### Fixed

- None yet.

### Security

- The contract requires SHA-256 verification before launch, a loopback-only CDP port, and no proxy credentials or license keys in the process command line.

## [SDKs 0.3.0] — 2027-01-01

Python `ombrabrowser`, Node.js `@ombralabs/sdk`, and .NET `Ombra` target
contract `0.2.0` (`>=0.2,<0.3`) and engine range `>=151.0.7922.108` with no
upper major cap. The default Chromium family is `159.0.8154.58`; the current
verified engine release is `159.0.8154.58-3`.

### Added

- Open-sourced the complete Chromium `159.0.8154.58` stealth patch series (`patch/`), Rust humanize and CDP captcha-event crates (`patch/crates/`), branding assets, GN configs, patch verification tooling (`patch/scripts/verify_patches.py`), and `cursory-rs/` (`LGPL-3.0-or-later`) in this repository.

### Changed

- Relicensed all SDK packages (`ombrabrowser`, `@ombralabs/sdk`, `Ombra`), repository sources, and Ombra Chromium engine builds to **GNU Affero General Public License v3.0 only (`AGPL-3.0-only`)** with an optional commercial license (`COMMERCIAL-LICENSE.md`) and contributor license agreement (`CLA.md`).

### Fixed

- Unified SOCKS5 credential length and proxy host validation across Python, Node.js, and .NET SDKs.
- Fixed Windows CI skip guard on the POSIX fake-engine launch test in `sdks/dotnet/tests/Ombra.Tests`.

## [SDKs 0.2.3] — 2026-12-12

Python `ombrabrowser`, Node.js `@ombralabs/sdk`, and .NET `Ombra` target
contract `0.2.0` (`>=0.2,<0.3`) and engine range `>=151.0.7922.108` with no
upper major cap. The default Chromium family is `159.0.8154.58`; the current
verified engine release is `159.0.8154.58-2`.

### Added

- Added `fingerprint.webrtc_ip` (`webrtcIp` in Node.js, `Fingerprint.WebrtcIp` in .NET) accepting `"auto"` or an explicit IPv4/IPv6 literal (`--webrtc-ip=<ip>`). `"auto"` resolves the public exit IP through the configured proxy (reusing the GeoIP exit IP when `timezone="auto"` or `locale="auto"` runs on the same launch) and fails closed with `ProxyError` / `ProxyException` when discovery fails.

### Fixed

- Sized the browser window automatically (`--window-size=max(1280, w),max(720, h + 88)`) when `launch_context*` / `launchContext` / `launchPuppeteer` / `LaunchContextAsync` receives an explicit `viewport` / `defaultViewport` larger than the default `1280x632` content area and `--window-size` is not already set, preventing `innerWidth > outerWidth` and `windowExceedsScreen` mismatches.
- Fixed Linux taskbar height deduction (`48` px instead of `0` px) in `fingerprint.screen` `--fingerprint-screen-info` generation across Python, Node.js, and .NET SDKs to match engine patch `002-persona-profile`.

## [SDKs 0.2.2] — 2026-12-10

Python `ombrabrowser`, Node.js `@ombralabs/sdk`, and .NET `Ombra` target
contract `0.2.0` (`>=0.2,<0.3`) and engine range `>=151.0.7922.108` with no
upper major cap. The default Chromium family is `159.0.8154.58`; the current
verified engine release is `159.0.8154.58-1`.

### Fixed

- Unified Python SDK installer locking (`~/.ombra/.install.lock` across full update/download/clear-cache), millisecond `.last_check_*` markers (with legacy-seconds migration), Ed25519-verified mirror `.latest_*` markers, and `version="latest"` / `OMBRA_VERSION=latest` parity with Node.js and .NET SDKs.
- Added optional `OMBRA_GITHUB_TOKEN` / `GITHUB_TOKEN` support across Python, Node.js, and .NET SDKs (sent strictly to `api.github.com` and stripped on redirects), automatic pruning of superseded engine versions on unpinned channel updates (keeping the latest active version per channel), `force_update_check` / `forceUpdateCheck` / `ForceUpdateCheck` on `ensure_binary` / `ensureBinary` / `EnsureBinaryAsync`, and clearer CLI `update` messaging when an external desktop-app or env binary override is active.

## [SDKs 0.2.1] — 2026-12-10

Python `ombrabrowser`, Node.js `@ombralabs/sdk`, and .NET `Ombra` target
contract `0.2.0` (`>=0.2,<0.3`) and engine range `>=151.0.7922.108` with no
upper major cap. The default Chromium family is `159.0.8154.58`; the current
verified engine release is `159.0.8154.58-1`.

### Changed

- Removed the `<159` upper engine version cap across Python, Node.js, and .NET SDKs (`>=151.0.7922.108`, default Chromium family `159.0.8154.58`) so new major Chromium engine releases auto-update seamlessly without an SDK upper-bound bump.
- Upgraded GitHub Actions workflows to native Node.js 24 actions and marked `.NET SDK` tag releases `--latest=false` so SDK tags do not displace the engine as GitHub's `Latest` release.

### Fixed

- Fixed `.NET` SDK `.tar.gz`/`.tar.xz` extraction (`ArchiveExtractor`) failing on macOS `bsdtar` PAX archives containing base-256 (`0x80`) UID/GID fields and binary `SCHILY.xattr.*` records, and hardened Node.js PAX record framing to index by raw bytes instead of UTF-16 string offsets.

## [SDKs 0.2.0] — 2026-11-21

Python `ombrabrowser` and Node.js `@ombralabs/sdk` target contract `0.2.0`
(`>=0.2,<0.3`) and engine range `>=151.0.7922.108,<159`. The default Chromium
family is `158.0.8127.37`; the current verified engine release is
`158.0.8127.37-3`.

### Added

- Native mobile page layout through `mobile_viewport` / `mobileViewport`, preserving saved-profile host OS validation and explicit Playwright context viewports.

### Changed

- Download browser releases from GitHub Releases by default with Ed25519, SHA-256, and archive size verification. Explicit legacy mirrors remain supported; GitHub failures do not fall back to GCore.
- Resolve native `Ombra.app/Contents/MacOS/Ombra`, `ombra`, and `ombra.exe` engine layouts while preserving historical Chromium layouts, existing 151 release pins, and verified caches.

### Removed

- **Breaking:** the `captcha` launch option, automatic CAPTCHA flags, and dedicated CAPTCHA CDP helpers, event recorders, types, and module entrypoints. Remove the option and imports from `ombrabrowser.captcha` or `@ombralabs/sdk/captcha` before upgrading. Generic CDP sessions, humanize controls, and native agent commands remain available.

## [0.1.0] — contract draft

The initial contract draft was `0.1.0`. Python packages `0.1.0`–`0.1.3` and the
Node.js package `0.1.0` preceded the `0.2.0` contract release.
