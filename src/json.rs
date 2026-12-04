use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonValue>),
    Obj(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn as_str(&self) -> Option<&str> { match self { JsonValue::Str(s) => Some(s), _ => None } }
    pub fn as_f64(&self) -> Option<f64> { match self { JsonValue::Num(n) => Some(*n), _ => None } }
    pub fn as_bool(&self) -> Option<bool> { match self { JsonValue::Bool(b) => Some(*b), _ => None } }
    pub fn as_arr(&self) -> Option<&[JsonValue]> { match self { JsonValue::Arr(a) => Some(a), _ => None } }
    pub fn as_obj(&self) -> Option<&BTreeMap<String, JsonValue>> { match self { JsonValue::Obj(m) => Some(m), _ => None } }
    pub fn get(&self, key: &str) -> Option<&JsonValue> { self.as_obj()?.get(key) }
}

pub fn escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl fmt::Display for JsonValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonValue::Null => f.write_str("null"),
            JsonValue::Bool(b) => write!(f, "{}", b),
            JsonValue::Num(n) => if n.fract() == 0.0 && n.abs() < 1e15 { write!(f, "{}", *n as i64) } else { write!(f, "{}", n) },
            JsonValue::Str(s) => f.write_str(&escape_str(s)),
            JsonValue::Arr(a) => {
                f.write_str("[")?;
                for (i, v) in a.iter().enumerate() { if i > 0 { f.write_str(",")?; } write!(f, "{}", v)?; }
                f.write_str("]")
            }
            JsonValue::Obj(m) => {
                f.write_str("{")?;
                for (i, (k, v)) in m.iter().enumerate() { if i > 0 { f.write_str(",")?; } write!(f, "{}:{}", escape_str(k), v)?; }
                f.write_str("}")
            }
        }
    }
}

pub fn parse(input: &str) -> Result<JsonValue, String> {
    let mut p = Parser { b: input.as_bytes(), pos: 0 };
    let v = p.val()?;
    p.ws();
    if p.pos != p.b.len() {
        return Err(format!("trailing bytes at {}", p.pos));
    }
    Ok(v)
}

struct Parser<'a> { b: &'a [u8], pos: usize }

impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\n' | b'\r' | b'\t') {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Result<u8, String> {
        self.ws();
        self.b.get(self.pos).copied().ok_or_else(|| "unexpected EOF".into())
    }
    fn val(&mut self) -> Result<JsonValue, String> {
        match self.peek()? {
            b'n' => self.lit(b"null", JsonValue::Null),
            b't' => self.lit(b"true", JsonValue::Bool(true)),
            b'f' => self.lit(b"false", JsonValue::Bool(false)),
            b'"' => self.str().map(JsonValue::Str),
            b'[' => self.arr(),
            b'{' => self.obj(),
            b'-' | b'0'..=b'9' => self.num(),
            c => Err(format!("unexpected byte '{}' at {}", c as char, self.pos)),
        }
    }
    fn lit(&mut self, kw: &[u8], v: JsonValue) -> Result<JsonValue, String> {
        if self.b[self.pos..].starts_with(kw) {
            self.pos += kw.len();
            Ok(v)
        } else {
            Err(format!("invalid literal at {}", self.pos))
        }
    }
    fn str(&mut self) -> Result<String, String> {
        self.pos += 1;
        let mut s = String::new();
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            self.pos += 1;
            if c == b'"' { return Ok(s); }
            if c == b'\\' {
                let e = *self.b.get(self.pos).ok_or("unterminated escape")?;
                self.pos += 1;
                match e {
                    b'"' => s.push('"'),
                    b'\\' => s.push('\\'),
                    b'/' => s.push('/'),
                    b'b' => s.push('\u{0008}'),
                    b'f' => s.push('\u{000c}'),
                    b'n' => s.push('\n'),
                    b'r' => s.push('\r'),
                    b't' => s.push('\t'),
                    b'u' => {
                        let hex = std::str::from_utf8(self.b.get(self.pos..self.pos + 4).ok_or("bad \\u")?).map_err(|_| "utf8")?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| "bad hex")?;
                        self.pos += 4;
                        if (0xD800..=0xDBFF).contains(&code) && self.b.get(self.pos..self.pos + 2) == Some(b"\\u") {
                            let hex2 = std::str::from_utf8(self.b.get(self.pos + 2..self.pos + 6).ok_or("bad surrogate")?).map_err(|_| "utf8")?;
                            let low = u32::from_str_radix(hex2, 16).map_err(|_| "bad hex2")?;
                            self.pos += 6;
                            let cp = 0x10000 + (((code - 0xD800) << 10) | (low - 0xDC00));
                            s.push(char::from_u32(cp).ok_or("bad cp")?);
                        } else {
                            s.push(char::from_u32(code).ok_or("bad cp")?);
                        }
                    }
                    _ => return Err("unknown escape".into()),
                }
            } else if c < 0x80 {
                s.push(c as char);
            } else {
                let start = self.pos - 1;
                while self.pos < self.b.len() && (self.b[self.pos] & 0xC0) == 0x80 { self.pos += 1; }
                let ch = std::str::from_utf8(&self.b[start..self.pos]).map_err(|_| "invalid utf8")?;
                s.push_str(ch);
            }
        }
        Err("unterminated string".into())
    }
    fn num(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        while self.pos < self.b.len() && matches!(self.b[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.b[start..self.pos]).map_err(|_| "utf8")?;
        s.parse::<f64>().map(JsonValue::Num).map_err(|_| format!("bad num: {s}"))
    }
    fn arr(&mut self) -> Result<JsonValue, String> {
        self.pos += 1;
        let mut out = Vec::new();
        if self.peek()? == b']' { self.pos += 1; return Ok(JsonValue::Arr(out)); }
        loop {
            out.push(self.val()?);
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => { self.pos += 1; return Ok(JsonValue::Arr(out)); }
                _ => return Err("expected ',' or ']'".into()),
            }
        }
    }
    fn obj(&mut self) -> Result<JsonValue, String> {
        self.pos += 1;
        let mut map = BTreeMap::new();
        if self.peek()? == b'}' { self.pos += 1; return Ok(JsonValue::Obj(map)); }
        loop {
            if self.peek()? != b'"' { return Err("expected string key".into()); }
            let k = self.str()?;
            if self.peek()? != b':' { return Err("expected ':'".into()); }
            self.pos += 1;
            let v = self.val()?;
            map.insert(k, v);
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => { self.pos += 1; return Ok(JsonValue::Obj(map)); }
                _ => return Err("expected ',' or '}'".into()),
            }
        }
    }
}
