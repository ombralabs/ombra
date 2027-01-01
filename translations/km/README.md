<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="អាជ្ញាបណ្ណ"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="កំណែចេញផ្សាយ"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="ផ្កាយ"></a>
</p>

<p align="center">
<a href="#ការដំឡើង"><strong>ការដំឡើង</strong></a> ·
<a href="#ចាប់ផ្តើមរហ័ស">ចាប់ផ្តើមរហ័ស</a> ·
<a href="#ការត្រួតពិនិត្យ-និងការវាស់ស្ទង់">ការត្រួតពិនិត្យ</a> ·
<a href="#ការប្រៀបធៀប">ការប្រៀបធៀប</a> ·
<a href="#sdk-និងប្រព័ន្ធអេកូឡូស៊ី">SDK និងឯកសារ</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>ភាសា៖</strong>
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
<a href="../fil/README.md">Filipino</a> ·
<a href="README.md"><strong>ខ្មែរ</strong></a>
</sub>
</p>

---

<h3 align="center">Stealth Chromium ប្រភពបើកចំហពេញលេញ ដែលមានការគ្រប់គ្រងស្នាមម្រាមដៃកម្រិតកូដប្រភព C++ និងការបញ្ចូលបែបមនុស្សដើមនៅខាងក្នុង។</h3>

<table><tr><td>
មិនមែនជាបណ្តុំនៃទង់បញ្ជាបើកដំណើរការ និងមិនមែនជាការចាក់បញ្ចូល JavaScript ពីលើទំព័រនោះទេ។ វាជាកម្មវិធីរុករក Chromium ពិតប្រាកដដែលមានប្រភពបើកចំហពេញលេញ (<code>AGPL-3.0-only</code>) ដោយមានបំណះកូដស្នាមម្រាមដៃចងក្រងចូលទៅក្នុងកូដប្រភព C++ និងការបញ្ចូលបែបមនុស្សដំណើរការនៅខាងក្នុងដំណើរការកម្មវិធីរុករកផ្ទាល់។ ជាការជំនួសការបើកដំណើរការដោយផ្ទាល់សម្រាប់ Playwright និង Puppeteer ផ្លូវការតាមរយៈ CDP ក្នុងម៉ាស៊ីន — គ្មានកូនសោអាជ្ញាបណ្ណ គ្មានគណនី និងគ្មានដែនកំណត់វគ្គប្រើប្រាស់។
</td></tr></table>

- **ប្រភពបើកចំហពេញលេញ (`AGPL-3.0-only`)** — កូដប្រភពម៉ាស៊ីន ការក្លែងធ្វើការបញ្ចូលដើម និង SDK ត្រូវបានបើកចំហទាំងស្រុងដោយមិនចាំបាច់ចុះឈ្មោះ កូនសោអាជ្ញាបណ្ណ ឬដែនកំណត់វគ្គប្រើប្រាស់ឡើយ (មាន[អាជ្ញាបណ្ណពាណិជ្ជកម្ម](../../COMMERCIAL-LICENSE.md)ជាជម្រើសសម្រាប់ផលិតផលកូដបិទ)។
- **បំណះកូដ Chromium កម្រិតកូដប្រភព** — canvas, WebGL, WebGPU, សំឡេង, ពុម្ពអក្សរ, GPU, អេក្រង់, CSS media queries, WebRTC ដោយគ្មានការលេចធ្លាយ STUN, TLS ClientHello, តំបន់ពេលវេលា, ភាសាតំបន់ និងការដកចេញនូវសញ្ញាស្វ័យប្រវត្តិកម្ម (`navigator.webdriver`, `Runtime.enable`, សញ្ញាសម្គាល់ headless)។
- **ការបញ្ចូលបែបមនុស្សដើម (`humanize=True`)** — គន្លងចលនាទស្សន៍ទ្រនិច ការចុចតម្រង់គោលដៅ ចង្វាក់វាយអក្សរជាមួយការកែកំហុសវាយអក្សរដោយស្វ័យប្រវត្តិ និងរូបវិទ្យានៃការរមូរ ដំណើរការនៅខាងក្នុង Chromium។ SDK ត្រឡប់វត្ថុ `Browser` ដើមសុទ្ធដោយគ្មានថ្នាក់រុំ proxy ឡើយ។
- **ការដំឡើងដោយស្វ័យប្រវត្តិ និងការផ្ទៀងផ្ទាត់** — នៅពេលបើកដំណើរការលើកដំបូង SDK នឹងទាញយកកំណែស្ថាបនាដែលឆបគ្នាពី [GitHub Releases](https://github.com/ombralabs/ombra/releases) ហើយផ្ទៀងផ្ទាត់ហត្ថលេខា Ed25519 និងតម្លៃផ្ទៀងផ្ទាត់ SHA-256 របស់វា។
- **ប្រវត្តិរូបអចិន្ត្រៃយ៍ និងប្រព័ន្ធបញ្ជូនបន្តប្រូកស៊ីដែលមានសុវត្ថិភាព** — ប្រវត្តិរូបដែលមានឈ្មោះរក្សាទុកខូគី ទំហំផ្ទុក និង `seed` ជាមួយការចាក់សោឆ្លងដំណើរការ; ប្រូកស៊ី HTTP/HTTPS/SOCKS5 ដែលមានការផ្ទៀងផ្ទាត់ដំណើរការតាមរយៈប្រព័ន្ធបញ្ជូនបន្ត loopback ក្នុងម៉ាស៊ីន ដូច្នេះព័ត៌មានផ្ទៀងផ្ទាត់មិនដែលបង្ហាញក្នុងអាគុយម៉ង់ CLI ឡើយ។

## ការដំឡើង

**Python (3.10+)៖**

```bash
python -m pip install ombrabrowser
# ជាជម្រើស៖ រកឃើញតំបន់ពេលវេលា/ភាសាតំបន់ដោយស្វ័យប្រវត្តិពីច្រកចេញប្រូកស៊ី (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+)៖**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# ឬជាមួយ Puppeteer (Puppeteer 25+ ត្រូវការ Node.js 22.12+)៖
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+)៖**

```bash
# បង្ហោះនៅលើ GitHub Packages (NuGet) — សូមមើល sdks/dotnet/README.md សម្រាប់ការរៀបចំប្រភព
dotnet add package Ombra --version 0.3.0
```

មិនចាំបាច់ដំណើរការ `playwright install chromium` ឡើយ។ ការផ្លាស់ប្តូរពី Playwright ត្រូវការតែពីរបន្ទាត់ប៉ុណ្ណោះ៖

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## ចាប់ផ្តើមរហ័ស

**Python (Playwright)៖**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright ឬ Puppeteer)៖**

```ts
import { launch } from "@ombralabs/sdk"; // ឬ "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**សម្រាប់គេហទំព័រដែលមានការការពារប្រឆាំងបូត** (ប្រវត្តិរូបអចិន្ត្រៃយ៍ + ប្រូកស៊ីលំនៅឋាន + `humanize` ដើម)៖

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

សូមមើល [ការកំណត់រចនាសម្ព័ន្ធ និង Humanize](../../docs/configuration.md) សម្រាប់ជម្រើសស្នាមម្រាមដៃ ការកំណត់ស្រាប់ Docker និងការភ្ជាប់ជាមួយភ្នាក់ងារ AI ឬ [ការដោះស្រាយបញ្ហា](../../docs/troubleshooting.md) សម្រាប់គន្លឹះលើ Linux និងកុងតឺន័រ។

## ការត្រួតពិនិត្យ និងការវាស់ស្ទង់

Ombra ភ្ជាប់មកជាមួយឈុតផ្ទៀងផ្ទាត់ដែលអាចធ្វើឡើងវិញបាន ដែលគ្របដណ្តប់លើការដឹកជញ្ជូន (`L0`), អត្តសញ្ញាណ (`L1`), ប្រព័ន្ធរកឃើញស្នាមម្រាមដៃ (`L2`៖ CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), ការលេចធ្លាយ CDP/ស្វ័យប្រវត្តិកម្ម (`L3`៖ rebrowser, deviceandbrowserinfo), ឥរិយាបថ (`L4`) និងស្ថិរភាពឆ្លងការបើកដំណើរការ/បរិបទ (`L5`)៖

| របៀប | វិសាលភាព | ពិន្ទុ | ចំណាត់ថ្នាក់ | `L0` | `L1` | `L2` | `L3` | `L5` | ការគ្របដណ្តប់ | លទ្ធផល | របាយការណ៍ |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | ពេញលេញ (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | ពេញលេញ (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

ដំណើរការក្នុងម៉ាស៊ីន៖ `node checks/benchmark/run.mjs --headless --runs 5` (បន្ថែម `--external fast` សម្រាប់គោលដៅខាងក្រៅ)។ លទ្ធផលជាក់ស្តែងតែងតែអាស្រ័យលើកេរ្តិ៍ឈ្មោះ IP ច្រកចេញ តំបន់ ប្រវត្តិនៃប្រវត្តិរូប និងការកំណត់បើកដំណើរការ។

→ **[ឯកសារត្រួតពិនិត្យពេញលេញ៖ ផ្ទៃដែលគ្រប់គ្រង ការត្រួតពិនិត្យ 6 ស្រទាប់ ការដំណើរការ និងប្រព័ន្ធដាក់ពិន្ទុ (`CHECKS.md`)](CHECKS.md)** · [ឯកសារយោងការវាស់ស្ទង់ពេញលេញ (`checks/README.md`, EN)](../../checks/README.md)

## ការប្រៀបធៀប

| មុខងារ | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| ម៉ាស៊ីនកម្មវិធីរុករក | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| ប្រភពបើកចំហ (ម៉ាស៊ីន + SDK) | បាទ/ចាស (`Apache-2.0`) | បាទ/ចាស (`MIT`) | បាទ/ចាស (`Apache-2.0`) | បាទ/ចាស (`MPL-2.0`) | MIT SDK, ឯកសារប្រតិបត្តិកូដបិទ | **បាទ/ចាស (`AGPL-3.0-only` + Commercial)** |
| គណនី / កូនសោ / ដែនកំណត់វគ្គ | គ្មាន | គ្មាន | គ្មាន | គ្មាន | ការពិនិត្យអាជ្ញាបណ្ណ / ដែនកំណត់កម្រិត | **គ្មាន** |
| កម្រិតកែប្រែ | គ្មាន | ការចាក់បញ្ចូល JS ក្នុងទំព័រ | បំណះ CDP / កម្មវិធីអតិថិជន | កូដប្រភព C++ (Firefox) | កូដប្រភព C++ (Chromium) | **កូដប្រភព C++ (Chromium)** |
| API ស្វ័យប្រវត្តិកម្ម | Playwright | Playwright | Playwright ដែលបានបំណះ | Playwright (Firefox) | Playwright / Puppeteer | **Playwright និង Puppeteer ផ្លូវការ** |
| `seed` ស្នាមម្រាមដៃស៊ីសង្វាក់គ្នា | ទេ | ទេ | ទេ | បាទ/ចាស | បាទ/ចាស | **បាទ/ចាស តាមប្រវត្តិរូប និង eTLD+1** |
| `humanize` ដើមក្នុងកម្មវិធីរុករក | ទេ | ទេ | ទេ | ឧបករណ៍ជំនួយទស្សន៍ទ្រនិច | ថ្នាក់រុំខាងអតិថិជន | **បង្កើតស្រាប់ក្នុងដំណើរការកម្មវិធីរុករក** |
| ការទប់ស្កាត់ការលេចធ្លាយ `Runtime.enable` / CDP | ទេ | ទេ | បាទ/ចាស | N/A (Firefox) | បាទ/ចាស | **បំណះកូដម៉ាស៊ីន + លក្ខខណ្ឌថេរ SDK** |
| ប្រូកស៊ីមានការផ្ទៀងផ្ទាត់ដោយគ្មានការលេចធ្លាយ CLI | ទេ | ទេ | ទេ | ទេ | មួយផ្នែក | **ប្រព័ន្ធបញ្ជូនបន្ត loopback ក្នុងម៉ាស៊ីន** |
| កម្មវិធីគ្រប់គ្រងប្រវត្តិរូបក្រៅបណ្តាញ (GUI) | ទេ | ទេ | ទេ | ទេ | ទេ | **Ombra Desktop (macOS, Linux, Windows)** |
| ការផ្លាស់ប្តូរពី Playwright | — | ប្តូរការនាំចូល | ប្តូរកម្មវិធីអតិថិជន | ប្តូរម៉ាស៊ីន | ប្តូរការនាំចូល | **ប្តូរការនាំចូល និង `launch()`** |

## របៀបដំណើរការ

```mermaid
flowchart LR
    Script["ស្គ្រីបរបស់អ្នក<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + ស្ពានតភ្ជាប់ CDP"]
    Relay["ប្រព័ន្ធបញ្ជូនបន្តប្រូកស៊ីក្នុងម៉ាស៊ីន<br/>នៅពេលត្រូវការផ្ទៀងផ្ទាត់"]
    Engine["Ombra Chromium<br/>ម៉ាស៊ីនដែលបំណះកូដ C++"]
    Client["កម្មវិធីអតិថិជនដើម<br/>Playwright · Puppeteer"]
    Profile[("ប្រវត្តិរូប<br/>seed · ខូគី · ទំហំផ្ទុក")]

    Script -->|"launch()"| SDK
    SDK -->|"ផ្ទៀងផ្ទាត់ + បង្កើតដំណើរការ"| Engine
    SDK -.->|"ផ្ទៀងផ្ទាត់ប្រូកស៊ី"| Relay
    Relay -.-> Engine
    SDK -->|"តភ្ជាប់តាម CDP"| Client
    Script -->|"page API"| Client
    Client -->|"loopback CDP"| Engine
    Engine --> Profile
```

នៅពេលហៅ `launch()` SDK នឹងផ្ទៀងផ្ទាត់ម៉ាស៊ីន (Ed25519 + SHA-256), ចាក់សោថតប្រវត្តិរូប, ចាប់ផ្តើមប្រព័ន្ធបញ្ជូនបន្ត loopback ក្នុងអង្គចងចាំប្រសិនបើប្រូកស៊ីប្រើព័ត៌មានផ្ទៀងផ្ទាត់, បង្កើតដំណើរការ Ombra Chromium ដែលភ្ជាប់យ៉ាងតឹងរ៉ឹងទៅ `127.0.0.1` និងភ្ជាប់កម្មវិធីអតិថិជន Playwright ឬ Puppeteer ផ្លូវការដោយគ្មានស្គ្រីបចាប់ផ្តើម (init script), គ្មានការហៅ `Runtime.enable` និងគ្មានការជំនួស `Emulation.*`។ បន្ទាប់ពីបើកដំណើរការ ស្គ្រីបរបស់អ្នកទាក់ទងដោយផ្ទាល់ជាមួយ Chromium។

សូមមើល [ស្ថាបត្យកម្ម](../../docs/architecture.md) និង [កិច្ចសន្យា SDK (`v0.2`)](../../docs/sdk-contract.md) សម្រាប់ព័ត៌មានលម្អិតអំពីលក្ខខណ្ឌថេរ និងវដ្តជីវិត។

## SDK និងប្រព័ន្ធអេកូឡូស៊ី

| សមាសធាតុ | ស្ថានភាព | ឯកសារ និងកញ្ចប់កម្មវិធី |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **ម៉ាស៊ីន Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | ទាញយកដោយស្វ័យប្រវត្តិដោយ SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | កម្មវិធីគ្រប់គ្រងប្រវត្តិរូប GUI ក្រៅបណ្តាញ (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [កម្មវិធីដំឡើង](https://github.com/ombralabs/manager/releases) |

### ឯកសារណែនាំ

- **[ការត្រួតពិនិត្យ និងការវាស់ស្ទង់ (`CHECKS.md`)](CHECKS.md)** — ផ្ទៃស្នាមម្រាមដៃដែលគ្រប់គ្រង ការផ្ទៀងផ្ទាត់ 6 ស្រទាប់ លទ្ធផល និងកម្មវិធីដំណើរការ CLI ([កំណែពេញលេញ EN](../../checks/README.md))
- **[ការកំណត់រចនាសម្ព័ន្ធ និង Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — ការកំណត់ស្រាប់នៃការបញ្ចូលបែបមនុស្ស វាលស្នាមម្រាមដៃ ទង់បញ្ជាម៉ាស៊ីន ពុម្ពអក្សរ Linux, Docker និងភ្នាក់ងារ AI
- **[ការដោះស្រាយបញ្ហា (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — ការរារាំង Xvfb/headless, ប្រវត្តិរូប, ការខ្ទាស់ឆានែល, macOS Gatekeeper និងការរង់ចាំក្នុង Python បែប synchronous
- **[ឯកសារទាំងអស់ (`docs/README.md`)](../../docs/README.md)** — ស្ថាបត្យកម្ម កិច្ចសន្យា SDK [វិធីសាស្ត្រត្រួតពិនិត្យភាពលាក់កំបាំង](../../docs/stealth-checkup.md) ការកំណត់កំណែ និង [បញ្ជី SDK (`sdks/README.md`)](../../sdks/README.md)

## សំណួរដែលសួរញឹកញាប់ (FAQ)

- **តើនេះជា fork របស់ Playwright ឬ?** ទេ — SDK តភ្ជាប់ Playwright ឬ Puppeteer ផ្លូវការទៅកាន់ Ombra Chromium តាមរយៈ CDP ក្នុងម៉ាស៊ីន; រាល់ locator, ការរង់ចាំ និងប្រភេទទិន្នន័យទាំងអស់នៅតែជាស្តង់ដារ។
- **តើ Ombra ឥតគិតថ្លៃដែរឬទេ ហើយតើខ្ញុំត្រូវការកូនសោអាជ្ញាបណ្ណឬ?** បាទ/ចាស — Ombra គឺជាប្រភពបើកចំហពេញលេញក្រោម [`AGPL-3.0-only`](../../LICENSE) ដោយគ្មានគណនី កូនសោអាជ្ញាបណ្ណ ឬដែនកំណត់វគ្គប្រើប្រាស់ឡើយ។ មាន[អាជ្ញាបណ្ណពាណិជ្ជកម្ម](../../COMMERCIAL-LICENSE.md)សម្រាប់ផលិតផលកូដបិទ (`admin@ombrabrowser.dev`)។
- **តើខ្ញុំត្រូវការ Ombra Desktop ដែរឬទេ?** ទេ — SDK បង្កើតដំណើរការម៉ាស៊ីនដោយផ្ទាល់ (ស័ក្តិសមសម្រាប់ស្គ្រីប កុងតឺន័រ និង CI); [Ombra Desktop](https://github.com/ombralabs/manager) គឺជាកម្មវិធីគ្រប់គ្រង GUI ក្រៅបណ្តាញជាជម្រើស។
- **តើ Ombra ធានាថាឆ្លងផុតការត្រួតពិនិត្យបូតទាំងអស់ដែរឬទេ?** ទេ — ការរកឃើញអាស្រ័យលើកេរ្តិ៍ឈ្មោះ IP តំបន់ ប្រវត្តិនៃប្រវត្តិរូប និងការរៀបចំរបស់គេហទំព័រគោលដៅ។ សូមប្រើ[ឯកសារត្រួតពិនិត្យ](CHECKS.md)ដើម្បីវាស់វែងការកំណត់រចនាសម្ព័ន្ធជាក់លាក់របស់អ្នកដោយវត្ថុបំណង។
- **តើ Ombra ត្រូវបានបង្កើតឡើងសម្រាប់អ្វី?** ស្វ័យប្រវត្តិកម្មដែលមានការអនុញ្ញាត ការធ្វើតេស្ត QA ការតាមដាន ការស្រាវជ្រាវ និងការគ្រប់គ្រងប្រវត្តិរូបដាច់ដោយឡែក។ ការចូលប្រើដោយគ្មានការអនុញ្ញាត និងការរំលោភបំពានមិនត្រូវបានគាំទ្រឡើយ។

## សុវត្ថិភាព ការរួមចំណែក និងអាជ្ញាបណ្ណ

- **សុវត្ថិភាព៖** ការផ្ទៀងផ្ទាត់ឯកសារប្រតិបត្តិ Ed25519 + SHA-256, CDP តែលើ loopback (`127.0.0.1`), ការញែកព័ត៌មានសម្ងាត់ប្រូកស៊ីក្នុងអង្គចងចាំ និងគ្មានទិន្នន័យតេឡេម៉ែត្រី។ សូមរាយការណ៍ភាពងាយរងគ្រោះជាលក្ខណៈឯកជនតាមរយៈ [SECURITY.md](../../SECURITY.md)។
- **ការរួមចំណែក៖** សូមមើល [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) និង [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md)។ ផ្ទៀងផ្ទាត់ការកែប្រែក្នុងម៉ាស៊ីនដោយប្រើ `python3 tools/check_repo.py`។
- **អាជ្ញាបណ្ណ៖** អាជ្ញាបណ្ណទ្វេក្រោម [`AGPL-3.0-only`](../../LICENSE) និង[អាជ្ញាបណ្ណពាណិជ្ជកម្ម](../../COMMERCIAL-LICENSE.md)ជាជម្រើស។ សូមមើល [NOTICE](../../NOTICE) សម្រាប់ការបញ្ជាក់កម្មសិទ្ធិភាគីទីបី។

## តំណភ្ជាប់

[គេហទំព័រ](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [កំណែចេញផ្សាយ](https://github.com/ombralabs/ombra/releases) · [កំណត់ត្រាការផ្លាស់ប្តូរ](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
