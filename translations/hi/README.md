<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="लाइसेंस"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="रिलीज़"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="स्टार्स"></a>
</p>

<p align="center">
<a href="#इंस्टॉलेशन"><strong>इंस्टॉलेशन</strong></a> ·
<a href="#त्वरित-शुरुआत">त्वरित शुरुआत</a> ·
<a href="#जाँच-और-बेंचमार्क">जाँच</a> ·
<a href="#तुलना">तुलना</a> ·
<a href="#sdk-और-इकोसिस्टम">SDK और दस्तावेज़</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>भाषाएँ:</strong>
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
<a href="../tr/README.md">Türkçe</a> ·
<a href="../uk/README.md">Українська</a> ·
<a href="../vi/README.md">Tiếng Việt</a> ·
<a href="../id/README.md">Bahasa Indonesia</a> ·
<a href="../zh-Hans/README.md">简体中文</a> ·
<a href="../zh-Hant/README.md">繁體中文</a> ·
<a href="../ja/README.md">日本語</a> ·
<a href="../ko/README.md">한국어</a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="README.md"><strong>हिंदी</strong></a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">C++ सोर्स-लेवल फ़िंगरप्रिंट नियंत्रण और नेटिव मानवीकृत इनपुट के साथ पूरी तरह ओपन-सोर्स स्टेल्थ Chromium।</h3>

<table><tr><td>
यह न तो लॉन्च फ़्लैग्स का कोई बंडल है और न ही पेज के ऊपर JavaScript इंजेक्शन। यह एक वास्तविक, पूरी तरह ओपन-सोर्स Chromium ब्राउज़र (<code>AGPL-3.0-only</code>) है जिसमें फ़िंगरप्रिंट पैच C++ सोर्स कोड में कंपाइल किए गए हैं और मानवीकृत इनपुट सीधे ब्राउज़र प्रोसेस के भीतर चलता है। लोकल CDP के माध्यम से आधिकारिक Playwright और Puppeteer के लिए सीधा ड्रॉप-इन लॉन्च विकल्प — बिना किसी लाइसेंस कुंजी, खाते या सेशन सीमा के।
</td></tr></table>

- **पूरी तरह ओपन सोर्स (`AGPL-3.0-only`)** — इंजन का सोर्स कोड, नेटिव इनपुट सिमुलेशन और SDK पूरी तरह खुले हैं, बिना किसी साइन-अप, लाइसेंस कुंजी या सेशन सीमा के (क्लोज़्ड-सोर्स उत्पादों के लिए वैकल्पिक [कमर्शियल लाइसेंस](../../COMMERCIAL-LICENSE.md) उपलब्ध है)।
- **सोर्स-लेवल Chromium पैच** — canvas, WebGL, WebGPU, ऑडियो, फ़ॉन्ट, GPU, स्क्रीन, CSS मीडिया क्वेरी, STUN लीक के बिना WebRTC, TLS ClientHello, टाइमज़ोन, लोकेल, और ऑटोमेशन संकेतों को हटाना (`navigator.webdriver`, `Runtime.enable`, हेडलेस मार्कर)।
- **नेटिव मानवीकृत इनपुट (`humanize=True`)** — पॉइंटर ट्रैजेक्टरी, लक्षित क्लिक, टाइपो स्व-सुधार के साथ टाइपिंग लय, और स्क्रॉल फ़िज़िक्स सीधे Chromium के भीतर चलते हैं। SDK बिना किसी प्रॉक्सी रैपर के एक सामान्य नेटिव `Browser` लौटाता है।
- **स्वचालित इंस्टॉलेशन और सत्यापन** — पहली बार लॉन्च होने पर, SDK [GitHub Releases](https://github.com/ombralabs/ombra/releases) से एक संगत बिल्ड डाउनलोड करता है और उसके Ed25519 हस्ताक्षर तथा SHA-256 चेकसम को सत्यापित करता है।
- **स्थायी प्रोफ़ाइल और सुरक्षित प्रॉक्सी रिले** — नामित प्रोफ़ाइल क्रॉस-प्रोसेस लॉकिंग के साथ कुकीज़, स्टोरेज और `seed` को सुरक्षित रखती हैं; प्रमाणीकरण वाले HTTP/HTTPS/SOCKS5 प्रॉक्सी लोकल लूपबैक रिले के माध्यम से चलते हैं ताकि क्रेडेंशियल्स कभी CLI आर्ग्यूमेंट्स में न दिखें।

## इंस्टॉलेशन

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# वैकल्पिक: प्रॉक्सी एग्ज़िट से टाइमज़ोन/लोकेल का स्वतः पता लगाना (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# या Puppeteer के साथ (Puppeteer 25+ के लिए Node.js 22.12+ आवश्यक है):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# GitHub Packages (NuGet) पर होस्ट किया गया — सोर्स सेटअप के लिए sdks/dotnet/README.md देखें
dotnet add package Ombra --version 0.3.0
```

`playwright install chromium` चलाने की आवश्यकता नहीं है। Playwright से माइग्रेशन में केवल दो पंक्तियाँ लगती हैं:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## त्वरित शुरुआत

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright या Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // या "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**एंटी-बॉट सुरक्षा वाली साइटों के लिए** (स्थायी प्रोफ़ाइल + रेज़िडेंशियल प्रॉक्सी + नेटिव `humanize`):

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

फ़िंगरप्रिंट विकल्पों, प्रीसेट, Docker और AI एजेंट एकीकरण के लिए [कॉन्फ़िगरेशन और Humanize](../../docs/configuration.md) देखें, या Linux और कंटेनर सुझावों के लिए [समस्या निवारण](../../docs/troubleshooting.md) पढ़ें।

## जाँच और बेंचमार्क

Ombra एक दोहराई जा सकने वाली सत्यापन प्रणाली के साथ आता है जो ट्रांसपोर्ट (`L0`), पहचान (`L1`), फ़िंगरप्रिंट डिटेक्टर्स (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), CDP/ऑटोमेशन लीक (`L3`: rebrowser, deviceandbrowserinfo), व्यवहार (`L4`), और क्रॉस-लॉन्च/क्रॉस-कॉन्टेक्स्ट स्थिरता (`L5`) को कवर करती है:

| मोड | दायरा | स्कोर | ग्रेड | `L0` | `L1` | `L2` | `L3` | `L5` | कवरेज | निर्णय | रिपोर्ट |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | पूर्ण (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | पूर्ण (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

लोकल रूप से चलाएँ: `node checks/benchmark/run.mjs --headless --runs 5` (बाहरी लक्ष्यों के लिए `--external fast` जोड़ें)। वास्तविक परिणाम हमेशा एग्ज़िट IP की प्रतिष्ठा, क्षेत्र, प्रोफ़ाइल के इतिहास और लॉन्च सेटिंग्स पर निर्भर करते हैं।

→ **[पूर्ण जाँच दस्तावेज़: नियंत्रित सतहें, 6-परत चेकअप, लोकल संचालन और स्कोरिंग प्रणाली (`CHECKS.md`)](CHECKS.md)** · [विस्तृत बेंचमार्क संदर्भ (`checks/README.md`, EN)](../../checks/README.md)

## तुलना

| विशेषता | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| ब्राउज़र इंजन | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| ओपन सोर्स (इंजन + SDK) | हाँ (`Apache-2.0`) | हाँ (`MIT`) | हाँ (`Apache-2.0`) | हाँ (`MPL-2.0`) | MIT SDK, क्लोज़्ड बाइनरी | **हाँ (`AGPL-3.0-only` + Commercial)** |
| खाते / कुंजियाँ / सेशन सीमाएँ | कोई नहीं | कोई नहीं | कोई नहीं | कोई नहीं | लाइसेंस जाँच / प्लान सीमाएँ | **कोई नहीं** |
| संशोधन स्तर | कोई नहीं | इन-पेज JS इंजेक्शन | CDP / क्लाइंट पैच | C++ सोर्स (Firefox) | C++ सोर्स (Chromium) | **C++ सोर्स (Chromium)** |
| ऑटोमेशन API | Playwright | Playwright | पैच किया गया Playwright | Playwright (Firefox) | Playwright / Puppeteer | **आधिकारिक Playwright और Puppeteer** |
| सुसंगत फ़िंगरप्रिंट `seed` | नहीं | नहीं | नहीं | हाँ | हाँ | **हाँ, प्रति प्रोफ़ाइल और eTLD+1** |
| ब्राउज़र में नेटिव `humanize` | नहीं | नहीं | नहीं | कर्सर हेल्पर | क्लाइंट रैपर | **ब्राउज़र प्रोसेस में अंतर्निहित** |
| `Runtime.enable` / CDP लीक दमन | नहीं | नहीं | हाँ | N/A (Firefox) | हाँ | **इंजन पैच + SDK इनवेरिएंट्स** |
| CLI लीक के बिना प्रमाणीकृत प्रॉक्सी | नहीं | नहीं | नहीं | नहीं | आंशिक | **लोकल लूपबैक रिले** |
| ऑफ़लाइन GUI प्रोफ़ाइल मैनेजर | नहीं | नहीं | नहीं | नहीं | नहीं | **Ombra Desktop (macOS, Linux, Windows)** |
| Playwright से माइग्रेशन | — | इम्पोर्ट बदलें | क्लाइंट बदलें | इंजन बदलें | इम्पोर्ट बदलें | **इम्पोर्ट और `launch()` बदलें** |

## यह कैसे काम करता है

```mermaid
flowchart LR
    Script["आपकी स्क्रिप्ट<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + CDP ब्रिज"]
    Relay["लोकल प्रॉक्सी रिले<br/>जब प्रमाणीकरण आवश्यक हो"]
    Engine["Ombra Chromium<br/>C++-पैच किया गया इंजन"]
    Client["नेटिव क्लाइंट<br/>Playwright · Puppeteer"]
    Profile[("प्रोफ़ाइल<br/>seed · cookies · स्टोरेज")]

    Script -->|"launch()"| SDK
    SDK -->|"सत्यापन + लॉन्च"| Engine
    SDK -.->|"प्रॉक्सी प्रमाणीकरण"| Relay
    Relay -.-> Engine
    SDK -->|"CDP पर कनेक्ट"| Client
    Script -->|"page API"| Client
    Client -->|"लूपबैक CDP"| Engine
    Engine --> Profile
```

`launch()` कॉल करने पर, SDK इंजन को सत्यापित करता है (Ed25519 + SHA-256), प्रोफ़ाइल डायरेक्टरी को लॉक करता है, यदि प्रॉक्सी में क्रेडेंशियल्स हों तो मेमोरी में लोकल लूपबैक रिले शुरू करता है, Ombra Chromium को सख्ती से `127.0.0.1` पर लॉन्च करता है, और बिना किसी init-script, बिना `Runtime.enable` और बिना `Emulation.*` ओवरराइड के आधिकारिक Playwright या Puppeteer क्लाइंट को अटैच करता है। लॉन्च के बाद आपकी स्क्रिप्ट सीधे Chromium से संवाद करती है।

इनवेरिएंट्स और जीवनचक्र विवरण के लिए [आर्किटेक्चर](../../docs/architecture.md) और [SDK अनुबंध (`v0.2`)](../../docs/sdk-contract.md) देखें।

## SDK और इकोसिस्टम

| घटक | स्थिति | दस्तावेज़ और पैकेज |
|---|---|---|
| **Python SDK** | अल्फ़ा `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **Node.js / TypeScript SDK** | अल्फ़ा `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **C# / .NET SDK** | अल्फ़ा `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Ombra Chromium इंजन** | macOS ARM64 / Linux x64 / Windows x64 | SDK द्वारा स्वतः डाउनलोड · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | ऑफ़लाइन GUI प्रोफ़ाइल मैनेजर (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [इंस्टॉलर](https://github.com/ombralabs/manager/releases) |

### दस्तावेज़

- **[जाँच और बेंचमार्क (`CHECKS.md`)](CHECKS.md)** — नियंत्रित फ़िंगरप्रिंट सतहें, 6-परत सत्यापन, परिणाम और CLI रनर ([पूर्ण संस्करण EN](../../checks/README.md))
- **[कॉन्फ़िगरेशन और Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — मानवीकृत इनपुट प्रीसेट, फ़िंगरप्रिंट फ़ील्ड, इंजन फ़्लैग्स, Linux फ़ॉन्ट, Docker और AI एजेंट
- **[समस्या निवारण (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — Xvfb/हेडलेस ब्लॉक, प्रोफ़ाइल, चैनल पिन, macOS Gatekeeper, सिंक्रोनस Python प्रतीक्षा
- **[सभी दस्तावेज़ (`docs/README.md`)](../../docs/README.md)** — आर्किटेक्चर, SDK अनुबंध, [स्टेल्थ चेकअप पद्धति](../../docs/stealth-checkup.md), संस्करण नियम और [SDK सूचकांक (`sdks/README.md`)](../../sdks/README.md)

## अक्सर पूछे जाने वाले प्रश्न (FAQ)

- **क्या यह Playwright का फ़ॉर्क है?** नहीं — SDK लोकल CDP के माध्यम से आधिकारिक Playwright या Puppeteer को Ombra Chromium से जोड़ता है; सभी लोकेटर, वेट्स और टाइप मानक रहते हैं।
- **क्या Ombra मुफ़्त है, और क्या मुझे लाइसेंस कुंजी चाहिए?** हाँ — Ombra [`AGPL-3.0-only`](../../LICENSE) के अंतर्गत पूरी तरह ओपन सोर्स है, बिना किसी खाते, लाइसेंस कुंजी या सेशन सीमा के। क्लोज़्ड-सोर्स उत्पादों के लिए [कमर्शियल लाइसेंस](../../COMMERCIAL-LICENSE.md) उपलब्ध है (`admin@ombrabrowser.dev`)।
- **क्या मुझे Ombra Desktop की आवश्यकता है?** नहीं — SDK इंजन को सीधे लॉन्च करता है (स्क्रिप्ट्स, कंटेनर्स और CI के लिए उपयुक्त); [Ombra Desktop](https://github.com/ombralabs/manager) एक वैकल्पिक ऑफ़लाइन GUI मैनेजर है।
- **क्या Ombra हर बॉट जाँच को पार करने की गारंटी देता है?** नहीं — डिटेक्शन IP प्रतिष्ठा, क्षेत्र, प्रोफ़ाइल इतिहास और टारगेट सेटअप पर निर्भर करता है। अपने सटीक कॉन्फ़िगरेशन को वस्तुनिष्ठ रूप से मापने के लिए [जाँच दस्तावेज़](CHECKS.md) का उपयोग करें।
- **Ombra किस लिए बनाया गया है?** अधिकृत ऑटोमेशन, QA परीक्षण, मॉनिटरिंग, अनुसंधान और पृथक प्रोफ़ाइल प्रबंधन के लिए। अनधिकृत एक्सेस और दुरुपयोग समर्थित नहीं हैं।

## सुरक्षा, योगदान और लाइसेंस

- **सुरक्षा:** Ed25519 + SHA-256 बाइनरी सत्यापन, केवल लूपबैक CDP (`127.0.0.1`), मेमोरी में प्रॉक्सी गोपनीयता अलगाव, शून्य टेलीमेट्री। सुरक्षा खामियों की गोपनीय रिपोर्ट [SECURITY.md](../../SECURITY.md) के माध्यम से करें।
- **योगदान:** [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) और [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md) देखें। बदलावों को लोकल रूप से `python3 tools/check_repo.py` से सत्यापित करें।
- **लाइसेंस:** [`AGPL-3.0-only`](../../LICENSE) और वैकल्पिक [कमर्शियल लाइसेंस](../../COMMERCIAL-LICENSE.md) के तहत ड्यूल-लाइसेंस्ड। थर्ड-पार्टी विवरण के लिए [NOTICE](../../NOTICE) देखें।

## लिंक

[वेबसाइट](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [रिलीज़](https://github.com/ombralabs/ombra/releases) · [चेंजलॉग](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
