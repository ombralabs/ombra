<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licencja"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Wydanie"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Gwiazdki"></a>
</p>

<p align="center">
<a href="#instalacja"><strong>Instalacja</strong></a> ·
<a href="#szybki-start">Szybki start</a> ·
<a href="#weryfikacja-i-benchmarki">Weryfikacja</a> ·
<a href="#porównanie">Porównanie</a> ·
<a href="#sdk-i-ekosystem">SDK i dokumentacja</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Języki:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="../nl/README.md">Nederlands</a> ·
<a href="README.md"><strong>Polski</strong></a> ·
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

<h3 align="center">W pełni otwarty stealth Chromium z kontrolą fingerprintu na poziomie kodu źródłowego C++ i natywną humanizacją interakcji.</h3>

<table><tr><td>
To nie zestaw flag uruchomieniowych ani wstrzykiwanie kodu JavaScript na stronę. To prawdziwa, w pełni otwarta przeglądarka Chromium (<code>AGPL-3.0-only</code>) z łatkami fingerprintu skompilowanymi bezpośrednio w kodzie źródłowym C++ oraz humanizacją interakcji działającą wewnątrz procesu przeglądarki. Bezpośredni zamiennik uruchamiania dla oficjalnych Playwright i Puppeteer przez lokalny CDP — bez kluczy licencyjnych, kont i limitów sesji.
</td></tr></table>

- **W pełni otwarty kod (`AGPL-3.0-only`)** — kod źródłowy silnika, natywna symulacja interakcji i SDK są w pełni otwarte bez rejestracji, kluczy licencyjnych ani limitów sesji (dla produktów zamkniętych dostępna jest opcjonalna [licencja komercyjna](../../COMMERCIAL-LICENSE.md)).
- **Łatki Chromium na poziomie kodu źródłowego** — canvas, WebGL, WebGPU, audio, czcionki, GPU, ekran, zapytania medialne CSS, WebRTC bez wycieków STUN, TLS ClientHello, strefa czasowa, ustawienia regionalne (locale) oraz usuwanie sygnałów automatyzacji (`navigator.webdriver`, `Runtime.enable`, znaczniki trybu headless).
- **Natywna humanizacja interakcji (`humanize=True`)** — trajektorie kursora, celowane kliknięcia, rytm pisania z samokorektą oraz fizyka przewijania działają bezpośrednio wewnątrz Chromium. SDK zwraca zwykły, natywny obiekt `Browser` bez klas pośredniczących (proxy wrapperów).
- **Automatyczna instalacja i weryfikacja** — przy pierwszym uruchomieniu SDK pobiera kompatybilną kompilację z [GitHub Releases](https://github.com/ombralabs/ombra/releases) i weryfikuje jej podpis Ed25519 oraz sumę kontrolną SHA-256.
- **Trwałe profile i bezpieczny przekaźnik proxy** — nazwane profile zachowują ciasteczka, pamięć przeglądarki i `seed` z blokowaniem międzyprocesowym; uwierzytelniane serwery proxy HTTP/HTTPS/SOCKS5 działają przez lokalny przekaźnik loopback, dzięki czemu dane logowania nigdy nie pojawiają się w argumentach CLI.

## Instalacja

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opcjonalnie: automatyczne wykrywanie strefy czasowej/locale z wyjścia proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Lub z Puppeteerem (Puppeteer 25+ wymaga Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Publikowane w GitHub Packages (NuGet) — konfiguracja źródła w sdks/dotnet/README.md
dotnet add package Ombra --version 0.3.0
```

Uruchamianie `playwright install chromium` nie jest wymagane. Migracja z Playwrighta wymaga dwóch wierszy:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Szybki start

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright lub Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // lub "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Dla witryn z ochroną antybotową** (trwały profil + proxy rezydencjalne + natywny `humanize`):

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

Zobacz [Konfiguracja i Humanize](../../docs/configuration.md), aby poznać opcje fingerprintu, presety, Dockera i integracje z agentami AI, lub [Rozwiązywanie problemów](../../docs/troubleshooting.md) dla wskazówek dotyczących Linuksa i kontenerów.

## Weryfikacja i benchmarki

Ombra zawiera powtarzalny pakiet weryfikacyjny obejmujący transport (`L0`), tożsamość (`L1`), detektory fingerprintu (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), wycieki CDP/automatyzacji (`L3`: rebrowser, deviceandbrowserinfo), zachowanie (`L4`) oraz stabilność między uruchomieniami i kontekstami (`L5`):

| Tryb | Zakres | Wynik | Ocena | `L0` | `L1` | `L2` | `L3` | `L5` | Pokrycie | Werdykt | Raport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | pełny (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | pełny (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Uruchom lokalnie: `node checks/benchmark/run.mjs --headless --runs 5` (dodaj `--external fast` dla zewnętrznych detektorów). Rzeczywiste wyniki zawsze zależą od reputacji wyjściowego adresu IP, regionu, historii profilu oraz ustawień uruchomieniowych.

→ **[Pełna dokumentacja weryfikacji: obsługiwane powierzchnie, 6 warstw przeglądu, uruchamianie i punktacja (`CHECKS.md`)](CHECKS.md)** · [Szczegółowa dokumentacja benchmarku (`checks/README.md`, EN)](../../checks/README.md)

## Porównanie

| Funkcja | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Silnik przeglądarki | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (silnik + SDK) | Tak (`Apache-2.0`) | Tak (`MIT`) | Tak (`Apache-2.0`) | Tak (`MPL-2.0`) | MIT SDK, zamknięty plik binarny | **Tak (`AGPL-3.0-only` + Commercial)** |
| Konta / klucze / limity sesji | Brak | Brak | Brak | Brak | Weryfikacja licencji / limity | **Brak** |
| Poziom modyfikacji | Brak | Wstrzykiwanie JS na stronę | Łatka CDP / klienta | Kod źródłowy C++ (Firefox) | Kod źródłowy C++ (Chromium) | **Kod źródłowy C++ (Chromium)** |
| API automatyzacji | Playwright | Playwright | Spatchowany Playwright | Playwright (Firefox) | Playwright / Puppeteer | **Oficjalne Playwright i Puppeteer** |
| Spójny `seed` fingerprintu | Nie | Nie | Nie | Tak | Tak | **Tak, na profil i eTLD+1** |
| Natywny `humanize` w przeglądarce | Nie | Nie | Nie | Pomocnik kursora | Nakładka klienta | **Wbudowany w proces przeglądarki** |
| Tłumienie `Runtime.enable` / wycieków CDP | Nie | Nie | Tak | Nie dotyczy (Firefox) | Tak | **Łatka silnika + niezmienniki SDK** |
| Uwierzytelniane proxy bez wycieku w CLI | Nie | Nie | Nie | Nie | Częściowo | **Lokalny przekaźnik loopback** |
| Menedżer profili offline (GUI) | Nie | Nie | Nie | Nie | Nie | **Ombra Desktop (macOS, Linux, Windows)** |
| Migracja z Playwrighta | — | Zmiana importu | Podmiana klienta | Zmiana silnika | Zmiana importu | **Podmiana importu i `launch()`** |

## Jak to działa

```mermaid
flowchart LR
    Script["Twój skrypt<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + mostek CDP"]
    Relay["Lokalny przekaźnik proxy<br/>gdy wymagane jest uwierzytelnianie"]
    Engine["Ombra Chromium<br/>silnik z łatkami w C++"]
    Client["Natywny klient<br/>Playwright · Puppeteer"]
    Profile[("Profil<br/>seed · ciasteczka · storage")]

    Script -->|"launch()"| SDK
    SDK -->|"weryfikacja + uruchomienie"| Engine
    SDK -.->|"uwierzytelnianie proxy"| Relay
    Relay -.-> Engine
    SDK -->|"połączenie przez CDP"| Client
    Script -->|"API strony"| Client
    Client -->|"loopback CDP"| Engine
    Engine --> Profile
```

Podczas wywołania `launch()` SDK weryfikuje silnik (Ed25519 + SHA-256), blokuje katalog profilu, uruchamia działający w pamięci przekaźnik loopback, jeśli proxy wymaga danych uwierzytelniających, uruchamia Ombra Chromium nasłuchujące wyłącznie na `127.0.0.1` i podłącza oficjalnego klienta Playwright lub Puppeteer bez skryptów inicjalizujących, bez wywołań `Runtime.enable` i bez nadpisań `Emulation.*`. Po uruchomieniu Twój skrypt komunikuje się bezpośrednio z Chromium.

Szczegóły niezmienników i cyklu życia znajdują się w dokumentach [Architektura](../../docs/architecture.md) oraz [Kontrakt SDK (`v0.2`)](../../docs/sdk-contract.md).

## SDK i ekosystem

| Komponent | Status | Dokumentacja i pakiety |
|---|---|---|
| **Python SDK** | Alfa `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alfa `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alfa `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Silnik Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Pobierany automatycznie przez SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Menedżer profili offline GUI (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Instalatory](https://github.com/ombralabs/manager/releases) |

### Dokumentacja

- **[Weryfikacja i benchmarki (`CHECKS.md`)](CHECKS.md)** — obsługiwane powierzchnie fingerprintu, 6-warstwowa weryfikacja, wyniki i narzędzie CLI ([pełna wersja EN](../../checks/README.md))
- **[Konfiguracja i Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — presety humanizacji interakcji, pola fingerprintu, flagi silnika, czcionki Linux, Docker i agenci AI
- **[Rozwiązywanie problemów (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — blokady Xvfb/headless, profile, przypinanie kanałów, macOS Gatekeeper, oczekiwania w synchronicznym Pythonie
- **[Cała dokumentacja (`docs/README.md`)](../../docs/README.md)** — architektura, kontrakt SDK, [metodyka przeglądu stealth](../../docs/stealth-checkup.md), wersjonowanie oraz [indeks SDK (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Czy to fork Playwrighta?** Nie — SDK podłącza oficjalny Playwright lub Puppeteer do Ombra Chromium przez lokalny CDP; wszystkie lokatory, oczekiwania i typy pozostają standardowe.
- **Czy Ombra jest darmowa i czy potrzebuję klucza licencyjnego?** Tak — Ombra jest w pełni otwarta na licencji [`AGPL-3.0-only`](../../LICENSE) bez kont, kluczy licencyjnych ani limitów sesji. Dla produktów zamkniętych dostępna jest [licencja komercyjna](../../COMMERCIAL-LICENSE.md) (`admin@ombrabrowser.dev`).
- **Czy potrzebuję Ombra Desktop?** Nie — SDK uruchamia silnik bezpośrednio (idealne do skryptów, kontenerów i CI); [Ombra Desktop](https://github.com/ombralabs/manager) to opcjonalny menedżer profili offline z GUI.
- **Czy Ombra gwarantuje przejście każdej kontroli antybotowej?** Nie — wykrywanie zależy od reputacji IP, regionu, historii profilu oraz konfiguracji witryny docelowej. Użyj [`CHECKS.md`](CHECKS.md), aby obiektywnie zmierzyć swoją konfigurację.
- **Do czego stworzono Ombrę?** Do autoryzowanej automatyzacji, testów QA, monitoringu, badań oraz zarządzania izolowanymi profilami. Nieautoryzowany dostęp i nadużycia nie są wspierane.

## Bezpieczeństwo, współtworzenie i licencja

- **Bezpieczeństwo:** weryfikacja binariów Ed25519 + SHA-256, CDP wyłącznie na loopbacku (`127.0.0.1`), izolacja sekretów proxy w pamięci, zero telemetrii. Zgłaszaj podatności poufnie poprzez [SECURITY.md](../../SECURITY.md).
- **Współtworzenie:** zobacz [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) oraz [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Weryfikuj zmiany lokalnie poleceniem `python3 tools/check_repo.py`.
- **Licencja:** podwójne licencjonowanie na warunkach [`AGPL-3.0-only`](../../LICENSE) oraz opcjonalnej [licencji komercyjnej](../../COMMERCIAL-LICENSE.md). Informacje o komponentach stron trzecich znajdują się w [NOTICE](../../NOTICE).

## Linki

[Strona internetowa](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Wydania](https://github.com/ombralabs/ombra/releases) · [Lista zmian](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
