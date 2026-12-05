use crate::http;
use crate::json::{self, escape_str, JsonValue};
use crate::paths;
use crate::ws::WsClient;
use std::fs;

#[derive(Debug, Clone)]
pub struct CdpTarget {
    pub id: String,
    pub title: String,
    pub ws_url: String,
}

pub fn discover_port() -> Option<u16> {
    for p in paths::devtools_port_candidates() {
        if let Ok(txt) = fs::read_to_string(&p) {
            if let Some(first) = txt.lines().next() {
                if let Ok(port) = first.trim().parse::<u16>() {
                    if http::get_local(port, "/json/version").is_ok() {
                        return Some(port);
                    }
                }
            }
        }
    }
    for port in [9222u16, 9223, 9229] {
        if http::get_local(port, "/json/version").is_ok() {
            return Some(port);
        }
    }
    None
}

pub fn list_targets(port: u16) -> Result<Vec<CdpTarget>, String> {
    let raw = http::get_local(port, "/json")?;
    let v = json::parse(&raw)?;
    let arr = v.as_arr().ok_or("expected JSON array from /json")?;
    let mut out = Vec::new();
    for item in arr {
        let typ = item.get("type").and_then(|x| x.as_str()).unwrap_or("");
        let url = item.get("url").and_then(|x| x.as_str()).unwrap_or("");
        let ws_u = item.get("webSocketDebuggerUrl").and_then(|x| x.as_str()).unwrap_or("");
        let is_app = url.starts_with("https://127.0.0.1:")
            || url.starts_with("http://127.0.0.1:")
            || url.starts_with("vscode-file://")
            || url.starts_with("file://");
        if typ == "page" && !ws_u.is_empty() && is_app {
            out.push(CdpTarget {
                id: item.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                title: item.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                ws_url: ws_u.to_string(),
            });
        }
    }
    Ok(out)
}

fn cdp_call(ws: &mut WsClient, id: u32, method: &str, params_json: &str) -> Result<JsonValue, String> {
    let req = format!("{{\"id\":{id},\"method\":{},\"params\":{params_json}}}", escape_str(method));
    ws.send_text(&req)?;
    for _ in 0..32 {
        let msg = ws.recv_text()?;
        let v = json::parse(&msg)?;
        if v.get("id").and_then(|x| x.as_f64()) == Some(id as f64) {
            if let Some(err) = v.get("error") {
                return Err(format!("CDP {method}: {err}"));
            }
            return Ok(v.get("result").cloned().unwrap_or(JsonValue::Null));
        }
    }
    Err(format!("CDP {method}: timeout waiting response"))
}

pub fn inject_target(ws_url: &str, payload: &str, prev_script_id: Option<&str>) -> Result<String, String> {
    let mut ws = WsClient::connect(ws_url)?;
    let mut seq = 1;
    if let Some(sid) = prev_script_id {
        let _ = cdp_call(&mut ws, seq, "Page.removeScriptToEvaluateOnNewDocument", &format!("{{\"identifier\":{}}}", escape_str(sid)));
        seq += 1;
    }
    let add_res = cdp_call(&mut ws, seq, "Page.addScriptToEvaluateOnNewDocument", &format!("{{\"source\":{}}}", escape_str(payload)))?;
    seq += 1;
    let new_id = add_res.get("identifier").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let _ = cdp_call(&mut ws, seq, "Runtime.evaluate", &format!("{{\"expression\":{},\"returnByValue\":true}}", escape_str(payload)))?;
    Ok(new_id)
}

pub fn sync_config(ws_url: &str, dom_cfg_json: &str) -> Result<(), String> {
    let mut ws = WsClient::connect(ws_url)?;
    let expr = format!("window.__AURA_ENGINE__?.applyConfig({dom_cfg_json}, {{ skipSave: true }})");
    cdp_call(&mut ws, 1, "Runtime.evaluate", &format!("{{\"expression\":{},\"returnByValue\":true}}", escape_str(&expr)))?;
    Ok(())
}

pub fn sync_media(ws_url: &str, media_port: u16, active_file: &str, list_json: &str, blur: u32) -> Result<(), String> {
    let mut ws = WsClient::connect(ws_url)?;
    let expr = format!(
        "window.__AURA_WALLPAPER__?.syncMedia({media_port}, {}, {list_json}, {blur})",
        escape_str(active_file)
    );
    cdp_call(&mut ws, 1, "Runtime.evaluate", &format!("{{\"expression\":{},\"returnByValue\":true}}", escape_str(&expr)))?;
    Ok(())
}

pub fn clear_wallpaper(ws_url: &str) -> Result<(), String> {
    let mut ws = WsClient::connect(ws_url)?;
    cdp_call(&mut ws, 1, "Runtime.evaluate", "{\"expression\":\"window.__AURA_WALLPAPER__?.clearWallpaper()\",\"awaitPromise\":true,\"returnByValue\":true}")?;
    Ok(())
}

pub fn read_live_config(ws_url: &str) -> Result<(Option<String>, u16), String> {
    let mut ws = WsClient::connect(ws_url)?;
    let expr = "window.__AURA_ENGINE__ ? (window.__AURA_WALLPAPER__?.getMediaState?.().port || 0) + '|' + JSON.stringify(window.__AURA_ENGINE__.getConfig()) : ''";
    let res = cdp_call(&mut ws, 1, "Runtime.evaluate", &format!("{{\"expression\":{},\"returnByValue\":true}}", escape_str(expr)))?;
    let val = res.get("result").and_then(|r| r.get("value")).and_then(|x| x.as_str()).unwrap_or("");
    if val.is_empty() { return Ok((None, 0)); }
    let Some((p_str, cfg_str)) = val.split_once('|') else { return Ok((Some(val.to_string()), 0)); };
    Ok((Some(cfg_str.to_string()), p_str.parse::<u16>().unwrap_or(0)))
}

pub fn verify_target(ws_url: &str) -> Result<JsonValue, String> {
    let mut ws = WsClient::connect(ws_url)?;
    let expr = "window.__AURA_ENGINE__ ? window.__AURA_ENGINE__.getStatus() : { active: false }";
    let res = cdp_call(&mut ws, 1, "Runtime.evaluate", &format!("{{\"expression\":{},\"returnByValue\":true}}", escape_str(expr)))?;
    Ok(res.get("result").and_then(|r| r.get("value")).cloned().unwrap_or(JsonValue::Null))
}

pub fn destroy_all(port: u16) -> usize {
    let Ok(targets) = list_targets(port) else { return 0 };
    let mut count = 0;
    for t in targets {
        if let Ok(mut ws) = WsClient::connect(&t.ws_url) {
            let _ = cdp_call(&mut ws, 1, "Runtime.evaluate", "{\"expression\":\"window.__AURA_ENGINE__?.destroy()\",\"returnByValue\":true}");
            count += 1;
        }
    }
    count
}
