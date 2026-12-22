//! The Track face and the top edge of the same moulding. Section stations follow
//! the measured outer and inner curves independently. A rounded corner can change
//! its radius without moving the straight run on the other side of the wall.
use super::{mat, metal, stage, Level, Mat, Mesh, Part, Path, Piece};

type Point = [f32; 2];
type Corner = [f32; 3];

fn mix(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Start on the centreline at the very top. The quadratic is tangent to
/// both edges and cannot eat more than half of a short run.
fn boundary(v: &[Corner], n: usize) -> Vec<Point> {
    let mut curve = Vec::new();
    let point = |i: usize| [v[i % v.len()][0], v[i % v.len()][1]];
    for i in 0..v.len() {
        let p = point(i);
        let prev = point(i + v.len() - 1);
        let next = point(i + 1);
        let a = distance(prev, p);
        let b = distance(next, p);
        let dot = ((prev[0] - p[0]) * (next[0] - p[0]) + (prev[1] - p[1]) * (next[1] - p[1])) / (a * b);
        let reach = (v[i][2] * ((1. + dot).max(0.) / (1. - dot).max(0.00001)).sqrt()).min(0.49 * a.min(b));
        let u = mix(p, prev, reach / a);
        let w = mix(p, next, reach / b);
        let steps = (reach * 6.).ceil().clamp(2., 480.) as usize;
        for j in 0..=steps {
            let k = j as f32 / steps as f32;
            curve.push(mix(mix(u, p, k), mix(p, w, k), k));
        }
    }
    let first = curve
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let f = |p: &Point| p[1] + p[0].abs();
            f(a).total_cmp(&f(b))
        })
        .map_or(0, |(i, _)| i);
    curve.rotate_left(first);
    curve.push(curve[0]);
    let mut running = 0.;
    let mut lengths = vec![0.];
    for edge in curve.windows(2) {
        running += distance(edge[0], edge[1]);
        lengths.push(running);
    }
    let mut left = 0;
    (0..n)
        .map(|i| {
            let s = i as f32 * running / n as f32;
            while left + 2 < lengths.len() && lengths[left + 1] <= s {
                left += 1;
            }
            let t = (s - lengths[left]) / (lengths[left + 1] - lengths[left]).max(1e-6);
            mix(curve[left], curve[left + 1], t)
        })
        .collect()
}

fn outline(folded: bool, aperture: bool) -> Vec<Corner> {
    let mut v = match (folded, aperture) {
        (false, false) => vec![
            [-655., 199., 22.],
            [-716., 92., 90.],
            [-728., -6., 110.],
            [-692., -96., 130.],
        ],
        (false, true) => vec![
            [-606., 187., 12.],
            [-660., 86., 80.],
            [-672., -24., 70.],
            [-650., -112., 54.],
        ],
        (true, false) => vec![[-640., 199., 60.], [-716., 170., 40.], [-702., 128., 60.]],
        (true, true) => vec![[-640., 124., 5.]],
    };
    let side = v.len();
    for i in -30..=30 {
        let x = i as f32 * if folded && aperture { 560. / 30. } else { 20. };
        let y = if aperture {
            if folded {
                78. + 11. * (x / 560.).powi(4)
            } else {
                -167. + 34. * (x.abs() / 600.).powf(3.4)
            }
        } else {
            (if folded { 56. } else { -199. }) + 38. * (x.abs() / 610.).powf(3.2)
        };
        v.push([x, y, 60.]);
    }
    for i in (0..side).rev() {
        let [x, y, r] = v[i];
        v.push([-x, y, r]);
    }
    if folded && aperture {
        v.extend([[560., 170., 120.], [0., 171., 900.], [-560., 170., 120.]]);
    }
    v
}

fn finishes(tex: &Path) -> Vec<Mat> {
    vec![
        mat::carbon(4.75)
            .named("clear_twilled_brow")
            .set("floats", 1.)
            .rough(0.29),
        mat::leather([0.025, 0.024, 0.024], 1.15)
            .named("black_suede_return")
            .set("texture", tex.to_string_lossy().into_owned())
            .set("tile_px", 740.)
            .set("tint", serde_json::json!([1.06, 1.02, 1.00]))
            .rough(0.92)
            .set("sheen", 1.),
        mat::polished(metal::CHROME).named("edge_glint").rough(0.17),
        mat::brushed(metal::GUNMETAL).named("lip_land").rough(0.33),
        mat::machined_alu()
            .color(metal::BLACK_CHROME)
            .named("throat_satin")
            .rough(0.43),
        mat::matte([0.012, 0.013, 0.016]).named("inside_wall"),
        mat::piano_black().named("ledge").rough(0.26),
    ]
}

const N: usize = 4096;

/// Arc length on the outer rail and the opening progresses at different rates
/// round the cowl. At x=600 the window is already on its sloping shoulder at
/// x=578, not on the horizontal glass at x=530. Ease the four spans towards
/// the tips, leaving the centres and tips in place. The derivative is at
/// least 0.54, so the reparameterisation never reverses a span.
fn inside(window: &[Point], j: usize, folded: bool) -> Point {
    if !folded {
        return window[j];
    }
    let f = j as f32 / N as f32;
    let s = (f + 0.036 * (2. * std::f32::consts::TAU * f).sin()) * N as f32;
    let i = s.floor() as usize;
    mix(window[i % N], window[(i + 1) % N], s.fract())
}

/// Sweep a moulded return from the outer silhouette to the wall of the OLED.
/// The first rows turn the outer edge over. At the screen a 3.4 px satin land
/// breaks the twill, followed by polished aluminium and the dark recess.
fn shell(folded: bool) -> Mesh {
    let out = boundary(&outline(folded, false), N);
    let window = boundary(&outline(folded, true), N);
    let mut mesh = Mesh {
        verts: Vec::new(),
        faces: Vec::new(),
        mats: Vec::new(),
        smooth: true,
    };
    for (j, &p) in out.iter().enumerate() {
        let e = inside(&window, j, folded);
        let dx = p[0].abs();
        let side = ((dx - 490.) / 240.).clamp(0., 1.);
        let top = if folded { p[1] < 145. } else { p[1] < -12. };
        let dip = side.powi(2) * if folded { 11. } else { 16. };
        let length = distance(p, e).max(1.);
        let trim = (if folded { 4.1 } else { 4.8_f32 }).min(length * 0.37);
        let flat = (length - trim) / length;
        // The material seam can be sharp. The surface and its tangents
        // continue through it, otherwise a key light cuts a stripe in the cheek.
        let upper = ((if folded { 172. } else { 45. } - p[1]) / if folded { 58. } else { 114. }).clamp(0., 1.);
        let upper = upper * upper * (3. - 2. * upper);
        let crown = if folded { 6.6 } else { 4.5 + 3.1 * upper };
        let z = 29. - dip;
        let mut row = Vec::<(f32, f32, u8)>::new();
        let cloth = if (folded && !top && p[1] > 182.) || (!folded && !top) {
            1
        } else {
            0
        };
        row.push((0., -2., 5));
        row.push((0., z - 6., cloth));
        for i in 0..=16 {
            let u = i as f32 / 16.;
            let rise = (core::f32::consts::PI * (u * 0.84 + 0.045)).sin();
            let blend = u + (u.powf(0.82) - u) * upper;
            let h = z - 4. + crown * rise - 1.6 * blend;
            row.push(((0.005 + 0.995 * blend) * flat, h, cloth));
        }
        // Distance from the opening, height, material of the outgoing band.
        let base = row.last().map_or(z, |x| x.1);
        if let Some(r) = row.last_mut() {
            r.2 = 3;
        }
        for (frac, h, m) in [
            (0.93, -0.08, 3),
            (0.84, -0.22, 4),
            (0.73, -0.58, 4),
            (0.63, -0.65, 3),
            (0.52, -0.35, 2),
            (0.44, -0.19, 2),
            (0.34, -0.24, 2),
            (0.25, -0.41, 3),
            (0.15, -0.78, 4),
            (0.10, -1.35, 4),
            (0.05, -3.0, if folded && !top { 6 } else { 4 }),
            (0.0, -9.2, 5),
            (0.0, -12.0, 5),
        ] {
            row.push((1. - trim * frac / length, base + h, m));
        }
        let m = row.len();
        for (i, &(t, height, material)) in row.iter().enumerate() {
            let [x, y] = mix(p, e, t);
            mesh.verts.push([x, y, height]);
            if i + 1 == m {
                continue;
            }
            let a = (j * m + i) as u32;
            let b = (((j + 1) % N) * m + i) as u32;
            mesh.faces.push(vec![a, a + 1, b + 1, b]);
            mesh.mats.push(material);
        }
    }
    mesh
}

fn knuckle(x0: f32, x1: f32, cy: f32, zc: f32, r: f32, segs: usize) -> Mesh {
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(2 * (segs + 1));
    for x in [x0, x1] {
        for k in 0..=segs {
            let t = core::f32::consts::PI * k as f32 / segs as f32;
            verts.push([x, cy + r * t.cos(), zc + r * t.sin()]);
        }
    }
    let m = (segs + 1) as u32;
    let mut faces: Vec<Vec<u32>> = (0..segs as u32).map(|k| vec![k, m + k, m + k + 1, k + 1]).collect();
    faces.push((0..m).collect());
    faces.push((0..m).rev().map(|k| m + k).collect());
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The fixed barrels live only on the lower rail when the Track face is up.
/// The folded silhouette presents the soft rolled return instead.
pub(super) fn housing(folded: bool, tex: &Path) -> Piece {
    let (name, rect, caption) = if folded {
        (
            "cowl",
            [-740., 52., 1480., 148.],
            "76 px folded screen with splayed cheeks, tapered twill and nap",
        )
    } else {
        (
            "track",
            [-740., -200., 1480., 400.],
            "Track bezel with short hinge barrels and suede sill",
        )
    };
    let mut scene = stage(name, rect, -4.5);
    scene.add(Part::mesh("rolled_bezel", [0., 0.], 0., shell(folded), finishes(tex)));
    if !folded {
        let metal = mat::brushed(metal::GUNMETAL).rough(0.50).named("satin_barrels");
        for side in [-1., 1.] {
            for i in 0..3 {
                let x = side * (496. + i as f32 * 26.);
                scene.add(Part::mesh(
                    &format!("hinge_{side}_{i}"),
                    [0., 0.],
                    0.,
                    knuckle(x - 12., x + 12., 193.2, 30., 3.6, 28),
                    vec![metal.clone()],
                ));
            }
        }
    }
    Piece {
        stem: name,
        what: caption,
        level: Level::Normal,
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_crossing_or_fold_back_on_either_cheek() {
        // Test all four corners of every section, not just the diagonals.
        // In screen space positive z faces have clockwise-negative area.
        for folded in [false, true] {
            let mesh = shell(folded);
            let stride = mesh.verts.len() / N;
            for (i, face) in mesh.faces.iter().enumerate() {
                let band = i % (stride - 1);
                let rim = band == 0 || band + 2 == stride;
                for k in 0..4 {
                    let at = |j: usize| mesh.verts[face[(k + j) % 4] as usize];
                    let (a, b, c) = (at(0), at(1), at(3));
                    let area = (b[1] - a[1]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[1] - a[1]);
                    if rim {
                        assert!(area.abs() < 0.0001, "wall {folded}/{i}/{k} is tilted");
                    } else {
                        assert!(area > 0., "backwards {folded}/{i}/{k} area={area}");
                    }
                }
            }
        }
    }

    #[test]
    fn return_has_no_step_in_height_at_the_material_change() {
        for folded in [false, true] {
            let mesh = shell(folded);
            let m = mesh.verts.len() / N;
            for (i, p) in mesh.verts.iter().enumerate() {
                let next = mesh.verts[(i + m) % mesh.verts.len()];
                let dz = (p[2] - next[2]).abs();
                assert!(dz < 0.24, "sudden step {folded}/{i} {dz}");
            }
        }
    }

    #[test]
    fn outlines_keep_the_two_measured_openings_and_the_hood_box() {
        for (folded, top, bottom) in [(false, -167., 187.), (true, 78., 171.)] {
            let pts = boundary(&outline(folded, true), N);
            assert!(pts[0][0].abs() < 0.05 && (pts[0][1] - top).abs() < 0.05);
            assert!((pts[N / 2][1] - bottom).abs() < 0.1);
            let hw = shell(folded);
            assert!(hw
                .verts
                .iter()
                .all(|[x, y, z]| x.abs() < 740. && y.abs() <= 199.01 && z.is_finite()));
            assert!(hw.mats.contains(&1) && hw.mats.contains(&2));
            assert_eq!(hw.mats.len(), hw.faces.len());
            assert!(hw.faces.iter().flatten().all(|&v| (v as usize) < hw.verts.len()));
        }
    }
}
