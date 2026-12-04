use crate::json::{self, escape_str};
use crate::paths;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ThemeConfig {
    pub theme_id: String,
    pub dim: u32,
    pub accent: u32,
    pub blur: u32,
    pub rotate_min: u32,
    pub compact: bool,
    pub text_bold: u32,
    pub lang: String,
    pub media_file: String,
    pub rotate_media: String,
    pub wallpaper_path: String,
    pub wallpaper_hash: u64,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            theme_id: "obsidian-glass".into(),
            dim: 35,
            accent: 100,
            blur: 0,
            rotate_min: 0,
            compact: false,
            text_bold: 65,
            lang: "vi".into(),
            media_file: String::new(),
            rotate_media: "auto".into(),
            wallpaper_path: String::new(),
            wallpaper_hash: 0,
        }
    }
}

impl ThemeConfig {
    pub fn to_dom_json(&self) -> String {
        format!(
            "{{\"themeId\":{},\"dim\":{},\"accent\":{},\"blur\":{},\"rotateMin\":{},\"compact\":{},\"textBold\":{},\"lang\":{},\"mediaFile\":{},\"rotateMedia\":{}}}",
            escape_str(&self.theme_id),
            self.dim,
            self.accent,
            self.blur,
            self.rotate_min,
            self.compact,
            self.text_bold,
            escape_str(&self.lang),
            escape_str(&self.media_file),
            escape_str(&self.rotate_media)
        )
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"themeId\":{},\"dim\":{},\"accent\":{},\"blur\":{},\"rotateMin\":{},\"compact\":{},\"textBold\":{},\"lang\":{},\"mediaFile\":{},\"rotateMedia\":{},\"wallpaperPath\":{},\"wallpaperHash\":\"{}\"}}",
            escape_str(&self.theme_id),
            self.dim,
            self.accent,
            self.blur,
            self.rotate_min,
            self.compact,
            self.text_bold,
            escape_str(&self.lang),
            escape_str(&self.media_file),
            escape_str(&self.rotate_media),
            escape_str(&self.wallpaper_path),
            self.wallpaper_hash
        )
    }

    pub fn from_json(raw: &str) -> Option<Self> {
        let v = json::parse(raw).ok()?;
        let mut cfg = Self::default();
        if let Some(s) = v.get("themeId").and_then(|x| x.as_str()) { cfg.theme_id = s.into(); }
        if let Some(n) = v.get("dim").and_then(|x| x.as_f64()) { cfg.dim = n.clamp(0.0, 90.0) as u32; }
        if let Some(n) = v.get("accent").and_then(|x| x.as_f64()) { cfg.accent = n.clamp(40.0, 100.0) as u32; }
        if let Some(n) = v.get("blur").and_then(|x| x.as_f64()) { cfg.blur = n.clamp(0.0, 24.0) as u32; }
        if let Some(n) = v.get("rotateMin").and_then(|x| x.as_f64()) { cfg.rotate_min = n.max(0.0) as u32; }
        if let Some(b) = v.get("compact").and_then(|x| x.as_bool()) { cfg.compact = b; }
        if let Some(n) = v.get("textBold").and_then(|x| x.as_f64()) { cfg.text_bold = n.clamp(0.0, 100.0) as u32; }
        if let Some(s) = v.get("lang").and_then(|x| x.as_str()) {
            if s == "en" || s == "vi" { cfg.lang = s.into(); }
        }
        if let Some(s) = v.get("mediaFile").and_then(|x| x.as_str()) { cfg.media_file = s.into(); }
        if let Some(s) = v.get("rotateMedia").and_then(|x| x.as_str()) {
            if matches!(s, "auto" | "0" | "90" | "180" | "270") { cfg.rotate_media = s.into(); }
        }
        if let Some(s) = v.get("wallpaperPath").and_then(|x| x.as_str()) { cfg.wallpaper_path = s.into(); }
        if let Some(s) = v.get("wallpaperHash").and_then(|x| x.as_str()) {
            cfg.wallpaper_hash = s.parse().unwrap_or(0);
        } else if let Some(n) = v.get("wallpaperHash").and_then(|x| x.as_f64()) {
            cfg.wallpaper_hash = n.max(0.0) as u64;
        }
        Some(cfg)
    }
}

pub fn load_config() -> ThemeConfig {
    let p = paths::config_file();
    fs::read_to_string(&p).ok().and_then(|s| ThemeConfig::from_json(&s)).unwrap_or_default()
}

pub fn save_config(cfg: &ThemeConfig) -> Result<(), String> {
    let p = paths::config_file();
    if let Some(dir) = p.parent() { fs::create_dir_all(dir).map_err(|e| e.to_string())?; }
    fs::write(&p, cfg.to_json()).map_err(|e| e.to_string())
}

pub fn read_pid() -> Option<u32> { fs::read_to_string(paths::pid_file()).ok()?.trim().parse().ok() }

pub fn write_pid(pid: u32) -> Result<(), String> {
    let p = paths::pid_file();
    if let Some(dir) = p.parent() { fs::create_dir_all(dir).map_err(|e| e.to_string())?; }
    fs::write(&p, pid.to_string()).map_err(|e| e.to_string())
}

pub fn remove_pid() { let _ = fs::remove_file(paths::pid_file()); }

pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

pub fn mtime_nanos(path: &Path) -> u128 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).map_err(|_| std::io::Error::other("time")))
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
