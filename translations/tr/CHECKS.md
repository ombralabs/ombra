# Ombra Kontrolleri ve Doğrulama

[← README'ye dön (Türkçe)](README.md) · [Tam benchmark başvurusu (`checks/README.md`, EN)](../../checks/README.md) · [Gizlilik kontrolü yöntemi (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Diller:</strong>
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
<a href="CHECKS.md"><strong>Türkçe</strong></a> ·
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

Ombra, genelgeçer "%100 tespit edilemez" vaatleri vermek yerine kayıtlı koşullar altında tekrarlanabilir bir doğrulama prosedürüne dayanır. [`checks/`](../../checks/README.md) dizini, [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) belgesindeki yöntemi otomatikleştirir ve doğrulanabilir sürüm JSON raporlarını saklar.

> Herhangi bir sitedeki gerçek dünya sonuçları her zaman çıkış IP itibarına, bölgeye, profil geçmişine, dedektör sürümüne ve başlatma yapılandırmasına bağlıdır.

## Güncel benchmark sonuçları

| Mod | Kapsam | Puan | Not | `L0` | `L1` | `L2` | `L3` | `L5` | Kapsama | Sonuç | Rapor |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | tam (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | tam (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Motor ve SDK tarafından ele alınan yüzeyler

| Yüzey / sinyal | Standart Playwright | Ombra | Uygulama |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ motor yaması |
| `window.chrome` | headless modda eksik | tam nesne | Standart Chrome ile eşleşir |
| `navigator.plugins` | headless modda `0` | tutarlı eklenti kümesi | Motor düzeyinde |
| User-Agent ve Client Hints | `HeadlessChrome`, marka uyuşmazlığı | `Google Chrome` + hizalı `Sec-CH-UA*` | C++ UA ve UA-CH yaması |
| CDP izleri (`Runtime.enable`, `UtilityScript`) | dedektörler tarafından işaretlenir | motor tarafından bastırılır; SDK asla `Runtime.enable` çağırmaz | Motor yaması + `SI-01` değişmezi |
| WebRTC IP sızıntısı | yerel/ana makine IP'sini ifşa eder | gerçek STUN göndermeden çıkış IP'sini bildirir | Motor WebRTC yaması (`--webrtc-ip`) |
| TLS ve HTTP/2 | kuruluma bağlı | Chromium ağ yığını + `chrome-<major>` ClientHello profili | Motor TLS profili yaması |
| WebGL ve WebGPU | yazılım işleyici / GPU uyuşmazlığı | birleşik WebGL/WebGPU limitleri ve uzantı tabloları | Motor GPU yamaları |
| Yazı tipleri, yerel ayar ve saat dilimi | ana makine değerleri, `Intl` sapması | tutarlı yazı tipi tabloları, ICU yerel ayarı ve saat dilimi | Motor yazı tipi ve ICU yamaları |
| Girdi simülasyonu | imleç ışınlanması, anlık `fill()` | yerleşik eğriler, yazma ritmi, kaydırma fiziği | Tarayıcı sürecinde yerleşik `humanize` |
| Parmak izi kararlılığı | değişir veya ana makineyi sızdırır | yeniden başlatmalar ve çerçeveler boyunca `seed` başına deterministik | `seed` motoru + kalıcı profil |

## Kontrolün altı katmanı (`L0`–`L5`)

Bir yapılandırmayı yayımlamadan veya devreye almadan önce, kullanmayı planladığınız motor derlemesi, otomasyon istemcisi ve proxy ile altı kontrol katmanının tamamını çalıştırın:

| Katman | Örnek hedefler | Geçme kriterleri |
|---|---|---|
| **L0 Aktarım** | TrackMe, IP/WebRTC sızıntı sayfaları, başlık yankısı (header echo) | Yalnızca proxy çıkış IP'si görünür; JA4 ve HTTP/2 Chromium derlemesiyle eşleşir; argv içinde proxy kimlik bilgisi yoktur |
| **L1 Kimlik** | Yerel prob, Sannysoft, Intoli, UA-CH kontrolü | UA, Client Hints, platform, GPU, yazı tipleri, ekran ve yerel ayar arasında çelişki yoktur |
| **L2 Parmak İzi** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Headless veya `lie` işaretçisi yoktur; parmak izi sayfa yenilemelerinde sabit kalır |
| **L3 Otomasyon** | rebrowser, deviceandbrowserinfo, botd, CDP komut denetimi | `Runtime.enable`, başlangıç betiği (init-script), binding veya `navigator.webdriver` sızıntısı yoktur |
| **L4 Davranış** | Girdi doğruluğu probu, humanize izleri, canlı doğrulama testi | `isTrusted: true` olayları, doğal sıralama ve zamanlama, gerçekçi işaretçi eğrileri ve kaydırma |
| **L5 Kararlılık** | Tekrarlanan başlatmalar, worker'lar, aynı/farklı kaynaklı iframe'ler, SDK'lar arası denklik | Aynı `seed` tüm bağlamlarda birebir aynı parmak izini yeniden üretir |

## Yerel olarak nasıl yeniden üretilir

```bash
# Yerel benchmark (65 sert prob + seed duyarlılık kontrolü)
node checks/benchmark/run.mjs --headless --runs 5

# Tam kontrol: yerel problar + hızlı dış dedektör paketi (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Kaydedilmiş tüm raporların puan özetini görüntüle
node checks/benchmark/score.mjs checks/results/
```

- **`--external` ön ayarları:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (11 dış denetleyicinin tamamı).
- **Puanlama sistemi (0–100):** herhangi bir kritik ihlal (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` veya doğrudan bir sızıntı) puanı kesin olarak `49 (F)` ile sınırlar. Varsayılan sürüm eşiği `85`tir; kararlılıkta veya hedef durumunda herhangi bir düşüş, sürümü gerileme (regresyon) olarak engeller.

CLI bayrakları, JSON rapor biçimi, manuel prob (`serve.py`), çevrimdışı karşılaştırma (`compare.py`) ve birim testlerinin tam başvurusu [`checks/README.md`](../../checks/README.md), tam prob kataloğu [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) ve kontrol yöntemi [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) dosyalarında yer alır.
