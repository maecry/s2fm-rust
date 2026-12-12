//! `s2fm render`: draws a session's shot with wgpu, without SFM. Step 1: the map's glTF export
//! (textured metal-rough PBR, one sun = light_environment, a sky/ground ambient term, fog and
//! the map's tone curve from `lights.json`) seen through the shot camera.

use crate::dmx::Doc;
use crate::gltf::{self, Gltf};
use crate::timeline::{self, Cam, Channels};
use serde_json::Value as Json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use wgpu::util::DeviceExt;

/// Vertex: Source-inch position, normal, tangent (xyz, w = bitangent sign), uv, colour,
/// lightmap uv (-1 when the primitive has none), probe irradiance (r = -1: none), secondary uv.
const STRIDE: usize = 24;
const MSAA: u32 = 4;
/// shortcut: textures are capped at this size (plenty for 1080p); raise it for close-ups.
/// The rat swarm debuff's rats drawn at once (its vpcf keeps up to 32 per system).
const RATS: usize = 32;
const MAX_TEX: u32 = 2048;
const NEAR: f64 = 4.0;

#[derive(Clone, Copy, PartialEq)]
enum Alpha {
    Opaque,
    Mask,
    Blend,
    /// pbr's F_GLASS: see-through, drawn twice (`GLASS` in the shader).
    Glass,
}

struct Material {
    name: String,
    /// base colour, normal, ORM, emissive, world overlay image files, then environment_blend's
    /// layer 2 and 3 colours (alpha: their tint masks) and reveal masks, then their
    /// normal-roughness images (alpha: roughness, as Source2Viewer decodes them).
    /// Windows: layers 1, 3 and 2 (`<vmat>.layerN`) in base, ORM and emissive.
    images: [Option<PathBuf>; 11],
    /// base colour factor, emissive factor (w >= 0: the emissive image is a self-illum mask and w
    /// its albedo factor; -1: it is the colour), (metallic, roughness, alpha cutoff, unlit),
    /// window (1 = window, layer 2 on uv1, layer 3 on uv1, layer 3 vertex colour strength),
    /// window layer 3 glow (w: layer 2 vertex colour strength),
    /// then for environment_blend/layer, layer 1's albedo: contrast, saturation, brightness
    /// (w = 1: on), colour tint (linear), world overlay (brightness contrast, darkness contrast,
    /// 1 / tiling, strength), hero (NPR) lighting: [1 = on, transmissive colour (linear)], and its
    /// rim mask [x], and environment_blend/layer's layer 1 roughness and metalness contrast and
    /// brightness (1, 0: as the texture), then the base image's average colour (linear; set when
    /// the images are decoded), the pivot of layer 1's contrast; then `Layers::rows`.
    params: [[f32; 4]; 30],
    alpha: Alpha,
    two_sided: bool,
}

impl Material {
    /// Whether a hero draws this material's outline hull: NPR lit and not blended.
    fn outline(&self) -> bool {
        self.params[8][0] > 0.5 && !matches!(self.alpha, Alpha::Blend | Alpha::Glass)
    }
}

fn material(g: &Gltf, file: &Path, m: &Json) -> Material {
    let pbr = &m["pbrMetallicRoughness"];
    let f = |v: &Json, i: usize, d: f64| v.get(i).and_then(Json::as_f64).unwrap_or(d) as f32;
    let num = |v: &Json, d: f64| v.as_f64().unwrap_or(d) as f32;
    let alpha = match m["alphaMode"].as_str() {
        Some("BLEND") => Alpha::Blend,
        Some("MASK") => Alpha::Mask,
        _ if m["extras"]["vmat"]["IntParams"]["F_GLASS"].as_i64() == Some(1)
            && m["extras"]["vmat"]["ShaderName"].as_str() == Some("pbr.vfx") =>
        {
            Alpha::Glass
        }
        _ => Alpha::Opaque,
    };
    let unlit = m["extensions"].get("KHR_materials_unlit").is_some();
    let emissive = g.image(file, &m["emissiveTexture"]);
    // Some map overlays export an all-zero tint where the object had none: draw them untinted.
    let mut base: [f32; 4] = std::array::from_fn(|i| f(&pbr["baseColorFactor"], i, 1.0));
    if base[..3] == [0.0; 3] || Paint::of(&m["extras"]["vmat"]) == Paint::Simple {
        base[..3].copy_from_slice(&[1.0; 3]);
    }
    // For world geometry the export's factor is the aggregate draw's tint (m_vTintColor; one
    // material copy per tint); the vmat's own layer tint is applied in the shader on top.
    let layered = layer_albedo(file, &m["extras"]["vmat"]);
    let (layer, overlay) = layered.unzip();
    let [acsb, tint, ov] = layer.unwrap_or([[0.0; 4]; 3]);
    let (glow_mask, glow) = layer_glow(file, &m["extras"]["vmat"]).unzip();
    let ls = layers(file, &m["extras"]["vmat"]);
    let mut params = [[0.0; 4]; 30];
    params[12..].copy_from_slice(&ls.rows);
    params[..12].copy_from_slice(&[
        base,
        {
            // Self-illum (complex/pbr.vfx) glows its tint, toward the albedo by
            // g_flSelfIllumAlbedoFactor1, through a mask, which is what the export gives as
            // the emissive texture; scaled by the vmat's g_flSelfIllumScale1 when the export
            // carries it (extras), as 1 otherwise.
            let vmat = &m["extras"]["vmat"];
            let mask = vmat["TextureParams"]["g_tSelfIllumMask"].is_string()
                || emissive
                    .as_ref()
                    .is_some_and(|p| p.to_string_lossy().contains("selfillummask"));
            let scale = num(
                &m["extras"]["vmat"]["FloatParams"]["g_flSelfIllumScale1"],
                1.0,
            );
            [
                f(&m["emissiveFactor"], 0, 0.0) * scale,
                f(&m["emissiveFactor"], 1, 0.0) * scale,
                f(&m["emissiveFactor"], 2, 0.0) * scale,
                if mask {
                    num(&vmat["FloatParams"]["g_flSelfIllumAlbedoFactor1"], 1.0)
                } else {
                    -1.0
                },
            ]
        },
        [
            num(&pbr["metallicFactor"], 1.0),
            num(&pbr["roughnessFactor"], 1.0),
            num(&m["alphaCutoff"], 0.5),
            if unlit { 1.0 } else { 0.0 },
        ],
        [0.0; 4],
        glow.unwrap_or([0.0; 4]),
        acsb,
        tint,
        ov,
        npr(&m["extras"]["vmat"]),
        [
            rim_mask(&m["extras"]["vmat"]),
            0.0,
            if Paint::of(&m["extras"]["vmat"]) == Paint::Simple {
                1.0
            } else {
                0.0
            },
            0.0,
        ],
        {
            let v = &m["extras"]["vmat"]["VectorParams"];
            let cb = |k: &str| [f(&v[k], 0, 1.0), f(&v[k], 1, 0.0)];
            let [rc, rb] = cb("g_vLayerRoughnessContrastBrightness1");
            let [mc, mb] = cb("g_vLayerMetalnessContrastBrightness1");
            [rc, rb, mc, mb]
        },
        [0.5, 0.5, 0.5, bloom_amount(&m["extras"]["vmat"], alpha)],
    ]);
    Material {
        name: m["name"].as_str().unwrap_or_default().to_string(),
        images: [
            ls.base.or(g.image(file, &pbr["baseColorTexture"])),
            g.image(file, &m["normalTexture"]),
            g.image(file, &pbr["metallicRoughnessTexture"]),
            glow_mask.unwrap_or(emissive.clone()),
            overlay.flatten(),
            ls.upper[0][0].clone(),
            ls.upper[0][1].clone(),
            ls.upper[1][0].clone(),
            ls.upper[1][1].clone(),
            ls.upper[0][2].clone(),
            ls.upper[1][2].clone(),
        ],
        params,
        alpha,
        two_sided: m["doubleSided"].as_bool().unwrap_or(false),
    }
}

/// How much of the NPR rim light a vmat lets through: its constant rim mask
/// (TextureRimLightMask1, green of g_tTintMaskRimLightMask), 1 when it sets none.
/// shortcut: a painted rim mask (Rat King's cloak) counts as its mean, 0.16; export
/// g_tTintMaskRimLightMask if a hero's rim shows in the wrong places.
fn rim_mask(vmat: &Json) -> f32 {
    if let Some(v) = vmat["VectorParams"]["TextureRimLightMask1"]
        .get(1)
        .and_then(Json::as_f64)
    {
        return v as f32;
    }
    let painted = vmat["TextureParams"]["g_tTintMaskRimLightMask"]
        .as_str()
        .is_some_and(|t| t.contains("rimmask"));
    if painted { 0.16 } else { 1.0 }
}

/// Hero lighting of a pbr.vfx vmat with F_USE_NPR_LIGHTING: [1 or 2, transmissive colour (linear)];
/// zeros for any other material.
fn npr(vmat: &Json) -> [f32; 4] {
    if vmat["IntParams"]["F_USE_NPR_LIGHTING"].as_i64() != Some(1) {
        return [0.0; 4];
    }
    // The colour the material compiler filled its transmissive texture with; Valve's default
    // black mask is none.
    // shortcut: a painted transmissive texture (no constant) counts as mid grey; export
    // g_tNprTransmissiveColor if those heroes' tops look off.
    let c = &vmat["VectorParams"]["TextureNprTramsissiveColor1"];
    let black = vmat["TextureParams"]["g_tNprTransmissiveColor"]
        .as_str()
        .is_some_and(|t| t.contains("default_black"));
    let lin = |i: usize| {
        let d = if black { 0.0 } else { 0.5 };
        crate::vmat::srgb_to_linear(c.get(i).and_then(Json::as_f64).unwrap_or(d) as f32)
    };
    // 2: no specular on fully rough texels (F_NO_SPECULAR_AT_FULL_ROUGHNESS).
    let on = if vmat["IntParams"]["F_NO_SPECULAR_AT_FULL_ROUGHNESS"].as_i64() == Some(1) {
        2.0
    } else {
        1.0
    };
    [on, lin(0), lin(1), lin(2)]
}

/// A texture a vmat names by game path, as Source2Viewer decompiled it (`-d`, a .png) under the
/// export root: the first ancestor folder of the glTF file that holds it.
fn beside(file: &Path, game_path: &str) -> Option<PathBuf> {
    let rel = Path::new(game_path).with_extension("png");
    file.ancestors()
        .skip(1)
        .map(|a| a.join(&rel))
        .find(|p| p.exists())
}

/// Layer 1's albedo controls of an environment_blend/environment_layer/pbr vmat (glTF extras):
/// [contrast, saturation, brightness, 1 + mask flags (1: the colour tint is masked, 2: the
/// vertex colour is, 4: by the overlay image's red rather than tint.w, 8: by the base image's
/// alpha, 16: the world overlay is, 32: inverted, 64: the vertex alpha is environment_blend's
/// layer 2 weight)], [tint (linear), constant
/// mask], [world overlay brightness contrast, darkness contrast, 1 / tiling, strength], and the
/// image for the overlay slot: the world overlay, or pbr's tint mask. None for other shaders.
fn layer_albedo(file: &Path, vmat: &Json) -> Option<([[f32; 4]; 3], Option<PathBuf>)> {
    let shader = vmat["ShaderName"].as_str()?;
    if !matches!(
        shader,
        "environment_blend.vfx" | "environment_layer.vfx" | "pbr.vfx"
    ) {
        return None;
    }
    let num = |k: &str, d: f64| vmat["FloatParams"][k].as_f64().unwrap_or(d) as f32;
    let int = |k: &str, d: i64| vmat["IntParams"][k].as_i64().unwrap_or(d);
    let vec = |k: &str, d: [f32; 4]| -> [f32; 4] {
        std::array::from_fn(|i| {
            vmat["VectorParams"][k]
                .get(i)
                .and_then(Json::as_f64)
                .map_or(d[i], |x| x as f32)
        })
    };
    // All three apply them at runtime (g_mAlbedoColorCorrect = MatrixColorCorrect2 of these and
    // the colour texture's average).
    let [con, sat, bri, _] = vec("g_vAlbedoContrastSaturationBrightness1", [1.0; 4]);
    // The tint mask: pbr's g_tTintMask (g_tTintMaskRimLightMask's red with NPR lighting),
    // decompiled beside the export; environment_blend/layer pack theirs into the colour
    // texture's alpha, which the export drops, so only a constant one is used there.
    // shortcut: a missing tint mask image counts as all on.
    let textures = &vmat["TextureParams"];
    let mask_image = (shader == "pbr.vfx" && !vmat["VectorParams"]["TextureTintMask1"].is_array())
        .then(|| {
            textures["g_tTintMask"]
                .as_str()
                .or(textures["g_tTintMaskRimLightMask"].as_str())
        })
        .flatten()
        .and_then(|t| beside(file, t));
    // environment_blend/layer: the decompiled colour texture's alpha (see `layers`).
    let alpha_mask = shader != "pbr.vfx"
        && textures["g_tColor1"]
            .as_str()
            .and_then(|t| beside(file, t))
            .is_some();
    // The mask flags default on (Default(1) in all three shaders; compiled vmats keep only what
    // was set); the world overlay goes through the mask unless g_nWorldOverlayTintMask1 is 0
    // (2: inverted).
    let overlay_mask = int("g_nWorldOverlayTintMask1", 1);
    let flags = [
        int("g_bMaskColorTint1", 1) != 0,
        (shader == "pbr.vfx" || alpha_mask) && int("g_bMaskVertexColorTint1", 1) != 0,
        mask_image.is_some(),
        alpha_mask,
        overlay_mask != 0,
        overlay_mask == 2,
        shader == "environment_blend.vfx",
    ]
    .iter()
    .zip([1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0])
    .map(|(&on, bit)| if on { bit } else { 0.0 })
    .sum::<f32>();
    let t = vec("g_vColorTint1", [1.0; 4]);
    let lin = |c: f32| crate::vmat::srgb_to_linear(c);
    let tint = [
        lin(t[0]),
        lin(t[1]),
        lin(t[2]),
        vec("TextureTintMask1", [1.0; 4])[0],
    ];
    let overlay = (int("F_WORLD_OVERLAY", 0) != 0)
        .then(|| textures["g_tColorWorldOverlay"].as_str())
        .flatten()
        .and_then(|t| beside(file, t));
    let ov = match overlay {
        Some(_) => [
            num("g_flWorldOverlayBrightnessContrast", 1.0),
            num("g_flWorldOverlayDarknessContrast", 1.0),
            1.0 / num("g_flWorldOverlayTiling", 512.0).max(1.0),
            num("g_flWorldOverlayStrength1", 1.0),
        ],
        None => [0.0; 4],
    };
    Some((
        [[con, sat, bri, 1.0 + flags], tint, ov],
        overlay.or(mask_image),
    ))
}

/// What environment_blend/layer read beyond the glTF export (decompiled beside it): layer 1's
/// colour with its tint mask in alpha, and environment_blend's upper layers' (2, and 3 with
/// F_LAYER_COUNT 1) colour (tint mask in alpha) and reveal mask; then the material rows 12-27:
/// layer 1's [tint mask contrast, brightness, vertex colour strength] and UV transform, then per
/// upper layer `UPPER` rows: [contrast, saturation, brightness, 1: on], [tint (linear), flags
/// (1: the colour tint masked, 2: the vertex colour, 4: the world overlay, 8: inverted)],
/// reveal [offset, softness, invert, on uv1], its average colour (set when decoded), its and
/// its reveal's UV transforms, [tint mask contrast, brightness, vertex colour strength, world
/// overlay strength], [roughness contrast, brightness, normal strength].
/// Row 3's w holds the layer's metalness. The first upper layer's row 7 also
/// carries the base layer's normal strength plus one in w.
/// shortcut: the upper layers' self-illum and their border effects
/// (g_bBorderEffectsN), are left out; add them if blended walls read wrong up close.
struct Layers {
    base: Option<PathBuf>,
    /// Layers 2 and 3: colour, reveal mask, normal-roughness.
    upper: [[Option<PathBuf>; 3]; 2],
    rows: [[f32; 4]; 2 + 2 * UPPER],
}

const UPPER: usize = 8;

fn layers(file: &Path, vmat: &Json) -> Layers {
    // A UV transform (g_vScaleRotationTranslation: scale, degrees, offset) as the shader's
    // Expression packs it: [s sin r, s cos r, offset / s].
    let uvt = |k: &str| {
        let v = &vmat["VectorParams"][k];
        let x = |i: usize, d: f64| v.get(i).and_then(Json::as_f64).unwrap_or(d) as f32;
        let sc = x(0, 1.0);
        let (sn, cs) = x(1, 0.0).to_radians().sin_cos();
        [sc * sn, sc * cs, x(2, 0.0) / sc, x(3, 0.0) / sc]
    };
    let off = [
        [0.0; 4],
        [0.0; 4],
        [0.0; 4],
        [0.5, 0.5, 0.5, 0.0],
        uvt(""),
        uvt(""),
        [1.0, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0, 0.0],
    ];
    let mut rows = [[0.0; 4]; 2 + 2 * UPPER];
    rows[0] = [1.0, 0.0, 1.0, 0.0];
    rows[1] = uvt("");
    rows[2..2 + UPPER].copy_from_slice(&off);
    rows[2 + UPPER..].copy_from_slice(&off);
    let mut l = Layers {
        base: None,
        upper: Default::default(),
        rows,
    };
    let shader = vmat["ShaderName"].as_str().unwrap_or("");
    let num = |k: &str, d: f64| vmat["FloatParams"][k].as_f64().unwrap_or(d) as f32;
    let int = |k: &str, d: i64| vmat["IntParams"][k].as_i64().unwrap_or(d);
    let vec = |k: &str, d: [f32; 4]| -> [f32; 4] {
        std::array::from_fn(|i| {
            vmat["VectorParams"][k]
                .get(i)
                .and_then(Json::as_f64)
                .map_or(d[i], |x| x as f32)
        })
    };
    if shader == "pbr.vfx" {
        l.rows[0][2] = num("g_fVertexColorStrength1", 1.0);
    }
    if !matches!(shader, "environment_blend.vfx" | "environment_layer.vfx") {
        return l;
    }
    let tex = |k: &str| {
        vmat["TextureParams"][k]
            .as_str()
            .and_then(|t| beside(file, t))
    };
    // Layer n's [tint mask contrast, brightness, vertex colour strength (0 without
    // g_bModelTint), world overlay strength].
    let misc = |n: u32| {
        let cb = vec(
            &format!("g_vLayerTintMaskContrastBrightness{n}"),
            [1.0, 0.0, 0.0, 0.0],
        );
        let model = if int(&format!("g_bModelTint{n}"), 1) != 0 {
            num(&format!("g_fVertexColorStrength{n}"), 1.0)
        } else {
            0.0
        };
        [
            cb[0],
            cb[1],
            model,
            num(&format!("g_flWorldOverlayStrength{n}"), 1.0),
        ]
    };
    l.base = tex("g_tColor1");
    l.rows[0] = misc(1);
    l.rows[1] = uvt("g_vScaleRotationTranslation1");
    // Zero identifies materials outside the environment layer shader family.
    l.rows[2 + 7][3] = num("g_fLayerNormalStrength1", 1.0) + 1.0;
    if shader != "environment_blend.vfx" {
        return l;
    }
    let count = if int("F_LAYER_COUNT", 0) == 1 { 3 } else { 2 };
    for n in 2..=count {
        let colour = tex(&format!("g_tColor{n}"));
        if colour.is_none() {
            continue;
        }
        let k = |name: &str| format!("{name}{n}");
        let [con, sat, bri, _] = vec(&k("g_vAlbedoContrastSaturationBrightness"), [1.0; 4]);
        let t = vec(&k("g_vColorTint"), [1.0; 4]);
        let lin = crate::vmat::srgb_to_linear;
        let overlay_mask = int(&k("g_nWorldOverlayTintMask"), 1);
        let flags = [
            int(&k("g_bMaskColorTint"), 1) != 0,
            int(&k("g_bMaskVertexColorTint"), 1) != 0,
            overlay_mask != 0,
            overlay_mask == 2,
        ]
        .iter()
        .zip([1.0, 2.0, 4.0, 8.0])
        .map(|(&on, bit)| if on { bit } else { 0.0 })
        .sum::<f32>();
        let r = &mut l.rows[2 + (n as usize - 2) * UPPER..][..UPPER];
        r[0] = [con, sat, bri, 1.0];
        r[1] = [lin(t[0]), lin(t[1]), lin(t[2]), flags];
        r[2] = [
            num(&k("g_flRevealOffset"), 0.0),
            num(&k("g_flRevealSoftness"), 0.125),
            int(&k("g_bRevealInvert"), 0) as f32,
            int(&k("g_bRevealUseSecondaryUv"), 0) as f32,
        ];
        // Its metalness: saturate((g - 0.5 + brightness) * contrast + 0.5), g g_tPacked's green,
        // the compiled default (1, 0) without the vector.
        // shortcut: g taken as 0 (the default_selfillum texture most layers use); 332 of
        // dl_midtown's upper layers pack a real one, not read yet.
        let [mc, mb, _, _] = vec(
            &k("g_vLayerMetalnessContrastBrightness"),
            [1.0, 0.0, 0.0, 0.0],
        );
        r[3] = [0.5, 0.5, 0.5, ((mb - 0.5) * mc + 0.5).clamp(0.0, 1.0)];
        r[4] = uvt(&k("g_vScaleRotationTranslation"));
        r[5] = uvt(&k("g_vRevealScaleRotationTranslation"));
        r[6] = misc(n);
        // Roughness as layer 1's: saturate((x - 0.5 + brightness) * contrast + 0.5), x the
        // normal-roughness image's blue (HemiOctIsoRoughness_RG_B), compiled default (1, 0).
        let [rc, rb, _, _] = vec(
            &k("g_vLayerRoughnessContrastBrightness"),
            [1.0, 0.0, 0.0, 0.0],
        );
        r[7][..3].copy_from_slice(&[rc, rb, num(&k("g_fLayerNormalStrength"), 1.0)]);
        l.upper[n as usize - 2] = [
            colour,
            tex(&k("g_tRevealMask")),
            tex(&k("g_tNormalRoughness")),
        ];
    }
    l
}

/// environment_layer's self-illum (decompiled): g_tPacked1's red channel (TextureSelfIllum1,
/// which the export drops; decompiled at its game path under the map folder) times
/// g_fLayerSelfIllumScale1, tinted by g_vLayerSelfIllumTint1: the mask image and [tint (linear),
/// scale]. None without a scale.
fn layer_glow(file: &Path, vmat: &Json) -> Option<(Option<PathBuf>, [f32; 4])> {
    if vmat["ShaderName"].as_str()? != "environment_layer.vfx" {
        return None;
    }
    let scale = vmat["FloatParams"]["g_fLayerSelfIllumScale1"].as_f64()? as f32;
    let t = &vmat["VectorParams"]["g_vLayerSelfIllumTint1"];
    let tint: [f32; 3] = std::array::from_fn(|i| {
        crate::vmat::srgb_to_linear(t.get(i).and_then(Json::as_f64).unwrap_or(1.0) as f32)
    });
    let mask = vmat["TextureParams"]["g_tPacked1"]
        .as_str()
        .and_then(|t| beside(file, t));
    Some((mask, [tint[0], tint[1], tint[2], scale]))
}

/// One glTF file's triangles in Source inches, and its draws (material, first index, count, centre).
#[derive(Clone, Default)]
struct Mesh {
    verts: Vec<f32>,
    indices: Vec<u32>,
    /// (material, first index, count, centre, most pixels across it is in any frame)
    draws: Vec<(usize, u32, u32, [f32; 3], f32)>,
    bounds: Vec<([f32; 3], [f32; 3])>,
    /// Skinned files: per vertex its 4 joints (skin order) and their weights.
    skin: Vec<f32>,
}

/// Load the default beam bodygroup and apply the particle renderer's PBR override.
fn load_scrap(assets: &Path, mats: &mut Vec<Material>) -> Result<Mesh, String> {
    let dir = assets.join("deadlock/particle-textures");
    let path = dir.join("materials/particle/abilities/ratking/ratking_scrap_grenade_scrap_metal.vmat");
    let kv = crate::vmat::parse(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?);
    let texture = |key: &str| kv.get(key).map(|p| dir.join(p)).filter(|p| p.is_file())
        .ok_or_else(|| format!("{}: missing {key}", path.display()));
    let base = texture("TextureColor1")?;
    let normal = texture("TextureNormal1")?;
    let rough = texture("TextureRoughness1")?.with_extension("roughness");
    let mesh = load_file(&assets.join(crate::effects::SCRAP_MODEL), mats, &|name, _, _| {
        name.ends_with(".beam").then_some(MAX_TEX as f32)
    })?;
    if mesh.draws.is_empty() { return Err("scrap_metal has no beam mesh".into()); }
    let tint = [255.0, 171.0, 118.0].map(|v| crate::vmat::srgb_to_linear(v / 255.0));
    for &(index, ..) in &mesh.draws {
        let m = &mut mats[index];
        m.images[0] = Some(base.clone());
        m.images[1] = Some(normal.clone());
        m.images[2] = Some(rough.clone());
        m.images[3] = None;
        m.params[0] = [1.0; 4];
        // The model initializer's literal $SELFILLUM is 10; field 17 supplies its tint.
        m.params[1] = [10.0 * tint[0], 10.0 * tint[1], 10.0 * tint[2], 1.0];
        m.params[2] = [0.692, 1.0, -1.0, 0.0];
    }
    Ok(mesh)
}

/// Split between primitives, whose vertices are stored consecutively in first-use order.
fn fit_gpu_buffers(meshes: &mut Vec<Mesh>, limit: u64) -> Result<(), String> {
    let mut index = 0;
    while index < meshes.len() {
        let m = &mut meshes[index];
        let vertices = m.verts.len() / STRIDE;
        if vertices as u64 * PACKED as u64 <= limit && m.indices.len() as u64 * 4 <= limit {
            index += 1;
            continue;
        }
        let cut = m.draws.len() / 2;
        if cut == 0 { return Err("a single mesh primitive exceeds the GPU buffer limit".into()); }
        let first_index = m.draws[cut].1;
        let first_vertex = m.indices[first_index as usize];
        let mut part = Mesh {
            draws: m.draws.split_off(cut),
            bounds: m.bounds.split_off(cut),
            indices: m.indices.split_off(first_index as usize),
            verts: m.verts.split_off(first_vertex as usize * STRIDE),
            skin: if m.skin.is_empty() { Vec::new() } else { m.skin.split_off(first_vertex as usize * 8) },
        };
        for d in &mut part.draws { d.1 -= first_index; }
        for v in &mut part.indices { *v -= first_vertex; }
        meshes.insert(index + 1, part);
    }
    Ok(())
}

/// glTF meters (y, z, x) -> Source inches (x, y, z): a rotation, so winding and tangent
/// handedness are kept.
fn source(w: [f64; 3]) -> [f32; 3] {
    [w[2] / 0.0254, w[0] / 0.0254, w[1] / 0.0254].map(|c| c as f32)
}

/// Loads the primitives of `path` that `keep(node name, lo, hi)` gives a screen size (world
/// bounds in Source inches), adding the file's materials to `mats`. Only their bytes are read from disk.
fn load_file(
    path: &Path,
    mats: &mut Vec<Material>,
    keep: &impl Fn(&str, [f32; 3], [f32; 3]) -> Option<f32>,
) -> Result<Mesh, String> {
    let mut g = Gltf::open(path)?;
    let mut nodes = Vec::new();
    for (ni, mi, m) in gltf::mesh_nodes(&g.json) {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in g.json["meshes"][mi]["primitives"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let a = &g.json["accessors"]
                [p["attributes"]["POSITION"].as_u64().unwrap_or(u64::MAX) as usize];
            let (Some(a0), Some(a1)) = (a["min"].as_array(), a["max"].as_array()) else {
                continue;
            };
            let b = |v: &Vec<Json>, k: usize| v.get(k).and_then(Json::as_f64).unwrap_or(0.0);
            for c in 0..8 {
                let x = [0, 1, 2].map(|k| if c >> k & 1 == 0 { b(a0, k) } else { b(a1, k) });
                let w: [f64; 3] = std::array::from_fn(|r| {
                    m[r] * x[0] + m[4 + r] * x[1] + m[8 + r] * x[2] + m[12 + r]
                });
                let p = source(w);
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
        }
        let name = g.json["nodes"][ni]["name"]
            .as_str()
            .unwrap_or("")
            .to_string();
        // A coarse test first: these bounds cover the whole vertex buffer a fragment shares.
        if lo[0] <= hi[0] && keep(&name, lo, hi).is_some() {
            nodes.push((mi, m, name));
        }
    }
    let accessors: Vec<usize> = nodes
        .iter()
        .flat_map(|(mi, _, _)| {
            g.json["meshes"][*mi]["primitives"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .flat_map(|p| {
            let mut a: Vec<u64> = p["attributes"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(_, v)| v.as_u64())
                .collect();
            a.extend(p["indices"].as_u64());
            a
        })
        .map(|a| a as usize)
        .collect();
    g.fetch(accessors)?;
    let j = &g.json;
    let first_mat = mats.len();
    for m in j["materials"].as_array().into_iter().flatten() {
        mats.push(material(&g, path, m));
    }
    let fallback = mats.len();
    mats.push(material(&g, path, &Json::Null));
    let mut mesh = Mesh::default();
    // Fragments of a merged map mesh share one vertex buffer: decode each accessor once.
    type Acc = std::rc::Rc<(Vec<f64>, usize)>;
    let mut cache: HashMap<u64, Option<Acc>> = HashMap::new();
    let mut read = |a: Option<u64>| -> Option<Acc> {
        let a = a?;
        cache
            .entry(a)
            .or_insert_with(|| g.read(a as usize).map(std::rc::Rc::new))
            .clone()
    };
    for (mi, m, name) in nodes {
        for p in j["meshes"][mi]["primitives"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if p["mode"].as_u64().unwrap_or(4) != 4 {
                continue;
            }
            let mut attr = |name: &str| read(p["attributes"][name].as_u64());
            let Some(pos) = attr("POSITION").filter(|a| a.1 == 3) else {
                continue;
            };
            let (nrm, tan, uv, col) = (
                attr("NORMAL"),
                attr("TANGENT"),
                attr("TEXCOORD_0"),
                attr("COLOR_0"),
            );
            let vmat = &j["materials"][p["material"].as_u64().unwrap_or(u64::MAX) as usize]["extras"]
                ["vmat"];
            let paint = Paint::of(vmat);
            let blend_params = attr("_TEXCOORD_4");
            let instance = {
                let f = &j["materials"][p["material"].as_u64().unwrap_or(u64::MAX) as usize]["pbrMetallicRoughness"]
                    ["baseColorFactor"];
                let c: [f64; 3] = std::array::from_fn(|i| f[i].as_f64().unwrap_or(1.0));
                if c == [0.0; 3] { [1.0; 3] } else { c }
            };
            let joints = attr("JOINTS_0").zip(attr("WEIGHTS_0"));
            // Source2Viewer names the lightmap UV like any other 2D TEXCOORD_n (n >= 1, draw-call
            // order). shortcut: guessed as the last of TEXCOORD_1/2 that stays inside the atlas;
            // read the material's vertex shader inputs if surfaces come out lit wrongly.
            let uv1 = attr("TEXCOORD_1");
            let lm = [attr("TEXCOORD_2"), uv1.clone()]
                .into_iter()
                .flatten()
                .find(|a| a.1 == 2 && a.0.iter().all(|x| (-1e-4..=1.0001).contains(x)));
            let tp = |x: f64, y: f64, z: f64, w: f64| {
                [
                    m[0] * x + m[4] * y + m[8] * z + m[12] * w,
                    m[1] * x + m[5] * y + m[9] * z + m[13] * w,
                    m[2] * x + m[6] * y + m[10] * z + m[14] * w,
                ]
            };
            let count = pos.0.len() / 3;
            let order: Vec<usize> = match p["indices"].as_u64().and_then(|a| g.read(a as usize)) {
                Some((idx, 1)) => idx
                    .into_iter()
                    .map(|i| i as usize)
                    .filter(|&i| i < count)
                    .collect(),
                _ => (0..count).collect(),
            };
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for &v in &order {
                let p = source(tp(pos.0[v * 3], pos.0[v * 3 + 1], pos.0[v * 3 + 2], 1.0));
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            let Some(size) = keep(&name, lo, hi).filter(|_| lo[0] <= hi[0]) else {
                continue;
            };
            // Only the vertices this primitive's triangles use, in first-use order.
            let mut remap = vec![u32::MAX; count];
            let start = mesh.indices.len() as u32;
            for v in order {
                if remap[v] == u32::MAX {
                    remap[v] = (mesh.verts.len() / STRIDE) as u32;
                    let pos = &pos.0;
                    let p = source(tp(pos[v * 3], pos[v * 3 + 1], pos[v * 3 + 2], 1.0));
                    let n = match nrm.as_deref() {
                        Some((n, 3)) => tp(n[v * 3], n[v * 3 + 1], n[v * 3 + 2], 0.0),
                        _ => [0.0, 1.0, 0.0],
                    };
                    let (t, tw) = match tan.as_deref() {
                        Some((t, 4)) => {
                            (tp(t[v * 4], t[v * 4 + 1], t[v * 4 + 2], 0.0), t[v * 4 + 3])
                        }
                        _ => ([1.0, 0.0, 0.0], 1.0),
                    };
                    let (u, vv) = match uv.as_deref() {
                        Some((u, 2)) => (u[v * 2], u[v * 2 + 1]),
                        _ => (0.0, 0.0),
                    };
                    let c = match col.as_deref() {
                        Some((c, k @ (3 | 4))) => [
                            c[v * k],
                            c[v * k + 1],
                            c[v * k + 2],
                            if *k == 4 { c[v * k + 3] } else { 1.0 },
                        ],
                        _ => [1.0; 4],
                    };
                    // vColorBlendValues: roughness, metalness, self-illum (x10), tint weight.
                    let b = match blend_params.as_deref() {
                        Some((b, 4)) => [b[v * 4], b[v * 4 + 1], b[v * 4 + 2], b[v * 4 + 3]],
                        _ if paint == Paint::Layers => [0.0; 4],
                        _ => [1.0, 0.0, 0.0, 1.0],
                    };
                    let c = paint.tint(c, b, instance);
                    mesh.verts.extend(p);
                    mesh.verts
                        .extend([n[2], n[0], n[1], t[2], t[0], t[1], tw].map(|x| x as f32));
                    mesh.verts.extend([u as f32, vv as f32]);
                    mesh.verts.extend(c.map(|x| x as f32));
                    mesh.verts.extend(match lm.as_deref() {
                        Some((u, _)) => [u[v * 2] as f32, u[v * 2 + 1] as f32],
                        None => [-1.0, -1.0],
                    });
                    mesh.verts.extend([-1.0, 0.0, 0.0]);
                    mesh.verts.extend(match uv1.as_deref() {
                        _ if paint == Paint::Simple => [b[0] as f32, b[1] as f32],
                        Some((u, 2)) => [u[v * 2] as f32, u[v * 2 + 1] as f32],
                        _ => [0.0, 0.0],
                    });
                    // environment_blend's layer 3 weight (vColorBlendValues.y).
                    mesh.verts.push(if paint == Paint::Layers {
                        b[1] as f32
                    } else {
                        0.0
                    });
                    if let Some((j, wt)) = joints.as_ref() {
                        mesh.skin.extend((0..4).map(|k| j.0[v * 4 + k] as f32));
                        mesh.skin.extend((0..4).map(|k| wt.0[v * 4 + k] as f32));
                    }
                }
                mesh.indices.push(remap[v]);
            }
            let mat = p["material"]
                .as_u64()
                .map_or(fallback, |i| first_mat + i as usize);
            let centre = std::array::from_fn(|k| (lo[k] + hi[k]) / 2.0);
            mesh.bounds.push((lo, hi));
            mesh.draws
                .push((mat, start, mesh.indices.len() as u32 - start, centre, size));
        }
    }
    Ok(mesh)
}

/// The bloom amount a material writes to the G-buffer (avg.w): pbr's PS, with
/// F_OVERRIDE_BLOOM_AMOUNT, writes saturate(g_flOverrideBloomAmount1 * self-illum mask * 0.05)
/// (the mask taken in the shader), which bloom_downsample reads; 0 without, -1 for blended
/// materials, whose alpha stays their opacity. environment_layer's PS (decompiled) writes its
/// g_flOverrideBloomAmount1 as is, with no flag or mask: given here over 0.05.
/// Windows take theirs in `windows`.
/// shortcut: environment_blend writes it too, mixed by its layer weights; not drawn yet.
fn bloom_amount(vmat: &Json, alpha: Alpha) -> f32 {
    if matches!(alpha, Alpha::Blend | Alpha::Glass) {
        return -1.0;
    }
    let amount = vmat["FloatParams"]["g_flOverrideBloomAmount1"]
        .as_f64()
        .unwrap_or(0.0) as f32;
    if vmat["ShaderName"].as_str() == Some("environment_layer.vfx") {
        return amount / 0.05;
    }
    let on = vmat["IntParams"]["F_OVERRIDE_BLOOM_AMOUNT"].as_i64() == Some(1);
    if vmat["ShaderName"].as_str() != Some("pbr.vfx") || !on {
        return 0.0;
    }
    amount
}

/// How a map material's vertex shader reads the vertex colour (COLOR_0, sRGB) and the draw's
/// tint (the export's base colour factor, linear).
#[derive(PartialEq, Clone, Copy)]
enum Paint {
    /// As given (windows, unknown shaders).
    Raw,
    /// environment_layer, windows: vBlendColorTint, its alpha the weight.
    Blend,
    /// environment_blend: as Blend; the alpha carries layer 2's weight (vColorBlendValues.x).
    Layers,
    /// environment_simple: also the draw's tint, weighted by vColorBlendValues.w (_TEXCOORD_4);
    /// the tint moves from the material factor into the vertex colour, its alpha carries
    /// vColorBlendValues.z (self-illum) and uv1 its xy (roughness, metalness).
    Simple,
    /// pbr with S_PAINT_VERTEX_COLORS / S_VERTEX_COLOR: vVertexColor, alpha kept (opacity).
    Pbr,
    /// pbr without: no vertex colour.
    None,
}

impl Paint {
    fn of(vmat: &Json) -> Paint {
        let int = |k: &str| vmat["IntParams"][k].as_i64().unwrap_or(0) != 0;
        match vmat["ShaderName"].as_str().unwrap_or("") {
            "environment_blend.vfx" => Paint::Layers,
            "environment_layer.vfx" | "environment_parallax_layered.vfx" => Paint::Blend,
            "environment_simple.vfx" => Paint::Simple,
            "pbr.vfx" if int("F_PAINT_VERTEX_COLORS") || int("F_VERTEX_COLOR") => Paint::Pbr,
            "pbr.vfx" => Paint::None,
            _ => Paint::Raw,
        }
    }

    /// The colour the shader multiplies the albedo by, from vertex colour `c`, blend values `b`
    /// (_TEXCOORD_4) and the draw's tint.
    fn tint(self, c: [f64; 4], b: [f64; 4], draw: [f64; 3]) -> [f64; 4] {
        let lin = |x: f64| crate::vmat::srgb_to_linear(x as f32) as f64;
        let paint = |i: usize| 1.0 + (lin(c[i]) - 1.0) * c[3];
        match self {
            Paint::Raw => c,
            Paint::Blend => [paint(0), paint(1), paint(2), 1.0],
            Paint::Layers => [paint(0), paint(1), paint(2), b[0]],
            Paint::Simple => std::array::from_fn(|i| {
                if i < 3 {
                    paint(i) * (1.0 + (draw[i] - 1.0) * b[3])
                } else {
                    b[2]
                }
            }),
            Paint::Pbr => [lin(c[0]), lin(c[1]), lin(c[2]), c[3]],
            Paint::None => [1.0; 4],
        }
    }
}

/// The lightmap atlas side, in texels (directional_irradiance_sh2_*.vtex_c).
const ATLAS: f32 = 8192.0;

/// First texel of the lightmap cut for atlas `rect` (u0, v0, u1, v1), and its end (exclusive).
fn cut(rect: [f32; 4], w: u32, h: u32) -> ([u32; 2], [u32; 2]) {
    let px = |u: f32, n: u32| ((u * n as f32) as u32).min(n);
    (
        [
            px(rect[0], w).saturating_sub(1),
            px(rect[1], h).saturating_sub(1),
        ],
        [(px(rect[2], w) + 2).min(w), (px(rect[3], h) + 2).min(h)],
    )
}

/// Size of the BRDF lookup (textures/dev/brdf_lut).
const BRDF_LUT: u32 = 64;

/// The split-sum BRDF lookup the deferred shader reads (g_tBRDFLookup: textures/dev/brdf_lut,
/// layer 1, decoded by Source2Viewer), as RGBA f16 bits; without it, Karis's analytic fit of the
/// same terms (x at f0 0, y at f0 1) over (roughness, sqrt(1 - n.v)) texel centres.
fn brdf_lut(path: &Path) -> Vec<u16> {
    let f16 = |c: f32| half::f16::from_f32(c).to_bits();
    if let Ok(img) = image::open(path).map(|i| i.into_rgba32f())
        && img.dimensions() == (BRDF_LUT, BRDF_LUT)
    {
        return img.pixels().flat_map(|p| p.0).map(f16).collect();
    }
    let n = BRDF_LUT as f32;
    (0..BRDF_LUT * BRDF_LUT)
        .flat_map(|k| {
            let rough = ((k % BRDF_LUT) as f32 + 0.5) / n;
            let s = ((k / BRDF_LUT) as f32 + 0.5) / n;
            let nv = 1.0 - s * s;
            let r = [
                1.0 - rough,
                0.0425 - 0.0275 * rough,
                1.04 - 0.572 * rough,
                0.022 * rough - 0.04,
            ];
            let a004 = (r[0] * r[0]).min((-9.28 * nv).exp2()) * r[0] + r[1];
            let (scale, bias) = (-1.04 * a004 + r[2], 1.04 * a004 + r[3]);
            [bias, scale + bias, 0.0, 1.0]
        })
        .map(f16)
        .collect()
}

/// The map's baked lighting, decoded by the Source2Viewer CLI next to its `.vtex_c` files:
/// irradiance (HDR) and its direction, cut to atlas `rect`.
/// Returns width, height, irradiance as RGBA f16 bits, direction as RGBA8.
fn lightmaps(dir: &Path, rect: [f32; 4]) -> Result<(u32, u32, Vec<u16>, Vec<u8>), String> {
    let open = |n: &str| {
        let p = dir.join(n);
        let mut r = image::ImageReader::open(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        r.no_limits(); // the 8192^2 float atlas is over the default 512 MB
        r.decode().map_err(|e| format!("{}: {e}", p.display()))
    };
    let dc = open("directional_irradiance_sh2_dc.exr")?.into_rgba32f();
    let lum = open("directional_irradiance_sh2_lum.png")?.into_rgba8();
    let (w, h) = dc.dimensions();
    if lum.dimensions() != (w, h) || w as f32 != ATLAS || h as f32 != ATLAS {
        return Err(format!(
            "{}: lightmaps are not {ATLAS} square",
            dir.display()
        ));
    }
    let ([x0, y0], [x1, y1]) = cut(rect, w, h);
    let mut out_dc = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
    let mut out_lum = Vec::with_capacity(out_dc.capacity());
    for y in y0..y1 {
        for x in x0..x1 {
            out_dc.extend(
                dc.get_pixel(x, y)
                    .0
                    .map(|c| half::f16::from_f32(c).to_bits()),
            );
            out_lum.extend(lum.get_pixel(x, y).0);
        }
    }
    Ok((x1 - x0, y1 - y0, out_dc, out_lum))
}

/// The sky panorama as RGBA f16 mip levels (width, height, texels), its top level at most
/// 2048 wide: the env_sky the map's cubemap fog takes its colour from.
fn sky_mips(path: &Path) -> Result<Vec<(u32, u32, Vec<u16>)>, String> {
    let mut r = image::ImageReader::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    r.no_limits();
    let img = r
        .decode()
        .map_err(|e| format!("{}: {e}", path.display()))?
        .into_rgba32f();
    let (mut w, mut h) = img.dimensions();
    let mut px: Vec<[f32; 4]> = img.pixels().map(|p| p.0).collect();
    let mut levels = Vec::new();
    loop {
        if w <= 2048 {
            levels.push((
                w,
                h,
                px.iter()
                    .flatten()
                    .map(|&c| half::f16::from_f32(c).to_bits())
                    .collect(),
            ));
        }
        if w == 1 && h == 1 {
            return Ok(levels);
        }
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let at = |x: u32, y: u32| px[(y.min(h - 1) * w + x.min(w - 1)) as usize];
        px = (0..nh)
            .flat_map(|y| (0..nw).map(move |x| (x, y)))
            .map(|(x, y)| {
                let q = [
                    at(2 * x, 2 * y),
                    at(2 * x + 1, 2 * y),
                    at(2 * x, 2 * y + 1),
                    at(2 * x + 1, 2 * y + 1),
                ];
                std::array::from_fn(|k| q.iter().map(|c| c[k]).sum::<f32>() / 4.0)
            })
            .collect();
        (w, h) = (nw, nh);
    }
}

/// Fills the probe irradiance of every vertex without a lightmap uv from the map's light
/// probe volumes (`default_ents.vents` and `lightmaps/probes/`, exported by Source2Viewer),
/// sampled once at load: map geometry does not move. Without those files nothing changes.
/// Also returns the probe light at each of `points` as an ambient cube (+x, +y, +z, -x, -y,
/// -z irradiance; -1 outside every volume), and the volumes and their probes as the fragment
/// shader samples them per pixel (`Atlas::gpu`; one empty volume without probes).
fn probe_light(
    meshes: &mut [Mesh],
    map_dir: &Path,
    points: &[[f64; 3]],
) -> Result<ProbeLight, String> {
    let none = vec![[[-1.0, 0.0, 0.0, 0.0]; 6]; points.len()];
    // mins > maxs: holds nothing.
    let empty = || {
        let t = [
            0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, -1.0, 0.0, 1.0, 1.0, 1.0,
        ];
        (t.into_iter().chain([0.0]).collect(), vec![0; 2])
    };
    let Ok(text) = std::fs::read_to_string(map_dir.join("default_ents.vents")) else {
        return Ok((none, empty()));
    };
    let dir = map_dir.join("lightmaps/probes");
    let slices = std::fs::read_dir(&dir).map_or(0, |d| d.count());
    if slices == 0 || !slices.is_multiple_of(6) {
        return Ok((none, empty()));
    }
    let vols = crate::probes::volumes(&text);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for v in meshes
        .iter()
        .flat_map(|m| m.verts.chunks(STRIDE))
        .filter(|v| v[16] < 0.0)
        .map(|v| [v[0], v[1], v[2]].map(|x| x as f64))
        .chain(points.iter().copied())
    {
        for k in 0..3 {
            lo[k] = lo[k].min(v[k]);
            hi[k] = hi[k].max(v[k]);
        }
    }
    let near = crate::probes::touching(&vols, lo, hi);
    let atlas = crate::probes::Atlas::load(&dir, &near, slices / 6)?;
    for m in meshes.iter_mut().filter(|m| m.skin.is_empty()) {
        for v in m.verts.chunks_mut(STRIDE).filter(|v| v[16] < 0.0) {
            let p = [v[0], v[1], v[2]].map(|x| x as f64);
            let n = [v[3], v[4], v[5]].map(|x| x as f64);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
            if let Some(c) = atlas.sample(&near, p, n.map(|x| x / len)) {
                v[18..21].copy_from_slice(&c);
            }
        }
    }
    let axis = |k: usize| {
        let mut n = [0.0; 3];
        n[k % 3] = if k < 3 { 1.0 } else { -1.0 };
        n
    };
    let gpu = atlas.gpu(&near);
    let gpu = if gpu.0.is_empty() { empty() } else { gpu };
    let cubes = points
        .iter()
        .zip(none)
        .map(|(&p, none)| {
            let faces: Option<Vec<[f32; 3]>> =
                (0..6).map(|k| atlas.sample(&near, p, axis(k))).collect();
            faces.map_or(none, |f| {
                std::array::from_fn(|k| [f[k][0], f[k][1], f[k][2], 0.0])
            })
        })
        .collect();
    Ok((cubes, gpu))
}

/// `probe_light`'s result: the ambient cubes at the points, and the probe volume table and
/// texels for the GPU.
type ProbeLight = (Vec<[[f32; 4]; 6]>, (Vec<f32>, Vec<u32>));

/// Gives the materials whose vmats were decompiled anywhere under the map folder `dir` what the
/// glTF export leaves out: windows their layers, decals their glow; see vmat.rs.
fn windows(mats: &mut [Material], dir: &Path) {
    let vmats = crate::vmat::index(dir);
    for m in mats {
        let Some(p) = vmats.get(&m.name) else {
            continue;
        };
        let kv = crate::vmat::parse(&std::fs::read_to_string(p).unwrap_or_default());
        if let Some(g) = crate::vmat::overlay_glow(&kv) {
            if m.images[3].is_none() {
                m.images[3] = g.mask.map(|t| dir.join(t));
                m.params[1] = [g.emit[0], g.emit[1], g.emit[2], g.albedo];
            }
            continue;
        }
        let Some(w) = crate::vmat::window(&kv) else {
            continue;
        };
        m.images = [
            Some(p.with_extension("layer1")),
            None,
            Some(p.with_extension("layer3")),
            Some(p.with_extension("layer2")),
            Some(p.with_extension("layer4")),
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        m.params[1] = w.glow2;
        m.params[3] = [1.0, w.flags[0], w.flags[1], w.flags[2]];
        m.params[4] = w.glow3;
        m.params[6] = w.parallax;
        m.params[9][3] = w.vcol2;
        m.params[11][3] = w.bloom;
        m.alpha = Alpha::Opaque;
    }
}

/// Mip chain of BC3 blocks or RGBA8 pixels, its largest side at most MAX_TEX.
type Mips = Vec<(u32, u32, Vec<u8>)>;

/// Whether `mips` holds BC3 blocks: one byte per texel at the top level (RGBA8 has four).
fn is_bc(mips: &Mips) -> bool {
    mips[0].2.len() == (mips[0].0 * mips[0].1) as usize
}

/// The average colour of an image (linear): its 1x1 mip, which in a BC3 chain is the first
/// texel of one block (colour endpoints at bytes 8 and 10, its 2-bit index at byte 12).
fn average(mips: &Mips) -> [f32; 3] {
    let (_, _, d) = &mips[mips.len() - 1];
    let srgb = if is_bc(mips) {
        let c = |o: usize| {
            let v = u16::from_le_bytes([d[o], d[o + 1]]) as u32;
            [
                (v >> 11) * 255 / 31,
                ((v >> 5) & 63) * 255 / 63,
                (v & 31) * 255 / 31,
            ]
        };
        let (c0, c1) = (c(8), c(10));
        let opaque = u16::from_le_bytes([d[8], d[9]]) > u16::from_le_bytes([d[10], d[11]]);
        let mix = |a: u32, b: u32, x: u32, y: u32| (a * x + b * y) / (x + y);
        std::array::from_fn(|k| match (d[12] & 3, opaque) {
            (0, _) => c0[k],
            (1, _) => c1[k],
            (2, true) => mix(c0[k], c1[k], 2, 1),
            (2, false) => mix(c0[k], c1[k], 1, 1),
            (_, true) => mix(c0[k], c1[k], 1, 2),
            _ => 0,
        } as f32 / 255.0)
    } else {
        [d[0], d[1], d[2]].map(|x| x as f32 / 255.0)
    };
    srgb.map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// BC3 (DXT5) blocks of an RGBA8 image.
fn bc3(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    let f = texpresso::Format::Bc3;
    let mut out = vec![0; f.compressed_size(w as usize, h as usize)];
    let params = texpresso::Params {
        algorithm: texpresso::Algorithm::RangeFit,
        ..Default::default()
    };
    f.compress(rgba, w as usize, h as usize, params, &mut out);
    out
}

/// The image at `path`, halved until its largest side is at most `cap`.
fn decode(path: &Path, cap: u32, compress: bool) -> Option<Mips> {
    let mut img = match path.extension().and_then(|e| e.to_str()) {
        Some(e @ ("layer1" | "layer2" | "layer3" | "layer4")) => crate::vmat::layer(
            &path.with_extension("vmat"),
            e.as_bytes()[5] as u32 - b'0' as u32,
        )?,
        Some("roughness") => {
            let rough = image::open(path.with_extension("png")).ok()?.into_luma8();
            image::RgbaImage::from_fn(rough.width(), rough.height(), |x, y| {
                image::Rgba([255, rough.get_pixel(x, y)[0], 255, 255])
            })
        }
        _ => image::open(path).ok()?.to_rgba8(),
    };
    while img.width() > cap || img.height() > cap {
        img = half(&img);
    }
    let mut mips = vec![img];
    while let Some(last) = mips.last().filter(|m| m.width() > 1 || m.height() > 1) {
        let next = half(last);
        mips.push(next);
    }
    let bc = compress && mips[0].width() % 4 == 0 && mips[0].height() % 4 == 0;
    Some(
        mips.into_iter()
            .map(|m| {
                let (w, h) = (m.width(), m.height());
                (w, h, if bc { bc3(&m, w, h) } else { m.into_raw() })
            })
            .collect(),
    )
}

/// 2x2 box filter (each side halved, at least 1).
fn half(img: &image::RgbaImage) -> image::RgbaImage {
    let (w, h) = ((img.width() / 2).max(1), (img.height() / 2).max(1));
    image::RgbaImage::from_fn(w, h, |x, y| {
        let mut s = [0u32; 4];
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let p = img.get_pixel(
                (x * 2 + dx).min(img.width() - 1),
                (y * 2 + dy).min(img.height() - 1),
            );
            for k in 0..4 {
                s[k] += p[k] as u32;
            }
        }
        image::Rgba(s.map(|v| ((v + 2) / 4) as u8))
    })
}

/// Decodes every path on all cores.
fn decode_all(paths: &[(PathBuf, (u32, bool))]) -> HashMap<PathBuf, Option<Mips>> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        let jobs: Vec<_> = (0..threads)
            .map(|_| {
                sc.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((p, (cap, compress))) = paths.get(i) else {
                            break out;
                        };
                        out.push((p.clone(), decode(p, *cap, *compress)));
                    }
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().unwrap_or_default())
            .collect()
    })
}

/// The map's light_environment, tone curve and vignette (tools/deadlock/map_lights.py; the
/// vignette from the compiled vpost's m_vignetteParams, which Source2Viewer's decompiled vpost
/// leaves out), in Source axes. No
/// fog: SFM's frames show none of the map's env_cubemap_fog (its colour would lift far buildings
/// toward the sky; SFM's stay as dark as an unfogged render).
struct Look {
    sun_dir: [f32; 3],
    sun: [f32; 3],
    sky: [f32; 3],
    /// The sky panorama (equirectangular EXR) under the map folder, if named.
    sky_tex: Option<String>,
    /// Hable: shoulder, linear strength, linear angle, toe strength, toe num, toe denom, white, exposure.
    curve: [f32; 8],
    /// The vpost's bloom: strength, threshold.
    bloom: [f32; 2],
    /// The vpost's vignette as post_process.vfx takes it (D_VIGNETTE): the darkened area's scale
    /// (1 + strength; 1 without one), the radius, the feather (doubled, as Source2Viewer's
    /// renderer passes it) and the superellipse exponent (1 / lerp(1/8, 1/2, roundness)).
    vignette: [f32; 4],
}

fn look(path: &Path) -> Look {
    let j: Json = std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Json::Null);
    let v3 = |v: &Json, d: [f32; 3]| -> [f32; 3] {
        std::array::from_fn(|i| v.get(i).and_then(Json::as_f64).map_or(d[i], |x| x as f32))
    };
    let n = |v: &Json, d: f32| v.as_f64().map_or(d, |x| x as f32);
    let strength = n(&j["sky"]["strength"], 0.44);
    let t = &j["tonemap"];
    Look {
        sun_dir: v3(&j["moon"]["dir"], [-0.47, -0.14, -0.87]),
        sun: v3(&j["moon"]["color"], [0.34, 0.56, 0.78]),
        sky: v3(&j["sky"]["color"], [0.0, 0.1, 0.29]).map(|c| c * strength),
        sky_tex: j["sky"]["texture"].as_str().map(str::to_owned),
        curve: [
            n(&t["ShoulderStrength"], 0.22),
            n(&t["LinearStrength"], 0.3),
            n(&t["LinearAngle"], 0.1),
            n(&t["ToeStrength"], 0.2),
            n(&t["ToeNum"], 0.01),
            n(&t["ToeDenom"], 0.3),
            // In stops: materialsystem2 hands the shader 2^WhitePoint and 2^ExposureBias.
            n(&t["WhitePoint"], 3.485).exp2(),
            n(&t["ExposureBias"], 0.0).exp2(),
        ],
        bloom: [
            n(&j["bloom"]["strength"], 0.0),
            n(&j["bloom"]["threshold"], 1.0),
        ],
        vignette: {
            let v = &j["vignette"];
            let strength = n(&v["strength"], 0.0).min(0.0);
            let round = n(&v["roundness"], 1.0).clamp(0.0, 1.0);
            [
                1.0 + strength,
                n(&v["radius"], 1.0),
                n(&v["feather"], 0.0) * 2.0,
                1.0 / (0.125 + (0.5 - 0.125) * round),
            ]
        },
    }
}

/// Clip-space rows for a Source camera: x right, y up, reversed-Z with an infinite far plane
/// (depth = NEAR / distance), SFM's horizontal field of view.
pub fn clip_rows(c: &Cam, aspect: f64) -> [[f32; 4]; 4] {
    let rot = |v: [f64; 3]| crate::bake::rotate(c.orientation, v);
    let (fwd, left, up) = (
        rot([1.0, 0.0, 0.0]),
        rot([0.0, 1.0, 0.0]),
        rot([0.0, 0.0, 1.0]),
    );
    let right = left.map(|x| -x);
    let th = (c.hfov.to_radians() / 2.0).tan();
    let tv = th / aspect;
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let row = |a: [f64; 3], s: f64| {
        [a[0] / s, a[1] / s, a[2] / s, -dot(a, c.position) / s].map(|x| x as f32)
    };
    [
        row(right, th),
        row(up, tv),
        [0.0, 0.0, 0.0, NEAR as f32],
        row(fwd, 1.0),
    ]
}

/// The five planes (left, right, bottom, top, near) of a camera's clip rows: a point p is
/// inside when every plane . (p, 1) >= 0. There is no far plane.
fn frustum(r: &[[f32; 4]; 4]) -> [[f32; 4]; 5] {
    let c = |s: f32, k: usize| std::array::from_fn(|i| r[3][i] + s * r[k][i]);
    [c(1.0, 0), c(-1.0, 0), c(1.0, 1), c(-1.0, 1), c(-1.0, 2)]
}

/// Things never bigger than this on screen (in pixels across) are not loaded.
/// shortcut: a fixed size; lower it if distant detail is missed in wide shots.
const MIN_PIXELS: f32 = 1.5;

/// About how many pixels across the box `lo`..`hi` is, seen from `eye` with `px` pixels per
/// unit of size over distance (infinite from inside it).
fn pixels(eye: [f32; 3], px: f32, lo: [f32; 3], hi: [f32; 3]) -> f32 {
    let r = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f32>().sqrt();
    let d = (0..3)
        .map(|k| ((lo[k] + hi[k]) / 2.0 - eye[k]).powi(2))
        .sum::<f32>()
        .sqrt();
    if d <= r / 2.0 {
        f32::INFINITY
    } else {
        r / d * px
    }
}

/// Whether the box `lo`..`hi` may be inside the frustum (no plane has it wholly outside).
fn sees(f: &[[f32; 4]; 5], lo: [f32; 3], hi: [f32; 3]) -> bool {
    f.iter().all(|p| {
        let far = |k: usize| if p[k] >= 0.0 { hi[k] } else { lo[k] };
        p[0] * far(0) + p[1] * far(1) + p[2] * far(2) + p[3] >= 0.0
    })
}

const SHADER: &str = r#"
struct G {
    clip: mat4x4<f32>,      // rows
    eye: vec4<f32>,
    sun_dir: vec4<f32>,
    sun: vec4<f32>,
    sky: vec4<f32>,
    vig: vec4<f32>,         // vignette scale, radius, feather; w: the S2FM_DEBUG mode
    vig2: vec4<f32>,        // x: vignette exponent; zw: camera forward xy
    curve0: vec4<f32>,
    curve1: vec4<f32>,
    lm: vec4<f32>,          // atlas uv of the lightmap cut's corner, 1 / its size (0: none)
    // The effects' spot lights (effects::Light), three rows each: [pos, range], [colour,
    // tan phi], [dir, inner]; unused ones black.
    lights: array<vec4<f32>, 12>,
    // The effects' ground decals (effects::Decal), three rows each: [centre, radius], [colour,
    // opacity], [yaw, age]; kind k = decal k. Unused ones have opacity 0.
    decals: array<vec4<f32>, 9>,
    projection_count: vec4<f32>,
};
struct M {
    base: vec4<f32>, emissive: vec4<f32>, p: vec4<f32>, win: vec4<f32>, glow3: vec4<f32>,
    acsb: vec4<f32>, tint: vec4<f32>, overlay: vec4<f32>, npr: vec4<f32>, rim: vec4<f32>,
    layer: vec4<f32>, avg: vec4<f32>,
    // environment_blend (see `layers`): layer 1's tint mask and vertex colour, its UV transform,
    // then layers 2 and 3.
    l1: vec4<f32>, uvt1: vec4<f32>, l2: array<vec4<f32>, 8>, l3: array<vec4<f32>, 8>,
};
@group(0) @binding(0) var<uniform> g: G;
// Glass's passes (pipeline constant): 0 not glass, 1 the scene behind times its transmission,
// 2 its own light, added.
override GLASS: u32 = 0u;
@group(0) @binding(2) var lm_dc: texture_2d<f32>;
@group(0) @binding(3) var lm_dir: texture_2d<f32>;
@group(0) @binding(4) var lm_s: sampler;
@group(1) @binding(0) var<uniform> m: M;
@group(1) @binding(1) var t_base: texture_2d<f32>;
@group(1) @binding(2) var t_nrm: texture_2d<f32>;
@group(1) @binding(3) var t_orm: texture_2d<f32>;
@group(1) @binding(4) var t_emit: texture_2d<f32>;
@group(1) @binding(5) var s: sampler;
@group(1) @binding(6) var t_overlay: texture_2d<f32>;
@group(1) @binding(7) var t_l2: texture_2d<f32>;
@group(1) @binding(8) var t_reveal2: texture_2d<f32>;
@group(1) @binding(9) var t_l3: texture_2d<f32>;
@group(1) @binding(10) var t_reveal3: texture_2d<f32>;
@group(1) @binding(11) var t_nr2: texture_2d<f32>;
@group(1) @binding(12) var t_nr3: texture_2d<f32>;

struct VO {
    @builtin(position) pos: vec4<f32>,
    @location(0) w: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) t: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) c: vec4<f32>,
    @location(5) lm: vec2<f32>,
    @location(6) probe: vec3<f32>,
    @location(7) uv1: vec2<f32>,
    // Skinned models: their actor (its probe cube), -1 otherwise.
    @location(8) actor: f32,
    // 1 on a hero's outline hull.
    @location(9) hull: f32,
    @location(10) blend: f32,
};
@group(0) @binding(7) var<storage, read> joints: array<mat4x4<f32>>;
@group(0) @binding(8) var<storage, read> cubes: array<vec4<f32>>;
@group(0) @binding(9) var scene_depth: texture_depth_2d;
@group(0) @binding(10) var sky_t: texture_2d<f32>;
@group(0) @binding(11) var sky_s: sampler;
// Screen-space ambient occlusion (fs_gtao, then fs_ao_blur): 1 open, 0 closed.
@group(0) @binding(12) var ao_t: texture_2d<f32>;
@group(0) @binding(13) var ao_in: texture_2d<f32>;

// Deadlock's SSAO is XeGTAO (Intel, MIT; shaders/vfx/xegtao, CXeGTAORenderer in client.dll),
// with the settings client.dll gives it (CXeGTAORenderer's constructor, r_citadel_ssao_quality 3 =
// High): radius 64 (its table 32/48/64/128), multiplier 1.457, falloff 0.615, sample power 2,
// thin occluder compensation 0.5, final power 1 (a scene attribute, 1 unless set).
// shortcut: depth-made normals, 8 slices x 4 steps with per-pixel noise and a depth-aware blur
// in place of its 3 x 3 with Hilbert noise and 3 edge-aware denoise passes.
const AO_RADIUS: f32 = 64.0;
const AO_SLICES: i32 = 8;
const AO_STEPS: i32 = 4;
// The view-space position (x right, y up, z forward, inches) at pixel `ip`.
fn view_at(ip: vec2<i32>) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(scene_depth));
    let q = clamp(ip, vec2<i32>(0), vec2<i32>(size) - 1);
    let z = g.clip[2].w / max(textureLoad(scene_depth, q, 0), 1e-9);
    let ndc = (vec2<f32>(q) + 0.5) / size * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    return vec3<f32>(ndc.x * z / length(g.clip[0].xyz), ndc.y * z / length(g.clip[1].xyz), z);
}
@fragment fn fs_gtao(@builtin(position) fp: vec4<f32>) -> @location(0) vec4<f32> {
    let ip = vec2<i32>(fp.xy);
    if (textureLoad(scene_depth, ip, 0) <= 0.0) { return vec4<f32>(1.0); }
    let p = view_at(ip);
    let v = normalize(-p);
    // The normal from the flatter of each pair of neighbours.
    let l = view_at(ip - vec2<i32>(1, 0)); let r = view_at(ip + vec2<i32>(1, 0));
    let u = view_at(ip - vec2<i32>(0, 1)); let d = view_at(ip + vec2<i32>(0, 1));
    let dx = select(p - l, r - p, abs(r.z - p.z) < abs(p.z - l.z));
    let dy = select(d - p, p - u, abs(p.z - u.z) < abs(d.z - p.z));
    var n = normalize(cross(dx, dy));
    if (dot(n, v) < 0.0) { n = -n; }
    let radius = AO_RADIUS * 1.457;
    let falloff_range = 0.615 * radius;
    let falloff_mul = -1.0 / falloff_range;
    let falloff_add = radius * (1.0 - 0.615) / falloff_range + 1.0;
    let px = p.z * 2.0 / (length(g.clip[0].xyz) * f32(textureDimensions(scene_depth).x));
    let ss_radius = radius / px;
    if (ss_radius < 1.0) { return vec4<f32>(1.0); }
    let min_s = 1.3 / ss_radius;
    // Interleaved gradient noise for the slice angle and the step offset.
    let noise = fract(52.9829189 * fract(dot(fp.xy, vec2<f32>(0.06711056, 0.00583715))));
    let noise2 = fract(noise + 0.618034);
    var vis = 0.0;
    for (var sl = 0; sl < AO_SLICES; sl++) {
        let phi = (f32(sl) + noise) / f32(AO_SLICES) * 3.14159265;
        let dir = vec3<f32>(cos(phi), sin(phi), 0.0);
        let omega = vec2<f32>(cos(phi), -sin(phi)) * ss_radius;
        let ortho = dir - dot(dir, v) * v;
        let axis = normalize(cross(ortho, v));
        let pn = n - axis * dot(n, axis);
        let pn_len = length(pn);
        let sign_n = sign(dot(ortho, pn));
        let cos_n = saturate(dot(pn, v) / max(pn_len, 1e-5));
        let an = sign_n * acos(cos_n);
        let low0 = cos(an + 1.5707963);
        let low1 = cos(an - 1.5707963);
        var hc0 = low0;
        var hc1 = low1;
        for (var st = 0; st < AO_STEPS; st++) {
            var t = (f32(st) + noise2) / f32(AO_STEPS);
            t = t * t + min_s;
            let off = vec2<i32>(round(t * omega));
            let d0 = view_at(ip + off) - p;
            let d1 = view_at(ip - off) - p;
            let l0 = length(d0); let l1 = length(d1);
            // Thin occluder compensation 0.5: depth counts 1.5x toward the falloff.
            let w0 = saturate(length(d0 * vec3<f32>(1.0, 1.0, 1.5)) * falloff_mul + falloff_add);
            let w1 = saturate(length(d1 * vec3<f32>(1.0, 1.0, 1.5)) * falloff_mul + falloff_add);
            hc0 = max(hc0, mix(low0, dot(d0 / max(l0, 1e-5), v), w0));
            hc1 = max(hc1, mix(low1, dot(d1 / max(l1, 1e-5), v), w1));
        }
        let h0 = -acos(clamp(hc1, -1.0, 1.0));
        let h1 = acos(clamp(hc0, -1.0, 1.0));
        let arc0 = (cos_n + 2.0 * h0 * sin(an) - cos(2.0 * h0 - an)) / 4.0;
        let arc1 = (cos_n + 2.0 * h1 * sin(an) - cos(2.0 * h1 - an)) / 4.0;
        vis += mix(pn_len, 1.0, 0.05) * (arc0 + arc1);
    }
    vis = max(saturate(vis / f32(AO_SLICES)), 0.03);
    return vec4<f32>(vis);
}
// 4x4 average over neighbours at about the same depth (the noise repeats over a few pixels).
@fragment fn fs_ao_blur(@builtin(position) fp: vec4<f32>) -> @location(0) vec4<f32> {
    let ip = vec2<i32>(fp.xy);
    let size = vec2<i32>(textureDimensions(ao_in));
    let z = view_at(ip).z;
    var sum = 0.0;
    var wsum = 0.0;
    for (var y = -2; y < 2; y++) {
        for (var x = -2; x < 2; x++) {
            let q = clamp(ip + vec2<i32>(x, y), vec2<i32>(0), size - 1);
            let w = select(0.0, 1.0, abs(view_at(q).z - z) < 0.03 * z + 1.0);
            sum += textureLoad(ao_in, q, 0).r * w;
            wsum += w;
        }
    }
    return vec4<f32>(sum / max(wsum, 1e-5));
}
// Multi-bounce AO (Jimenez et al.): occlusion of a surface of this albedo, as Deadlock's shaders.
fn multi_bounce(albedo: vec3<f32>, a: f32) -> vec3<f32> {
    return ((albedo * 2.0404 - 0.3324) * a - (albedo * 4.7951 - 0.6417)) * a * a
        + (albedo * 2.7552 + 0.6903) * a;
}
// The sky panorama toward d (Source axes; equirectangular, -x at its middle), blurred by lod.
fn sky_at(d: vec3<f32>, lod: f32) -> vec3<f32> {
    let n = normalize(d);
    let uv = vec2<f32>(-atan2(n.y, n.x) / 6.2831853, acos(clamp(n.z, -1.0, 1.0)) / 3.1415927);
    return textureSampleLevel(sky_t, sky_s, uv, lod).rgb;
}
// The light probe volumes near the shot (probes.rs Atlas::gpu): four vec4s per volume (origin,
// cos -yaw; mins, sin -yaw; maxs, first texel; size), smallest first, and their probes (face,
// z, y, x; rgb as f16).
@group(0) @binding(20) var<storage, read> pvols: array<vec4<f32>>;
@group(0) @binding(21) var<storage, read> ptexels: array<vec2<u32>>;
// Irradiance at p for a surface facing n, as probes.rs Atlas::sample: the first volume holding
// p, its probes blended trilinearly, the faces weighted by the squared normal; w -1 outside.
fn probe_irr(p: vec3<f32>, n: vec3<f32>) -> vec4<f32> {
    for (var k = 0u; k < arrayLength(&pvols) / 4u; k++) {
        let o = pvols[k * 4u];
        let lo = pvols[k * 4u + 1u];
        let hi = pvols[k * 4u + 2u];
        let size = pvols[k * 4u + 3u].xyz;
        let d = p - o.xyz;
        let l = vec3<f32>(d.x * o.w - d.y * lo.w, d.x * lo.w + d.y * o.w, d.z);
        if (any(l < lo.xyz) || any(l > hi.xyz)) { continue; }
        let gp = clamp((l - lo.xyz) / (hi.xyz - lo.xyz) * size - 0.5, vec3<f32>(0.0), size - 1.0);
        let i0 = vec3<u32>(floor(gp));
        let f = gp - floor(gp);
        let sz = vec3<u32>(size);
        let base = bitcast<u32>(hi.w);
        var out = vec3<f32>(0.0);
        for (var a = 0u; a < 3u; a++) {
            let w = n[a] * n[a];
            if (w == 0.0) { continue; }
            let face = select(a + 3u, a, n[a] >= 0.0);
            for (var c = 0u; c < 8u; c++) {
                let co = vec3<u32>(c & 1u, (c >> 1u) & 1u, (c >> 2u) & 1u);
                let q = min(i0 + co, sz - 1u);
                let cw = select(1.0 - f, f, co == vec3<u32>(1u));
                let t = ptexels[base + ((face * sz.z + q.z) * sz.y + q.y) * sz.x + q.x];
                let rgb = vec3<f32>(unpack2x16float(t.x), unpack2x16float(t.y).x);
                out += rgb * cw.x * cw.y * cw.z * w;
            }
        }
        return vec4<f32>(out, 1.0);
    }
    return vec4<f32>(0.0, 0.0, 0.0, -1.0);
}
// The map's env cubemaps (cubemaps.rs): five vec4s per map (origin, cos -yaw; mins, sin -yaw;
// maxs, array layer; 1 / edge fade; normalization SH), and the prefiltered cube array.
@group(0) @binding(22) var<storage, read> emaps: array<vec4<f32>>;
@group(0) @binding(23) var ecube: texture_cube_array<f32>;
// The last mip, which roughness 1 samples (Source2Viewer GetEnvMapLOD: sqrt(rough) * last mip).
const ENV_LAST_MIP: f32 = 6.0;
// What no env map covers takes the view's ambient SH (PerViewLightingConstantBufferGpu m1, its
// luminance m2 in the normalization), which scenesystem builds from light_environment: the sky
// colour * intensity as its constant band, plus sun and ground-bounce terms that dl_midtown's
// (brightness 0, skyambientbounce 0) zero. g.sky holds it times SKY.
// shortcut: the sun/bounce bands are left out; add them for a map whose light_environment has
// skyambientbounce or a lit sun.
fn ambient_sh() -> vec3<f32> { return g.sky.rgb / 3.0; }  // 3: SKY
// The effects' spot lights as the deferred shader's barn-light loop lights a surface (no
// shadows): inside the spot's frustum (near 1, far range), E = colour / max(d^2, 1) *
// smoothstep(4 - 4 d / range) * smoothstep((1 - r) / (1 - inner)), r = tan(angle off the axis) /
// tan phi, times the screen AO; diffuse E n.l albedo (1 - metal), specular E n.l F D Vis
// (1 + 2 f0 rough^4 n.v), D and Vis without 1/pi as the shader has them.
fn effect_lights(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metal: f32,
                 f0: vec3<f32>, rough: f32, ssao: f32) -> vec3<f32> {
    let t = effect_light_sums(p, n, v, f0, rough, ssao, false);
    return t.d * albedo * (1.0 - metal) + t.s;
}
// The effects' lights summed before the albedo: d the diffuse (E n.l; on heroes pbr.vfx's NPR
// direct diffuse with npr_dummy's wrap 0.8, step sharpness 0.9, PBR blend 0.25 and
// normalization 1 / (2 wrap): mix(0.625 toon(saturate(2 n.l + 0.1)), n.l, 0.25)), s the
// specular.
struct LightSums { d: vec3<f32>, s: vec3<f32> }
fn effect_light_sums(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, f0: vec3<f32>, rough: f32,
                     ssao: f32, npr: bool) -> LightSums {
    var out = LightSums(vec3<f32>(0.0), vec3<f32>(0.0));
    for (var k = 0u; k < 4u; k++) {
        let a = g.lights[k * 3u];
        let b = g.lights[k * 3u + 1u];
        let c = g.lights[k * 3u + 2u];
        if (max(b.r, max(b.g, b.b)) <= 0.0) { continue; }
        let dv = a.xyz - p;
        let d = length(dv);
        let l = dv / max(d, 1e-4);
        // A point light (tan phi 0) lights all round, out to its range.
        var cone = 1.0;
        if (b.w > 0.0) {
            let ca = dot(-l, c.xyz);
            if (ca <= 0.0 || d * ca < 1.0 || d * ca > a.w) { continue; }
            let r = sqrt(max(1.0 - ca * ca, 0.0)) / ca / b.w;
            if (r >= 1.0) { continue; }
            cone = smoothstep(0.0, 1.0, (1.0 - r) / (1.0 - c.w));
        } else if (d > a.w) {
            continue;
        }
        let e = b.rgb * cone * smoothstep(0.0, 1.0, 4.0 - 4.0 * d / a.w) / max(d * d, 1.0) * ssao;
        let nl = saturate(dot(n, l));
        let nv = saturate(dot(n, v));
        let h = normalize(l + v);
        let rho = max(rough, 0.05);
        let al = rho * rho;
        let a2 = al * al;
        let nh = saturate(dot(n, h));
        let dd = a2 / max(1e-8, pow(nh * nh * (a2 - 1.0) + 1.0, 2.0));
        let vis = 0.5 / max(1e-5, nl * (nv * (1.0 - al) + al) + nv * (nl * (1.0 - al) + al));
        let f = f0 + (1.0 - f0) * pow(1.0 - saturate(dot(l, h)), 5.0);
        var dt = nl;
        if (npr) {
            let x = saturate(2.0 * nl + 0.1);
            let toon = select(1.0 - 0.5 * pow(2.0 - 2.0 * x, 10.0), 0.5 * pow(2.0 * x, 10.0), x <= 0.5);
            dt = 0.46875 * toon + 0.25 * nl;
        }
        out.d += e * dt;
        out.s += e * nl * f * dd * vis * (1.0 + f0 * 2.0 * rho * rho * rho * rho * nv);
    }
    return out;
}
// projected_decals.vfx (decompiled): in the box's [0, 1]^3 (x and y mirrored, 300 tall), the
// opacity is alpha * (0.1 + 0.9 n.z) (slope fade 0.9) * an edge fade over the outer 0.05 of
// the box * the texture's; the albedo blends toward the colour and the roughness toward 0.502
// by it (SrcAlpha / InvSrcAlpha), metalness and normal untouched.
@group(0) @binding(25) var decal0_t: texture_2d<f32>;
@group(0) @binding(26) var decal1_t: texture_2d<f32>;
// The exploded aura's ooze (ratking_standard_bearer_exploded_ground_projected: biplanar, so on
// ground a plain top-down projection; F_MULTIPLY_ALBEDO): opacity alpha * (0.768 + 0.232
// n.z^1.34) * an edge fade over 0.473 of the box, then cut off: min((tex alpha + a - 1) / 0.117,
// 1); the albedo times mix(1, colour image, a), the roughness toward the roughness image by
// 0.892 a.
// shortcut: its ripples (g_bRipples: the normal bent by rings 75 and 200 per box, decompiled)
// are left out: the SFM plate shows none, and adding them reads worse (banner 0.390 -> 0.397).
@group(0) @binding(27) var ooze_t: texture_2d<f32>;
@group(0) @binding(28) var ooze_rough_t: texture_2d<f32>;
// The nibble mark's icon (effects::MARK_ICON's green and alpha channels).
@group(0) @binding(29) var mark_t: texture_2d<f32>;
// The cast spiral's textures (effects::SPIRAL_TEXTURES): beam_jagged_03's luma and alpha,
// the voronoi's luma, the thin beam's alpha.
@group(0) @binding(30) var jag_t: texture_2d<f32>;
@group(0) @binding(31) var vor_t: texture_2d<f32>;
@group(0) @binding(32) var thin_t: texture_2d<f32>;
// water_burst's 36 frames in a 6 x 6 atlas (effects::SPLASH_FRAMES): luma, alpha.
@group(0) @binding(33) var splash_t: texture_2d<f32>;
// water_splash_shear's 16 frames in a 4 x 4 atlas (effects::SHEAR_FRAMES): luma, alpha.
@group(0) @binding(34) var shear_t: texture_2d<f32>;
// beam_flame_shape's luma and alpha (effects::FLAME_TEXTURE).
@group(0) @binding(35) var flame_t: texture_2d<f32>;
@group(0) @binding(40) var sparks_t: texture_2d<f32>;
@group(0) @binding(41) var spark_t: texture_2d<f32>;
@group(0) @binding(36) var yellowflare_t: texture_2d<f32>;
@group(0) @binding(37) var crater_t: texture_2d<f32>;
@group(0) @binding(38) var<storage, read> projections: array<vec4<f32>>;
@group(0) @binding(39) var ground_emission_t: texture_2d<f32>;
@group(0) @binding(42) var ground_network_t: texture_2d<f32>;
@group(0) @binding(43) var aura_ramps: texture_2d<f32>;
@group(0) @binding(44) var aura_beam_t: texture_2d<f32>;
@group(0) @binding(45) var shield_cone_t: texture_2d<f32>;
@group(0) @binding(46) var shield_glow_t: texture_2d<f32>;
@group(0) @binding(47) var shield_spiral_t: texture_2d<f32>;
@group(0) @binding(48) var shield_bubbles_t: texture_2d<f32>;
@group(0) @binding(49) var shield_flow_t: texture_2d<f32>;
@group(0) @binding(50) var shield_muzzle_t: texture_2d<f32>;
@group(0) @binding(51) var shield_core_t: texture_2d<f32>;
struct Decaled { albedo: vec3<f32>, rough: f32, n: vec3<f32>, emission: f32 }
fn ground_decals(p: vec3<f32>, n0: vec3<f32>, albedo0: vec3<f32>, rough0: f32) -> Decaled {
    var albedo = albedo0;
    var rough = rough0;
    var n = n0;
    for (var k = 0u; k < 3u; k++) {
        let a = g.decals[k * 3u];
        let b = g.decals[k * 3u + 1u];
        let c = g.decals[k * 3u + 2u];
        if (b.w <= 0.0) { continue; }
        let d = p - a.xyz;
        let cs = cos(c.x);
        let sn = sin(c.x);
        let xd = -vec2<f32>(cs, sn);
        let yd = -vec2<f32>(-sn, cs);
        let l = vec3<f32>(0.5 + dot(d.xy, xd) / (2.0 * a.w), 0.5 + dot(d.xy, yd) / (2.0 * a.w),
                          0.5 + d.z / 300.0);
        if (any(l < vec3<f32>(0.0)) || any(l > vec3<f32>(1.0))) { continue; }
        let e = min(l, 1.0 - l);
        let em = min(e.x, min(e.y, e.z));
        let uv = vec2<f32>(l.x, 1.0 - l.y);
        if (k == 2u) {
            let t = textureSampleLevel(ooze_t, sky_s, uv, 0.0);
            var o = b.w * (0.768 + 0.232 * pow(saturate(n.z), 1.34))
                * smoothstep(0.0, 1.0, saturate(em / 0.473));
            o = min((t.a + o - 1.0) / 0.117, 1.0);
            if (o < 1.0 / 255.0) { continue; }
            albedo *= mix(vec3<f32>(1.0), t.rgb * b.rgb, o);
            rough = mix(rough, textureSampleLevel(ooze_rough_t, sky_s, uv, 0.0).r, 0.892 * o);
            continue;
        }
        var tex = textureSampleLevel(decal0_t, sky_s, uv, 0.0).r;
        if (k == 1u) { tex = textureSampleLevel(decal1_t, sky_s, uv, 0.0).r; }
        let o = b.w * (0.1 + 0.9 * saturate(n.z)) * smoothstep(0.0, 1.0, saturate(em / 0.05)) * tex;
        albedo = mix(albedo, b.rgb, o);
        rough = mix(rough, 0.502, o);
    }
    var emission = 0.0;
    for (var k = 0u; k < u32(g.projection_count.x); k++) {
        let box = projections[3u * k];
        let props = projections[3u * k + 1u];
        let d = p - box.xyz;
        if (abs(d.z) > select(150.0, 200.0, props.z == 5.0)) { continue; }
        let cs = cos(props.x);
        let sn = sin(props.x);
        let uv = vec2<f32>(-dot(d.xy, vec2<f32>(cs, sn)), dot(d.xy, vec2<f32>(-sn, cs))) / (2.0 * box.w) + 0.5;
        if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) { continue; }
        let tint = projections[3u * k + 2u].rgb;
        if (props.z == 5.0) {
            let alpha = textureSampleLevel(ground_network_t, sky_s, uv, 0.0).r * props.y;
            albedo = mix(albedo, tint, alpha);
            rough = mix(rough, 0.501961, alpha);
            emission = mix(emission, 1.0, alpha);
        } else if (props.z == 3.0) {
            let alpha = textureSampleLevel(crater_t, sky_s, uv, 0.0).r * props.y
                * (0.01 + 0.99 * saturate(n.z));
            albedo = mix(albedo, tint, alpha);
            rough = mix(rough, 1.0, alpha);
            emission *= 1.0 - alpha;
        } else {
            let alpha = textureSampleLevel(decal1_t, sky_s, uv, 0.0).r * props.y
                * (0.1 + 0.9 * saturate(n.z));
            albedo = mix(albedo, tint, alpha);
            rough = mix(rough, 0.502, alpha);
            emission = mix(emission, props.w * textureSampleLevel(ground_emission_t, sky_s, uv, 0.0).r, alpha);
        }
    }
    return Decaled(albedo, rough, n, emission);
}
struct EnvSpec { c: vec3<f32>, norm: f32, acc: f32 }
// The deferred lighting shader's env map loop: front to back, each map taking smoothstep(its
// edge fade) of what is left, sampled toward the reflection r box-projected (mixed back to r
// as roughness grows) at mip sqrt(rough) * last; `norm` its normalization SH at n, summed alike.
// Each sample is scaled by the map's m_Entity_Color * m_Entity_flBrightness (client.dll), which
// dl_midtown's lump leaves at their defaults: taken as 1.
fn env_spec(p: vec3<f32>, n: vec3<f32>, r: vec3<f32>, rough: f32) -> EnvSpec {
    var out = EnvSpec(vec3<f32>(0.0), 0.0, 0.0);
    let lod = ENV_LAST_MIP * sqrt(rough);
    for (var k = 0u; k < arrayLength(&emaps) / 5u; k++) {
        let o = emaps[k * 5u];
        let lo = emaps[k * 5u + 1u];
        let hi = emaps[k * 5u + 2u];
        let d = p - o.xyz;
        let l = vec3<f32>(d.x * o.w - d.y * lo.w, d.x * lo.w + d.y * o.w, d.z);
        let inv = emaps[k * 5u + 3u].xyz;
        let f0 = saturate((l - lo.xyz) * inv);
        let f1 = saturate((hi.xyz - l) * inv);
        let fade = min(min(f0.x, min(f0.y, f0.z)), min(f1.x, min(f1.y, f1.z)));
        if (fade <= 0.0) { continue; }
        let rl = vec3<f32>(r.x * o.w - r.y * lo.w, r.x * lo.w + r.y * o.w, r.z);
        let t = max((hi.xyz - l) / rl, (lo.xyz - l) / rl);
        let boxed = normalize(l + rl * abs(min(t.x, min(t.y, t.z))));
        let w = smoothstep(0.0, 1.0, fade) * (1.0 - out.acc);
        let dir = mix(boxed, rl, rough);
        out.c += w * textureSampleLevel(ecube, sky_s, dir, i32(hi.w), lod).rgb;
        out.norm += w * dot(vec4<f32>(n, 1.0), emaps[k * 5u + 4u]);
        out.acc += w;
        if (out.acc > 0.99) { break; }
    }
    return out;
}
fn vertex(p: vec3<f32>, n: vec3<f32>, t: vec4<f32>, uv: vec2<f32>, c: vec4<f32>, lm: vec2<f32>,
          probe: vec3<f32>, uv1: vec2<f32>) -> VO {
    var o: VO;
    o.pos = vec4<f32>(p, 1.0) * g.clip;
    o.w = p; o.n = n; o.t = t; o.uv = uv; o.c = c; o.lm = lm; o.probe = probe; o.uv1 = uv1;
    o.actor = -1.0;
    o.hull = 0.0;
    o.blend = 0.0;
    return o;
}
@vertex fn vs(@location(0) p: vec3<f32>, @location(1) n: vec4<f32>, @location(2) t: vec4<f32>,
              @location(3) uv: vec2<f32>, @location(4) c: vec4<f32>, @location(5) lm: vec2<f32>,
              @location(6) probe: vec3<f32>, @location(7) uv1: vec2<f32>) -> VO {
    var o = vertex(p, n.xyz, t, uv, c, lm, probe, uv1);
    o.blend = n.w;
    return o;
}
// Animated models: the rest pose skinned by the joint matrices, lit by the actor's ambient cube
// (probe.x = actor), weighted by the squared normal like the static props' probe light.
@vertex fn vs_skin(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) t: vec4<f32>,
              @location(3) uv: vec2<f32>, @location(4) c: vec4<f32>, @location(5) lm: vec2<f32>,
              @location(6) probe: vec3<f32>, @location(7) uv1: vec2<f32>,
              @location(8) j: vec4<f32>, @location(9) wt: vec4<f32>) -> VO {
    return skin(p, n, t, uv, c, lm, probe, uv1, j, wt, 0.0);
}
// A hero's outline (pbr.vfx S_MODE_OUTLINE): the skinned mesh pushed out along its normals by
// the NPR outline thickness (npr_dummy.vmat: 0.1 units), drawn from the back.
// shortcut: every outline mask counts as white (Rat King's three masks aren't exported); export
// g_tNprOutlineMask if his outline shows where SFM's doesn't.
@vertex fn vs_hull(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) t: vec4<f32>,
              @location(3) uv: vec2<f32>, @location(4) c: vec4<f32>, @location(5) lm: vec2<f32>,
              @location(6) probe: vec3<f32>, @location(7) uv1: vec2<f32>,
              @location(8) j: vec4<f32>, @location(9) wt: vec4<f32>) -> VO {
    return skin(p, n, t, uv, c, lm, probe, uv1, j, wt, 0.1);
}
fn skin(p: vec3<f32>, n: vec3<f32>, t: vec4<f32>, uv: vec2<f32>, c: vec4<f32>, lm: vec2<f32>,
        probe: vec3<f32>, uv1: vec2<f32>, j: vec4<f32>, wt: vec4<f32>, push: f32) -> VO {
    let ws = wt / max(wt.x + wt.y + wt.z + wt.w, 1e-6);
    var k = mat4x4<f32>(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0));
    for (var i = 0; i < 4; i++) { k += joints[u32(j[i])] * ws[i]; }
    let wn = normalize((k * vec4<f32>(n, 0.0)).xyz);
    let wp = (k * vec4<f32>(p, 1.0)).xyz + wn * push;
    let a = u32(probe.x) * 6u;
    var irr = vec3<f32>(-1.0, 0.0, 0.0);
    if (cubes[a].x >= 0.0) {
        let s = select(vec3<u32>(3u), vec3<u32>(0u), wn >= vec3<f32>(0.0));
        let q = wn * wn;
        irr = cubes[a + 0u + s.x].rgb * q.x + cubes[a + 1u + s.y].rgb * q.y + cubes[a + 2u + s.z].rgb * q.z;
    }
    var o = vertex(wp, wn, vec4<f32>((k * vec4<f32>(t.xyz, 0.0)).xyz, t.w), uv, c, lm, irr, uv1);
    o.actor = probe.x;
    o.hull = select(0.0, 1.0, push > 0.0);
    return o;
}

// The ambient cube of actor slot `a` (6 faces from a) facing `d`.
fn cube_at(a: u32, d: vec3<f32>) -> vec3<f32> {
    let s = select(vec3<u32>(3u), vec3<u32>(0u), d >= vec3<f32>(0.0));
    let q = d * d;
    return cubes[a + s.x].rgb * q.x + cubes[a + 1u + s.y].rgb * q.y + cubes[a + 2u + s.z].rgb * q.z;
}
fn to_xyy(c: vec3<f32>) -> vec3<f32> {
    let x = dot(c, vec3<f32>(0.4124, 0.3576, 0.1805));
    let y = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let z = dot(c, vec3<f32>(0.0193, 0.1192, 0.9505));
    let s = x + y + z;
    if (s <= 0.0) { return vec3<f32>(0.0); }
    return vec3<f32>(x / s, y / s, y);
}
// The hue of `c` (the cube average's where `c` is dimmer) at luminance `lum`.
fn at_luminance(c: vec3<f32>, avg: vec3<f32>, lum: f32) -> vec3<f32> {
    let s = to_xyy(c);
    let a = to_xyy(avg);
    let xy = mix(a.xy, s.xy, saturate(s.z / max(a.z, 1e-9)));
    if (xy.x == 0.0 || xy.y == 0.0 || lum == 0.0) { return vec3<f32>(0.0); }
    let bx = lum / xy.y * xy.x;
    let bz = lum / xy.y * (1.0 - xy.x - xy.y);
    return vec3<f32>(3.2406 * bx - 1.5372 * lum - 0.4986 * bz,
                     -0.9689 * bx + 1.8758 * lum + 0.0415 * bz,
                     0.0557 * bx - 0.2040 * lum + 1.0570 * bz);
}
// Deadlock's hero lighting (pbr.vfx F_USE_NPR_LIGHTING, settings of materials/dev/npr_dummy.vmat):
// the probe cube looked up along a toon-stepped direction, its brightness replaced by fixed
// exposure targets (1 up, 0.5 sideways, 0.1 down) over the view exposure, plus the up face
// through the transmissive colour.
// The rim light: on up-facing (n.z > 0.2) edges turned from the camera, the lighting again at
// strength 2, where `occ` (the depth test: background behind the edge) lets it through.
// shortcut: no sun (the map's light_environment is 0), and no rim mask (the export has no
// g_tTintMaskRimLightMask: taken as 1).
fn npr_light(albedo: vec3<f32>, metal: f32, rough: f32, n: vec3<f32>, v: vec3<f32>, ao: f32,
             actor: f32, tcol: vec3<f32>, nospec: bool, occ: f32, ssao: f32,
             p: vec3<f32>) -> vec3<f32> {
    let a = u32(actor) * 6u;
    // The view's auto exposure (PerViewConstantBuffer, without the post-process bias): the map's
    // post_processing_volumes fix it at 2^0.
    let exposure = 1.0;
    // As client.dll sets g_vNPRPrimaryLightDirection: straight up, leaning 0.35 (the camera
    // weight) toward the camera, horizontally.
    let h = normalize(vec3<f32>(-g.vig2.zw, 1e-8));
    let l = normalize(mix(vec3<f32>(0.0, 0.0, 1.0), h, 0.35));
    // g_vNPRDfaoInfluenceRange [0.4 1]: the screen AO darkens the step at most to 0.4.
    let step_ao = min(ao, saturate(ssao) * 0.6 + 0.4);
    let s0 = saturate((0.5 + 0.5 * dot(l, n)) * step_ao * 2.0 - 0.5);
    let ao2 = ao * ssao;
    // Step sharpness 0.9: a gain curve around 0.5.
    let f = fract(s0);
    let k = 1.0 / (1.0 - 0.9);
    let y = pow(0.5, 1.0 - k) * pow(select(f, 1.0 - f, f > 0.5), k);
    let t = s0 - f + select(y, 1.0 - y, f > 0.5);
    let side = normalize(vec3<f32>(v.xy, 0.0) + vec3<f32>(1e-5, 0.0, 0.0));
    let d = normalize(select(mix(side, vec3<f32>(0.0, 0.0, 1.0), t - 0.5),
                             mix(vec3<f32>(0.0, 0.0, -1.0), side, t + 0.5), t < 0.5));
    var avg = vec3<f32>(0.0);
    for (var i = 0u; i < 6u; i++) { avg += cubes[a + i].rgb; }
    avg /= 6.0;
    let lum = dot(vec3<f32>(0.5, 0.5, select(0.1, 1.0, d.z > 0.0)), d * d) / exposure;
    let bounce = at_luminance(cube_at(a, d), avg, lum)
        + at_luminance(cubes[a + 2u].rgb, avg, 1.0 / exposure) * tcol * (1.0 - (t + 0.5) * 0.5);
    // Multi-bounce AO, blended in at the diffuse PBR blend (0.25).
    let mb = multi_bounce(albedo, ao2);
    // Specular: the game reflects its cubemap scaled to the bounce's brightness; taken here as
    // the bounce itself through an analytic environment BRDF (Karis), with the shader's specular
    // occlusion, and none on fully rough texels when the material asks.
    let f0 = mix(vec3<f32>(0.04), albedo, metal) * saturate(max(albedo.r, max(albedo.g, albedo.b)) * 25.0);
    let nv = saturate(dot(n, v));
    let r = rough * vec4<f32>(-1.0, -0.0275, -0.572, 0.022) + vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let a004 = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    let ab = vec2<f32>(-1.04, 1.04) * a004 + r.zw;
    var gate = saturate((pow(nv + ao2, rough * rough) - 1.0) + ao2);
    var keep_metal = 1.0;
    if (nospec) {
        keep_metal = saturate((rough - 0.996078) * -255.0 + 1.0);
        gate *= keep_metal;
    }
    let spec = bounce * (f0 * ab.x + ab.y) * gate;
    let rim = pow(saturate((dot(n, -v) + 0.7) / (1.7 * 1.7)), 0.7)
        * select(0.0, 1.0, n.z > 0.2) * 2.0 * ao * occ;
    // The effects' lights (pbr.vfx's g_BarnLights loop): direct diffuse through the NPR step,
    // in absolute units (no exposure control, AO or multi-bounce), plain PBR specular; the
    // diffuse also feeds the rim.
    let dl = effect_light_sums(p, n, v, f0, rough, ssao, true);
    return (bounce * mix(vec3<f32>(1.0), mb, 0.25) + dl.d) * albedo * (1.0 - metal * keep_metal)
        + spec + dl.s * keep_metal + (bounce + dl.d) * rim;
}

const PI = 3.14159265;
// Source 2 SH2 lightmap irradiance toward n (Source2Viewer lighting.slang, luminance mode; as
// deferred_lighting.vfx): DC, an L1 band along the packed direction, a zonal term along it. The
// result holds the diffuse 1/pi.
fn lm_eval(dc: vec3<f32>, u: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let band = vec3<f32>(-u.z, -u.x, u.y) * sqrt(3.0);
    let r = length(band);
    let ca = dot(band / max(r, 1e-5), n);
    let zonal = dc * r * (0.08 + 0.6 * r) * 0.25 * sqrt(5.0 / (16.0 * PI)) * (3.0 * ca * ca - 1.0);
    return max(dc * (0.886227 + 1.023328 * dot(band, n)) / PI + zonal, vec3<f32>(0.0));
}
// A map surface's baked light, as deferred_lighting.vfx: diffuse irradiance less the energy the
// environment specular takes (its BRDF and multi-scatter), through multi-bounce screen AO; the
// specular irradiance scaled to the diffuse's brightness, with specular occlusion.
// shortcut: Karis' analytic fit stands in for g_tBRDFLookup, and the specular-to-diffuse
// brightness ratio is capped at 1 (the game's cap, max(rough * a + b, 1), is a per-view constant).
// The deferred shader's g_tBRDFLookup (textures/dev/brdf_lut, layer 1) at (roughness, sqrt(1 -
// n.v)), texel centres 1/128 in: the split-sum terms at f0 0 (x) and 1 (y), and the multiple
// scattering built from them.
@group(0) @binding(24) var brdf_t: texture_2d<f32>;
struct Brdf { fe: vec3<f32>, ms: vec3<f32> }
fn env_brdf(f0: vec3<f32>, nv: f32, rough: f32) -> Brdf {
    let uv = vec2<f32>(max(rough, 0.05), sqrt(1.0 - saturate(nv))) * 0.984375 + 0.0078125;
    let l = textureSampleLevel(brdf_t, sky_s, uv, 0.0).xy;
    let fe = mix(vec3<f32>(l.x), vec3<f32>(l.y), f0);
    let e1 = 1.0 - l.y;
    let t = f0 + (1.0 - f0) / 21.0;
    return Brdf(fe, fe * t / (1.0 - t * e1) * e1);
}
fn env_light(albedo: vec3<f32>, metal: f32, f0: vec3<f32>, nv0: f32, rough: f32,
             irr: vec3<f32>, sirr: vec3<f32>, slum: f32, ssao: f32) -> vec3<f32> {
    let nv = saturate(nv0);
    let b = env_brdf(f0, nv, rough);
    let fe = b.fe;
    let ms = b.ms;
    let diff = irr * (1.0 - (fe + ms)) * multi_bounce(albedo, ssao) * albedo * (1.0 - metal);
    let lum = vec3<f32>(0.2125, 0.7154, 0.0721);
    // The specular normalized to the baked diffuse, never brightened: the deferred shader caps
    // the ratio at max(rough * m0.x + m0.y, 1), m0 from lb_cubemap_normalization_max and
    // _roughness_begin; citadel's gameinfo.gi sets the max to 1 ("Disable Cubemap Brightening";
    // the installed Grimoire performance mod makes it 0, the same cap).
    let ratio = min(dot(irr, lum) / max(slum, 1e-5), 1.0);
    let occ = saturate((pow(nv + ssao, rough * rough) - 1.0) + ssao);
    return diff + (fe * sirr * ratio + ms * irr) * occ;
}
fn ggx(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32, f0: vec3<f32>) -> vec3<f32> {
    let h = normalize(v + l);
    let a = max(rough * rough, 0.002);
    let nh = max(dot(n, h), 0.0);
    let d = a * a / (PI * pow(nh * nh * (a * a - 1.0) + 1.0, 2.0));
    let k = a / 2.0;
    let nv = max(dot(n, v), 1e-3);
    let nl = max(dot(n, l), 1e-3);
    let vis = 1.0 / ((nv * (1.0 - k) + k) * (nl * (1.0 - k) + k) * 4.0);
    let f = f0 + (1.0 - f0) * pow(1.0 - max(dot(v, h), 0.0), 5.0);
    return d * vis * f;
}

// environment_blend.vfx layer 1: contrast/saturation/brightness, colour tint, then the world
// overlay: a texture projected along the two most facing world axes, as a signed (2x - 1)
// brighten/darken through its contrast curves.
// MatrixColorCorrect2 (contrast about the texture's average colour, then saturation about its
// luminance, then brightness), then the colour tint through its mask.
fn correct(c0: vec3<f32>, avg: vec3<f32>, k: vec3<f32>, tint: vec3<f32>, tm: f32) -> vec3<f32> {
    var c = max((c0 - avg) * k.x + avg, vec3<f32>(0.0));
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    c = (l + (c - l) * k.y) * k.z;
    return mix(c, c * tint, tm);
}
// A UV transform as environment_blend packs it: [s sin r, s cos r, offset / s].
fn uvx(uv: vec2<f32>, t: vec4<f32>) -> vec2<f32> {
    let p = uv + t.zw;
    return vec2<f32>(t.y * p.x - t.x * p.y, t.x * p.x + t.y * p.y);
}
// The exported PNG stores Decode_HemiOct's XYZ. The environment shader flips
// tangent Y in DecodeHemiOctahedronNormal and blends slopes in GetSurfaceGradient.
fn layer_slope(texel: vec3<f32>, strength: f32) -> vec2<f32> {
    let n = texel * 2.0 - 1.0;
    let z = max(abs(n.z), max(abs(n.x), abs(n.y)) / 128.0);
    if (z == 0.0) { return vec2<f32>(0.0); }
    return vec2<f32>(n.x, -n.y) * (strength / z);
}
// An upper layer of environment_blend (rows `r`, see `layers`): its colour after correction, tint,
// vertex colour vc and world overlay factor ofac, and the reveal threshold its weight must pass.
fn upper(tc: texture_2d<f32>, tr: texture_2d<f32>, r: array<vec4<f32>, 8>, uv: vec2<f32>,
         uv1: vec2<f32>, vc: vec3<f32>, ofac: vec3<f32>) -> vec4<f32> {
    let ts = textureSample(tc, s, uvx(uv, r[4]));
    let rv = textureSample(tr, s, uvx(select(uv, uv1, r[2].w > 0.5), r[5])).r;
    let b = u32(r[1].w);
    let tm = saturate((ts.a - 0.5 + r[6].y) * r[6].x + 0.5);
    let om = select(1.0, select(tm, 1.0 - tm, (b & 8u) != 0u), (b & 4u) != 0u);
    let c = correct(ts.rgb, r[3].rgb, r[0].xyz, r[1].rgb, select(1.0, tm, (b & 1u) != 0u))
        * mix(vec3<f32>(1.0), vc, select(1.0, tm, (b & 2u) != 0u) * r[6].z)
        * mix(vec3<f32>(1.0), ofac, om * r[6].w);
    let x = select(rv, 1.0 - rv, r[2].z > 0.5);
    let off = r[2].x * 0.5;
    let x2 = select(saturate((x - 0.5) * 2.0) * (0.5 - off) + 0.5 + off,
                    saturate(x * 2.0) * (0.5 + off), x < 0.5);
    return vec4<f32>(c, clamp(x2, 1e-4, 0.9999) * (1.0 - 2.0 * r[2].y) + r[2].y);
}
// How far weight x reveals a layer with threshold th and softness soft.
fn reveal(x: f32, th: f32, soft: f32) -> f32 {
    if (x >= 1.0) { return 1.0; }
    if (soft < 1e-5) { return step(th, x); }
    return smoothstep(-soft, soft, x - th);
}
// The world overlay's factor at world point w (1 without one), which each layer takes by its
// strength.
fn overlay_factor(w: vec3<f32>, n0: vec3<f32>) -> vec3<f32> {
    if (m.overlay.z <= 0.0) { return vec3<f32>(1.0); }
    let a = abs(normalize(n0));
    // Major and second axes, and how much each faces the surface.
    var k1 = 2; var k2 = 0;
    if (a.x >= a.y && a.x >= a.z) { k1 = 0; k2 = select(2, 1, a.y > a.z); }
    else if (a.y >= a.z) { k1 = 1; k2 = select(2, 0, a.x > a.z); }
    else { k1 = 2; k2 = select(1, 0, a.x > a.y); }
    let wt = clamp((vec2<f32>(a[k1], a[k2]) - 0.5773) * 2.3657, vec2<f32>(0.0), vec2<f32>(1.0));
    let wn = wt / max(wt.x + wt.y, 1e-4);
    let o = (mix(overlay_tex(w, k1), overlay_tex(w, k2), wn.y) * 2.0) - 1.0;
    let bc = m.overlay.x; let dc = m.overlay.y;
    return max(vec3<f32>(0.0), (1.0 - pow(1.0 - max(o, vec3<f32>(0.0)), vec3<f32>(bc))) * bc
        + (pow(1.0 + min(o, vec3<f32>(0.0)), vec3<f32>(dc)) - 1.0) * dc + 1.0);
}
fn overlay_tex(w: vec3<f32>, k: i32) -> vec3<f32> {
    var uv = w.yz;
    if (k == 1) { uv = w.xz; } else if (k == 2) { uv = w.xy; }
    // environment_blend reads g_tColorWorldOverlay as sRGB (SrgbRead(true)); the slot is linear
    // because windows keep a glow mask there.
    let c = textureSample(t_overlay, s, vec2<f32>(uv.x, -uv.y) * m.overlay.z).rgb;
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

@fragment fn fs(i: VO, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    // Windows (m.win.x = 1): base is layer 1 (alpha = where it covers the window), emissive
    // the shade (layer 2, alpha = its coverage), ORM the interior (layer 3, linear, alpha = its
    // glow mask), overlay layer 2's glow mask.
    let win = m.win.x > 0.5;
    // Their parallax (environment_parallax_layered): layers 2 and 3 slide by the view in the
    // surface's tangent frame, clamped per axis to their view limit (tint.zw), times their
    // offset (tint.xy) over the view's cosine.
    let pn = normalize(i.n);
    let pv = normalize(g.eye.xyz - i.w);
    let pb = cross(pn, i.t.xyz) * select(-1.0, 1.0, i.t.w > 0.0);
    let pt = vec2<f32>(dot(pv, i.t.xyz), dot(pv, pb));
    let pc = 1.0 / dot(pv, pn);
    // A layer on the secondary uv slides in that uv's own tangent frame, which the PS builds
    // from its screen derivatives and the position's.
    let dpx = dpdxFine(i.w);
    let dpy = dpdyFine(i.w);
    let dux = dpdxFine(i.uv1);
    let duy = dpdyFine(i.uv1);
    let det = dux.x * duy.y - dux.y * duy.x;
    let sg = select(1.0, -1.0, det < 0.0);
    let t1r = ((dpx - pn * dot(dpx, pn)) * duy.y - (dpy - pn * dot(dpy, pn)) * dux.y) * sg;
    let t1 = select(t1r, normalize(t1r), abs(det) > 0.0);
    let s1 = sg * select(1.0, -1.0, dot(dpy, cross(pn, dpx)) < 0.0);
    let pt1 = vec2<f32>(dot(pv, t1), dot(pv, cross(pn, t1) * s1));
    let pt2 = select(pt, pt1, m.win.y > 0.5);
    let pt3 = select(pt, pt1, m.win.z > 0.5);
    let uv2 = select(i.uv, i.uv1, m.win.y > 0.5)
        - select(vec2<f32>(0.0), clamp(pt2, -m.tint.zz, m.tint.zz) * m.tint.x * pc, win);
    let uv3 = select(i.uv, i.uv1, m.win.z > 0.5)
        - select(vec2<f32>(0.0), clamp(pt3, -m.tint.ww, m.tint.ww) * m.tint.y * pc, win);
    let uvl = uvx(i.uv, m.uvt1);
    let tb = textureSample(t_base, s, uvl);
    // The tint mask (layer_albedo's flags in acsb.w): the colour tint, the vertex colour (with
    // the draw's tint) and the world overlay go through it.
    let tbits = u32(max(m.acsb.w, 1.0)) - 1u;
    let tsample = textureSample(t_overlay, s, i.uv).r;
    let ta = saturate((tb.a - 0.5 + m.l1.y) * m.l1.x + 0.5);
    let tmask = select(select(m.tint.w, tsample, (tbits & 4u) != 0u), ta, (tbits & 8u) != 0u);
    let vmask = select(1.0, tmask, (tbits & 2u) != 0u) * m.l1.z;
    let vc = m.base.rgb * i.c.rgb;
    let ofac = overlay_factor(i.w, i.n);
    let omask = select(1.0, select(tmask, 1.0 - tmask, (tbits & 32u) != 0u), (tbits & 16u) != 0u);
    var c1 = tb.rgb;
    if (m.acsb.w >= 0.5) {
        c1 = correct(tb.rgb, m.avg.rgb, m.acsb.xyz, m.tint.rgb, select(1.0, tmask, (tbits & 1u) != 0u))
            * mix(vec3<f32>(1.0), ofac, omask * m.overlay.w);
    }
    c1 *= mix(vec3<f32>(1.0), vc, vmask);
    // environment_blend's layers 2 and 3, each revealed by its vertex weight (vColorBlendValues
    // x, y: the vertex alpha and blend) against its reveal mask.
    let u2 = upper(t_l2, t_reveal2, m.l2, i.uv, i.uv1, vc, ofac);
    let u3 = upper(t_l3, t_reveal3, m.l3, i.uv, i.uv1, vc, ofac);
    let w2 = select(0.0, reveal(i.c.a, u2.w, m.l2[2].y), m.l2[0].w > 0.5);
    let w3 = select(0.0, reveal(i.blend, u3.w, m.l3[2].y), m.l3[0].w > 0.5);
    c1 = mix(mix(c1, u2.rgb, w2), u3.rgb, w3);
    // Their roughness, on the colour's UV, blended into the G-buffer's like the colour.
    let nr2 = textureSample(t_nr2, s, uvx(i.uv, m.l2[4]));
    let nr3 = textureSample(t_nr3, s, uvx(i.uv, m.l3[4]));
    let rough2 = saturate((nr2.a - 0.5 + m.l2[7].y) * m.l2[7].x + 0.5);
    let rough3 = saturate((nr3.a - 0.5 + m.l3[7].y) * m.l3[7].x + 0.5);
    // The vertex alpha is opacity, except where it carries environment_blend's layer weight,
    // and the base alpha where it holds the tint mask.
    let opaque = (tbits & 72u) != 0u;
    var base = vec4<f32>(c1, select(tb.a * m.base.a * i.c.a, 1.0, opaque));
    // The outline's albedo: npr_dummy.vmat's outline colour (dark and bright alike) over it.
    if (i.hull > 0.5) { base = vec4<f32>(mix(base.rgb, vec3<f32>(0.039, 0.0039, 0.0039), 0.749), base.a); }
    // environment_simple (m.rim.z): opaque; the vertex alpha is its self-illum, uv1 its
    // roughness and metalness (vColorBlendValues).
    // shortcut: the tint goes through g_tColor's alpha (TextureTintMask), which the export drops;
    // taken as 1 (hotspot_generic_simple_01's is), export it if a prop tints where it should not.
    let simple = m.rim.z > 0.5;
    if (simple) { base.a = 1.0; }
    if (m.p.z >= 0.0 && base.a < m.p.z) { discard; }
    let es = textureSample(t_emit, s, uv2);
    // emissive.w >= 0: the emissive image is a self-illum mask, its tint taken toward the albedo
    // by w.
    let emit = select(es.rgb, mix(vec3<f32>(1.0), base.rgb, m.emissive.w) * es.r,
                      m.emissive.w >= 0.0) * m.emissive.rgb;
    // environment_layer's self-illum (glow3.w = scale, outside windows): s = mask (red, read
    // linear) * scale; the G-buffer albedo becomes base * (0.1 + s * tint) / (0.1 + s), which
    // deferred lighting also emits * min(s, 10).
    var lemit = vec3<f32>(0.0);
    if (!win && m.glow3.w > 0.0) {
        let r = es.r;
        let sv = select(1.055 * pow(r, 1.0 / 2.4) - 0.055, r * 12.92, r <= 0.0031308) * m.glow3.w;
        base = vec4<f32>(base.rgb * (0.1 + sv * m.glow3.rgb) / (0.1 + sv), base.a);
        lemit = base.rgb * min(sv, 10.0);
    }
    if (m.p.w > 0.5) { return vec4<f32>(base.rgb + emit, base.a); }
    let os = textureSample(t_orm, s, uv3);
    let g2 = textureSample(t_overlay, s, uv2).r;
    let orm = select(os, vec4<f32>(1.0, 1.0, 0.0, 1.0), win);
    let ao = orm.r;
    // environment_blend's layer contrast/brightness: saturate((x - 0.5 + b) * c + 0.5).
    let rough1 = saturate(select((orm.g * m.p.y - 0.5 + m.layer.y) * m.layer.x + 0.5, i.uv1.x, simple));
    var rough = clamp(mix(mix(rough1, rough2, w2), rough3, w3), 0.04, 1.0);
    // Metalness blends across environment_blend's layers like the colour (the G-buffer's
    // mix(metal1, metal2, w)); upper layers' in row 3's w.
    let metal1 = saturate(select((orm.b * m.p.x - 0.5 + m.layer.w) * m.layer.z + 0.5, i.uv1.y, simple));
    let metal = mix(mix(metal1, m.l2[3].w, w2), m.l3[3].w, w3);
    var nn = normalize(i.n);
    if (!front && i.hull < 0.5) { nn = -nn; }
    let tt = normalize(i.t.xyz - nn * dot(nn, i.t.xyz));
    let bb = cross(nn, tt) * i.t.w;
    let base_normal = textureSample(t_nrm, s, uvl).xyz;
    var tn = base_normal * 2.0 - 1.0;
    if (m.l2[7].w > 0.0) {
        let slope1 = layer_slope(base_normal, m.l2[7].w - 1.0);
        let slope2 = layer_slope(nr2.rgb, m.l2[7].z);
        let slope3 = layer_slope(nr3.rgb, m.l3[7].z);
        tn = vec3<f32>(mix(mix(slope1, slope2, w2), slope3, w3), 1.0);
    }
    var n = normalize(tt * tn.x + bb * tn.y + nn * tn.z);
    // The effects' ground decals write the G-buffer of world surfaces before lighting.
    var ground_emission = 0.0;
    if (i.actor < 0.0 && !win) {
        let dc = ground_decals(i.w, n, base.rgb, rough);
        base = vec4<f32>(dc.albedo, base.a);
        rough = dc.rough;
        n = dc.n;
        ground_emission = dc.emission;
    }
    let v = normalize(g.eye.xyz - i.w);
    let l = -normalize(g.sun_dir.xyz);
    // Windows (environment_parallax_layered.vfx): layers 2 and 3 take the vertex colour (with the
    // draw's tint, as layer 1 does) by their strength (rim.w, win.w); the albedo is mix(mix(layer 3, layer 2, mask 2), layer 1, mask 1),
    // tinted by each layer's emissive tint (emissive, glow3: 2^level * tint; w the level) where
    // that layer glows, and deferred lighting emits it * min(E, 10).
    let m1 = tb.a;
    let m2 = es.a;
    let c2 = mix(es.rgb, es.rgb * vc, m.rim.w);
    let c3 = mix(os.rgb, os.rgb * vc, m.win.w);
    let lum = vec3<f32>(0.2125, 0.7154, 0.0721);
    let e2 = m.emissive.w * g2 * (1.0 - m1) * dot(m.emissive.rgb, lum);
    let e3 = m.glow3.w * os.a * (1.0 - m2) * dot(m.glow3.rgb, lum);
    let k12 = (1.0 - m1) * (1.0 - m2);
    var wa = mix(mix(c3, c2, m2), base.rgb, m1);
    wa = mix(wa, m.emissive.rgb * wa, (1.0 - k12) * saturate(e2));
    wa = mix(wa, m.glow3.rgb * wa, k12 * saturate(e3));
    let wglow = wa * min(mix((1.0 - m1) * e2, e3, k12), 10.0);
    // Glass (GLASS > 0): its diffuse goes through the glass mask (1: TextureGlassMask1's default).
    let dal = select(base.rgb, wa, win) * select(1.0, 0.0, GLASS != 0u);
    let diffuse = dal * (1.0 - metal);
    let f0 = mix(vec3<f32>(0.04), base.rgb, metal) * saturate(max(base.r, max(base.g, base.b)) * 25.0);
    let nl = max(dot(n, l), 0.0);
    // The screen AO, on the surface the depth pre-pass drew (not see-through ones in front).
    var ssao = 1.0;
    if (i.hull < 0.5) {
        let ip = vec2<i32>(i.pos.xy);
        let near_z = g.clip[2].w / max(textureLoad(scene_depth, ip, 0), 1e-9);
        let own_z = g.clip[2].w / max(i.pos.z, 1e-9);
        if (own_z > near_z * 0.98 - 1.0) { ssao = textureLoad(ao_t, ip, 0).r; }
    }
    // S2FM_DEBUG=mat: the material index (rim.y), 4 bits in each of r, g, b (steps of 17/255,
    // to survive the JPEG), untouched by the tone map; the run also prints every material's index.
    if (g.vig.w > 4.5) {
        let k = u32(m.rim.y);
        return vec4<f32>(vec3<f32>(vec3<u32>(k & 15u, (k >> 4u) & 15u, (k >> 8u) & 15u)) * 17.0 / 255.0, 1.0);
    }
    // S2FM_DEBUG=ao: the screen AO.
    if (g.vig.w > 3.5) { return vec4<f32>(vec3<f32>(ssao), 1.0); }
    var col: vec3<f32>;
    if (m.npr.x > 0.5 && i.actor >= 0.0 && cubes[u32(i.actor) * 6u].x >= 0.0) {
        // The rim's depth test (pbr.vfx): the scene 0.5 units out along the normal (tilted up)
        // must lie 2.5 to 3 units beyond this pixel.
        var occ = 0.0;
        if (i.hull < 0.5) {
            let near = g.clip[2].w;
            let size = vec2<f32>(textureDimensions(scene_depth));
            let sp = vec4<f32>(i.w + normalize(mix(n, vec3<f32>(0.0, 0.0, 1.0), 0.5)) * 0.5, 1.0) * g.clip;
            let uv = vec2<f32>(sp.x / sp.w * 0.5 + 0.5, 0.5 - sp.y / sp.w * 0.5);
            let at = vec2<i32>(clamp(uv * size, vec2<f32>(0.0), size - 1.0));
            let here = vec2<i32>(clamp(i.pos.xy, vec2<f32>(0.0), size - 1.0));
            let far = near / max(textureLoad(scene_depth, at, 0), 1e-9);
            let own = near / max(textureLoad(scene_depth, here, 0), 1e-9);
            occ = smoothstep(0.0, 1.0, saturate((far - (2.5 + own)) / 0.5)) * m.rim.x;
        }
        col = npr_light(base.rgb, metal, rough, n, v, ao, i.actor, m.npr.yzw, m.npr.x > 1.5, occ, ssao, i.w);
    } else if (i.lm.x >= 0.0 && g.lm.z > 0.0) {
        // Source 2 SH2 lightmap (Source2Viewer lighting.slang, luminance mode): DC irradiance,
        // an L1 band whose direction is the packed texture, and a zonal term along it. The
        // result already holds the diffuse 1/pi.
        let uvc = (i.lm - g.lm.xy) * g.lm.zw;
        let dc = textureSampleLevel(lm_dc, lm_s, uvc, 0.0).rgb;
        let u = textureSampleLevel(lm_dir, lm_s, uvc, 0.0).rgb * 2.0 - 1.0;
        let irr = lm_eval(dc, u, n);
        // Specular: the same lightmap toward the reflection, bent to the normal as roughness grows.
        let k = saturate(1.0 - rough * rough);
        let rn = normalize(mix(n, reflect(-v, n), k * (sqrt(k) + rough * rough)));
        // The env cubemaps, mixed with the lightmap toward the reflection by
        // mix(saturate((rough - lo) / (hi - lo)), 0, metal), (lo, hi) r_environment_map_roughness_range,
        // client.dll's default (0.2, 0.3): glossy surfaces take the cubes. (The installed
        // gameinfo.gi's Grimoire performance mod sets (0.001, 0.001), but SFM does not honour it:
        // with it the plates' asphalt reads 0.3-0.6 stops too bright, as SFM's SSAO and bloom,
        // which the mod turns off, show.)
        let sl = lm_eval(dc, u, rn);
        let lum = vec3<f32>(0.2125, 0.7154, 0.0721);
        let rr = max(rough, 0.05);
        let ev = env_spec(i.w, n, rn, rr);
        let km = mix(saturate((rough - 0.2) / 0.1), 0.0, metal);
        let sc = mix(ev.c + ambient_sh() * (1.0 - ev.acc), sl, km);
        let sn = mix(ev.norm + dot(ambient_sh(), lum) * (1.0 - ev.acc), dot(sl, lum), km);
        col = env_light(dal, metal, f0, dot(n, v), rough, irr, sc, sn, ssao) * g.sun.w
            + effect_lights(i.w, n, v, dal, metal, f0, rough, ssao);
        // S2FM_DEBUG=irr: the lightmap irradiance on white.
        if (g.vig.w > 2.5 && g.vig.w < 3.5) { return vec4<f32>(irr * g.sun.w, 1.0); }
    } else if (i.probe.x >= 0.0) {
        // Baked probe irradiance from the map's light probe volumes, per pixel as the game
        // samples them; the vertex's (sampled at load) where no volume holds the pixel.
        let pp = probe_irr(i.w, n);
        let irr = select(i.probe, pp.rgb, pp.w >= 0.0) * ao;
        // Specular from the env cubemaps alone (no lightmap to mix in).
        let k = saturate(1.0 - rough * rough);
        let rn = normalize(mix(n, reflect(-v, n), k * (sqrt(k) + rough * rough)));
        let ev = env_spec(i.w, n, rn, max(rough, 0.05));
        let lum = vec3<f32>(0.2125, 0.7154, 0.0721);
        let sc = ev.c + ambient_sh() * (1.0 - ev.acc);
        let sn = ev.norm + dot(ambient_sh(), lum) * (1.0 - ev.acc);
        col = env_light(dal, metal, f0, dot(n, v), rough, irr, sc, sn, ssao) * g.sun.w
            + effect_lights(i.w, n, v, dal, metal, f0, rough, ssao);
    } else {
        // Outside every probe volume: sky from above, a darker bounce from below. The map's
        // light_environment adds no live light (brightness 0), so there is no sun term.
        let amb = mix(g.sky.rgb * 0.25, g.sky.rgb, n.z * 0.5 + 0.5);
        col = (diffuse + f0 * (1.0 - rough) * 0.5) * amb * ao;
    }
    if (win) {
        col += wglow;
    } else {
        // environment_simple's self-illum: G-buffer saturate(z * 0.1), lit as albedo * it * 10.
        col += emit + lemit + ground_emission * base.rgb + select(vec3<f32>(0.0), base.rgb * saturate(i.c.a * 0.1) * 10.0, simple);
    }
    if (g.vig.w > 1.5 && g.vig.w < 2.5) {
        // S2FM_DEBUG=light: emitted light only, windows red, other emissives green.
        if (win) { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
        return vec4<f32>(0.0, min(max(emit.r, max(emit.g, emit.b)), 1.0), 0.0, 1.0);
    }
    if (g.vig.w > 0.5) {
        // S2FM_DEBUG=paths: which baked light each surface uses.
        var tint = vec3<f32>(1.0, 0.0, 0.0);
        if (i.lm.x >= 0.0) { tint = vec3<f32>(0.0, 1.0, 0.0); } else if (i.probe.x >= 0.0) { tint = vec3<f32>(0.0, 0.3, 1.0); }
        return vec4<f32>(base.rgb * tint, base.a);
    }
    // Opaque surfaces put their bloom amount in the alpha (the G-buffer's target 2 y):
    // saturate(amount * mask * 0.05), the mask pbr's self-illum mask (1 without self-illum), a
    // window's glow E.
    // pbr's F_GLASS PS: the scene behind shows through, times T = glass * (1 - metal) * E *
    // min(1, albedo^(1 / n.v)), E the light the specular leaves (env_light's diffuse factor).
    // shortcut: the background is the pixel behind, not refracted (g_flCloakRefractAmount *
    // g_flFullyCloakedRefractFactor1, ~0.01 of the screen) nor blurred (9 taps of
    // g_flCloakBlurAmount, ~0.003); draw them with a frame copy if glass looks too sharp.
    if (GLASS == 1u) {
        let nv = saturate(dot(n, v));
        let b = env_brdf(f0, nv, rough);
        let e = 1.0 - (b.fe + b.ms);
        let tint = min(vec3<f32>(1.0), pow(max(vec3<f32>(0.01), base.rgb), vec3<f32>(1.0 / max(0.01, nv))));
        return vec4<f32>((1.0 - metal) * e * tint, 0.0);
    }
    if (GLASS == 2u) { return vec4<f32>(col, 0.0); }
    if (m.avg.w < 0.0) { return vec4<f32>(col, base.a); }
    let bmask = select(select(1.0, es.r, m.emissive.w >= 0.0), mix((1.0 - m1) * e2, e3, k12), win);
    return vec4<f32>(col, saturate(m.avg.w * bmask * 0.05));
}

// Volumetric fog (fog.rs; cs_volumetric_fog.vfx and deferred_fogging.vfx's D_VOLUMETRIC_FOG,
// decompiled): per froxel the densest fog volume's density and the baked irradiance volume's
// light, integrated front to back into in-scattered light and transmittance; each pixel's
// colour becomes colour * transmittance + in-scatter at its depth.
// shortcut: no fog noise, no blue-noise jitter or temporal filter, no barn lights in the fog,
// and our own froxel grid (FOG_N, slices log-spaced to DrawDistance); add the lights if lamp
// halos show in SFM's fog.
struct FogP { lo: vec4<f32>, inv: vec4<f32>, k: vec4<f32>, fade: vec4<f32>, tint: vec4<f32> };
struct FogVol { r0: vec4<f32>, r1: vec4<f32>, r2: vec4<f32>, p: vec4<f32>, tint: vec4<f32> };
@group(0) @binding(14) var fog_ind: texture_3d<f32>;
@group(0) @binding(15) var fog_s: sampler;
@group(0) @binding(16) var<uniform> fp: FogP;
@group(0) @binding(17) var<storage, read> fog_vols: array<FogVol>;
@group(0) @binding(18) var froxels_out: texture_storage_3d<rgba16float, write>;
@group(0) @binding(19) var froxels: texture_3d<f32>;
const FOG_N = vec3<u32>(160u, 90u, 64u);
// View depth of froxel slice coordinate t (0..1), and back.
fn fog_depth(t: f32) -> f32 { return 16.0 * (exp2(t * log2(fp.k.z / 16.0 + 1.0)) - 1.0); }
fn fog_t(d: f32) -> f32 { return log2(d / 16.0 + 1.0) / log2(fp.k.z / 16.0 + 1.0); }
@compute @workgroup_size(8, 8, 1) fn cs_fog(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= FOG_N.x || id.y >= FOG_N.y) { return; }
    let ndc = vec2<f32>((f32(id.x) + 0.5) / f32(FOG_N.x) * 2.0 - 1.0,
                        1.0 - (f32(id.y) + 0.5) / f32(FOG_N.y) * 2.0);
    let r0 = g.clip[0].xyz;
    let r1 = g.clip[1].xyz;
    // The ray per unit of view depth.
    let ray = g.clip[3].xyz + ndc.x * r0 / dot(r0, r0) + ndc.y * r1 / dot(r1, r1);
    let rl = length(ray);
    var tau = 0.0;
    var sc = vec3<f32>(0.0);
    var prev = 0.0;
    for (var k = 0u; k < FOG_N.z; k++) {
        let d1 = fog_depth(f32(k + 1u) / f32(FOG_N.z));
        let dm = fog_depth((f32(k) + 0.5) / f32(FOG_N.z));
        let p = vec4<f32>(g.eye.xyz + ray * dm, 1.0);
        var dens = 0.0;
        var ind = fp.k.y;
        var tint = fp.tint.rgb;
        for (var v = 0u; v < u32(fp.lo.w); v++) {
            let fv = fog_vols[v];
            let u = vec3<f32>(dot(fv.r0, p), dot(fv.r1, p), dot(fv.r2, p));
            if (any(u != saturate(u))) { continue; }
            let a = abs(u * 2.0 - 1.0);
            var f = 1.0;
            if (fv.p.x < 0.5) { f = saturate(1.0 - max(a.x, max(a.y, a.z))); }
            else if (fv.p.x < 1.5) { f = saturate(1.0 - length(a)); }
            let w = pow(f, fv.p.z);
            if (w > 0.0) {
                if (fv.p.w >= 0.0) { ind = mix(ind, fv.p.w, w); }
                dens = max(dens, saturate(w * fv.p.y));
                tint = mix(tint, fv.tint.rgb, w * fv.tint.w);
            }
        }
        let fade = saturate((dm - fp.fade.x) / max(fp.fade.y - fp.fade.x, 1e-3));
        let st = dens * (d1 - prev) * rl * fp.k.x * fade;
        if (st > 0.0) {
            let light = textureSampleLevel(fog_ind, fog_s, (p.xyz - fp.lo.xyz) * fp.inv.xyz, 0.0).rgb;
            sc += light * ind * tint * st * exp(-tau);
            tau += st;
        }
        prev = d1;
        textureStore(froxels_out, vec3<u32>(id.xy, k), vec4<f32>(sc, exp(-tau)));
    }
}
// Over the HDR image, blended as colour * alpha + in-scatter; the sky (no depth) unfogged.
@fragment fn fs_fog(@builtin(position) q: vec4<f32>) -> @location(0) vec4<f32> {
    let dz = textureLoad(scene_depth, vec2<i32>(q.xy), 0);
    if (dz <= 1e-7) { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let uv = q.xy / vec2<f32>(textureDimensions(scene_depth));
    // Slice k holds the fog up to its far edge, (k + 1) / FOG_N.z.
    let t = fog_t(g.clip[2].w / dz) - 0.5 / f32(FOG_N.z);
    return textureSampleLevel(froxels, fog_s, vec3<f32>(uv, t), 0.0);
}

// Full-screen tone map: Hable's filmic curve with the map's post-process parameters.
@group(0) @binding(1) var hdr: texture_2d<f32>;
fn hable(x: vec3<f32>) -> vec3<f32> {
    let a = g.curve0.x; let b = g.curve0.y; let c = g.curve0.z; let d = g.curve0.w;
    let e = g.curve1.x; let f = g.curve1.y;
    return (x * (a * x + c * b) + d * e) / (x * (a * x + b) + d * f) - e / f;
}
@vertex fn vs_full(@builtin(vertex_index) k: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((k << 1u) & 2u), f32(k & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
// The background: the sky panorama along each pixel's view ray (the flat sky colour without it).
@fragment fn fs_sky(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    if (g.sky.w <= 0.0) { return vec4<f32>(g.sky.rgb, 0.0); }
    let ndc = p.xy / vec2<f32>(textureDimensions(scene_depth)) * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    let r0 = g.clip[0].xyz;
    let r1 = g.clip[1].xyz;
    let ray = g.clip[3].xyz + ndc.x * r0 / dot(r0, r0) + ndc.y * r1 / dot(r1, r1);
    return vec4<f32>(sky_at(ray, 0.0), 0.0);
}
@group(0) @binding(5) var bloom: texture_2d<f32>;
@group(0) @binding(6) var bloom_s: sampler;
// Effects (effects.rs): one quad per sprite. a = shape: 0 a soft disc facing the camera, 1 a
// streak along axis.xyz (half length axis.w), 2 a ring flat on the ground, 3 a dark mark on the
// ground (opacity axis.w), 4 a glowing square card facing the camera, 5 a puddle on the ground
// (colour rgb, opacity axis.w). Glows add light; the dark mark and the puddle cover.
struct SO {
    @builtin(position) pos: vec4<f32>,
    @location(0) q: vec2<f32>,
    @location(1) c: vec4<f32>,
    @location(2) dark: f32,
    @location(3) w: vec3<f32>,
    @location(4) @interpolate(flat) feather_distance: f32,
    @location(5) @interpolate(flat) noise_offset: vec2<f32>,
};
@vertex fn vs_sprite(@builtin(vertex_index) vi: u32, @location(0) p: vec3<f32>,
                     @location(1) size: f32, @location(2) c: vec4<f32>,
                     @location(3) axis: vec4<f32>) -> SO {
    var corners = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
    let q = corners[vi];
    let e = normalize(g.eye.xyz - p);
    var w: vec3<f32>;
    var fade = 1.0;
    let shield_break = c.a >= 21.0 && c.a <= 24.0;
    if (shield_break || c.a < 0.5 || (c.a > 3.5 && c.a < 4.5) || (c.a > 7.95 && c.a < 11.95)
        || (c.a > 14.95 && c.a < 16.95)) {
        var r = cross(e, vec3<f32>(0.0, 0.0, 1.0));
        if (length(r) < 1e-4) { r = vec3<f32>(1.0, 0.0, 0.0); }
        r = normalize(r);
        // The nibble icon rolls by axis.x.
        let ro = select(0.0, axis.x, shield_break || (c.a > 8.95 && c.a < 9.95) || (c.a > 14.95 && c.a < 16.95));
        let qr = vec2<f32>(q.x * cos(ro) - q.y * sin(ro), q.x * sin(ro) + q.y * cos(ro));
        w = p + (r * qr.x + cross(r, e) * qr.y) * size;
        if (c.a > 7.95 && c.a < 8.95 && axis.y > 0.0) {
            // A smoke puff faded by size on screen (m_bEnableFadingAndClamping's r / d).
            let rd = size / max(distance(g.eye.xyz, p), 1e-3);
            fade = saturate((axis.y - rd) / (axis.y - axis.x));
        }
        if (c.a > 14.95 && c.a < 16.95) {
            // A water splash, faded by size on screen from 0.1 to 0.4.
            let rd = size / max(distance(g.eye.xyz, p), 1e-3);
            fade = select(saturate((0.4 - rd) / 0.3), saturate((0.3 - rd) / 0.2), c.a > 15.95);
        }

    } else if (c.a > 12.95) {
        // A cast spiral rope step: half the step in axis.xyz, upright (its width along z).
        w = p + axis.xyz * q.x + vec3<f32>(0.0, 0.0, q.y * size);
    } else if (c.a > 6.5) {
        // A rope strip along the axis, facing the camera around it, no end caps.
        var side = cross(axis.xyz, e);
        if (length(side) < 1e-4) { side = cross(axis.xyz, vec3<f32>(0.0, 0.0, 1.0)); }
        // A water streak's alpha reference rides in axis.w's fraction.
        let hl = select(axis.w, floor(axis.w), c.a > 11.95);
        w = p + axis.xyz * q.x * hl + normalize(side) * q.y * size;
    } else if (c.a > 5.5) {
        // An upright rope strip facing the camera, no end caps, its colour faded as spritecard's
        // trail VS does (m_bEnableFadingAndClamping): by half-width over distance from the eye,
        // 1 at axis.x down to 0 at axis.y.
        let side = normalize(cross(vec3<f32>(0.0, 0.0, 1.0), e));
        let mid = p + vec3<f32>(0.0, 0.0, q.x * axis.w);
        w = mid + side * q.y * size;
        let rd = size / max(distance(g.eye.xyz, mid), 1e-3);
        fade = saturate((axis.y - rd) / (axis.y - axis.x));
    } else if (c.a < 1.5) {
        var side = cross(axis.xyz, e);
        if (length(side) < 1e-4) { side = cross(axis.xyz, vec3<f32>(0.0, 0.0, 1.0)); }
        let half_length = select(axis.w + size, axis.w, c.a > 1.05);
        w = p + axis.xyz * q.x * half_length + normalize(side) * q.y * size;
        if (c.a > 1.25 && c.a < 1.35) {
            let width = size * mix(4.0, 1.0, q.x * 0.5 + 0.5);
            let mid = p + axis.xyz * q.x * half_length;
            w = mid + normalize(side) * q.y * width;
            let f = saturate((0.4 - width / max(distance(g.eye.xyz, mid), 1e-3)) / 0.2);
            fade = f * f;
        }
        if (c.a > 1.05 && c.a < 1.15) {
            let rd = size / max(distance(g.eye.xyz, p + axis.xyz * q.x * half_length), 1e-3);
            let end = select(0.04, 0.02, c.a > 1.11);
            let f = saturate((end - rd) / (0.5 * end));
            fade = f * f;
        }
    } else {
        // Lifted off the ground so the depth test keeps it (effect points sit a little low).
        w = p + vec3<f32>(q * size, 4.0);
    }
    var o: SO;
    o.pos = vec4<f32>(w, 1.0) * g.clip;
    if (shield_break || (c.a > 8.95 && c.a < 10.95)) {
        // Keep the card's screen footprint and take depth from a point nearer the camera.
        let bias = select(50.0, 45.0, c.a >= 23.0);
        let toward_camera = select(e, -normalize(g.clip[3].xyz), shield_break);
        let b = vec4<f32>(w + toward_camera * bias, 1.0) * g.clip;
        o.pos.z = b.z / b.w * o.pos.w;
    }
    o.q = q;
    o.noise_offset = axis.yw;
    // A smoke puff's alpha is packed in c.a (8 + 0.9 alpha).
    let base = floor(c.a + 0.05);
    o.c = vec4<f32>(c.rgb * fade, select(c.a, base + (c.a - base) * fade,
        (c.a > 7.95 && c.a < 8.95) || (c.a > 14.95 && c.a < 16.95)));
    // The puddle's darkness, or (rope strips) whether the beam's texture layers apply.
    o.dark = select(axis.w, axis.z, c.a > 5.5 && c.a < 6.5);
    o.feather_distance = axis.z;
    o.w = w;
    return o;
}
fn sprite_depth_gap(i: SO) -> f32 {
    let zs = g.clip[2].w / max(textureLoad(scene_depth, vec2<i32>(i.pos.xy), 0), 1e-9);
    let zf = (vec4<f32>(i.w, 1.0) * g.clip).w;
    return distance(g.eye.xyz, i.w) * (zs / max(zf, 1e-3) - 1.0);
}

@fragment fn fs_sprite(i: SO) -> @location(0) vec4<f32> {
    if (i.c.a > 22.5) {
        let uv = vec2<f32>(i.q.x, -i.q.y) * 0.5 + 0.5;
        var texel: vec4<f32>;
        if (i.c.a < 23.5) {
            texel = textureSampleLevel(shield_muzzle_t, sky_s, uv, 0.0);
        } else {
            texel = textureSampleLevel(shield_core_t, sky_s, uv, 0.0);
        }
        let opacity = i.feather_distance * texel.a;
        return vec4<f32>(i.c.rgb * texel.rgb * opacity, select(0.0, opacity, i.c.a > 23.5));
    }
    if (i.c.a > 20.95) {
        let uv = vec2<f32>(i.q.x, -i.q.y) * 0.5 + 0.5;
        let glow = i.c.a < 21.5;
        var noise: vec4<f32>;
        if (glow) {
            noise = textureSampleLevel(shield_bubbles_t, sky_s, uv + i.noise_offset, 0.0);
        } else {
            noise = textureSampleLevel(shield_flow_t, sky_s, uv + i.noise_offset, 0.0);
        }
        let rg = select(1.055 * pow(noise.rg, vec2<f32>(1.0 / 2.4)) - 0.055,
                        12.92 * noise.rg, noise.rg <= vec2<f32>(0.0031308));
        // Both distortion layers multiply the first sample by a displaced sample of the same texture.
        let displaced = uv - (rg - 0.5) * noise.a * i.feather_distance;
        var texel: vec4<f32>;
        if (glow) {
            texel = textureSampleLevel(shield_glow_t, sky_s, uv, 0.0)
                  * textureSampleLevel(shield_glow_t, sky_s, displaced, 0.0);
        } else {
            texel = textureSampleLevel(shield_spiral_t, sky_s, uv, 0.0)
                  * textureSampleLevel(shield_spiral_t, sky_s, displaced, 0.0);
        }
        return vec4<f32>(i.c.rgb * texel.rgb * texel.a, 0.0);
    }
    if (i.c.a > 19.95) {
        // The banner cast's wave (effects::cast_wave): beam_flame_shape's luma (sRGB) and
        // alpha, U across, V field 18 (this step's start in i.dark's fraction times 100, 20 / 49
        // a step); alpha blended premultiplied, alpha (a - 20) / 0.9.
        let u = i.q.y * 0.5 + 0.5;
        let v = fract(i.dark) * 100.0 + (i.q.x * 0.5 + 0.5) * 20.0 / 49.0;
        let la = textureSampleLevel(flame_t, sky_s, vec2<f32>(u, fract(v)), 0.0).rg;
        let a = la.y * (i.c.a - 20.0) / 0.9;
        return vec4<f32>(i.c.rgb * pow(la.x, 2.2) * a, a);
    }
    if (i.c.a > 16.95) {
        // The explosion aoe's ropes (effects::explode_aoe), U across (0 at the bottom), added.
        let u = i.q.y * 0.5 + 0.5;
        if (i.c.a > 17.95) {
            // drifter_tracer_single_beam: its mean alpha across (a peak of 0.92 at the middle,
            // half by 0.06 out), kept to its mean 0.205.
            let d = (u - 0.5) / 0.08;
            return vec4<f32>(i.c.rgb * 1.45 * exp(-d * d), 0.0);
        }
        // beam_target's gradient across times the voronoi's luma (taken as sRGB), scrolled.
        let gr = saturate((u - 0.020672) / 0.196382) * saturate((0.966408 - u) / 0.219638);
        let n = floor(i.dark);
        let v = n / 1000.0 + (i.q.x * 0.5 + 0.5) * 0.078431;
        let vo = textureSampleLevel(vor_t, sky_s, vec2<f32>(u + (i.dark - n), v), 0.0).r;
        return vec4<f32>(i.c.rgb * gr * pow(vo, 2.2), 0.0);
    }
    if (i.c.a > 15.95) {
        // A water spray (effects::explode_spray): water_splash_shear's frame i.dark from its
        // 4 x 4 atlas (luma taken as sRGB, alpha), alpha blended premultiplied.
        // Its frame + 100: the banner's froth (effects::explode_froth), its rgb through the
        // splash's grey lookup (as shape 15) and lit (light + self-illum 0.5).
        if (max(abs(i.q.x), abs(i.q.y)) > 1.0) { discard; }
        let froth = i.dark > 99.5;
        let f = select(i.dark, i.dark - 100.0, froth);
        let cell = vec2<f32>(f - floor(f / 4.0) * 4.0, floor(f / 4.0));
        let la = textureSampleLevel(shear_t, sky_s, (cell + i.q * vec2<f32>(0.5, -0.5) + 0.5) / 4.0, 0.0).rg;
        let a = la.y * (i.c.a - 16.0) / 0.9;
        if (froth) {
            let x = pow(pow(la.x, 2.2) * la.y, 1.0 / 2.2);
            var p = array<f32, 5>(0.346253, 0.452196, 0.801034, 0.842377, 0.971576);
            var v = array<f32, 5>(106.0, 128.0, 145.0, 180.0, 236.0);
            var gb = 0.0;
            if (x >= p[4]) { gb = v[4]; } else if (x > p[0]) {
                for (var k = 1; k < 5; k++) {
                    if (x <= p[k]) { gb = mix(v[k - 1], v[k], (x - p[k - 1]) / (p[k] - p[k - 1])); break; }
                }
            }
            let nv = normalize(g.eye.xyz - i.w);
            let pr = probe_irr(i.w, nv);
            let light = select(ambient_sh(), pr.rgb, pr.w >= 0.0)
                + effect_light_sums(i.w, nv, nv, vec3<f32>(0.04), 1.0, 1.0, false).d;
            return vec4<f32>(i.c.rgb * pow(gb / 255.0, 2.2) * (light + 0.5) * a, a);
        }
        return vec4<f32>(i.c.rgb * pow(la.x, 2.2) * a, a);
    }
    if (i.c.a > 14.95) {
        // A water splash (effects::explode_splash): water_burst's frame i.dark from its 6 x 6
        // atlas (luma, alpha); its rgb through the lookup (luma(srgb(rgb * a)) through grey
        // stops 106 @ 0.346, 128 @ 0.452, 145 @ 0.801, 180 @ 0.842, 236 @ 0.972, taken as
        // sRGB); alpha blended premultiplied, depth feathered over 0..30.
        if (max(abs(i.q.x), abs(i.q.y)) > 1.0) { discard; }
        let f = i.dark;
        let cell = vec2<f32>(f - floor(f / 6.0) * 6.0, floor(f / 6.0));
        let la = textureSampleLevel(splash_t, sky_s, (cell + i.q * vec2<f32>(0.5, -0.5) + 0.5) / 6.0, 0.0).rg;
        let x = pow(pow(la.x, 2.2) * la.y, 1.0 / 2.2);
        var p = array<f32, 5>(0.346253, 0.452196, 0.801034, 0.842377, 0.971576);
        var v = array<f32, 5>(106.0, 128.0, 145.0, 180.0, 236.0);
        var gb = 0.0;
        if (x >= p[4]) { gb = v[4]; } else if (x > p[0]) {
            for (var k = 1; k < 5; k++) {
                if (x <= p[k]) { gb = mix(v[k - 1], v[k], (x - p[k - 1]) / (p[k] - p[k - 1])); break; }
            }
        }
        let gl = pow(gb / 255.0, 2.2);
        let a = la.y * (i.c.a - 15.0) / 0.9 * saturate(sprite_depth_gap(i) / 30.0);
        return vec4<f32>(i.c.rgb * gl * a, a);
    }
    if (i.c.a > 12.95) {
        // The cast spiral's ropes (effects::cast_spiral), U across (0 at the bottom), V along
        // from axis.w's packing: floor / 10 the V (hundredths), its last digit the voronoi's
        // blend (ninths), the fraction the alpha reference. Alpha blended, premultiplied.
        let n = floor(i.dark);
        let rf = i.dark - n;
        let bl = (n - floor(n / 10.0) * 10.0) / 9.0;
        let v0 = floor(n / 10.0) / 100.0;
        let u = i.q.y * 0.5 + 0.5;
        let s = i.q.x * 0.5 + 0.5;
        if (i.c.a > 13.95) {
            // drifter_tracer_thin_beam's alpha (V over 200 at scale 2: 0.0052 a step).
            let v = v0 + s * 0.0052083;
            let a = textureSampleLevel(thin_t, sky_s, vec2<f32>(u, v), 0.0).r * (i.c.a - 14.0) / 0.9;
            return vec4<f32>(i.c.rgb * a, a);
        }
        // beam_jagged_03 (V over 150: 0.0139 a step) times the voronoi's luma (V scale 0.2)
        // blended in, multiplying rgb and alpha; its rgb through the lookup (black, white at
        // 0.072 of luma(srgb(rgb * a))); alpha kept above the reference (softness 0).
        // shortcut: the textures' sRGB-ness not traced (rgb taken as sRGB).
        let v = v0 + s * 0.0138889;
        let j = textureSampleLevel(jag_t, sky_s, vec2<f32>(u, v), 0.0).rg;
        let vo = textureSampleLevel(vor_t, sky_s, vec2<f32>(u, (v - 0.5) / 0.2 + 0.5), 0.0).r;
        let m = mix(1.0, vo, bl);
        let a = j.y * m;
        let lin = pow(j.x * m, 2.2) * a;
        let g = saturate(pow(lin, 1.0 / 2.2) / 0.072355);
        let k = select(0.0, a, a > rf) * (i.c.a - 13.0) / 0.9;
        return vec4<f32>(i.c.rgb * g * k, k);
    }
    if (i.c.a > 11.95) {
        // A water streak (C_OP_RenderTrails), alpha blended premultiplied (alpha (a - 12) / 0.9,
        // rgb premultiplied): pyroclastic's alpha times noise_voronoi_alpha's (UV scale 3 by
        // 1.5), kept where above the alpha reference (fract(i.dark)) as its mean over the
        // frames, by reference (rows 0, 0.1 .. 1) and by the distance in from the nearer edge
        // (columns, eighths of the way to the middle).
        // shortcut: the textures as that mean, so the shards' hard edges come out soft.
        var t = array<f32, 88>(
        0, 0.006, 0.067, 0.245, 0.461, 0.569, 0.551, 0.651,
        0, 0.005, 0.062, 0.239, 0.46, 0.569, 0.551, 0.649,
        0, 0.004, 0.053, 0.224, 0.452, 0.564, 0.55, 0.645,
        0, 0.002, 0.041, 0.195, 0.427, 0.555, 0.545, 0.629,
        0, 0.001, 0.028, 0.15, 0.368, 0.522, 0.514, 0.608,
        0, 0, 0.016, 0.097, 0.27, 0.461, 0.395, 0.588,
        0, 0, 0.005, 0.045, 0.175, 0.328, 0.258, 0.536,
        0, 0, 0.001, 0.014, 0.08, 0.163, 0.103, 0.443,
        0, 0, 0, 0.002, 0.018, 0.028, 0.016, 0.27,
        0, 0, 0, 0, 0.004, 0.01, 0, 0.044,
        0, 0, 0, 0, 0, 0, 0, 0);
        let d = 1.0 - max(abs(i.q.x), abs(i.q.y));
        let rf = clamp(fract(i.dark) * 10.0, 0.0, 9.999);
        let dc = clamp(d * 8.0 - 0.5, 0.0, 6.999);
        let r0 = i32(rf);
        let c0 = i32(dc);
        let fr = rf - f32(r0);
        let fc = dc - f32(c0);
        let k = mix(mix(t[r0 * 8 + c0], t[r0 * 8 + c0 + 1], fc),
            mix(t[r0 * 8 + 8 + c0], t[r0 * 8 + 9 + c0], fc), fr);
        return vec4<f32>(i.c.rgb * k, (i.c.a - 12.0) / 0.9 * k);
    }
    if (i.c.a > 10.95) {
        // A glow: glow04's alpha by radius (its mean ring alpha, fitted within 0.034: 0.98 out
        // to 0.14 of the radius, down to 0 at 0.76), its rgb taken as 1, alpha blended.
        let k = 0.98 * (1.0 - smoothstep(0.14, 0.76, length(i.q)));
        return vec4<f32>(i.c.rgb * k, k);
    }
    if (i.c.a > 9.95) {
        // A dark disc: glow_large_medium's alpha (1 out to 0.745 of the radius, then a tail
        // fitted to it: 0.52 at 0.8, 0.16 at 0.9), alpha blended.
        let r = length(i.q);
        let k = exp(-max(r - 0.745, 0.0) * 12.0) * (1.0 - smoothstep(0.95, 1.0, r));
        return vec4<f32>(i.c.rgb * k, k);
    }
    if (i.c.a > 8.95) {
        // The nibble icon (SPRITECARD_TEXTURE_CHANNEL_MIX_GALPHA): rgb its green, alpha its
        // alpha, alpha blended premultiplied.
        // shortcut: its UV distortion layer (noise_flow_warp_edges) left out.
        if (max(abs(i.q.x), abs(i.q.y)) > 1.0) { discard; }
        let ga = textureSampleLevel(mark_t, sky_s, i.q * vec2<f32>(0.5, -0.5) + 0.5, 0.0).rg;
        return vec4<f32>(i.c.rgb * ga.x * ga.y, ga.y);
    }
    if (i.c.a > 7.95) {
        // A lit smoke puff (spritecard: rgb * (light * diffuse 1 + self-illum 0.1), alpha
        // blended, premultiplied; alpha (a - 8) / 0.9), its rgb smoke_soft through its 1D
        // colour lookup (rgb * alpha in sRGB through stepped greys, taken as sRGB).
        // Lit as its VS does, facing the camera: the light probes (the view's ambient SH where
        // none cover) plus the effects' lights.
        // shortcut: no env map or specular terms; smoke_soft as its six sequences' mean alpha
        // by radius (0.65 at the centre, 0.23 at half, 0.02 at 0.8), the lookup's rgb as its
        // alpha-weighted mean over the sequences, 0.53; the UV distortion left out.
        let r = length(i.q);
        if (r > 1.0) { discard; }
        // Its texture at UV scale i.dark (axis.w, 0 taken as 1) spreads the profile out.
        let sc = select(1.0, i.dark, i.dark > 0.0);
        var k = (i.c.a - 8.0) / 0.9 * 0.65 * exp(-r * r / (0.24 * sc * sc));
        if (i.feather_distance > 0.0) {
            k *= saturate(sprite_depth_gap(i) / i.feather_distance);
        }
        let nv = normalize(g.eye.xyz - i.w);
        let pr = probe_irr(i.w, nv);
        let light = select(ambient_sh(), pr.rgb, pr.w >= 0.0)
            + effect_light_sums(i.w, nv, nv, vec3<f32>(0.04), 1.0, 1.0, false).d;
        return vec4<f32>(i.c.rgb * (light + 0.1) * 0.53 * k, k);
    }
    if (i.c.a > 6.5) {
        // The rat swarm ring's ropes, alpha blended (premultiplied; alpha (a - 7) / 0.9): across
        // them their gradient (black at 0.067, white over 0.349..0.651, black at 0.946) times
        // beam_generic_7's alpha.
        let u = i.q.y * 0.5 + 0.5;
        let k = saturate((u - 0.067) / 0.282) * saturate((0.946 - u) / 0.295)
            * smoothstep(0.0, 1.0, 1.0 - abs(2.0 * u - 1.0));
        return vec4<f32>(i.c.rgb * k, (i.c.a - 7.0) / 0.9 * k);
    }
    if (i.c.a > 5.5) {
        // A rope strip: across it the ropes' gradient (black, white over 0.25..0.78, black) in
        // colour times beam_generic_7's alpha (0 at the edges, 1 in the middle), U (0 on the
        // screen's left) scaled by 0.75 and clamped.
        // shortcut: fitted to the plate. spritecard's VS (decompiled) applies the scale about
        // 0.5, (u - 0.5) / scale + 0.5 (scale or 1 / scale from the CPU not traced), which
        // reads darker (banner 0.196 -> 0.250) without the rest: the default lighting
        // (m_flDiffuseAmount 1: rgb * (light + self-illum)) and noise_flow_warp's distortion
        // (uv -= (srgb(d.rg) - 0.5) * 2 * m_flDistortion * 0.125 * d.a). Draw those, then use it.
        // shortcut: beam_generic_7's alpha taken as smoothstep(1 - |2u - 1|) (within 0.04).
        // The banner auras' rope layers (spritecard, decompiled), U scaled about the middle,
        // (u - 0.5) / 0.75 + 0.5, clamped. 1 the beam: beam_generic_7 (rgb white, alpha its
        // profile); 2 the rays: that texture replaced by its gradient (black, white over
        // 0.25..0.78, black; alpha 1), times noise_gaussian. Then a 1D colour lookup (the
        // previous rgb * alpha to sRGB as the coordinate; its stepped gradient taken as sRGB)
        // for rgb, noise_gaussian multiplied into rgb at 0.7 (its alpha is 1), added
        // premultiplied.
        // Depth feathered (PARTICLE_DEPTH_FEATHERING_ON_OPTIONAL, the PS decompiled): alpha
        // times saturate((the distance along the view ray to the scene behind - min 20) /
        // (max - min)), max 100 for the beam and 50 for the rays.
        // shortcut: noise_gaussian as its sRGB-decoded mean 0.149 (the vtex's format not
        // traced; 0.4 raw reads 3x too bright), so the 0.7 blend is * 0.405; the
        // noise_flow_warp distortion and the feathering filter term ((1 - alpha) * max *
        // filter, the filter not traced) left out.
        if (i.dark > 3.5) {
            // The banner cast's column (effects::cast_column): beam_generic_7 across (its alpha
            // as smoothstep(1 - |2u - 1|)) times its along gradient, V 1 at the particle (the
            // bottom): black at 1, white over 0.974..0.429, black at 0 (the top); times the tail's
            // alpha 0 (straight from the particle). Added.
            let u = i.q.y * 0.5 + 0.5;
            let s = i.q.x * 0.5 + 0.5;
            let v = 1.0 - s;
            let m = saturate(v / 0.428941) * saturate((1.0 - v) / 0.02584);
            let b = smoothstep(0.0, 1.0, 1.0 - abs(2.0 * u - 1.0));
            return vec4<f32>(i.c.rgb * b * m * (1.0 - s), 0.0);
        }
        let behind = sprite_depth_gap(i);
        if (i.dark > 2.5) {
            // The explosion's beam: noise_ethereal_tile (sRGB-decoded, n) times its gradient
            // across U (black, white over 0.204..0.809, black; unscaled), g, both
            // SPRITECARD_TEXTURE_CHANNEL_MIX_RGBA_RGBALPHA (the PS's channel switch, case 6: rgb
            // kept, alpha the rgb's Rec. 601 luminance), so rgb and alpha g n; the lookup's
            // coordinate srgb(rgb * alpha) = srgb((g n)^2); added premultiplied: lookup * g n.
            // Not feathered. Its mean over the texture by g in steps of 0.05 (the lookup is far
            // from straight, so the noise's mean in it reads 2.9x too dark at g 1).
            // shortcut: the noise as that mean, not its pattern.
            let u = i.q.y * 0.5 + 0.5;
            let gr = saturate(u / 0.204134) * saturate((1.0 - u) / 0.191214);
            var e = array<f32, 21>(0.0, 0.000018, 0.000251, 0.000754, 0.00135, 0.002047,
                0.002826, 0.003702, 0.004789, 0.00622, 0.008064, 0.01031, 0.013023, 0.016123,
                0.019594, 0.023498, 0.027816, 0.032478, 0.037483, 0.042804, 0.048429);
            let x = gr * 20.0;
            let k = min(u32(x), 19u);
            return vec4<f32>(i.c.rgb * mix(e[k], e[k + 1u], x - f32(k)), 0.0);
        }
        let fmax = select(100.0, 50.0, i.dark > 1.5);
        let feather = saturate((behind - 20.0) / (fmax - 20.0));
        let uc = clamp(i.q.y * 0.5 / 0.75 + 0.5, 0.0, 1.0);
        var a = 1.0;
        var p: f32;
        if (i.dark < 1.5) {
            // beam_generic_7 is white with a transverse alpha profile.
            // shortcut: use the middle row; column alpha varies by at most 3/255 over V.
            let width = f32(textureDimensions(aura_beam_t).x);
            if (width > 1.0) {
                let beam_u = clamp(1.0 - uc, 0.5 / width, 1.0 - 0.5 / width);
                a = textureSampleLevel(aura_beam_t, sky_s, vec2<f32>(beam_u, 0.5), 0.0).a;
            } else {
                a = smoothstep(0.0, 1.0, 1.0 - abs(2.0 * uc - 1.0));
            }
            p = a;
        } else {
            let u = clamp(uc, 0.5 / 64.0, 63.5 / 64.0);
            p = textureSampleLevel(aura_ramps, sky_s, vec2<f32>(u, 0.5 / 3.0), 0.0).r * 0.149;
        }
        let s = select(1.055 * pow(p, 1.0 / 2.4) - 0.055, 12.92 * p, p <= 0.0031308);
        let lookup = clamp(s, 0.5 / 64.0, 63.5 / 64.0);
        let row = select(2.5 / 3.0, 1.5 / 3.0, i.dark > 1.5);
        let g = textureSampleLevel(aura_ramps, sky_s, vec2<f32>(lookup, row), 0.0).r;
        // The auras' noise_gaussian at 0.7 (* 0.405).
        return vec4<f32>(i.c.rgb * g * 0.405 * a * feather, 0.0);
    }
    if (i.c.a > 4.5) {
        // A puddle: a disc with a wavy edge.
        let a = atan2(i.q.y, i.q.x);
        let edge = 0.86 + 0.08 * sin(5.0 * a) + 0.05 * sin(11.0 * a + 1.3);
        let k = i.dark * smoothstep(edge, edge - 0.06, length(i.q));
        return vec4<f32>(i.c.rgb * k, k);
    }
    if (i.c.a > 3.5) {
        // A card: a hard bright square inside a soft glow.
        let e = max(abs(i.q.x), abs(i.q.y));
        let k = select(pow(1.0 - e, 2.0) * 0.6, 1.0, e < 0.45);
        return vec4<f32>(i.c.rgb * k * select(0.35, 1.0, e < 0.45), 0.0);
    }
    if (i.c.a > 1.25 && i.c.a < 1.35) {
        let uv = vec2<f32>(i.q.y, -i.q.x) * (0.5 - 0.5 / 128.0) + 0.5;
        let cone = textureSampleLevel(shield_cone_t, sky_s, uv, 0.0);
        return vec4<f32>(i.c.rgb * cone.rgb * cone.a, 0.0);
    }
    if (i.c.a > 1.05 && i.c.a < 1.25) {
        // RenderTrails uses U across the strip and both materials flip V along it.
        let uv = i.q.yx * 0.5 + 0.5;
        var t: vec4<f32>;
        var dims: vec2<u32>;
        var mean: vec3<f32>;
        if (i.c.a < 1.15) {
            t = textureSampleLevel(sparks_t, sky_s, uv, 0.0);
            dims = textureDimensions(sparks_t);
            mean = vec3<f32>(0.17);
        } else {
            t = textureSampleLevel(spark_t, sky_s, uv, 0.0);
            dims = textureDimensions(spark_t);
            mean = vec3<f32>(0.088, 0.077, 0.063);
        }
        if (all(dims == vec2<u32>(1u))) {
            if (length(i.q) > 1.0) { discard; }
            let k = smoothstep(1.0, 0.0, abs(i.q.y)) * smoothstep(1.0, 0.6, abs(i.q.x));
            return vec4<f32>(i.c.rgb * mean * k / 0.4, 0.0);
        }
        return vec4<f32>(i.c.rgb * t.rgb * t.a, 0.0);
    }
    if (i.c.a > 0.125 && i.c.a < 0.375) {
        let dims = textureDimensions(yellowflare_t);
        if (dims.x == 1u && dims.y == 1u) {
            // Older asset exports may lack yellowflare. Keep their Gaussian approximation.
            let k = exp(-dot(i.q, i.q) / (2.0 * 0.16 * 0.16));
            return vec4<f32>(i.c.rgb * vec3<f32>(1.22, 0.95, 0.77) * k, 0.0);
        }
        let edge = 0.5 / vec2<f32>(dims);
        let uv = clamp(vec2<f32>(i.q.x, -i.q.y) * 0.5 + 0.5, edge, 1.0 - edge);
        let flare = textureSampleLevel(yellowflare_t, sky_s, uv, 0.0);
        return vec4<f32>(i.c.rgb * flare.rgb * flare.a, 0.0);
    }
    let r = length(i.q);
    if (r > 1.0) { discard; }
    if (i.c.a > 2.5) {
        let k = i.dark * smoothstep(1.0, 0.3, r);
        return vec4<f32>(0.0, 0.0, 0.0, k);
    }
    var k: f32;
    if (i.c.a > 1.5) {
        k = smoothstep(0.6, 0.9, r) * smoothstep(1.0, 0.92, r);
    } else if (i.c.a > 0.5) {
        k = smoothstep(1.0, 0.0, abs(i.q.y)) * smoothstep(1.0, 0.6, abs(i.q.x));
    } else {
        k = select(pow(1.0 - r, 2.0), exp(-r * r / (2.0 * i.dark * i.dark)), i.dark > 0.0);
    }
    return vec4<f32>(i.c.rgb * k, 0.0);
}

@fragment fn fs_tone(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    // citadel post_process.vfx: (x * 2^ExposureBias + bloom * strength)
    // * 2.8, clamped at the white point, then Hable.
    let w = vec3<f32>(g.curve1.z);
    let b = textureSampleLevel(bloom, bloom_s, p.xy / vec2<f32>(textureDimensions(hdr)), 0.0).rgb;
    if (g.vig.w > 4.5) { return vec4<f32>(textureLoad(hdr, vec2<i32>(p.xy), 0).rgb, 1.0); }
    let e = max(textureLoad(hdr, vec2<i32>(p.xy), 0).rgb, vec3<f32>(0.0)) * g.curve1.w;
    // The vignette (D_VIGNETTE): clear inside the radius (a superellipse norm of the offset from
    // the centre, -1..1 per axis), scaled by vig.x past radius + feather.
    let d = max(abs(p.xy / vec2<f32>(textureDimensions(hdr)) * 2.0 - 1.0), vec2<f32>(1e-6));
    let r0 = g.vig.y;
    let r1 = g.vig.y + g.vig.z;
    let q0 = pow(r0 * d, vec2<f32>(g.vig2.x));
    let q1 = pow(r1 * d, vec2<f32>(g.vig2.x));
    let clear = 1.0 - smoothstep(r0 * r0 * pow(q0.x + q0.y, -1.0 / g.vig2.x),
                                 r1 * r1 * pow(q1.x + q1.y, -1.0 / g.vig2.x), 1.0);
    let x = min((e + b * BLOOM_STRENGTH) * mix(g.vig.x, 1.0, clear) * 2.8, w);
    return vec4<f32>(clamp(hable(x) / hable(w), vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

// citadel bloom_downsample.vfx (D_DOWNSAMPLE_MODE): four taps, 4x down, each kept by how far its
// luminance is over the threshold, a surface's bloom amount b (the alpha) standing in for it as
// 20b, its colour scaled by 20b; then a pyramid of 2x box downsamples summed back up with the
// vpost's blur weights (m_flBlurWeight, one per level).
// gaussian_bloom_blur.vfx filters each weighted level in two separable passes before combining.
const BLOOM: &str = r#"
@group(0) @binding(0) var a: texture_2d<f32>;
@group(0) @binding(1) var b: texture_2d<f32>;
@group(0) @binding(2) var s: sampler;
@group(0) @binding(3) var<uniform> k: vec4<f32>;  // x: this level's weight
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn bright(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let d = vec2<f32>(textureDimensions(a));
    let uv = p.xy * 4.0 / d;
    var c = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let o = vec2<f32>(select(-1.0, 1.0, i >= 2), select(-1.0, 1.0, i == 1 || i == 2));
        let t = textureLoad(a, vec2<i32>(clamp(uv * d + o, vec2<f32>(0.0), d - 1.0)), 0);
        let lin = max(textureSampleLevel(a, s, uv + o / d, 0.0).rgb, vec3<f32>(0.0));
        let x = lin * select(1.0, t.a * 20.0, t.a > 0.0);
        let l = select(dot(x, vec3<f32>(0.3, 0.59, 0.11)), t.a * 20.0, t.a > 0.0);
        c += x * clamp((l - BLOOM_THRESHOLD) / BLOOM_WIDTH, 0.0, 1.0);
    }
    return vec4<f32>(c * 0.25, 1.0);
}
@fragment fn down(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return textureSampleLevel(a, s, p.xy * 2.0 / vec2<f32>(textureDimensions(a)), 0.0);
}
fn gaussian(p: vec2<f32>, axis: vec2<f32>) -> vec4<f32> {
    // gaussian_bloom_blur.vfx, D_BLUR_PASS 1 and 2. Bilinear taps combine adjacent texels.
    let offsets = array<f32, 4>(-2.196197, -0.43006313, 1.0, 2.196197);
    let weights = array<f32, 4>(0.121597, 0.529213, 0.227595, 0.121597);
    let dims = vec2<f32>(textureDimensions(a));
    var rgb = vec3<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        let at = min(p + axis * offsets[i], dims - 0.5);
        // The source sampler's transparent black border attenuates the first bilinear texel.
        let edge = saturate(at + 0.5);
        rgb += textureSampleLevel(a, s, at / dims, 0.0).rgb * (weights[i] * edge.x * edge.y);
    }
    return vec4<f32>(rgb, 1.0);
}
@fragment fn blur_x(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return gaussian(p.xy, vec2<f32>(1.0, 0.0));
}
@fragment fn blur_y(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return gaussian(p.xy, vec2<f32>(0.0, 1.0));
}
@fragment fn up(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = p.xy / vec2<f32>(textureDimensions(a));
    let t = 0.5 / vec2<f32>(textureDimensions(b));
    let coarse = textureSampleLevel(b, s, uv + vec2<f32>(-t.x, -t.y), 0.0)
        + textureSampleLevel(b, s, uv + vec2<f32>(t.x, -t.y), 0.0)
        + textureSampleLevel(b, s, uv + vec2<f32>(-t.x, t.y), 0.0)
        + textureSampleLevel(b, s, uv + vec2<f32>(t.x, t.y), 0.0);
    return textureLoad(a, vec2<i32>(p.xy), 0) * k.x + coarse * 0.25;
}
@fragment fn top(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(a, vec2<i32>(p.xy), 0) * k.x;
}
"#;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

fn gpu() -> Result<Gpu, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .map_err(|e| format!("no GPU: {e}"))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("s2fm render"),
        required_features: wgpu::Features::TEXTURE_COMPRESSION_BC,
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .map_err(|e| format!("no GPU device: {e}"))?;
    Ok(Gpu { device, queue })
}

/// Bytes of one vertex on the GPU (`pack`).
const PACKED: usize = 64;

/// Vertices (STRIDE floats each: position, normal, tangent, uv, colour, lightmap uv, probe
/// light, uv1, layer 3 weight, which rides in the normal's w) as the GPU reads them, about two thirds of the size: normal and tangent as
/// snorm16, colour as unorm8, probe light as f16; positions and uvs stay f32.
fn pack(verts: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(verts.len() / STRIDE * PACKED);
    for v in verts.chunks(STRIDE) {
        let f32s =
            |out: &mut Vec<u8>, a: &[f32]| a.iter().for_each(|x| out.extend(x.to_le_bytes()));
        let snorm = |out: &mut Vec<u8>, a: [f32; 4]| {
            a.iter().for_each(|x| {
                out.extend(((x.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())
            })
        };
        f32s(&mut out, &v[0..3]);
        snorm(&mut out, [v[3], v[4], v[5], v[23]]);
        snorm(&mut out, [v[6], v[7], v[8], v[9]]);
        f32s(&mut out, &v[10..12]);
        out.extend(
            v[12..16]
                .iter()
                .map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8),
        );
        f32s(&mut out, &v[16..18]);
        for x in [v[18], v[19], v[20], 0.0] {
            out.extend(half::f16::from_f32(x).to_le_bytes());
        }
        f32s(&mut out, &v[21..23]);
    }
    out
}

fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: only called with f32, u32 and [f32; N] slices: no padding, every byte initialized,
    // and u8 has no alignment requirement; the slice borrows `v` for its lifetime.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

/// Uploads one decoded image (or a 1x1 fallback colour) with its mips.
fn texture(gpu: &Gpu, mips: Option<&Mips>, srgb: bool, fallback: [u8; 4]) -> wgpu::TextureView {
    let one = vec![(1, 1, fallback.to_vec())];
    let mips = mips.unwrap_or(&one);
    let (w, h, _) = mips[0];
    let bc = is_bc(mips);
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: match (bc, srgb) {
            (true, true) => wgpu::TextureFormat::Bc3RgbaUnormSrgb,
            (true, false) => wgpu::TextureFormat::Bc3RgbaUnorm,
            (false, true) => wgpu::TextureFormat::Rgba8UnormSrgb,
            (false, false) => wgpu::TextureFormat::Rgba8Unorm,
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (level, (mw, mh, data)) in mips.iter().enumerate() {
        // BC rows are 4 texels high, 16 bytes per 4 wide; small mips copy whole blocks.
        let (bw, bh) = if bc {
            (mw.div_ceil(4) * 4, mh.div_ceil(4) * 4)
        } else {
            (*mw, *mh)
        };
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(if bc { bw * 4 } else { mw * 4 }),
                rows_per_image: Some(if bc { bh / 4 } else { *mh }),
            },
            wgpu::Extent3d {
                width: bw,
                height: bh,
                depth_or_array_layers: 1,
            },
        );
    }
    // Hand the staging copy to the GPU now; queued, every texture would be held twice in memory.
    gpu.queue.submit([]);
    tex.create_view(&Default::default())
}

fn target(
    gpu: &Gpu,
    w: u32,
    h: u32,
    samples: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const LDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const AO: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

/// Renders every frame of the session's shot to `<out>/test%04d.jpeg`. Returns the summary line.
pub fn render(doc: &Doc, out: &Path, assets: &Path) -> Result<String, String> {
    // S2FM_FRAMES=6,990: draw only these frames (for comparing against SFM plates).
    let only: Option<Vec<usize>> = std::env::var("S2FM_FRAMES")
        .ok()
        .map(|v| v.split(',').filter_map(|k| k.trim().parse().ok()).collect());
    render_scene(doc, out, assets, None, only.as_deref())
}

/// A viewport supplies the playhead (shot seconds) and optionally a work camera.
/// Returning None releases all scene resources. Pixels are the tone-mapped sRGB output.
pub trait Preview {
    fn progress(&mut self, _stage: &'static str) {}
    fn cancelled(&self) -> bool {false}
    fn next_view(&mut self) -> Option<(f64, Option<Cam>)>;
    fn present(&mut self, camera: Cam, width: u32, height: u32, pixels: Vec<u8>);
}

pub fn preview(doc: &Doc, assets: &Path, viewport: &mut dyn Preview) -> Result<(), String> {
    render_scene(doc, Path::new(""), assets, Some(viewport), None).map(|_| ())
}

pub fn export(doc: &Doc, out: &Path, assets: &Path) -> Result<String, String> {
    render_scene(doc, out, assets, None, None)
}

fn render_scene(doc: &Doc, out: &Path, assets: &Path, mut viewport: Option<&mut dyn Preview>, only: Option<&[usize]>) -> Result<String, String> {
    let clock = Instant::now();
    let tm = timeline::timing(doc)?;
    let ch = Channels::new(doc);
    let debug = match std::env::var("S2FM_DEBUG").as_deref() {
        Ok("paths") => 1.0f32,
        Ok("light") => 2.0,
        Ok("irr") => 3.0,
        Ok("ao") => 4.0,
        Ok("mat") => 5.0,
        _ => 0.0,
    };
    let (w, h) = (tm.width.max(16), tm.height.max(16));
    let name = tm
        .map
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim_end_matches(".vmap");
    // The full-map export when there is one (only what the camera sees is read), else the
    // smaller exports the editor uses.
    let full = assets
        .join("deadlock/maps")
        .join(name)
        .join(format!("{name}.gltf"));
    let files = if full.exists() {
        vec![full]
    } else {
        gltf::files_for(assets, &tm.map)
    };
    if files.is_empty() {
        return Err(format!(
            "no glTF export of {} under {}",
            tm.map,
            assets.display()
        ));
    }
    let look = look(&assets.join("deadlock/maps").join(name).join("lights.json"));

    let frusta = (0..tm.count)
        .map(|k| {
            let cam = timeline::camera(doc, &ch, tm.start + k as f64 / tm.fps)?;
            // Pixels per unit of size over distance.
            let px = w as f64 / 2.0 / (cam.hfov.to_radians() / 2.0).tan();
            let eye = cam.position.map(|x| x as f32);
            Ok((
                frustum(&clip_rows(&cam, w as f64 / h as f64)),
                eye,
                px as f32,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    // Tool and sky-shell geometry the game does not draw (as tools/deadlock/skyline.py skips),
    // and the lanes' funnel clouds, which wrap the whole map.
    const SKIP: [&str; 5] = [
        "mt_cosmic_veil",
        "mt_black",
        "skybox",
        "physics",
        "sky_funnelcloud",
    ];
    let interactive = viewport.is_some();
    let keep = |node: &str, lo: [f32; 3], hi: [f32; 3]| {
        if SKIP.iter().any(|s| node.contains(s)) {
            return None;
        }
        let size = frusta
            .iter()
            .filter(|(f, _, _)| interactive || sees(f, lo, hi))
            .map(|(_, eye, px)| pixels(*eye, *px, lo, hi))
            .fold(0.0, f32::max);
        (size >= MIN_PIXELS).then_some(size)
    };
    if let Some(v) = viewport.as_deref_mut() { v.progress("Reading map geometry..."); }
    let mut mats = Vec::new();
    let mut meshes = files
        .iter()
        .map(|f| load_file(f, &mut mats, &keep))
        .collect::<Result<Vec<_>, _>>()?;
    windows(&mut mats, &assets.join("deadlock/maps").join(name));
    // Skinned props in the map export are drawn in their rest pose.
    meshes.iter_mut().for_each(|m| m.skin.clear());
    let map_meshes = meshes.len();
    // Animated models, skinned in the vertex shader: each vertex keeps its actor in the probe
    // slot and its joints offset into one array of every actor's joints.
    let (actors, mut notes) = crate::actors::find(doc, assets);
    let (systems, skipped) = crate::effects::find(doc);
    for (file, n) in &skipped {
        notes.push(format!("{file} x{n} not drawn (no simple look for it)"));
    }
    let mut joint_count = 0;
    for (a, act) in actors.iter().enumerate() {
        let show =
            |n: &str, _: [f32; 3], _: [f32; 3]| act.visible.contains(n).then_some(MAX_TEX as f32);
        let mut m = load_file(&act.glb, &mut mats, &show)?;
        if m.skin.len() / 8 != m.verts.len() / STRIDE {
            return Err(format!("{}: a mesh without a skin", act.glb.display()));
        }
        for v in m.verts.chunks_mut(STRIDE) {
            // No lightmap: a second UV set in 0..1 is not one.
            v[16..19].copy_from_slice(&[-1.0, -1.0, a as f32]);
        }
        for sk in m.skin.chunks_mut(8) {
            sk[..4].iter_mut().for_each(|j| *j += joint_count as f32);
        }
        joint_count += act.joint_count();
        meshes.push(m);
    }
    // The rat swarm debuff's rats (effects::swarm_rats): RATS copies of the rat, skinned like
    // the actors after them, each posed every frame from its clip (folded away when unused).
    let rig = if systems.iter().any(|s| {
        s.kind == crate::effects::Kind::Swarm || s.file.ends_with("ratking_nibble_projectile.vpcf")
    }) {
        let glb = assets.join("deadlock-models/models/heroes_wip/ratking/ratking_minion.glb");
        match crate::actors::Rig::load(&glb, &crate::effects::RAT_CLIPS) {
            Ok(r) => Some(r),
            Err(e) => {
                notes.push(format!("rats not drawn: {e}"));
                None
            }
        }
    } else {
        None
    };
    let rat_slots = if rig.is_some() { RATS } else { 0 };
    if let Some(rig) = &rig {
        let show = |_: &str, _: [f32; 3], _: [f32; 3]| Some(MAX_TEX as f32);
        let base = load_file(&rig.glb, &mut mats, &show)?;
        for slot in 0..RATS {
            let mut m = base.clone();
            for v in m.verts.chunks_mut(STRIDE) {
                v[16..19].copy_from_slice(&[-1.0, -1.0, (actors.len() + slot) as f32]);
            }
            for sk in m.skin.chunks_mut(8) {
                sk[..4].iter_mut().for_each(|j| *j += joint_count as f32);
            }
            joint_count += rig.joint_count();
            meshes.push(m);
        }
    }
    let scrap_systems: Vec<_> = systems.iter().filter(|s| s.has_scrap()).collect();
    let shield_systems: Vec<_> = systems.iter().filter(|s| s.kind == crate::effects::Kind::ShieldEnd).collect();
    let mut rigid_groups = Vec::new();
    let mut scrap_cards = true;
    if !scrap_systems.is_empty() {
        match load_scrap(assets, &mut mats) {
            Ok(mesh) => {
                let frames = (0..tm.count).map(|k| {
                    let t = tm.start + k as f64 / tm.fps;
                    let mut pieces = Vec::new();
                    for sys in &scrap_systems { sys.scrap_models(doc, &ch, t, &mut pieces); }
                    pieces
                }).collect::<Vec<_>>();
                scrap_cards = false;
                rigid_groups.push((mesh, frames));
            }
            Err(e) => notes.push(format!("scrap using sprite fallback: {e}")),
        }
    }
    if !shield_systems.is_empty() {
        let mut by_group = std::collections::BTreeMap::new();
        for k in 0..tm.count {
            let t = tm.start + k as f64 / tm.fps;
            for sys in &shield_systems {
                sys.broken_shields(doc, &ch, t, |group, piece| {
                    by_group.entry(group).or_insert_with(|| vec![Vec::new(); tm.count])[k].push(piece);
                });
            }
        }
        let path = assets.join("deadlock-models/models/heroes_wip/ratking/ratking_armor.glb");
        for (group, frames) in by_group {
            let letter = char::from(b'a' + group);
            let node = format!("ratking_armor.rattyguard_{letter}_model");
            match load_file(&path, &mut mats, &|name, _, _| (name == node).then_some(MAX_TEX as f32)) {
                Ok(mesh) if !mesh.draws.is_empty() => rigid_groups.push((mesh, frames)),
                Ok(_) => notes.push(format!("shield body group missing: {node}")),
                Err(e) => notes.push(format!("shield body group {node}: {e}")),
            }
        }
    }
    // Each slot has one mesh and one rigid joint. The same slot index supplies
    // its frame pose and probe position, even when different groups overlap.
    let mut rigid_slots = Vec::new();
    for (base, frames) in rigid_groups {
        let count = frames.iter().map(Vec::len).max().unwrap_or(0);
        for slot in 0..count {
            let mut m = base.clone();
            m.skin.clear();
            for v in m.verts.chunks_mut(STRIDE) {
                v[16..19].copy_from_slice(&[-1.0, -1.0, (actors.len() + rat_slots + rigid_slots.len()) as f32]);
                m.skin.extend([joint_count as f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
            }
            joint_count += 1;
            meshes.push(m);
            rigid_slots.push(frames.iter().map(|pieces| pieces.get(slot).copied()).collect::<Vec<_>>());
        }
    }
    let posed = actors.len() + rat_slots + rigid_slots.len();
    let rats: Vec<Vec<crate::effects::Rat>> = (0..tm.count)
        .map(|k| {
            let t = tm.start + k as f64 / tm.fps;
            let mut v = Vec::new();
            if rig.is_some() {
                systems.iter().for_each(|s| s.rats(doc, &ch, t, &mut v));
            }
            v.truncate(RATS);
            v
        })
        .collect();
    // Each image no larger than the most screen its surfaces ever cover (between 256 and
    // MAX_TEX), so far-off materials do not fill GPU memory.
    let mut caps = HashMap::new();
    for d in meshes.iter().flat_map(|m| &m.draws) {
        let cap = (d.4.min(MAX_TEX as f32) as u32)
            .next_power_of_two()
            .clamp(256, MAX_TEX);
        for (slot, path) in mats[d.0].images.iter().enumerate() {
            let Some(p) = path else { continue };
            let (size, compress) = caps.entry(p.clone()).or_insert((0u32, true));
            *size = (*size).max(cap);
            // BC3's 5:6:5 colour endpoints quantize the subtle slopes in layer normals.
            let layer_base_normal = slot == 1 && mats[d.0].params[14 + 7][3] > 0.0;
            *compress &= !layer_base_normal && !matches!(slot, 9 | 10);
        }
    }
    let paths: Vec<_> = caps.into_iter().collect();
    if viewport.as_ref().is_some_and(|v| v.cancelled()) { return Ok(String::new()); }
    if let Some(v) = viewport.as_deref_mut() { v.progress("Decoding materials and textures..."); }
    let images = decode_all(&paths);
    // The atlas area this export's surfaces use, so the 8192^2 lightmap need not all be uploaded.
    let mut rect = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for v in meshes.iter().flat_map(|m| m.verts.chunks(STRIDE)) {
        if v[16] >= 0.0 {
            rect = [
                rect[0].min(v[16]),
                rect[1].min(v[17]),
                rect[2].max(v[16]),
                rect[3].max(v[17]),
            ];
        }
    }
    let baked = if rect[0] <= rect[2] {
        let dir = assets.join("deadlock/maps").join(name).join("lightmaps");
        Some(lightmaps(&dir, rect)?)
    } else {
        None
    };
    // Each actor's probe light, every frame, a little above its feet (the rats' a little over
    // their middle).
    let chr = &ch;
    let points: Vec<[f64; 3]> = (0..tm.count)
        .flat_map(|k| {
            let t = tm.start + k as f64 / tm.fps;
            let rats = &rats[k];

            actors
                .iter()
                .map(move |a| {
                    let o = a.origin(doc, chr, t);
                    [o[0], o[1], o[2] + 40.0]
                })
                .chain((0..rat_slots).map(move |s| {
                    rats.get(s).map_or([0.0; 3], |r| {
                        [r.pos[0] as f64, r.pos[1] as f64, r.pos[2] as f64 + 5.0]
                    })
                }))
                .chain(rigid_slots.iter().map(move |frames| {
                    frames[k].as_ref().map_or([0.0; 3], |p| p.pos.map(f64::from))
                }))
        })
        .collect();
    if let Some(v) = viewport.as_deref_mut() { v.progress("Preparing scene lighting..."); }
    let (cubes, (probe_table, probe_data)) = probe_light(
        &mut meshes[..map_meshes],
        &assets.join("deadlock/maps").join(name),
        &points,
    )?;
    let map_dir = assets.join("deadlock/maps").join(name);
    let env = crate::cubemaps::load(&map_dir.join("cubemaps/env_cubemap_array.vtex_c")).ok();
    let mut env_table = match (
        &env,
        std::fs::read_to_string(map_dir.join("default_ents.vents")),
    ) {
        (Some(c), Ok(t)) => crate::cubemaps::table(&t, c),
        _ => Vec::new(),
    };
    if env_table.is_empty() {
        // One map holding nothing (mins > maxs).
        env_table = vec![0.0; crate::cubemaps::STRIDE];
        env_table[4..7].copy_from_slice(&[1.0; 3]);
        env_table[8..11].copy_from_slice(&[-1.0; 3]);
    }
    if viewport.as_ref().is_some_and(|v| v.cancelled()) { return Ok(String::new()); }

    if let Some(v) = viewport.as_deref_mut() { v.progress("Uploading scene to the GPU..."); }
    let gpu = gpu()?;
    let d = &gpu.device;
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("s2fm"),
        source: wgpu::ShaderSource::Wgsl(
            SHADER
                .replace("BLOOM_STRENGTH", &format!("{:?}", look.bloom[0]))
                .into(),
        ),
    });
    let bloom_module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("bloom"),
        source: wgpu::ShaderSource::Wgsl(
            BLOOM
                .replace("BLOOM_THRESHOLD", &format!("{:?}", look.bloom[1]))
                // m_flBloomThresholdWidth, not in lights.json
                .replace("BLOOM_WIDTH", "0.999")
                .into(),
        ),
    });
    let uniform = |binding, vis| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let tex_entry = |binding, filterable| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
    let storage = |binding, visibility| wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let glayout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            uniform(0, vf),
            tex_entry(2, true),
            tex_entry(3, true),
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            storage(7, wgpu::ShaderStages::VERTEX),
            storage(8, vf),
            storage(20, wgpu::ShaderStages::FRAGMENT),
            storage(21, wgpu::ShaderStages::FRAGMENT),
            storage(22, wgpu::ShaderStages::FRAGMENT),
            tex_entry(24, true),
            tex_entry(25, true),
            tex_entry(26, true),
            tex_entry(27, true),
            tex_entry(28, true),
            tex_entry(29, true),
            tex_entry(30, true),
            tex_entry(31, true),
            tex_entry(32, true),
            tex_entry(33, true),
            tex_entry(34, true),
            tex_entry(35, true),
            tex_entry(36, true),
            tex_entry(37, true),
            storage(38, wgpu::ShaderStages::FRAGMENT),
            tex_entry(39, true),
            tex_entry(40, true),
            tex_entry(41, true),
            tex_entry(42, true),
            tex_entry(43, true),
            tex_entry(44, true),
            tex_entry(45, true),
            tex_entry(46, true),
            tex_entry(47, true),
            tex_entry(48, true),
            tex_entry(49, true),
            tex_entry(50, true),
            tex_entry(51, true),
            wgpu::BindGroupLayoutEntry {
                binding: 23,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::CubeArray,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 9,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            tex_entry(10, true),
            wgpu::BindGroupLayoutEntry {
                binding: 11,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            tex_entry(12, false),
        ],
    });
    // The AO passes: the view, the scene depth and the previous AO.
    let ao_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            uniform(0, vf),
            wgpu::BindGroupLayoutEntry {
                binding: 9,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            tex_entry(13, false),
        ],
    });
    // The depth pre-pass binds only what the vertex shaders read.
    let pre_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            uniform(0, vf),
            storage(7, wgpu::ShaderStages::VERTEX),
            storage(8, vf),
        ],
    });
    let tone_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            uniform(0, vf),
            tex_entry(1, false),
            tex_entry(5, true),
            wgpu::BindGroupLayoutEntry {
                binding: 6,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let bloom_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            tex_entry(0, true),
            tex_entry(1, true),
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            uniform(3, wgpu::ShaderStages::FRAGMENT),
        ],
    });
    let mlayout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            uniform(0, wgpu::ShaderStages::FRAGMENT),
            tex_entry(1, true),
            tex_entry(2, true),
            tex_entry(3, true),
            tex_entry(4, true),
            tex_entry(6, true),
            tex_entry(7, true),
            tex_entry(8, true),
            tex_entry(9, true),
            tex_entry(10, true),
            tex_entry(11, true),
            tex_entry(12, true),
            wgpu::BindGroupLayoutEntry {
                binding: 5,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let projection_slots: usize = systems.iter().map(|s| s.projection_slots(doc, &ch)).sum();
    let projection_buffer = d.create_buffer(&wgpu::BufferDescriptor {
        label: Some("grenade ground projections"),
        size: projection_slots.max(1) as u64 * 48,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let gbuf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16 * 4 * 12,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // Lightmap cut (or 1x1 stand-ins): irradiance as half floats, direction as RGBA8.
    let (lw, lh, ldc, ldir) = match &baked {
        Some((w, h, dc, dir)) => (*w, *h, bytes(dc).to_vec(), dir.clone()),
        None => (1, 1, vec![0; 8], vec![128; 4]),
    };
    let lm_tex = |format: wgpu::TextureFormat, data: &[u8]| {
        d.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: lw,
                    height: lh,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            Default::default(),
            data,
        )
        .create_view(&Default::default())
    };
    let lm_dc = lm_tex(wgpu::TextureFormat::Rgba16Float, &ldc);
    let lm_dir = lm_tex(wgpu::TextureFormat::Rgba8Unorm, &ldir);
    let lm_sampler = d.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    // The sky panorama with its mips (a black 1x1 without it).
    let sky_levels = match &look.sky_tex {
        Some(t) => sky_mips(&assets.join("deadlock/maps").join(name).join(t)).ok(),
        None => None,
    };
    let has_sky = sky_levels.is_some();
    let sky_levels = sky_levels.unwrap_or_else(|| vec![(1, 1, vec![0; 4])]);
    let sky_tex = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: sky_levels[0].0,
            height: sky_levels[0].1,
            depth_or_array_layers: 1,
        },
        mip_level_count: sky_levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (level, (lw, lh, texels)) in sky_levels.iter().enumerate() {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &sky_tex,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes(texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(lw * 8),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: *lw,
                height: *lh,
                depth_or_array_layers: 1,
            },
        );
    }
    let sky_view = sky_tex.create_view(&Default::default());
    let sky_sampler = d.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    });
    let lm_uniform = match &baked {
        Some(_) => {
            let ([x0, y0], _) = cut(rect, ATLAS as u32, ATLAS as u32);
            [
                x0 as f32 / ATLAS,
                y0 as f32 / ATLAS,
                ATLAS / lw as f32,
                ATLAS / lh as f32,
            ]
        }
        None => [0.0; 4],
    };
    let joints_buf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 64 * joint_count.max(1) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let storage_init = |data: &[u8]| {
        d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let probe_vols = storage_init(bytes(&probe_table));
    let env_maps = storage_init(bytes(&env_table));
    // The env cube array, every prefiltered mip (one black cube without it).
    let (env_size, env_mips, env_layers) = env
        .as_ref()
        .map_or((4, 1, 1), |c| (c.size, c.mips, c.layers));
    let env_tex = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: env_size,
            height: env_size,
            depth_or_array_layers: env_layers * 6,
        },
        mip_level_count: env_mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bc6hRgbUfloat,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for m in 0..env_mips {
        let w = (env_size >> m).max(4);
        let blocks = w / 4;
        let zero = vec![0u8; (blocks * blocks * 16 * 6) as usize];
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &env_tex,
                mip_level: m,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            env.as_ref().map_or(&zero[..], |c| &c.data[c.mip(m)]),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(blocks * 16),
                rows_per_image: Some(blocks),
            },
            wgpu::Extent3d {
                width: w,
                height: w,
                depth_or_array_layers: env_layers * 6,
            },
        );
    }
    drop(env);
    let lut = brdf_lut(&assets.join("deadlock/textures/dev/brdf_lut_z001.exr"));
    let brdf_tex = d.create_texture_with_data(
        &gpu.queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: BRDF_LUT,
                height: BRDF_LUT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        bytes(&lut),
    );
    let brdf_view = brdf_tex.create_view(&Default::default());
    // The effects' ground decal textures (grey; a 1x1 black stand-in when missing), and the
    // ooze's colour (sRGB) with its translucency in alpha.
    let ptex = |f: &str| image::open(assets.join("deadlock/particle-textures").join(f));
    let grey = |f: &str| {
        ptex(f)
            .map(|i| i.to_luma8())
            .unwrap_or_else(|_| image::GrayImage::new(1, 1))
    };
    let [oc, oa, or] = crate::effects::OOZE_TEXTURES;
    let ooze = match (ptex(oc).map(|i| i.to_rgb8()), grey(oa)) {
        (Ok(c), a) if a.dimensions() == c.dimensions() => {
            image::RgbaImage::from_fn(c.width(), c.height(), |x, y| {
                let p = c.get_pixel(x, y);
                image::Rgba([p[0], p[1], p[2], a.get_pixel(x, y)[0]])
            })
        }
        _ => image::RgbaImage::new(1, 1),
    };
    let tex2d = |w: u32, h: u32, format, data: &[u8]| {
        d.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            data,
        )
        .create_view(&Default::default())
    };
    let ooze_view = tex2d(
        ooze.width(),
        ooze.height(),
        wgpu::TextureFormat::Rgba8UnormSrgb,
        ooze.as_raw(),
    );
    let orough = grey(or);
    let ooze_rough_view = tex2d(
        orough.width(),
        orough.height(),
        wgpu::TextureFormat::R8Unorm,
        orough.as_raw(),
    );
    let (mw, mh, mark) = ptex(crate::effects::MARK_ICON)
        .map(|i| {
            let i = i.to_rgba8();
            let ga = i.pixels().flat_map(|p| [p[1], p[3]]).collect::<Vec<u8>>();
            (i.width(), i.height(), ga)
        })
        .unwrap_or_else(|_| (1, 1, vec![0, 0]));
    let mark_view = tex2d(mw, mh, wgpu::TextureFormat::Rg8Unorm, &mark);
    let [jf, vf, tf] = crate::effects::SPIRAL_TEXTURES;
    let (jw, jh, jag) = ptex(jf)
        .map(|i| {
            let i = i.to_rgba8();
            let la = i.pixels().flat_map(|p| {
                let l = (p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8;
                [l as u8, p[3]]
            });
            (i.width(), i.height(), la.collect::<Vec<u8>>())
        })
        .unwrap_or_else(|_| (1, 1, vec![0, 0]));
    let jag_view = tex2d(jw, jh, wgpu::TextureFormat::Rg8Unorm, &jag);
    let vor = grey(vf);
    let vor_view = tex2d(
        vor.width(),
        vor.height(),
        wgpu::TextureFormat::R8Unorm,
        vor.as_raw(),
    );
    let (tw, th, thin) = ptex(tf)
        .map(|i| {
            let i = i.to_rgba8();
            (
                i.width(),
                i.height(),
                i.pixels().map(|p| p[3]).collect::<Vec<u8>>(),
            )
        })
        .unwrap_or_else(|_| (1, 1, vec![0]));
    let thin_view = tex2d(tw, th, wgpu::TextureFormat::R8Unorm, &thin);
    // water_burst's frames, 64 x 64 each, in a 6 x 6 atlas.
    let mut splash = vec![0u8; 384 * 384 * 2];
    for f in 0..36usize {
        let Ok(i) = ptex(&crate::effects::SPLASH_FRAMES.replace("{}", &f.to_string())) else {
            continue;
        };
        let i =
            image::imageops::resize(&i.to_rgba8(), 64, 64, image::imageops::FilterType::Triangle);
        let (cx, cy) = (f % 6 * 64, f / 6 * 64);
        for (x, y, p) in i.enumerate_pixels() {
            let l = (p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8;
            let o = ((cy + y as usize) * 384 + cx + x as usize) * 2;
            splash[o] = l as u8;
            splash[o + 1] = p[3];
        }
    }
    let splash_view = tex2d(384, 384, wgpu::TextureFormat::Rg8Unorm, &splash);
    // water_splash_shear's frames, 128 x 128 each, in a 4 x 4 atlas.
    let mut shear = vec![0u8; 512 * 512 * 2];
    for f in 0..16usize {
        let Ok(i) = ptex(&crate::effects::SHEAR_FRAMES.replace("{}", &f.to_string())) else {
            continue;
        };
        let i = image::imageops::resize(
            &i.to_rgba8(),
            128,
            128,
            image::imageops::FilterType::Triangle,
        );
        let (cx, cy) = (f % 4 * 128, f / 4 * 128);
        for (x, y, p) in i.enumerate_pixels() {
            let l = (p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8;
            let o = ((cy + y as usize) * 512 + cx + x as usize) * 2;
            shear[o] = l as u8;
            shear[o + 1] = p[3];
        }
    }
    let shear_view = tex2d(512, 512, wgpu::TextureFormat::Rg8Unorm, &shear);
    let (fw, fh, flame) = ptex(crate::effects::FLAME_TEXTURE)
        .map(|i| {
            let i = i.to_rgba8();
            let la = i.pixels().flat_map(|p| {
                let l = (p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8;
                [l as u8, p[3]]
            });
            (i.width(), i.height(), la.collect::<Vec<u8>>())
        })
        .unwrap_or_else(|_| (1, 1, vec![0, 0]));
    let flame_view = tex2d(fw, fh, wgpu::TextureFormat::Rg8Unorm, &flame);
    let particle_rgba = |path: &str| {
        let img = ptex(path).map(|img| img.into_rgba8())
            .unwrap_or_else(|_| image::RgbaImage::new(1, 1));
        tex2d(img.width(), img.height(), wgpu::TextureFormat::Rgba8UnormSrgb, img.as_raw())
    };
    let flare_view = particle_rgba("materials/particle/yellowflare.png");
    let shield_glow_view = particle_rgba("materials/particle/glows/glow02.png");
    let shield_spiral_view = particle_rgba("materials/particle/ring/particle_ring_spiral.png");
    let shield_bubbles_view = particle_rgba("materials/particle/noise/noise_uv_distort_bubbly.png");
    let shield_flow_view = particle_rgba("materials/particle/noise/noise_flow/noise_flow_warp.png");
    let shield_muzzle_view = particle_rgba("materials/particle/muzzle/muzzle_burst.png");
    let shield_core_view = particle_rgba("materials/particle/glows/glow03.png");
    let shield_cone_view = particle_rgba("materials/particles/light_flare/point_spotlight_cone_seq0.png");
    let aura_beam_view = particle_rgba("materials/particle/beam_generic_7.png");
    // The ray profile and both aura colour lookups use generated 64-texel ramps.
    let aura_stops: [&[(f32, u8)]; 3] = [
        &[(0.0, 0), (0.250646, 255), (0.777778, 255), (1.0, 0)],
        &[(0.043928, 0), (0.186047, 72), (0.322997, 91), (0.527132, 178), (0.731266, 196), (0.878553, 255)],
        &[(0.043928, 0), (0.056848, 72), (0.322997, 91), (0.343669, 178), (0.633075, 196), (0.658915, 255)],
    ];
    let mut aura_texels = Vec::with_capacity(64 * aura_stops.len() * 4);
    for stops in aura_stops {
        for texel in 0..64 {
            let x = texel as f32 / 64.0;
            let value = stops.windows(2).find(|pair| x < pair[1].0).map_or(stops.last().unwrap().1, |pair| {
                let (x0, y0) = pair[0];
                let (x1, y1) = pair[1];
                let t = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
                (y0 as f32 + t * (y1 as f32 - y0 as f32)) as u8
            });
            aura_texels.extend_from_slice(&[value, value, value, 255]);
        }
    }
    let aura_ramp_view = tex2d(64, aura_stops.len() as u32, wgpu::TextureFormat::Rgba8UnormSrgb, &aura_texels);
    let sparks_view = particle_rgba("materials/particle/sparks/sparks_seq0.png");
    let spark_view = particle_rgba("materials/effects/spark.png");
    let decal_views = crate::effects::DECAL_TEXTURES.map(|f| {
        let img = grey(f);
        d.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: img.width(),
                    height: img.height(),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            img.as_raw(),
        )
        .create_view(&Default::default())
    });
    let env_view = env_tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::CubeArray),
        ..Default::default()
    });
    let probe_texels = storage_init(bytes(&probe_data));
    drop(probe_data);
    let cubes_buf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 96 * posed.max(1) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // The opaque scene's depth, drawn before the frame: the hero rim light tests it.
    let scene_depth = target(
        &gpu,
        w,
        h,
        1,
        DEPTH,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default());
    // Screen AO: raw (fs_gtao), then blurred (fs_ao_blur), which the scene reads.
    let ao_usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    let ao_raw = target(&gpu, w, h, 1, AO, ao_usage).create_view(&Default::default());
    let ao_final = target(&gpu, w, h, 1, AO, ao_usage).create_view(&Default::default());
    let ao_bind = |input: &wgpu::TextureView| {
        d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &ao_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: gbuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::TextureView(&scene_depth),
                },
                wgpu::BindGroupEntry {
                    binding: 13,
                    resource: wgpu::BindingResource::TextureView(input),
                },
            ],
        })
    };
    // fs_gtao reads no AO; ao_final stands in for its input.
    let ao_binds = [ao_bind(&ao_final), ao_bind(&ao_raw)];
    let pre_bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pre_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: gbuf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: joints_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: cubes_buf.as_entire_binding(),
            },
        ],
    });
    let gbind = d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &glayout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 9,
                resource: wgpu::BindingResource::TextureView(&scene_depth),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: joints_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: cubes_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 0,
                resource: gbuf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&lm_dc),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&lm_dir),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(&lm_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 10,
                resource: wgpu::BindingResource::TextureView(&sky_view),
            },
            wgpu::BindGroupEntry {
                binding: 11,
                resource: wgpu::BindingResource::Sampler(&sky_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 12,
                resource: wgpu::BindingResource::TextureView(&ao_final),
            },
            wgpu::BindGroupEntry {
                binding: 20,
                resource: probe_vols.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 21,
                resource: probe_texels.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 22,
                resource: env_maps.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 23,
                resource: wgpu::BindingResource::TextureView(&env_view),
            },
            wgpu::BindGroupEntry {
                binding: 24,
                resource: wgpu::BindingResource::TextureView(&brdf_view),
            },
            wgpu::BindGroupEntry {
                binding: 25,
                resource: wgpu::BindingResource::TextureView(&decal_views[0]),
            },
            wgpu::BindGroupEntry {
                binding: 26,
                resource: wgpu::BindingResource::TextureView(&decal_views[1]),
            },
            wgpu::BindGroupEntry {
                binding: 27,
                resource: wgpu::BindingResource::TextureView(&ooze_view),
            },
            wgpu::BindGroupEntry {
                binding: 28,
                resource: wgpu::BindingResource::TextureView(&ooze_rough_view),
            },
            wgpu::BindGroupEntry {
                binding: 29,
                resource: wgpu::BindingResource::TextureView(&mark_view),
            },
            wgpu::BindGroupEntry {
                binding: 30,
                resource: wgpu::BindingResource::TextureView(&jag_view),
            },
            wgpu::BindGroupEntry {
                binding: 31,
                resource: wgpu::BindingResource::TextureView(&vor_view),
            },
            wgpu::BindGroupEntry {
                binding: 32,
                resource: wgpu::BindingResource::TextureView(&thin_view),
            },
            wgpu::BindGroupEntry {
                binding: 33,
                resource: wgpu::BindingResource::TextureView(&splash_view),
            },
            wgpu::BindGroupEntry {
                binding: 34,
                resource: wgpu::BindingResource::TextureView(&shear_view),
            },
            wgpu::BindGroupEntry {
                binding: 35,
                resource: wgpu::BindingResource::TextureView(&flame_view),
            },
            wgpu::BindGroupEntry {
                binding: 36,
                resource: wgpu::BindingResource::TextureView(&flare_view),
            },
            wgpu::BindGroupEntry {
                binding: 37,
                resource: wgpu::BindingResource::TextureView(&decal_views[2]),
            },
            wgpu::BindGroupEntry {
                binding: 38,
                resource: projection_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 39,
                resource: wgpu::BindingResource::TextureView(&decal_views[3]),
            },
            wgpu::BindGroupEntry {
                binding: 40,
                resource: wgpu::BindingResource::TextureView(&sparks_view),
            },
            wgpu::BindGroupEntry {
                binding: 46,
                resource: wgpu::BindingResource::TextureView(&shield_glow_view),
            },
            wgpu::BindGroupEntry {
                binding: 47,
                resource: wgpu::BindingResource::TextureView(&shield_spiral_view),
            },
            wgpu::BindGroupEntry {
                binding: 48,
                resource: wgpu::BindingResource::TextureView(&shield_bubbles_view),
            },
            wgpu::BindGroupEntry {
                binding: 49,
                resource: wgpu::BindingResource::TextureView(&shield_flow_view),
            },
            wgpu::BindGroupEntry {
                binding: 50,
                resource: wgpu::BindingResource::TextureView(&shield_muzzle_view),
            },
            wgpu::BindGroupEntry {
                binding: 51,
                resource: wgpu::BindingResource::TextureView(&shield_core_view),
            },
            wgpu::BindGroupEntry {
                binding: 45,
                resource: wgpu::BindingResource::TextureView(&shield_cone_view),
            },
            wgpu::BindGroupEntry {
                binding: 44,
                resource: wgpu::BindingResource::TextureView(&aura_beam_view),
            },
            wgpu::BindGroupEntry {
                binding: 43,
                resource: wgpu::BindingResource::TextureView(&aura_ramp_view),
            },
            wgpu::BindGroupEntry {
                binding: 42,
                resource: wgpu::BindingResource::TextureView(&decal_views[4]),
            },
            wgpu::BindGroupEntry {
                binding: 41,
                resource: wgpu::BindingResource::TextureView(&spark_view),
            },
        ],
    });
    let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
    });
    // Each image once per colour space; a material's missing texture gets a neutral 1x1.
    let mut views: HashMap<(Option<PathBuf>, usize), wgpu::TextureView> = HashMap::new();
    let fallbacks = [
        [255, 255, 255, 255],
        [128, 128, 255, 255],
        [255, 255, 255, 255],
        [255, 255, 255, 255],
        [128, 128, 128, 255],
        [255, 255, 255, 255],
        [128, 128, 128, 255],
        [255, 255, 255, 255],
        [128, 128, 128, 255],
        [128, 128, 255, 128],
        [128, 128, 255, 128],
    ];
    let mut binds = Vec::new();
    for (mi, m) in mats.iter().enumerate() {
        if debug == 5.0 {
            eprintln!("material {mi}: {}", m.name);
        }
        for (k, p) in m.images.iter().enumerate() {
            let mips = p
                .as_ref()
                .and_then(|p| images.get(p))
                .and_then(Option::as_ref);
            let key = (mips.and(p.clone()), k);
            views
                .entry(key)
                .or_insert_with(|| texture(&gpu, mips, matches!(k, 0 | 3 | 5 | 7), fallbacks[k]));
        }
        let mut params = m.params;
        params[9][1] = mi as f32;
        if let Some(mips) = m.images[0]
            .as_ref()
            .and_then(|p| images.get(p))
            .and_then(Option::as_ref)
        {
            let [r, g, b] = average(mips);
            params[11] = [r, g, b, params[11][3]];
        }
        for (img, row) in [(5, 14 + 3), (7, 14 + UPPER + 3)] {
            if let Some(mips) = m.images[img]
                .as_ref()
                .and_then(|p| images.get(p))
                .and_then(Option::as_ref)
            {
                let [r, g, b] = average(mips);
                params[row] = [r, g, b, params[row][3]];
            }
        }
        params[2][2] = if m.alpha == Alpha::Mask {
            params[2][2]
        } else {
            -1.0
        };
        let buf = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytes(&params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let view = |k: usize| {
            let mips = m.images[k]
                .as_ref()
                .and_then(|p| images.get(p))
                .and_then(Option::as_ref);
            &views[&(mips.and(m.images[k].clone()), k)]
        };
        binds.push(d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &mlayout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view(0)),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(view(1)),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(view(2)),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(view(3)),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(view(4)),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(view(5)),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: wgpu::BindingResource::TextureView(view(6)),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::TextureView(view(7)),
                },
                wgpu::BindGroupEntry {
                    binding: 10,
                    resource: wgpu::BindingResource::TextureView(view(8)),
                },
                wgpu::BindGroupEntry {
                    binding: 11,
                    resource: wgpu::BindingResource::TextureView(view(9)),
                },
                wgpu::BindGroupEntry {
                    binding: 12,
                    resource: wgpu::BindingResource::TextureView(view(10)),
                },
            ],
        }));
    }
    drop(images);

    let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&glayout), Some(&mlayout)],
        immediate_size: 0,
    });
    // As `pack` lays a vertex out.
    let attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm16x4, 2 => Snorm16x4, 3 => Float32x2, 4 => Unorm8x4, 5 => Float32x2, 6 => Float16x4, 7 => Float32x2];
    let skin_attrs = wgpu::vertex_attr_array![8 => Float32x4, 9 => Float32x4];
    // Pipelines by (alpha, two-sided, skinned, outline hull).
    let pipeline = |alpha: Alpha, two_sided: bool, skinned: bool, hull: bool, glass: u32| {
        let rest = wgpu::VertexBufferLayout {
            array_stride: PACKED as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        };
        let skin = wgpu::VertexBufferLayout {
            array_stride: 32,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &skin_attrs,
        };
        d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(match (skinned, hull) {
                    (_, true) => "vs_hull",
                    (true, _) => "vs_skin",
                    _ => "vs",
                }),
                compilation_options: Default::default(),
                buffers: &if skinned {
                    vec![Some(rest), Some(skin)]
                } else {
                    vec![Some(rest)]
                },
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: if hull {
                    Some(wgpu::Face::Front)
                } else {
                    (!two_sided).then_some(wgpu::Face::Back)
                },
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(!matches!(alpha, Alpha::Blend | Alpha::Glass)),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                // Decals and overlays sit on the surface they cover: pull them forward a little
                // (slope 2: at 1 the SEANCE sign's bulbs, seen at a slant, z-fight its letters).
                bias: if matches!(alpha, Alpha::Blend | Alpha::Glass) {
                    wgpu::DepthBiasState {
                        constant: 4,
                        slope_scale: 2.0,
                        clamp: 0.0,
                    }
                } else {
                    Default::default()
                },
            }),
            multisample: wgpu::MultisampleState {
                count: MSAA,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &[("GLASS", glass as f64)],
                    ..Default::default()
                },
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR,
                    blend: match (alpha, glass) {
                        (Alpha::Blend, _) => Some(wgpu::BlendState {
                            alpha: KEEP_ALPHA,
                            ..wgpu::BlendState::ALPHA_BLENDING
                        }),
                        // The scene behind, through the glass: dst * T.
                        (Alpha::Glass, 1) => Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::Zero,
                                dst_factor: wgpu::BlendFactor::Src,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: KEEP_ALPHA,
                        }),
                        // The glass's own light on top.
                        (Alpha::Glass, _) => Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::One,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: KEEP_ALPHA,
                        }),
                        _ => None,
                    },
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let glass = |m: &Material| u32::from(m.alpha == Alpha::Glass);
    let mut pipes = HashMap::new();
    for mesh in &meshes {
        let skinned = !mesh.skin.is_empty();
        for dr in &mesh.draws {
            let m = &mats[dr.0];
            pipes
                .entry((m.alpha as u8, m.two_sided, skinned, false))
                .or_insert_with(|| pipeline(m.alpha, m.two_sided, skinned, false, 2 * glass(m)));
            if m.alpha == Alpha::Glass {
                pipes
                    .entry((GLASS_MUL, m.two_sided, skinned, false))
                    .or_insert_with(|| pipeline(m.alpha, m.two_sided, skinned, false, 1));
            }
            if skinned && m.outline() {
                pipes
                    .entry((m.alpha as u8, false, true, true))
                    .or_insert_with(|| pipeline(m.alpha, false, true, true, 0));
            }
        }
    }
    // Depth pre-pass pipelines by (two-sided, skinned): opaque draws only, no colour.
    let pre_pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&pre_layout)],
        immediate_size: 0,
    });
    let pre_pipe = |two_sided: bool, skinned: bool| {
        let rest = wgpu::VertexBufferLayout {
            array_stride: PACKED as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        };
        let skin = wgpu::VertexBufferLayout {
            array_stride: 32,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &skin_attrs,
        };
        d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pre_pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(if skinned { "vs_skin" } else { "vs" }),
                compilation_options: Default::default(),
                buffers: &if skinned {
                    vec![Some(rest), Some(skin)]
                } else {
                    vec![Some(rest)]
                },
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: (!two_sided).then_some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        })
    };
    let pre_pipes: HashMap<(bool, bool), wgpu::RenderPipeline> = [false, true]
        .into_iter()
        .flat_map(|a| [false, true].map(|b| (a, b)))
        .map(|(a, b)| ((a, b), pre_pipe(a, b)))
        .collect();
    // Effects: instanced quads, glows added, dark marks blended over (premultiplied).
    const SPRITES: usize = 16384;
    let sprite_buf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (SPRITES * 48) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let sprite_attrs =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x4, 3 => Float32x4];
    let sprite_pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&glayout)],
            immediate_size: 0,
        })),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_sprite"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 48,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &sprite_attrs,
            })],
        },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: MSAA,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_sprite"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: HDR,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                    // The alpha holds the bloom amount of the surface under the sprite.
                    alpha: KEEP_ALPHA,
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let sky_pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&glayout)],
            immediate_size: 0,
        })),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_full"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: MSAA,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_sky"),
            compilation_options: Default::default(),
            targets: &[Some(HDR.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let ao_pipe = |entry: &str| {
        d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&ao_layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_full"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(AO.into())],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let ao_pipes = [ao_pipe("fs_gtao"), ao_pipe("fs_ao_blur")];
    let tone = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&tone_layout)],
            immediate_size: 0,
        })),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_full"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_tone"),
            compilation_options: Default::default(),
            targets: &[Some(LDR.into())],
        }),
        multiview_mask: None,
        cache: None,
    });

    let bloom_pipe = |entry: &str| {
        d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&bloom_layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &bloom_module,
                entry_point: Some("vs_full"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &bloom_module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(HDR.into())],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let bloom_pipes = [
        bloom_pipe("bright"),
        bloom_pipe("down"),
        bloom_pipe("up"),
        bloom_pipe("top"),
        bloom_pipe("blur_x"),
        bloom_pipe("blur_y"),
    ];

    fit_gpu_buffers(&mut meshes, d.limits().max_buffer_size)?;
    let tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
    if let Some(v) = viewport.as_deref_mut() { v.progress("Uploading meshes..."); }
    let gpu_meshes: Vec<(wgpu::Buffer, wgpu::Buffer, Option<wgpu::Buffer>)> = meshes
        .iter_mut()
        .map(|m| {
            let v = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: &pack(&m.verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let i = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytes(&m.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
            let sk = (!m.skin.is_empty()).then(|| {
                d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytes(&m.skin),
                    usage: wgpu::BufferUsages::VERTEX,
                })
            });
            // Draw calls only need the ranges and materials once the GPU owns the geometry.
            m.verts = Vec::new();
            m.indices = Vec::new();
            m.skin = Vec::new();
            (v, i, sk)
        })
        .collect();

    let rt = wgpu::TextureUsages::RENDER_ATTACHMENT;
    let color = target(&gpu, w, h, MSAA, HDR, rt).create_view(&Default::default());
    let depth = target(&gpu, w, h, MSAA, DEPTH, rt).create_view(&Default::default());
    let resolved = target(
        &gpu,
        w,
        h,
        1,
        HDR,
        rt | wgpu::TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default());
    let ldr = target(&gpu, w, h, 1, LDR, rt | wgpu::TextureUsages::COPY_SRC);
    let ldr_view = ldr.create_view(&Default::default());
    // Bloom levels at 1/4 .. 1/64 size: `down` (thresholded, then box filtered) and `up` (summed).
    let tb = rt | wgpu::TextureUsages::TEXTURE_BINDING;
    let n = BLOOM_WEIGHTS.len();
    let level = |k: usize| {
        target(
            &gpu,
            (w >> (2 + k)).max(1),
            (h >> (2 + k)).max(1),
            1,
            HDR,
            tb,
        )
        .create_view(&Default::default())
    };
    let down: Vec<wgpu::TextureView> = (0..n).map(level).collect();
    let up: Vec<wgpu::TextureView> = (0..n).map(level).collect();
    let bloom_bind = |a: &wgpu::TextureView, b: &wgpu::TextureView, weight: f32| {
        let k = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytes(&[weight, 0.0, 0.0, 0.0]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bloom_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(a),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(b),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&lm_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: k.as_entire_binding(),
                },
            ],
        })
    };
    // (pipeline, bind group, target), in order: bright, downs, then ups from the coarsest.
    let mut bloom_passes = vec![(0, bloom_bind(&resolved, &resolved, 0.0), &down[0])];
    for k in 1..n {
        bloom_passes.push((1, bloom_bind(&down[k - 1], &down[k - 1], 0.0), &down[k]));
    }
    // Reuse each level's sum target as scratch while it is still empty.
    for k in 0..n {
        if BLOOM_WEIGHTS[k] > 0.0 {
            bloom_passes.push((4, bloom_bind(&down[k], &down[k], 0.0), &up[k]));
            bloom_passes.push((5, bloom_bind(&up[k], &up[k], 0.0), &down[k]));
        }
    }
    // The coarsest level has no coarser one under it.
    bloom_passes.push((
        3,
        bloom_bind(&down[n - 1], &down[n - 1], BLOOM_WEIGHTS[n - 1]),
        &up[n - 1],
    ));
    for k in (0..n - 1).rev() {
        bloom_passes.push((
            2,
            bloom_bind(&down[k], &up[k + 1], BLOOM_WEIGHTS[k]),
            &up[k],
        ));
    }
    // Volumetric fog: the map's controller and volumes, its baked light, the froxels (cs_fog)
    // and the pass that lays them over the HDR image (fs_fog). None without them.
    let map_dir = assets.join("deadlock/maps").join(name);
    let fog = match std::fs::read_to_string(map_dir.join("default_ents.vents"))
        .ok()
        .and_then(|t| crate::fog::parse(&t))
    {
        Some(f) => crate::fog::load_volume(&map_dir.join("lightmaps/fog"))?.map(|v| (f, v)),
        None => None,
    };
    let fog_gpu = fog.map(|(f, (vw, vh, vd, data))| {
        let ind = d.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: vw,
                height: vh,
                depth_or_array_layers: vd,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rg11b10Ufloat,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &ind,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(vw * 4),
                rows_per_image: Some(vh),
            },
            wgpu::Extent3d {
                width: vw,
                height: vh,
                depth_or_array_layers: vd,
            },
        );
        let ind = ind.create_view(&Default::default());
        let frox = d
            .create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: 160,
                    height: 90,
                    depth_or_array_layers: 64,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D3,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let inv: [f32; 3] = std::array::from_fn(|k| 1.0 / (f.hi[k] - f.lo[k]).max(1e-3));
        let n = f.volumes.len() as f32;
        let params: [f32; 20] = [
            f.lo[0],
            f.lo[1],
            f.lo[2],
            n,
            inv[0],
            inv[1],
            inv[2],
            0.0,
            f.extinction,
            f.indirect,
            f.far,
            n,
            f.fade[0],
            f.fade[1],
            0.0,
            0.0,
            f.tint[0],
            f.tint[1],
            f.tint[2],
            0.0,
        ];
        let params = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytes(&params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        // A storage binding cannot be empty: one zero volume past the count.
        let mut vols = f.volumes.clone();
        vols.push([[0.0; 4]; 5]);
        let vols = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytes(&vols),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let cs = wgpu::ShaderStages::COMPUTE;
        let fs = wgpu::ShaderStages::FRAGMENT;
        let tex3 = |binding, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D3,
                multisampled: false,
            },
            count: None,
        };
        let sampler = |visibility| wgpu::BindGroupLayoutEntry {
            binding: 15,
            visibility,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let cs_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform(0, cs),
                tex3(14, cs),
                sampler(cs),
                uniform(16, cs),
                storage(17, cs),
                wgpu::BindGroupLayoutEntry {
                    binding: 18,
                    visibility: cs,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::Rgba16Float,
                        view_dimension: wgpu::TextureViewDimension::D3,
                    },
                    count: None,
                },
            ],
        });
        let fs_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform(0, fs),
                wgpu::BindGroupLayoutEntry {
                    binding: 9,
                    visibility: fs,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                sampler(fs),
                uniform(16, fs),
                tex3(19, fs),
            ],
        });
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let cs_bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &cs_layout,
            entries: &[
                entry(0, gbuf.as_entire_binding()),
                entry(14, wgpu::BindingResource::TextureView(&ind)),
                entry(15, wgpu::BindingResource::Sampler(&lm_sampler)),
                entry(16, params.as_entire_binding()),
                entry(17, vols.as_entire_binding()),
                entry(18, wgpu::BindingResource::TextureView(&frox)),
            ],
        });
        let fs_bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &fs_layout,
            entries: &[
                entry(0, gbuf.as_entire_binding()),
                entry(9, wgpu::BindingResource::TextureView(&scene_depth)),
                entry(15, wgpu::BindingResource::Sampler(&lm_sampler)),
                entry(16, params.as_entire_binding()),
                entry(19, wgpu::BindingResource::TextureView(&frox)),
            ],
        });
        let cs_pipe = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&cs_layout)],
                immediate_size: 0,
            })),
            module: &module,
            entry_point: Some("cs_fog"),
            compilation_options: Default::default(),
            cache: None,
        });
        let fs_pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&fs_layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_full"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_fog"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::SrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        (cs_pipe, cs_bind, fs_pipe, fs_bind)
    });
    let tone_bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &tone_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: gbuf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&resolved),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(&up[0]),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::Sampler(&lm_sampler),
            },
        ],
    });
    let row = (w * 4).div_ceil(256) * 256;
    let readback = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    // JPEG encoding runs on worker threads while the GPU draws the next frame.
    let (tx, rx) = std::sync::mpsc::sync_channel::<(PathBuf, Vec<u8>)>(8);
    let rx = std::sync::Mutex::new(rx);
    let loaded = clock.elapsed();
    if let Some(v) = viewport.as_deref_mut() { v.progress("Drawing the first frame..."); }
    let draw_start = Instant::now();
    let mut drawn_frames = 0usize;
    let result = std::thread::scope(|sc| -> Result<(), String> {
        let writers = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .clamp(2, 8);
        let workers: Vec<_> = (0..if interactive { 0 } else { writers })
            .map(|_| {
                sc.spawn(|| -> Result<(), String> {
                    loop {
                        let job = rx.lock().map_err(|e| e.to_string())?.recv();
                        let Ok((path, rgba)) = job else { return Ok(()) };
                        let width = u16::try_from(w).map_err(|_| "frame too wide for JPEG")?;
                        let height = u16::try_from(h).map_err(|_| "frame too tall for JPEG")?;
                        let file = std::fs::File::create(&path)
                            .map_err(|e| format!("{}: {e}", path.display()))?;
                        let mut writer = std::io::BufWriter::new(file);
                        // Match the quantization, chroma sampling and density of SFM's JPEG export.
                        let mut encoder = jpeg_encoder::Encoder::new(&mut writer, 75);
                        encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::R_4_2_0);
                        encoder.set_density(jpeg_encoder::PixelDensity::dpi(96));
                        encoder
                            .encode(&rgba, width, height, jpeg_encoder::ColorType::Rgba)
                            .map_err(|e| format!("{}: {e}", path.display()))?;
                        std::io::Write::flush(&mut writer)
                            .map_err(|e| format!("{}: {e}", path.display()))?;
                    }
                })
            })
            .collect();
        let sent = (|| -> Result<(), String> {
            let mut playback: Vec<_> = actors.iter()
                .map(|_| crate::actors::Playback::default())
                .collect();
            let mut frames = (0..tm.count).filter(|k| only.as_ref().is_none_or(|o| o.contains(k)));
            loop {
                let (k, camera) = if let Some(v) = viewport.as_deref_mut() {
                    let Some((time, camera)) = v.next_view() else { break };
                    if tm.count == 0 { return Err("the shot has no frames".into()); }
                    let frame = ((time - tm.start) * tm.fps).round() as usize;
                    (frame.min(tm.count - 1), camera)
                } else {
                    let Some(frame) = frames.next() else { break };
                    (frame, None)
                };
                let t = tm.start + k as f64 / tm.fps;
                let cam = match camera {
                    Some(cam) => cam,
                    None => timeline::camera(doc, &ch, t)?,
                };
                let rows = clip_rows(&cam, w as f64 / h as f64);
                let planes = frustum(&rows);
                let visible = |mi: usize, di: usize| {
                    let (lo, hi) = meshes[mi].bounds[di];
                    gpu_meshes[mi].2.is_some() || sees(&planes, lo, hi)
                };
                let mut g: Vec<f32> = rows.concat();
                g.extend(cam.position.map(|x| x as f32));
                g.push(1.0);
                g.extend(look.sun_dir);
                g.push(0.0);
                g.extend(look.sun.map(|c| c * SUN));
                g.push(BAKED);
                g.extend(look.sky.map(|c| c * SKY));
                g.push(if has_sky { 1.0 } else { 0.0 });
                g.extend(&look.vignette[..3]);
                g.push(debug);
                let fwd = crate::bake::rotate(cam.orientation, [1.0, 0.0, 0.0]);
                g.extend([look.vignette[3], 0.0, fwd[0] as f32, fwd[1] as f32]);
                g.extend(look.curve);
                g.extend(lm_uniform);
                let mut lights = Vec::new();
                for sys in &systems {
                    sys.lights(doc, &ch, t, &mut lights);
                }
                g.resize(13 * 4, 0.0);
                for k in 0..4 {
                    g.extend(lights.get(k).map_or([0.0; 12], |l| {
                        let [x, y, z] = l.pos;
                        let [r, gg, b] = l.colour;
                        let [dx, dy, dz] = l.dir;
                        [x, y, z, l.range, r, gg, b, l.tan_phi, dx, dy, dz, l.inner]
                    }));
                }
                let mut decals = Vec::new();
                for sys in &systems {
                    sys.decals(doc, &ch, t, &mut decals);
                }
                for k in 0..3 {
                    g.extend(decals.iter().find(|d| d.tex == k).map_or([0.0; 12], |d| {
                        let [x, y, z] = d.centre;
                        let [r, gg, b] = d.colour;
                        [
                            x, y, z, d.radius, r, gg, b, d.opacity, d.yaw, d.age, 0.0, 0.0,
                        ]
                    }));
                }
                let mut projections = Vec::new();
                decals.sort_by_key(|d| d.tex);
                for d in decals.iter().filter(|d| d.tex >= 3) {
                    projections.extend(d.centre);
                    let emission = if d.tex == 4 { crate::effects::grenade_ground_emission(d.age) } else { 0.0 };
                    projections.extend([d.radius, d.yaw, d.opacity, d.tex as f32, emission]);
                    projections.extend(d.colour);
                    projections.push(0.0);
                }
                g.extend([(projections.len() / 12) as f32, 0.0, 0.0, 0.0]);
                if !projections.is_empty() {
                    gpu.queue.write_buffer(&projection_buffer, 0, bytes(&projections));
                }
                gpu.queue.write_buffer(&gbuf, 0, bytes(&g));
                if posed > 0 {
                    let mut jm = Vec::with_capacity(joint_count * 16);
                    for (a, state) in actors.iter().zip(&mut playback) {
                        a.pose_frame(doc, &ch, &tm, k, state, &mut jm);
                    }
                    if let Some(rig) = &rig {
                        for s in 0..rat_slots {
                            rig.pose(rats[k].get(s), &mut jm);
                        }
                    }
                    for frames in &rigid_slots {
                        crate::actors::pose_scrap(frames[k].as_ref(), &mut jm);
                    }
                    gpu.queue.write_buffer(&joints_buf, 0, bytes(&jm));
                    let n = posed;
                    let c: Vec<f32> = cubes[k * n..(k + 1) * n]
                        .iter()
                        .flatten()
                        .flatten()
                        .copied()
                        .collect();
                    gpu.queue.write_buffer(&cubes_buf, 0, bytes(&c));
                }
                let mut sprites = Vec::new();
                for sys in &systems {
                    sys.draw_sprites(doc, &ch, t, &mut sprites, scrap_cards);
                }
                // The nibble icons over every dark disc, as the plates show them.
                sprites.sort_by_key(|s| (s.colour[3] > 8.95 && s.colour[3] < 9.95) as u8);
                sprites.truncate(SPRITES);
                if !sprites.is_empty() {
                    let f: Vec<f32> = sprites
                        .iter()
                        .flat_map(|s| [s.pos.as_slice(), &[s.size], &s.colour, &s.axis].concat())
                        .collect();
                    gpu.queue.write_buffer(&sprite_buf, 0, bytes(&f));
                }

                let mut enc = d.create_command_encoder(&Default::default());
                {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &scene_depth,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(0.0),
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        }),
                        ..Default::default()
                    });
                    pass.set_bind_group(0, &pre_bind, &[]);
                    for (mi, mesh) in meshes.iter().enumerate() {
                        let sk = gpu_meshes[mi].2.as_ref();
                        pass.set_vertex_buffer(0, gpu_meshes[mi].0.slice(..));
                        if let Some(sk) = sk {
                            pass.set_vertex_buffer(1, sk.slice(..));
                        }
                        pass.set_index_buffer(
                            gpu_meshes[mi].1.slice(..),
                            wgpu::IndexFormat::Uint32,
                        );
                        for (di, &(mat, first, count, _, _)) in mesh.draws.iter().enumerate() {
                            if !visible(mi, di) {continue;}
                            let m = &mats[mat];
                            if m.alpha != Alpha::Opaque {
                                continue;
                            }
                            pass.set_pipeline(&pre_pipes[&(m.two_sided, sk.is_some())]);
                            pass.draw_indexed(first..first + count, 0, 0..1);
                        }
                    }
                }
                for (k, out) in [&ao_raw, &ao_final].into_iter().enumerate() {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: out,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        ..Default::default()
                    });
                    pass.set_bind_group(0, &ao_binds[k], &[]);
                    pass.set_pipeline(&ao_pipes[k]);
                    pass.draw(0..3, 0..1);
                }
                {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &color,
                            depth_slice: None,
                            resolve_target: Some(&resolved),
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color {
                                    r: look.sky[0] as f64,
                                    g: look.sky[1] as f64,
                                    b: look.sky[2] as f64,
                                    a: 0.0,
                                }),
                                store: wgpu::StoreOp::Discard,
                            },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &depth,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(0.0),
                                store: wgpu::StoreOp::Discard,
                            }),
                            stencil_ops: None,
                        }),
                        ..Default::default()
                    });
                    pass.set_bind_group(0, &gbind, &[]);
                    pass.set_pipeline(&sky_pipe);
                    pass.draw(0..3, 0..1);
                    // Opaque and cut-out first, then see-through far to near.
                    let mut order: Vec<(usize, usize, f64)> = Vec::new();
                    for (mi, mesh) in meshes.iter().enumerate() {
                        for (di, dr) in mesh.draws.iter().enumerate() {
                            if !visible(mi, di) {continue;}
                            let a = mats[dr.0].alpha;
                            let dist = (0..3)
                                .map(|i| (dr.3[i] as f64 - cam.position[i]).powi(2))
                                .sum::<f64>();
                            let key = if matches!(a, Alpha::Blend | Alpha::Glass) {
                                1e30 - dist
                            } else {
                                a as u8 as f64
                            };
                            order.push((mi, di, key));
                        }
                    }
                    order.sort_by(|a, b| a.2.total_cmp(&b.2));
                    for (mi, di, _) in order {
                        let (mat, first, count, _, _) = meshes[mi].draws[di];
                        let m = &mats[mat];
                        let sk = gpu_meshes[mi].2.as_ref();
                        pass.set_pipeline(
                            &pipes[&(m.alpha as u8, m.two_sided, sk.is_some(), false)],
                        );
                        pass.set_bind_group(1, &binds[mat], &[]);
                        pass.set_vertex_buffer(0, gpu_meshes[mi].0.slice(..));
                        if let Some(sk) = sk {
                            pass.set_vertex_buffer(1, sk.slice(..));
                        }
                        pass.set_index_buffer(
                            gpu_meshes[mi].1.slice(..),
                            wgpu::IndexFormat::Uint32,
                        );
                        if m.alpha == Alpha::Glass {
                            pass.set_pipeline(
                                &pipes[&(GLASS_MUL, m.two_sided, sk.is_some(), false)],
                            );
                            pass.draw_indexed(first..first + count, 0, 0..1);
                            pass.set_pipeline(
                                &pipes[&(m.alpha as u8, m.two_sided, sk.is_some(), false)],
                            );
                        }
                        pass.draw_indexed(first..first + count, 0, 0..1);
                        if sk.is_some() && m.outline() {
                            pass.set_pipeline(&pipes[&(m.alpha as u8, false, true, true)]);
                            pass.draw_indexed(first..first + count, 0, 0..1);
                        }
                    }
                    if !sprites.is_empty() {
                        pass.set_pipeline(&sprite_pipe);
                        pass.set_vertex_buffer(0, sprite_buf.slice(..));
                        pass.draw(0..6, 0..sprites.len() as u32);
                    }
                }
                if let Some((cs_pipe, cs_bind, fs_pipe, fs_bind)) = &fog_gpu {
                    {
                        let mut pass = enc.begin_compute_pass(&Default::default());
                        pass.set_pipeline(cs_pipe);
                        pass.set_bind_group(0, cs_bind, &[]);
                        pass.dispatch_workgroups(160 / 8, 90_u32.div_ceil(8), 1);
                    }
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &resolved,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        ..Default::default()
                    });
                    pass.set_pipeline(fs_pipe);
                    pass.set_bind_group(0, fs_bind, &[]);
                    pass.draw(0..3, 0..1);
                }
                for (pipe, bind, view) in &bloom_passes {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        ..Default::default()
                    });
                    pass.set_pipeline(&bloom_pipes[*pipe]);
                    pass.set_bind_group(0, bind, &[]);
                    pass.draw(0..3, 0..1);
                }
                {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &ldr_view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        ..Default::default()
                    });
                    pass.set_pipeline(&tone);
                    pass.set_bind_group(0, &tone_bind, &[]);
                    pass.draw(0..3, 0..1);
                }
                enc.copy_texture_to_buffer(
                    ldr.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &readback,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(row),
                            rows_per_image: Some(h),
                        },
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
                gpu.queue.submit([enc.finish()]);
                let slice = readback.slice(..);
                slice.map_async(wgpu::MapMode::Read, |_| {});
                d.poll(wgpu::PollType::wait_indefinitely())
                    .map_err(|e| e.to_string())?;
                let mut rgba = Vec::with_capacity((w * h * 4) as usize);
                {
                    let data = slice.get_mapped_range().map_err(|e| e.to_string())?;
                    for y in 0..h as usize {
                        rgba.extend_from_slice(&data[y * row as usize..][..w as usize * 4]);
                    }
                }
                readback.unmap();
                drawn_frames += 1;
                if let Some(v) = viewport.as_deref_mut() {
                    v.present(cam, w, h, rgba);
                    continue;
                }
                tx.send((out.join(format!("test{k:04}.jpeg")), rgba))
                    .map_err(|_| "a JPEG writer stopped".to_string())?;
            }
            Ok(())
        })();
        drop(tx);
        for wk in workers {
            wk.join()
                .map_err(|_| "a JPEG writer panicked".to_string())??;
        }
        sent
    });
    result?;
    let drawn = draw_start.elapsed();
    Ok(format!(
        "{}{} frames {w}x{h} to {}: {} files, {} actors, {tris} triangles, {} textures; load {:.1} s, draw {:.1} s ({:.0} ms/frame)",
        notes.iter().map(|n| n.clone() + "\n").collect::<String>(),
        drawn_frames,
        out.display(),
        files.len(),
        actors.len(),
        paths.len(),
        loaded.as_secs_f64(),
        drawn.as_secs_f64(),
        drawn.as_secs_f64() * 1000.0 / drawn_frames.max(1) as f64
    ))
}

/// Light scale: lights.json colours are 0..1; these bring them to the tone curve's range.
/// shortcut: hand-tuned against SFM plates; step 4 replaces them with the baked lightmap.
/// The pipeline key (in place of the alpha mode) of glass's first pass, which multiplies the
/// scene behind by its transmission.
const GLASS_MUL: u8 = 9;

/// Blending that leaves the target's alpha, the opaque surface's bloom amount, as it was:
/// translucent passes do not write the G-buffer.
const KEEP_ALPHA: wgpu::BlendComponent = wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
};

/// basepostprocess_deadlock.vpost m_flBlurWeight: bloom pyramid levels, 1/4 size down.
const BLOOM_WEIGHTS: [f32; 5] = [0.0, 0.070259, 0.181076, 0.300013, 0.448652];
const SUN: f32 = 3.0;
const SKY: f32 = 3.0;
/// Lightmap irradiance scale (1 = as baked).
const BAKED: f32 = 1.0;

#[cfg(test)]
mod tests {
    use super::{PACKED, STRIDE, UPPER, average, bc3, is_bc, layers, pack};

    #[test]
    fn gpu_mesh_parts_preserve_draw_order_and_local_indices() {
        let mut mesh = super::Mesh::default();
        for i in 0..4u32 {
            mesh.indices.extend([3*i,3*i+1,3*i+2]);
            mesh.verts.extend(std::iter::repeat_n(i as f32,3*super::STRIDE));
            mesh.skin.extend(std::iter::repeat_n(i as f32,24));
            mesh.draws.push((i as usize,3*i,3,[0.0;3],1.0));
            mesh.bounds.push(([0.0;3],[1.0;3]));
        }
        let mut parts=vec![mesh];
        super::fit_gpu_buffers(&mut parts,(super::PACKED*3) as u64).unwrap();
        assert_eq!(parts.len(),4);
        for (i,m) in parts.iter().enumerate() {
            assert_eq!(m.indices,[0,1,2]);
            assert_eq!(m.draws[0].0,i);
            assert_eq!(m.draws[0].1,0);
            assert_eq!(m.verts[0],i as f32);
            assert_eq!(m.skin[0],i as f32);
        }
    }

    #[test]
    fn blend_layers_read_from_the_vmat() {
        let dir = std::env::temp_dir().join("s2fm-layers-test");
        let tex = dir.join("m");
        std::fs::create_dir_all(&tex).unwrap();
        for n in ["c1", "c2", "c3", "r3"] {
            std::fs::write(tex.join(format!("{n}.png")), b"").unwrap();
        }
        let vmat = serde_json::json!({
            "ShaderName": "environment_blend.vfx",
            "IntParams": {"F_LAYER_COUNT": 1, "g_nWorldOverlayTintMask3": 2, "g_bModelTint2": 0},
            "FloatParams": {
                "g_flRevealSoftness3": 0.0, "g_flRevealOffset2": -0.95,
                "g_fLayerNormalStrength1": 0.0, "g_fLayerNormalStrength2": 0.5
            },
            "VectorParams": {
                "g_vScaleRotationTranslation1": [0.5, 90.0, 1.0, 0.0],
                "g_vAlbedoContrastSaturationBrightness2": [1.0, 1.0, 0.61, 0.0],
            },
            "TextureParams": {
                "g_tColor1": "m/c1.vtex", "g_tColor2": "m/c2.vtex",
                "g_tColor3": "m/c3.vtex", "g_tRevealMask3": "m/r3.vtex",
            },
        });
        let l = layers(&dir.join("map/x.gltf"), &vmat);
        assert_eq!(l.base, Some(tex.join("c1.png")));
        assert_eq!(l.upper[0], [Some(tex.join("c2.png")), None, None]);
        assert_eq!(l.upper[1][1], Some(tex.join("r3.png")));
        // [s sin r, s cos r, offset / s]
        let t = l.rows[1];
        assert!(
            (t[0] - 0.5).abs() < 1e-6 && t[1].abs() < 1e-6 && t[2] == 2.0,
            "{t:?}"
        );
        let (l2, l3) = (&l.rows[2..2 + UPPER], &l.rows[2 + UPPER..]);
        assert_eq!(l2[0], [1.0, 1.0, 0.61, 1.0]);
        assert_eq!(l2[2], [-0.95, 0.125, 0.0, 0.0]);
        assert_eq!(l2[6][2], 0.0, "no model tint");
        assert_eq!((l2[7][2], l3[7][2]), (0.5, 1.0));
        assert_eq!(l2[7][3], 1.0, "flat base layer");
        // All masks on by default; layer 3's world overlay inverted.
        assert_eq!((l2[1][3], l3[1][3]), (7.0, 15.0));
        assert_eq!(l3[2][1], 0.0);
    }
    #[test]
    fn vertex_tint_follows_each_shader() {
        use super::Paint;
        let c = [0.5, 1.0, 0.0, 0.5];
        let lin = crate::vmat::srgb_to_linear(0.5) as f64;
        let near = |a: [f64; 4], b: [f64; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        assert!(near(
            Paint::Blend.tint(c, [0.0; 4], [0.2; 3]),
            [(1.0 + lin) / 2.0, 1.0, 0.5, 1.0]
        ));
        let s = Paint::Simple.tint([1.0, 1.0, 1.0, 1.0], [0.7, 0.0, 3.0, 0.5], [0.2, 1.0, 1.0]);
        assert!(near(s, [0.6, 1.0, 1.0, 3.0]));
        assert!(near(
            Paint::Pbr.tint(c, [1.0; 4], [1.0; 3]),
            [lin, 1.0, 0.0, 0.5]
        ));
        assert_eq!(Paint::None.tint(c, [1.0; 4], [1.0; 3]), [1.0; 4]);
        assert_eq!(Paint::Raw.tint(c, [1.0; 4], [1.0; 3]), c);
    }

    #[test]
    fn the_shader_validates() {
        let m = wgpu::naga::front::wgsl::parse_str(&super::SHADER.replace("BLOOM_STRENGTH", "0.5"))
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(super::SHADER)));
        // unpack2x16float (the probe texels) needs FLOAT16_IN_FLOAT32: every backend but old GL.
        let caps = wgpu::naga::valid::Capabilities::default()
            | wgpu::naga::valid::Capabilities::SHADER_FLOAT16_IN_FLOAT32;
        wgpu::naga::valid::Validator::new(Default::default(), caps)
            .validate(&m)
            .unwrap();
    }

    #[test]
    fn frustum_keeps_what_is_ahead() {
        let cam = super::Cam {
            position: [0.0; 3],
            orientation: [0.0, 0.0, 0.0, 1.0],
            hfov: 90.0,
        };
        let f = super::frustum(&super::clip_rows(&cam, 16.0 / 9.0));
        assert!(super::sees(&f, [100.0, -10.0, -10.0], [120.0, 10.0, 10.0]));
        assert!(super::sees(&f, [1e5, 0.0, 0.0], [1e5 + 1.0, 1.0, 1.0]));
        assert!(!super::sees(
            &f,
            [-120.0, -10.0, -10.0],
            [-100.0, 10.0, 10.0]
        ));
        assert!(!super::sees(
            &f,
            [100.0, 300.0, -10.0],
            [120.0, 320.0, 10.0]
        ));
        // A 10-inch box 1000 inches away is about 960 * 17 / 1000 = 16 pixels across at 90 degrees.
        let px = super::pixels([0.0; 3], 960.0, [995.0, -5.0, -5.0], [1005.0, 5.0, 5.0]);
        assert!((px - 16.6).abs() < 0.2, "{px}");
        assert_eq!(
            super::pixels([0.0; 3], 960.0, [-5.0; 3], [5.0; 3]),
            f32::INFINITY
        );
    }

    #[test]
    fn camera_looks_down_plus_x() {
        let cam = crate::timeline::Cam {
            position: [10.0, 0.0, 0.0],
            orientation: [0.0, 0.0, 0.0, 1.0],
            hfov: 90.0,
        };
        let r = super::clip_rows(&cam, 2.0);
        let clip = |p: [f32; 4]| r.map(|row| row.iter().zip(p).map(|(a, b)| a * b).sum::<f32>());
        // 100 ahead, 100 to the left (+Y) -> left edge; 50 up -> top edge (aspect 2).
        let c = clip([110.0, 100.0, 50.0, 1.0]);
        assert!((c[0] / c[3] + 1.0).abs() < 1e-5 && (c[1] / c[3] - 1.0).abs() < 1e-5);
        assert!((c[2] / c[3] - super::NEAR as f32 / 100.0).abs() < 1e-6);
    }

    #[test]
    fn vertices_pack_to_64_bytes_and_textures_to_bc3_blocks() {
        let mut v = [0.0f32; STRIDE];
        v[3] = 1.0; // normal x
        v[12] = 1.0; // colour r
        v[18] = 2.5; // probe light
        let p = pack(&v);
        assert_eq!(p.len(), PACKED);
        assert_eq!(i16::from_le_bytes([p[12], p[13]]), 32767);
        assert_eq!(p[36], 255);
        assert_eq!(half::f16::from_le_bytes([p[48], p[49]]).to_f32(), 2.5);
        let mips = vec![(4, 4, bc3(&[200; 64], 4, 4)), (2, 2, bc3(&[200; 16], 2, 2))];
        assert!(is_bc(&mips));
        assert!(!is_bc(&vec![(4, 4, vec![0; 64])]));
    }

    #[test]
    fn the_average_colour_is_the_last_mip_bc3_or_not() {
        let grey = vec![(1, 1, vec![188, 188, 188, 255])];
        assert!((average(&grey)[0] - 0.5).abs() < 0.01);
        let img: Vec<u8> = [188u8, 188, 188, 255].repeat(16);
        let bc = vec![(4, 4, bc3(&img, 4, 4)), (1, 1, bc3(&img, 4, 4))];
        assert!(is_bc(&bc));
        let a = average(&bc);
        assert!(a.iter().all(|c| (c - 0.5).abs() < 0.02), "{a:?}");
    }

    #[test]
    fn mips_halve_down_to_one_pixel() {
        let img = image::RgbaImage::from_pixel(5, 2, image::Rgba([10, 20, 30, 255]));
        let h = super::half(&img);
        assert_eq!((h.width(), h.height()), (2, 1));
        assert_eq!(h.get_pixel(1, 0).0, [10, 20, 30, 255]);
    }
}
