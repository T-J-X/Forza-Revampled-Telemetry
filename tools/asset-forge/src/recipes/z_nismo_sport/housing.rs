//! The housing of the 2024 Nissan Z NISMO as one lit scene: the padded dash top with its three pods,
//! the satin metal line round the binnacle, the black wall behind it and the fine rim of the lens.
//!
//! Places and sizes come from board R5 (it passed its R0), the build from the photos: ref_01 for the
//! pods, ref_02 for the rest. Units are local px round the cockpit anchor (1920, 1835), x right, y down,
//! heights over the screen. No figure, letter, logo or red zone is in here: the dash draws those live.
use crate::hero::frame::Frame;
use crate::hero::geom::{self, Mesh, Outline, Profile};
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img::{self, smoothstep, Img};
use std::f32::consts::{PI, TAU};
use std::path::Path;

/// The picture: board R5's own rectangle, so a plate drops into its place.
pub const FRAME: [f32; 4] = [-720.0, -330.0, 1440.0, 570.0];
/// Pod centres, and the outer radius of a pod's ring.
pub const PODS: [f32; 3] = [-212.0, 0.0, 212.0];
/// Height of the pods on the screen.
pub const POD_Y: f32 = -224.0;
/// Outer radius of a pod's ring (91 px on ref_01).
pub const R: f32 = 78.0;

/// The metal line's crest.
const EDGE_Z: f32 = 100.0;
/// The crest of a pod's ring: a little nearer to the driver than the metal line.
const POD_Z: f32 = 106.0;
/// A pod's face, under its ring.
const FACE_Z: f32 = POD_Z - 22.0;
/// The lens and its rim.
const LENS_Z: f32 = 14.0;

/// Half of a mirrored outline, from the top middle clockwise down the right side: corner and radius.
type Half = [([f32; 2], f32)];

/// The outer border of the metal line. The bends are ref_02's: long at the top, tighter at the sides.
const EDGE: [([f32; 2], f32); 5] = [
    ([343.0, -135.0], 230.0),
    ([600.0, -38.0], 54.0),
    ([600.0, 193.0], 36.0),
    ([415.0, 232.0], 60.0),
    ([215.0, 226.0], 60.0),
];
/// The lens inside it. On ref_02 the wall between the two is 0.4 of the dial's radius wide at the sides
/// and 0.23 at the top; R5 has pressed the top together, so that the pods can stand on it.
const LENS: [([f32; 2], f32); 5] = [
    ([338.0, -126.0], 220.0),
    ([541.0, -49.0], 40.0),
    ([541.0, 187.0], 26.0),
    ([404.0, 218.0], 50.0),
    ([208.0, 216.0], 50.0),
];

/// A closed line with its outward normals: what a band is swept along.
struct Line {
    p: Vec<[f32; 2]>,
    n: Vec<[f32; 2]>,
}

/// The whole outline of `half`, its corners rounded, sampled every `step` px (0: only where it bends).
fn outline(half: &Half, step: f32) -> Outline {
    let mut corners: Vec<([f32; 2], f32)> = half.to_vec();
    corners.extend(half.iter().rev().map(|&([x, y], r)| ([-x, y], r)));
    let n = corners.len();
    let mut points: Vec<[f32; 2]> = Vec::new();
    for i in 0..n {
        let (a, (b, r), c) = (corners[(i + n - 1) % n].0, corners[i], corners[(i + 1) % n].0);
        let unit = |p: [f32; 2]| {
            let (x, y) = (p[0] - b[0], p[1] - b[1]);
            let l = x.hypot(y).max(1e-6);
            ([x / l, y / l], l)
        };
        let ((u, la), (v, lc)) = (unit(a), unit(c));
        let half = (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos() * 0.5;
        let t = (r / half.tan()).min(0.48 * la.min(lc));
        let r = t * half.tan();
        let mid = [u[0] + v[0], u[1] + v[1]];
        let k = r / half.sin() / mid[0].hypot(mid[1]).max(1e-6);
        let o = [b[0] + mid[0] * k, b[1] + mid[1] * k];
        let from = (b[1] + u[1] * t - o[1]).atan2(b[0] + u[0] * t - o[0]);
        let mut turn = (b[1] + v[1] * t - o[1]).atan2(b[0] + v[0] * t - o[0]) - from;
        turn -= (turn / TAU).round() * TAU;
        let steps = (turn.abs().to_degrees() / 1.5).ceil().max(2.0) as usize;
        for s in 0..=steps {
            let g = from + turn * s as f32 / steps as f32;
            points.push([o[0] + r * g.cos(), o[1] + r * g.sin()]);
        }
    }
    if step > 0.0 {
        let sides = points.clone();
        points.clear();
        for (i, a) in sides.iter().enumerate() {
            let b = sides[(i + 1) % sides.len()];
            let cuts = ((b[0] - a[0]).hypot(b[1] - a[1]) / step).ceil().max(1.0) as usize;
            points.extend((0..cuts).map(|k| {
                let t = k as f32 / cuts as f32;
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
            }));
        }
    }
    Outline::closed(points)
}

impl Line {
    fn along(o: &Outline) -> Self {
        let p = o.points.clone();
        let n = (0..p.len())
            .map(|i| {
                // The outline runs clockwise on the screen: up from a side that goes right is outward.
                let (a, b) = (p[(i + p.len() - 1) % p.len()], p[(i + 1) % p.len()]);
                let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
                let l = tx.hypot(ty).max(1e-6);
                [ty / l, -tx / l]
            })
            .collect();
        Self { p, n }
    }

    /// The band through `rows(i)`: for each point of the line, px inwards and height, outermost row first.
    /// `slot(row)` is the material from that row to the next.
    fn sweep(&self, rows: impl Fn(usize) -> Vec<[f32; 2]>, slot: impl Fn(usize) -> u8) -> Mesh {
        let mut m = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        let mut wide = 0;
        for (i, (p, n)) in self.p.iter().zip(&self.n).enumerate() {
            let row = rows(i);
            wide = row.len();
            m.verts
                .extend(row.iter().map(|&[d, z]| [p[0] - n[0] * d, p[1] - n[1] * d, z]));
        }
        let len = self.p.len();
        for i in 0..len {
            let j = (i + 1) % len;
            for k in 0..wide.saturating_sub(1) {
                let at = |i: usize, k: usize| (i * wide + k) as u32;
                m.faces.push(vec![at(i, k), at(i, k + 1), at(j, k + 1), at(j, k)]);
                m.mats.push(slot(k));
            }
        }
        m
    }
}

/// A value from a table of `(x, y)`, straight between its points.
fn table(rows: &[(f32, f32)], x: f32) -> f32 {
    let i = rows.partition_point(|r| r.0 <= x);
    match (i.checked_sub(1).and_then(|k| rows.get(k)), rows.get(i)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0).max(1e-6),
        (Some(a), None) => a.1,
        (None, b) => b.map_or(0.0, |b| b.1),
    }
}

/// Heights of a surface that leans by `lean(x)` degrees, at `n + 1` places from 0 to `to`: it falls
/// where the lean is positive.
fn fall(lean: &[(f32, f32)], to: f32, n: usize) -> Vec<f32> {
    let step = to / n as f32;
    let mut z = vec![0.0; n + 1];
    for i in 0..n {
        z[i + 1] = z[i] - step * table(lean, (i as f32 + 0.5) * step).to_radians().tan();
    }
    z
}

/// How the metal line leans across its width, from its outer border in: a convex band that meets the
/// light over most of its width, then a tight round into the dark. Degrees, outwards positive.
const METAL: [(f32, f32); 8] = [
    (0.0, 76.0),
    (0.06, 52.0),
    (0.14, 36.0),
    (0.80, 20.0),
    (0.87, 4.0),
    (0.92, -20.0),
    (0.97, -54.0),
    (1.0, -80.0),
];

/// Width of the metal line where its outward normal is `n`: on ref_02 5 px along the top, 11 to 13 on
/// the slopes, less at the sides and least below.
fn metal_width(p: [f32; 2], n: [f32; 2]) -> f32 {
    let top = 5.2 + 6.3 * smoothstep(240.0, 540.0, p[0].abs());
    let to = if n[1] < 0.0 { top } else { 5.0 };
    7.0 + (to - 7.0) * smoothstep(0.1, 0.8, n[1].abs())
}

fn metal_line() -> Mesh {
    const ROWS: usize = 26;
    let line = Line::along(&outline(&EDGE, 3.0));
    let shape: Vec<f32> = fall(&METAL, 1.0, ROWS).into_iter().map(|z| -z).collect();
    let crest = shape.iter().copied().fold(f32::MIN, f32::max);
    line.sweep(
        |i| {
            let w = metal_width(line.p[i], line.n[i]);
            let at = |k: usize| [w * k as f32 / ROWS as f32, EDGE_Z + (shape[k] - crest) * w];
            let mut rows = vec![[0.4, at(0)[1] - 16.0]];
            rows.extend((0..=ROWS).map(at));
            rows.push([w + 0.4, EDGE_Z - 16.0]);
            rows
        },
        |k| u8::from(k == 0 || k > ROWS),
    )
}

/// Where the leather starts beside the metal: a dark gap, then the padded roll.
const GAP: f32 = 1.6;
/// Lean of the dash top, by px from the metal line: up out of the gap to a crest, over the roll that
/// carries the one sheen, then steeper than the key reaches (35 degrees) and less than the windscreen
/// does (50), so that it dies away into the dark. Degrees, falling positive.
const PAD: [(f32, f32); 9] = [
    (0.0, -72.0),
    (3.0, -44.0),
    (9.0, -10.0),
    (13.0, 6.0),
    (22.0, 24.0),
    (36.0, 31.0),
    (60.0, 37.0),
    (100.0, 42.0),
    (260.0, 46.0),
];

/// The hood's own border: one arch above, a closed belly below (board R5).
fn silhouette() -> Outline {
    let arch = |x: f32| 25.0 - 311.0 * (1.0 - (x / 690.0).powf(2.5)).max(0.0).powf(0.4);
    let belly = |x: f32| 25.0 + 211.0 * (1.0 - (x / 690.0).powi(6)).max(0.0).powf(1.0 / 6.0);
    // Closer steps towards the sides, where both curves stand upright.
    let xs: Vec<f32> = (0..=70).map(|i| 690.0 * (PI * 0.5 * i as f32 / 70.0).sin()).collect();
    let mut p: Vec<[f32; 2]> = xs.iter().map(|&x| [x, arch(x)]).collect();
    p.extend(xs.iter().rev().map(|&x| [x, belly(x)]));
    p.extend(xs.iter().map(|&x| [-x, belly(x)]));
    p.extend(xs.iter().rev().map(|&x| [-x, arch(x)]));
    Outline::closed(p)
}

/// Outer radius of a pod's body, behind its ring.
const BODY: f32 = 1.055 * R;

fn to_pod(x: f32, y: f32) -> f32 {
    PODS.iter().map(|c| (x - c).hypot(y - POD_Y)).fold(f32::MAX, f32::min)
}

/// Distance (px) from the leather's border round the nearest pod, outwards positive. Between the two is
/// a black gap: wide at the sides, a hair above and below (ref_01).
fn from_seat(x: f32, y: f32) -> f32 {
    PODS.iter()
        .map(|c| {
            let (dx, dy) = (x - c, y - POD_Y);
            let d = dx.hypot(dy).max(1e-3);
            d - BODY - (0.7 + 7.4 * (dx / d).abs().powf(1.6))
        })
        .fold(f32::MAX, f32::min)
}

/// The dash top, and the black floor that shows through the gaps round the pods.
fn dash_top() -> [Mesh; 2] {
    const FAR: f32 = 260.0;
    let (edge, rim) = (outline(&EDGE, 0.0), silhouette());
    let heights = fall(&PAD, FAR, 520);
    let height = |x: f32, y: f32| {
        let (q, k) = ((-edge.inner(x, y) - GAP).max(0.0), rim.inner(x, y).max(0.0));
        let t = (q / FAR).clamp(0.0, 1.0) * (heights.len() - 1) as f32;
        let i = (t as usize).min(heights.len() - 2);
        let pad = heights[i] + (heights[i + 1] - heights[i]) * (t - i as f32);
        // It turns over at its far border; round every pod it is cut, with a small round (ref_01).
        let over = 22.0 * (1.0 - (k / 26.0).min(1.0)).powi(2);
        let seat = 2.6 * (1.0 - (from_seat(x, y).max(0.0) / 4.0).min(1.0)).powi(2);
        EDGE_Z - 10.0 + pad - over - seat
    };
    let whole = [FRAME[0], FRAME[1], FRAME[0] + FRAME[2], FRAME[1] + FRAME[3]];
    let skin = |x: f32, y: f32| (-edge.inner(x, y) - GAP).min(rim.inner(x, y));
    [
        geom::cast(
            whole,
            1.5,
            None,
            |x, y| skin(x, y).min(from_seat(x, y)),
            |x, y, _| height(x, y),
            |_, _, _| 0,
        ),
        geom::cast(
            whole,
            1.5,
            None,
            |x, y| skin(x, y).min(6.0 - from_seat(x, y)).min(to_pod(x, y) - R),
            |x, y, _| height(x, y) - 16.0,
            |_, _, _| 0,
        ),
    ]
}

/// The black floor of the gap between the metal line and the leather.
fn gap_floor() -> Mesh {
    let floor = EDGE_Z - 24.0;
    let (line, rim) = (Line::along(&outline(&EDGE, 3.0)), silhouette());
    // Below, the leather is a hair wide: the floor ends under it.
    let out = |p: [f32; 2]| (rim.inner(p[0], p[1]) - 1.0).clamp(0.0, 8.0);
    line.sweep(|i| vec![[-out(line.p[i]), floor], [4.0, floor]], |_| 0)
}

/// The black wall from the metal line down to the lens: it falls steeply, then runs out flat.
fn wall() -> Mesh {
    let (edge, lens) = (outline(&EDGE, 0.0), outline(&LENS, 0.0));
    geom::cast(
        [-610.0, -140.0, 610.0, 236.0],
        1.5,
        None,
        |x, y| (edge.inner(x, y) - 2.5).min(-lens.inner(x, y)),
        |x, y, _| {
            let (a, b) = ((edge.inner(x, y) - 2.5).max(0.0), (-lens.inner(x, y)).max(0.0));
            let t = a / (a + b).max(1e-3);
            LENS_Z - 2.0 + (EDGE_Z - 16.0 - LENS_Z) * (1.0 - t).powf(1.7)
        },
        |_, _, _| 0,
    )
}

/// The rim of the lens: a land of 2 px that leans 8 degrees inwards, so that it mirrors the light that comes
/// in over the driver's shoulder. On ref_02 it is one line of 2.5 px, bright on the left, that fades along the
/// top and goes out on the right.
fn lens_rim() -> Mesh {
    const ACROSS: [(f32, f32); 8] = [
        (-1.7, -2.6),
        (-1.55, -1.2),
        (-1.35, -0.55),
        (-1.1, -0.02),
        (-1.0, 0.0),
        (1.1, -0.3),
        (1.45, -0.9),
        (1.6, -2.6),
    ];
    let line = Line::along(&outline(&LENS, 3.0));
    let rows: Vec<[f32; 2]> = ACROSS.iter().map(|&(x, z)| [x, LENS_Z + 0.8 + z]).collect();
    line.sweep(|_| rows.clone(), |_| 0)
}

/// The ring of a pod with all that is turned on it, from the face's border out. Heights under its crest.
/// Slots: ring, crest, groove, step's lip, step, body.
fn ring() -> Profile {
    let r = |k: f32| k * R;
    Profile::new()
        .sharp(r(0.652), -22.5, 5)
        // The step and the funnel lean 28 and 27 degrees: both mirror the key, so the gleam runs over the
        // two of them (ref_01).
        .sharp(r(0.668), -12.1, 4)
        .round(r(0.752), -8.6, 3, 0.4)
        .round(r(0.766), -7.6, 3, 0.8)
        .round(r(0.780), -8.8, 3, 0.5)
        .sharp(r(0.792), -13.0, 2)
        .sharp(r(0.797), -20.0, 2)
        .sharp(r(0.808), -20.0, 2)
        .round(r(0.813), -5.3, 0, 0.5)
        .round(r(0.922), -1.0, 1, 0.3)
        .round(r(0.937), 0.0, 1, 0.8)
        .round(r(0.952), -0.9, 0, 0.4)
        .round(r(1.000), -4.6, 5, 1.2)
        // A groove, then the thin second rim that ref_01 shows at both sides of every pod.
        .sharp(r(1.006), -8.0, 5)
        .sharp(r(1.013), -8.0, 5)
        .round(r(1.016), -6.4, 0, 0.3)
        .round(r(1.029), -7.0, 5, 0.4)
        .sharp(r(1.046), -14.0, 5)
        .sharp(BODY, -26.0, 5)
        .sharp(BODY, -176.0, 5)
        .build()
}

/// The black dome in the middle of a face: 0.31 of the face, nearly flat on top.
fn hub() -> Profile {
    let rh = 0.216 * R;
    let mut p = Profile::new();
    for k in 0..=18 {
        let t = k as f32 / 18.0;
        p = p.line(rh * t, 6.6 * (1.0 - t.powi(5)) - 0.5 * t * t, 0, false);
    }
    p.sharp(rh, -1.0, 0).build()
}

/// The hood of a pod: a moulded shell with a thick curled lip, highest at noon, that runs out into the
/// ring near 9:30 and 2:35 (ref_01). Slots: the shell, its underside.
fn hood() -> Mesh {
    const ALONG: usize = 180;
    /// Lean of the shell from the lip back: the lip curls under, the crown goes over and away.
    const CROWN: [(f32, f32); 7] = [
        (0.0, -70.0),
        (0.05, -34.0),
        (0.12, 0.0),
        (0.24, 26.0),
        (0.42, 43.0),
        (0.72, 58.0),
        (1.0, 74.0),
    ];
    const ACROSS: usize = 26;
    let shape = fall(&CROWN, 1.0, ACROSS);
    let top = shape.iter().copied().fold(f32::MIN, f32::max);
    // Two superellipses: the lip and the far border.
    let curve = |a: f32, rx: f32, ry: f32, e: f32| {
        let (c, s) = (a.cos(), a.sin());
        [
            rx * R * c.signum() * c.abs().powf(2.0 / e),
            -ry * R * s.max(0.0).powf(2.0 / e),
        ]
    };
    let end = 14.4_f32.to_radians();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    const UNDER: usize = 6;
    let wide = UNDER + ACROSS + 2;
    for i in 0..=ALONG {
        let t = i as f32 / ALONG as f32;
        let a = end + (PI - 2.0 * end) * t;
        let (lip, far) = (curve(a, 1.01, 0.935, 2.35), curve(a, 1.12, 1.20, 1.85));
        // Both ends run out in a round wedge, a tenth of R wide (ref_01).
        let end = 1.0 - (t.min(1.0 - t) / 0.045).min(1.0);
        let full = (1.0 - end * end).max(0.0).sqrt().max(0.08);
        let far = [0, 1].map(|k| lip[k] + (far[k] - lip[k]) * full);
        let width = (far[0] - lip[0]).hypot(far[1] - lip[1]);
        // The sine of pi is a hair under 0, and a power of that is no number.
        let high = POD_Z + 2.0 + 44.0 * (PI * t).sin().max(0.0).powf(1.15);
        let l = lip[0].hypot(lip[1]).max(1e-6);
        // From behind the ring up to the lip, out of sight.
        for k in 0..UNDER {
            let t = k as f32 / UNDER as f32;
            let r = 1.05 * R + (l + 1.0 - 1.05 * R) * t;
            let z = POD_Z - 8.0 + (high - 5.0 - (POD_Z - 8.0)) * t;
            m.verts.push([lip[0] / l * r, lip[1] / l * r, z]);
        }
        for (k, z) in shape.iter().enumerate() {
            let t = k as f32 / ACROSS as f32;
            let at = |i: usize| lip[i] + (far[i] - lip[i]) * t;
            m.verts.push([at(0), at(1), high + (z - top) * width]);
        }
        m.verts.push([far[0], far[1], POD_Z - 150.0]);
    }
    for i in 0..ALONG {
        for k in 0..wide - 1 {
            let at = |i: usize, k: usize| (i * wide + k) as u32;
            m.faces
                .push(vec![at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)]);
            m.mats.push(u8::from(k < UNDER));
        }
    }
    m
}

/// The pebbles in the leather's tile of 512 px, as a lattice: each is 5.5 px long and 3.2 px wide, and its
/// long side falls 25 degrees to the right (measured on ref_02's hood). Whole numbers, or the tile would
/// not repeat.
pub const PEBBLES: [[i32; 2]; 2] = [[84, 39], [-68, 145]];

/// Black grained leather, computed: soft drawn-out pebbles that meet in narrow creases. Linear height, 0 in
/// a crease and 1 on a pebble; it repeats without a seam.
#[must_use]
pub fn leather_tile(size: usize, pebbles: [[i32; 2]; 2], seed: u32) -> Img {
    let [[a, b], [c, d]] = pebbles;
    let area = (a * d - b * c).max(1);
    let n = (area as f32).sqrt() as usize;
    let hash = |x: usize, y: usize, k: u32| -> f32 {
        let mut h = seed
            .wrapping_mul(0x9E37_79B9)
            .wrapping_add((x as u32).wrapping_mul(0x85EB_CA6B))
            .wrapping_add((y as u32).wrapping_mul(0xC2B2_AE35))
            .wrapping_add(k.wrapping_mul(0x27D4_EB2F));
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        h = h.wrapping_mul(0x297A_2D39);
        h ^= h >> 15;
        (h >> 8) as f32 / 16_777_215.0
    };
    // Smooth noise that repeats after `n` cells.
    let soft = |x: f32, y: f32, n: usize, k: u32| -> f32 {
        let (x, y) = (x * n as f32, y * n as f32);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (smoothstep(0.0, 1.0, x - i), smoothstep(0.0, 1.0, y - j));
        let at = |a: f32, b: f32| hash((a as usize) % n, (b as usize) % n, k);
        let (a, b) = (at(i, j), at(i + 1.0, j));
        let (c, d) = (at(i, j + 1.0), at(i + 1.0, j + 1.0));
        (a + (b - a) * u) * (1.0 - v) + (c + (d - c) * u) * v
    };
    // A pebble has the same numbers in every copy of the tile.
    let own = |i: i32, j: i32, k: u32| -> f32 {
        let (u, v) = ((d * i - b * j).div_euclid(area), (a * j - c * i).div_euclid(area));
        let (i, j) = (i - a * u - b * v, j - c * u - d * v);
        hash((i + 4096) as usize, (j + 4096) as usize, k)
    };
    Img::from_fn(size, size, 3, |px, py| {
        let (x, y) = ((px as f32 + 0.5) / size as f32, (py as f32 + 0.5) / size as f32);
        // The pebbles are drawn out of shape, or the grain reads as bubbles.
        let warp = |k: u32| (soft(x, y, n / 4, k) - 0.5) * 0.9 + (soft(x, y, n, k + 2) - 0.5) * 0.5;
        let gx = a as f32 * x + b as f32 * y + warp(11);
        let gy = c as f32 * x + d as f32 * y + warp(12);
        let (ci, cj) = (gx.floor() as i32, gy.floor() as i32);
        let (mut f1, mut f2, mut size) = (f32::MAX, f32::MAX, 0.0);
        for j in cj - 2..=cj + 2 {
            for i in ci - 2..=ci + 2 {
                let (qx, qy) = (i as f32 + 0.1 + 0.8 * own(i, j, 1), j as f32 + 0.1 + 0.8 * own(i, j, 2));
                let far = (qx - gx).hypot(qy - gy);
                if far < f1 {
                    (f2, f1, size) = (f1, far, own(i, j, 3));
                } else if far < f2 {
                    f2 = far;
                }
            }
        }
        let pebble = 1.0 - (f1 / f2.max(1e-6)).powf(1.5);
        let v = 0.88 * pebble * (0.70 + 0.30 * size) + 0.12 * soft(x, y, 2 * n, 21);
        let v = v * (0.84 + 0.32 * soft(x, y, n / 7, 22));
        let v = img::srgb_encode(v.clamp(0.0, 1.0));
        [v, v, v, 0.0]
    })
}

/// The finishes. Each neighbour has one of its own, so that no two parts melt into each other.
struct Finish {
    leather: Mat,
    shell: Mat,
    metal: Mat,
    wall: Mat,
    rim: Mat,
    lens: Mat,
    ring: Mat,
    crest: Mat,
    lip: Mat,
    step: Mat,
    void: Mat,
    face: Mat,
    hub: Mat,
}

impl Finish {
    fn new(grain: &Path) -> Self {
        let grain = grain.to_string_lossy().into_owned();
        let skin = |name: &str, c: f32, rough: f32, tile: f32, high: f32| {
            mat::leather([c; 3], high)
                .named(name)
                .rough(rough)
                .set("texture", grain.as_str())
                .set("tile_px", tile)
                .set("tint", serde_json::json!([c, c * 0.985, c * 0.97]))
                .set("sheen", 0.0)
        };
        let plastic = |name: &str, c: f32, rough: f32| mat::matte([c, c, c * 1.03]).named(name).rough(rough);
        Self {
            leather: skin("leather", 0.050, 0.40, 512.0, 1.6),
            shell: skin("shell", 0.040, 0.36, 256.0, 0.8),
            metal: mat::machined_alu()
                .named("metal")
                .color([0.42, 0.416, 0.41])
                .rough(0.27)
                .set("grain", 0.8),
            // On ref_02 the walls are under 0.001 down into the corners.
            wall: plastic("wall", 0.008, 0.55).set("spec", 0.10),
            rim: mat::polished([0.34, 0.34, 0.35]).named("rim").rough(0.14),
            lens: plastic("lens", 0.0, 0.5).set("spec", 0.0),
            ring: mat::machined_alu()
                .named("ring")
                .color([0.24, 0.242, 0.248])
                .rough(0.32)
                .set("grain", 1.0),
            crest: mat::polished([0.34, 0.342, 0.35]).named("crest").rough(0.15),
            lip: mat::polished([0.22, 0.22, 0.225]).named("step_lip").rough(0.18),
            step: mat::machined_alu()
                .named("step")
                .color([0.11, 0.11, 0.113])
                .rough(0.36)
                .set("grain", 0.8),
            void: mat::matte([0.004; 3]).named("void").set("spec", 0.0),
            face: plastic("face", 0.040, 0.60),
            hub: plastic("hub", 0.030, 0.34),
        }
    }
}

/// The plate's exposure. It stands one stop over [`Rig::film`]'s: nearly all of this plate is black leather and
/// plastic, and the knee of `ship::film` holds the thin metal under the caps.
const STOPS: f32 = -3.5;

/// A pane of light `wide` x `high` degrees across, seen from the dial. `shown` is what a mirror shows of
/// it on the finished plate.
fn pane(name: &'static str, [az, el]: [f32; 2], across: [f32; 2], shown: f32) -> Light {
    let d = 4.84 * FRAME[2];
    let size = across.map(|a| 2.0 * d * (0.5 * a).to_radians().tan());
    let power = shown * 2f32.powf(-STOPS) * size[0] * size[1] / (PI * d * d);
    Light {
        size,
        ..Light::soft(name, az, el, d, 0.0, power)
    }
}

/// The light of the real cabin (ref_01, ref_02). The windscreen stands behind the dash: it lights the
/// hoods' crowns, the leather's far side and the top of the metal line. One broad key comes from the upper
/// left, a paler one from the right, and the cabin below is dark.
fn cabin() -> Rig {
    Rig {
        lights: vec![
            // Over the left slope of the metal line, so that this is the brightest part of it (ref_02), and
            // every ring gleams round 5 o'clock. The core gives each gleam a middle.
            pane("key", [-118.0, 36.0], [50.0, 40.0], 1.05).tint([1.0, 0.98, 0.95]),
            pane("core", [-118.0, 37.0], [14.0, 12.0], 0.70).tint([1.0, 0.98, 0.95]),
            // The windscreen and the two side windows, behind the dash.
            pane("screen", [-95.0, -28.0], [84.0, 22.0], 1.60).tint([0.95, 0.975, 1.0]),
            pane("window_l", [-165.0, -18.0], [46.0, 20.0], 0.60).tint([0.95, 0.975, 1.0]),
            pane("window_r", [-20.0, -18.0], [46.0, 20.0], 0.45).tint([0.95, 0.975, 1.0]),
            pane("right", [-58.0, 32.0], [34.0, 30.0], 1.15),
            // Only the lens rim mirrors this one: its left side in full, its top and bottom less, its right
            // side not at all.
            pane("lens", [10.0, 74.0], [24.0, 20.0], 0.15),
            // Level faces: the pods' print and the hubs stay black, not empty.
            pane("roof", [-90.0, 82.0], [60.0, 40.0], 0.06),
            pane("floor", [90.0, 4.0], [90.0, 14.0], 0.60),
            pane("left_door", [180.0, 2.0], [40.0, 12.0], 0.05),
            pane("right_door", [0.0, 2.0], [40.0, 12.0], 0.05),
        ],
        exposure: STOPS,
        hdri: 0.03,
        ..Rig::film(FRAME[2])
    }
}

/// The whole housing in one scene. `grain` is the file of [`leather_tile`].
#[must_use]
pub fn scene(grain: &Path, scale: f32, samples: u32) -> Scene {
    let [x, y, w, h] = FRAME;
    let mut s = Scene::new("z_nismo_sport_housing", Frame::rect(x, y, w, h).scaled(scale));
    let f = Finish::new(grain);
    let [skin, seats] = dash_top();
    s.add(Part::mesh("dash_top", [0.0; 2], 0.0, skin, vec![f.leather.clone()]));
    s.add(Part::mesh("seats", [0.0; 2], 0.0, seats, vec![f.void.clone()]));
    s.add(Part::mesh("gap", [0.0; 2], 0.0, gap_floor(), vec![f.void.clone()]));
    let metal = vec![f.metal.clone(), f.void.clone()];
    s.add(Part::mesh("metal_line", [0.0; 2], 0.0, metal_line(), metal));
    s.add(Part::mesh("wall", [0.0; 2], 0.0, wall(), vec![f.wall.clone()]));
    s.add(Part::mesh("lens_rim", [0.0; 2], 0.0, lens_rim(), vec![f.rim.clone()]));
    s.add(Part::extrude(
        "lens",
        outline(&LENS, 0.0),
        LENS_Z - 8.0,
        6.0,
        0.0,
        f.lens.clone(),
    ));
    let (shell, turned, cap) = (hood(), ring(), hub());
    for (i, &x) in PODS.iter().enumerate() {
        let at = [x, POD_Y];
        let turned_mats = [&f.ring, &f.crest, &f.void, &f.lip, &f.step, &f.void];
        s.add(Part::lathe(
            &format!("ring_{i}"),
            at,
            POD_Z,
            turned.clone(),
            turned_mats.map(Clone::clone).to_vec(),
        ));
        s.add(Part::face(&format!("face_{i}"), at, FACE_Z, 0.66 * R, f.face.clone()));
        s.add(Part::lathe(
            &format!("hub_{i}"),
            at,
            FACE_Z,
            cap.clone(),
            vec![f.hub.clone()],
        ));
        let hood_mats = vec![f.shell.clone(), f.void.clone()];
        s.add(Part::mesh(&format!("hood_{i}"), at, 0.0, shell.clone(), hood_mats));
    }
    s.rig = cabin().at(0.0, -40.0, 60.0);
    s.eye = Some([0.0, -40.0, 1300.0]);
    s.samples = samples;
    s.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    s
}

/// The screen's ring of light alone, on the same housing: what it throws on the lens rim, the wall and
/// the metal line. The dash draws it in the ring's own colour, as strong as the ring is.
#[must_use]
pub fn spill(grain: &Path, scale: f32, samples: u32) -> Scene {
    let mut s = scene(grain, scale, samples).light_pass();
    let glow = mat::emissive([1.0; 3], 1.0).named("glow");
    let (at, r) = ([0.0, 58.0], 148.0);
    s.add(Part::ring("light_ring", at, LENS_Z, r * 0.985, r * 1.02, 1.0, glow).unseen());
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(m: &Mesh) -> [[f32; 2]; 3] {
        [0, 1, 2].map(|k| {
            let v = m.verts.iter().map(|v| v[k]);
            [v.clone().fold(f32::MAX, f32::min), v.fold(f32::MIN, f32::max)]
        })
    }

    #[test]
    fn every_part_stays_inside_the_cockpit_envelope() {
        let [skin, seats] = dash_top();
        for (name, m) in [
            ("dash top", skin),
            ("seats", seats),
            ("metal", metal_line()),
            ("wall", wall()),
        ] {
            let [x, y, z] = bounds(&m);
            assert!(x[0] >= -720.0 && x[1] <= 720.0, "{name}: x {x:?}");
            assert!(y[0] >= -320.0 && y[1] <= 240.0, "{name}: y {y:?}");
            assert!(m.verts.iter().flatten().all(|v| v.is_finite()), "{name}");
            assert!(z[1] <= POD_Z + 50.0, "{name}: z {z:?}");
        }
        let [x, y, _] = bounds(&hood());
        assert!(x[0] + PODS[0] >= -720.0 && y[0] + POD_Y >= -320.0, "hood {x:?} {y:?}");
    }

    /// A number that is none goes into the scene's file as `null`, and Blender stops there.
    #[test]
    fn every_number_of_the_scenes_is_one() {
        let grain = Path::new("leather.png");
        for s in [scene(grain, 1.0, 1), spill(grain, 1.0, 1)] {
            let text = s.to_json(Path::new("out")).to_string();
            let at = text.find("null").map(|i| &text[i.saturating_sub(80)..i + 4]);
            assert!(at.is_none(), "{at:?}");
        }
    }

    #[test]
    fn the_metal_line_is_ref_02s_width_and_crests_at_one_height() {
        assert!((metal_width([0.0, -135.0], [0.0, -1.0]) - 5.2).abs() < 0.1);
        assert!(metal_width([480.0, -84.0], [0.353, -0.935]) > 9.5);
        assert!((metal_width([600.0, 80.0], [1.0, 0.0]) - 7.0).abs() < 0.1);
        let [_, _, z] = bounds(&metal_line());
        assert!((z[1] - EDGE_Z).abs() < 1e-3, "{z:?}");
    }

    #[test]
    fn the_hoods_lip_leaves_the_scale_free() {
        // The scale's arc is printed at 0.64 R; the lip hangs 0.935 R over the centre at noon.
        let lip = hood()
            .verts
            .iter()
            .filter(|v| v[0].abs() < 2.0 && v[2] > POD_Z + 30.0)
            .map(|v| -v[1])
            .fold(f32::MAX, f32::min);
        assert!((lip / R - 0.935).abs() < 0.02, "{}", lip / R);
    }

    #[test]
    fn the_leather_repeats_without_a_seam() {
        let t = leather_tile(256, [[21, 10], [-17, 36]], 5704);
        assert!(img::tile_seam_score(&t) < 1.3, "{}", img::tile_seam_score(&t));
        let mean = t.data.iter().sum::<f32>() / t.data.len() as f32;
        assert!((0.4..0.9).contains(&mean), "{mean}");
    }

    /// Writes the look test's files: `ZN_LOOK=<folder> cargo test -p asset-forge zz_look -- --ignored`.
    /// One light to a picture, so that their balance can be settled afterwards without the card.
    #[test]
    #[ignore = "writes the look test's scene files"]
    fn zz_look() {
        let Ok(dir) = std::env::var("ZN_LOOK") else { return };
        let dir = std::path::PathBuf::from(dir);
        let grain = dir.join("leather.png");
        img::save_png(&leather_tile(1024, PEBBLES, 5704), &grain, true, true).unwrap();
        // One rig for each light, and the surroundings alone as the last.
        let apart = |s: &Scene| -> Vec<Rig> {
            let (mut dark, mut world) = (s.rig.clone(), s.rig.clone());
            dark.hdri = 0.0;
            world.lights.clear();
            let one = |l: &crate::hero::rig::Light| {
                let mut one = dark.clone();
                one.lights = vec![l.clone()];
                one
            };
            dark.lights.iter().map(one).chain([world]).collect()
        };
        let write = |name: &str, s: &Scene, lamps: bool| {
            let mut v = s.to_json(&dir.join(name));
            if lamps {
                v["rigs"] = apart(s).iter().map(Rig::to_json).collect();
            }
            let text = serde_json::to_string(&v).unwrap();
            std::fs::write(dir.join(format!("look_{name}.json")), &text).unwrap();
            text
        };
        let mut s = scene(&grain, 1.0, 96);
        let all = write("a_lamps", &s, true) + &write("b_spill", &spill(&grain, 1.0, 96), false);
        // One script for both, with every option that either of them uses.
        let script = crate::blender::source(&crate::hero::bpy::script_for(&all));
        std::fs::write(dir.join("look.py"), script).unwrap();
        // The same lights on the processor: their balance is settled there first.
        let lamps = dir.join("sketch_lamps");
        std::fs::create_dir_all(&lamps).unwrap();
        for (i, rig) in apart(&s).into_iter().enumerate() {
            s.rig = rig;
            let im = crate::hero::sketch::draw(&s).unwrap();
            img::save_png(&im, &lamps.join(format!("beauty_{i}.png")), true, true).unwrap();
        }
        let names: Vec<_> = cabin().lights.iter().map(|l| l.name).chain(["room"]).collect();
        std::fs::write(lamps.join("lamps.txt"), names.join("\n")).unwrap();
    }
}
