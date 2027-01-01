# Ombra 檢查與驗證

[← 返回 README（繁體中文）](README.md) · [完整基準參考（`checks/README.md`，EN）](../../checks/README.md) · [隱匿性檢查方法（`docs/stealth-checkup.md`）](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>語言：</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="../fr/CHECKS.md">Français</a> ·
<a href="../it/CHECKS.md">Italiano</a> ·
<a href="../nl/CHECKS.md">Nederlands</a> ·
<a href="../pl/CHECKS.md">Polski</a> ·
<a href="../pt/CHECKS.md">Português</a> ·
<a href="../ro/CHECKS.md">Română</a> ·
<a href="../tr/CHECKS.md">Türkçe</a> ·
<a href="../uk/CHECKS.md">Українська</a> ·
<a href="../vi/CHECKS.md">Tiếng Việt</a> ·
<a href="../id/CHECKS.md">Bahasa Indonesia</a> ·
<a href="../zh-Hans/CHECKS.md">简体中文</a> ·
<a href="CHECKS.md"><strong>繁體中文</strong></a> ·
<a href="../ja/CHECKS.md">日本語</a> ·
<a href="../ko/CHECKS.md">한국어</a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Ombra 不做籠統的「100% 無法偵測」承諾，而是仰賴在明確記錄條件下的可重複驗證程序。[`checks/`](../../checks/README.md) 目錄將 [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) 的手動檢查流程自動化，並保存可供查核的發行版 JSON 驗證報告。

> 在任何網站上的實際表現始終取決於出口 IP 信譽、地區、設定檔歷史記錄、偵測器版本與啟動設定。

## 目前基準測試結果

| 模式 | 範圍 | 分數 | 等級 | `L0` | `L1` | `L2` | `L3` | `L5` | 涵蓋率 | 判定 | 報告 |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | 完整（`fast` 外部檢測） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | 完整（`fast` 外部檢測） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## 引擎與 SDK 處理的檢測面

| 檢測面／訊號 | 標準版 Playwright | Ombra | 實作方式 |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ 引擎修補 |
| `window.chrome` | 無頭模式下缺失 | 完整物件 | 與一般 Chrome 一致 |
| `navigator.plugins` | 無頭模式下為 `0` | 一致的外掛程式集合 | 引擎層級 |
| User-Agent 與 Client Hints | `HeadlessChrome`、品牌不一致 | `Google Chrome` + 對齊的 `Sec-CH-UA*` | C++ UA 與 UA-CH 修補 |
| CDP 痕跡（`Runtime.enable`、`UtilityScript`） | 易被偵測器標記 | 由引擎抑制；SDK 永不呼叫 `Runtime.enable` | 引擎修補 + 不變量 `SI-01` |
| WebRTC IP 外洩 | 暴露本機／主機 IP | 回報出口 IP 而不發送真實 STUN 請求 | 引擎 WebRTC 修補（`--webrtc-ip`） |
| TLS 與 HTTP/2 | 視環境設定而定 | Chromium 網路堆疊 + `chrome-<major>` ClientHello 設定檔 | 引擎 TLS 特徵修補 |
| WebGL 與 WebGPU | 軟體轉譯器／GPU 不一致 | 統一的 WebGL/WebGPU 限制與擴充功能表 | 引擎 GPU 修補 |
| 字型、語系與時區 | 主機預設值、`Intl` 偏差 | 一致的字型表、ICU 語系與時區 | 引擎字型與 ICU 修補 |
| 輸入模擬 | 游標瞬移、瞬間 `fill()` | 原生指標曲線、打字節奏、捲動物理 | 瀏覽器處理程序內原生 `humanize` |
| 指紋穩定性 | 每次變動或外洩主機特徵 | 依 `seed` 跨重啟與跨框架具決定性重現 | 引擎 `seed` 機制 + 持久化設定檔 |

## 檢查的六個層級（`L0`–`L5`）

在發布或部署任何設定前，請針對您實際要使用的引擎版本、自動化用戶端與代理伺服器執行完整六個層級的檢查：

| 層級 | 範例測試目標 | 通過標準 |
|---|---|---|
| **L0 傳輸層** | TrackMe、IP/WebRTC 外洩測試頁、標頭回顯服務 | 僅顯示代理出口 IP；JA4 與 HTTP/2 與 Chromium 建置版本相符；命令列參數無代理憑證 |
| **L1 身分層** | 本機探測頁、Sannysoft、Intoli、UA-CH 檢測 | UA、Client Hints、平台、GPU、字型、螢幕與語系之間無任何矛盾 |
| **L2 指紋層** | CreepJS、FingerprintJS、BrowserScan、Pixelscan、IPhey | 無無頭模式或 `lie` 標記；重新載入頁面後指紋維持穩定 |
| **L3 自動化層** | rebrowser、deviceandbrowserinfo、botd、CDP 指令稽核 | 無 `Runtime.enable`、初始化腳本、繫結或 `navigator.webdriver` 外洩 |
| **L4 行為層** | 輸入擬真度探測、擬人化輸入軌跡、即時驗證冒煙測試 | `isTrusted: true` 事件、自然的事件順序與時序、擬真的指標曲線與捲動 |
| **L5 穩定層** | 重複啟動、Worker、同源／跨源 iframe、跨 SDK 一致性 | 相同的 `seed` 在所有上下文中皆能重現完全一致的指紋 |

## 如何在本機重現

```bash
# 本機基準測試（65 項核心探測 + seed 敏感度檢查）
node checks/benchmark/run.mjs --headless --runs 5

# 完整檢查：本機探測 + 快速外部偵測套件（L0/L1/L2/L3/L5）
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# 檢視所有已儲存報告的評分彙總
node checks/benchmark/score.mjs checks/results/
```

- **`--external` 預設組態：** `fast`（`tls`、`ipleak`、`intoli`、`creepjs`、`fingerprintjs`、`browserscan`、`rebrowser`）、`core`（再加入 `sannysoft`、`pixelscan`、`iphey`）、`all`（全部 11 個外部檢查器）。
- **評分機制（0–100）：** 任何嚴重違規（`L0-02`、`L1-01`、`L3-01`、`L5-01`、`L5-02` 或直接外洩）皆會將總分上限鎖定於 `49 (F)`。預設發行門檻為 `85`，任何穩定性下降或目標狀態降級皆會視為回歸問題而阻擋發行。

完整的 CLI 參數參考、JSON 報告格式、手動探測伺服器（`serve.py`）、離線比對工具（`compare.py`）與單元測試請參閱 [`checks/README.md`](../../checks/README.md)；完整探測項目清單請參閱 [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md)；完整檢查方法請參閱 [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md)。
