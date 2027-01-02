<p align="center">
<img src="assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="https://www.npmjs.com/package/@ombralabs/mcp"><img src="https://img.shields.io/npm/v/@ombralabs/mcp?label=MCP" alt="MCP"></a>
<a href="LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="License"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Release"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Stars"></a>
</p>

<p align="center">
<a href="#install"><strong>Install</strong></a> ·
<a href="#quickstart">Quickstart</a> ·
<a href="#checks-and-benchmarks">Checks</a> ·
<a href="#comparison">Comparison</a> ·
<a href="#sdks-and-ecosystem">SDKs &amp; Docs</a> ·
<a href="https://github.com/ombralabs/ombra-mcp">MCP</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Languages:</strong>
<a href="README.md"><strong>English</strong></a> ·
<a href="translations/ru/README.md">Русский</a> ·
<a href="translations/de/README.md">Deutsch</a> ·
<a href="translations/es/README.md">Español</a> ·
<a href="translations/fr/README.md">Français</a> ·
<a href="translations/it/README.md">Italiano</a> ·
<a href="translations/nl/README.md">Nederlands</a> ·
<a href="translations/pl/README.md">Polski</a> ·
<a href="translations/pt/README.md">Português</a> ·
<a href="translations/ro/README.md">Română</a> ·
<a href="translations/tr/README.md">Türkçe</a> ·
<a href="translations/uk/README.md">Українська</a> ·
<a href="translations/vi/README.md">Tiếng Việt</a> ·
<a href="translations/id/README.md">Bahasa Indonesia</a> ·
<a href="translations/zh-Hans/README.md">简体中文</a> ·
<a href="translations/zh-Hant/README.md">繁體中文</a> ·
<a href="translations/ja/README.md">日本語</a> ·
<a href="translations/ko/README.md">한국어</a> ·
<a href="translations/th/README.md">ไทย</a> ·
<a href="translations/hi/README.md">हिंदी</a> ·
<a href="translations/fil/README.md">Filipino</a> ·
<a href="translations/km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Fully open-source stealth Chromium with C++ source-level fingerprint controls and native humanized input.</h3>

<table><tr><td>
Not a bundle of launch flags and not JavaScript injection on top of the page. A real, fully open-source Chromium browser (<code>AGPL-3.0-only</code>) with fingerprint patches compiled into C++ source and humanized input running inside the browser process. Drop-in launch replacement for official Playwright and Puppeteer over local CDP — no license keys, no accounts, no session limits.
</td></tr></table>

<p align="center">
<img src="assets/demo.gif" width="820" alt="Ombra — live Playwright drop-in with native humanized input and L0-L5 stealth verification">
</p>

- **Fully open source (`AGPL-3.0-only`)** — engine source, native input simulation, and SDKs are completely open with no sign-up, license keys, or session limits (optional [Commercial License](COMMERCIAL-LICENSE.md) for closed-source products).
- **Source-level Chromium patches** — canvas, WebGL, WebGPU, audio, fonts, GPU, screen, CSS media queries, WebRTC without STUN leaks, TLS ClientHello, timezone, locale, and automation signal removal (`navigator.webdriver`, `Runtime.enable`, headless markers).
- **Native humanized input (`humanize=True`)** — pointer trajectories, aimed clicks, typing cadence with self-correction, and scroll physics run inside Chromium. The SDK returns a plain native `Browser` with no proxy wrappers.
- **Automatic install and verification** — SDK downloads a compatible build from [GitHub Releases](https://github.com/ombralabs/ombra/releases) on first launch and verifies its Ed25519 signature and SHA-256 checksum.
- **Persistent profiles and safe proxy relay** — named profiles persist cookies, storage, and `seed` with cross-process locking; authenticated HTTP/HTTPS/SOCKS5 proxies run through a local loopback relay so credentials never appear in CLI arguments.

## Install

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Optional: auto-detect timezone/locale from proxy exit (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Or with Puppeteer (Puppeteer 25+ requires Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Hosted on GitHub Packages (NuGet) — see sdks/dotnet/README.md for source setup
dotnet add package Ombra --version 0.3.0
```

**Docker (`linux/amd64`):**

```bash
docker run --rm --ipc=host ombralabs/ombra
```

Running `playwright install chromium` is not required. Migrating from Playwright takes two lines:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Quickstart

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright or Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // or "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**For sites with anti-bot protection** (persistent profile + residential proxy + native humanize):

```python
from ombrabrowser import launch_persistent_context

context = launch_persistent_context(
    profile="pricing-eu",
    proxy="socks5://user:pass@residential-proxy:1080",
    fingerprint={"timezone": "auto", "locale": "auto"},
    headless=False,
    humanize=True,
)
page = context.new_page()
page.goto("https://example.com")
context.close()
```

See [Configuration & Humanize](docs/configuration.md) for fingerprint options, presets, Docker, and AI agent integrations, or [Troubleshooting](docs/troubleshooting.md) for Linux/container tips.

## Checks and benchmarks

Ombra ships with a reproducible verification suite covering transport (`L0`), identity (`L1`), fingerprint detectors (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), CDP/automation leaks (`L3`: rebrowser, deviceandbrowserinfo), behavior (`L4`), and cross-launch/cross-context stability (`L5`):

<p align="center">
<img src="assets/demo-turnstile.gif" width="820" alt="Ombra — live headed Chromium verification demo with humanize=True">
</p>

| Mode | Scope | Score | Grade | `L0` | `L1` | `L2` | `L3` | `L5` | Coverage | Verdict | Report |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | full (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | full (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Run locally: `node checks/benchmark/run.mjs --headless --runs 5` (add `--external fast` for external targets). Real-world results always depend on exit IP reputation, region, profile history, and launch settings.

→ **[Full checks documentation: covered surfaces, 6-layer checkup, CLI options, scoring, and regression gate (`checks/README.md`)](checks/README.md)**

## Comparison

| | **Ombra** | CloakBrowser | Camoufox | Patchright | playwright-stealth |
|---|:---:|:---:|:---:|:---:|:---:|
| **Engine** | **Chromium** | Chromium | Firefox | Chromium | Chromium |
| **C++ source patches** | ✅ | ✅ | ✅ | ❌ CDP | ❌ JS |
| **100% open source** | ✅ AGPL | ❌ Closed | ✅ MPL | ✅ Apache | ✅ MIT |
| **No keys or limits** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **Playwright & Puppeteer** | ✅ | ✅ | ⚠️ Firefox | ❌ Fork | ⚠️ Playwright |
| **Coherent seed** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **In-browser humanize** | ✅ Native | ⚠️ Wrapper | ⚠️ Helper | ❌ | ❌ |
| **Proxy auth relay** | ✅ | ⚠️ Partial | ❌ | ❌ | ❌ |
| **GUI profile manager** | ✅ | ✅ | ❌ | ❌ | ❌ |

## SDKs and ecosystem

| Component | Status | Documentation & packages |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium engine** | macOS ARM64 / Linux x64 / Windows x64 | Auto-downloaded by SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Offline GUI profile manager (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Installers](https://github.com/ombralabs/manager/releases) |
| **Ombra MCP** | MCP server for AI agents (`AGPL-3.0-only`) | [`ombralabs/ombra-mcp`](https://github.com/ombralabs/ombra-mcp) · [npm (`@ombralabs/mcp`)](https://www.npmjs.com/package/@ombralabs/mcp) |

### Documentation

- **[Checks & Benchmarks (`checks/README.md`)](checks/README.md)** — covered fingerprint surfaces, 6-layer verification, results, and CLI runner
- **[Configuration & Humanize (`docs/configuration.md`)](docs/configuration.md)** — humanized input presets, fingerprint fields, engine flags, Linux fonts, Docker, and AI agents
- **[Troubleshooting (`docs/troubleshooting.md`)](docs/troubleshooting.md)** — Xvfb/headless blocks, profiles, channel pins, macOS Gatekeeper, sync Python waits
- **[All documentation (`docs/README.md`)](docs/README.md)** — architecture, SDK contract, stealth checkup, versioning, and [SDK index (`sdks/README.md`)](sdks/README.md)

## FAQ

- **Is this a Playwright fork?** No — the SDK connects official Playwright or Puppeteer to Ombra Chromium over local CDP; all locators, waits, and types stay standard.
- **Is Ombra free, and do I need a license key?** Yes — Ombra is fully open source under [`AGPL-3.0-only`](LICENSE) with no accounts, license keys, or session limits. A [Commercial License](COMMERCIAL-LICENSE.md) is available for closed-source products (`admin@ombrabrowser.dev`).
- **Do I need Ombra Desktop?** No — the SDK spawns the engine directly (ideal for scripts, containers, and CI); [Ombra Desktop](https://github.com/ombralabs/manager) is an optional offline GUI manager.
- **Does Ombra guarantee passing every bot check?** No — detection depends on IP reputation, region, profile history, and target setup. Use [`checks/README.md`](checks/README.md) to measure your exact configuration objectively.
- **What is Ombra built for?** Authorized automation, QA testing, monitoring, research, and isolated profile management. Unauthorized access and abuse are not supported.

## Security, contributing, and license

- **Security:** Ed25519 + SHA-256 binary verification, loopback-only CDP (`127.0.0.1`), in-memory proxy secret isolation, zero telemetry. Report vulnerabilities privately via [SECURITY.md](SECURITY.md).
- **Contributing:** See [CONTRIBUTING.md](CONTRIBUTING.md), [CLA.md](CLA.md), and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Validate changes locally with `python3 tools/check_repo.py`.
- **License:** Dual-licensed under [`AGPL-3.0-only`](LICENSE) and an optional [Commercial License](COMMERCIAL-LICENSE.md). See [NOTICE](NOTICE) for third-party attributions.

## Links

[Website](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Docker Hub](https://hub.docker.com/r/ombralabs/ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Ombra MCP](https://github.com/ombralabs/ombra-mcp) · [Releases](https://github.com/ombralabs/ombra/releases) · [Changelog](CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
