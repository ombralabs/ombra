# Prüfungen und Verifizierung von Ombra

[← Zurück zur README (Deutsch)](README.md) · [Vollständige Benchmark-Referenz (`checks/README.md`, EN)](../../checks/README.md) · [Stealth-Checkup-Methode (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Sprachen:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="CHECKS.md"><strong>Deutsch</strong></a> ·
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

Statt pauschaler „100 % unauffindbar“-Versprechen setzt Ombra auf ein reproduzierbares Prüfverfahren unter dokumentierten Bedingungen. Das Verzeichnis [`checks/`](../../checks/README.md) automatisiert die Methode aus [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) und bewahrt überprüfbare JSON-Berichte für Releases auf.

> Reale Ergebnisse auf einer Website hängen stets von der Reputation der Exit-IP, der Region, der Profilhistorie, der Detektorversion und der Startkonfiguration ab.

## Aktuelle Benchmark-Ergebnisse

| Modus | Umfang | Punktzahl | Note | `L0` | `L1` | `L2` | `L3` | `L5` | Abdeckung | Urteil | Bericht |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | vollständig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | vollständig (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Von Engine und SDK abgedeckte Oberflächen

| Oberfläche / Signal | Standard-Playwright | Ombra | Umsetzung |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++-Engine-Patch |
| `window.chrome` | fehlt im Headless-Modus | vollständiges Objekt | Entspricht regulärem Chrome |
| `navigator.plugins` | `0` im Headless-Modus | kohärenter Plugin-Satz | Auf Engine-Ebene |
| User-Agent und Client Hints | `HeadlessChrome`, Markenabweichung | `Google Chrome` + abgestimmte `Sec-CH-UA*` | C++-Patch für UA und UA-CH |
| CDP-Artefakte (`Runtime.enable`, `UtilityScript`) | von Detektoren markiert | durch die Engine unterdrückt; SDK ruft niemals `Runtime.enable` auf | Engine-Patch + Invariante `SI-01` |
| WebRTC-IP-Leck | legt lokale/Host-IP offen | meldet Exit-IP, ohne echtes STUN zu senden | WebRTC-Engine-Patch (`--webrtc-ip`) |
| TLS und HTTP/2 | abhängig von der Konfiguration | Chromium-Netzwerkstack + `chrome-<major>` ClientHello-Profil | TLS-Persona-Engine-Patch |
| WebGL und WebGPU | Software-Renderer / GPU-Abweichung | einheitliche WebGL-/WebGPU-Limits und Erweiterungstabellen | GPU-Engine-Patches |
| Schriftarten, Locale und Zeitzone | Host-Werte, `Intl`-Abweichung | kohärente Schriftarttabellen, ICU-Locale und Zeitzone | Schriftart- und ICU-Engine-Patches |
| Eingabesimulation | Cursor-Teleport, sofortiges `fill()` | native Kurven, Tipprhythmus, Scroll-Physik | Natives `humanize` im Browserprozess |
| Fingerprint-Stabilität | ändert sich oder leakt Host-Daten | deterministisch pro `seed` über Neustarts und Frames hinweg | `seed`-Engine + persistentes Profil |

## Sechs Ebenen des Checkups (`L0`–`L5`)

Führen Sie vor einem Release oder Produktiv-Deployment alle sechs Checkup-Ebenen mit genau dem Engine-Build, Automatisierungsclient und Proxy aus, die Sie einsetzen möchten:

| Ebene | Beispielziele | Bestehenskriterien |
|---|---|---|
| **L0 Transport** | TrackMe, IP-/WebRTC-Leck-Testseiten, Header-Echo | Nur die Proxy-Exit-IP ist sichtbar; JA4 und HTTP/2 passen zum Chromium-Build; keine Proxy-Zugangsdaten in argv |
| **L1 Identität** | Lokaler Probe-Test, Sannysoft, Intoli, UA-CH-Prüfung | Keine Widersprüche zwischen UA, Client Hints, Plattform, GPU, Schriftarten, Bildschirm und Locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Keine Headless- oder `lie`-Marker; Fingerprint bleibt über Neuladen hinweg stabil |
| **L3 Automatisierung** | rebrowser, deviceandbrowserinfo, botd, CDP-Befehlsaudit | Keine Lecks durch `Runtime.enable`, Init-Skripte, Bindings oder `navigator.webdriver` |
| **L4 Verhalten** | Eingabetreue-Probe, Humanize-Traces, Live-Challenge-Smoke-Test | `isTrusted: true`-Ereignisse, natürliche Reihenfolge und Zeitabstände, realistische Zeigerkurven und Scroll-Verläufe |
| **L5 Stabilität** | Wiederholte Starts, Worker, Same-/Cross-Origin-Iframes, SDK-übergreifende Parität | Derselbe `seed` reproduziert in allen Kontexten einen identischen Fingerprint |

## Lokal reproduzieren

```bash
# Lokaler Benchmark (65 Hard-Probes + Prüfung der Seed-Sensitivität)
node checks/benchmark/run.mjs --headless --runs 5

# Vollständige Prüfung: lokale Probes + schnelles Set externer Detektoren (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Bewertungsübersicht aller gespeicherten Berichte anzeigen
node checks/benchmark/score.mjs checks/results/
```

- **Presets für `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (alle 11 externen Prüfer).
- **Bewertungssystem (0–100):** Jede kritische Abweichung (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` oder ein direktes Leck) deckelt die Gesamtwertung strikt auf `49 (F)`. Die Standard-Mindestpunktzahl für Releases beträgt `85`, und jeder Rückgang bei Stabilität oder Zielstatus blockiert die Freigabe als Regression.

Die vollständige Referenz zu CLI-Flags, JSON-Berichtsformat, manuellem Probe-Server (`serve.py`), Offline-Vergleich (`compare.py`) und Selbsttests steht in [`checks/README.md`](../../checks/README.md), der vollständige Probe-Katalog in [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) und die Checkup-Methode in [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
