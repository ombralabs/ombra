<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licentie"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Release"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Sterren"></a>
</p>

<p align="center">
<a href="#installatie"><strong>Installatie</strong></a> ·
<a href="#snelstart">Snelstart</a> ·
<a href="#controles-en-benchmarks">Controles</a> ·
<a href="#vergelijking">Vergelijking</a> ·
<a href="#sdks-en-ecosysteem">SDK's en docs</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Talen:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="README.md"><strong>Nederlands</strong></a> ·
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
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Volledig open-source stealth Chromium met fingerprintbeheer op C++-broncodeniveau en native vermenselijkte invoer.</h3>

<table><tr><td>
Geen bundel startvlaggen en geen JavaScript-injectie boven op de pagina. Een echte, volledig open-source Chromium-browser (<code>AGPL-3.0-only</code>) met fingerprintpatches gecompileerd in de C++-broncode en vermenselijkte invoer die in het browserproces zelf draait. Drop-in startvervanging voor officiële Playwright en Puppeteer via lokale CDP — zonder licentiesleutels, zonder accounts en zonder sessielimieten.
</td></tr></table>

- **Volledig open source (`AGPL-3.0-only`)** — de broncode van de engine, native invoersimulatie en SDK's zijn volledig open zonder registratie, licentiesleutels of sessielimieten (optionele [commerciële licentie](../../COMMERCIAL-LICENSE.md) voor closed-source producten).
- **Chromium-patches op broncodeniveau** — canvas, WebGL, WebGPU, audio, lettertypen, GPU, scherm, CSS-mediaqueries, WebRTC zonder STUN-lekken, TLS ClientHello, tijdzone, locale en verwijdering van automatiseringssignalen (`navigator.webdriver`, `Runtime.enable`, headless-markeringen).
- **Native vermenselijkte invoer (`humanize=True`)** — aanwijzertrajecten, gerichte klikken, typritme met zelfcorrectie en scrollfysica draaien binnen Chromium. De SDK retourneert een gewone native `Browser` zonder proxywrappers.
- **Automatische installatie en verificatie** — bij de eerste start downloadt de SDK een compatibele build van [GitHub Releases](https://github.com/ombralabs/ombra/releases) en verifieert de Ed25519-handtekening en de SHA-256-checksum.
- **Persistente profielen en veilige proxy-relay** — profielen met een naam bewaren cookies, opslag en `seed` met vergrendeling tussen processen; geauthenticeerde HTTP/HTTPS/SOCKS5-proxy's lopen via een lokale loopback-relay zodat inloggegevens nooit in CLI-argumenten verschijnen.

## Installatie

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Optioneel: tijdzone/locale automatisch detecteren vanaf de proxy-exit (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Of met Puppeteer (Puppeteer 25+ vereist Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Gehost op GitHub Packages (NuGet) — zie sdks/dotnet/README.md voor bronconfiguratie
dotnet add package Ombra --version 0.3.0
```

Het uitvoeren van `playwright install chromium` is niet nodig. Migreren vanaf Playwright kost twee regels:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Snelstart

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright of Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // of "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Voor sites met antibotbescherming** (persistent profiel + residentiële proxy + native `humanize`):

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

Zie [Configuratie en Humanize](../../docs/configuration.md) voor fingerprintopties, presets, Docker en AI-agentintegraties, of [Probleemoplossing](../../docs/troubleshooting.md) voor tips voor Linux en containers.

## Controles en benchmarks

Ombra wordt geleverd met een reproduceerbare verificatiesuite voor transport (`L0`), identiteit (`L1`), fingerprintdetectoren (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), CDP-/automatiseringslekken (`L3`: rebrowser, deviceandbrowserinfo), gedrag (`L4`) en stabiliteit over herstarts en contexten heen (`L5`):

| Modus | Bereik | Score | Beoordeling | `L0` | `L1` | `L2` | `L3` | `L5` | Dekking | Oordeel | Rapport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | volledig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | volledig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Lokaal uitvoeren: `node checks/benchmark/run.mjs --headless --runs 5` (voeg `--external fast` toe voor externe doelen). Praktijkresultaten hangen altijd af van de reputatie van het exit-IP, de regio, de profielgeschiedenis en de startinstellingen.

→ **[Volledige controledocumentatie: gedekte oppervlakken, 6-laags checkup, lokaal uitvoeren en puntensysteem (`CHECKS.md`)](CHECKS.md)** · [Uitgebreide benchmarkreferentie (`checks/README.md`, EN)](../../checks/README.md)

## Vergelijking

| Functie | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Browserengine | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (engine + SDK) | Ja (`Apache-2.0`) | Ja (`MIT`) | Ja (`Apache-2.0`) | Ja (`MPL-2.0`) | MIT SDK, gesloten binary | **Ja (`AGPL-3.0-only` + Commercial)** |
| Accounts / sleutels / sessielimieten | Geen | Geen | Geen | Geen | Licentiecontrole / limieten | **Geen** |
| Modificatieniveau | Geen | JS-injectie in de pagina | CDP- / clientpatch | C++-broncode (Firefox) | C++-broncode (Chromium) | **C++-broncode (Chromium)** |
| Automatiserings-API | Playwright | Playwright | Gepatchte Playwright | Playwright (Firefox) | Playwright / Puppeteer | **Officiële Playwright en Puppeteer** |
| Coherente fingerprint-`seed` | Nee | Nee | Nee | Ja | Ja | **Ja, per profiel en eTLD+1** |
| Native in-browser `humanize` | Nee | Nee | Nee | Cursorhelper | Clientwrapper | **Ingebouwd in het browserproces** |
| Onderdrukking van `Runtime.enable` / CDP-lekken | Nee | Nee | Ja | N.v.t. (Firefox) | Ja | **Enginepatch + SDK-invarianten** |
| Geauthenticeerde proxy zonder CLI-lek | Nee | Nee | Nee | Nee | Gedeeltelijk | **Lokale loopback-relay** |
| Offline profielbeheerder (GUI) | Nee | Nee | Nee | Nee | Nee | **Ombra Desktop (macOS, Linux, Windows)** |
| Migratie vanaf Playwright | — | Importwijziging | Client wisselen | Engine wisselen | Importwijziging | **Import en `launch()` vervangen** |

## Hoe het werkt

```mermaid
flowchart LR
    Script["Jouw script<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP-brug"]
    Relay["Lokale proxy-relay<br/>indien authenticatie vereist is"]
    Engine["Ombra Chromium<br/>in C++ gepatchte engine"]
    Client["Native client<br/>Playwright · Puppeteer"]
    Profile[("Profiel<br/>seed · cookies · opslag")]

    Script -->|"launch()"| SDK
    SDK -->|"verifiëren + starten"| Engine
    SDK -.->|"proxy-authenticatie"| Relay
    Relay -.-> Engine
    SDK -->|"verbinden via CDP"| Client
    Script -->|"pagina-API"| Client
    Client -->|"loopback-CDP"| Engine
    Engine --> Profile
```

Bij `launch()` verifieert de SDK de engine (Ed25519 + SHA-256), vergrendelt de profielmap, start een loopback-relay in het geheugen wanneer de proxy inloggegevens gebruikt, start Ombra Chromium strikt gebonden aan `127.0.0.1` en koppelt de officiële Playwright- of Puppeteer-client zonder init-scripts, zonder `Runtime.enable`-aanroepen en zonder `Emulation.*`-overschrijvingen. Na het starten communiceert jouw script rechtstreeks met Chromium.

Zie [Architectuur](../../docs/architecture.md) en het [SDK-contract (`v0.2`)](../../docs/sdk-contract.md) voor invarianten en levenscyclusdetails.

## SDK's en ecosysteem

| Onderdeel | Status | Documentatie en pakketten |
|---|---|---|
| **Python-SDK** | Alfa `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js- / TypeScript-SDK** | Alfa `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C#- / .NET-SDK** | Alfa `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium-engine** | macOS ARM64 / Linux x64 / Windows x64 | Automatisch gedownload door de SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Offline GUI-profielbeheerder (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Installatieprogramma's](https://github.com/ombralabs/manager/releases) |

### Documentatie

- **[Controles en benchmarks (`CHECKS.md`)](CHECKS.md)** — gedekte fingerprintoppervlakken, 6-laags verificatie, resultaten en CLI-runner ([volledige versie EN](../../checks/README.md))
- **[Configuratie en Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — presets voor vermenselijkte invoer, fingerprintvelden, enginevlaggen, Linux-lettertypen, Docker en AI-agents
- **[Probleemoplossing (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — Xvfb/headless-blokkades, profielen, kanaalpins, macOS Gatekeeper, wachttijden in synchrone Python
- **[Alle documentatie (`docs/README.md`)](../../docs/README.md)** — architectuur, SDK-contract, [stealth-checkupmethode](../../docs/stealth-checkup.md), versionering en [SDK-index (`sdks/README.md`)](../../sdks/README.md)

## Veelgestelde vragen

- **Is dit een fork van Playwright?** Nee — de SDK verbindt officiële Playwright of Puppeteer via lokale CDP met Ombra Chromium; alle locators, wachttijden en types blijven standaard.
- **Is Ombra gratis en heb ik een licentiesleutel nodig?** Ja — Ombra is volledig open source onder [`AGPL-3.0-only`](../../LICENSE) zonder accounts, licentiesleutels of sessielimieten. Voor closed-source producten is een [commerciële licentie](../../COMMERCIAL-LICENSE.md) beschikbaar (`admin@ombrabrowser.dev`).
- **Heb ik Ombra Desktop nodig?** Nee — de SDK start de engine rechtstreeks (ideaal voor scripts, containers en CI); [Ombra Desktop](https://github.com/ombralabs/manager) is een optionele offline GUI-profielbeheerder.
- **Garandeert Ombra dat elke botcontrole wordt gepasseerd?** Nee — detectie hangt af van IP-reputatie, regio, profielgeschiedenis en doelinstellingen. Gebruik [`CHECKS.md`](CHECKS.md) om jouw exacte configuratie objectief te meten.
- **Waarvoor is Ombra gebouwd?** Voor geautoriseerde automatisering, QA-testen, monitoring, onderzoek en geïsoleerd profielbeheer. Ongeautoriseerde toegang en misbruik worden niet ondersteund.

## Beveiliging, bijdragen en licentie

- **Beveiliging:** Ed25519 + SHA-256 binary-verificatie, uitsluitend lokale loopback-CDP (`127.0.0.1`), isolatie van proxygeheimen in het geheugen, geen telemetrie. Meld kwetsbaarheden vertrouwelijk via [SECURITY.md](../../SECURITY.md).
- **Bijdragen:** zie [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) en [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Valideer wijzigingen lokaal met `python3 tools/check_repo.py`.
- **Licentie:** dubbele licentie onder [`AGPL-3.0-only`](../../LICENSE) en een optionele [commerciële licentie](../../COMMERCIAL-LICENSE.md). Zie [NOTICE](../../NOTICE) voor vermeldingen van derden.

## Links

[Website](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Releases](https://github.com/ombralabs/ombra/releases) · [Changelog](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
