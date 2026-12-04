//! The session's particle systems (DmeGameParticleSystem) drawn as simple glowing sprites, not
//! Valve's particle system: each system is sorted by its file name into a few looks (a tracer
//! streak, a muzzle flash, a burst of sparks, a ground ring or scorch, a glowing projectile),
//! coloured by its hero, and timed from its `emitting` keys.
//! shortcut: looks, colours and lifetimes are hand-tuned against SFM plates, not read from the
//! vpcf; export the vpcf if an effect needs its real shape.

use crate::bake::elems;
use crate::dmx::{Doc, Value};
use crate::timeline::Channels;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A bright streak flying from control point 0 to 1.
    Tracer,
    /// A short flash at control point 0.
    Muzzle,
    /// Sparks and a flash thrown out from control point 0.
    Burst,
    /// A bullet hit: a few sparks, gone in a blink.
    Impact,
    /// A ring spreading over the ground at control point 0.
    Ring,
    /// A dark mark left on the ground at control point 0.
    Scorch,
    /// A glow following control point 0 while it emits.
    Projectile,
}

/// The look a particle system file gets, None for those not drawn.
pub fn kind(file: &str) -> Option<Kind> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let has = |k: &str| name.contains(k);
    Some(if has("ground_dark") || has("scorch") {
        Kind::Scorch
    } else if has("ground") && has("projected") {
        Kind::Ring
    } else if has("muzzle_flash") {
        Kind::Muzzle
    } else if has("impact") || has("_hit") {
        Kind::Impact
    } else if has("explode") || has("explosion") || has("strike") || has("bounce") {
        Kind::Burst
    } else if has("tracer") {
        Kind::Tracer
    } else if has("projectile") || has("missile") || has("_bolt") {
        Kind::Projectile
    } else {
        return None;
    })
}

/// The effect's colour (linear, HDR) by the hero folder it comes from.
/// shortcut: one colour per hero, picked from SFM plates.
fn colour(file: &str) -> [f32; 3] {
    let hero = file.split('/').nth(2).unwrap_or("");
    match hero {
        "ratking" => [1.0, 0.45, 0.12],
        "kelvin" => [0.45, 0.75, 1.0],
        "haze" => [0.75, 0.4, 1.0],
        "mirage" => [1.0, 0.7, 0.3],
        "warden" => [0.4, 0.65, 1.0],
        "magician" => [0.7, 0.4, 1.0],
        "baba" => [0.5, 1.0, 0.4],
        "ghost" => [1.0, 0.3, 0.4],
        _ => [1.0, 0.8, 0.5],
    }
}

/// Seconds each look stays after its emission starts (a tracer: after it lands).
fn lifetime(k: Kind) -> f64 {
    match k {
        Kind::Tracer => 0.05,
        Kind::Muzzle => 0.07,
        Kind::Burst => 0.6,
        Kind::Impact => 0.2,
        Kind::Ring => 0.5,
        Kind::Scorch => 6.0,
        Kind::Projectile => 0.0,
    }
}

/// Tracer speed, inches per second.
const TRACER_SPEED: f64 = 12000.0;

pub struct System {
    pub file: String,
    pub kind: Kind,
    el: usize,
    points: Vec<usize>,
    seed: u32,
}

/// The drawable particle systems of the session, and how many of each other file were skipped.
pub fn find(doc: &Doc) -> (Vec<System>, Vec<(String, usize)>) {
    let mut out = Vec::new();
    let mut skipped: Vec<(String, usize)> = Vec::new();
    for el in (0..doc.elements.len()).filter(|&i| doc.elements[i].ty == "DmeGameParticleSystem") {
        let Some(Value::Str(file)) = doc.elements[el].get("particleSystemType") else {
            continue;
        };
        match kind(file) {
            Some(kind) => out.push(System {
                file: file.clone(),
                kind,
                el,
                points: elems(doc, el, "controlPoints"),
                seed: el as u32,
            }),
            None => match skipped.iter_mut().find(|(f, _)| f == file) {
                Some(s) => s.1 += 1,
                None => skipped.push((file.clone(), 1)),
            },
        }
    }
    (out, skipped)
}

/// When a system emits: (start, stop) shot times; stop is None while it still emits.
pub fn spans(keys: &[(f64, bool)]) -> Vec<(f64, Option<f64>)> {
    let mut out: Vec<(f64, Option<f64>)> = Vec::new();
    let mut on = false;
    for &(t, b) in keys {
        if b && !on {
            out.push((t, None));
        } else if !b
            && on
            && let Some(last) = out.last_mut()
        {
            last.1 = Some(t);
        }
        on = b;
    }
    out
}

/// One sprite: centre (inches), size (inches), colour (linear HDR, a = shape: 0 soft disc,
/// 1 streak along `axis`, 2 ring on the ground, 3 dark ground mark), axis (xyz; w unused).
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub pos: [f32; 3],
    pub size: f32,
    pub colour: [f32; 4],
    pub axis: [f32; 4],
}

fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32
}

impl System {
    fn point(&self, doc: &Doc, ch: &Channels, i: usize, t: f64) -> Option<[f64; 3]> {
        let tr = *self.points.get(i)?;
        let p = ch.value(doc, tr, "position", t)?;
        (p.len() == 3).then(|| [p[0], p[1], p[2]])
    }

    /// The sprites this system shows at shot time `t`.
    pub fn sprites(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Sprite>) {
        let keys = ch.switches(doc, self.el, "emitting");
        let c = colour(&self.file);
        for (start, stop) in spans(&keys) {
            if t < start {
                continue;
            }
            let age = t - start;
            let Some(p0) = self.point(doc, ch, 0, t) else {
                continue;
            };
            let f = |v: [f64; 3]| v.map(|x| x as f32);
            match self.kind {
                Kind::Projectile => {
                    if stop.is_some_and(|s| t > s) {
                        continue;
                    }
                    out.push(Sprite {
                        pos: f(p0),
                        size: 14.0,
                        colour: [c[0] * 4.0, c[1] * 4.0, c[2] * 4.0, 0.0],
                        axis: [0.0; 4],
                    });
                }
                Kind::Tracer => {
                    let Some(p1) = self.point(doc, ch, 1, t) else {
                        continue;
                    };
                    let d: Vec<f64> = (0..3).map(|k| p1[k] - p0[k]).collect();
                    let len = d.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-6);
                    let flight = len / TRACER_SPEED;
                    if age > flight + lifetime(Kind::Tracer) {
                        continue;
                    }
                    // The streak's head, and its tail 120 inches behind (not before the muzzle).
                    let head = (age * TRACER_SPEED).min(len);
                    let tail = (head - 120.0).max(0.0);
                    let mid = (head + tail) / 2.0;
                    let at = |s: f64| {
                        std::array::from_fn::<f32, 3, _>(|k| (p0[k] + d[k] / len * s) as f32)
                    };
                    out.push(Sprite {
                        pos: at(mid),
                        size: 1.5,
                        colour: [c[0] * 12.0, c[1] * 12.0, c[2] * 12.0, 1.0],
                        axis: [
                            (d[0] / len) as f32,
                            (d[1] / len) as f32,
                            (d[2] / len) as f32,
                            ((head - tail) / 2.0) as f32,
                        ],
                    });
                }
                Kind::Muzzle => {
                    let life = lifetime(Kind::Muzzle);
                    if age > life {
                        continue;
                    }
                    let k = (1.0 - age / life) as f32;
                    out.push(Sprite {
                        pos: f(p0),
                        size: 10.0,
                        colour: [c[0] * 8.0 * k, c[1] * 8.0 * k, c[2] * 8.0 * k, 0.0],
                        axis: [0.0; 4],
                    });
                }
                Kind::Burst | Kind::Impact => {
                    let small = self.kind == Kind::Impact;
                    let life = lifetime(self.kind);
                    if age > life {
                        continue;
                    }
                    let k = (1.0 - age / life) as f32;
                    // The flash: big and short.
                    let flash = if small { 0.05 } else { 0.15 };
                    if age < flash {
                        let fk = (1.0 - age / flash) as f32;
                        out.push(Sprite {
                            pos: f(p0),
                            size: if small { 8.0 } else { 40.0 },
                            colour: [c[0] * 6.0 * fk, c[1] * 5.0 * fk, c[2] * 4.0 * fk, 0.0],
                            axis: [0.0; 4],
                        });
                    }
                    // Sparks: thrown out and up, falling, streaked along their way.
                    let (sparks, fast) = if small { (8, 0.4) } else { (24, 1.0) };
                    for i in 0..sparks {
                        let r = |j: u32| hash(self.seed.wrapping_mul(97).wrapping_add(i * 7 + j));
                        let yaw = r(0) as f64 * std::f64::consts::TAU;
                        let up = 0.2 + 0.8 * r(1) as f64;
                        let speed = (150.0 + 350.0 * r(2) as f64) * fast;
                        let side = (1.0 - up * up).sqrt();
                        let v = [
                            yaw.cos() * side * speed,
                            yaw.sin() * side * speed,
                            up * speed - 386.0 * age,
                        ];
                        let pos = [
                            p0[0] + yaw.cos() * side * speed * age,
                            p0[1] + yaw.sin() * side * speed * age,
                            p0[2] + up * speed * age - 193.0 * age * age,
                        ];
                        let vl = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-6);
                        out.push(Sprite {
                            pos: f(pos),
                            size: 0.8,
                            colour: [c[0] * 10.0 * k, c[1] * 8.0 * k, c[2] * 6.0 * k, 1.0],
                            axis: [
                                (v[0] / vl) as f32,
                                (v[1] / vl) as f32,
                                (v[2] / vl) as f32,
                                (vl * 0.012) as f32,
                            ],
                        });
                    }
                }
                Kind::Ring => {
                    let life = lifetime(Kind::Ring);
                    if age > life {
                        continue;
                    }
                    let k = (1.0 - age / life) as f32;
                    out.push(Sprite {
                        pos: f(p0),
                        size: (40.0 + 260.0 * (age / life).sqrt()) as f32,
                        colour: [c[0] * 3.0 * k, c[1] * 3.0 * k, c[2] * 3.0 * k, 2.0],
                        axis: [0.0; 4],
                    });
                }
                Kind::Scorch => {
                    let life = lifetime(Kind::Scorch);
                    if age > life {
                        continue;
                    }
                    let k = (1.0 - age / life).min(1.0) as f32;
                    out.push(Sprite {
                        pos: f(p0),
                        size: 110.0,
                        colour: [0.0, 0.0, 0.0, 3.0],
                        axis: [0.0, 0.0, 0.0, 0.7 * k],
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_are_sorted_by_their_file_name() {
        let k = |f| kind(f);
        assert_eq!(
            k("particles/weapon_fx/ratking/ratking_tracer.vpcf"),
            Some(Kind::Tracer)
        );
        assert_eq!(
            k("particles/weapon_fx/ratking/ratking_tracer_impact.vpcf"),
            Some(Kind::Impact)
        );
        assert_eq!(
            k("particles/abilities/ratking/ratking_scrap_grenade_explode_burst.vpcf"),
            Some(Kind::Burst)
        );
        assert_eq!(
            k("particles/weapon_fx/haze/haze_muzzle_flash.vpcf"),
            Some(Kind::Muzzle)
        );
        assert_eq!(
            k(
                "particles/abilities/ratking/ratking_scrap_grenade_explode_ground_dark_projected.vpcf"
            ),
            Some(Kind::Scorch)
        );
        assert_eq!(
            k("particles/abilities/ratking/ratking_scrap_grenade_explode_ground_projected.vpcf"),
            Some(Kind::Ring)
        );
        assert_eq!(
            k("particles/abilities/ratking/ratking_scrap_grenade_projectile.vpcf"),
            Some(Kind::Projectile)
        );
        assert_eq!(k("particles/abilities/shiv/shiv_rage_buff.vpcf"), None);
    }

    /// S2FM_SESSION=<session.dmx> cargo test --features render -- --ignored: every frame's
    /// sprites of a real session, without the GPU.
    #[test]
    #[ignore]
    fn a_session_yields_sprites_every_frame() {
        let path = std::env::var("S2FM_SESSION").expect("S2FM_SESSION");
        let doc = crate::dmx::read(&std::fs::read(path).unwrap()).unwrap();
        let tm = crate::timeline::timing(&doc).unwrap();
        let ch = Channels::new(&doc);
        let (systems, skipped) = find(&doc);
        if let Ok(k) = std::env::var("S2FM_FRAME") {
            let t = tm.start + k.parse::<f64>().unwrap() / tm.fps;
            for s in &systems {
                let mut out = Vec::new();
                s.sprites(&doc, &ch, t, &mut out);
                if !out.is_empty() {
                    println!(
                        "t {t:.3} spans {:?}",
                        spans(&ch.switches(&doc, s.el, "emitting"))
                    );
                    println!(
                        "{} {:?} {} sprites, first {:?}",
                        s.file,
                        s.kind,
                        out.len(),
                        out[0]
                    );
                }
            }
        }
        let (mut most, mut busiest) = (0, 0);
        for k in 0..tm.count {
            let mut out = Vec::new();
            for s in &systems {
                s.sprites(&doc, &ch, tm.start + k as f64 / tm.fps, &mut out);
            }
            assert!(
                out.iter()
                    .all(|s| s.pos.iter().chain(&s.axis).all(|x| x.is_finite()))
            );
            if out.len() > most {
                (most, busiest) = (out.len(), k);
            }
        }
        println!(
            "{} systems, skipped {skipped:?}, at most {most} sprites (frame {busiest})",
            systems.len()
        );
    }

    #[test]
    fn emission_spans_open_on_true_and_close_on_false() {
        let keys = [
            (0.0, false),
            (1.0, true),
            (1.5, true),
            (2.0, false),
            (3.0, true),
        ];
        assert_eq!(spans(&keys), vec![(1.0, Some(2.0)), (3.0, None)]);
        assert!(spans(&[(0.0, false)]).is_empty());
    }
}
