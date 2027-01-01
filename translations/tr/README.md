<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Lisans"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Sürüm"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Yıldızlar"></a>
</p>

<p align="center">
<a href="#kurulum"><strong>Kurulum</strong></a> ·
<a href="#hızlı-başlangıç">Hızlı başlangıç</a> ·
<a href="#kontroller-ve-benchmarklar">Kontroller</a> ·
<a href="#karşılaştırma">Karşılaştırma</a> ·
<a href="#sdk-ve-ekosistem">SDK ve belgeler</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Diller:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="../nl/README.md">Nederlands</a> ·
<a href="../pl/README.md">Polski</a> ·
<a href="../pt/README.md">Português</a> ·
<a href="../ro/README.md">Română</a> ·
<a href="README.md"><strong>Türkçe</strong></a> ·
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

<h3 align="center">C++ kaynak düzeyinde parmak izi kontrollerine ve yerleşik doğal girdi simülasyonuna sahip tamamen açık kaynaklı stealth Chromium.</h3>

<table><tr><td>
Bir başlatma bayrağı yığını ya da sayfa üzerine yapılan bir JavaScript enjeksiyonu değil. Parmak izi yamaları doğrudan C++ kaynak koduna derlenmiş ve doğal girdi simülasyonu tarayıcı sürecinin içinde çalışan gerçek, tamamen açık kaynaklı (<code>AGPL-3.0-only</code>) bir Chromium tarayıcısıdır. Yerel CDP üzerinden resmi Playwright ve Puppeteer için doğrudan yerine geçen başlatıcı — lisans anahtarı yok, hesap yok, oturum sınırı yok.
</td></tr></table>

- **Tamamen açık kaynaklı (`AGPL-3.0-only`)** — motor kaynak kodu, yerleşik girdi simülasyonu ve SDK'lar kayıt, lisans anahtarı veya oturum sınırı olmadan tamamen açıktır (kapalı kaynaklı ürünler için isteğe bağlı [Ticari Lisans](../../COMMERCIAL-LICENSE.md)).
- **Kaynak düzeyinde Chromium yamaları** — canvas, WebGL, WebGPU, ses, yazı tipleri, GPU, ekran, CSS medya sorguları, STUN sızıntısı olmadan WebRTC, TLS ClientHello, saat dilimi, yerel ayar ve otomasyon sinyallerinin kaldırılması (`navigator.webdriver`, `Runtime.enable`, headless işaretçileri).
- **Yerleşik doğal girdi simülasyonu (`humanize=True`)** — işaretçi yörüngeleri, hedefli tıklamalar, kendi kendini düzelten yazma ritmi ve kaydırma fiziği doğrudan Chromium içinde çalışır. SDK, proxy sarmalayıcıları olmadan düz ve doğal bir `Browser` nesnesi döndürür.
- **Otomatik kurulum ve doğrulama** — ilk başlatmada SDK [GitHub Releases](https://github.com/ombralabs/ombra/releases) üzerinden uyumlu bir derleme indirir ve Ed25519 imzası ile SHA-256 sağlama toplamını doğrular.
- **Kalıcı profiller ve güvenli proxy aktarıcı** — adlandırılmış profiller çerezleri, depolamayı ve `seed` değerini süreçler arası kilitleme ile korur; kimlik doğrulamalı HTTP/HTTPS/SOCKS5 proxy'leri yerel loopback aktarıcı üzerinden çalışır, böylece kimlik bilgileri CLI argümanlarında asla görünmez.

## Kurulum

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# İsteğe bağlı: proxy çıkışından saat dilimi/yerel ayarı otomatik algıla (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Veya Puppeteer ile (Puppeteer 25+ için Node.js 22.12+ gerekir):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# GitHub Packages (NuGet) üzerinde barındırılır — kaynak kurulumu için sdks/dotnet/README.md dosyasına bakın
dotnet add package Ombra --version 0.3.0
```

`playwright install chromium` komutunu çalıştırmak gerekmez. Playwright'tan geçiş yalnızca iki satır sürer:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Hızlı başlangıç

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright veya Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // veya "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Anti-bot korumalı siteler için** (kalıcı profil + konut tipi proxy + yerleşik `humanize`):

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

Parmak izi seçenekleri, ön ayarlar, Docker ve yapay zeka ajanı entegrasyonları için [Yapılandırma ve Humanize](../../docs/configuration.md), Linux ve konteyner ipuçları için [Sorun giderme](../../docs/troubleshooting.md) belgelerine bakın.

## Kontroller ve benchmarklar

Ombra; aktarım (`L0`), kimlik (`L1`), parmak izi dedektörleri (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), CDP/otomasyon sızıntıları (`L3`: rebrowser, deviceandbrowserinfo), davranış (`L4`) ve başlatmalar/bağlamlar arası kararlılık (`L5`) katmanlarını kapsayan tekrarlanabilir bir doğrulama paketiyle gelir:

| Mod | Kapsam | Puan | Not | `L0` | `L1` | `L2` | `L3` | `L5` | Kapsama | Sonuç | Rapor |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | tam (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | tam (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Yerel olarak çalıştırın: `node checks/benchmark/run.mjs --headless --runs 5` (dış hedefler için `--external fast` ekleyin). Gerçek dünya sonuçları her zaman çıkış IP itibarına, bölgeye, profil geçmişine ve başlatma ayarlarına bağlıdır.

→ **[Tam kontrol belgeleri: kapsanan yüzeyler, 6 katmanlı kontrol, yerel çalıştırma ve puanlama (`CHECKS.md`)](CHECKS.md)** · [Ayrıntılı benchmark başvurusu (`checks/README.md`, EN)](../../checks/README.md)

## Karşılaştırma

| Özellik | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Tarayıcı motoru | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Açık kaynak (motor + SDK) | Evet (`Apache-2.0`) | Evet (`MIT`) | Evet (`Apache-2.0`) | Evet (`MPL-2.0`) | MIT SDK, kapalı ikili dosya | **Evet (`AGPL-3.0-only` + Commercial)** |
| Hesap / anahtar / oturum sınırı | Yok | Yok | Yok | Yok | Lisans kontrolü / kademe sınırları | **Yok** |
| Değişiklik düzeyi | Yok | Sayfa içi JS enjeksiyonu | CDP / istemci yaması | C++ kaynak kodu (Firefox) | C++ kaynak kodu (Chromium) | **C++ kaynak kodu (Chromium)** |
| Otomasyon API'si | Playwright | Playwright | Yamalı Playwright | Playwright (Firefox) | Playwright / Puppeteer | **Resmi Playwright ve Puppeteer** |
| Tutarlı parmak izi `seed` değeri | Hayır | Hayır | Hayır | Evet | Evet | **Evet, profil ve eTLD+1 başına** |
| Tarayıcı içi yerleşik `humanize` | Hayır | Hayır | Hayır | İmleç yardımcısı | İstemci sarmalayıcısı | **Tarayıcı sürecinde yerleşik** |
| `Runtime.enable` / CDP sızıntı bastırma | Hayır | Hayır | Evet | Geçersiz (Firefox) | Evet | **Motor yaması + SDK değişmezleri** |
| CLI sızıntısı olmadan kimlik doğrulamalı proxy | Hayır | Hayır | Hayır | Hayır | Kısmi | **Yerel loopback aktarıcı** |
| Çevrimdışı profil yöneticisi (GUI) | Hayır | Hayır | Hayır | Hayır | Hayır | **Ombra Desktop (macOS, Linux, Windows)** |
| Playwright'tan geçiş | — | İçe aktarma değişikliği | İstemci değişimi | Motor değişimi | İçe aktarma değişikliği | **İçe aktarma ve `launch()` değişimi** |

## Nasıl çalışır

```mermaid
flowchart LR
    Script["Betiğiniz<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP köprüsü"]
    Relay["Yerel proxy aktarıcı<br/>kimlik doğrulama gerektiğinde"]
    Engine["Ombra Chromium<br/>C++ yamalı motor"]
    Client["Resmi istemci<br/>Playwright · Puppeteer"]
    Profile[("Profil<br/>seed · çerezler · depolama")]

    Script -->|"launch()"| SDK
    SDK -->|"doğrula + başlat"| Engine
    SDK -.->|"proxy kimlik doğrulama"| Relay
    Relay -.-> Engine
    SDK -->|"CDP üzerinden bağlan"| Client
    Script -->|"sayfa API'si"| Client
    Client -->|"loopback CDP"| Engine
    Engine --> Profile
```

`launch()` çağrıldığında SDK motoru doğrular (Ed25519 + SHA-256), profil dizinini kilitler, proxy kimlik bilgileri kullanıyorsa bellek içi bir loopback aktarıcı başlatır, Ombra Chromium'u yalnızca `127.0.0.1` adresine bağlı olarak çalıştırır ve sıfır başlangıç betiği, sıfır `Runtime.enable` çağrısı ve sıfır `Emulation.*` geçersiz kılma ile resmi Playwright veya Puppeteer istemcisini bağlar. Başlatma sonrasında betiğiniz doğrudan Chromium ile konuşur.

Değişmezler ve yaşam döngüsü ayrıntıları için [Mimari](../../docs/architecture.md) ve [SDK sözleşmesi (`v0.2`)](../../docs/sdk-contract.md) belgelerine bakın.

## SDK ve ekosistem

| Bileşen | Durum | Belgeler ve paketler |
|---|---|---|
| **Python SDK** | Alfa `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | Alfa `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | Alfa `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium motoru** | macOS ARM64 / Linux x64 / Windows x64 | SDK tarafından otomatik indirilir · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Çevrimdışı GUI profil yöneticisi (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Kurulum dosyaları](https://github.com/ombralabs/manager/releases) |

### Belgeler

- **[Kontroller ve benchmarklar (`CHECKS.md`)](CHECKS.md)** — kapsanan parmak izi yüzeyleri, 6 katmanlı doğrulama, sonuçlar ve CLI çalıştırıcısı ([tam EN sürüm](../../checks/README.md))
- **[Yapılandırma ve Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — doğal girdi ön ayarları, parmak izi alanları, motor bayrakları, Linux yazı tipleri, Docker ve yapay zeka ajanları
- **[Sorun giderme (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — Xvfb/headless engelleri, profiller, kanal sabitleme, macOS Gatekeeper, senkron Python beklemeleri
- **[Tüm belgeler (`docs/README.md`)](../../docs/README.md)** — mimari, SDK sözleşmesi, [gizlilik kontrolü yöntemi](../../docs/stealth-checkup.md), sürümleme ve [SDK dizini (`sdks/README.md`)](../../sdks/README.md)

## SSS

- **Bu bir Playwright çatalı mı?** Hayır — SDK, resmi Playwright veya Puppeteer istemcisini yerel CDP üzerinden Ombra Chromium'a bağlar; tüm konumlandırıcılar, beklemeler ve tipler standart kalır.
- **Ombra ücretsiz mi ve lisans anahtarına ihtiyacım var mı?** Evet — Ombra hesap, lisans anahtarı veya oturum sınırı olmaksızın [`AGPL-3.0-only`](../../LICENSE) altında tamamen açık kaynaklıdır. Kapalı kaynaklı ürünler için [Ticari Lisans](../../COMMERCIAL-LICENSE.md) mevcuttur (`admin@ombrabrowser.dev`).
- **Ombra Desktop'a ihtiyacım var mı?** Hayır — SDK motoru doğrudan başlatır (betikler, konteynerler ve CI için idealdir); [Ombra Desktop](https://github.com/ombralabs/manager) isteğe bağlı bir çevrimdışı GUI yöneticisidir.
- **Ombra her bot kontrolünden geçmeyi garanti eder mi?** Hayır — tespit, IP itibarına, bölgeye, profil geçmişine ve hedef site yapılandırmasına bağlıdır. Kendi yapılandırmanızı nesnel olarak ölçmek için [`CHECKS.md`](CHECKS.md) belgesini kullanın.
- **Ombra ne için geliştirildi?** Yetkili otomasyon, QA testi, izleme, araştırma ve yalıtılmış profil yönetimi için. Yetkisiz erişim ve kötüye kullanım desteklenmez.

## Güvenlik, katkı ve lisans

- **Güvenlik:** Ed25519 + SHA-256 ikili dosya doğrulaması, yalnızca loopback CDP (`127.0.0.1`), bellek içi proxy gizli bilgi yalıtımı, sıfır telemetri. Güvenlik açıklarını [SECURITY.md](../../SECURITY.md) üzerinden gizli biçimde bildirin.
- **Katkıda bulunma:** bkz. [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) ve [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Değişiklikleri yerel olarak `python3 tools/check_repo.py` ile doğrulayın.
- **Lisans:** [`AGPL-3.0-only`](../../LICENSE) ve isteğe bağlı [Ticari Lisans](../../COMMERCIAL-LICENSE.md) altında çift lisanslıdır. Üçüncü taraf bildirimleri için [NOTICE](../../NOTICE) dosyasına bakın.

## Bağlantılar

[Web sitesi](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Sürümler](https://github.com/ombralabs/ombra/releases) · [Değişiklik günlüğü](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
