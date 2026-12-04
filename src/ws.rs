use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct WsClient {
    stream: TcpStream,
}

impl WsClient {
    pub fn connect(url: &str) -> Result<Self, String> {
        let rest = url.strip_prefix("ws://").ok_or("unsupported ws scheme")?;
        let (host_port, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let (host, port_str) = host_port.split_once(':').unwrap_or((host_port, "80"));
        let port: u16 = port_str.parse().map_err(|_| "invalid port")?;
        let ip = if host == "localhost" { "127.0.0.1" } else { host };
        let addr: SocketAddr = format!("{ip}:{port}").parse().map_err(|e| format!("{e}"))?;
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
            .map_err(|e| format!("ws connect failed: {e}"))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(6)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(6)));

        let key = "dGhlIHNhbXBsZSBub25jZQ==";
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;

        let mut hdr = Vec::new();
        let mut buf = [0u8; 1];
        while !hdr.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut buf).map_err(|e| format!("ws handshake read: {e}"))?;
            hdr.push(buf[0]);
            if hdr.len() > 8192 { return Err("ws header too large".into()); }
        }
        let hdr_str = String::from_utf8_lossy(&hdr);
        if !hdr_str.contains("101") {
            return Err(format!("ws upgrade rejected: {}", hdr_str.lines().next().unwrap_or("")));
        }
        let expected = accept_key(key);
        let has_accept = hdr_str.lines().any(|l| {
            l.to_ascii_lowercase().starts_with("sec-websocket-accept:")
                && l.split_once(':').map(|x| x.1.trim() == expected).unwrap_or(false)
        });
        if !has_accept { return Err("invalid Sec-WebSocket-Accept".into()); }
        Ok(Self { stream })
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        self.write_frame(0x81, text.as_bytes())
    }

    pub fn recv_text(&mut self) -> Result<String, String> {
        let mut msg = Vec::new();
        loop {
            let mut h = [0u8; 2];
            self.stream.read_exact(&mut h).map_err(|e| e.to_string())?;
            let fin = (h[0] & 0x80) != 0;
            let op = h[0] & 0x0F;
            let masked = (h[1] & 0x80) != 0;
            let mut len = (h[1] & 0x7F) as u64;
            if len == 126 {
                let mut ext = [0u8; 2];
                self.stream.read_exact(&mut ext).map_err(|e| e.to_string())?;
                len = u16::from_be_bytes(ext) as u64;
            } else if len == 127 {
                let mut ext = [0u8; 8];
                self.stream.read_exact(&mut ext).map_err(|e| e.to_string())?;
                len = u64::from_be_bytes(ext);
            }
            let mut mask = [0u8; 4];
            if masked { self.stream.read_exact(&mut mask).map_err(|e| e.to_string())?; }
            let mut payload = vec![0u8; len as usize];
            self.stream.read_exact(&mut payload).map_err(|e| e.to_string())?;
            if masked {
                for (i, b) in payload.iter_mut().enumerate() { *b ^= mask[i % 4]; }
            }
            match op {
                0x8 => { let _ = self.write_frame(0x88, &[]); return Err("ws closed".into()); }
                0x9 => { self.write_frame(0x8A, &payload)?; }
                0xA => {}
                0x1 | 0x0 => {
                    msg.extend_from_slice(&payload);
                    if fin { return String::from_utf8(msg).map_err(|e| e.to_string()); }
                }
                _ => {}
            }
        }
    }

    fn write_frame(&mut self, first: u8, data: &[u8]) -> Result<(), String> {
        let mut frame = Vec::with_capacity(14 + data.len());
        frame.push(first);
        let len = data.len();
        if len < 126 {
            frame.push(0x80 | (len as u8));
        } else if len <= 0xFFFF {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(len as u64).to_be_bytes());
        }
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0xA5A5_5A5A);
        let mask = nanos.to_le_bytes();
        frame.extend_from_slice(&mask);
        for (i, b) in data.iter().enumerate() { frame.push(b ^ mask[i % 4]); }
        self.stream.write_all(&frame).map_err(|e| e.to_string())
    }
}

pub fn accept_key(key: &str) -> String {
    let mut input = key.as_bytes().to_vec();
    input.extend_from_slice(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    b64(&sha1(&input))
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]); }
        for i in 16..80 { w[i] = (w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16]).rotate_left(1); }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(wi);
            e = d; d = c; c = b.rotate_left(30); b = a; a = t;
        }
        h = [h[0].wrapping_add(a), h[1].wrapping_add(b), h[2].wrapping_add(c), h[3].wrapping_add(d), h[4].wrapping_add(e)];
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() { out[4*i..4*i+4].copy_from_slice(&v.to_be_bytes()); }
    out
}

pub fn b64(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = ((c[0] as u32) << 16) | ((*c.get(1).unwrap_or(&0) as u32) << 8) | (*c.get(2).unwrap_or(&0) as u32);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if c.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if c.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}
