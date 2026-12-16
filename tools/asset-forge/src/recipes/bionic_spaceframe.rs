//! BionicSpaceframe's bespoke assets (`assets/clusters/bionic_spaceframe/`, ledger
//! `assets/clusters/bionic_spaceframe/ASSETS.md`), set `bionic_spaceframe`, plate v1 drawn from
//! board v3 (generator `gen3.mjs` in `D:\FH6\dashes\bionic_spaceframe\boards\v3\`).
//!
//! The dash has no panel and no dial: an open printed frame is the instrument. A Michell torque
//! wheel (two families of 45° logarithmic spirals round the gear hub, n = 8) carries every module
//! in a node, and a Warren-truss beam across the top holds the ten windows that are the dash's
//! only rev display. The frame stands on two bolted column mounts, as the Czinger 21C's printed
//! cowl lattice holds its display (`ref_20`).
//!
//! - **Plate (Blender, Cycles, the hero library), cockpit only:** one casting at 1:1 over the
//!   envelope. Its shape is the board's signed-distance model (members smooth-unioned into their
//!   nodes, so the nodes web out with lightening windows, as the printed nodes do in `ref_02`,
//!   `ref_05` and `ref_25`), turned into a height-field mesh with a rounded section: members are
//!   round, wide bodies crown gently. Each member is waisted like printed bone and carries a
//!   bond groove where it meets its node. The skin is dark satin bead-blast (the Spyder's
//!   NeuralNode, `ref_26`); the spot faces are turned discs under hex flange bolts; the ten beam
//!   windows are recessed smoked glass (gloss black) that the kit lights from inside.
//! - Three keys (`_k0` rest, `_k1`, `_k2` the G-swing keys), highlights rolled off from
//!   [`KNEE`] to under [`CEILING`]: Lead · Design's stage 4 (2026-12-16) moved the plate v2 knee
//!   (0.1 to 0.195, which piled the crests against the cap) to 0.12 to 0.30, inside the
//!   static-highlight rule's 0.35, with the plate's p95 kept at or under 0.2.
//!
//! Not here: the window light (build-up, shift, the limiter strobe), the gear and its double
//! hexagon, speed, tiles, tyre rings, lamps and labels, the hub's limiter reflection and the
//! load-path glint: all are the dash's own draws over the plate. The skin is a hero-library
//! metal, so no ComfyUI texture is needed for v1 (the trabecular height map stays a library gap
//! for the open web, if the stage-4 look asks for it).
//!
//! `cargo run --release -p asset-forge -- --masters bionic_spaceframe build --set bionic_spaceframe`
//! (local card, under the local GPU lock). The cluster draws its procedural frame when the files
//! are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, Outline};
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::f32::consts::PI;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/bionic_spaceframe";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// Masters render at 2 px per 4K px (A8) and are box-filtered to the 1:1 runtime files.
const MASTER_SCALE: f32 = 2.0;
/// The cockpit envelope in anchor-relative px: x0, y0, w, h.
const ENV: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];
/// Height of the rounded section (px): a member of radius under this is a round tube.
const BEV: f32 = 10.0;

/// The hub start radius (the spirals spring from the gear ring here).
pub const R0: f32 = 176.0;
/// Radius ratio between crossing rings: e^(π/8) for n = 8 spirals per family.
pub fn ring_step() -> f32 {
    (PI / 8.0).exp()
}

/// Radians from degrees.
fn rad(d: f32) -> f32 {
    d.to_radians()
}

/// Screen point at radius `r`, math angle `deg` (counter-clockwise from +x, y down the screen).
fn pol(r: f32, deg: f32) -> [f32; 2] {
    [r * rad(deg).cos(), -r * rad(deg).sin()]
}

/// The spiral r = R0 e^t at angle m·45° + sg·t (sg = +1 one family, −1 the other), t0..t1.
pub fn spiral(m: i32, sg: f32, t0: f32, t1: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let t = t0 + (t1 - t0) * i as f32 / n as f32;
            pol(R0 * t.exp(), m as f32 * 45.0 + sg * t.to_degrees())
        })
        .collect()
}

/// What a node carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A start boss on the hub ring.
    Boss,
    /// A tyre-temperature node.
    Tyre,
    /// A foot (into the beam, or a lamp-bar foot).
    Foot,
    /// A hexagonal module frame (speed, tiles).
    Hex,
    /// A column-mount pad.
    Pad,
}

/// One node.
#[derive(Debug, Clone)]
struct Node {
    /// Name (board ids).
    id: &'static str,
    /// Centre.
    at: [f32; 2],
    /// Body radius (0: none, the hexagon frame is the body).
    r: f32,
    /// What it is.
    kind: Kind,
    /// Directions (screen radians) of the members that meet here.
    dirs: Vec<f32>,
}

/// One member: a polyline with its end radii.
#[derive(Debug, Clone)]
struct Member {
    a: usize,
    b: usize,
    pts: Vec<[f32; 2]>,
    ra: f32,
    rb: f32,
}

/// The frame of board v3: nodes and members.
#[derive(Debug, Clone)]
struct Frame3 {
    nodes: Vec<Node>,
    members: Vec<Member>,
}

impl Frame3 {
    fn find(&self, id: &str) -> usize {
        self.nodes.iter().position(|n| n.id == id).unwrap_or(0)
    }

    fn link(&mut self, a: &str, b: &str, mut pts: Vec<[f32; 2]>, ra: f32, rb: f32) {
        let (ia, ib) = (self.find(a), self.find(b));
        let last = pts.len() - 1;
        pts[0] = self.nodes[ia].at;
        pts[last] = self.nodes[ib].at;
        let dir = |from: usize, step: isize| {
            let mut i = from as isize;
            let mut d = 0.0_f32;
            while i + step >= 0 && ((i + step) as usize) < pts.len() && d < 46.0 {
                i += step;
                let p = pts[i as usize];
                d = (p[0] - pts[from][0]).hypot(p[1] - pts[from][1]);
            }
            let p = pts[i as usize];
            (p[1] - pts[from][1]).atan2(p[0] - pts[from][0])
        };
        let (da, db) = (dir(0, 1), dir(last, -1));
        self.nodes[ia].dirs.push(da);
        self.nodes[ib].dirs.push(db);
        self.members.push(Member {
            a: ia,
            b: ib,
            pts,
            ra,
            rb,
        });
    }

    /// Board v3's frame (gen3.mjs, "geometry of the frame").
    fn board_v3() -> Self {
        let r1 = R0 * ring_step();
        let r2 = r1 * ring_step();
        let mut f = Frame3 {
            nodes: Vec::new(),
            members: Vec::new(),
        };
        let mut node = |id: &'static str, at: [f32; 2], r: f32, kind: Kind| {
            f.nodes.push(Node {
                id,
                at,
                r,
                kind,
                dirs: Vec::new(),
            });
        };
        const H: [&str; 8] = ["H0", "H1", "H2", "H3", "H4", "H5", "H6", "H7"];
        for (m, id) in H.iter().enumerate() {
            node(id, pol(R0, m as f32 * 45.0), 12.0, Kind::Boss);
        }
        node("FR", pol(r1, 22.5), 40.0, Kind::Tyre);
        node("FL", pol(r1, 157.5), 40.0, Kind::Tyre);
        node("RL", pol(r1, 202.5), 40.0, Kind::Tyre);
        node("RR", pol(r1, 337.5), 40.0, Kind::Tyre);
        node("TF1", pol(r1, 67.5), 17.0, Kind::Foot);
        node("TF2", pol(r1, 112.5), 17.0, Kind::Foot);
        node("SPD", [-r2 - 4.0, 0.0], 0.0, Kind::Hex);
        node("TIL", [r2 + 4.0, 0.0], 0.0, Kind::Hex);
        node("BFL", [-505.0, -250.0], 18.0, Kind::Foot);
        node("BFR", [505.0, -250.0], 18.0, Kind::Foot);
        node("PADL", [-470.0, 196.0], 14.0, Kind::Pad);
        node("PADR", [470.0, 196.0], 14.0, Kind::Pad);
        node("BL", [-150.0, 200.0], 16.0, Kind::Foot);
        node("BR", [150.0, 200.0], 16.0, Kind::Foot);
        let (t8, t4) = (PI / 8.0, PI / 4.0);
        let sp = |f: &mut Frame3, a, b, m, sg, t0: f32, t1| {
            let (ra, rb) = if t0 > 0.0 { (8.0, 7.0) } else { (9.0, 8.0) };
            f.link(a, b, spiral(m, sg, t0, t1, 16), ra, rb);
        };
        for (a, b, m, sg) in [
            ("H1", "TF1", 1, 1.0),
            ("H2", "TF1", 2, -1.0),
            ("H2", "TF2", 2, 1.0),
            ("H3", "TF2", 3, -1.0),
            ("H0", "FR", 0, 1.0),
            ("H1", "FR", 1, -1.0),
            ("H3", "FL", 3, 1.0),
            ("H4", "FL", 4, -1.0),
            ("H4", "RL", 4, 1.0),
            ("H5", "RL", 5, -1.0),
            ("H7", "RR", 7, 1.0),
            ("H0", "RR", 0, -1.0),
        ] {
            sp(&mut f, a, b, m, sg, 0.0, t8);
        }
        for (a, b, m, sg) in [
            ("FR", "TIL", 1, -1.0),
            ("RR", "TIL", 7, 1.0),
            ("FL", "SPD", 3, 1.0),
            ("RL", "SPD", 5, -1.0),
        ] {
            sp(&mut f, a, b, m, sg, t8, t4);
        }
        for (a, b, ra, rb) in [
            ("H5", "BL", 8.0, 7.0),
            ("H6", "BL", 8.0, 7.0),
            ("H6", "BR", 8.0, 7.0),
            ("H7", "BR", 8.0, 7.0),
            ("BL", "PADL", 8.0, 7.0),
            ("BR", "PADR", 8.0, 7.0),
            ("BL", "BR", 6.0, 6.0),
            ("RL", "PADL", 8.0, 7.0),
            ("RR", "PADR", 8.0, 7.0),
            ("SPD", "BFL", 9.0, 10.0),
            ("TIL", "BFR", 9.0, 10.0),
            ("TF1", "BFR", 6.0, 6.0),
            ("TF2", "BFL", 6.0, 6.0),
        ] {
            let (pa, pb) = (f.nodes[f.find(a)].at, f.nodes[f.find(b)].at);
            f.link(a, b, vec![pa, pb], ra, rb);
        }
        f
    }
}

/// The beam's sag (px) at `x`: its edges are two shallow arcs, the 21C lens cue.
fn sag(x: f32) -> f32 {
    6.0 * (1.0 - (x / 600.0).powi(2))
}

/// The ten beam windows (Warren truss): centre and the four corners (top two, bottom two).
pub fn windows() -> Vec<([f32; 2], [[f32; 2]; 4])> {
    (0..10)
        .map(|i| {
            let cx = -468.0 + i as f32 * 104.0;
            let cy = -278.0 - sag(cx);
            let (a, b) = if i % 2 == 0 { (26.0, 56.0) } else { (56.0, 26.0) };
            (
                [cx, cy],
                [
                    [cx - a, cy - 19.0],
                    [cx + a, cy - 19.0],
                    [cx + b, cy + 19.0],
                    [cx - b, cy + 19.0],
                ],
            )
        })
        .collect()
}

/// A window's corner radius (px).
const WIN_R: f32 = 7.0;

/// The lamp bars under the hub (lamp centres; SPIN, FUEL, LIM, LOCK).
const LAMPS: [[f32; 2]; 4] = [[-285.0, 205.0], [-78.0, 205.0], [78.0, 205.0], [285.0, 205.0]];

// ---------------------------------------------------------------- signed distance

fn clampf(v: f32, a: f32, b: f32) -> f32 {
    v.max(a).min(b)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Distance to a tapered capsule from `a` (radius ra) to `b` (radius rb).
fn sd_seg(p: [f32; 2], a: [f32; 2], b: [f32; 2], ra: f32, rb: f32) -> f32 {
    let (px, py, dx, dy) = (p[0] - a[0], p[1] - a[1], b[0] - a[0], b[1] - a[1]);
    let l2 = (dx * dx + dy * dy).max(1e-6);
    let h = clampf((px * dx + py * dy) / l2, 0.0, 1.0);
    (px - dx * h).hypot(py - dy * h) - lerp(ra, rb, h)
}

/// Signed distance to a closed polygon (negative inside).
fn sd_poly(p: [f32; 2], pts: &[[f32; 2]]) -> f32 {
    let mut d = f32::MAX;
    let mut s = 1.0;
    let n = pts.len();
    let mut j = n - 1;
    for i in 0..n {
        let (ex, ey) = (pts[j][0] - pts[i][0], pts[j][1] - pts[i][1]);
        let (wx, wy) = (p[0] - pts[i][0], p[1] - pts[i][1]);
        let h = clampf((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-6), 0.0, 1.0);
        d = d.min((wx - ex * h).powi(2) + (wy - ey * h).powi(2));
        let (c1, c2, c3) = (p[1] >= pts[i][1], p[1] < pts[j][1], ex * wy > ey * wx);
        if (c1 && c2 && c3) || (!c1 && !c2 && !c3) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// A hexagon (flat sides top and bottom) of circumradius `r`.
fn hexagon(c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    (0..6)
        .map(|k| {
            [
                c[0] + r * rad(k as f32 * 60.0).cos(),
                c[1] + r * rad(k as f32 * 60.0).sin(),
            ]
        })
        .collect()
}

/// A window's rounded outline as a signed distance.
fn sd_window(p: [f32; 2], c: [f32; 2], corners: &[[f32; 2]; 4]) -> f32 {
    let inset: Vec<[f32; 2]> = corners
        .iter()
        .map(|q| {
            [
                q[0] - (q[0] - c[0]).signum() * WIN_R,
                q[1] - (q[1] - c[1]).signum() * WIN_R,
            ]
        })
        .collect();
    sd_poly(p, &inset) - WIN_R
}

/// The casting's distance field on the 1 px grid of the envelope (vertex at every whole px).
pub struct Field {
    /// Grid width (vertices).
    pub w: usize,
    /// Grid height (vertices).
    pub h: usize,
    /// Signed distance (px), negative inside the casting.
    pub d: Vec<f32>,
}

impl Field {
    fn new() -> Self {
        let (w, h) = (ENV[2] as usize + 1, ENV[3] as usize + 1);
        Self {
            w,
            h,
            d: vec![1e3; w * h],
        }
    }

    fn pos(&self, i: usize, j: usize) -> [f32; 2] {
        [ENV[0] + i as f32, ENV[1] + j as f32]
    }

    /// Unions (`k` > 0: smooth) or subtracts (`sub`) `f` over the box `[x0, y0, x1, y1]`.
    fn stamp(&mut self, f: impl Fn([f32; 2]) -> f32, b: [f32; 4], k: f32, sub: bool) {
        let i0 = ((b[0] - ENV[0]).floor().max(0.0)) as usize;
        let j0 = ((b[1] - ENV[1]).floor().max(0.0)) as usize;
        let i1 = ((b[2] - ENV[0]).ceil().max(0.0) as usize).min(self.w - 1);
        let j1 = ((b[3] - ENV[1]).ceil().max(0.0) as usize).min(self.h - 1);
        for j in j0..=j1 {
            for i in i0..=i1 {
                let n = j * self.w + i;
                let (a, v) = (self.d[n], f(self.pos(i, j)));
                self.d[n] = if sub {
                    a.max(-v)
                } else if k > 0.0 {
                    let h = clampf(0.5 + 0.5 * (v - a) / k, 0.0, 1.0);
                    lerp(v, a, h) - k * h * (1.0 - h)
                } else {
                    a.min(v)
                };
            }
        }
    }

    fn at(&self, i: usize, j: usize) -> f32 {
        self.d[j * self.w + i]
    }
}

fn bbox(pts: &[[f32; 2]], m: f32) -> [f32; 4] {
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in pts {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    [b[0] - m, b[1] - m, b[2] + m, b[3] + m]
}

/// Builds the casting's field (gen3.mjs `build`, not zen).
pub fn casting_field() -> Field {
    let fr = Frame3::board_v3();
    let mut f = Field::new();
    // The beam: a lens of two shallow arcs.
    let mut beam: Vec<[f32; 2]> = (0..=24)
        .map(|i| {
            let x = -592.0 + i as f32 * 1184.0 / 24.0;
            [x, -309.0 - sag(x)]
        })
        .collect();
    beam.extend((0..=24).rev().map(|i| {
        let x = -592.0 + i as f32 * 1184.0 / 24.0;
        [x, -247.0 - sag(x)]
    }));
    let bb = bbox(&beam, 24.0);
    f.stamp(|p| sd_poly(p, &beam) - 3.0, bb, 0.0, false);
    // The gear hub: a turned ring the spirals spring from.
    f.stamp(
        |p| (p[0].hypot(p[1]) - 170.0).abs() - 13.0,
        [-205.0, -205.0, 205.0, 205.0],
        10.0,
        false,
    );
    // Members: each one body (hard union of its segments), waisted like printed bone.
    for m in &fr.members {
        let mut pts = m.pts.clone();
        if pts.len() == 2 {
            let (a, b) = (pts[0], pts[1]);
            pts = (0..=14)
                .map(|s| {
                    let t = s as f32 / 14.0;
                    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
                })
                .collect();
        }
        let n = pts.len() - 1;
        let rr = |t: f32| lerp(m.ra, m.rb, t) * (1.0 + 0.45 * (2.0 * t - 1.0).abs().powi(4));
        let segs: Vec<([f32; 2], [f32; 2], f32, f32)> = (0..n)
            .map(|i| {
                (
                    pts[i],
                    pts[i + 1],
                    rr(i as f32 / n as f32),
                    rr((i + 1) as f32 / n as f32),
                )
            })
            .collect();
        f.stamp(
            |p| segs.iter().fold(f32::MAX, |d, s| d.min(sd_seg(p, s.0, s.1, s.2, s.3))),
            bbox(&pts, 40.0),
            9.0,
            false,
        );
    }
    // Node bodies, then the bone bridges between neighbouring members (the openings are the
    // lightening windows).
    for n in &fr.nodes {
        if n.r > 0.0 {
            let (c, r) = (n.at, n.r);
            f.stamp(
                |p| (p[0] - c[0]).hypot(p[1] - c[1]) - r,
                [c[0] - r - 30.0, c[1] - r - 30.0, c[0] + r + 30.0, c[1] + r + 30.0],
                16.0,
                false,
            );
        }
        if matches!(n.kind, Kind::Hex | Kind::Boss) {
            continue;
        }
        let mut d = n.dirs.clone();
        d.sort_by(|a, b| a.total_cmp(b));
        let l = n.r + if n.kind == Kind::Tyre { 26.0 } else { 22.0 };
        for i in 0..d.len() {
            let mut gap = d[(i + 1) % d.len()] - d[i];
            if gap <= 0.0 {
                gap += 2.0 * PI;
            }
            if !(0.45..=2.4).contains(&gap) {
                continue;
            }
            let p = [n.at[0] + d[i].cos() * l, n.at[1] + d[i].sin() * l];
            let q = [n.at[0] + (d[i] + gap).cos() * l, n.at[1] + (d[i] + gap).sin() * l];
            let mid = [
                n.at[0] + (d[i] + gap / 2.0).cos() * l * 0.78,
                n.at[1] + (d[i] + gap / 2.0).sin() * l * 0.78,
            ];
            f.stamp(|x| sd_seg(x, p, mid, 5.5, 3.6), bbox(&[p, mid], 30.0), 8.0, false);
            f.stamp(|x| sd_seg(x, mid, q, 3.6, 5.5), bbox(&[mid, q], 30.0), 8.0, false);
        }
    }
    // The two module frames: machined hexagons grown out of the members.
    for id in ["SPD", "TIL"] {
        let c = fr.nodes[fr.find(id)].at;
        let outer = hexagon(c, 144.0);
        f.stamp(
            |p| (sd_poly(p, &outer) + 10.0).abs() - 8.0,
            [c[0] - 170.0, -150.0, c[0] + 170.0, 150.0],
            14.0,
            false,
        );
        for v in hexagon(c, 134.0) {
            f.stamp(
                |p| (p[0] - v[0]).hypot(p[1] - v[1]) - 14.0,
                [v[0] - 30.0, v[1] - 30.0, v[0] + 30.0, v[1] + 30.0],
                10.0,
                false,
            );
        }
        let inner = hexagon(c, 125.0);
        f.stamp(
            |p| sd_poly(p, &inner),
            [c[0] - 130.0, -130.0, c[0] + 130.0, 130.0],
            0.0,
            true,
        );
    }
    // Lamp bars and the two column-mount pads.
    for c in LAMPS {
        f.stamp(
            |p| sd_seg(p, [c[0] - 30.0, c[1]], [c[0] + 30.0, c[1]], 18.0, 18.0),
            [c[0] - 62.0, c[1] - 30.0, c[0] + 62.0, c[1] + 30.0],
            8.0,
            false,
        );
    }
    for s in [-1.0_f32, 1.0] {
        // Long enough that the logo zone (140 x 36 at 400..540) clears the pad bolts at ±104 (R0).
        f.stamp(
            |p| {
                sd_seg(
                    p,
                    [s * PAD_X - PAD_HALF, 196.0],
                    [s * PAD_X + PAD_HALF, 196.0],
                    30.0,
                    30.0,
                )
            },
            [s * PAD_X - 140.0, 140.0, s * PAD_X + 140.0, 240.0],
            14.0,
            false,
        );
    }
    // The beam windows are cut through (the lenses sit in them), and the gear sits in clear black.
    for (c, corners) in windows() {
        f.stamp(
            |p| sd_window(p, c, &corners),
            [c[0] - 62.0, c[1] - 24.0, c[0] + 62.0, c[1] + 24.0],
            0.0,
            true,
        );
    }
    f.stamp(|p| p[0].hypot(p[1]) - 157.0, [-160.0, -160.0, 160.0, 160.0], 0.0, true);
    f
}

/// Spot faces (turned discs under bolts): centre and radius.
fn spot_faces() -> Vec<([f32; 2], f32)> {
    let fr = Frame3::board_v3();
    let mut v: Vec<([f32; 2], f32)> = Vec::new();
    for id in ["FL", "FR", "RL", "RR"] {
        v.push((fr.nodes[fr.find(id)].at, 34.0));
    }
    for id in ["TF1", "TF2", "BFL", "BFR", "BL", "BR"] {
        v.push((fr.nodes[fr.find(id)].at, 11.0));
    }
    for s in [-1.0_f32, 1.0] {
        for dx in [-PAD_BOLT, PAD_BOLT] {
            v.push(([s * PAD_X + dx, 196.0], 13.0));
        }
    }
    for x in [-560.0, 560.0] {
        v.push(([x, -278.0], 17.0));
    }
    // The limiter strobe's turned seat (its lens is a separate part, lit by the kit).
    v.push((strobe(), STROBE_R));
    v
}

/// Column-mount pads: centre x (±), half length of the pad's spine and its bolts' offset.
const PAD_X: f32 = 470.0;
const PAD_HALF: f32 = 94.0;
const PAD_BOLT: f32 = 104.0;

/// The one part that strobes on the limiter (R0, RL13): a turned lens in the hub ring's top
/// boss, where the bolt at 90° was. Seat radius 16 px (32 px across, under the 42 px limit).
pub fn strobe() -> [f32; 2] {
    pol(R0, 90.0)
}
/// The strobe seat's radius; the lens is 12 px.
pub const STROBE_R: f32 = 16.0;
const STROBE_LENS_R: f32 = 12.0;

/// Hex flange bolts: centre and across-corners radius.
fn bolts() -> Vec<([f32; 2], f32)> {
    let fr = Frame3::board_v3();
    // The hub ring's eight bosses, but the top one (90°) holds the strobe lens instead.
    let mut v: Vec<([f32; 2], f32)> = (0..8)
        .filter(|&m| m != 2)
        .map(|m| (pol(170.0, m as f32 * 45.0), 6.0))
        .collect();
    for id in ["TF1", "TF2", "BFL", "BFR", "BL", "BR"] {
        v.push((fr.nodes[fr.find(id)].at, 6.0));
    }
    for s in [-1.0_f32, 1.0] {
        for dx in [-PAD_BOLT, PAD_BOLT] {
            v.push(([s * PAD_X + dx, 196.0], 7.0));
        }
    }
    for x in [-560.0, 560.0] {
        v.push(([x, -278.0], 8.0));
    }
    for id in ["SPD", "TIL"] {
        for c in hexagon(fr.nodes[fr.find(id)].at, 134.0) {
            v.push((c, 5.0));
        }
    }
    v
}

/// Bond grooves: a point on each member 40 px past its node's body, the member's direction there
/// and its half width.
fn bonds() -> Vec<([f32; 2], [f32; 2], f32)> {
    let fr = Frame3::board_v3();
    let mut v = Vec::new();
    for m in &fr.members {
        for (end, id) in [(false, m.a), (true, m.b)] {
            let n = &fr.nodes[id];
            if matches!(n.kind, Kind::Hex | Kind::Boss) {
                continue;
            }
            let seq: Vec<[f32; 2]> = if end {
                m.pts.iter().rev().copied().collect()
            } else {
                m.pts.clone()
            };
            let want = n.r + 40.0;
            let mut acc = 0.0;
            for w in seq.windows(2) {
                let (a, b) = (w[0], w[1]);
                let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                if acc + l >= want && l > 0.0 {
                    let t = (want - acc) / l;
                    v.push((
                        [lerp(a[0], b[0], t), lerp(a[1], b[1], t)],
                        [(b[0] - a[0]) / l, (b[1] - a[1]) / l],
                        m.ra.max(m.rb) + 2.0,
                    ));
                    break;
                }
                acc += l;
            }
        }
    }
    v
}

/// The section height at depth `t` inside the casting: round up to [`BEV`], then a gentle crown.
fn section(t: f32) -> f32 {
    if t <= 0.0 {
        0.0
    } else if t < BEV {
        (BEV * BEV - (BEV - t).powi(2)).sqrt()
    } else {
        BEV + (0.18 * (t - BEV)).min(5.0)
    }
}

/// The casting as a height-field mesh: a vertex at every whole px of the envelope that touches
/// the casting; vertices just outside are pulled onto the outline (height 0), so the silhouette
/// is smooth, not stepped. Spot faces are pressed 3 px under the top; bond grooves are cut 2.6 px.
pub fn casting_mesh(f: &Field) -> geom::Mesh {
    let (w, h) = (f.w, f.h);
    let inside = |i: usize, j: usize| f.at(i, j) < 0.0;
    let mut used = vec![false; w * h];
    for j in 0..h - 1 {
        for i in 0..w - 1 {
            if inside(i, j) || inside(i + 1, j) || inside(i, j + 1) || inside(i + 1, j + 1) {
                for (a, b) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)] {
                    used[b * w + a] = true;
                }
            }
        }
    }
    let spots = spot_faces();
    let grooves = bonds();
    let mut index = vec![u32::MAX; w * h];
    let mut verts = Vec::new();
    for j in 0..h {
        for i in 0..w {
            if !used[j * w + i] {
                continue;
            }
            let d = f.at(i, j);
            let p = f.pos(i, j);
            let v = if d >= 0.0 {
                // Pull onto the outline along the gradient.
                let gx = f.at((i + 1).min(w - 1), j) - f.at(i.saturating_sub(1), j);
                let gy = f.at(i, (j + 1).min(h - 1)) - f.at(i, j.saturating_sub(1));
                let g = gx.hypot(gy).max(1e-4);
                let k = d.min(1.0);
                [p[0] - gx / g * k, p[1] - gy / g * k, 0.0]
            } else {
                let mut z = section(-d);
                for (c, r) in &spots {
                    let q = (p[0] - c[0]).hypot(p[1] - c[1]);
                    if q < r + 2.0 && -d > 1.0 {
                        z = z.min(BEV - if q < *r { 3.0 } else { 5.0 });
                    }
                }
                for (c, u, half) in &grooves {
                    let along = (p[0] - c[0]) * u[0] + (p[1] - c[1]) * u[1];
                    let across = (-(p[0] - c[0]) * u[1] + (p[1] - c[1]) * u[0]).abs();
                    if across < *half && along.abs() < 1.0 {
                        z -= 2.6;
                    }
                }
                [p[0], p[1], z.max(0.0)]
            };
            index[j * w + i] = verts.len() as u32;
            verts.push(v);
        }
    }
    let mut faces = Vec::new();
    for j in 0..h - 1 {
        for i in 0..w - 1 {
            let q = [
                index[j * w + i],
                index[j * w + i + 1],
                index[(j + 1) * w + i + 1],
                index[(j + 1) * w + i],
            ];
            let any_in = inside(i, j) || inside(i + 1, j) || inside(i, j + 1) || inside(i + 1, j + 1);
            if !any_in || q.contains(&u32::MAX) {
                continue;
            }
            // CCW seen from +z (screen y runs down, so the screen-clockwise order is CCW in z-up).
            faces.push(vec![q[0], q[3], q[2]]);
            faces.push(vec![q[0], q[2], q[1]]);
        }
    }
    let mats = vec![0; faces.len()];
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

// ---------------------------------------------------------------- materials

mod m {
    use super::{mat, Mat};

    /// The printed node skin: dark satin bead-blast (the Spyder's NeuralNode, `ref_26`), the
    /// library's machined aluminium recoloured, rougher.
    pub fn skin() -> Mat {
        mat::machined_alu()
            .color([0.22, 0.23, 0.245])
            .rough(0.5)
            .named("printed_skin")
    }

    /// Turned spot faces round the bolts.
    pub fn spot() -> Mat {
        mat::spun([0.36, 0.37, 0.38]).named("spot_face")
    }

    /// Hex flange bolt heads.
    pub fn bolt() -> Mat {
        mat::polished([0.45, 0.46, 0.47]).rough(0.18).named("bolt")
    }

    /// The smoked window lenses (the kit lights them from inside).
    pub fn lens() -> Mat {
        mat::piano_black().rough(0.22).named("smoked_lens")
    }
}

/// A window lens's outline: the cut's rounded outline (the inset polygon offset by
/// [`WIN_R`]) grown by 1 px so the lens leaves no gap, wound positive.
fn lens_outline(c: [f32; 2], corners: &[[f32; 2]; 4]) -> Outline {
    let inset: Vec<[f32; 2]> = corners
        .iter()
        .map(|q| {
            [
                q[0] - (q[0] - c[0]).signum() * WIN_R,
                q[1] - (q[1] - c[1]).signum() * WIN_R,
            ]
        })
        .collect();
    let r = WIN_R + 1.0;
    // Outward normal of the edge a→b (the inset polygon runs clockwise on screen: TL, TR, BR, BL).
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-6);
        [dy / l, -dx / l]
    };
    let mut pts = Vec::new();
    for i in 0..4 {
        let (prev, v, next) = (inset[(i + 3) % 4], inset[i], inset[(i + 1) % 4]);
        let (n0, n1) = (normal(prev, v), normal(v, next));
        let (a0, mut a1) = (n0[1].atan2(n0[0]), n1[1].atan2(n1[0]));
        while a1 < a0 {
            a1 += 2.0 * PI;
        }
        for s in 0..=6 {
            let a = lerp(a0, a1, s as f32 / 6.0);
            pts.push([v[0] + r * a.cos(), v[1] + r * a.sin()]);
        }
    }
    let mut o = Outline { points: pts };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// The plate scene (cockpit).
fn plate_scene() -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("bionic_spaceframe_plate_cockpit", fr.scaled(MASTER_SCALE));
    sc.samples = SAMPLES;
    sc.passes = beauty_only();
    sc.rig = satin_rig(&sc.rig);
    let field = casting_field();
    sc.add(Part::mesh(
        "casting",
        [0.0, 0.0],
        0.0,
        casting_mesh(&field),
        vec![m::skin()],
    ));
    for (k, (c, r)) in spot_faces().into_iter().enumerate() {
        sc.add(Part::face(&format!("spot_{k}"), c, BEV - 3.0, r, m::spot()));
    }
    for (k, (c, r)) in bolts().into_iter().enumerate() {
        sc.add(Part::ring(
            &format!("washer_{k}"),
            c,
            BEV - 3.0,
            r * 0.5,
            r + 3.0,
            1.2,
            m::bolt(),
        ));
        sc.add(Part::extrude(
            &format!("bolt_{k}"),
            Outline { points: hexagon(c, r) },
            BEV - 1.8,
            3.4,
            0.8,
            m::bolt(),
        ));
    }
    for (k, (c, corners)) in windows().into_iter().enumerate() {
        sc.add(Part::extrude(
            &format!("lens_{k}"),
            lens_outline(c, &corners),
            0.0,
            BEV - 4.0,
            0.6,
            m::lens(),
        ));
    }
    // The limiter strobe's lens, dark in the plate: the kit draws it white-hot on the on-phase.
    sc.add(Part::face("strobe_lens", strobe(), BEV - 2.6, STROBE_LENS_R, m::lens()));
    sc
}

/// The hero rig turned down for a dark satin casting (plate v1 read #6C6E70, flat at the cap,
/// against the board's #2F3033): the whole rig at 0.4, and the two overhead skies a further
/// 0.35, because the casting's flat crowns mirror them evenly; the key and rim then model the
/// round flanks.
fn satin_rig(base: &crate::hero::rig::Rig) -> crate::hero::rig::Rig {
    let mut r = base.clone().power(RIG_POWER);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_POWER;
        }
    }
    r
}
/// Highlight roll-off: linear luminance above `KNEE` rolls towards `CEILING` (stage 4).
const KNEE: f32 = 0.12;
const CEILING: f32 = 0.30;
// The static-highlight rule's ceiling for a plate's glints is 0.35 (Lead · Design).
const _: () = assert!(KNEE < CEILING && CEILING <= 0.35);
const RIG_POWER: f32 = 0.4;
const SKY_POWER: f32 = 0.35;

fn beauty_only() -> Passes {
    Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    }
}

/// Builds the set: the cockpit plate in three keys, and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("bionic_spaceframe")?;
    let sc = plate_scene();
    println!("  blender plate cockpit ({} parts)", sc.parts.len());
    let out = sc.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    let fr = sc.frame;
    let mut rows = Vec::new();
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::box_down(&img::load(path)?.to_channels(4), MASTER_SCALE.round().max(1.0) as usize);
        img::cap_highlights(&mut im, KNEE, CEILING);
        let name = format!("plate_cockpit_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\bionic_spaceframe\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1 at 2x then box-filtered, frame ({:.0}, {:.0}) {:.0}x{:.0} px, highlights rolled off from {KNEE} to under {CEILING}); key azimuth {:.0}° | MIT (asset-forge) | the printed frame (board v3): Michell spiral members smooth-unioned into webbed nodes, Warren-truss beam with ten smoked window lenses, hub ring, hexagon module frames, lamp bars, column-mount pads; dark satin bead-blast skin, turned spot faces, hex flange bolts, bond grooves |",
            im.w, im.h, bytes / 1024, sc.name, fr.x, fr.y, fr.w, fr.h, keys.get(i).copied().unwrap_or(0.0)
        ));
    }
    let mut md = String::from(
        "# BionicSpaceframe assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters bionic_spaceframe build --set bionic_spaceframe` (recipe `tools/asset-forge/src/recipes/bionic_spaceframe.rs`, plate v2 from board v3, the dark satin rig: hero rig x0.4, overhead skies x0.35). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), anchor-relative px). `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural frame when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spiral_families_cross_at_right_angles() {
        // r = R0 e^(±t): the tangent makes 45° with the radius, so the two families meet at 90°.
        for m in 0..8 {
            let a = spiral(m, 1.0, 0.0, PI / 8.0, 64);
            let b = spiral(m, -1.0, 0.0, PI / 8.0, 64);
            for (s, k) in [(&a, 32), (&b, 32)] {
                let (p, q) = (s[k], s[k + 1]);
                let (tx, ty) = (q[0] - p[0], q[1] - p[1]);
                let cos = (tx * p[0] + ty * p[1]) / (tx.hypot(ty) * p[0].hypot(p[1]));
                assert!(
                    (cos.acos().to_degrees() - 45.0).abs() < 0.2,
                    "{}",
                    cos.acos().to_degrees()
                );
            }
        }
    }

    #[test]
    fn the_frame_has_at_most_48_members_and_every_member_ends_in_a_node() {
        let f = Frame3::board_v3();
        assert!(f.members.len() <= 48, "{}", f.members.len());
        for m in &f.members {
            assert_eq!(m.pts[0], f.nodes[m.a].at);
            assert_eq!(*m.pts.last().unwrap_or(&[0.0, 0.0]), f.nodes[m.b].at);
        }
        let r1 = R0 * ring_step();
        // Board v3: R0 176, so ring 1 at 176 e^(π/8) = 260.66 and ring 2 at 176 e^(π/4) = 386.05.
        assert!((r1 - 260.66).abs() < 0.05, "{r1}");
        assert!((r1 * ring_step() - 386.05).abs() < 0.05, "{}", r1 * ring_step());
    }

    #[test]
    fn the_one_strobe_is_under_42_px_on_the_hub_ring_with_no_bolt_on_it() {
        let s = strobe();
        const { assert!(2.0 * STROBE_R <= 42.0 && STROBE_LENS_R < STROBE_R) };
        assert!((s[0].abs() < 0.01) && s[1] < 0.0, "top of the hub: {s:?}");
        assert!((s[0].hypot(s[1]) - 170.0).abs() <= 13.0, "on the hub ring");
        assert!(
            bolts()
                .iter()
                .all(|(b, r)| (b[0] - s[0]).hypot(b[1] - s[1]) > STROBE_R + r),
            "a bolt sits on the strobe"
        );
    }

    #[test]
    fn the_logo_zone_clears_the_pad_bolts() {
        // Logo zone on the right pad: x 400..540, y 178..214 (board v3 after R0).
        for (b, r) in bolts().into_iter().filter(|(b, _)| b[1] > 150.0 && b[0] > 0.0) {
            assert!(
                b[0] + r + 3.0 < 400.0 || b[0] - r - 3.0 > 540.0,
                "pad bolt at {b:?} in the logo zone"
            );
        }
    }

    #[test]
    fn the_windows_are_under_the_flash_limit_and_inside_the_beam() {
        for (c, q) in windows() {
            let h = q[3][1] - q[0][1];
            assert!(h <= 42.0, "window {h} px tall");
            assert!(c[1] - 19.0 > -312.0 && c[1] + 19.0 < -244.0);
        }
    }

    #[test]
    fn the_casting_stays_inside_the_envelope_and_clears_the_gear() {
        let f = casting_field();
        let mesh = casting_mesh(&f);
        assert!(!mesh.faces.is_empty());
        assert_eq!(mesh.faces.len(), mesh.mats.len());
        let n = mesh.verts.len() as u32;
        assert!(mesh.faces.iter().flatten().all(|&i| i < n));
        for v in &mesh.verts {
            assert!(v[0] >= ENV[0] && v[0] <= ENV[0] + ENV[2] && v[1] >= ENV[1] && v[1] <= ENV[1] + ENV[3]);
            assert!(
                v[0].hypot(v[1]) > 155.0 || v[2] == 0.0,
                "metal inside the gear window at {v:?}"
            );
            assert!(v[2] <= BEV + 5.0 + 1e-3);
        }
        // No casting on the envelope's edge: nothing is cut by the frame.
        for i in 0..f.w {
            assert!(f.at(i, 0) > 0.0 && f.at(i, f.h - 1) > 0.0);
        }
        for j in 0..f.h {
            assert!(f.at(0, j) > 0.0 && f.at(f.w - 1, j) > 0.0);
        }
    }

    #[test]
    fn the_section_is_round_then_crowned() {
        assert_eq!(section(0.0), 0.0);
        assert!((section(BEV) - BEV).abs() < 1e-5);
        assert!(section(BEV + 100.0) <= BEV + 5.0);
        assert!(section(2.0) < section(5.0));
    }
}
