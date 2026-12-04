use crate::config::fnv1a_64;
use crate::json::{self, escape_str};
use crate::paths;
use std::fs;
use std::path::Path;
use std::time::Instant;

#[derive(Debug)]
pub struct BuildReport {
    pub bytes: usize,
    pub presets: usize,
    pub elapsed_ms: f64,
    pub hash: u64,
}

pub fn minify_css(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let b = css.as_bytes();
    let mut i = 0;
    let mut in_str: Option<u8> = None;
    let mut prev_ws = false;
    while i < b.len() {
        let c = b[i];
        if let Some(q) = in_str {
            out.push(c as char);
            if c == b'\\' && i + 1 < b.len() {
                i += 1;
                out.push(b[i] as char);
            } else if c == q {
                in_str = None;
            }
            i += 1;
            continue;
        }
        if c == b'/' && i + 1 < b.len() && b[i + 1] == b'*' {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') { i += 1; }
            i = (i + 2).min(b.len());
            continue;
        }
        if c == b'"' || c == b'\'' {
            in_str = Some(c);
            prev_ws = false;
            out.push(c as char);
            i += 1;
            continue;
        }
        if c.is_ascii_whitespace() {
            if !prev_ws {
                let last = out.as_bytes().last().copied().unwrap_or(b' ');
                if !matches!(last, b'{' | b'}' | b';' | b':' | b',' | b' ') {
                    out.push(' ');
                    prev_ws = true;
                }
            }
            i += 1;
            continue;
        }
        if matches!(c, b'{' | b'}' | b';' | b':') && out.ends_with(' ') {
            out.pop();
        }
        prev_ws = false;
        out.push(c as char);
        i += 1;
    }
    out.trim().to_string()
}

pub fn build_payload(root: &Path) -> Result<BuildReport, String> {
    let t0 = Instant::now();
    let presets_path = paths::presets_file(root);
    let presets_raw = fs::read_to_string(&presets_path)
        .map_err(|e| format!("read {}: {e}", presets_path.display()))?;
    let parsed = json::parse(&presets_raw).map_err(|e| format!("invalid presets.json: {e}"))?;
    let presets_arr = parsed.as_arr().ok_or("presets.json must be an array")?;
    let presets_min = parsed.to_string();

    let eng = paths::engine_dir(root);
    let css_raw = fs::read_to_string(eng.join("styles.css")).map_err(|e| format!("read styles.css: {e}"))?;
    let surf_raw = fs::read_to_string(eng.join("surfaces.css")).map_err(|e| format!("read surfaces.css: {e}"))?;
    let css_min = format!("{}\n{}", minify_css(&css_raw), minify_css(&surf_raw));
    let i18n_js = compact_js(&fs::read_to_string(eng.join("i18n.js")).map_err(|e| format!("read i18n.js: {e}"))?);
    let wall_js = compact_js(&fs::read_to_string(eng.join("wallpaper.js")).map_err(|e| format!("read wallpaper.js: {e}"))?);
    let studio_js = compact_js(&fs::read_to_string(eng.join("studio.js")).map_err(|e| format!("read studio.js: {e}"))?);
    let hud_js = compact_js(&fs::read_to_string(eng.join("hud.js")).map_err(|e| format!("read hud.js: {e}"))?);
    let drawer_js = compact_js(&fs::read_to_string(eng.join("drawer.js")).map_err(|e| format!("read drawer.js: {e}"))?);
    let runtime_js = compact_js(&fs::read_to_string(eng.join("runtime.js")).map_err(|e| format!("read runtime.js: {e}"))?);

    let mut payload = String::with_capacity(css_min.len() + presets_min.len() + i18n_js.len() + wall_js.len() + studio_js.len() + hud_js.len() + drawer_js.len() + runtime_js.len() + 256);
    payload.push_str("(() => {\nwindow.__AURA_PRESETS__ = ");
    payload.push_str(&presets_min);
    payload.push_str(";\nwindow.__AURA_CSS__ = ");
    payload.push_str(&escape_str(&css_min));
    payload.push_str(";\n");
    payload.push_str(&i18n_js);
    payload.push('\n');
    payload.push_str(&wall_js);
    payload.push('\n');
    payload.push_str(&studio_js);
    payload.push('\n');
    payload.push_str(&hud_js);
    payload.push('\n');
    payload.push_str(&drawer_js);
    payload.push('\n');
    payload.push_str(&runtime_js);
    payload.push_str("\n})();\n");

    let out_path = paths::payload_file(root);
    if let Some(dir) = out_path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, payload.as_bytes()).map_err(|e| e.to_string())?;

    Ok(BuildReport {
        bytes: payload.len(),
        presets: presets_arr.len(),
        elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
        hash: fnv1a_64(payload.as_bytes()),
    })
}

pub fn list_presets(root: &Path) -> Result<Vec<(String, String, String, String)>, String> {
    let raw = fs::read_to_string(paths::presets_file(root)).map_err(|e| e.to_string())?;
    let v = json::parse(&raw)?;
    let arr = v.as_arr().ok_or("presets.json must be array")?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let id = item.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let name = item.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let mode = item.get("mode").and_then(|x| x.as_str()).unwrap_or("dark").to_string();
        let tag = item.get("tagline").and_then(|x| x.as_str()).unwrap_or("").to_string();
        out.push((id, name, mode, tag));
    }
    Ok(out)
}

fn compact_js(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.lines() {
        let t = line.trim();
        if t.is_empty() { continue; }
        out.push_str(t);
        out.push('\n');
    }
    out
}
