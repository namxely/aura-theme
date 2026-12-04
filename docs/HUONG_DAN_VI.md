# Hướng Dẫn Cài Đặt & Sử Dụng Aura Theme (`aura-theme`)

> Công cụ tùy biến giao diện & hình nền ảnh/video chất lượng gốc bằng **Pure Rust** dành riêng cho **Antigravity IDE** — file thực thi siêu gọn (~518 KB), tiến trình chạy ngầm dưới **1 MB RAM**, không làm giật hay nặng GPU.

---

## Mục Lục
1. [Điểm nổi bật](#1-điểm-nổi-bật)
2. [Benchmark hiệu năng thực tế](#2-benchmark-hiệu-năng-thực-tế)
3. [Yêu cầu trước khi cài](#3-yêu-cầu-trước-khi-cài)
4. [Bước 1 — Tải về & Cài đặt trọn gói từ A–Z](#4-bước-1--tải-về--cài-đặt-trọn-gói-từ-a-z)
5. [Bước 2 — Làm quen giao diện & các nút điều khiển nhanh](#5-bước-2--làm-quen-giao-diện--các-nút-điều-khiển-nhanh)
6. [Bước 3 — Tùy biến màu sắc, độ đậm chữ & xoay nền](#6-bước-3--tùy-biến-màu-sắc-độ-đậm-chữ--xoay-nền)
7. [Bước 4 — Đưa ảnh & video chất lượng gốc vào nền (`wallpapers/`)](#7-bước-4--đưa-ảnh--video-chất-lượng-gốc-vào-nền-wallpapers)
8. [Bước 5 — Bảng theo dõi hạn mức Model trực tiếp (Aura Quota HUD)](#8-bước-5--bảng-theo-dõi-hạn-mức-model-trực-tiếp-aura-quota-hud)
9. [Bước 6 — Chế độ thu gọn & trượt giao diện ngắm nền (Zen UI)](#9-bước-6--chế-độ-thu-gọn--trượt-giao-diện-ngắm-nền-zen-ui)
10. [Phím tắt, Sửa lỗi & Gỡ cài đặt](#10-phím-tắt-sửa-lỗi--gỡ-cài-đặt)

---

## 1. Điểm nổi bật

- **Siêu nhẹ & không phụ thuộc runtime**: Biên dịch trực tiếp từ Rust chuẩn (`std`), không cần cài Node.js hay Python.
- **Giữ nguyên 100% độ nét ảnh & video**: Phát ảnh/video trực tiếp từ thư mục cục bộ qua server `HTTP Range 206` tích hợp sẵn — không nén lại gây vỡ nét như phương pháp lưu trình duyệt.
- **Tự nhận biết chiều màn hình**: Hỗ trợ xoay mượt bằng GPU (`Tự động khớp màn hình`, `0°`, `90°`, `180°`, `270°`) cho ảnh/video dọc hoặc quay ngang.
- **Độ tương phản chữ cao**: Bọc nền kính tối cho thanh bên, khung chat, nút icon, thanh tiêu đề và split pane giúp đọc chữ rõ ngay cả trên nền sáng mà không dùng `backdrop-filter`.
- **Tự chạy ngầm sau khi cài 1 lần**: Tự vá shortcut Antigravity (kể cả Taskbar) và tự khởi chạy ngầm ẩn theo Windows.

---

## 2. Benchmark hiệu năng thực tế

Đo trực tiếp trên **Windows x64** (`rustc 1.100.1`), khi **Antigravity IDE** đang phát video nền liên tục:

| Hạng mục đo | Kết quả thực tế | Chi tiết |
| :--- | :--- | :--- |
| Kích thước file `.exe` (`release`) | **`518 KB`** | Pure `std` Rust, không dùng crate ngoài hay runtime phụ |
| RAM tiến trình ngầm (`Daemon`) | **`1.20 MB`** WS (`1.59 MB` Private) | `3` threads · `82` handles |
| CPU lúc nghỉ (`5s` idle) | **`0.00%`** (`0.00 ms` CPU) | Không tốn tài nguyên khi không có thay đổi |
| Tốc độ build `aura_payload.js` (`58.5 KB`) | **`3.51 ms`** min (`12.39 ms` TB / 5 lần) | Nén CSS & JS siêu nhanh |
| Độ trễ lệnh kiểm tra CDP (`verify`) | **`24 ms`** (TB / 3 lần) | Kết nối WebSocket trực tiếp với IDE |
| Tốc độ khung hình UI khi đang phát video | **`60 FPS`** (`91` frames / `1.5s`, max `16.9 ms`) | Render mượt, không giật khựng |
| Gánh nặng GPU & DOM | **`0` `backdrop-filter` · `0` `:has(`** | `16,600 B` CSS · chỉ `7` node DOM |
| Độ trễ stream `HTTP Range 206` | **`14 ms`** (`64 KB` chunk đầu) | Đọc file cục bộ trực tiếp, giữ nguyên 100% độ nét |

Bạn có thể tự kiểm tra lại bất cứ lúc nào bằng 2 lệnh:

```powershell
.\aura-vi.bat status
.\aura-vi.bat verify
```

---

## 3. Yêu cầu trước khi cài

- **Hệ điều hành**: Windows 10 / 11 (64-bit).
- **Ứng dụng**: **Antigravity IDE** đã cài trên máy.
- **Rust Toolchain** *(chỉ cần khi tự biên dịch từ mã nguồn)*: tải bộ cài chính thức tại [https://rustup.rs/](https://rustup.rs/) hoặc chạy lệnh:
  ```powershell
  winget install Rustlang.Rustup
  ```

---

## 4. Bước 1 — Tải về & Cài đặt trọn gói từ A–Z

1. Tải mã nguồn về máy:
   ```powershell
   git clone https://github.com/namxely/aura-theme.git
   cd aura-theme
   ```
2. Nhấp đúp mở file **`aura-vi.bat`** (hoặc **`aura-en.bat`** nếu dùng tiếng Anh).
   - Ở lần chạy đầu tiên chưa có file `.exe`, script sẽ tự động chạy `cargo build --release` để biên dịch.
3. Khi menu hiện ra như hình dưới, nhập **`1`** rồi nhấn **Enter**:

![Menu cài đặt tiếng Việt aura-vi.bat](images/01-launcher-menu.png)

4. Trình hướng dẫn **`[1]`** sẽ lần lượt thực hiện tự động:
   - Vá tham số kết nối cho tất cả shortcut **Antigravity** (Desktop, Start Menu, Taskbar).
   - Đăng ký dịch vụ chạy ngầm ẩn khi mở Windows (`Startup`).
   - Cho bạn chọn sẵn 1 giao diện màu hoặc chọn ngay ảnh/video nền.

> **Lưu ý:** Bạn chỉ cần cài mục `[1]` **một lần duy nhất**. Những lần sau khi tắt/mở lại Antigravity hoặc khởi động lại máy, theme và ảnh/video nền sẽ **tự động nạp lại**.

---

## 5. Bước 2 — Làm quen giao diện & các nút điều khiển nhanh

Sau khi nạp theme thành công, màn hình Antigravity sẽ có giao diện kính tối kèm **4 nút chức năng nhanh** ở thanh trên cùng:

![Tổng quan giao diện Aura Theme chế độ tối Aurora Dark](images/02-overview-dark.png)

| Vị trí | Nút / Ký hiệu | Chức năng |
| :--- | :--- | :--- |
| Góc trên trái (cạnh `🔍`) | **`«`** (`Alt+S`) | Thu gọn hoặc mở rộng toàn bộ thanh danh sách bên trái |
| Chính giữa thanh tiêu đề | **`— ⌄`** (`Alt+Z`) | Trượt toàn bộ vùng chat, code và bảng Overview xuống để xem trọn ảnh/video nền |
| Góc trên phải | **`✦ Gemini · 5H · 1W`** | Xem nhanh hạn mức Model theo thời gian thực |
| Góc trên phải | **`✦ Aura`** (`Ctrl+Shift+Alt+T`) | Mở bảng cài đặt **Aura Theme Studio** |

---

## 6. Bước 3 — Tùy biến màu sắc, độ đậm chữ & xoay nền

Bấm nút **`✦ Aura`** ở góc trên phải (hoặc nhấn **`Ctrl+Shift+Alt+T`**) để mở **Aura Theme Studio**:

![Bảng điều chỉnh Aura Theme Studio tiếng Việt](images/03-aura-studio.png)

Các tùy chọn trong bảng Studio:
- **8 giao diện dựng sẵn (6 Tối + 2 Sáng)**:
  - Nhóm Tối: `Obsidian Glass`, `Aurora Dark`, `Cyber Amber`, `Midnight Indigo`, `Matcha Zen`, `Sakura Night`.
  - Nhóm Sáng: `Arctic Light`, `Paper Warm`.
- **4 thanh trượt tinh chỉnh tức thì**:
  - `Độ tối phủ nền`: Tăng/giảm độ tối của lớp phủ lên ảnh/video nền (`0%–90%`).
  - `Độ sáng điểm nhấn`: Điều chỉnh sắc viền và điểm nhấn chủ đạo.
  - `Độ mờ ảnh / video`: Làm dịu ảnh nền nếu chữ bị rối mắt.
  - `Độ đậm & rõ chữ`: Tăng độ dày nét chữ câu trả lời và sidebar giúp đọc dễ hơn.
- **Tự đổi giao diện**: Chọn chu kỳ `5 / 15 / 30 phút` hoặc `Tắt`.
- **Xoay ảnh / video & `↻ Xoay 90°`**: Chọn `Tự động khớp màn hình` hoặc xoay thủ công `0° / 90° / 180° / 270°` nếu ảnh/video gốc bị quay ngang.
- **Đổi ngôn ngữ `VI / EN`**: Chuyển đổi tức thì toàn bộ bảng Studio & HUD giữa Tiếng Việt và Tiếng Anh.

Ngoài giao diện tối mặc định, bạn có thể chuyển sang giao diện sáng như **`Arctic Light`** để dùng ban ngày:

![Giao diện chế độ sáng Arctic Light](images/07-light-theme.png)

---

## 7. Bước 4 — Đưa ảnh & video chất lượng gốc vào nền (`wallpapers/`)

Để tránh nặng trình duyệt và không bị giảm chất lượng ảnh/video:

1. Chép trực tiếp ảnh (`.jpg`, `.jpeg`, `.png`, `.webp`) hoặc video (`.mp4`, `.webm`, `.mov`) vào thư mục **`wallpapers/`** bên cạnh `aura-vi.bat`.
2. Mở **`✦ Aura` → Ảnh & Video cục bộ (`wallpapers/`)**:
   - Bấm trực tiếp vào tên file (ví dụ `wallpaper-4k.jpg` hoặc `ambient-loop.mp4`) để đổi nền ngay lập tức.
   - Bấm **`⏭ Đổi tiếp`** để xoay vòng nhanh giữa các file trong thư mục `wallpapers/`.
   - Hoặc bấm **`Chọn ảnh / video`** để chọn file từ bất kỳ thư mục nào trên máy, **`Gỡ nền`** để quay về nền màu thuần.

> **Mẹo hiệu năng:** Nếu dùng video nền dài, video sẽ tự tạm dừng khi bạn thu nhỏ hoặc chuyển sang cửa sổ khác để tiết kiệm CPU/GPU tối đa.

---

## 8. Bước 5 — Bảng theo dõi hạn mức Model trực tiếp (Aura Quota HUD)

Bấm vào viên thuốc **`✦ Gemini · 5H ...% · 1W ...%`** ở góc trên phải để mở thẻ **AURA QUOTA**:

![Thẻ Aura Quota HUD theo dõi hạn mức model](images/04-quota-hud.png)

- **Tự động cập nhật**: Tự nhận biết model bạn đang chọn và tự đọc hạn mức **5 giờ (`GIỚI HẠN 5 GIỜ`)** + **1 tuần (`GIỚI HẠN 1 TUẦN`)** kèm thời gian hồi thực tế.
- **Thao tác nhanh ngay trên thẻ**:
  - `⏭ Đổi tiếp`: Chuyển nhanh sang ảnh/video nền kế tiếp trong `wallpapers/`.
  - `Models ↗`: Mở nhanh mục `Settings → Models` của Antigravity.
  - `↻`: Làm mới thủ công nếu cần kiểm tra tức thì.

---

## 9. Bước 6 — Chế độ thu gọn & trượt giao diện ngắm nền (Zen UI)

1. **Thu gọn thanh bên (`«` hoặc `Alt+S`)**: Thu gọn toàn bộ sidebar trái để có không gian đọc chat/code rộng toàn màn hình. Bấm lại nút `»` (hoặc nhấn `Alt+S`) để mở lại.

![Chế độ thu gọn sidebar trái mở rộng khung làm việc](images/05-sidebar-collapsed.png)

2. **Trượt giao diện xuống ngắm nền (`— ⌄` hoặc `Alt+Z`)**: Trượt toàn bộ khung chat, code và Overview xuống ngoài màn hình và giảm lớp tối phủ nền còn `6%` để thưởng thức trọn vẹn ảnh/video gốc. Bấm lại thanh kéo **`— ⌃`** phía trên (hoặc nhấn `Alt+Z` / `Esc`) để kéo giao diện làm việc lên lại.

![Chế độ trượt toàn bộ vùng làm việc xuống để xem trọn nền](images/06-curtain-down.png)

---

## 10. Phím tắt, Sửa lỗi & Gỡ cài đặt

### Bảng phím tắt nhanh

| Phím tắt | Chức năng |
| :--- | :--- |
| **`Ctrl + Shift + Alt + T`** | Mở / đóng **Aura Theme Studio** |
| **`Alt + S`** | Thu gọn / mở rộng sidebar trái |
| **`Alt + Z`** | Trượt giao diện làm việc xuống / kéo lên |
| **`Esc`** | Kéo giao diện làm việc lên (khi đang ở chế độ trượt xuống) hoặc đóng modal Studio |

### Xử lý sự cố thường gặp

- **Mở lại Antigravity chưa thấy giao diện đổi**: Mở `aura-vi.bat` → chọn **`[6] Kiểm tra & Sửa lỗi kết nối Antigravity`**, hoặc chạy:
  ```powershell
  .\aura-vi.bat repair
  .\aura-vi.bat verify
  ```
- **Gỡ cài đặt hoàn toàn (quay về giao diện gốc của Antigravity)**: Mở `aura-vi.bat` → chọn **`[7] Gỡ cài đặt hoàn toàn`**, thao tác này sẽ gỡ theme khỏi màn hình đang mở, dừng daemon chạy ngầm, xóa shortcut khởi động cùng Windows và trả shortcut Antigravity về nguyên bản.
