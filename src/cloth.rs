//! Pose-space projection of Source 2 cloth rods and animation tethers.
//! The optional sidecar is extracted from a model's PHYS block by tools/export_cloth.py.
//! This reconstructs the distance-constrained pose, omitting time integration and collisions.
use serde::Deserialize;
use std::io::ErrorKind;
use std::path::Path;

type Vec3 = [f64; 3];
type Axes = [Vec3; 3];

#[derive(Deserialize)]
struct Node {
    joint: String,
    rest: Vec3,
}

#[derive(Deserialize)]
struct Rod {
    ends: [usize; 2],
    limits: [f64; 2],
    weight: f64,
    relaxation: f64,
}

#[derive(Deserialize)]
struct Anchor {
    node: usize,
    radius: f64,
    relaxation: f64,
}

#[derive(Deserialize)]
struct Output {
    joint: String,
    anchor: usize,
    axes: [usize; 4],
}

#[derive(Deserialize)]
struct Data {
    nodes: Vec<Node>,
    rods: Vec<Rod>,
    anchors: Vec<Anchor>,
    outputs: Vec<Output>,
}

pub(crate) struct Cloth {
    rest: Vec<Vec3>,
    joints: Vec<usize>,
    rods: Vec<Rod>,
    anchors: Vec<Anchor>,
    outputs: Vec<(usize, Output, Axes)>,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: Vec3) -> Option<Vec3> {
    let length = dot(v, v).sqrt();
    (length > 1e-9).then(|| v.map(|c| c / length))
}

fn basis(p: &[Vec3], [a, b, c, d]: [usize; 4]) -> Option<Axes> {
    let x = unit(sub(p[b], p[a]))?;
    let z = unit(cross(x, sub(p[d], p[c])))?;
    Some([x, cross(z, x), z])
}

impl Cloth {
    pub(crate) fn load(glb: &Path, names: &[String]) -> Result<Option<Self>, String> {
        let path = glb.with_extension("cloth.json");
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let d: Data =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let n = d.nodes.len();
        let valid_factor = |x: f64| (0.0..=1.0).contains(&x);
        if d.rods.iter().any(|r| {
            r.ends.iter().any(|&i| i >= n)
                || r.limits[0] < 0.0
                || r.limits[0] > r.limits[1]
                || !valid_factor(r.weight)
                || !valid_factor(r.relaxation)
        }) || d
            .anchors
            .iter()
            .any(|a| a.node >= n || a.radius < 0.0 || !valid_factor(a.relaxation))
            || d.outputs
                .iter()
                .any(|o| o.anchor >= n || o.axes.iter().any(|&i| i >= n))
        {
            return Err(format!("{}: invalid cloth constraint", path.display()));
        }
        let joint = |name: &str| {
            names
                .iter()
                .position(|n| n == name)
                .ok_or_else(|| format!("{}: missing joint {name}", path.display()))
        };
        let rest: Vec<_> = d.nodes.iter().map(|node| node.rest).collect();
        let joints = d
            .nodes
            .iter()
            .map(|node| joint(&node.joint))
            .collect::<Result<_, _>>()?;
        let mut outputs = Vec::new();
        for out in d.outputs {
            let axes = basis(&rest, out.axes).ok_or_else(|| {
                format!(
                    "{}: degenerate rest basis for {}",
                    path.display(),
                    out.joint
                )
            })?;
            outputs.push((joint(&out.joint)?, out, axes));
        }
        Ok(Some(Self {
            rest,
            joints,
            rods: d.rods,
            anchors: d.anchors,
            outputs,
        }))
    }

    /// Skin matrices use column-major model-space inches. Start every evaluation from
    /// the keyed pose so that a direct frame seek gives the same result as a sequence.
    pub(crate) fn project(&self, palette: &mut [f32]) {
        let goal: Vec<Vec3> = self
            .rest
            .iter()
            .zip(&self.joints)
            .map(|(p, &j)| {
                let m = &palette[16 * j..];
                std::array::from_fn(|i| {
                    f64::from(m[12 + i])
                        + (0..3).map(|k| f64::from(m[4 * k + i]) * p[k]).sum::<f64>()
                })
            })
            .collect();
        let mut pos = goal.clone();
        // Bound the positional solve for inconsistent animated endpoints.
        for _ in 0..128 {
            for r in &self.rods {
                let [a, b] = r.ends;
                let delta = sub(pos[b], pos[a]);
                let len = dot(delta, delta).sqrt();
                if len < 1e-9 {
                    continue;
                }
                let fraction = r.relaxation * (len - len.clamp(r.limits[0], r.limits[1])) / len;
                for (i, v) in delta.into_iter().enumerate() {
                    pos[a][i] += v * fraction * r.weight;
                    pos[b][i] -= v * fraction * (1.0 - r.weight);
                }
            }
            for a in &self.anchors {
                let delta = sub(pos[a.node], goal[a.node]);
                let len = dot(delta, delta).sqrt();
                if len > a.radius {
                    let factor = a.relaxation * (len - a.radius) / len;
                    for (i, v) in delta.into_iter().enumerate() {
                        pos[a.node][i] -= factor * v;
                    }
                }
            }
        }
        for (j, o, rest_axes) in &self.outputs {
            let Some(axes) = basis(&pos, o.axes) else {
                continue;
            };
            let m = &mut palette[16 * j..16 * j + 16];
            for i in 0..3 {
                let row: Vec3 =
                    std::array::from_fn(|k| (0..3).map(|a| axes[a][i] * rest_axes[a][k]).sum());
                for k in 0..3 {
                    m[4 * k + i] = row[k] as f32;
                }
                m[12 + i] = (pos[o.anchor][i] - dot(row, self.rest[o.anchor])) as f32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stretched_rod_reconstructs_the_skin_matrix_in_world_space() {
        let rest = vec![[2., 0., 0.], [3., 0., 0.], [2., 1., 0.]];
        let output = Output {
            joint: "cloak".into(),
            axes: [0, 1, 0, 2],
            anchor: 1,
        };
        let rest_axes = basis(&rest, output.axes).unwrap();
        let cloth = Cloth {
            rest,
            joints: vec![0, 1, 0],
            rods: vec![Rod {
                ends: [0, 1],
                limits: [1., 1.],
                weight: 0.,
                relaxation: 1.,
            }],
            anchors: vec![],
            outputs: vec![(1, output, rest_axes)],
        };
        let rigid = [
            0., 1., 0., 0., -1., 0., 0., 0., 0., 0., 1., 0., 5., 7., 9., 1.,
        ];
        let mut matrices = rigid.repeat(2);
        matrices[16 + 13] += 4.;
        cloth.project(&mut matrices);
        assert_eq!(matrices, rigid.repeat(2));
    }
}
