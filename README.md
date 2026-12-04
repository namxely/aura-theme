# Aura Theme (`aura-theme`)

> 🇻🇳 **Tiếng Việt:** Xem [Hướng dẫn cài đặt & sử dụng chi tiết (kèm ảnh minh họa)](docs/HUONG_DAN_VI.md).

Ultra-lightweight **Pure-Rust** CDP custom theme engine, lossless image/video wallpaper streamer, real-time Quota HUD & Zen UI toggle controls for **Antigravity IDE** — zero external crate dependencies, zero Node.js/Python runtime, zero live `backdrop-filter`, and zero CSS `:has()`.

## Highlights

- **Tiny Pure-Rust Single Binary**: Zero-dependency `std` Rust (`opt-level = "z"`, LTO, stripped) — ~518 KB executable and `< 1 MB` background RAM (`WmiPrvSE`-detached Windows daemon).
- **Lossless Local Media & Video Streamer**: Built-in localhost HTTP Range (`206`) media server streams full-resolution images and `.mp4/.webm` videos directly from `wallpapers/` without re-compression or quality loss.
- **GPU Auto-Orientation**: Automatically rotates vertical/rotated media (`auto`, `0°`, `90°`, `180°`, `270°`) with instant `↻ 90°` toggle inside **Aura Theme Studio**.
- **Smooth 60 FPS & High-Contrast Surfaces**: Zero live `backdrop-filter`, zero CSS `:has()`, adaptive text boldness slider, and dark-glass contrast backing across sidebars, split panes, icon buttons, and titlebars.
- **Live Auto-Sync Quota HUD**: Non-intrusive pill & floating card tracking active model and `5-Hour` / `1-Week` quota limits directly from Antigravity Settings without manual syncing.
- **Zen UI Slide Controls**:
  - **Sidebar Collapse (`«` / `Alt+S`)**: Smoothly collapses the left sidebar for a wide workspace.
  - **Workspace Curtain (`⌄` / `Alt+Z` / `Esc`)**: Slides chat, split panes, and Overview panels downward to view your full lossless wallpaper or video unobstructed.
- **8 Original Built-in Presets (6 Dark + 2 Light)**: `obsidian-glass`, `aurora-dark`, `cyber-amber`, `midnight-indigo`, `matcha-zen`, `sakura-night`, `arctic-light`, `paper-warm`.

## Quick Start (Windows)

1. Build the release binary (requires Rust toolchain):
   ```powershell
   cargo build --release
   ```
2. Drop any full-resolution image (`.jpg`, `.png`, `.webp`) or video (`.mp4`, `.webm`) into `wallpapers/` (optional).
3. Double-click **`aura-vi.bat`** (Tiếng Việt) or **`aura-en.bat`** (English) and choose **`[1]`** for guided all-in-one setup & silent Windows Startup installation.
4. Inside Antigravity IDE:
   - Click **`✦ Aura`** or press **`Ctrl+Shift+Alt+T`** to open **Aura Theme Studio** (`VI / EN`).
   - Click **`«`** (or **`Alt+S`**) to collapse/expand the left sidebar.
   - Click the top-center handle (or **`Alt+Z`** / **`Esc`**) to slide workspace panels down/up.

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
