//! Source 2 light probe volumes (env_combined_light_probe_volume): the baked light that
//! props and characters get instead of a lightmap. Each volume is a box (origin, yaw,
//! box_mins/maxs, in inches) holding a size_x * size_y * size_z grid of probes, stored at
//! light_probe_atlas_x/y/z of one atlas. A probe is an ambient cube: six RGB irradiances,
//! faces +X +Y +Z -X -Y -Z, each face a block of `depth` slices (Source2Viewer lighting_lpv.slang).

use std::collections::HashMap;
use std::path::Path;

pub struct Volume {
    origin: [f64; 3],
    yaw: f64,
    mins: [f64; 3],
    maxs: [f64; 3],
    size: [usize; 3],
    atlas: [usize; 3],
}

impl Volume {
    /// Position in probe units of the volume's grid (0 = first probe centre), if inside.
    fn grid(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        let d = [
            p[0] - self.origin[0],
            p[1] - self.origin[1],
            p[2] - self.origin[2],
        ];
        let (s, c) = (-self.yaw).to_radians().sin_cos();
        let l = [d[0] * c - d[1] * s, d[0] * s + d[1] * c, d[2]];
        let mut g = [0.0; 3];
        for k in 0..3 {
            if l[k] < self.mins[k] || l[k] > self.maxs[k] {
                return None;
            }
            let t = (l[k] - self.mins[k]) / (self.maxs[k] - self.mins[k]);
            g[k] = (t * self.size[k] as f64 - 0.5).clamp(0.0, self.size[k] as f64 - 1.0);
        }
        Some(g)
    }

    fn volume(&self) -> f64 {
        (0..3).map(|k| self.maxs[k] - self.mins[k]).product()
    }
}

/// The probe volumes of an entity lump decompiled by Source2Viewer (`default_ents.vents`):
/// records split by `====N====` lines, one `key  value` per line. Smallest first, so the
/// detailed volume wins where volumes overlap.
pub fn volumes(text: &str) -> Vec<Volume> {
    let mut out = Vec::new();
    for rec in text.split("\n====") {
        let mut kv = HashMap::new();
        for line in rec.lines() {
            if let Some((k, v)) = line.split_once(char::is_whitespace) {
                kv.insert(k.to_ascii_lowercase(), v.trim().to_string());
            }
        }
        if kv.get("classname").map(String::as_str) != Some("\"env_combined_light_probe_volume\"")
            || !kv
                .get("lightprobetexture")
                .is_some_and(|t| t.contains("env_light_probe_volume_atlas.vtex"))
        {
            continue;
        }
        let v3 = |k: &str| -> Option<[f64; 3]> {
            let s = kv.get(k)?.trim_matches(|c| c == '[' || c == ']');
            let n: Vec<f64> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (n.len() == 3).then(|| [n[0], n[1], n[2]])
        };
        let n = |k: &str| kv.get(k).and_then(|v| v.parse::<usize>().ok());
        let (Some(origin), Some(angles), Some(mins), Some(maxs)) =
            (v3("origin"), v3("angles"), v3("box_mins"), v3("box_maxs"))
        else {
            continue;
        };
        let (Some(sx), Some(sy), Some(sz), Some(ax), Some(ay), Some(az)) = (
            n("light_probe_size_x"),
            n("light_probe_size_y"),
            n("light_probe_size_z"),
            n("light_probe_atlas_x"),
            n("light_probe_atlas_y"),
            n("light_probe_atlas_z"),
        ) else {
            continue;
        };
        out.push(Volume {
            origin,
            yaw: angles[1],
            mins,
            maxs,
            size: [sx, sy, sz],
            atlas: [ax, ay, az],
        });
    }
    out.sort_by(|a, b| a.volume().total_cmp(&b.volume()));
    out
}

/// The atlas slices a set of volumes needs, loaded: slice index -> (width, RGB texels).
/// One atlas slice: width and RGB texels.
type Slice = (usize, Vec<[f32; 3]>);

pub struct Atlas {
    depth: usize,
    slices: HashMap<usize, Slice>,
}

impl Atlas {
    /// Loads `<dir>/env_light_probe_volume_atlas_zNNN.exr` for every probe layer of `vols`
    /// (all six faces); `layers` is the atlas depth in probes (slices / 6).
    pub fn load(dir: &Path, vols: &[&Volume], layers: usize) -> Result<Atlas, String> {
        let mut want: Vec<usize> = vols
            .iter()
            .flat_map(|v| v.atlas[2]..v.atlas[2] + v.size[2])
            .flat_map(|z| (0..6).map(move |f| f * layers + z))
            .collect();
        want.sort();
        want.dedup();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let next = std::sync::atomic::AtomicUsize::new(0);
        let loaded: Vec<Result<(usize, Slice), String>> = std::thread::scope(|sc| {
            let jobs: Vec<_> = (0..threads)
                .map(|_| {
                    sc.spawn(|| {
                        let mut out = Vec::new();
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(&z) = want.get(i) else { break out };
                            let p = dir.join(format!("env_light_probe_volume_atlas_z{z:03}.exr"));
                            out.push(
                                image::open(&p)
                                    .map(|img| {
                                        let img = img.into_rgb32f();
                                        (
                                            z,
                                            (
                                                img.width() as usize,
                                                img.pixels().map(|p| p.0).collect(),
                                            ),
                                        )
                                    })
                                    .map_err(|e| format!("{}: {e}", p.display())),
                            );
                        }
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().unwrap_or_default())
                .collect()
        });
        Ok(Atlas {
            depth: layers,
            slices: loaded.into_iter().collect::<Result<_, _>>()?,
        })
    }

    fn texel(&self, slice: usize, x: usize, y: usize) -> [f32; 3] {
        self.slices
            .get(&slice)
            .and_then(|(w, px)| px.get(y * w + x).copied())
            .unwrap_or_default()
    }

    /// `vols` as the fragment shader samples them per pixel (render.rs `probe_irr`), in the same
    /// order: per volume four vec4s (origin, cos -yaw; mins, sin -yaw; maxs, first texel as
    /// bits; size), and their texels, face, z, y, x, each two u32 of packed f16 (r g, b 0).
    pub fn gpu(&self, vols: &[&Volume]) -> (Vec<f32>, Vec<u32>) {
        let (mut table, mut data) = (Vec::new(), Vec::new());
        for v in vols {
            let (s, c) = (-v.yaw).to_radians().sin_cos();
            let f = |a: [f64; 3], w: f32| [a[0] as f32, a[1] as f32, a[2] as f32, w];
            table.extend(f(v.origin, c as f32));
            table.extend(f(v.mins, s as f32));
            table.extend(f(v.maxs, f32::from_bits((data.len() / 2) as u32)));
            table.extend(f(v.size.map(|x| x as f64), 0.0));
            for face in 0..6 {
                for z in 0..v.size[2] {
                    for y in 0..v.size[1] {
                        for x in 0..v.size[0] {
                            let t = self.texel(
                                face * self.depth + v.atlas[2] + z,
                                v.atlas[0] + x,
                                v.atlas[1] + y,
                            );
                            let h = |x: f32| half::f16::from_f32(x).to_bits() as u32;
                            data.extend([h(t[0]) | h(t[1]) << 16, h(t[2])]);
                        }
                    }
                }
            }
        }
        (table, data)
    }

    /// Irradiance at `p` (inches) for a surface facing `n` (unit): the six faces of the
    /// trilinearly blended probe, weighted by the squared normal. None outside every volume.
    pub fn sample(&self, vols: &[&Volume], p: [f64; 3], n: [f64; 3]) -> Option<[f32; 3]> {
        let (v, g) = vols.iter().find_map(|v| Some((v, v.grid(p)?)))?;
        let mut out = [0.0f32; 3];
        for (k, nk) in n.into_iter().enumerate() {
            let face = if nk >= 0.0 { k } else { k + 3 };
            let w = (nk * nk) as f32;
            if w == 0.0 {
                continue;
            }
            let i = g.map(|x| x.floor() as usize);
            let f = [0, 1, 2].map(|j| (g[j] - i[j] as f64) as f32);
            for corner in 0..8 {
                let o = [corner & 1, (corner >> 1) & 1, (corner >> 2) & 1];
                let c: [usize; 3] = std::array::from_fn(|j| (i[j] + o[j]).min(v.size[j] - 1));
                let cw: f32 = (0..3)
                    .map(|j| if o[j] == 1 { f[j] } else { 1.0 - f[j] })
                    .product();
                let t = self.texel(
                    face * self.depth + v.atlas[2] + c[2],
                    v.atlas[0] + c[0],
                    v.atlas[1] + c[1],
                );
                for ch in 0..3 {
                    out[ch] += t[ch] * cw * w;
                }
            }
        }
        Some(out)
    }
}

/// The volumes whose box (as a sphere around it, for any yaw) touches the box `lo`..`hi`.
pub fn touching(vols: &[Volume], lo: [f64; 3], hi: [f64; 3]) -> Vec<&Volume> {
    vols.iter()
        .filter(|v| {
            let r = (0..3)
                .map(|k| v.mins[k].abs().max(v.maxs[k].abs()).powi(2))
                .sum::<f64>()
                .sqrt();
            (0..3).all(|k| v.origin[k] + r >= lo[k] && v.origin[k] - r <= hi[k])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    const LUMP: &str = "====1====\nbox_maxs                       [ 100.0, 100.0, 100.0 ]
box_mins                       [ -100.0, -100.0, -100.0 ]
lightprobetexture              resource_name:\"maps/x/lightmaps/env_light_probe_volume_atlas.vtex\"
classname                      \"env_combined_light_probe_volume\"
origin                         [ 1000.0, 0.0, 0.0 ]
angles                         [ 0.0, 90.0, 0.0 ]
light_probe_size_x             2
light_probe_size_y             4
light_probe_size_z             1
light_probe_atlas_x            3
light_probe_atlas_Y            5
light_probe_atlas_Z            7

====2====
classname                      \"light_omni2\"
";

    #[test]
    fn reads_volumes_and_finds_the_probe() {
        let vols = super::volumes(LUMP);
        assert_eq!(vols.len(), 1);
        assert_eq!((vols[0].size, vols[0].atlas), ([2, 4, 1], [3, 5, 7]));
        // Yawed 90: world +Y is the volume's +X. A point near the volume's +X face, centre in y.
        let g = vols[0].grid([1000.0, 99.0, 0.0]).unwrap();
        assert!((g[0] - 1.0).abs() < 1e-9 && (g[1] - 1.5).abs() < 1e-9);
        assert!(vols[0].grid([1200.0, 0.0, 0.0]).is_none());
    }

    #[test]
    fn faces_follow_the_normal() {
        let vols = super::volumes(LUMP);
        let vols: Vec<&super::Volume> = vols.iter().collect();
        // One probe layer: atlas depth 10, so face f's slice is f * 10 + 7.
        let mut slices = std::collections::HashMap::new();
        for f in 0..6usize {
            slices.insert(f * 10 + 7, (8, vec![[f as f32, 0.0, 0.0]; 8 * 10]));
        }
        let atlas = super::Atlas { depth: 10, slices };
        let up = atlas
            .sample(&vols, [1000.0, 0.0, 0.0], [0.0, 0.0, 1.0])
            .unwrap();
        let down = atlas
            .sample(&vols, [1000.0, 0.0, 0.0], [0.0, 0.0, -1.0])
            .unwrap();
        assert_eq!((up[0], down[0]), (2.0, 5.0));
    }

    #[test]
    fn gpu_layout_is_face_z_y_x() {
        let vols = super::volumes(LUMP);
        let vols: Vec<&super::Volume> = vols.iter().collect();
        let mut slices = std::collections::HashMap::new();
        for f in 0..6usize {
            slices.insert(f * 10 + 7, (8, vec![[f as f32, 0.0, 0.0]; 8 * 10]));
        }
        let (table, data) = super::Atlas { depth: 10, slices }.gpu(&vols);
        // One volume: four vec4s, its texels from 0; 2 x 4 x 1 probes, six faces.
        assert_eq!((table.len(), table[11].to_bits(), table[12]), (16, 0, 2.0));
        assert_eq!(data.len(), 2 * 2 * 4 * 6);
        // Face 5's first probe: red 5.0 as f16 in the low half.
        let red = data[2 * 2 * 4 * 5] & 0xffff;
        assert_eq!(half::f16::from_bits(red as u16).to_f32(), 5.0);
    }
}
