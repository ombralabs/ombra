# Перевірки та верифікація Ombra

[← Назад до README (Українська)](README.md) · [Повний довідник бенчмарка (`checks/README.md`, EN)](../../checks/README.md) · [Методика перевірки непомітності (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Мови:</strong>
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
<a href="CHECKS.md"><strong>Українська</strong></a> ·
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

Замість голослівних обіцянок про «100% невидимість» Ombra спирається на відтворювану процедуру верифікації за зафіксованих умов. Каталог [`checks/`](../../checks/README.md) автоматизує методику з [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) і зберігає перевірені JSON-звіти релізів.

> Реальні результати на конкретному сайті завжди залежать від репутації вихідної IP-адреси, регіону, історії профілю, версії детектора та конфігурації запуску.

## Актуальні результати бенчмарків

| Режим | Набір | Бал | Оцінка | `L0` | `L1` | `L2` | `L3` | `L5` | Покриття | Вердикт | Звіт |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | повний (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | повний (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Поверхні, які обробляють рушій і SDK

| Поверхня / сигнал | Стандартний Playwright | Ombra | Реалізація |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++-патч рушія |
| `window.chrome` | відсутній у headless | повний об'єкт | Відповідає звичайному Chrome |
| `navigator.plugins` | `0` у headless | узгоджений набір плагінів | На рівні рушія |
| User-Agent та Client Hints | `HeadlessChrome`, розбіжність бренду | `Google Chrome` + узгоджені `Sec-CH-UA*` | C++-патч UA та UA-CH |
| Артефакти CDP (`Runtime.enable`, `UtilityScript`) | фіксуються детекторами | придушуються рушієм; SDK ніколи не викликає `Runtime.enable` | Патч рушія + інваріант `SI-01` |
| Витік IP через WebRTC | розкриває локальну/хостову IP-адресу | передає вихідну IP-адресу без реального STUN | Патч WebRTC рушія (`--webrtc-ip`) |
| TLS і HTTP/2 | залежить від конфігурації | мережевий стек Chromium + профіль ClientHello `chrome-<major>` | Патч TLS-профілю рушія |
| WebGL і WebGPU | програмний рендерер / невідповідність GPU | єдині ліміти й таблиці розширень WebGL/WebGPU | Патчі GPU рушія |
| Шрифти, локаль і часовий пояс | значення хоста, розсинхронізація `Intl` | узгоджені таблиці шрифтів, локаль ICU і часовий пояс | Патчі шрифтів та ICU рушія |
| Імітація введення | телепортація курсора, миттєвий `fill()` | нативні криві, ритм набору, фізика прокручування | Нативний `humanize` у процесі браузера |
| Стабільність відбитка | змінюється або розкриває хост | детермінований для заданого `seed` між перезапусками та фреймами | Рушій `seed` + постійний профіль |

## Шість рівнів перевірки (`L0`–`L5`)

Перед релізом або розгортанням конфігурації виконайте всі шість рівнів перевірки на тій самій збірці рушія, з тим самим клієнтом автоматизації та проксі, які ви плануєте використовувати:

| Рівень | Приклади перевірок | Критерії проходження |
|---|---|---|
| **L0 Транспорт** | TrackMe, сторінки перевірки витоків IP/WebRTC, ехо заголовків | Видима лише вихідна IP-адреса проксі; JA4 та HTTP/2 відповідають збірці Chromium; у argv немає облікових даних проксі |
| **L1 Ідентичність** | Локальна проба, Sannysoft, Intoli, перевірка UA-CH | Немає суперечностей між UA, Client Hints, платформою, GPU, шрифтами, екраном і локаллю |
| **L2 Відбиток** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Немає маркерів headless або `lie`; відбиток стабільний між перезавантаженнями |
| **L3 Автоматизація** | rebrowser, deviceandbrowserinfo, botd, аудит команд CDP | Немає витоків `Runtime.enable`, init-скриптів, binding або `navigator.webdriver` |
| **L4 Поведінка** | Проба достовірності введення, траси humanize, живий smoke-тест | Події з `isTrusted: true`, природний порядок і таймінги, реалістичні криві курсора й прокручування |
| **L5 Стабільність** | Повторні запуски, воркери, same/cross-origin iframe, паритет між SDK | Той самий `seed` відтворює ідентичний відбиток у всіх контекстах |

## Як відтворити локально

```bash
# Локальний бенчмарк (65 жорстких проб + перевірка чутливості seed)
node checks/benchmark/run.mjs --headless --runs 5

# Повна перевірка: локальні проби + швидкий набір зовнішніх детекторів (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Перегляд зведених оцінок по всіх збережених звітах
node checks/benchmark/score.mjs checks/results/
```

- **Пресети `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (усі 11 зовнішніх перевірок).
- **Система оцінювання (0–100):** будь-яке критичне порушення (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` або прямий витік) жорстко обмежує оцінку до `49 (F)`. Релізний поріг за замовчуванням — `85`, а будь-яке зниження стабільності чи статусу цілі блокує випуск як регресія.

Повний довідник прапорців CLI, формату JSON-звітів, ручної проби (`serve.py`), офлайн-порівняння (`compare.py`) та автотестів — у [`checks/README.md`](../../checks/README.md), повний каталог проб — у [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md), методика перевірки — у [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
