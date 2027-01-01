# Verifiche e validazione di Ombra

[← Torna al README (Italiano)](README.md) · [Riferimento completo del benchmark (`checks/README.md`, EN)](../../checks/README.md) · [Metodologia di checkup stealth (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Lingue:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="../fr/CHECKS.md">Français</a> ·
<a href="CHECKS.md"><strong>Italiano</strong></a> ·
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

Invece di fare promesse generiche di «non rilevabilità al 100%», Ombra si affida a una procedura di verifica ripetibile in condizioni documentate. La directory [`checks/`](../../checks/README.md) automatizza la metodologia descritta in [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) e conserva report JSON verificabili per ogni release.

> I risultati reali su qualsiasi sito dipendono sempre dalla reputazione dell'IP di uscita, dalla regione, dalla cronologia del profilo, dalla versione del sistema di rilevamento e dalla configurazione di avvio.

## Risultati attuali dei benchmark

| Modalità | Ambito | Punteggio | Voto | `L0` | `L1` | `L2` | `L3` | `L5` | Copertura | Esito | Report |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Superfici gestite dal motore e dall'SDK

| Superficie / segnale | Playwright standard | Ombra | Implementazione |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Patch C++ del motore |
| `window.chrome` | assente in headless | oggetto completo | Corrisponde a Chrome standard |
| `navigator.plugins` | `0` in headless | set coerente di plugin | A livello di motore |
| User-Agent e Client Hints | `HeadlessChrome`, discrepanza del brand | `Google Chrome` + `Sec-CH-UA*` allineati | Patch C++ per UA e UA-CH |
| Artefatti CDP (`Runtime.enable`, `UtilityScript`) | segnalati dai rilevatori | soppressi dal motore; l'SDK non chiama mai `Runtime.enable` | Patch del motore + invariante `SI-01` |
| Leak IP WebRTC | espone l'IP locale/host | segnala l'IP di uscita senza inviare STUN reali | Patch WebRTC del motore (`--webrtc-ip`) |
| TLS e HTTP/2 | dipende dalla configurazione | stack di rete Chromium + profilo ClientHello `chrome-<major>` | Patch del profilo TLS del motore |
| WebGL e WebGPU | renderer software / discrepanza GPU | limiti e tabelle di estensioni WebGL/WebGPU unificati | Patch GPU del motore |
| Font, locale e fuso orario | valori dell'host, deriva di `Intl` | tabelle di font coerenti, locale ICU e fuso orario | Patch font e ICU del motore |
| Simulazione dell'input | teletrasporto del cursore, `fill()` istantaneo | curve native, ritmo di digitazione, fisica di scorrimento | `humanize` nativo nel processo del browser |
| Stabilità del fingerprint | cambia o espone l'host | deterministico per `seed` tra riavvii e frame | Motore `seed` + profilo persistente |

## I sei livelli del checkup (`L0`–`L5`)

Prima di rilasciare o distribuire una configurazione, esegui tutti e sei i livelli del checkup utilizzando esattamente la build del motore, il client di automazione e il proxy che intendi adoperare:

| Livello | Target di esempio | Criteri di superamento |
|---|---|---|
| **L0 Trasporto** | TrackMe, pagine di test leak IP/WebRTC, echo degli header | È visibile solo l'IP di uscita del proxy; JA4 e HTTP/2 corrispondono alla build di Chromium; nessuna credenziale proxy in argv |
| **L1 Identità** | Sonda locale, Sannysoft, Intoli, verifica UA-CH | Nessuna contraddizione tra UA, Client Hints, piattaforma, GPU, font, schermo e locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Nessun indicatore headless o `lie`; il fingerprint resta stabile tra i ricaricamenti |
| **L3 Automazione** | rebrowser, deviceandbrowserinfo, botd, audit dei comandi CDP | Nessun leak di `Runtime.enable`, init-script, binding o `navigator.webdriver` |
| **L4 Comportamento** | Sonda di fedeltà dell'input, tracce humanize, smoke test su verifiche reali | Eventi `isTrusted: true`, ordine e tempistiche naturali, curve del puntatore e scorrimento realistici |
| **L5 Stabilità** | Avvii ripetuti, worker, iframe same/cross-origin, parità tra SDK | Lo stesso `seed` riproduce un fingerprint identico in tutti i contesti |

## Come riprodurlo in locale

```bash
# Benchmark locale (65 sonde rigorose + verifica di sensibilità del seed)
node checks/benchmark/run.mjs --headless --runs 5

# Verifica completa: sonde locali + suite rapida di rilevatori esterni (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Riepilogo dei punteggi di tutti i report salvati
node checks/benchmark/score.mjs checks/results/
```

- **Preset di `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (tutti gli 11 verificatori esterni).
- **Sistema di punteggio (0–100):** qualsiasi fallimento critico (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` o un leak diretto) limita rigidamente il punteggio a `49 (F)`. La soglia predefinita di rilascio è `85`, e qualsiasi calo di stabilità o stato di un target blocca il rilascio come regressione.

Il riferimento completo di flag CLI, formato dei report JSON, sonda manuale (`serve.py`), confronto offline (`compare.py`) e test automatici si trova in [`checks/README.md`](../../checks/README.md), il catalogo completo delle sonde in [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) e la metodologia completa in [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
