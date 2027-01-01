# Ombra-controles en -verificatie

[← Terug naar README (Nederlands)](README.md) · [Volledige benchmarkreferentie (`checks/README.md`, EN)](../../checks/README.md) · [Stealth-checkupmethode (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Talen:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="../fr/CHECKS.md">Français</a> ·
<a href="../it/CHECKS.md">Italiano</a> ·
<a href="CHECKS.md"><strong>Nederlands</strong></a> ·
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

In plaats van algemene beloften over "100% ondetecteerbaar" te doen, vertrouwt Ombra op een herhaalbare verificatieprocedure onder vastgelegde omstandigheden. De map [`checks/`](../../checks/README.md) automatiseert de methode uit [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) en bewaart verifieerbare JSON-releaserapporten.

> Praktijkresultaten op elke site hangen altijd af van de reputatie van het exit-IP, de regio, de profielgeschiedenis, de versie van de detector en de startconfiguratie.

## Actuele benchmarkresultaten

| Modus | Bereik | Score | Beoordeling | `L0` | `L1` | `L2` | `L3` | `L5` | Dekking | Oordeel | Rapport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | volledig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | volledig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Oppervlakken afgehandeld door de engine en SDK

| Oppervlak / signaal | Standaard Playwright | Ombra | Implementatie |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++-enginepatch |
| `window.chrome` | ontbreekt in headless | volledig object | Komt overeen met reguliere Chrome |
| `navigator.plugins` | `0` in headless | coherente pluginset | Op engineniveau |
| User-Agent en Client Hints | `HeadlessChrome`, merkmismatch | `Google Chrome` + uitgelijnde `Sec-CH-UA*` | C++-patch voor UA en UA-CH |
| CDP-artefacten (`Runtime.enable`, `UtilityScript`) | gemarkeerd door detectoren | onderdrukt door engine; SDK roept nooit `Runtime.enable` aan | Enginepatch + invariant `SI-01` |
| WebRTC-IP-lek | legt lokaal/host-IP bloot | rapporteert exit-IP zonder echte STUN-verzoeken te versturen | WebRTC-enginepatch (`--webrtc-ip`) |
| TLS en HTTP/2 | afhankelijk van opzet | Chromium-netwerkstack + `chrome-<major>` ClientHello-profiel | TLS-personapatch van de engine |
| WebGL en WebGPU | softwarerenderer / GPU-mismatch | geünificeerde WebGL/WebGPU-limieten en extensietabellen | GPU-patches van de engine |
| Lettertypen, locale en tijdzone | hostwaarden, `Intl`-afwijking | coherente lettertypetabellen, ICU-locale en tijdzone | Lettertype- en ICU-patches van de engine |
| Invoersimulatie | cursorteleportatie, directe `fill()` | native curven, typritme, scrollfysica | Native `humanize` in het browserproces |
| Fingerprintstabiliteit | verandert of lekt hostgegevens | deterministisch per `seed` over herstarts en frames heen | Seed-engine + persistent profiel |

## Zes lagen van de checkup (`L0`–`L5`)

Voer vóór het uitbrengen of uitrollen van een configuratie alle zes checkuplagen uit met exact de engine-build, automatiseringsclient en proxy die je wilt gaan gebruiken:

| Laag | Voorbeelddoelen | Slagingscriteria |
|---|---|---|
| **L0 Transport** | TrackMe, IP/WebRTC-lekpagina's, header-echo | Alleen het proxy-exit-IP is zichtbaar; JA4 en HTTP/2 komen overeen met de Chromium-build; geen proxy-inloggegevens in argv |
| **L1 Identiteit** | Lokale probe, Sannysoft, Intoli, UA-CH-controle | Geen tegenstrijdigheden tussen UA, Client Hints, platform, GPU, lettertypen, scherm en locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Geen headless- of `lie`-markeringen; fingerprint blijft stabiel bij herladen |
| **L3 Automatisering** | rebrowser, deviceandbrowserinfo, botd, audit van CDP-opdrachten | Geen lekken van `Runtime.enable`, init-scripts, bindings of `navigator.webdriver` |
| **L4 Gedrag** | Probe voor invoernauwkeurigheid, humanize-traces, live uitdagingstest | `isTrusted: true`-events, natuurlijke volgorde en timing, realistische aanwijzercurven en scrollgedrag |
| **L5 Stabiliteit** | Herhaalde starts, workers, same/cross-origin iframes, pariteit tussen SDK's | Dezelfde `seed` reproduceert een identieke fingerprint in alle contexten |

## Lokaal reproduceren

```bash
# Lokale benchmark (65 harde probes + controle op seed-gevoeligheid)
node checks/benchmark/run.mjs --headless --runs 5

# Volledige checkup: lokale probes + snelle externe detectorensuite (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Overzicht van scores voor alle opgeslagen rapporten bekijken
node checks/benchmark/score.mjs checks/results/
```

- **`--external`-presets:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (alle 11 externe checkers).
- **Puntensysteem (0–100):** elke kritieke fout (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` of een direct lek) beperkt de score strikt tot `49 (F)`. De standaard releasedrempel is `85`, en elke daling in stabiliteit of doelstatus blokkeert een release als regressie.

De volledige referentie van CLI-vlaggen, het JSON-rapportformaat, de handmatige probe (`serve.py`), offline vergelijking (`compare.py`) en unittests staat in [`checks/README.md`](../../checks/README.md), de volledige probecatalogus in [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) en de checkupmethode in [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
