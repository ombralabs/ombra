<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Лицензия"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Релиз"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Звёзды"></a>
</p>

<p align="center">
<a href="#установка"><strong>Установка</strong></a> ·
<a href="#быстрый-старт">Быстрый старт</a> ·
<a href="#проверки-и-бенчмарки">Проверки</a> ·
<a href="#сравнение">Сравнение</a> ·
<a href="#sdk-и-экосистема">SDK и документация</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Языки:</strong>
<a href="../../README.md">English</a> ·
<a href="README.md"><strong>Русский</strong></a> ·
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
<a href="../ko/README.md">한국어</a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Полностью открытый stealth Chromium с управлением отпечатком на уровне C++ и нативной имитацией ввода.</h3>

<table><tr><td>
Не набор флагов запуска и не JavaScript-инъекция поверх страницы. Настоящий полностью открытый браузер Chromium (<code>AGPL-3.0-only</code>) с патчами отпечатка на уровне исходного кода C++ и имитацией пользовательского ввода внутри процесса браузера. Прямая замена запуска для официальных Playwright и Puppeteer по локальному CDP — без лицензионных ключей, аккаунтов и лимитов сессий.
</td></tr></table>

- **Полностью открытый код (`AGPL-3.0-only`)** — исходный код движка, нативная имитация ввода и SDK полностью открыты без регистрации, ключей и лимитов сессий (для закрытых продуктов доступна [коммерческая лицензия](../../COMMERCIAL-LICENSE.md)).
- **Патчи на уровне исходного кода Chromium** — canvas, WebGL, WebGPU, аудио, шрифты, GPU, экран, CSS media queries, WebRTC без утечек STUN, TLS ClientHello, часовой пояс, локаль и удаление признаков автоматизации (`navigator.webdriver`, `Runtime.enable`, маркеры headless).
- **Нативная имитация ввода (`humanize=True`)** — траектории указателя, прицельные клики, ритм печати с исправлением опечаток и физика прокрутки работают внутри Chromium. SDK возвращает нативный `Browser` без прокси-обёрток.
- **Автоустановка и проверка подлинности** — при первом запуске SDK скачивает совместимую сборку из [GitHub Releases](https://github.com/ombralabs/ombra/releases) и проверяет подпись Ed25519 и контрольную сумму SHA-256.
- **Постоянные профили и безопасный прокси-ретранслятор** — именованные профили сохраняют cookies, хранилище и `seed` с кросс-процессной блокировкой; прокси с авторизацией (HTTP/HTTPS/SOCKS5) идут через локальный loopback-ретранслятор без утечки паролей в CLI.

## Установка

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Опционально: автоопределение часового пояса и локали по IP прокси (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Или с Puppeteer (Puppeteer 25+ требует Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Публикуется в GitHub Packages (NuGet) — настройка источника в sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

Выполнять `playwright install chromium` не нужно. Переход с Playwright занимает две строки:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Быстрый старт

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright или Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // или "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Для сайтов с антибот-защитой** (постоянный профиль + резидентный прокси + нативный `humanize`):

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

Подробные параметры отпечатка, пресеты `humanize`, Docker и интеграции с AI-агентами — в [руководстве по конфигурации](../../docs/configuration.md), типовые проблемы на Linux и в контейнерах — в [устранении неполадок](../../docs/troubleshooting.md).

## Проверки и бенчмарки

Ombra поставляется с воспроизводимым набором проверок по слоям транспорта (`L0`), идентичности (`L1`), детекторов отпечатка (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), утечек CDP/автоматизации (`L3`: rebrowser, deviceandbrowserinfo), поведения (`L4`) и стабильности между запусками и фреймами (`L5`):

| Режим | Набор | Балл | Оценка | `L0` | `L1` | `L2` | `L3` | `L5` | Покрытие | Вердикт | Отчёт |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | полный (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | полный (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Запуск локально: `node checks/benchmark/run.mjs --headless --runs 5` (добавьте `--external fast` для внешних детекторов). Итоговый результат на конкретном сайте всегда зависит от репутации выходного IP, региона, истории профиля и настроек запуска.

→ **[Полная документация по проверкам: покрытые поверхности, 6 слоёв методики, запуск и система оценок (`CHECKS.md`)](CHECKS.md)** · [Подробный справочник бенчмарка (`checks/README.md`, EN)](../../checks/README.md)

## Сравнение

| Характеристика | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Движок браузера | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Открытый код (движок + SDK) | Да (`Apache-2.0`) | Да (`MIT`) | Да (`Apache-2.0`) | Да (`MPL-2.0`) | MIT SDK, закрытый бинарник | **Да (`AGPL-3.0-only` + Commercial)** |
| Аккаунты / ключи / лимиты сессий | Нет | Нет | Нет | Нет | Проверка лицензии / лимиты | **Нет** |
| Уровень модификации | Нет | JS-инъекции на страницу | Патч CDP / клиента | Исходный код C++ (Firefox) | Исходный код C++ (Chromium) | **Исходный код C++ (Chromium)** |
| API автоматизации | Playwright | Playwright | Форк Playwright | Playwright (Firefox) | Playwright / Puppeteer | **Официальные Playwright и Puppeteer** |
| Согласованный `seed` отпечатка | Нет | Нет | Нет | Да | Да | **Да, на профиль и eTLD+1** |
| Нативный `humanize` в браузере | Нет | Нет | Нет | Хелпер курсора | Клиентская обёртка | **Встроен в процесс браузера** |
| Подавление `Runtime.enable` / CDP-утечек | Нет | Нет | Да | N/A (Firefox) | Да | **Патч движка + инварианты SDK** |
| Прокси с авторизацией без утечки в CLI | Нет | Нет | Нет | Нет | Частично | **Локальный loopback-ретранслятор** |
| Офлайн-менеджер профилей (GUI) | Нет | Нет | Нет | Нет | Нет | **Ombra Desktop (macOS, Linux, Windows)** |
| Миграция с Playwright | — | Замена импорта | Замена клиента | Смена движка | Замена импорта | **Замена импорта и `launch()`** |

## Как это работает

```mermaid
flowchart LR
    Script["Ваш скрипт<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP-мост"]
    Relay["Локальный ретранслятор<br/>если нужна авторизация прокси"]
    Engine["Ombra Chromium<br/>движок с C++-патчами"]
    Client["Нативный клиент<br/>Playwright · Puppeteer"]
    Profile[("Профиль<br/>seed · cookies · storage")]

    Script -->|"launch()"| SDK
    SDK -->|"проверка + запуск"| Engine
    SDK -.->|"авторизация прокси"| Relay
    Relay -.-> Engine
    SDK -->|"подключение по CDP"| Client
    Script -->|"API страниц"| Client
    Client -->|"локальный CDP"| Engine
    Engine --> Profile
```

При вызове `launch()` SDK проверяет подпись Ed25519 и SHA-256 движка, блокирует каталог профиля, поднимает локальный loopback-ретранслятор для прокси с авторизацией, запускает Ombra Chromium строго на `127.0.0.1` и подключает официальный Playwright или Puppeteer без init-скриптов, без `Runtime.enable` и без `Emulation.*`-переопределений. Дальше ваш код работает напрямую с Chromium.

Подробности жизненного цикла и инвариантов — в [архитектуре](../../docs/architecture.md) и [контракте SDK (`v0.2`)](../../docs/sdk-contract.md).

## SDK и экосистема

| Компонент | Статус | Документация и пакеты |
|---|---|---|
| **Python SDK** | Альфа `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Альфа `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Альфа `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Движок Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Автозагрузка через SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Офлайн-менеджер профилей (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Установщики](https://github.com/ombralabs/manager/releases) |

### Документация

- **[Проверки и бенчмарки (`CHECKS.md`)](CHECKS.md)** — покрытые поверхности отпечатка, 6 слоёв проверок, результаты и запуск ([полная версия EN](../../checks/README.md))
- **[Конфигурация и Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — пресеты ввода, поля отпечатка, флаги движка, шрифты Linux, Docker и AI-агенты
- **[Устранение неполадок (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — `Xvfb` и headless-блокировки, профили, каналы обновлений, macOS Gatekeeper, ожидания в синхронном Python
- **[Вся документация (`docs/README.md`)](../../docs/README.md)** — архитектура, контракт SDK, [методика проверки (RU)](../../docs/stealth-checkup.ru.md), версионирование и [индекс SDK (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Это форк Playwright?** Нет — SDK подключает официальный Playwright или Puppeteer к Ombra Chromium по локальному CDP; все локаторы, ожидания и типы остаются стандартными.
- **Ombra бесплатен? Нужен ли ключ?** Да — проект полностью открыт под [`AGPL-3.0-only`](../../LICENSE) без аккаунтов, ключей и лимитов сессий. Для закрытых коммерческих продуктов доступна [коммерческая лицензия](../../COMMERCIAL-LICENSE.md) (`admin@ombrabrowser.dev`).
- **Нужен ли Ombra Desktop для работы с SDK?** Нет — SDK запускает движок напрямую (удобно для скриптов, контейнеров и CI); [Ombra Desktop](https://github.com/ombralabs/manager) — опциональное офлайн-приложение для управления профилями.
- **Даёт ли Ombra гарантию прохождения всех проверок?** Нет — детекция зависит от репутации IP, региона, истории профиля и настроек сайта. Используйте [набор проверок](CHECKS.md) для объективной оценки своей конфигурации.
- **Для каких задач предназначен Ombra?** Для авторизованной автоматизации, QA-тестирования, мониторинга, исследований и управления изолированными рабочими профилями.

## Безопасность, участие и лицензия

- **Безопасность:** проверка Ed25519 + SHA-256 при установке движка, CDP только на `127.0.0.1`, изоляция паролей прокси в памяти, ноль телеметрии. Об уязвимостях сообщайте приватно по [SECURITY.md](../../SECURITY.md).
- **Участие в разработке:** см. [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) и [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Локальная проверка структуры и ссылок: `python3 tools/check_repo.py`.
- **Лицензия:** двойная — [`AGPL-3.0-only`](../../LICENSE) и опциональная [коммерческая лицензия](../../COMMERCIAL-LICENSE.md). Уведомления третьих сторон — в [NOTICE](../../NOTICE).

## Ссылки

[Сайт](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Релизы](https://github.com/ombralabs/ombra/releases) · [История изменений](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
