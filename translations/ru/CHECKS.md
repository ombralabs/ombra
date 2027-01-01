# Проверки и верификация Ombra

[← Назад к README (Русский)](README.md) · [Полный справочник бенчмарка (`checks/README.md`, EN)](../../checks/README.md) · [Методика проверки (`docs/stealth-checkup.ru.md`)](../../docs/stealth-checkup.ru.md)

---

<p align="center">
<sub>
<strong>Языки:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="CHECKS.md"><strong>Русский</strong></a> ·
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
<a href="../ko/CHECKS.md">한국어</a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Вместо обещаний «100% невидимости» Ombra опирается на воспроизводимую процедуру верификации при зафиксированных условиях. Каталог [`checks/`](../../checks/README.md) автоматизирует методику из [`docs/stealth-checkup.ru.md`](../../docs/stealth-checkup.ru.md) и хранит проверяемые JSON-отчёты релизов.

> Итоговый результат на конкретном сайте всегда зависит от репутации выходного IP, региона, истории профиля, версии детектора и настроек запуска.

## Актуальные результаты бенчмарков

| Режим | Набор | Балл | Оценка | `L0` | `L1` | `L2` | `L3` | `L5` | Покрытие | Вердикт | Отчёт |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | полный (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | полный (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Поверхности, закрываемые движком и SDK

| Поверхность / сигнал | Обычный Playwright | Ombra | Реализация |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Патч движка на C++ |
| `window.chrome` | отсутствует в headless | полный объект | Совпадает с обычным Chrome |
| `navigator.plugins` | `0` в headless | согласованный набор | На уровне движка |
| User-Agent и Client Hints | `HeadlessChrome`, расхождение брендов | `Google Chrome` + согласованные `Sec-CH-UA*` | C++-патч UA и UA-CH |
| Артефакты CDP (`Runtime.enable`, `UtilityScript`) | фиксируются детекторами | подавлены в движке; SDK не вызывает `Runtime.enable` | Патч движка + инвариант `SI-01` |
| Утечка IP через WebRTC | раскрывает локальный/хостовый IP | подставляет выходной IP без реальных STUN-запросов | Патч WebRTC (`--webrtc-ip`) |
| TLS и HTTP/2 | зависит от среды | сетевой стек Chromium + профиль ClientHello `chrome-<major>` | Патч TLS-профиля |
| WebGL и WebGPU | программный рендерер / расхождение GPU | единые лимиты и расширения WebGL/WebGPU | Патчи GPU движка |
| Шрифты, локаль и часовой пояс | значения хоста, дрейф `Intl` | согласованные таблицы шрифтов, ICU-локаль и часовой пояс | Патчи шрифтов и ICU |
| Имитация ввода | телепорт курсора, мгновенный `fill()` | нативные траектории, ритм печати, физика прокрутки | Встроенный `humanize` в процессе браузера |
| Стабильность отпечатка | меняется или раскрывает хост | детерминирован по `seed` между перезапусками и фреймами | Движок `seed` + постоянный профиль |

## Шесть слоёв проверки (`L0`–`L5`)

Перед релизом или выкаткой конфигурации прогоняют все шесть слоёв проверки на той же сборке движка, клиенте автоматизации и прокси:

| Слой | Примеры целей | Критерий прохождения |
|---|---|---|
| **L0 Транспорт** | TrackMe, тесты утечек IP/WebRTC, эхо заголовков | Виден только выходной IP прокси; JA4 и HTTP/2 соответствуют сборке Chromium; пароли прокси не попадают в argv |
| **L1 Идентичность** | Локальный зонд, Sannysoft, Intoli, проверка UA-CH | Нет противоречий между UA, Client Hints, платформой, GPU, шрифтами, экраном и локалью |
| **L2 Отпечаток** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Нет маркеров headless и `lie`; отпечаток стабилен между перезагрузками |
| **L3 Автоматизация** | rebrowser, deviceandbrowserinfo, botd, аудит CDP-команд | Нет утечек `Runtime.enable`, init-скриптов, биндингов и `navigator.webdriver` |
| **L4 Поведение** | Зонд достоверности ввода, трассы `humanize`, живые челленджи | События `isTrusted: true`, естественный порядок и тайминги, реалистичные траектории и прокрутка |
| **L5 Стабильность** | Повторные запуски, воркеры, same/cross-origin iframe, паритет SDK | Один и тот же `seed` даёт идентичный отпечаток во всех контекстах |

## Как воспроизвести локально

```bash
# Локальный бенчмарк (65 жёстких проб + проверка чувствительности seed)
node checks/benchmark/run.mjs --headless --runs 5

# Полная проверка: локальные пробы + быстрый набор внешних детекторов (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Просмотр сводки оценок по всем сохранённым отчётам
node checks/benchmark/score.mjs checks/results/
```

- **Пресеты `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (все 11 внешних чекеров).
- **Система оценок (0–100):** любое критическое нарушение (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` или прямая утечка) жёстко ограничивает оценку до `49 (F)`. Релизный порог по умолчанию — `85`, а любое снижение стабильности или статуса цели блокирует выпуск как регрессия.

Полный справочник флагов CLI, формата JSON-отчётов, ручного зонда (`serve.py`), офлайн-сравнения (`compare.py`) и автотестов — в [`checks/README.md`](../../checks/README.md), полный каталог проб — в [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md), методика на русском — в [`docs/stealth-checkup.ru.md`](../../docs/stealth-checkup.ru.md).
