#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! s2fm-editor: a Source 2 Filmmaker-style editor for shot descriptions.
//! Layout and colours follow S2FM (sampled from its window); it edits `shot.json` and builds
//! the session with `s2fm::shot`, which SFM then opens and renders.
//!
//! usage: s2fm-editor [shot.json] [--template <template.dmx>]

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};
mod map;
mod preview;
mod project;

use s2fm::bake::{Clip, Glb, Joint, pose};
use s2fm::dmx;
use s2fm::shot::{self, Camera, ClipAt, Hero, Particle, Shot};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const fn rgb(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}
const MENU: Color32 = rgb(0x373737);
const LIST: Color32 = rgb(0x262627);
const TABBAR: Color32 = rgb(0x2a2a2a);
const VP_HEAD: Color32 = rgb(0x262626);
const VP_TOOLS: Color32 = rgb(0x2e2e2e);
const TL_TOOLS: Color32 = rgb(0x363636);
const RULER: Color32 = rgb(0x505050);
const SECTION: Color32 = rgb(0x28282d);
const PICTURE: Color32 = rgb(0x3e3e6b);
const SHOT_BAR: Color32 = rgb(0xeec94b);
const SHOT_BLOCK: Color32 = rgb(0x3f3d7d);
const SPLITTER: Color32 = rgb(0x242425);
const ACTIVE_TAB: Color32 = rgb(0x344c57);
const TEXT: Color32 = rgb(0xd4dade);
const DIM: Color32 = rgb(0x9ca6ac);
const MODEL: Color32 = rgb(0x5fae4e);
const PARTICLE: Color32 = rgb(0xc8483c);
const CLIP: Color32 = rgb(0x4e6f8e);
const PLAYHEAD: Color32 = rgb(0xe8763a);
const FPS: f64 = 24.0;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut app = Editor::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--template" => {
                if let Some(t) = it.next() {
                    app.set_template(PathBuf::from(t));
                }
            }
            "--game" => {
                if let Some(t) = it.next() {
                    app.set_game(PathBuf::from(t));
                }
            }
            "--assets" => {
                if let Some(t) = it.next() {
                    app.set_assets(PathBuf::from(t));
                }
            }
            p if Path::new(p)
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("s2fm")) =>
            {
                if let Err(e) = app.open_project(PathBuf::from(p)) {
                    app.status = e;
                }
            }
            p => app.open(PathBuf::from(p)),
        }
    }
    app.restore();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1600.0, 950.0])
            .with_title("S2FM Editor"),
        depth_buffer: 32,
        ..Default::default()
    };
    eframe::run_native(
        "s2fm-editor",
        options,
        Box::new(|cc| {
            style(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = LIST;
    v.window_fill = MENU;
    v.extreme_bg_color = rgb(0x1e1e1e);
    v.faint_bg_color = rgb(0x2c2c2d);
    v.selection.bg_fill = ACTIVE_TAB;
    v.selection.stroke = Stroke::new(1.0, TEXT);
    v.override_text_color = Some(TEXT);
    for (w, fill) in [
        (&mut v.widgets.noninteractive, LIST),
        (&mut v.widgets.inactive, rgb(0x3c3c3c)),
        (&mut v.widgets.hovered, rgb(0x4a4a4a)),
        (&mut v.widgets.active, rgb(0x555555)),
        (&mut v.widgets.open, rgb(0x3c3c3c)),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.corner_radius = egui::CornerRadius::same(1);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, SPLITTER);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        use egui::TextStyle::*;
        for (t, size) in [(Small, 10.0), (Body, 12.0), (Button, 12.0), (Heading, 13.0)] {
            s.text_styles.insert(t, FontId::proportional(size));
        }
        s.text_styles.insert(Monospace, FontId::monospace(12.0));
        s.spacing.item_spacing = vec2(4.0, 2.0);
        s.spacing.button_padding = vec2(5.0, 1.0);
    });
}

/// A loaded glTF rig: skeleton, animation names and the clips sampled so far.
struct Rig {
    glb: Glb,
    skeleton: Vec<Joint>,
    anims: Vec<String>,
    clips: HashMap<String, Option<Clip>>,
}

impl Rig {
    fn load(path: &Path) -> Result<Rig, String> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let glb = Glb::parse(&data)?;
        Ok(Rig {
            skeleton: glb.skeleton(),
            anims: glb.animations(),
            clips: HashMap::new(),
            glb,
        })
    }

    fn clip(&mut self, name: &str) -> Option<&Clip> {
        self.clips
            .entry(name.into())
            .or_insert_with(|| self.glb.clip(name).ok())
            .as_ref()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Sel {
    None,
    Camera,
    Hero(usize),
    Particle(usize),
}

/// A pinhole view: forward is +X in Source, so right is forward × Z. The field of view is
/// horizontal, as SFM's `fieldOfView` is (checked against an SFM camera1 render).
struct View {
    eye: [f64; 3],
    f: [f64; 3],
    r: [f64; 3],
    u: [f64; 3],
    tan: f64,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl View {
    /// Clip-space rows for the GPU (wgpu depth 0..1), matching `project` for a `rect` of `aspect`.
    fn clip_rows(&self, aspect: f64) -> [[f32; 4]; 4] {
        let (near, far) = (4.0, 60000.0);
        let row = |c: [f64; 3], k: f64, add: f64| {
            let c = [c[0] * k, c[1] * k, c[2] * k];
            [
                c[0] as f32,
                c[1] as f32,
                c[2] as f32,
                (add - dot(c, self.eye)) as f32,
            ]
        };
        let a = far / (far - near);
        [
            row(self.r, 1.0 / self.tan, 0.0),
            row(self.u, aspect / self.tan, 0.0),
            row(self.f, a, -a * near),
            row(self.f, 1.0, 0.0),
        ]
    }

    fn new(eye: [f64; 3], at: [f64; 3], fov_deg: f64) -> View {
        let f = norm(sub(at, eye));
        let r = norm(cross(f, [0.0, 0.0, 1.0]));
        View {
            eye,
            f,
            r,
            u: cross(r, f),
            tan: (fov_deg.to_radians() / 2.0).tan(),
        }
    }

    /// Screen position in `rect` (horizontal field of view), or None behind the near plane.
    fn project(&self, p: [f64; 3], rect: Rect) -> Option<Pos2> {
        let d = sub(p, self.eye);
        let z = dot(d, self.f);
        if z < 1.0 {
            return None;
        }
        let k = rect.width() as f64 / 2.0 / (z * self.tan);
        Some(pos2(
            rect.center().x + (dot(d, self.r) * k) as f32,
            rect.center().y - (dot(d, self.u) * k) as f32,
        ))
    }
}

fn timecode(t: f64) -> String {
    let ms = (t.max(0.0) * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

/// The clip a hero plays at shot time `t`: the latest one started, else the first (held).
fn current(clips: &[ClipAt], t: f64) -> Option<&ClipAt> {
    clips
        .iter()
        .filter(|c| c.at <= t)
        .max_by(|a, b| a.at.total_cmp(&b.at))
        .or(clips.first())
}

/// Where hero `h` stands at shot time `t` and its yaw (degrees): its motion keys, linearly
/// between keys and held outside them, else `position` and `yaw`.
fn place(h: &Hero, t: f64) -> ([f64; 3], f64) {
    let mut keys: Vec<_> = h.motion.iter().collect();
    keys.sort_by(|a, b| a.t.total_cmp(&b.t));
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
        return (h.position, h.yaw);
    };
    if t <= first.t {
        return (first.position, first.yaw);
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t <= b.t {
            let k = (t - a.t) / (b.t - a.t).max(1e-9);
            let p = std::array::from_fn(|i| a.position[i] + (b.position[i] - a.position[i]) * k);
            return (p, a.yaw + (b.yaw - a.yaw) * k);
        }
    }
    (last.position, last.yaw)
}

/// Draft plates follow `tools/sfm/render.py` in short-video-maker:
/// `<source>-%04d.jpg` from frame `PLATE_FIRST` at `PLATE_FPS`, plus `<source>-tracking.json`.
const PLATE_FPS: f64 = 60.0;
const PLATE_FIRST: usize = 4;
const PLATE_SIZE: [u32; 2] = [1920, 1080];
/// Tags track this many inches above the hero's feet, as render.py does.
const HEAD: f64 = 70.0;

/// A draft render in progress: one viewport screenshot per plate frame.
struct Draft {
    dir: PathBuf,
    source: String,
    frame: usize,
    count: usize,
    /// The shot camera's rect in points, and the scale of the screenshot that holds it.
    rect: Rect,
    ppp: f32,
    waiting: bool,
    tx: std::sync::mpsc::Sender<std::sync::Arc<egui::ColorImage>>,
    rx: std::sync::mpsc::Receiver<std::sync::Arc<egui::ColorImage>>,
}

/// Crops `rect` (points, at `ppp` pixels per point) out of a screenshot and scales it to the plate size.
fn plate(img: &egui::ColorImage, rect: Rect, ppp: f32) -> image::RgbImage {
    let x0 = ((rect.left() * ppp).round().max(0.0) as usize).min(img.resolution()[0] - 1);
    let y0 = ((rect.top() * ppp).round().max(0.0) as usize).min(img.resolution()[1] - 1);
    let w = ((rect.width() * ppp).round() as usize).clamp(1, img.resolution()[0] - x0);
    let h = ((rect.height() * ppp).round() as usize).clamp(1, img.resolution()[1] - y0);
    let crop = image::RgbImage::from_fn(w as u32, h as u32, |x, y| {
        let c = img.pixels()[(y0 + y as usize) * img.resolution()[0] + x0 + x as usize];
        image::Rgb([c.r(), c.g(), c.b()])
    });
    image::imageops::resize(
        &crop,
        PLATE_SIZE[0],
        PLATE_SIZE[1],
        image::imageops::FilterType::Triangle,
    )
}

/// `<source>-tracking.json`: each hero's head in normalised camera coordinates (x right, y up)
/// per plate frame, as render.py writes it. `[-1, -1]` when behind the camera.
fn tracking(shot: &Shot, count: usize) -> serde_json::Value {
    let cam = shot.camera.as_ref();
    let view = cam.map(|c| View::new(c.position, c.look_at, c.fov.unwrap_or(50.0)));
    let aspect = PLATE_SIZE[0] as f64 / PLATE_SIZE[1] as f64;
    let frames: serde_json::Map<_, _> = (0..count)
        .map(|i| {
            let t = i as f64 / PLATE_FPS;
            let actors: Vec<_> = shot
                .heroes
                .iter()
                .map(|h| {
                    let (p, _) = place(h, t);
                    let d = view
                        .as_ref()
                        .map(|v| (v, sub([p[0], p[1], p[2] + HEAD], v.eye)));
                    match d.map(|(v, d)| (v, d, dot(d, v.f))) {
                        Some((v, d, z)) if z > 0.0 => {
                            let r = |x: f64| (x * 1e5).round() / 1e5;
                            serde_json::json!([
                                r(0.5 + 0.5 * dot(d, v.r) / (z * v.tan)),
                                r(0.5 + 0.5 * dot(d, v.u) / (z * v.tan) * aspect)
                            ])
                        }
                        _ => serde_json::json!([-1.0, -1.0]),
                    }
                })
                .collect();
            (
                (PLATE_FIRST + i).to_string(),
                serde_json::json!({ "actors": actors }),
            )
        })
        .collect();
    serde_json::json!({ "first": PLATE_FIRST, "fps": PLATE_FPS as u32, "events": [], "frames": frames })
}

struct Editor {
    shot: Shot,
    project: Option<project::Project>,
    project_index: usize,
    recent_project: Option<PathBuf>,
    draft: Option<Draft>,
    /// Where the viewport drew the shot camera last frame.
    view_rect: Rect,
    path: Option<PathBuf>,
    template: Option<PathBuf>,
    sets: Vec<(String, bool, String)>,
    game: Option<PathBuf>,
    assets: Option<PathBuf>,
    browser: Browser,
    index_job: Option<std::sync::mpsc::Receiver<(Browser, String)>>,
    index_ready: bool,
    bottom_tab: usize,
    rigs: HashMap<PathBuf, Result<Rig, String>>,
    t: f64,
    playing: bool,
    sel: Sel,
    left_tab: usize,
    vp_tab: usize,
    preview: Option<preview::Viewport>,
    preview_stale: bool,
    export: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    mouse_look: bool,
    work: bool,
    work_fov: f64,
    orbit: [f64; 3],
    target: [f64; 3],
    dirty: bool,
    status: String,
    /// Map preview: the map on the GPU, and the one being loaded in the background.
    map_shown: Option<String>,
    map_job: Option<(
        String,
        std::sync::mpsc::Receiver<Result<map::MapMesh, String>>,
    )>,
    map_tried: Option<String>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor {
            shot: Shot {
                duration: 5.0,
                ..Default::default()
            },
            project: None,
            project_index: 0,
            recent_project: None,
            draft: None,
            view_rect: Rect::NOTHING,
            path: None,
            template: None,
            sets: Vec::new(),
            game: None,
            assets: None,
            browser: Browser::default(),
            index_job: None,
            index_ready: false,
            bottom_tab: 0,
            rigs: HashMap::new(),
            t: 0.0,
            playing: false,
            sel: Sel::None,
            left_tab: 1,
            vp_tab: 0,
            preview: None,
            preview_stale: false,
            export: None,
            mouse_look: false,
            work: false,
            work_fov: 60.0,
            orbit: [-2.35, 0.35, 700.0],
            target: [0.0, 0.0, 40.0],
            dirty: false,
            status: "Ready".into(),
            map_shown: None,
            map_job: None,
            map_tried: None,
        }
    }
}

impl Editor {
    fn base(&self) -> PathBuf {
        self.path
            .as_ref()
            .and_then(|p| p.parent())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    }

    fn shot_label(&self) -> String {
        self.project_shot_name()
            .map(str::to_owned)
            .unwrap_or_else(|| {
                self.path.as_deref().and_then(Path::file_stem).map_or_else(
                    || "Untitled shot".into(),
                    |n| n.to_string_lossy().into_owned(),
                )
            })
    }

    fn open(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| Shot::parse(&s))
        {
            Ok(s) => {
                if !self.can_switch() {
                    return;
                }
                self.project = None;
                self.load_shot(path, s);
            }
            Err(e) => self.status = format!("{}: {e}", path.display()),
        }
    }

    fn load_shot(&mut self, path: PathBuf, s: Shot) {
        self.playing = false;
        self.shot = s;
        self.preview = None;
        self.preview_stale = false;
        self.vp_tab = 1;
        self.work = false;
        self.status = format!("Opened {}", path.display());
        self.path = Some(path);
        self.rigs.clear();
        self.sel = Sel::None;
        self.t = 0.0;
        if self.shot.camera.is_none() {
            self.frame_subject();
        }
        self.dirty = false;
    }

    fn save(&mut self, path: PathBuf) {
        let mut shot = self.shot.clone();
        if self.path.as_ref() != Some(&path) {
            let base = std::path::absolute(self.base()).unwrap_or_else(|_| self.base());
            for hero in &mut shot.heroes {
                if let Some(name) = &mut hero.gltf
                    && Path::new(name).is_relative()
                {
                    *name = base.join(&*name).to_string_lossy().into_owned();
                }
            }
        }
        let text = serde_json::to_string_pretty(&shot).unwrap_or_default() + "\n";
        match std::fs::write(&path, text) {
            Ok(()) => {
                if self.path.as_ref() != Some(&path) {
                    self.project = None;
                    self.shot = shot;
                    self.rigs.clear();
                }
                self.status = format!("Saved {}", path.display());
                self.path = Some(path);
                self.dirty = false;
            }
            Err(e) => self.status = format!("{}: cannot write: {e}", path.display()),
        }
    }

    fn set_template(&mut self, path: PathBuf) {
        match std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|d| dmx::read(&d))
        {
            Ok(doc) => {
                self.sets = shot::animsets(&doc);
                self.status = format!(
                    "Template {} ({} animation sets)",
                    path.display(),
                    self.sets.len()
                );
                if self.game.is_none()
                    && let Some(g) = path
                        .ancestors()
                        .find(|a| a.join("citadel/pak01_dir.vpk").is_file())
                {
                    self.set_game(g.to_path_buf());
                }
                self.preview = None;
                self.template = Some(path);
                self.remember();
            }
            Err(e) => self.status = format!("{}: {e}", path.display()),
        }
    }

    /// Writes `<shot name>.dmx` next to the template, as `s2fm shot` would.
    fn build(&mut self) {
        let Some(template) = self.template.clone() else {
            self.status = "Set a template session first (File > Set Template...)".into();
            return;
        };
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map_or("shot".into(), |s| s.to_string_lossy().into_owned());
        let out = template.with_file_name(format!("{stem}.dmx"));
        let name = format!("{stem}.dmx");
        let result = std::fs::read(&template)
            .map_err(|e| e.to_string())
            .and_then(|d| dmx::read(&d))
            .and_then(|mut doc| {
                shot::shot(&mut doc, &self.shot, &self.base(), &name)?;
                let bytes = if doc.encoding == "binary" {
                    dmx::write_binary(&doc)
                } else {
                    dmx::write_kv2(&doc)
                };
                std::fs::write(&out, bytes).map_err(|e| format!("cannot write: {e}"))
            });
        self.status = match result {
            Ok(()) => format!("Built {}", out.display()),
            Err(e) => format!("Build failed: {e}"),
        };
    }

    fn rig(&mut self, gltf: &str) -> Option<&mut Rig> {
        let path = self.base().join(gltf);
        self.rigs
            .entry(path.clone())
            .or_insert_with(|| Rig::load(&path))
            .as_mut()
            .ok()
    }

    fn rig_error(&self, gltf: &str) -> Option<String> {
        match self.rigs.get(&self.base().join(gltf)) {
            Some(Err(e)) => Some(e.clone()),
            _ => None,
        }
    }

    fn clip_len(&mut self, gltf: Option<&str>, clip: &str) -> f64 {
        gltf.and_then(|g| self.rig(g))
            .and_then(|r| r.clip(clip))
            .map_or(1.0, |c| c.length() as f64)
    }

    /// World-space bone segments of hero `i` at shot time `t` (Source inches).
    fn bones(&mut self, i: usize, t: f64) -> Vec<([f64; 3], [f64; 3])> {
        let h = self.shot.heroes[i].clone();
        let Some(rig) = h.gltf.as_deref().and_then(|g| self.rig(g)) else {
            return Vec::new();
        };
        let cur = current(&h.clips, t).map(|c| (c.clip.clone(), (t - c.at).max(0.0)));
        if let Some((name, _)) = &cur {
            rig.clip(name);
        }
        let clip = cur
            .as_ref()
            .and_then(|(n, _)| rig.clips.get(n))
            .and_then(Option::as_ref);
        let local = cur.as_ref().map_or(0.0, |c| c.1);
        let local = clip.map_or(0.0, |c| local.min(c.length() as f64));
        let p = pose(&rig.skeleton, clip, local as f32);
        let (at, yaw) = place(&h, t);
        let (s, c) = yaw.to_radians().sin_cos();
        let world = |v: [f64; 3]| {
            [
                at[0] + v[0] * c - v[1] * s,
                at[1] + v[0] * s + v[1] * c,
                at[2] + v[2],
            ]
        };
        rig.skeleton
            .iter()
            .enumerate()
            .filter_map(|(k, j)| j.parent.map(|pa| (world(p[pa]), world(p[k]))))
            .collect()
    }

    fn mark(&mut self) {
        self.dirty = true;
        self.preview_stale = self.preview.is_some();
    }
}

/// An S2FM tab strip; returns the clicked tab.
fn tabs(ui: &mut egui::Ui, labels: &[&str], active: &mut usize) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, TABBAR);
    let mut x = rect.left() + 2.0;
    for (k, l) in labels.iter().enumerate() {
        let w = 14.0 + 6.5 * l.len() as f32;
        let r = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(w, 20.0));
        let resp = ui.interact(r, ui.scope_id().with(("tab", l)), Sense::click());
        if resp.clicked() {
            *active = k;
        }
        let fill = if *active == k { ACTIVE_TAB } else { TABBAR };
        ui.painter().rect_filled(r, 2.0, fill);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            *l,
            FontId::proportional(12.0),
            if *active == k { Color32::WHITE } else { DIM },
        );
        x += w + 2.0;
    }
}

fn header(ui: &mut egui::Ui, h: f32, fill: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, fill);
    rect
}

fn xyz(ui: &mut egui::Ui, label: &str, v: &mut [f64; 3]) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([62.0, 18.0], egui::Label::new(label));
        let mut changed = false;
        for x in v.iter_mut() {
            changed |= ui
                .add(egui::DragValue::new(x).speed(1.0).max_decimals(2))
                .changed();
        }
        changed
    })
    .inner
}

fn num(ui: &mut egui::Ui, label: &str, v: &mut f64, speed: f64) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([62.0, 18.0], egui::Label::new(label));
        ui.add(egui::DragValue::new(v).speed(speed).max_decimals(3))
            .changed()
    })
    .inner
}

impl Editor {
    fn menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            self.project_menu(ui);
            ui.menu_button("File", |ui| {
                if ui.button("New shot").clicked() && self.can_switch() {
                    *self = Editor {
                        recent_project: self.recent_project.take(),
                        template: self.template.take(),
                        sets: std::mem::take(&mut self.sets),
                        game: self.game.take(),
                        assets: self.assets.take(),
                        browser: std::mem::take(&mut self.browser),
                        index_job: self.index_job.take(),
                        index_ready: self.index_ready,
                        export: self.export.take(),
                        ..Default::default()
                    };
                    ui.close();
                }
                if ui.button("Open Shot...").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("shot", &["json"])
                        .pick_file()
                    {
                        self.open(p);
                    }
                    ui.close();
                }
                if ui.button("Save").clicked() {
                    if let Some(p) = self.path.clone().or_else(|| {
                        rfd::FileDialog::new()
                            .add_filter("shot", &["json"])
                            .save_file()
                    }) {
                        self.save(p);
                    }
                    ui.close();
                }
                if ui.button("Save As...").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("shot", &["json"])
                        .save_file()
                    {
                        self.save(p);
                    }
                    ui.close();
                }
                ui.separator();
                if ui.button("Set Template...").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("session", &["dmx"])
                        .pick_file()
                    {
                        self.set_template(p);
                    }
                    ui.close();
                }
                if ui.add_enabled(self.export.is_none() && self.template.is_some() && self.assets.is_some(), egui::Button::new("Export rendered frames...")).clicked() {
                    if let (Some(template), Some(assets), Some(dir)) = (self.template.clone(), self.assets.clone(),
                        rfd::FileDialog::new().set_title("Export rendered frames to folder").pick_folder()) {
                        let occupied = std::fs::read_dir(&dir).is_ok_and(|mut entries| entries.any(|e|
                            e.is_ok_and(|f| { let n=f.file_name(); let n=n.to_string_lossy();
                                n.strip_prefix("test").and_then(|s| s.strip_suffix(".jpeg")).is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())) })));
                        if !occupied || rfd::MessageDialog::new().set_title("Replace rendered frames?")
                            .set_description("This folder already contains rendered frames. Replace matching frames?")
                            .set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes {
                            self.preview = None;
                            self.status = format!("Exporting to {}", dir.display());
                            self.export = Some(preview::export(template, self.base(), self.shot.clone(), assets, dir, ui.ctx().clone()));
                        }
                    }
                    ui.close();
                }
                if ui.button("Build Session").clicked() {
                    self.build();
                    ui.close();
                }
                ui.separator();
                if ui.button("Exit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Edit", |ui| {
                ui.menu_button("Add Hero", |ui| {
                    for (name, _, _) in self.sets.clone().iter().filter(|s| !s.1) {
                        if ui.button(name).clicked() {
                            self.shot.heroes.push(Hero {
                                animset: name.clone(),
                                position: [0.0; 3],
                                yaw: 0.0,
                                gltf: None,
                                clips: Vec::new(),
                                motion: Vec::new(),
                            });
                            self.sel = Sel::Hero(self.shot.heroes.len() - 1);
                            self.mark();
                            ui.close();
                        }
                    }
                    if self.sets.is_empty() {
                        ui.label("Set a template first");
                    }
                });
                ui.menu_button("Add Particle", |ui| {
                    for (name, _, _) in self.sets.clone().iter().filter(|s| s.1) {
                        if ui.button(name).clicked() {
                            self.shot.particles.push(Particle {
                                animset: name.clone(),
                                position: Some([0.0; 3]),
                                start: self.t,
                                stop: None,
                            });
                            self.sel = Sel::Particle(self.shot.particles.len() - 1);
                            self.mark();
                            ui.close();
                        }
                    }
                    if self.sets.is_empty() {
                        ui.label("Set a template first");
                    }
                });
                if ui.button("Delete Selected").clicked() {
                    self.delete();
                    ui.close();
                }
            });
            ui.menu_button("Windows", |ui| {
                if ui.button("Asset Browser").clicked() {
                    self.bottom_tab = 1;
                    ui.close();
                }
                ui.separator();
                for (k, l) in ["Shot JSON", "Scene"].iter().enumerate() {
                    if ui.radio(self.left_tab == k, *l).clicked() {
                        self.left_tab = k;
                        ui.close();
                    }
                }
            });
            ui.menu_button("View", |ui| {
                if ui.radio(!self.work, "Shot Camera").clicked() {
                    self.work = false;
                    ui.close();
                }
                if ui.radio(self.work, "Work Camera").clicked() {
                    self.work = true;
                    ui.close();
                }
            });
            ui.menu_button("Help", |ui| {
                ui.label("s2fm-editor: builds SFM sessions from shot.json");
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("Tools", |ui| {
                    if ui.button("Build Session").clicked() {
                        self.build();
                        ui.close();
                    }
                    if ui.button("Draft Render...").clicked() {
                        self.start_draft();
                        ui.close();
                    }
                });
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.browser.search)
                        .hint_text("Fast Asset Search")
                        .desired_width(220.0),
                );
                if search.changed() || search.gained_focus() {
                    self.bottom_tab = 1;
                }
            });
        });
    }

    fn delete(&mut self) {
        match self.sel {
            Sel::Hero(i) if i < self.shot.heroes.len() => {
                self.shot.heroes.remove(i);
            }
            Sel::Particle(i) if i < self.shot.particles.len() => {
                self.shot.particles.remove(i);
            }
            Sel::Camera => self.shot.camera = None,
            _ => return,
        }
        self.sel = Sel::None;
        self.mark();
    }

    fn left(&mut self, ui: &mut egui::Ui) {
        tabs(ui, &["Shot JSON", "Scene"], &mut self.left_tab);
        let name = self.shot_label();
        if self.left_tab == 0 {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let v = serde_json::to_value(&self.shot).unwrap_or_default();
                tree(ui, &name, &v);
            });
            return;
        }
        // Animation set list.
        let mut rows: Vec<(Sel, String, Color32)> = vec![(Sel::Camera, "camera1".into(), DIM)];
        rows.extend(
            self.shot
                .heroes
                .iter()
                .enumerate()
                .map(|(i, h)| (Sel::Hero(i), h.animset.clone(), MODEL)),
        );
        rows.extend(
            self.shot
                .particles
                .iter()
                .enumerate()
                .map(|(i, p)| (Sel::Particle(i), p.animset.clone(), PARTICLE)),
        );
        ui.heading(name.as_str());
        egui::ScrollArea::vertical()
            .id_salt("scene_sets")
            .max_height((ui.available_height() * 0.42).max(64.0))
            .show(ui, |ui| {
                for (selection, label, color) in rows {
                    let text = egui::RichText::new(label).color(color);
                    if ui.selectable_label(self.sel == selection, text).clicked() {
                        self.sel = selection;
                    }
                }
            });

        ui.separator();
        ui.heading("Inspector");
        egui::ScrollArea::vertical()
            .id_salt("inspector")
            .show(ui, |ui| {
                self.properties(ui);
                if matches!(self.sel, Sel::Hero(_) | Sel::Particle(_)) {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Reset placement").clicked() {
                            self.preset("Default", self.t);
                        }
                        if ui.button("Set start at playhead").clicked() {
                            self.preset("In", self.t);
                        }
                        if matches!(self.sel, Sel::Particle(_))
                            && ui.button("Set end at playhead").clicked()
                        {
                            self.preset("Out", self.t);
                        }
                    });
                }
            });
    }

    /// Default resets placement; Playhead moves the selection's start (or current clip) to
    /// the playhead; In/Out set a particle's start/stop.
    fn preset(&mut self, name: &str, t: f64) {
        match (self.sel, name) {
            (Sel::Hero(i), "Default") => {
                self.shot.heroes[i].position = [0.0; 3];
                self.shot.heroes[i].yaw = 0.0;
            }
            (Sel::Hero(i), "Playhead" | "In") => {
                let h = &mut self.shot.heroes[i];
                if let Some(c) = h
                    .clips
                    .iter_mut()
                    .filter(|c| c.at <= t)
                    .max_by(|a, b| a.at.total_cmp(&b.at))
                {
                    c.at = t;
                }
            }
            (Sel::Particle(i), "Playhead" | "In") => self.shot.particles[i].start = t,
            (Sel::Particle(i), "Out") => self.shot.particles[i].stop = Some(t),
            (Sel::Particle(i), "Default") => self.shot.particles[i].position = Some([0.0; 3]),
            _ => return,
        }
        self.mark();
    }

    fn properties(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        changed |= num(ui, "duration", &mut self.shot.duration, 0.05);
        self.shot.duration = self.shot.duration.max(0.1);
        let mut map = self.shot.map.clone().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.add_sized([62.0, 18.0], egui::Label::new("map"));
            if ui.text_edit_singleline(&mut map).changed() {
                self.shot.map = (!map.is_empty()).then_some(map);
                changed = true;
            }
        });
        ui.separator();
        match self.sel {
            Sel::Camera => {
                if self.shot.camera.is_none() {
                    if ui.button("Add camera").clicked() {
                        self.shot.camera = Some(Camera {
                            position: [-300.0, -300.0, 200.0],
                            look_at: [0.0, 0.0, 50.0],
                            fov: Some(50.0),
                        });
                        changed = true;
                    }
                } else if let Some(c) = &mut self.shot.camera {
                    changed |= xyz(ui, "position", &mut c.position);
                    changed |= xyz(ui, "look at", &mut c.look_at);
                    let mut f = c.fov.unwrap_or(50.0);
                    if num(ui, "fov", &mut f, 0.2) {
                        c.fov = Some(f);
                        changed = true;
                    }
                }
            }
            Sel::Hero(i) if i < self.shot.heroes.len() => {
                let gltf = self.shot.heroes[i].gltf.clone().unwrap_or_default();
                let anims = self.rig(&gltf).map(|r| r.anims.clone()).unwrap_or_default();
                let err = self.rig_error(&gltf);
                let h = &mut self.shot.heroes[i];
                ui.label(egui::RichText::new(&h.animset).strong());
                changed |= xyz(ui, "position", &mut h.position);
                changed |= num(ui, "yaw", &mut h.yaw, 1.0);
                let mut g = gltf;
                ui.horizontal(|ui| {
                    ui.add_sized([62.0, 18.0], egui::Label::new("gltf"));
                    if ui.text_edit_singleline(&mut g).changed() {
                        h.gltf = (!g.is_empty()).then_some(g);
                        changed = true;
                    }
                });
                if let Some(e) = err.filter(|_| h.gltf.is_some()) {
                    ui.colored_label(PARTICLE, e);
                }
                let mut remove = None;
                for (k, c) in h.clips.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt(("clip", i, k))
                            .width(170.0)
                            .selected_text(c.clip.rsplit('/').next().unwrap_or(""))
                            .show_ui(ui, |ui| {
                                for a in &anims {
                                    let short = a.rsplit('/').next().unwrap_or(a);
                                    changed |= ui
                                        .selectable_value(&mut c.clip, a.clone(), short)
                                        .changed();
                                }
                            });
                        ui.label("at");
                        changed |= ui
                            .add(egui::DragValue::new(&mut c.at).speed(0.02).max_decimals(3))
                            .changed();
                        if ui.small_button("✕").clicked() {
                            remove = Some(k);
                        }
                    });
                }
                if let Some(k) = remove {
                    h.clips.remove(k);
                    changed = true;
                }
                if ui
                    .add_enabled(!anims.is_empty(), egui::Button::new("Add clip at playhead"))
                    .clicked()
                {
                    h.clips.push(ClipAt {
                        clip: anims[0].clone(),
                        at: self.t,
                        until: None,
                    });
                    changed = true;
                }
            }
            Sel::Particle(i) if i < self.shot.particles.len() => {
                let p = &mut self.shot.particles[i];
                ui.label(egui::RichText::new(&p.animset).strong());
                let mut pos = p.position.unwrap_or([0.0; 3]);
                if xyz(ui, "position", &mut pos) {
                    p.position = Some(pos);
                    changed = true;
                }
                changed |= num(ui, "start", &mut p.start, 0.02);
                let mut stop = p.stop.unwrap_or(self.shot.duration);
                if num(ui, "stop", &mut stop, 0.02) {
                    p.stop = Some(stop);
                    changed = true;
                }
            }
            _ => {
                ui.label(egui::RichText::new("Select an animation set").color(DIM));
            }
        }
        if changed {
            self.mark();
        }
    }

    fn using_work_camera(&self) -> bool {
        self.work || (self.vp_tab == 0 && self.shot.camera.is_none())
    }

    fn work_view(&self) -> View {
        let [yaw, pitch, dist] = self.orbit;
        let offset = [
            pitch.cos() * yaw.cos(),
            pitch.cos() * yaw.sin(),
            pitch.sin(),
        ];
        let eye = std::array::from_fn(|i| self.target[i] + dist * offset[i]);
        View::new(eye, self.target, self.work_fov)
    }

    fn frame_subject(&mut self) {
        let hero_centre = |hero: &Hero| {
            let (mut at, _) = place(hero, self.t);
            at[2] += HEAD * 0.5;
            at
        };
        let at = match self.sel {
            Sel::Hero(i) => self.shot.heroes.get(i).map(hero_centre),
            Sel::Particle(i) => self
                .shot
                .particles
                .get(i)
                .map(|p| p.position.unwrap_or_default()),
            Sel::Camera => self.shot.camera.as_ref().map(|c| c.position),
            Sel::None => self.shot.heroes.first().map(hero_centre),
        };
        if let Some(at) = at {
            self.target = at;
            self.orbit[2] = HEAD * 4.0;
        }
    }

    fn navigate(&mut self, ui: &egui::Ui, response: &egui::Response, rect: Rect) {
        use egui::{Key, PointerButton as Mouse};
        let fly = self.mouse_look;
        let d = response.drag_delta();
        if fly {
            let eye = self.work_view().eye;
            let motion = ui.input(|i| i.pointer.motion().unwrap_or_else(|| i.pointer.delta()));
            self.orbit[0] -= f64::from(motion.x) * 0.003;
            self.orbit[1] = (self.orbit[1] + f64::from(motion.y) * 0.003).clamp(-1.55, 1.55);
            let view = self.work_view();
            let (forward, right, up, step) = ui.input(|i| {
                let axis = |a, b| i.key_down(a) as i32 as f64 - i.key_down(b) as i32 as f64;
                let speed = if i.modifiers.shift { 1200.0 } else { 300.0 };
                (
                    axis(Key::W, Key::S),
                    axis(Key::D, Key::A),
                    axis(Key::E, Key::Q),
                    speed * f64::from(i.stable_dt.min(0.05)),
                )
            });
            let movement = norm(std::array::from_fn(|i| {
                view.f[i] * forward + view.r[i] * right + if i == 2 { up } else { 0.0 }
            }));
            self.target =
                std::array::from_fn(|i| eye[i] + movement[i] * step + view.f[i] * self.orbit[2]);
            ui.ctx().request_repaint();
        } else if response.dragged_by(Mouse::Middle) {
            let view = self.work_view();
            let scale = 2.0 * self.orbit[2] * view.tan / f64::from(rect.width().max(1.0));
            for i in 0..3 {
                self.target[i] +=
                    scale * (-f64::from(d.x) * view.r[i] + f64::from(d.y) * view.u[i]);
            }
        } else if response.dragged_by(Mouse::Primary) {
            self.orbit[0] -= f64::from(d.x) * 0.005;
            self.orbit[1] = (self.orbit[1] + f64::from(d.y) * 0.005).clamp(-1.55, 1.55);
        }
        if response.hovered() && !fly {
            if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::F)) {
                self.frame_subject();
            }
            let scroll = ui.input(|i| f64::from(i.smooth_scroll_delta.y));
            self.orbit[2] = (self.orbit[2] * (-scroll * 0.002).exp()).clamp(2.0, 20000.0);
        }
    }

    fn viewport(&mut self, ui: &mut egui::Ui) {
        if self.path.is_none()
            && !self.dirty
            && self.shot.heroes.is_empty()
            && self.shot.camera.is_none()
            && self.shot.particles.is_empty()
            && self.draft.is_none()
            && self.recent_project.is_some()
        {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.24);
                ui.heading("Film projects");
                if let Some(path) = self.recent_project.clone()
                    && ui
                        .button(format!(
                            "Open {}",
                            path.file_stem().unwrap_or_default().to_string_lossy()
                        ))
                        .clicked()
                    && let Err(e) = self.open_project(path)
                {
                    self.status = e;
                }
                if ui.button("Open another project...").clicked() {
                    self.pick_project();
                }
                if ui.button("Edit untitled shot").clicked() {
                    self.recent_project = None;
                }
            });
            return;
        }
        tabs(ui, &["Layout", "Rendered"], &mut self.vp_tab);
        let r = header(ui, 22.0, VP_HEAD);
        let p = ui.painter();
        let tc = timecode(self.t);
        p.text(
            r.left_center() + vec2(8.0, 0.0),
            Align2::LEFT_CENTER,
            &tc,
            FontId::monospace(12.0),
            TEXT,
        );
        p.text(
            r.right_center() - vec2(8.0, 0.0),
            Align2::RIGHT_CENTER,
            timecode(self.shot.duration),
            FontId::monospace(12.0),
            TEXT,
        );
        let title = self.shot_label();
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(12.0),
            TEXT,
        );
        let avail = ui.available_size() - vec2(0.0, 28.0);
        let (area, resp) = ui.allocate_exact_size(avail, Sense::click_and_drag());
        ui.painter().rect_filled(area, 0.0, Color32::BLACK);
        let w = area.width().min(area.height() * 16.0 / 9.0);
        let view_rect = Rect::from_center_size(area.center(), vec2(w, w * 9.0 / 16.0));
        let start_look = resp.contains_pointer()
            && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary));
        if start_look && !self.mouse_look {
            if !self.using_work_camera() {
                let cam = if self.vp_tab == 1 {
                    self.preview.as_ref().and_then(|v| v.camera)
                } else {
                    None
                };
                if let Some(cam) = cam {
                    self.work_fov = cam.hfov;
                    let f = s2fm::bake::rotate(cam.orientation, [1.0, 0.0, 0.0]);
                    self.orbit[0] = (-f[1]).atan2(-f[0]);
                    self.orbit[1] = (-f[2]).clamp(-1.0, 1.0).asin();
                    self.target = std::array::from_fn(|i| cam.position[i] + f[i] * self.orbit[2]);
                } else if let Some(cam) = &self.shot.camera {
                    self.work_fov = cam.fov.unwrap_or(50.0);
                    let f = norm(sub(cam.look_at, cam.position));
                    self.orbit[0] = (-f[1]).atan2(-f[0]);
                    self.orbit[1] = (-f[2]).clamp(-1.0, 1.0).asin();
                    self.target = std::array::from_fn(|i| cam.position[i] + f[i] * self.orbit[2]);
                }
            }
            self.work = true;
            self.mouse_look = true;
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CursorGrab(
                    egui::CursorGrab::Confined,
                ));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CursorVisible(false));
        }
        if self.mouse_look
            && ui.input(|i| {
                !i.focused
                    || !i.pointer.button_down(egui::PointerButton::Secondary)
                    || i.key_pressed(egui::Key::Escape)
            })
        {
            self.mouse_look = false;
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CursorGrab(egui::CursorGrab::None));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CursorVisible(true));
        }
        if resp.hovered()
            && !self.using_work_camera()
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_pressed(egui::Key::F))
        {
            self.work = true;
        }
        if self.using_work_camera() {
            self.navigate(ui, &resp, view_rect);
        }
        // Assets dragged from the Asset Browser drop into the shot.
        if let Some(p) = resp.dnd_release_payload::<String>() {
            self.use_asset(&p);
        }
        self.view_rect = view_rect;
        if self.vp_tab == 1 {
            self.rendered_view(ui, view_rect);
        } else {
            self.scene(ui, view_rect);
        }
        self.transport(ui);
    }

    fn rendered_view(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let camera = self.work.then(|| {
            let view = self.work_view();
            s2fm::timeline::Cam {
                position: view.eye,
                orientation: shot::look(view.eye, self.target),
                hfov: self.work_fov,
            }
        });
        if self.export.is_some() {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Exporting shot frames...",
                FontId::proportional(14.0),
                TEXT,
            );
            return;
        }
        if self.preview.is_none() {
            if let (Some(template), Some(assets)) = (&self.template, &self.assets) {
                self.preview = Some(preview::Viewport::load(
                    template.clone(),
                    assets.clone(),
                    self.base(),
                    self.shot.clone(),
                    ui.ctx().clone(),
                ));
                self.preview_stale = false;
            }
        }
        let loading = if let Some(preview) = &mut self.preview {
            preview.update(self.t, camera, ui.ctx());
            if let Some(image) = &preview.image {
                let size = image.resolution_vec2();
                let scale = (rect.width() / size.x).min(rect.height() / size.y);
                ui.painter().image(
                    image.id(),
                    Rect::from_center_size(rect.center(), size * scale),
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                return;
            }
            preview.error.as_deref().unwrap_or(preview.stage)
        } else {
            "Set a template and assets folder to render this shot."
        };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            loading,
            FontId::proportional(14.0),
            TEXT,
        );
    }

    fn scene(&mut self, ui: &egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, rgb(0x15171c));
        let cam = self.shot.camera.clone();
        let work = self.using_work_camera();
        let view = if work {
            self.work_view()
        } else {
            let c = cam.clone().unwrap_or(Camera {
                position: [0.0; 3],
                look_at: [1.0, 0.0, 0.0],
                fov: None,
            });
            View::new(c.position, c.look_at, c.fov.unwrap_or(50.0))
        };
        let line = |a: [f64; 3], b: [f64; 3], s: Stroke| {
            if let (Some(p), Some(q)) = (view.project(a, rect), view.project(b, rect)) {
                painter.line_segment([p, q], s);
            }
        };
        if self.map_shown.is_some() {
            let rows = view.clip_rows((rect.width() / rect.height()) as f64);
            painter.add(eframe::egui_wgpu::Callback::new_paint_callback(
                rect,
                map::MapPaint { rows },
            ));
        }
        for k in (-10..=10).filter(|_| self.map_shown.is_none()) {
            let v = k as f64 * 100.0;
            let s = Stroke::new(1.0, if k == 0 { rgb(0x4a4f5a) } else { rgb(0x2a2e36) });
            line([v, -1000.0, 0.0], [v, 1000.0, 0.0], s);
            line([-1000.0, v, 0.0], [1000.0, v, 0.0], s);
        }
        for i in 0..self.shot.heroes.len() {
            let col = if self.sel == Sel::Hero(i) {
                PLAYHEAD
            } else {
                MODEL
            };
            let segs = self.bones(i, self.t);
            for (a, b) in &segs {
                line(*a, *b, Stroke::new(1.5, col));
            }
            if segs.is_empty() {
                let (at, _) = place(&self.shot.heroes[i], self.t);
                line(at, [at[0], at[1], at[2] + HEAD], Stroke::new(3.0, col));
            }
        }
        for (i, p) in self.shot.particles.iter().enumerate() {
            let on = self.t >= p.start && self.t <= p.stop.unwrap_or(self.shot.duration);
            let at = p.position.unwrap_or([0.0; 3]);
            if let Some(s) = view.project(at, rect) {
                let col = if on { PARTICLE } else { rgb(0x553330) };
                painter.circle_filled(s, if on { 7.0 } else { 4.0 }, col);
                if self.sel == Sel::Particle(i) {
                    painter.circle_stroke(s, 10.0, Stroke::new(1.0, PLAYHEAD));
                }
            }
        }
        if let (true, Some(c)) = (work, &cam) {
            let v = View::new(c.position, c.look_at, c.fov.unwrap_or(50.0));
            let col = if self.sel == Sel::Camera {
                PLAYHEAD
            } else {
                SHOT_BAR
            };
            let (d, hw) = (60.0, 60.0 * v.tan);
            let hh = hw * 9.0 / 16.0;
            let corner = |sx: f64, sy: f64| {
                let mut q = c.position;
                for k in 0..3 {
                    q[k] += v.f[k] * d + v.r[k] * hw * sx + v.u[k] * hh * sy;
                }
                q
            };
            let cs = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            for k in 0..4 {
                line(c.position, cs[k], Stroke::new(1.0, col));
                line(cs[k], cs[(k + 1) % 4], Stroke::new(1.0, col));
            }
        }
        if self.draft.is_none() {
            painter.text(
                rect.left_top() + vec2(8.0, 6.0),
                Align2::LEFT_TOP,
                if work { "Work Camera" } else { "camera1" },
                FontId::proportional(11.0),
                DIM,
            );
        }
    }

    /// Starts a draft render of the shot camera into a folder the user picks.
    fn start_draft(&mut self) {
        if self.shot.camera.is_none() {
            self.status = "Draft render needs a shot camera".into();
            return;
        }
        let Some(dir) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let source = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map_or("shot".into(), |s| s.to_string_lossy().into_owned());
        let (tx, rx) = std::sync::mpsc::channel();
        (self.work, self.vp_tab, self.playing, self.sel) = (false, 0, false, Sel::None);
        self.draft = Some(Draft {
            dir,
            source,
            frame: 0,
            count: ((self.shot.duration * PLATE_FPS).round() as usize).max(1),
            rect: Rect::NOTHING,
            ppp: 1.0,
            waiting: false,
            tx,
            rx,
        });
    }

    /// Before drawing: saves a captured frame and moves the playhead to the next plate frame.
    fn draft_step(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.draft else { return };
        ctx.request_repaint();
        if d.waiting {
            let Ok(img) = d.rx.try_recv() else { return };
            d.waiting = false;
            let name = format!("{}-{:04}.jpg", d.source, PLATE_FIRST + d.frame);
            if let Err(e) = plate(&img, d.rect, d.ppp).save(d.dir.join(&name)) {
                self.status = format!("Draft render: {name}: {e}");
                self.draft = None;
                return;
            }
            d.frame += 1;
            if d.frame == d.count {
                let track = d.dir.join(format!("{}-tracking.json", d.source));
                let json = tracking(&self.shot, d.count).to_string();
                self.status = match std::fs::write(&track, json) {
                    Ok(()) => format!("Draft render: {} frames to {}", d.count, d.dir.display()),
                    Err(e) => format!("Draft render: {}: {e}", track.display()),
                };
                self.draft = None;
                return;
            }
        }
        self.t = d.frame as f64 / PLATE_FPS;
        self.status = format!("Draft render: frame {} of {}", d.frame + 1, d.count);
    }

    /// After drawing: captures this frame's viewport.
    fn draft_capture(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.draft else { return };
        if d.waiting {
            return;
        }
        (d.rect, d.ppp, d.waiting) = (self.view_rect, ctx.pixels_per_point(), true);
        let tx = d.tx.clone();
        ctx.request_screenshot(move |img| {
            let _ = tx.send(img);
        });
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        let r = header(ui, 28.0, VP_TOOLS);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(6.0, 3.0))));
        child.horizontal_centered(|ui| {
            if self.vp_tab == 1 && (self.preview_stale || self.preview.as_ref().is_some_and(|p| p.error.is_some()))
                && ui.button("Refresh scene").clicked() { self.preview = None; }
            if self.using_work_camera() && ui.button("Frame (F)")
                .on_hover_text("Frame selection or first actor. Left drag orbits, middle drag pans, wheel zooms. Hold right mouse to look and fly with WASD, Q/E and Shift.")
                .clicked() {
                self.frame_subject();
            }
            let mid = ui.available_width() / 2.0 - 110.0;
            ui.add_space(mid.max(0.0));
            let step = 1.0 / FPS;
            let play = if self.playing { "⏸" } else { "▶" };
            for (icon, act) in [("⏮", 0), ("⏪", 1), (play, 2), ("⏩", 3), ("⏭", 4)] {
                let b =
                    egui::Button::new(egui::RichText::new(icon).size(15.0).color(rgb(0x949494)))
                        .frame(false);
                if ui.add(b).clicked() {
                    match act {
                        0 => self.t = 0.0,
                        1 => self.t = (self.t - step).max(0.0),
                        2 => self.playing = !self.playing,
                        3 => self.t = (self.t + step).min(self.shot.duration),
                        _ => self.t = self.shot.duration,
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::Button::new("⚙").frame(false));
                egui::ComboBox::from_id_salt("vpcam")
                    .width(110.0)
                    .selected_text(if self.using_work_camera() { "Work Camera" } else { "camera1" })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.work, false, "camera1");
                        ui.selectable_value(&mut self.work, true, "Work Camera");
                    });
            });
        });
    }

    fn timeline(&mut self, ui: &mut egui::Ui) {
        let lens: Vec<Vec<f64>> = (0..self.shot.heroes.len())
            .map(|i| {
                let h = self.shot.heroes[i].clone();
                h.clips
                    .iter()
                    .map(|c| {
                        c.until
                            .map(|end| (end - c.at).max(0.0))
                            .unwrap_or_else(|| self.clip_len(h.gltf.as_deref(), &c.clip))
                    })
                    .collect()
            })
            .collect();
        let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter().with_clip_rect(area);
        painter.rect_filled(area, 0.0, LIST);
        let x0 = area.left() + 10.0;
        let dur = self.shot.duration;
        let span = (dur * 1.1).max(1.0);
        let pps = ((area.width() - 20.0) as f64 / span) as f32;
        let sx = |t: f64| x0 + t as f32 * pps;
        let mut y = area.top();
        // Ruler.
        let ruler = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 20.0));
        painter.rect_filled(ruler, 0.0, RULER);
        let step = if pps > 60.0 {
            0.5
        } else if pps > 20.0 {
            1.0
        } else {
            5.0
        };
        let mut t = 0.0;
        while t <= span {
            let x = sx(t);
            painter.line_segment(
                [pos2(x, y + 12.0), pos2(x, y + 20.0)],
                Stroke::new(1.0, TEXT),
            );
            painter.text(
                pos2(x + 2.0, y + 1.0),
                Align2::LEFT_TOP,
                format!("{t}"),
                FontId::proportional(10.0),
                TEXT,
            );
            t += step;
        }
        let ruler_resp = ui.interact(ruler, ui.scope_id().with("ruler"), Sense::click_and_drag());
        if let Some(p) = ruler_resp.interact_pointer_pos() {
            self.t = (((p.x - x0) / pps) as f64).clamp(0.0, dur);
        }
        y += 20.0;
        let section = |y: &mut f32, name: &str| {
            let r = Rect::from_min_size(pos2(area.left(), *y), vec2(area.width(), 18.0));
            painter.rect_filled(r, 0.0, SECTION);
            painter.text(
                r.left_center() + vec2(6.0, 0.0),
                Align2::LEFT_CENTER,
                format!("▾ {name}"),
                FontId::proportional(11.0),
                TEXT,
            );
            *y += 18.0;
        };
        section(&mut y, "Picture");
        let row = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 44.0));
        painter.rect_filled(row, 0.0, PICTURE);
        let block = Rect::from_min_max(pos2(sx(0.0), y + 6.0), pos2(sx(dur), y + 42.0));
        painter.rect_filled(block, 0.0, SHOT_BLOCK);
        painter.rect_filled(
            Rect::from_min_max(block.left_top(), pos2(block.right(), block.top() + 5.0)),
            0.0,
            SHOT_BAR,
        );
        painter.text(
            block.left_top() + vec2(4.0, 8.0),
            Align2::LEFT_TOP,
            format!("{}   {dur:.2} s", self.shot_label()),
            FontId::proportional(11.0),
            TEXT,
        );
        // Dragging the shot's right edge changes its duration.
        let edge = Rect::from_min_max(
            block.right_top() - vec2(4.0, 0.0),
            block.right_bottom() + vec2(4.0, 0.0),
        );
        let er = ui.interact(edge, ui.scope_id().with("shot-edge"), Sense::drag());
        if er.dragged() {
            self.shot.duration = (dur + (er.drag_delta().x / pps) as f64).max(0.1);
            self.mark();
        }
        y += 44.0;
        section(&mut y, "Animation");
        for (i, lens) in lens.iter().enumerate() {
            let row = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 22.0));
            painter.rect_filled(row, 0.0, rgb(0x2c2c30));
            let name = self.shot.heroes[i].animset.clone();
            for (k, len) in lens.iter().enumerate() {
                let at = self.shot.heroes[i].clips[k].at;
                let b = Rect::from_min_max(pos2(sx(at), y + 2.0), pos2(sx(at + len), y + 20.0));
                let resp = ui.interact(
                    b,
                    ui.scope_id().with(("clipblock", i, k)),
                    Sense::click_and_drag(),
                );
                if resp.clicked() || resp.drag_started() {
                    self.sel = Sel::Hero(i);
                }
                if resp.dragged() {
                    let c = &mut self.shot.heroes[i].clips[k];
                    let new_start = (c.at + (resp.drag_delta().x / pps) as f64).max(0.0);
                    if let Some(end) = &mut c.until {
                        *end += new_start - c.at;
                    }
                    c.at = new_start;
                    self.mark();
                }
                let sel = self.sel == Sel::Hero(i);
                painter.rect_filled(b, 2.0, CLIP);
                painter.rect_stroke(
                    b,
                    2.0,
                    Stroke::new(1.0, if sel { PLAYHEAD } else { rgb(0x6d8fb0) }),
                    StrokeKind::Inside,
                );
                let clip = &self.shot.heroes[i].clips[k].clip;
                painter.with_clip_rect(b.intersect(area)).text(
                    b.left_center() + vec2(4.0, 0.0),
                    Align2::LEFT_CENTER,
                    format!("{name}: {}", clip.rsplit('/').next().unwrap_or(clip)),
                    FontId::proportional(11.0),
                    TEXT,
                );
            }
            y += 22.0;
        }
        for i in 0..self.shot.particles.len() {
            let row = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 22.0));
            painter.rect_filled(row, 0.0, rgb(0x2c2c30));
            let p = &self.shot.particles[i];
            let (a, b) = (p.start, p.stop.unwrap_or(dur));
            let r = Rect::from_min_max(pos2(sx(a), y + 2.0), pos2(sx(b), y + 20.0));
            let resp = ui.interact(
                r,
                ui.scope_id().with(("pblock", i)),
                Sense::click_and_drag(),
            );
            if resp.clicked() || resp.drag_started() {
                self.sel = Sel::Particle(i);
            }
            if resp.dragged() {
                let d = (resp.drag_delta().x / pps) as f64;
                let p = &mut self.shot.particles[i];
                let d = d.max(-p.start);
                p.start += d;
                p.stop = Some(b + d);
                self.mark();
            }
            let sel = self.sel == Sel::Particle(i);
            painter.rect_filled(r, 2.0, rgb(0x7a3a34));
            painter.rect_stroke(
                r,
                2.0,
                Stroke::new(1.0, if sel { PLAYHEAD } else { PARTICLE }),
                StrokeKind::Inside,
            );
            painter.text(
                r.left_center() + vec2(4.0, 0.0),
                Align2::LEFT_CENTER,
                &self.shot.particles[i].animset,
                FontId::proportional(11.0),
                TEXT,
            );
            y += 22.0;
        }
        let x = sx(self.t);
        painter.line_segment(
            [pos2(x, area.top()), pos2(x, area.bottom())],
            Stroke::new(1.5, PLAYHEAD),
        );
        painter.add(egui::Shape::convex_polygon(
            vec![
                pos2(x - 5.0, area.top()),
                pos2(x + 5.0, area.top()),
                pos2(x, area.top() + 8.0),
            ],
            PLAYHEAD,
            Stroke::NONE,
        ));
    }
}

/// What a file is, by extension: label, icon colour, and what double-click does with it.
fn kind_of(path: &str) -> (&'static str, Color32) {
    match path.rsplit('.').next().unwrap_or("") {
        "vmap" => ("Map", rgb(0x4f8fd8)),
        "vmdl" => ("Model", MODEL),
        "vpcf" => ("Particle", PARTICLE),
        "glb" => ("Rig", rgb(0x3fb8b0)),
        "vmat" => ("Material", rgb(0xb48ad8)),
        "vtex" => ("Texture", rgb(0xd8a24f)),
        "vsnd" | "vsndevts" => ("Sound", rgb(0x8ac24a)),
        _ => ("File", DIM),
    }
}

const FILTERS: [&str; 8] = [
    "All", "Map", "Model", "Particle", "Rig", "Material", "Texture", "Sound",
];

/// A folder of the browser tree: subfolders by name, and the indexes of its files.
#[derive(Default)]
struct Folder {
    dirs: std::collections::BTreeMap<String, Folder>,
    files: Vec<usize>,
}

impl Folder {
    fn insert(&mut self, path: &str, idx: usize) {
        match path.split_once('/') {
            Some((d, rest)) => self
                .dirs
                .entry(d.to_string())
                .or_default()
                .insert(rest, idx),
            None => self.files.push(idx),
        }
    }

    fn get(&self, path: &str) -> Option<&Folder> {
        if path.is_empty() {
            return Some(self);
        }
        let (d, rest) = path.split_once('/').unwrap_or((path, ""));
        self.dirs.get(d)?.get(rest)
    }
}

/// The docked Asset Browser (a bottom tab, like Unity's Project window): the game's VPK and
/// map files under `citadel/`, glTF rigs under `assets/`.
#[derive(Default)]
struct Browser {
    /// Browser paths (`citadel/models/x.vmdl`, `assets/heroes/x.glb`) and what the shot uses.
    shown: Vec<String>,
    real: Vec<String>,
    root: Folder,
    cur: String,
    search: String,
    filter: usize,
    size: f32,
    picked: Option<usize>,
    hits: Vec<usize>,
    hits_for: Option<(String, usize, String)>,
}

impl Browser {
    fn rebuild(&mut self, game: &[String], rigs: &[(String, String)]) {
        self.shown = game.iter().map(|g| format!("citadel/{g}")).collect();
        self.real = game.to_vec();
        for (rel, abs) in rigs {
            self.shown.push(format!("assets/{rel}"));
            self.real.push(abs.clone());
        }
        self.root = Folder::default();
        for (i, p) in self.shown.iter().enumerate() {
            self.root.insert(p, i);
        }
        self.hits_for = None;
        self.picked = None;
    }

    /// Search hits (all folders) or the current folder's files, of the chosen kind.
    fn items(&mut self) -> &[usize] {
        let key = (self.search.to_lowercase(), self.filter, self.cur.clone());
        if self.hits_for.as_ref() != Some(&key) {
            let want = FILTERS[self.filter];
            let ok = |i: &usize| want == "All" || kind_of(&self.shown[*i]).0 == want;
            self.hits = if key.0.trim().is_empty() {
                let files = self.root.get(&self.cur).map_or(&[][..], |f| &f.files[..]);
                files.iter().copied().filter(ok).collect()
            } else {
                matching(&self.shown, &key.0)
                    .into_iter()
                    .filter(ok)
                    .collect()
            };
            self.hits_for = Some(key);
        }
        &self.hits
    }
}

/// Indexes of paths containing every word of `filter` (case-insensitive), first 5000.
fn matching(files: &[String], filter: &str) -> Vec<usize> {
    let words: Vec<String> = filter
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    files
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            let l = f.to_lowercase();
            words.iter().all(|w| l.contains(w.as_str()))
        })
        .map(|(i, _)| i)
        .take(5000)
        .collect()
}

/// Paths the editor remembers between runs, next to its executable.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Config {
    recent_project: Option<PathBuf>,
    template: Option<PathBuf>,
    game: Option<PathBuf>,
    assets: Option<PathBuf>,
}

fn config_path() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .with_file_name("s2fm-editor.json"),
    )
}

/// `.glb` files under `dir`: (path relative to `dir`, full path), forward slashes.
fn find_glbs(dir: &Path, rel: &str, out: &mut Vec<(String, String)>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let r = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        if p.is_dir() {
            find_glbs(&p, &r, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("glb")) {
            out.push((r, p.to_string_lossy().replace('\\', "/")));
        }
    }
}

fn game_vpk(dir: &Path) -> Option<PathBuf> {
    [dir.join("citadel/pak01_dir.vpk"), dir.join("pak01_dir.vpk")]
        .into_iter()
        .find(|p| p.is_file())
}

fn game_files(dir: &Path) -> Result<Vec<String>, String> {
    let vpk = game_vpk(dir).ok_or_else(|| format!("{}: missing pak01_dir.vpk", dir.display()))?;
    let data = std::fs::read(&vpk).map_err(|e| format!("{}: {e}", vpk.display()))?;
    let mut files = s2fm::vpk::list(&data)?;
    for path in &mut files {
        if path.ends_with("_c") {
            path.truncate(path.len() - 2);
        }
    }
    for entry in std::fs::read_dir(vpk.with_file_name("maps"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if let Some(name) = entry.file_name().to_string_lossy().strip_suffix(".vpk") {
            files.push(format!("maps/{name}.vmap"));
        }
    }
    files.sort();
    Ok(files)
}

/// Deadlock `game` folders on this PC: S2FM (CSDK) installs first, then Steam libraries.
fn find_games() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let is_game = |p: &Path| p.join("citadel/pak01_dir.vpk").is_file();
    // CSDK kits unpack anywhere; look two levels under each drive's top folders for `game`.
    for d in b'C'..=b'Z' {
        let root = PathBuf::from(format!("{}:/", d as char));
        for a in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            let a = a.path();
            let name = a
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !a.is_dir() || name.starts_with('$') || name == "windows" {
                continue;
            }
            for b in std::fs::read_dir(&a).into_iter().flatten().flatten() {
                for c in std::fs::read_dir(b.path()).into_iter().flatten().flatten() {
                    let g = c.path().join("game");
                    if g.join("citadel_addons").is_dir() && is_game(&g) {
                        out.push(g);
                    }
                }
            }
        }
    }
    let mut steam = vec![
        PathBuf::from("C:/Program Files (x86)/Steam"),
        PathBuf::from("C:/Program Files/Steam"),
    ];
    for s in steam.clone() {
        let vdf =
            std::fs::read_to_string(s.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
        for line in vdf
            .lines()
            .filter(|l| l.trim_start().starts_with("\"path\""))
        {
            if let Some(p) = line.split('"').nth(3) {
                steam.push(PathBuf::from(p.replace("\\\\", "\\")));
            }
        }
    }
    for s in steam {
        let g = s.join("steamapps/common/Deadlock/game");
        if is_game(&g) && !out.contains(&g) {
            out.push(g);
        }
    }
    out
}

/// The template session in a game folder's addons: `probe.dmx` if present, else the newest.
fn find_template(game: &Path) -> Option<PathBuf> {
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for addon in std::fs::read_dir(game.join("citadel_addons"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let dir = addon.path().join("elements/sessions");
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = f.path();
            if p.extension().is_some_and(|x| x == "dmx") && !p.to_string_lossy().contains(".kv2.") {
                let t = f
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                found.push((t, p));
            }
        }
    }
    if let Some((_, p)) = found
        .iter()
        .find(|(_, p)| p.file_name().is_some_and(|n| n == "probe.dmx"))
    {
        return Some(p.clone());
    }
    found.into_iter().max_by_key(|f| f.0).map(|f| f.1)
}

impl Editor {
    /// Fills in whatever the command line didn't set: remembered paths, else what is found on disk.
    fn restore(&mut self) {
        let c = config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<Config>(&s).ok())
            .unwrap_or_default();
        if self.recent_project.is_none() {
            self.recent_project = c.recent_project;
        }
        if self.template.is_none()
            && let Some(t) = c.template.filter(|t| t.is_file())
        {
            self.set_template(t);
        }
        if self.game.is_none()
            && let Some(g) = c.game.filter(|g| g.is_dir())
        {
            self.set_game(g);
        }
        if self.game.is_none() || self.template.is_none() {
            for g in find_games() {
                if self.template.is_none()
                    && let Some(t) = find_template(&g)
                {
                    self.set_template(t);
                }
                if self.game.is_none() {
                    self.set_game(g);
                }
            }
        }
        if self.assets.is_none() {
            let starts = [
                self.path.clone(),
                std::env::current_dir().ok(),
                std::env::current_exe().ok(),
            ];
            let found = c.assets.filter(|a| a.is_dir()).or_else(|| {
                starts
                    .iter()
                    .flatten()
                    .flat_map(|p| p.ancestors())
                    // `<dir>/assets`, or a sibling project's (`<dir>/*/assets`) with Deadlock exports.
                    .flat_map(|a| {
                        let kids = std::fs::read_dir(a).into_iter().flatten().flatten();
                        std::iter::once(a.join("assets"))
                            .chain(kids.map(|k| k.path().join("assets")))
                    })
                    .find(|a| a.join("deadlock").is_dir())
            });
            if let Some(a) = found {
                self.set_assets(a);
            }
        }
    }

    fn remember(&self) {
        let c = Config {
            recent_project: self.recent_project.clone(),
            template: self.template.clone(),
            game: self.game.clone(),
            assets: self.assets.clone(),
        };
        if let (Some(p), Ok(s)) = (config_path(), serde_json::to_string_pretty(&c)) {
            // shortcut: a failed settings write only means finding the folders again next run
            let _ = std::fs::write(p, s);
        }
    }

    fn invalidate_browser(&mut self) {
        self.index_job = None;
        self.index_ready = false;
        self.browser.rebuild(&[], &[]);
        self.browser.cur.clear();
    }

    fn poll_browser(&mut self, ctx: &egui::Context) {
        if self.index_ready {
            return;
        }
        if let Some(rx) = &self.index_job {
            match rx.try_recv() {
                Ok((index, status)) => {
                    self.browser.root = index.root;
                    self.browser.shown = index.shown;
                    self.browser.real = index.real;
                    self.browser.hits_for = None;
                    self.status = status;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.status = "Asset indexing stopped unexpectedly".into();
                }
            }
            self.index_ready = true;
            self.index_job = None;
            return;
        }

        let game = self.game.clone();
        let assets = self.assets.clone();
        let ctx = ctx.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.index_job = Some(rx);
        std::thread::spawn(move || {
            let files = game.as_deref().map(game_files).transpose();
            let mut rigs = Vec::new();
            if let Some(dir) = assets {
                find_glbs(&dir, "", &mut rigs);
            }
            let mut index = Browser::default();
            let status = match files {
                Ok(files) => {
                    index.rebuild(&files.unwrap_or_default(), &rigs);
                    format!("{} assets indexed", index.shown.len())
                }
                Err(error) => {
                    index.rebuild(&[], &rigs);
                    format!(
                        "Game index: {error} ({} exported rigs available)",
                        rigs.len()
                    )
                }
            };
            let _ = tx.send((index, status));
            ctx.request_repaint();
        });
    }

    fn set_game(&mut self, dir: PathBuf) {
        if game_vpk(&dir).is_none() {
            self.status = format!("{}: no citadel/pak01_dir.vpk", dir.display());
            return;
        }
        self.game = Some(dir);
        self.invalidate_browser();
        self.remember();
    }

    fn set_assets(&mut self, dir: PathBuf) {
        self.preview = None;
        self.assets = Some(dir);
        self.invalidate_browser();
        self.map_job = None;
        self.map_tried = None;
        self.map_shown = None;
        self.remember();
    }

    /// Puts a browsed asset into the shot: a map sets the map, a model or particle takes a free
    /// template animation set for it, a rig goes to the selected hero.
    fn use_asset(&mut self, path: &str) {
        match kind_of(path).0 {
            "Map" => {
                self.shot.map = Some(path.to_string());
                self.status = format!("Map set to {path}");
            }
            k @ ("Model" | "Particle") => {
                let particle = k == "Particle";
                let used: Vec<&String> = self
                    .shot
                    .heroes
                    .iter()
                    .map(|h| &h.animset)
                    .chain(self.shot.particles.iter().map(|p| &p.animset))
                    .collect();
                let free = self
                    .sets
                    .iter()
                    .find(|s| {
                        s.1 == particle && s.2.eq_ignore_ascii_case(path) && !used.contains(&&s.0)
                    })
                    .map(|s| s.0.clone());
                let Some(name) = free else {
                    self.status = format!(
                        "The template has no free animation set for {path}: add it in SFM and save the template"
                    );
                    return;
                };
                if particle {
                    self.shot.particles.push(Particle {
                        animset: name.clone(),
                        position: Some([0.0; 3]),
                        start: self.t,
                        stop: None,
                    });
                    self.sel = Sel::Particle(self.shot.particles.len() - 1);
                } else {
                    self.shot.heroes.push(Hero {
                        animset: name.clone(),
                        position: [0.0; 3],
                        yaw: 0.0,
                        gltf: None,
                        clips: Vec::new(),
                        motion: Vec::new(),
                    });
                    self.sel = Sel::Hero(self.shot.heroes.len() - 1);
                }
                self.status = format!("Added {name} ({path})");
            }
            "Rig" => match self.sel {
                Sel::Hero(i) if i < self.shot.heroes.len() => {
                    self.shot.heroes[i].gltf = Some(path.to_string());
                    self.status = format!("{} uses rig {path}", self.shot.heroes[i].animset);
                }
                _ => {
                    self.status = "Select a hero, then pick its glTF rig".into();
                    return;
                }
            },
            _ => {
                self.status =
                    format!("{path}: only maps, models, particles and rigs go into a shot");
                return;
            }
        }
        self.mark();
    }

    fn folder_tree(&mut self, ui: &mut egui::Ui, path: String, name: &str, depth: usize) {
        let Some(f) = self.browser.root.get(&path) else {
            return;
        };
        let subs: Vec<String> = f.dirs.keys().cloned().collect();
        let id = ui.make_persistent_id(("folder", &path));
        let state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            id,
            depth == 0,
        );
        let on = self.browser.cur == path;
        let mut pick = false;
        let mut head = |ui: &mut egui::Ui| {
            pick = ui.selectable_label(on, format!("📁 {name}")).clicked();
        };
        if subs.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                head(ui);
            });
        } else {
            state.show_header(ui, head).body(|ui| {
                for s in subs {
                    let p = if path.is_empty() {
                        s.clone()
                    } else {
                        format!("{path}/{s}")
                    };
                    self.folder_tree(ui, p, &s, depth + 1);
                }
            });
        }
        if pick {
            self.browser.cur = path;
            self.browser.search.clear();
        }
    }

    /// The docked Asset Browser: toolbar, folder tree on the left, icon grid on the right.
    fn asset_browser(&mut self, ui: &mut egui::Ui) {
        let r = header(ui, 26.0, TL_TOOLS);
        let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(6.0, 2.0))));
        bar.horizontal_centered(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.browser.search)
                    .hint_text("Search all assets")
                    .desired_width(260.0),
            );
            egui::ComboBox::from_id_salt("kind")
                .width(90.0)
                .selected_text(FILTERS[self.browser.filter])
                .show_ui(ui, |ui| {
                    for (k, f) in FILTERS.iter().enumerate() {
                        ui.selectable_value(&mut self.browser.filter, k, *f);
                    }
                });
            // Breadcrumb of the current folder.
            let cur = self.browser.cur.clone();
            if ui.link("Assets").clicked() {
                self.browser.cur.clear();
            }
            let mut acc = String::new();
            for part in cur.split('/').filter(|p| !p.is_empty()) {
                acc = if acc.is_empty() {
                    part.to_string()
                } else {
                    format!("{acc}/{part}")
                };
                ui.label(egui::RichText::new("›").color(DIM));
                if ui.link(part).clicked() {
                    self.browser.cur = acc.clone();
                    self.browser.search.clear();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.browser.size == 0.0 {
                    self.browser.size = 72.0;
                }
                ui.add(egui::Slider::new(&mut self.browser.size, 16.0..=128.0).show_value(false));
                if ui.button("Assets Folder...").clicked()
                    && let Some(d) = rfd::FileDialog::new().pick_folder()
                {
                    self.set_assets(d);
                }
                if ui.button("Game Folder...").clicked()
                    && let Some(d) = rfd::FileDialog::new().pick_folder()
                {
                    self.set_game(d);
                }
            });
        });
        self.poll_browser(ui.ctx());
        if self.index_job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Indexing assets...");
            });
            return;
        }
        egui::Panel::left("asset-tree")
            .resizable(true)
            .default_size(240.0)
            .frame(egui::Frame::NONE.fill(rgb(0x232324)))
            .show(ui, |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.folder_tree(ui, String::new(), "Assets", 0);
                    });
            });
        let mut act = None;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(LIST)
                    .inner_margin(egui::Margin::same(4)),
            )
            .show(ui, |ui| {
                let size = self.browser.size.max(16.0);
                let searching = !self.browser.search.trim().is_empty();
                let folders: Vec<String> = if searching {
                    Vec::new()
                } else {
                    self.browser
                        .root
                        .get(&self.browser.cur)
                        .map(|f| f.dirs.keys().cloned().collect())
                        .unwrap_or_default()
                };
                let items: Vec<usize> = self.browser.items().to_vec();
                let n = folders.len() + items.len();
                let list = size < 40.0;
                let (cell, per_row) = if list {
                    (vec2(ui.available_width(), 18.0), 1)
                } else {
                    let cell = vec2(size + 24.0, size + 34.0);
                    (cell, ((ui.available_width() / cell.x) as usize).max(1))
                };
                let rows = n.div_ceil(per_row);
                let mut enter = None;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(ui, cell.y, rows, |ui, range| {
                        for row in range {
                            ui.horizontal(|ui| {
                                for k in row * per_row..((row + 1) * per_row).min(n) {
                                    let (name, col, idx) = if k < folders.len() {
                                        (folders[k].clone(), rgb(0xc9a94f), None)
                                    } else {
                                        let i = items[k - folders.len()];
                                        let p = &self.browser.shown[i];
                                        let name = if searching {
                                            p.clone()
                                        } else {
                                            p.rsplit('/').next().unwrap_or(p).to_string()
                                        };
                                        (name, kind_of(p).1, Some(i))
                                    };
                                    let (rect, resp) =
                                        ui.allocate_exact_size(cell, Sense::click_and_drag());
                                    let on = idx.is_some() && idx == self.browser.picked;
                                    let p = ui.painter();
                                    if on {
                                        p.rect_filled(rect, 3.0, ACTIVE_TAB);
                                    } else if resp.hovered() {
                                        p.rect_filled(rect, 3.0, rgb(0x303031));
                                    }
                                    let tag =
                                        idx.map_or("Folder", |i| kind_of(&self.browser.shown[i]).0);
                                    if list {
                                        p.rect_filled(
                                            Rect::from_center_size(
                                                pos2(rect.left() + 10.0, rect.center().y),
                                                vec2(10.0, 10.0),
                                            ),
                                            2.0,
                                            col,
                                        );
                                        p.text(
                                            pos2(rect.left() + 22.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            &name,
                                            FontId::proportional(12.0),
                                            TEXT,
                                        );
                                    } else {
                                        let icon = Rect::from_min_size(
                                            rect.min + vec2(12.0, 4.0),
                                            vec2(size, size),
                                        );
                                        p.rect_filled(icon, 4.0, col.gamma_multiply(0.35));
                                        p.rect_stroke(
                                            icon,
                                            4.0,
                                            Stroke::new(1.0, col),
                                            StrokeKind::Inside,
                                        );
                                        p.text(
                                            icon.center(),
                                            Align2::CENTER_CENTER,
                                            tag,
                                            FontId::proportional((size / 5.0).clamp(9.0, 14.0)),
                                            col,
                                        );
                                        let galley = p.layout(
                                            name.clone(),
                                            FontId::proportional(11.0),
                                            TEXT,
                                            cell.x - 4.0,
                                        );
                                        let text_pos = pos2(
                                            rect.center().x
                                                - galley.size().x.min(cell.x - 4.0) / 2.0,
                                            icon.bottom() + 2.0,
                                        );
                                        p.with_clip_rect(rect).galley(text_pos, galley, TEXT);
                                    }
                                    let resp = resp.on_hover_text(match idx {
                                        Some(i) => self.browser.shown[i].clone(),
                                        None => name.clone(),
                                    });
                                    if let Some(i) = idx {
                                        resp.dnd_set_drag_payload(self.browser.real[i].clone());
                                        if resp.clicked() {
                                            self.browser.picked = Some(i);
                                        }
                                        if resp.double_clicked() {
                                            act = Some(self.browser.real[i].clone());
                                        }
                                        resp.context_menu(|ui| {
                                            if ui.button("Use in Shot").clicked() {
                                                act = Some(self.browser.real[i].clone());
                                                ui.close();
                                            }
                                            if ui.button("Copy Path").clicked() {
                                                ui.ctx().copy_text(self.browser.real[i].clone());
                                                ui.close();
                                            }
                                        });
                                    } else if resp.double_clicked() {
                                        enter = Some(name.clone());
                                    }
                                }
                            });
                        }
                    });
                if let Some(d) = enter {
                    self.browser.cur = if self.browser.cur.is_empty() {
                        d
                    } else {
                        format!("{}/{d}", self.browser.cur)
                    };
                }
            });
        if let Some(p) = act {
            self.use_asset(&p);
        }
    }
}

#[cfg(test)]
mod browser_tests {
    use super::*;

    #[test]
    fn tree_search_and_kinds() {
        let mut b = Browser::default();
        let game: Vec<String> = [
            "maps/dl_midtown.vmap",
            "models/heroes_wip/artist/artist.vmdl",
            "models/props/box.vmdl",
        ]
        .map(String::from)
        .to_vec();
        b.rebuild(
            &game,
            &[("heroes/artist.glb".into(), "G:/a/heroes/artist.glb".into())],
        );
        assert_eq!(b.root.get("citadel/models").map(|f| f.dirs.len()), Some(2));
        b.cur = "citadel/models/props".into();
        assert_eq!(b.items().len(), 1);
        b.search = "ARTIST".into();
        assert_eq!(b.items().len(), 2);
        b.filter = 4; // Rig
        let hits = b.items().to_vec();
        assert_eq!(
            hits.iter().map(|&i| b.real[i].as_str()).collect::<Vec<_>>(),
            ["G:/a/heroes/artist.glb"]
        );
        assert_eq!(kind_of("maps/x.vmap").0, "Map");
    }
}

impl Editor {
    /// Loads the shot's map preview in the background and uploads it when ready.
    fn poll_map(&mut self, frame: &eframe::Frame) {
        if let Some((name, rx)) = &self.map_job {
            match rx.try_recv() {
                Ok(Ok(mesh)) => {
                    if let Some(rs) = frame.wgpu_render_state() {
                        map::upload(rs, &mesh);
                        self.status = format!("Map {name}: {} triangles", mesh.triangles());
                        self.map_shown = Some(name.clone());
                    }
                    self.map_job = None;
                }
                Ok(Err(e)) => {
                    self.status = format!("Map {name}: {e}");
                    self.map_job = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.map_job = None,
            }
        }
        let Some(want) = self.shot.map.clone() else {
            return;
        };
        let busy = self.map_job.as_ref().is_some_and(|j| j.0 == want);
        let tried = self.map_tried.as_deref() == Some(want.as_str());
        if busy || tried || self.map_shown.as_deref() == Some(want.as_str()) {
            return;
        }
        self.map_tried = Some(want.clone());
        let Some(assets) = self.assets.clone() else {
            self.status =
                format!("Map {want}: set the Assets Folder to see it (deadlock/maps exports)");
            return;
        };
        let files = map::files_for(&assets, &want);
        if files.is_empty() {
            self.status = format!(
                "Map {want}: no glTF export under {}",
                assets.join("deadlock/maps").display()
            );
            return;
        }
        self.status = format!("Loading map {want} ({} files)...", files.len());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(map::load(&files));
        });
        self.map_job = Some((want, rx));
    }
}

/// Read-only element tree of the shot description (the Shot JSON tab).
fn tree(ui: &mut egui::Ui, name: &str, v: &serde_json::Value) {
    use serde_json::Value as J;
    match v {
        J::Object(m) => {
            egui::CollapsingHeader::new(name)
                .id_salt(ui.scope_id().with(name))
                .default_open(true)
                .show(ui, |ui| {
                    for (k, x) in m {
                        tree(ui, k, x);
                    }
                });
        }
        J::Array(a) if a.iter().any(|x| x.is_object()) => {
            egui::CollapsingHeader::new(format!("{name} [{}]", a.len()))
                .id_salt(ui.scope_id().with(name))
                .default_open(true)
                .show(ui, |ui| {
                    for (k, x) in a.iter().enumerate() {
                        tree(ui, &k.to_string(), x);
                    }
                });
        }
        _ => {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [90.0, 16.0],
                    egui::Label::new(egui::RichText::new(name).color(DIM)),
                );
                ui.label(v.to_string());
            });
        }
    }
}

impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if let Some(rx) = &self.export {
            match rx.try_recv() {
                Ok(r) => {
                    self.status = r.unwrap_or_else(|e| format!("Export failed: {e}"));
                    self.export = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.status = "Export worker stopped".into();
                    self.export = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.vp_tab != 1 {
            self.poll_map(frame);
        }
        self.draft_step(ui.ctx());
        let (dt, space, left, right) = ui.input(|i| {
            (
                i.stable_dt as f64,
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
            )
        });
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            if let Some(path) = self.path.clone().or_else(|| {
                rfd::FileDialog::new()
                    .add_filter("Shot", &["json"])
                    .save_file()
            }) {
                self.save(path);
            }
        }
        let typing = ui.ctx().egui_wants_keyboard_input();
        if !typing && self.draft.is_none() {
            self.playing ^= space;
            if left {
                self.t = (self.t - 1.0 / FPS).max(0.0);
            }
            if right {
                self.t = (self.t + 1.0 / FPS).min(self.shot.duration);
            }
        }
        if self.playing {
            self.t += dt;
            if self.t > self.shot.duration {
                self.t = 0.0;
            }
            ui.ctx().request_repaint();
        }
        let title = format!(
            "S2FM Filmmaker - {}{}",
            self.project_title()
                .map(str::to_owned)
                .unwrap_or_else(|| self
                    .path
                    .as_ref()
                    .map_or("untitled".into(), |p| p.display().to_string())),
            if self.dirty { " *" } else { "" }
        );
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Title(title));

        let frame = |c: Color32| egui::Frame::NONE.fill(c);
        egui::Panel::top("menu")
            .frame(frame(MENU).inner_margin(egui::Margin::symmetric(4, 2)))
            .show(ui, |ui| self.menu(ui));
        egui::Panel::bottom("status")
            .exact_size(20.0)
            .frame(frame(LIST).inner_margin(egui::Margin::symmetric(6, 2)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.status);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let tpl = self
                            .template
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map_or("no template".into(), |n| n.to_string_lossy());
                        ui.label(egui::RichText::new(format!("{tpl}   {FPS} fps")).color(DIM));
                    });
                });
            });
        egui::Panel::bottom("timeline")
            .resizable(true)
            .default_size(260.0)
            .frame(frame(LIST))
            .show(ui, |ui| {
                tabs(ui, &["Timeline", "Asset Browser"], &mut self.bottom_tab);
                if self.bottom_tab == 0 {
                    self.timeline(ui);
                } else {
                    self.asset_browser(ui);
                }
            });
        egui::Panel::left("left")
            .resizable(true)
            .default_size(320.0)
            .frame(frame(LIST))
            .show(ui, |ui| self.left(ui));
        egui::CentralPanel::default()
            .frame(frame(SPLITTER))
            .show(ui, |ui| self.viewport(ui));
        self.draft_capture(ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Vec2;

    #[test]
    fn work_camera_accepts_fly_input_on_a_shot_without_a_camera() {
        let ctx = egui::Context::default();
        let mut editor = Editor::default();
        let point = pos2(300.0, 180.0);
        let frame = |editor: &mut Editor, events| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 500.0))),
                events,
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| editor.viewport(ui));
        };
        frame(&mut editor, vec![egui::Event::PointerMoved(point)]);
        let start = editor.work_view();
        frame(
            &mut editor,
            vec![
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    modifiers: Default::default(),
                },
                egui::Event::Key {
                    key: egui::Key::W,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                },
            ],
        );
        assert!(dot(sub(editor.work_view().eye, start.eye), start.f) > 0.0);
        frame(
            &mut editor,
            vec![egui::Event::PointerMoved(point + vec2(30.0, 0.0))],
        );
        assert!(dot(editor.work_view().f, start.r) > 0.0);
    }

    #[test]
    fn projects_look_at_to_centre_and_right_to_right() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(160.0, 90.0));
        let v = View::new([-500.0, -500.0, 500.0], [0.0; 3], 50.0);
        let c = v.project([0.0; 3], rect).unwrap_or(Pos2::ZERO);
        assert!((c - rect.center()).length() < 1e-3);
        // Looking along +X, +Y is left in Source.
        let v = View::new([0.0; 3], [100.0, 0.0, 0.0], 90.0);
        let l = v.project([100.0, 50.0, 0.0], rect).unwrap_or(Pos2::ZERO);
        assert!(l.x < rect.center().x);
        assert!(v.project([-10.0, 0.0, 0.0], rect).is_none());
    }

    #[test]
    fn current_clip_is_latest_started_else_first() {
        let c = |clip: &str, at| ClipAt {
            clip: clip.into(),
            at,
            until: None,
        };
        let clips = [c("a", 1.0), c("b", 2.5)];
        assert_eq!(current(&clips, 0.5).map(|c| c.clip.as_str()), Some("a"));
        assert_eq!(current(&clips, 2.0).map(|c| c.clip.as_str()), Some("a"));
        assert_eq!(current(&clips, 3.0).map(|c| c.clip.as_str()), Some("b"));
        assert_eq!(timecode(61.25), "00:01:01.250");
    }

    #[test]
    fn motion_places_hero_and_tracking_follows_render_py() {
        let key = |t, x| s2fm::shot::Key {
            t,
            position: [x, 0.0, 0.0],
            yaw: x,
        };
        let h = Hero {
            animset: "h".into(),
            position: [9.0; 3],
            yaw: 0.0,
            gltf: None,
            clips: Vec::new(),
            motion: vec![key(2.0, 100.0), key(0.0, 0.0)],
        };
        assert_eq!(place(&h, -1.0), ([0.0, 0.0, 0.0], 0.0));
        assert_eq!(place(&h, 1.0), ([50.0, 0.0, 0.0], 50.0));
        assert_eq!(place(&h, 5.0), ([100.0, 0.0, 0.0], 100.0));
        let shot = Shot {
            duration: 0.05,
            camera: Some(Camera {
                position: [-200.0, 0.0, HEAD],
                look_at: [0.0, 0.0, HEAD],
                fov: Some(90.0),
            }),
            heroes: vec![Hero {
                motion: Vec::new(),
                position: [0.0; 3],
                ..h
            }],
            ..Default::default()
        };
        let j = tracking(&shot, 3);
        assert_eq!(j["first"], 4);
        assert_eq!(j["fps"], 60);
        assert_eq!(j["frames"]["4"]["actors"][0], serde_json::json!([0.5, 0.5]));
        assert!(j["frames"]["6"].is_object() && j["frames"]["7"].is_null());
    }
}

#[cfg(test)]
mod install_tests {
    /// Run with `cargo test -- --ignored --nocapture` on a PC with Deadlock installed.
    #[test]
    #[ignore = "scans this PC's drives"]
    fn finds_local_install() {
        let t = std::time::Instant::now();
        let games = super::find_games();
        println!("games {games:?} in {:?}", t.elapsed());
        for g in &games {
            println!("template {:?}", super::find_template(g));
        }
        assert!(!games.is_empty());
    }
}
