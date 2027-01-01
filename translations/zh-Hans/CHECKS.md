# Ombra 检查与验证

[← 返回 README（简体中文）](README.md) · [完整基准参考（`checks/README.md`，EN）](../../checks/README.md) · [隐匿性检查方法（`docs/stealth-checkup.md`）](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>语言：</strong>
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
<a href="CHECKS.md"><strong>简体中文</strong></a> ·
<a href="../zh-Hant/CHECKS.md">繁體中文</a> ·
<a href="../ja/CHECKS.md">日本語</a> ·
<a href="../ko/CHECKS.md">한국어</a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Ombra 不做空泛的“100% 不可检测”承诺，而是坚持在有完整记录的条件下执行可复现的验证流程。[`checks/`](../../checks/README.md) 目录将 [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) 中的人工检查方法自动化，并保存可审计的发行版 JSON 验证报告。

> 任何站点上的实际表现始终取决于出口 IP 信誉、所在地区、配置文件历史、检测器版本以及具体的启动配置。

## 当前基准测试结果

| 模式 | 范围 | 得分 | 评级 | `L0` | `L1` | `L2` | `L3` | `L5` | 覆盖率 | 判定 | 报告 |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | 完整（`fast` 外部检测） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | 完整（`fast` 外部检测） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## 引擎与 SDK 覆盖的检测面

| 检测面 / 信号 | 原版 Playwright | Ombra | 实现方式 |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ 引擎补丁 |
| `window.chrome` | 无头模式下缺失 | 完整对象 | 与常规 Chrome 一致 |
| `navigator.plugins` | 无头模式下为 `0` | 一致的插件集合 | 引擎级实现 |
| User-Agent 与 Client Hints | `HeadlessChrome`、品牌不匹配 | `Google Chrome` + 对齐的 `Sec-CH-UA*` | C++ UA 与 UA-CH 补丁 |
| CDP 痕迹（`Runtime.enable`、`UtilityScript`） | 会被检测器标记 | 由引擎抑制；SDK 永不调用 `Runtime.enable` | 引擎补丁 + 不变量 `SI-01` |
| WebRTC IP 泄漏 | 暴露本地/宿主机 IP | 上报出口 IP，且不发送真实 STUN 请求 | 引擎 WebRTC 补丁（`--webrtc-ip`） |
| TLS 与 HTTP/2 | 取决于运行环境 | Chromium 网络栈 + `chrome-<major>` ClientHello 配置 | 引擎 TLS 特征补丁 |
| WebGL 与 WebGPU | 软件渲染器 / GPU 不匹配 | 统一的 WebGL/WebGPU 能力上限与扩展表 | 引擎 GPU 补丁 |
| 字体、语言区域与时区 | 宿主机默认值、`Intl` 漂移 | 一致的字体表、ICU 语言区域与时区 | 引擎字体与 ICU 补丁 |
| 输入模拟 | 光标瞬移、瞬时 `fill()` | 原生指针曲线、打字节奏、滚动物理特性 | 浏览器进程内原生 `humanize` |
| 指纹稳定性 | 每次变动或泄漏宿主机信息 | 同一 `seed` 在多次重启与跨框架下保持确定性一致 | 引擎 `seed` 机制 + 持久化配置文件 |

## 六层检查体系（`L0`–`L5`）

在发布或部署一套配置前，请针对实际使用的引擎构建版本、自动化客户端和代理，完整执行以下六层检查：

| 层级 | 示例检测目标 | 通过标准 |
|---|---|---|
| **L0 传输层** | TrackMe、IP/WebRTC 泄漏检测页、请求头回显 | 仅可见代理出口 IP；JA4 与 HTTP/2 匹配对应 Chromium 构建；argv 中无代理凭据 |
| **L1 身份层** | 本地探针、Sannysoft、Intoli、UA-CH 检查 | UA、Client Hints、平台、GPU、字体、屏幕和语言区域之间无矛盾 |
| **L2 指纹层** | CreepJS、FingerprintJS、BrowserScan、Pixelscan、IPhey | 无无头模式或 `lie` 伪造标记；页面刷新后指纹保持稳定 |
| **L3 自动化层** | rebrowser、deviceandbrowserinfo、botd、CDP 命令审计 | 无 `Runtime.enable`、初始化脚本、binding 或 `navigator.webdriver` 泄漏 |
| **L4 行为层** | 输入保真度探针、humanize 轨迹记录、真实挑战冒烟测试 | 事件具备 `isTrusted: true`、顺序与时序自然、指针曲线与滚动真实 |
| **L5 稳定性层** | 重复启动、Worker、同源/跨源 iframe、跨 SDK 一致性 | 相同 `seed` 在所有上下文中复现完全一致的指纹 |

## 如何在本地复现

```bash
# 本地基准测试（65 项硬探针 + seed 敏感性校验）
node checks/benchmark/run.mjs --headless --runs 5

# 完整检查：本地探针 + 快速外部检测器集合（L0/L1/L2/L3/L5）
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# 查看所有已保存报告的评分汇总
node checks/benchmark/score.mjs checks/results/
```

- **`--external` 预设：** `fast`（`tls`、`ipleak`、`intoli`、`creepjs`、`fingerprintjs`、`browserscan`、`rebrowser`）、`core`（增加 `sannysoft`、`pixelscan`、`iphey`）、`all`（全部 11 个外部检测器）。
- **评分体系（0–100）：** 任何严重违规（`L0-02`、`L1-01`、`L3-01`、`L5-01`、`L5-02` 或直接泄漏）都会将总分硬上限锁定在 `49 (F)`。默认发布及格线为 `85`，任何稳定性下降或检测目标状态降级都会作为回归问题阻断发布。

完整的 CLI 参数说明、JSON 报告格式、手动探针服务器（`serve.py`）、离线比对工具（`compare.py`）与自测套件请参阅 [`checks/README.md`](../../checks/README.md)；完整探针目录请参阅 [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md)；完整检查方法请参阅 [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md)。
