<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licenza"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Rilascio"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Stelle"></a>
</p>

<p align="center">
<a href="#installazione"><strong>Installazione</strong></a> ·
<a href="#avvio-rapido">Avvio rapido</a> ·
<a href="#verifiche-e-benchmark">Verifiche</a> ·
<a href="#confronto">Confronto</a> ·
<a href="#sdk-ed-ecosistema">SDK e documentazione</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Lingue:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="README.md"><strong>Italiano</strong></a> ·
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

<h3 align="center">Chromium stealth interamente open source con controlli del fingerprint a livello di sorgente C++ e input umanizzato nativo.</h3>

<table><tr><td>
Non è un insieme di flag di avvio né un'iniezione di JavaScript sopra la pagina. È un vero browser Chromium completamente open source (<code>AGPL-3.0-only</code>) con patch del fingerprint compilate nel codice sorgente C++ e input umanizzato eseguito all'interno del processo del browser. Sostituzione diretta dell'avvio per Playwright e Puppeteer ufficiali via CDP locale — nessuna chiave di licenza, nessun account, nessun limite di sessione.
</td></tr></table>

- **Interamente open source (`AGPL-3.0-only`)** — sorgenti del motore, simulazione nativa dell'input e SDK sono completamente aperti, senza registrazione, chiavi di licenza o limiti di sessione (disponibile una [Licenza Commerciale](../../COMMERCIAL-LICENSE.md) opzionale per prodotti closed-source).
- **Patch di Chromium a livello di codice sorgente** — canvas, WebGL, WebGPU, audio, font, GPU, schermo, media query CSS, WebRTC senza leak STUN, TLS ClientHello, fuso orario, locale e rimozione dei segnali di automazione (`navigator.webdriver`, `Runtime.enable`, indicatori headless).
- **Input umanizzato nativo (`humanize=True`)** — traiettorie del puntatore, clic mirati, cadenza di digitazione con autocorrezione e fisica dello scorrimento girano dentro Chromium. L'SDK restituisce un normale `Browser` nativo senza wrapper proxy.
- **Installazione e verifica automatiche** — al primo avvio l'SDK scarica una build compatibile da [GitHub Releases](https://github.com/ombralabs/ombra/releases) e ne verifica firma Ed25519 e checksum SHA-256.
- **Profili persistenti e relay proxy sicuro** — i profili con nome mantengono cookie, storage e `seed` con blocco tra processi; i proxy HTTP/HTTPS/SOCKS5 autenticati passano per un relay loopback locale, così le credenziali non compaiono mai negli argomenti CLI.

## Installazione

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opzionale: rilevamento automatico di fuso orario e locale dall'uscita del proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Oppure con Puppeteer (Puppeteer 25+ richiede Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Distribuito su GitHub Packages (NuGet) — vedi sdks/dotnet/README.md per configurare la sorgente
dotnet add package Ombra --version 0.3.0
```

Non è necessario eseguire `playwright install chromium`. Migrare da Playwright richiede due righe:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Avvio rapido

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
import { launch } from "@ombralabs/sdk"; // oppure "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Per i siti con protezione anti-bot** (profilo persistente + proxy residenziale + `humanize` nativo):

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

Consulta [Configurazione e Humanize](../../docs/configuration.md) per opzioni del fingerprint, preset, Docker e integrazioni con agenti AI, oppure [Risoluzione dei problemi](../../docs/troubleshooting.md) per suggerimenti su Linux e container.

## Verifiche e benchmark

Ombra include una suite di verifica riproducibile che copre trasporto (`L0`), identità (`L1`), rilevatori di fingerprint (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), leak CDP/automazione (`L3`: rebrowser, deviceandbrowserinfo), comportamento (`L4`) e stabilità tra avvii e contesti (`L5`):

| Modalità | Ambito | Punteggio | Voto | `L0` | `L1` | `L2` | `L3` | `L5` | Copertura | Esito | Report |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Esecuzione locale: `node checks/benchmark/run.mjs --headless --runs 5` (aggiungi `--external fast` per i target esterni). I risultati reali dipendono sempre dalla reputazione dell'IP di uscita, dalla regione, dalla cronologia del profilo e dalle impostazioni di avvio.

→ **[Documentazione completa delle verifiche: superfici coperte, checkup a 6 livelli, esecuzione e punteggi (`CHECKS.md`)](CHECKS.md)** · [Riferimento benchmark (`checks/README.md`, EN)](../../checks/README.md)

## Confronto

| Funzionalità | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Motore del browser | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (motore + SDK) | Sì (`Apache-2.0`) | Sì (`MIT`) | Sì (`Apache-2.0`) | Sì (`MPL-2.0`) | SDK MIT, binario chiuso | **Sì (`AGPL-3.0-only` + Commercial)** |
| Account / chiavi / limiti di sessione | Nessuno | Nessuno | Nessuno | Nessuno | Verifica licenza / limiti piano | **Nessuno** |
| Livello di modifica | Nessuno | Iniezione JS nella pagina | Patch CDP / client | Codice sorgente C++ (Firefox) | Codice sorgente C++ (Chromium) | **Codice sorgente C++ (Chromium)** |
| API di automazione | Playwright | Playwright | Playwright patchato | Playwright (Firefox) | Playwright / Puppeteer | **Playwright e Puppeteer ufficiali** |
| `seed` coerente del fingerprint | No | No | No | Sì | Sì | **Sì, per profilo ed eTLD+1** |
| `humanize` nativo nel browser | No | No | No | Helper cursore | Wrapper client | **Integrato nel processo del browser** |
| Soppressione di `Runtime.enable` / leak CDP | No | No | Sì | N/A (Firefox) | Sì | **Patch del motore + invarianti SDK** |
| Proxy autenticati senza leak da CLI | No | No | No | No | Parziale | **Relay loopback locale** |
| Gestore di profili offline (GUI) | No | No | No | No | No | **Ombra Desktop (macOS, Linux, Windows)** |
| Migrazione da Playwright | — | Cambio di import | Cambio di client | Cambio di motore | Cambio di import | **Sostituzione di import e `launch()`** |

## Come funziona

```mermaid
flowchart LR
    Script["Il tuo script<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + bridge CDP"]
    Relay["Relay proxy locale<br/>quando è richiesta l'autenticazione"]
    Engine["Ombra Chromium<br/>Motore con patch C++"]
    Client["Client nativo<br/>Playwright · Puppeteer"]
    Profile[("Profilo<br/>seed · cookie · storage")]

    Script -->|"launch()"| SDK
    SDK -->|"verifica + avvia"| Engine
    SDK -.->|"auth proxy"| Relay
    Relay -.-> Engine
    SDK -->|"connessione via CDP"| Client
    Script -->|"API della pagina"| Client
    Client -->|"CDP loopback"| Engine
    Engine --> Profile
```

Alla chiamata di `launch()`, l'SDK verifica il motore (Ed25519 + SHA-256), blocca la directory del profilo, avvia un relay loopback in memoria se il proxy usa credenziali, lancia Ombra Chromium vincolato rigorosamente a `127.0.0.1` e collega il client ufficiale di Playwright o Puppeteer senza script di inizializzazione, senza chiamate a `Runtime.enable` e senza override `Emulation.*`. Dopo l'avvio, il tuo script comunica direttamente con Chromium.

Consulta [Architettura](../../docs/architecture.md) e il [contratto SDK (`v0.2`)](../../docs/sdk-contract.md) per i dettagli su invarianti e ciclo di vita.

## SDK ed ecosistema

| Componente | Stato | Documentazione e pacchetti |
|---|---|---|
| **SDK Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Motore Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Download automatico via SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Gestore di profili offline (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Installer](https://github.com/ombralabs/manager/releases) |

### Documentazione

- **[Verifiche e benchmark (`CHECKS.md`)](CHECKS.md)** — superfici del fingerprint coperte, verifica a 6 livelli, risultati e runner CLI ([versione completa EN](../../checks/README.md))
- **[Configurazione e Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — preset di input umanizzato, campi del fingerprint, flag del motore, font Linux, Docker e agenti AI
- **[Risoluzione dei problemi (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — blocchi Xvfb/headless, profili, pin dei canali, macOS Gatekeeper e attese in Python sincrono
- **[Tutta la documentazione (`docs/README.md`)](../../docs/README.md)** — architettura, contratto SDK, [checkup stealth](../../docs/stealth-checkup.md), versionamento e [indice SDK (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **È un fork di Playwright?** No — l'SDK collega Playwright o Puppeteer ufficiali a Ombra Chromium via CDP locale; tutti i locator, le attese e i tipi restano standard.
- **Ombra è gratuito e serve una chiave di licenza?** Sì — Ombra è interamente open source sotto [`AGPL-3.0-only`](../../LICENSE), senza account, chiavi di licenza o limiti di sessione. Una [Licenza Commerciale](../../COMMERCIAL-LICENSE.md) è disponibile per prodotti closed-source (`admin@ombrabrowser.dev`).
- **Devo usare Ombra Desktop?** No — l'SDK avvia il motore direttamente (ideale per script, container e CI); [Ombra Desktop](https://github.com/ombralabs/manager) è un gestore grafico offline opzionale.
- **Ombra garantisce il superamento di ogni controllo anti-bot?** No — il rilevamento dipende da reputazione dell'IP, regione, cronologia del profilo e configurazione del target. Usa [CHECKS.md](CHECKS.md) per misurare oggettivamente la tua configurazione esatta.
- **Per cosa è progettato Ombra?** Automazione autorizzata, test QA, monitoraggio, ricerca e gestione di profili isolati. Accessi non autorizzati e abusi non sono supportati.

## Sicurezza, contributi e licenza

- **Sicurezza:** verifica binaria Ed25519 + SHA-256, CDP solo in loopback (`127.0.0.1`), isolamento in memoria dei segreti proxy, zero telemetria. Segnala le vulnerabilità in privato tramite [SECURITY.md](../../SECURITY.md).
- **Contributi:** consulta [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) e [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Valida le modifiche in locale con `python3 tools/check_repo.py`.
- **Licenza:** doppia licenza sotto [`AGPL-3.0-only`](../../LICENSE) e una [Licenza Commerciale](../../COMMERCIAL-LICENSE.md) opzionale. Consulta [NOTICE](../../NOTICE) per le attribuzioni di terze parti.

## Link

[Sito web](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Release](https://github.com/ombralabs/ombra/releases) · [Changelog](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
