//! The map's env cubemaps, as the deferred lighting shader blends them into specular: one BC6H
//! cube array (`cubemaps/env_cubemap_array.vtex_c`, every mip GGX-prefiltered) and the entities
//! that place each cube (env_cubemap_box, env_combined_light_probe_volume: origin, yaw,
//! box_mins/maxs, edge_fade_dists, array_index).
//!
//! The vtex is read here because Source2Viewer's export keeps only mip 0, and rough surfaces
//! sample the prefiltered mips. Only what the upload needs is read: the DATA block's size,
//! depth, mip count and format, and its radiance SH (VTEX_EXTRA_DATA_CUBEMAP_RADIANCE_SH, 27
//! floats per cube: 9 SH coefficients each of R, G, B). The texels follow the resource
//! uncompressed, smallest mip first, each mip layer-major (layer * 6 + face).

use std::collections::HashMap;
use std::path::Path;

pub struct Cubes {
    pub size: u32,
    pub mips: u32,
    pub layers: u32,
    /// BC6H blocks, mip 0 first, each mip (layer * 6 + face) slices.
    pub data: Vec<u8>,
    sh: Vec<f32>,
}

const BC6H: u8 = 19;
const RADIANCE_SH: u32 = 5;

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], o: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?) as usize)
}

/// Bytes of one BC6H face at mip `m` of a `size` cube.
fn face_bytes(size: u32, m: u32) -> usize {
    let blocks = (size >> m).div_ceil(4).max(1) as usize;
    blocks * blocks * 16
}

pub fn load(path: &Path) -> Result<Cubes, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let bad = || format!("{}: not a BC6H cube array", path.display());
    let start = u32_at(&b, 0).ok_or_else(bad)?;
    let (blocks_at, count) = (
        8 + u32_at(&b, 8).ok_or_else(bad)?,
        u32_at(&b, 12).ok_or_else(bad)?,
    );
    let data = (0..count)
        .map(|i| blocks_at + i * 12)
        .find(|&e| b.get(e..e + 4) == Some(b"DATA"))
        .and_then(|e| Some(e + 4 + u32_at(&b, e + 4)?))
        .ok_or_else(bad)?;
    let (size, layers) = (
        u16_at(&b, data + 20).ok_or_else(bad)?,
        u16_at(&b, data + 24).ok_or_else(bad)?,
    );
    let (format, mips) = (
        *b.get(data + 26).ok_or_else(bad)?,
        *b.get(data + 27).ok_or_else(bad)?,
    );
    let (size, layers, mips) = (size as u32, layers as u32, mips as u32);
    let per_mip = |m| face_bytes(size, m) * 6 * layers as usize;
    if format != BC6H || start + (0..mips).map(per_mip).sum::<usize>() != b.len() {
        return Err(bad());
    }
    // Extra data: (type, offset, size) entries; the SH entry points at (offset, count) floats.
    let extra = data + 32 + u32_at(&b, data + 32).ok_or_else(bad)?;
    let mut sh = Vec::new();
    for i in 0..u32_at(&b, data + 36).ok_or_else(bad)? {
        let e = extra + i * 12;
        if u32_at(&b, e) == Some(RADIANCE_SH as usize) {
            let x = e + 4 + u32_at(&b, e + 4).ok_or_else(bad)?;
            let (at, n) = (
                x + u32_at(&b, x).ok_or_else(bad)?,
                u32_at(&b, x + 4).ok_or_else(bad)?,
            );
            sh = b
                .get(at..at + n * 4)
                .ok_or_else(bad)?
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect();
        }
    }
    // Mips are stored smallest first; hand them out largest first.
    let mut out = Vec::with_capacity(b.len() - start);
    let mut end = b.len();
    for m in 0..mips {
        out.extend_from_slice(&b[end - per_mip(m)..end]);
        end -= per_mip(m);
    }
    Ok(Cubes {
        size,
        mips,
        layers,
        data: out,
        sh,
    })
}

impl Cubes {
    /// Byte range of mip `m` in `data`.
    pub fn mip(&self, m: u32) -> std::ops::Range<usize> {
        let per = |k| face_bytes(self.size, k) * 6 * self.layers as usize;
        let s = (0..m).map(per).sum();
        s..s + per(m)
    }
}

/// Values per map in `table`: five vec4s.
pub const STRIDE: usize = 20;

/// The env maps of an entity lump (`default_ents.vents`), in lump order (the game's: it walks
/// them front to back, each taking what the ones before left), as five vec4s each: origin and
/// cos -yaw; box mins and sin -yaw; box maxs and array layer; 1 / edge fade per axis (a hard
/// edge where the fade is 0); the normalization SH (world space, `normalization`).
/// shortcut: yaw only (every dl_midtown env map has zero pitch and roll); sphere env_cubemaps
/// (none in dl_midtown) are skipped.
pub fn table(text: &str, cubes: &Cubes) -> Vec<f32> {
    let mut out = Vec::new();
    for rec in text.split("\n====") {
        let mut kv = HashMap::new();
        for line in rec.lines() {
            if let Some((k, v)) = line.split_once(char::is_whitespace) {
                kv.insert(k.to_ascii_lowercase(), v.trim().to_string());
            }
        }
        let class = kv.get("classname").map(String::as_str);
        if !matches!(
            class,
            Some("\"env_cubemap_box\"" | "\"env_combined_light_probe_volume\"")
        ) || !kv
            .get("cubemaptexture")
            .is_some_and(|t| t.contains(".vtex"))
        {
            continue;
        }
        let v3 = |k: &str| -> Option<[f32; 3]> {
            let s = kv.get(k)?.trim_matches(|c| c == '[' || c == ']');
            let n: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (n.len() == 3).then(|| [n[0], n[1], n[2]])
        };
        let (Some(o), Some(a), Some(lo), Some(hi), Some(layer)) = (
            v3("origin"),
            v3("angles"),
            v3("box_mins"),
            v3("box_maxs"),
            kv.get("array_index").and_then(|v| v.parse::<u32>().ok()),
        ) else {
            continue;
        };
        if layer >= cubes.layers {
            continue;
        }
        let fade = v3("edge_fade_dists").unwrap_or([0.0; 3]);
        let (s, c) = (-a[1]).to_radians().sin_cos();
        let inv = fade.map(|d| if d > 0.0 { 1.0 / d } else { 1e30 });
        out.extend_from_slice(&[o[0], o[1], o[2], c, lo[0], lo[1], lo[2], s]);
        out.extend_from_slice(&[
            hi[0],
            hi[1],
            hi[2],
            layer as f32,
            inv[0],
            inv[1],
            inv[2],
            0.0,
        ]);
        out.extend_from_slice(&normalization(&cubes.sh, layer as usize, c, s));
    }
    out
}

/// A cube's radiance as a luminance SH the shader evaluates as dot((n, 1), sh), in the units of
/// the diffuse irradiance / pi it is compared with: the constant band * Y00, the linear band
/// (stored y, z, x with y and x negated) * Y1 * 2/3, rotated to world space, and scaled down so
/// the sum stays positive for every normal (Source2Viewer SceneEnvMap.CalculateNormalizationSH).
/// `c`, `s`: cos and sin of -yaw.
fn normalization(sh: &[f32], layer: usize, c: f32, s: f32) -> [f32; 4] {
    let Some(k) = sh.get(layer * 27..layer * 27 + 27) else {
        return [0.0; 4];
    };
    let luma = |b: usize| 0.2126 * k[b] + 0.7152 * k[9 + b] + 0.0722 * k[18 + b];
    let constant = luma(0) * 0.282095;
    if constant <= 0.0 {
        return [0.0, 0.0, 0.0, 0.01];
    }
    let l = [-luma(3) * 0.325735, -luma(1) * 0.325735, luma(2) * 0.325735];
    // Local to world: rotate by +yaw.
    let w = [l[0] * c + l[1] * s, -l[0] * s + l[1] * c, l[2]];
    let len = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2] + constant * constant).sqrt();
    let scale = (constant * 0.99 / len).min(1.0);
    [w[0] * scale, w[1] * scale, w[2] * scale, constant]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization_rotates_and_stays_positive() {
        let mut sh = vec![0.0; 27];
        // Luminance 1 in the constant band, a strong +x lobe (stored at index 3, negated).
        for ch in 0..3 {
            sh[ch * 9] = 1.0;
            sh[ch * 9 + 3] = -10.0;
        }
        let n = normalization(&sh, 0, 1.0, 0.0);
        assert!((n[3] - 0.282095).abs() < 1e-5);
        assert!(n[0] > 0.0 && n[1].abs() < 1e-6);
        // Clamped: the dot with -x stays positive.
        assert!(n[3] - n[0] > 0.0);
        // Yaw 90 (c = cos -90 = 0, s = sin -90 = -1): +x local is +y world.
        let r = normalization(&sh, 0, 0.0, -1.0);
        assert!(r[0].abs() < 1e-6 && (r[1] - n[0]).abs() < 1e-6);
    }

    #[test]
    fn mips_are_laid_out_largest_first() {
        let c = Cubes {
            size: 8,
            mips: 2,
            layers: 1,
            data: vec![],
            sh: vec![],
        };
        assert_eq!(c.mip(0), 0..4 * 16 * 6);
        assert_eq!(c.mip(1), 4 * 16 * 6..5 * 16 * 6);
    }
}
