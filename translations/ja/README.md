<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="https://www.npmjs.com/package/@ombralabs/mcp"><img src="https://img.shields.io/npm/v/@ombralabs/mcp?label=MCP" alt="MCP"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="ライセンス"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="リリース"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="スター数"></a>
</p>

<p align="center">
<a href="#インストール"><strong>インストール</strong></a> ·
<a href="#クイックスタート">クイックスタート</a> ·
<a href="#チェックとベンチマーク">チェック</a> ·
<a href="#比較">比較</a> ·
<a href="#sdk-とエコシステム">SDK・ドキュメント</a> ·
<a href="https://github.com/ombralabs/ombra-mcp">MCP</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>言語:</strong>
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
<a href="README.md"><strong>日本語</strong></a> ·
<a href="../ko/README.md">한국어</a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">C++ ソースレベルのフィンガープリント制御とネイティブな人間らしい入力を備えた完全オープンソースのステルス Chromium。</h3>

<table><tr><td>
単なる起動フラグの寄せ集めでも、ページ上への JavaScript インジェクションでもありません。フィンガープリントパッチを C++ ソースコードにコンパイルし、ブラウザプロセス内部で人間らしい入力を実行する本物の完全オープンソース Chromium ブラウザ（<code>AGPL-3.0-only</code>）です。ローカル CDP 経由で公式 Playwright や Puppeteer の起動処理をそのまま置き換えられ、ライセンスキー、アカウント、セッション上限は一切不要です。
</td></tr></table>

<p align="center">
<img src="../../assets/demo.gif" width="820" alt="Ombra — live Playwright drop-in with native humanized input and L0-L5 stealth verification">
</p>

- **完全オープンソース（`AGPL-3.0-only`）** — エンジンソース、ネイティブ入力シミュレーション、各 SDK はすべてオープンに公開されており、登録・ライセンスキー・セッション上限はありません（クローズドソース製品向けにはオプションの[商用ライセンス](../../COMMERCIAL-LICENSE.md)を用意しています）。
- **ソースレベルの Chromium パッチ** — canvas、WebGL、WebGPU、オーディオ、フォント、GPU、画面、CSS メディアクエリ、STUN リークなしの WebRTC、TLS ClientHello、タイムゾーン、ロケール、および自動化シグナルの除去（`navigator.webdriver`、`Runtime.enable`、ヘッドレスマーカー）に対応しています。
- **ネイティブな人間らしい入力（`humanize=True`）** — ポインター軌道、照準を伴うクリック、タイプミスの自己修正を含むタイピングリズム、スクロール物理挙動を Chromium 内部で実行します。SDK はプロキシラッパーを挟まない標準のネイティブ `Browser` を返します。
- **自動インストールと検証** — 初回起動時に SDK が [GitHub Releases](https://github.com/ombralabs/ombra/releases) から互換ビルドをダウンロードし、Ed25519 署名と SHA-256 チェックサムを検証します。
- **永続プロファイルと安全なプロキシリレー** — 名前付きプロファイルは Cookie、ストレージ、`seed` をプロセス間ロック付きで保持します。認証付き HTTP/HTTPS/SOCKS5 プロキシはローカルループバックリレー経由で動作するため、認証情報が CLI 引数に露出することはありません。

## インストール

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# オプション: プロキシ出口からタイムゾーンとロケールを自動検出 (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# または Puppeteer を使用する場合 (Puppeteer 25+ は Node.js 22.12+ が必要):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# GitHub Packages (NuGet) で公開 — ソース設定は sdks/dotnet/README.md を参照
dotnet add package Ombra --version 0.3.0
```

**Docker (`linux/amd64`):**

```bash
docker run --rm --ipc=host ombralabs/ombra
```

`playwright install chromium` の実行は不要です。Playwright からの移行はわずか 2 行で完了します。

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## クイックスタート

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright または Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // または "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**アンチボット保護があるサイト向け**（永続プロファイル + レジデンシャルプロキシ + ネイティブ `humanize`）：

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

フィンガープリント設定、プリセット、Docker、AI エージェント連携は[設定と Humanize](../../docs/configuration.md)、Linux やコンテナ環境でのヒントは[トラブルシューティング](../../docs/troubleshooting.md)を参照してください。

## チェックとベンチマーク

Ombra には、トランスポート（`L0`）、アイデンティティ（`L1`）、フィンガープリント検出器（`L2`: CreepJS、FingerprintJS、BrowserScan、Pixelscan、IPhey）、CDP／自動化リーク（`L3`: rebrowser、deviceandbrowserinfo）、挙動（`L4`）、および再起動・コンテキスト間の安定性（`L5`）を網羅する再現可能な検証スイートが付属しています。

<p align="center">
<img src="../../assets/demo-turnstile.gif" width="820" alt="Ombra — live headed Chromium verification demo with humanize=True">
</p>

| モード | スコープ | スコア | グレード | `L0` | `L1` | `L2` | `L3` | `L5` | カバレッジ | 判定 | レポート |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | フル（`fast` 外部チェック） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | フル（`fast` 外部チェック） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

ローカル実行：`node checks/benchmark/run.mjs --headless --runs 5`（外部チェックを含める場合は `--external fast` を追加）。実際の結果は常に、出口 IP のレピュテーション、地域、プロファイル履歴、および起動設定に左右されます。

→ **[チェックと検証の完全ドキュメント：対象サーフェス、6 層チェックアップ、実行手順、採点とリグレッションゲート（`CHECKS.md`）](CHECKS.md)** · [ベンチマーク詳細リファレンス（`checks/README.md`、英語）](../../checks/README.md)

## 比較

| | **Ombra** | CloakBrowser | Camoufox | Patchright | playwright-stealth |
|---|:---:|:---:|:---:|:---:|:---:|
| **エンジン** | **Chromium** | Chromium | Firefox | Chromium | Chromium |
| **C++ パッチ** | ✅ | ✅ | ✅ | ❌ CDP | ❌ JS |
| **100% OSS** | ✅ AGPL | ❌ 非公開 | ✅ MPL | ✅ Apache | ✅ MIT |
| **キー・制限なし** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **Playwright / Puppeteer** | ✅ | ✅ | ⚠️ Firefox | ❌ フォーク | ⚠️ Playwright |
| **一貫した seed** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **内蔵 humanize** | ✅ ネイティブ | ⚠️ ラッパー | ⚠️ ヘルパー | ❌ | ❌ |
| **認証プロキシ中継** | ✅ | ⚠️ 一部 | ❌ | ❌ | ❌ |
| **GUI プロファイル管理** | ✅ | ✅ | ❌ | ❌ | ❌ |

## SDK とエコシステム

| コンポーネント | ステータス | ドキュメントとパッケージ |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI（`ombrabrowser`）](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm（`@ombralabs/sdk`）](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet（GitHub Packages）](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium エンジン** | macOS ARM64 / Linux x64 / Windows x64 | SDK が自動ダウンロード · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | オフライン GUI プロファイルマネージャー（`GPL-3.0-only`） | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [インストーラー](https://github.com/ombralabs/manager/releases) |
| **Ombra MCP** | AI エージェント向け MCP サーバー（`AGPL-3.0-only`） | [`ombralabs/ombra-mcp`](https://github.com/ombralabs/ombra-mcp) · [npm (`@ombralabs/mcp`)](https://www.npmjs.com/package/@ombralabs/mcp) |

### ドキュメント

- **[チェックとベンチマーク（`CHECKS.md`）](CHECKS.md)** — 対応サーフェス、6 層検証、結果および CLI ランナー（[英語の完全版](../../checks/README.md)）
- **[設定と Humanize（`docs/configuration.md`）](../../docs/configuration.md)** — 入力シミュレーションプリセット、フィンガープリント項目、エンジンフラグ、Linux フォント、Docker、AI エージェント
- **[トラブルシューティング（`docs/troubleshooting.md`）](../../docs/troubleshooting.md)** — `Xvfb`／ヘッドレス対策、プロファイル、チャネル固定、macOS Gatekeeper、同期 Python の待機
- **[全ドキュメント一覧（`docs/README.md`）](../../docs/README.md)** — アーキテクチャ、SDK コントラクト、[ステルスチェックアップ手法](../../docs/stealth-checkup.md)、バージョニング、[SDK インデックス（`sdks/README.md`）](../../sdks/README.md)

## よくある質問

- **これは Playwright のフォークですか？** いいえ — SDK は公式の Playwright または Puppeteer をローカル CDP 経由で Ombra Chromium に接続するため、ロケーター・待機処理・型はすべて標準のままです。
- **Ombra は無料ですか？ライセンスキーは必要ですか？** はい — Ombra は [`AGPL-3.0-only`](../../LICENSE) の完全オープンソースであり、アカウント・ライセンスキー・セッション上限はありません。クローズドソース製品向けには[商用ライセンス](../../COMMERCIAL-LICENSE.md)（`admin@ombrabrowser.dev`）も利用できます。
- **Ombra Desktop は必要ですか？** いいえ — SDK はエンジンを直接起動します（スクリプト、コンテナ、CI に最適）。[Ombra Desktop](https://github.com/ombralabs/manager) はオプションのオフライン GUI マネージャーです。
- **Ombra を使えばすべてのボットチェックを通過できますか？** いいえ — 検出は IP レピュテーション、地域、プロファイル履歴、対象サイトの設定に依存します。[チェックドキュメント](CHECKS.md)を使ってご自身の構成を客観的に計測してください。
- **Ombra は何のために作られていますか？** 認可された自動化、QA テスト、監視、調査研究、分離プロファイル管理向けです。不正アクセスや悪用行為はサポートしていません。

## セキュリティ、コントリビューション、ライセンス

- **セキュリティ:** Ed25519 + SHA-256 バイナリ検証、ループバック限定 CDP（`127.0.0.1`）、インメモリでのプロキシ認証情報分離、テレメトリなし。脆弱性は [SECURITY.md](../../SECURITY.md) を通じて非公開で報告してください。
- **コントリビューション:** [CONTRIBUTING.md](../../CONTRIBUTING.md)、[CLA.md](../../CLA.md)、[CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md) を参照してください。ローカル検証コマンド：`python3 tools/check_repo.py`。
- **ライセンス:** [`AGPL-3.0-only`](../../LICENSE) とオプションの[商用ライセンス](../../COMMERCIAL-LICENSE.md)によるデュアルライセンス。サードパーティ表記は [NOTICE](../../NOTICE) を参照してください。

## リンク

[Web サイト](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Docker Hub](https://hub.docker.com/r/ombralabs/ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Ombra MCP](https://github.com/ombralabs/ombra-mcp) · [リリース](https://github.com/ombralabs/ombra/releases) · [変更履歴](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
