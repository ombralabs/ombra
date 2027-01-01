<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Lisensi"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Rilis"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Bintang"></a>
</p>

<p align="center">
<a href="#instalasi"><strong>Instalasi</strong></a> ·
<a href="#mulai-cepat">Mulai cepat</a> ·
<a href="#pemeriksaan-dan-benchmark">Pemeriksaan</a> ·
<a href="#perbandingan">Perbandingan</a> ·
<a href="#sdk-dan-ekosistem">SDK &amp; Dokumentasi</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Bahasa:</strong>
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
<a href="README.md"><strong>Bahasa Indonesia</strong></a> ·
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

<h3 align="center">Stealth Chromium sepenuhnya open source dengan kontrol fingerprint tingkat kode sumber C++ dan input seperti manusia bawaan.</h3>

<table><tr><td>
Bukan sekadar kumpulan flag peluncuran dan bukan pula injeksi JavaScript di atas halaman. Ini adalah browser Chromium asli yang sepenuhnya open source (<code>AGPL-3.0-only</code>) dengan patch fingerprint yang dikompilasi ke dalam kode sumber C++ serta simulasi input seperti manusia yang berjalan di dalam proses browser. Pengganti peluncuran langsung (drop-in) untuk Playwright dan Puppeteer resmi melalui CDP lokal — tanpa kunci lisensi, tanpa akun, dan tanpa batas sesi.
</td></tr></table>

- **Sepenuhnya open source (`AGPL-3.0-only`)** — kode sumber mesin, simulasi input native, dan SDK sepenuhnya terbuka tanpa pendaftaran, kunci lisensi, atau batas sesi (tersedia [Lisensi Komersial](../../COMMERCIAL-LICENSE.md) opsional untuk produk closed-source).
- **Patch Chromium tingkat kode sumber** — canvas, WebGL, WebGPU, audio, font, GPU, layar, media query CSS, WebRTC tanpa kebocoran STUN, TLS ClientHello, zona waktu, locale, serta penghapusan sinyal otomatisasi (`navigator.webdriver`, `Runtime.enable`, penanda headless).
- **Input seperti manusia bawaan (`humanize=True`)** — lintasan kursor, klik terarah, irama pengetikan dengan koreksi otomatis salah ketik, dan fisika pengguliran (scroll) berjalan di dalam Chromium. SDK mengembalikan objek `Browser` native biasa tanpa pembungkus proxy.
- **Instalasi otomatis dan verifikasi** — pada peluncuran pertama, SDK mengunduh build yang kompatibel dari [GitHub Releases](https://github.com/ombralabs/ombra/releases) dan memverifikasi tanda tangan Ed25519 serta checksum SHA-256.
- **Profil persisten dan relay proksi aman** — profil bernama menyimpan cookie, penyimpanan, dan `seed` dengan penguncian lintas proses; proksi terautentikasi HTTP/HTTPS/SOCKS5 berjalan melalui relay loopback lokal sehingga kredensial tidak pernah muncul di argumen CLI.

## Instalasi

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opsional: deteksi otomatis zona waktu/locale dari titik keluar proksi (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Atau dengan Puppeteer (Puppeteer 25+ memerlukan Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Dihosting di GitHub Packages (NuGet) — lihat sdks/dotnet/README.md untuk pengaturan sumber
dotnet add package Ombra --version 0.3.0
```

Menjalankan `playwright install chromium` tidak diperlukan. Migrasi dari Playwright hanya memerlukan dua baris:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Mulai cepat

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright atau Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // atau "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Untuk situs dengan perlindungan anti-bot** (profil persisten + proksi residensial + `humanize` bawaan):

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

Lihat [Konfigurasi & Humanize](../../docs/configuration.md) untuk opsi fingerprint, preset, Docker, dan integrasi agen AI, atau [Pemecahan masalah](../../docs/troubleshooting.md) untuk tips Linux dan kontainer.

## Pemeriksaan dan benchmark

Ombra menyertakan rangkaian verifikasi yang dapat diulang mencakup lapisan transport (`L0`), identitas (`L1`), detektor fingerprint (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), kebocoran CDP/otomatisasi (`L3`: rebrowser, deviceandbrowserinfo), perilaku (`L4`), serta stabilitas lintas peluncuran dan lintas konteks (`L5`):

| Mode | Cakupan | Skor | Nilai | `L0` | `L1` | `L2` | `L3` | `L5` | Liputan | Putusan | Laporan |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | penuh (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | penuh (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Jalankan secara lokal: `node checks/benchmark/run.mjs --headless --runs 5` (tambahkan `--external fast` untuk target eksternal). Hasil di dunia nyata selalu bergantung pada reputasi IP keluar, wilayah, riwayat profil, dan pengaturan peluncuran.

→ **[Dokumentasi pemeriksaan lengkap: permukaan yang ditangani, pemeriksaan 6 lapisan, cara menjalankan, dan sistem penilaian (`CHECKS.md`)](CHECKS.md)** · [Referensi benchmark lengkap (`checks/README.md`, EN)](../../checks/README.md)

## Perbandingan

| Fitur | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Mesin browser | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (mesin + SDK) | Ya (`Apache-2.0`) | Ya (`MIT`) | Ya (`Apache-2.0`) | Ya (`MPL-2.0`) | SDK MIT, biner tertutup | **Ya (`AGPL-3.0-only` + Commercial)** |
| Akun / kunci / batas sesi | Tidak ada | Tidak ada | Tidak ada | Tidak ada | Pemeriksaan lisensi / batas paket | **Tidak ada** |
| Tingkat modifikasi | Tidak ada | Injeksi JS di halaman | Patch CDP / klien | Kode sumber C++ (Firefox) | Kode sumber C++ (Chromium) | **Kode sumber C++ (Chromium)** |
| API otomatisasi | Playwright | Playwright | Playwright yang dipatch | Playwright (Firefox) | Playwright / Puppeteer | **Playwright & Puppeteer resmi** |
| `seed` fingerprint koheren | Tidak | Tidak | Tidak | Ya | Ya | **Ya, per profil dan eTLD+1** |
| `humanize` native di browser | Tidak | Tidak | Tidak | Helper kursor | Pembungkus klien | **Terintegrasi di proses browser** |
| Peredaman `Runtime.enable` / kebocoran CDP | Tidak | Tidak | Ya | N/A (Firefox) | Ya | **Patch mesin + invarian SDK** |
| Proksi terautentikasi tanpa kebocoran CLI | Tidak | Tidak | Tidak | Tidak | Sebagian | **Relay loopback lokal** |
| Manajer profil offline (GUI) | Tidak | Tidak | Tidak | Tidak | Tidak | **Ombra Desktop (macOS, Linux, Windows)** |
| Migrasi dari Playwright | — | Ubah impor | Ganti klien | Ganti mesin | Ubah impor | **Ganti impor dan `launch()`** |

## Cara kerja

```mermaid
flowchart LR
    Script["Skrip Anda<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + jembatan CDP"]
    Relay["Relay proksi lokal<br/>saat autentikasi diperlukan"]
    Engine["Ombra Chromium<br/>mesin dengan patch C++"]
    Client["Klien native<br/>Playwright · Puppeteer"]
    Profile[("Profil<br/>seed · cookie · penyimpanan")]

    Script -->|"launch()"| SDK
    SDK -->|"verifikasi + jalankan"| Engine
    SDK -.->|"autentikasi proksi"| Relay
    Relay -.-> Engine
    SDK -->|"hubung lewat CDP"| Client
    Script -->|"API halaman"| Client
    Client -->|"loopback CDP"| Engine
    Engine --> Profile
```

Saat `launch()` dipanggil, SDK memverifikasi mesin (Ed25519 + SHA-256), mengunci direktori profil, menjalankan relay loopback dalam memori jika proksi memakai kredensial, meluncurkan Ombra Chromium yang terikat ketat pada `127.0.0.1`, dan menghubungkan klien Playwright atau Puppeteer resmi tanpa init-script, tanpa `Runtime.enable`, serta tanpa override `Emulation.*`. Setelah peluncuran, skrip Anda berkomunikasi langsung dengan Chromium.

Lihat [Arsitektur](../../docs/architecture.md) dan [Kontrak SDK (`v0.2`)](../../docs/sdk-contract.md) untuk detail invarian dan siklus hidup.

## SDK dan ekosistem

| Komponen | Status | Dokumentasi & paket |
|---|---|---|
| **SDK Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Mesin Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Diunduh otomatis oleh SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Manajer profil GUI offline (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Installer](https://github.com/ombralabs/manager/releases) |

### Dokumentasi

- **[Pemeriksaan & Benchmark (`CHECKS.md`)](CHECKS.md)** — permukaan fingerprint yang ditangani, verifikasi 6 lapisan, hasil, dan runner CLI ([versi lengkap EN](../../checks/README.md))
- **[Konfigurasi & Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — preset input seperti manusia, bidang fingerprint, flag mesin, font Linux, Docker, dan agen AI
- **[Pemecahan masalah (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — blokir Xvfb/headless, profil, pin saluran rilis, macOS Gatekeeper, jeda tunggu di Python sinkron
- **[Semua dokumentasi (`docs/README.md`)](../../docs/README.md)** — arsitektur, kontrak SDK, [metode pemeriksaan stealth](../../docs/stealth-checkup.md), pembuatan versi, dan [indeks SDK (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Apakah ini fork dari Playwright?** Tidak — SDK menghubungkan Playwright atau Puppeteer resmi ke Ombra Chromium melalui CDP lokal; semua locator, mekanisme tunggu, dan tipe tetap standar.
- **Apakah Ombra gratis, dan apakah saya memerlukan kunci lisensi?** Ya — Ombra sepenuhnya open source di bawah [`AGPL-3.0-only`](../../LICENSE) tanpa akun, kunci lisensi, atau batas sesi. Tersedia [Lisensi Komersial](../../COMMERCIAL-LICENSE.md) untuk produk closed-source (`admin@ombrabrowser.dev`).
- **Apakah saya perlu menginstal Ombra Desktop?** Tidak — SDK menjalankan mesin secara langsung (ideal untuk skrip, kontainer, dan CI); [Ombra Desktop](https://github.com/ombralabs/manager) adalah manajer GUI offline opsional.
- **Apakah Ombra menjamin lolos dari semua pemeriksaan bot?** Tidak — deteksi bergantung pada reputasi IP, wilayah, riwayat profil, dan pengaturan target. Gunakan [dokumentasi pemeriksaan](CHECKS.md) untuk mengukur konfigurasi Anda secara objektif.
- **Untuk apa Ombra dirancang?** Otomatisasi berizin, pengujian QA, pemantauan, riset, dan pengelolaan profil terisolasi. Akses tidak sah dan penyalahgunaan tidak didukung.

## Keamanan, kontribusi, dan lisensi

- **Keamanan:** verifikasi biner Ed25519 + SHA-256, CDP khusus loopback (`127.0.0.1`), isolasi rahasia proksi dalam memori, nol telemetri. Laporkan kerentanan secara privat melalui [SECURITY.md](../../SECURITY.md).
- **Kontribusi:** lihat [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md), dan [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Validasi perubahan secara lokal dengan `python3 tools/check_repo.py`.
- **Lisensi:** lisensi ganda di bawah [`AGPL-3.0-only`](../../LICENSE) dan [Lisensi Komersial](../../COMMERCIAL-LICENSE.md) opsional. Lihat [NOTICE](../../NOTICE) untuk atribusi pihak ketiga.

## Tautan

[Situs web](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Rilis](https://github.com/ombralabs/ombra/releases) · [Catatan perubahan](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
