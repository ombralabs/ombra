<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="https://www.npmjs.com/package/@ombralabs/mcp"><img src="https://img.shields.io/npm/v/@ombralabs/mcp?label=MCP" alt="MCP"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Ліцензія"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Реліз"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Зірки"></a>
</p>

<p align="center">
<a href="#встановлення"><strong>Встановлення</strong></a> ·
<a href="#швидкий-старт">Швидкий старт</a> ·
<a href="#перевірки-та-бенчмарки">Перевірки</a> ·
<a href="#порівняння">Порівняння</a> ·
<a href="#sdk-та-екосистема">SDK і документація</a> ·
<a href="https://github.com/ombralabs/ombra-mcp">MCP</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Мови:</strong>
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
<a href="README.md"><strong>Українська</strong></a> ·
<a href="../vi/README.md">Tiếng Việt</a> ·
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

<h3 align="center">Повністю відкритий stealth Chromium із контролем відбитка на рівні вихідного коду C++ та нативною імітацією людського введення.</h3>

<table><tr><td>
Не набір прапорців запуску і не ін'єкція JavaScript поверх сторінки. Справжній, повністю відкритий браузер Chromium (<code>AGPL-3.0-only</code>) із патчами відбитка, скомпільованими у вихідний код C++, та імітацією введення всередині процесу браузера. Пряма заміна запуску для офіційних Playwright і Puppeteer через локальний CDP — без ліцензійних ключів, облікових записів та обмежень сесій.
</td></tr></table>

<p align="center">
<img src="../../assets/demo.gif" width="820" alt="Ombra — live Playwright drop-in with native humanized input and L0-L5 stealth verification">
</p>

- **Повністю відкритий код (`AGPL-3.0-only`)** — вихідний код рушія, нативна імітація введення та SDK повністю відкриті без реєстрації, ліцензійних ключів чи лімітів сесій (для закритих продуктів доступна опційна [комерційна ліцензія](../../COMMERCIAL-LICENSE.md)).
- **Патчі Chromium на рівні вихідного коду** — canvas, WebGL, WebGPU, аудіо, шрифти, GPU, екран, медіазапити CSS, WebRTC без витоків STUN, TLS ClientHello, часовий пояс, локаль і видалення сигналів автоматизації (`navigator.webdriver`, `Runtime.enable`, маркери headless).
- **Нативна імітація людського введення (`humanize=True`)** — траєкторії курсора, прицільні кліки, ритм набору тексту із самовиправленням і фізика прокручування працюють усередині Chromium. SDK повертає звичайний нативний `Browser` без проксі-обгорток.
- **Автоматичне встановлення та перевірка** — під час першого запуску SDK завантажує сумісну збірку з [GitHub Releases](https://github.com/ombralabs/ombra/releases) і перевіряє її підпис Ed25519 та контрольну суму SHA-256.
- **Постійні профілі та безпечний проксі-ретранслятор** — іменовані профілі зберігають cookies, сховище й `seed` із міжпроцесним блокуванням; проксі з автентифікацією HTTP/HTTPS/SOCKS5 працюють через локальний loopback-ретранслятор, тож облікові дані ніколи не потрапляють в аргументи CLI.

## Встановлення

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Необов'язково: автовизначення часового поясу/локалі за вихідним вузлом проксі (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Або з Puppeteer (Puppeteer 25+ потребує Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Публікується в GitHub Packages (NuGet) — налаштування джерела див. у sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

**Docker (`linux/amd64`):**

```bash
docker run --rm --ipc=host ombralabs/ombra
```

Запускати `playwright install chromium` не потрібно. Міграція з Playwright займає два рядки:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Швидкий старт

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright або Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // або "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Для сайтів з антибот-захистом** (постійний профіль + резидентський проксі + нативний `humanize`):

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

Докладніше про параметри відбитка, пресети `humanize`, Docker та інтеграції з AI-агентами — у [посібнику з конфігурації](../../docs/configuration.md), а поради щодо Linux і контейнерів — в [усуненні проблем](../../docs/troubleshooting.md).

## Перевірки та бенчмарки

Ombra постачається з відтворюваним набором перевірок, що охоплює транспорт (`L0`), ідентичність (`L1`), детектори відбитка (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), витоки CDP/автоматизації (`L3`: rebrowser, deviceandbrowserinfo), поведінку (`L4`) та стабільність між запусками й контекстами (`L5`):

<p align="center">
<img src="../../assets/demo-turnstile.gif" width="820" alt="Ombra — live headed Chromium verification demo with humanize=True">
</p>

| Режим | Набір | Бал | Оцінка | `L0` | `L1` | `L2` | `L3` | `L5` | Покриття | Вердикт | Звіт |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | повний (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | повний (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Запуск локально: `node checks/benchmark/run.mjs --headless --runs 5` (додайте `--external fast` для зовнішніх цілей). Реальні результати завжди залежать від репутації вихідної IP-адреси, регіону, історії профілю та параметрів запуску.

→ **[Повна документація з перевірок: охоплені поверхні, 6 рівнів методики, запуск і система оцінювання (`CHECKS.md`)](CHECKS.md)** · [Детальний довідник бенчмарка (`checks/README.md`, EN)](../../checks/README.md)

## Порівняння

| | **Ombra** | CloakBrowser | Camoufox | Patchright | playwright-stealth |
|---|:---:|:---:|:---:|:---:|:---:|
| **Рушій** | **Chromium** | Chromium | Firefox | Chromium | Chromium |
| **Патчі в C++** | ✅ | ✅ | ✅ | ❌ CDP | ❌ JS |
| **100% відкритий код** | ✅ AGPL | ❌ Закритий | ✅ MPL | ✅ Apache | ✅ MIT |
| **Без ключів і лімітів** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **Playwright і Puppeteer** | ✅ | ✅ | ⚠️ Firefox | ❌ Форк | ⚠️ Playwright |
| **Узгоджений seed** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Нативний humanize** | ✅ У рушії | ⚠️ Обгортка | ⚠️ Хелпер | ❌ | ❌ |
| **Проксі-ретранслятор** | ✅ | ⚠️ Частково | ❌ | ❌ | ❌ |
| **GUI-менеджер профілів** | ✅ | ✅ | ❌ | ❌ | ❌ |

## SDK та екосистема

| Компонент | Стан | Документація та пакети |
|---|---|---|
| **Python SDK** | Альфа `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Альфа `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Альфа `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Рушій Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Автозавантаження через SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Офлайн-менеджер профілів GUI (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Інсталятори](https://github.com/ombralabs/manager/releases) |
| **Ombra MCP** | MCP-сервер для AI-агентів (`AGPL-3.0-only`) | [`ombralabs/ombra-mcp`](https://github.com/ombralabs/ombra-mcp) · [npm (`@ombralabs/mcp`)](https://www.npmjs.com/package/@ombralabs/mcp) |

### Документація

- **[Перевірки та бенчмарки (`CHECKS.md`)](CHECKS.md)** — охоплені поверхні відбитка, 6-рівнева верифікація, результати та запуск через CLI ([повна версія EN](../../checks/README.md))
- **[Конфігурація та Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — пресети імітації введення, поля відбитка, прапорці рушія, шрифти Linux, Docker і AI-агенти
- **[Усунення проблем (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — блокування Xvfb/headless, профілі, закріплення каналів, macOS Gatekeeper, очікування в синхронному Python
- **[Уся документація (`docs/README.md`)](../../docs/README.md)** — архітектура, контракт SDK, [методика перевірки непомітності](../../docs/stealth-checkup.md), версіонування та [індекс SDK (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Чи є це форком Playwright?** Ні — SDK підключає офіційний Playwright або Puppeteer до Ombra Chromium через локальний CDP; усі локатори, очікування й типи залишаються стандартними.
- **Чи безкоштовний Ombra і чи потрібен ліцензійний ключ?** Так — Ombra повністю відкритий за ліцензією [`AGPL-3.0-only`](../../LICENSE) без облікових записів, ліцензійних ключів і лімітів сесій. Для закритих продуктів доступна [комерційна ліцензія](../../COMMERCIAL-LICENSE.md) (`admin@ombrabrowser.dev`).
- **Чи потрібен Ombra Desktop?** Ні — SDK запускає рушій безпосередньо (ідеально для скриптів, контейнерів і CI); [Ombra Desktop](https://github.com/ombralabs/manager) — опційний офлайн-менеджер профілів із GUI.
- **Чи гарантує Ombra проходження будь-якої перевірки на ботів?** Ні — виявлення залежить від репутації IP, регіону, історії профілю та налаштувань сайту. Використовуйте [`CHECKS.md`](CHECKS.md), щоб об'єктивно оцінити свою конфігурацію.
- **Для чого створено Ombra?** Для авторизованої автоматизації, QA-тестування, моніторингу, досліджень та керування ізольованими профілями. Несанкціонований доступ і зловживання не підтримуються.

## Безпека, внесок і ліцензія

- **Безпека:** перевірка бінарників Ed25519 + SHA-256, CDP виключно на loopback (`127.0.0.1`), ізоляція секретів проксі в пам'яті, нуль телеметрії. Повідомляйте про вразливості конфіденційно через [SECURITY.md](../../SECURITY.md).
- **Внесок:** див. [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) і [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Перевіряйте зміни локально командою `python3 tools/check_repo.py`.
- **Ліцензія:** подвійне ліцензування за [`AGPL-3.0-only`](../../LICENSE) та опційною [комерційною ліцензією](../../COMMERCIAL-LICENSE.md). Повідомлення третіх сторін — у [NOTICE](../../NOTICE).

## Посилання

[Вебсайт](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Docker Hub](https://hub.docker.com/r/ombralabs/ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Ombra MCP](https://github.com/ombralabs/ombra-mcp) · [Релізи](https://github.com/ombralabs/ombra/releases) · [Історія змін](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
