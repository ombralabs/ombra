# Weryfikacja i testy Ombra

[← Powrót do README (Polski)](README.md) · [Pełna dokumentacja benchmarku (`checks/README.md`, EN)](../../checks/README.md) · [Metodyka przeglądu stealth (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Języki:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="../fr/CHECKS.md">Français</a> ·
<a href="../it/CHECKS.md">Italiano</a> ·
<a href="../nl/CHECKS.md">Nederlands</a> ·
<a href="CHECKS.md"><strong>Polski</strong></a> ·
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

Zamiast składać ogólne obietnice „100% niewykrywalności”, Ombra opiera się na powtarzalnej procedurze weryfikacji w udokumentowanych warunkach. Katalog [`checks/`](../../checks/README.md) automatyzuje metodykę z [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) i przechowuje weryfikowalne raporty JSON z wydań.

> Rzeczywiste wyniki na konkretnej witrynie zawsze zależą od reputacji wyjściowego adresu IP, regionu, historii profilu, wersji detektora oraz konfiguracji uruchomieniowej.

## Bieżące wyniki benchmarków

| Tryb | Zakres | Wynik | Ocena | `L0` | `L1` | `L2` | `L3` | `L5` | Pokrycie | Werdykt | Raport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | pełny (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | pełny (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Powierzchnie obsługiwane przez silnik i SDK

| Powierzchnia / sygnał | Standardowy Playwright | Ombra | Implementacja |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Łatka silnika w C++ |
| `window.chrome` | brak w trybie headless | pełny obiekt | Zgodny ze zwykłym Chrome |
| `navigator.plugins` | `0` w trybie headless | spójny zestaw wtyczek | Poziom silnika |
| User-Agent i Client Hints | `HeadlessChrome`, niespójność marki | `Google Chrome` + dopasowane `Sec-CH-UA*` | Łatka UA i UA-CH w C++ |
| Artefakty CDP (`Runtime.enable`, `UtilityScript`) | oznaczane przez detektory | tłumione przez silnik; SDK nigdy nie wywołuje `Runtime.enable` | Łatka silnika + niezmiennik `SI-01` |
| Wyciek IP przez WebRTC | ujawnia lokalny adres IP hosta | raportuje wyjściowy adres IP bez wysyłania prawdziwego ruchu STUN | Łatka WebRTC silnika (`--webrtc-ip`) |
| TLS i HTTP/2 | zależy od konfiguracji | stos sieciowy Chromium + profil ClientHello `chrome-<major>` | Łatka profilu TLS silnika |
| WebGL i WebGPU | renderer programowy / niezgodność GPU | ujednolicone limity WebGL/WebGPU i tabele rozszerzeń | Łatki GPU silnika |
| Czcionki, locale i strefa czasowa | wartości hosta, rozbieżności `Intl` | spójne tabele czcionek, locale ICU i strefa czasowa | Łatki czcionek i ICU silnika |
| Symulacja interakcji | teleportacja kursora, natychmiastowe `fill()` | natywne krzywe, rytm pisania, fizyka przewijania | Natywny `humanize` w procesie przeglądarki |
| Stabilność fingerprintu | zmienia się lub ujawnia hosta | deterministyczny dla danego `seed` między restartami i ramkami | Silnik `seed` + trwały profil |

## Sześć warstw przeglądu (`L0`–`L5`)

Przed wydaniem lub wdrożeniem konfiguracji wykonaj wszystkie sześć warstw przeglądu na dokładnie tej kompilacji silnika, kliencie automatyzacji i serwerze proxy, których zamierzasz używać:

| Warstwa | Przykładowe cele | Kryteria zaliczenia |
|---|---|---|
| **L0 Transport** | TrackMe, strony testujące wycieki IP/WebRTC, echo nagłówków | Widoczny jest wyłącznie wyjściowy adres IP proxy; JA4 i HTTP/2 pasują do kompilacji Chromium; brak danych logowania proxy w argv |
| **L1 Tożsamość** | Lokalna sonda, Sannysoft, Intoli, test UA-CH | Brak sprzeczności między UA, Client Hints, platformą, GPU, czcionkami, ekranem i locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Brak znaczników trybu headless oraz `lie`; fingerprint pozostaje stabilny po przeładowaniu strony |
| **L3 Automatyzacja** | rebrowser, deviceandbrowserinfo, botd, audyt poleceń CDP | Brak wycieków `Runtime.enable`, skryptów inicjalizujących (init-script), wiązań (binding) ani `navigator.webdriver` |
| **L4 Zachowanie** | Sonda wierności zdarzeń wejścia, ślady humanize, testy dymne na rzeczywistych ekranach weryfikacyjnych | Zdarzenia z `isTrusted: true`, naturalna kolejność i czasy zdarzeń, realistyczne krzywe ruchu kursora i przewijanie |
| **L5 Stabilność** | Wielokrotne uruchomienia, workery, ramki iframe z tej samej i innych domen, spójność między SDK | Ten sam `seed` odtwarza identyczny fingerprint we wszystkich kontekstach |

## Jak odtworzyć lokalnie

```bash
# Lokalny benchmark (65 twardych sond + test czułości na zmianę seed)
node checks/benchmark/run.mjs --headless --runs 5

# Pełna weryfikacja: lokalne sondy + szybki zestaw zewnętrznych detektorów (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Podsumowanie wyników dla wszystkich zapisanych raportów
node checks/benchmark/score.mjs checks/results/
```

- **Presety `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (wszystkie 11 zewnętrznych sprawdzarek).
- **System ocen (0–100):** każde krytyczne naruszenie (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` lub bezpośredni wyciek) sztywno ogranicza wynik do `49 (F)`. Domyślny próg wydania to `85`, a każdy spadek stabilności lub statusu celu blokuje wydanie jako regresja.

Pełna dokumentacja flag CLI, formatu raportów JSON, ręcznej sondy (`serve.py`), porównywania offline (`compare.py`) i testów jednostkowych znajduje się w [`checks/README.md`](../../checks/README.md), pełny katalog sond w [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md), a metodyka przeglądu w [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
