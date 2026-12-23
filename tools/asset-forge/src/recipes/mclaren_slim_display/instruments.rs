//! Stationary ring, rotating lacquer pointer and the relief car behind the glass.
//! The coordinates match the 250 px Sport dial. One frame is one 4K pixel per unit.
use super::{mat, metal, stage, Level, Mesh, Outline, Part, Piece};

fn arc_angles(r: f32, a0: f32, a1: f32) -> Vec<f32> {
    let n = (((a1 - a0).abs() * 12.0).ceil() as usize).max(2);
    let step = (a1 - a0) / n as f32;
    let d = (0.08_f32 / r.max(1.0)).to_degrees().min(step.abs() * 0.25) * step.signum();
    let mut v = Vec::with_capacity(n + 3);
    v.push(a0);
    v.push(a0 + d);
    for i in 1..n {
        v.push(a0 + step * i as f32);
    }
    v.push(a1 - d);
    v.push(a1);
    v
}

/// A band round the ring's centre (the origin) from `a0` to `a1` hero degrees: the cross
/// section `profile` (offset from the inside, height) swept along the arc,
/// its bottom closed and its ends capped square, as one closed smooth mesh in absolute local px.
/// Built round (0, 0), so a part at the ring's centre has its object origin there and a spun
/// finish's radius, angle and tangent are the ring's. Faces wind outward in Blender's y-up.
fn arc_band(r_in: f32, a0: f32, a1: f32, profile: &[[f32; 2]]) -> Mesh {
    let angles = arc_angles(r_in, a0, a1);
    let m = profile.len();
    let mut verts = Vec::with_capacity(angles.len() * m);
    for &a in &angles {
        let (s, c) = a.to_radians().sin_cos();
        for p in profile {
            let r = r_in + p[0];
            verts.push([r * c, r * s, p[1]]);
        }
    }
    let v = |j: usize, i: usize| (j * m + i % m.max(1)) as u32;
    let mut faces: Vec<Vec<u32>> = Vec::with_capacity(angles.len() * m + 2);
    for j in 0..angles.len().saturating_sub(1) {
        for i in 0..m {
            faces.push(vec![v(j, i), v(j + 1, i), v(j + 1, i + 1), v(j, i + 1)]);
        }
    }
    let last = angles.len().saturating_sub(1);
    faces.push((0..m).map(|i| v(0, i)).collect());
    faces.push((0..m).rev().map(|i| v(last, i)).collect());
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// Both sizes share the turned profile. The compact omits the car and
/// lowers the centre by 2 px. All static hardware meets the one backplate.
pub(super) fn fit(scene: &mut super::Scene, floor: f32, compact: bool) {
    let (scale, cy, foot) = if compact {
        (252. / 250., 2., 1.03)
    } else {
        (1., 0., 1.012)
    };
    // This is a single cut with a raised edge at both sides of the light well.
    // The rim turns away from the eye on the outer 1.7 px. The live band and
    // variable scale sit between the two shoulders. No baked redline.
    let shape = [
        [0., 0.],
        [0., 2.8],
        [0.2, 3.8],
        [0.7, 4.25],
        [1.35, 4.42],
        [2., 4.22],
        [2.45, 3.7],
        [2.75, 2.9],
        [3., 1.65],
        [3.6, 1.5],
        [29.8, 1.5],
        [30.5, 1.6],
        [31., 2.2],
        [31.3, 3.4],
        [31.8, 4.1],
        [32., 4.7],
        [32.9, 5.2],
        [33.3, 5.34],
        [34., 5.15],
        [35., 5.0],
        [36., 5.02],
        [36.6, 5.2],
        [37.6, 5.65],
        [38.3, 5.86],
        [38.8, 5.7],
        [39.45, 5.22],
        [39.9, 4.6],
        [40.1, 3.9],
        [40.1, 0.],
    ];
    let mut m = arc_band(211., 90., 360., &shape);
    for vertex in &mut m.verts {
        vertex[0] *= scale;
        vertex[1] *= scale;
    }
    for (i, material) in m.mats.iter_mut().enumerate() {
        *material = match i % shape.len() {
            1..=5 | 13..=16 | 22..=25 => 1,
            8..=10 => 2,
            18..=21 => 3,
            _ => 0,
        };
    }
    scene.add(Part::mesh(
        "turned_channel",
        [0., cy],
        floor + 0.03,
        m,
        vec![
            mat::machined_alu()
                .named("black_titanium_wall")
                .color(metal::BLACK_CHROME)
                .rough(0.35),
            mat::polished(metal::ALUMINIUM).named("turned_lip").rough(0.15),
            mat::anodised([0.030, 0.021, 0.015])
                .named("dormant_channel")
                .rough(0.45),
            mat::spun(metal::ALUMINIUM)
                .set("across", true)
                .rough(0.234)
                .named("turned_land"),
        ],
    ));
    // The real start tab occludes the zero end. The live label names the driven axle.
    scene.add(Part::extrude(
        "axle_seat",
        Outline {
            points: vec![
                [-56., foot * 250.],
                [-46., 181.],
                [-44., 177.],
                [-39., 175.],
                [39., 175.],
                [44., 177.],
                [46., 181.],
                [56., foot * 250.],
            ]
            .into_iter()
            .map(|[x, y]| [x * scale, y * scale + cy])
            .collect(),
        },
        floor + 6.,
        2.,
        0.7,
        mat::matte([0.008, 0.008, 0.009]).named("axle_aperture"),
    ));
    if !compact {
        coupe(scene, floor);
    }
}

/// The distal station is wide and the tip points inwards. Each section
/// has a folded crest, two radiused shoulders, a dark edge and a closed back.
fn blade(compact: bool) -> Mesh {
    let mut m = Mesh {
        verts: vec![],
        faces: vec![],
        mats: vec![],
        smooth: true,
    };
    let stations = [
        (107.5, 0.09),
        (108., 0.15),
        (114., 0.73),
        (202., 9.74),
        (211.25, 10.625),
        (216., 10.52),
        (225., 10.),
        (243., 4.07),
        (245.7, 3.1),
        (246.25, 3.),
    ];
    let shape = [
        (-1., 0.),
        (-1., 0.28),
        (-0.97, 0.48),
        (-0.92, 0.57),
        (-0.75, 0.71),
        (-0.12, 0.99),
        (0., 1.05),
        (0.12, 0.99),
        (0.75, 0.71),
        (0.92, 0.57),
        (0.97, 0.48),
        (1., 0.28),
        (1., 0.),
    ];
    let stride = shape.len();
    for (j, &(r, w)) in stations.iter().enumerate() {
        for (i, &(x, z)) in shape.iter().enumerate() {
            // The small face reserves the inner 56% for its taller type.
            // Move the tip alone. A uniform scale would move the shoulder.
            let dist = if compact && r < 211.25 {
                140. + (r - 107.5) * ((211.25 - 140.) / (211.25 - 107.5))
            } else {
                r
            };
            let k = if compact { 252. / 250. } else { 1. };
            m.verts.push([x * w * k, -dist * k, z * (w * 0.395 + 0.45)]);
            if j == 0 {
                continue;
            }
            let a = ((j - 1) * stride + i) as u32;
            let b = ((j - 1) * stride + (i + 1) % stride) as u32;
            m.faces.push(vec![a, b, b + stride as u32, a + stride as u32]);
            m.mats.push(if (2..10).contains(&i) { 0 } else { 1 });
        }
    }
    let offset = (stations.len() - 1) * stride;
    m.faces.push((0..stride as u32).collect());
    m.faces.push((offset as u32..(offset + stride) as u32).rev().collect());
    m.mats.extend([1, 1]);
    m
}

pub(super) fn spear(compact: bool) -> Piece {
    let (stem, rect) = if compact {
        ("short", [-14., -251., 28., 113.])
    } else {
        ("spear", [-14., -249., 28., 146.])
    };
    let mut scene = stage(stem, rect);
    scene.swing = vec![-90., -45., 0., 45., 90., 135., 180.];
    scene.add(Part::mesh(
        "hanging_spear",
        [0., 0.],
        0.,
        blade(compact),
        vec![
            mat::enamel([0.91, 0.89, 0.83])
                .named("white_lacquer")
                .set("sss", 0.008)
                .set("coat_rough", 0.22)
                // Keep the lit core at the same drive as the 1.38 lamp
                // at -1.8 EV. The lacquer and its edge use the film rig.
                .set("emit_strength", 8.97),
            mat::brushed(metal::BLACK_CHROME).named("dark_edge").rough(0.28),
        ],
    ));
    Piece {
        stem,
        what: "inward-pointing white spear with eight relative light keys",
        level: Level::Live,
        scene,
    }
}

/// Profile used for both the roof height and the edge of its dark glass.
fn canopy(u: f32, y: f32) -> f32 {
    ((y + 0.045) / if y < -0.045 { 0.171 } else { 0.279 }).powi(2) + (u / (0.131 - 0.11 * (y - 0.02).max(0.))).powi(2)
}

/// Negative inside the glass, intakes or vents. The intake is the original
/// Gaussian at 40 percent, in units comparable to the other two cuts.
fn dark_trim(u: f32, y: f32) -> f32 {
    let intake = ((u - 0.15) / 0.016).powi(2) + ((y - 0.135) / 0.045).powi(2) + 0.4_f32.ln();
    let vent = (0..4)
        .map(|i| ((y - 0.22) - 0.03 * i as f32 - 0.00465).abs() - 0.00465)
        .fold(f32::INFINITY, f32::min)
        .max(u - 0.052);
    (0.06 * (canopy(u, y) - 0.95)).min(intake * 0.008).min(vent)
}

fn bright_trim(u: f32, y: f32) -> f32 {
    let lamp = ((y + 0.415 - (u - 0.128) * 0.9).abs() - 0.007).max((u - 0.129).abs() - 0.028);
    let hood = ((u - 0.087 + 0.39 * (y + 0.42)).abs() - 0.003).max((y + 0.392).abs() - 0.064);
    let edge = half_width(y) - 0.011;
    let bright = (edge + 0.043 * mirror_lift(edge, y) - u).min(0.494 - y.abs());
    lamp.min(hood).min(bright)
}

fn rear_lamp(u: f32, y: f32) -> f32 {
    ((y - 0.470).abs() - 0.008).max((u - 0.116).abs() - 0.056)
}

/// Split crossing faces in the original winding order. A common edge
/// has one cut vertex even when its neighbours walk it in opposite
/// directions. Preserve the height along each edge of the loft.
fn cut_finish(mesh: &mut Mesh, slot: u8, field: fn(f32, f32) -> f32) {
    let cuts_at = |p: [f32; 3]| field(p[0].abs() / 188., p[1] / 188.);
    let mut cuts = std::collections::BTreeMap::new();
    let level: Vec<_> = mesh
        .verts
        .iter()
        .map(|&p| {
            let s = cuts_at(p);
            if s.abs() < 1e-6 {
                0.
            } else {
                s
            }
        })
        .collect();
    let faces = std::mem::take(&mut mesh.faces);
    let materials = std::mem::take(&mut mesh.mats);
    let mut pieces: Vec<_> = faces.into_iter().zip(materials).rev().collect();
    while let Some((mut face, outside)) = pieces.pop() {
        if face.iter().all(|&j| level[j as usize] >= 0.) {
            mesh.faces.push(face);
            mesh.mats.push(outside);
            continue;
        }
        if face.iter().all(|&j| level[j as usize] <= 0.) {
            mesh.faces.push(face);
            mesh.mats.push(slot);
            continue;
        }
        // A narrow gap separates the tip of a headlamp from the bonnet rib.
        // For alternating corners, choose the diagonal whose material crosses
        // the centre. Treating those four crossings as one cut folds a face.
        if face.len() == 4
            && face
                .iter()
                .zip(face.iter().cycle().skip(1))
                .all(|(&a, &b)| level[a as usize] * level[b as usize] < 0.)
        {
            let centre = std::array::from_fn(|i| face.iter().map(|&j| mesh.verts[j as usize][i]).sum::<f32>() * 0.25);
            if (cuts_at(centre) < 0.) != (level[face[0] as usize] < 0.) {
                face.rotate_left(1);
            }
            pieces.push((vec![face[0], face[2], face[3]], outside));
            face.pop();
            pieces.push((face, outside));
            continue;
        }
        let mut inside = Vec::with_capacity(5);
        let mut trim = Vec::with_capacity(5);
        for (&a, &b) in face.iter().zip(face.iter().cycle().skip(1)) {
            let (u, v) = (level[a as usize], level[b as usize]);
            if u <= 0. {
                inside.push(a);
            }
            if u >= 0. {
                trim.push(a);
            }
            if u * v < 0. {
                let key = (a.min(b), a.max(b));
                let cut = *cuts.entry(key).or_insert_with(|| {
                    let (p, q) = (mesh.verts[a as usize], mesh.verts[b as usize]);
                    // Bisection also handles a strip turning sharply at a lamp end.
                    let point = |t: f32| std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t);
                    let (mut lo, mut hi) = (0., 1.);
                    for _ in 0..16 {
                        let t = (lo + hi) * 0.5;
                        if (cuts_at(point(t)) < 0.) == (u < 0.) {
                            lo = t;
                        } else {
                            hi = t;
                        }
                    }
                    let j = mesh.verts.len() as u32;
                    mesh.verts.push(point((lo + hi) * 0.5));
                    j
                });
                inside.push(cut);
                trim.push(cut);
            }
        }
        mesh.faces.extend([inside, trim]);
        mesh.mats.extend([slot, outside]);
    }
}

fn half_width(y: f32) -> f32 {
    let profile = [
        (-0.505, 0.002),
        (-0.5, 0.055),
        (-0.485, 0.115),
        (-0.455, 0.158),
        (-0.40, 0.193),
        (-0.33, 0.209),
        (-0.25, 0.207),
        (-0.16, 0.193),
        (-0.06, 0.186),
        (0.05, 0.194),
        (0.16, 0.210),
        (0.27, 0.218),
        (0.36, 0.214),
        (0.43, 0.203),
        (0.475, 0.185),
        (0.492, 0.160),
        (0.5, 0.110),
        (0.505, 0.002),
    ];
    let i = profile
        .windows(2)
        .position(|r| r[1].0 >= y)
        .unwrap_or(profile.len() - 2);
    let (a, u) = profile[i];
    let (b, v) = profile[i + 1];
    let k = ((y - a) / (b - a)).clamp(0., 1.);
    let slope = |j: usize| {
        let (a, u) = profile[j.saturating_sub(1)];
        let (b, v) = profile[(j + 1).min(profile.len() - 1)];
        (v - u) / (b - a)
    };
    u + (v - u) * k * k * (3. - 2. * k) + k * (1. - k) * (b - a) * (slope(i) * (1. - k) - slope(i + 1) * k)
}

fn mirror_lift(u: f32, y: f32) -> f32 {
    (-((y + 0.119) / 0.013).powi(2)).exp() * ((u - 0.156) / 0.03).clamp(0., 1.)
}

/// A 188 px longitudinal loft, using the wheelbase of the ADAS mid-engine
/// model and the silhouette, cabin and channels measured on the design board.
fn body() -> Mesh {
    let mut m = Mesh {
        verts: vec![],
        faces: vec![],
        mats: vec![],
        smooth: true,
    };
    let gauss = |x: f32, y: f32| (-x * x - y * y).exp();
    const NX: usize = 104;
    const NY: usize = 242;
    for iy in 0..=NY {
        let y = (iy as f32 / NY as f32 - 0.5) * 1.01;
        let half = half_width(y);
        for ix in 0..=NX {
            let x = (ix as f32 / NX as f32 * 2. - 1.) * half;
            let u = x.abs();
            // Roll the nose around the front wings. The straight run
            // across a rectangular chamfer used to reflect a flat bar.
            // Approximate the front outline at x, then ease between
            // distances to the end and the side in the rounded corner.
            let sweep = u * u * (0.95 + 18. * u * u);
            let d = if y < -0.25 {
                let front = (y + 0.505 - sweep).max(0.);
                let side = half - u;
                let den = (front.powi(4) + side.powi(4)).sqrt().sqrt();
                front * side / den.max(0.00001)
            } else {
                (half - u).min(0.505 - y.abs())
            };
            let crown = (1. - (1. - (d / 0.075).clamp(0., 1.)).powi(2)).sqrt();
            let glass = canopy(u, y);
            let shoulder = gauss((u - half + 0.023) / 0.012, (y + 0.025) / 0.39);
            let mirror = mirror_lift(u, y);
            let z = 0.05 * crown
                + 0.03 * gauss((y + 0.315) / 0.075, (u - 0.150) / 0.046)
                + 0.036 * gauss((y - 0.3) / 0.085, (u - 0.158) / 0.046)
                - 0.016 * gauss((y + 0.33) / 0.09, x / 0.075)
                + 0.075 * (1. - glass).max(0.).sqrt()
                + 0.016 * shoulder
                + 0.013 * mirror
                + 0.014 * gauss((y + 0.46 - sweep) / 0.036, x / 0.15)
                + 0.007 * gauss((u - 0.087 + 0.39 * (y + 0.42)) / 0.013, (y + 0.39) / 0.067)
                - 0.014 * gauss((u - 0.085) / 0.022, (y - 0.30) / 0.10)
                + 0.010 * gauss((y - 0.29) / 0.13, x / 0.018)
                + 0.012 * gauss((y - 0.465) / 0.022, 0.);
            let edge = x + x.signum() * 0.043 * mirror;
            m.verts.push([edge * 188., y * 188., z * 188.]);
            if ix == 0 || iy == 0 {
                continue;
            }
            let q = (iy * (NX + 1) + ix) as u32;
            let p = q - (NX + 1) as u32;
            m.faces.push(vec![q - 1, q, p, p - 1]);
            m.mats.push(0);
        }
    }
    cut_finish(&mut m, 2, dark_trim);
    cut_finish(&mut m, 1, bright_trim);
    cut_finish(&mut m, 3, rear_lamp);
    m
}

fn coupe(scene: &mut super::Scene, floor: f32) {
    let at = [462.5, -18.75];
    // Low relief on the LCD, 188 px long. The crown clears the cover,
    // even at the highest point of the roof.
    let mut shell = body();
    for v in &mut shell.verts {
        v[2] = (v[2] * 0.44).max(0.);
    }
    scene.add(Part::mesh(
        "mid_engine_body",
        at,
        floor + 1.1,
        shell,
        vec![
            mat::enamel([0.092, 0.103, 0.119])
                .rough(0.31)
                .set("coat_rough", 0.105)
                .set("sss", 0.)
                .named("anthracite"),
            mat::polished(metal::ALUMINIUM).rough(0.18).named("edge_light"),
            mat::piano_black().rough(0.168).set("coat_rough", 0.20).named("canopy"),
            mat::enamel([0.29, 0.008, 0.003]).named("unlit_tail"),
        ],
    ));
    // Wheel centres coincide with the four independent LCD markers.
    for (i, y) in [-68.5, 37.5].into_iter().enumerate() {
        for side in [-1., 1.] {
            scene.add(Part::extrude(
                &format!("tyre_{i}_{side}"),
                Outline::rrect(at[0] + 33. * side, y, 9., 28., 3.4, 9),
                floor + 0.05,
                4.,
                0.9,
                mat::matte([0.014, 0.013, 0.012]).named("rubber"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_keeps_the_inward_tip_and_the_wide_end_at_the_scale() {
        let m = blade(false);
        let half = |r: f32| {
            m.verts
                .iter()
                .filter(|v| (v[1] + r).abs() < 0.01)
                .map(|v| v[0])
                .fold(0_f32, f32::max)
        };
        assert!(half(107.5) < 0.1);
        assert!(half(211.25) > 10.5);
        assert_eq!(half(246.25), 3.);
        assert_eq!(spear(false).scene.rigs().len(), 8);
        assert_eq!(spear(true).scene.rigs().len(), 8);
        let short = blade(true);
        let reach = short.verts.iter().map(|p| -p[1]).fold(f32::MAX, f32::min);
        assert!((reach - 252. * 0.56).abs() < 0.001);
    }
    #[test]
    fn the_trim_shares_edges_and_tracks_each_profile() {
        let m = body();
        let mut edges = std::collections::BTreeMap::new();
        let mut crossings = [0; 4];
        assert_eq!(m.faces.len(), m.mats.len());
        for (face, &slot) in m.faces.iter().zip(&m.mats) {
            assert!(
                (3..=5).contains(&face.len()),
                "slot {slot} face {:?}",
                face.iter().map(|&j| m.verts[j as usize]).collect::<Vec<_>>()
            );
            let mut area = 0_f64;
            for (&a, &b) in face.iter().zip(face.iter().cycle().skip(1)) {
                assert_ne!(a, b);
                let p = m.verts[a as usize].map(f64::from);
                let q = m.verts[b as usize].map(f64::from);
                area += p[0] * q[1] - q[0] * p[1];
                assert!(edges.insert((a, b), slot).is_none());
            }
            assert!(area < -1e-9, "reversed or degenerate face {face:?}");
        }
        let mut boundary = 0;
        for (&(a, b), &slot) in &edges {
            let [x, y, _] = m.verts[a as usize];
            let Some(other) = edges.get(&(b, a)) else {
                // The loft has an open perimeter. Only the outer chrome touches it.
                assert_eq!(slot, 1, "open seam at {x} {y}");
                boundary += 1;
                continue;
            };
            if *other != 0 || slot == 0 {
                continue;
            }
            for i in [a, b] {
                let [x, y, _] = m.verts[i as usize];
                let (u, t) = (x.abs() / 188., y / 188.);
                let distance = match slot {
                    1 => bright_trim(u, t),
                    2 => dark_trim(u, t),
                    3 => rear_lamp(u, t),
                    _ => panic!("unexpected material {slot}"),
                };
                assert!(distance.abs() < 0.00001, "{x} {y} {slot} {distance}");
                crossings[slot as usize] += 1;
            }
        }
        // The cuts leave the rectangular loft a disc with the original perimeter.
        assert_eq!(boundary, 2 * (104 + 242));
        let n_edges = (edges.len() + boundary) / 2;
        assert_eq!(m.verts.len() + m.faces.len(), n_edges + 1);
        assert!(
            crossings[1] > 180 && crossings[2] > 700 && crossings[3] > 120,
            "{crossings:?}"
        );
    }

    #[test]
    fn the_canopy_is_continuous_between_the_wheels() {
        let m = body();
        let mut tested = 0;
        for (face, &slot) in m.faces.iter().zip(&m.mats) {
            if face.iter().all(|&i| {
                let [x, y, _] = m.verts[i as usize];
                x.abs() < 13. && (-26. ..=26.).contains(&y)
            }) {
                assert_eq!(slot, 2);
                tested += 1;
            }
        }
        assert!(tested > 1500);
        let edge = m.verts.iter().map(|v| v[0].abs()).fold(0_f32, f32::max);
        assert!((42. ..=45.).contains(&edge));
        let mut s = stage("check", [-720., -280., 1440., 560.]);
        coupe(&mut s, -14.);
        assert!(s.parts.iter().all(|p| p.top() < 0.7));
    }

    #[test]
    fn the_tyre_centres_match_the_sport_lcd() {
        use crate::hero::part::Shape;
        let mut s = stage("check", [-720., -280., 1440., 560.]);
        coupe(&mut s, -14.);
        let tyres = &s.parts[1..];
        assert_eq!(tyres.len(), 4);
        for (tyre, [cx, cy]) in tyres
            .iter()
            .zip([[429.5, -68.5], [495.5, -68.5], [429.5, 37.5], [495.5, 37.5]])
        {
            let Shape::Extrude { outline, .. } = &tyre.shape else {
                panic!("missing tyre")
            };
            for (axis, centre) in [cx, cy].into_iter().enumerate() {
                let values = outline.points.iter().map(|p| p[axis]);
                let min = values.clone().fold(f32::INFINITY, f32::min);
                let max = values.fold(f32::NEG_INFINITY, f32::max);
                assert!(((min + max) / 2. - centre).abs() < 0.001);
            }
        }
    }

    #[test]
    fn all_coupe_skins_are_present() {
        let m = body();
        assert_eq!(m.mats.len(), m.faces.len());
        assert!((0..=3).all(|slot| m.mats.contains(&slot)));
        assert!(m
            .verts
            .iter()
            .all(|[x, y, z]| x.abs() < 45. && y.abs() < 96. && z.is_finite()));
    }
}
