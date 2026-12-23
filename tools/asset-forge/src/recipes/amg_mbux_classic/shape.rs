//! The shape of AmgMbuxClassic's display: the metal frame with the dark wall that leads down to the
//! cover glass, the glass with a hole for each dial, the dials' rims with the wells under them, and
//! the needle. The outline is the one TJX's own picture and photo 01 show: a shoulder over each dial,
//! a dip between them and a straight foot.
//!
//! Local px round the cockpit anchor (a rim's and the needle's round the dial's centre), y down, z up
//! from the display's picture.
use super::{ramp, SPEEDO_AT, TACH_AT};
use crate::hero::geom::Mesh;
use crate::img::smoothstep;
use std::f32::consts::{FRAC_PI_2, PI};

/// The frame's outer edge: how far its two ends stand from the middle, its top over a dial and in the
/// dip between the dials, and its foot.
const END: f32 = 718.0;
const TOP: f32 = -318.0;
const DIP: f32 = -277.0;
const FOOT: f32 = 239.6;
/// Where the top leaves a shoulder and where it reaches the dip (px from the middle).
const SLOPE: [f32; 2] = [316.0, 196.0];
/// Each end is a quarter of a superellipse of this power, above and below a line that lies this much
/// under the dials' middle.
const LOBE: f32 = 2.5;
const LOBE_DOWN: f32 = 3.0;
/// The outline's corners are smoothed over this many px, and its stations stand this far apart.
const SOFT: f32 = 17.0;
const STEP: f32 = 2.0;

/// The width of the metal and of the wall inside it, by the degrees round the nearer dial from
/// 12 o'clock towards the display's end: both swell into the corners, so the light runs along them.
const WIDTHS: [(f32, [f32; 2]); 12] = [
    (-60.0, [16.0, 5.0]),
    (-20.0, [17.0, 5.0]),
    (0.0, [17.5, 5.0]),
    (45.0, [23.5, 19.0]),
    (90.0, [27.0, 8.0]),
    (135.0, [29.5, 19.0]),
    (180.0, [21.0, 11.0]),
    (205.0, [18.0, 6.0]),
    (260.0, [16.0, 3.0]),
    (300.0, [16.0, 5.0]),
    (340.0, [17.0, 5.0]),
    (360.0, [17.5, 5.0]),
];
/// Both widths in the middle of the foot, where the logo needs the room, and from where to where
/// (px from the middle) they get there.
const FOOT_WIDTHS: [f32; 2] = [15.0, 2.0];
const FOOT_AT: [f32; 2] = [330.0, 200.0];
/// The widths change over about this many px.
const WIDTH_SOFT: f32 = 40.0;

/// The metal's height, how deep its outer side rolls down and over which share of its width, how
/// steeply its face leans towards the glass at the end (degrees), and the polished edge there: its
/// width and its fall (degrees).
const METAL_TOP: f32 = 38.0;
const ROLL_DEPTH: f32 = 13.0;
const ROLL: f32 = 0.44;
const LEAN: f32 = 19.0;
const POLISH: [f32; 2] = [2.3, 30.0];
/// The dark joint between the metal and the wall, and the height of the wall's foot.
const JOINT: f32 = 1.45;
const WALL_FOOT: f32 = 11.0;
/// The glass's top, and the width of its ground edge with the joint outside it.
pub(super) const GLASS_TOP: f32 = 10.0;
const GLASS_EDGE: f32 = 4.9;

/// Slots of the frame's mesh: the satin metal, its polished edge, the joints, the wall, the glass's edge.
pub(super) const METAL: u8 = 0;
pub(super) const POLISHED: u8 = 1;
pub(super) const DARK: u8 = 2;
pub(super) const WALL: u8 = 3;
pub(super) const EDGE: u8 = 4;

/// Slots of a rim's mesh: the well's wall, the ledge, the polished lip, the turned land, the polished
/// chamfer, and the dark glass rod of the small gauge.
pub(super) const WELL: u8 = 0;
pub(super) const LEDGE: u8 = 1;
pub(super) const LIP: u8 = 2;
pub(super) const LAND: u8 = 3;
pub(super) const CHAMFER: u8 = 4;
pub(super) const ROD: u8 = 5;

/// The well's floor, and its wall: where it ends at the top (px from the dial's centre) and how wide
/// it shows, least towards the light and most on the far side ([`FAR`], degrees from 12 o'clock),
/// where the driver looks at it.
pub(super) const FLOOR: f32 = -12.2;
/// The floor's disc reaches this far under the wall (px from the dial's centre).
pub(super) const FACE: f32 = 218.0;
const WELL_TOP: f32 = 216.6;
const WELL_WIDE: [f32; 2] = [2.6, 5.3];
const FAR: f32 = 135.0;
/// The rim's bands from the well outwards (px from the dial's centre): the lip from here to there, the
/// land's outer edge, and the hole in the cover glass.
const LIP_AT: [f32; 2] = [217.4, 222.3];
const LAND_END: f32 = 230.4;
pub(super) const HOLE: f32 = 233.4;
/// The small gauge in the rim's open foot: where it ends (degrees either side of 6 o'clock), its three
/// inner marks, and the rod its light stands on: its middle and its half width.
const GAUGE: f32 = 32.8;
const MARKS: [(f32, f32); 5] = [(-GAUGE, 0.50), (-16.4, 0.30), (0.0, 0.42), (16.4, 0.30), (GAUGE, 0.50)];
const ROD_AT: [f32; 2] = [221.0, 2.75];
/// Degrees between two stations of a rim.
const RIM_STEP: f32 = 0.25;

/// A point of a line that a section is swept along, and the way the section runs from there.
#[derive(Debug, Clone, Copy)]
struct Station {
    at: [f32; 2],
    way: [f32; 2],
}

/// One band of a section: its material slot, and its points as (px along the way, height).
type Band = (u8, Vec<(f32, f32)>);

/// Sweeps a section along `line`. Every station has the same bands with the same number of points.
fn swept(line: &[Station], closed: bool, section: impl Fn(usize) -> Vec<Band>) -> Mesh {
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let sections: Vec<Vec<Band>> = (0..line.len()).map(section).collect();
    let n = line.len() as u32;
    let bands = sections.first().map_or(0, Vec::len);
    for b in 0..bands {
        let base = mesh.verts.len() as u32;
        let (slot, row) = (sections[0][b].0, sections[0][b].1.len() as u32);
        for (s, section) in line.iter().zip(&sections) {
            let on = |&(d, z): &(f32, f32)| [s.at[0] + s.way[0] * d, s.at[1] + s.way[1] * d, z];
            mesh.verts.extend(section[b].1.iter().map(on));
        }
        for i in 0..n - u32::from(!closed) {
            let (p, q) = (base + i * row, base + (i + 1) % n * row);
            for k in 0..row - 1 {
                mesh.faces.push(vec![p + k, q + k, q + k + 1, p + k + 1]);
                mesh.mats.push(slot);
            }
        }
    }
    mesh
}

/// A closed run of values, smoothed by a Gaussian of `sigma` samples.
fn smoothed<const N: usize>(run: &[[f32; N]], sigma: f32) -> Vec<[f32; N]> {
    let n = run.len();
    let reach = ((4.0 * sigma).ceil() as usize).min(n.saturating_sub(1));
    let weights: Vec<f32> = (0..=reach).map(|k| (-0.5 * (k as f32 / sigma).powi(2)).exp()).collect();
    let total = 2.0 * weights.iter().sum::<f32>() - weights[0];
    (0..n)
        .map(|i| {
            std::array::from_fn(|c| {
                let pair = |k: usize| run[(i + k) % n][c] + run[(i + n - k) % n][c];
                let sum: f32 = weights.iter().enumerate().map(|(k, w)| w * pair(k)).sum();
                (sum - weights[0] * run[i][c]) / total
            })
        })
        .collect()
}

/// A closed line cut into even steps of about `step` px.
fn evenly(line: &[[f32; 2]], step: f32) -> Vec<[f32; 2]> {
    let side = |i: usize| (line[i], line[(i + 1) % line.len()]);
    let len = |i: usize| {
        let (a, b) = side(i);
        (b[0] - a[0]).hypot(b[1] - a[1])
    };
    let total: f32 = (0..line.len()).map(len).sum();
    let count = (total / step).round().max(3.0) as usize;
    let (mut i, mut past) = (0, 0.0);
    (0..count)
        .map(|k| {
            let want = total * k as f32 / count as f32;
            while i + 1 < line.len() && past + len(i) < want {
                past += len(i);
                i += 1;
            }
            let (a, b) = side(i);
            let t = ((want - past) / len(i).max(1e-6)).clamp(0.0, 1.0);
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        })
        .collect()
}

/// The frame's outer edge from its right end over the top, so that a section runs inwards.
fn outline() -> Vec<Station> {
    const QUARTER: usize = 200;
    let y0 = SPEEDO_AT[1] + LOBE_DOWN;
    // A quarter of an end: from the end itself (0) to over or under the dial (1).
    let lobe = |side: f32, reach: f32, i: usize| {
        let (s, c) = (FRAC_PI_2 * i as f32 / (QUARTER - 1) as f32).sin_cos();
        let round = |v: f32| v.max(0.0).powf(2.0 / LOBE);
        [
            side * (TACH_AT[0] + (END - TACH_AT[0]) * round(c)),
            y0 + reach * round(s),
        ]
    };
    let (up, down) = (TOP - y0, FOOT - y0);
    let [from, to] = SLOPE;
    let mut line: Vec<[f32; 2]> = (0..QUARTER).map(|i| lobe(1.0, up, i)).collect();
    line.extend([[from, TOP], [to, DIP], [-to, DIP], [-from, TOP]]);
    line.extend((0..QUARTER).rev().map(|i| lobe(-1.0, up, i)));
    line.extend((0..QUARTER).map(|i| lobe(-1.0, down, i)));
    line.extend((0..QUARTER).rev().map(|i| lobe(1.0, down, i)));
    let line = evenly(&smoothed(&evenly(&line, 1.0), SOFT), STEP);
    let n = line.len();
    (0..n)
        .map(|i| {
            let (a, b) = (line[(i + n - 1) % n], line[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy).max(1e-6);
            Station {
                at: line[i],
                way: [dy / len, -dx / len],
            }
        })
        .collect()
}

/// The width of the metal and of the wall at every station of the outline.
fn widths(line: &[Station]) -> Vec<[f32; 2]> {
    let at = |s: &Station| {
        let ([x, y], side) = (s.at, s.at[0].signum());
        let round = (x * side - TACH_AT[0]).atan2(SPEEDO_AT[1] + LOBE_DOWN - y).to_degrees();
        let wide = ramp(&WIDTHS, round.rem_euclid(360.0));
        // Where the frame's edge is its foot, near the middle.
        let foot = smoothstep(FOOT_AT[0], FOOT_AT[1], x.abs()) * smoothstep(-0.6, -0.9, s.way[1]);
        [0, 1].map(|i| wide[i] + (FOOT_WIDTHS[i] - wide[i]) * foot)
    };
    let wide: Vec<[f32; 2]> = line.iter().map(at).collect();
    smoothed(&wide, WIDTH_SOFT / STEP)
}

/// How far the frame reaches in from its outer edge, to where the flat glass begins.
fn depth([metal, wall]: [f32; 2]) -> f32 {
    metal + POLISH[0] + JOINT + wall + GLASS_EDGE
}

/// The frame's section from its outer edge inwards.
fn frame_section([metal, wall]: [f32; 2]) -> Vec<Band> {
    // A broad roll, then a face that leans more and more towards the glass.
    const ROUND: usize = 21;
    const FACE: usize = 25;
    let roll = ROLL * metal;
    let turn = |i: usize| {
        let (s, c) = (8.0 + 82.0 * i as f32 / ROUND as f32).to_radians().sin_cos();
        (roll * (1.0 - c), METAL_TOP - ROLL_DEPTH * (1.0 - s))
    };
    let start = turn(0).0;
    let mut face: Vec<(f32, f32)> = (0..ROUND)
        .map(turn)
        .map(|(d, z)| ((d - start) * roll / (roll - start), z))
        .collect();
    let step = (metal - roll) / FACE as f32;
    let fall = |i: usize| LEAN.to_radians().tan() * smoothstep(0.0, 1.0, i as f32 / FACE as f32).powf(0.8);
    let mut z = METAL_TOP;
    face.push((roll, z));
    for i in 0..FACE {
        z -= (fall(i) + fall(i + 1)) * 0.5 * step;
        face.push((roll + step * (i + 1) as f32, z));
    }
    let (cut, low) = (metal + POLISH[0], z - POLISH[0] * POLISH[1].to_radians().tan());
    let (w0, w1, wall_top) = (cut + JOINT, cut + JOINT + wall, low - 3.4);
    let sunk = |t: f32| (w0 + wall * t, WALL_FOOT + (wall_top - WALL_FOOT) * (1.0 - t).powf(1.6));
    vec![
        (METAL, face),
        (POLISHED, vec![(metal, z), (cut, low)]),
        (
            DARK,
            vec![
                (cut, low),
                (cut + 0.3, low - 5.0),
                (cut + 1.3, low - 5.0),
                (w0, wall_top),
            ],
        ),
        (WALL, (0..15).map(|i| sunk(i as f32 / 14.0)).collect()),
        (DARK, vec![(w1, WALL_FOOT), (w1 + 0.15, 4.0), (w1 + 1.0, 4.0)]),
        (
            EDGE,
            vec![
                (w1 + 1.0, 4.0),
                (w1 + 1.15, 7.4),
                (w1 + 1.6, 8.35),
                (w1 + 4.4, 9.9),
                (w1 + GLASS_EDGE, GLASS_TOP),
            ],
        ),
    ]
}

/// The frame: its metal, the wall down to the glass and the glass's ground edge.
pub(super) fn frame() -> Mesh {
    let line = outline();
    let wide = widths(&line);
    swept(&line, true, |i| frame_section(wide[i]))
}

/// The line where the flat glass begins, round the display from its right end over the top.
pub(super) fn opening() -> Vec<[f32; 2]> {
    let line = outline();
    let inner = |(s, w): (&Station, [f32; 2])| [0, 1].map(|c| s.at[c] + s.way[c] * depth(w));
    line.iter().zip(widths(&line)).map(inner).collect()
}

/// The cover glass's flat top with a hole for each dial: two pieces that meet on the line through the
/// dials' middles.
pub(super) fn glass() -> Mesh {
    const HALF: usize = 360;
    let y0 = SPEEDO_AT[1];
    let mut line = opening();
    let first = line.iter().position(|p| p[1] < y0).unwrap_or(0);
    line.rotate_left(first);
    let split = line.partition_point(|p| p[1] < y0);
    // Half a hole from its left to its right, over (-1) or under (1) the middle.
    let hole = |at: [f32; 2], side: f32| {
        (0..=HALF).map(move |i| {
            let (s, c) = (PI * i as f32 / HALF as f32).sin_cos();
            [at[0] - HOLE * c, at[1] + side * HOLE * s]
        })
    };
    let ends = [line[split][0], line[0][0]].map(|x| [x, y0]);
    let middle = |side: f32| -> Vec<[f32; 2]> {
        let holes = hole(SPEEDO_AT, side).chain(hole(TACH_AT, side));
        [ends[0]].into_iter().chain(holes).chain([ends[1]]).collect()
    };
    let upper = line[..split].iter().copied().chain(middle(-1.0)).collect::<Vec<_>>();
    let lower = line[split..].iter().copied().chain(middle(1.0).into_iter().rev());
    let mut mesh = Mesh::default();
    for piece in [upper, lower.collect()] {
        let base = mesh.verts.len() as u32;
        mesh.faces.push((base..base + piece.len() as u32).collect());
        mesh.mats.push(0);
        mesh.verts.extend(piece.iter().map(|&[x, y]| [x, y, GLASS_TOP]));
    }
    mesh
}

/// The way out from a dial's centre, `deg` from 12 o'clock.
fn out(deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [s, -c]
}

/// Where the well's floor ends, `deg` from 12 o'clock.
pub(super) fn well_foot(deg: f32) -> f32 {
    let far = 0.5 + 0.5 * (deg - FAR).to_radians().cos();
    WELL_TOP - WELL_WIDE[0] - (WELL_WIDE[1] - WELL_WIDE[0]) * far
}

/// A rim's section `deg` from 12 o'clock, from the well outwards: the wall, a dark ledge, a polished lip
/// that looks into the well, a turned land that falls away outwards, and a polished chamfer down to the
/// glass. In the open foot a dark channel with a glass rod takes the lip's place.
fn rim_section(deg: f32, gauge: bool) -> Vec<Band> {
    let tan = |deg: f32| deg.to_radians().tan();
    let foot = well_foot(deg);
    let [l0, l1] = LIP_AT;
    let wall = |i: usize| {
        let t = i as f32 / 8.0;
        (foot + (WELL_TOP - foot) * t, FLOOR + 20.7 * t.powf(0.8))
    };
    let mut bands = vec![
        (WELL, (0..9).map(wall).collect()),
        (LEDGE, vec![(WELL_TOP, 8.5), (WELL_TOP + 0.7, 8.7), (l0, 10.2)]),
    ];
    // The lip rises from 32 degrees at the well to 24, rolls over within 1 px, and the land falls from
    // 9 degrees to 15.
    let step = (l1 - l0 - 0.25) / 6.0;
    let mut z = 10.65;
    let mut lip = vec![(l0, 10.2), (l0 + 0.25, z)];
    for k in 0..6 {
        z += step * tan(32.0 - 8.0 * (k as f32 + 0.5) / 6.0);
        lip.push((l0 + 0.25 + step * (k + 1) as f32, z));
    }
    let crest = |x: f32| z + tan(24.0) * x - (tan(24.0) + tan(9.0)) * x * x * 0.5;
    lip.extend((1..=6).map(|k| k as f32 / 6.0).map(|x| (l1 + x, crest(x))));
    let (start, mut z) = (l1 + 1.0, crest(1.0));
    let step = (LAND_END - start) / 7.0;
    let mut land = vec![(start, z)];
    for k in 0..7 {
        z -= step * tan(9.0 + 6.0 * (k as f32 + 0.5) / 7.0);
        land.push((start + step * (k + 1) as f32, z));
    }
    if gauge {
        let [middle, half] = ROD_AT;
        let round = |i: usize| {
            let (s, c) = (2.0 + 176.0 * i as f32 / 20.0).to_radians().sin_cos();
            (middle - half * c, 9.2 + 4.4 * s)
        };
        bands.push((LEDGE, vec![(l0, 10.2), (l0 + 0.15, 6.4), (224.3, 6.4), (224.5, 13.6)]));
        bands.push((ROD, (0..=20).map(round).collect()));
        land.retain(|&(r, _)| r > 224.6);
        let next = land.first().map_or(13.6, |&(_, z)| z);
        land.splice(0..0, [(224.5, 13.6), (224.75, next + 0.02)]);
    } else {
        bands.push((LIP, lip));
    }
    bands.push((LAND, land));
    let (r, cut) = (LAND_END, z - 1.2 * tan(27.0));
    bands.push((
        CHAMFER,
        vec![
            (r, z),
            (r + 1.2, cut),
            (r + 2.4, cut - 1.2 * tan(33.0)),
            (r + 2.7, z - 2.6),
            (r + 2.8, 8.0),
        ],
    ));
    bands
}

/// The rim round a dial, open or with the gauge's channel from 6 o'clock to either side.
fn rim_part(from: f32, to: f32, gauge: bool) -> Mesh {
    let steps = ((to - from) / RIM_STEP).round().max(1.0) as usize;
    let deg = |i: usize| from + (to - from) * i as f32 / steps as f32;
    let line: Vec<Station> = (0..=steps)
        .map(|i| Station {
            at: [0.0, 0.0],
            way: out(deg(i)),
        })
        .collect();
    swept(&line, false, |i| rim_section(deg(i), gauge))
}

/// The rim round a dial and the wall of the well under it.
pub(super) fn rim() -> Mesh {
    rim_part(GAUGE - 180.0, 180.0 - GAUGE, false)
}

/// Its open foot, where the small gauge stands.
pub(super) fn rim_foot() -> Mesh {
    rim_part(180.0 - GAUGE, 180.0 + GAUGE, true)
}

/// The gauge's marks: five metal bridges over its channel.
pub(super) fn marks() -> Mesh {
    const OVER: [(f32, f32); 5] = [(217.4, 9.0), (217.7, 12.2), (221.0, 13.4), (224.3, 13.6), (224.5, 10.0)];
    let mut mesh = Mesh::default();
    for (deg, half) in MARKS {
        let base = mesh.verts.len() as u32;
        for (r, z) in OVER {
            for side in [-half, half] {
                let [x, y] = out(180.0 + deg + side);
                mesh.verts.push([r * x, r * y, z]);
            }
        }
        mesh.faces
            .extend((0..4).map(|k| [0, 1, 3, 2].map(|j| base + 2 * k + j).to_vec()));
        mesh.faces
            .extend([0, 1].map(|side| (0..5).map(|k| base + 2 * k + side).collect()));
        mesh.mats.extend([LIP; 6]);
    }
    mesh
}

/// A flat disc, `r` px round the dial's centre: the well's floor.
pub(super) fn disc(r: f32) -> Mesh {
    const SIDES: u32 = 720;
    Mesh {
        verts: (0..SIDES)
            .map(|i| out(-(i as f32) * 360.0 / SIDES as f32))
            .map(|[x, y]| [r * x, r * y, 0.0])
            .collect(),
        faces: vec![(0..SIDES).collect()],
        mats: vec![0],
        smooth: false,
    }
}

/// Where the needle's blade starts and ends, seen from the pivot (px), and its half width there.
pub(super) const BLADE: [f32; 2] = [84.0, 209.0];
const BLADE_HALF: [f32; 2] = [3.7, 2.0];
/// The blade's section: half width (share), height (share) from its left edge to its right one, and how
/// high it stands at its foot and at its tip (px).
const FACETS: [[f32; 2]; 6] = [
    [-1.0, 0.0],
    [-0.94, 0.35],
    [-0.36, 1.0],
    [0.36, 1.0],
    [0.94, 0.35],
    [1.0, 0.0],
];
const BLADE_HIGH: [f32; 2] = [4.0, 2.8];

/// The needle's blade, pointing up: five flat facets, ground to a point.
pub(super) fn blade() -> Mesh {
    const ROWS: usize = 60;
    let row = |half: f32, y: f32, high: f32| FACETS.map(|[x, z]| [x * half, y, z * high]);
    let between = |[a, b]: [f32; 2], t: f32| a + (b - a) * t;
    let mut rows: Vec<[[f32; 3]; 6]> = (0..=ROWS)
        .map(|i| {
            let t = i as f32 / ROWS as f32;
            row(between(BLADE_HALF, t), -between(BLADE, t), between(BLADE_HIGH, t))
        })
        .collect();
    rows.push(row(BLADE_HALF[1] * 0.55, -BLADE[1] - 1.6, BLADE_HIGH[1] * 0.4));
    // Each facet has points of its own, so the edges between them stay crisp.
    let mut m = Mesh::default();
    for f in 0..FACETS.len() - 1 {
        let first = m.verts.len() as u32;
        m.verts.extend(rows.iter().flat_map(|r| [r[f], r[f + 1]]));
        for i in 0..rows.len() as u32 - 1 {
            let a = first + 2 * i;
            m.faces.push(vec![a, a + 1, a + 3, a + 2]);
            m.mats.push(0);
        }
    }
    m
}

/// What lights the face under the needle: a strip along it.
pub(super) fn line() -> Mesh {
    let (from, to, foot, tip) = (-120.0, -200.0, 1.0, 1.2);
    Mesh {
        verts: vec![[-foot, from, 0.0], [foot, from, 0.0], [tip, to, 0.0], [-tip, to, 0.0]],
        faces: vec![vec![0, 1, 2, 3]],
        mats: vec![0],
        smooth: false,
    }
}

/// A ball, `r` px round its middle.
pub(super) fn ball(r: f32) -> Mesh {
    const ROUND: u32 = 16;
    const UP: u32 = 8;
    let verts = (0..=UP)
        .flat_map(|i| {
            let (sin, cos) = (PI * i as f32 / UP as f32).sin_cos();
            (0..ROUND).map(move |j| {
                let (y, x) = (2.0 * PI * j as f32 / ROUND as f32).sin_cos();
                [r * sin * x, r * sin * y, r * cos]
            })
        })
        .collect();
    let faces: Vec<Vec<u32>> = (0..UP)
        .flat_map(|i| {
            (0..ROUND).map(move |j| {
                let next = (j + 1) % ROUND;
                let (a, b) = (i * ROUND, (i + 1) * ROUND);
                vec![a + j, a + next, b + next, b + j]
            })
        })
        .collect();
    Mesh {
        mats: vec![0; faces.len()],
        verts,
        faces,
        smooth: true,
    }
}

#[cfg(test)]
mod tests {
    use super::super::ENVELOPE;
    use super::*;

    fn span(points: impl Iterator<Item = [f32; 2]>) -> [f32; 4] {
        points.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, [x, y]| {
            [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
        })
    }

    #[test]
    fn the_frame_fills_the_envelope_and_stays_in_it() {
        let [x0, y0, x1, y1] = span(outline().iter().map(|s| s.at));
        let [ex, ey, w, h] = ENVELOPE;
        assert!(
            (ex..ex + 3.0).contains(&x0) && (ex + w - 3.0..ex + w).contains(&x1),
            "{x0} {x1}"
        );
        assert!(
            (ey..ey + 3.0).contains(&y0) && (ey + h - 1.0..ey + h).contains(&y1),
            "{y0} {y1}"
        );
    }

    #[test]
    fn the_outline_is_the_same_on_both_sides_and_its_section_runs_inwards() {
        let line = outline();
        for s in line.iter().step_by(40) {
            let [x, y] = s.at;
            let near = |o: &Station| (o.at[0] + x).hypot(o.at[1] - y);
            let twin = line.iter().map(near).fold(f32::MAX, f32::min);
            assert!(twin < STEP, "({x}, {y}): {twin}");
            assert!((s.way[0].hypot(s.way[1]) - 1.0).abs() < 1e-4);
        }
        // Inwards at the four sides.
        let at = |pick: fn(&Station) -> f32| line.iter().max_by(|a, b| pick(a).total_cmp(&pick(b))).map(|s| s.way);
        assert!(at(|s| s.at[0]).is_some_and(|w| w[0] < -0.99));
        assert!(at(|s| -s.at[0]).is_some_and(|w| w[0] > 0.99));
        assert!(at(|s| -s.at[1]).is_some_and(|w| w[1] > 0.99));
        assert!(at(|s| s.at[1]).is_some_and(|w| w[1] < -0.99));
    }

    #[test]
    fn the_glass_has_room_for_both_dials_and_for_the_logo() {
        let inner = opening();
        for at in [SPEEDO_AT, TACH_AT] {
            let clear = inner
                .iter()
                .map(|p| (p[0] - at[0]).hypot(p[1] - at[1]) - HOLE)
                .fold(f32::MAX, f32::min);
            assert!(clear > 4.0, "{clear} px between the frame and a rim");
        }
        // The logo zone reaches from -122 to 122 and down to 213 (the cluster's `LOGO`).
        let foot = inner.iter().filter(|p| p[0].abs() < 126.0 && p[1] > 0.0);
        let foot = foot.map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(foot > 213.0, "{foot}");
    }

    /// Every mesh is finite, uses the vertices it has, and faces the viewer: seen from over the display
    /// its polygons run counter-clockwise (x right, y down).
    #[test]
    fn the_meshes_are_whole_and_face_the_viewer() {
        for (name, mesh) in [
            ("frame", frame()),
            ("glass", glass()),
            ("rim", rim()),
            ("rim_foot", rim_foot()),
            ("disc", disc(10.0)),
            ("blade", blade()),
            ("line", line()),
        ] {
            assert_eq!(mesh.faces.len(), mesh.mats.len(), "{name}");
            assert!(mesh.verts.iter().flatten().all(|v| v.is_finite()), "{name}");
            let mut wrong = 0;
            for face in &mesh.faces {
                let area: f32 = (0..face.len())
                    .map(|i| {
                        let [a, b] = [face[i], face[(i + 1) % face.len()]].map(|v| mesh.verts[v as usize]);
                        a[0] * b[1] - b[0] * a[1]
                    })
                    .sum();
                wrong += usize::from(area > 1e-3);
            }
            assert_eq!(wrong, 0, "{name}: of {}", mesh.faces.len());
        }
        let glass = glass();
        assert_eq!(glass.faces.len(), 2);
    }

    /// The well's wall never covers the ends of the ticks (211.1 px), and the rim ends in the glass's hole.
    #[test]
    fn a_rim_clears_the_ticks_and_fills_its_hole() {
        for deg in (0..360).step_by(5).map(|d| d as f32) {
            assert!(well_foot(deg) > 211.2, "{deg}: {}", well_foot(deg));
            for gauge in [false, true] {
                let bands = rim_section(deg, gauge);
                let ends = bands.windows(2).filter(|w| w[0].0 != ROD && w[1].0 != ROD);
                for w in ends {
                    let (a, b) = (w[0].1.last().copied(), w[1].1.first().copied());
                    let gap = a.zip(b).map(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1));
                    assert!(gap.is_some_and(|g| g < 0.05), "{deg} {gauge}: {gap:?}");
                }
                let last = bands.last().and_then(|b| b.1.last()).copied();
                assert!(last.is_some_and(|(r, z)| r < HOLE && r > HOLE - 0.5 && z < GLASS_TOP));
            }
        }
    }

    #[test]
    fn a_frames_section_has_no_gap_and_ends_on_the_glass() {
        for wide in [[15.0, 2.0], [29.0, 18.0]] {
            let bands = frame_section(wide);
            for w in bands.windows(2) {
                let (a, b) = (w[0].1.last().copied(), w[1].1.first().copied());
                assert!(a.zip(b).is_some_and(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3));
            }
            assert!(bands[0].1[0].0.abs() < 1e-4);
            let end = bands.last().and_then(|b| b.1.last()).copied();
            assert!(end.is_some_and(|(d, z)| (d - depth(wide)).abs() < 1e-3 && z == GLASS_TOP));
        }
    }

    #[test]
    fn the_gauges_marks_stand_on_the_segments_ends() {
        let mesh = marks();
        assert_eq!((mesh.verts.len(), mesh.faces.len(), mesh.mats.len()), (50, 30, 30));
        assert!(mesh.verts.iter().all(|v| v[1] > 0.0), "in the foot");
    }
}
