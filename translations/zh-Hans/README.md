<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="https://www.npmjs.com/package/@ombralabs/mcp"><img src="https://img.shields.io/npm/v/@ombralabs/mcp?label=MCP" alt="MCP"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="许可证"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="最新发行版"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="GitHub 星标"></a>
</p>

<p align="center">
<a href="#安装"><strong>安装</strong></a> ·
<a href="#快速开始">快速开始</a> ·
<a href="#验证与基准测试">验证</a> ·
<a href="#方案对比">方案对比</a> ·
<a href="#sdk-与生态">SDK 与文档</a> ·
<a href="https://github.com/ombralabs/ombra-mcp">MCP</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>语言：</strong>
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
<a href="README.md"><strong>简体中文</strong></a> ·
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

<h3 align="center">完全开源的隐匿 Chromium：具备 C++ 源码级指纹控制与原生拟人化输入能力。</h3>

<table><tr><td>
既不是启动参数的简单堆砌，也不是在页面之上注入 JavaScript。这是一个真正的完全开源 Chromium 浏览器（<code>AGPL-3.0-only</code>）：指纹补丁直接编译进 C++ 源码，拟人化输入运行在浏览器进程内部。通过本地 CDP 直接替换官方 Playwright 和 Puppeteer 的启动流程——无需许可证密钥，无需账号，无会话限制。
</td></tr></table>

<p align="center">
<img src="../../assets/demo.gif" width="820" alt="Ombra — live Playwright drop-in with native humanized input and L0-L5 stealth verification">
</p>

- **完全开源（`AGPL-3.0-only`）** —— 引擎源码、原生输入模拟与各语言 SDK 均完全开源，无需注册账号、许可证密钥或受会话数量限制（闭源产品可选[商业许可证](../../COMMERCIAL-LICENSE.md)）。
- **源码级 Chromium 补丁** —— 涵盖 Canvas、WebGL、WebGPU、音频、字体、GPU、屏幕、CSS 媒体查询、无 STUN 泄漏的 WebRTC、TLS ClientHello、时区、语言区域，以及自动化特征移除（`navigator.webdriver`、`Runtime.enable`、无头模式标记）。
- **原生拟人化输入（`humanize=True`）** —— 指针轨迹、瞄准点击、带误输入自动纠正的打字节奏以及滚动物理特性均在 Chromium 内部运行。SDK 返回纯粹的原生 `Browser` 对象，不加任何代理包装器。
- **自动安装与安全校验** —— 首次启动时，SDK 会从 [GitHub Releases](https://github.com/ombralabs/ombra/releases) 自动下载兼容构建版本，并校验其 Ed25519 签名与 SHA-256 校验和。
- **持久化配置文件与安全代理中继** —— 命名配置文件可在多次运行间保留 Cookie、存储数据与 `seed`，并提供跨进程锁保护；带认证的 HTTP/HTTPS/SOCKS5 代理通过本地环回中继转发，凭据绝不出现在 CLI 参数中。

## 安装

**Python（3.10+）：**

```bash
python -m pip install ombrabrowser
# 可选：根据代理出口自动识别时区与语言区域（timezone="auto", locale="auto"）
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript（20+）：**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# 或搭配 Puppeteer 使用（Puppeteer 25+ 需要 Node.js 22.12+）：
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET（8+）：**

```bash
# 托管于 GitHub Packages（NuGet）—— 源配置请参阅 sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

**Docker (`linux/amd64`):**

```bash
docker run --rm --ipc=host ombralabs/ombra
```

无需运行 `playwright install chromium`。从 Playwright 迁移只需改动两行：

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## 快速开始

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

**针对带有反机器人保护的站点**（持久化配置文件 + 住宅代理 + 原生 `humanize`）：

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

更多指纹选项、拟人化预设、Docker 部署与 AI Agent 集成请参阅[配置与拟人化输入](../../docs/configuration.md)，Linux 与容器环境的常见问题请参阅[故障排除](../../docs/troubleshooting.md)。

## 验证与基准测试

Ombra 内置可复现的验证套件，覆盖传输层（`L0`）、身份层（`L1`）、指纹检测器（`L2`：CreepJS、FingerprintJS、BrowserScan、Pixelscan、IPhey）、CDP 与自动化泄漏（`L3`：rebrowser、deviceandbrowserinfo）、行为层（`L4`）以及跨启动与跨上下文稳定性（`L5`）：

<p align="center">
<img src="../../assets/demo-turnstile.gif" width="820" alt="Ombra — live headed Chromium verification demo with humanize=True">
</p>

| 模式 | 范围 | 得分 | 评级 | `L0` | `L1` | `L2` | `L3` | `L5` | 覆盖率 | 判定 | 报告 |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | 完整（`fast` 外部检测） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | 完整（`fast` 外部检测） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

本地运行：`node checks/benchmark/run.mjs --headless --runs 5`（加上 `--external fast` 可运行外部检测目标）。真实环境下的表现始终取决于出口 IP 信誉、地区、配置文件历史与启动设置。

→ **[完整验证文档：覆盖检测面、6 层检查体系、本地复现与评分规则（`CHECKS.md`）](CHECKS.md)** · [英文完整基准参考（`checks/README.md`）](../../checks/README.md)

## 方案对比

| | **Ombra** | CloakBrowser | Camoufox | Patchright | playwright-stealth |
|---|:---:|:---:|:---:|:---:|:---:|
| **浏览器内核** | **Chromium** | Chromium | Firefox | Chromium | Chromium |
| **C++ 源码级补丁** | ✅ | ✅ | ✅ | ❌ CDP | ❌ JS |
| **100% 开源** | ✅ AGPL | ❌ 闭源 | ✅ MPL | ✅ Apache | ✅ MIT |
| **无密钥 / 无限制** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **Playwright & Puppeteer** | ✅ | ✅ | ⚠️ 仅 Firefox | ❌ 分支版 | ⚠️ Playwright |
| **一致的 seed** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **内置 humanize** | ✅ 原生 | ⚠️ 包装层 | ⚠️ 辅助工具 | ❌ | ❌ |
| **认证代理中继** | ✅ | ⚠️ 部分 | ❌ | ❌ | ❌ |
| **GUI 配置管理器** | ✅ | ✅ | ❌ | ❌ | ❌ |

## SDK 与生态

| 组件 | 状态 | 文档与软件包 |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI（`ombrabrowser`）](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm（`@ombralabs/sdk`）](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet（GitHub Packages）](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium 引擎** | macOS ARM64 / Linux x64 / Windows x64 | 由 SDK 自动下载 · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | 离线 GUI 配置文件管理器（`GPL-3.0-only`） | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [安装包下载](https://github.com/ombralabs/manager/releases) |
| **Ombra MCP** | 面向 AI 智能体的 MCP 服务器（`AGPL-3.0-only`） | [`ombralabs/ombra-mcp`](https://github.com/ombralabs/ombra-mcp) · [npm (`@ombralabs/mcp`)](https://www.npmjs.com/package/@ombralabs/mcp) |

### 文档

- **[验证与基准测试（`CHECKS.md`）](CHECKS.md)** —— 覆盖的指纹检测面、6 层检查体系、结果与运行方式（[英文完整版](../../checks/README.md)）
- **[配置与拟人化输入（`docs/configuration.md`）](../../docs/configuration.md)** —— 拟人化输入预设、指纹字段、引擎参数、Linux 字体、Docker 与 AI Agent
- **[故障排除（`docs/troubleshooting.md`）](../../docs/troubleshooting.md)** —— `Xvfb` 与无头模式拦截、配置文件、发布通道锁定、macOS Gatekeeper、同步 Python 等待
- **[全部文档（`docs/README.md`）](../../docs/README.md)** —— 架构、SDK 契约、[隐匿性检查方法](../../docs/stealth-checkup.md)、版本控制以及 [SDK 索引（`sdks/README.md`）](../../sdks/README.md)

## 常见问题

- **这是 Playwright 的分支（fork）吗？** 不是 —— SDK 通过本地 CDP 将官方 Playwright 或 Puppeteer 连接到 Ombra Chromium，所有定位器、等待逻辑与类型均保持标准原样。
- **Ombra 免费吗？需要许可证密钥吗？** 免费 —— Ombra 依据 [`AGPL-3.0-only`](../../LICENSE) 完全开源，无账号、密钥或会话限制。闭源商业产品可选用[商业许可证](../../COMMERCIAL-LICENSE.md)（`admin@ombrabrowser.dev`）。
- **使用 SDK 需要安装 Ombra Desktop 吗？** 不需要 —— SDK 会直接拉起引擎进程（非常适合脚本、容器与 CI）；[Ombra Desktop](https://github.com/ombralabs/manager) 是可选的离线 GUI 管理工具。
- **Ombra 保证能通过所有机器人检测吗？** 不保证 —— 检测结果取决于 IP 信誉、地区、配置文件历史与目标站点策略。请使用[验证套件](CHECKS.md)客观测量你的实际配置。
- **Ombra 适用于哪些场景？** 面向经授权的自动化任务、QA 测试、监控、研究与隔离配置文件管理。不支持未经授权的访问与任何滥用行为。

## 安全、贡献与许可证

- **安全性：** Ed25519 + SHA-256 二进制校验、仅限本地环回的 CDP（`127.0.0.1`）、内存级代理凭据隔离、零遥测。发现漏洞请通过 [SECURITY.md](../../SECURITY.md) 私下报告。
- **参与贡献：** 请参阅 [CONTRIBUTING.md](../../CONTRIBUTING.md)、[CLA.md](../../CLA.md) 与 [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md)。本地校验命令：`python3 tools/check_repo.py`。
- **许可证：** 采用双重许可 —— [`AGPL-3.0-only`](../../LICENSE) 与可选[商业许可证](../../COMMERCIAL-LICENSE.md)。第三方声明请参阅 [NOTICE](../../NOTICE)。

## 相关链接

[官网](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Docker Hub](https://hub.docker.com/r/ombralabs/ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Ombra MCP](https://github.com/ombralabs/ombra-mcp) · [发行版](https://github.com/ombralabs/ombra/releases) · [更新日志](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
