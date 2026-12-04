use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn project_root() -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        let mut cur = exe.parent().map(Path::to_path_buf);
        for _ in 0..4 {
            if let Some(dir) = cur {
                if dir.join("themes").join("presets.json").exists() {
                    return dir;
                }
                cur = dir.parent().map(Path::to_path_buf);
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn presets_file(root: &Path) -> PathBuf { root.join("themes").join("presets.json") }
pub fn engine_dir(root: &Path) -> PathBuf { root.join("engine") }
pub fn payload_file(root: &Path) -> PathBuf { root.join("dist").join("aura_payload.js") }
pub fn wallpapers_folder(root: &Path) -> PathBuf { root.join("wallpapers") }

pub fn is_video_file(p: &Path) -> bool {
    let Some(ext) = p.extension().and_then(|e| e.to_str()) else { return false };
    matches!(ext.to_ascii_lowercase().as_str(), "mp4" | "webm" | "mov" | "m4v")
}

pub fn is_media_file(p: &Path) -> bool {
    if is_video_file(p) { return true; }
    let Some(ext) = p.extension().and_then(|e| e.to_str()) else { return false };
    matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "jfif" | "avif")
}

pub fn list_folder_wallpapers(root: &Path) -> Vec<PathBuf> {
    let dir = wallpapers_folder(root);
    let Ok(entries) = fs::read_dir(&dir) else { return Vec::new() };
    let mut items: Vec<(u128, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && is_media_file(&p) {
            let mtime = fs::metadata(&p)
                .and_then(|m| m.modified())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).map_err(|_| std::io::Error::other("t")))
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            items.push((mtime, p));
        }
    }
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    items.into_iter().map(|(_, p)| p).collect()
}

pub fn app_data_dir() -> PathBuf {
    if let Ok(appdata) = env::var("APPDATA") {
        return PathBuf::from(appdata).join("aura-theme");
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join(".config").join("aura-theme");
    }
    PathBuf::from(".aura-theme")
}

pub fn wallpaper_dir() -> PathBuf { app_data_dir() }
pub fn config_file() -> PathBuf { app_data_dir().join("config.json") }
pub fn pid_file() -> PathBuf { app_data_dir().join("daemon.pid") }

pub fn devtools_port_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(appdata) = env::var("APPDATA") {
        out.push(PathBuf::from(&appdata).join("Antigravity").join("DevToolsActivePort"));
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        out.push(PathBuf::from(&local).join("Antigravity").join("DevToolsActivePort"));
    }
    out
}

pub fn shortcut_candidates() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(profile) = env::var("USERPROFILE") {
        roots.push(PathBuf::from(&profile).join("Desktop"));
    }
    if let Ok(pub_dir) = env::var("PUBLIC") {
        roots.push(PathBuf::from(&pub_dir).join("Desktop"));
    }
    if let Ok(appdata) = env::var("APPDATA") {
        let a = PathBuf::from(&appdata);
        roots.push(a.join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
        roots.push(a.join("Microsoft").join("Internet Explorer").join("Quick Launch").join("User Pinned"));
    }
    if let Ok(prog) = env::var("ProgramData") {
        roots.push(PathBuf::from(&prog).join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
    }
    let mut found = Vec::new();
    for r in roots { scan_lnk(&r, 3, &mut found); }
    found.sort();
    found.dedup();
    found
}

fn scan_lnk(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    if depth == 0 || !dir.is_dir() { return; }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            scan_lnk(&p, depth - 1, out);
        } else if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
            let low = name.to_ascii_lowercase();
            if low.ends_with(".lnk") && low.contains("antigravity") {
                out.push(p);
            }
        }
    }
}

pub fn find_antigravity_exe() -> Option<PathBuf> {
    if let Ok(local) = env::var("LOCALAPPDATA") {
        for folder in ["antigravity", "Antigravity"] {
            let exe = PathBuf::from(&local).join("Programs").join(folder).join("Antigravity.exe");
            if exe.is_file() { return Some(exe); }
        }
    }
    let o = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", "Get-Process Antigravity -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Path"])
        .output()
        .ok()?;
    let txt = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if !txt.is_empty() && Path::new(&txt).is_file() { Some(PathBuf::from(txt)) } else { None }
}

pub fn startup_lnk() -> Option<PathBuf> {
    env::var("APPDATA").ok().map(|appdata| {
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup")
            .join("AuraThemeDaemon.lnk")
    })
}
