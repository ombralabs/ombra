<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="https://www.npmjs.com/package/@ombralabs/mcp"><img src="https://img.shields.io/npm/v/@ombralabs/mcp?label=MCP" alt="MCP"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Giấy phép"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Bản phát hành"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Số sao"></a>
</p>

<p align="center">
<a href="#cài-đặt"><strong>Cài đặt</strong></a> ·
<a href="#bắt-đầu-nhanh">Bắt đầu nhanh</a> ·
<a href="#kiểm-tra-và-đánh-giá-hiệu-năng">Kiểm tra</a> ·
<a href="#so-sánh">So sánh</a> ·
<a href="#sdk-và-hệ-sinh-thái">SDK &amp; Tài liệu</a> ·
<a href="https://github.com/ombralabs/ombra-mcp">MCP</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Ngôn ngữ:</strong>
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
<a href="README.md"><strong>Tiếng Việt</strong></a> ·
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

<h3 align="center">Chromium ẩn danh mã nguồn mở hoàn toàn với cơ chế kiểm soát fingerprint cấp mã nguồn C++ và mô phỏng thao tác người dùng gốc.</h3>

<table><tr><td>
Không phải tập hợp cờ khởi chạy và cũng không phải chèn JavaScript lên trên trang web. Đây là một trình duyệt Chromium mã nguồn mở hoàn toàn (<code>AGPL-3.0-only</code>) với các bản vá fingerprint được biên dịch trực tiếp vào mã nguồn C++ và bộ mô phỏng thao tác chạy bên trong tiến trình trình duyệt. Thay thế trực tiếp lệnh khởi chạy cho Playwright và Puppeteer chính thức qua CDP cục bộ — không cần khóa bản quyền, không cần tài khoản, không giới hạn phiên chạy.
</td></tr></table>

<p align="center">
<img src="../../assets/demo.gif" width="820" alt="Ombra — live Playwright drop-in with native humanized input and L0-L5 stealth verification">
</p>

- **Mã nguồn mở hoàn toàn (`AGPL-3.0-only`)** — mã nguồn engine, bộ mô phỏng thao tác gốc và các SDK đều mở hoàn toàn, không yêu cầu đăng ký, khóa bản quyền hay giới hạn phiên (có tùy chọn [Giấy phép Thương mại](../../COMMERCIAL-LICENSE.md) cho sản phẩm mã nguồn đóng).
- **Bản vá Chromium cấp mã nguồn** — kiểm soát canvas, WebGL, WebGPU, âm thanh, phông chữ, GPU, màn hình, truy vấn phương tiện CSS, WebRTC không rò rỉ STUN, TLS ClientHello, múi giờ, ngôn ngữ vùng và loại bỏ các dấu hiệu tự động hóa (`navigator.webdriver`, `Runtime.enable`, dấu hiệu headless).
- **Mô phỏng thao tác người dùng gốc (`humanize=True`)** — quỹ đạo con trỏ, cú nhấp có căn điểm, nhịp gõ phím kèm tự sửa lỗi chính tả và vật lý cuộn trang chạy trực tiếp trong Chromium. SDK trả về đối tượng `Browser` gốc thuần túy, không qua lớp bọc proxy.
- **Tự động cài đặt và xác minh** — ở lần khởi chạy đầu tiên, SDK tự tải bản dựng tương thích từ [GitHub Releases](https://github.com/ombralabs/ombra/releases) và xác minh chữ ký Ed25519 cùng mã kiểm tra SHA-256.
- **Hồ sơ bền vững và bộ chuyển tiếp proxy an toàn** — hồ sơ có tên lưu giữ cookie, bộ nhớ và `seed` với cơ chế khóa liên tiến trình; các proxy HTTP/HTTPS/SOCKS5 có xác thực chạy qua bộ chuyển tiếp loopback cục bộ để thông tin đăng nhập không bao giờ xuất hiện trong tham số CLI.

## Cài đặt

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Tùy chọn: tự động nhận diện múi giờ/ngôn ngữ vùng từ đầu ra proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Hoặc với Puppeteer (Puppeteer 25+ yêu cầu Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Lưu trữ trên GitHub Packages (NuGet) — xem cách cấu hình nguồn tại sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

**Docker (`linux/amd64`):**

```bash
docker run --rm --ipc=host ombralabs/ombra
```

Bạn không cần chạy `playwright install chromium`. Chuyển đổi từ Playwright chỉ mất hai dòng:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Bắt đầu nhanh

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright hoặc Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // hoặc "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Đối với các trang web có lớp bảo vệ chống bot** (hồ sơ bền vững + proxy dân cư + `humanize` gốc):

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

Xem [Cấu hình & Humanize](../../docs/configuration.md) để biết các tùy chọn fingerprint, cấu hình sẵn, Docker và tích hợp tác nhân AI, hoặc [Xử lý sự cố](../../docs/troubleshooting.md) cho các mẹo trên Linux và container.

## Kiểm tra và đánh giá hiệu năng

Ombra đi kèm bộ kiểm chứng có thể tái lập, bao phủ lớp truyền tải (`L0`), danh tính (`L1`), các bộ phát hiện fingerprint (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), rò rỉ CDP/tự động hóa (`L3`: rebrowser, deviceandbrowserinfo), hành vi (`L4`) và độ ổn định xuyên suốt các lần khởi chạy lẫn ngữ cảnh (`L5`):

<p align="center">
<img src="../../assets/demo-turnstile.gif" width="820" alt="Ombra — live headed Chromium verification demo with humanize=True">
</p>

| Chế độ | Phạm vi | Điểm | Hạng | `L0` | `L1` | `L2` | `L3` | `L5` | Độ phủ | Kết luận | Báo cáo |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | đầy đủ (`fast` bên ngoài) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | đầy đủ (`fast` bên ngoài) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Chạy cục bộ: `node checks/benchmark/run.mjs --headless --runs 5` (thêm `--external fast` để chạy các mục tiêu bên ngoài). Kết quả thực tế luôn phụ thuộc vào độ uy tín của IP đầu ra, khu vực, lịch sử hồ sơ và thiết lập khởi chạy.

→ **[Tài liệu kiểm tra đầy đủ: các bề mặt được xử lý, quy trình kiểm tra 6 lớp, cách chạy và hệ thống chấm điểm (`CHECKS.md`)](CHECKS.md)** · [Tài liệu tham chiếu chi tiết (`checks/README.md`, tiếng Anh)](../../checks/README.md)

## So sánh

| | **Ombra** | CloakBrowser | Camoufox | Patchright | playwright-stealth |
|---|:---:|:---:|:---:|:---:|:---:|
| **Nhân trình duyệt** | **Chromium** | Chromium | Firefox | Chromium | Chromium |
| **Vá mã nguồn C++** | ✅ | ✅ | ✅ | ❌ CDP | ❌ JS |
| **100% mã nguồn mở** | ✅ AGPL | ❌ Đóng | ✅ MPL | ✅ Apache | ✅ MIT |
| **Không khóa / giới hạn** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **Playwright & Puppeteer** | ✅ | ✅ | ⚠️ Firefox | ❌ Fork | ⚠️ Playwright |
| **Seed nhất quán** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Humanize tích hợp** | ✅ Tích hợp | ⚠️ Wrapper | ⚠️ Helper | ❌ | ❌ |
| **Relay proxy auth** | ✅ | ⚠️ Một phần | ❌ | ❌ | ❌ |
| **Trình quản lý GUI** | ✅ | ✅ | ❌ | ❌ | ❌ |

## SDK và hệ sinh thái

| Thành phần | Trạng thái | Tài liệu & gói phát hành |
|---|---|---|
| **SDK Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Engine Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | SDK tự động tải · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Trình quản lý hồ sơ GUI ngoại tuyến (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Bộ cài đặt](https://github.com/ombralabs/manager/releases) |
| **Ombra MCP** | Máy chủ MCP cho tác nhân AI (`AGPL-3.0-only`) | [`ombralabs/ombra-mcp`](https://github.com/ombralabs/ombra-mcp) · [npm (`@ombralabs/mcp`)](https://www.npmjs.com/package/@ombralabs/mcp) |

### Tài liệu

- **[Kiểm tra & Đánh giá (`CHECKS.md`)](CHECKS.md)** — các bề mặt fingerprint được xử lý, quy trình kiểm chứng 6 lớp, kết quả và trình chạy CLI ([bản đầy đủ tiếng Anh](../../checks/README.md))
- **[Cấu hình & Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — cấu hình mô phỏng thao tác, các trường fingerprint, cờ engine, phông chữ Linux, Docker và tác nhân AI
- **[Xử lý sự cố (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — chặn `Xvfb`/headless, hồ sơ, ghim kênh phát hành, macOS Gatekeeper, chờ trong Python đồng bộ
- **[Toàn bộ tài liệu (`docs/README.md`)](../../docs/README.md)** — kiến trúc, hợp đồng SDK, [phương pháp kiểm tra stealth](../../docs/stealth-checkup.md), đánh phiên bản và [danh mục SDK (`sdks/README.md`)](../../sdks/README.md)

## Câu hỏi thường gặp

- **Đây có phải bản fork của Playwright không?** Không — SDK kết nối Playwright hoặc Puppeteer chính thức tới Ombra Chromium qua CDP cục bộ; mọi locator, lệnh chờ và kiểu dữ liệu đều giữ nguyên chuẩn.
- **Ombra có miễn phí và cần khóa bản quyền không?** Có, hoàn toàn miễn phí — Ombra là mã nguồn mở theo [`AGPL-3.0-only`](../../LICENSE), không cần tài khoản, khóa bản quyền hay giới hạn phiên. Có sẵn [Giấy phép Thương mại](../../COMMERCIAL-LICENSE.md) cho sản phẩm mã nguồn đóng (`admin@ombrabrowser.dev`).
- **Tôi có cần Ombra Desktop không?** Không — SDK tự khởi tạo engine trực tiếp (lý tưởng cho kịch bản, container và CI); [Ombra Desktop](https://github.com/ombralabs/manager) là trình quản lý GUI ngoại tuyến tùy chọn.
- **Ombra có đảm bảo vượt qua mọi bài kiểm tra bot không?** Không — khả năng phát hiện phụ thuộc vào uy tín IP, khu vực, lịch sử hồ sơ và cấu hình trang đích. Hãy dùng [bộ kiểm tra](CHECKS.md) để đo lường khách quan cấu hình của bạn.
- **Ombra được xây dựng cho mục đích gì?** Tự động hóa được ủy quyền, kiểm thử QA, giám sát, nghiên cứu và quản lý hồ sơ cô lập. Không hỗ trợ truy cập trái phép hay hành vi lạm dụng.

## Bảo mật, đóng góp và giấy phép

- **Bảo mật:** Xác minh tệp nhị phân Ed25519 + SHA-256, CDP chỉ chạy trên loopback (`127.0.0.1`), cô lập bí mật proxy trong bộ nhớ, không thu thập dữ liệu từ xa. Báo cáo lỗ hổng riêng tư qua [SECURITY.md](../../SECURITY.md).
- **Đóng góp:** Xem [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) và [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Kiểm tra thay đổi cục bộ bằng `python3 tools/check_repo.py`.
- **Giấy phép:** Cấp phép kép theo [`AGPL-3.0-only`](../../LICENSE) và [Giấy phép Thương mại](../../COMMERCIAL-LICENSE.md) tùy chọn. Xem [NOTICE](../../NOTICE) để biết thông báo bên thứ ba.

## Liên kết

[Trang web](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Docker Hub](https://hub.docker.com/r/ombralabs/ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Ombra MCP](https://github.com/ombralabs/ombra-mcp) · [Bản phát hành](https://github.com/ombralabs/ombra/releases) · [Nhật ký thay đổi](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
