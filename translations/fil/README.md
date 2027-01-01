<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Lisensya"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Bersyon ng Release"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Mga Bituin"></a>
</p>

<p align="center">
<a href="#pag-install"><strong>Pag-install</strong></a> ·
<a href="#mabilisang-pagsisimula">Mabilisang pagsisimula</a> ·
<a href="#mga-pagsusuri-at-benchmark">Mga pagsusuri</a> ·
<a href="#paghahambing">Paghahambing</a> ·
<a href="#mga-sdk-at-ecosystem">Mga SDK &amp; Docs</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Mga wika:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="../nl/README.md">Nederlands</a> ·
<a href="../pl/README.md">Polski</a> ·
<a href="../pt/README.md">Português</a> ·
<a href="../ro/README.md">Română</a> ·
<a href="../tr/README.md">Türkçe</a> ·
<a href="../uk/README.md">Українська</a> ·
<a href="../vi/README.md">Tiếng Việt</a> ·
<a href="../id/README.md">Bahasa Indonesia</a> ·
<a href="../zh-Hans/README.md">简体中文</a> ·
<a href="../zh-Hant/README.md">繁體中文</a> ·
<a href="../ja/README.md">日本語</a> ·
<a href="../ko/README.md">한국어</a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="README.md"><strong>Filipino</strong></a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Ganap na open-source na stealth Chromium na may C++ source-level na kontrol sa fingerprint at native na mala-taong input.</h3>

<table><tr><td>
Hindi ito koleksyon ng mga launch flag at hindi rin JavaScript injection sa ibabaw ng pahina. Isa itong totoong, ganap na open-source na browser na Chromium (<code>AGPL-3.0-only</code>) na may mga patch sa fingerprint na naka-compile mismo sa C++ source code at mala-taong input na tumatakbo sa loob ng proseso ng browser. Direktang pamalit sa pag-launch para sa opisyal na Playwright at Puppeteer sa pamamagitan ng lokal na CDP — walang license key, walang account, at walang limitasyon sa session.
</td></tr></table>

- **Ganap na open source (`AGPL-3.0-only`)** — ganap na bukas ang source code ng engine, native na simulasyon ng input, at mga SDK nang walang sign-up, license key, o limitasyon sa session (may opsyonal na [Commercial License](../../COMMERCIAL-LICENSE.md) para sa mga closed-source na produkto).
- **Mga patch sa antas ng source code ng Chromium** — canvas, WebGL, WebGPU, audio, mga font, GPU, screen, mga CSS media query, WebRTC nang walang STUN leak, TLS ClientHello, timezone, locale, at pag-alis ng mga palatandaan ng automation (`navigator.webdriver`, `Runtime.enable`, mga marker ng headless).
- **Native na mala-taong input (`humanize=True`)** — mga trajectory ng pointer, nakatutok na pag-click, ritmo ng pag-type na may kusang pagwawasto ng typo, at pisika ng pag-scroll na tumatakbo sa loob mismo ng Chromium. Nagbabalik ang SDK ng purong native na `Browser` nang walang mga proxy wrapper.
- **Awtomatikong pag-install at pag-verify** — sa unang pag-launch, dina-download ng SDK ang tugmang build mula sa [GitHub Releases](https://github.com/ombralabs/ombra/releases) at vine-verify ang Ed25519 signature at SHA-256 checksum nito.
- **Mga persistent na profile at ligtas na proxy relay** — pinananatili ng mga pinangalanang profile ang cookies, storage, at `seed` na may cross-process locking; ang mga authenticated na HTTP/HTTPS/SOCKS5 proxy ay dumadaan sa lokal na loopback relay upang hindi kailanman lumabas ang mga kredensyal sa mga argumento ng CLI.

## Pag-install

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opsyonal: awtomatikong tukuyin ang timezone/locale mula sa exit ng proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# O gamit ang Puppeteer (nangangailangan ang Puppeteer 25+ ng Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Naka-host sa GitHub Packages (NuGet) — tingnan ang sdks/dotnet/README.md para sa setup ng source
dotnet add package Ombra --version 0.3.0
```

Hindi kailangang patakbuhin ang `playwright install chromium`. Dalawang linya lamang ang kailangan sa paglipat mula sa Playwright:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Mabilisang pagsisimula

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright o Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // o "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Para sa mga site na may proteksyong anti-bot** (persistent na profile + residential proxy + native na `humanize`):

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

Tingnan ang [Konpigurasyon at Humanize](../../docs/configuration.md) para sa mga opsyon sa fingerprint, mga preset, Docker, at integrasyon sa mga AI agent, o ang [Pag-troubleshoot](../../docs/troubleshooting.md) para sa mga gabay sa Linux at container.

## Mga pagsusuri at benchmark

May kasamang mauulit na verification suite ang Ombra na sumasaklaw sa transport (`L0`), identity (`L1`), mga fingerprint detector (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), mga leak ng CDP/automation (`L3`: rebrowser, deviceandbrowserinfo), behavior (`L4`), at katatagan sa pagitan ng mga pag-launch at context (`L5`):

| Mode | Saklaw | Marka | Grado | `L0` | `L1` | `L2` | `L3` | `L5` | Sakop | Hatol | Ulat |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | buo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | buo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Patakbuhin nang lokal: `node checks/benchmark/run.mjs --headless --runs 5` (idagdag ang `--external fast` para sa mga panlabas na target). Palaging nakadepende ang aktwal na resulta sa reputasyon ng exit IP, rehiyon, kasaysayan ng profile, at mga setting ng pag-launch.

→ **[Kumpletong dokumentasyon ng mga pagsusuri: mga sakop na surface, 6 na layer ng checkup, pagpapatakbo, at sistema ng pagmamarka (`CHECKS.md`)](CHECKS.md)** · [Kumpletong sanggunian ng benchmark (`checks/README.md`, EN)](../../checks/README.md)

## Paghahambing

| Tampok | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Engine ng browser | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (engine + SDK) | Oo (`Apache-2.0`) | Oo (`MIT`) | Oo (`Apache-2.0`) | Oo (`MPL-2.0`) | MIT SDK, closed binary | **Oo (`AGPL-3.0-only` + Commercial)** |
| Mga account / key / limitasyon sa session | Wala | Wala | Wala | Wala | Pagsusuri ng lisensya / limitasyon sa tier | **Wala** |
| Antas ng modipikasyon | Wala | JS injection sa loob ng pahina | Patch sa CDP / client | C++ source (Firefox) | C++ source (Chromium) | **C++ source (Chromium)** |
| Automation API | Playwright | Playwright | Na-patch na Playwright | Playwright (Firefox) | Playwright / Puppeteer | **Opisyal na Playwright at Puppeteer** |
| Magkatugmang fingerprint `seed` | Hindi | Hindi | Hindi | Oo | Oo | **Oo, bawat profile at eTLD+1** |
| Native na `humanize` sa loob ng browser | Hindi | Hindi | Hindi | Cursor helper | Client wrapper | **Naka-built-in sa proseso ng browser** |
| Pagsugpo sa leak ng `Runtime.enable` / CDP | Hindi | Hindi | Oo | N/A (Firefox) | Oo | **Engine patch + mga invariant ng SDK** |
| Mga authenticated na proxy nang walang CLI leak | Hindi | Hindi | Hindi | Hindi | Bahagya | **Lokal na loopback relay** |
| Offline na tagapamahala ng profile (GUI) | Hindi | Hindi | Hindi | Hindi | Hindi | **Ombra Desktop (macOS, Linux, Windows)** |
| Paglipat mula sa Playwright | — | Pagpalit ng import | Pagpalit ng client | Pagpalit ng engine | Pagpalit ng import | **Pagpalit ng import at `launch()`** |

## Paano ito gumagana

```mermaid
flowchart LR
    Script["Ang iyong script<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP bridge"]
    Relay["Lokal na proxy relay<br/>kapag kailangan ng auth"]
    Engine["Ombra Chromium<br/>engine na may C++ patch"]
    Client["Native na client<br/>Playwright · Puppeteer"]
    Profile[("Profile<br/>seed · cookies · storage")]

    Script -->|"launch()"| SDK
    SDK -->|"i-verify + i-spawn"| Engine
    SDK -.->|"auth ng proxy"| Relay
    Relay -.-> Engine
    SDK -->|"kumonekta sa CDP"| Client
    Script -->|"page API"| Client
    Client -->|"loopback CDP"| Engine
    Engine --> Profile
```

Sa pagtawag ng `launch()`, vine-verify ng SDK ang engine (Ed25519 + SHA-256), nila-lock ang direktoryo ng profile, nagpapasimula ng in-memory na loopback relay kung gumagamit ng kredensyal ang proxy, nag-i-spawn ng Ombra Chromium na mahigpit na nakatali sa `127.0.0.1`, at ikinakabit ang opisyal na client ng Playwright o Puppeteer nang walang init script, walang tawag sa `Runtime.enable`, at walang mga `Emulation.*` override. Pagkatapos ng pag-launch, direktang nakikipag-usap ang iyong script sa Chromium.

Tingnan ang [Arkitektura](../../docs/architecture.md) at ang [Kontrata ng SDK (`v0.2`)](../../docs/sdk-contract.md) para sa mga detalye ng invariant at lifecycle.

## Mga SDK at ecosystem

| Bahagi | Status | Dokumentasyon at mga package |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium engine** | macOS ARM64 / Linux x64 / Windows x64 | Awtomatikong dina-download ng SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Offline na GUI profile manager (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Mga Installer](https://github.com/ombralabs/manager/releases) |

### Dokumentasyon

- **[Mga Pagsusuri at Benchmark (`CHECKS.md`)](CHECKS.md)** — mga sakop na surface ng fingerprint, 6 na layer ng pag-verify, mga resulta, at CLI runner ([kumpletong bersyon sa EN](../../checks/README.md))
- **[Konpigurasyon at Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — mga preset ng mala-taong input, mga field ng fingerprint, mga flag ng engine, mga font sa Linux, Docker, at mga AI agent
- **[Pag-troubleshoot (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — mga block sa Xvfb/headless, mga profile, channel pin, macOS Gatekeeper, at paghihintay sa synchronous Python
- **[Lahat ng dokumentasyon (`docs/README.md`)](../../docs/README.md)** — arkitektura, kontrata ng SDK, [paraan ng stealth checkup](../../docs/stealth-checkup.md), pagbebersyon, at [indeks ng SDK (`sdks/README.md`)](../../sdks/README.md)

## Mga Madalas Itanong (FAQ)

- **Fork ba ito ng Playwright?** Hindi — ikinokonekta ng SDK ang opisyal na Playwright o Puppeteer sa Ombra Chromium sa pamamagitan ng lokal na CDP; nananatiling karaniwan ang lahat ng locator, wait, at type.
- **Libre ba ang Ombra, at kailangan ko ba ng license key?** Oo — ganap na open source ang Ombra sa ilalim ng [`AGPL-3.0-only`](../../LICENSE) nang walang account, license key, o limitasyon sa session. May available na [Commercial License](../../COMMERCIAL-LICENSE.md) para sa mga closed-source na produkto (`admin@ombrabrowser.dev`).
- **Kailangan ko ba ng Ombra Desktop?** Hindi — direktang nag-i-spawn ang SDK ng engine (mainam para sa mga script, container, at CI); opsyonal na offline GUI manager ang [Ombra Desktop](https://github.com/ombralabs/manager).
- **Ginagarantiya ba ng Ombra na makakapasa sa bawat bot check?** Hindi — nakadepende ang detection sa reputasyon ng IP, rehiyon, kasaysayan ng profile, at setup ng target. Gamitin ang [dokumentasyon ng mga pagsusuri](CHECKS.md) upang masukat nang obhetibo ang eksaktong konpigurasyon mo.
- **Para saan ginawa ang Ombra?** Awtorisadong automation, QA testing, pagsubaybay, pananaliksik, at pamamahala ng magkakahiwalay na profile. Hindi sinusuportahan ang hindi awtorisadong pag-access at pang-aabuso.

## Seguridad, pag-ambag, at lisensya

- **Seguridad:** pag-verify ng binary gamit ang Ed25519 + SHA-256, loopback-only na CDP (`127.0.0.1`), in-memory na pagbubukod ng mga kredensyal ng proxy, at walang telemetry. Iulat nang pribado ang mga kahinaan sa seguridad sa pamamagitan ng [SECURITY.md](../../SECURITY.md).
- **Pag-ambag:** tingnan ang [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md), at [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). I-validate nang lokal ang mga pagbabago gamit ang `python3 tools/check_repo.py`.
- **Lisensya:** may dual licensing sa ilalim ng [`AGPL-3.0-only`](../../LICENSE) at opsyonal na [Commercial License](../../COMMERCIAL-LICENSE.md). Tingnan ang [NOTICE](../../NOTICE) para sa mga atribusyon ng third-party.

## Mga Link

[Website](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Mga Release](https://github.com/ombralabs/ombra/releases) · [Changelog](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
