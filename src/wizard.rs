use crate::{builder, cdp, config, i18n, installer, paths, sys};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

fn prompt(msg: &str) -> String {
    print!("{msg}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn confirm_yes(msg: &str) -> bool {
    let ans = prompt(msg).to_ascii_lowercase();
    ans.is_empty() || matches!(ans.as_str(), "y" | "yes" | "c" | "co" | "có")
}

fn push_live_cfg(cfg: &config::ThemeConfig) {
    if let Some(port) = cdp::discover_port() {
        if let Ok(list) = cdp::list_targets(port) {
            let dom = cfg.to_dom_json();
            for t in list { let _ = cdp::sync_config(&t.ws_url, &dom); }
        }
    }
}

pub fn run_setup() -> Result<(), String> {
    let vi = i18n::is_vi();
    println!("{}", i18n::pick("\n=== Step 1/4: Installing theme engine & patching shortcuts ===", "\n=== Bước 1/4: Cài đặt công cụ nền & gắn kết nối vào tất cả shortcut ==="));
    installer::install(false)?;
    println!("{}", i18n::pick("\n=== Step 2/4: Connecting to Antigravity ===", "\n=== Bước 2/4: Kết nối với Antigravity ==="));
    ensure_connected(vi);
    println!("{}", i18n::pick("\n=== Step 3/4: Choose color theme (1-8) ===", "\n=== Bước 3/4: Chọn màu giao diện (1-8) ==="));
    let _ = run_pick_theme();
    println!("{}", i18n::pick("\n=== Step 4/4: Drop your wallpaper image into 'wallpapers' folder ===", "\n=== Bước 4/4: Bỏ ảnh nền của bạn vào thư mục 'wallpapers' ==="));
    if confirm_yes(i18n::pick("Open 'wallpapers' folder now to add/pick an image? (Y/n): ", "Mở thư mục 'wallpapers' để thêm/chọn ảnh nền ngay bây giờ? (Y/n): ")) {
        let _ = run_pick_wallpaper();
    }
    println!("{}", i18n::pick(
        "\n[DONE] Aura Theme is ready! Drop any image into 'wallpapers/' anytime to auto-apply it.\nTip: Click '✦ Aura' in the top bar or press Ctrl+Shift+Alt+T inside Antigravity.",
        "\n[HOÀN TẤT] Đã thiết lập xong! Từ nay chỉ cần bỏ bất kỳ ảnh nào vào thư mục 'wallpapers/' là tự động đổi.\nMẹo: Bấm nút '✦ Aura' trên thanh tiêu đề hoặc nhấn Ctrl+Shift+Alt+T trong Antigravity để tinh chỉnh thêm."
    ));
    Ok(())
}

fn ensure_connected(vi: bool) -> bool {
    if let Some(port) = cdp::discover_port() {
        println!("{}", if vi { format!("-> Đã kết nối Antigravity (cổng {port}).") } else { format!("-> Connected to Antigravity (port {port}).") });
        return true;
    }
    println!("{}", i18n::pick(
        "Antigravity is running without theme hook enabled yet.\nOne quick restart is needed (save open files first if any).",
        "Antigravity hiện đang mở ở chế độ cũ nên chưa nhận giao diện.\nCần khởi động lại Antigravity 1 lần (hãy lưu file đang làm việc trước nếu có)."
    ));
    if !confirm_yes(i18n::pick("Restart Antigravity automatically now? (Y/n): ", "Tự động khởi động lại Antigravity ngay bây giờ? (Y/n): ")) {
        return false;
    }
    let Some(exe) = paths::find_antigravity_exe() else {
        println!("{}", i18n::pick("Antigravity.exe not found. Please quit from System Tray and reopen from shortcut.", "Không tìm thấy Antigravity.exe. Hãy đóng hẳn Antigravity ở khay hệ thống rồi mở lại từ shortcut."));
        return false;
    };
    println!("{}", i18n::pick("Restarting Antigravity with theme hook...", "Đang đóng và mở lại Antigravity kèm kết nối giao diện..."));
    if !sys::relaunch_antigravity(&exe) { return false; }
    for _ in 0..15 {
        thread::sleep(Duration::from_secs(1));
        print!(".");
        let _ = io::stdout().flush();
        if let Some(port) = cdp::discover_port() {
            println!("\n{}", if vi { format!("-> Đã kết nối thành công! (cổng {port})") } else { format!("-> Connected successfully! (port {port})") });
            return true;
        }
    }
    println!("\n{}", i18n::pick("Antigravity is starting... theme will load in a few seconds.", "Antigravity đang mở lên... giao diện sẽ tự nạp sau vài giây."));
    false
}

pub fn run_pick_theme() -> Result<(), String> {
    let vi = i18n::is_vi();
    let list = builder::list_presets(&paths::project_root())?;
    let mut cfg = config::load_config();
    for (i, (id, name, mode, _)) in list.iter().enumerate() {
        let mark = if *id == cfg.theme_id { "*" } else { " " };
        println!("  [{idx}]{mark} {name:<16} ({mode})", idx = i + 1);
    }
    let ans = prompt(i18n::pick("Enter number (1-8, Enter to keep current): ", "Nhập số (1-8, Enter để giữ nguyên): "));
    if let Ok(n) = ans.parse::<usize>() {
        if (1..=list.len()).contains(&n) {
            cfg.theme_id = list[n - 1].0.clone();
            config::save_config(&cfg)?;
            push_live_cfg(&cfg);
            println!("{}: {}", if vi { "Đã chọn giao diện" } else { "Selected theme" }, list[n - 1].1);
        }
    }
    Ok(())
}

pub fn run_pick_wallpaper() -> Result<(), String> {
    let vi = i18n::is_vi();
    let root = paths::project_root();
    let wp_dir = paths::wallpapers_folder(&root);
    fs::create_dir_all(&wp_dir).map_err(|e| e.to_string())?;
    let _ = Command::new("explorer").arg(&wp_dir).spawn();
    if vi {
        println!("Đã mở thư mục: {}\nKéo/copy bất kỳ ảnh nào (.png, .jpg, .webp, .gif...) vào đây rồi nhấn Enter.\n(Hoặc gõ 'f' rồi Enter để chọn file từ nơi khác)", wp_dir.display());
    } else {
        println!("Opened folder: {}\nDrop/copy any image (.png, .jpg, .webp, .gif...) into it, then press Enter.\n(Or type 'f' + Enter to browse a file from anywhere)", wp_dir.display());
    }
    let choice = prompt(i18n::pick("Press Enter when ready (or type 'f'): ", "Nhấn Enter sau khi bỏ ảnh vào (hoặc gõ 'f'): "));
    if choice.eq_ignore_ascii_case("f") {
        if let Some(p) = browse_into_folder(&wp_dir, vi)? {
            return apply_chosen_file(&p, vi);
        }
        return Ok(());
    }
    let imgs = paths::list_folder_wallpapers(&root);
    if imgs.is_empty() {
        println!("{}", i18n::pick("No image found in 'wallpapers' yet. Drop one in anytime and daemon will auto-apply it!", "Chưa thấy ảnh nào trong thư mục 'wallpapers'. Khi nào bạn bỏ ảnh vào, daemon sẽ tự nhận ngay!"));
        return Ok(());
    }
    let chosen = if imgs.len() == 1 {
        imgs[0].clone()
    } else {
        println!("{}", i18n::pick("Images in wallpapers folder:", "Các ảnh đang có trong thư mục:"));
        for (i, p) in imgs.iter().enumerate() {
            println!("  [{}] {}", i + 1, p.file_name().and_then(|n| n.to_str()).unwrap_or("image"));
        }
        let n_str = prompt(i18n::pick("Pick image number (Enter = newest [1]): ", "Chọn số ảnh (Enter = ảnh mới nhất [1]): "));
        let idx = n_str.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|&i| i < imgs.len()).unwrap_or(0);
        imgs[idx].clone()
    };
    apply_chosen_file(&chosen, vi)
}

fn browse_into_folder(wp_dir: &Path, vi: bool) -> Result<Option<PathBuf>, String> {
    let title = if vi { "Chọn ảnh nền cho Antigravity" } else { "Select Wallpaper Image for Antigravity" };
    let Some(picked) = sys::pick_image_dialog(title)? else { return Ok(None) };
    let src = Path::new(&picked);
    let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("wallpaper.png");
    let dest = wp_dir.join(name);
    if src != dest { fs::copy(src, &dest).map_err(|e| e.to_string())?; }
    Ok(Some(dest))
}

fn apply_chosen_file(path: &Path, vi: bool) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let mut cfg = config::load_config();
    cfg.media_file = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    cfg.wallpaper_path = path.to_string_lossy().to_string();
    cfg.wallpaper_hash = config::fnv1a_64(&bytes);
    prompt_dim_blur(&mut cfg, vi);
    config::save_config(&cfg)?;
    push_live_cfg(&cfg);
    println!("{}: {}", if vi { "Đã áp dụng nền" } else { "Applied wallpaper" }, cfg.media_file);
    Ok(())
}

pub fn run_adjust_look() -> Result<(), String> {
    let mut cfg = config::load_config();
    prompt_dim_blur(&mut cfg, i18n::is_vi());
    config::save_config(&cfg)?;
    push_live_cfg(&cfg);
    println!("{}", i18n::pick("Updated dim & blur.", "Đã cập nhật độ tối và độ mờ."));
    Ok(())
}

fn prompt_dim_blur(cfg: &mut config::ThemeConfig, vi: bool) {
    let d = prompt(&if vi { format!("Độ tối phủ nền 0-90% (hiện tại {}%, Enter giữ nguyên): ", cfg.dim) } else { format!("Backdrop dim 0-90% (current {}%, Enter to keep): ", cfg.dim) });
    if let Ok(n) = d.parse::<u32>() { cfg.dim = n.min(90); }
    let b = prompt(&if vi { format!("Độ mờ ảnh 0-24px (hiện tại {}px, Enter giữ nguyên): ", cfg.blur) } else { format!("Wallpaper blur 0-24px (current {}px, Enter to keep): ", cfg.blur) });
    if let Ok(n) = b.parse::<u32>() { cfg.blur = n.min(24); }
}

pub fn run_clear_wallpaper() -> Result<(), String> {
    let mut cfg = config::load_config();
    cfg.media_file.clear();
    cfg.wallpaper_path.clear();
    cfg.wallpaper_hash = 0;
    config::save_config(&cfg)?;
    if let Some(port) = cdp::discover_port() {
        if let Ok(list) = cdp::list_targets(port) { for t in list { let _ = cdp::clear_wallpaper(&t.ws_url); } }
    }
    println!("{}", i18n::pick("Wallpaper cleared (delete files inside 'wallpapers/' if you don't want auto-load).", "Đã xóa ảnh nền (xóa file trong thư mục 'wallpapers/' nếu không muốn tự nạp lại)."));
    Ok(())
}
pub fn run_repair() -> Result<(), String> { installer::install(false)?; ensure_connected(i18n::is_vi()); Ok(()) }
