# Mga Pagsusuri at Pag-verify ng Ombra

[← Bumalik sa README (Filipino)](README.md) · [Kumpletong sanggunian ng benchmark (`checks/README.md`, EN)](../../checks/README.md) · [Paraan ng checkup (`docs/stealth-checkup.md`, EN)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Mga wika:</strong>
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
<a href="../uk/CHECKS.md">Українська</a> ·
<a href="../vi/CHECKS.md">Tiếng Việt</a> ·
<a href="../id/CHECKS.md">Bahasa Indonesia</a> ·
<a href="../zh-Hans/CHECKS.md">简体中文</a> ·
<a href="../zh-Hant/CHECKS.md">繁體中文</a> ·
<a href="../ja/CHECKS.md">日本語</a> ·
<a href="../ko/CHECKS.md">한국어</a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="CHECKS.md"><strong>Filipino</strong></a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Sa halip na magbigay ng malawakang pangakong "100% undetectable", nakabatay ang Ombra sa isang mauulit na pamamaraan ng pag-verify sa ilalim ng mga nakatalang kondisyon. Ginagawang awtomatiko ng direktoryong [`checks/`](../../checks/README.md) ang pamamaraan mula sa [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) at iniimbak nito ang mga mabe-verify na JSON na ulat ng release.

> Palaging nakadepende ang aktwal na resulta sa anumang site sa reputasyon ng exit IP, rehiyon, kasaysayan ng profile, bersyon ng detector, at konpigurasyon ng pag-launch.

## Kasalukuyang resulta ng mga benchmark

| Mode | Saklaw | Marka | Grado | `L0` | `L1` | `L2` | `L3` | `L5` | Sakop | Hatol | Ulat |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | buo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | buo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Mga surface na pinangangasiwaan ng engine at SDK

| Surface / signal | Stock na Playwright | Ombra | Implementasyon |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ engine patch |
| `window.chrome` | nawawala sa headless | kumpletong object | Katugma ng karaniwang Chrome |
| `navigator.plugins` | `0` sa headless | magkatugmang hanay ng plugin | Antas ng engine |
| User-Agent at Client Hints | `HeadlessChrome`, hindi tugmang brand | `Google Chrome` + magkatugmang `Sec-CH-UA*` | C++ UA at UA-CH patch |
| Mga CDP artifact (`Runtime.enable`, `UtilityScript`) | napupuna ng mga detector | sinusugpo ng engine; hindi kailanman tumatawag ang SDK ng `Runtime.enable` | Engine patch + invariant `SI-01` |
| WebRTC IP leak | naglalantad ng lokal/host IP | nag-uulat ng exit IP nang hindi nagpapadala ng totoong STUN | WebRTC patch ng engine (`--webrtc-ip`) |
| TLS at HTTP/2 | nakadepende sa setup | Chromium network stack + `chrome-<major>` ClientHello profile | TLS persona patch ng engine |
| WebGL at WebGPU | software renderer / hindi tugmang GPU | pinag-isang limitasyon at talahanayan ng extension para sa WebGL/WebGPU | Mga GPU patch ng engine |
| Mga font, locale, at timezone | mga halaga ng host, pagkakaiba sa `Intl` | magkakatugmang talahanayan ng font, ICU locale, at timezone | Mga font at ICU patch ng engine |
| Simulasyon ng input | biglaang paglipat ng cursor, instant na `fill()` | mga natural na kurba, ritmo ng pag-type, pisika ng pag-scroll | Native na `humanize` sa proseso ng browser |
| Katatagan ng fingerprint | nagbabago o naglalabas ng data ng host | deterministic bawat `seed` sa bawat restart at frame | `seed` engine + persistent na profile |

## Anim na layer ng checkup (`L0`–`L5`)

Bago mag-release o mag-deploy ng isang konpigurasyon, patakbuhin ang lahat ng anim na layer ng checkup laban sa eksaktong build ng engine, automation client, at proxy na gagamitin mo:

| Layer | Mga halimbawang target | Pamantayan sa pagpasa |
|---|---|---|
| **L0 Transport** | TrackMe, mga pahina ng IP/WebRTC leak, header echo | Tanging ang exit IP ng proxy ang nakikita; tugma ang JA4 at HTTP/2 sa build ng Chromium; walang kredensyal ng proxy sa argv |
| **L1 Identity** | Lokal na probe, Sannysoft, Intoli, pagsusuri ng UA-CH | Walang salungatan sa pagitan ng UA, Client Hints, platform, GPU, mga font, screen, at locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Walang headless o `lie` marker; nananatiling matatag ang fingerprint sa bawat pag-reload |
| **L3 Automation** | rebrowser, deviceandbrowserinfo, botd, audit ng mga utos ng CDP | Walang leak ng `Runtime.enable`, init-script, binding, o `navigator.webdriver` |
| **L4 Behavior** | Probe ng katumpakan ng input, mga trace ng humanize, live challenge smoke | Mga event na may `isTrusted: true`, natural na pagkakasunod-sunod at tiyempo, makatotohanang kurba ng pointer at pag-scroll |
| **L5 Stability** | Paulit-ulit na pag-launch, mga worker, same/cross-origin iframe, pagkakapareho sa iba't ibang SDK | Ang parehong `seed` ay nagbubunga ng eksaktong parehong fingerprint sa lahat ng context |

## Paano ulitin nang lokal

```bash
# Lokal na benchmark (65 hard probe + pagsusuri sa sensitivity ng seed)
node checks/benchmark/run.mjs --headless --runs 5

# Buong pagsusuri: lokal na probe + mabilisang suite ng panlabas na detector (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Tingnan ang buod ng mga marka para sa lahat ng nakaimbak na ulat
node checks/benchmark/score.mjs checks/results/
```

- **Mga preset ng `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (lahat ng 11 panlabas na checker).
- **Sistema ng pagmamarka (0–100):** anumang kritikal na kabiguan (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02`, o direktang leak) ay mahigpit na naglilimita sa marka sa `49 (F)`. Ang default na hangganan para sa release ay `85`, at anumang pagbaba sa katatagan o status ng target ay humaharang sa release bilang regression.

Ang kumpletong sanggunian ng mga CLI flag, format ng JSON na ulat, manual na probe (`serve.py`), offline na paghahambing (`compare.py`), at mga unit test ay nasa [`checks/README.md`](../../checks/README.md), ang kumpletong catalog ng mga probe ay nasa [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md), at ang buong metodolohiya ay nasa [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
