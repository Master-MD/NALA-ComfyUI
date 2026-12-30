//! Pure Safe Rust Cryptography, JSON DOM Engine, Base64, Deflate/PNG Codec, and 2D Studio Rasterizer.
//! Zero external crates, zero unsafe code (`#![forbid(unsafe_code)]`), 0% Python.

use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// 1. FIPS 180-4 SHA-256 & RFC 2104 HMAC-SHA256
// ---------------------------------------------------------------------------

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Compute SHA-256 digest of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    let digest = sha256(data);
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hk = sha256(key);
        k_block[..32].copy_from_slice(&hk);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }
    let mut inner = Vec::with_capacity(64 + data.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(data);
    let ih = sha256(&inner);
    let mut outer = Vec::with_capacity(96);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&ih);
    sha256(&outer)
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// ---------------------------------------------------------------------------
// 2. Base64 Encode / Decode
// ---------------------------------------------------------------------------

const B64_ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_ALPHA[((triple >> 18) & 0x3f) as usize] as char);
        out.push(B64_ALPHA[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ALPHA[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_ALPHA[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut buf = Vec::with_capacity(input.len() * 3 / 4);
    let mut val = 0u32;
    let mut bits = -8i32;
    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let idx = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("Invalid Base64 byte".to_string()),
        };
        val = (val << 6) | idx;
        bits += 6;
        if bits >= 0 {
            buf.push(((val >> bits) & 0xff) as u8);
            bits -= 8;
        }
    }
    Ok(buf)
}

// ---------------------------------------------------------------------------
// 3. Minimal Pure-Rust JSON DOM Parser & Serializer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonVal::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsonVal::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            JsonVal::Num(n) => Some(*n as i64),
            _ => None,
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            JsonVal::Num(n) if *n >= 0.0 => Some(*n as u64),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonVal::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&Vec<JsonVal>> {
        match self {
            JsonVal::Arr(a) => Some(a),
            _ => None,
        }
    }
    pub fn as_obj(&self) -> Option<&BTreeMap<String, JsonVal>> {
        match self {
            JsonVal::Obj(o) => Some(o),
            _ => None,
        }
    }
    pub fn get(&self, key: &str) -> Option<&JsonVal> {
        self.as_obj()?.get(key)
    }

    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write_to(&mut out);
        out
    }

    fn write_to(&self, out: &mut String) {
        match self {
            JsonVal::Null => out.push_str("null"),
            JsonVal::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            JsonVal::Num(n) => {
                if n.is_finite() {
                    if (n.fract()).abs() < 1e-12 && n.abs() < 9e15 {
                        out.push_str(&format!("{}", *n as i64));
                    } else {
                        out.push_str(&format!("{}", n));
                    }
                } else {
                    out.push_str("0");
                }
            }
            JsonVal::Str(s) => {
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
            }
            JsonVal::Arr(arr) => {
                out.push('[');
                for (i, item) in arr.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_to(out);
                }
                out.push(']');
            }
            JsonVal::Obj(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    JsonVal::Str(k.clone()).write_to(out);
                    out.push(':');
                    v.write_to(out);
                }
                out.push('}');
            }
        }
    }
}

pub fn json_escape(s: &str) -> String {
    JsonVal::Str(s.to_string()).to_json_string()
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\n' | b'\r' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn parse_val(&mut self, depth: usize) -> Result<JsonVal, String> {
        if depth > 64 {
            return Err("JSON max nesting depth exceeded".to_string());
        }
        let b = self.peek().ok_or_else(|| "Unexpected EOF in JSON".to_string())?;
        match b {
            b'n' => {
                if self.bytes[self.pos..].starts_with(b"null") {
                    self.pos += 4;
                    Ok(JsonVal::Null)
                } else {
                    Err("Invalid token near 'n'".to_string())
                }
            }
            b't' => {
                if self.bytes[self.pos..].starts_with(b"true") {
                    self.pos += 4;
                    Ok(JsonVal::Bool(true))
                } else {
                    Err("Invalid token near 't'".to_string())
                }
            }
            b'f' => {
                if self.bytes[self.pos..].starts_with(b"false") {
                    self.pos += 5;
                    Ok(JsonVal::Bool(false))
                } else {
                    Err("Invalid token near 'f'".to_string())
                }
            }
            b'"' => self.parse_str().map(JsonVal::Str),
            b'[' => self.parse_arr(depth + 1),
            b'{' => self.parse_obj(depth + 1),
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err(format!("Unexpected byte '{}' at {}", b as char, self.pos)),
        }
    }

    fn parse_str(&mut self) -> Result<String, String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return Err("Expected '\"'".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                if self.pos >= self.bytes.len() {
                    return Err("Unterminated escape".to_string());
                }
                let esc = self.bytes[self.pos];
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if self.pos + 4 > self.bytes.len() {
                            return Err("Short \\u escape".to_string());
                        }
                        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                            .map_err(|_| "Bad UTF8 in \\u".to_string())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| "Bad hex in \\u".to_string())?;
                        self.pos += 4;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                    other => out.push(other as char),
                }
            } else {
                // Decode UTF-8 char boundary safely
                let rest = &self.bytes[self.pos..];
                let s = std::str::from_utf8(rest).unwrap_or("");
                if let Some(ch) = s.chars().next() {
                    out.push(ch);
                    self.pos += ch.len_utf8();
                } else {
                    out.push(b as char);
                    self.pos += 1;
                }
            }
        }
        Err("Unterminated string".to_string())
    }

    fn parse_num(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if matches!(b, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "Invalid UTF-8 in number".to_string())?;
        let n: f64 = s.parse().map_err(|_| format!("Invalid number '{}'", s))?;
        Ok(JsonVal::Num(n))
    }

    fn parse_arr(&mut self, depth: usize) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_val(depth)?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err("Expected ',' or ']' in array".to_string()),
            }
        }
    }

    fn parse_obj(&mut self, depth: usize) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            if self.peek() != Some(b':') {
                return Err("Expected ':' in object".to_string());
            }
            self.pos += 1;
            let val = self.parse_val(depth)?;
            map.insert(key, val);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err("Expected ',' or '}' in object".to_string()),
            }
        }
    }
}

pub fn parse_json(src: &str) -> Result<JsonVal, String> {
    let mut p = JsonParser::new(src);
    p.parse_val(0)
}

// ---------------------------------------------------------------------------
// 4. Pure-Rust CRC32, Adler-32, Zlib-Store, & RGBA PNG Encoder
// ---------------------------------------------------------------------------

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    let mut crc_buf = Vec::with_capacity(4 + payload.len());
    crc_buf.extend_from_slice(tag);
    crc_buf.extend_from_slice(payload);
    out.extend_from_slice(&crc32(&crc_buf).to_be_bytes());
}

/// Encode RGBA8 pixels (`width * height * 4` bytes) into a valid PNG byte stream.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let expected = (width as usize) * (height as usize) * 4;
    let row_bytes = (width as usize) * 4 + 1;
    let mut raw = Vec::with_capacity(row_bytes * (height as usize));
    for y in 0..(height as usize) {
        raw.push(0); // Filter type None
        let start = y * (width as usize) * 4;
        if start + (width as usize) * 4 <= expected && start + (width as usize) * 4 <= rgba.len() {
            raw.extend_from_slice(&rgba[start..start + (width as usize) * 4]);
        } else {
            raw.resize(raw.len() + (width as usize) * 4, 0);
        }
    }

    // Zlib wrapper with uncompressed DEFLATE blocks (max 65535 bytes each)
    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut pos = 0usize;
    while pos < raw.len() {
        let take = (raw.len() - pos).min(65535);
        let is_final = if pos + take >= raw.len() { 1u8 } else { 0u8 };
        zlib.push(is_final);
        let len = take as u16;
        let nlen = !len;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&nlen.to_le_bytes());
        zlib.extend_from_slice(&raw[pos..pos + take]);
        pos += take;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 128);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib);
    write_png_chunk(&mut png, b"IEND", &[]);
    png
}

const PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Inspect a PNG byte stream and report any ancillary metadata/EXIF/text chunks found.
pub fn inspect_png_metadata_chunks(bytes: &[u8]) -> Result<Vec<String>, String> {
    if bytes.len() < 8 || bytes[..8] != PNG_MAGIC {
        return Err("Invalid PNG magic bytes".to_string());
    }
    let mut pos = 8usize;
    let mut bad_chunks = Vec::new();
    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as usize;
        let tag = &bytes[pos + 4..pos + 8];
        let total = 12usize.saturating_add(len);
        if pos + total > bytes.len() {
            return Err("Truncated PNG chunk".to_string());
        }
        let tag_str = String::from_utf8_lossy(tag).to_string();
        if matches!(
            tag_str.as_str(),
            "tEXt" | "zTXt" | "iTXt" | "eXIf" | "tIME" | "iCCP" | "pCAL" | "sCAL"
        ) {
            bad_chunks.push(tag_str.clone());
        }
        pos += total;
        if tag == b"IEND" {
            break;
        }
    }
    Ok(bad_chunks)
}

/// Strip ALL ancillary metadata/EXIF/text/time/iCCP chunks from a PNG, preserving only safe pixel/color chunks.
pub fn sanitize_png_strip_metadata(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 8 || bytes[..8] != PNG_MAGIC {
        return Err("Invalid PNG magic bytes".to_string());
    }
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&PNG_MAGIC);
    let mut pos = 8usize;
    let mut saw_ihdr = false;
    let mut saw_iend = false;

    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as usize;
        let tag = &bytes[pos + 4..pos + 8];
        let total = 12usize.saturating_add(len);
        if pos + total > bytes.len() {
            return Err("Truncated PNG chunk while sanitizing".to_string());
        }
        if tag == b"IHDR" {
            saw_ihdr = true;
        }
        let keep = matches!(
            tag,
            b"IHDR" | b"PLTE" | b"tRNS" | b"IDAT" | b"IEND" | b"sRGB" | b"gAMA" | b"pHYs"
        );
        if keep {
            out.extend_from_slice(&bytes[pos..pos + total]);
        }
        pos += total;
        if tag == b"IEND" {
            saw_iend = true;
            break;
        }
    }
    if !saw_ihdr || !saw_iend {
        return Err("Incomplete PNG missing IHDR or IEND".to_string());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// 5. Studio Canvas2D Rasterizer & Bitmap Font Engine (for Renders & 15-View Sheets)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    pub fn from_hex(hex: &str) -> Self {
        let h = hex.trim().trim_start_matches('#');
        if h.len() >= 6 {
            let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(120);
            let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(130);
            let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(145);
            Self::rgb(r, g, b)
        } else {
            Self::rgb(46, 230, 214)
        }
    }
}

#[derive(Clone)]
pub struct Canvas2D {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Canvas2D {
    pub fn new(width: u32, height: u32, bg: Rgba) -> Self {
        let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];
        for px in pixels.chunks_exact_mut(4) {
            px[0] = bg.r;
            px[1] = bg.g;
            px[2] = bg.b;
            px[3] = bg.a;
        }
        Self { width, height, pixels }
    }

    pub fn blend_pixel(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || c.a == 0 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        if c.a == 255 {
            self.pixels[idx] = c.r;
            self.pixels[idx + 1] = c.g;
            self.pixels[idx + 2] = c.b;
            self.pixels[idx + 3] = 255;
            return;
        }
        let alpha = c.a as f32 / 255.0;
        let inv = 1.0 - alpha;
        self.pixels[idx] = (c.r as f32 * alpha + self.pixels[idx] as f32 * inv) as u8;
        self.pixels[idx + 1] = (c.g as f32 * alpha + self.pixels[idx + 1] as f32 * inv) as u8;
        self.pixels[idx + 2] = (c.b as f32 * alpha + self.pixels[idx + 2] as f32 * inv) as u8;
        self.pixels[idx + 3] = 255;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width as i32);
        let y1 = (y + h).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.blend_pixel(px, py, c);
            }
        }
    }

    pub fn stroke_rect(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, c: Rgba) {
        self.fill_rect(x, y, w, t, c);
        self.fill_rect(x, y + h - t, w, t, c);
        self.fill_rect(x, y, t, h, c);
        self.fill_rect(x + w - t, y, t, h, c);
    }

    pub fn fill_gradient_v(&mut self, x: i32, y: i32, w: i32, h: i32, top: Rgba, bot: Rgba) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width as i32);
        let y1 = (y + h).min(self.height as i32);
        let denom = (h.max(1) - 1).max(1) as f32;
        for py in y0..y1 {
            let t = ((py - y) as f32 / denom).clamp(0.0, 1.0);
            let c = Rgba::rgba(
                (top.r as f32 * (1.0 - t) + bot.r as f32 * t) as u8,
                (top.g as f32 * (1.0 - t) + bot.g as f32 * t) as u8,
                (top.b as f32 * (1.0 - t) + bot.b as f32 * t) as u8,
                (top.a as f32 * (1.0 - t) + bot.a as f32 * t) as u8,
            );
            for px in x0..x1 {
                self.blend_pixel(px, py, c);
            }
        }
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, c: Rgba) {
        let r2 = (r * r) as f32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d2 = (dx * dx + dy * dy) as f32;
                if d2 <= r2 {
                    let edge = ((r2 - d2).sqrt().min(1.5) / 1.5).clamp(0.0, 1.0);
                    let ac = Rgba::rgba(c.r, c.g, c.b, ((c.a as f32) * edge) as u8);
                    self.blend_pixel(cx + dx, cy + dy, ac);
                }
            }
        }
    }

    pub fn fill_radial_glow(&mut self, cx: i32, cy: i32, radius: i32, c: Rgba) {
        let r = radius.max(1);
        let x0 = (cx - r).max(0);
        let y0 = (cy - r).max(0);
        let x1 = (cx + r).min(self.width as i32);
        let y1 = (cy + r).min(self.height as i32);
        let rf = r as f32;
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = (px - cx) as f32;
                let dy = (py - cy) as f32;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < rf {
                    let falloff = (1.0 - dist / rf).powf(2.2);
                    let a = ((c.a as f32) * falloff) as u8;
                    if a > 0 {
                        self.blend_pixel(px, py, Rgba::rgba(c.r, c.g, c.b, a));
                    }
                }
            }
        }
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thickness: i32, c: Rgba) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        let rad = (thickness - 1).max(0);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let px = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
            let py = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
            if rad == 0 {
                self.blend_pixel(px, py, c);
            } else {
                self.fill_rect(px - rad / 2, py - rad / 2, rad + 1, rad + 1, c);
            }
        }
    }

    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, scale: i32, c: Rgba) {
        let s = scale.max(1);
        let mut cursor = x;
        for ch in text.chars() {
            let glyph = glyph_5x7(ch);
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if (bits >> (4 - col)) & 1 == 1 {
                        self.fill_rect(cursor + col * s, y + (row as i32) * s, s, s, c);
                    }
                }
            }
            cursor += 6 * s;
        }
    }

    pub fn to_png(&self) -> Vec<u8> {
        encode_rgba_png(self.width, self.height, &self.pixels)
    }

    /// Compute signal-level QualityGuard metrics directly on the rendered buffer.
    pub fn signal_qa(&self) -> (f64, f64, f64) {
        if self.pixels.len() < 16 {
            return (0.0, 0.0, 0.0);
        }
        let mut sum_l = 0.0f64;
        let mut sum_l2 = 0.0f64;
        let mut clipped = 0u64;
        let mut edge_sum = 0.0f64;
        let n = (self.width as usize) * (self.height as usize);
        let w = self.width as usize;
        for y in 0..(self.height as usize) {
            for x in 0..w {
                let idx = (y * w + x) * 4;
                let r = self.pixels[idx] as f64 / 255.0;
                let g = self.pixels[idx + 1] as f64 / 255.0;
                let b = self.pixels[idx + 2] as f64 / 255.0;
                let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                sum_l += lum;
                sum_l2 += lum * lum;
                let max_c = r.max(g).max(b);
                let min_c = r.min(g).min(b);
                if (max_c - min_c) > 0.92 && max_c > 0.96 {
                    clipped += 1;
                }
                if x + 1 < w && y + 1 < self.height as usize {
                    let r2 = self.pixels[idx + 4] as f64 / 255.0;
                    let g2 = self.pixels[idx + 5] as f64 / 255.0;
                    let b2 = self.pixels[idx + 6] as f64 / 255.0;
                    let lum2 = 0.2126 * r2 + 0.7152 * g2 + 0.0722 * b2;
                    edge_sum += (lum - lum2).abs();
                }
            }
        }
        let mean = sum_l / n as f64;
        let std = (sum_l2 / n as f64 - mean * mean).max(0.0).sqrt();
        let clip_ratio = clipped as f64 / n as f64;
        let sharpness = edge_sum / n as f64;
        (std, clip_ratio, sharpness)
    }

    fn sample_clamped(&self, x: i32, y: i32) -> [f64; 4] {
        let cx = x.clamp(0, self.width as i32 - 1) as usize;
        let cy = y.clamp(0, self.height as i32 - 1) as usize;
        let idx = (cy * self.width as usize + cx) * 4;
        [
            self.pixels[idx] as f64,
            self.pixels[idx + 1] as f64,
            self.pixels[idx + 2] as f64,
            self.pixels[idx + 3] as f64,
        ]
    }

    fn lanczos3_kernel(x: f64) -> f64 {
        let ax = x.abs();
        if ax < 1e-8 {
            return 1.0;
        }
        if ax >= 3.0 {
            return 0.0;
        }
        let pix = std::f64::consts::PI * ax;
        (pix.sin() / pix) * ((pix / 3.0).sin() / (pix / 3.0))
    }

    /// Upstream PR #18696 parity: Pure-Rust separable Lanczos-3 resampling (0 Pillow / 0 Python).
    pub fn resize_lanczos3(&self, new_w: u32, new_h: u32) -> Canvas2D {
        let nw = new_w.max(1) as usize;
        let nh = new_h.max(1) as usize;
        let sw = self.width.max(1) as usize;
        let sh = self.height.max(1) as usize;
        let scale_x = sw as f64 / nw as f64;
        let scale_y = sh as f64 / nh as f64;
        let support_x = (3.0 * scale_x.max(1.0)).ceil() as i32;
        let support_y = (3.0 * scale_y.max(1.0)).ceil() as i32;
        let inv_sx = 1.0 / scale_x.max(1.0);
        let inv_sy = 1.0 / scale_y.max(1.0);

        let mut tmp = vec![0.0f64; nw * sh * 4];
        for y in 0..sh {
            for x in 0..nw {
                let src_x = (x as f64 + 0.5) * scale_x - 0.5;
                let center = src_x.floor() as i32;
                let mut acc = [0.0f64; 4];
                let mut wsum = 0.0f64;
                for k in (center - support_x)..=(center + support_x) {
                    let w = Self::lanczos3_kernel((src_x - k as f64) * inv_sx);
                    if w.abs() < 1e-9 {
                        continue;
                    }
                    let px = self.sample_clamped(k, y as i32);
                    for c in 0..4 {
                        acc[c] += px[c] * w;
                    }
                    wsum += w;
                }
                let out_i = (y * nw + x) * 4;
                let norm = if wsum.abs() > 1e-9 { 1.0 / wsum } else { 1.0 };
                for c in 0..4 {
                    tmp[out_i + c] = (acc[c] * norm).clamp(0.0, 255.0);
                }
            }
        }

        let mut out = Canvas2D::new(new_w.max(1), new_h.max(1), Rgba::rgb(0, 0, 0));
        for y in 0..nh {
            let src_y = (y as f64 + 0.5) * scale_y - 0.5;
            let center = src_y.floor() as i32;
            for x in 0..nw {
                let mut acc = [0.0f64; 4];
                let mut wsum = 0.0f64;
                for k in (center - support_y)..=(center + support_y) {
                    let w = Self::lanczos3_kernel((src_y - k as f64) * inv_sy);
                    if w.abs() < 1e-9 {
                        continue;
                    }
                    let ky = k.clamp(0, sh as i32 - 1) as usize;
                    let ti = (ky * nw + x) * 4;
                    for c in 0..4 {
                        acc[c] += tmp[ti + c] * w;
                    }
                    wsum += w;
                }
                let oi = (y * nw + x) * 4;
                let norm = if wsum.abs() > 1e-9 { 1.0 / wsum } else { 1.0 };
                for c in 0..4 {
                    out.pixels[oi + c] = (acc[c] * norm).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        out
    }

    /// Upstream PR #18674 parity: Pure-Rust RAVU-style edge-directed sharpening 2x upscale.
    pub fn upscale_ravu_2x(&self) -> Canvas2D {
        let up = self.resize_lanczos3(self.width.saturating_mul(2), self.height.saturating_mul(2));
        let mut out = up.clone();
        let w = up.width as usize;
        let h = up.height as usize;
        for y in 1..h.saturating_sub(1) {
            for x in 1..w.saturating_sub(1) {
                let idx = (y * w + x) * 4;
                for c in 0..3 {
                    let ctr = up.pixels[idx + c] as f64;
                    let blur = (up.pixels[((y - 1) * w + x) * 4 + c] as f64
                        + up.pixels[((y + 1) * w + x) * 4 + c] as f64
                        + up.pixels[(y * w + x - 1) * 4 + c] as f64
                        + up.pixels[(y * w + x + 1) * 4 + c] as f64)
                        * 0.25;
                    let diff = ctr - blur;
                    // Edge-directed adaptive gain (avoids haloing on flat regions)
                    let gain = if diff.abs() > 4.0 { 0.42 } else { 0.14 };
                    out.pixels[idx + c] = (ctr + diff * gain).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        out
    }

    /// Upstream v0.49.0 parity: Toroidal circular cross-fade for seamless repeating textures.
    pub fn make_seamless_tile(&self, blend_px: u32) -> Canvas2D {
        let w = self.width as usize;
        let h = self.height as usize;
        if w < 4 || h < 4 {
            return self.clone();
        }
        let bx = (blend_px as usize).clamp(1, w / 3);
        let by = (blend_px as usize).clamp(1, h / 3);
        let mut out = self.clone();
        // Horizontal wrap blend
        for y in 0..h {
            for x in 0..bx {
                let t = x as f64 / bx as f64;
                let a = (y * w + x) * 4;
                let b = (y * w + (w - bx + x)) * 4;
                for c in 0..3 {
                    let va = self.pixels[a + c] as f64;
                    let vb = self.pixels[b + c] as f64;
                    let blended = va * (0.5 + 0.5 * t) + vb * (0.5 - 0.5 * t);
                    out.pixels[a + c] = blended.round().clamp(0.0, 255.0) as u8;
                    let inv = vb * (0.5 + 0.5 * (1.0 - t)) + va * (0.5 - 0.5 * (1.0 - t));
                    out.pixels[b + c] = inv.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        let horiz = out.clone();
        // Vertical wrap blend
        for y in 0..by {
            let t = y as f64 / by as f64;
            for x in 0..w {
                let a = (y * w + x) * 4;
                let b = ((h - by + y) * w + x) * 4;
                for c in 0..3 {
                    let va = horiz.pixels[a + c] as f64;
                    let vb = horiz.pixels[b + c] as f64;
                    let blended = va * (0.5 + 0.5 * t) + vb * (0.5 - 0.5 * t);
                    out.pixels[a + c] = blended.round().clamp(0.0, 255.0) as u8;
                    let inv = vb * (0.5 + 0.5 * (1.0 - t)) + va * (0.5 - 0.5 * (1.0 - t));
                    out.pixels[b + c] = inv.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        out
    }

    /// Upstream PR #18708 parity: Pure-Rust image/mask horizontal & vertical flip.
    pub fn flip_hv(&self, horizontal: bool, vertical: bool) -> Canvas2D {
        let w = self.width as usize;
        let h = self.height as usize;
        let mut out = Canvas2D::new(self.width, self.height, Rgba::rgb(0, 0, 0));
        for y in 0..h {
            let dy = if vertical { h - 1 - y } else { y };
            for x in 0..w {
                let dx = if horizontal { w - 1 - x } else { x };
                let si = (y * w + x) * 4;
                let di = (dy * w + dx) * 4;
                out.pixels[di..di + 4].copy_from_slice(&self.pixels[si..si + 4]);
            }
        }
        out
    }

    /// Upstream PR #18748 parity: Pure-Rust image/mask morphology (dilate / erode).
    pub fn morphology_dilate_erode(&self, dilate: bool, radius: i32) -> Canvas2D {
        let r = radius.clamp(1, 3);
        let w = self.width as i32;
        let h = self.height as i32;
        let mut out = self.clone();
        for y in 0..h {
            for x in 0..w {
                let mut best = if dilate { [0u8; 4] } else { [255u8; 4] };
                for ky in (y - r)..=(y + r) {
                    let cy = ky.clamp(0, h - 1) as usize;
                    for kx in (x - r)..=(x + r) {
                        let cx = kx.clamp(0, w - 1) as usize;
                        let si = (cy * w as usize + cx) * 4;
                        for c in 0..4 {
                            best[c] = if dilate {
                                best[c].max(self.pixels[si + c])
                            } else {
                                best[c].min(self.pixels[si + c])
                            };
                        }
                    }
                }
                let di = (y as usize * w as usize + x as usize) * 4;
                out.pixels[di..di + 4].copy_from_slice(&best);
            }
        }
        out
    }
}

/// Compact deterministic 5x7 studio bitmap font (ASCII + German umlauts).
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' | 'Ä' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | 'Ö' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' | 'Ü' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        'a' | 'ä' => [0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111],
        'b' => [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110],
        'c' => [0b00000, 0b00000, 0b01110, 0b10000, 0b10000, 0b10001, 0b01110],
        'd' => [0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111],
        'e' => [0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110],
        'f' => [0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000],
        'g' => [0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        'h' => [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
        'i' => [0b00100, 0b00000, 0b01100, 0b00100, 0b00100, 0b00100, 0b01110],
        'j' => [0b00010, 0b00000, 0b00110, 0b00010, 0b00010, 0b10010, 0b01100],
        'k' => [0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010],
        'l' => [0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'm' => [0b00000, 0b00000, 0b11010, 0b10101, 0b10101, 0b10001, 0b10001],
        'n' => [0b00000, 0b00000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
        'o' | 'ö' => [0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
        'p' => [0b00000, 0b00000, 0b11110, 0b10001, 0b11110, 0b10000, 0b10000],
        'q' => [0b00000, 0b00000, 0b01111, 0b10001, 0b01111, 0b00001, 0b00001],
        'r' => [0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000],
        's' | 'ß' => [0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110],
        't' => [0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110],
        'u' | 'ü' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b10011, 0b01101],
        'v' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'w' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10101, 0b10101, 0b01010],
        'x' => [0b00000, 0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001],
        'y' => [0b00000, 0b00000, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        'z' => [0b00000, 0b00000, 0b11111, 0b00010, 0b00100, 0b01000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b00000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '[' => [0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110],
        ']' => [0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110],
        '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
        ' ' => [0; 7],
        _ => [0b00000, 0b01110, 0b01010, 0b01110, 0b00000, 0b00000, 0b00000],
    }
}
