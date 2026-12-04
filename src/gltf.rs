//! Reading Source2Viewer glTF exports (glTF axes = Source (y, z, x), meters): node matrices,
//! accessors, and which files make up a map. Shared by the editor's preview and `s2fm render`.

use serde_json::Value as Json;
use std::path::{Path, PathBuf};

/// The glTF exports to load for map `maps/<name>.vmap`: every `.gltf` in
/// `<assets>/deadlock/maps/<name>/` and its subfolders, except physics, lit copies, and
/// files whose buffers are over 400 MB (the full-map export), and deeper copies of a file name.
pub fn files_for(assets: &Path, map: &str) -> Vec<PathBuf> {
    let name = map
        .rsplit('/')
        .next()
        .unwrap_or(map)
        .trim_end_matches(".vmap");
    let mut out = Vec::new();
    walk(&assets.join("deadlock/maps").join(name), &mut out);
    out.retain(|p| {
        let n = p
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().to_lowercase());
        let big = p
            .with_extension("bin")
            .metadata()
            .is_ok_and(|m| m.len() > 400 << 20)
            || p.with_file_name(format!(
                "{}_0.bin",
                p.file_stem().unwrap_or_default().to_string_lossy()
            ))
            .exists();
        !n.contains("physics") && !n.contains("-lit") && !big
    });
    // A same-named file deeper down is a cropped copy (e.g. shot-block/): keep the shallowest.
    out.sort_by_key(|p| (p.components().count(), p.clone()));
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.file_name().map(|n| n.to_os_string())));
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "gltf") {
            out.push(p);
        }
    }
}

pub fn mat_mul(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut o = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    o
}

/// A node's local matrix (column-major), from `matrix` or translation/rotation/scale.
pub fn local(node: &Json) -> [f64; 16] {
    let f = |v: &Json, i: usize, d: f64| v.get(i).and_then(Json::as_f64).unwrap_or(d);
    if let Some(m) = node.get("matrix") {
        return std::array::from_fn(|i| f(m, i, 0.0));
    }
    let (t, r, s) = (&node["translation"], &node["rotation"], &node["scale"]);
    let (x, y, z, w) = (f(r, 0, 0.0), f(r, 1, 0.0), f(r, 2, 0.0), f(r, 3, 1.0));
    let (sx, sy, sz) = (f(s, 0, 1.0), f(s, 1, 1.0), f(s, 2, 1.0));
    [
        (1.0 - 2.0 * (y * y + z * z)) * sx,
        2.0 * (x * y + z * w) * sx,
        2.0 * (x * z - y * w) * sx,
        0.0,
        2.0 * (x * y - z * w) * sy,
        (1.0 - 2.0 * (x * x + z * z)) * sy,
        2.0 * (y * z + x * w) * sy,
        0.0,
        2.0 * (x * z + y * w) * sz,
        2.0 * (y * z - x * w) * sz,
        (1.0 - 2.0 * (x * x + y * y)) * sz,
        0.0,
        f(t, 0, 0.0),
        f(t, 1, 0.0),
        f(t, 2, 0.0),
        1.0,
    ]
}

/// Every mesh node of the default scene (node, mesh, world matrix), parents first.
pub fn mesh_nodes(json: &Json) -> Vec<(usize, usize, [f64; 16])> {
    let ident = local(&Json::Null);
    let mut stack: Vec<(usize, [f64; 16])> = json["scenes"]
        [json["scene"].as_u64().unwrap_or(0) as usize]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_u64().map(|n| (n as usize, ident)))
        .collect();
    let mut out = Vec::new();
    while let Some((ni, parent)) = stack.pop() {
        let node = &json["nodes"][ni];
        let m = mat_mul(&parent, &local(node));
        for c in node["children"].as_array().into_iter().flatten() {
            if let Some(c) = c.as_u64() {
                stack.push((c as usize, m));
            }
        }
        if let Some(mi) = node["mesh"].as_u64() {
            out.push((ni, mi as usize, m));
        }
    }
    out
}

pub struct Gltf {
    pub json: Json,
    pub buffers: Vec<Vec<u8>>,
    path: PathBuf,
    /// Buffer views read one by one (`fetch`), for files too big to read whole.
    views: std::collections::HashMap<usize, Vec<u8>>,
}

impl Gltf {
    /// A `.gltf` without its buffers (`fetch` the accessors you need), or a `.glb` with its
    /// binary chunk as buffer 0.
    pub fn open(path: &Path) -> Result<Gltf, String> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let bad = |e: String| format!("{}: {e}", path.display());
        let (json, buffers) = if data.starts_with(b"glTF") {
            let u32_at = |o: usize| {
                data.get(o..o + 4)
                    .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
                    .ok_or_else(|| bad("truncated glb".into()))
            };
            let n = u32_at(12)?;
            let json = serde_json::from_slice(data.get(20..20 + n).ok_or("truncated glb")?)
                .map_err(|e| bad(e.to_string()))?;
            let bin = match data.get(20 + n..) {
                Some(rest) if rest.len() >= 8 => {
                    let len = u32_at(20 + n)?;
                    vec![rest.get(8..8 + len).ok_or("truncated glb")?.to_vec()]
                }
                _ => Vec::new(),
            };
            (json, bin)
        } else {
            (
                serde_json::from_slice(&data).map_err(|e| bad(e.to_string()))?,
                Vec::new(),
            )
        };
        Ok(Gltf {
            json,
            buffers,
            path: path.to_path_buf(),
            views: Default::default(),
        })
    }

    /// A `.gltf` with its external `.bin` buffers.
    pub fn load(path: &Path) -> Result<Gltf, String> {
        let mut g = Gltf::open(path)?;
        for b in g.json["buffers"].as_array().into_iter().flatten() {
            let uri = b["uri"]
                .as_str()
                .ok_or("embedded glTF buffers are not supported")?;
            let p = path.with_file_name(unquote(uri));
            g.buffers
                .push(std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?);
        }
        Ok(g)
    }

    /// Reads the buffer views behind `accessors` from disk, in file order.
    pub fn fetch(&mut self, accessors: impl IntoIterator<Item = usize>) -> Result<(), String> {
        use std::io::{Read, Seek, SeekFrom};
        let j = &self.json;
        let n = |v: &Json, k: &str| v[k].as_u64().unwrap_or(0) as usize;
        let mut want: Vec<(usize, usize, usize, usize)> = accessors
            .into_iter()
            .filter_map(|a| j["accessors"][a]["bufferView"].as_u64())
            .map(|v| v as usize)
            .filter(|v| !self.views.contains_key(v))
            // A glb's buffer is already in memory.
            .filter(|&v| n(&j["bufferViews"][v], "buffer") >= self.buffers.len())
            .map(|v| {
                let bv = &j["bufferViews"][v];
                (n(bv, "buffer"), n(bv, "byteOffset"), n(bv, "byteLength"), v)
            })
            .collect();
        want.sort();
        want.dedup();
        let mut file: Option<(usize, std::fs::File)> = None;
        for (b, off, len, v) in want {
            if file.as_ref().is_none_or(|(fb, _)| *fb != b) {
                let uri = j["buffers"][b]["uri"]
                    .as_str()
                    .ok_or("embedded glTF buffers are not supported")?;
                let p = self.path.with_file_name(unquote(uri));
                let f = std::fs::File::open(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                file = Some((b, f));
            }
            let Some((_, f)) = file.as_mut() else {
                continue;
            };
            let mut data = vec![0; len];
            f.seek(SeekFrom::Start(off as u64))
                .and_then(|_| f.read_exact(&mut data))
                .map_err(|e| format!("{}: {e}", self.path.display()))?;
            self.views.insert(v, data);
        }
        Ok(())
    }

    /// An accessor's elements as f64 (any component type), `n` components each.
    pub fn read(&self, acc: usize) -> Option<(Vec<f64>, usize)> {
        let a = &self.json["accessors"][acc];
        let n = match a["type"].as_str()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => return None,
        };
        let ct = a["componentType"].as_u64()?;
        let size = match ct {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => return None,
        };
        let bvi = a["bufferView"].as_u64()? as usize;
        let bv = &self.json["bufferViews"][bvi];
        let off = bv["byteOffset"].as_u64().unwrap_or(0) as usize;
        let (buf, base) = match self.views.get(&bvi) {
            Some(v) => (v, off),
            None => (self.buffers.get(bv["buffer"].as_u64()? as usize)?, 0),
        };
        let start = off - base + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let stride = bv["byteStride"].as_u64().map_or(n * size, |s| s as usize);
        let count = a["count"].as_u64()? as usize;
        let norm = a["normalized"].as_bool().unwrap_or(false);
        let mut out = Vec::with_capacity(count * n);
        for i in 0..count {
            for k in 0..n {
                let o = start + i * stride + k * size;
                let b = buf.get(o..o + size)?;
                let v = match ct {
                    5126 => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                    5125 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                    5123 => {
                        u16::from_le_bytes([b[0], b[1]]) as f64 / if norm { 65535.0 } else { 1.0 }
                    }
                    5121 => b[0] as f64 / if norm { 255.0 } else { 1.0 },
                    5122 => i16::from_le_bytes([b[0], b[1]]) as f64,
                    _ => b[0] as i8 as f64,
                };
                out.push(v);
            }
        }
        Some((out, n))
    }

    /// The image file behind texture `index`, if it is an external file.
    pub fn image(&self, base: &Path, texture: &Json) -> Option<PathBuf> {
        let t = texture["index"].as_u64()?;
        let i = self.json["textures"][t as usize]["source"].as_u64()?;
        let uri = self.json["images"][i as usize]["uri"].as_str()?;
        Some(base.with_file_name(unquote(uri)))
    }
}

/// URI percent-decoding (`%20` -> space).
fn unquote(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = b
            .get(i + 1..i + 3)
            .and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        match (b[i], hex) {
            (b'%', Some(v)) => {
                out.push(v);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn trs_and_matrix_agree() {
        let n = serde_json::json!({"translation": [1, 2, 3], "rotation": [0, std::f64::consts::FRAC_1_SQRT_2, 0, std::f64::consts::FRAC_1_SQRT_2]});
        let m = super::local(&n);
        // 90 degrees about Y takes +X to -Z.
        assert!((m[2] + 1.0).abs() < 1e-6 && m[0].abs() < 1e-6);
        assert_eq!(&m[12..15], &[1.0, 2.0, 3.0]);
        let id = super::mat_mul(&m, &super::local(&serde_json::Value::Null));
        assert!(id.iter().zip(m).all(|(a, b)| (a - b).abs() < 1e-12));
    }

    #[test]
    fn unquotes_uris() {
        assert_eq!(super::unquote("a%20b_%C3%A9.png"), "a b_é.png");
        assert_eq!(super::unquote("100%"), "100%");
    }
}
