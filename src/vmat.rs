//! Window materials (environment_parallax_layered.vfx) from vmats that Source2Viewer decompiled
//! into `<map>/materials/` (`-d`, which also writes each layer's textures there). The map's glTF
//! export only carries the glass layer; the light seen through a window is in layers 2 and 3:
//! a shade or curtain (Color2, covered by Mask2, glowing by SelfIllumMask2) in front of an
//! interior (Color3, glowing by Layer3SelfIllumMask).
//! shortcut: the parallax offsets, the glass layer and reflections are left out; add parallax if
//! windows look flat in close shots.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The `"key" "value"` pairs of a decompiled vmat (nested blocks are flattened).
pub fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let mut q = l.split('"').skip(1).step_by(2);
            Some((q.next()?.to_string(), q.next()?.to_string()))
        })
        .collect()
}

/// Every `.vmat` under `dir`, by file stem (the material name the glTF export uses).
pub fn index(dir: &Path) -> HashMap<String, PathBuf> {
    let mut out = HashMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x == "vmat")
                && let Some(s) = p.file_stem().and_then(|s| s.to_str())
            {
                out.insert(s.to_string(), p);
            }
        }
    }
    out
}

/// A window material's shading: (layer 2 strength rgb, layer 3 strength rgb,
/// [layer 2 on uv1, layer 3 on uv1, layer 3 vertex colour strength]).
pub struct Window {
    pub glow2: [f32; 3],
    pub glow3: [f32; 3],
    pub flags: [f32; 3],
}

fn floats(v: Option<&String>) -> Vec<f32> {
    v.map_or(vec![], |s| {
        s.trim_matches(|c| c == '[' || c == ']')
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect()
    })
}

/// The window shading of a vmat, None for any other shader.
pub fn window(kv: &HashMap<String, String>) -> Option<Window> {
    if kv.get("shader")? != "environment_parallax_layered.vfx" {
        return None;
    }
    let f = |k: &str, d: f32| floats(kv.get(k)).first().copied().unwrap_or(d);
    let glow = |n: u32| {
        let t = floats(kv.get(&format!("g_vEmissiveTint{n}")));
        let level = f(&format!("g_flEmissiveLevel{n}"), 1.0);
        std::array::from_fn(|i| t.get(i).copied().unwrap_or(1.0) * level)
    };
    Some(Window {
        glow2: glow(2),
        glow3: glow(3),
        flags: [
            f("g_bLayer2UseSecondaryUV", 0.0),
            f("g_bLayer3UseSecondaryUV", 0.0),
            f("g_fVertexColorStrength3", 0.0),
        ],
    })
}

/// A vmat texture value: an image path relative to `root`, or a constant `[r g b a]`.
fn tex(kv: &HashMap<String, String>, key: &str, root: &Path) -> Option<image::RgbaImage> {
    let v = kv.get(key)?;
    if v.starts_with('[') {
        let c = floats(Some(v));
        let px = std::array::from_fn(|i| (c.get(i).copied().unwrap_or(1.0) * 255.0).round() as u8);
        return Some(image::RgbaImage::from_pixel(1, 1, image::Rgba(px)));
    }
    image::open(root.join(v)).ok().map(|i| i.to_rgba8())
}

/// Contrast, saturation, brightness (g_vAlbedoContrastSaturationBrightness), on sRGB bytes.
fn acsb(c: [u8; 4], k: &[f32]) -> [f32; 3] {
    let (con, sat, bri) = (
        k.first().copied().unwrap_or(1.0),
        k.get(1).copied().unwrap_or(1.0),
        k.get(2).copied().unwrap_or(1.0),
    );
    let c = [c[0], c[1], c[2]].map(|x| ((x as f32 / 255.0 - 0.5) * con + 0.5).max(0.0));
    let luma = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    c.map(|x| ((luma + (x - luma) * sat) * bri).clamp(0.0, 1.0))
}

/// Layer `n` (2 or 3) as one sRGB image: colour times its glow mask, alpha = coverage (Mask2;
/// 1 for layer 3). `root` is the folder the vmat's texture paths start from.
pub fn layer(vmat: &Path, root: &Path, n: u32) -> Option<image::RgbaImage> {
    let kv = parse(&std::fs::read_to_string(vmat).ok()?);
    let white = || image::RgbaImage::from_pixel(1, 1, image::Rgba([255; 4]));
    let (glow, cover) = if n == 2 {
        ("TextureSelfIllumMask2", tex(&kv, "TextureMask2", root))
    } else {
        ("TextureLayer3SelfIllumMask", None)
    };
    let color = tex(&kv, &format!("TextureColor{n}"), root).unwrap_or_else(white);
    let glow = tex(&kv, glow, root).unwrap_or_else(white);
    let cover = cover.unwrap_or_else(white);
    let k = floats(kv.get(&format!("g_vAlbedoContrastSaturationBrightness{n}")));
    let (w, h) = [&color, &glow, &cover]
        .iter()
        .fold((1, 1), |(w, h), i| (w.max(i.width()), h.max(i.height())));
    let at =
        |i: &image::RgbaImage, x: u32, y: u32| *i.get_pixel(x * i.width() / w, y * i.height() / h);
    Some(image::RgbaImage::from_fn(w, h, |x, y| {
        let c = acsb(at(&color, x, y).0, &k);
        let g = at(&glow, x, y)[0] as f32 / 255.0;
        let px = c.map(|v| (v * g * 255.0).round() as u8);
        image::Rgba([px[0], px[1], px[2], at(&cover, x, y)[0]])
    }))
}

#[cfg(test)]
mod tests {
    const VMAT: &str = "\"Layer0\"\n{\n\t\"shader\"\t\"environment_parallax_layered.vfx\"\n\
        \t\"g_bLayer2UseSecondaryUV\"\t\"1\"\n\t\"g_flEmissiveLevel2\"\t\"0.5\"\n\
        \t\"g_vEmissiveTint2\"\t\"[1.0 0.5 0.25 0.0]\"\n\t\"TextureMask2\"\t\"[1.0 1.0 1.0 0.0]\"\n\
        \t\"TextureColor2\"\t\"[0.5 0.5 0.5 0.0]\"\n\t\"TextureSelfIllumMask2\"\t\"[0.0 0.0 0.0 0.0]\"\n}\n";

    #[test]
    fn reads_window_glow() {
        let w = super::window(&super::parse(VMAT)).unwrap();
        assert_eq!(w.glow2, [0.5, 0.25, 0.125]);
        assert_eq!(w.glow3, [1.0; 3]);
        assert_eq!(w.flags, [1.0, 0.0, 0.0]);
        assert!(super::window(&super::parse("\"shader\" \"complex.vfx\"")).is_none());
    }

    #[test]
    fn glow_mask_zero_turns_the_layer_off() {
        let dir = std::env::temp_dir().join(format!("s2fm-vmat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("w.vmat");
        std::fs::write(&p, VMAT).unwrap();
        let l = super::layer(&p, &dir, 2).unwrap();
        assert_eq!(l.get_pixel(0, 0).0, [0, 0, 0, 255]);
        std::fs::remove_dir_all(&dir).ok();
    }
}
