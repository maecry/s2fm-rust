//! DMX documents: binary v9 and keyvalues2 v4, written byte for byte like Valve's dmxconvert.
//! Layout and ordering rules come from IDA on dmxconvert.exe and from files it wrote (see re/).

use std::collections::HashMap;

/// Attribute type codes as stored in binary DMX; arrays are the base code + 32.
const TYPE_NAMES: [&str; 17] = [
    "unknown",
    "element",
    "int",
    "float",
    "bool",
    "string",
    "binary",
    "time",
    "color",
    "vector2",
    "vector3",
    "vector4",
    "qangle",
    "quaternion",
    "matrix",
    "uint64",
    "uint8",
];
const ELEMENT: u8 = 1;
const STRING: u8 = 5;
const BINARY: u8 = 6;
const QUATERNION: u8 = 13;
const MATRIX: u8 = 14;
const ARRAY: u8 = 32;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Index into `Doc::elements`, -1 for none.
    Element(i32),
    Int(i32),
    Float(f32),
    Bool(bool),
    Str(String),
    Binary(Vec<u8>),
    /// Ticks of 1/10000 s.
    Time(i32),
    Color([u8; 4]),
    /// vector2/3/4, qangle, quaternion and matrix: the type code and its floats.
    Floats(u8, Vec<f32>),
    UInt64(u64),
    UInt8(u8),
    /// Base type code and the items.
    Array(u8, Vec<Value>),
    /// A keyvalues2 reference by id, resolved to `Element` once the whole file is read.
    Ref([u8; 16]),
}

impl Value {
    fn code(&self) -> u8 {
        match self {
            Value::Element(_) | Value::Ref(_) => ELEMENT,
            Value::Int(_) => 2,
            Value::Float(_) => 3,
            Value::Bool(_) => 4,
            Value::Str(_) => STRING,
            Value::Binary(_) => BINARY,
            Value::Time(_) => 7,
            Value::Color(_) => 8,
            Value::Floats(c, _) => *c,
            Value::UInt64(_) => 15,
            Value::UInt8(_) => 16,
            Value::Array(c, _) => c + ARRAY,
        }
    }
}

/// dmxconvert normalizes every quaternion it reads, in single precision like Source's QuaternionNormalize.
fn floats(code: u8, mut fs: Vec<f32>) -> Value {
    if code == QUATERNION {
        let r2 = fs[0] * fs[0] + fs[1] * fs[1] + fs[2] * fs[2] + fs[3] * fs[3];
        if r2 != 0.0 {
            let inv = 1.0 / r2.sqrt();
            fs.iter_mut().for_each(|f| *f *= inv);
        }
    }
    Value::Floats(code, fs)
}

fn float_count(code: u8) -> Option<usize> {
    match code {
        9 => Some(2),
        10 | 12 => Some(3),
        11 | 13 => Some(4),
        MATRIX => Some(16),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Element {
    pub ty: String,
    pub name: String,
    pub id: [u8; 16],
    pub attrs: Vec<(String, Value)>,
}

impl Element {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}

/// A DMX file; `elements[0]` is the root.
#[derive(Clone, Debug)]
pub struct Doc {
    pub encoding: String,
    pub encoding_version: i32,
    pub format: String,
    pub format_version: i32,
    pub elements: Vec<Element>,
}

impl Doc {
    /// Gives every element a new id derived from `seed` and its old id (deterministic), so a
    /// session written from a template doesn't collide with the template inside SFM.
    pub fn fresh_ids(&mut self, seed: &str) {
        for e in &mut self.elements {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for b in seed.bytes().chain(e.id) {
                h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
            for (i, b) in e.id.iter_mut().enumerate() {
                h = (h ^ i as u64).wrapping_mul(0x100_0000_01b3);
                *b = (h >> 32) as u8;
            }
            e.id[7] = (e.id[7] & 0x0f) | 0x40; // version 4 (stored little-endian in the third group)
            e.id[8] = (e.id[8] & 0x3f) | 0x80;
        }
    }
}

// ---------- header ----------

/// Splits `<!-- dmx encoding E N format F M -->` off the front; returns the fields and the rest.
fn header(data: &[u8]) -> Result<(String, i32, String, i32, &[u8]), String> {
    if !data.starts_with(b"<!-- dmx") {
        return Err("not a DMX file".into());
    }
    let end = find(data, b"-->").ok_or("DMX header is not closed")?;
    let text = std::str::from_utf8(&data[..end]).map_err(|_| "DMX header is not text")?;
    let f: Vec<&str> = text.split_whitespace().collect();
    if f.len() != 8 || f[2] != "encoding" || f[5] != "format" {
        return Err(format!("unreadable DMX header '{}'", text.trim()));
    }
    let num = |s: &str| {
        s.parse::<i32>()
            .map_err(|_| format!("bad version '{s}' in DMX header"))
    };
    let mut rest = &data[end + 3..];
    for nl in [&b"\r\n"[..], b"\n"] {
        if let Some(r) = rest.strip_prefix(nl) {
            rest = r;
            break;
        }
    }
    Ok((f[3].into(), num(f[4])?, f[6].into(), num(f[7])?, rest))
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

pub fn read(data: &[u8]) -> Result<Doc, String> {
    let (encoding, ev, format, fv, rest) = header(data)?;
    let mut doc = Doc {
        encoding: encoding.clone(),
        encoding_version: ev,
        format,
        format_version: fv,
        elements: Vec::new(),
    };
    match (encoding.as_str(), ev) {
        ("binary", 9) => read_binary(&mut doc, rest)?,
        ("keyvalues2", 4) => read_kv2(&mut doc, rest)?,
        _ => return Err(format!("unsupported encoding {encoding} {ev}")),
    }
    if doc.elements.is_empty() {
        return Err("no elements".into());
    }
    Ok(doc)
}

// ---------- binary ----------

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let s = self
            .b
            .get(self.p..self.p.saturating_add(n))
            .ok_or("truncated data")?;
        self.p += n;
        Ok(s)
    }
    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(
            self.take(4)?.try_into().map_err(|_| "truncated data")?,
        ))
    }
    fn count(&mut self) -> Result<usize, String> {
        usize::try_from(self.i32()?).map_err(|_| "negative count".to_string())
    }
    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_bits(self.i32()? as u32))
    }
    fn cstr(&mut self) -> Result<String, String> {
        let rest = &self.b[self.p.min(self.b.len())..];
        let n = rest
            .iter()
            .position(|&c| c == 0)
            .ok_or("unterminated string")?;
        let s = String::from_utf8_lossy(&rest[..n]).into_owned();
        self.p += n + 1;
        Ok(s)
    }
}

fn read_binary(doc: &mut Doc, body: &[u8]) -> Result<(), String> {
    let body = body
        .strip_prefix(b"\0")
        .ok_or("binary DMX header must end with a NUL")?;
    let mut r = Rd { b: body, p: 0 };
    if r.i32()? != 0 {
        // shortcut: prefix elements (Source 2 file metadata) are refused; SFM sessions have none.
        return Err("prefix elements are not supported".into());
    }
    let strs = (0..r.count()?)
        .map(|_| r.cstr())
        .collect::<Result<Vec<_>, _>>()?;
    let s = |i: i32| {
        strs.get(i as usize)
            .cloned()
            .ok_or(format!("string index {i} out of range"))
    };
    let n = r.count()?;
    for _ in 0..n {
        let (ty, name) = (s(r.i32()?)?, s(r.i32()?)?);
        let id = r.take(16)?.try_into().map_err(|_| "truncated data")?;
        doc.elements.push(Element {
            ty,
            name,
            id,
            attrs: Vec::new(),
        });
    }
    for e in doc.elements.iter_mut() {
        let count = r.count()?;
        for _ in 0..count {
            let name = s(r.i32()?)?;
            let code = r.take(1)?[0];
            let v = if code > ARRAY {
                let items = (0..r.count()?)
                    .map(|_| bin_value(&mut r, code - ARRAY, &s, true, n))
                    .collect::<Result<_, _>>()?;
                Value::Array(code - ARRAY, items)
            } else {
                bin_value(&mut r, code, &s, false, n)?
            };
            e.attrs.push((name, v));
        }
    }
    if r.p != body.len() {
        return Err("trailing data after the last element".into());
    }
    Ok(())
}

fn bin_value(
    r: &mut Rd,
    code: u8,
    s: &dyn Fn(i32) -> Result<String, String>,
    in_array: bool,
    n: usize,
) -> Result<Value, String> {
    Ok(match code {
        ELEMENT => {
            let i = r.i32()?;
            if i < -1 || i >= n as i32 {
                // shortcut: -2 (an element in another file, by id) is refused; sessions never use it.
                return Err(format!("element index {i} out of range"));
            }
            Value::Element(i)
        }
        2 => Value::Int(r.i32()?),
        3 => Value::Float(r.f32()?),
        4 => Value::Bool(r.take(1)?[0] != 0),
        STRING if in_array => Value::Str(r.cstr()?),
        STRING => Value::Str(s(r.i32()?)?),
        BINARY => {
            let len = r.count()?;
            Value::Binary(r.take(len)?.to_vec())
        }
        7 => Value::Time(r.i32()?),
        8 => Value::Color(r.take(4)?.try_into().map_err(|_| "truncated data")?),
        15 => Value::UInt64(u64::from_le_bytes(
            r.take(8)?.try_into().map_err(|_| "truncated data")?,
        )),
        16 => Value::UInt8(r.take(1)?[0]),
        c => match float_count(c) {
            Some(k) => floats(c, (0..k).map(|_| r.f32()).collect::<Result<_, _>>()?),
            None => return Err(format!("unknown attribute type {c}")),
        },
    })
}

/// Children in the order dmxconvert walks them: attributes last to first, array items first to last.
fn children(e: &Element) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, v) in e.attrs.iter().rev() {
        match v {
            Value::Element(k) if *k >= 0 => out.push(*k as usize),
            Value::Array(ELEMENT, items) => out.extend(items.iter().filter_map(|i| match i {
                Value::Element(k) if *k >= 0 => Some(*k as usize),
                _ => None,
            })),
            _ => {}
        }
    }
    out
}

/// Depth-first order from the root, as both SFM and dmxconvert write elements.
fn order(doc: &Doc) -> Vec<usize> {
    let n = doc.elements.len();
    let mut seen = vec![false; n];
    let mut out = Vec::with_capacity(n);
    let mut stack: Vec<(Vec<usize>, usize)> = Vec::new();
    seen[0] = true;
    out.push(0);
    stack.push((children(&doc.elements[0]), 0));
    while let Some((kids, at)) = stack.last_mut() {
        let Some(&k) = kids.get(*at) else {
            stack.pop();
            continue;
        };
        *at += 1;
        if !seen[k] {
            seen[k] = true;
            out.push(k);
            stack.push((children(&doc.elements[k]), 0));
        }
    }
    // shortcut: elements unreachable from the root keep file order at the end; dmxconvert's
    // placement of them is unverified (sessions have none).
    out.extend((0..n).filter(|&i| !seen[i]));
    out
}

pub fn write_binary<'a>(doc: &'a Doc) -> Vec<u8> {
    let ord = order(doc);
    let mut new_idx = vec![0i32; ord.len()];
    for (new, &old) in ord.iter().enumerate() {
        new_idx[old] = new as i32;
    }
    let mut table: Vec<&str> = Vec::new();
    let mut index: HashMap<&str, i32> = HashMap::new();
    let mut add = |s: &'a str| {
        if !index.contains_key(s) {
            index.insert(s, table.len() as i32);
            table.push(s);
        }
    };
    // String table order: per element its type and name, then attribute names last to first
    // (each string value right after its name), then "name".
    for &i in &ord {
        let e = &doc.elements[i];
        add(&e.ty);
        add(&e.name);
        for (n, v) in e.attrs.iter().rev() {
            add(n);
            if let Value::Str(s) = v {
                add(s);
            }
        }
        add("name");
    }
    let idx = |s: &str| index[s].to_le_bytes();
    let mut out = format!(
        "<!-- dmx encoding binary 9 format {} {} -->\n",
        doc.format, doc.format_version
    )
    .into_bytes();
    out.push(0);
    out.extend(0i32.to_le_bytes());
    out.extend((table.len() as i32).to_le_bytes());
    for s in &table {
        out.extend(s.as_bytes());
        out.push(0);
    }
    out.extend((ord.len() as i32).to_le_bytes());
    for &i in &ord {
        let e = &doc.elements[i];
        out.extend(idx(&e.ty));
        out.extend(idx(&e.name));
        out.extend(e.id);
    }
    for &i in &ord {
        let e = &doc.elements[i];
        out.extend((e.attrs.len() as i32).to_le_bytes());
        for (n, v) in &e.attrs {
            out.extend(idx(n));
            out.push(v.code());
            if let Value::Array(_, items) = v {
                out.extend((items.len() as i32).to_le_bytes());
                for it in items {
                    put(&mut out, it, true, &new_idx, &idx);
                }
            } else {
                put(&mut out, v, false, &new_idx, &idx);
            }
        }
    }
    out
}

fn put(
    out: &mut Vec<u8>,
    v: &Value,
    in_array: bool,
    new_idx: &[i32],
    idx: &dyn Fn(&str) -> [u8; 4],
) {
    match v {
        Value::Element(k) => {
            out.extend(if *k < 0 { -1 } else { new_idx[*k as usize] }.to_le_bytes())
        }
        Value::Int(x) | Value::Time(x) => out.extend(x.to_le_bytes()),
        Value::Float(f) => out.extend(f.to_le_bytes()),
        Value::Bool(b) => out.push(*b as u8),
        Value::Str(s) if in_array => {
            out.extend(s.as_bytes());
            out.push(0);
        }
        Value::Str(s) => out.extend(idx(s)),
        Value::Binary(b) => {
            out.extend((b.len() as i32).to_le_bytes());
            out.extend(b);
        }
        Value::Color(c) => out.extend(c),
        Value::Floats(_, fs) => fs.iter().for_each(|f| out.extend(f.to_le_bytes())),
        Value::UInt64(x) => out.extend(x.to_le_bytes()),
        Value::UInt8(x) => out.push(*x),
        // INFALLIBLE: nested arrays and unresolved refs never survive read().
        Value::Array(..) | Value::Ref(_) => unreachable!("nested array or unresolved reference"),
    }
}

// ---------- keyvalues2 text ----------

fn guid_text(id: &[u8; 16]) -> String {
    // Stored like a Windows GUID: the first three groups little-endian.
    let o = [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15];
    let mut s = String::with_capacity(36);
    for (k, &i) in o.iter().enumerate() {
        if matches!(k, 4 | 6 | 8 | 10) {
            s.push('-');
        }
        s.push_str(&format!("{:02x}", id[i]));
    }
    s
}

fn parse_guid(s: &str) -> Result<[u8; 16], String> {
    let hex: String = s.chars().filter(|&c| c != '-').collect();
    let bad = || format!("bad element id '{s}'");
    if hex.len() != 32 {
        return Err(bad());
    }
    let mut raw = [0u8; 16];
    for (i, b) in raw.iter_mut().enumerate() {
        *b = u8::from_str_radix(hex.get(i * 2..i * 2 + 2).ok_or_else(bad)?, 16)
            .map_err(|_| bad())?;
    }
    let o = [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15];
    let mut id = [0u8; 16];
    for (k, &i) in o.iter().enumerate() {
        id[i] = raw[k];
    }
    Ok(id)
}

/// printf("%.10f") with trailing zeros (and a bare point) trimmed, as dmxconvert prints floats.
pub fn float_text(f: f32) -> String {
    let s = format!("{:.10}", f as f64);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn time_text(t: i32) -> String {
    let a = (t as i64).abs();
    format!(
        "{}{}.{:04}",
        if t < 0 { "-" } else { "" },
        a / 10000,
        a % 10000
    )
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            '\x0b' => o.push_str("\\v"),
            '\x08' => o.push_str("\\b"),
            '\r' => o.push_str("\\r"),
            '\x0c' => o.push_str("\\f"),
            '\x07' => o.push_str("\\a"),
            '\\' => o.push_str("\\\\"),
            '?' => o.push_str("\\?"),
            '\'' => o.push_str("\\'"),
            '"' => o.push_str("\\\""),
            c => o.push(c),
        }
    }
    o
}

fn scalar_text(v: &Value) -> String {
    match v {
        Value::Int(x) => x.to_string(),
        Value::Float(f) => float_text(*f),
        Value::Bool(b) => (*b as u8).to_string(),
        Value::Str(s) => escape(s),
        Value::Time(t) => time_text(*t),
        Value::Color(c) => format!("{} {} {} {}", c[0], c[1], c[2], c[3]),
        Value::Floats(_, fs) => fs
            .iter()
            .map(|f| float_text(*f))
            .collect::<Vec<_>>()
            .join(" "),
        Value::UInt64(x) => format!("0x{x:x}"),
        Value::UInt8(x) => x.to_string(),
        _ => String::new(),
    }
}

struct Kv2<'a> {
    doc: &'a Doc,
    top: Vec<bool>,
    out: String,
}

fn tabs(n: usize) -> String {
    "\t".repeat(n)
}

impl Kv2<'_> {
    fn element(&mut self, i: usize, ind: usize) {
        let e = &self.doc.elements[i];
        let t = tabs(ind);
        self.out += &format!(
            "{t}{{\r\n{t}\t\"id\" \"elementid\" \"{}\"\r\n",
            guid_text(&e.id)
        );
        if !e.name.is_empty() {
            self.out += &format!("{t}\t\"name\" \"string\" \"{}\"\r\n", escape(&e.name));
        }
        for (n, v) in &e.attrs {
            self.attr(n, v, ind + 1);
        }
        self.out += &format!("{t}}}");
    }

    /// Lines of a binary or matrix value between quote lines, without the final newline.
    fn block(&mut self, v: &Value, ind: usize) {
        let t = tabs(ind);
        self.out += &format!("{t}\"\r\n");
        match v {
            Value::Binary(b) => {
                for chunk in b.chunks(40) {
                    let hex: String = chunk.iter().map(|x| format!("{x:02X}")).collect();
                    self.out += &format!("{t}\t{hex}\r\n");
                }
            }
            Value::Floats(_, fs) => {
                for row in fs.chunks(4) {
                    let line: Vec<String> = row.iter().map(|f| float_text(*f)).collect();
                    self.out += &format!("{t}\t{}\r\n", line.join(" "));
                }
            }
            _ => {}
        }
        self.out += &format!("{t}\"");
    }

    fn reference(&self, k: i32) -> String {
        if k < 0 {
            String::new()
        } else {
            guid_text(&self.doc.elements[k as usize].id)
        }
    }

    fn attr(&mut self, n: &str, v: &Value, ind: usize) {
        let t = tabs(ind);
        match v {
            Value::Element(k) if *k >= 0 && !self.top[*k as usize] => {
                self.out += &format!("{t}\"{n}\" \"{}\"\r\n", self.doc.elements[*k as usize].ty);
                self.element(*k as usize, ind);
                self.out += "\r\n\r\n";
            }
            Value::Element(k) => {
                self.out += &format!("{t}\"{n}\" \"element\" \"{}\"\r\n", self.reference(*k))
            }
            Value::Binary(_) | Value::Floats(MATRIX, _) => {
                self.out += &format!("{t}\"{n}\" \"{}\" \r\n", TYPE_NAMES[v.code() as usize]);
                self.block(v, ind);
                self.out += "\r\n";
            }
            Value::Array(base, items) => {
                self.out += &format!(
                    "{t}\"{n}\" \"{}_array\" \r\n{t}[\r\n",
                    TYPE_NAMES[*base as usize]
                );
                for (j, it) in items.iter().enumerate() {
                    self.item(it, ind + 1);
                    self.out += if j + 1 < items.len() { ",\r\n" } else { "\r\n" };
                }
                self.out += &format!("{t}]\r\n");
            }
            _ => {
                let ty = TYPE_NAMES[v.code() as usize];
                self.out += &format!("{t}\"{n}\" \"{ty}\" \"{}\"\r\n", scalar_text(v));
            }
        }
    }

    fn item(&mut self, v: &Value, ind: usize) {
        let t = tabs(ind);
        match v {
            Value::Element(k) if *k >= 0 && !self.top[*k as usize] => {
                self.out += &format!("{t}\"{}\"\r\n", self.doc.elements[*k as usize].ty);
                self.element(*k as usize, ind);
            }
            Value::Element(k) => self.out += &format!("{t}\"element\" \"{}\"", self.reference(*k)),
            Value::Binary(_) | Value::Floats(MATRIX, _) => self.block(v, ind),
            _ => self.out += &format!("{t}\"{}\"", scalar_text(v)),
        }
    }
}

pub fn write_kv2(doc: &Doc) -> Vec<u8> {
    let n = doc.elements.len();
    let mut refs = vec![0u32; n];
    for e in &doc.elements {
        for (_, v) in &e.attrs {
            let items = match v {
                Value::Array(_, items) => items.as_slice(),
                v => std::slice::from_ref(v),
            };
            for it in items {
                if let Value::Element(k) = it
                    && *k >= 0
                {
                    refs[*k as usize] += 1;
                }
            }
        }
    }
    // An element is written in place where it is referenced exactly once; the rest stand alone.
    // shortcut: a cycle of single references is never written; sessions have none.
    let top: Vec<bool> = (0..n).map(|i| i == 0 || refs[i] != 1).collect();
    let mut w = Kv2 {
        doc,
        top,
        out: format!(
            "<!-- dmx encoding keyvalues2 4 format {} {} -->\r\n",
            doc.format, doc.format_version
        ),
    };
    for i in order(doc) {
        if w.top[i] {
            w.out += &format!("\"{}\"\r\n", doc.elements[i].ty);
            w.element(i, 0);
            w.out += "\r\n\r\n";
        }
    }
    w.out.into_bytes()
}

// ---------- keyvalues2 reader ----------

#[derive(Debug, PartialEq)]
enum Tok {
    Str(String),
    Sym(u8),
}

fn tokens(text: &str) -> Result<Vec<Tok>, String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            c if c.is_ascii_whitespace() => i += 1,
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            c @ (b'{' | b'}' | b'[' | b']' | b',') => {
                out.push(Tok::Sym(c));
                i += 1;
            }
            b'"' => {
                let mut s = Vec::new();
                i += 1;
                loop {
                    match b.get(i) {
                        None => return Err("unexpected end of file in a quoted string".into()),
                        Some(b'"') => break,
                        Some(b'\\') => {
                            let c = *b
                                .get(i + 1)
                                .ok_or("unexpected end of file in a quoted string")?;
                            s.push(match c {
                                b'n' => b'\n',
                                b't' => b'\t',
                                b'v' => 0x0b,
                                b'b' => 0x08,
                                b'r' => b'\r',
                                b'f' => 0x0c,
                                b'a' => 0x07,
                                c => c,
                            });
                            i += 2;
                        }
                        Some(&c) => {
                            s.push(c);
                            i += 1;
                        }
                    }
                }
                i += 1;
                out.push(Tok::Str(String::from_utf8_lossy(&s).into_owned()));
            }
            c => return Err(format!("unexpected character '{}'", c as char)),
        }
    }
    Ok(out)
}

struct Parser {
    toks: std::vec::IntoIter<Tok>,
    elements: Vec<Element>,
}

impl Parser {
    fn str(&mut self) -> Result<String, String> {
        match self.toks.next() {
            Some(Tok::Str(s)) => Ok(s),
            Some(Tok::Sym(c)) => Err(format!("expected a quoted string, found '{}'", c as char)),
            None => Err("unexpected end of file".into()),
        }
    }
    fn sym(&mut self, want: u8) -> Result<(), String> {
        match self.toks.next() {
            Some(Tok::Sym(c)) if c == want => Ok(()),
            _ => Err(format!("expected '{}'", want as char)),
        }
    }

    /// Reads `{ ... }` of an element of type `ty`; returns its index.
    fn element(&mut self, ty: String) -> Result<usize, String> {
        self.sym(b'{')?;
        let me = self.elements.len();
        self.elements.push(Element {
            ty,
            name: String::new(),
            id: [0; 16],
            attrs: Vec::new(),
        });
        loop {
            let name = match self.toks.next() {
                Some(Tok::Sym(b'}')) => break,
                Some(Tok::Str(s)) => s,
                _ => return Err("expected an attribute or '}'".into()),
            };
            let ty = self.str()?;
            if name == "id" && ty == "elementid" {
                self.elements[me].id = parse_guid(&self.str()?)?;
                continue;
            }
            if name == "name" && ty == "string" {
                self.elements[me].name = self.str()?;
                continue;
            }
            let v = if let Some(base) = ty.strip_suffix("_array") {
                let code = type_code(base).ok_or(format!("unknown attribute type '{ty}'"))?;
                self.sym(b'[')?;
                let mut items = Vec::new();
                loop {
                    match self.toks.next() {
                        Some(Tok::Sym(b']')) => break,
                        Some(Tok::Sym(b',')) => {}
                        Some(Tok::Str(s)) if code == ELEMENT => items.push(self.element_value(s)?),
                        Some(Tok::Str(s)) => items.push(scalar(code, &s)?),
                        _ => return Err(format!("bad item in array '{name}'")),
                    }
                }
                Value::Array(code, items)
            } else if let Some(code) = type_code(&ty) {
                if code == ELEMENT {
                    let s = self.str()?;
                    if s.is_empty() {
                        Value::Element(-1)
                    } else {
                        Value::Ref(parse_guid(&s)?)
                    }
                } else {
                    scalar(code, &self.str()?)?
                }
            } else {
                Value::Element(self.element(ty)? as i32)
            };
            self.elements[me].attrs.push((name, v));
        }
        Ok(me)
    }

    /// An element array item: `"element" "id"` or an inline `"Type" { ... }`.
    fn element_value(&mut self, first: String) -> Result<Value, String> {
        if first == "element" {
            let s = self.str()?;
            return Ok(if s.is_empty() {
                Value::Element(-1)
            } else {
                Value::Ref(parse_guid(&s)?)
            });
        }
        Ok(Value::Element(self.element(first)? as i32))
    }
}

fn type_code(name: &str) -> Option<u8> {
    TYPE_NAMES
        .iter()
        .position(|&n| n == name)
        .filter(|&c| c > 0)
        .map(|c| c as u8)
}

fn scalar(code: u8, s: &str) -> Result<Value, String> {
    let bad = || format!("bad {} value '{s}'", TYPE_NAMES[code as usize]);
    let float = |t: &str| -> Result<f32, String> { t.parse().map_err(|_| bad()) };
    Ok(match code {
        2 => Value::Int(s.trim().parse().map_err(|_| bad())?),
        // dmxconvert stores a lone float "-0" as +0, but keeps -0 inside vectors and quaternions.
        3 => Value::Float(float(s.trim())? + 0.0),
        4 => Value::Bool(s.trim().parse::<i32>().map_err(|_| bad())? != 0),
        STRING => Value::Str(s.to_string()),
        BINARY => {
            let hex: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
            if !hex.len().is_multiple_of(2) {
                return Err(bad());
            }
            let bytes = hex
                .chunks(2)
                .map(|p| {
                    u8::from_str_radix(std::str::from_utf8(p).unwrap_or("x"), 16).map_err(|_| bad())
                })
                .collect::<Result<_, _>>()?;
            Value::Binary(bytes)
        }
        7 => Value::Time((s.trim().parse::<f64>().map_err(|_| bad())? * 10000.0).round() as i32),
        8 => {
            let c: Vec<u8> = s
                .split_whitespace()
                .map(|t| t.parse().map_err(|_| bad()))
                .collect::<Result<_, _>>()?;
            Value::Color(c.try_into().map_err(|_| bad())?)
        }
        15 => {
            let t = s.trim();
            Value::UInt64(
                match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                    Some(h) => u64::from_str_radix(h, 16),
                    None => t.parse(),
                }
                .map_err(|_| bad())?,
            )
        }
        16 => Value::UInt8(s.trim().parse().map_err(|_| bad())?),
        c => {
            let fs: Vec<f32> = s.split_whitespace().map(float).collect::<Result<_, _>>()?;
            if Some(fs.len()) != float_count(c) {
                return Err(bad());
            }
            floats(c, fs)
        }
    })
}

fn read_kv2(doc: &mut Doc, body: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(body).map_err(|_| "keyvalues2 text is not UTF-8")?;
    let mut p = Parser {
        toks: tokens(text)?.into_iter(),
        elements: Vec::new(),
    };
    while let Some(t) = p.toks.next() {
        match t {
            Tok::Str(ty) => {
                p.element(ty)?;
            }
            Tok::Sym(c) => return Err(format!("unexpected '{}'", c as char)),
        }
    }
    let mut by_id = HashMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        if by_id.insert(e.id, i as i32).is_some() {
            return Err(format!("element id {} is used twice", guid_text(&e.id)));
        }
    }
    let resolve = |v: &mut Value| -> Result<(), String> {
        if let Value::Ref(id) = v {
            *v = Value::Element(
                *by_id
                    .get(id)
                    .ok_or(format!("reference to unknown element {}", guid_text(id)))?,
            );
        }
        Ok(())
    };
    for e in &mut p.elements {
        for (_, v) in &mut e.attrs {
            if let Value::Array(_, items) = v {
                items.iter_mut().try_for_each(resolve)?;
            } else {
                resolve(v)?;
            }
        }
    }
    doc.elements = p.elements;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_print_like_dmxconvert() {
        assert_eq!(float_text(0.2), "0.200000003");
        assert_eq!(float_text(60.0), "60");
        assert_eq!(float_text(1e30), "1000000015047466219876688855040");
        assert_eq!(float_text(4e-11), "0");
        assert_eq!(float_text(1e-7), "0.0000001");
    }

    #[test]
    fn times_print_with_four_decimals() {
        assert_eq!(time_text(-1), "-0.0001");
        assert_eq!(time_text(-2147483647), "-214748.3647");
        assert_eq!(time_text(600000), "60.0000");
    }

    #[test]
    fn guid_round_trips() {
        let s = "766d6721-1b0f-4a4e-a8d3-c2550ab7e795";
        assert_eq!(guid_text(&parse_guid(s).unwrap()), s);
    }

    #[test]
    fn escapes_like_c() {
        assert_eq!(escape("it's ? \"q\"\\\t"), "it\\'s \\? \\\"q\\\"\\\\\\t");
    }
}
