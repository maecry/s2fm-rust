//! What a session shows at each rendered frame: the shot's frame range and the values its
//! channels drive (camera now; bones and particle control points use the same lookup).

use crate::bake::{elem, elems, layer, time_of};
use crate::dmx::{Doc, Value};
use std::collections::HashMap;

/// The frames SFM's movie export writes: `count` frames at `fps`, frame k at shot time
/// `start + k / fps` (seconds), `width` x `height` pixels.
pub struct Timing {
    pub fps: f64,
    pub count: usize,
    pub start: f64,
    pub width: u32,
    pub height: u32,
    pub map: String,
}

fn num(doc: &Doc, i: Option<usize>, attr: &str) -> Option<f64> {
    match doc.elements[i?].get(attr)? {
        Value::Float(f) => Some(*f as f64),
        Value::Int(n) => Some(*n as f64),
        _ => None,
    }
}

pub fn timing(doc: &Doc) -> Result<Timing, String> {
    let (movie, shot) = crate::shot::shot_clip(doc)?;
    let render = elem(doc, 0, "settings").and_then(|s| elem(doc, s, "renderSettings"));
    let fps = num(doc, render, "frameRate").ok_or("session has no frame rate")?;
    let tf = elem(doc, shot, "timeFrame");
    let ticks = |a| time_of(doc, tf, a) as f64 / 10000.0;
    let size = |a| num(doc, render, a).map_or(0, |v| v as u32);
    Ok(Timing {
        fps,
        count: (ticks("duration") * fps).round() as usize,
        // Shot time = movie time - start + offset; the export starts at movie time 0.
        start: ticks("offset") - ticks("start"),
        width: size("width"),
        height: size("height"),
        map: match doc.elements[movie].get("mapname") {
            Some(Value::Str(s)) => s.clone(),
            _ => String::new(),
        },
    })
}

/// Every channel by the (element, attribute) it drives, with its clip's shift
/// (shot ticks = log ticks + shift).
pub struct Channels(HashMap<(usize, String), (usize, i64)>);

impl Channels {
    pub fn new(doc: &Doc) -> Channels {
        let mut map = HashMap::new();
        for c in (0..doc.elements.len()).filter(|&i| doc.elements[i].ty == "DmeChannelsClip") {
            let tf = elem(doc, c, "timeFrame");
            let shift = time_of(doc, tf, "start") - time_of(doc, tf, "offset");
            for ch in elems(doc, c, "channels") {
                let attr = match doc.elements[ch].get("toAttribute") {
                    Some(Value::Str(s)) => s.clone(),
                    _ => continue,
                };
                if let Some(to) = elem(doc, ch, "toElement") {
                    map.insert((to, attr), (ch, shift));
                }
            }
        }
        Channels(map)
    }

    /// The value `attr` of element `el` has at shot time `t` (seconds): its channel's log
    /// sampled linearly (quaternions normalized, shortest way), held before the first and after
    /// the last key; the attribute's own value when no channel with keys drives it.
    pub fn value(&self, doc: &Doc, el: usize, attr: &str, t: f64) -> Option<Vec<f64>> {
        let own = || match doc.elements[el].get(attr)? {
            Value::Float(f) => Some(vec![*f as f64]),
            Value::Floats(_, v) => Some(v.iter().map(|&x| x as f64).collect()),
            _ => None,
        };
        let Some(&(ch, shift)) = self.0.get(&(el, attr.to_string())) else {
            return own();
        };
        let Some(l) = layer(doc, Some(ch)) else {
            return own();
        };
        let list = |a: &str| match doc.elements[l].get(a) {
            Some(Value::Array(_, items)) => items.as_slice(),
            _ => &[],
        };
        // Read in place: this runs per bone per frame.
        let (times, values) = (list("times"), list("values"));
        let time = |i: usize| match times[i] {
            Value::Time(t) => t as f64,
            _ => f64::NAN,
        };
        let value = |i: usize| match &values[i] {
            Value::Float(f) => Some(vec![*f as f64]),
            Value::Floats(_, f) => Some(f.iter().map(|&x| x as f64).collect()),
            _ => None,
        };
        if times.is_empty() || times.len() != values.len() {
            return self.operator(doc, ch, t).or_else(own);
        }
        let lt = t * 10000.0 - shift as f64;
        let i = times.partition_point(|k| matches!(k, Value::Time(k) if (*k as f64) <= lt));
        if i == 0 {
            return value(0);
        }
        if i == times.len() {
            return value(i - 1);
        }
        let w = (lt - time(i - 1)) / (time(i) - time(i - 1)).max(1e-9);
        let quat = doc.elements[l].ty == "DmeQuaternionLogLayer";
        Some(mix(&value(i - 1)?, &value(i)?, w, quat))
    }
}

impl Channels {
    /// The keys of the bool `attr` of `el` (a particle system's `emitting`): (shot time in
    /// seconds, value), in time order; empty when no channel with keys drives it.
    pub fn switches(&self, doc: &Doc, el: usize, attr: &str) -> Vec<(f64, bool)> {
        let Some(&(ch, shift)) = self.0.get(&(el, attr.to_string())) else {
            return Vec::new();
        };
        let Some(l) = layer(doc, Some(ch)) else {
            return Vec::new();
        };
        let list = |a: &str| match doc.elements[l].get(a) {
            Some(Value::Array(_, items)) => items.as_slice(),
            _ => &[],
        };
        list("times")
            .iter()
            .zip(list("values"))
            .filter_map(|(t, v)| match (t, v) {
                (Value::Time(t), Value::Bool(b)) => {
                    Some(((*t as i64 + shift) as f64 / 10000.0, *b))
                }
                _ => None,
            })
            .collect()
    }

    /// A channel with no keys of its own copies an operator's result: SFM's scaled controls
    /// (a camera's fieldOfView) key a 0..1 `value` that `lerp(value, lo, hi)` maps.
    /// shortcut: only that expression is evaluated; add a parser if other operators show up.
    fn operator(&self, doc: &Doc, ch: usize, t: f64) -> Option<Vec<f64>> {
        let op = elem(doc, ch, "fromElement")?;
        let e = &doc.elements[op];
        let is_lerp = matches!(e.get("expr"), Some(Value::Str(x)) if x.replace(' ', "") == "lerp(value,lo,hi)");
        if e.ty != "DmeExpressionOperator" || !is_lerp {
            return None;
        }
        let v = self.value(doc, op, "value", t)?;
        let (lo, hi) = (num(doc, Some(op), "lo")?, num(doc, Some(op), "hi")?);
        Some(vec![lo + (hi - lo) * v.first()?])
    }
}

/// Linear blend; quaternions take the shortest way and are renormalized.
fn mix(a: &[f64], b: &[f64], w: f64, quat: bool) -> Vec<f64> {
    let flip = quat && a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>() < 0.0;
    let v: Vec<f64> = a
        .iter()
        .zip(b)
        .map(|(x, y)| x + ((if flip { -y } else { *y }) - x) * w)
        .collect();
    if !quat {
        return v;
    }
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-12);
    v.iter().map(|x| x / n).collect()
}

/// The shot camera at one moment: Source position (inches), orientation (x, y, z, w; +X
/// forward, Z up) and SFM's horizontal field of view in degrees.
pub struct Cam {
    pub position: [f64; 3],
    pub orientation: [f64; 4],
    pub hfov: f64,
}

pub fn camera(doc: &Doc, ch: &Channels, t: f64) -> Result<Cam, String> {
    let (_, shot) = crate::shot::shot_clip(doc)?;
    let cam = elem(doc, shot, "camera").ok_or("shot has no camera")?;
    let tr = elem(doc, cam, "transform").ok_or("camera has no transform")?;
    let get = |el, attr: &str, n: usize| {
        ch.value(doc, el, attr, t)
            .filter(|v| v.len() == n)
            .ok_or(format!("camera has no {attr}"))
    };
    let (p, o, f) = (
        get(tr, "position", 3)?,
        get(tr, "orientation", 4)?,
        get(cam, "fieldOfView", 1)?,
    );
    Ok(Cam {
        position: [p[0], p[1], p[2]],
        orientation: [o[0], o[1], o[2], o[3]],
        hfov: f[0],
    })
}

/// `s2fm render --check`: the frame range and the camera at every frame.
pub fn check(doc: &Doc) -> Result<String, String> {
    let tm = timing(doc)?;
    let ch = Channels::new(doc);
    let mut o = format!(
        "{} frames at {} fps from shot time {:.4}, {}x{}, map {}\n",
        tm.count, tm.fps, tm.start, tm.width, tm.height, tm.map
    );
    for k in 0..tm.count {
        let t = tm.start + k as f64 / tm.fps;
        let c = camera(doc, &ch, t)?;
        let f = |v: &[f64]| {
            v.iter()
                .map(|x| format!("{x:.3}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        o += &format!(
            "{k:04} {t:.4}  position {}  orientation {}  fov {:.3}\n",
            f(&c.position),
            f(&c.orientation),
            c.hfov
        );
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    #[test]
    fn quaternions_blend_the_short_way() {
        let a = [0.0, 0.0, 0.0, 1.0];
        let b = [0.0, 0.0, 0.0, -1.0]; // the same rotation
        assert_eq!(super::mix(&a, &b, 0.5, true), vec![0.0, 0.0, 0.0, 1.0]);
        assert_eq!(
            super::mix(&[0.0, 2.0], &[2.0, 4.0], 0.25, false),
            vec![0.5, 2.5]
        );
    }
}
