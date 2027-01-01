# Ombra 검증 및 체크업

[← README로 돌아가기 (한국어)](README.md) · [상세 벤치마크 레퍼런스 (`checks/README.md`, EN)](../../checks/README.md) · [스텔스 점검 방법론 (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>언어:</strong>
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
<a href="../zh-Hant/CHECKS.md">繁體中文</a> ·
<a href="../ja/CHECKS.md">日本語</a> ·
<a href="CHECKS.md"><strong>한국어</strong></a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Ombra는 근거 없는 "100% 탐지 불가"를 약속하는 대신, 기록된 조건 아래 재현 가능한 검증 절차에 기반합니다. [`checks/`](../../checks/README.md) 디렉터리는 [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md)의 방법론을 자동화하고 검증 가능한 릴리스 JSON 보고서를 보관합니다.

> 실제 사이트에서의 결과는 항상 출구 IP 평판, 지역, 프로필 이력, 탐지기 버전 및 실행 구성에 따라 달라집니다.

## 현재 벤치마크 결과

| 모드 | 범위 | 점수 | 등급 | `L0` | `L1` | `L2` | `L3` | `L5` | 커버리지 | 판정 | 보고서 |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | 전체 (`fast` 외부 검사) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | 전체 (`fast` 외부 검사) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## 엔진과 SDK가 처리하는 탐지 표면

| 표면 / 신호 | 기본 Playwright | Ombra | 구현 방식 |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ 엔진 패치 |
| `window.chrome` | 헤드리스에서 누락 | 전체 객체 제공 | 일반 Chrome과 일치 |
| `navigator.plugins` | 헤드리스에서 `0` | 일관된 플러그인 세트 | 엔진 수준 |
| User-Agent 및 Client Hints | `HeadlessChrome`, 브랜드 불일치 | `Google Chrome` + 정합된 `Sec-CH-UA*` | C++ UA 및 UA-CH 패치 |
| CDP 흔적 (`Runtime.enable`, `UtilityScript`) | 탐지기에 플래그됨 | 엔진에서 억제, SDK는 `Runtime.enable` 미호출 | 엔진 패치 + 불변 규칙 `SI-01` |
| WebRTC IP 유출 | 로컬/호스트 IP 노출 | 실제 STUN 전송 없이 출구 IP 보고 | 엔진 WebRTC 패치 (`--webrtc-ip`) |
| TLS 및 HTTP/2 | 환경에 따라 상이 | Chromium 네트워크 스택 + `chrome-<major>` ClientHello 프로필 | 엔진 TLS 페르소나 패치 |
| WebGL 및 WebGPU | 소프트웨어 렌더러 / GPU 불일치 | 통합 WebGL/WebGPU 한계값 및 확장 테이블 | 엔진 GPU 패치 |
| 폰트, 로케일 및 시간대 | 호스트 값 노출, `Intl` 불일치 | 일관된 폰트 테이블, ICU 로케일 및 시간대 | 엔진 폰트 및 ICU 패치 |
| 입력 시뮬레이션 | 커서 순간 이동, 즉시 `fill()` | 네이티브 곡선, 타이핑 리듬, 스크롤 물리 | 브라우저 프로세스 내 네이티브 `humanize` |
| 핑거프린트 안정성 | 매번 변경되거나 호스트 유출 | 재시작 및 프레임 간 `seed`별 결정적 재현 | `seed` 엔진 + 영구 프로필 |

## 6단계 점검 계층 (`L0`–`L5`)

구성을 배포하거나 릴리스하기 전에, 실제 사용할 엔진 빌드, 자동화 클라이언트, 프록시 조합에 대해 6개 점검 계층을 모두 실행하세요:

| 계층 | 점검 대상 예시 | 통과 기준 |
|---|---|---|
| **L0 전송(Transport)** | TrackMe, IP/WebRTC 유출 테스트 페이지, 헤더 에코 | 프록시 출구 IP만 노출, JA4 및 HTTP/2가 Chromium 빌드와 일치, argv에 프록시 자격 증명 미노출 |
| **L1 신원(Identity)** | 로컬 프로브, Sannysoft, Intoli, UA-CH 점검 | UA, Client Hints, 플랫폼, GPU, 폰트, 화면, 로케일 간 모순 없음 |
| **L2 핑거프린트(Fingerprint)** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | 헤드리스 또는 `lie` 마커 없음, 새로고침 간 핑거프린트 일관 유지 |
| **L3 자동화(Automation)** | rebrowser, deviceandbrowserinfo, botd, CDP 명령 감사 | `Runtime.enable`, 초기화 스크립트, 바인딩, `navigator.webdriver` 유출 없음 |
| **L4 행동(Behavior)** | 입력 충실도 프로브, humanize 트레이스, 실제 챌린지 스모크 | `isTrusted: true` 이벤트, 자연스러운 순서와 타이밍, 현실적인 포인터 곡선 및 스크롤 |
| **L5 안정성(Stability)** | 반복 실행, 워커, 동일/교차 출처 iframe, SDK 간 패리티 | 동일한 `seed`가 모든 컨텍스트에서 동일한 핑거프린트를 재현 |

## 로컬에서 재현하는 방법

```bash
# 로컬 벤치마크 (65개 하드 프로브 + seed 민감도 검사)
node checks/benchmark/run.mjs --headless --runs 5

# 전체 점검: 로컬 프로브 + 고속 외부 검사 스위트 (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# 저장된 모든 보고서의 점수 요약 보기
node checks/benchmark/score.mjs checks/results/
```

- **`--external` 프리셋:** `fast`(`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core`(`sannysoft`, `pixelscan`, `iphey` 추가), `all`(외부 검사기 11종 전체).
- **점수 체계 (0–100):** 치명적 실패(`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` 또는 직접 유출)가 하나라도 있으면 총점이 `49 (F)`로 상한 제한됩니다. 기본 릴리스 하한선은 `85`이며, 안정성이나 대상 상태가 하락하면 회귀(regression)로 간주해 릴리스를 차단합니다.

전체 CLI 옵션, JSON 보고서 형식, 수동 프로브(`serve.py`), 오프라인 비교(`compare.py`) 및 단위 테스트는 [`checks/README.md`](../../checks/README.md)에서, 전체 프로브 카탈로그는 [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md)에서, 점검 방법론은 [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md)에서 확인할 수 있습니다.
