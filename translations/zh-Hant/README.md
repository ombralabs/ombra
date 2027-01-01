<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="授權條款"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="發行版本"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="星標數"></a>
</p>

<p align="center">
<a href="#安裝"><strong>安裝</strong></a> ·
<a href="#快速開始">快速開始</a> ·
<a href="#檢查與基準測試">檢查</a> ·
<a href="#比較">比較</a> ·
<a href="#sdk-與生態系">SDK 與文件</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>語言：</strong>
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
<a href="README.md"><strong>繁體中文</strong></a> ·
<a href="../ja/README.md">日本語</a> ·
<a href="../ko/README.md">한국어</a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">完全開源的隱匿 Chromium：具備 C++ 原始碼層級指紋控制與原生擬人化輸入。</h3>

<table><tr><td>
這不是一堆啟動旗標的拼湊，也不是疊加在網頁上的 JavaScript 注入。這是一款真正完全開源的 Chromium 瀏覽器（<code>AGPL-3.0-only</code>），將指紋修補直接編譯至 C++ 原始碼，並在瀏覽器處理程序內部執行擬人化輸入。透過本機 CDP 無痛替代官方 Playwright 與 Puppeteer 的啟動流程——無需授權金鑰、無需帳號、無工作階段限制。
</td></tr></table>

- **完全開源（`AGPL-3.0-only`）** — 引擎原始碼、原生輸入模擬與各語言 SDK 皆完全公開，無需註冊、授權金鑰或工作階段上限（閉源產品可選用[商業授權](../../COMMERCIAL-LICENSE.md)）。
- **原始碼層級 Chromium 修補** — 涵蓋 Canvas、WebGL、WebGPU、音訊、字型、GPU、螢幕、CSS 媒體查詢、無 STUN 外洩的 WebRTC、TLS ClientHello、時區、語系，以及自動化特徵移除（`navigator.webdriver`、`Runtime.enable`、無頭模式標記）。
- **原生擬人化輸入（`humanize=True`）** — 指標移動軌跡、瞄準點擊、含錯字自動修正的打字節奏，以及捲動物理效果皆於 Chromium 內部運作。SDK 回傳純粹的原生 `Browser` 物件，不含任何代理封裝層。
- **自動安裝與安全驗證** — 首次啟動時，SDK 會從 [GitHub Releases](https://github.com/ombralabs/ombra/releases) 自動下載相容的建置版本，並驗證其 Ed25519 簽章與 SHA-256 校驗碼。
- **持久化設定檔與安全代理中繼** — 具名設定檔可在多次執行間保留 Cookie、儲存資料與 `seed`，並提供跨處理程序鎖定；需要驗證的 HTTP/HTTPS/SOCKS5 代理透過本機迴路中繼運作，憑證絕不出現在 CLI 參數中。

## 安裝

**Python（3.10+）：**

```bash
python -m pip install ombrabrowser
# 選用：依據代理出口自動偵測時區與語系（timezone="auto", locale="auto"）
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript（20+）：**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# 或搭配 Puppeteer（Puppeteer 25+ 需要 Node.js 22.12+）：
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET（8+）：**

```bash
# 託管於 GitHub Packages（NuGet）—— 套件來源設定請參閱 sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

無須執行 `playwright install chromium`。從 Playwright 遷移只需修改兩行：

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## 快速開始

**Python（Playwright）：**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript（Playwright 或 Puppeteer）：**

```ts
import { launch } from "@ombralabs/sdk"; // 或 "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**針對具備反機器人防護的網站**（持久化設定檔 + 住宅代理 + 原生 `humanize`）：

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

指紋選項、擬人化預設組態、Docker 與 AI Agent 整合請參閱[組態設定與擬人化輸入](../../docs/configuration.md)，Linux 與容器環境提示請參閱[疑難排解](../../docs/troubleshooting.md)。

## 檢查與基準測試

Ombra 隨附可重複執行的驗證套件，涵蓋傳輸層（`L0`）、身分層（`L1`）、指紋偵測器（`L2`：CreepJS、FingerprintJS、BrowserScan、Pixelscan、IPhey）、CDP 與自動化外洩（`L3`：rebrowser、deviceandbrowserinfo）、行為層（`L4`）以及跨啟動與跨上下文穩定性（`L5`）：

| 模式 | 範圍 | 分數 | 等級 | `L0` | `L1` | `L2` | `L3` | `L5` | 涵蓋率 | 判定 | 報告 |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | 完整（`fast` 外部檢測） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | 完整（`fast` 外部檢測） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

本機執行：`node checks/benchmark/run.mjs --headless --runs 5`（加入 `--external fast` 可執行外部偵測目標）。實際網站上的表現始終取決於出口 IP 信譽、地區、設定檔歷史記錄與啟動設定。

→ **[完整檢查文件：涵蓋檢測面、6 層檢查體系、本機重現與評分機制（`CHECKS.md`）](CHECKS.md)** · [英文完整基準參考（`checks/README.md`）](../../checks/README.md)

## 比較

| 功能特性 | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| 瀏覽器引擎 | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| 開源（引擎 + SDK） | 是（`Apache-2.0`） | 是（`MIT`） | 是（`Apache-2.0`） | 是（`MPL-2.0`） | MIT SDK，閉源執行檔 | **是（`AGPL-3.0-only` + 商業授權）** |
| 帳號／金鑰／工作階段限制 | 無 | 無 | 無 | 無 | 授權檢查／分級上限 | **無** |
| 修改層級 | 無 | 頁面內 JS 注入 | CDP／用戶端修補 | C++ 原始碼（Firefox） | C++ 原始碼（Chromium） | **C++ 原始碼（Chromium）** |
| 自動化 API | Playwright | Playwright | 修補版 Playwright | Playwright（Firefox） | Playwright / Puppeteer | **官方 Playwright 與 Puppeteer** |
| 一致性指紋 `seed` | 否 | 否 | 否 | 是 | 是 | **是，依設定檔與 eTLD+1** |
| 瀏覽器內原生 `humanize` | 否 | 否 | 否 | 游標輔助工具 | 用戶端封裝層 | **內建於瀏覽器處理程序** |
| `Runtime.enable`／CDP 外洩抑制 | 否 | 否 | 是 | 不適用（Firefox） | 是 | **引擎修補 + SDK 不變量** |
| 無 CLI 外洩的驗證代理 | 否 | 否 | 否 | 否 | 部分支援 | **本機迴路中繼** |
| 離線 GUI 設定檔管理器 | 否 | 否 | 否 | 否 | 否 | **Ombra Desktop（macOS、Linux、Windows）** |
| 從 Playwright 遷移 | — | 變更匯入 | 更換用戶端 | 更換引擎 | 變更匯入 | **替換匯入與 `launch()`** |

## 運作原理

```mermaid
flowchart LR
    Script["您的腳本<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP 橋接"]
    Relay["本機代理中繼<br/>需要驗證時啟用"]
    Engine["Ombra Chromium<br/>C++ 原始碼修補引擎"]
    Client["原生用戶端<br/>Playwright · Puppeteer"]
    Profile[("設定檔<br/>seed · cookies · 儲存空間")]

    Script -->|"launch()"| SDK
    SDK -->|"驗證並啟動"| Engine
    SDK -.->|"代理驗證"| Relay
    Relay -.-> Engine
    SDK -->|"透過 CDP 連線"| Client
    Script -->|"頁面 API"| Client
    Client -->|"本機迴路 CDP"| Engine
    Engine --> Profile
```

呼叫 `launch()` 時，SDK 會驗證引擎（Ed25519 + SHA-256）、鎖定設定檔目錄、於代理需要帳密時啟動記憶體內的本機迴路中繼、啟動嚴格繫結於 `127.0.0.1` 的 Ombra Chromium，並掛接官方 Playwright 或 Puppeteer 用戶端——全程零初始化腳本、零 `Runtime.enable` 呼叫、零 `Emulation.*` 覆寫。啟動完成後，您的腳本會直接與 Chromium 通訊。

生命週期與不變量詳情請參閱[系統架構](../../docs/architecture.md)與 [SDK 契約（`v0.2`）](../../docs/sdk-contract.md)。

## SDK 與生態系

| 元件 | 狀態 | 文件與套件 |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI（`ombrabrowser`）](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm（`@ombralabs/sdk`）](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet（GitHub Packages）](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium 引擎** | macOS ARM64 / Linux x64 / Windows x64 | 由 SDK 自動下載 · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | 離線 GUI 設定檔管理器（`GPL-3.0-only`） | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [安裝程式](https://github.com/ombralabs/manager/releases) |

### 文件

- **[檢查與基準測試（`CHECKS.md`）](CHECKS.md)** — 涵蓋的指紋檢測面、6 層驗證、測試結果與執行方式（[英文完整版](../../checks/README.md)）
- **[組態設定與擬人化輸入（`docs/configuration.md`）](../../docs/configuration.md)** — 擬人化輸入預設、指紋欄位、引擎旗標、Linux 字型、Docker 與 AI Agent
- **[疑難排解（`docs/troubleshooting.md`）](../../docs/troubleshooting.md)** — `Xvfb`／無頭模式封鎖、設定檔、發布通道鎖定、macOS Gatekeeper、同步 Python 等待
- **[完整文件總覽（`docs/README.md`）](../../docs/README.md)** — 系統架構、SDK 契約、[隱匿性檢查方法](../../docs/stealth-checkup.md)、版本控管以及 [SDK 索引（`sdks/README.md`）](../../sdks/README.md)

## 常見問題

- **這是 Playwright 的分支（fork）嗎？** 不是 — SDK 透過本機 CDP 將官方 Playwright 或 Puppeteer 連線至 Ombra Chromium；所有定位器、等待機制與型別皆維持標準。
- **Ombra 免費嗎？我需要授權金鑰嗎？** 免費 — Ombra 依據 [`AGPL-3.0-only`](../../LICENSE) 完全開源，無帳號、授權金鑰或工作階段上限。閉源商業產品可另行取得[商業授權](../../COMMERCIAL-LICENSE.md)（`admin@ombrabrowser.dev`）。
- **使用 SDK 需要安裝 Ombra Desktop 嗎？** 不需要 — SDK 會直接啟動引擎（適合腳本、容器與 CI）；[Ombra Desktop](https://github.com/ombralabs/manager) 則是選用的離線 GUI 管理器。
- **Ombra 能否保證通過所有機器人偵測？** 無法保證 — 偵測結果取決於 IP 信譽、地區、設定檔歷史與目標網站組態。請使用[驗證套件](CHECKS.md)客觀衡量您的實際組態。
- **Ombra 適用於哪些情境？** 經授權的自動化作業、QA 測試、監控、研究以及隔離設定檔管理。不支援任何未經授權的存取與濫用行為。

## 安全性、貢獻與授權條款

- **安全性：** Ed25519 + SHA-256 執行檔驗證、僅限本機迴路的 CDP（`127.0.0.1`）、記憶體內代理憑證隔離、零遙測。安全漏洞請透過 [SECURITY.md](../../SECURITY.md) 私下回報。
- **參與貢獻：** 請參閱 [CONTRIBUTING.md](../../CONTRIBUTING.md)、[CLA.md](../../CLA.md) 與 [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md)。本機驗證請執行 `python3 tools/check_repo.py`。
- **授權條款：** 採雙重授權 — [`AGPL-3.0-only`](../../LICENSE) 與選用[商業授權](../../COMMERCIAL-LICENSE.md)。第三方聲明請參閱 [NOTICE](../../NOTICE)。

## 相關連結

[官方網站](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [發行版本](https://github.com/ombralabs/ombra/releases) · [變更日誌](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
