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
    /// An area held while it emits: a puddle on the ground at control point 0 and a beam of
    /// light over it.
    Aura,
    /// The Rat King's rat swarm debuff, held while it emits: its glowing ring (`swarm_ring`).
    Swarm,
    /// The Rat King's nibble debuff, held while it emits: its mark on the face (`nibble_mark`).
    Nibble,
    /// The activation rays emitted around Rat King's shield attachment.
    ShieldStart,
    /// The glow and spiral released when the shield breaks.
    ShieldEnd,
    /// The banner's cast (ratking_standard_bearer_cast.vpcf): its spiral (`cast_spiral`).
    Cast,
}

/// The look a particle system file gets, None for those not drawn.
pub fn kind(file: &str) -> Option<Kind> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let has = |k: &str| name.contains(k);
    if has("smoke") {
        return None;
    }
    Some(if name == "ratking_ratswarm_debuff.vpcf" {
        Kind::Swarm
    } else if name == "ratking_ratshield_end.vpcf" {
        Kind::ShieldEnd
    } else if name == "ratking_ratshield_start.vpcf" {
        Kind::ShieldStart
    } else if name == "ratking_standard_bearer_cast.vpcf" {
        Kind::Cast
    } else if name == "ratking_nibble_debuff.vpcf" {
        Kind::Nibble
    } else if has("_aura") && !has("aura_buff") {
        Kind::Aura
    } else if has("ground_dark") || has("scorch") {
        Kind::Scorch
    } else if name == ANTICIPATION || (has("ground") && has("projected")) {
        Kind::Ring
    } else if has("muzzle_flash") {
        Kind::Muzzle
    } else if has("impact") || has("_hit") || has("bounce") {
        Kind::Impact
    } else if has("explode") || has("explosion") || has("strike") {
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
        Kind::ShieldEnd => 0.3,
        Kind::Tracer => 0.05,
        Kind::Muzzle => 0.07,
        Kind::Burst => 0.5,
        Kind::Impact => 0.2,
        Kind::Ring => 0.35,
        Kind::Scorch => 6.0,
        Kind::Projectile | Kind::Aura | Kind::Swarm | Kind::Nibble | Kind::ShieldStart | Kind::Cast => 0.0,
    }
}

pub struct System {
    pub file: String,
    pub kind: Kind,
    el: usize,
    points: Vec<usize>,
    seed: u32,
}

impl System {
    pub fn projection_slots(&self, doc: &Doc, ch: &Channels) -> usize {
        let children = if self.file.ends_with(GRENADE) { 2 } else { 1 };
        if [CRATER, GROUND_FLASH, GRENADE, ANTICIPATION].iter().any(|f| self.file.ends_with(f)) {
            children * spans(&ch.switches(doc, self.el, "emitting")).len()
        } else {
            0
        }
    }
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
                seed: match doc.elements[el].get("randomSeed") {
                    Some(Value::Int(seed)) => *seed as u32,
                    _ => el as u32,
                },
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

/// A spot light as the deferred shader's barn light takes it: position and range (inches),
/// colour (linear, falloff 1 / d^2 folded in at 1 inch), tan of the outer half angle (0 for a
/// point light, lighting all round), direction, and the inner cone as a fraction of the outer
/// (tan theta / tan phi).
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub pos: [f32; 3],
    pub range: f32,
    pub colour: [f32; 3],
    pub tan_phi: f32,
    pub dir: [f32; 3],
    pub inner: f32,
}

const BANNER_AURA: &str = "ratking_standard_bearer_aura.vpcf";
const EXPLODED_AURA: &str = "ratking_standard_bearer_exploded_aura.vpcf";

/// The exploded aura's ooze decal: colour, its alpha (translucency) and roughness images.
pub const OOZE_TEXTURES: [&str; 3] = [
    "materials/particle/abilities/ratking/ratking_standard_bearer_exploded_ground_color_psd_f71dffe9_Color.png",
    "materials/particle/abilities/ratking/ratking_standard_bearer_exploded_ground_color_psd_f71dffe9_Translucency.png",
    "materials/particle/abilities/ratking/ratking_standard_bearer_exploded_ground_roughness_psd_399ac398_Roughness.png",
];

/// Translucency maps for the banner, its bright ring and the grenade crater, followed by
/// the bright ring's self-illumination mask and the anticipation decal's translucency.
pub const DECAL_TEXTURES: [&str; 5] = [
    "materials/particle/abilities/ratking/ratking_standard_bearer_aura_caster_ground_projected_psd_e2fd9b28_Translucency.png",
    "materials/particle/abilities/ratking/ratking_standard_bearer_aura_caster_ground_projected_bright_psd_c30134f0_Translucency.png",
    "materials/particle/ground/ground_crater_trans_psd_70574a19_Translucency.png",
    "materials/particle/abilities/ratking/ratking_standard_bearer_aura_caster_ground_projected_bright_psd_e4a346cc_SelfIllumMask.png",
    "materials/particle/ground/ground_network_png_5f72a86a_Translucency.png",
];

const ANTICIPATION: &str = "ratking_standard_bearer_anticipation.vpcf";
const GRENADE: &str = "ratking_scrap_grenade_explode.vpcf";
const GROUND_FLASH: &str = "ratking_scrap_grenade_explode_ground_projected.vpcf";
const CRATER: &str = "ratking_scrap_grenade_explode_ground_dark_projected.vpcf";

/// A projected_decals particle on the world: a box 2 radius wide and 300 tall at `centre`,
/// turned by `yaw` (radians). Kinds (`tex`) 0 and 1 take the surfaces' albedo toward `colour`
/// (linear) and roughness toward 0.502 by `opacity` times their texture
/// (`DECAL_TEXTURES[tex]`); kind 2 is the ooze (`OOZE_TEXTURES`, see render.rs), `age` (s)
/// driving its ripples. Kinds 3 and 4 project the grenade's crater and bright ring.
/// Kind 5 projects the banner anticipation material with its 400-unit depth.
#[derive(Clone, Copy, Debug)]
pub struct Decal {
    pub centre: [f32; 3],
    pub radius: f32,
    pub colour: [f32; 3],
    pub opacity: f32,
    pub yaw: f32,
    pub age: f32,
    pub tex: u32,
}

/// A vpcf curve key (m_spline): x, y, incoming slope, outgoing slope.
type Key = [f32; 4];

/// A vpcf curve at `x`: cubic Hermite between its keys, flat past its ends.
fn curve(keys: &[Key], x: f32) -> f32 {
    let (first, last) = (keys[0], keys[keys.len() - 1]);
    if x <= first[0] {
        return first[1];
    }
    if x >= last[0] {
        return last[1];
    }
    let i = keys.windows(2).position(|w| x < w[1][0]).unwrap_or(0);
    let ([x0, y0, _, m0], [x1, y1, m1, _]) = (keys[i], keys[i + 1]);
    let h = x1 - x0;
    let u = (x - x0) / h;
    let (u2, u3) = (u * u, u * u * u);
    (2.0 * u3 - 3.0 * u2 + 1.0) * y0
        + (u3 - 2.0 * u2 + u) * h * m0
        + (3.0 * u2 - 2.0 * u3) * y1
        + (u3 - u2) * h * m1
}

/// An aura's light shaft, a C_OP_RenderRopes child (additive, self-lit): 16 particles emitted
/// at once on a straight path from control point 0 to `height` above it (C_INIT_
/// CreateSequentialPathV2 over 20 steps), radius `radius` times `along_radius` (by particle
/// number i normalized as i / (`max` - 1)) times `age_radius` (by collection age), alpha
/// `along_alpha` times `age_alpha`, colour the system's m_ConstantColor times `overbright`.
struct Rope {
    height: f32,
    /// C_INIT_CreateSequentialPathV2's m_flNumToAssign less one: particle i sits at i / steps.
    steps: f32,
    radius: f32,
    max: f32,
    colour: [f32; 3],
    overbright: f32,
    /// m_flStartFadeSize, m_flEndFadeSize (m_bEnableFadingAndClamping).
    fade: [f32; 2],
    /// Which texture layers render.rs's shape 6 draws (`axis.z`): 1 the beam's, 2 the rays'.
    layers: f32,
    along_alpha: &'static [Key],
    along_radius: &'static [Key],
    age_alpha: &'static [Key],
    age_radius: &'static [Key],
}

const ALONG_RADIUS: &[Key] = &[
    [0.0, 1.0, 0.0, 0.0],
    [0.060752, 1.0, -0.321307, -0.321307],
    [0.622707, 0.79992, -0.428087, -0.428087],
    [1.0, 0.59792, -0.535393, -0.535393],
];

/// ratking_standard_bearer_aura_beam.vpcf.
const BEAM: Rope = Rope {
    height: 500.0,
    steps: 19.0,
    radius: 100.0,
    // PF_TYPE_PARTICLE_NUMBER_NORMALIZED divides by the live count less one (16 emitted),
    // not by m_nMaxParticles 32.
    max: 16.0,
    colour: [235.0, 219.0, 196.0],
    overbright: 1.0,
    fade: [0.3, 0.5],
    layers: 1.0,
    along_alpha: &[
        [0.062055, 0.0, 0.0, 0.0],
        [0.234454, 0.3132, 2.923401, 2.923401],
        [0.404122, 1.0, -0.326544, -0.326544],
        [0.673966, 0.16968, -1.678197, -1.678197],
        [1.0, 0.0, 0.0, 0.0],
    ],
    along_radius: ALONG_RADIUS,
    age_alpha: &[
        [0.0, 0.0, 0.0, 0.0],
        [0.465534, 0.15352, 0.700087, 0.700087],
        [0.966737, 0.6768, 0.935633, 0.935633],
        [1.370248, 1.0, 0.60608, 0.60608],
        [1.5, 1.0, 0.0, 0.0],
    ],
    age_radius: &[
        [0.0, 0.0, 1.714462, 1.714462],
        [0.26392, 0.45248, 0.853681, 0.853681],
        [1.050603, 0.89688, 0.347992, 0.347992],
        [1.837287, 1.0, 0.108617, 0.108617],
        [2.0, 1.0, 0.0, 0.0],
    ],
};

/// ratking_standard_bearer_exploded_aura_rays.vpcf.
const RAYS: Rope = Rope {
    height: 800.0,
    steps: 19.0,
    radius: 200.0,
    max: 16.0,
    colour: [229.0, 208.0, 160.0],
    overbright: 1.5,
    fade: [0.4, 0.7],
    layers: 2.0,
    along_alpha: &[
        [0.0, 0.0, 17.590769, 17.590769],
        [0.056848, 1.0, 2.856, 2.856],
        [0.288571, 0.82416, -1.34548, -1.34548],
        [0.673966, 0.16968, -1.158458, -1.158458],
        [1.0, 0.0, 0.0, 0.0],
    ],
    along_radius: ALONG_RADIUS,
    age_alpha: &[
        [0.0, 0.0, 5.513454, 5.513454],
        [0.083534, 0.46056, 2.394239, 2.394239],
        [0.417669, 1.0, 0.818849, 0.818849],
        [0.742312, 1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0, 0.0],
    ],
    age_radius: &[
        [0.0, 0.0, 3.428925, 3.428925],
        [0.13196, 0.45248, 1.707362, 1.707362],
        [0.525301, 0.89688, 0.695985, 0.695985],
        [0.918643, 1.0, 0.217233, 0.217233],
        [1.0, 1.0, 0.0, 0.0],
    ],
};

impl Rope {
    /// The rope as strips (shape 6) over `p0` at age `age` (the x its age curves take), its
    /// colour times `tint` (linear): its particles' radius and alpha straight-lined between
    /// them, four strips a span.
    /// Path steps i / `steps` (C_INIT_CreateSequentialPathV2) and the curves over particle
    /// number at i / 15 (16 live), as particles.dll has them.
    /// shortcut: no UV-distortion texture or depth feathering.
    fn strips(&self, p0: [f32; 3], age: f32, tint: [f32; 3], out: &mut Vec<Sprite>) {
        let (ka, kr) = (curve(self.age_alpha, age), curve(self.age_radius, age));
        let mut c = self
            .colour
            .map(|c| crate::vmat::srgb_to_linear(c / 255.0) * self.overbright);
        c = [0, 1, 2].map(|k| c[k] * tint[k]);
        let pts: Vec<[f32; 3]> = (0..16)
            .map(|i| {
                let x = i as f32 / (self.max - 1.0);
                [
                    self.height * i as f32 / self.steps,
                    self.radius * curve(self.along_radius, x) * kr,
                    curve(self.along_alpha, x) * ka,
                ]
            })
            .collect();
        for w in pts.windows(2) {
            for s in 0..4 {
                let f = (s as f32 + 0.5) / 4.0;
                let [z, r, a] = [0, 1, 2].map(|k| w[0][k] + (w[1][k] - w[0][k]) * f);
                let half = (w[1][0] - w[0][0]) / 8.0;
                out.push(Sprite {
                    pos: [p0[0], p0[1], p0[2] + z],
                    size: r,
                    colour: [c[0] * a, c[1] * a, c[2] * a, 6.0],
                    axis: [self.fade[0], self.fade[1], self.layers, half],
                });
            }
        }
    }
}

/// ratking_ratswarm_debuff.vpcf's ring, its two C_OP_RenderRopes (spritecard, alpha blended,
/// unlit: diffuse 0, self-illum 1): a black one (colour scale 0) under one in the system's
/// colour [118 90 61] times overbright 2 times (1 + add self 1): 40 particles 6 above control point 0 on a C_INIT_RingWave of 30 per
/// orbit, radius 40 (a PF_TYPE_LITERAL: its remap by control point 3 unused), rope radius
/// control point 3's x (the stacks)
/// through a curve (C_OP_SetFloat), alpha a curve over particle number times one over the
/// collection age.
/// shortcut: rat models and UV distortion left out, the
/// voronoi texture taken as its mean; the ring starts on +x (its control point 5 orientation
/// not read); eight straight strips a span.
fn swarm_ring(p0: [f32; 3], stacks: f32, age: f32, out: &mut Vec<Sprite>) {
    const WIDTH: &[Key] = &[
        [0.0, 2.0, 3.612547, 3.612547],
        [1.046752, 5.78144, 4.36644, 4.36644],
        [4.122352, 20.0, 3.596678, 3.596678],
        [5.0, 20.0, -0.214032, -0.214032],
    ];
    const ALONG: &[Key] = &[
        [0.0, 0.0, 9.321075, 9.321075],
        [0.107284, 1.0, 1.117252, 1.117252],
        [0.895053, 1.0, -1.120177, -1.120177],
        [1.0, 0.0, -9.528627, -9.528627],
    ];
    const AGE: &[Key] = &[
        [0.0, 0.0, 14.25151, 14.25151],
        [0.070168, 1.0, 2.319797, 2.319797],
        [0.431072, 1.0, 0.0, 0.0],
        [0.787175, 1.0, 0.0, 0.0],
        [1.0, 1.0, -0.071344, -0.071344],
    ];
    let r = 40.0;
    let w = curve(WIDTH, stacks);
    // Overbright 2 times the voronoi texture through its colour lookup, 0.315 on average
    // (linear).
    let k = 2.0 * 2.0 * 0.315;
    let ka = curve(AGE, age);
    let c = [118.0f32, 90.0, 61.0].map(|c| crate::vmat::srgb_to_linear(c / 255.0) * k);
    let at = |i: f32| {
        let a = i / 30.0 * std::f32::consts::TAU;
        [p0[0] + r * a.cos(), p0[1] + r * a.sin(), p0[2] + 6.0]
    };
    for j in 0..39 * 8 {
        let i = j as f32 / 8.0;
        let (a, b) = (at(i), at(i + 0.125));
        let (a0, a1) = (
            curve(ALONG, i.floor() / 39.0),
            curve(ALONG, (i.floor() + 1.0) / 39.0),
        );
        let al = a0 + (a1 - a0) * (i.fract() + 0.0625);
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let al = (al * ka).clamp(0.0, 1.0);
        for rgb in [[0.0; 3], c] {
            out.push(Sprite {
                pos: [
                    (a[0] + b[0]) / 2.0,
                    (a[1] + b[1]) / 2.0,
                    (a[2] + b[2]) / 2.0,
                ],
                size: w,
                colour: [rgb[0] * al, rgb[1] * al, rgb[2] * al, 7.0 + 0.9 * al],
                axis: [d[0] / len, d[1] / len, d[2] / len, len / 2.0],
            });
        }
    }
}

/// ratking_ratswarm_debuff_dust.vpcf: lit smoke (spritecard, alpha blended, diffuse 1 by
/// default, overbright 2, gain 1 + add self 1.5), 6 times control point 3's x (the stacks) a second (its emit rate's
/// m_flMultFactor), each living 0.75..1.7 s, born
/// on a ring of radius 5 -> 10 by control point 3's x (the stacks) half an inch over control
/// point 0 and thrown out flat at 20..(50 -> 150 by the stacks), then moved as
/// C_OP_BasicMovement does (particles.dll): Verlet, the last step's move times
/// (1 - drag 0.15)^(30 dt) plus dt^2 times gravity [0 0 10] and C_OP_TwistAroundAxis's force,
/// cross(normalize(p - cp0), z) * -500 * its op strength (literal 1 through its curve);
/// C_OP_AttractToControlPoint sets no force, whose class default is 0. Radius 20..25 times the
/// renderer's 2 times a curve over its life (0.5 -> 1), alpha 0.75..0.85 times one, colour
/// random between [141 127 110] and [81 73 61] fading to [60 60 60].
/// shortcut: stepped at 30 a second with control point 0 held still (its C_OP_PositionLock
/// not drawn); smoke_soft by its mean alpha profile; lit in render.rs.
fn swarm_dust(p0: [f32; 3], stacks: f32, age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 0.0, 0.0],
        [0.316324, 1.0, 0.089333, 0.089333],
        [0.723582, 0.06464, -1.462682, -1.462682],
        [1.0, 0.0, -0.233849, -0.233849],
    ];
    const GROW: &[Key] = &[
        [0.0, 0.5, 1.760166, 1.760166],
        [0.183074, 0.82224, 0.696584, 0.696584],
        [0.717789, 1.0, 0.217596, 0.217596],
        [1.0, 1.0, 0.0, 0.0],
    ];
    const STRENGTH: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.760416, 1.0, -0.36264, -0.36264],
        [2.0, 0.27472, -0.585099, -0.585099],
    ];
    let s = (stacks / 5.0).clamp(0.0, 1.0);
    let (r0, vmax) = (5.0 + 5.0 * s, 50.0 + 100.0 * s);
    // cross(r, z) = (r.y, -r.x, 0), times the force -500.
    let twist = 500.0 * curve(STRENGTH, 1.0);
    let rate = 6.0 * stacks;
    if rate <= 0.0 {
        return;
    }
    let first = ((age - 1.7) * rate).ceil().max(0.0) as u32;
    let last = (age * rate).floor().max(0.0) as u32;
    for n in first..=last {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b));
        let t = age - n as f32 / rate;
        let life = 0.75 + 0.95 * h(1);
        if !(0.0..life).contains(&t) {
            continue;
        }
        let x = t / life;
        let a = h(2) * std::f32::consts::TAU;
        let v = 20.0 + (vmax - 20.0) * h(3);
        let (dir, dt) = ([a.cos(), a.sin()], 1.0 / 30.0);
        let mut p = [r0 * dir[0], r0 * dir[1], 0.5];
        let mut m = [dir[0] * v * dt, dir[1] * v * dt, 0.0];
        let mut left = t;
        while left > 0.0 {
            let step = left.min(dt);
            let k = 0.85f32.powf(30.0 * step) * step / dt;
            let l = p[0].hypot(p[1]).max(1e-4);
            let f = [-twist * p[1] / l, twist * p[0] / l, 10.0];
            m = [0, 1, 2].map(|i| m[i] * k + step * step * f[i]);
            p = [0, 1, 2].map(|i| p[i] + m[i]);
            left -= step;
        }
        let alpha = ((0.75 + 0.1 * h(5)) * curve(ALPHA, x)).clamp(0.0, 1.0);
        let k = h(6);
        let c = [[141.0f32, 81.0], [127.0, 73.0], [110.0, 61.0]].map(|[hi, lo]| {
            let c = hi + (lo - hi) * k;
            crate::vmat::srgb_to_linear((c + (60.0 - c) * x) / 255.0) * 2.0 * 2.5
        });
        out.push(Sprite {
            pos: [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]],
            size: (20.0 + 5.0 * h(4)) * 2.0 * curve(GROW, x),
            colour: [c[0], c[1], c[2], 8.0 + 0.9 * alpha],
            axis: [0.0; 4],
        });
    }
}

/// ratking_standard_bearer_explode_beam.vpcf (a child of the banner's explosion), its
/// C_OP_RenderRopes: 16 particles at once on a straight path from control point 0 to 600 above
/// it (C_OP_SetSingleControlPointPosition sets control point 4 there), living 0.4 s; radius
/// 120 times a curve over particle number (0.75 -> 0.25) times one over its life (0.2 -> 1),
/// alpha a curve over particle number times one over its life; colour a gradient over its life
/// ([255 182 114], [164 109 28] at 0.26, [54 33 16]) times overbright 20 times 1 + add self 10,
/// unlit (self-illum 1, diffuse 0); faded by size 0.1 -> 0.4. Its layers in render.rs's shape 6
/// (layers 3).
fn explode_beam(p0: [f32; 3], age: f32, out: &mut Vec<Sprite>) {
    const ROPE: Rope = Rope {
        height: 600.0,
        steps: 15.0,
        radius: 120.0,
        max: 16.0,
        colour: [255.0, 255.0, 255.0],
        overbright: 20.0 * 11.0,
        fade: [0.1, 0.4],
        layers: 3.0,
        along_alpha: &[
            [0.0, 0.0, 11.739744, 11.739744],
            [0.085181, 1.0, 2.554763, 2.554763],
            [0.391426, 1.0, -1.383516, -1.383516],
            [0.632771, 0.2424, -1.89642, -1.89642],
            [0.918735, 0.0, -0.168338, -0.168338],
        ],
        along_radius: &[
            [0.0, 0.75144, -0.703398, -0.703398],
            [0.183793, 0.62216, -0.252949, -0.252949],
            [0.70275, 0.57368, -0.457727, -0.457727],
            [1.0, 0.24856, -1.093758, -1.093758],
        ],
        age_alpha: &[
            [0.0, 0.0, 10.951707, 10.951707],
            [0.09131, 1.0, 2.709172, 2.709172],
            [0.369117, 1.0, -1.168019, -1.168019],
            [0.843695, 0.1212, -1.585079, -1.585079],
            [1.0, 0.0, -0.775406, -0.775406],
        ],
        age_radius: &[
            [0.0, 0.2, 2.74314, 2.74314],
            [0.13196, 0.561984, 1.365889, 1.365889],
            [0.525301, 0.917504, 0.556788, 0.556788],
            [0.918643, 1.0, 0.173786, 0.173786],
            [1.0, 1.0, 0.0, 0.0],
        ],
    };
    let x = age / 0.4;
    if x >= 1.0 {
        return;
    }
    // C_OP_SetVec's gradient over the particle's life, its stops sRGB bytes.
    let stops = [
        (0.0f32, [255.0f32, 182.0, 114.0]),
        (0.263566, [164.0, 109.0, 28.0]),
        (1.0, [54.0, 33.0, 16.0]),
    ];
    let i = if x < stops[1].0 { 0 } else { 1 };
    let w = (x - stops[i].0) / (stops[i + 1].0 - stops[i].0);
    let tint = [0, 1, 2].map(|k| {
        let b = stops[i].1[k] + (stops[i + 1].1[k] - stops[i].1[k]) * w;
        crate::vmat::srgb_to_linear(b / 255.0)
    });
    ROPE.strips(p0, x, tint, out);
}

/// ratking_standard_bearer_explode_streak_water.vpcf (a child of the banner's explosion): 20
/// particles at once in a flat disc of radius 0..0.3 times control point 1's x (`size`), offset
/// [-5 -5 -20]..[5 5 -50], thrown out at 60..120 and up at 50..100 plus 20..40 (its velocity
/// noise's z), Verlet with drag 0.04, no gravity; living 0.25..1 s (biased, -0.565); radius
/// 20..35 (biased, -0.735) times a curve over its life (1 -> 2); alpha 0.7..1 times one; colour
/// random [248 238 228]..[227 222 212] fading to [183 160 121] over its life. C_OP_RenderTrails:
/// length its speed times 0.5..1 (biased, -0.705) times a curve over its life (1 -> 8 -> 1),
/// at most 500, grown in over 0.1 s, shifted forward 0.75 of it; unlit (self-illum 1, diffuse
/// 0), add self 1 (a gain of 2), alpha blended; pyroclastic's alpha times noise_voronoi's
/// (at UV scale 3 by 1.5), its rgb through its stepped lookup (alpha-weighted mean 0.335,
/// sRGB-decoded); its texture alpha kept only above its per-particle alpha reference, field 39
/// (the renderer's softness 0, particles.dll: m_flAlphaReferenceSoftness's literal 0, the PS's
/// smoothstep then a step). Field 39 has no initializer and its C_OP_SetFloat scales the
/// initial value (by a curve 0.99 -> 0): taken as 0, so the reference stays 0 and nothing is
/// cut, as the plates show the sheets whole (banner 196: 2.30 with a default of 1, 1.92 with 0).
/// shortcut: the textures as shape 12's table of their thresholded mean; field 39's default
/// not traced (taken from the plates); the window term and the fading by size (0.1..0.3) left
/// out.
fn explode_streaks(p0: [f32; 3], size: f32, age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const RADIUS: &[Key] = &[
        [0.0, 1.0, 0.4316, 0.4316],
        [0.243373, 1.10504, 1.494, 1.494],
        [0.502972, 1.75144, 1.758077, 1.758077],
        [0.75243, 2.0, 0.662472, 0.662472],
        [0.878173, 2.0, 0.0, 0.0],
        [1.0, 2.0, 0.0, 0.0],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 12.023036, 12.023036],
        [0.083174, 1.0, 3.682749, 3.682749],
        [0.256178, 0.94344, -1.431275, -1.431275],
        [0.561684, 0.31512, -1.379309, -1.379309],
        [0.940173, 0.0, -0.718934, -0.718934],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const LENGTH: &[Key] = &[
        [0.0, 1.0, 21.954382, 21.954382],
        [0.190643, 5.18544, 15.20478, 15.20478],
        [0.460382, 8.0, 6.484921, 6.484921],
        [0.624659, 8.0, -18.487242, -18.487242],
        [0.768655, 2.30088, -30.012909, -30.012909],
        [0.857892, 1.0, -14.577816, -14.577816],
    ];
    let dt = 1.0 / 30.0;
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    for n in 0..20u32 {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x27d4_eb2f));
        let life = 0.25 + 0.75 * bias(h(1), 0.5 - 0.565 / 2.0);
        if age >= life {
            continue;
        }
        let x = age / life;
        let a = h(2) * std::f32::consts::TAU;
        let dir = [a.cos(), a.sin()];
        // DistanceBias [1, 1, 0] flattens the normalized direction. The radius
        // still uses CreateWithinSphereTransform's volume sample.
        let d = sphere_radius(h(3), 0.0, 0.3 * size);
        let mut p = [
            d * dir[0] - 5.0 + 10.0 * h(4),
            d * dir[1] - 5.0 + 10.0 * h(5),
            -20.0 - 30.0 * h(6),
        ];
        let v = 60.0 + 60.0 * h(7);
        let noise = velocity_noise([0, 1, 2].map(|i| p0[i] + p[i]), 2.0, 0.0);
        let up = 50.0 + 50.0 * h(8) + 20.0 + 20.0 * noise[2];
        let mut m = [dir[0] * v * dt, dir[1] * v * dt, up * dt];
        let (mut left, mut last) = (age, dt);
        while left > 0.0 {
            let step = left.min(dt);
            let k = 0.96f32.powf(30.0 * step) * step / dt;
            m = m.map(|c| c * k);
            p = [0, 1, 2].map(|i| p[i] + m[i]);
            left -= step;
            last = step;
        }
        // m is the last step's movement, which may be a part of a tick.
        let vel = m.map(|c| c / last);
        let speed = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2])
            .sqrt()
            .max(1e-3);
        let axis = vel.map(|c| c / speed);
        let len = (speed * (0.5 + 0.5 * bias(h(10), 0.5 - 0.705 / 2.0)) * curve(LENGTH, x))
            .min(500.0)
            * (age / 0.1).min(1.0);
        let alpha = ((0.7 + 0.3 * h(11)) * curve(ALPHA, x)).clamp(0.0, 1.0);
        // Field 39: its default 0 times its curve over life.
        let reference = 0.0;
        let r = (20.0 + 15.0 * bias(h(12), 0.5 - 0.735 / 2.0)) * curve(RADIUS, x);
        let k = h(13);
        let c = [
            [248.0f32, 227.0, 183.0],
            [238.0, 222.0, 160.0],
            [228.0, 212.0, 121.0],
        ]
        .map(|[lo, hi, fade]| lin(lo + (hi - lo) * k + (fade - lo - (hi - lo) * k) * x));
        // The trail from `len` behind the particle, shifted forward 0.75 of its length.
        let mid = 0.75 * len - 0.5 * len;
        out.push(Sprite {
            pos: [0, 1, 2].map(|i| p0[i] + p[i] + axis[i] * mid),
            size: r,
            colour: [
                c[0] * 0.335 * 2.0 * alpha,
                c[1] * 0.335 * 2.0 * alpha,
                c[2] * 0.335 * 2.0 * alpha,
                12.0 + 0.9 * alpha,
            ],
            axis: [axis[0], axis[1], axis[2], (0.5 * len).floor() + reference],
        });
    }
}

/// ratking_standard_bearer_explode_dust.vpcf (a child of the banner's explosion): 64 smoke
/// puffs at once on a ring of radius 0.05 times control point 1's x (`size`) at random angles,
/// 10..50 over control point 0, thrown out flat at 0.25..1.5 times `size`; living 1..3 s
/// (biased low, -0.585); stepped as C_OP_BasicMovement (Verlet, drag 0.1, gravity [0 0 50]);
/// radius 0.15..0.25 (biased, -0.48) times 0.6 `size` times a curve over its life (0.82 -> 3);
/// alpha 0.75..1 (biased, -0.63) times one (in by 0.06, out by 1); colour random between
/// [156 156 156] and [194 183 163]. Drawn twice, lit (self-illum 0.1), alpha blended, faded
/// by size on screen from 0.2 to 0.5: smoke_soft through its gradient layers (their
/// alpha-weighted mean 0.435), and at 0.7 the radius smoke_soft at UV scale 2 through its colour
/// lookup (mean 0.28), times [225 213 199] and 1 + add self 1.
/// shortcut: the layer chains taken as their means (the lookups' sRGB-ness as for the swarm
/// dust); one random for the colour; the UV
/// distortions and the sequences' own shapes are left out. Both draws feather over 25 inches.
fn explode_dust(p0: [f32; 3], size: f32, age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const GROW: &[Key] = &[
        [0.004988, 0.82416, 6.48, 6.48],
        [0.236914, 2.32704, 2.70712, 2.70712],
        [0.784, 2.93304, 0.881892, 0.881892],
        [1.0, 3.0, 0.31, 0.31],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 16.831684, 16.831684],
        [0.059412, 1.0, 2.516, 2.516],
        [0.356471, 0.89688, -1.145723, -1.145723],
        [0.734758, 0.22624, -1.393689, -1.393689],
        [1.0, 0.0, 0.0, 0.0],
    ];
    let dt = 1.0 / 30.0;
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    // Shape 8 multiplies rgb by smoke_soft's mean 0.53 for the swarm dust; these carry their own.
    let (m1, m2) = (0.435 / 0.53, 0.28 / 0.53 * 2.0);
    let scale2 = [225.0f32, 213.0, 199.0].map(lin);
    let mut second = Vec::new();
    for n in 0..64u32 {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b));
        let life = 1.0 + 2.0 * bias(h(1), 0.5 - 0.585 / 2.0);
        if age >= life {
            continue;
        }
        let x = age / life;
        let a = h(2) * std::f32::consts::TAU;
        let dir = [a.cos(), a.sin()];
        let v = size * (0.25 + 1.25 * h(3));
        let mut p = [
            0.05 * size * dir[0],
            0.05 * size * dir[1],
            10.0 + 40.0 * h(4),
        ];
        let mut m = [dir[0] * v * dt, dir[1] * v * dt, 0.0];
        let mut left = age;
        while left > 0.0 {
            let step = left.min(dt);
            let k = 0.9f32.powf(30.0 * step) * step / dt;
            m = [0, 1, 2].map(|i| m[i] * k + if i == 2 { step * step * 50.0 } else { 0.0 });
            p = [0, 1, 2].map(|i| p[i] + m[i]);
            left -= step;
        }
        let alpha =
            ((0.75 + 0.25 * bias(h(5), 0.5 - 0.63 / 2.0)) * curve(ALPHA, x)).clamp(0.0, 1.0);
        let r = (0.15 + 0.1 * bias(h(6), 0.5 - 0.48 / 2.0)) * 0.6 * size * curve(GROW, x);
        let k = h(7);
        // Shortcut: the impact dust's two texture lookups use mean colours;
        // a lifetime alpha weight here approximates their changing brightness.
        let tint = [[156.0f32, 194.0], [156.0, 183.0], [156.0, 163.0]]
            .map(|[lo, hi]| lin(lo + (hi - lo) * k) * alpha);
        let pos = [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]];
        out.push(Sprite {
            pos,
            size: r,
            colour: [tint[0] * m1, tint[1] * m1, tint[2] * m1, 8.0 + 0.9 * alpha],
            axis: [0.2, 0.5, 25.0, 1.0],
        });
        second.push(Sprite {
            pos,
            size: r * 0.7,
            colour: [
                tint[0] * scale2[0] * m2,
                tint[1] * scale2[1] * m2,
                tint[2] * scale2[2] * m2,
                8.0 + 0.9 * alpha,
            ],
            axis: [0.2, 0.5, 25.0, 2.0],
        });
    }
    // Each renderer draws the whole collection in turn.
    out.append(&mut second);
}

/// A point thrown out of control point 0 (Verlet, C_OP_BasicMovement at 30 ticks a second):
/// its offset after `age` and its speed (its last step's movement over that step).
/// `floor`: C_OP_WorldTraceConstraint against z 0 from that age on (bounce 0.5, slide 0.1).
/// With `floor` (the time it starts to collide), a particle that reaches the floor (z 0)
/// after it is gone: C_OP_WorldTraceConstraint's m_bDecayBounce.
fn thrown(
    p: [f32; 3],
    v: [f32; 3],
    age: f32,
    keep: f32,
    gravity: f32,
    floor: Option<f32>,
) -> Option<([f32; 3], [f32; 3])> {
    let dt = 1.0 / 30.0;
    let (mut p, mut m, mut left, mut last) = (p, v.map(|c| c * dt), age, dt);
    while left > 0.0 {
        let step = left.min(dt);
        let k = keep.powf(30.0 * step) * step / dt;
        m = [0, 1, 2].map(|i| m[i] * k + if i == 2 { gravity * step * step } else { 0.0 });
        p = [0, 1, 2].map(|i| p[i] + m[i]);
        if floor.is_some_and(|f| age - left >= f) && p[2] < 0.0 {
            return None;
        }
        left -= step;
        last = step;
    }
    Some((p, m.map(|c| c / last)))
}

/// C_INIT_CreateWithinSphereTransform (particles.dll, sub_1801312F0): bias the uniform
/// samples away from zero, then reflect z for m_vecDistanceBiasAbs [0 0 1].
/// shortcut: callers still supply hash samples instead of the collection's random stream.
fn sphere_dir(h1: f32, h2: f32, upper: bool) -> [f32; 3] {
    let z = 2.0 * (h1 * 0.9999 + 0.0001) - 1.0;
    let z = if upper { z.abs() } else { z };
    let s = (1.0 - z * z).max(0.0).sqrt();
    let a = (h2 * 0.9999 + 0.0001) * std::f32::consts::TAU;
    [s * a.cos(), s * a.sin(), z]
}

/// The initializer interpolates its two radius inputs with pow(sample, 1/3).
fn sphere_radius(sample: f32, min: f32, max: f32) -> f32 {
    min + (max - min) * (sample * 0.9999 + 0.0001).cbrt()
}

/// A C_OP_RenderTrails streak as shape 1 (additive): its head at `pos`, `len` behind it along
/// `vel`, half-width `r`, shifted forward `shift` of its length.
fn trail(pos: [f32; 3], vel: [f32; 3], len: f32, shift: f32, r: f32, c: [f32; 3], shape: f32, out: &mut Vec<Sprite>) {
    let s = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt().max(1e-6);
    let d = vel.map(|x| x / s);
    let mid = (shift - 0.5) * len;
    let extent = if shape == 1.0 { (0.5 * len - r).max(0.0) } else { 0.5 * len };
    out.push(Sprite {
        pos: [0, 1, 2].map(|i| pos[i] + d[i] * mid),
        size: r,
        colour: [c[0], c[1], c[2], shape],
        axis: [d[0], d[1], d[2], extent],
    });
}

/// The two parent particles of ratking_ratshield_end.vpcf. Each sprite renderer
/// draws both particles at CP1, with the same spin and age-dependent distortion.
fn shield_break(pos: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const RADIUS: &[Key] = &[
        [0.0, 0.0, 3.467784, 3.467784],
        [0.128151, 0.4444, 2.104975, 2.104975],
        [0.445269, 0.93728, 0.637266, 0.637266],
        [1.0, 1.0, 0.113064, 0.113064],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.564163, 1.0, -1.029066, -1.029066],
        [0.77546, 0.202, -2.124439, -2.124439],
        [1.0, 0.0, 0.060442, 0.060442],
    ];
    const DISTORTION: &[Key] = &[
        [0.0, 0.0, 0.0, 0.0],
        [0.629665, 0.38784, 1.911999, 1.911999],
        [1.0, 1.0, 1.652991, 1.652991],
    ];
    let x = age / lifetime(Kind::ShieldEnd) as f32;
    if x >= 1.0 {
        return;
    }
    let fade = ((x - 0.35) / 0.65).clamp(0.0, 1.0);
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    let tint = [[255.0, 182.0], [146.0, 90.0], [62.0, 37.0]]
        .map(|[a, b]| (lin(a) + (lin(b) - lin(a)) * fade) * curve(ALPHA, x));
    for n in 0..2u32 {
        // shortcut: deterministic particle samples stand in for the collection random stream.
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0xc2b2_ae35));
        let size = (20.0 + 5.0 * h(1)) * curve(RADIUS, x);
        let roll = (360.0 * h(2) + age * (90.0 + 90.0 * h(3))).to_radians();
        let gain = [255.0, 212.0, 133.0].map(lin);
        for (shape, scale, rgb) in [
            (21.0, 0.3, tint),
            (22.0, 1.0, [0, 1, 2].map(|k| tint[k] * gain[k])),
        ] {
            out.push(Sprite {
                pos,
                size: size * scale,
                colour: [rgb[0], rgb[1], rgb[2], shape],
                axis: [roll, h(4), curve(DISTORTION, x), h(5)],
            });
        }
    }
}

/// ratking_ratshield_end_sparks.vpcf emits eight trails from the shield's
/// transform at birth. Their velocity uses its local axes and gravity uses world Z.
fn shield_break_sparks(
    origin: [f32; 3],
    orientation: [f64; 4],
    age: f32,
    seed: u32,
    out: &mut Vec<Sprite>,
) {
    let rotate = |v: [f32; 3]| crate::bake::rotate(orientation, v.map(f64::from)).map(|c| c as f32);
    for n in 0..8u32 {
        // shortcut: the collection random stream is approximated by the seeded particle hash.
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0xc2b2_ae35));
        let life = 0.25 + 0.5 * h(0);
        if age >= life {
            continue;
        }
        let x = age / life;
        let azimuth = std::f32::consts::TAU * (0.0001 + 0.9999 * h(1));
        let (sin, cos) = azimuth.sin_cos();
        let radius = sphere_radius(h(2), 0.0, 5.0);
        let offset = rotate([radius * cos, radius * sin, 0.0]);
        let mut pos = [0, 1, 2].map(|i| origin[i] + offset[i]);
        pos[2] += 5.0 + 5.0 * h(3);
        let speed = 50.0 + 150.0 * h(4);
        let mut velocity = rotate([speed * cos, speed * sin, 50.0 + 300.0 * h(5)]);
        let mut remaining = age;
        while remaining > 0.0 {
            let dt = remaining.min(1.0 / 30.0);
            let drag = 0.9f32.powf(dt * 30.0);
            velocity = velocity.map(|v| v * drag);
            velocity[2] -= 800.0 * dt;
            pos = [0, 1, 2].map(|i| pos[i] + dt * velocity[i]);
            // C_OP_VectorNoise shifts both position fields, leaving velocity unchanged.
            let u = pos.map(|v| v * 0.7);
            let v = [0, 1, 2].map(|i| u[i] + [100000.5, 300000.25, 9000001.0][i]);
            let w = [0, 1, 2].map(|i| v[i] + [110000.25, 310000.75, 9100000.0][i]);
            let noise = [u, v, w].map(particle_noise);
            pos = [0, 1, 2].map(|i| pos[i] + (6.0 * noise[i] - 3.0) * dt);
            remaining -= dt;
        }
        let speed = velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
        let len = ((0.1 + 0.1 * h(6)) * 0.5 * speed * (age / 0.1).min(1.0)).min(10.0);
        // InterpolateRadius runs last and scales the initial radius.
        let width = (1.0 + 4.0 * h(7)) * (1.0 - 0.9 * x) * 0.5;
        let fade = ((x - 0.25) / 0.75).clamp(0.0, 1.0);
        let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
        let rgb = [
            [248.0, 249.0, 186.0],
            [151.0, 191.0, 88.0],
            [96.0, 137.0, 18.0],
        ]
        .map(|[a, b, end]| {
            let start = lin(a + (b - a) * h(8));
            (start + (lin(end) - start) * fade) * 45.0
        });
        trail(pos, velocity, len, 0.0, width.min(len), rgb, 1.12, out);
    }
}

/// ratking_ratshield_end_core.vpcf emits one particle at the same attachment with
/// two renderers: an additive muzzle flash, then an alpha-blended glow.
fn shield_break_core(pos: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const RADIUS: &[Key] = &[
        [0.0, 0.25, 3.165093, 3.165093],
        [0.159553, 0.755, 2.36375, 2.36375],
        [0.397377, 1.1893, 1.335037, 1.335037],
        [0.689126, 1.462, 0.515579, 0.515579],
        [1.0, 1.5, 0.122236, 0.122236],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.102114, 1.0, 0.0, 0.0],
        [0.323051, 1.0, -0.517767, -0.517767],
        [0.675809, 0.70296, -1.477217, -1.477217],
        [1.0, 0.0, -2.16835, -2.16835],
    ];
    // The second child occupies slot 1. The random ranges are authored in its initializers.
    let child = seed.wrapping_add(2 * 129);
    let x = age / (0.15 + 0.05 * hash(child));
    if x >= 1.0 {
        return;
    }
    let size = (5.0 + 3.0 * hash(child.wrapping_add(1))) * curve(RADIUS, x);
    let roll = std::f32::consts::TAU * hash(child.wrapping_add(2));
    let alpha = curve(ALPHA, x).clamp(0.0, 1.0);
    for (shape, scale, gain, tint) in [
        (23.0, 1.0, 10.0 * 3.0, [250.0, 145.0, 47.0]),
        (24.0, 0.4, 8.0 * 4.0, [255.0, 217.0, 129.0]),
    ] {
        let rgb = tint.map(|v| crate::vmat::srgb_to_linear(v / 255.0) * gain);
        out.push(Sprite {
            pos,
            size: size * scale,
            colour: [rgb[0], rgb[1], rgb[2], shape],
            axis: [roll, 0.0, alpha, 0.0],
        });
    }
}

/// ratking_ratshield_start_rays.vpcf emits eight stationary trails locked to CP2.
fn shield_start_rays(
    pos: [f32; 3],
    orientation_at: impl Fn(f32) -> [f64; 4],
    age: f32,
    seed: u32,
    out: &mut Vec<Sprite>,
) {
    const ALPHA: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.561661, 1.0, -0.797618, -0.797618],
        [0.818136, 0.34744, -2.281337, -2.281337],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const RADIUS: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.670722, 1.0, -0.719593, -0.719593],
        [0.839474, 0.39592, -3.036945, -3.036945],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const ROT_RATE: &[Key] = &[
        [0.0, 180.0, 0.0, 0.0],
        [0.13277, 180.0, -180.0, -180.0],
        [1.0, 0.0, -207.55739, -207.55739],
    ];
    if age >= 1.0 {
        return;
    }
    let steps = (age * 30.0).ceil() as u32;
    let mut rotation = [0.0, 0.0, 0.0, 1.0];
    for k in 0..steps {
        let t = k as f32 / 30.0;
        let dt = (age - t).min(1.0 / 30.0);
        // CP1 orients the rotation axis. CP2 accumulates increments from identity.
        let axis = crate::bake::rotate(orientation_at(t + dt), [0.0, 0.0, 1.0]);
        let half_angle = f64::from(curve(ROT_RATE, t + dt) * dt).to_radians() * 0.5;
        let (sin, cos) = half_angle.sin_cos();
        rotation = crate::bake::qmul(rotation, [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos]);
    }
    let offset = crate::bake::rotate(rotation, [0.0, 0.0, 10.0]).map(|x| x as f32);
    for n in 0..8u32 {
        // shortcut: the collection random stream is approximated by the seeded particle hash.
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0xc2b2_ae35));
        let life = 0.5 + 0.5 * bias(h(1), (1.0 - 0.675) * 0.5);
        if age >= life {
            continue;
        }
        let x = age / life;
        let d = sphere_dir(h(2), h(3), true);
        let d = crate::bake::rotate(rotation, d.map(f64::from)).map(|x| x as f32);
        let radius = sphere_radius(h(4), 1.0, 10.0);
        let head = [0, 1, 2].map(|k| pos[k] + d[k] * radius + offset[k]);
        let len = ((4000.0 + 1000.0 * h(5)) / 30.0 * (0.5 + 0.5 * h(6)) * (age / 0.1).min(1.0))
            .min(300.0);
        let width = (10.0 + 5.0 * bias(h(7), (1.0 - 0.555) * 0.5)) * curve(RADIUS, x);
        let alpha = (0.8 + 0.2 * h(8)) * curve(ALPHA, x);
        let fade = ((x - 0.134367) / (0.894057 - 0.134367)).clamp(0.0, 1.0);
        let rgb = [
            [255.0, 255.0, 150.0],
            [193.0, 171.0, 96.0],
            [127.0, 54.0, 31.0],
        ]
        .map(|[a, b, end]| {
            crate::vmat::srgb_to_linear((a + (b - a) * h(9)) / 255.0)
                * crate::vmat::srgb_to_linear(1.0 + (end / 255.0 - 1.0) * fade)
                * alpha
        });
        trail(head, d.map(|c| -c), len, 0.0, width.min(len), rgb, 1.3, out);
    }
}

/// ratking_scrap_grenade_explode_sparks.vpcf: 32 particles (control point 1's y 1 remapped
/// 0..1 -> 8..32) in a sphere 1..2 round control point 0, upper half, thrown out at 300..750
/// (control point 1's x 150 times 2..5) plus up 100..500; living 0.35..0.75 s; radius 2..6
/// (biased, -0.545) times a curve over its life (0.36 -> 1 -> 0.08 -> 0); Verlet, drag 0.1,
/// gravity -1000; colour random [248 151 96]..[249 191 137] going to [203 88 11]; trail length
/// 0.25..0.5. C_OP_RenderTrails: sparks (sequence 0), added, overbright 15, add self 10 (a gain
/// of 11), unlit; length its speed times its trail length times 0.5, grown in over 0.1 s, at
/// most 30.
/// shortcut: the colour fades over the whole life; position noise (+-3) is omitted.
fn grenade_sparks(p0: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const RADIUS: &[Key] = &[
        [0.0, 0.3636, 13.929564, 13.929564],
        [0.045687, 1.0, 1.352203, 1.352203],
        [0.470639, 1.0, -1.137444, -1.137444],
        [0.853815, 0.0808, -1.889071, -1.889071],
        [1.0, 0.0, -0.552722, -0.552722],
    ];
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    for n in 0..32u32 {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0xc2b2_ae35));
        let life = 0.35 + 0.4 * h(1);
        if age >= life {
            continue;
        }
        let x = age / life;
        let d = sphere_dir(h(2), h(3), true);
        let r0 = sphere_radius(h(4), 1.0, 2.0);
        let sp = 300.0 + 450.0 * h(5);
        let v = [d[0] * sp, d[1] * sp, d[2] * sp + 100.0 + 400.0 * h(6)];
        let Some((p, vel)) = thrown(d.map(|c| c * r0), v, age, 0.9, -1000.0, None) else {
            continue;
        };
        let speed = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt();
        let len = ((0.25 + 0.25 * h(7)) * 0.5 * speed * (age / 0.1).min(1.0)).min(30.0);
        let r = (2.0 + 4.0 * bias(h(8), (1.0 - 0.545) / 2.0)) * curve(RADIUS, x).max(0.0);
        let k = h(9);
        let c = [[248.0f32, 249.0, 203.0], [151.0, 191.0, 88.0], [96.0, 137.0, 11.0]]
            .map(|[lo, hi, end]| lin(lo + (hi - lo) * k + (end - lo - (hi - lo) * k) * x) * 165.0);
        // C_OP_RenderTrails caps the radius at the length (m_flConstrainRadiusToLengthRatio 1).
        trail([0, 1, 2].map(|i| p0[i] + p[i]), vel, len, 0.0, r.min(len), c, 1.1, out);
    }
}

/// ratking_scrap_grenade_explode_burst.vpcf: 32 particles (control point 1's y times 32) in a
/// sphere 1..2 round control point 0 and 10..20 up, thrown out at 150..300 (its x times 1..2)
/// plus up 200..500; living 0.5..2 s (biased, -0.345); radius 4..8 (biased, -0.645) going from
/// 2 to 0.2 times (C_OP_InterpolateRadius, bias 0.25); Verlet, drag 0.05, gravity -1200,
/// bouncing off the world (0.5) once the constraint is on (0.065..0.2 s); colour random white..
/// [249 191 137] times its gradient over its life (white at 0.085, [255 152 73] at 0.731, [120 64
/// 47] at 0.995). C_OP_RenderTrails: effects/spark, added, overbright 4, add self 1, unlit,
/// shifted forward 0.15; its trail length times a curve over its life (1, 1 at 0.47, 0).
/// C_OP_RenderSprites: yellowflare at radius 0.5, added, overbright 10, add self 20 (a gain of
/// 210), unlit, with clamped texture coordinates.
/// shortcut: initial trail length defaults to 0.1; the collision surface is a flat floor at CP0.
fn grenade_burst(p0: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const LENGTH: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.473136, 1.0, -1.0, -1.0],
        [1.0, 0.0, -1.898022, -1.898022],
    ];
    let lin = |c: f32| crate::vmat::srgb_to_linear(c);
    let stops = [
        (0.085271f32, [255.0f32, 255.0, 255.0]),
        (0.731266, [255.0, 152.0, 73.0]),
        (0.994832, [120.0, 64.0, 47.0]),
    ];
    let mut flares = Vec::new();
    for n in 0..32u32 {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x85eb_ca6b) ^ k.wrapping_mul(0x27d4_eb2f));
        let life = 0.5 + 1.5 * bias(h(1), (1.0 - 0.345) / 2.0);
        if age >= life {
            continue;
        }
        let x = age / life;
        let d = sphere_dir(h(2), h(3), false);
        let r0 = sphere_radius(h(4), 1.0, 2.0);
        let sp = 150.0 + 150.0 * h(5);
        let v = [d[0] * sp, d[1] * sp, d[2] * sp + 200.0 + 300.0 * h(6)];
        let start = [d[0] * r0, d[1] * r0, d[2] * r0 + 10.0 + 10.0 * h(7)];
        let Some((p, vel)) = thrown(start, v, age, 0.95, -1200.0, Some(0.065)) else {
            continue;
        };
        let speed = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt();
        let r = (4.0 + 4.0 * bias(h(8), (1.0 - 0.645) / 2.0)) * (2.0 - 1.8 * bias(x, 0.25));
        let i = if x < stops[1].0 { 0 } else { 1 };
        let w = ((x - stops[i].0) / (stops[i + 1].0 - stops[i].0)).clamp(0.0, 1.0);
        let k = h(9);
        let c: [f32; 3] = std::array::from_fn(|j| {
            let g = (stops[i].1[j] + (stops[i + 1].1[j] - stops[i].1[j]) * w) / 255.0;
            let init = 1.0 + ([249.0, 191.0, 137.0][j] / 255.0 - 1.0) * k;
            lin(init * g)
        });
        let pos = [0, 1, 2].map(|i| p0[i] + p[i]);
        let len = (0.1 * curve(LENGTH, x).max(0.0) * speed).min(2000.0);
        // The radius capped at the length, as the sparks'.
        trail(pos, vel, len, 0.15, r.min(len), c.map(|v| v * 8.0), 1.2, out);
        flares.push(Sprite {
            pos,
            size: r * 0.5,
            colour: [c[0] * 210.0, c[1] * 210.0, c[2] * 210.0, 0.25],
            axis: [0.0; 4],
        });
    }
    // Each renderer draws the whole collection in turn.
    out.append(&mut flares);
}

/// Opacity and tint of ratking_scrap_grenade_explode_ground_projected over its one-second life.
fn grenade_ground_flash(age: f32) -> (f32, [f32; 3]) {
    const OPACITY: &[Key] = &[
        [0.0, 0.0, 7.998664, 7.998664],
        [0.11896, 0.95152, 1.000502, 1.000502],
        [0.436101, 0.43632, -1.411112, -1.411112],
        [0.747457, 0.06464, -0.773756, -0.773756],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const TINT: &[Key] = &[
        [0.0, 0.0, 1.723182, 1.723182],
        [0.398565, 0.6868, 1.0, 1.0],
        [1.0, 1.0, 0.0, 0.0],
    ];
    let stops = [
        (0.005168, [255.0, 240.0, 220.0]),
        (0.222222, [255.0, 144.0, 47.0]),
        (0.697674, [167.0, 91.0, 58.0]),
        (1.0, [57.0, 14.0, 7.0]),
    ];
    let t = curve(TINT, age);
    let i = stops[1..3].partition_point(|(x, _)| *x < t);
    let (a, lo) = stops[i];
    let (b, hi) = stops[i + 1];
    let w = ((t - a) / (b - a)).clamp(0.0, 1.0);
    let colour = std::array::from_fn(|j| crate::vmat::srgb_to_linear((lo[j] + (hi[j] - lo[j]) * w) / 255.0));
    (curve(OPACITY, age), colour)
}

/// Field 18 feeds the projected light material's $SELFILLUM parameter.
pub fn grenade_ground_emission(age: f32) -> f32 {
    curve(&[
        [0.0, 2.0, 0.0, 0.0],
        [0.202, 2.0, -0.655802, -0.655802],
        [0.526866, 1.65448, -1.572253, -1.572253],
        [0.745526, 1.14544, -1.383287, -1.383287],
        [1.0, 1.0, 0.0, 0.0],
    ], age)
}

pub const SCRAP_MODEL: &str = "deadlock-models/models/props_gameplay/scrap_metal/dmx/mesh/scrap_metal.glb";
#[derive(Clone, Copy)]
pub struct Scrap {
    pub pos: [f32; 3],
    pub scale: f32,
    pub angles: [f32; 3],
}

/// ratking_scrap_grenade_explode_model.vpcf: 8..10 scrap_metal pieces (biased, -0.495) in a
/// sphere 10..20 round control point 0, upper half, 10..30 up, thrown out at 75..450 (control
/// point 1's x times 0.5..3) plus up 150..350; living 0.75..1.2 s (biased, -0.3); scale 0.75..2
/// (biased, -0.57) times a curve over its life (0 -> 0.89 -> 0.92 -> 0); Verlet, drag 0.05,
/// gravity -1100, no collision; self-illum tint [255 171 118]. Its 10 (field 18, 10 times
/// control point 1's y) is a material input, not a brightness.
/// The mesh uses its default beam bodygroup. In older asset exports a glowing card stands in.
fn grenade_scrap(p0: [f32; 3], age: f32, seed: u32, mut emit: impl FnMut(Scrap)) {
    const SCALE: &[Key] = &[
        [0.0, 0.0, 7.613913, 7.613913],
        [0.116734, 0.8888, 2.067201, 2.067201],
        [0.445588, 0.92112, -1.006265, -1.006265],
        [1.0, 0.0, -1.661436, -1.661436],
    ];
    let count = 8 + (2.0 * bias(hash(seed ^ 0x68e3_1da4), (1.0 - 0.495) / 2.0)).round() as u32;
    for n in 0..count {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x1656_67b1) ^ k.wrapping_mul(0xd3a2_646c));
        let life = 0.75 + 0.45 * bias(h(1), (1.0 - 0.3) / 2.0);
        if age >= life {
            continue;
        }
        let x = age / life;
        let d = sphere_dir(h(2), h(3), true);
        let r0 = sphere_radius(h(4), 10.0, 20.0);
        let sp = 75.0 + 375.0 * h(5);
        let v = [d[0] * sp, d[1] * sp, d[2] * sp + 150.0 + 200.0 * h(6)];
        let start = [d[0] * r0, d[1] * r0, d[2] * r0 + 10.0 + 20.0 * h(7)];
        let Some((p, _)) = thrown(start, v, age, 0.95, -1100.0, None) else {
            continue;
        };
        let scale = (0.75 + 1.25 * bias(h(8), (1.0 - 0.57) / 2.0)) * curve(SCALE, x).max(0.0);
        let signed = |x: f32, key| if h(key) < 0.5 { -x } else { x };
        let roll = signed(360.0 * h(9), 10) + age * signed(270.0 + 230.0 * h(11), 12);
        emit(Scrap {
            pos: [0, 1, 2].map(|i| p0[i] + p[i]),
            scale,
            angles: [roll, signed(360.0 * h(13), 14), signed(360.0 * h(15), 16)],
        });
    }
}

/// water_burst's first sequence (its 36 frames, `{}` the frame), under the particle-textures
/// export (`explode_splash`).
pub const SPLASH_FRAMES: &str = "materials/particle/water_splash/water_burst_seq0_{}.png";

/// C_INIT_InitFloat with a uniform angle starting at zero and m_bHasRandomSignFlip.
fn signed_roll(max_degrees: f32, magnitude: f32, flip: f32) -> f32 {
    let angle = (max_degrees * magnitude).to_radians();
    if flip < 0.5 { -angle } else { angle }
}

/// ratking_standard_bearer_explode_splash.vpcf (a child of the banner's explosion): 32
/// particles at once in a flat disc of radius up to 0.1 times control point 1's x (`size`),
/// thrown out at 200..500 and up at 400..800, plus velocity noise (-20 -20 15)..(20 20 30);
/// Verlet with drag 0.1 and gravity -1100; living 0.75..1 s (biased, -0.505); radius 10..45
/// (biased, -0.76) grown to 1.5 times by its life (C_OP_InterpolateRadius, bias 0.7); alpha
/// 0.75..1 times a curve over its life; rolled +/-360 degrees; colour random [244 243 243]..
/// [216 195 156]. C_OP_RenderSprites (shape 15): water_burst through its stepped lookup,
/// self-illum 1, diffuse 0, add self 0.5 (a gain of 1.5), alpha blended, depth feathered to
/// 30, faded by size 0.1 -> 0.4.
/// shortcut: its animation (rate 0.85, the type's default and the sheet's frame time not
/// traced) taken as 0.85 of the sequence over its life; the
/// sphere's direction flattened to the disc.
fn explode_splash(p0: [f32; 3], size: f32, age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 11.906605, 11.906605],
        [0.083987, 1.0, 1.311354, 1.311354],
        [0.76257, 1.0, -0.809686, -0.809686],
        [0.889929, 0.34744, -4.211773, -4.211773],
        [1.0, 0.0, -3.156506, -3.156506],
    ];
    let dt = 1.0 / 30.0;
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    for n in 0..32u32 {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x2c1b_3c6d) ^ k.wrapping_mul(0x297a_2d39));
        let life = 0.75 + 0.25 * bias(h(1), (1.0 - 0.505) / 2.0);
        if age >= life {
            continue;
        }
        let x = age / life;
        let a = h(2) * std::f32::consts::TAU;
        let dir = [a.cos(), a.sin()];
        let r = 0.1 * size * h(3);
        let mut p = [r * dir[0], r * dir[1], 0.0];
        let v = 200.0 + 300.0 * h(4);
        let noise = velocity_noise([0, 1, 2].map(|i| p0[i] + p[i]), 1.0, 0.0);
        let vel = [
            dir[0] * v - 20.0 + 40.0 * noise[0],
            dir[1] * v - 20.0 + 40.0 * noise[1],
            400.0 + 400.0 * h(7) + 15.0 + 15.0 * noise[2],
        ];
        let mut m = vel.map(|c| c * dt);
        let mut left = age;
        while left > 0.0 {
            let step = left.min(dt);
            let k = 0.9f32.powf(30.0 * step) * step / dt;
            m = [0, 1, 2].map(|i| m[i] * k - if i == 2 { step * step * 1100.0 } else { 0.0 });
            p = [0, 1, 2].map(|i| p[i] + m[i]);
            left -= step;
        }
        let radius = (10.0 + 35.0 * bias(h(9), (1.0 - 0.76) / 2.0)) * (1.0 + 0.5 * bias(x, 0.7));
        let alpha = ((0.75 + 0.25 * h(10)) * curve(ALPHA, x)).clamp(0.0, 1.0);
        let k = h(11);
        let c = [[244.0f32, 216.0], [243.0, 195.0], [243.0, 156.0]]
            .map(|[lo, hi]| lin(lo + (hi - lo) * k) * 1.5);
        out.push(Sprite {
            pos: [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]],
            size: radius,
            colour: [c[0], c[1], c[2], 15.0 + 0.9 * alpha],
            axis: [
                signed_roll(360.0, h(12), h(13)),
                0.0,
                0.0,
                (x * 36.0 * 0.85).min(35.0).floor(),
            ],
        });
    }
}

/// water_splash_shear's 16 frames (`{}` the frame), under the particle-textures export
/// (`explode_spray`).
pub const SHEAR_FRAMES: &str =
    "materials/particle/water_splash/water_splash_shear/water_splash_shear_seq0_{}.png";

/// ratking_standard_bearer_explode_water_main.vpcf's particles (a child of the banner's
/// explosion) at collection age `age`, as offsets from control point 0: 60 a second for 0.75 s,
/// particle j born at j / 60, thrown up at 1500 times control point 5's x then (a curve over
/// the collection's age, 1 until 0.62 s, 0 by 1 s), Verlet with drag 0.08 and gravity -1000,
/// living 0.3 s. Born time and offset, oldest first.
fn water_main(age: f32) -> Vec<(f32, [f32; 3])> {
    const CP5: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.620093, 1.0, -0.059437, -0.059437],
        [1.0, 0.0, -2.632223, -2.632223],
    ];
    let dt = 1.0 / 30.0;
    (0..45)
        .filter_map(|j| {
            let born = j as f32 / 60.0;
            let a = age - born;
            if !(0.0..0.3).contains(&a) {
                return None;
            }
            let mut z = 0.0;
            let mut m = 1500.0 * curve(CP5, born) * dt;
            let mut left = a;
            while left > 0.0 {
                let step = left.min(dt);
                m = m * 0.92f32.powf(30.0 * step) * step / dt - step * step * 1000.0;
                z += m;
                left -= step;
            }
            Some((born, [0.0, 0.0, z]))
        })
        .collect()
}

/// Scalar lane of particles.dll's PF_NOISE_TYPE_PERLIN (sub_18036E850).
/// Interpolate the eight lattice values and return the normalized [0, 1] sample.
fn particle_noise(point: [f32; 3]) -> f32 {
    let lattice = point.map(|v| v.floor() as i32 as u32);
    let fraction = point.map(|v| v - v.floor());
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let value = |dx: u32, dy: u32, dz: u32| {
        let x = lattice[0].wrapping_add(dx);
        let y = lattice[1].wrapping_add(dy);
        let z = lattice[2].wrapping_add(dz);
        let key = x.wrapping_add(y << 10).wrapping_add(z << 20);
        const POSITIVE: u32 = 0x7fff_ffff;
        let a = key.wrapping_mul(0x4c9e_2d51) & POSITIVE;
        let b = a.rotate_left(15).wrapping_mul(0x1b87_3593) & POSITIVE;
        let c = b.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
        let fold = |v: u32| v ^ ((v as i32 >> 16) as u32);
        let hash = (fold(c) & POSITIVE).wrapping_mul(0x04b2_ae35);
        (fold(hash) & 0xffff) as f32 * (1.0 / 65535.0)
    };
    let row = |y, z| lerp(value(0, y, z), value(1, y, z), fraction[0]);
    let plane = |z| lerp(row(0, z), row(1, z), fraction[1]);
    lerp(plane(0), plane(1), fraction[2])
}

/// C_INIT_InitialVelocityNoise samples three translated copies of the lattice
/// at the particle's world position. These effects use the default time scale of one.
fn velocity_noise(world: [f32; 3], scale: f32, born: f32) -> [f32; 3] {
    const OFFSETS: [[f32; 3]; 3] = [
        [0.; 3],
        [100_000.5, 300_000.25, 9_000_001.0],
        [110_000.25, 310_000.75, 9_100_000.0],
    ];
    let point = world.map(|v| v * scale + born);
    OFFSETS.map(|offset| particle_noise(std::array::from_fn(|i| point[i] + offset[i])))
}

/// ratking_standard_bearer_explode_water_main.vpcf's own two C_OP_RenderRopes through its
/// particles (`water_main`, its rising column; unlit: self-illum 1, diffuse 0; alpha blended).
/// Radius noise 5..15 times its control point 5 curve (1 while it rises); alpha a
/// curve over particle number (0 at 0.26, 1 by 4) times one over its life (0, 1 by 0.12, 1
/// until 0.76, 0). Rope 1, radius scale 2: noise_ethereal_tile (U scale 3) through its colour
/// lookup ([88 76 58] at 0.39, [144 132 96] over 0.60..0.89, [230 224 201] at 0.98), its alpha
/// times 0.75 + 0.25 its luminance (A_RGBALPHA at blend 0.25). Rope 2, radius scale 2.1:
/// alpha the noise's luminance, rgb its grey lookup (black at 0.21 .. white at 0.85) times
/// m_vecColorScale [244 237 192] times 1 + add self 1. Each keeps texture alpha above its
/// per-particle reference, 1 - field 39 (rope 1) and 1 - field 40 (rope 2), the fields a curve
/// over the collection's age times their initial value (taken as 1): the column dissolves from
/// about 0.5 s (SFM's plates show it gone by banner 240).
/// shortcut: the noise as its means over the texture by reference (sRGB-decoded as the
/// explosion's beam reads it; read as linear, which its vtex flags suggest, scored worse):
/// rope 1 premultiplied colour (0.150 0.118 0.064) times its alpha, rope 2 grey and alpha from
/// tables.
fn explode_water_column(p0: [f32; 3], age: f32, out: &mut Vec<Sprite>) {
    const NUMBER: &[Key] = &[[0.25678, 0.0, 0.0, 0.0], [4.0, 1.0, 0.26715, 0.26715]];
    const LIFE: &[Key] = &[
        [0.0, 0.0, 8.357106, 8.357106],
        [0.119659, 1.0, 1.307876, 1.307876],
        [0.764598, 1.0, -1.135923, -1.135923],
        [1.0, 0.0, -4.24806, -4.24806],
    ];
    // The radius's scale by control point 5's x (1 while the column rises, 0 by 1 s).
    const WIDTH: &[Key] = &[
        [0.0, 0.2, -0.10624, -0.10624],
        [0.642912, 0.432704, 1.639132, 1.639132],
        [0.987691, 1.0, 1.64539, 1.64539],
    ];
    const CP5: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.620093, 1.0, -0.059437, -0.059437],
        [1.0, 0.0, -2.632223, -2.632223],
    ];
    let pts: Vec<([f32; 3], f32, f32)> = water_main(age)
        .into_iter()
        .map(|(born, o)| {
            let n = (born * 60.0).round();
            let x = (age - born) / 0.3;
            let a = curve(NUMBER, n).clamp(0.0, 1.0) * curve(LIFE, x).clamp(0.0, 1.0);
            // Field 17 is (field 18, 0.5, 0.5). Field 18's number curve
            // runs from (0, 0) to (200, 75), with both slopes equal to 0.375.
            // Noise inputs use (field + 1) * scale * 0.1 and a time offset.
            let scale = 0.5 * 0.1;
            let sample = particle_noise([
                (n * 0.375 + 1.0) * scale,
                1.5 * scale,
                1.5 * scale + born * 200.0 * 0.1,
            ]);
            let r = (5.0 + 10.0 * sample) * curve(WIDTH, curve(CP5, born).clamp(0.0, 1.0));
            ([p0[0] + o[0], p0[1] + o[1], p0[2] + o[2]], a, r)
        })
        .collect();
    const F39: &[Key] = &[
        [0.0, 0.999, 0.0, 0.0],
        [0.131016, 0.999, -1.130583, -1.130583],
        [0.518893, 0.412349, -1.250376, -1.250376],
        [0.85, 0.1, -0.943345, -0.943345],
    ];
    const F40: &[Key] = &[
        [0.0, 0.999, 0.0, 0.0],
        [0.436551, 0.999, -0.622215, -0.622215],
        [0.686009, 0.572155, -2.868092, -2.868092],
        [0.75, 0.1, -7.378462, -7.378462],
    ];
    // By reference 0, 0.05 .. 1: rope 1's alpha; rope 2's premultiplied grey and alpha.
    const A1: [f32; 21] = [
        0.7914, 0.7914, 0.7914, 0.7914, 0.7914, 0.7914, 0.7914, 0.7914, 0.7914, 0.7914, 0.7914,
        0.7914, 0.7914, 0.7914, 0.7914, 0.7613, 0.2452, 0.0937, 0.0268, 0.0044, 0.0,
    ];
    const G2: [f32; 21] = [
        0.0586, 0.0585, 0.0574, 0.0558, 0.054, 0.0523, 0.0485, 0.0435, 0.0384, 0.0329, 0.0272,
        0.0223, 0.0181, 0.0148, 0.0104, 0.0067, 0.0044, 0.0025, 0.0011, 0.0002, 0.0,
    ];
    const A2: [f32; 21] = [
        0.174, 0.1681, 0.1533, 0.1344, 0.1155, 0.0984, 0.0833, 0.0722, 0.0614, 0.0502, 0.039,
        0.0295, 0.0218, 0.0159, 0.0104, 0.0067, 0.0044, 0.0025, 0.0011, 0.0002, 0.0,
    ];
    let at = |t: &[f32; 21], r: f32| {
        let x = r.clamp(0.0, 1.0) * 20.0;
        let k = (x as usize).min(19);
        t[k] + (t[k + 1] - t[k]) * (x - k as f32)
    };
    // The fields hold their last key's value after it.
    let r1 = 1.0 - curve(F39, age.min(0.85)).clamp(0.0, 1.0);
    let r2 = 1.0 - curve(F40, age.min(0.75)).clamp(0.0, 1.0);
    let a1 = at(&A1, r1);
    let a2 = at(&A2, r2);
    let rope1 = [0.1495f32, 0.1175, 0.0643].map(|c| c * a1);
    let rope2 = [244.0f32, 237.0, 192.0].map(|c| crate::vmat::srgb_to_linear(c / 255.0) * 2.0 * at(&G2, r2));
    for (scale, rgb, alpha) in [(2.0, rope1, a1), (2.1, rope2, a2)] {
        if alpha <= 0.0 {
            continue;
        }
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let d = [0, 1, 2].map(|i| b.0[i] - a.0[i]);
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if len < 1e-3 {
                continue;
            }
            let dir = d.map(|c| c / len);
            for s in 0..4 {
                let f = (s as f32 + 0.5) / 4.0;
                let k = (a.1 + (b.1 - a.1) * f) * alpha;
                out.push(Sprite {
                    pos: [0, 1, 2].map(|i| a.0[i] + d[i] * f),
                    size: (a.2 + (b.2 - a.2) * f) * scale,
                    colour: [rgb[0] * k / alpha, rgb[1] * k / alpha, rgb[2] * k / alpha, 7.0 + 0.9 * k],
                    axis: [dir[0], dir[1], dir[2], len / 8.0],
                });
            }
        }
    }
}

/// ratking_standard_bearer_explode_water_spray.vpcf (a child of water_main): 45 a second for
/// 0.5 s from the first update, each born at one of water_main's live particles (taken in turn,
/// C_INIT_CreateFromParentParticles' default) offset (-50 -50 50)..(50 50 75), with velocity
/// noise (-100 -100 20)..(100 100 100); Verlet with drag 0.08 and gravity -800; living
/// 0.6..1.5 s (biased, -0.445); radius 10..25 (biased, -0.62) times a curve over its life
/// (0 -> 3); alpha 0.95..1 (biased, -0.455) times one over its life; rolled +/-180 degrees;
/// colour a gradient over its life ([242 238 222] at 0.17, [152 141 109] at 0.40, [128 115
/// 79]). C_OP_RenderSprites (shape 16): water_splash_shear fitted to its life 1.5 times
/// (ANIMATION_TYPE_FIT_LIFETIME), self-illum 1, diffuse 0, add self 1 (a gain of 2), alpha
/// blended, faded by size 0.1 -> 0.3.
/// The parent initializer defaults to velocity scale 0 and index increment 1
/// (particles.dll, sub_1801A1AC0 and its constructor). Shortcut: yaw flip left out.
fn explode_spray(p0: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const RADIUS: &[Key] = &[
        [0.0, 0.0, 8.97897, 8.97897],
        [0.210572, 1.89072, 3.74112, 3.74112],
        [0.784, 2.93304, 1.40517, 1.40517],
        [1.0, 3.0, 0.31, 0.31],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 2.5092, 2.5092],
        [0.054743, 0.13736, 5.29488, 5.29488],
        [0.188862, 1.0, 0.045767, 0.045767],
        [0.760921, 0.16968, -1.23284, -1.23284],
        [1.0, 0.0, -0.709725, -0.709725],
    ];
    let dt = 1.0 / 30.0;
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    let stops = [
        (0.173127f32, [242.0f32, 238.0, 222.0]),
        (0.395349, [152.0, 141.0, 109.0]),
        (1.0, [128.0, 115.0, 79.0]),
    ];
    for k in 0..23u32 {
        let born = k as f32 / 45.0;
        let a = age - born;
        if a <= 0.0 {
            continue;
        }
        let h = |n: u32| hash(seed ^ k.wrapping_mul(0x5851_f42d) ^ n.wrapping_mul(0x4c95_7f2d));
        let life = 0.6 + 0.9 * bias(h(1), (1.0 - 0.445) / 2.0);
        if a >= life {
            continue;
        }
        let parents = water_main(born);
        if parents.is_empty() {
            continue;
        }
        let x = a / life;
        let base = parents[k as usize % parents.len()].1;
        let mut p = [
            base[0] - 50.0 + 100.0 * h(2),
            base[1] - 50.0 + 100.0 * h(3),
            base[2] + 50.0 + 25.0 * h(4),
        ];
        // Its noise initializer runs before PositionOffset.
        let noise = velocity_noise([0, 1, 2].map(|i| p0[i] + base[i]), 3.0, born);
        let vel = [
            -100.0 + 200.0 * noise[0],
            -100.0 + 200.0 * noise[1],
            20.0 + 80.0 * noise[2],
        ];
        let mut m = vel.map(|c| c * dt);
        let mut left = a;
        while left > 0.0 {
            let step = left.min(dt);
            let kd = 0.92f32.powf(30.0 * step) * step / dt;
            m = [0, 1, 2].map(|i| m[i] * kd - if i == 2 { step * step * 800.0 } else { 0.0 });
            p = [0, 1, 2].map(|i| p[i] + m[i]);
            left -= step;
        }
        let radius = (10.0 + 15.0 * bias(h(8), (1.0 - 0.62) / 2.0)) * curve(RADIUS, x);
        let alpha =
            ((0.95 + 0.05 * bias(h(9), (1.0 - 0.455) / 2.0)) * curve(ALPHA, x)).clamp(0.0, 1.0);
        let i = stops.iter().position(|s| x < s.0).unwrap_or(2);
        let c = if i == 0 {
            stops[0].1.map(lin)
        } else {
            let (s0, s1) = (stops[i - 1], stops[i]);
            let w = ((x - s0.0) / (s1.0 - s0.0)).clamp(0.0, 1.0);
            [0, 1, 2].map(|n| lin(s0.1[n] + (s1.1[n] - s0.1[n]) * w))
        };
        out.push(Sprite {
            pos: [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]],
            size: radius,
            colour: [c[0] * 2.0, c[1] * 2.0, c[2] * 2.0, 16.0 + 0.9 * alpha],
            axis: [
                signed_roll(180.0, h(10), h(11)),
                0.0,
                0.0,
                ((x * 1.5).fract() * 16.0).floor(),
            ],
        });
    }
}

/// ratking_standard_bearer_explode_froth.vpcf (a child of the banner's explosion): emitted
/// for 0.2 s at C_OP_ContinuousEmitter's default rate (100 a second, at most 32 alive) on a
/// sphere of radius 20 about control point 0 flattened (distance bias [1 1 0.1], z made
/// positive), thrown out along it at 800..1000 plus up 50..300; Verlet with drag 0.07 and
/// gravity -980; living 0.2..0.4 s; radius 40..55; rolled +/-60 degrees; white, alpha 1.
/// C_OP_RenderSprites (shape 16 + 100 on the frame): water_splash_shear fitted to its life,
/// through the splash's grey lookup, lit (diffuse 1, self-illum 0.5), overbright 1.5, add self
/// 0.5 (a gain of 1.5), alpha blended, faded by size 0.1 -> 0.3.
/// shortcut: the emit rate's default (100) not read from particles.dll; the yaw flip left out.
fn explode_froth(p0: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    let dt = 1.0 / 30.0;
    for k in 0..20u32 {
        let born = k as f32 / 100.0;
        let a = age - born;
        let h = |n: u32| hash(seed ^ k.wrapping_mul(0x9e37_79b9) ^ n.wrapping_mul(0x85eb_ca6b));
        let life = 0.2 + 0.2 * h(1);
        if a <= 0.0 || a >= life {
            continue;
        }
        let x = a / life;
        let (z, ang) = (2.0 * h(2) - 1.0, h(3) * std::f32::consts::TAU);
        let s = (1.0 - z * z).sqrt();
        let d = [s * ang.cos(), s * ang.sin(), 0.1 * z.abs()];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
        let d = d.map(|c| c / l);
        let v = 800.0 + 200.0 * h(4);
        let mut p = d.map(|c| c * 20.0);
        let mut m = [d[0] * v, d[1] * v, d[2] * v + 50.0 + 250.0 * h(5)].map(|c| c * dt);
        let mut left = a;
        while left > 0.0 {
            let step = left.min(dt);
            let kd = 0.93f32.powf(30.0 * step) * step / dt;
            m = [0, 1, 2].map(|i| m[i] * kd - if i == 2 { step * step * 980.0 } else { 0.0 });
            p = [0, 1, 2].map(|i| p[i] + m[i]);
            left -= step;
        }
        out.push(Sprite {
            pos: [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]],
            size: 40.0 + 15.0 * h(6),
            colour: [2.25, 2.25, 2.25, 16.0 + 0.9],
            axis: [signed_roll(60.0, h(7), h(8)), 0.0, 0.0, 100.0 + (x * 16.0).min(15.0).floor()],
        });
    }
}

/// ratking_standard_bearer_explode_aoe.vpcf (a child of the banner's explosion): 52 particles
/// at once on an even ring wave of 50 an orbit, 1 over control point 0, from radius 0.2 times
/// control point 1's x (`size`) thrown out at 8 times it, drag 0.11, held within `size` of
/// control point 0 (C_OP_ConstrainDistance), living 2 s; radius 50; alpha a curve over particle
/// number (0 -> 1 -> 0) times one over its life (1 until 0.1, 0 by 0.78); colour a gradient
/// over its life ([255 182 114], [164 109 28] at 0.26, [54 33 16]); its normal its velocity's
/// way (out), so its ropes stand upright; field 18 (V over 500) its number normalized times
/// 2000. Two added ropes through them: radius scale 3, beam_target replaced by its gradient
/// across (black at 0.02, white over 0.22..0.75, black at 0.97) times
/// noise_voronoi_tiled_alphatest scrolling in U at -0.5 a second (shape 17); radius scale 0.2,
/// drifter_tracer_single_beam times overbright 8 times 1 + add self 1 (shape 18).
/// shortcut: straight between particles (tessellation 6..16 not drawn); the single beam as its
/// mean profile across.
fn explode_aoe(p0: [f32; 3], size: f32, age: f32, out: &mut Vec<Sprite>) {
    const ALONG: &[Key] = &[
        [0.0, 0.0, 15.9766, 15.9766],
        [0.062592, 1.0, 1.11938, 1.11938],
        [0.893352, 1.0, -1.06677, -1.06677],
        [1.0, 0.0, -9.37665, -9.37665],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.09581, 1.0, -1.70522, -1.70522],
        [0.259486, 0.55752, -2.36159, -2.36159],
        [0.48504, 0.0808, -1.07016, -1.07016],
        [0.780455, 0.0, 0.0, 0.0],
    ];
    let x = age / 2.0;
    if x >= 0.780455 {
        return;
    }
    // The ring's radius: Verlet from 0.2 size at 8 size a second, drag 0.11, at most size.
    let dt = 1.0 / 30.0;
    let (mut r, mut m) = (0.2 * size, 8.0 * size * dt);
    let mut left = age;
    while left > 0.0 {
        let step = left.min(dt);
        m *= 0.89f32.powf(30.0 * step) * step / dt;
        r = (r + m).min(size);
        left -= step;
    }
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    let stops = [
        (0.0f32, [255.0f32, 182.0, 114.0]),
        (0.263566, [164.0, 109.0, 28.0]),
        (1.0, [54.0, 33.0, 16.0]),
    ];
    let i = if x < stops[1].0 { 1 } else { 2 };
    let w = (x - stops[i - 1].0) / (stops[i].0 - stops[i - 1].0);
    let c = [0, 1, 2].map(|k| lin(stops[i - 1].1[k] + (stops[i].1[k] - stops[i - 1].1[k]) * w));
    let fade = curve(ALPHA, x).clamp(0.0, 1.0);
    let at = |n: f32| {
        let a = std::f32::consts::TAU * n / 50.0;
        [p0[0] + r * a.cos(), p0[1] + r * a.sin(), p0[2] + 1.0]
    };
    let mut line = Vec::new();
    for n in 0..51u32 {
        let (q0, q1) = (at(n as f32), at(n as f32 + 1.0));
        let t = (n as f32 + 0.5) / 51.0;
        let alpha = curve(ALONG, t).clamp(0.0, 1.0) * fade;
        let pos = [0, 1, 2].map(|k| 0.5 * (q0[k] + q1[k]));
        let half = [0, 1, 2].map(|k| 0.5 * (q1[k] - q0[k]));
        let v = n as f32 / 51.0 * 2000.0 / 500.0;
        // V (thousandths) and the voronoi's U scroll (the fraction) packed in axis.w.
        let scroll = (-0.5 * age).rem_euclid(1.0).min(0.999);
        out.push(Sprite {
            pos,
            size: 150.0,
            colour: [c[0] * alpha, c[1] * alpha, c[2] * alpha, 17.0],
            axis: [half[0], half[1], half[2], (v * 1000.0).floor() + scroll],
        });
        line.push(Sprite {
            pos,
            size: 10.0,
            colour: [
                c[0] * alpha * 16.0,
                c[1] * alpha * 16.0,
                c[2] * alpha * 16.0,
                18.0,
            ],
            axis: [half[0], half[1], half[2], 0.0],
        });
    }
    out.append(&mut line);
}

/// The cast spiral's textures (`cast_spiral`), under the particle-textures export:
/// beam_jagged_03, noise_voronoi_tiled_alphatest and drifter_tracer_thin_beam.
pub const SPIRAL_TEXTURES: [&str; 3] = [
    "materials/particle/beam_jagged_03.png",
    "materials/particle/noise/noise_voronoi_tiled/noise_voronoi_tiled_alphatest.png",
    "materials/particle/abilities/drifter/drifter_tracer_thin_beam.png",
];

/// ratking_standard_bearer_cast.vpcf's own particle: one, 10 under control point 0, living
/// 1 s, radius 40, its previous position 1 above it (so its trail goes up); alpha a curve over
/// its life (1 to 0.42, 0.27 at 0.67, 0 at 1), colour a gradient over it ([247 219 191] at
/// 0.12 -> [193 149 99]). Its first C_OP_RenderTrails: 500 long (min = max), unlit, added,
/// faded by size 0.4 -> 0.6; beam_generic_7 across, times box_soft replaced by its gradient
/// turned 90 degrees (along: black, white over 0.43..0.97, black), the tail's alpha 0. Shape 6,
/// layers 4.
/// shortcut: the second renderer (noise_ethereal through a distortion, a lookup and two
/// gradient masks, overbright 8) and the depth bias (-10) left out; which end of the trail is
/// V 0 not traced (the white end taken at the particle, as the plates show).
fn cast_column(p0: [f32; 3], age: f32, out: &mut Vec<Sprite>) {
    const ALPHA: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.424825, 1.0, -1.093658, -1.093658],
        [0.670557, 0.26664, -1.7386, -1.7386],
        [1.0, 0.0, 0.0, 0.0],
    ];
    if age >= 1.0 {
        return;
    }
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    let w = ((age - 0.116279) / (1.0 - 0.116279)).clamp(0.0, 1.0);
    let a = curve(ALPHA, age).clamp(0.0, 1.0);
    let c =
        [[247.0f32, 193.0], [219.0, 149.0], [191.0, 99.0]].map(|[x, y]| lin(x + (y - x) * w) * a);
    out.push(Sprite {
        pos: [p0[0], p0[1], p0[2] - 10.0 + 250.0],
        size: 40.0,
        colour: [c[0], c[1], c[2], 6.0],
        axis: [0.4, 0.6, 4.0, 250.0],
    });
}

/// beam_flame_shape (`cast_wave`), under the particle-textures export.
pub const FLAME_TEXTURE: &str = "materials/particle/beams/beam_flame_shape.png";

/// ratking_standard_bearer_cast_wave.vpcf (a child of the banner's cast): 50 particles at once
/// on an even ring wave of 22 an orbit (so a little over two turns) from radius 10 thrown out
/// at 1000, drag 0.18 (C_OP_BasicMovement), 30 over control point 0 (an offset of 1 times its
/// radius, m_bProportional); living 0.5 s; radius 30 times a curve over its life (1, 0.93 at
/// 0.23, 0.17 at 0.65, 0); alpha 0.6 times one (1, 0.4 at 0.36, 0); colour m_ConstantColor
/// [190 166 139]; field 18 its number normalized times 20. C_OP_RenderRopes through them,
/// facing the camera: beam_flame_shape (U across, V field 18, m_bUseScalarForTextureCoordinate),
/// unlit (self-illum 1, diffuse 0), overbright 5, add self 1 (a gain of 10), alpha blended
/// (the vpcf sets no blend mode). Shape 20.
/// shortcut: straight between particles (tessellation 6 not drawn); noise_flame_warp's UV
/// distortion left out; the ring's first angle taken as 0.
fn cast_wave(p0: [f32; 3], age: f32, out: &mut Vec<Sprite>) {
    const RADIUS: &[Key] = &[
        [0.0, 1.0, -0.066029, -0.066029],
        [0.22512, 0.9292, -1.283402, -1.283402],
        [0.646968, 0.16968, -1.199154, -1.199154],
        [1.0, 0.0, -0.480636, -0.480636],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 1.0, -1.657383, -1.657383],
        [0.364478, 0.39592, -1.0, -1.0],
        [1.0, 0.0, -0.622984, -0.622984],
    ];
    let x = age / 0.5;
    if x >= 1.0 {
        return;
    }
    // The ring's radius: Verlet from 10 at 1000 a second, drag 0.18.
    let dt = 1.0 / 30.0;
    let (mut r, mut m) = (10.0f32, 1000.0 * dt);
    let mut left = age;
    while left > 0.0 {
        let step = left.min(dt);
        m *= 0.82f32.powf(30.0 * step) * step / dt;
        r += m;
        left -= step;
    }
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    let alpha = (0.6 * curve(ALPHA, x)).clamp(0.0, 1.0);
    let half = 30.0 * curve(RADIUS, x).max(0.0);
    let c = [190.0f32, 166.0, 139.0].map(|v| lin(v) * 10.0);
    let at = |n: f32| {
        let a = std::f32::consts::TAU * n / 22.0;
        [p0[0] + r * a.cos(), p0[1] + r * a.sin(), p0[2] + 30.0]
    };
    for n in 0..49u32 {
        let (q0, q1) = (at(n as f32), at(n as f32 + 1.0));
        // V (field 18) at this particle, over 100 in axis.w's fraction (hl 1).
        let v = n as f32 / 49.0 * 20.0;
        let h = [0, 1, 2].map(|k| 0.5 * (q1[k] - q0[k]));
        out.push(Sprite {
            pos: [0, 1, 2].map(|k| 0.5 * (q0[k] + q1[k])),
            size: half,
            colour: [c[0], c[1], c[2], 20.0 + 0.9 * alpha],
            axis: [h[0], h[1], h[2], 1.0 + v / 100.0],
        });
    }
}

/// ratking_standard_bearer_cast_dust.vpcf (a child of the banner's cast): 5 smoke puffs at once
/// and 32 a second for 1 s, in a flat ring 40..100 out from control point 0 and 10 under it,
/// thrown out at 75..120 plus velocity noise (-200 -200 75)..(200 200 150); Verlet with drag
/// 0.08 and gravity [0 0 15]; turned about control point 0's z at a rate over the collection's
/// age (-180 degrees a second easing to 0 by 2 s); living 1..2 s; radius 40..55 (biased, -0.4)
/// times a curve over its life (0.5 -> 1) times the renderer's radius scale 2; alpha 0.55..1
/// (biased, -0.51) times one over its life (as the explosion dust's); colour random [178 171
/// 163]..[190 176 153]. Drawn lit (diffuse 1, self-illum 0), smoke_soft times its gradient
/// rotated -90 degrees (white to [83 83 83], its sRGB-decoded mean 0.5), add self 0.5 (a gain
/// of 1.5), alpha blended, faded by size 0.4 -> 0.6 (shape 8).
/// shortcut: as the explosion dust's (the layers as their means, the UV distortion left out);
/// the velocity noise as uniform; the inherited velocity (0.1 of control point 0's) and the
/// position lock (0.1..0.2 s) left out (control point 0 held still).
fn cast_dust(p0: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const GROW: &[Key] = &[
        [0.0, 0.5, 2.21, 2.21],
        [0.109683, 0.7424, 1.0336, 1.0336],
        [0.445588, 0.96056, 0.289335, 0.289335],
        [1.0, 1.0, 0.071139, 0.071139],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 16.831684, 16.831684],
        [0.059412, 1.0, 2.516, 2.516],
        [0.356471, 0.89688, -1.145723, -1.145723],
        [0.734758, 0.22624, -1.393689, -1.393689],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const RATE: &[Key] = &[
        [0.0, -180.0, 196.62968, 196.62968],
        [0.251486, -130.5504, 136.19722, 136.19722],
        [1.046506, -37.46879, 74.66363, 74.66363],
        [2.0, 0.0, -5.758008, -5.758008],
    ];
    let dt = 1.0 / 30.0;
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    // Shape 8 lights rgb as (light + 0.1) * 0.53 (smoke_soft's mean); this one's gradient 0.5
    // and gain 1.5.
    let m = 0.5 * 1.5;
    for n in 0..37u32 {
        let born = if n < 5 { 0.0 } else { (n - 5) as f32 / 32.0 };
        let a = age - born;
        if a <= 0.0 {
            continue;
        }
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x632b_e5ab) ^ k.wrapping_mul(0x8547_9d1b));
        let life = 1.0 + h(1);
        if a >= life {
            continue;
        }
        let x = a / life;
        let ang = h(2) * std::f32::consts::TAU;
        let dir = [ang.cos(), ang.sin()];
        let d = 40.0 + 60.0 * h(3);
        let mut p = [d * dir[0], d * dir[1], -10.0];
        let v = 75.0 + 45.0 * h(4);
        let vel = [
            dir[0] * v - 200.0 + 400.0 * h(5),
            dir[1] * v - 200.0 + 400.0 * h(6),
            75.0 + 75.0 * h(7),
        ];
        let mut mv = vel.map(|c| c * dt);
        let (mut left, mut t) = (a, born);
        while left > 0.0 {
            let step = left.min(dt);
            let k = 0.92f32.powf(30.0 * step) * step / dt;
            mv = [0, 1, 2].map(|i| mv[i] * k + if i == 2 { step * step * 15.0 } else { 0.0 });
            p = [0, 1, 2].map(|i| p[i] + mv[i]);
            // The turn about control point 0's z moves the puff and its previous position.
            let r = curve(RATE, t + 0.5 * step).to_radians() * step;
            let (s, c) = r.sin_cos();
            p = [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
            mv = [mv[0] * c - mv[1] * s, mv[0] * s + mv[1] * c, mv[2]];
            left -= step;
            t += step;
        }
        let alpha =
            ((0.55 + 0.45 * bias(h(8), (1.0 - 0.51) / 2.0)) * curve(ALPHA, x)).clamp(0.0, 1.0);
        let radius = (40.0 + 15.0 * bias(h(9), (1.0 - 0.4) / 2.0)) * curve(GROW, x) * 2.0;
        let k = h(10);
        let tint = [[178.0f32, 190.0], [171.0, 176.0], [163.0, 153.0]]
            .map(|[lo, hi]| lin(lo + (hi - lo) * k) * m);
        out.push(Sprite {
            pos: [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]],
            size: radius,
            colour: [tint[0], tint[1], tint[2], 8.0 + 0.9 * alpha],
            axis: [0.4, 0.6, 0.0, 1.0],
        });
    }
}

/// ratking_standard_bearer_cast_spiral.vpcf (a child of the banner's cast) at collection age
/// `age`: 150 particles a second for 0.2 s, particle i (of 30) born at i / 150 and living
/// 0.7 s; on a ring wave of 10 an orbit (particle i at i / 10 of a turn), its radius a curve
/// over particle number (50 -> 5), thrown out at 150..200, no drag or gravity; lifted by
/// C_INIT_PositionWarpScalar to 150 times a curve over particle number (0 -> 1); turned about
/// control point 0's z at a rate over the collection's age (-360 degrees a second, easing to 0
/// by 1 s). Radius 20 times a curve over particle number (1 -> 0), alpha one over particle
/// number (0 -> 0.8 -> 0) times one over its life; colour a gradient over its life ([242 235
/// 225] -> [244 212 175] -> [106 91 83]); field 18 (its texture's V) i * 500 / 60; field 39
/// (the alpha reference) and 26 (the second rope's alpha) curves over its life. Drawn as two
/// ropes through its particles, upright (aligned to the particle normal, which
/// C_OP_SetVectorAttributeToVectorExpression sets to the way out from control point 0): shape
/// 13, beam_jagged_03 times noise_voronoi_tiled_alphatest's luma blended in over the
/// collection's age, through its lookup (black, white from 0.072), kept above the alpha
/// reference, V over 150 world units; and shape 14, drifter_tracer_thin_beam times overbright
/// 5 times 1 + add self 1, alpha field 26, V over 200 at scale 2 scrolling 0.5 a second.
/// shortcut: the expression's output field (taken as the normal) and the rope's own spline
/// (Catmull-Rom, 4 steps a span) not traced; the rope-2 alpha taken as field 26 times the
/// alpha over particle number; the end cap's alpha2 ramp left out.
fn cast_spiral(p0: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const RING: &[Key] = &[
        [0.0, 50.0, -0.627856, -0.627856],
        [5.791126, 46.364006, -1.055742, -1.055742],
        [19.286518, 29.638407, -1.70863, -1.70863],
        [30.0, 5.0, -2.299757, -2.299757],
    ];
    const LIFT: &[Key] = &[
        [0.0, 0.0, 0.027238, 0.027238],
        [5.932868, 0.1616, 0.027892, 0.027892],
        [18.54021, 0.51712, 0.034836, 0.034836],
        [30.0, 1.0, 0.042137, 0.042137],
    ];
    const WIDTH: &[Key] = &[
        [0.0, 1.0, 0.001418, 0.001418],
        [3.178322, 1.0, 0.0, 0.0],
        [8.475525, 1.0, 0.0, 0.0],
        [14.313272, 1.0, -0.014572, -0.014572],
        [18.87923, 0.8484, -0.059928, -0.059928],
        [25.067469, 0.35552, -0.07629, -0.07629],
        [30.0, 0.0, -0.072077, 0.0],
    ];
    const ALONG: &[Key] = &[
        [0.0, 0.0, 0.001134, 0.001134],
        [4.441566, 0.8, 0.094389, 0.094389],
        [8.475525, 0.8, 0.0, 0.0],
        [14.313272, 0.8, -0.011657, -0.011657],
        [18.87923, 0.67872, -0.047943, -0.047943],
        [25.067469, 0.284416, -0.061032, -0.061032],
        [30.0, 0.0, -0.057661, 0.0],
    ];
    const RATE: &[Key] = &[
        [0.0, -360.0, 0.0, 0.0],
        [0.265683, -360.0, 360.0, 360.0],
        [1.0, 0.0, 490.25128, 490.25128],
    ];
    const ALPHA: &[Key] = &[
        [0.0, 0.0, 15.878309, 15.878309],
        [0.062979, 1.0, 1.812755, 1.812755],
        [0.551647, 1.0, -1.062923, -1.062923],
        [0.730121, 0.29088, -2.403988, -2.403988],
        [0.967622, 0.0, -1.077814, -1.077814],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const REF: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.022955, 1.0, -0.655098, -0.655098],
        [0.280752, 0.81608, -1.474771, -1.474771],
        [0.492831, 0.30704, -1.188114, -1.188114],
        [0.967622, 0.0, -0.6054, -0.6054],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const ALPHA2: &[Key] = &[
        [0.0, 0.0, 49.30693, 49.30693],
        [0.020281, 1.0, 9.861385, 9.861385],
        [0.101406, 1.0, -2.289759, -2.289759],
        [0.312329, 0.33128, -1.780034, -1.780034],
        [0.663193, 0.0, -0.481742, -0.481742],
        [1.0, 0.0, 0.0, 0.0],
    ];
    const BLEND: &[Key] = &[
        [0.0, 0.0, 0.0, 0.0],
        [0.501626, 0.25048, 1.0, 1.0],
        [1.0, 1.0, 1.50393, 1.50393],
    ];
    // The turn (radians) the rotation has made from collection time `from` to `age`.
    let turn = |from: f32| {
        let (mut a, mut t) = (0.0f32, from);
        while t < age {
            let s = (age - t).min(1.0 / 120.0);
            a += curve(RATE, t + 0.5 * s).to_radians() * s;
            t += s;
        }
        a
    };
    let lin = |c: f32| crate::vmat::srgb_to_linear(c / 255.0);
    let stops = [
        (0.023256f32, [242.0f32, 235.0, 225.0]),
        (0.124031, [244.0, 212.0, 175.0]),
        (0.48062, [106.0, 91.0, 83.0]),
    ];
    let gradient = |x: f32| {
        let k = stops.iter().position(|s| x < s.0).unwrap_or(stops.len());
        let (a, b) = if k == 0 {
            (stops[0], stops[0])
        } else if k == stops.len() {
            (stops[k - 1], stops[k - 1])
        } else {
            (stops[k - 1], stops[k])
        };
        let w = if b.0 > a.0 {
            (x - a.0) / (b.0 - a.0)
        } else {
            0.0
        };
        [0, 1, 2].map(|c| lin(a.1[c] + (b.1[c] - a.1[c]) * w))
    };
    let blend = curve(BLEND, age).clamp(0.0, 1.0);
    // The live particles in order: position, half width, alpha, alpha reference, alpha2,
    // colour, field 18.
    let mut live = Vec::new();
    for i in 0..30u32 {
        let born = i as f32 / 150.0;
        let a = age - born;
        if !(0.0..0.7).contains(&a) {
            continue;
        }
        let n = i as f32;
        let x = a / 0.7;
        let speed = 150.0 + 50.0 * hash(seed ^ i.wrapping_mul(0x9e37_79b9));
        let r = curve(RING, n) + speed * a;
        let th = std::f32::consts::TAU * n / 10.0 + turn(born);
        let pos = [
            p0[0] + r * th.cos(),
            p0[1] + r * th.sin(),
            p0[2] + 150.0 * curve(LIFT, n),
        ];
        live.push((
            pos,
            20.0 * curve(WIDTH, n),
            (curve(ALONG, n) * curve(ALPHA, x)).clamp(0.0, 1.0),
            curve(REF, x).clamp(0.0, 0.99),
            curve(ALPHA2, x).clamp(0.0, 1.0) * curve(ALONG, n).clamp(0.0, 1.0),
            gradient(x),
            n * 500.0 / 60.0,
        ));
    }
    const STEPS: usize = 4;
    let mut second = Vec::new();
    for k in 0..live.len().saturating_sub(1) {
        let (a, b) = (&live[k], &live[k + 1]);
        let pa = live[k.saturating_sub(1)].0;
        let pb = live[(k + 2).min(live.len() - 1)].0;
        // Catmull-Rom through the particles.
        let at = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [0, 1, 2].map(|c| {
                0.5 * (2.0 * a.0[c]
                    + (b.0[c] - pa[c]) * t
                    + (2.0 * pa[c] - 5.0 * a.0[c] + 4.0 * b.0[c] - pb[c]) * t2
                    + (3.0 * a.0[c] - pa[c] - 3.0 * b.0[c] + pb[c]) * t3)
            })
        };
        for s in 0..STEPS {
            let (t0, t1) = (s as f32 / STEPS as f32, (s + 1) as f32 / STEPS as f32);
            let tm = 0.5 * (t0 + t1);
            let mix = |x: f32, y: f32| x + (y - x) * tm;
            let (q0, q1) = (at(t0), at(t1));
            let pos = [0, 1, 2].map(|c| 0.5 * (q0[c] + q1[c]));
            let half = [0, 1, 2].map(|c| 0.5 * (q1[c] - q0[c]));
            let width = mix(a.1, b.1);
            let alpha = mix(a.2, b.2);
            let reference = mix(a.3, b.3);
            let colour = [0, 1, 2].map(|c| mix(a.5[c], b.5[c]));
            let v = a.6 + (b.6 - a.6) * t0;
            // V at the step's start (hundredths), the voronoi's blend (ninths) and the alpha
            // reference (the fraction), packed into axis.w.
            let pack = |v: f32, blend: f32, reference: f32| {
                (v * 100.0).floor() * 10.0 + (blend * 9.0).round() + reference
            };
            out.push(Sprite {
                pos,
                size: width,
                colour: [colour[0], colour[1], colour[2], 13.0 + 0.9 * alpha],
                axis: [half[0], half[1], half[2], pack(v / 150.0, blend, reference)],
            });
            let v2 = (v / 200.0 - 0.5) / 2.0 + 0.5 + 0.5 * age;
            second.push(Sprite {
                pos,
                size: width,
                colour: [
                    colour[0] * 10.0,
                    colour[1] * 10.0,
                    colour[2] * 10.0,
                    14.0 + 0.9 * mix(a.4, b.4),
                ],
                axis: [half[0], half[1], half[2], pack(v2, 0.0, 0.0)],
            });
        }
    }
    // Each renderer draws the whole rope in turn.
    out.append(&mut second);
}

/// The nibble mark's icon (`nibble_mark`), under the particle-textures export.
pub const MARK_ICON: &str =
    "materials/particle/abilities/ratking/ratking_nibble_debuff_bite_icon.png";

/// ratking_nibble_debuff_mark.vpcf (a child of the nibble debuff): one particle 10 over control
/// point 2 (the head), radius 5 scaled in by a curve over the collection age, drawn twice
/// (spritecard, unlit, alpha blended): a dark disc (glow_large_medium, colour [14 13 13] *
/// overbright 2, radius * 1.5) and the bite icon (rgb its green, alpha its alpha, colour
/// [248 73 9] * overbright 3 * (1 + add self 1), radius * 0.8), its roll 3..8 scaled
/// by a 0.75 s loop -1 -> 1 -> -1; both depth biased 50.
/// shortcut: the UV distortions and the disc's noise left out.
fn nibble_mark(head: [f32; 3], age: f32, seed: u32, out: &mut Vec<Sprite>) {
    const SCALE_IN: &[Key] = &[
        [0.0, 0.01616, 5.530758, 5.530758],
        [0.138788, 0.78376, 3.782822, 3.782822],
        [0.260081, 1.0, 1.151612, 1.151612],
        [0.326559, 1.0, 0.0, 0.0],
    ];
    const SWAY: &[Key] = &[
        [0.0, -1.0, 5.331498, 5.331498],
        [0.375129, 1.0, 0.0, 0.0],
        [0.75, -1.0, -5.33517, -5.33517],
    ];
    let r = 5.0 * curve(SCALE_IN, age);
    // shortcut: 3..8 taken as degrees, as the plates' slight sway shows; the unit is not traced.
    let roll = ((3.0 + 5.0 * hash(seed ^ 0x5bd1_e995)) * curve(SWAY, age % 0.75)).to_radians();
    let pos = [head[0], head[1], head[2] + 10.0];
    let dark = [14.0f32, 13.0, 13.0].map(|c| crate::vmat::srgb_to_linear(c / 255.0) * 2.0);
    out.push(Sprite {
        pos,
        size: r * 1.5,
        colour: [dark[0], dark[1], dark[2], 10.0],
        axis: [0.0; 4],
    });
    let icon = [248.0f32, 73.0, 9.0].map(|c| crate::vmat::srgb_to_linear(c / 255.0) * 6.0);
    out.push(Sprite {
        pos,
        size: r * 0.8,
        colour: [icon[0], icon[1], icon[2], 9.0],
        axis: [roll, 0.0, 0.0, 0.0],
    });
}

/// ratking_nibble_projectile.vpcf's glow (its second renderer): one particle at control point
/// 0, radius 30 times a curve over the collection age (1 -> 0.5 by 1 s), glow04 alpha blended,
/// colour [212 133 38] * overbright 2, self-lit (self-illum 1, diffuse 0).
/// shortcut: its first renderer (noise_ethereal_tile, whose alpha is 1, radius * 1.5) shows no
/// square on the plates, why not traced, so left out; the UV distortion and depth bias -10
/// left out. The rat and its trail are children (`nibble_rat`; the trail not drawn).
fn nibble_glow(p0: [f32; 3], age: f32, out: &mut Vec<Sprite>) {
    const SHRINK: &[Key] = &[
        [0.0, 1.0, 0.0, 0.0],
        [0.085381, 1.0, -1.033517, -1.033517],
        [0.366515, 0.6212, -0.546676, -0.546676],
        [1.0, 0.5, -0.191323, -0.191323],
    ];
    let c = [212.0f32, 133.0, 38.0].map(|c| crate::vmat::srgb_to_linear(c / 255.0) * 2.0);
    out.push(Sprite {
        pos: p0,
        size: 30.0 * curve(SHRINK, age),
        colour: [c[0], c[1], c[2], 11.0],
        axis: [0.0; 4],
    });
}

/// One sprite: centre (inches), size (inches), colour (linear HDR, a = shape: 0 soft disc, 0.25 yellowflare,
/// 1 streak along `axis`, 2 ring on the ground, 3 dark ground mark, 4 glowing square card,
/// 6 an upright rope strip: half length `axis.w`, half width `size`, fading out as its
/// width on screen goes from `axis.x` to `axis.y` of the screen's height), 7 + 0.9 alpha an
/// alpha-blended rope strip along `axis.xyz` (rgb premultiplied): half length `axis.w`, half
/// width `size`, 8 + 0.9 alpha a lit smoke puff facing the camera (straight rgb, times
/// the light there; faded by size on screen from axis.x to axis.y when axis.y is set, its
/// depth feather distance in axis.z, texture at UV scale axis.w, 0 taken as 1), 17 and 18 the explosion aoe's upright added
/// rope steps (`explode_aoe`: half the step in axis.xyz, half width `size`), 16 + 0.9 alpha a water spray facing the camera
/// (`explode_spray`: as 15, water_splash_shear's frames; its frame + 100 the lit froth, `explode_froth`), 15 + 0.9 alpha a water splash facing the camera
/// (`explode_splash`: rolled by axis.x, its frame axis.w, colour unpremultiplied), 13 + 0.9 alpha and 14 + 0.9 alpha the cast
/// spiral's upright rope steps (`cast_spiral`: half the step in axis.xyz, half width `size`,
/// colour unpremultiplied, axis.w packed), 12 + 0.9 alpha a water streak along `axis.xyz`
/// (rgb premultiplied, half length the whole part of `axis.w`, half width `size`, its alpha
/// reference the fraction), 9 the nibble icon facing the camera (rolled by `axis.x`, alpha from
/// `MARK_ICON`), 10 a dark disc facing the camera (glow_large_medium's alpha), 11 a glow facing
/// the camera (glow04's alpha, alpha blended)), axis (xyz; w: a streak's half
/// length, a mark's opacity).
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

/// PF_TYPE_RANDOM_BIASED's PF_BIAS_TYPE_STANDARD (particles.dll, decompiled): Schlick's bias of
/// `x` in 0..1 with b = (parameter + 1) / 2, toward the vpcf's min (b < 0.5) or max.
fn bias(x: f32, b: f32) -> f32 {
    x / ((1.0 / b - 2.0) * (1.0 - x) + 1.0)
}

/// One ratking_minion model a Rat King effect draws (`System::rats`).
#[derive(Clone, Copy, Debug)]
pub struct Rat {
    /// Position, inches.
    pub pos: [f32; 3],
    /// Orientation, an (x, y, z, w) quaternion.
    pub rot: [f32; 4],
    pub scale: f32,
    /// Time into its clip, s.
    pub time: f32,
    /// Its clip, an index into `RAT_CLIPS`.
    pub clip: usize,
}

/// The clips the rats play: the swarm's run, the nibble projectile's leap.
pub const RAT_CLIPS: [&str; 2] = ["rat_pack_run_01", "rat_release"];

const NIBBLE_PROJECTILE: &str = "ratking_nibble_projectile.vpcf";

/// A turn of `a` radians about z as an (x, y, z, w) quaternion.
fn yaw_quat(a: f32) -> [f32; 4] {
    [0.0, 0.0, (a / 2.0).sin(), (a / 2.0).cos()]
}

/// ratking_ratswarm_debuff_models.vpcf, as particles.dll moves its particles: control point
/// 3's x (the stacks) a second (its emit rate maps that x times m_flMultFactor 1), each living 1.5..2 s; born 10..(20 -> 40 by the stacks,
/// from 1 to 5) out from control point 0 in its plane, 20..50 up, thrown out at 50..100 and up
/// at 50..200 (C_INIT_InitialVelocityNoise's z); then stepped as C_OP_BasicMovement (Verlet,
/// drag 0.1, gravity -900), turned about control point 0's z at 200 degrees a second
/// (C_OP_MovementRotateParticleAroundAxis), kept within control point 1's x of it
/// (C_OP_ConstrainDistance) and no lower than 5 over it (C_OP_PlanarConstraint); faced along
/// its move plus 180 (C_OP_OrientTo2dDirection); scale 1..2 biased low (PF_BIAS_TYPE_STANDARD,
/// -0.55) times a curve over its life (in by 0.11, out from 0.88); its clip from frame 2 at 30
/// a second.
/// shortcut: stepped at 30 a second with control point 0 held still; the turn moves the
/// rat and its previous position alike, so it adds no momentum (not traced); the
/// velocity noise taken as uniform; tint and skins left out.
fn swarm_rats(p0: [f32; 3], stacks: f32, reach: f32, age: f32, seed: u32, out: &mut Vec<Rat>) {
    const SCALE: &[Key] = &[
        [0.0, 0.0, 0.0, 0.0],
        [0.112222, 1.0, 0.0, 0.0],
        [0.876749, 1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
    ];
    let rate = stacks;
    if rate <= 0.0 {
        return;
    }
    let rmax = 20.0 + 20.0 * ((stacks - 1.0) / 4.0).clamp(0.0, 1.0);
    let first = ((age - 2.0) * rate).ceil().max(0.0) as u32;
    let last = (age * rate).floor().max(0.0) as u32;
    let dt = 1.0 / 30.0f32;
    let (sr, cr) = (200.0f32.to_radians() * dt).sin_cos();
    for n in first..=last {
        let h = |k: u32| hash(seed ^ n.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b));
        let t = age - n as f32 / rate;
        let life = 1.5 + 0.5 * h(1);
        if !(0.0..life).contains(&t) {
            continue;
        }
        let a = h(2) * std::f32::consts::TAU;
        let dir = [a.cos(), a.sin()];
        let r = 10.0 + (rmax - 10.0) * h(3);
        let v = 50.0 + 50.0 * h(4);
        let up = 50.0 + 150.0 * h(5);
        let mut p = [dir[0] * r, dir[1] * r, 20.0 + 30.0 * h(6)];
        let mut m = [dir[0] * v * dt, dir[1] * v * dt, up * dt];
        let mut left = t;
        let mut facing = m;
        while left > 0.0 {
            let step = left.min(dt);
            let k = 0.9f32.powf(30.0 * step) * step / dt;
            m = [m[0] * k, m[1] * k, m[2] * k - 900.0 * step * step];
            let before = p;
            p = [p[0] + m[0], p[1] + m[1], p[2] + m[2]];
            let f = step / dt;
            let (s, c) = (sr * f, 1.0 - (1.0 - cr) * f);
            let turn = |q: [f32; 3]| [q[0] * c - q[1] * s, q[0] * s + q[1] * c, q[2]];
            p = turn(p);
            let d = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            if d > reach && d > 0.0 {
                p = p.map(|x| x * reach / d);
            }
            p[2] = p[2].max(5.0);
            // Its own move next step: from where the turn took its last position.
            let prev = turn(before);
            m = [0, 1, 2].map(|i| p[i] - prev[i]);
            let seen = [p[0] - before[0], p[1] - before[1], 0.0];
            if seen[0].hypot(seen[1]) > 1e-3 {
                facing = seen;
            }
            left -= step;
        }
        out.push(Rat {
            pos: [p0[0] + p[0], p0[1] + p[1], p0[2] + p[2]],
            rot: yaw_quat(facing[1].atan2(facing[0]) + std::f32::consts::PI),
            scale: (1.0 + bias(h(7), 0.5 - 0.55 / 2.0)) * curve(SCALE, t / life),
            time: t + 2.0 / 30.0,
            clip: 0,
        });
    }
}

/// ratking_nibble_projectile_model.vpcf: ratking_minion at control point 0 (C_OP_PositionLock
/// with its rotation), turned as the control point is, scale 2 times a curve over the collection age (0.1 -> 1 by 0.21 s), playing rat_release at
/// m_flAnimationRate 45, looped.
/// shortcut: C_OP_RemapTransformOrientationToRotations' [0 -90 0] and the renderer's
/// m_bOrientZ taken to cancel (the control point's turn alone matches the plates; not traced);
/// the rate taken as frames a second over a 30 a second clip; skins left out.
fn nibble_rat(p0: [f32; 3], q: [f32; 4], age: f32) -> Rat {
    const SCALE_IN: &[Key] = &[
        [0.0, 0.1, 8.0304, 8.0304],
        [0.076067, 0.710848, 4.259406, 4.259406],
        [0.211297, 1.0, 0.312958, 0.312958],
        [1.0, 1.0, 0.0, 0.0],
    ];
    Rat {
        pos: p0,
        rot: q,
        scale: 2.0 * curve(SCALE_IN, age),
        time: age * 45.0 / 30.0,
        clip: 1,
    }
}

impl System {
    /// The rats of a rat swarm debuff at `t` (`swarm_rats`), while it emits, and of a nibble
    /// projectile (`nibble_rat`).
    pub fn rats(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Rat>) {
        if self.file.ends_with(NIBBLE_PROJECTILE) {
            for (start, stop) in spans(&ch.switches(doc, self.el, "emitting")) {
                // C_OP_EndCapTimedDecay 0.1 after it stops.
                if t <= start || stop.is_some_and(|s| t > s + 0.1) {
                    continue;
                }
                let (Some(p0), Some(q)) = (
                    self.point(doc, ch, 0, t),
                    self.points
                        .first()
                        .and_then(|&tr| ch.value(doc, tr, "orientation", t))
                        .filter(|q| q.len() == 4),
                ) else {
                    continue;
                };
                let q = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];
                out.push(nibble_rat(p0.map(|x| x as f32), q, (t - start) as f32));
            }
            return;
        }
        if self.kind != Kind::Swarm {
            return;
        }
        let keys = ch.switches(doc, self.el, "emitting");
        for (start, stop) in spans(&keys) {
            if t <= start || stop.is_some_and(|s| t > s) {
                continue;
            }
            let Some(p0) = self.point(doc, ch, 0, t) else {
                continue;
            };
            let stacks = self.point(doc, ch, 3, t).map_or(1.0, |c| c[0] as f32);
            let reach = self.point(doc, ch, 1, t).map_or(40.0, |c| c[0] as f32);
            let p0 = p0.map(|x| x as f32);
            swarm_rats(
                p0,
                stacks,
                reach,
                (t - start) as f32,
                self.el as u32 ^ 0x2545_f491,
                out,
            );
        }
    }

    fn point(&self, doc: &Doc, ch: &Channels, i: usize, t: f64) -> Option<[f64; 3]> {
        let tr = *self.points.get(i)?;
        let p = ch.value(doc, tr, "position", t)?;
        (p.len() == 3).then(|| [p[0], p[1], p[2]])
    }

    /// The sprites this system shows at shot time `t`.
    /// The lights this system casts at `t` (see `Light`): the banner auras' spot lights, each a
    /// child (ratking_standard_bearer_aura_light / _exploded_aura_light.vpcf):
    /// C_OP_RenderStandardLight spot, colour [240 229 209], over control point 0 pointing down
    /// (orientation pitch 90), radius times the renderer's default m_flRadiusMultiplier 8, alpha
    /// the collection age clamped to 1; [intensity, theta, phi (half angles; 60 when unset),
    /// radius, height]: the aura's [4, 10, 50, 300, 200], the exploded aura's [15, 20, 60, 250,
    /// 300].
    /// shortcut: other heroes' auras carry their own light children; read them when a shot
    /// shows one.
    pub fn lights(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Light>) {
        if self.file.ends_with("ratking_standard_bearer_explode.vpcf") {
            self.explode_light(doc, ch, t, out);
            return;
        }
        let [intensity, theta, phi, radius, height]: [f32; 5] = if self.file.ends_with(BANNER_AURA)
        {
            [4.0, 10.0, 50.0, 300.0, 200.0]
        } else if self.file.ends_with(EXPLODED_AURA) {
            [15.0, 20.0, 60.0, 250.0, 300.0]
        } else {
            return;
        };
        let keys = ch.switches(doc, self.el, "emitting");
        for (start, stop) in spans(&keys) {
            if t <= start || stop.is_some_and(|s| t > s) {
                continue;
            }
            let Some(p0) = self.point(doc, ch, 0, t) else {
                continue;
            };
            let alpha = (t - start).min(1.0) as f32;
            // sRGB bytes to linear, times intensity, alpha and the old-style attenuation's
            // quadratic 10000 (C_OP_RenderStandardLight, falloff linearity 0).
            let colour = [240.0, 229.0, 209.0]
                .map(|c: f32| crate::vmat::srgb_to_linear(c / 255.0) * intensity * alpha * 10000.0);
            let (theta, phi) = (theta.to_radians().tan(), phi.to_radians().tan());
            out.push(Light {
                pos: [p0[0] as f32, p0[1] as f32, p0[2] as f32 + height],
                range: radius * 8.0,
                colour,
                tan_phi: phi,
                dir: [0.0, 0.0, -1.0],
                inner: theta / phi,
            });
        }
    }

    /// ratking_standard_bearer_explode_light.vpcf (a child of the banner's explosion):
    /// C_OP_RenderStandardLight's default point light 100 over control point 0, colour
    /// [253 199 120], intensity 5, radius 150 times the renderer's m_flRadiusMultiplier 8,
    /// living 0.5 s, alpha faded out over its last 0.7 of it (C_OP_FadeOutSimple).
    fn explode_light(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Light>) {
        for (start, _) in spans(&ch.switches(doc, self.el, "emitting")) {
            let x = ((t - start) / 0.5) as f32;
            if !(x > 0.0 && x < 1.0) {
                continue;
            }
            let Some(p0) = self.point(doc, ch, 0, t) else {
                continue;
            };
            let alpha = ((1.0 - x) / 0.7).min(1.0);
            // As the auras' lights: sRGB to linear, times the attenuation's quadratic 10000.
            let colour = [253.0, 199.0, 120.0]
                .map(|c: f32| crate::vmat::srgb_to_linear(c / 255.0) * 5.0 * alpha * 10000.0);
            out.push(Light {
                pos: [p0[0] as f32, p0[1] as f32, p0[2] as f32 + 100.0],
                range: 150.0 * 8.0,
                colour,
                tan_phi: 0.0,
                dir: [0.0, 0.0, -1.0],
                inner: 0.0,
            });
        }
    }

    /// The ground decals this system projects at `t` (see `Decal`): the banner aura's two
    /// C_OP_RenderProjected particles at control point 0, radius control point 2's x
    /// (projected_decals.vfx, world only): its own, ratking_standard_bearer_caster_ground_
    /// projected_dark (colour black, alpha2 a 2 s loop 0.9 -> 1 -> 0.9), then its child
    /// ..._aura_ground_light_projected (radius * 1.04, colour [227 214 198] times a gradient
    /// from [188 174 146] at 0.23 to white at 1 over a 3 s loop 0 -> 1 -> 0 peaking at 1.448 s,
    /// alpha2 0.5 -> 1 -> 0.5); both fade in over 0.2 s.
    /// shortcut: the loops' curves taken as straight lines between their keys, the gradient
    /// blended in sRGB bytes.
    ///
    /// ratking_standard_bearer_exploded_aura: its ooze (ratking_standard_bearer_exploded_ground_
    /// projected, kind 2), radius control point 2's x * 1.35, colour white (C_INIT_RandomColor's
    /// defaults), alpha 0 -> 1 over 0.0163 s.
    /// shortcut: unturned. Its rotation (a looped 8 s curve, 0 -> 1 radian, as yaw) would have
    /// it 57 degrees round at the banner plate (7.7 s in), where SFM shows it unturned (grid
    /// 0.429 turned, 0.397 not); find the curve's real input before turning it.
    pub fn decals(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Decal>) {
        if self.file.ends_with(ANTICIPATION) {
            // One projected particle at CP0 + (0, 0, 50), with a two-second lifetime.
            const RADIUS: &[Key] = &[
                [0.0, 0.0, 20.544554, 20.544554],
                [0.048675, 1.0, 1.146673, 1.146673],
                [0.872088, 1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0, 0.0],
            ];
            let stops = [
                (0.0, [238.0, 222.0, 184.0]),
                (0.348837, [241.0, 132.0, 9.0]),
                (0.935401, [41.0, 19.0, 7.0]),
            ];
            for (start, _) in spans(&ch.switches(doc, self.el, "emitting")) {
                let age = (t - start) as f32;
                if age <= 0.0 || age >= 2.0 { continue; }
                let Some(origin) = self.point(doc, ch, 0, start) else { continue };
                let mut centre = origin.map(|x| x as f32);
                centre[2] += 50.0;
                let x = age / 2.0;
                let i = usize::from(x >= stops[1].0);
                let (a, lo) = stops[i];
                let (b, hi) = stops[i + 1];
                let w = ((x - a) / (b - a)).clamp(0.0, 1.0);
                let colour = std::array::from_fn(|j| crate::vmat::srgb_to_linear((lo[j] + (hi[j] - lo[j]) * w) / 255.0));
                out.push(Decal {
                    centre,
                    // PF_TYPE_LITERAL returns 50 directly despite the serialized MULT mapping.
                    radius: 50.0 * curve(RADIUS, x),
                    colour,
                    age,
                    opacity: 1.0,
                    // shortcut: authored random roll sampled with the renderer's seeded hash.
                    yaw: hash(self.seed) * std::f32::consts::TAU,
                    tex: 5,
                });
            }
            return;
        }
        let parent = self.file.ends_with(GRENADE);
        let dark = parent || self.file.ends_with(CRATER);
        let bright = parent || self.file.ends_with(GROUND_FLASH);
        if dark || bright {
            for (start, _) in spans(&ch.switches(doc, self.el, "emitting")) {
                let age = (t - start) as f32;
                if age <= 0.0 || age >= 2.0 {
                    continue;
                }
                let Some(centre) = self.point(doc, ch, 0, start) else {
                    continue;
                };
                let radius = self.point(doc, ch, 1, start).map_or(0.0, |r| r[0] as f32);
                if radius <= 0.0 {
                    continue;
                }
                let centre = centre.map(|v| v as f32);
                // shortcut: deterministic roll in the authored range; SFM's RNG is untraced.
                let yaw = hash(self.seed ^ start.to_bits() as u32) * std::f32::consts::TAU;
                if dark {
                    out.push(Decal {
                        centre,
                        radius: radius * 1.1,
                        colour: [crate::vmat::srgb_to_linear(18.0 / 255.0); 3],
                        opacity: (2.0 - age).min(1.0),
                        yaw,
                        age,
                        tex: 3,
                    });
                }
                if bright && age < 1.0 {
                    let (opacity, colour) = grenade_ground_flash(age);
                    out.push(Decal {
                        centre,
                        radius: radius * 1.04,
                        colour,
                        opacity,
                        yaw,
                        age,
                        tex: 4,
                    });
                }
            }
            return;
        }
        if self.file.ends_with(EXPLODED_AURA) {
            for (start, stop) in spans(&ch.switches(doc, self.el, "emitting")) {
                if t <= start || stop.is_some_and(|s| t > s) {
                    continue;
                }
                let (Some(p0), Some(r)) = (self.point(doc, ch, 0, t), self.point(doc, ch, 2, t))
                else {
                    continue;
                };
                let age = (t - start) as f32;
                out.push(Decal {
                    centre: p0.map(|x| x as f32),
                    radius: r[0] as f32 * 1.35,
                    colour: [1.0; 3],
                    opacity: (age / 0.0163).min(1.0),
                    yaw: 0.0,
                    age,
                    tex: 2,
                });
            }
            return;
        }
        if !self.file.ends_with(BANNER_AURA) {
            return;
        }
        let keys = ch.switches(doc, self.el, "emitting");
        for (start, stop) in spans(&keys) {
            if t <= start || stop.is_some_and(|s| t > s) {
                continue;
            }
            let (Some(p0), Some(r)) = (self.point(doc, ch, 0, t), self.point(doc, ch, 2, t)) else {
                continue;
            };
            let age = (t - start) as f32;
            let fade = (age / 0.2).min(1.0);
            // A loop of `period` seconds rising 0 -> 1 until `peak`, then back to 0.
            let tri = |period: f32, peak: f32| {
                let x = age % period;
                if x < peak {
                    x / peak
                } else {
                    (period - x) / (period - peak)
                }
            };
            let pulse = tri(2.0, 1.0036);
            let k = ((tri(3.0, 1.448) - 0.23) / 0.77).clamp(0.0, 1.0);
            let colour =
                [[227.0, 188.0], [214.0, 174.0], [198.0, 146.0]].map(|[c, g0]: [f32; 2]| {
                    crate::vmat::srgb_to_linear(c * (g0 + (255.0 - g0) * k) / 65025.0)
                });
            let centre = p0.map(|x| x as f32);
            let radius = r[0] as f32;
            out.push(Decal {
                centre,
                radius,
                colour: [0.0; 3],
                opacity: fade * (0.9 + 0.1 * pulse),
                yaw: 0.0,
                age,
                tex: 0,
            });
            out.push(Decal {
                centre,
                radius: radius * 1.04,
                colour,
                opacity: fade * (0.5 + 0.5 * pulse),
                yaw: 0.0,
                age,
                tex: 1,
            });
        }
    }

    pub fn has_scrap(&self) -> bool {
        self.file.ends_with(GRENADE) || self.file.ends_with("ratking_scrap_grenade_explode_model.vpcf")
    }

    /// ratking_ratshield_end_model: CP2.x selects the body group, CP1 launches it
    /// along its local Z, and CP0 orients the additional noise velocity.
    pub fn broken_shields(
        &self,
        doc: &Doc,
        ch: &Channels,
        t: f64,
        mut emit: impl FnMut(u8, Scrap),
    ) {
        for (start, _) in spans(&ch.switches(doc, self.el, "emitting")) {
            let age = (t - start) as f32;
            if !(0.0 < age && age < 1.0) {
                continue;
            }
            let Some(origin) = self.point(doc, ch, 1, start) else {
                continue;
            };
            let group = self.point(doc, ch, 2, start).map_or(0, |v| v[0] as i32);
            if !(0..7).contains(&group) {
                continue;
            }
            let orientation = |cp| {
                ch.value(doc, self.points[cp], "orientation", start)
                    .and_then(|v| v.try_into().ok())
                    .unwrap_or([0.0, 0.0, 0.0, 1.0])
            };
            let q = orientation(1);
            // The model is child slot 2. Its one-particle capacity sets the
            // initial random counter to three, with local speed Z six draws later.
            let seed = self.seed.wrapping_add(3 * 129) & 4095;
            let sample = |index: u32| {
                // 4096 little-endian floats from Source 2, also published in VRF RandomFloats.List.
                let table: &[u8; 4096 * 4] = include_bytes!("particle_random.f32le");
                let i = ((index & 4095) * 4) as usize;
                f32::from_le_bytes(table[i..i + 4].try_into().unwrap())
            };
            let launch =
                crate::bake::rotate(q, [0.0, 0.0, 100.0 + 100.0 * f64::from(sample(seed + 9))]);
            let nz = velocity_noise(origin.map(|v| v as f32), 4.0, 0.0)[2];
            let noise =
                crate::bake::rotate(orientation(0), [0.0, 0.0, f64::from(200.0 + 200.0 * nz)]);
            let velocity = [0, 1, 2].map(|i| (launch[i] + noise[i]) as f32);
            let Some((pos, _)) =
                thrown(origin.map(|v| v as f32), velocity, age, 0.95, -1000.0, None)
            else {
                continue;
            };
            let [x, y, z, w] = q;
            let roll = (2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y)) as f32;
            let pitch = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0).asin() as f32;
            let yaw = (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z)) as f32;
            // The normal is +Z and OrientZ maps model X to +Y. Local rotation is 90 degrees of roll.
            let yaw_rate = 1.0 + 7.0 * sample(seed * 2 + 34);
            let roll_rate = -2.0 + 4.0 * sample(seed * 2 + 51);
            emit(
                group as u8,
                Scrap {
                    pos,
                    scale: 1.0,
                    angles: [
                        90.0 + (roll + roll_rate * age).to_degrees(),
                        90.0 + (yaw + yaw_rate * age).to_degrees(),
                        pitch.to_degrees(),
                    ],
                },
            );
        }
    }

    pub fn scrap_models(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Scrap>) {
        for (start, _) in spans(&ch.switches(doc, self.el, "emitting")) {
            let age = t - start;
            if age <= 0.0 || age >= 1.2 { continue; }
            if let Some(origin) = self.point(doc, ch, 0, t) {
                grenade_scrap(origin.map(|v| v as f32), age as f32, self.seed ^ 0x1b87_3593, |s| out.push(s));
            }
        }
    }

    pub fn sprites(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Sprite>) {
        self.draw_sprites(doc, ch, t, out, true);
    }

    pub fn draw_sprites(&self, doc: &Doc, ch: &Channels, t: f64, out: &mut Vec<Sprite>, scrap_cards: bool) {
        let keys = ch.switches(doc, self.el, "emitting");
        let c = colour(&self.file);
        for (start, stop) in spans(&keys) {
            // Particles show from the frame after they are emitted (SFM plates).
            if t <= start {
                continue;
            }
            let age = t - start;
            let Some(p0) = self.point(doc, ch, 0, t) else {
                continue;
            };
            let f = |v: [f64; 3]| v.map(|x| x as f32);
            match self.kind {
                Kind::ShieldEnd => {
                    if let Some(cp) = self.point(doc, ch, 1, t) {
                        shield_break(f(cp), age as f32, self.seed, out);
                        shield_break_core(f(cp), age as f32, self.seed, out);
                    }
                    if age < 0.75 && let Some(cp) = self.point(doc, ch, 1, start) {
                        let orientation = ch.value(doc, self.points[1], "orientation", start)
                            .and_then(|q| q.try_into().ok()).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                        shield_break_sparks(f(cp), orientation, age as f32, self.seed.wrapping_add(129), out);
                    }
                }
                Kind::ShieldStart => {
                    if stop.is_some_and(|s| t > s) { continue; }
                    if let Some(cp) = self.point(doc, ch, 1, t) {
                        let orientation_at = |elapsed: f32| {
                            ch.value(doc, self.points[1], "orientation", start + f64::from(elapsed))
                                .and_then(|q| q.try_into().ok()).unwrap_or([0.0, 0.0, 0.0, 1.0])
                        };
                        shield_start_rays(f(cp), orientation_at, age as f32, self.seed, out);
                    }
                }
                Kind::Aura => {
                    if stop.is_some_and(|s| t > s) {
                        continue;
                    }
                    // Grows in over a third of a second.
                    let k = (age / 0.33).min(1.0) as f32;
                    // Out to control point 1's x when the game sets it.
                    let radius = self
                        .point(doc, ch, 1, t)
                        .map_or(360.0, |r| if r[0] > 0.0 { r[0] } else { 360.0 });
                    // shortcut: the Rat King banner's sewage puddle and light shaft for every
                    // aura; give other heroes' auras their own looks when a shot needs them.
                    // The banner's auras' puddles are ground decals (`decals`).
                    if !self.file.ends_with(BANNER_AURA) && !self.file.ends_with(EXPLODED_AURA) {
                        out.push(Sprite {
                            pos: f(p0),
                            size: (radius * k as f64) as f32,
                            colour: [0.15, 0.13, 0.05, 5.0],
                            axis: [0.0, 0.0, 0.0, 0.65],
                        });
                    }
                    if self.file.ends_with(BANNER_AURA) {
                        BEAM.strips(f(p0), age as f32, [1.0; 3], out);
                    } else if self.file.ends_with(EXPLODED_AURA) {
                        RAYS.strips(f(p0), age as f32, [1.0; 3], out);
                    } else {
                        let beam = 900.0;
                        out.push(Sprite {
                            pos: f([p0[0], p0[1], p0[2] + beam]),
                            size: 45.0,
                            colour: [0.3 * k, 0.26 * k, 0.2 * k, 1.0],
                            axis: [0.0, 0.0, 1.0, beam as f32],
                        });
                    }
                }
                Kind::Cast => {
                    cast_wave(f(p0), age as f32, out);
                    cast_column(f(p0), age as f32, out);
                    cast_spiral(f(p0), age as f32, self.el as u32, out);
                    cast_dust(f(p0), age as f32, self.el as u32, out);
                }
                Kind::Swarm => {
                    if stop.is_some_and(|s| t > s) {
                        continue;
                    }
                    let stacks = self.point(doc, ch, 3, t).map_or(1.0, |c| c[0] as f32);
                    swarm_ring(f(p0), stacks, age as f32, out);
                    swarm_dust(f(p0), stacks, age as f32, self.el as u32, out);
                }
                Kind::Nibble => {
                    if stop.is_some_and(|s| t > s) {
                        continue;
                    }
                    if let Some(head) = self.point(doc, ch, 2, t) {
                        nibble_mark(f(head), age as f32, self.el as u32, out);
                    }
                }
                Kind::Projectile => {
                    if stop.is_some_and(|s| t > s) {
                        continue;
                    }
                    if self.file.ends_with(NIBBLE_PROJECTILE) {
                        nibble_glow(f(p0), age as f32, out);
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
                    // The weapon tracers (ratking_tracer, kelvin_bullet_tracer, haze_tracer)
                    // lock their particles to control point 0 (C_OP_PositionLock) and draw their
                    // trails as ropes through the points it leaves behind (ratking_tracer_trail:
                    // 20 a second living 0.2 times 0.6, radius 5..7 times the parent's 0.75..1.5
                    // shrinking to 0 over its life; added, overbright 4, its texture a gradient
                    // across, black, white over 0.44..0.51, black, mean 0.35): the game flies the
                    // point from muzzle to target. Held still, nothing shows but the muzzle's
                    // bits; there is no muzzle-to-target beam.
                    // shortcut: kelvin's and haze's trails drawn as ratking's in their hero's
                    // colour; the muzzle bits (ratking's 35..45 glow streak from 0.04 s, kelvin's
                    // glow and ice model, haze's teardrop) and the trail smoke left out.
                    let life = 0.12;
                    let n = 8;
                    let at = |j: usize| {
                        let tj = (t - life * j as f64 / n as f64).max(start);
                        self.point(doc, ch, 0, tj).map(f)
                    };
                    let (Some(mut a), true) = (at(0), stop.is_none_or(|e| t <= e + life)) else {
                        continue;
                    };
                    // Shape 1's profile across averages 0.5.
                    let k = 4.0 * 0.35 / 0.5;
                    for j in 1..=n {
                        let Some(b) = at(j) else { break };
                        let d = [0, 1, 2].map(|i| a[i] - b[i]);
                        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                        if len > 1e-3 {
                            let w = 6.0 * (1.0 - (j as f32 - 0.5) / n as f32);
                            trail(a, d, len, 0.0, w, [c[0] * k, c[1] * k, c[2] * k], 1.0, out);
                        }
                        a = b;
                    }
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
                    if self.file.ends_with("ratking_standard_bearer_explode.vpcf") {
                        let size = self.point(doc, ch, 1, t).map_or(300.0, |c| c[0] as f32);
                        explode_dust(f(p0), size, age as f32, self.el as u32, out);
                        explode_beam(f(p0), age as f32, out);
                        // The collection adds 129 per child before creating it.
                        // streak_water is the ninth child and has no children itself.
                        let streak_seed = if self.seed == 0 {
                            // A zero input asks the engine for a fresh seed. Keep repeated exports stable.
                            self.el as u32
                        } else {
                            self.seed.wrapping_add(9 * 129)
                        };
                        explode_streaks(f(p0), size, age as f32, streak_seed, out);
                        explode_splash(f(p0), size, age as f32, self.el as u32, out);
                        explode_spray(f(p0), age as f32, self.el as u32, out);
                        explode_froth(f(p0), age as f32, self.el as u32 ^ 0x68e3_1da4, out);
                        explode_water_column(f(p0), age as f32, out);
                        explode_aoe(f(p0), size, age as f32, out);
                        continue;
                    }
                    let name = self.file.rsplit('/').next().unwrap_or("");
                    // The scrap grenade's explosion: its parent spawns the children, each also
                    // placed alone.
                    let whole = name == "ratking_scrap_grenade_explode.vpcf";
                    let part = |p: &str| whole || name == format!("ratking_scrap_grenade_explode_{p}.vpcf");
                    if whole || name.starts_with("ratking_scrap_grenade_explode_") {
                        let (p, a, s) = (f(p0), age as f32, self.seed);
                        if part("sparks") {
                            grenade_sparks(p, a, s, out);
                        }
                        if part("burst") {
                            grenade_burst(p, a, s ^ 0x5bd1_e995, out);
                        }
                        if scrap_cards && part("model") {
                            let tint = [255.0, 171.0, 118.0].map(|c| crate::vmat::srgb_to_linear(c / 255.0));
                            grenade_scrap(p, a, s ^ 0x1b87_3593, |piece| out.push(Sprite {
                                pos: piece.pos,
                                size: 9.0 * piece.scale,
                                colour: [tint[0], tint[1], tint[2], 4.0],
                                axis: [0.0; 4],
                            }));
                        }
                        // The parent still approximates its own shards and sphere with the flash below.
                        if !whole { continue; }
                    }
                    // Scrap cards hang in the air about twice as long as the sparks.
                    let life = lifetime(self.kind) * if name.contains("model") { 2.0 } else { 1.0 };
                    if age > life {
                        continue;
                    }
                    let k = (1.0 - age / life) as f32;
                    // (flash size and seconds, pieces, speed range, piece size, streak length per
                    // unit of speed (0: a round chunk), brightness, toward white)
                    let (flash, pieces, speed, size, streak, bright, white) =
                        if self.kind == Kind::Impact {
                            ((8.0, 0.05), 8, (60.0, 200.0), 0.8, 0.012, 10.0, 0.3)
                        } else if name.contains("sparks") {
                            ((0.0, 0.0), 24, (200.0, 500.0), 0.5, 0.015, 12.0, 0.15)
                        } else if name.contains("model") {
                            // Scrap: glowing square cards (streak -1).
                            ((0.0, 0.0), 20, (150.0, 380.0), 9.0, -1.0, 10.0, 0.2)
                        } else {
                            ((80.0, 0.15), 16, (200.0, 450.0), 1.5, 0.015, 14.0, 0.3)
                        };
                    let tone = |b: f32| {
                        std::array::from_fn::<f32, 3, _>(|j| (c[j] + (1.0 - c[j]) * white) * b)
                    };
                    if age < flash.1 {
                        let fk = (1.0 - age / flash.1) as f32;
                        let [r, g, b] = tone(6.0 * fk);
                        out.push(Sprite {
                            pos: f(p0),
                            size: flash.0,
                            colour: [r, g, b, 0.0],
                            axis: [0.0; 4],
                        });
                    }
                    // Pieces thrown out and up, falling, streaked along their way.
                    let [r, g, b] = tone(bright * k);
                    for i in 0..pieces {
                        let rnd = |j: u32| {
                            hash(self.seed.wrapping_mul(97).wrapping_add(i * 7 + j)) as f64
                        };
                        let yaw = rnd(0) * std::f64::consts::TAU;
                        // Scrap cards go mostly up.
                        let up = if streak < 0.0 {
                            0.55 + 0.45 * rnd(1)
                        } else {
                            0.2 + 0.8 * rnd(1)
                        };
                        let sp = speed.0 + (speed.1 - speed.0) * rnd(2);
                        let side = (1.0 - up * up).sqrt();
                        let v = [
                            yaw.cos() * side * sp,
                            yaw.sin() * side * sp,
                            up * sp - 386.0 * age,
                        ];
                        let pos = [
                            p0[0] + yaw.cos() * side * sp * age,
                            p0[1] + yaw.sin() * side * sp * age,
                            p0[2] + up * sp * age - 193.0 * age * age,
                        ];
                        let vl = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-6);
                        out.push(Sprite {
                            pos: f(pos),
                            size: size as f32,
                            colour: [
                                r,
                                g,
                                b,
                                if streak > 0.0 {
                                    1.0
                                } else if streak < 0.0 {
                                    4.0
                                } else {
                                    0.0
                                },
                            ],
                            axis: [
                                (v[0] / vl) as f32,
                                (v[1] / vl) as f32,
                                (v[2] / vl) as f32,
                                (vl * f64::max(streak, 0.0)) as f32,
                            ],
                        });
                    }
                }
                Kind::Ring => {
                    if self.file.ends_with(GROUND_FLASH) || self.file.ends_with(ANTICIPATION) { continue; }
                    let life = lifetime(Kind::Ring);
                    if age > life {
                        continue;
                    }
                    let k = (1.0 - age / life) as f32;
                    // Out to the radius the game puts in control point 1's x (150 by default).
                    let radius = self
                        .point(doc, ch, 1, t)
                        .map_or(150.0, |r| if r[0] > 0.0 { r[0] } else { 150.0 });
                    out.push(Sprite {
                        pos: f(p0),
                        size: (radius * (0.3 + 0.7 * (age / life).sqrt())) as f32,
                        colour: [c[0] * 0.4 * k, c[1] * 0.4 * k, c[2] * 0.4 * k, 2.0],
                        axis: [0.0; 4],
                    });
                }
                Kind::Scorch => {
                    if self.file.ends_with(CRATER) {
                        continue;
                    }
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
    fn particle_noise_matches_the_simd_lanes() {
        // Samples from the game's noise kernel, remapped from [-1, 1] to [0, 1].
        for (point, expected) in [
            ([0., 0., 0.], 0.05923551),
            ([0.5, 0.25, 0.125], 0.25315315),
            ([-1.25, 4.75, -2.5], 0.18048561),
            ([8., 2., -7.], 0.20260930),
        ] {
            assert!((particle_noise(point) - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn curve_hits_keys_and_holds_ends() {
        let k = RAYS.along_alpha;
        assert_eq!(curve(k, -1.0), 0.0);
        assert_eq!(curve(k, 2.0), 0.0);
        assert!((curve(k, 0.056848) - 1.0).abs() < 1e-5);
        assert!((curve(k, 0.288571) - 0.82416).abs() < 1e-5);
        let m = curve(k, 0.5);
        assert!(m < 0.82416 && m > 0.16968, "{m}");
    }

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
            k("particles/abilities/ratking/ratking_standard_bearer_aura.vpcf"),
            Some(Kind::Aura)
        );
        assert_eq!(
            k("particles/abilities/ratking/ratking_standard_bearer_aura_buff.vpcf"),
            None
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
