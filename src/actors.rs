//! The session's animated models (DmeGameModel): which meshes of their glTF export show, and
//! the matrix of every skin joint at a moment, from the bone channels `s2fm shot` baked.

use crate::bake::{elem, elems};
use crate::dmx::{Doc, Value};
use crate::gltf::{Gltf, mat_mul};
use crate::timeline::Channels;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub struct Actor {
    pub glb: PathBuf,
    /// Node names of the meshes its meshGroupMask shows.
    pub visible: HashSet<String>,
    /// The model's transform element.
    tr: usize,
    /// Bone transform elements, parents first, with their parent bone.
    bones: Vec<(usize, Option<usize>)>,
    /// Per skin joint: its bone, and the matrix from rest-pose Source inches (model space)
    /// to the joint's space in Source units (inverse bind matrix, scaled).
    joints: Vec<(Option<usize>, [f64; 16])>,
    cloth: Option<crate::cloth::Cloth>,
}

/// Per-actor state for deterministic sampling from the beginning of a shot.
#[derive(Default)]
pub(crate) struct Playback {
    next_tick: usize,
    history: crate::cloth::MotionState,
    palette: Vec<f32>,
}

/// Rest-pose Source inches -> glTF metres: (x, y, z) = (y, z, x) * 0.0254, column-major.
const TO_GLTF: [f64; 16] = [
    0.0, 0.0, 0.0254, 0.0, //
    0.0254, 0.0, 0.0, 0.0, //
    0.0, 0.0254, 0.0, 0.0, //
    0.0, 0.0, 0.0, 1.0,
];
const TO_INCHES: [f64; 16] = [
    1.0 / 0.0254,
    0.0,
    0.0,
    0.0,
    0.0,
    1.0 / 0.0254,
    0.0,
    0.0,
    0.0,
    0.0,
    1.0 / 0.0254,
    0.0,
    0.0,
    0.0,
    0.0,
    1.0,
];

/// The game models of the session whose glTF export is under `assets` (deadlock-models/<model>.glb,
/// with <model>.meshgroups.json from tools/deadlock/mesh_groups.py), and a note for each one skipped.
pub fn find(doc: &Doc, assets: &Path) -> (Vec<Actor>, Vec<String>) {
    let (mut out, mut notes) = (Vec::new(), Vec::new());
    for m in (0..doc.elements.len()).filter(|&i| doc.elements[i].ty == "DmeGameModel") {
        let Some(Value::Str(model)) = doc.elements[m].get("modelName") else {
            continue;
        };
        let glb = assets
            .join("deadlock-models")
            .join(Path::new(model).with_extension("glb"));
        match load(doc, m, &glb) {
            Ok(a) => out.push(a),
            Err(e) => notes.push(format!("{model} not drawn: {e}")),
        }
    }
    (out, notes)
}

fn load(doc: &Doc, m: usize, glb: &Path) -> Result<Actor, String> {
    let tr = elem(doc, m, "transform").ok_or("no transform")?;
    let mask = match doc.elements[m].get("meshGroupMask") {
        Some(Value::UInt64(x)) => *x,
        _ => u64::MAX,
    };
    let groups = glb.with_extension("meshgroups.json");
    let table: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&groups).map_err(|e| format!("{}: {e}", groups.display()))?,
    )
    .map_err(|e| format!("{}: {e}", groups.display()))?;
    let masks: Vec<u64> = table["masks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| x.as_u64().unwrap_or(u64::MAX))
        .collect();

    // Bone dags under the model, parents first: "bone N (name)".
    let mut bones = Vec::new();
    let mut names = HashMap::new();
    let mut stack: Vec<(usize, Option<usize>)> = elems(doc, m, "children")
        .into_iter()
        .map(|c| (c, None))
        .collect();
    stack.reverse();
    while let Some((dag, parent)) = stack.pop() {
        let e = &doc.elements[dag];
        let Some(name) = e
            .name
            .strip_prefix("bone ")
            .and_then(|n| n.split_once('('))
            .and_then(|(_, n)| n.strip_suffix(')'))
        else {
            continue;
        };
        let Some(t) = elem(doc, dag, "transform") else {
            continue;
        };
        let me = bones.len();
        bones.push((t, parent));
        names.insert(name.to_string(), me);
        let mut kids: Vec<_> = elems(doc, dag, "children")
            .into_iter()
            .map(|c| (c, Some(me)))
            .collect();
        kids.reverse();
        stack.extend(kids);
    }

    let mut g = Gltf::open(glb)?;
    let j = &g.json;
    let visible = j["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|n| {
            n["mesh"]
                .as_u64()
                .is_some_and(|i| masks.get(i as usize).is_none_or(|&k| k & mask != 0))
        })
        .filter_map(|n| n["name"].as_str().map(str::to_string))
        .collect();
    let skin = &j["skins"][0];
    let ibm = skin["inverseBindMatrices"].as_u64().ok_or("no skin")? as usize;
    let joint_names: Vec<String> = skin["joints"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|n| {
            let i = n.as_u64().unwrap_or(0) as usize;
            j["nodes"][i]["name"].as_str().unwrap_or("").to_string()
        })
        .collect();
    g.fetch([ibm])?;
    let (mats, _) = g.read(ibm).ok_or("bad inverse bind matrices")?;
    let joints = joint_names
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let m: [f64; 16] =
                std::array::from_fn(|i| mats.get(k * 16 + i).copied().unwrap_or(0.0));
            (
                names.get(name).copied(),
                mat_mul(&TO_INCHES, &mat_mul(&m, &TO_GLTF)),
            )
        })
        .collect();
    let cloth = if matches!(doc.elements[m].get("evaluateProceduralBones"), Some(Value::Bool(true))) {
        crate::cloth::Cloth::load(glb, &joint_names).unwrap_or_else(|e| {
            eprintln!("{e}: drawing the keyed pose");
            None
        })
    } else {
        None
    };
    Ok(Actor {
        cloth,
        glb: glb.to_path_buf(),
        visible,
        tr,
        bones,
        joints,
    })
}

/// Column-major rigid transform from a position and an (x, y, z, w) quaternion.
fn rigid(p: &[f64], q: &[f64]) -> [f64; 16] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + z * w),
        2.0 * (x * z - y * w),
        0.0,
        2.0 * (x * y - z * w),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + x * w),
        0.0,
        2.0 * (x * z + y * w),
        2.0 * (y * z - x * w),
        1.0 - 2.0 * (x * x + y * y),
        0.0,
        p[0],
        p[1],
        p[2],
        1.0,
    ]
}

impl Actor {
    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }

    fn transform(doc: &Doc, ch: &Channels, tr: usize, t: f64) -> [f64; 16] {
        let p = ch.value(doc, tr, "position", t).filter(|v| v.len() == 3);
        let q = ch.value(doc, tr, "orientation", t).filter(|v| v.len() == 4);
        rigid(
            p.as_deref().unwrap_or(&[0.0; 3]),
            q.as_deref().unwrap_or(&[0.0, 0.0, 0.0, 1.0]),
        )
    }

    /// The model's world position (inches) at shot time `t`.
    pub fn origin(&self, doc: &Doc, ch: &Channels, t: f64) -> [f64; 3] {
        let m = Self::transform(doc, ch, self.tr, t);
        [m[12], m[13], m[14]]
    }

    /// Appends each skin joint's matrix at shot time `t` (column-major f32): rest-pose model
    /// space in Source inches to the world.
    pub fn pose(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<f32>) {
        let start = out.len();
        self.keyed_pose(doc, ch, t, out);
        if let Some(cloth) = &self.cloth {
            cloth.project(&mut out[start..]);
        }
    }

    fn keyed_pose(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<f32>) {
        let model = Self::transform(doc, ch, self.tr, t);
        let mut world: Vec<[f64; 16]> = Vec::with_capacity(self.bones.len());
        for &(tr, parent) in &self.bones {
            let local = Self::transform(doc, ch, tr, t);
            let up = parent.map_or(&model, |p| &world[p]);
            world.push(mat_mul(up, &local));
        }
        for (bone, bind) in &self.joints {
            let m = match bone {
                Some(b) => mat_mul(&world[*b], bind),
                None => model,
            };
            out.extend(m.map(|x| x as f32));
        }
    }

    pub(crate) fn pose_frame(
        &self,
        doc: &Doc,
        ch: &Channels,
        tm: &crate::timeline::Timing,
        frame: usize,
        playback: &mut Playback,
        out: &mut Vec<f32>,
    ) {
        let elapsed = frame as f64 / tm.fps;
        let Some(cloth) = self.cloth.as_ref().filter(|c| c.animated()) else {
            self.pose(doc, ch, tm.start + elapsed, out);
            return;
        };
        // The soft-body simulation's default step is 1/60 second. Keep the last
        // complete tick so sub-tick display samples never modify the simulation.
        const HZ: f64 = 60.;
        let ticks = elapsed * HZ;
        let tick = (ticks + 1e-9).floor() as usize;
        if playback.next_tick > tick + 1 {
            *playback = Playback::default();
        }
        while playback.next_tick <= tick {
            let time = tm.start + playback.next_tick as f64 / HZ;
            playback.palette.clear();
            self.keyed_pose(doc, ch, time, &mut playback.palette);
            cloth.solve(
                &mut playback.palette,
                self.origin(doc, ch, time),
                1. / HZ,
                Some(&mut playback.history),
            );
            playback.next_tick += 1;
        }
        let fraction = ticks - tick as f64;
        if fraction <= 1e-9 {
            out.extend_from_slice(&playback.palette);
        } else {
            let time = tm.start + elapsed;
            let start = out.len();
            self.keyed_pose(doc, ch, time, out);
            let mut partial = playback.history.clone();
            cloth.solve(
                &mut out[start..],
                self.origin(doc, ch, time),
                fraction / HZ,
                Some(&mut partial),
            );
        }
    }
}

/// A rigid particle mesh in Source inches. Unused slots collapse at the origin.
pub fn pose_scrap(piece: Option<&crate::effects::Scrap>, out: &mut Vec<f32>) {
    let Some(piece) = piece else { out.extend([0.0; 16]); return; };
    let [roll, yaw, pitch] = piece.angles.map(|v| (0.5 * f64::from(v).to_radians()).sin_cos());
    let q = crate::bake::qmul(
        [0.0, 0.0, yaw.0, yaw.1],
        crate::bake::qmul([0.0, pitch.0, 0.0, pitch.1], [roll.0, 0.0, 0.0, roll.1]),
    );
    let mut m = rigid(&piece.pos.map(f64::from), &q);
    for v in &mut m[..12] { *v *= f64::from(piece.scale); }
    out.extend(m.map(|v| v as f32));
}

/// A model posed by a particle system rather than the session: its skin's rest skeleton, one
/// looping clip, and each joint's bind matrix (as `Actor` keeps them).
pub struct Rig {
    pub glb: PathBuf,
    skeleton: Vec<crate::bake::Joint>,
    /// Each clip and its length (s).
    clips: Vec<(crate::bake::Clip, f32)>,
    binds: Vec<[f64; 16]>,
}

impl Rig {
    pub fn load(glb: &Path, clips: &[&str]) -> Result<Rig, String> {
        let data = std::fs::read(glb).map_err(|e| format!("{}: {e}", glb.display()))?;
        let parsed = crate::bake::Glb::parse(&data)?;
        let skeleton = parsed.skeleton();
        let clips = clips
            .iter()
            .map(|c| {
                let clip = parsed.clip(c)?;
                let length = clip.length().max(1e-3);
                Ok((clip, length))
            })
            .collect::<Result<_, String>>()?;
        let mut g = Gltf::open(glb)?;
        let ibm = g.json["skins"][0]["inverseBindMatrices"]
            .as_u64()
            .ok_or("no skin")? as usize;
        g.fetch([ibm])?;
        let (mats, _) = g.read(ibm).ok_or("bad inverse bind matrices")?;
        let binds = (0..skeleton.len())
            .map(|k| {
                let m: [f64; 16] =
                    std::array::from_fn(|i| mats.get(k * 16 + i).copied().unwrap_or(0.0));
                mat_mul(&TO_INCHES, &mat_mul(&m, &TO_GLTF))
            })
            .collect();
        Ok(Rig {
            glb: glb.to_path_buf(),
            skeleton,
            clips,
            binds,
        })
    }

    pub fn joint_count(&self) -> usize {
        self.binds.len()
    }

    /// Appends each joint's matrix for one rat (placed, turned and scaled, its clip at its time,
    /// looped); `None` folds it to a point.
    pub fn pose(&self, rat: Option<&crate::effects::Rat>, out: &mut Vec<f32>) {
        let Some(r) = rat else {
            out.extend(std::iter::repeat_n(0.0, 16 * self.binds.len()));
            return;
        };
        let mut place = rigid(&r.pos.map(f64::from), &r.rot.map(f64::from));
        for i in [0, 1, 2, 4, 5, 6, 8, 9, 10] {
            place[i] *= r.scale as f64;
        }
        let (clip, length) = &self.clips[r.clip];
        let world = crate::bake::pose_rigid(&self.skeleton, Some(clip), r.time.rem_euclid(*length));
        for ((p, q), bind) in world.iter().zip(&self.binds) {
            let m = mat_mul(&place, &mat_mul(&rigid(p, q), bind));
            out.extend(m.map(|x| x as f32));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joint_at_its_bind_pose_leaves_the_rest_mesh_in_place() {
        // A joint 1 m up glTF y (= Source z), turned 90 degrees about glTF y.
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let bind_gl = rigid(&[0.0, 1.0, 0.0], &[0.0, s, 0.0, s]);
        let ibm = inverse_rigid(&bind_gl);
        let joint = mat_mul(&TO_INCHES, &mat_mul(&ibm, &TO_GLTF));
        // The same joint as SFM holds it: Source inches, axes turned by the exporter's C.
        let c = [0.5, 0.5, 0.5, 0.5];
        let q = crate::bake::qmul(c, [0.0, s, 0.0, s]);
        let bone = rigid(&[0.0, 0.0, 1.0 / 0.0254], &q);
        let k = mat_mul(&bone, &joint);
        for (i, x) in k.iter().enumerate() {
            let want = if i % 5 == 0 { 1.0 } else { 0.0 };
            assert!((x - want).abs() < 1e-9, "{k:?}");
        }
    }

    fn inverse_rigid(m: &[f64; 16]) -> [f64; 16] {
        let mut o = [0.0; 16];
        for c in 0..3 {
            for r in 0..3 {
                o[c * 4 + r] = m[r * 4 + c];
            }
        }
        for r in 0..3 {
            o[12 + r] = -(0..3).map(|k| o[k * 4 + r] * m[12 + k]).sum::<f64>();
        }
        o[15] = 1.0;
        o
    }
}
