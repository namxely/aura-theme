use crate::{builder, cdp, config, media, paths, sys};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

struct TargetState {
    payload_hash: u64,
    script_id: Option<String>,
    config_hash: u64,
    media_sig: u64,
}

pub fn run(watch: bool) -> Result<(), String> {
    if let Some(old_pid) = config::read_pid() {
        if old_pid != std::process::id() && sys::is_pid_running(old_pid) {
            return Err(format!("daemon already running (PID {old_pid})"));
        }
    }
    config::write_pid(std::process::id())?;
    let root = paths::project_root();
    let wp_dir = paths::wallpapers_folder(&root);
    let _ = fs::create_dir_all(&wp_dir);
    let media_port = media::start_server(wp_dir.clone()).unwrap_or(0);
    let payload_path = paths::payload_file(&root);
    if !payload_path.exists() { let _ = builder::build_payload(&root); }
    let mut payload_mtime = config::mtime_nanos(&payload_path);
    let mut payload_hash = fs::read(&payload_path).map(|b| config::fnv1a_64(&b)).unwrap_or(0);
    let mut last_watch_sig = watch_signature(&root);
    let mut cfg = config::load_config();
    let mut wp_dir_sig = dir_signature(&wp_dir);
    let mut list_json = media::build_list_json(&wp_dir);
    let mut folder_sig = config::fnv1a_64(list_json.as_bytes());
    sync_folder_to_config(&root, &wp_dir, &mut cfg, false);
    let mut dom_json = cfg.to_dom_json();
    let mut cfg_hash = config::fnv1a_64(dom_json.as_bytes());
    let mut cfg_mtime = config::mtime_nanos(&paths::config_file());
    let mut targets: HashMap<String, TargetState> = HashMap::new();
    let mut tick: u32 = 0;
    sys::trim_working_set();

    loop {
        if watch {
            let sig = watch_signature(&root);
            if sig != last_watch_sig {
                last_watch_sig = sig;
                if let Ok(r) = builder::build_payload(&root) {
                    payload_hash = r.hash;
                    payload_mtime = config::mtime_nanos(&payload_path);
                }
            }
        } else {
            let pm = config::mtime_nanos(&payload_path);
            if pm != payload_mtime {
                payload_mtime = pm;
                if let Ok(b) = fs::read(&payload_path) { payload_hash = config::fnv1a_64(&b); }
            }
        }

        let m = config::mtime_nanos(&paths::config_file());
        if m != cfg_mtime {
            cfg_mtime = m;
            cfg = config::load_config();
            dom_json = cfg.to_dom_json();
            cfg_hash = config::fnv1a_64(dom_json.as_bytes());
        }

        let wsig = dir_signature(&wp_dir);
        if wsig != wp_dir_sig {
            wp_dir_sig = wsig;
            let next_list = media::build_list_json(&wp_dir);
            let next_fsig = config::fnv1a_64(next_list.as_bytes());
            if next_fsig != folder_sig {
                folder_sig = next_fsig;
                list_json = next_list;
                sync_folder_to_config(&root, &wp_dir, &mut cfg, true);
                cfg_mtime = config::mtime_nanos(&paths::config_file());
                dom_json = cfg.to_dom_json();
                cfg_hash = config::fnv1a_64(dom_json.as_bytes());
            }
        }

        let mut active = false;
        let mut did_inject = false;
        if let Some(port) = cdp::discover_port() {
            if let Ok(list) = cdp::list_targets(port) {
                active = !list.is_empty();
                let live_ids: Vec<String> = list.iter().map(|t| t.id.clone()).collect();
                targets.retain(|k, _| live_ids.contains(k));

                if let Some(first) = list.first() {
                    if let Ok((live_opt, live_mport)) = cdp::read_live_config(&first.ws_url) {
                        if media_port != 0 && live_mport != media_port {
                            if let Some(e) = targets.get_mut(&first.id) { e.media_sig = 0; }
                        }
                        if let Some(live_raw) = live_opt {
                            if let Some(mut parsed) = config::ThemeConfig::from_json(&live_raw) {
                                let canonical = parsed.to_dom_json();
                                let h = config::fnv1a_64(canonical.as_bytes());
                                if h != cfg_hash {
                                    if !parsed.media_file.is_empty() {
                                        let p = wp_dir.join(&parsed.media_file);
                                        if p.is_file() { parsed.wallpaper_path = p.to_string_lossy().to_string(); }
                                    } else {
                                        parsed.wallpaper_path = cfg.wallpaper_path.clone();
                                    }
                                    parsed.wallpaper_hash = cfg.wallpaper_hash;
                                    let _ = config::save_config(&parsed);
                                    cfg = parsed;
                                    cfg_mtime = config::mtime_nanos(&paths::config_file());
                                    dom_json = canonical;
                                    cfg_hash = h;
                                }
                            }
                        }
                    }
                }

                let cur_media_sig = config::fnv1a_64(format!("{media_port}:{}:{}:{}", cfg.media_file, cfg.blur, folder_sig).as_bytes());
                let mut payload_buf: Option<String> = None;
                for t in &list {
                    let entry = targets.entry(t.id.clone()).or_insert(TargetState {
                        payload_hash: 0, script_id: None, config_hash: 0, media_sig: 0,
                    });
                    if entry.payload_hash != payload_hash && payload_hash != 0 {
                        if payload_buf.is_none() { payload_buf = fs::read_to_string(&payload_path).ok(); }
                        if let Some(ref p) = payload_buf {
                            if let Ok(new_id) = cdp::inject_target(&t.ws_url, p, entry.script_id.as_deref()) {
                                entry.payload_hash = payload_hash;
                                entry.script_id = if new_id.is_empty() { None } else { Some(new_id) };
                                entry.config_hash = cfg_hash;
                                entry.media_sig = 0;
                                let _ = cdp::sync_config(&t.ws_url, &dom_json);
                                did_inject = true;
                            }
                        }
                    } else if entry.config_hash != cfg_hash {
                        if cdp::sync_config(&t.ws_url, &dom_json).is_ok() { entry.config_hash = cfg_hash; }
                    }
                    if media_port != 0 && entry.media_sig != cur_media_sig {
                        if cdp::sync_media(&t.ws_url, media_port, &cfg.media_file, &list_json, cfg.blur).is_ok() {
                            entry.media_sig = cur_media_sig;
                        }
                    }
                }
            }
        } else {
            targets.clear();
        }

        tick = tick.wrapping_add(1);
        if did_inject || tick % 15 == 0 { sys::trim_working_set(); }
        thread::sleep(Duration::from_millis(if active { 2000 } else { 5000 }));
    }
}

fn dir_signature(wp_dir: &Path) -> u128 {
    let dm = config::mtime_nanos(wp_dir);
    let mut acc = dm;
    if let Ok(entries) = fs::read_dir(wp_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() { acc = acc.wrapping_add(config::mtime_nanos(&p) ^ 0x9e37_79b9); }
        }
    }
    acc
}

fn sync_folder_to_config(root: &Path, wp_dir: &Path, cfg: &mut config::ThemeConfig, prefer_newest: bool) {
    let imgs = paths::list_folder_wallpapers(root);
    let cur_valid = !cfg.media_file.is_empty() && wp_dir.join(&cfg.media_file).is_file();
    if let Some(newest) = imgs.first() {
        let pick = if !prefer_newest && cur_valid { wp_dir.join(&cfg.media_file) } else { newest.clone() };
        let name = pick.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if cfg.media_file != name || cfg.wallpaper_path != pick.to_string_lossy() {
            cfg.media_file = name;
            cfg.wallpaper_path = pick.to_string_lossy().to_string();
            cfg.wallpaper_hash = config::mtime_nanos(&pick) as u64;
            let _ = config::save_config(cfg);
        }
    } else if !cfg.media_file.is_empty() {
        cfg.media_file.clear();
        cfg.wallpaper_path.clear();
        cfg.wallpaper_hash = 0;
        let _ = config::save_config(cfg);
    }
}

fn watch_signature(root: &Path) -> u64 {
    let eng = paths::engine_dir(root);
    let files = [paths::presets_file(root), eng.join("styles.css"), eng.join("surfaces.css"), eng.join("i18n.js"), eng.join("wallpaper.js"), eng.join("studio.js"), eng.join("hud.js"), eng.join("drawer.js"), eng.join("runtime.js")];
    let mut acc: u64 = 0;
    for f in &files { acc = acc.wrapping_mul(31).wrapping_add(config::mtime_nanos(f) as u64); }
    acc
}
