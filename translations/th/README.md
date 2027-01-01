<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="สัญญาอนุญาต"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="รุ่นที่เผยแพร่"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="ดาว"></a>
</p>

<p align="center">
<a href="#การติดตั้ง"><strong>การติดตั้ง</strong></a> ·
<a href="#เริ่มต้นอย่างรวดเร็ว">เริ่มต้นใช้งาน</a> ·
<a href="#การตรวจสอบและเบนช์มาร์ก">การตรวจสอบ</a> ·
<a href="#การเปรียบเทียบ">การเปรียบเทียบ</a> ·
<a href="#sdk-และระบบนิเวศ">SDK และเอกสาร</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>ภาษา:</strong>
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
<a href="README.md"><strong>ไทย</strong></a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Stealth Chromium แบบโอเพนซอร์สเต็มรูปแบบ พร้อมการควบคุมฟิงเกอร์พรินต์ระดับซอร์สโค้ด C++ และการจำลองอินพุตแบบมนุษย์ในตัว</h3>

<table><tr><td>
ไม่ใช่ชุดแฟล็กเปิดเบราว์เซอร์ และไม่ใช่การฉีด JavaScript ทับลงบนหน้าเว็บ แต่คือเบราว์เซอร์ Chromium จริงแบบโอเพนซอร์สเต็มรูปแบบ (<code>AGPL-3.0-only</code>) ที่คอมไพล์แพตช์ฟิงเกอร์พรินต์ลงในซอร์สโค้ด C++ พร้อมระบบจำลองอินพุตแบบมนุษย์ที่ทำงานภายในโพรเซสของเบราว์เซอร์ ใช้แทนการเปิดเบราว์เซอร์ของ Playwright และ Puppeteer อย่างเป็นทางการผ่าน CDP ในเครื่องได้ทันที — ไม่ต้องใช้ไลเซนส์คีย์ ไม่ต้องมีบัญชี และไม่จำกัดเซสชัน
</td></tr></table>

- **โอเพนซอร์สเต็มรูปแบบ (`AGPL-3.0-only`)** — ซอร์สโค้ดเอนจิน การจำลองอินพุตแบบเนทีฟ และ SDK เปิดเผยทั้งหมดโดยไม่ต้องสมัครสมาชิก ไม่ต้องใช้ไลเซนส์คีย์ และไม่จำกัดเซสชัน (มี[สัญญาอนุญาตเชิงพาณิชย์](../../COMMERCIAL-LICENSE.md)เสริมสำหรับผลิตภัณฑ์แบบปิดซอร์ส)
- **แพตช์ Chromium ระดับซอร์สโค้ด** — canvas, WebGL, WebGPU, audio, ฟอนต์, GPU, หน้าจอ, CSS media queries, WebRTC โดยไม่มีการรั่วไหลจาก STUN, TLS ClientHello, โซนเวลา, โลแคล และการลบสัญญาณระบบอัตโนมัติ (`navigator.webdriver`, `Runtime.enable`, ตัวบ่งชี้โหมด headless)
- **การจำลองอินพุตแบบมนุษย์ในตัว (`humanize=True`)** — เส้นทางการเคลื่อนที่ของเคอร์เซอร์ การเล็งคลิก จังหวะการพิมพ์พร้อมการแก้คำผิดอัตโนมัติ และฟิสิกส์การเลื่อนหน้าจอทำงานอยู่ภายใน Chromium ตัว SDK จะคืนค่า `Browser` เนทีฟธรรมดาโดยไม่มีพร็อกซีแรปเปอร์
- **ติดตั้งอัตโนมัติพร้อมตรวจสอบความถูกต้อง** — เมื่อเปิดใช้งานครั้งแรก SDK จะดาวน์โหลดบิลด์ที่เข้ากันได้จาก [GitHub Releases](https://github.com/ombralabs/ombra/releases) และตรวจสอบลายเซ็น Ed25519 รวมถึงเช็กซัม SHA-256
- **โปรไฟล์ถาวรและรีเลย์พร็อกซีที่ปลอดภัย** — โปรไฟล์แบบตั้งชื่อเก็บรักษาคุกกี้ สตอเรจ และ `seed` พร้อมระบบล็อกข้ามโพรเซส ส่วนพร็อกซี HTTP/HTTPS/SOCKS5 ที่ต้องยืนยันตัวตนจะวิ่งผ่านรีเลย์ loopback ในเครื่อง ทำให้ข้อมูลรับรองไม่ปรากฏในอาร์กิวเมนต์ CLI

## การติดตั้ง

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# ตัวเลือกเสริม: ตรวจจับโซนเวลาและภาษาอัตโนมัติจากทางออกของพร็อกซี (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# หรือใช้ร่วมกับ Puppeteer (Puppeteer 25+ ต้องใช้ Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# โฮสต์บน GitHub Packages (NuGet) — ดูวิธีตั้งค่าแหล่งแพ็กเกจที่ sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

ไม่จำเป็นต้องรัน `playwright install chromium` การย้ายจาก Playwright ใช้เวลาแก้เพียงสองบรรทัด:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## เริ่มต้นอย่างรวดเร็ว

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright หรือ Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // หรือ "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**สำหรับเว็บไซต์ที่มีระบบป้องกันบอท** (โปรไฟล์ถาวร + พร็อกซีแบบ residential + `humanize` แบบเนทีฟ):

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

ดูรายละเอียดตัวเลือกฟิงเกอร์พรินต์ พรีเซ็ต `humanize`, Docker และการเชื่อมต่อกับ AI Agent ได้ที่ [การตั้งค่าและ Humanize](../../docs/configuration.md) หรือดูเคล็ดลับสำหรับ Linux และคอนเทนเนอร์ได้ที่ [การแก้ไขปัญหา](../../docs/troubleshooting.md)

## การตรวจสอบและเบนช์มาร์ก

Ombra มาพร้อมชุดการตรวจสอบที่ทำซ้ำได้ซึ่งครอบคลุมระดับการรับส่งข้อมูล (`L0`), อัตลักษณ์ (`L1`), ตัวตรวจจับฟิงเกอร์พรินต์ (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), การรั่วไหลของ CDP/ระบบอัตโนมัติ (`L3`: rebrowser, deviceandbrowserinfo), พฤติกรรม (`L4`) และความเสถียรข้ามการเปิดใช้งานและข้ามคอนเทกซ์ (`L5`):

| โหมด | ขอบเขต | คะแนน | เกรด | `L0` | `L1` | `L2` | `L3` | `L5` | ความครอบคลุม | ผลสรุป | รายงาน |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | เต็มรูปแบบ (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | เต็มรูปแบบ (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

รันทดสอบในเครื่อง: `node checks/benchmark/run.mjs --headless --runs 5` (เพิ่ม `--external fast` สำหรับเป้าหมายภายนอก) ผลลัพธ์จริงบนแต่ละเว็บไซต์ขึ้นอยู่กับชื่อเสียงของ IP ขาออก ภูมิภาค ประวัติโปรไฟล์ และการตั้งค่าการเปิดใช้งานเสมอ

→ **[เอกสารการตรวจสอบฉบับเต็ม: พื้นผิวที่รองรับ การตรวจเช็ก 6 ระดับ วิธีรัน และระบบให้คะแนน (`CHECKS.md`)](CHECKS.md)** · [คู่มือเบนช์มาร์กฉบับเต็ม (`checks/README.md`, EN)](../../checks/README.md)

## การเปรียบเทียบ

| คุณสมบัติ | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| เอนจินเบราว์เซอร์ | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| โอเพนซอร์ส (เอนจิน + SDK) | ใช่ (`Apache-2.0`) | ใช่ (`MIT`) | ใช่ (`Apache-2.0`) | ใช่ (`MPL-2.0`) | SDK แบบ MIT, ไบนารีปิดซอร์ส | **ใช่ (`AGPL-3.0-only` + Commercial)** |
| บัญชี / คีย์ / จำกัดเซสชัน | ไม่มี | ไม่มี | ไม่มี | ไม่มี | ตรวจสอบไลเซนส์ / จำกัดตามแพ็กเกจ | **ไม่มี** |
| ระดับการปรับแต่ง | ไม่มี | ฉีด JS ในหน้าเว็บ | แพตช์ CDP / ไคลเอนต์ | ซอร์สโค้ด C++ (Firefox) | ซอร์สโค้ด C++ (Chromium) | **ซอร์สโค้ด C++ (Chromium)** |
| API ระบบอัตโนมัติ | Playwright | Playwright | Playwright ที่แพตช์แล้ว | Playwright (Firefox) | Playwright / Puppeteer | **Playwright และ Puppeteer อย่างเป็นทางการ** |
| ฟิงเกอร์พรินต์ที่สอดคล้องตาม `seed` | ไม่ | ไม่ | ไม่ | ใช่ | ใช่ | **ใช่ แยกตามโปรไฟล์และ eTLD+1** |
| `humanize` เนทีฟในเบราว์เซอร์ | ไม่ | ไม่ | ไม่ | ตัวช่วยเคอร์เซอร์ | ตัวห่อหุ้มฝั่งไคลเอนต์ | **ฝังในโพรเซสของเบราว์เซอร์** |
| การระงับการรั่วไหล `Runtime.enable` / CDP | ไม่ | ไม่ | ใช่ | N/A (Firefox) | ใช่ | **แพตช์เอนจิน + ข้อกำหนด SDK** |
| พร็อกซีแบบยืนยันตัวตนโดยไม่รั่วใน CLI | ไม่ | ไม่ | ไม่ | ไม่ | บางส่วน | **รีเลย์ loopback ในเครื่อง** |
| ตัวจัดการโปรไฟล์ออฟไลน์ (GUI) | ไม่ | ไม่ | ไม่ | ไม่ | ไม่ | **Ombra Desktop (macOS, Linux, Windows)** |
| การย้ายจาก Playwright | — | เปลี่ยน import | เปลี่ยนไคลเอนต์ | เปลี่ยนเอนจิน | เปลี่ยน import | **เปลี่ยน import และ `launch()`** |

## หลักการทำงาน

```mermaid
flowchart LR
    Script["สคริปต์ของคุณ<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + สะพานเชื่อม CDP"]
    Relay["รีเลย์พร็อกซีในเครื่อง<br/>เมื่อต้องยืนยันตัวตน"]
    Engine["Ombra Chromium<br/>เอนจินที่แพตช์ระดับ C++"]
    Client["ไคลเอนต์เนทีฟ<br/>Playwright · Puppeteer"]
    Profile[("โปรไฟล์<br/>seed · คุกกี้ · สตอเรจ")]

    Script -->|"launch()"| SDK
    SDK -->|"ตรวจสอบ + เปิดเอนจิน"| Engine
    SDK -.->|"ยืนยันตัวตนพร็อกซี"| Relay
    Relay -.-> Engine
    SDK -->|"เชื่อมต่อผ่าน CDP"| Client
    Script -->|"page API"| Client
    Client -->|"CDP ผ่าน loopback"| Engine
    Engine --> Profile
```

เมื่อเรียก `launch()` ตัว SDK จะตรวจสอบเอนจิน (Ed25519 + SHA-256), ล็อกไดเรกทอรีโปรไฟล์, เปิดรีเลย์ loopback ในหน่วยความจำหากพร็อกซีใช้ข้อมูลรับรอง, เปิด Ombra Chromium โดยผูกกับ `127.0.0.1` อย่างเคร่งครัด และเชื่อมต่อไคลเอนต์ Playwright หรือ Puppeteer อย่างเป็นทางการโดยไม่มี init-script, ไม่เรียก `Runtime.enable` และไม่เขียนทับผ่าน `Emulation.*` หลังจากเปิดใช้งานแล้ว สคริปต์ของคุณจะสื่อสารกับ Chromium โดยตรง

ดูรายละเอียดข้อกำหนดและวงจรการทำงานได้ที่ [สถาปัตยกรรม](../../docs/architecture.md) และ [สัญญา SDK (`v0.2`)](../../docs/sdk-contract.md)

## SDK และระบบนิเวศ

| คอมโพเนนต์ | สถานะ | เอกสารและแพ็กเกจ |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **เอนจิน Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | ดาวน์โหลดอัตโนมัติโดย SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | ตัวจัดการโปรไฟล์ GUI แบบออฟไลน์ (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [ตัวติดตั้ง](https://github.com/ombralabs/manager/releases) |

### เอกสารประกอบ

- **[การตรวจสอบและเบนช์มาร์ก (`CHECKS.md`)](CHECKS.md)** — พื้นผิวฟิงเกอร์พรินต์ที่รองรับ การตรวจสอบ 6 ระดับ ผลลัพธ์ และตัวรันผ่าน CLI ([ฉบับเต็ม EN](../../checks/README.md))
- **[การตั้งค่าและ Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — พรีเซ็ตการจำลองอินพุต ฟิลด์ฟิงเกอร์พรินต์ แฟล็กเอนจิน ฟอนต์บน Linux, Docker และ AI Agent
- **[การแก้ไขปัญหา (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — การบล็อก Xvfb/headless, โปรไฟล์, การล็อกแชนเนลอัปเดต, macOS Gatekeeper และการรอใน Python แบบ synchronous
- **[เอกสารทั้งหมด (`docs/README.md`)](../../docs/README.md)** — สถาปัตยกรรม สัญญา SDK [วิธีการตรวจเช็กความแนบเนียน](../../docs/stealth-checkup.md) การกำหนดเวอร์ชัน และ [ดัชนี SDK (`sdks/README.md`)](../../sdks/README.md)

## คำถามที่พบบ่อย (FAQ)

- **นี่คือ fork ของ Playwright หรือไม่?** ไม่ใช่ — SDK เชื่อมต่อ Playwright หรือ Puppeteer อย่างเป็นทางการเข้ากับ Ombra Chromium ผ่าน CDP ในเครื่อง โลเคเตอร์ การรอ และชนิดข้อมูลทั้งหมดยังคงเป็นมาตรฐานเดิม
- **Ombra ใช้งานฟรีหรือไม่ และต้องใช้ไลเซนส์คีย์หรือเปล่า?** ใช่ — Ombra เป็นโอเพนซอร์สเต็มรูปแบบภายใต้ [`AGPL-3.0-only`](../../LICENSE) โดยไม่ต้องมีบัญชี ไลเซนส์คีย์ หรือการจำกัดเซสชัน มี[สัญญาอนุญาตเชิงพาณิชย์](../../COMMERCIAL-LICENSE.md)สำหรับผลิตภัณฑ์แบบปิดซอร์ส (`admin@ombrabrowser.dev`)
- **จำเป็นต้องติดตั้ง Ombra Desktop หรือไม่?** ไม่จำเป็น — SDK เปิดเอนจินโดยตรง (เหมาะสำหรับสคริปต์ คอนเทนเนอร์ และ CI) ส่วน [Ombra Desktop](https://github.com/ombralabs/manager) เป็นตัวจัดการ GUI แบบออฟไลน์เสริม
- **Ombra รับประกันว่าจะผ่านการตรวจจับบอททุกตัวหรือไม่?** ไม่ — การตรวจจับขึ้นอยู่กับชื่อเสียงของ IP ภูมิภาค ประวัติโปรไฟล์ และการตั้งค่าของเว็บไซต์ปลายทาง ใช้[ชุดการตรวจสอบ](CHECKS.md)เพื่อวัดผลคอนฟิกของคุณอย่างเป็นรูปธรรม
- **Ombra ถูกสร้างมาเพื่ออะไร?** ระบบอัตโนมัติที่ได้รับอนุญาต การทดสอบ QA การมอนิเตอร์ การวิจัย และการจัดการโปรไฟล์แยกส่วน เราไม่สนับสนุนการเข้าถึงโดยไม่ได้รับอนุญาตหรือการใช้งานในทางที่ผิด

## ความปลอดภัย การมีส่วนร่วม และสัญญาอนุญาต

- **ความปลอดภัย:** ตรวจสอบไบนารีด้วย Ed25519 + SHA-256, CDP เฉพาะ loopback (`127.0.0.1`), แยกข้อมูลลับพร็อกซีในหน่วยความจำ และไม่มีเทเลเมทรี รายงานช่องโหว่เป็นการส่วนตัวผ่าน [SECURITY.md](../../SECURITY.md)
- **การมีส่วนร่วม:** ดู [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) และ [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md) ตรวจสอบความถูกต้องในเครื่องด้วย `python3 tools/check_repo.py`
- **สัญญาอนุญาต:** ใช้สัญญาอนุญาตแบบคู่ภายใต้ [`AGPL-3.0-only`](../../LICENSE) และ[สัญญาอนุญาตเชิงพาณิชย์](../../COMMERCIAL-LICENSE.md)แบบเลือกได้ ดูรายละเอียดบุคคลที่สามที่ [NOTICE](../../NOTICE)

## ลิงก์ที่เกี่ยวข้อง

[เว็บไซต์](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [รุ่นที่เผยแพร่](https://github.com/ombralabs/ombra/releases) · [บันทึกการเปลี่ยนแปลง](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
