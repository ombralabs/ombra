<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licență"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Versiune"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Stele"></a>
</p>

<p align="center">
<a href="#instalare"><strong>Instalare</strong></a> ·
<a href="#pornire-rapidă">Pornire rapidă</a> ·
<a href="#verificări-și-benchmark-uri">Verificări</a> ·
<a href="#comparație">Comparație</a> ·
<a href="#sdk-uri-și-ecosistem">SDK-uri și documentație</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Limbi:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="../nl/README.md">Nederlands</a> ·
<a href="../pl/README.md">Polski</a> ·
<a href="../pt/README.md">Português</a> ·
<a href="README.md"><strong>Română</strong></a> ·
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

<h3 align="center">Chromium stealth complet open-source cu controale de amprentă la nivel de cod sursă C++ și intrare umanizată nativă.</h3>

<table><tr><td>
Nu este o colecție de flag-uri de lansare și nici o injecție JavaScript aplicată peste pagină. Este un browser Chromium real, complet open-source (<code>AGPL-3.0-only</code>), cu patch-uri de amprentă compilate în codul sursă C++ și intrare umanizată care rulează în interiorul procesului browserului. Înlocuitor direct de lansare pentru Playwright și Puppeteer oficial prin CDP local — fără chei de licență, fără conturi, fără limite de sesiuni.
</td></tr></table>

- **Complet open source (`AGPL-3.0-only`)** — codul sursă al motorului, simularea nativă a intrării și SDK-urile sunt complet deschise, fără înregistrare, chei de licență sau limite de sesiuni ([licență comercială](../../COMMERCIAL-LICENSE.md) opțională pentru produse cu cod închis).
- **Patch-uri Chromium la nivel de cod sursă** — canvas, WebGL, WebGPU, audio, fonturi, GPU, ecran, interogări media CSS, WebRTC fără scurgeri STUN, TLS ClientHello, fus orar, localizare și eliminarea semnalelor de automatizare (`navigator.webdriver`, `Runtime.enable`, markeri headless).
- **Intrare umanizată nativă (`humanize=True`)** — traiectoriile cursorului, clicurile țintite, ritmul de tastare cu autocorectare și fizica derulării rulează în interiorul Chromium. SDK-ul returnează un `Browser` nativ simplu, fără wrapper-e proxy.
- **Instalare automată și verificare** — la prima lansare, SDK-ul descarcă un build compatibil de pe [GitHub Releases](https://github.com/ombralabs/ombra/releases) și îi verifică semnătura Ed25519 și suma de control SHA-256.
- **Profiluri persistente și releu proxy sigur** — profilurile cu nume păstrează cookie-urile, stocarea și `seed` cu blocare inter-proces; proxy-urile autentificate HTTP/HTTPS/SOCKS5 trec printr-un releu loopback local, astfel încât datele de autentificare nu apar niciodată în argumentele CLI.

## Instalare

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opțional: detectare automată a fusului orar/localizării din ieșirea proxy-ului (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Sau cu Puppeteer (Puppeteer 25+ necesită Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Găzduit pe GitHub Packages (NuGet) — vezi sdks/dotnet/README.md pentru configurarea sursei
dotnet add package Ombra --version 0.3.0
```

Rularea `playwright install chromium` nu este necesară. Migrarea de la Playwright necesită două linii:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Pornire rapidă

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright sau Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // sau "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Pentru site-uri cu protecție anti-bot** (profil persistent + proxy rezidențial + `humanize` nativ):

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

Consultă [Configurare și Humanize](../../docs/configuration.md) pentru opțiuni de amprentă, presetări, Docker și integrări cu agenți AI, sau [Depanare](../../docs/troubleshooting.md) pentru sfaturi privind Linux și containere.

## Verificări și benchmark-uri

Ombra include o suită de verificare reproductibilă care acoperă transportul (`L0`), identitatea (`L1`), detectorii de amprentă (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), scurgerile CDP/automatizare (`L3`: rebrowser, deviceandbrowserinfo), comportamentul (`L4`) și stabilitatea între lansări și contexte (`L5`):

| Mod | Domeniu | Scor | Calificativ | `L0` | `L1` | `L2` | `L3` | `L5` | Acoperire | Verdict | Raport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Rulare locală: `node checks/benchmark/run.mjs --headless --runs 5` (adaugă `--external fast` pentru ținte externe). Rezultatele reale depind întotdeauna de reputația IP-ului de ieșire, regiune, istoricul profilului și setările de lansare.

→ **[Documentația completă a verificărilor: suprafețe acoperite, audit pe 6 straturi, opțiuni de rulare și punctaj (`CHECKS.md`)](CHECKS.md)** · [Referința completă de benchmark (`checks/README.md`, EN)](../../checks/README.md)

## Comparație

| Funcționalitate | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Motor browser | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (motor + SDK) | Da (`Apache-2.0`) | Da (`MIT`) | Da (`Apache-2.0`) | Da (`MPL-2.0`) | MIT SDK, binar închis | **Da (`AGPL-3.0-only` + Commercial)** |
| Conturi / chei / limite de sesiuni | Nu | Nu | Nu | Nu | Verificare licență / limite | **Nu** |
| Nivel de modificare | Niciunul | Injecție JS în pagină | Patch CDP / client | Cod sursă C++ (Firefox) | Cod sursă C++ (Chromium) | **Cod sursă C++ (Chromium)** |
| API de automatizare | Playwright | Playwright | Playwright modificat | Playwright (Firefox) | Playwright / Puppeteer | **Playwright și Puppeteer oficial** |
| `seed` coerent al amprentei | Nu | Nu | Nu | Da | Da | **Da, per profil și eTLD+1** |
| `humanize` nativ în browser | Nu | Nu | Nu | Helper de cursor | Wrapper client | **Integrat în procesul browserului** |
| Suprimare `Runtime.enable` / scurgeri CDP | Nu | Nu | Da | N/A (Firefox) | Da | **Patch în motor + invarianți SDK** |
| Proxy autentificat fără scurgere în CLI | Nu | Nu | Nu | Nu | Parțial | **Releu loopback local** |
| Manager de profiluri offline (GUI) | Nu | Nu | Nu | Nu | Nu | **Ombra Desktop (macOS, Linux, Windows)** |
| Migrare de la Playwright | — | Schimbarea importului | Schimbarea clientului | Schimbarea motorului | Schimbarea importului | **Înlocuirea importului și a `launch()`** |

## Cum funcționează

```mermaid
flowchart LR
    Script["Scriptul tău<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + punte CDP"]
    Relay["Releu proxy local<br/>când este necesară autentificarea"]
    Engine["Ombra Chromium<br/>motor cu patch-uri C++"]
    Client["Client nativ<br/>Playwright · Puppeteer"]
    Profile[("Profil<br/>seed · cookie-uri · stocare")]

    Script -->|"launch()"| SDK
    SDK -->|"verificare + pornire"| Engine
    SDK -.->|"autentificare proxy"| Relay
    Relay -.-> Engine
    SDK -->|"conectare prin CDP"| Client
    Script -->|"API de pagină"| Client
    Client -->|"CDP loopback"| Engine
    Engine --> Profile
```

La apelul `launch()`, SDK-ul verifică motorul (Ed25519 + SHA-256), blochează directorul profilului, pornește un releu loopback în memorie dacă proxy-ul folosește credențiale, pornește Ombra Chromium legat strict la `127.0.0.1` și atașează clientul oficial Playwright sau Puppeteer fără scripturi init, fără apeluri `Runtime.enable` și fără suprascrieri `Emulation.*`. După lansare, scriptul tău comunică direct cu Chromium.

Consultă [Arhitectura](../../docs/architecture.md) și [Contractul SDK (`v0.2`)](../../docs/sdk-contract.md) pentru detalii despre invarianți și ciclul de viață.

## SDK-uri și ecosistem

| Componentă | Stare | Documentație și pachete |
|---|---|---|
| **SDK Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Motor Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Descărcat automat de SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Manager de profiluri offline GUI (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Instalatoare](https://github.com/ombralabs/manager/releases) |

### Documentație

- **[Verificări și benchmark-uri (`CHECKS.md`)](CHECKS.md)** — suprafețe de amprentă acoperite, verificare pe 6 straturi, rezultate și runner CLI ([versiunea completă EN](../../checks/README.md))
- **[Configurare și Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — presetări pentru intrare umanizată, câmpuri de amprentă, flag-uri ale motorului, fonturi Linux, Docker și agenți AI
- **[Depanare (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — blocări Xvfb/headless, profiluri, fixarea canalelor, macOS Gatekeeper, așteptări în Python sincron
- **[Toată documentația (`docs/README.md`)](../../docs/README.md)** — arhitectură, contract SDK, [metoda de audit stealth](../../docs/stealth-checkup.md), versionare și [indexul SDK (`sdks/README.md`)](../../sdks/README.md)

## Întrebări frecvente

- **Este acesta un fork de Playwright?** Nu — SDK-ul conectează Playwright sau Puppeteer oficial la Ombra Chromium prin CDP local; toți locatorii, așteptările și tipurile rămân standard.
- **Este Ombra gratuit și am nevoie de o cheie de licență?** Da — Ombra este complet open source sub [`AGPL-3.0-only`](../../LICENSE), fără conturi, chei de licență sau limite de sesiuni. O [licență comercială](../../COMMERCIAL-LICENSE.md) este disponibilă pentru produse cu cod închis (`admin@ombrabrowser.dev`).
- **Am nevoie de Ombra Desktop?** Nu — SDK-ul pornește motorul direct (ideal pentru scripturi, containere și CI); [Ombra Desktop](https://github.com/ombralabs/manager) este un manager GUI offline opțional.
- **Garantează Ombra trecerea fiecărei verificări anti-bot?** Nu — detecția depinde de reputația IP-ului, regiune, istoricul profilului și configurarea țintei. Folosește [`CHECKS.md`](CHECKS.md) pentru a măsura obiectiv configurația ta exactă.
- **Pentru ce este construit Ombra?** Pentru automatizare autorizată, testare QA, monitorizare, cercetare și gestionarea profilurilor izolate. Accesul neautorizat și abuzul nu sunt suportate.

## Securitate, contribuții și licență

- **Securitate:** verificare binară Ed25519 + SHA-256, CDP strict local (`127.0.0.1`), izolare în memorie a secretelor proxy, zero telemetrie. Raportează vulnerabilitățile privat prin [SECURITY.md](../../SECURITY.md).
- **Contribuții:** vezi [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) și [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Validează modificările local cu `python3 tools/check_repo.py`.
- **Licență:** licențiere duală sub [`AGPL-3.0-only`](../../LICENSE) și o [licență comercială](../../COMMERCIAL-LICENSE.md) opțională. Vezi [NOTICE](../../NOTICE) pentru atribuirile terților.

## Linkuri

[Site web](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Versiuni](https://github.com/ombralabs/ombra/releases) · [Jurnal de modificări](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
