use crate::config::fnv1a_64;
use crate::json::escape_str;
use crate::paths;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

pub fn start_server(wp_dir: PathBuf) -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let dir = wp_dir.clone();
            thread::spawn(move || handle_conn(stream, &dir));
        }
    });
    Ok(port)
}

fn handle_conn(mut stream: TcpStream, wp_dir: &Path) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(stream.try_clone().unwrap_or_else(|_| return_dummy(&stream)));
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 { return; }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");

    let mut range_hdr: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" { break; }
        let low = line.to_ascii_lowercase();
        if let Some(v) = low.strip_prefix("range:") { range_hdr = Some(v.trim().to_string()); }
    }

    if method != "GET" && method != "HEAD" {
        let _ = write_err(&mut stream, "405 Method Not Allowed");
        return;
    }
    if path == "/list" {
        let body = build_list_json(wp_dir);
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: *\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(hdr.as_bytes());
        if method == "GET" { let _ = stream.write_all(body.as_bytes()); }
        return;
    }
    if let Some(enc) = path.strip_prefix("/media/") {
        let name = pct_decode(enc);
        if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") || name.contains('\0') {
            let _ = write_err(&mut stream, "403 Forbidden");
            return;
        }
        serve_file(&mut stream, &wp_dir.join(&name), method == "HEAD", range_hdr.as_deref());
        return;
    }
    let _ = write_err(&mut stream, "404 Not Found");
}

fn return_dummy(s: &TcpStream) -> TcpStream { s.try_clone().unwrap() }

fn serve_file(stream: &mut TcpStream, file_path: &Path, head_only: bool, range_hdr: Option<&str>) {
    let Ok(mut f) = File::open(file_path) else { let _ = write_err(stream, "404 Not Found"); return; };
    let total = f.metadata().map(|m| m.len()).unwrap_or(0);
    if total == 0 { let _ = write_err(stream, "404 Not Found"); return; }
    let mime = mime_for(file_path);

    if let Some((start, end)) = range_hdr.and_then(|r| parse_range(r, total)) {
        let len = end - start + 1;
        let hdr = format!(
            "HTTP/1.1 206 Partial Content\r\nAccess-Control-Allow-Origin: *\r\nAccept-Ranges: bytes\r\nContent-Type: {mime}\r\nContent-Range: bytes {start}-{end}/{total}\r\nContent-Length: {len}\r\nCache-Control: public, max-age=31536000\r\nConnection: close\r\n\r\n"
        );
        if stream.write_all(hdr.as_bytes()).is_err() || head_only { return; }
        if f.seek(SeekFrom::Start(start)).is_ok() { let _ = io::copy(&mut f.take(len), stream); }
    } else {
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: *\r\nAccept-Ranges: bytes\r\nContent-Type: {mime}\r\nContent-Length: {total}\r\nCache-Control: public, max-age=31536000\r\nConnection: close\r\n\r\n"
        );
        if stream.write_all(hdr.as_bytes()).is_err() || head_only { return; }
        let _ = io::copy(&mut f, stream);
    }
}

pub fn build_list_json(wp_dir: &Path) -> String {
    let mut items: Vec<(u128, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(wp_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() && paths::is_media_file(&p) {
                let m = fs::metadata(&p).and_then(|x| x.modified())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).map_err(|_| std::io::Error::other("t")))
                    .map(|d| d.as_nanos()).unwrap_or(0);
                items.push((m, p));
            }
        }
    }
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut out = String::from("[");
    for (i, (m, p)) in items.iter().enumerate() {
        if i > 0 { out.push(','); }
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let kind = if paths::is_video_file(p) { "video" } else { "image" };
        let sz = fs::metadata(p).map(|x| x.len()).unwrap_or(0);
        let h = fnv1a_64(format!("{name}:{sz}:{m}").as_bytes());
        out.push_str(&format!("{{\"name\":{},\"kind\":\"{kind}\",\"hash\":\"{h:x}\"}}", escape_str(name)));
    }
    out.push(']');
    out
}

fn parse_range(hdr: &str, total: u64) -> Option<(u64, u64)> {
    let spec = hdr.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (a, b) = spec.split_once('-')?;
    if a.is_empty() {
        let suffix: u64 = b.parse().ok()?;
        let start = total.saturating_sub(suffix);
        return Some((start, total - 1));
    }
    let start: u64 = a.parse().ok()?;
    if start >= total { return None; }
    let end = if b.is_empty() { total - 1 } else { b.parse::<u64>().ok()?.min(total - 1) };
    (start <= end).then_some((start, end))
}

fn mime_for(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        _ => "image/jpeg",
    }
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

fn write_err(stream: &mut TcpStream, status: &str) -> io::Result<()> {
    let msg = format!("HTTP/1.1 {status}\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    stream.write_all(msg.as_bytes())
}
