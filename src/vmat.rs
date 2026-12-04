//! Window materials (environment_parallax_layered.vfx) from vmats that Source2Viewer decompiled
//! into the map folder at their game paths (`-d`, which also writes each layer's textures). The
//! map's glTF export only carries layer 1, the surface over the windows (Color1, covering where
//! Mask1 is set). The light seen through a window is in layers 2 and 3: a shade or curtain
//! (Color2, covered by Mask2, glowing by SelfIllumMask2) in front of an interior (Color3,
//! glowing by Layer3SelfIllumMask).
//! shortcut: layer 2's normals, the reflection occlusion and the secondary-UV tangent frame are
//! left out (layer 1's normals and frame serve); add them if close windows read wrong.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The `"key" "value"` pairs of a decompiled vmat (nested blocks are flattened; the first of a
/// repeated key wins, so a later dynamic-expression block does not hide the value).
pub fn parse(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for l in text.lines() {
        let mut q = l.split('"').skip(1).step_by(2);
        if let (Some(k), Some(v)) = (q.next(), q.next()) {
            out.entry(k.to_string()).or_insert_with(|| v.to_string());
        }
    }
    out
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

/// A window material's shading, as environment_parallax_layered compiles it: each glowing
/// layer's tint (2^level * linear tint) and level, [layer 2 on uv1, layer 3 on uv1, layer 3
/// vertex colour strength], layer 2's vertex colour strength, and the parallax: [layer 2 offset,
/// layer 3 offset (UV units: the vmat's / 1024), layer 2 view limit, layer 3 view limit].
pub struct Window {
    pub glow2: [f32; 4],
    pub glow3: [f32; 4],
    pub flags: [f32; 3],
    /// Layer 2 vertex colour strength (per-window light on/off in merged meshes).
    pub vcol2: f32,
    pub parallax: [f32; 4],
    /// The bloom amount (g_flOverrideBloomAmount1 with F_OVERRIDE_BLOOM_AMOUNT, else 0).
    pub bloom: f32,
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
        let level = f(&format!("g_flEmissiveLevel{n}"), 0.0);
        let k = level.exp2();
        std::array::from_fn(|i| match i {
            3 => level,
            _ => k * srgb_to_linear(t.get(i).copied().unwrap_or(1.0)),
        })
    };
    Some(Window {
        glow2: glow(2),
        glow3: glow(3),
        flags: [
            f("g_bLayer2UseSecondaryUV", 0.0),
            f("g_bLayer3UseSecondaryUV", 0.0),
            f("g_fVertexColorStrength3", 1.0),
        ],
        vcol2: f("g_fVertexColorStrength2", 1.0),
        parallax: [
            f("g_flLayer2Offset", 0.0) / 1024.0,
            f("g_flLayer3Offset", 0.0) / 1024.0,
            f("g_flParallaxViewAngleLimit2", 0.5),
            f("g_flParallaxViewAngleLimit3", 0.5),
        ],
        bloom: if f("F_OVERRIDE_BLOOM_AMOUNT", 0.0) == 1.0 {
            f("g_flOverrideBloomAmount1", 0.0)
        } else {
            0.0
        },
    })
}

/// A decal's glow (citadel_overlay.vfx, whose mask the map's glTF export drops).
pub struct Glow {
    /// The self-illum mask image (relative to the export root); None: a constant, folded into
    /// `emit`.
    pub mask: Option<String>,
    /// Emitted light per unit of mask (linear), before the albedo.
    pub emit: [f32; 3],
    /// g_flSelfIllumAlbedoFactor: how far the emitted tint is taken toward the albedo.
    pub albedo: f32,
}

/// citadel_overlay's self-illum, None for other shaders or none: the decal writes
/// saturate(mask * g_flSelfIllumScale / 10) to the G-buffer, which deferred lighting emits as
/// albedo * 10 * that, the albedo there being g_vSelfIllumTint (sRGB) times
/// mix(1, albedo, g_flSelfIllumAlbedoFactor) where the mask is set.
/// shortcut: exact where the mask is 0 or 1 (it is, in dl_midtown's glowing decals).
pub fn overlay_glow(kv: &HashMap<String, String>) -> Option<Glow> {
    if kv.get("shader")? != "citadel_overlay.vfx" {
        return None;
    }
    let f = |k: &str, d: f32| floats(kv.get(k)).first().copied().unwrap_or(d);
    let (mask, k) = match kv.get("TextureSelfIllumMask") {
        Some(v) if !v.starts_with('[') => (Some(v.clone()), 1.0),
        v => (None, floats(v).first().copied().unwrap_or(0.0)),
    };
    let scale = (k * f("g_flSelfIllumScale", 0.0)).min(10.0);
    if scale <= 0.0 {
        return None;
    }
    let t = floats(kv.get("g_vSelfIllumTint"));
    Some(Glow {
        mask,
        emit: std::array::from_fn(|i| srgb_to_linear(t.get(i).copied().unwrap_or(1.0)) * scale),
        albedo: f("g_flSelfIllumAlbedoFactor", 1.0),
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

/// Contrast, saturation, brightness (g_vAlbedoContrastSaturationBrightness) as the shader's
/// g_mAlbedoColorCorrect applies them to the linear sample (MatrixColorCorrect2): contrast about
/// the texture's average colour `avg`, saturation about the luminance, then brightness.
fn acsb(c: [f32; 3], avg: [f32; 3], k: &[f32]) -> [f32; 3] {
    let (con, sat, bri) = (
        k.first().copied().unwrap_or(1.0),
        k.get(1).copied().unwrap_or(1.0),
        k.get(2).copied().unwrap_or(1.0),
    );
    let c: [f32; 3] = std::array::from_fn(|i| ((c[i] - avg[i]) * con + avg[i]).max(0.0));
    let luma = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    c.map(|x| ((luma + (x - luma) * sat) * bri).clamp(0.0, 1.0))
}

/// Layer `n` as one image:
/// 1: the surface over the windows (Color1), alpha = where it covers them (Mask1; none if unset);
/// 2: the shade (sRGB), alpha = its coverage (Mask2);
/// 3: the interior, stored linear, alpha = its glow mask;
/// 4: layer 2's glow mask, grey.
/// Texture paths start at the export folder: the first parent of the vmat that holds them.
pub fn layer(vmat: &Path, n: u32) -> Option<image::RgbaImage> {
    let kv = parse(&std::fs::read_to_string(vmat).ok()?);
    let file = kv
        .iter()
        .find(|(k, v)| k.starts_with("Texture") && !v.starts_with('['))
        .map(|(_, v)| v.clone());
    let root = vmat
        .ancestors()
        .skip(1)
        .find(|a| file.as_ref().is_none_or(|f| a.join(f).exists()))?;
    let one = |v: u8| image::RgbaImage::from_pixel(1, 1, image::Rgba([v; 4]));
    let (glow, cover) = match n {
        1 => (
            None,
            tex(&kv, "TextureMask1", root).unwrap_or_else(|| one(255)),
        ),
        2 => (
            None,
            tex(&kv, "TextureMask2", root).unwrap_or_else(|| one(255)),
        ),
        3 => (
            packed_alpha(&kv, 3, root).or_else(|| tex(&kv, "TextureLayer3SelfIllumMask", root)),
            one(255),
        ),
        _ => (None, one(255)),
    };
    // Unset inputs take the shader's defaults: colours white, Mask1 and Mask2 1, glow masks 0.
    let color = match n {
        4 => packed_alpha(&kv, 2, root)
            .or_else(|| tex(&kv, "TextureSelfIllumMask2", root))
            .unwrap_or_else(|| one(0)),
        _ => tex(&kv, &format!("TextureColor{n}"), root).unwrap_or_else(|| one(255)),
    };
    let glow = glow.unwrap_or_else(|| one(0));
    let k = match n {
        4 => vec![],
        _ => floats(kv.get(&format!("g_vAlbedoContrastSaturationBrightness{n}"))),
    };
    let (w, h) = [&color, &glow, &cover]
        .iter()
        .fold((1, 1), |(w, h), i| (w.max(i.width()), h.max(i.height())));
    let at =
        |i: &image::RgbaImage, x: u32, y: u32| *i.get_pixel(x * i.width() / w, y * i.height() / h);
    let lin = |p: image::Rgba<u8>| [0, 1, 2].map(|i| srgb_to_linear(p[i] as f32 / 255.0));
    let px = color.width() as f32 * color.height() as f32;
    let avg = color.pixels().fold([0.0; 3], |a, p| {
        let c = lin(*p);
        [0, 1, 2].map(|i| a[i] + c[i] / px)
    });
    Some(image::RgbaImage::from_fn(w, h, |x, y| {
        let c = acsb(lin(at(&color, x, y)), avg, &k);
        let c = c.map(|v| if n == 3 { v } else { linear_to_srgb(v) });
        let px = c.map(|v| (v * 255.0).round() as u8);
        let a = if n == 3 {
            at(&glow, x, y)[0]
        } else {
            at(&cover, x, y)[0]
        };
        image::Rgba([px[0], px[1], px[2], a])
    }))
}

/// Layer `n`'s glow mask as the shader reads it: the alpha of the compiled g_tColorN (the
/// TextureColorN image's texture, decoded raw beside it as `<texture>.png`), grey. The
/// decompiled vmat's TextureSelfIllumMask2 is not to be trusted: it reads [0 0 0 0] for
/// textures whose packed alpha is 1 (window_apartment_glass_01's shade).
fn packed_alpha(kv: &HashMap<String, String>, n: u32, root: &Path) -> Option<image::RgbaImage> {
    let c = kv.get(&format!("TextureColor{n}"))?;
    let stem = c.strip_suffix(&format!("_Color{n}.png"))?;
    let img = image::open(root.join(format!("{stem}.png")))
        .ok()?
        .to_rgba8();
    Some(image::RgbaImage::from_fn(
        img.width(),
        img.height(),
        |x, y| image::Rgba([img.get_pixel(x, y)[3]; 4]),
    ))
}

fn linear_to_srgb(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    const VMAT: &str = "\"Layer0\"\n{\n\t\"shader\"\t\"environment_parallax_layered.vfx\"\n\
        \t\"g_bLayer2UseSecondaryUV\"\t\"1\"\n\t\"g_flEmissiveLevel2\"\t\"0.5\"\n\
        \t\"g_vEmissiveTint2\"\t\"[1.0 0.5 0.25 0.0]\"\n\t\"TextureMask2\"\t\"[1.0 1.0 1.0 0.0]\"\n\
        \t\"TextureColor2\"\t\"[0.5 0.5 0.5 0.0]\"\n\t\"TextureSelfIllumMask2\"\t\"[0.0 0.0 0.0 0.0]\"\n}\n";

    #[test]
    fn overlay_glow_is_tint_times_scale_through_its_mask() {
        let kv = |mask: &str| {
            super::parse(&format!(
                "\"shader\" \"citadel_overlay.vfx\"
\"g_flSelfIllumScale\" \"3.0\"
                 \"g_vSelfIllumTint\" \"[1.0 0.0 0.0 0.0]\"
\"TextureSelfIllumMask\" \"{mask}\"
                 \"g_flSelfIllumScale\" \"return $SELFILLUM;\""
            ))
        };
        let g = super::overlay_glow(&kv("m.png")).unwrap();
        assert_eq!(
            (g.mask.as_deref(), g.emit, g.albedo),
            (Some("m.png"), [3.0, 0.0, 0.0], 1.0)
        );
        let g = super::overlay_glow(&kv("[1.0 1.0 1.0 0.0]")).unwrap();
        assert_eq!((g.mask, g.emit), (None, [3.0, 0.0, 0.0]));
        assert!(super::overlay_glow(&kv("[0.0 0.0 0.0 0.0]")).is_none());
        assert!(super::overlay_glow(&super::parse(VMAT)).is_none());
    }

    #[test]
    fn reads_window_glow() {
        let w = super::window(&super::parse(VMAT)).unwrap();
        // 2^0.5 * linear tint, then the level; layer 3 has no level: 2^0 * white, 0.
        let k = 0.5f32.exp2();
        let want = [
            k,
            k * super::srgb_to_linear(0.5),
            k * super::srgb_to_linear(0.25),
            0.5,
        ];
        assert!(w.glow2.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6));
        assert_eq!(w.glow3, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(w.flags, [1.0, 0.0, 1.0]);
        assert!(super::window(&super::parse("\"shader\" \"complex.vfx\"")).is_none());
    }

    #[test]
    fn layer_2_keeps_its_colour_and_its_glow_goes_to_layer_4() {
        let dir = std::env::temp_dir().join(format!("s2fm-vmat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("w.vmat");
        std::fs::write(&p, VMAT).unwrap();
        assert_eq!(
            super::layer(&p, 2).unwrap().get_pixel(0, 0).0,
            [128, 128, 128, 255]
        );
        assert_eq!(
            super::layer(&p, 4).unwrap().get_pixel(0, 0).0,
            [0, 0, 0, 255]
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
