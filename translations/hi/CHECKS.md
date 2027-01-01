# Ombra जाँच और सत्यापन

[← README पर वापस जाएँ (हिंदी)](README.md) · [पूर्ण बेंचमार्क संदर्भ (`checks/README.md`, EN)](../../checks/README.md) · [चेकअप पद्धति (`docs/stealth-checkup.md`, EN)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>भाषाएँ:</strong>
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
<a href="CHECKS.md"><strong>हिंदी</strong></a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

"100% अंडिटेक्टेबल" जैसे सामान्य दावे करने के बजाय, Ombra रिकॉर्ड की गई परिस्थितियों में एक दोहराई जा सकने वाली सत्यापन प्रक्रिया पर निर्भर करता है। [`checks/`](../../checks/README.md) डायरेक्टरी [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) की पद्धति को स्वचालित करती है और सत्यापित करने योग्य रिलीज़ JSON रिपोर्ट सहेजती है।

> किसी भी साइट पर वास्तविक परिणाम हमेशा एग्ज़िट IP की प्रतिष्ठा, क्षेत्र, प्रोफ़ाइल के इतिहास, डिटेक्टर के संस्करण और लॉन्च कॉन्फ़िगरेशन पर निर्भर करते हैं।

## वर्तमान बेंचमार्क परिणाम

| मोड | दायरा | स्कोर | ग्रेड | `L0` | `L1` | `L2` | `L3` | `L5` | कवरेज | निर्णय | रिपोर्ट |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | पूर्ण (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | पूर्ण (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## इंजन और SDK द्वारा नियंत्रित सतहें

| सतह / संकेत | स्टॉक Playwright | Ombra | कार्यान्वयन |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ इंजन पैच |
| `window.chrome` | हेडलेस में अनुपस्थित | पूर्ण ऑब्जेक्ट | सामान्य Chrome से मेल खाता है |
| `navigator.plugins` | हेडलेस में `0` | सुसंगत प्लगइन सेट | इंजन-स्तरीय |
| User-Agent और Client Hints | `HeadlessChrome`, ब्रांड विसंगति | `Google Chrome` + संरेखित `Sec-CH-UA*` | C++ UA और UA-CH पैच |
| CDP आर्टिफ़ैक्ट्स (`Runtime.enable`, `UtilityScript`) | डिटेक्टर्स द्वारा चिह्नित | इंजन द्वारा दबाया गया; SDK कभी `Runtime.enable` कॉल नहीं करता | इंजन पैच + इनवेरिएंट `SI-01` |
| WebRTC IP लीक | लोकल/होस्ट IP उजागर करता है | वास्तविक STUN भेजे बिना एग्ज़िट IP रिपोर्ट करता है | इंजन WebRTC पैच (`--webrtc-ip`) |
| TLS और HTTP/2 | सेटअप पर निर्भर | Chromium नेटवर्क स्टैक + `chrome-<major>` ClientHello प्रोफ़ाइल | इंजन TLS पर्सोना पैच |
| WebGL और WebGPU | सॉफ़्टवेयर रेंडरर / GPU विसंगति | एकीकृत WebGL/WebGPU सीमाएँ और एक्सटेंशन तालिकाएँ | इंजन GPU पैच |
| फ़ॉन्ट, लोकेल और टाइमज़ोन | होस्ट मान, `Intl` विचलन | सुसंगत फ़ॉन्ट तालिकाएँ, ICU लोकेल और टाइमज़ोन | इंजन फ़ॉन्ट और ICU पैच |
| इनपुट सिमुलेशन | कर्सर टेलीपोर्ट, तात्कालिक `fill()` | स्वाभाविक कर्व्स, टाइपिंग लय, स्क्रॉल फ़िज़िक्स | ब्राउज़र प्रोसेस में नेटिव `humanize` |
| फ़िंगरप्रिंट स्थिरता | बदल जाता है या होस्ट लीक करता है | रीस्टार्ट और फ़्रेम्स के पार प्रत्येक `seed` के लिए नियतात्मक | `seed` इंजन + स्थायी प्रोफ़ाइल |

## चेकअप की छह परतें (`L0`–`L5`)

किसी कॉन्फ़िगरेशन को रिलीज़ या डिप्लॉय करने से पहले, उसी सटीक इंजन बिल्ड, ऑटोमेशन क्लाइंट और प्रॉक्सी के विरुद्ध चेकअप की सभी छह परतें चलाएँ जिनका आप उपयोग करने जा रहे हैं:

| परत | उदाहरण लक्ष्य | उत्तीर्ण होने के मानदंड |
|---|---|---|
| **L0 ट्रांसपोर्ट** | TrackMe, IP/WebRTC लीक पेज, हेडर इको | केवल प्रॉक्सी एग्ज़िट IP दिखाई दे; JA4 और HTTP/2 Chromium बिल्ड से मेल खाएँ; argv में कोई प्रॉक्सी क्रेडेंशियल न हो |
| **L1 पहचान (आइडेंटिटी)** | लोकल प्रोब, Sannysoft, Intoli, UA-CH जाँच | UA, Client Hints, प्लेटफ़ॉर्म, GPU, फ़ॉन्ट, स्क्रीन और लोकेल के बीच कोई विरोधाभास न हो |
| **L2 फ़िंगरप्रिंट** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | कोई हेडलेस या `lie` मार्कर न हो; रीलोड करने पर फ़िंगरप्रिंट स्थिर रहे |
| **L3 ऑटोमेशन** | rebrowser, deviceandbrowserinfo, botd, CDP कमांड ऑडिट | `Runtime.enable`, इनिट-स्क्रिप्ट, बाइंडिंग या `navigator.webdriver` का कोई लीक न हो |
| **L4 व्यवहार** | इनपुट फ़िडेलिटी प्रोब, humanize ट्रेस, लाइव चैलेंज स्मोक | `isTrusted: true` इवेंट्स, स्वाभाविक क्रम और समय, यथार्थवादी पॉइंटर कर्व्स और स्क्रॉलिंग |
| **L5 स्थिरता** | बार-बार लॉन्च, वर्कर्स, समान/क्रॉस-ओरिजिन iframes, क्रॉस-SDK समानता | एक ही `seed` सभी संदर्भों में बिल्कुल समान फ़िंगरप्रिंट उत्पन्न करे |

## लोकल रूप से कैसे दोहराएँ

```bash
# लोकल बेंचमार्क (65 हार्ड प्रोब्स + seed संवेदनशीलता जाँच)
node checks/benchmark/run.mjs --headless --runs 5

# पूर्ण जाँच: लोकल प्रोब + तेज़ बाहरी डिटेक्टर सूट (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# सभी सहेजी गई रिपोर्टों का स्कोर सारांश देखें
node checks/benchmark/score.mjs checks/results/
```

- **`--external` प्रीसेट:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (सभी 11 बाहरी चेकर)।
- **स्कोरिंग प्रणाली (0–100):** कोई भी गंभीर विफलता (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` या सीधा लीक) कुल स्कोर को `49 (F)` पर सीमित कर देती है। डिफ़ॉल्ट रिलीज़ सीमा `85` है, और स्थिरता या लक्ष्य स्थिति में किसी भी गिरावट को रिग्रेशन मानकर रिलीज़ रोक दी जाती है।

CLI फ़्लैग्स, JSON रिपोर्ट प्रारूप, मैनुअल प्रोब (`serve.py`), ऑफ़लाइन तुलना (`compare.py`) और यूनिट टेस्ट का पूर्ण संदर्भ [`checks/README.md`](../../checks/README.md) में, संपूर्ण प्रोब सूची [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) में और विस्तृत पद्धति [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) में उपलब्ध है।
