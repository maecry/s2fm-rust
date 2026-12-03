//! Baking glTF animation clips into an SFM animation set's bone logs, and reading them back.

use crate::dmx::{Doc, Value, float_text, time_text};
use serde_json::Value as Json;
use std::collections::{HashMap, HashSet};

const METERS_TO_INCHES: f64 = 1.0 / 0.0254;
/// glTF Y-up -> Source Z-up, as the exporter folds it out of the root joint.
const C: [f64; 4] = [0.5, 0.5, 0.5, 0.5];

pub struct Track {
    pub node: String,
    pub path: String,
    pub root: bool,
    pub times: Vec<f32>,
    pub values: Vec<Vec<f32>>,
}

pub struct Clip {
    pub name: String,
    pub tracks: Vec<Track>,
}

fn json_usize(v: &Json) -> Option<usize> {
    v.as_u64().map(|x| x as usize)
}

/// A parsed binary glTF: its JSON, binary chunk, node tree and skin joints.
pub struct Glb {
    json: Json,
    bin: Vec<u8>,
    pub names: Vec<String>,
    pub parent: HashMap<usize, usize>,
    pub joints: Vec<usize>,
}

/// A joint of the skin, in skin order, with its parent joint and rest local transform (glTF units).
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub t: [f64; 3],
    pub r: [f64; 4],
}

impl Glb {
    pub fn parse(data: &[u8]) -> Result<Glb, String> {
        let u32_at = |o: usize| -> Result<usize, String> {
            Ok(u32::from_le_bytes(
                data.get(o..o + 4)
                    .ok_or("truncated glb")?
                    .try_into()
                    .map_err(|_| "truncated glb")?,
            ) as usize)
        };
        if data.len() < 20 || &data[..4] != b"glTF" || u32_at(4)? != 2 {
            return Err("not a binary glTF 2.0 (.glb) file".into());
        }
        let json_len = u32_at(12)?;
        let json: Json =
            serde_json::from_slice(data.get(20..20 + json_len).ok_or("truncated glb")?)
                .map_err(|e| format!("bad glTF JSON: {e}"))?;
        let bin_at = 20 + json_len;
        let bin = match data.get(bin_at..bin_at + 8) {
            Some(_) => data
                .get(bin_at + 8..bin_at + 8 + u32_at(bin_at)?)
                .ok_or("truncated glb")?
                .to_vec(),
            None => Vec::new(),
        };
        let nodes = json["nodes"].as_array().ok_or("glTF has no nodes")?;
        let names = nodes
            .iter()
            .map(|n| n["name"].as_str().unwrap_or("").to_string())
            .collect();
        let mut parent = HashMap::new();
        for (p, n) in nodes.iter().enumerate() {
            for c in n["children"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(json_usize)
            {
                parent.insert(c, p);
            }
        }
        let joints = json["skins"][0]["joints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(json_usize)
            .collect();
        Ok(Glb {
            json,
            bin,
            names,
            parent,
            joints,
        })
    }

    /// Full names of all animations.
    pub fn animations(&self) -> Vec<String> {
        self.json["animations"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| a["name"].as_str().unwrap_or("").to_string())
            .collect()
    }

    /// The skin's joints with their rest pose.
    pub fn skeleton(&self) -> Vec<Joint> {
        let index: HashMap<usize, usize> = self
            .joints
            .iter()
            .enumerate()
            .map(|(i, &n)| (n, i))
            .collect();
        self.joints
            .iter()
            .map(|&n| {
                let node = &self.json["nodes"][n];
                let f = |k: &str, d: &[f64]| -> Vec<f64> {
                    node[k].as_array().map_or(d.to_vec(), |a| {
                        a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect()
                    })
                };
                let (t, r) = (
                    f("translation", &[0.0; 3]),
                    f("rotation", &[0.0, 0.0, 0.0, 1.0]),
                );
                Joint {
                    name: self.names[n].clone(),
                    parent: self.parent.get(&n).and_then(|p| index.get(p).copied()),
                    t: [t[0], t[1], t[2]],
                    r: [r[0], r[1], r[2], r[3]],
                }
            })
            .collect()
    }

    fn accessor(&self, i: &Json) -> Result<Vec<Vec<f32>>, String> {
        let json = &self.json;
        let a = &json["accessors"][json_usize(i).ok_or("bad accessor index")?];
        if a["componentType"].as_u64() != Some(5126) {
            return Err("only float glTF animation data is supported".into());
        }
        let k = match a["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            t => return Err(format!("unsupported accessor type {t:?}")),
        };
        let count = json_usize(&a["count"]).ok_or("accessor without count")?;
        let view = &json["bufferViews"]
            [json_usize(&a["bufferView"]).ok_or("accessor without bufferView")?];
        let start = json_usize(&view["byteOffset"]).unwrap_or(0)
            + json_usize(&a["byteOffset"]).unwrap_or(0);
        let stride = json_usize(&view["byteStride"]).unwrap_or(k * 4);
        (0..count)
            .map(|n| {
                (0..k)
                    .map(|c| {
                        let o = start + n * stride + c * 4;
                        let b = self
                            .bin
                            .get(o..o + 4)
                            .ok_or("accessor reads past the buffer")?;
                        Ok(f32::from_le_bytes(
                            b.try_into().map_err(|_| "truncated buffer")?,
                        ))
                    })
                    .collect()
            })
            .collect()
    }

    /// One animation, by full name or its last `/` part.
    pub fn clip(&self, clip: &str) -> Result<Clip, String> {
        let joints: HashSet<usize> = self.joints.iter().copied().collect();
        let anim = self.json["animations"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| {
                let n = a["name"].as_str().unwrap_or("");
                n == clip || n.rsplit('/').next() == Some(clip)
            })
            .ok_or(format!("no animation named '{clip}'"))?;
        let mut tracks = Vec::new();
        for ch in anim["channels"].as_array().into_iter().flatten() {
            let node = json_usize(&ch["target"]["node"]).ok_or("channel without node")?;
            let s =
                &anim["samplers"][json_usize(&ch["sampler"]).ok_or("channel without sampler")?];
            let interp = s["interpolation"].as_str().unwrap_or("LINEAR");
            if interp != "LINEAR" {
                return Err(format!("unsupported interpolation {interp}"));
            }
            let times = self
                .accessor(&s["input"])?
                .into_iter()
                .map(|t| t[0])
                .collect();
            tracks.push(Track {
                node: self.names.get(node).cloned().unwrap_or_default(),
                path: ch["target"]["path"].as_str().unwrap_or("").to_string(),
                root: joints.contains(&node)
                    && !self.parent.get(&node).is_some_and(|p| joints.contains(p)),
                times,
                values: self.accessor(&s["output"])?,
            });
        }
        let name = anim["name"].as_str().unwrap_or(clip);
        Ok(Clip {
            name: name.rsplit('/').next().unwrap_or(name).to_string(),
            tracks,
        })
    }
}

/// Reads one animation from a binary glTF (.glb).
pub fn load_clip(data: &[u8], clip: &str) -> Result<Clip, String> {
    Glb::parse(data)?.clip(clip)
}

impl Clip {
    pub fn length(&self) -> f32 {
        self.tracks
            .iter()
            .flat_map(|t| t.times.iter().copied())
            .fold(0.0, f32::max)
    }

    /// Linear sample of one track at clip time `t` (held before the first and after the last key).
    fn sample(track: &Track, t: f32) -> Vec<f32> {
        let k = track.times.partition_point(|&x| x <= t);
        if k == 0 {
            return track.values[0].clone();
        }
        if k >= track.times.len() {
            return track.values[track.times.len() - 1].clone();
        }
        let (t0, t1) = (track.times[k - 1], track.times[k]);
        let u = if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 };
        let (a, b) = (&track.values[k - 1], &track.values[k]);
        // Quaternions: flip b to a's hemisphere, then a normalized lerp.
        let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let sign = if a.len() == 4 && dot < 0.0 { -1.0 } else { 1.0 };
        let mut v: Vec<f32> = a
            .iter()
            .zip(b)
            .map(|(x, y)| x + (sign * y - x) * u)
            .collect();
        if v.len() == 4 {
            let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
            v.iter_mut().for_each(|x| *x /= n);
        }
        v
    }
}

/// Model-space joint positions in Source inches (Z up) at clip time `t`: the rest pose with the
/// clip's tracks applied (no clip = rest pose), by the same rules as `bake`.
pub fn pose(skeleton: &[Joint], clip: Option<&Clip>, t: f32) -> Vec<[f64; 3]> {
    let mut local: Vec<([f64; 3], [f64; 4])> = skeleton.iter().map(|j| (j.t, j.r)).collect();
    if let Some(clip) = clip {
        let index: HashMap<&str, usize> = skeleton
            .iter()
            .enumerate()
            .map(|(i, j)| (j.name.as_str(), i))
            .collect();
        for tr in &clip.tracks {
            let Some(&i) = index.get(tr.node.as_str()) else {
                continue;
            };
            let v: Vec<f64> = Clip::sample(tr, t).into_iter().map(|x| x as f64).collect();
            match tr.path.as_str() {
                "translation" => local[i].0 = [v[0], v[1], v[2]],
                "rotation" => local[i].1 = [v[0], v[1], v[2], v[3]],
                _ => {}
            }
        }
    }
    let mut world: Vec<([f64; 3], [f64; 4])> = Vec::with_capacity(skeleton.len());
    for (i, j) in skeleton.iter().enumerate() {
        let (t, r) = local[i];
        let t = [
            t[0] * METERS_TO_INCHES,
            t[1] * METERS_TO_INCHES,
            t[2] * METERS_TO_INCHES,
        ];
        // Exported skins list parents first; a parent not placed yet counts as the root.
        world.push(match j.parent.filter(|&p| p < i) {
            Some(p) => {
                let (pt, pr) = world[p];
                let o = rotate(pr, t);
                ([pt[0] + o[0], pt[1] + o[1], pt[2] + o[2]], qmul(pr, r))
            }
            None => (rotate(C, t), qmul(C, r)),
        });
    }
    world.into_iter().map(|w| w.0).collect()
}

pub(crate) fn qmul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub(crate) fn rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let r = qmul(
        qmul(q, [v[0], v[1], v[2], 0.0]),
        [-q[0], -q[1], -q[2], q[3]],
    );
    [r[0], r[1], r[2]]
}

// ---------- session lookups ----------

pub(crate) fn elem(doc: &Doc, i: usize, attr: &str) -> Option<usize> {
    match doc.elements[i].get(attr)? {
        Value::Element(k) if *k >= 0 => Some(*k as usize),
        _ => None,
    }
}

pub(crate) fn elems(doc: &Doc, i: usize, attr: &str) -> Vec<usize> {
    match doc.elements[i].get(attr) {
        Some(Value::Array(_, items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::Element(k) if *k >= 0 => Some(*k as usize),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn time_of(doc: &Doc, i: Option<usize>, attr: &str) -> i64 {
    match i.and_then(|i| doc.elements[i].get(attr)) {
        Some(Value::Time(t)) => *t as i64,
        _ => 0,
    }
}

pub(crate) struct AnimSet {
    /// Shot time = log time + shift, in ticks.
    pub(crate) shift: i64,
    /// Control name -> (position channel, orientation channel).
    pub(crate) controls: HashMap<String, (Option<usize>, Option<usize>)>,
}

pub(crate) fn animset(doc: &Doc, name: &str) -> Result<AnimSet, String> {
    let find = |ty: &str| {
        doc.elements
            .iter()
            .position(|e| e.ty == ty && e.name == name)
    };
    let set = find("DmeAnimationSet").ok_or(format!("no animation set named '{name}'"))?;
    // SFM names the channels clip that plays an animation set after the set.
    let tf = find("DmeChannelsClip").and_then(|c| elem(doc, c, "timeFrame"));
    let controls = elems(doc, set, "controls")
        .into_iter()
        .filter(|&c| doc.elements[c].ty == "DmeTransformControl")
        .map(|c| {
            let e = &doc.elements[c];
            (
                e.name.clone(),
                (
                    elem(doc, c, "positionChannel"),
                    elem(doc, c, "orientationChannel"),
                ),
            )
        })
        .collect();
    Ok(AnimSet {
        shift: time_of(doc, tf, "start") - time_of(doc, tf, "offset"),
        controls,
    })
}

/// The first log layer behind a channel.
pub(crate) fn layer(doc: &Doc, channel: Option<usize>) -> Option<usize> {
    let log = elem(doc, channel?, "log")?;
    elems(doc, log, "layers").first().copied()
}

pub(crate) fn set_attr(doc: &mut Doc, i: usize, name: &str, v: Value) {
    let attrs = &mut doc.elements[i].attrs;
    match attrs.iter_mut().find(|(n, _)| n == name) {
        Some(slot) => slot.1 = v,
        None => attrs.push((name.to_string(), v)),
    }
}

/// Replaces the bone logs of `set_name` with the clip's keys, starting at shot time `at` seconds.
/// With `merge`, keys of the log outside the clip's time span are kept (for several clips in a row).
/// With `until`, keys after that shot time are dropped (a looped copy cut by the next clip).
pub fn bake(
    doc: &mut Doc,
    clip: &Clip,
    set_name: &str,
    at: f64,
    merge: bool,
    until: Option<f64>,
) -> Result<String, String> {
    let set = animset(doc, set_name)?;
    let last = until.map_or(i64::MAX, |u| (u * 10000.0).round() as i64);
    // The clip's span in log ticks: merging replaces every old key inside it, for every track.
    let tick = |s: f64| (s * 10000.0).round() as i64;
    let (lo, hi) = (
        (tick(at) - set.shift) as i32,
        (tick(at + clip.length() as f64).min(last) - set.shift) as i32,
    );
    let mut bones = HashSet::new();
    let mut scale = 0;
    let mut length = 0f32;
    for t in &clip.tracks {
        length = t.times.iter().copied().fold(length, f32::max);
        let Some(&(pos, ori)) = set.controls.get(&t.node) else {
            continue;
        };
        let (channel, code) = match t.path.as_str() {
            "translation" => (pos, 10),
            "rotation" => (ori, 13),
            "scale" => {
                scale += 1;
                continue;
            }
            _ => continue,
        };
        let layer = layer(doc, channel).ok_or(format!("bone control '{}' has no log", t.node))?;
        let kept = t
            .times
            .iter()
            .take_while(|&&s| ((at + s as f64) * 10000.0).round() as i64 <= last)
            .count();
        if kept == 0 {
            continue; // cut entirely by `until`: the log keeps what it had
        }
        let times = t.times[..kept]
            .iter()
            .map(|&s| Value::Time((((at + s as f64) * 10000.0).round() as i64 - set.shift) as i32))
            .collect();
        let values = t.values[..kept]
            .iter()
            .map(|v| {
                let v: Vec<f64> = v.iter().map(|&x| x as f64).collect();
                let out: Vec<f64> = if code == 10 {
                    let p = [
                        v[0] * METERS_TO_INCHES,
                        v[1] * METERS_TO_INCHES,
                        v[2] * METERS_TO_INCHES,
                    ];
                    (if t.root { rotate(C, p) } else { p }).to_vec()
                } else {
                    let q = [v[0], v[1], v[2], v[3]];
                    (if t.root { qmul(C, q) } else { q }).to_vec()
                };
                Value::Floats(code, out.into_iter().map(|x| x as f32).collect())
            })
            .collect();
        let (mut times, mut values): (Vec<Value>, Vec<Value>) = (times, values);
        if merge {
            let span = |v: &Value| if let Value::Time(t) = v { *t } else { 0 };
            let old = |a: &str| match doc.elements[layer].get(a) {
                Some(Value::Array(_, items)) => items.clone(),
                _ => Vec::new(),
            };
            let mut keys: Vec<(Value, Value)> = old("times")
                .into_iter()
                .zip(old("values"))
                .filter(|(t, _)| !(lo..=hi).contains(&span(t)))
                .chain(times.into_iter().zip(values))
                .collect();
            keys.sort_by_key(|(t, _)| span(t));
            (times, values) = keys.into_iter().unzip();
        }
        set_attr(doc, layer, "times", Value::Array(7, times));
        set_attr(doc, layer, "values", Value::Array(code, values));
        bones.insert(t.node.as_str());
    }
    let ignored = if scale > 0 {
        format!(", {scale} scale tracks ignored")
    } else {
        String::new()
    };
    Ok(format!(
        "{set_name}: baked {} ({} s) at {}: {} bones{ignored}",
        clip.name,
        time_text((length as f64 * 10000.0).round() as i32),
        time_text((at * 10000.0).round() as i32),
        bones.len()
    ))
}

/// Position and orientation keys of each bone, in shot time.
pub fn keys(doc: &Doc, set_name: &str, bones: &[&str]) -> Result<String, String> {
    let set = animset(doc, set_name)?;
    let mut o = String::new();
    for bone in bones {
        let &(pos, ori) = set
            .controls
            .get(*bone)
            .ok_or(format!("no bone control named '{bone}'"))?;
        for (kind, channel) in [("position", pos), ("orientation", ori)] {
            let layer = layer(doc, channel).ok_or(format!("bone control '{bone}' has no log"))?;
            let list = |a: &str| match doc.elements[layer].get(a) {
                Some(Value::Array(_, items)) => items.clone(),
                _ => Vec::new(),
            };
            let (times, values) = (list("times"), list("values"));
            o += &format!("{set_name} {bone} {kind}: {} keys\n", times.len());
            for (t, v) in times.iter().zip(&values) {
                let (Value::Time(t), Value::Floats(_, fs)) = (t, v) else {
                    continue;
                };
                let fs: Vec<String> = fs.iter().map(|f| float_text(*f)).collect();
                o += &format!(
                    "  {}  {}\n",
                    time_text((*t as i64 + set.shift) as i32),
                    fs.join(" ")
                );
            }
        }
    }
    Ok(o)
}
