# Aura Theme (`aura-theme`)

> 🇻🇳 **Hướng dẫn Tiếng Việt chi tiết kèm ảnh minh họa trực tiếp ngay bên dưới** · [Bản tách riêng (`docs/HUONG_DAN_VI.md`)](docs/HUONG_DAN_VI.md)

Ultra-lightweight **Pure-Rust** CDP custom theme engine, lossless image/video wallpaper streamer, real-time Quota HUD & Zen UI toggle controls for **Antigravity IDE** — zero external crate dependencies, zero Node.js/Python runtime, zero live `backdrop-filter`, and zero CSS `:has()`.

![Aura Theme Overview](docs/images/02-overview-dark.png)

---

## Điểm Nổi Bật (Highlights)

- **Pure Rust siêu nhẹ (~518 KB, `< 1 MB` RAM)**: Biên dịch trực tiếp từ Rust chuẩn (`std`), không cần Node.js hay Python. Tiến trình ngầm tách rời khỏi Antigravity qua WMI, mở lại IDE là tự động áp dụng ngay.
- **Giữ nguyên 100% độ nét ảnh & video (`wallpapers/`)**: Server `HTTP Range 206` tích hợp sẵn phát trực tiếp ảnh (`.jpg`, `.png`, `.webp`) và video (`.mp4`, `.webm`, `.mov`) ở độ phân giải gốc, không nén mờ.
- **Tự nhận biết & xoay chiều GPU**: Hỗ trợ `Tự động khớp màn hình` hoặc xoay tay `0° / 90° / 180° / 270°` cho ảnh/video dọc hoặc ngang.
- **Mượt 60 FPS & đọc chữ cực rõ**: Không dùng `backdrop-filter` hay CSS `:has()`, tự bọc nền kính tối cho thanh bên, khung chat, thanh tiêu đề, các nút icon và split pane.
- **8 giao diện gốc + Aura Quota HUD + Zen UI**: Theo dõi trực tiếp model & hạn mức `5H / 1W`, kèm nút thu gọn sidebar (`Alt+S`) và thanh trượt ẩn giao diện để ngắm trọn nền (`Alt+Z`).

---

## Benchmark Hiệu Năng Thực Tế (Measured Performance)

Đo trực tiếp trên **Windows x64** (`rustc 1.100.1`), khi **Antigravity IDE** đang phát video nền liên tục:

| Hạng mục đo (Metric) | Kết quả đo thực tế | Ghi chú kỹ thuật |
| :--- | :--- | :--- |
| Kích thước file `.exe` (`release`) | **`518 KB`** | Pure `std` Rust (`opt-level = "z"`, LTO, stripped, `0` crate ngoài) |
| RAM tiến trình chạy ngầm (`Daemon`) | **`1.20 MB`** Working Set (`1.59 MB` Private) | `3` threads · `82` handles |
| CPU khi chạy ngầm (`5s` idle) | **`0.00%`** (`0.00 ms` CPU time) | Kiểm tra `mtime` nhẹ nhàng, không tốn vòng lặp thừa |
| Tốc độ build payload (`58.5 KB`) | **`3.51 ms`** min (`12.39 ms` TB / 5 lần) | Nén CSS & đóng gói `dist/aura_payload.js` |
| Độ trễ kiểm tra CDP (`verify`) | **`24 ms`** (TB / 3 lần) | Giao tiếp WebSocket RFC 6455 thuần `std` |
| Tốc độ khung hình UI khi chạy video nền | **`60 FPS`** (`91` frames / `1.5s`, max `16.9 ms`) | Không drop frame, video đang phát mượt |
| Tải GPU Shader & DOM thêm vào IDE | **`0` `backdrop-filter` · `0` `:has(`** | `16,600 B` CSS · chỉ thêm `7` node DOM |
| Độ trễ stream media `HTTP Range 206` | **`14 ms`** (chunk `64 KB` đầu tiên) | Phát cục bộ không nén lại, giữ 100% độ nét gốc |

**Tự kiểm chứng ngay trên máy của bạn:**

```powershell
.\aura-vi.bat status    # Xem PID, RAM (MB) thực tế của tiến trình daemon
.\aura-vi.bat verify    # Kiểm tra FPS shader (hasLiveBlur: false, hasCssHas: false) & trạng thái video
```

---

## Hướng Dẫn Cài Đặt & Sử Dụng (Tiếng Việt)

### Bước 1 — Tải về & Chạy bộ cài tự động (`aura-vi.bat`)

**Yêu cầu:** Windows 10/11 (64-bit), đã cài **Antigravity IDE** và **Rust** (tải tại [rustup.rs](https://rustup.rs/) hoặc `winget install Rustlang.Rustup`).

```powershell
git clone https://github.com/namxely/aura-theme.git
cd aura-theme
```

Nhấp đúp vào **`aura-vi.bat`** (hoặc **`aura-en.bat`** cho tiếng Anh), sau đó nhập **`1`** rồi nhấn **Enter** để cài trọn gói từ A–Z (tự vá shortcut Antigravity kể cả Taskbar, cài chạy ngầm ẩn theo Windows, chọn theme & ảnh nền):

![Menu cài đặt aura-vi.bat](docs/images/01-launcher-menu.png)

> Bạn chỉ cần chạy mục **`[1]` một lần duy nhất**. Những lần mở Antigravity sau (kể cả khi khởi động lại máy), giao diện và hình nền sẽ tự động có sẵn.

---

### Bước 2 — Làm quen giao diện & 4 nút điều khiển trên thanh trên cùng

| Ký hiệu | Phím tắt | Tác dụng |
| :--- | :--- | :--- |
| **`«`** (góc trên trái cạnh `🔍`) | **`Alt + S`** | Thu gọn / mở rộng thanh danh sách bên trái |
| **`— ⌄`** (giữa thanh tiêu đề) | **`Alt + Z`** / **`Esc`** | Trượt toàn bộ khung chat, code & Overview xuống ngắm trọn nền |
| **`✦ Gemini · 5H · 1W`** (góc phải) | Click trực tiếp | Mở thẻ **Aura Quota HUD** xem hạn mức 5 giờ & 1 tuần |
| **`✦ Aura`** (góc trên phải) | **`Ctrl + Shift + Alt + T`** | Mở **Aura Theme Studio** |

---

### Bước 3 — Tùy chỉnh giao diện, độ đậm chữ & đổi ảnh/video nền

Bấm **`✦ Aura`** (hoặc nhấn **`Ctrl+Shift+Alt+T`**) để mở bảng cài đặt:

![Bảng cài đặt Aura Theme Studio](docs/images/03-aura-studio.png)

1. **Chọn 1 trong 8 bảng màu (6 Tối + 2 Sáng)**: `Obsidian Glass`, `Aurora Dark`, `Cyber Amber`, `Midnight Indigo`, `Matcha Zen`, `Sakura Night`, `Arctic Light`, `Paper Warm`.
2. **Tinh chỉnh trực tiếp 4 thanh trượt**: `Độ tối phủ nền`, `Độ sáng điểm nhấn`, `Độ mờ ảnh / video`, và `Độ đậm & rõ chữ`.
3. **Đưa ảnh/video chất lượng gốc vào nền**: Chép trực tiếp ảnh hoặc video (`.mp4`, `.webm`, `.jpg`, `.png`) vào thư mục **`wallpapers/`**, rồi bấm chọn tên file ngay trong Studio hoặc nhấn **`⏭ Đổi tiếp`** (nếu ảnh/video bị quay ngang, bấm **`↻ Xoay 90°`**).

Minh họa khi chuyển sang giao diện sáng **`Arctic Light`**:

![Giao diện sáng Arctic Light](docs/images/07-light-theme.png)

---

### Bước 4 — Theo dõi hạn mức Model trực tiếp (`AURA QUOTA`)

Bấm vào viên thuốc **`✦ Gemini · ...`** ở góc trên phải để xem nhanh model đang dùng, hạn mức `5 giờ` & `1 tuần`, đồng thời đổi nhanh nền kế tiếp (`⏭ Đổi tiếp`) hoặc mở cài đặt `Models ↗`:

![Thẻ Aura Quota HUD](docs/images/04-quota-hud.png)

---

### Bước 5 — Thu gọn Sidebar & Trượt giao diện ngắm trọn hình/video nền

- **Thu gọn Sidebar (`«` hoặc `Alt+S`)** để mở rộng vùng làm việc tối đa:

![Chế độ thu gọn Sidebar](docs/images/05-sidebar-collapsed.png)

- **Trượt giao diện xuống (`— ⌄` hoặc `Alt+Z`)** để ngắm toàn bộ video/ảnh nền đang chạy mà không bị che khuất; bấm **`— ⌃`** (hoặc `Alt+Z` / `Esc`) để kéo giao diện làm việc trở lại:

![Chế độ trượt giao diện xuống ngắm trọn video nền](docs/images/06-curtain-down.png)

---

### Bước 6 — Sửa lỗi & Gỡ cài đặt hoàn toàn

- Nếu mở Antigravity chưa thấy theme nạp: mở `aura-vi.bat` → chọn **`[6] Kiểm tra & Sửa lỗi kết nối Antigravity`** (hoặc `.\aura-vi.bat repair`).
- Để gỡ bỏ hoàn toàn và trả Antigravity về giao diện mặc định: mở `aura-vi.bat` → chọn **`[7] Gỡ cài đặt hoàn toàn`**.

## CLI Reference

```powershell
.\target\release\aura-theme.exe setup             # Guided A-Z setup wizard
.\target\release\aura-theme.exe build             # Compile engine/ & presets into dist/aura_payload.js
.\target\release\aura-theme.exe start             # Start detached background daemon
.\target\release\aura-theme.exe stop              # Stop background daemon
.\target\release\aura-theme.exe status            # Check daemon PID, RAM & connection
.\target\release\aura-theme.exe verify            # Verify live theme & shader health via CDP
.\target\release\aura-theme.exe wallpaper         # Pick custom wallpaper or next local media
.\target\release\aura-theme.exe theme             # Pick from 8 built-in presets
.\target\release\aura-theme.exe repair            # Re-patch shortcuts & reconnect
.\target\release\aura-theme.exe uninstall         # Restore default UI & remove daemon
```

## License

MIT License — Copyright (c) 2026 [namxely](https://github.com/namxely)
