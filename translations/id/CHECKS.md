# Pemeriksaan dan Verifikasi Ombra

[← Kembali ke README (Bahasa Indonesia)](README.md) · [Referensi benchmark lengkap (`checks/README.md`, EN)](../../checks/README.md) · [Metode pemeriksaan (`docs/stealth-checkup.md`, EN)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Bahasa:</strong>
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
<a href="CHECKS.md"><strong>Bahasa Indonesia</strong></a> ·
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

Alih-alih memberikan janji kosong "100% tidak terdeteksi", Ombra mengandalkan prosedur verifikasi yang dapat diulang dalam kondisi yang terdokumentasi. Direktori [`checks/`](../../checks/README.md) mengotomatiskan metode dari [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) dan menyimpan laporan JSON rilis yang dapat diverifikasi.

> Hasil di dunia nyata pada situs mana pun selalu bergantung pada reputasi IP keluar, wilayah, riwayat profil, versi detektor, dan konfigurasi peluncuran.

## Hasil benchmark terkini

| Mode | Cakupan | Skor | Nilai | `L0` | `L1` | `L2` | `L3` | `L5` | Liputan | Putusan | Laporan |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | penuh (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | penuh (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Permukaan yang ditangani oleh mesin dan SDK

| Permukaan / sinyal | Playwright standar | Ombra | Implementasi |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Patch mesin C++ |
| `window.chrome` | tidak ada di mode headless | objek lengkap | Sesuai dengan Chrome biasa |
| `navigator.plugins` | `0` di mode headless | set plugin yang selaras | Tingkat mesin |
| User-Agent dan Client Hints | `HeadlessChrome`, merek tidak cocok | `Google Chrome` + `Sec-CH-UA*` yang selaras | Patch C++ UA & UA-CH |
| Artefak CDP (`Runtime.enable`, `UtilityScript`) | ditandai oleh detektor | diredam oleh mesin; SDK tidak pernah memanggil `Runtime.enable` | Patch mesin + invarian `SI-01` |
| Kebocoran IP WebRTC | mengekspos IP lokal/host | melaporkan IP keluar tanpa mengirim STUN asli | Patch WebRTC mesin (`--webrtc-ip`) |
| TLS dan HTTP/2 | bergantung pada konfigurasi | stack jaringan Chromium + profil ClientHello `chrome-<major>` | Patch profil TLS mesin |
| WebGL dan WebGPU | renderer perangkat lunak / GPU tidak cocok | batas WebGL/WebGPU dan tabel ekstensi terpadu | Patch GPU mesin |
| Font, locale, dan zona waktu | nilai host, ketidaksesuaian `Intl` | tabel font, locale ICU, dan zona waktu yang konsisten | Patch font & ICU mesin |
| Simulasi input | teleportasi kursor, `fill()` instan | kurva alami, irama mengetik, fisika scroll | `humanize` native di proses browser |
| Stabilitas fingerprint | berubah atau membocorkan host | deterministik per `seed` di seluruh restart dan frame | Mesin `seed` + profil persisten |

## Enam lapisan pemeriksaan (`L0`–`L5`)

Sebelum merilis atau men-deploy konfigurasi, jalankan seluruh enam lapisan pemeriksaan pada build mesin, klien otomatisasi, dan proksi persis seperti yang akan Anda gunakan:

| Lapisan | Contoh target | Kriteria lulus |
|---|---|---|
| **L0 Transport** | TrackMe, halaman uji kebocoran IP/WebRTC, echo header | Hanya IP keluar proksi yang terlihat; JA4 dan HTTP/2 cocok dengan build Chromium; tidak ada kredensial proksi di argv |
| **L1 Identity** | Probe lokal, Sannysoft, Intoli, uji UA-CH | Tidak ada kontradiksi antara UA, Client Hints, platform, GPU, font, layar, dan locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Tidak ada penanda headless atau `lie`; fingerprint tetap stabil di setiap muat ulang |
| **L3 Automation** | rebrowser, deviceandbrowserinfo, botd, audit perintah CDP | Tidak ada kebocoran `Runtime.enable`, init-script, binding, atau `navigator.webdriver` |
| **L4 Behavior** | Probe ketepatan input, jejak humanize, uji cepat tantangan langsung | Event dengan `isTrusted: true`, urutan dan jeda waktu alami, kurva kursor dan pengguliran realistis |
| **L5 Stability** | Peluncuran berulang, worker, iframe same/cross-origin, kesetaraan lintas SDK | `seed` yang sama menghasilkan fingerprint identik di semua konteks |

## Cara mereproduksi secara lokal

```bash
# Benchmark lokal (65 hard probe + pemeriksaan sensitivitas seed)
node checks/benchmark/run.mjs --headless --runs 5

# Pemeriksaan lengkap: probe lokal + rangkaian detektor eksternal cepat (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Lihat ringkasan skor untuk seluruh laporan yang tersimpan
node checks/benchmark/score.mjs checks/results/
```

- **Preset `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (seluruh 11 pemeriksa eksternal).
- **Sistem penilaian (0–100):** setiap kegagalan kritis (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02`, atau kebocoran langsung) membatasi skor secara ketat pada `49 (F)`. Ambang batas rilis default adalah `85`, dan setiap penurunan stabilitas atau status target memblokir rilis sebagai regresi.

Referensi lengkap flag CLI, format laporan JSON, probe manual (`serve.py`), perbandingan offline (`compare.py`), dan pengujian unit tersedia di [`checks/README.md`](../../checks/README.md), katalog probe lengkap di [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md), dan panduan metodologi di [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
