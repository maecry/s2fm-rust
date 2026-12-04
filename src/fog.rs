//! Deadlock's volumetric fog (cs_volumetric_fog.vfx, decompiled): env_volumetric_fog_volume
//! boxes and ellipsoids give density, the map's baked fog irradiance volume (the controller's
//! g_tFogIndirect) lights it, and the view integrates it front to back. Read from the entity
//! lump Source2Viewer decompiles (`default_ents.vents`) and the volume's slices it decodes
//! (`lightmaps/fog/fog_irradiance_volume_zNNN.exr`).

use std::collections::HashMap;
use std::path::Path;

/// One fog volume as the shader reads it (g_FogVolumes): world to unit-box rows (3), then
/// shape (0 box, 1 ellipsoid), strength, falloff exponent, indirect strength (-1: the
/// controller's), then tint (linear) and how much of it replaces the controller's.
pub type Volume = [[f32; 4]; 5];

pub struct Fog {
    /// Extinction per inch at density 1: the controller's FogStrength * 0.0022 (scenesystem
    /// CVolumetricFog, sub_1801A5030).
    pub extinction: f32,
    pub indirect: f32,
    pub tint: [f32; 3],
    /// Inches from the eye the froxels reach (DrawDistance), and the fade in (start, end).
    pub far: f32,
    pub fade: [f32; 2],
    /// The irradiance volume's world box.
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    pub volumes: Vec<Volume>,
}

fn records(text: &str) -> impl Iterator<Item = HashMap<String, String>> + '_ {
    text.split("\n====").map(|rec| {
        rec.lines()
            .filter_map(|l| l.split_once(char::is_whitespace))
            .map(|(k, v)| (k.to_string(), v.trim().trim_matches('"').to_string()))
            .collect()
    })
}

fn nums(s: &str) -> Vec<f32> {
    s.trim_matches(|c| c == '[' || c == ']' || c == '"')
        .split([',', ' '])
        .filter_map(|x| x.trim().parse().ok())
        .collect()
}

/// The master fog controller and every enabled volume, or None without a controller.
pub fn parse(text: &str) -> Option<Fog> {
    let recs: Vec<_> = records(text).collect();
    let class = |r: &HashMap<String, String>| r.get("classname").cloned().unwrap_or_default();
    let c = recs.iter().find(|r| {
        class(r) == "env_volumetric_fog_controller"
            && r.get("StartDisabled").map(String::as_str) != Some("true")
    })?;
    let num = |r: &HashMap<String, String>, k: &str, d: f32| {
        r.get(k).and_then(|v| v.parse().ok()).unwrap_or(d)
    };
    let v3 = |r: &HashMap<String, String>, k: &str| -> Option<[f32; 3]> {
        let n = nums(r.get(k)?);
        (n.len() == 3).then(|| [n[0], n[1], n[2]])
    };
    let colour = |r: &HashMap<String, String>| {
        v3(r, "TintColor").map_or([1.0; 3], |t| {
            t.map(|x| crate::vmat::srgb_to_linear(x / 255.0))
        })
    };
    let origin = v3(c, "origin")?;
    let (mins, maxs) = (v3(c, "box_mins")?, v3(c, "box_maxs")?);
    let lit = c.get("IndirectEnabled").map(String::as_str) != Some("false");
    let mut volumes = Vec::new();
    for r in recs
        .iter()
        .filter(|r| class(r) == "env_volumetric_fog_volume")
    {
        if r.get("StartDisabled").map(String::as_str) == Some("true") {
            continue;
        }
        let (Some(o), Some(a), Some(lo), Some(hi)) = (
            v3(r, "origin"),
            v3(r, "angles"),
            v3(r, "box_mins"),
            v3(r, "box_maxs"),
        ) else {
            continue;
        };
        let flag = |k: &str| r.get(k).map(String::as_str) == Some("true");
        volumes.push(volume(
            o,
            a[1],
            lo,
            hi,
            [
                num(r, "Shape", 0.0),
                num(r, "FogStrength", 1.0),
                num(r, "FalloffExponent", 1.0),
                if flag("OverrideFogIndirectStrength") {
                    num(r, "FogIndirectStrength", 1.0)
                } else {
                    -1.0
                },
            ],
            colour(r),
            if flag("OverrideTintColor") { 1.0 } else { 0.0 },
        ));
    }
    Some(Fog {
        extinction: num(c, "FogStrength", 1.0) * 0.0022,
        indirect: if lit {
            num(c, "IndirectStrength", 1.0)
        } else {
            0.0
        },
        tint: colour(c),
        far: num(c, "DrawDistance", 6500.0),
        fade: [num(c, "FadeInStart", 0.0), num(c, "FadeInEnd", 0.0)],
        lo: std::array::from_fn(|k| origin[k] + mins[k]),
        hi: std::array::from_fn(|k| origin[k] + maxs[k]),
        volumes,
    })
}

/// A volume's world to unit-box rows: local = Rz(-yaw) (p - origin), then (local - mins) / size.
/// shortcut: yaw only; give pitch and roll if a tilted fog volume shows up.
fn volume(
    o: [f32; 3],
    yaw: f32,
    lo: [f32; 3],
    hi: [f32; 3],
    p: [f32; 4],
    tint: [f32; 3],
    amount: f32,
) -> Volume {
    let (s, c) = (-yaw).to_radians().sin_cos();
    let rot = [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]];
    let row = |k: usize| {
        let size = (hi[k] - lo[k]).max(1e-3);
        let r = rot[k];
        let off = -(r[0] * o[0] + r[1] * o[1] + r[2] * o[2]) - lo[k];
        [r[0] / size, r[1] / size, r[2] / size, off / size]
    };
    [
        row(0),
        row(1),
        row(2),
        p,
        [tint[0], tint[1], tint[2], amount],
    ]
}

/// A 3D texture: width, height, depth and its texel bytes.
pub type Volume3 = (u32, u32, u32, Vec<u8>);

/// The irradiance volume's slices (`<dir>/fog_irradiance_volume_zNNN.exr`, z from 0), packed as
/// Rg11b10Ufloat texels: width, height, depth and the bytes. None when absent.
pub fn load_volume(dir: &Path) -> Result<Option<Volume3>, String> {
    let path = |z: usize| dir.join(format!("fog_irradiance_volume_z{z:03}.exr"));
    let depth = (0..).take_while(|&z| path(z).exists()).count();
    if depth == 0 {
        return Ok(None);
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut slices: Vec<(usize, u32, u32, Vec<u8>)> = std::thread::scope(|sc| {
        let jobs: Vec<_> = (0..threads)
            .map(|_| {
                sc.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let z = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if z >= depth {
                            break out;
                        }
                        out.push(image::open(path(z)).map(|img| {
                            let img = img.into_rgb32f();
                            let px = img.pixels().flat_map(|p| pack(p.0).to_le_bytes()).collect();
                            (z, img.width(), img.height(), px)
                        }));
                    }
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().unwrap_or_default())
            .collect::<Result<_, _>>()
    })
    .map_err(|e: image::ImageError| format!("{}: {e}", dir.display()))?;
    slices.sort_by_key(|s| s.0);
    let (w, h) = (slices[0].1, slices[0].2);
    let bytes = slices.into_iter().flat_map(|s| s.3).collect();
    Ok(Some((w, h, depth as u32, bytes)))
}

/// An RGB colour as Rg11b10Ufloat (truncated; negatives and NaN to 0).
fn pack(c: [f32; 3]) -> u32 {
    let small = |x: f32, mant: u32| -> u32 {
        if x.is_nan() || x <= 0.0 {
            return 0;
        }
        let b = x.to_bits();
        let e = ((b >> 23) & 0xff) as i32 - 127 + 15;
        if e >= 31 {
            return (30 << mant) | ((1 << mant) - 1);
        }
        if e <= 0 {
            return 0;
        }
        ((e as u32) << mant) | ((b & 0x7f_ffff) >> (23 - mant))
    };
    small(c[0], 6) | (small(c[1], 6) << 11) | (small(c[2], 5) << 22)
}

#[cfg(test)]
mod tests {
    use super::{pack, parse};

    #[test]
    fn rg11b10_keeps_exponent_and_top_mantissa() {
        // 1.0 = exponent 15, mantissa 0; 0.75 = exponent 14, top mantissa bit set.
        assert_eq!(pack([1.0, 0.0, 0.0]), 15 << 6);
        assert_eq!(pack([0.0, 0.75, 0.0]), ((14 << 6) | 32) << 11);
        assert_eq!(pack([0.0, 0.0, 1.0]), (15 << 5) << 22);
        assert_eq!(pack([-1.0, f32::NAN, 0.0]), 0);
    }

    #[test]
    fn volumes_map_their_box_to_the_unit_cube() {
        let text = "====0====\nclassname \"env_volumetric_fog_controller\"\nFogStrength 2.0\n\
            origin [ 10.0, 0.0, 0.0 ]\nbox_mins \"-10 -10 -10\"\nbox_maxs \"10 10 10\"\n\
            ====1====\nclassname \"env_volumetric_fog_volume\"\nFogStrength 0.5\nShape 1\n\
            origin [ 100.0, 0.0, 0.0 ]\nangles [ 0.0, 90.0, 0.0 ]\n\
            box_mins [ -10.0, -20.0, -5.0 ]\nbox_maxs [ 10.0, 20.0, 5.0 ]\n";
        let f = parse(text).unwrap();
        assert!((f.extinction - 0.0044).abs() < 1e-6);
        assert_eq!((f.lo, f.hi), ([0.0, -10.0, -10.0], [20.0, 10.0, 10.0]));
        let v = &f.volumes[0];
        let at = |p: [f32; 3]| {
            v[..3]
                .iter()
                .map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3])
                .collect::<Vec<_>>()
        };
        let c = at([100.0, 0.0, 0.0]);
        assert!(c.iter().all(|x| (x - 0.5).abs() < 1e-5), "{c:?}");
        // Yawed 90 degrees: world +y is the box's local +x.
        assert!((at([100.0, 10.0, 0.0])[0] - 1.0).abs() < 1e-5);
        assert_eq!(v[3][..3], [1.0, 0.5, 1.0]);
        assert_eq!(v[3][3], -1.0);
    }
}
