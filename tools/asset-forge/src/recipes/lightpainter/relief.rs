//! The viewfinder's hardware as reliefs for Blender: the exposure rail, cut open where light and
//! the chevrons show, and the four corner brackets.
//!
//! A relief is a height over a fine grid whose outline is cut exactly where the metal ends. Its
//! edges are cut at thirty degrees, because such an edge mirrors the lamps that stand thirty
//! degrees over the plate; a rounded or 45 degree edge would mirror the dark horizon.
use crate::img::{srgb_decode, Img};

/// The bead-blasted face of the metal.
pub const FACE: u8 = 0;
/// The dark side walls. Blender turns the faces of slot 1 upwards, which these do not mind.
pub const WALL: u8 = 1;
/// The polished cut along every edge.
pub const EDGE: u8 = 2;

/// Mesh step at an edge and along plain stretches, pixels.
const FINE: f32 = 0.35;
const COARSE: f32 = 3.0;
/// Width of the polished cut round the metal and round its openings.
const OUTER: f32 = 2.0;
const INNER: f32 = 1.3;
/// Height of the metal and how much its face is crowned, so that it does not mirror one value.
pub const HEIGHT: f32 = 6.0;
const CROWN: f32 = 0.6;
/// The cap for still parts: 95 % of the metal stays under this luminance.
pub const P95: f32 = 0.195;

/// A mesh in pixels: x right, y down, z towards the driver.
#[derive(Debug, Clone, Default)]
pub struct Relief {
    /// Vertices.
    pub verts: Vec<[f32; 3]>,
    /// Polygons.
    pub faces: Vec<Vec<u32>>,
    /// [`FACE`], [`WALL`] or [`EDGE`] for each polygon.
    pub mats: Vec<u8>,
}

/// The metal at one place.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    /// Pixels to the nearest edge, negative where there is no metal.
    pub depth: f32,
    /// Height over the ground.
    pub z: f32,
    /// Part of a polished cut.
    pub edge: bool,
}

/// The viewfinder of one layout, in pixels of its box.
#[derive(Debug, Clone, Copy)]
pub struct Finder {
    /// Layout.
    pub name: &'static str,
    /// Width and height of the box.
    pub size: [f32; 2],
    /// Radius of the box's corners.
    pub round: f32,
    /// The rail: left, right, middle and height.
    pub rail: [f32; 4],
    /// Three stops under the shift point.
    pub low: f32,
    /// The shift point.
    pub shift: f32,
    /// The limiter.
    pub limiter: f32,
    /// Brackets: length, thickness, distance from the box's edge.
    pub arm: f32,
    /// Thickness of a bracket.
    pub thick: f32,
    /// Its distance from the edge of the box.
    pub inset: f32,
}

/// The three layouts of board R3.
pub const FINDERS: [Finder; 3] = [
    Finder {
        name: "cockpit",
        size: [1440.0, 560.0],
        round: 44.0,
        rail: [58.0, 1092.0, 46.0, 28.0],
        low: 82.0,
        shift: 1012.0,
        limiter: 1028.0,
        arm: 46.0,
        thick: 9.0,
        inset: 8.0,
    },
    Finder {
        name: "hood",
        size: [1760.0, 400.0],
        round: 44.0,
        rail: [58.0, 1286.0, 38.0, 26.0],
        low: 82.0,
        shift: 1206.0,
        limiter: 1222.0,
        arm: 40.0,
        thick: 8.0,
        inset: 8.0,
    },
    Finder {
        name: "compact",
        size: [1200.0, 540.0],
        round: 80.0,
        rail: [92.0, 806.0, 66.0, 42.0],
        low: 122.0,
        shift: 730.0,
        limiter: 742.0,
        arm: 92.0,
        thick: 11.0,
        inset: 8.0,
    },
];

/// Signed distance to a rounded rectangle, negative inside.
fn round_rect(x: f32, y: f32, centre: [f32; 2], half: [f32; 2], r: f32) -> f32 {
    let q = [(x - centre[0]).abs() - half[0] + r, (y - centre[1]).abs() - half[1] + r];
    q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - r
}

/// Signed distance to a polygon, negative inside.
fn polygon(x: f32, y: f32, points: &[[f32; 2]]) -> f32 {
    let (mut near, mut inside) = (f32::MAX, false);
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + points.len() - 1) % points.len()];
        let (e, w) = ([b[0] - a[0], b[1] - a[1]], [x - a[0], y - a[1]]);
        let t = ((w[0] * e[0] + w[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-9)).clamp(0.0, 1.0);
        near = near.min((w[0] - e[0] * t).hypot(w[1] - e[1] * t));
        if (a[1] > y) != (b[1] > y) && x < e[0] * (y - a[1]) / e[1] + a[0] {
            inside = !inside;
        }
    }
    if inside {
        -near
    } else {
        near
    }
}

/// How far a cut `wide` pixels wide has taken the metal down at this distance from its edge.
fn cut(depth: f32, wide: f32) -> f32 {
    (wide - depth.max(0.0)).max(0.0) * 30f32.to_radians().tan()
}

/// Grid lines from `a` to `b`, close together inside the `fine` stretches (in order).
fn grid(a: f32, b: f32, fine: &[(f32, f32)]) -> Vec<f32> {
    let mut lines = vec![a];
    let mut x = a;
    while x < b {
        let step = match fine.iter().find(|(_, end)| x < *end - 1e-3) {
            Some((start, end)) if x >= *start - 1e-3 => FINE.min(end - x),
            Some((start, _)) => COARSE.min(start - x),
            None => COARSE,
        };
        x = (x + step).min(b);
        lines.push(x);
    }
    lines
}

/// Meshes the metal that `spot` describes over the grid `xs` by `ys`.
pub fn relief(xs: &[f32], ys: &[f32], spot: &dyn Fn(f32, f32) -> Spot) -> Relief {
    const NONE: u32 = u32::MAX;
    let (w, h) = (xs.len(), ys.len());
    let spots: Vec<Spot> = ys.iter().flat_map(|y| xs.iter().map(|x| spot(*x, *y))).collect();
    let mut out = Relief::default();
    // The vertex on each grid point, and where the outline crosses the line to its right and down.
    let (mut on, mut right, mut down) = (vec![NONE; w * h], vec![NONE; w * h], vec![NONE; w * h]);
    let mut add = |slot: &mut u32, v: [f32; 3]| {
        if *slot == NONE {
            *slot = out.verts.len() as u32;
            out.verts.push(v);
        }
        *slot
    };
    let mut walls = Vec::new();
    for j in 0..h.saturating_sub(1) {
        for i in 0..w.saturating_sub(1) {
            let ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let inside = ring.map(|(i, j)| spots[j * w + i].depth > 0.0);
            if inside == [false; 4] {
                continue;
            }
            let (mut face, mut leaves, mut enters) = (Vec::new(), Vec::new(), Vec::new());
            for k in 0..4 {
                let (a, b) = (ring[k], ring[(k + 1) % 4]);
                let (sa, sb) = (spots[a.1 * w + a.0], spots[b.1 * w + b.0]);
                if inside[k] {
                    face.push(add(&mut on[a.1 * w + a.0], [xs[a.0], ys[a.1], sa.z]));
                }
                if inside[k] != inside[(k + 1) % 4] {
                    let t = sa.depth / (sa.depth - sb.depth);
                    let (x, y) = (xs[a.0] + (xs[b.0] - xs[a.0]) * t, ys[a.1] + (ys[b.1] - ys[a.1]) * t);
                    let first = a.1.min(b.1) * w + a.0.min(b.0);
                    let slot = if a.1 == b.1 {
                        &mut right[first]
                    } else {
                        &mut down[first]
                    };
                    let v = add(slot, [x, y, spot(x, y).z]);
                    face.push(v);
                    if inside[k] {
                        leaves.push(v);
                    } else {
                        enters.push(v);
                    }
                }
            }
            if inside[0] {
                walls.extend(leaves.iter().zip(&enters).map(|(a, b)| [*a, *b]));
            } else {
                // The first crossing led in, so each way out ends at the next one.
                let n = enters.len();
                walls.extend(leaves.iter().enumerate().map(|(k, a)| [*a, enters[(k + 1) % n]]));
            }
            let middle = spot((xs[i] + xs[i + 1]) / 2.0, (ys[j] + ys[j + 1]) / 2.0);
            out.faces.push(face);
            out.mats.push(if middle.edge { EDGE } else { FACE });
        }
    }
    // The walls have corners of their own, so the polished cut does not shade into them.
    for [a, b] in walls {
        let (a, b) = (out.verts[a as usize], out.verts[b as usize]);
        let n = out.verts.len() as u32;
        out.verts.extend([a, b, [b[0], b[1], 0.0], [a[0], a[1], 0.0]]);
        out.faces.push(vec![n, n + 1, n + 2, n + 3]);
        out.mats.push(WALL);
    }
    out
}

impl Finder {
    /// Half the height of the slot the light runs in.
    pub fn slot(&self) -> f32 {
        self.rail[3] * 0.2
    }

    /// Half the height of the window from the shift point to the limiter.
    pub fn window(&self) -> f32 {
        self.slot() * 1.75
    }

    /// The two chevrons behind the limiter, clockwise from their upper left corner.
    pub fn chevrons(&self) -> [[[f32; 2]; 6]; 2] {
        let (y, g) = (self.rail[2], self.rail[3] * 0.72 * 0.55);
        [self.limiter + 13.0, self.limiter + 26.0].map(|x| {
            [
                [x, y - g],
                [x + 7.0, y - g],
                [x + 7.0 + g, y],
                [x + 7.0, y + g],
                [x, y + g],
                [x + g, y],
            ]
        })
    }

    /// The rail at a place in the box.
    pub fn rail_spot(&self, x: f32, y: f32) -> Spot {
        let [x0, x1, mid, high] = self.rail;
        let body = -round_rect(x, y, [(x0 + x1) / 2.0, mid], [(x1 - x0) / 2.0, high / 2.0], 5.0);
        let s = self.slot();
        let slot = round_rect(
            x,
            y,
            [(self.low + self.shift) / 2.0, mid],
            [(self.shift - self.low) / 2.0 + s, s],
            s,
        );
        let window = round_rect(
            x,
            y,
            [(self.shift + self.limiter) / 2.0 + 1.0, mid],
            [(self.limiter - self.shift) / 2.0 + 4.0, self.window()],
            2.0,
        );
        let open = self
            .chevrons()
            .iter()
            .fold(slot.min(window), |near, c| near.min(polygon(x, y, c)));
        let crown = CROWN * (1.0 - ((y - mid) / (high / 2.0)).powi(2)).max(0.0);
        Spot {
            depth: body.min(open),
            z: HEIGHT + crown - cut(body, OUTER).max(cut(open, INNER)),
            edge: body < OUTER || open < INNER,
        }
    }

    /// Each bracket's outer corner and the directions of its arms.
    pub fn corners(&self) -> [[f32; 4]; 4] {
        let ([w, h], i) = (self.size, self.inset);
        [
            [i, i, 1.0, 1.0],
            [w - i, i, -1.0, 1.0],
            [i, h - i, 1.0, -1.0],
            [w - i, h - i, -1.0, -1.0],
        ]
    }

    /// Bracket `k` at a place in the box.
    pub fn bracket_spot(&self, k: usize, x: f32, y: f32) -> Spot {
        let [cx, cy, sx, sy] = self.corners()[k];
        let (u, v, arm, t) = ((x - cx) * sx, (y - cy) * sy, self.arm, self.thick);
        // It follows the round corner of the box, and of the black glass behind it.
        let r = self.round - self.inset;
        let out = if u < r && v < r {
            (r - u).hypot(r - v) - r
        } else {
            -u.min(v)
        };
        let depth = (t / 2.0 - (out + t / 2.0).abs()).min(arm - u.max(v));
        let crown = CROWN * (depth / (t / 2.0)).clamp(0.0, 1.0);
        Spot {
            depth,
            z: HEIGHT + crown - cut(depth, OUTER),
            edge: depth < OUTER,
        }
    }

    /// The rail's mesh.
    pub fn rail_relief(&self) -> Relief {
        let ([x0, x1, mid, high], s) = (self.rail, self.slot());
        let xs = grid(
            x0 - 1.0,
            x1 + 1.0,
            &[
                (x0 - 1.0, x0 + 8.0),
                (self.low - s - 2.0, self.low + 2.0),
                (self.shift - 6.0, x1 + 1.0),
            ],
        );
        let edge = (mid - high / 2.0 - 1.0, mid + high / 2.0 + 1.0);
        relief(&xs, &grid(edge.0, edge.1, &[edge]), &|x, y| self.rail_spot(x, y))
    }

    /// The mesh of bracket `k`.
    pub fn bracket_relief(&self, k: usize) -> Relief {
        let [cx, cy, sx, sy] = self.corners()[k];
        let lines = |c: f32, s: f32| {
            let (a, b) = (c - s, c + s * (self.arm + 1.0));
            grid(a.min(b), a.max(b), &[(a.min(b), a.max(b))])
        };
        relief(&lines(cx, sx), &lines(cy, sy), &|x, y| self.bracket_spot(k, x, y))
    }

    /// What the dash draws of the render: the rail, then the brackets, each as left, top, width
    /// and height in the box, two clear pixels round the metal.
    pub fn pieces(&self) -> Vec<(String, [usize; 4])> {
        let [x0, x1, mid, high] = self.rail;
        let mut v = vec![(
            format!("{}_rail", self.name),
            [
                x0 as usize - 2,
                (mid - high / 2.0) as usize - 2,
                (x1 - x0) as usize + 4,
                high as usize + 4,
            ],
        )];
        for (k, [cx, cy, sx, sy]) in self.corners().into_iter().enumerate() {
            let from = |c: f32, s: f32| (if s > 0.0 { c } else { c - self.arm }) as usize - 2;
            let side = self.arm as usize + 4;
            v.push((
                format!("{}_bracket{k}", self.name),
                [from(cx, sx), from(cy, sy), side, side],
            ));
        }
        v
    }
}

/// Brings a highlight under the cap for still parts and keeps its shape: linear up to 0.12,
/// then slower and slower towards 0.35. The hue stays.
pub fn knee(c: [f32; 3]) -> [f32; 3] {
    const FROM: f32 = 0.12;
    const CAP: f32 = 0.35;
    let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    if y <= FROM {
        return c;
    }
    let k = (FROM + (CAP - FROM) * (1.0 - ((FROM - y) / (CAP - FROM)).exp())) / y;
    c.map(|v| v * k)
}

/// The luminance under which 95 % of the covered pixels lie, and the highest, of linear
/// pictures that carry their cover.
pub fn levels(pieces: &[Img]) -> [f32; 2] {
    let mut y: Vec<f32> = pieces
        .iter()
        .flat_map(|p| p.data.chunks(4))
        .filter(|t| t[3] > 0.02)
        .map(|t| 0.2126 * t[0] + 0.7152 * t[1] + 0.0722 * t[2])
        .collect();
    y.sort_by(f32::total_cmp);
    match y.len() {
        0 => [0.0, 0.0],
        n => [y[(n - 1) * 95 / 100], y[n - 1]],
    }
}

/// Develops renders (sRGB, straight cover) into linear pictures that carry their cover, and
/// tells by how much their exposure had to go down. The renders of all light keys share one
/// exposure, so the metal does not change its brightness when the light swings.
pub fn develop(keys: &[Vec<Img>]) -> (Vec<Vec<Img>>, f32) {
    let shown = |gain: f32| -> Vec<Vec<Img>> {
        let one = |p: &Img| {
            Img::from_fn(p.w, p.h, 4, |x, y| {
                let a = p.get(x, y, 3);
                let c = knee([0, 1, 2].map(|ch| gain * srgb_decode(p.get(x, y, ch))));
                [c[0] * a, c[1] * a, c[2] * a, a]
            })
        };
        keys.iter().map(|k| k.iter().map(one).collect()).collect()
    };
    let mut gain = 1.0;
    loop {
        let out = shown(gain);
        let p95 = out.iter().map(|k| levels(k)[0]).fold(0.0, f32::max);
        if p95 <= P95 || gain < 0.02 {
            return (out, gain);
        }
        gain *= (P95 / p95).min(0.99);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Area of the relief seen from above.
    fn seen(r: &Relief) -> f32 {
        r.faces
            .iter()
            .zip(&r.mats)
            .filter(|(_, m)| **m != WALL)
            .map(|(f, _)| {
                let p = |i: usize| r.verts[f[i % f.len()] as usize];
                (0..f.len())
                    .map(|i| p(i)[0] * p(i + 1)[1] - p(i + 1)[0] * p(i)[1])
                    .sum::<f32>()
                    * 0.5
            })
            .sum()
    }

    fn slab(w: f32, h: f32, r: f32) -> Relief {
        let spot = move |x: f32, y: f32| {
            let depth = -round_rect(x, y, [0.0, 0.0], [w / 2.0, h / 2.0], r);
            Spot {
                depth,
                z: 5.0 - cut(depth, 2.0),
                edge: depth < 2.0,
            }
        };
        let axis = |half: f32| grid(-half - 1.0, half + 1.0, &[(-half - 1.0, half + 1.0)]);
        relief(&axis(w / 2.0), &axis(h / 2.0), &spot)
    }

    #[test]
    fn a_slab_has_the_outline_it_was_asked_for() {
        assert!(
            (seen(&slab(40.0, 12.0, 0.0)) - 480.0).abs() < 0.05,
            "{}",
            seen(&slab(40.0, 12.0, 0.0))
        );
        let round = 480.0 - (4.0 - std::f32::consts::PI) * 9.0;
        assert!(
            (seen(&slab(40.0, 12.0, 3.0)) - round).abs() < 0.3,
            "{} for {round}",
            seen(&slab(40.0, 12.0, 3.0))
        );
    }

    #[test]
    fn its_edge_is_cut_at_thirty_degrees_and_its_wall_reaches_the_ground() {
        let r = slab(40.0, 12.0, 0.0);
        let z = |x: f32, y: f32| {
            let near = |v: &&[f32; 3]| (v[0] - x).abs() < 0.2 && (v[1] - y).abs() < 0.2 && v[2] > 0.0;
            r.verts.iter().find(near).map_or(f32::NAN, |v| v[2])
        };
        assert!((z(0.0, 0.0) - 5.0).abs() < 1e-4);
        assert!(
            (z(0.0, 6.0) - (5.0 - 2.0 * 30f32.to_radians().tan())).abs() < 0.12,
            "{}",
            z(0.0, 6.0)
        );
        assert!(r.verts.iter().any(|v| v[2] == 0.0));
        assert!(r.mats.contains(&WALL) && r.mats.contains(&EDGE) && r.mats.contains(&FACE));
    }

    #[test]
    fn neighbours_share_their_corners_so_the_metal_shades_smoothly() {
        let r = slab(10.0, 10.0, 2.0);
        let mut count = std::collections::HashMap::new();
        for (f, m) in r.faces.iter().zip(&r.mats).filter(|(_, m)| **m != WALL) {
            assert!(f.len() >= 3 && *m != WALL);
            for i in 0..f.len() {
                let (a, b) = (f[i], f[(i + 1) % f.len()]);
                assert_ne!(a, b);
                *count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        // The only edges with one face are the outline: about its length over the mesh step.
        let open = count.values().filter(|n| **n == 1).count();
        assert!(count.values().all(|n| *n <= 2));
        assert!((90..190).contains(&open), "{open}");
    }

    #[test]
    fn the_rail_is_open_where_light_and_the_chevrons_show() {
        for f in &FINDERS {
            let mid = f.rail[2];
            let solid = |x: f32, y: f32| f.rail_spot(x, y).depth > 0.0;
            let edge = f.rail[3] / 2.0 - 1.0;
            assert!(solid(f.rail[0] + 5.0, mid), "{}: the left end", f.name);
            assert!(!solid((f.low + f.shift) / 2.0, mid), "{}: the slot", f.name);
            assert!(
                solid((f.low + f.shift) / 2.0, mid + edge),
                "{}: the land under it",
                f.name
            );
            assert!(!solid(f.shift + 6.0, mid + f.window() - 1.0), "{}: the window", f.name);
            assert!(solid(f.limiter + 9.0, mid), "{}: the bar beside it", f.name);
            for chevron in f.chevrons() {
                assert!(
                    !solid((chevron[2][0] + chevron[5][0]) / 2.0, mid),
                    "{}: a chevron",
                    f.name
                );
                assert!(chevron[2][0] < f.rail[1] - 8.0, "{}: it stays on the rail", f.name);
            }
        }
    }

    #[test]
    fn the_chevrons_and_their_glow_fit_the_box_that_may_flash() {
        for f in &FINDERS {
            let [a, b] = f.chevrons();
            let (w, h) = (b[2][0] - a[0][0], a[3][1] - a[1][1]);
            assert!(w.max(h) <= 38.0, "{}: {w} by {h}", f.name);
        }
    }

    #[test]
    fn the_brackets_follow_the_corners_of_the_box() {
        for f in &FINDERS {
            let [w, h] = f.size;
            let i = f.inset + f.thick / 2.0;
            for (k, [cx, cy, sx, sy]) in f.corners().into_iter().enumerate() {
                // The middle of each arm near its end, and the open space inside the angle.
                let arm = f.arm - 4.0;
                let at = |u: f32, v: f32| f.bracket_spot(k, cx + sx * u, cy + sy * v).depth;
                assert!(
                    at(arm, i - f.inset) > 0.0 && at(i - f.inset, arm) > 0.0,
                    "{} {k}",
                    f.name
                );
                assert!(at(arm, f.thick + 3.0) < 0.0, "{} {k}", f.name);
                assert!((0.0..=w).contains(&cx) && (0.0..=h).contains(&cy));
                // The box is round: no metal in the corner it does not have, and the bracket keeps
                // its distance from the glass all the way round.
                assert!(at(2.0, 2.0) < 0.0, "{} {k}", f.name);
                let r = f.round - f.inset;
                let slant = |d: f32| r - (r - d) * std::f32::consts::FRAC_1_SQRT_2;
                let on = |d: f32| at(slant(d), slant(d));
                assert!(on(-0.5) < 0.0 && on(0.5) > 0.0, "{} {k}", f.name);
                assert!(on(f.thick - 0.5) > 0.0 && on(f.thick + 0.5) < 0.0, "{} {k}", f.name);
            }
        }
    }

    #[test]
    fn the_pieces_hold_all_the_metal() {
        let f = &FINDERS[0];
        let pieces = f.pieces();
        assert_eq!(pieces.len(), 5);
        let [x, y, w, h] = pieces[0].1;
        assert!(x as f32 <= f.rail[0] - 2.0 && (x + w) as f32 >= f.rail[1] + 2.0);
        assert!(y as f32 <= f.rail[2] - f.rail[3] / 2.0 - 2.0 && (y + h) as f32 >= f.rail[2] + f.rail[3] / 2.0 + 2.0);
        for (_, [_, _, w, h]) in &pieces[1..] {
            assert_eq!((*w, *h), (50, 50));
        }
    }

    #[test]
    fn a_highlight_keeps_its_shape_under_the_cap() {
        let lit = |y: f32| knee([y, y, y])[0];
        assert_eq!(lit(0.05), 0.05);
        assert!((lit(0.12) - 0.12).abs() < 1e-6);
        assert!(lit(0.3) > lit(0.2) && lit(1.0) > 0.34 && lit(5.0) <= 0.35);
        // The hue stays.
        let c = knee([0.8, 0.4, 0.2]);
        assert!((c[0] / c[1] - 2.0).abs() < 1e-4 && (c[1] / c[2] - 2.0).abs() < 1e-4);
    }

    /// A picture of ten greys, sRGB with straight cover; the last tenth is `top`.
    fn plate(top: f32) -> Img {
        Img::from_fn(100, 10, 4, |x, _| {
            let v = crate::img::srgb_encode(if x < 90 { 0.004 + 0.0004 * x as f32 } else { top });
            [v, v, v, if x == 0 { 0.0 } else { 1.0 }]
        })
    }

    #[test]
    fn the_brightest_key_sets_one_exposure_for_all() {
        let (keys, gain) = develop(&[vec![plate(0.9)], vec![plate(0.1)]]);
        assert!(gain < 1.0);
        for k in &keys {
            let [p95, peak] = levels(k);
            assert!(p95 <= P95 && peak <= 0.35, "{p95} {peak}");
        }
        assert!(
            levels(&keys[0])[0] > 0.9 * P95,
            "no darker than it must be: {}",
            levels(&keys[0])[0]
        );
        // Both keys went down by the same step.
        let dark = |k: usize| keys[k][0].get(50, 5, 1);
        assert!((dark(0) - 0.024 * gain).abs() < 1e-4 && (dark(1) - dark(0)).abs() < 1e-6);
        // Clear stays clear.
        assert_eq!(keys[0][0].get(0, 5, 3), 0.0);
    }

    #[test]
    fn a_dark_enough_plate_is_left_alone() {
        let (keys, gain) = develop(&[vec![plate(0.10)]]);
        assert_eq!(gain, 1.0);
        assert!((keys[0][0].get(95, 5, 0) - 0.10).abs() < 1e-3);
    }
}
