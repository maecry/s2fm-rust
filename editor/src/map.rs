//! Map preview: loads a map's glTF export (Source2Viewer output: glTF = Source (y, z, x) meters)
//! into one flat-shaded mesh in Source inches, and draws it in the viewport with wgpu and a
//! depth buffer.

use eframe::egui_wgpu::{self, wgpu, wgpu::util::DeviceExt};
use serde_json::Value as Json;
use std::path::{Path, PathBuf};

/// Vertex: Source-inch position, normal, colour.
pub const STRIDE: usize = 9;

#[derive(Default)]
pub struct MapMesh {
    pub verts: Vec<f32>,
    pub indices: Vec<u32>,
}

impl MapMesh {
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}

/// The glTF exports to preview for map `maps/<name>.vmap`: every `.gltf` in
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

/// Average colour of a PNG (8-bit sRGB), sampling about 64x64 pixels.
fn average(path: &Path) -> Option<[f32; 3]> {
    let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut dec = png::Decoder::new(file);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let ch = info.color_type.samples();
    let (w, h) = (info.width as usize, info.height as usize);
    let (sx, sy) = ((w / 64).max(1), (h / 64).max(1));
    let mut sum = [0f64; 3];
    let mut n = 0f64;
    for y in (0..h).step_by(sy) {
        for x in (0..w).step_by(sx) {
            let px = &buf[y * info.line_size + x * ch..];
            let rgb = if ch >= 3 {
                [px[0], px[1], px[2]]
            } else {
                [px[0]; 3]
            };
            for k in 0..3 {
                sum[k] += rgb[k] as f64;
            }
            n += 1.0;
        }
    }
    (n > 0.0).then(|| sum.map(|v| (v / n / 255.0) as f32))
}

/// A material's flat colour: its base colour texture's average times its factor, or a guess
/// from its name when it has no readable texture.
/// shortcut: one colour per material, no UV texturing; texture the mesh when the preview must
/// match the game's look.
fn material_color(mat: &Json, tex: Option<[f32; 3]>) -> [f32; 3] {
    let f = |i: usize| {
        mat["pbrMetallicRoughness"]["baseColorFactor"][i]
            .as_f64()
            .unwrap_or(1.0) as f32
    };
    let c = tex.unwrap_or_else(|| tint(mat["name"].as_str().unwrap_or("")));
    [c[0] * f(0), c[1] * f(1), c[2] * f(2)]
}

/// The base colour image file of each material, by material index.
fn base_images(g: &Gltf, gltf: &Path) -> Vec<Option<PathBuf>> {
    g.json["materials"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| {
            m["pbrMetallicRoughness"]["baseColorTexture"]["index"]
                .as_u64()
                .and_then(|t| g.json["textures"][t as usize]["source"].as_u64())
                .and_then(|i| g.json["images"][i as usize]["uri"].as_str())
                .map(|uri| gltf.with_file_name(uri))
        })
        .collect()
}

/// Image averages, remembered across files and runs (decoding 4K PNGs is the slow part).
pub type Averages = std::collections::HashMap<PathBuf, Option<[f32; 3]>>;

/// Fills `cache` for every image in `paths`, decoding the missing ones on all cores.
fn fill_averages(paths: &[PathBuf], cache: &mut Averages) {
    let mut todo: Vec<&PathBuf> = paths.iter().filter(|p| !cache.contains_key(*p)).collect();
    todo.sort();
    todo.dedup();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = todo.len().div_ceil(threads).max(1);
    let found: Vec<(PathBuf, Option<[f32; 3]>)> = std::thread::scope(|sc| {
        let jobs: Vec<_> = todo
            .chunks(chunk)
            .map(|c| {
                sc.spawn(move || {
                    c.iter()
                        .map(|p| ((*p).clone(), average(p)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().unwrap_or_default())
            .collect()
    });
    cache.extend(found);
}

fn cache_path() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .with_file_name("s2fm-map-colors.json"),
    )
}

fn load_cache() -> Averages {
    let text = cache_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    serde_json::from_str::<Vec<(PathBuf, Option<[f32; 3]>)>>(&text)
        .map(|v| v.into_iter().collect())
        .unwrap_or_default()
}

fn save_cache(cache: &Averages) {
    let list: Vec<_> = cache.iter().collect();
    if let (Some(p), Ok(text)) = (cache_path(), serde_json::to_string(&list)) {
        // shortcut: a failed cache write only makes the next load slower
        let _ = std::fs::write(p, text);
    }
}

fn tint(material: &str) -> [f32; 3] {
    let m = material.to_lowercase();
    let pick: &[(&str, [f32; 3])] = &[
        ("brick", [0.55, 0.30, 0.24]),
        ("wood", [0.50, 0.36, 0.24]),
        ("shrub", [0.25, 0.42, 0.22]),
        ("grass", [0.30, 0.45, 0.22]),
        ("tree", [0.28, 0.40, 0.22]),
        ("foliage", [0.28, 0.42, 0.22]),
        ("gold", [0.75, 0.60, 0.25]),
        ("metal", [0.45, 0.48, 0.52]),
        ("pipe", [0.42, 0.42, 0.44]),
        ("asphalt", [0.22, 0.22, 0.24]),
        ("road", [0.24, 0.24, 0.26]),
        ("curb", [0.50, 0.50, 0.50]),
        ("stone", [0.58, 0.55, 0.50]),
        ("tile", [0.55, 0.53, 0.50]),
        ("concrete", [0.52, 0.52, 0.50]),
        ("sign", [0.70, 0.55, 0.30]),
        ("graffiti", [0.55, 0.35, 0.55]),
        ("candle", [0.85, 0.75, 0.55]),
        ("lamp", [0.90, 0.80, 0.55]),
        ("black", [0.08, 0.08, 0.08]),
    ];
    pick.iter()
        .find(|(k, _)| m.contains(k))
        .map_or([0.55, 0.55, 0.56], |p| p.1)
}

fn mat_mul(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut o = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    o
}

/// A node's local matrix (column-major), from `matrix` or translation/rotation/scale.
fn local(node: &Json) -> [f64; 16] {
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

struct Gltf {
    json: Json,
    buffers: Vec<Vec<u8>>,
}

impl Gltf {
    fn load(path: &Path) -> Result<Gltf, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let json: Json =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut buffers = Vec::new();
        for b in json["buffers"].as_array().into_iter().flatten() {
            let uri = b["uri"]
                .as_str()
                .ok_or("embedded glTF buffers are not supported")?;
            let p = path.with_file_name(uri);
            buffers.push(std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?);
        }
        Ok(Gltf { json, buffers })
    }

    /// An accessor's elements as f64 (any component type), `n` components each.
    fn read(&self, acc: usize) -> Option<(Vec<f64>, usize)> {
        let a = &self.json["accessors"][acc];
        let n = match a["type"].as_str()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => return None,
        };
        let ct = a["componentType"].as_u64()?;
        let size = match ct {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => return None,
        };
        let bv = &self.json["bufferViews"][a["bufferView"].as_u64()? as usize];
        let buf = self.buffers.get(bv["buffer"].as_u64()? as usize)?;
        let start = bv["byteOffset"].as_u64().unwrap_or(0) as usize
            + a["byteOffset"].as_u64().unwrap_or(0) as usize;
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
}

/// Appends a glTF file's opaque triangles to `mesh`, converted to Source inches.
pub fn append(mesh: &mut MapMesh, path: &Path, cache: &mut Averages) -> Result<(), String> {
    let g = Gltf::load(path)?;
    let j = &g.json;
    let ident = local(&Json::Null);
    let images = base_images(&g, path);
    fill_averages(&images.iter().flatten().cloned().collect::<Vec<_>>(), cache);
    let colors: Vec<[f32; 3]> = j["materials"]
        .as_array()
        .into_iter()
        .flatten()
        .zip(&images)
        .map(|(m, img)| {
            material_color(
                m,
                img.as_ref().and_then(|p| cache.get(p).copied().flatten()),
            )
        })
        .collect();
    let mut stack: Vec<(usize, [f64; 16])> = j["scenes"][j["scene"].as_u64().unwrap_or(0) as usize]
        ["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_u64().map(|n| (n as usize, ident)))
        .collect();
    while let Some((ni, parent)) = stack.pop() {
        let node = &j["nodes"][ni];
        let m = mat_mul(&parent, &local(node));
        for c in node["children"].as_array().into_iter().flatten() {
            if let Some(c) = c.as_u64() {
                stack.push((c as usize, m));
            }
        }
        let Some(mi) = node["mesh"].as_u64() else {
            continue;
        };
        for p in j["meshes"][mi as usize]["primitives"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if p["mode"].as_u64().unwrap_or(4) != 4 {
                continue;
            }
            let mat = p["material"].as_u64().map(|i| &j["materials"][i as usize]);
            if mat.is_some_and(|m| m["alphaMode"] == "BLEND") {
                continue; // glass and effects would hide the scene
            }
            let Some((pos, 3)) = p["attributes"]["POSITION"]
                .as_u64()
                .and_then(|a| g.read(a as usize))
            else {
                continue;
            };
            let normals = p["attributes"]["NORMAL"]
                .as_u64()
                .and_then(|a| g.read(a as usize));
            let vcolors = p["attributes"]["COLOR_0"]
                .as_u64()
                .and_then(|a| g.read(a as usize));
            let base = p["material"]
                .as_u64()
                .and_then(|i| colors.get(i as usize).copied())
                .unwrap_or_else(|| tint(""));
            let first = (mesh.verts.len() / STRIDE) as u32;
            let count = pos.len() / 3;
            for v in 0..count {
                let tp = |x: f64, y: f64, z: f64, w: f64| {
                    [
                        m[0] * x + m[4] * y + m[8] * z + m[12] * w,
                        m[1] * x + m[5] * y + m[9] * z + m[13] * w,
                        m[2] * x + m[6] * y + m[10] * z + m[14] * w,
                    ]
                };
                let w = tp(pos[v * 3], pos[v * 3 + 1], pos[v * 3 + 2], 1.0);
                let n = match &normals {
                    Some((n, 3)) => tp(n[v * 3], n[v * 3 + 1], n[v * 3 + 2], 0.0),
                    _ => [0.0, 1.0, 0.0],
                };
                let c = match &vcolors {
                    Some((c, k @ (3 | 4))) => [0, 1, 2].map(|i| base[i] * c[v * k + i] as f32),
                    _ => base,
                };
                // glTF meters (y, z, x) -> Source inches (x, y, z).
                mesh.verts.extend([
                    (w[2] / 0.0254) as f32,
                    (w[0] / 0.0254) as f32,
                    (w[1] / 0.0254) as f32,
                    n[2] as f32,
                    n[0] as f32,
                    n[1] as f32,
                    c[0],
                    c[1],
                    c[2],
                ]);
            }
            match p["indices"].as_u64().and_then(|a| g.read(a as usize)) {
                Some((idx, 1)) => mesh.indices.extend(idx.iter().map(|&i| first + i as u32)),
                _ => mesh.indices.extend(first..first + count as u32),
            }
        }
    }
    Ok(())
}

pub fn load(files: &[PathBuf]) -> Result<MapMesh, String> {
    let mut mesh = MapMesh::default();
    let mut cache = load_cache();
    let before = cache.len();
    for f in files {
        append(&mut mesh, f, &mut cache)?;
    }
    if cache.len() != before {
        save_cache(&cache);
    }
    Ok(mesh)
}

const SHADER: &str = r#"
struct U { r0: vec4<f32>, r1: vec4<f32>, r2: vec4<f32>, r3: vec4<f32>, light: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) n: vec3<f32>, @location(1) c: vec3<f32> };
@vertex fn vs(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) c: vec3<f32>) -> VO {
    let q = vec4<f32>(p, 1.0);
    var o: VO;
    o.pos = vec4<f32>(dot(u.r0, q), dot(u.r1, q), dot(u.r2, q), dot(u.r3, q));
    o.n = n;
    o.c = c;
    return o;
}
@fragment fn fs(i: VO) -> @location(0) vec4<f32> {
    let n = normalize(i.n);
    let d = abs(dot(n, normalize(u.light.xyz)));
    let hemi = 0.5 + 0.5 * n.z;
    return vec4<f32>(i.c * (0.22 + 0.18 * hemi + 0.6 * d), 1.0);
}
"#;

/// GPU copy of the map, kept in egui-wgpu's callback resources.
pub struct MapGpu {
    pipeline: wgpu::RenderPipeline,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    count: u32,
}

/// Uploads `mesh`, replacing any map already on the GPU.
pub fn upload(rs: &egui_wgpu::RenderState, mesh: &MapMesh) {
    let device = &rs.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("map"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let ubuf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("map uniforms"),
        size: 80,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("map"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("map"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: ubuf.as_entire_binding(),
        }],
    });
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("map"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("map"),
        layout: Some(&pl),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: (STRIDE * 4) as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &attrs,
            })],
        },
        // Source culls back faces; the (y, z, x) axis swap keeps glTF CCW winding.
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(rs.target_format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let bytes = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("map vertices"),
        contents: &bytes(&mesh.verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let ibuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("map indices"),
        contents: &mesh
            .indices
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<u8>>(),
        usage: wgpu::BufferUsages::INDEX,
    });
    rs.renderer.write().callback_resources.insert(MapGpu {
        pipeline,
        vbuf,
        ibuf,
        ubuf,
        bind,
        count: mesh.indices.len() as u32,
    });
}

/// One frame of the map: the clip-space rows of the view (see `View::clip_rows`).
pub struct MapPaint {
    pub rows: [[f32; 4]; 4],
}

impl egui_wgpu::CallbackTrait for MapPaint {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        res: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = res.get::<MapGpu>() {
            let mut data: Vec<f32> = self.rows.concat();
            data.extend([0.3, -0.5, 0.8, 0.0]);
            let bytes: Vec<u8> = data.iter().flat_map(|x| x.to_le_bytes()).collect();
            queue.write_buffer(&gpu.ubuf, 0, &bytes);
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        res: &egui_wgpu::CallbackResources,
    ) {
        if let Some(gpu) = res.get::<MapGpu>() {
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, &gpu.bind, &[]);
            pass.set_vertex_buffer(0, gpu.vbuf.slice(..));
            pass.set_index_buffer(gpu.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..gpu.count, 0, 0..1);
        }
    }
}

use eframe::egui;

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
}

#[cfg(test)]
mod real_map {
    /// Run with `cargo test --release -- --ignored --nocapture` where the dl_midtown export exists.
    #[test]
    #[ignore = "needs the dl_midtown glTF export"]
    fn midtown_loads_around_violets_spot() {
        let assets = std::path::Path::new("G:/Projects/short-video-maker/assets");
        let files = super::files_for(assets, "maps/dl_midtown.vmap");
        println!("{files:?}");
        let t = std::time::Instant::now();
        let mesh = super::load(&files).unwrap_or_default();
        println!("{} triangles in {:?}", mesh.triangles(), t.elapsed());
        let cache = super::load_cache();
        let read = cache.values().filter(|c| c.is_some()).count();
        println!(
            "{} images, {read} read, cache {:?}",
            cache.len(),
            super::cache_path()
        );
        assert!(read > 100, "base colour textures were not read");
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in mesh.verts.chunks(super::STRIDE) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        println!("bounds {lo:?} {hi:?}");
        // Violet's spot on the truck in the probe session.
        let spot = [-355.66f32, -355.66, 315.42];
        assert!((0..3).all(|k| lo[k] <= spot[k] && spot[k] <= hi[k]));
    }
}

#[cfg(test)]
mod ray_debug {
    fn hit(o: [f32; 3], d: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Option<f32> {
        let sub = |x: [f32; 3], y: [f32; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
        let cr = |x: [f32; 3], y: [f32; 3]| {
            [
                x[1] * y[2] - x[2] * y[1],
                x[2] * y[0] - x[0] * y[2],
                x[0] * y[1] - x[1] * y[0],
            ]
        };
        let dt = |x: [f32; 3], y: [f32; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
        let (e1, e2) = (sub(b, a), sub(c, a));
        let p = cr(d, e2);
        let det = dt(e1, p);
        if det.abs() < 1e-9 {
            return None;
        }
        let t0 = sub(o, a);
        let u = dt(t0, p) / det;
        let q = cr(t0, e1);
        let v = dt(d, q) / det;
        let t = dt(e2, q) / det;
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
    }

    #[test]
    #[ignore = "needs the dl_midtown glTF export"]
    fn what_the_probe_camera_sees() {
        let assets = std::path::Path::new("G:/Projects/short-video-maker/assets");
        for file in super::files_for(assets, "maps/dl_midtown.vmap") {
            let mesh = super::load(std::slice::from_ref(&file)).unwrap_or_default();
            let v = |i: u32| {
                let k = i as usize * super::STRIDE;
                [mesh.verts[k], mesh.verts[k + 1], mesh.verts[k + 2]]
            };
            let eye = [-500.0f32, -500.0, 500.0];
            for target in [
                [0.0f32, 0.0, 0.0],
                [-355.66, -355.66, 315.42],
                [-355.66, -355.66, 0.0],
            ] {
                let d = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let d = d.map(|x| x / l);
                let mut best: Option<(f32, usize)> = None;
                for (k, t) in mesh.indices.chunks(3).enumerate() {
                    if let Some(h) = hit(eye, d, v(t[0]), v(t[1]), v(t[2]))
                        && best.is_none_or(|b| h < b.0)
                    {
                        best = Some((h, k));
                    }
                }
                let info = best.map(|(h, k)| {
                    let i = mesh.indices[k * 3] as usize * super::STRIDE;
                    (h, &mesh.verts[i..i + super::STRIDE])
                });
                println!("{:?} -> {target:?}: {info:?}", file.file_name());
            }
        }
    }
}
