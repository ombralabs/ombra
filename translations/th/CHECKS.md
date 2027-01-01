# การตรวจสอบและการยืนยันความถูกต้องของ Ombra

[← กลับไปที่ README (ไทย)](README.md) · [คู่มือเบนช์มาร์กฉบับเต็ม (`checks/README.md`, EN)](../../checks/README.md) · [วิธีการตรวจเช็กความแนบเนียน (`docs/stealth-checkup.md`, EN)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>ภาษา:</strong>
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
<a href="CHECKS.md"><strong>ไทย</strong></a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

แทนที่จะให้คำสัญญาแบบเหมารวมว่า "ตรวจจับไม่ได้ 100%" Ombra อาศัยขั้นตอนการตรวจสอบที่ทำซ้ำได้ภายใต้เงื่อนไขที่มีการบันทึกไว้ ไดเรกทอรี [`checks/`](../../checks/README.md) ทำให้ขั้นตอนจาก [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) ทำงานแบบอัตโนมัติและจัดเก็บรายงาน JSON ของรุ่นที่เผยแพร่เพื่อการตรวจสอบย้อนกลับ

> ผลลัพธ์จริงบนแต่ละเว็บไซต์ขึ้นอยู่กับชื่อเสียงของ IP ขาออก ภูมิภาค ประวัติของโปรไฟล์ เวอร์ชันของตัวตรวจจับ และการตั้งค่าการเปิดใช้งานเสมอ

## ผลลัพธ์เบนช์มาร์กล่าสุด

| โหมด | ขอบเขต | คะแนน | เกรด | `L0` | `L1` | `L2` | `L3` | `L5` | ความครอบคลุม | ผลสรุป | รายงาน |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | เต็มรูปแบบ (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | เต็มรูปแบบ (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## พื้นผิวและสัญญาณที่เอนจินและ SDK จัดการ

| พื้นผิว / สัญญาณ | Playwright ปกติ | Ombra | การนำไปใช้งาน |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | แพตช์เอนจินระดับ C++ |
| `window.chrome` | ไม่มีในโหมด headless | อ็อบเจกต์สมบูรณ์ | ตรงกับ Chrome ปกติ |
| `navigator.plugins` | `0` ในโหมด headless | ชุดปลั๊กอินที่สอดคล้องกัน | ระดับเอนจิน |
| User-Agent และ Client Hints | `HeadlessChrome`, แบรนด์ไม่ตรงกัน | `Google Chrome` + `Sec-CH-UA*` ที่สอดคล้องกัน | แพตช์ C++ สำหรับ UA และ UA-CH |
| ร่องรอย CDP (`Runtime.enable`, `UtilityScript`) | ถูกตัวตรวจจับจับได้ | ระงับโดยเอนจิน และ SDK ไม่เคยเรียก `Runtime.enable` | แพตช์เอนจิน + ข้อกำหนด `SI-01` |
| การรั่วไหลของ IP ผ่าน WebRTC | เปิดเผย local/host IP | รายงาน IP ขาออกโดยไม่ส่ง STUN จริง | แพตช์ WebRTC ของเอนจิน (`--webrtc-ip`) |
| TLS และ HTTP/2 | ขึ้นอยู่กับการตั้งค่า | สแต็กเครือข่าย Chromium + โปรไฟล์ ClientHello `chrome-<major>` | แพตช์โปรไฟล์ TLS ของเอนจิน |
| WebGL และ WebGPU | ตัวเรนเดอร์ซอฟต์แวร์ / GPU ไม่ตรงกัน | ขีดจำกัดและตารางส่วนขยาย WebGL/WebGPU ที่เป็นหนึ่งเดียวกัน | แพตช์ GPU ของเอนจิน |
| ฟอนต์ โลแคล และโซนเวลา | ค่าของเครื่องโฮสต์, `Intl` คลาดเคลื่อน | ตารางฟอนต์ โลแคล ICU และโซนเวลาที่สอดคล้องกัน | แพตช์ฟอนต์และ ICU ของเอนจิน |
| การจำลองอินพุต | เคอร์เซอร์วาร์ป, `fill()` ทันที | เส้นโค้งธรรมชาติ จังหวะการพิมพ์ ฟิสิกส์การเลื่อนหน้าจอ | ระบบ `humanize` เนทีฟในโพรเซสเบราว์เซอร์ |
| ความเสถียรของฟิงเกอร์พรินต์ | เปลี่ยนไปหรือรั่วไหลค่าของโฮสต์ | คงที่ตาม `seed` ข้ามการรีสตาร์ตและข้ามเฟรม | เอนจิน `seed` + โปรไฟล์ถาวร |

## การตรวจเช็กหกระดับ (`L0`–`L5`)

ก่อนเผยแพร่หรือนำการตั้งค่าไปใช้งานจริง ให้รันการตรวจเช็กทั้งหกระดับกับบิลด์เอนจิน ไคลเอนต์อัตโนมัติ และพร็อกซีตัวจริงที่คุณตั้งใจจะใช้:

| ระดับ | ตัวอย่างเป้าหมายทดสอบ | เกณฑ์ผ่าน |
|---|---|---|
| **L0 การรับส่งข้อมูล (Transport)** | TrackMe, หน้าทดสอบการรั่วไหล IP/WebRTC, หน้าสะท้อนเฮดเดอร์ | มองเห็นเฉพาะ IP ขาออกของพร็อกซี; JA4 และ HTTP/2 ตรงกับบิลด์ Chromium; ไม่มีข้อมูลรับรองพร็อกซีใน argv |
| **L1 อัตลักษณ์ (Identity)** | โพรบในเครื่อง, Sannysoft, Intoli, การตรวจ UA-CH | ไม่มีความขัดแย้งระหว่าง UA, Client Hints, แพลตฟอร์ม, GPU, ฟอนต์, หน้าจอ และโลแคล |
| **L2 ฟิงเกอร์พรินต์ (Fingerprint)** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | ไม่มีตัวบ่งชี้โหมด headless หรือ `lie`; ฟิงเกอร์พรินต์คงที่เมื่อรีโหลดหน้า |
| **L3 ระบบอัตโนมัติ (Automation)** | rebrowser, deviceandbrowserinfo, botd, การตรวจสอบคำสั่ง CDP | ไม่มีการรั่วไหลของ `Runtime.enable`, init-script, binding หรือ `navigator.webdriver` |
| **L4 พฤติกรรม (Behavior)** | โพรบความสมจริงของอินพุต, เทรซ humanize, การทดสอบด่านตรวจสอบจริง | อีเวนต์มี `isTrusted: true`, ลำดับและจังหวะเวลาเป็นธรรมชาติ, เส้นโค้งเคอร์เซอร์และการเลื่อนหน้าจอสมจริง |
| **L5 ความเสถียร (Stability)** | การเปิดซ้ำหลายครั้ง, worker, iframe โดเมนเดียวกัน/ข้ามโดเมน, ความเท่าเทียมข้าม SDK | `seed` เดิมสร้างฟิงเกอร์พรินต์ที่เหมือนกันทุกประการในทุกคอนเทกซ์ |

## วิธีทดสอบซ้ำในเครื่อง

```bash
# เบนช์มาร์กในเครื่อง (65 hard probes + การตรวจสอบความไวของ seed)
node checks/benchmark/run.mjs --headless --runs 5

# การตรวจสอบเต็มรูปแบบ: โพรบในเครื่อง + ชุดตัวตรวจจับภายนอกแบบเร็ว (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# ดูตารางสรุปคะแนนจากรายงานทั้งหมดที่บันทึกไว้
node checks/benchmark/score.mjs checks/results/
```

- **พรีเซ็ต `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (ตัวตรวจสอบภายนอกทั้ง 11 ตัว)
- **ระบบให้คะแนน (0–100):** ความล้มเหลววิกฤตใด ๆ (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` หรือการรั่วไหลโดยตรง) จะจำกัดคะแนนสูงสุดไว้ที่ `49 (F)` เกณฑ์ขั้นต่ำเริ่มต้นสำหรับการเผยแพร่คือ `85` และการลดลงของความเสถียรหรือสถานะเป้าหมายจะบล็อกการเผยแพร่ในฐานะการถดถอย (regression)

ดูคู่มือฉบับเต็มของแฟล็ก CLI รูปแบบรายงาน JSON โพรบแบบแมนนวล (`serve.py`) การเปรียบเทียบแบบออฟไลน์ (`compare.py`) และชุดทดสอบยูนิตได้ที่ [`checks/README.md`](../../checks/README.md) รายการโพรบทั้งหมดที่ [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) และรายละเอียดขั้นตอนวิธีที่ [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md)
