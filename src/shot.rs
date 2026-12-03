//! Builds a shot from a JSON description on top of a template session (one SFM made with the
//! heroes and particle systems already added): map, length, camera, hero placement and clips,
//! particle placement and timing.

use crate::bake::{self, Clip, animset, elem, elems, layer, qmul, set_attr};
use crate::dmx::{Doc, Value, float_text, time_text};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

fn ticks(s: f64) -> i64 {
    (s * 10000.0).round() as i64
}

/// Source orientation looking along +X, yawed about Z then pitched (positive = down), no roll.
pub fn look(from: [f64; 3], to: [f64; 3]) -> [f64; 4] {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
    let (yaw, pitch) = (d[1].atan2(d[0]), -(d[2] / len).asin());
    qmul(
        yaw_q(yaw),
        [0.0, (pitch / 2.0).sin(), 0.0, (pitch / 2.0).cos()],
    )
}

pub fn yaw_q(yaw_rad: f64) -> [f64; 4] {
    [0.0, 0.0, (yaw_rad / 2.0).sin(), (yaw_rad / 2.0).cos()]
}

fn floats(code: u8, v: &[f64]) -> Value {
    Value::Floats(code, v.iter().map(|&x| x as f32).collect())
}

fn text(v: &[f64]) -> String {
    v.iter()
        .map(|&x| float_text(x as f32))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Sets a transform control's position and orientation logs to the given (log ticks, value) keys;
/// an empty list leaves that log alone. The control and the transform it drives take the first key.
fn place(
    doc: &mut Doc,
    set: &str,
    control: &str,
    pos: &[(i64, [f64; 3])],
    ori: &[(i64, [f64; 4])],
) -> Result<(), String> {
    let s = animset(doc, set)?;
    let &(pc, oc) = s
        .controls
        .get(control)
        .ok_or(format!("animation set '{set}' has no control '{control}'"))?;
    let pos: Vec<(i64, Vec<f64>)> = pos.iter().map(|(t, v)| (*t, v.to_vec())).collect();
    let ori: Vec<(i64, Vec<f64>)> = ori.iter().map(|(t, v)| (*t, v.to_vec())).collect();
    for (chan, code, keys) in [(pc, 10, pos), (oc, 13, ori)] {
        let Some((_, first)) = keys.first().cloned() else {
            continue;
        };
        let layer = layer(doc, chan).ok_or(format!("control '{control}' has no log"))?;
        let times = keys.iter().map(|(t, _)| Value::Time(*t as i32)).collect();
        let values = keys.iter().map(|(_, v)| floats(code, v)).collect();
        set_attr(doc, layer, "times", Value::Array(7, times));
        set_attr(doc, layer, "values", Value::Array(code, values));
        if let Some(c) = chan {
            let (from, to) = (elem(doc, c, "fromElement"), elem(doc, c, "toElement"));
            for (e, attr) in [(from, "fromAttribute"), (to, "toAttribute")] {
                let name = match doc.elements[c].get(attr) {
                    Some(Value::Str(s)) => s.clone(),
                    _ => continue,
                };
                if let Some(e) = e {
                    set_attr(doc, e, &name, floats(code, &first));
                }
            }
        }
    }
    Ok(())
}

/// Sets a bool channel of a set's channels clip to on during [start, stop] shot seconds, off otherwise.
fn switch(doc: &mut Doc, set: &str, channel: &str, start: f64, stop: f64) -> Result<(), String> {
    let shift = animset(doc, set)?.shift;
    let clip = doc
        .elements
        .iter()
        .position(|e| e.ty == "DmeChannelsClip" && e.name == set)
        .ok_or(format!("no channels clip for '{set}'"))?;
    let chan = elems(doc, clip, "channels")
        .into_iter()
        .find(|&c| doc.elements[c].name == channel)
        .ok_or(format!("'{set}' has no '{channel}'"))?;
    let layer = layer(doc, Some(chan)).ok_or(format!("'{channel}' has no log"))?;
    let (a, b) = (ticks(start) - shift, ticks(stop) - shift);
    let t = |x: i64| Value::Time(x as i32);
    set_attr(
        doc,
        layer,
        "times",
        Value::Array(7, vec![t(a - 1), t(a), t(b), t(b + 1)]),
    );
    let on = [false, true, true, false].map(Value::Bool).to_vec();
    set_attr(doc, layer, "values", Value::Array(4, on));
    Ok(())
}

fn set_time(doc: &mut Doc, el: Option<usize>, attr: &str, t: i64) {
    if let Some(tf) = el.and_then(|e| elem(doc, e, "timeFrame")) {
        set_attr(doc, tf, attr, Value::Time(t as i32));
    }
}

/// A shot description: what `shot.json` holds and what the editor edits.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub duration: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    #[serde(default)]
    pub heroes: Vec<Hero>,
    #[serde(default)]
    pub particles: Vec<Particle>,
    /// Render size in pixels, `[width, height]`; the template's when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<[u32; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    pub position: [f64; 3],
    pub look_at: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fov: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    pub animset: String,
    #[serde(default)]
    pub position: [f64; 3],
    #[serde(default)]
    pub yaw: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gltf: Option<String>,
    #[serde(default)]
    pub clips: Vec<ClipAt>,
    /// Keys that move the hero over the shot; when present they replace `position` and `yaw`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub motion: Vec<Key>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub t: f64,
    pub position: [f64; 3],
    #[serde(default)]
    pub yaw: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClipAt {
    pub clip: String,
    #[serde(default)]
    pub at: f64,
    /// Loops the clip from `at` until this shot time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Particle {
    pub animset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f64; 3]>,
    #[serde(default)]
    pub start: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
}

impl Shot {
    pub fn parse(text: &str) -> Result<Shot, String> {
        serde_json::from_str(text).map_err(|e| format!("bad shot description: {e}"))
    }
}

/// The session's active movie clip and its first shot.
pub fn shot_clip(doc: &Doc) -> Result<(usize, usize), String> {
    let movie = elem(doc, 0, "activeClip").ok_or("session has no active clip")?;
    let shot = elem(doc, movie, "subClipTrackGroup")
        .into_iter()
        .flat_map(|g| elems(doc, g, "tracks"))
        .flat_map(|t| elems(doc, t, "children"))
        .next()
        .ok_or("session has no shot")?;
    Ok((movie, shot))
}

/// Applies `desc` to the template; glTF paths are relative to `base`.
/// Returns the summary printed by `s2fm shot`.
pub fn shot(doc: &mut Doc, desc: &Shot, base: &Path, seed: &str) -> Result<String, String> {
    let (movie, shot_clip) = shot_clip(doc)?;
    let mut out = String::new();
    let dur = desc.duration;
    set_time(doc, Some(movie), "duration", ticks(dur));
    set_time(doc, Some(shot_clip), "duration", ticks(dur));
    // Channels clips run from their (negative) start to the same margin past the shot's end.
    let clips: Vec<usize> = (0..doc.elements.len())
        .filter(|&i| doc.elements[i].ty == "DmeChannelsClip")
        .collect();
    for c in clips {
        let start = bake::time_of(doc, elem(doc, c, "timeFrame"), "start");
        set_time(doc, Some(c), "duration", ticks(dur) - 2 * start);
    }
    if let Some(map) = &desc.map {
        set_attr(doc, movie, "mapname", Value::Str(map.clone()));
    }
    let map = match doc.elements[movie].get("mapname") {
        Some(Value::Str(s)) => s.clone(),
        _ => String::new(),
    };
    out += &format!(
        "{}: {} s on {map}
",
        doc.elements[shot_clip].name,
        time_text(ticks(dur) as i32)
    );

    if let Some([w, h]) = desc.resolution {
        let settings = elem(doc, 0, "settings").ok_or("session has no settings")?;
        for name in ["renderSettings", "movieSettings"] {
            let el = elem(doc, settings, name).ok_or(format!("session has no {name}"))?;
            set_attr(doc, el, "width", Value::Int(w as i32));
            set_attr(doc, el, "height", Value::Int(h as i32));
        }
        out += &format!(
            "render {w}x{h}
"
        );
    }

    if let Some(cam) = &desc.camera {
        let c = elem(doc, shot_clip, "camera").ok_or("shot has no camera")?;
        let ori = look(cam.position, cam.look_at);
        let tr = elem(doc, c, "transform").ok_or("camera has no transform")?;
        set_attr(doc, tr, "position", floats(10, &cam.position));
        set_attr(doc, tr, "orientation", floats(13, &ori));
        if let Some(f) = cam.fov {
            set_attr(doc, c, "fieldOfView", Value::Float(f as f32));
        }
        let fov = match doc.elements[c].get("fieldOfView") {
            Some(Value::Float(f)) => float_text(*f),
            _ => "-".into(),
        };
        out += &format!(
            "camera  {}  orientation {}  fov {fov}
",
            text(&cam.position),
            text(&ori)
        );
    }

    let mut glbs: HashMap<String, Vec<u8>> = HashMap::new();
    for h in &desc.heroes {
        if h.motion.is_empty() {
            let ori = yaw_q(h.yaw.to_radians());
            place(
                doc,
                &h.animset,
                "rootTransform",
                &[(0, h.position)],
                &[(0, ori)],
            )?;
            out += &format!(
                "{}  {}  orientation {}\n",
                h.animset,
                text(&h.position),
                text(&ori)
            );
        } else {
            let shift = animset(doc, &h.animset)?.shift;
            let mut motion: Vec<&Key> = h.motion.iter().collect();
            motion.sort_by(|a, b| a.t.total_cmp(&b.t));
            let tk = |k: &Key| ticks(k.t) - shift;
            let pos: Vec<_> = motion.iter().map(|k| (tk(k), k.position)).collect();
            let ori: Vec<_> = motion
                .iter()
                .map(|k| (tk(k), yaw_q(k.yaw.to_radians())))
                .collect();
            place(doc, &h.animset, "rootTransform", &pos, &ori)?;
            out += &format!("{}  {} motion keys\n", h.animset, h.motion.len());
        }
        if h.clips.is_empty() {
            continue;
        }
        let gltf = h
            .gltf
            .as_deref()
            .ok_or("a hero with clips needs \"gltf\"")?;
        let path = base.join(gltf);
        if !glbs.contains_key(gltf) {
            let data = std::fs::read(&path)
                .map_err(|e| format!("{}: cannot open: {e}", path.display()))?;
            glbs.insert(gltf.to_string(), data);
        }
        let mut clips: Vec<&ClipAt> = h.clips.iter().collect();
        clips.sort_by(|a, b| a.at.total_cmp(&b.at));
        let mut merge = false;
        for c in clips {
            let clip: Clip = bake::load_clip(&glbs[gltf], &c.clip)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            let line = bake::bake(doc, &clip, &h.animset, c.at, merge, c.until)?;
            merge = true;
            let mut copies = 1;
            if let Some(until) = c.until {
                let len = (clip.length() as f64).max(1.0 / 30.0);
                while c.at + copies as f64 * len < until {
                    bake::bake(
                        doc,
                        &clip,
                        &h.animset,
                        c.at + copies as f64 * len,
                        true,
                        Some(until),
                    )?;
                    copies += 1;
                }
            }
            let looped = match c.until {
                Some(u) => format!(
                    ", looped to {} ({copies} times)",
                    time_text(ticks(u) as i32)
                ),
                None => String::new(),
            };
            out += &format!(
                "  {}{looped}\n",
                line.split_once(": ").map_or(line.as_str(), |x| x.1)
            );
        }
    }

    for p in &desc.particles {
        let stop = p.stop.unwrap_or(dur);
        let when = format!(
            "on {} to {}",
            time_text(ticks(p.start) as i32),
            time_text(ticks(stop) as i32)
        );
        match p.position {
            Some(pos) => {
                place(doc, &p.animset, "controlPoint0", &[(0, pos)], &[])?;
                out += &format!(
                    "{}  {}  {when}
",
                    p.animset,
                    text(&pos)
                );
            }
            None => {
                out += &format!(
                    "{}  {when}
",
                    p.animset
                )
            }
        }
        for ch in ["emitting channel", "visible channel", "simulating channel"] {
            switch(doc, &p.animset, ch, p.start, stop)?;
        }
    }
    doc.fresh_ids(seed);
    Ok(out)
}

/// The animation sets of the session's first shot: name, whether it drives a particle system,
/// and its model or particle system path.
pub fn animsets(doc: &Doc) -> Vec<(String, bool, String)> {
    let Ok((_, s)) = shot_clip(doc) else {
        return Vec::new();
    };
    let str_of = |e: Option<usize>, attr: &str| match e.and_then(|e| doc.elements[e].get(attr)) {
        Some(Value::Str(s)) => s.clone(),
        _ => String::new(),
    };
    elems(doc, s, "animationSets")
        .into_iter()
        .map(|a| match elem(doc, a, "particle system") {
            Some(p) => (
                doc.elements[a].name.clone(),
                true,
                str_of(Some(p), "particleSystemType"),
            ),
            None => (
                doc.elements[a].name.clone(),
                false,
                str_of(elem(doc, a, "gameModel"), "modelName"),
            ),
        })
        .collect()
}
