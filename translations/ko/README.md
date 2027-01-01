<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="라이선스"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="릴리스"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="GitHub 스타"></a>
</p>

<p align="center">
<a href="#설치"><strong>설치</strong></a> ·
<a href="#빠른-시작">빠른 시작</a> ·
<a href="#검증-및-벤치마크">검증</a> ·
<a href="#비교">비교</a> ·
<a href="#sdk-및-생태계">SDK 및 문서</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>언어:</strong>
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
<a href="README.md"><strong>한국어</strong></a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">C++ 소스 수준의 핑거프린트 제어와 네이티브 입력 시뮬레이션을 갖춘 완전 오픈 소스 스텔스 Chromium</h3>

<table><tr><td>
실행 플래그 묶음이나 페이지 위에 덮어씌우는 JavaScript 인젝션이 아닙니다. C++ 소스 코드에 핑거프린트 패치를 컴파일하고 브라우저 프로세스 내부에서 자연스러운 입력을 실행하는 완전 오픈 소스 Chromium 브라우저(<code>AGPL-3.0-only</code>)입니다. 로컬 CDP를 통해 공식 Playwright 및 Puppeteer의 실행부를 바로 대체할 수 있으며, 라이선스 키, 계정, 세션 제한이 전혀 없습니다.
</td></tr></table>

- **완전 오픈 소스 (`AGPL-3.0-only`)** — 엔진 소스, 네이티브 입력 시뮬레이션, SDK가 모두 완전 공개되어 있으며 회원 가입, 라이선스 키, 세션 제한이 없습니다(클로즈드 소스 제품용 [상용 라이선스](../../COMMERCIAL-LICENSE.md) 선택 가능).
- **소스 수준 Chromium 패치** — 캔버스, WebGL, WebGPU, 오디오, 폰트, GPU, 화면, CSS 미디어 쿼리, STUN 유출 없는 WebRTC, TLS ClientHello, 시간대, 로케일 및 자동화 신호 제거(`navigator.webdriver`, `Runtime.enable`, 헤드리스 마커).
- **네이티브 자연스러운 입력 (`humanize=True`)** — 포인터 궤적, 조준 클릭, 오타 자체 수정이 포함된 타이핑 리듬, 스크롤 물리가 Chromium 내부에서 실행됩니다. SDK는 프록시 래퍼 없이 순수한 네이티브 `Browser`를 반환합니다.
- **자동 설치 및 검증** — 첫 실행 시 SDK가 [GitHub Releases](https://github.com/ombralabs/ombra/releases)에서 호환 빌드를 다운로드하고 Ed25519 서명과 SHA-256 체크섬을 검증합니다.
- **영구 프로필 및 안전한 프록시 릴레이** — 이름 지정 프로필은 프로세스 간 잠금으로 쿠키, 스토리지, `seed`를 유지하며, 인증이 필요한 HTTP/HTTPS/SOCKS5 프록시는 로컬 루프백 릴레이를 거쳐 자격 증명이 CLI 인자에 노출되지 않습니다.

## 설치

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# 선택 사항: 프록시 출구 기준 시간대 및 로케일 자동 감지 (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# 또는 Puppeteer와 함께 사용 (Puppeteer 25+는 Node.js 22.12+ 필요):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# GitHub Packages (NuGet)에서 배포 — 소스 설정은 sdks/dotnet/README.md 참고
dotnet add package Ombra --version 0.3.0
```

`playwright install chromium`을 실행할 필요가 없습니다. Playwright에서의 마이그레이션은 단 두 줄로 끝납니다:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## 빠른 시작

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright 또는 Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // 또는 "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**안티봇 보호가 적용된 사이트의 경우** (영구 프로필 + 주거용 프록시 + 네이티브 `humanize`):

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

핑거프린트 옵션, 프리셋, Docker, AI 에이전트 연동은 [구성 및 Humanize](../../docs/configuration.md)에서, Linux 및 컨테이너 환경 팁은 [문제 해결](../../docs/troubleshooting.md)에서 확인하세요.

## 검증 및 벤치마크

Ombra는 전송(`L0`), 신원(`L1`), 핑거프린트 탐지기(`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), CDP 및 자동화 유출(`L3`: rebrowser, deviceandbrowserinfo), 행동(`L4`), 재실행 및 컨텍스트 간 안정성(`L5`)을 다루는 재현 가능한 검증 스위트를 제공합니다:

| 모드 | 범위 | 점수 | 등급 | `L0` | `L1` | `L2` | `L3` | `L5` | 커버리지 | 판정 | 보고서 |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | 전체 (`fast` 외부 검사) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | 전체 (`fast` 외부 검사) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

로컬 실행: `node checks/benchmark/run.mjs --headless --runs 5` (외부 대상 포함 시 `--external fast` 추가). 실제 환경의 결과는 항상 출구 IP 평판, 지역, 프로필 이력 및 실행 설정에 따라 달라집니다.

→ **[전체 검증 문서: 처리 탐지 표면, 6단계 점검 계층, 실행 방법, 점수 체계 및 회귀 게이트 (`CHECKS.md`)](CHECKS.md)** · [상세 벤치마크 레퍼런스 (`checks/README.md`, 영문)](../../checks/README.md)

## 비교

| 기능 | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| 브라우저 엔진 | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| 오픈 소스 (엔진 + SDK) | 지원 (`Apache-2.0`) | 지원 (`MIT`) | 지원 (`Apache-2.0`) | 지원 (`MPL-2.0`) | MIT SDK, 바이너리 비공개 | **지원 (`AGPL-3.0-only` + 상용)** |
| 계정 / 키 / 세션 제한 | 없음 | 없음 | 없음 | 없음 | 라이선스 확인 / 등급 제한 | **없음** |
| 수정 수준 | 없음 | 페이지 내 JS 인젝션 | CDP / 클라이언트 패치 | C++ 소스 (Firefox) | C++ 소스 (Chromium) | **C++ 소스 (Chromium)** |
| 자동화 API | Playwright | Playwright | 패치된 Playwright | Playwright (Firefox) | Playwright / Puppeteer | **공식 Playwright 및 Puppeteer** |
| 일관된 핑거프린트 `seed` | 미지원 | 미지원 | 미지원 | 지원 | 지원 | **지원 (프로필 및 eTLD+1별)** |
| 브라우저 내 네이티브 `humanize` | 미지원 | 미지원 | 미지원 | 커서 헬퍼 | 클라이언트 래퍼 | **브라우저 프로세스 내장** |
| `Runtime.enable` / CDP 유출 억제 | 미지원 | 미지원 | 지원 | 해당 없음 (Firefox) | 지원 | **엔진 패치 + SDK 불변 규칙** |
| CLI 유출 없는 인증 프록시 | 미지원 | 미지원 | 미지원 | 미지원 | 부분 지원 | **로컬 루프백 릴레이** |
| 오프라인 GUI 프로필 관리자 | 미지원 | 미지원 | 미지원 | 미지원 | 미지원 | **Ombra Desktop (macOS, Linux, Windows)** |
| Playwright에서 마이그레이션 | — | 임포트 변경 | 클라이언트 교체 | 엔진 변경 | 임포트 변경 | **임포트와 `launch()` 교체** |

## 동작 방식

```mermaid
flowchart LR
    Script["사용자 스크립트<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP 브리지"]
    Relay["로컬 프록시 릴레이<br/>인증 필요 시 사용"]
    Engine["Ombra Chromium<br/>C++ 패치 엔진"]
    Client["네이티브 클라이언트<br/>Playwright · Puppeteer"]
    Profile[("프로필<br/>seed · 쿠키 · 스토리지")]

    Script -->|"launch()"| SDK
    SDK -->|"검증 후 실행"| Engine
    SDK -.->|"프록시 인증"| Relay
    Relay -.-> Engine
    SDK -->|"CDP 연결"| Client
    Script -->|"페이지 API"| Client
    Client -->|"루프백 CDP"| Engine
    Engine --> Profile
```

`launch()`를 호출하면 SDK가 엔진을 검증(Ed25519 + SHA-256)하고 프로필 디렉터리를 잠근 뒤, 인증 프록시가 지정된 경우 인메모리 루프백 릴레이를 실행합니다. 이어서 `127.0.0.1`에만 바인딩된 Ombra Chromium을 시작하고 init 스크립트 없음, `Runtime.enable` 호출 없음, `Emulation.*` 오버라이드 없음 상태로 공식 Playwright 또는 Puppeteer 클라이언트를 연결합니다. 실행 이후에는 스크립트가 Chromium과 직접 통신합니다.

불변 규칙과 수명 주기 상세 내용은 [아키텍처](../../docs/architecture.md)와 [SDK 계약 (`v0.2`)](../../docs/sdk-contract.md)을 참고하세요.

## SDK 및 생태계

| 구성 요소 | 상태 | 문서 및 패키지 |
|---|---|---|
| **Python SDK** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium 엔진** | macOS ARM64 / Linux x64 / Windows x64 | SDK 자동 다운로드 · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | 오프라인 GUI 프로필 관리자 (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [설치 프로그램](https://github.com/ombralabs/manager/releases) |

### 문서

- **[검증 및 벤치마크 (`CHECKS.md`)](CHECKS.md)** — 처리 탐지 표면, 6단계 검증, 결과 및 CLI 러너 ([영문 전체 문서](../../checks/README.md))
- **[구성 및 Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — 입력 시뮬레이션 프리셋, 핑거프린트 필드, 엔진 플래그, Linux 폰트, Docker, AI 에이전트
- **[문제 해결 (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — `Xvfb` 및 헤드리스 차단, 프로필, 채널 고정, macOS Gatekeeper, 동기 Python 대기
- **[전체 문서 (`docs/README.md`)](../../docs/README.md)** — 아키텍처, SDK 계약, [스텔스 점검 방법론](../../docs/stealth-checkup.md), 버전 관리 및 [SDK 목록 (`sdks/README.md`)](../../sdks/README.md)

## 자주 묻는 질문

- **Playwright의 포크(fork)인가요?** 아니요 — SDK는 로컬 CDP를 통해 공식 Playwright 또는 Puppeteer를 Ombra Chromium에 연결하므로 모든 로케이터, 대기 메서드, 타입이 표준 그대로 유지됩니다.
- **Ombra는 무료인가요? 라이선스 키가 필요한가요?** 네 — Ombra는 [`AGPL-3.0-only`](../../LICENSE) 완전 오픈 소스이며 계정, 라이선스 키, 세션 제한이 없습니다. 클로즈드 소스 제품에는 [상용 라이선스](../../COMMERCIAL-LICENSE.md)(`admin@ombrabrowser.dev`)를 이용할 수 있습니다.
- **Ombra Desktop이 꼭 필요한가요?** 아니요 — SDK가 엔진을 직접 실행하므로 스크립트, 컨테이너, CI에 적합합니다. [Ombra Desktop](https://github.com/ombralabs/manager)은 선택적 오프라인 GUI 관리자입니다.
- **Ombra가 모든 봇 검사 통과를 보장하나요?** 아니요 — 탐지는 IP 평판, 지역, 프로필 이력, 대상 사이트 구성에 따라 달라집니다. [검증 문서](CHECKS.md)를 사용해 현재 구성을 객관적으로 측정하세요.
- **Ombra는 어떤 용도로 만들어졌나요?** 인가된 자동화, QA 테스트, 모니터링, 연구 및 격리된 프로필 관리를 위한 도구입니다. 무단 접근과 악용은 지원하지 않습니다.

## 보안, 기여 및 라이선스

- **보안:** Ed25519 + SHA-256 바이너리 검증, 루프백 전용 CDP(`127.0.0.1`), 인메모리 프록시 자격 증명 격리, 텔레메트리 없음. 취약점은 [SECURITY.md](../../SECURITY.md)를 통해 비공개로 제보해 주세요.
- **기여하기:** [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md), [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md)를 참고하세요. 로컬 변경 사항은 `python3 tools/check_repo.py`로 검증할 수 있습니다.
- **라이선스:** [`AGPL-3.0-only`](../../LICENSE)와 선택적 [상용 라이선스](../../COMMERCIAL-LICENSE.md)의 이중 라이선스입니다. 서드파티 고지는 [NOTICE](../../NOTICE)를 참고하세요.

## 링크

[웹사이트](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [릴리스](https://github.com/ombralabs/ombra/releases) · [변경 이력](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
