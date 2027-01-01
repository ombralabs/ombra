# Verificări și validare Ombra

[← Înapoi la README (Română)](README.md) · [Referința completă de benchmark (`checks/README.md`, EN)](../../checks/README.md) · [Metoda de audit stealth (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Limbi:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="../fr/CHECKS.md">Français</a> ·
<a href="../it/CHECKS.md">Italiano</a> ·
<a href="../nl/CHECKS.md">Nederlands</a> ·
<a href="../pl/CHECKS.md">Polski</a> ·
<a href="../pt/CHECKS.md">Português</a> ·
<a href="CHECKS.md"><strong>Română</strong></a> ·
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

În loc să facă promisiuni absolute de tipul „100% nedetectabil”, Ombra se bazează pe o procedură de verificare repetabilă, în condiții înregistrate. Directorul [`checks/`](../../checks/README.md) automatizează metodologia din [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) și păstrează rapoarte JSON verificabile ale lansărilor.

> Rezultatele reale pe orice site depind întotdeauna de reputația IP-ului de ieșire, regiune, istoricul profilului, versiunea detectorului și configurația de lansare.

## Rezultate actuale de benchmark

| Mod | Domeniu | Scor | Calificativ | `L0` | `L1` | `L2` | `L3` | `L5` | Acoperire | Verdict | Raport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Suprafețe gestionate de motor și SDK

| Suprafață / semnal | Playwright standard | Ombra | Implementare |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Patch C++ în motor |
| `window.chrome` | lipsește în headless | obiect complet | Corespunde cu Chrome obișnuit |
| `navigator.plugins` | `0` în headless | set coerent de pluginuri | La nivel de motor |
| User-Agent și Client Hints | `HeadlessChrome`, neconcordanță de brand | `Google Chrome` + `Sec-CH-UA*` aliniat | Patch C++ pentru UA și UA-CH |
| Artefacte CDP (`Runtime.enable`, `UtilityScript`) | semnalate de detectori | suprimate de motor; SDK-ul nu apelează niciodată `Runtime.enable` | Patch în motor + invariant `SI-01` |
| Scurgere IP WebRTC | expune IP-ul local/gazdă | raportează IP-ul de ieșire fără a trimite pachete STUN reale | Patch WebRTC în motor (`--webrtc-ip`) |
| TLS și HTTP/2 | depinde de configurare | stiva de rețea Chromium + profil ClientHello `chrome-<major>` | Patch de profil TLS în motor |
| WebGL și WebGPU | randare software / neconcordanță GPU | limite WebGL/WebGPU și tabele de extensii unificate | Patch-uri GPU în motor |
| Fonturi, localizare și fus orar | valori ale gazdei, deviații `Intl` | tabele coerente de fonturi, localizare ICU și fus orar | Patch-uri de fonturi și ICU în motor |
| Simulare a intrării | teleportare cursor, `fill()` instantaneu | curbe native, ritm de tastare, fizică de derulare | `humanize` nativ în procesul browserului |
| Stabilitatea amprentei | se schimbă sau expune gazda | deterministă per `seed` între reporniri și cadre | Motor `seed` + profil persistent |

## Cele șase straturi ale verificării (`L0`–`L5`)

Înainte de a lansa sau implementa o configurație, rulează toate cele șase straturi de verificare folosind exact build-ul motorului, clientul de automatizare și proxy-ul pe care intenționezi să le utilizezi:

| Strat | Exemple de ținte | Criterii de promovare |
|---|---|---|
| **L0 Transport** | TrackMe, pagini de verificare a scurgerilor IP/WebRTC, echo de antete | Este vizibil doar IP-ul de ieșire al proxy-ului; JA4 și HTTP/2 corespund build-ului Chromium; fără credențiale proxy în argv |
| **L1 Identitate** | Sondă locală, Sannysoft, Intoli, verificare UA-CH | Nicio contradicție între UA, Client Hints, platformă, GPU, fonturi, ecran și localizare |
| **L2 Amprentă** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Fără markeri headless sau `lie`; amprenta rămâne stabilă la reîncărcări |
| **L3 Automatizare** | rebrowser, deviceandbrowserinfo, botd, audit de comenzi CDP | Fără scurgeri de `Runtime.enable`, init-script, binding sau `navigator.webdriver` |
| **L4 Comportament** | Sondă de fidelitate a intrării, urme humanize, test smoke live de verificare | Evenimente `isTrusted: true`, ordine și temporizare naturale, curbe realiste ale cursorului și derulare naturală |
| **L5 Stabilitate** | Lansări repetate, workeri, iframe-uri same/cross-origin, paritate între SDK-uri | Același `seed` reproduce o amprentă identică în toate contextele |

## Cum se reproduce local

```bash
# Benchmark local (65 de sonde stricte + verificarea sensibilității seed)
node checks/benchmark/run.mjs --headless --runs 5

# Verificare completă: sonde locale + suită rapidă de detectori externi (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Afișarea rezumatului de scor pentru toate rapoartele salvate
node checks/benchmark/score.mjs checks/results/
```

- **Presetări `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (toți cei 11 verificatori externi).
- **Sistem de punctaj (0–100):** orice eșec critic (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` sau o scurgere directă) plafonează strict scorul la `49 (F)`. Pragul implicit de lansare este `85`, iar orice scădere a stabilității sau a statusului unei ținte blochează lansarea ca regresie.

Referința completă a opțiunilor CLI, formatul rapoartelor JSON, sonda manuală (`serve.py`), comparația offline (`compare.py`) și testele unitare se află în [`checks/README.md`](../../checks/README.md), catalogul complet al sondelor în [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md), iar metodologia completă în [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
