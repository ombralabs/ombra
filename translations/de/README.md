<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Lizenz"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Release"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Sterne"></a>
</p>

<p align="center">
<a href="#installation"><strong>Installation</strong></a> ·
<a href="#schnellstart">Schnellstart</a> ·
<a href="#prüfungen-und-benchmarks">Prüfungen</a> ·
<a href="#vergleich">Vergleich</a> ·
<a href="#sdks-und-ökosystem">SDKs &amp; Doku</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Sprachen:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="README.md"><strong>Deutsch</strong></a> ·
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
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Vollständig offenes Stealth-Chromium mit Fingerprint-Steuerung auf C++-Quellcode-Ebene und nativer menschlicher Eingabesimulation.</h3>

<table><tr><td>
Keine Sammlung von Start-Flags und keine JavaScript-Injektion oberhalb der Seite. Ein echter, vollständig offener Chromium-Browser (<code>AGPL-3.0-only</code>) mit direkt in den C++-Quellcode einkompilierten Fingerprint-Patches und einer Eingabesimulation im Browserprozess selbst. Drop-in-Ersatz für den Browser-Start mit offiziellem Playwright und Puppeteer über lokales CDP — ohne Lizenzschlüssel, ohne Konten und ohne Sitzungslimits.
</td></tr></table>

- **Vollständig Open Source (`AGPL-3.0-only`)** — Engine-Quellcode, native Eingabesimulation und SDKs sind vollständig offen, ohne Registrierung, Lizenzschlüssel oder Sitzungslimits (für Closed-Source-Produkte ist eine optionale [kommerzielle Lizenz](../../COMMERCIAL-LICENSE.md) verfügbar).
- **Chromium-Patches auf Quellcode-Ebene** — Canvas, WebGL, WebGPU, Audio, Schriftarten, GPU, Bildschirm, CSS-Media-Queries, WebRTC ohne STUN-Lecks, TLS ClientHello, Zeitzone, Locale sowie Entfernung von Automatisierungssignalen (`navigator.webdriver`, `Runtime.enable`, Headless-Marker).
- **Native menschliche Eingabesimulation (`humanize=True`)** — Zeigerbahnen, gezielte Klicks, Tipprhythmus mit Tippfehler-Selbstkorrektur und Scroll-Physik laufen direkt in Chromium. Das SDK liefert ein reguläres natives `Browser`-Objekt ohne Proxy-Wrapper zurück.
- **Automatische Installation und Verifizierung** — beim ersten Start lädt das SDK einen kompatiblen Build von [GitHub Releases](https://github.com/ombralabs/ombra/releases) herunter und prüft Ed25519-Signatur und SHA-256-Prüfsumme.
- **Persistente Profile und sicheres Proxy-Relay** — benannte Profile speichern Cookies, Speicher und `seed` mit prozessübergreifender Sperrung; authentifizierte HTTP-/HTTPS-/SOCKS5-Proxys laufen über ein lokales Loopback-Relay, sodass Zugangsdaten niemals in CLI-Argumenten erscheinen.

## Installation

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Optional: Zeitzone und Locale automatisch anhand des Proxy-Exits erkennen (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Oder mit Puppeteer (Puppeteer 25+ erfordert Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Gehostet auf GitHub Packages (NuGet) — Einrichtung der Quelle siehe sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

Der Aufruf von `playwright install chromium` ist nicht erforderlich. Die Migration von Playwright erfordert nur zwei Zeilen:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Schnellstart

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright oder Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // oder "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Für Websites mit Anti-Bot-Schutz** (persistentes Profil + Residential-Proxy + natives `humanize`):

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

Siehe [Konfiguration & Humanize](../../docs/configuration.md) für Fingerprint-Optionen, Presets, Docker und KI-Agenten-Integrationen oder [Fehlerbehebung](../../docs/troubleshooting.md) für Tipps zu Linux und Containern.

## Prüfungen und Benchmarks

Ombra enthält eine reproduzierbare Prüfsuite für Transport (`L0`), Identität (`L1`), Fingerprint-Detektoren (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), CDP-/Automatisierungslecks (`L3`: rebrowser, deviceandbrowserinfo), Verhalten (`L4`) sowie Stabilität über Starts und Kontexte hinweg (`L5`):

| Modus | Umfang | Punktzahl | Note | `L0` | `L1` | `L2` | `L3` | `L5` | Abdeckung | Urteil | Bericht |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | vollständig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | vollständig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Lokal ausführen: `node checks/benchmark/run.mjs --headless --runs 5` (mit `--external fast` für externe Ziele). Reale Ergebnisse hängen immer von der Reputation der Exit-IP, der Region, der Profilhistorie und den Starteinstellungen ab.

→ **[Vollständige Prüfdokumentation: abgedeckte Oberflächen, 6-Ebenen-Checkup, Ausführung und Bewertung (`CHECKS.md`)](CHECKS.md)** · [Benchmark-Referenz (`checks/README.md`, EN)](../../checks/README.md)

## Vergleich

| Funktion | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Browser-Engine | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open Source (Engine + SDK) | Ja (`Apache-2.0`) | Ja (`MIT`) | Ja (`Apache-2.0`) | Ja (`MPL-2.0`) | MIT-SDK, geschlossene Binärdatei | **Ja (`AGPL-3.0-only` + Commercial)** |
| Konten / Schlüssel / Sitzungslimits | Keine | Keine | Keine | Keine | Lizenzprüfung / Tariflimits | **Keine** |
| Modifikationsebene | Keine | In-Page-JS-Injektion | CDP-/Client-Patch | C++-Quellcode (Firefox) | C++-Quellcode (Chromium) | **C++-Quellcode (Chromium)** |
| Automatisierungs-API | Playwright | Playwright | Gepatchtes Playwright | Playwright (Firefox) | Playwright / Puppeteer | **Offizielles Playwright & Puppeteer** |
| Kohärenter Fingerprint-`seed` | Nein | Nein | Nein | Ja | Ja | **Ja, pro Profil und eTLD+1** |
| Natives `humanize` im Browser | Nein | Nein | Nein | Cursor-Helfer | Client-Wrapper | **Im Browserprozess integriert** |
| Unterdrückung von `Runtime.enable` / CDP-Lecks | Nein | Nein | Ja | N/A (Firefox) | Ja | **Engine-Patch + SDK-Invarianten** |
| Authentifizierte Proxys ohne CLI-Lecks | Nein | Nein | Nein | Nein | Teilweise | **Lokales Loopback-Relay** |
| Offline-Profilmanager (GUI) | Nein | Nein | Nein | Nein | Nein | **Ombra Desktop (macOS, Linux, Windows)** |
| Migration von Playwright | — | Import ändern | Client tauschen | Engine wechseln | Import ändern | **Import und `launch()` tauschen** |

## Funktionsweise

```mermaid
flowchart LR
    Script["Ihr Skript<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP-Brücke"]
    Relay["Lokales Proxy-Relay<br/>bei Authentifizierung"]
    Engine["Ombra Chromium<br/>C++-gepatchte Engine"]
    Client["Nativer Client<br/>Playwright · Puppeteer"]
    Profile[("Profil<br/>Seed · Cookies · Speicher")]

    Script -->|"launch()"| SDK
    SDK -->|"prüfen + starten"| Engine
    SDK -.->|"Proxy-Auth"| Relay
    Relay -.-> Engine
    SDK -->|"über CDP verbinden"| Client
    Script -->|"Seiten-API"| Client
    Client -->|"Loopback-CDP"| Engine
    Engine --> Profile
```

Bei `launch()` prüft das SDK die Engine (Ed25519 + SHA-256), sperrt das Profilverzeichnis, startet bei Zugangsdaten ein In-Memory-Loopback-Relay, startet Ombra Chromium strikt gebunden an `127.0.0.1` und verbindet den offiziellen Playwright- oder Puppeteer-Client ganz ohne Init-Skripte, ohne `Runtime.enable`-Aufrufe und ohne `Emulation.*`-Überschreibungen. Nach dem Start kommuniziert Ihr Skript direkt mit Chromium.

Details zu Invarianten und Lebenszyklus finden Sie in der [Architektur](../../docs/architecture.md) und im [SDK-Vertrag (`v0.2`)](../../docs/sdk-contract.md).

## SDKs und Ökosystem

| Komponente | Status | Dokumentation & Pakete |
|---|---|---|
| **Python-SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js-/TypeScript-SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C#-/.NET-SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium Engine** | macOS ARM64 / Linux x64 / Windows x64 | Automatischer Download per SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Offline-Profilmanager (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Installationsprogramme](https://github.com/ombralabs/manager/releases) |

### Dokumentation

- **[Prüfungen & Benchmarks (`CHECKS.md`)](CHECKS.md)** — abgedeckte Fingerprint-Oberflächen, 6-Ebenen-Verifizierung, Ergebnisse und CLI-Runner ([vollständige EN-Version](../../checks/README.md))
- **[Konfiguration & Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — Eingabe-Presets, Fingerprint-Felder, Engine-Flags, Linux-Schriftarten, Docker und KI-Agenten
- **[Fehlerbehebung (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — Xvfb-/Headless-Blockaden, Profile, Kanal-Pins, macOS Gatekeeper, Warten im synchronen Python
- **[Gesamte Dokumentation (`docs/README.md`)](../../docs/README.md)** — Architektur, SDK-Vertrag, [Stealth-Checkup](../../docs/stealth-checkup.md), Versionierung und [SDK-Übersicht (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Ist dies ein Playwright-Fork?** Nein — das SDK verbindet offizielles Playwright oder Puppeteer über lokales CDP mit Ombra Chromium; alle Lokatoren, Wartezeiten und Typen bleiben Standard.
- **Ist Ombra kostenlos und brauche ich einen Lizenzschlüssel?** Ja — Ombra ist vollständig Open Source unter [`AGPL-3.0-only`](../../LICENSE), ohne Konten, Lizenzschlüssel oder Sitzungslimits. Für Closed-Source-Produkte ist eine [kommerzielle Lizenz](../../COMMERCIAL-LICENSE.md) verfügbar (`admin@ombrabrowser.dev`).
- **Brauche ich Ombra Desktop?** Nein — das SDK startet die Engine direkt (ideal für Skripte, Container und CI); [Ombra Desktop](https://github.com/ombralabs/manager) ist ein optionaler Offline-GUI-Manager.
- **Garantiert Ombra das Bestehen jeder Bot-Prüfung?** Nein — Erkennung hängt von IP-Reputation, Region, Profilhistorie und Zielkonfiguration ab. Nutzen Sie [CHECKS.md](CHECKS.md), um Ihre konkrete Konfiguration objektiv zu messen.
- **Wofür ist Ombra gedacht?** Für autorisierte Automatisierung, QA-Tests, Monitoring, Forschung und Verwaltung isolierter Arbeitsprofile. Unbefugter Zugriff und Missbrauch werden nicht unterstützt.

## Sicherheit, Mitwirken und Lizenz

- **Sicherheit:** Binärprüfung per Ed25519 + SHA-256, CDP ausschließlich über Loopback (`127.0.0.1`), Geheimnisisolierung im Arbeitsspeicher, keine Telemetrie. Melden Sie Schwachstellen vertraulich über [SECURITY.md](../../SECURITY.md).
- **Mitwirken:** Siehe [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) und [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Änderungen lokal prüfen mit `python3 tools/check_repo.py`.
- **Lizenz:** Dual lizenziert unter [`AGPL-3.0-only`](../../LICENSE) sowie einer optionalen [kommerziellen Lizenz](../../COMMERCIAL-LICENSE.md). Hinweise zu Drittanbietern siehe [NOTICE](../../NOTICE).

## Links

[Website](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Releases](https://github.com/ombralabs/ombra/releases) · [Änderungsprotokoll](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
