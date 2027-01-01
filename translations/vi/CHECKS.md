# Kiểm tra và xác minh Ombra

[← Quay lại README (Tiếng Việt)](README.md) · [Tài liệu tham chiếu benchmark đầy đủ (`checks/README.md`, EN)](../../checks/README.md) · [Phương pháp kiểm tra stealth (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Ngôn ngữ:</strong>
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
<a href="CHECKS.md"><strong>Tiếng Việt</strong></a> ·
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

Thay vì đưa ra những lời hứa chung chung kiểu "100% không thể bị phát hiện", Ombra dựa trên một quy trình xác minh có thể lặp lại dưới các điều kiện được ghi nhận rõ ràng. Thư mục [`checks/`](../../checks/README.md) tự động hóa quy trình trong [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) và lưu trữ các báo cáo JSON có thể kiểm chứng cho từng bản phát hành.

> Kết quả thực tế trên bất kỳ trang web nào luôn phụ thuộc vào độ uy tín của IP đầu ra, khu vực địa lý, lịch sử hồ sơ, phiên bản hệ thống phát hiện và cấu hình khởi chạy.

## Kết quả đánh giá hiệu năng hiện tại

| Chế độ | Phạm vi | Điểm | Hạng | `L0` | `L1` | `L2` | `L3` | `L5` | Độ phủ | Kết luận | Báo cáo |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | đầy đủ (`fast` bên ngoài) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | đầy đủ (`fast` bên ngoài) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Các bề mặt được engine và SDK xử lý

| Bề mặt / tín hiệu | Playwright mặc định | Ombra | Cách triển khai |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Bản vá engine C++ |
| `window.chrome` | thiếu trong headless | đối tượng đầy đủ | Khớp với Chrome thông thường |
| `navigator.plugins` | `0` trong headless | tập plugin nhất quán | Cấp engine |
| User-Agent và Client Hints | `HeadlessChrome`, lệch thương hiệu | `Google Chrome` + đồng bộ `Sec-CH-UA*` | Bản vá UA & UA-CH bằng C++ |
| Dấu vết CDP (`Runtime.enable`, `UtilityScript`) | bị bộ phát hiện gắn cờ | engine triệt tiêu; SDK không bao giờ gọi `Runtime.enable` | Bản vá engine + bất biến `SI-01` |
| Rò rỉ IP WebRTC | lộ IP cục bộ / máy chủ | báo cáo IP đầu ra mà không gửi gói STUN thật | Bản vá WebRTC của engine (`--webrtc-ip`) |
| TLS và HTTP/2 | tùy vào môi trường | ngăn xếp mạng Chromium + hồ sơ ClientHello `chrome-<major>` | Bản vá hồ sơ TLS của engine |
| WebGL và WebGPU | bộ kết xuất phần mềm / lệch GPU | giới hạn WebGL/WebGPU và bảng mở rộng thống nhất | Các bản vá GPU của engine |
| Phông chữ, ngôn ngữ vùng và múi giờ | dùng giá trị máy chủ, lệch `Intl` | bảng phông chữ, ngôn ngữ vùng ICU và múi giờ nhất quán | Các bản vá phông chữ & ICU của engine |
| Mô phỏng thao tác người dùng | con trỏ nhảy tức thời, `fill()` tức thì | đường cong gốc, nhịp gõ phím, vật lý cuộn trang | `humanize` gốc trong tiến trình trình duyệt |
| Độ ổn định fingerprint | thay đổi hoặc lộ máy chủ | tất định theo `seed` qua các lần khởi động lại và khung trang | Cơ chế `seed` của engine + hồ sơ bền vững |

## Sáu lớp kiểm tra (`L0`–`L5`)

Trước khi phát hành hoặc triển khai một cấu hình, hãy chạy đủ cả sáu lớp kiểm tra với đúng bản dựng engine, client tự động hóa và proxy mà bạn dự định sử dụng:

| Lớp | Mục tiêu ví dụ | Tiêu chí đạt |
|---|---|---|
| **L0 Truyền tải (Transport)** | TrackMe, các trang kiểm tra rò rỉ IP/WebRTC, trang phản hồi header | Chỉ hiển thị IP đầu ra của proxy; JA4 và HTTP/2 khớp với bản dựng Chromium; không lộ thông tin xác thực proxy trong argv |
| **L1 Danh tính (Identity)** | Probe cục bộ, Sannysoft, Intoli, kiểm tra UA-CH | Không có mâu thuẫn giữa UA, Client Hints, nền tảng, GPU, phông chữ, màn hình và ngôn ngữ vùng |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Không có dấu hiệu headless hay `lie`; fingerprint giữ nguyên ổn định qua các lần tải lại trang |
| **L3 Tự động hóa (Automation)** | rebrowser, deviceandbrowserinfo, botd, kiểm toán lệnh CDP | Không có rò rỉ `Runtime.enable`, init-script, binding hay `navigator.webdriver` |
| **L4 Hành vi (Behavior)** | Probe độ trung thực đầu vào, nhật ký humanize, kiểm thử thử thách thực tế | Sự kiện mang `isTrusted: true`, thứ tự và thời gian tự nhiên, đường đi con trỏ và thao tác cuộn chân thực |
| **L5 Độ ổn định (Stability)** | Khởi chạy lặp lại, worker, iframe cùng/khác nguồn gốc, đối chiếu giữa các SDK | Cùng một `seed` tái tạo fingerprint giống hệt nhau trên mọi ngữ cảnh |

## Cách tái lập cục bộ

```bash
# Đánh giá cục bộ (65 phép đo cứng + kiểm tra độ nhạy seed)
node checks/benchmark/run.mjs --headless --runs 5

# Kiểm tra đầy đủ: phép đo cục bộ + bộ kiểm tra bên ngoài nhanh (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Xem bảng tổng hợp điểm số trên tất cả báo cáo đã lưu
node checks/benchmark/score.mjs checks/results/
```

- **Các cấu hình sẵn của `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (thêm `sannysoft`, `pixelscan`, `iphey`), `all` (toàn bộ 11 trình kiểm tra bên ngoài).
- **Hệ thống chấm điểm (0–100):** bất kỳ lỗi nghiêm trọng nào (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` hoặc rò rỉ trực tiếp) đều giới hạn cứng tổng điểm ở mức `49 (F)`. Ngưỡng phát hành mặc định là `85`, và mọi sự sụt giảm về độ ổn định hoặc trạng thái mục tiêu đều chặn bản phát hành như một lỗi hồi quy.

Tài liệu tham chiếu đầy đủ về cờ CLI, định dạng báo cáo JSON, probe thủ công (`serve.py`), so sánh ngoại tuyến (`compare.py`) và bộ kiểm thử tự động nằm trong [`checks/README.md`](../../checks/README.md); danh mục phép đo đầy đủ nằm tại [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md); phương pháp kiểm tra chi tiết nằm tại [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
