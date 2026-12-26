//! BionicSpaceframe's bespoke assets (`assets/clusters/bionic_spaceframe/`, ledger
//! `assets/clusters/bionic_spaceframe/ASSETS.md`), set `bionic_spaceframe`, plate v3 on the
//! layout of board v3 (generator `gen3.mjs` in `D:\FH6\dashes\bionic_spaceframe\boards\v3\`).
//!
//! The dash has no panel and no dial: an open printed frame is the instrument. A Michell torque
//! wheel (two families of 45° logarithmic spirals round the gear hub, n = 8) carries every module
//! in a node, and a Warren-truss beam across the top holds the ten windows that are the dash's
//! only rev display. The frame stands on two bolted column mounts, as the Czinger 21C's printed
//! cowl lattice holds its display (`ref_20`).
//!
//! - **Printed skin (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of bead-blasted,
//!   laser-sintered aluminium, made neutral and pressed into the casting's surface as real relief
//!   ([`RELIEF`] px per standard deviation), so its grain takes the light of every key.
//! - **Plate (Blender, Cycles, the hero library), cockpit only:** one lit assembly at 1:1 over the
//!   envelope, every part at its true height:
//!   - the casting, a smooth union in three dimensions of round members, upright bosses, the hub
//!     ring, the beam, the module frames and the pads ([`Casting`]), its top surface found per
//!     column and meshed at one vertex per master px, its outline clipped to the border;
//!   - every opening milled the way the film's are: a polished rolled lip, a dark ledge, a bright
//!     land, a black wall ([`rim`]); the hub's bore and the four tyre sockets are turned;
//!   - turned spot faces with zinc flange bolts (`ref_05`, `ref_25`), socket joints with their
//!     brick-red bond seal (`ref_02`, `ref_04`, `ref_05`), black plates set in the pads as in the
//!     21C's rear caliper (`ref_04`), smoked lenses in the beam and the lamps.
//! - Real metal colours, the exposure lowered [`STOPS`] stops, two broad soft lights above and to
//!   the left for the rims (the film-grade rules). Three keys (`_k0` rest, `_k1`, `_k2` the G-swing keys),
//!   highlights rolled off from [`KNEE`] to under [`CEILING`].
//!
//! Not here: the window light (build-up, shift, the limiter strobe), the gear and its double
//! hexagon, speed, tiles, tyre rings, lamps and labels, the hub's limiter reflection and the
//! load-path glint: all are the dash's own draws over the plate.
//!
//! `cargo run --release -p asset-forge -- --masters bionic_spaceframe build --set bionic_spaceframe`
//! (local card, under the local GPU lock). The cluster draws its procedural frame when the files
//! are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{Mesh, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI, TAU};
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/bionic_spaceframe";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// Masters render at 2 px per 4K px (A8) and are box-filtered to the 1:1 runtime files.
const MASTER_SCALE: f32 = 2.0;
/// The cockpit envelope in anchor-relative px: x0, y0, w, h.
const ENV: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];
/// The casting's grid step (px): one vertex per master px.
const STEP: f32 = 0.5;
/// Where every wall ends (px): under the lowest lens.
const FLOOR: f32 = -10.0;
/// Above every part of the casting (px).
const SKY: f32 = 44.0;

/// The plate renders this many stops down (Blender view exposure): the metal keeps its own
/// colour, and the 16-bit master keeps the glints that Standard view would clip.
const STOPS: f32 = -3.0;
/// Highlight roll-off: linear luminance above `KNEE` rolls towards `CEILING` (stage 4,
/// 2026-12-16: from about 0.12 to about 0.30, the plate's p95 at or under 0.20).
const KNEE: f32 = 0.12;
const CEILING: f32 = 0.30;
// The static-highlight rule's ceiling for a plate's glints is 0.35 (Lead · Design).
const _: () = assert!(KNEE < CEILING && CEILING <= 0.35);

/// The printed skin. The prompt names only the surface, so SDXL draws no part into it.
const PRINTED_SKIN: Recipe = Recipe {
    name: "bionic_spaceframe_printed_skin",
    prompt: "extreme macro photograph of bead-blasted laser-sintered aluminium, a fine even grain of \
             tiny fused metal particles, satin pale grey metal, a completely flat surface filling the \
             whole frame, top-down, even soft diffuse light, seamless tileable texture, physically \
             based material scan",
    negative: "holes, craters, bolts, gears, letters, numbers, edges, scratches, brushed lines, stripes, \
               fabric, weave, concrete, cracks, rust, colour, glitter, bokeh, depth of field",
    seed: 68_021,
};
/// Size of the skin master.
const SKIN_SIZE: usize = 4096;
/// Local px one tile of the skin covers: 8 master px per 4K px, so its grain lands at 1 to 3 px.
const SKIN_TILE: f32 = 512.0;
/// The window (texture px) over which the skin's mean and spread are evened out, so that no
/// blotch wider than about 4 px is left to repeat.
const SKIN_WINDOW: usize = 32;
/// One standard deviation of the neutral skin round mid grey.
const SKIN_SPREAD: f32 = 0.16;
/// The relief pressed into the casting (px per standard deviation).
const RELIEF: f32 = 0.02;

/// The hub start radius (the spirals spring from the gear ring here).
const R0: f32 = 176.0;
/// Radius ratio between crossing rings: e^(π/8) for n = 8 spirals per family.
fn ring_step() -> f32 {
    (PI / 8.0).exp()
}

/// Screen point at radius `r`, math angle `deg` (counter-clockwise from +x, y down the screen).
fn pol(r: f32, deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [r * c, -r * s]
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The spiral r = R0 e^t at angle m·45° + sg·t (sg = +1 one family, −1 the other), t0..t1.
fn spiral(m: i32, sg: f32, t0: f32, t1: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let t = lerp(t0, t1, i as f32 / n as f32);
            pol(R0 * t.exp(), m as f32 * 45.0 + sg * t.to_degrees())
        })
        .collect()
}

// ---------------------------------------------------------------- the frame of board v3

/// What a node carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A start boss on the hub ring.
    Boss,
    /// A tyre-temperature node.
    Tyre,
    /// A foot (into the beam, or beside the lamps).
    Foot,
    /// A hexagonal module frame (speed, tiles); the frame is its body.
    Hex,
    /// A column-mount pad; the pad is its body.
    Pad,
}

/// One node.
#[derive(Debug, Clone)]
struct Node {
    /// Name (board ids).
    id: &'static str,
    /// Centre.
    at: [f32; 2],
    /// Boss radius.
    r: f32,
    /// Height of the axis of the members that meet here (px).
    z: f32,
    /// Height of the boss's machined top (px).
    top: f32,
    /// What it is.
    kind: Kind,
    /// Directions (screen radians) of the members that meet here.
    dirs: Vec<f32>,
}

impl Node {
    /// Where its boss stands: on the hub 2 px outside the start circle, so that the bolt's spot
    /// face clears the turned bore.
    fn lug(&self) -> [f32; 2] {
        let k = if self.kind == Kind::Boss { 1.0 + 2.0 / R0 } else { 1.0 };
        [self.at[0] * k, self.at[1] * k]
    }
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

/// Steps along a curved axis: fine enough that no step shows in the metal.
const FINE: usize = 96;
/// How far a member's middle sinks under its ends (px), so its crest runs from light to dark.
const DIP: f32 = 2.5;
/// How far the beam's lower chords bow away from it (px), as the braces of the 21C's dash carrier
/// do (`ref_02`, top).
const CHORD_BOW: f32 = 14.0;

impl Frame3 {
    fn find(&self, id: &str) -> usize {
        self.nodes.iter().position(|n| n.id == id).unwrap_or(0)
    }

    fn at(&self, id: &str) -> [f32; 2] {
        self.nodes[self.find(id)].at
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

    /// Board v3's frame (gen3.mjs, "geometry of the frame"). Two small moves make room for the
    /// machined edges: the outer beam feet stand 9 px lower, clear of the first and last windows'
    /// milled rims, and the tyre bosses are 3 px larger, for the turned sockets.
    fn board_v3() -> Self {
        let r1 = R0 * ring_step();
        let r2 = r1 * ring_step();
        let mut f = Frame3 {
            nodes: Vec::new(),
            members: Vec::new(),
        };
        let mut node = |id: &'static str, at: [f32; 2], r: f32, z: f32, top: f32, kind: Kind| {
            f.nodes.push(Node {
                id,
                at,
                r,
                z,
                top,
                kind,
                dirs: Vec::new(),
            });
        };
        const H: [&str; 8] = ["H0", "H1", "H2", "H3", "H4", "H5", "H6", "H7"];
        for (m, id) in H.iter().enumerate() {
            node(id, pol(R0, m as f32 * 45.0), 10.5, 12.0, 27.0, Kind::Boss);
        }
        node("FR", pol(r1, 22.5), 43.0, 12.0, 27.0, Kind::Tyre);
        node("FL", pol(r1, 157.5), 43.0, 12.0, 27.0, Kind::Tyre);
        node("RL", pol(r1, 202.5), 43.0, 12.0, 27.0, Kind::Tyre);
        node("RR", pol(r1, 337.5), 43.0, 12.0, 27.0, Kind::Tyre);
        node("TF1", pol(r1, 67.5), 17.0, 14.0, 35.0, Kind::Foot);
        node("TF2", pol(r1, 112.5), 17.0, 14.0, 35.0, Kind::Foot);
        node("SPD", [-r2 - 4.0, 0.0], 0.0, 11.0, 0.0, Kind::Hex);
        node("TIL", [r2 + 4.0, 0.0], 0.0, 11.0, 0.0, Kind::Hex);
        node("BFL", [-505.0, -241.0], 15.0, 14.0, 35.0, Kind::Foot);
        node("BFR", [505.0, -241.0], 15.0, 14.0, 35.0, Kind::Foot);
        node("PADL", [-PAD_X, PAD_Y], 0.0, 11.0, 0.0, Kind::Pad);
        node("PADR", [PAD_X, PAD_Y], 0.0, 11.0, 0.0, Kind::Pad);
        node("BL", [-150.0, 200.0], 16.0, 10.0, 26.0, Kind::Foot);
        node("BR", [150.0, 200.0], 16.0, 10.0, 26.0, Kind::Foot);
        let (t8, t4) = (PI / 8.0, PI / 4.0);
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
            f.link(a, b, spiral(m, sg, 0.0, t8, FINE), 9.0, 8.0);
        }
        for (a, b, m, sg) in [
            ("FR", "TIL", 1, -1.0),
            ("RR", "TIL", 7, 1.0),
            ("FL", "SPD", 3, 1.0),
            ("RL", "SPD", 5, -1.0),
        ] {
            f.link(a, b, spiral(m, sg, t8, t4, FINE), 8.0, 7.0);
        }
        for (a, b, ra, rb, bow) in [
            ("H5", "BL", 8.0, 7.0, 0.0),
            ("H6", "BL", 8.0, 7.0, 0.0),
            ("H6", "BR", 8.0, 7.0, 0.0),
            ("H7", "BR", 8.0, 7.0, 0.0),
            ("BL", "PADL", 8.0, 7.0, 0.0),
            ("BR", "PADR", 8.0, 7.0, 0.0),
            ("BL", "BR", 6.0, 6.0, 0.0),
            ("RL", "PADL", 8.0, 7.0, 0.0),
            ("RR", "PADR", 8.0, 7.0, 0.0),
            ("SPD", "BFL", 9.0, 10.0, 0.0),
            ("TIL", "BFR", 9.0, 10.0, 0.0),
            ("TF1", "BFR", 6.0, 6.0, CHORD_BOW),
            ("TF2", "BFL", 6.0, 6.0, CHORD_BOW),
        ] {
            let (pa, pb) = (f.at(a), f.at(b));
            let pts = (0..=FINE)
                .map(|s| {
                    let t = s as f32 / FINE as f32;
                    [lerp(pa[0], pb[0], t), lerp(pa[1], pb[1], t) + bow * (PI * t).sin()]
                })
                .collect();
            f.link(a, b, pts, ra, rb);
        }
        f
    }

    /// The bridges that web a node's crotches (the 21C's uprights and rocker, `ref_05`): between
    /// two neighbouring members an arc hollow towards the open side, which leaves a rounded
    /// triangular window at the boss. A crotch too wide for one gets a deep fillet against the
    /// boss instead. Three-dimensional points.
    fn webs(&self) -> Vec<Vec<[f32; 3]>> {
        let mut out = Vec::new();
        for n in self.nodes.iter().filter(|n| matches!(n.kind, Kind::Tyre | Kind::Foot)) {
            let mut d = n.dirs.clone();
            d.sort_by(f32::total_cmp);
            // How far out the arcs spring from the members: past the socket of a tyre, and far
            // enough along the acute corners of the beam for a window to open.
            let l = n.r
                + match (n.kind, n.id) {
                    (Kind::Tyre, _) => 32.0,
                    (_, "BFL" | "BFR") => 49.0,
                    _ => 36.0,
                };
            for i in 0..d.len() {
                let mut gap = d[(i + 1) % d.len()] - d[i];
                if gap <= 0.0 {
                    gap += TAU;
                }
                if !(0.45..=2.4).contains(&gap) {
                    continue;
                }
                let on = |a: f32, r: f32| [n.at[0] + a.cos() * r, n.at[1] + a.sin() * r];
                // The ends stop 5 px short of the members' axes: no hump on their far side.
                let inset = 5.0 / l;
                let (p, q) = (on(d[i] + inset, l), on(d[i] + gap - inset, l));
                // How far out the arc's middle stands: never past its chord, and on the boss
                // where less than 12 px would be left between the two.
                let chord = (0.5 * gap - inset).cos();
                let open = l * (0.94 * chord).min(0.8);
                let middle = if open < n.r + 12.0 { 0.92 * n.r } else { open };
                let c = on(d[i] + gap * 0.5, 2.0 * middle - l * chord);
                out.push(
                    (0..=FINE)
                        .map(|k| {
                            let t = k as f32 / FINE as f32;
                            let (u, v, w) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                            [
                                u * p[0] + v * c[0] + w * q[0],
                                u * p[1] + v * c[1] + w * q[1],
                                // Level at both ends, so no crease shows where it starts.
                                n.z - 1.0 - 2.5 * (PI * t).sin().powi(2),
                            ]
                        })
                        .collect(),
                );
            }
        }
        out
    }
}

/// The beam's sag (px) at `x`: its edges are two shallow arcs, the 21C lens cue.
fn sag(x: f32) -> f32 {
    6.0 * (1.0 - (x / 600.0).powi(2))
}

/// Column-mount pads: centre (± x), half length of the pad's spine, its bolts' offset, half height,
/// and the black plate set in each.
const PAD_X: f32 = 470.0;
const PAD_Y: f32 = 196.0;
const PAD_HALF: f32 = 94.0;
const PAD_BOLT: f32 = 105.5;
const PAD_R: f32 = 30.0;
const PAD_PLATE: [f32; 2] = [160.0, 46.0];
/// The lamp bars under the hub, strung on the lower struts (lamp centres; SPIN, FUEL, LIM, LOCK).
const LAMPS: [[f32; 2]; 4] = [[-285.0, 201.0], [-78.0, 201.0], [78.0, 201.0], [285.0, 201.0]];
/// The one part that strobes on the limiter (R0, RL13): a lens in the hub ring's top boss, where
/// the bolt at 90° was. Bezel radius 17 px (34 px across, under the 42 px limit), lens 12 px.
const STROBE: [f32; 2] = [0.0, -R0];
const STROBE_R: f32 = 17.0;
const STROBE_LENS_R: f32 = 12.0;
/// The strobe boss: radius and top.
const STROBE_BOSS: [f32; 2] = [20.0, 28.0];
/// The gear's clear black (px), and where the hub's turned bore ends and the casting begins.
const GEAR_R: f32 = 157.0;
const BORE_R: f32 = 168.0;
/// The hub ring's top (px).
const HUB_TOP: f32 = 24.0;
/// The tyre sockets: the radius of their floor and the width of their turned rim.
const SOCKET_R: f32 = 31.0;
const SOCKET_RIM: f32 = 6.6;
/// The module frames: circumradius of the band's outer hexagon, of its opening and of its bolts
/// (5 px further out than on the board, clear of the milled edge).
const HEX_OUT: f32 = 144.0;
const HEX_IN: f32 = 125.0;
const HEX_BOLT: f32 = 139.0;
/// Heights of the machined faces (px): the beam, the lamp bars, the pads and the module frames.
const BEAM_TOP: f32 = 30.0;
const LAMP_TOP: f32 = 20.0;
const PAD_TOP: f32 = 23.0;
const HEX_TOP: f32 = 22.0;

// ---------------------------------------------------------------- outlines

/// A rounded polygon: `core` (clockwise on screen; one point is a circle, two a stadium) grown by
/// `r`. Growing it further is exact, so a milled edge can follow it at any distance.
#[derive(Debug, Clone)]
struct RoundPoly {
    core: Vec<[f32; 2]>,
    r: f32,
}

impl RoundPoly {
    /// The outline grown by `by` px (`by >= -r`), clockwise on screen: the same number of points
    /// for every `by`, each on its own ray.
    fn ring(&self, by: f32) -> Vec<[f32; 2]> {
        let (n, r) = (self.core.len(), (self.r + by).max(0.0));
        if n == 1 {
            let c = self.core[0];
            return (0..96)
                .map(|k| {
                    let (s, cs) = (k as f32 * TAU / 96.0).sin_cos();
                    [c[0] + r * cs, c[1] + r * s]
                })
                .collect();
        }
        // Outward normal of the edge a→b.
        let normal = |a: [f32; 2], b: [f32; 2]| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-6);
            (-dx / l).atan2(dy / l)
        };
        let mut pts: Vec<[f32; 2]> = Vec::new();
        for i in 0..n {
            let (prev, v, next) = (self.core[(i + n - 1) % n], self.core[i], self.core[(i + 1) % n]);
            let (a0, mut a1) = (normal(prev, v), normal(v, next));
            while a1 < a0 {
                a1 += TAU;
            }
            let steps = (((a1 - a0) / FRAC_PI_2 * 10.0).ceil() as usize).max(3);
            for s in 0..=steps {
                let (sn, cs) = lerp(a0, a1, s as f32 / steps as f32).sin_cos();
                pts.push([v[0] + r * cs, v[1] + r * sn]);
            }
            // Along the straight edge a point every few px, so the rim follows a crowned face.
            let (sn, cs) = a1.sin_cos();
            let cuts = ((next[0] - v[0]).hypot(next[1] - v[1]) / 5.0).floor() as usize;
            for s in 1..cuts {
                let t = s as f32 / cuts as f32;
                pts.push([lerp(v[0], next[0], t) + r * cs, lerp(v[1], next[1], t) + r * sn]);
            }
        }
        pts
    }

    /// Signed distance to the outline: negative inside.
    fn sd(&self, p: [f32; 2]) -> f32 {
        sd_core(p, &self.core) - self.r
    }

    /// The bounding box grown by `m`.
    fn bounds(&self, m: f32) -> [f32; 4] {
        bbox(self.core.iter().copied(), self.r + m)
    }
}

fn bbox(pts: impl Iterator<Item = [f32; 2]>, m: f32) -> [f32; 4] {
    let b = pts.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]
    });
    [b[0] - m, b[1] - m, b[2] + m, b[3] + m]
}

fn holds(b: &[f32; 4], p: [f32; 2]) -> bool {
    p[0] >= b[0] && p[0] <= b[2] && p[1] >= b[1] && p[1] <= b[3]
}

/// Signed distance to a point, a segment or a closed polygon (negative inside a polygon).
fn sd_core(p: [f32; 2], pts: &[[f32; 2]]) -> f32 {
    let n = pts.len();
    if n == 1 {
        return (p[0] - pts[0][0]).hypot(p[1] - pts[0][1]);
    }
    let (mut d, mut s) = (f32::MAX, 1.0);
    let mut j = n - 1;
    for i in 0..n {
        let (ex, ey) = (pts[j][0] - pts[i][0], pts[j][1] - pts[i][1]);
        let (wx, wy) = (p[0] - pts[i][0], p[1] - pts[i][1]);
        let h = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
        d = d.min((wx - ex * h).powi(2) + (wy - ey * h).powi(2));
        let (c1, c2, c3) = (p[1] >= pts[i][1], p[1] < pts[j][1], ex * wy > ey * wx);
        if n > 2 && ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// A hexagon (flat sides top and bottom) of circumradius `r`, clockwise on screen.
fn hexagon(c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    (0..6)
        .map(|k| {
            let (s, cs) = (k as f32 * FRAC_PI_3).sin_cos();
            [c[0] + r * cs, c[1] + r * s]
        })
        .collect()
}

/// A window's half height and its corner radius (px).
const WIN_H: f32 = 19.0;
const WIN_R: f32 = 7.0;

/// The ten beam windows (Warren truss): centre and outline.
fn windows() -> Vec<([f32; 2], RoundPoly)> {
    (0..10)
        .map(|i| {
            let cx = -468.0 + i as f32 * 104.0;
            let cy = -278.0 - sag(cx);
            // Half widths at the top and the bottom edge.
            let (a, b): (f32, f32) = if i % 2 == 0 { (26.0, 56.0) } else { (56.0, 26.0) };
            // The trapezoid's sides moved in by the corner radius: grown back by it they are the
            // board's own sides, which the kit's lit windows follow.
            let k = WIN_R / (2.0 * WIN_H);
            let (lean, side) = (k * (b - a), k * (2.0 * WIN_H).hypot(b - a));
            let (a, b, h) = (a + lean - side, b - lean - side, WIN_H - WIN_R);
            let core = vec![[cx - a, cy - h], [cx + a, cy - h], [cx + b, cy + h], [cx - b, cy + h]];
            ([cx, cy], RoundPoly { core, r: WIN_R })
        })
        .collect()
}

fn circle(at: [f32; 2], r: f32) -> RoundPoly {
    RoundPoly { core: vec![at], r }
}

/// A stadium `w` by `h` px round `c`.
fn stadium(c: [f32; 2], w: f32, h: f32) -> RoundPoly {
    let half = (w - h) * 0.5;
    RoundPoly {
        core: vec![[c[0] - half, c[1]], [c[0] + half, c[1]]],
        r: h * 0.5,
    }
}

/// The black plate set in a pad: `side` −1 the performance line, +1 the logo zone (144 by 36 px
/// round ±470, 196).
fn pad_plate(side: f32) -> RoundPoly {
    let (x, r) = (side * PAD_X, 8.0);
    let (w, h) = (0.5 * PAD_PLATE[0] - r, 0.5 * PAD_PLATE[1] - r);
    RoundPoly {
        core: vec![
            [x - w, PAD_Y - h],
            [x + w, PAD_Y - h],
            [x + w, PAD_Y + h],
            [x - w, PAD_Y + h],
        ],
        r,
    }
}

/// What sits in an opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fill {
    /// A smoked lens the kit lights.
    Lens,
    /// A black anodised plate the kit letters.
    Plate,
    /// Nothing: the module's clear black.
    Clear,
}

/// A milled opening in the casting: its outline, how wide and how deep its machined edge is, and
/// what sits in it.
#[derive(Debug, Clone)]
struct Opening {
    name: String,
    outline: RoundPoly,
    /// Height of the machined face it is cut into (px).
    face: f32,
    width: f32,
    depth: f32,
    fill: Fill,
}

fn openings() -> Vec<Opening> {
    let mut v: Vec<Opening> = windows()
        .into_iter()
        .enumerate()
        .map(|(i, (_, outline))| Opening {
            name: format!("window_{i}"),
            outline,
            face: BEAM_TOP,
            width: 5.0,
            depth: 5.5,
            fill: Fill::Lens,
        })
        .collect();
    for (i, c) in LAMPS.into_iter().enumerate() {
        v.push(Opening {
            name: format!("lamp_{i}"),
            outline: stadium(c, 84.0, 30.0),
            face: LAMP_TOP,
            width: 3.0,
            depth: 3.4,
            fill: Fill::Lens,
        });
    }
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        v.push(Opening {
            name: format!("pad_{i}"),
            outline: pad_plate(side),
            face: PAD_TOP,
            width: 3.0,
            depth: 3.4,
            fill: Fill::Plate,
        });
    }
    let fr = Frame3::board_v3();
    for id in ["SPD", "TIL"] {
        let r = 5.0;
        v.push(Opening {
            name: format!("module_{id}"),
            outline: RoundPoly {
                core: hexagon(fr.at(id), HEX_IN - r / FRAC_PI_6.cos()),
                r,
            },
            face: HEX_TOP,
            width: 4.4,
            depth: 5.0,
            fill: Fill::Clear,
        });
    }
    v
}

// ---------------------------------------------------------------- the casting

/// A round member in three dimensions: an axis, its running length and its radius along it.
#[derive(Debug, Clone)]
struct Tube {
    pts: Vec<[f32; 3]>,
    s: Vec<f32>,
    ra: f32,
    rb: f32,
    /// How much wider its ends are than its middle (a share of the radius), and where along each
    /// half (0 the middle, 1 the end) it starts to widen.
    flare: [f32; 2],
    /// How a web's ends thin away inside its members: over so many px, to this share of the
    /// radius (0 px: they do not).
    tip: [f32; 2],
    /// Where a socket joint notches the member (running length).
    notches: Vec<f32>,
}

/// The members' flare: waisted like printed bone.
const BONE: [f32; 2] = [0.45, 0.45];
/// The webs' radius at the middle (px) and their flare: they grow out of the members.
const WEB_R: f32 = 4.2;
const WEB: [f32; 2] = [0.95, 0.1];
/// Without thin tips a fillet would swell every member where a web ends in it.
const WEB_TIP: [f32; 2] = [28.0, 0.05];

impl Tube {
    fn new(pts: Vec<[f32; 3]>, ra: f32, rb: f32, flare: [f32; 2]) -> Self {
        let mut s = vec![0.0; pts.len()];
        for i in 1..pts.len() {
            let (a, b) = (pts[i - 1], pts[i]);
            s[i] = s[i - 1] + (b[0] - a[0]).hypot(b[1] - a[1]).hypot(b[2] - a[2]);
        }
        Self {
            pts,
            s,
            ra,
            rb,
            flare,
            tip: [0.0, 1.0],
            notches: Vec::new(),
        }
    }

    /// A web between two members.
    fn web(pts: Vec<[f32; 3]>) -> Self {
        Self {
            tip: WEB_TIP,
            ..Self::new(pts, WEB_R, WEB_R, WEB)
        }
    }

    fn length(&self) -> f32 {
        self.s.last().copied().unwrap_or(0.0)
    }

    /// The radius at running length `s`, without its notches. The flare levels out at both ends,
    /// so no ridge shows where the member runs into its round cap.
    fn radius(&self, s: f32) -> f32 {
        let t = (s / self.length().max(1e-3)).clamp(0.0, 1.0);
        let [share, from] = self.flare;
        let flare = img::smoothstep(from, 1.0, (2.0 * t - 1.0).abs());
        let [over, least] = self.tip;
        let tip = if over > 0.0 {
            lerp(least, 1.0, img::smoothstep(0.0, over, s.min(self.length() - s)))
        } else {
            1.0
        };
        lerp(self.ra, self.rb, t) * (1.0 + share * flare) * tip
    }

    /// The widest it gets (px).
    fn widest(&self) -> f32 {
        self.ra.max(self.rb) * (1.0 + self.flare[0])
    }

    /// The member as the column over `p` sees it: px to its axis in plan, the axis's height at
    /// the nearest point and the radius there. The axes lie all but level, so the plan's nearest
    /// point serves every height, and with [`FINE`] short steps the surface shows no ridges.
    fn over(&self, p: [f32; 2]) -> [f32; 3] {
        let (mut best, mut at, mut z) = (f32::MAX, 0.0, 0.0);
        for i in 0..self.pts.len() - 1 {
            let (a, b) = (self.pts[i], self.pts[i + 1]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let w = [p[0] - a[0], p[1] - a[1]];
            let l2 = (e[0] * e[0] + e[1] * e[1]).max(1e-6);
            let h = ((w[0] * e[0] + w[1] * e[1]) / l2).clamp(0.0, 1.0);
            let d2 = (w[0] - e[0] * h).powi(2) + (w[1] - e[1] * h).powi(2);
            if d2 < best {
                best = d2;
                at = lerp(self.s[i], self.s[i + 1], h);
                z = lerp(a[2], b[2], h);
            }
        }
        let notch = self.notches.iter().fold(0.0_f32, |n, j| {
            n.max(2.8 * (1.0 - img::smoothstep(1.3, 2.9, (at - j - 0.3).abs())))
        });
        [best.sqrt(), z, self.radius(at) - notch]
    }

    /// The axis at running length `s`: the point and the unit direction.
    fn axis(&self, s: f32) -> ([f32; 3], [f32; 3]) {
        let i = (1..self.pts.len() - 1)
            .find(|&i| self.s[i] >= s)
            .unwrap_or(self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let l = (self.s[i] - self.s[i - 1]).max(1e-6);
        let t = (s - self.s[i - 1]) / l;
        (
            [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)],
            [(b[0] - a[0]) / l, (b[1] - a[1]) / l, (b[2] - a[2]) / l],
        )
    }
}

/// The plan of a casting body.
#[derive(Debug, Clone)]
enum Plan {
    /// A member (its own height comes from its axis).
    Tube(Tube),
    /// A rounded outline: bosses, the beam, the pads, the lamp bars.
    Solid(RoundPoly),
    /// The hub ring: centre-line radius and half width.
    Ring(f32, f32),
    /// A hexagonal band under an outer hexagon: from `.1` to `.2` px inside it.
    Band(Vec<[f32; 2]>, f32, f32),
}

/// The union of two bodies with a fillet between them that reaches `k` px. Its curvature starts
/// from nothing, so no crease shows where it begins.
fn fillet(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * h * k / 6.0
}

/// The widest fillet (px).
const FILLET: f32 = 16.0;

/// One body of the casting, joined to the ones before it with a fillet of `blend` px.
#[derive(Debug, Clone)]
struct Body {
    plan: Plan,
    /// Bottom and top (px).
    z: [f32; 2],
    /// Edge rounding (px).
    round: f32,
    blend: f32,
    bounds: [f32; 4],
}

/// Signed distance to a plan extruded from `z[0]` to `z[1]` with its edges rounded over `round`;
/// `flat` is the plan's own signed distance.
fn extruded(flat: f32, z: f32, zz: [f32; 2], round: f32) -> f32 {
    let a = flat + round;
    let b = (z - 0.5 * (zz[0] + zz[1])).abs() - 0.5 * (zz[1] - zz[0]) + round;
    a.max(b).min(0.0) + a.max(0.0).hypot(b.max(0.0)) - round
}

/// A machined face: the cutter takes everything above `face` inside `outline` grown by `grow`,
/// and the casting climbs back to its own height over the next [`RUNOUT`] px. A hole goes through.
#[derive(Debug, Clone)]
struct Cut {
    outline: RoundPoly,
    grow: f32,
    face: f32,
    hole: bool,
    bounds: [f32; 4],
}

/// Width of a cutter's run-out (px).
const RUNOUT: f32 = 6.0;

/// The casting: its bodies, binned on a coarse grid, and the cuts made in them.
struct Casting {
    bodies: Vec<Body>,
    cells: Vec<Vec<u16>>,
    cols: usize,
    cuts: Vec<Cut>,
}

/// Bin size (px).
const CELL: f32 = 24.0;

/// A body as one column of the grid sees it: a plan's signed distance, which does not change with
/// height, or what [`Tube::over`] gives.
type Column<'a> = Vec<(&'a Body, [f32; 3])>;

impl Casting {
    fn new() -> Self {
        let fr = Frame3::board_v3();
        let mut c = Casting {
            bodies: Vec::new(),
            cells: Vec::new(),
            cols: (ENV[2] / CELL).ceil() as usize,
            cuts: Vec::new(),
        };
        // The beam: a lens of two shallow arcs, its ends rounded like a lug.
        let arc = |k: usize, y: f32| {
            let x = -583.0 + k as f32 * 1166.0 / 24.0;
            [x, y - sag(x)]
        };
        let mut core: Vec<[f32; 2]> = (0..=24).map(|k| arc(k, -300.0)).collect();
        core.extend((0..=24).rev().map(|k| arc(k, -256.0)));
        c.solid(RoundPoly { core, r: 12.0 }, [5.0, BEAM_TOP], 8.0, 0.0);
        // The gear hub: the ring the spirals spring from.
        let hub = GEAR_R + 13.0;
        c.push(
            Plan::Ring(hub, 13.0),
            [2.0, HUB_TOP],
            7.0,
            0.0,
            [-184.0, -184.0, 184.0, 184.0],
        );
        for t in tubes(&fr) {
            let b = bbox(t.pts.iter().map(|p| [p[0], p[1]]), t.widest());
            c.push(Plan::Tube(t), [0.0; 2], 0.0, FILLET, b);
        }
        for pts in fr.webs() {
            let t = Tube::web(pts);
            let b = bbox(t.pts.iter().map(|p| [p[0], p[1]]), t.widest());
            c.push(Plan::Tube(t), [0.0; 2], 0.0, FILLET, b);
        }
        // The two module frames, grown out of the members, with a boss at each corner.
        for id in ["SPD", "TIL"] {
            let at = fr.at(id);
            let outer = hexagon(at, HEX_OUT);
            let b = bbox(outer.iter().copied(), 1.0);
            c.push(Plan::Band(outer, 2.0, 18.5), [3.0, HEX_TOP], 6.0, FILLET, b);
            for v in hexagon(at, HEX_BOLT) {
                c.boss(v, 11.5, [3.0, 26.0], 3.5, 12.0);
            }
        }
        // Lamp bars and the two column-mount pads, the pads with a raised lug at each end.
        for p in LAMPS {
            c.solid(stadium(p, 95.0, 41.0), [1.0, LAMP_TOP], 3.5, 12.0);
        }
        for side in [-1.0_f32, 1.0] {
            let at = [side * PAD_X, PAD_Y];
            c.solid(
                stadium(at, 2.0 * (PAD_HALF + PAD_R), 2.0 * PAD_R),
                [1.0, PAD_TOP],
                4.0,
                FILLET,
            );
            for dx in [-PAD_BOLT, PAD_BOLT] {
                c.boss([at[0] + dx, at[1]], 17.5, [1.0, 27.0], 3.5, 7.0);
            }
        }
        // Upright bosses at the nodes and the beam's ends, their tops machined.
        for n in fr.nodes.iter().filter(|n| n.r > 0.0) {
            if n.id == "H2" {
                c.boss(STROBE, STROBE_BOSS[0], [2.0, STROBE_BOSS[1]], 4.0, 13.5);
            } else {
                let round = if n.kind == Kind::Tyre { 5.0 } else { 3.5 };
                c.boss(n.lug(), n.r, [1.0, n.top], round, 15.0);
            }
        }
        for x in [-BEAM_BOLT, BEAM_BOLT] {
            c.boss([x, -278.0], 20.0, [5.0, 34.0], 4.0, 10.5);
        }
        // Every machined face is cut flat: the openings, the tyre sockets, the bolts' spot faces
        // and the strobe's seat.
        for o in openings() {
            c.cut(o.outline, o.width, o.face, true);
        }
        for id in TYRES {
            let n = &fr.nodes[fr.find(id)];
            c.cut(circle(n.at, SOCKET_R), SOCKET_RIM, n.top, true);
        }
        for b in bolts() {
            c.cut(circle(b.at, b.seat), 0.0, b.z, false);
        }
        c.cut(circle(STROBE, STROBE_R), 0.0, STROBE_BOSS[1], false);
        c.bin();
        c
    }

    fn cut(&mut self, outline: RoundPoly, grow: f32, face: f32, hole: bool) {
        let bounds = outline.bounds(grow + RUNOUT);
        self.cuts.push(Cut {
            outline,
            grow,
            face,
            hole,
            bounds,
        });
    }

    fn push(&mut self, plan: Plan, z: [f32; 2], round: f32, blend: f32, bounds: [f32; 4]) {
        self.bodies.push(Body {
            plan,
            z,
            round,
            blend,
            bounds,
        });
    }

    fn solid(&mut self, plan: RoundPoly, z: [f32; 2], round: f32, blend: f32) {
        let b = plan.bounds(0.0);
        self.push(Plan::Solid(plan), z, round, blend, b);
    }

    fn boss(&mut self, at: [f32; 2], r: f32, z: [f32; 2], round: f32, blend: f32) {
        self.solid(circle(at, r), z, round, blend);
    }

    /// Bins every body into the cells it can touch. No fillet reaches further than [`FILLET`], so
    /// that margin keeps every column exact at the surface.
    fn bin(&mut self) {
        let rows = (ENV[3] / CELL).ceil() as usize;
        self.cells = vec![Vec::new(); self.cols * rows];
        for (k, b) in self.bodies.iter().enumerate() {
            for j in 0..rows {
                for i in 0..self.cols {
                    let (x, y) = (ENV[0] + i as f32 * CELL, ENV[1] + j as f32 * CELL);
                    if b.bounds[0] < x + CELL + FILLET
                        && b.bounds[2] > x - FILLET
                        && b.bounds[1] < y + CELL + FILLET
                        && b.bounds[3] > y - FILLET
                    {
                        self.cells[j * self.cols + i].push(k as u16);
                    }
                }
            }
        }
    }

    /// The bodies over `(x, y)`.
    fn column<'a>(&'a self, x: f32, y: f32, out: &mut Column<'a>) {
        out.clear();
        let i = (((x - ENV[0]) / CELL).max(0.0) as usize).min(self.cols - 1);
        let j = (((y - ENV[1]) / CELL).max(0.0) as usize).min(self.cells.len() / self.cols - 1);
        for &k in &self.cells[j * self.cols + i] {
            let b = &self.bodies[usize::from(k)];
            let flat = match &b.plan {
                Plan::Tube(t) => t.over([x, y]),
                Plan::Solid(o) => [o.sd([x, y]), 0.0, 0.0],
                Plan::Ring(r, half) => [(x.hypot(y) - r).abs() - half, 0.0, 0.0],
                Plan::Band(o, near, far) => {
                    let d = -sd_core([x, y], o);
                    [(d - 0.5 * (near + far)).abs() - 0.5 * (far - near), 0.0, 0.0]
                }
            };
            out.push((b, flat));
        }
    }

    /// Signed distance to the casting at height `z` in a column.
    fn depth(column: &[(&Body, [f32; 3])], z: f32) -> f32 {
        column.iter().fold(1e3, |d, (b, [flat, axis, r])| {
            let v = match &b.plan {
                Plan::Tube(_) => flat.hypot(z - axis) - r,
                _ => extruded(*flat, z, b.z, b.round),
            };
            fillet(d, v, b.blend)
        })
    }

    /// The casting over `(x, y)` before it is machined: the lowest signed distance of the column
    /// (negative inside the silhouette) and the height of the top surface there.
    fn solve<'a>(&'a self, x: f32, y: f32, column: &mut Column<'a>) -> (f32, f32) {
        self.column(x, y, column);
        if column.is_empty() {
            return (1e3, 0.0);
        }
        let at = |z: f32| Self::depth(column, z);
        let (mut low, mut zl) = (f32::MAX, 0.0);
        for i in 0..=9 {
            let z = i as f32 * 4.0;
            let d = at(z);
            if d < low {
                (low, zl) = (d, z);
            }
        }
        // Near the silhouette the exact depth places the border.
        if low.abs() < 4.0 {
            let mut w = 2.0;
            while w > 0.05 {
                for z in [zl - w, zl + w] {
                    let d = at(z);
                    if d < low {
                        (low, zl) = (d, z);
                    }
                }
                w *= 0.5;
            }
        }
        if low >= 0.0 {
            return (low, zl);
        }
        // Down from above. The field changes by at most 1 px per px, so a step of its own value
        // never passes the surface; a ray that only grazes it is finished by bisection.
        let mut hi = SKY;
        for _ in 0..40 {
            let d = at(hi);
            if d < 0.002 {
                return (low, hi);
            }
            hi = (hi - d).max(zl);
            if hi <= zl {
                return (low, zl);
            }
        }
        let mut lo = zl;
        for _ in 0..14 {
            let mid = 0.5 * (lo + hi);
            if at(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (low, lo)
    }

    /// Px inside the strobe's boss, which bridges the turned bore.
    fn in_strobe_boss(p: [f32; 2]) -> f32 {
        STROBE_BOSS[0] - (p[0] - STROBE[0]).hypot(p[1] - STROBE[1])
    }

    /// Distance to the nearest hole, positive where the metal stays: the casting stops 0.4 px
    /// inside each machined edge's outer line. The gear's clear black is a hole too.
    fn solid_at(&self, p: [f32; 2]) -> f32 {
        let rho = p[0].hypot(p[1]);
        let gear = (rho - BORE_R + 0.4).max((rho - GEAR_R).min(Self::in_strobe_boss(p)));
        self.cuts
            .iter()
            .filter(|c| c.hole && holds(&c.bounds, p))
            .fold(gear, |d, c| d.min(c.outline.sd(p) - c.grow + 0.4))
    }

    /// The machined height at `p`, where the raw casting stands at `top`.
    fn machined(&self, p: [f32; 2], top: f32) -> f32 {
        let flat = |top: f32, d: f32, face: f32| lerp(top.min(face), top, img::smoothstep(0.3, RUNOUT, d));
        let bore = (p[0].hypot(p[1]) - BORE_R).max(Self::in_strobe_boss(p) + 0.5);
        self.cuts
            .iter()
            .filter(|c| holds(&c.bounds, p))
            .fold(flat(top, bore, HUB_TOP), |top, c| {
                flat(top, c.outline.sd(p) - c.grow, c.face)
            })
    }

    /// The casting as a mesh on a grid of `step` px, its border clipped to the outline, with a
    /// wall down to [`FLOOR`]. `skin` presses the printed grain into the surface.
    fn mesh(&self, step: f32, skin: Option<&Img>) -> Mesh {
        let (nx, ny) = ((ENV[2] / step) as usize, (ENV[3] / step) as usize);
        let at = |i: usize, j: usize| [ENV[0] + i as f32 * step, ENV[1] + j as f32 * step];
        let id = |i: usize, j: usize| j * (nx + 1) + i;
        // Per vertex: px to the nearest border (positive on metal) and the top's height.
        let mut field = vec![[-1.0_f32, 0.0]; (nx + 1) * (ny + 1)];
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(12));
        let rows = (ny + 1).div_ceil(workers);
        std::thread::scope(|s| {
            for (w, part) in field.chunks_mut(rows * (nx + 1)).enumerate() {
                s.spawn(move || {
                    let mut column = Vec::new();
                    for (n, v) in part.iter_mut().enumerate() {
                        let p = at(n % (nx + 1), w * rows + n / (nx + 1));
                        let (low, top) = self.solve(p[0], p[1], &mut column);
                        *v = [(-low).min(self.solid_at(p)), self.machined(p, top)];
                    }
                });
            }
        });
        let grain = |p: [f32; 2], d: f32| skin.map_or(0.0, |im| relief(im, p, step) * img::smoothstep(0.5, 2.5, d));
        let (mut verts, mut faces, mut mats) = (Vec::new(), Vec::new(), Vec::new());
        let mut corner = vec![u32::MAX; field.len()];
        let mut edge: HashMap<(usize, usize), u32> = HashMap::new();
        // A wall has its own top vertices, so smooth shading never smears the border.
        let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
        let mut column = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                if c.iter().all(|&(a, b)| field[id(a, b)][0] <= 0.0) {
                    continue;
                }
                let mut poly: Vec<(u32, bool)> = Vec::with_capacity(6);
                for k in 0..4 {
                    let (p, q) = (c[k], c[(k + 1) % 4]);
                    let (ip, iq) = (id(p.0, p.1), id(q.0, q.1));
                    let (dp, dq) = (field[ip][0], field[iq][0]);
                    let (pp, pq) = (at(p.0, p.1), at(q.0, q.1));
                    if dp > 0.0 {
                        if corner[ip] == u32::MAX {
                            corner[ip] = verts.len() as u32;
                            verts.push([pp[0], pp[1], field[ip][1] + grain(pp, dp)]);
                        }
                        poly.push((corner[ip], false));
                    }
                    if (dp > 0.0) != (dq > 0.0) {
                        let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                        let (x, y) = (lerp(pp[0], pq[0], t), lerp(pp[1], pq[1], t));
                        let v = *edge.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                            let top = self.solve(x, y, &mut column).1;
                            verts.push([x, y, self.machined([x, y], top)]);
                            (verts.len() - 1) as u32
                        });
                        poly.push((v, true));
                    }
                }
                if poly.len() < 3 {
                    continue;
                }
                for k in 0..poly.len() {
                    let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                    if a.1 && b.1 {
                        let mut down = |v: u32| {
                            *walls.entry(v).or_insert_with(|| {
                                let [x, y, z] = verts[v as usize];
                                verts.push([x, y, z]);
                                verts.push([x, y, FLOOR]);
                                [(verts.len() - 2) as u32, (verts.len() - 1) as u32]
                            })
                        };
                        let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                        faces.push(vec![ta, tb, wb, wa]);
                        mats.push(1);
                    }
                }
                // Blender's y points up, so the order turns round.
                faces.push(poly.iter().rev().map(|v| v.0).collect());
                mats.push(0);
            }
        }
        Mesh {
            verts,
            faces,
            mats,
            smooth: true,
        }
    }
}

/// The printed skin's height (px) at `p`, averaged over one grid cell: its neutral grey times
/// [`RELIEF`] per standard deviation.
fn relief(im: &Img, p: [f32; 2], step: f32) -> f32 {
    let k = im.w as f32 / SKIN_TILE;
    let n = (step * k).round().max(1.0) as isize;
    let (u, v) = ((p[0] * k).floor() as isize, (p[1] * k).floor() as isize);
    let mut sum = 0.0;
    for b in 0..n {
        for a in 0..n {
            sum += im.get_wrap(u + a, v + b, 0);
        }
    }
    (sum / (n * n) as f32 - 0.5) / SKIN_SPREAD * RELIEF
}

/// The members as tubes, with their joints notched.
fn tubes(fr: &Frame3) -> Vec<Tube> {
    let mut v: Vec<Tube> = fr
        .members
        .iter()
        .map(|m| {
            let (za, zb) = (fr.nodes[m.a].z, fr.nodes[m.b].z);
            let last = (m.pts.len() - 1) as f32;
            let pts = m
                .pts
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let t = i as f32 / last;
                    [p[0], p[1], lerp(za, zb, t) - DIP * (PI * t).sin()]
                })
                .collect();
            Tube::new(pts, m.ra, m.rb, BONE)
        })
        .collect();
    for j in joints(fr, &v) {
        v[j.member].notches.push(j.s);
    }
    v
}

/// A socket joint: the casting's collar slips over the strut and a bond seal closes it.
#[derive(Debug, Clone, Copy)]
struct Joint {
    member: usize,
    /// Running length along the member.
    s: f32,
    /// +1 when the collar's casting lies towards the member's start, −1 towards its end.
    side: f32,
}

/// Where the struts plug into the castings: the member, the distance from its start (or, if
/// negative, from its end) and the side the collar is on.
const JOINTS: [(&str, &str, f32, f32); 14] = [
    ("TF1", "BFR", 70.0, 1.0),
    ("TF1", "BFR", -86.0, -1.0),
    ("TF2", "BFL", 70.0, 1.0),
    ("TF2", "BFL", -86.0, -1.0),
    ("SPD", "BFL", -86.0, -1.0),
    ("TIL", "BFR", -86.0, -1.0),
    ("RL", "PADL", 118.0, 1.0),
    ("RR", "PADR", 118.0, 1.0),
    ("BL", "PADL", 73.0, 1.0),
    ("BR", "PADR", 73.0, 1.0),
    // The tie plugs into both lamp bars, each side of the hub's lowest boss.
    ("BL", "BR", 134.0, 1.0),
    ("BL", "BR", -134.0, -1.0),
    ("H1", "TF1", 45.0, -1.0),
    ("H3", "TF2", 45.0, -1.0),
];

fn joints(fr: &Frame3, tubes: &[Tube]) -> Vec<Joint> {
    JOINTS
        .iter()
        .filter_map(|&(a, b, at, side)| {
            let (ia, ib) = (fr.find(a), fr.find(b));
            let member = fr.members.iter().position(|m| m.a == ia && m.b == ib)?;
            let l = tubes[member].length();
            let s = if at < 0.0 { l + at } else { at };
            Some(Joint { member, s, side })
        })
        .collect()
}

// ---------------------------------------------------------------- machined parts

/// One station across a machined edge: px outward from the opening, height (px), the material
/// slot of the band that starts here, and whether the edge stays crisp.
type Station = (f32, f32, u8, bool);

/// Slots of a machined edge.
const LIP: u8 = 0;
const LAND: u8 = 1;
const LEDGE: u8 = 2;
const WALL: u8 = 3;

/// A milled edge `w` px wide and `d` px deep, from the opening outward: a black wall, a bright
/// land, a dark ledge, then the lip that rolls up to the surface (height 0).
fn rim(w: f32, d: f32) -> Vec<Station> {
    let mut v = vec![
        (0.0, -d - 6.0, WALL, true),
        (0.0, -0.66 * d, LAND, true),
        (0.20 * w, -0.60 * d, WALL, true),
        (0.22 * w, -d, LEDGE, true),
        (0.46 * w, -0.96 * d, LIP, true),
    ];
    for k in 0..=7 {
        let (s, c) = (k as f32 / 7.0 * FRAC_PI_2).sin_cos();
        v.push((w - 0.54 * w * c, -0.90 * d * (1.0 - s) + 0.02, LIP, false));
    }
    v
}

/// Joins rings of the same number of points into a band per station pair. A crisp station gets a
/// ring of its own on each side, so smooth shading stops there.
fn bands(rings: &[Vec<[f32; 3]>], stations: &[Station], closed: bool) -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let n = rings.first().map_or(0, Vec::len) as u32;
    let mut add = |ring: &[[f32; 3]]| {
        let at = m.verts.len() as u32;
        m.verts.extend_from_slice(ring);
        at
    };
    let mut starts = Vec::with_capacity(rings.len());
    for (ring, st) in rings.iter().zip(stations) {
        let first = add(ring);
        starts.push((first, if st.3 { add(ring) } else { first }));
    }
    for i in 0..rings.len().saturating_sub(1) {
        let (a, b) = (starts[i].1, starts[i + 1].0);
        for k in 0..if closed { n } else { n - 1 } {
            let k1 = (k + 1) % n;
            m.faces.push(vec![a + k, a + k1, b + k1, b + k]);
            m.mats.push(stations[i].2);
        }
    }
    m
}

/// A milled edge swept round `o`, its lip at the height `face`.
fn sweep(o: &RoundPoly, stations: &[Station], face: f32) -> Mesh {
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .map(|s| {
            let z = if s.2 == WALL && s.0 == 0.0 { FLOOR } else { face + s.1 };
            o.ring(s.0).iter().map(|p| [p[0], p[1], z]).collect()
        })
        .collect();
    bands(&rings, stations, true)
}

/// The same edge turned on a lathe round an opening of radius `r`, its lip at height 0. `floor`
/// closes it with a turned disc `.0` px down, in slot 4.
fn turned(r: f32, stations: &[Station], floor: Option<f32>) -> Profile {
    let mut p = Profile::new();
    if let Some(z) = floor {
        p = p.sharp(0.0, z, 4).sharp(r, z, WALL);
    }
    for s in stations.iter().skip(usize::from(floor.is_some())) {
        p = p.sharp(r + s.0, s.1, s.2);
        if let Some(q) = p.points.last_mut() {
            q.sharp = s.3;
        }
    }
    p.build()
}

/// A lens or plate filling `o`: its edge rolls up over `rise` px to a flat top at `z`.
fn pillow(o: &RoundPoly, z: f32, rise: f32, over: f32) -> Mesh {
    let over = over.min(o.r * 0.98);
    let mut stations: Vec<Station> = vec![(0.0, 0.0, 0, false)];
    let mut rings = vec![o
        .ring(0.0)
        .iter()
        .map(|p| [p[0], p[1], z - rise - 3.0])
        .collect::<Vec<_>>()];
    for k in 0..=8 {
        let q = 1.0 - k as f32 / 8.0;
        let up = rise * (1.0 - q * q).max(0.0).sqrt();
        rings.push(
            o.ring(-over * (1.0 - q))
                .iter()
                .map(|p| [p[0], p[1], z - rise + up])
                .collect(),
        );
        stations.push((0.0, 0.0, 0, false));
    }
    let mut m = bands(&rings, &stations, true);
    let n = rings[0].len() as u32;
    let last = m.verts.len() as u32 - n;
    m.faces.push((0..n).map(|k| last + k).collect());
    m.mats.push(0);
    m
}

/// A hexagon bolt head, `r` px from its centre to a corner and `h` px high: a flat top, an edge
/// rolled over all round, so that its six sides show from above, and the 30° chamfer that takes
/// the six corners down.
fn hex_head(r: f32, h: f32) -> Mesh {
    const N: usize = 72;
    const ROLL: usize = 6;
    let flat = r * FRAC_PI_6.cos();
    let bevel = 0.20 * r;
    // The hexagon grown by `by` px at the height `z`, its corners cut down.
    let ring = |by: f32, z: f32| -> Vec<[f32; 3]> {
        (0..N)
            .map(|k| {
                let a = k as f32 * TAU / N as f32;
                let q = flat / (a % FRAC_PI_3 - FRAC_PI_6).cos() + by;
                [q * a.cos(), q * a.sin(), z - 0.62 * (q - 0.95 * flat).max(0.0)]
            })
            .collect()
    };
    let middle = (0..N)
        .map(|k| {
            let (s, c) = (k as f32 * TAU / N as f32).sin_cos();
            [0.02 * c, 0.02 * s, h]
        })
        .collect();
    let mut rings = vec![middle];
    let mut stations: Vec<Station> = vec![(0.0, 0.0, 0, true)];
    for k in 0..=ROLL {
        let (s, c) = (k as f32 / ROLL as f32 * FRAC_PI_2).sin_cos();
        rings.push(ring(-bevel * (1.0 - s), h - bevel * (1.0 - c)));
        stations.push((0.0, 0.0, 0, k == 0 || k == ROLL));
    }
    rings.push(ring(0.0, 0.0));
    stations.push((0.0, 0.0, 0, true));
    bands(&rings, &stations, true)
}

/// A joint's collar on its member: a band the size of a socket, its rolled mouth, the dark gap
/// with the seal in it, and the strut that runs on. Slots: skin, wall, seal, lip.
fn collar(t: &Tube, j: &Joint) -> Mesh {
    const SKIN: u8 = 0;
    const GAP: u8 = 1;
    const SEAL: u8 = 2;
    const MOUTH: u8 = 3;
    // Along the member from the casting to the strut, and px over the member's own radius.
    let stations: [Station; 17] = [
        (-13.0, -1.2, SKIN, false),
        (-12.2, 0.4, SKIN, false),
        (-11.4, 1.3, SKIN, false),
        (-10.4, 1.7, SKIN, false),
        (-2.0, 1.8, MOUTH, true),
        (-1.2, 1.7, MOUTH, false),
        (-0.6, 1.2, MOUTH, false),
        (-0.4, 0.5, GAP, true),
        (-0.4, -1.6, GAP, true),
        (-0.15, -1.6, SEAL, true),
        (0.05, -0.75, SEAL, false),
        (0.65, -0.75, SEAL, false),
        (0.85, -1.6, GAP, true),
        (1.0, -1.6, GAP, true),
        (1.0, -0.1, SKIN, true),
        (1.7, 0.15, SKIN, false),
        (4.6, 0.1, SKIN, false),
    ];
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .map(|st| {
            let s = j.s + st.0 * j.side;
            let (c, a) = t.axis(s);
            // Across the member, level, and up out of it.
            let l = a[0].hypot(a[1]).max(1e-6);
            let n = [-a[1] / l, a[0] / l, 0.0];
            let up = [-a[0] * a[2] / l, -a[1] * a[2] / l, l];
            let r = t.radius(s) + st.1;
            (0..=36)
                .map(|k| {
                    let (sn, cs) = ((k as f32 / 36.0 - 0.5) * 1.12 * PI).sin_cos();
                    let p = |i: usize| c[i] + r * (sn * n[i] + cs * up[i]);
                    [p(0), p(1), p(2)]
                })
                .collect()
        })
        .collect();
    bands(&rings, &stations, false)
}

/// Bolts at the beam's ends (± x).
const BEAM_BOLT: f32 = 562.0;
/// The four tyre nodes.
const TYRES: [&str; 4] = ["FL", "FR", "RL", "RR"];

/// A flange bolt on its turned spot face: centre, the boss's top, the spot face's radius and the
/// head's corner radius.
#[derive(Debug, Clone, Copy)]
struct Bolt {
    at: [f32; 2],
    z: f32,
    seat: f32,
    r: f32,
}

fn bolts() -> Vec<Bolt> {
    let fr = Frame3::board_v3();
    // The hub ring's eight bosses, but the top one (90°) holds the strobe lens instead.
    let mut v: Vec<Bolt> = fr
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, Kind::Boss | Kind::Foot) && n.id != "H2")
        .map(|n| Bolt {
            at: n.lug(),
            z: n.top,
            seat: n.r - 2.0,
            r: if n.kind == Kind::Boss { 5.0 } else { 6.6 },
        })
        .collect();
    for side in [-1.0_f32, 1.0] {
        for dx in [-PAD_BOLT, PAD_BOLT] {
            v.push(Bolt {
                at: [side * PAD_X + dx, PAD_Y],
                z: 27.0,
                seat: 15.0,
                r: 7.5,
            });
        }
        v.push(Bolt {
            at: [side * BEAM_BOLT, -278.0],
            z: 34.0,
            seat: 17.5,
            r: 9.0,
        });
    }
    for id in ["SPD", "TIL"] {
        for at in hexagon(fr.at(id), HEX_BOLT) {
            v.push(Bolt {
                at,
                z: 26.0,
                seat: 9.0,
                r: 4.7,
            });
        }
    }
    v
}

impl Bolt {
    /// The spot face, the washer, the flange and the head, clocked by `deg`.
    fn add(&self, sc: &mut Scene, k: usize, deg: f32) {
        let Bolt { at, z, seat, r } = *self;
        // The turned face stands 0.9 px proud with a polished edge.
        let face = Profile::new()
            .sharp(0.0, 0.9, 1)
            .round(seat - 0.9, 0.9, 0, 0.3)
            .sharp(seat, -0.2, 0)
            .sharp(seat, -5.0, 0)
            .build();
        sc.add(Part::lathe(
            &format!("seat_{k}"),
            at,
            z,
            face,
            vec![m::lip(), m::spot()],
        ));
        let w = 1.6 * r;
        let washer = Profile::new()
            .sharp(0.0, 1.3, 0)
            .round(w - 0.7, 1.3, 0, 0.3)
            .sharp(w, 0.5, 0)
            .sharp(w, 0.0, 0)
            .build();
        sc.add(Part::lathe(
            &format!("washer_{k}"),
            at,
            z + 0.9,
            washer,
            vec![m::washer()],
        ));
        let flange = Profile::new()
            .sharp(0.0, 2.0, 0)
            .round(1.02 * r, 1.9, 0, 0.5)
            .round(1.40 * r, 0.8, 0, 0.3)
            .sharp(1.40 * r, 0.0, 0)
            .build();
        sc.add(Part::lathe(
            &format!("flange_{k}"),
            at,
            z + 2.2,
            flange,
            vec![m::zinc()],
        ));
        let head = Part::mesh(
            &format!("head_{k}"),
            at,
            z + 3.9,
            hex_head(r, 0.95 * r),
            vec![m::zinc()],
        );
        sc.add(head.rotated(deg));
    }
}

// ---------------------------------------------------------------- materials

/// Real metal values; the exposure makes the plate dark (film-grade rule 1). Touching parts
/// differ in finish as well as in colour.
mod m {
    use super::{mat, metal, Mat};

    /// The casting: bead-blasted printed aluminium (`ref_02`, `ref_05`, `ref_25`), duller than
    /// anything machined.
    pub fn skin() -> Mat {
        mat::machined_alu()
            .color([0.84, 0.88, 0.95])
            .rough(0.58)
            .named("printed_skin")
    }
    /// The sockets' collars, cut to size: smoother than the printed skin.
    pub fn collar() -> Mat {
        mat::machined_alu()
            .color([0.80, 0.83, 0.88])
            .rough(0.26)
            .named("socket_collar")
    }
    /// Every polished edge.
    pub fn lip() -> Mat {
        mat::polished(metal::ALUMINIUM).rough(0.15).named("polished_lip")
    }
    /// The narrow lands and the hub's bore, turned bright.
    pub fn land() -> Mat {
        mat::spun([0.72, 0.74, 0.78]).rough(0.24).named("turned_land")
    }
    /// The ledges in shade.
    pub fn ledge() -> Mat {
        mat::brushed([0.16, 0.165, 0.18]).rough(0.34).named("milled_ledge")
    }
    /// Walls and gaps.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).named("wall")
    }
    /// The spot faces under the bolts.
    pub fn spot() -> Mat {
        mat::spun([0.50, 0.51, 0.53]).rough(0.30).named("spot_face")
    }
    /// Zinc-nickel bolts: a warm grey against the cool casting (`ref_25`).
    pub fn zinc() -> Mat {
        mat::polished([0.80, 0.76, 0.68]).rough(0.20).named("zinc_bolt")
    }
    /// Their washers.
    pub fn washer() -> Mat {
        mat::spun(metal::STEEL).rough(0.22).named("steel_washer")
    }
    /// The floors of the tyre sockets: a turned disc, anodised black.
    pub fn socket() -> Mat {
        mat::spun([0.085, 0.086, 0.092]).rough(0.42).named("socket_floor")
    }
    /// The plates in the pads: brushed, anodised black, dark enough for their print to read at a
    /// glance (2.5:1).
    pub fn plate() -> Mat {
        mat::brushed([0.055, 0.056, 0.061]).rough(0.38).named("black_plate")
    }
    /// The smoked lenses (the kit lights them from inside).
    pub fn lens() -> Mat {
        mat::piano_black().rough(0.10).named("smoked_lens")
    }
    /// The bond seal in every joint: brick-red silicone.
    pub fn seal() -> Mat {
        mat::matte([0.24, 0.036, 0.014]).rough(0.5).named("bond_seal")
    }
    /// A machined edge's slots.
    pub fn edge() -> Vec<Mat> {
        vec![lip(), land(), ledge(), wall()]
    }
}

// ---------------------------------------------------------------- the scene

/// The plate scene (cockpit): one assembly, lit once. `step` is the casting's grid.
fn plate_scene(step: f32, skin: Option<&Img>) -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("bionic_spaceframe_plate_cockpit", fr.scaled(MASTER_SCALE));
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    sc.rig.exposure = STOPS;
    // Something bright to mirror (the film's surround), above and to the left only: lit evenly
    // from all round, a satin casting shows no light side and no dark side, so it reads flat.
    let span = fr.w.max(fr.h);
    for (name, az, power) in [("cyc_n", -90.0_f32, 0.45), ("cyc_w", 180.0, 0.20)] {
        sc.rig
            .lights
            .push(Light::soft(name, az, 30.0, span * 2.2, span * 1.3, power));
    }

    let frame3 = Frame3::board_v3();
    sc.add(Part::mesh(
        "casting",
        [0.0, 0.0],
        0.0,
        Casting::new().mesh(step, skin),
        vec![m::skin(), m::wall()],
    ));
    for o in openings() {
        let edge = sweep(&o.outline, &rim(o.width, o.depth), o.face);
        sc.add(Part::mesh(
            &format!("{}_edge", o.name),
            [0.0, 0.0],
            0.0,
            edge,
            m::edge(),
        ));
        // A lens or a plate lies against the land's foot, 1.4 px under its bright line.
        let z = o.face - 0.66 * o.depth - 1.4;
        let (mesh, mat) = match o.fill {
            Fill::Lens => (pillow(&o.outline, z, 2.4, 6.5), m::lens()),
            Fill::Plate => (pillow(&o.outline, z, 0.6, 0.6), m::plate()),
            Fill::Clear => continue,
        };
        sc.add(Part::mesh(
            &format!("{}_fill", o.name),
            [0.0, 0.0],
            0.0,
            mesh,
            vec![mat],
        ));
    }
    // The hub's bore: a polished inner lip, a broad turned land, a dark step, and the lip that
    // rolls up to the casting.
    let mut bore = Profile::new()
        .sharp(GEAR_R, FLOOR, WALL)
        .sharp(GEAR_R, 13.0, LIP)
        .round(GEAR_R + 1.9, 15.0, LAND, 0.6)
        .sharp(GEAR_R + 6.8, 15.5, WALL)
        .sharp(GEAR_R + 7.0, 14.0, LEDGE)
        .sharp(GEAR_R + 8.0, 14.0, LIP);
    for k in 0..=8 {
        let (s, c) = (k as f32 / 8.0 * FRAC_PI_2).sin_cos();
        let r = BORE_R - (BORE_R - GEAR_R - 8.0) * c;
        bore = bore.round(r, HUB_TOP + 0.02 - 9.0 * (1.0 - s), LIP, 0.01);
    }
    sc.add(Part::lathe("hub_bore", [0.0, 0.0], 0.0, bore.build(), m::edge()));
    for id in TYRES {
        let mut mats = m::edge();
        mats.push(m::socket());
        let profile = turned(SOCKET_R, &rim(SOCKET_RIM, 7.0), Some(-8.0));
        sc.add(Part::lathe(
            &format!("socket_{id}"),
            frame3.at(id),
            frame3.nodes[frame3.find(id)].top,
            profile,
            mats,
        ));
    }
    for (k, b) in bolts().into_iter().enumerate() {
        // A bolt stops where its thread bites: no two heads are clocked alike.
        b.add(&mut sc, k, (k * 37 % 60) as f32);
    }
    let members = tubes(&frame3);
    for (k, j) in joints(&frame3, &members).iter().enumerate() {
        sc.add(Part::mesh(
            &format!("joint_{k}"),
            [0.0, 0.0],
            0.0,
            collar(&members[j.member], j),
            vec![m::collar(), m::wall(), m::seal(), m::lip()],
        ));
    }
    // The limiter strobe's lens in its bezel, dark in the plate: the kit draws it white-hot on
    // the on-phase.
    let bezel = Profile::new()
        .sharp(STROBE_LENS_R, -2.0, WALL)
        .sharp(STROBE_LENS_R, 1.6, LIP)
        .round(STROBE_LENS_R + 1.3, 3.0, LAND, 0.4)
        .round(STROBE_R - 1.1, 3.0, LIP, 0.4)
        .sharp(STROBE_R, 1.7, LIP)
        .sharp(STROBE_R, -0.5, WALL)
        .build();
    sc.add(Part::lathe("strobe_bezel", STROBE, STROBE_BOSS[1], bezel, m::edge()));
    sc.add(Part::dome(
        "strobe_lens",
        STROBE,
        STROBE_BOSS[1] - 1.4,
        STROBE_LENS_R,
        3.2,
        0.4,
        [m::lens(), m::lens()],
    ));
    sc
}

/// Builds the set: the printed skin (ComfyUI), the cockpit plate in three keys (Blender), and the
/// ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("bionic_spaceframe")?;
    println!("  comfyui printed skin ({SKIN_SIZE} px, seed {})", PRINTED_SKIN.seed);
    let textures = scratch.join("textures");
    let sdxl = texture::make_texture(&ctx.paths, &PRINTED_SKIN, SKIN_SIZE, &textures)?;
    let skin = img::neutral_luma(&img::load(&sdxl)?, SKIN_WINDOW, SKIN_SPREAD);
    img::save_png(
        &skin,
        &textures.join(format!("{}_relief.png", PRINTED_SKIN.name)),
        false,
        true,
    )?;
    let sc = plate_scene(STEP, Some(&skin));
    // The mesh holds the relief now, and Blender needs the memory (4096² in three channels).
    drop(skin);
    println!("  blender plate cockpit ({} parts)", sc.parts.len());
    let out = sc.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    let keys: Vec<f32> = core::iter::once(SWING[0]).chain(sc.swing.iter().copied()).collect();
    let fr = sc.frame;
    let mut rows = vec![format!(
        "| (no runtime file: pressed into the plate's casting) | seamless printed-aluminium skin | {SKIN_SIZE}x{SKIN_SIZE} | master | comfyui:bionic_spaceframe::PRINTED_SKIN (SDXL base 1.0 + refiner when installed, 1024², half-offset seam repaint, 4x-UltraSharp) seed={}, made neutral over {SKIN_WINDOW} px | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the grain of the bead-blasted casting: real relief, {RELIEF} px per standard deviation, one tile over {SKIN_TILE} px. Masters `D:\\FH6\\dashes\\bionic_spaceframe\\masters\\textures\\{}.png` and `_relief.png` |",
        PRINTED_SKIN.seed, PRINTED_SKIN.name,
    )];
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::box_down(&img::load(path)?.to_channels(4), MASTER_SCALE.round().max(1.0) as usize);
        img::cap_highlights(&mut im, KNEE, CEILING);
        let name = format!("plate_cockpit_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, {STOPS} stops, master `D:\\FH6\\dashes\\bionic_spaceframe\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1 at 2x then box-filtered, frame ({:.0}, {:.0}) {:.0}x{:.0} px, highlights rolled off from {KNEE} to under {CEILING}); key azimuth {:.0}° | MIT (asset-forge) | the printed frame (board v3): Michell spiral members smooth-unioned in 3D into webbed nodes, Warren-truss beam with ten smoked window lenses in milled edges, turned hub bore and tyre sockets, hexagon module frames, lamp bars, column-mount pads with black plates; bead-blasted printed aluminium, spot faces, zinc flange bolts, socket joints with their bond seal |",
            im.w, im.h, bytes / 1024, sc.name, fr.x, fr.y, fr.w, fr.h, keys.get(i).copied().unwrap_or(0.0)
        ));
    }
    let mut md = String::from(
        "# BionicSpaceframe assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters bionic_spaceframe build --set bionic_spaceframe` (recipe `tools/asset-forge/src/recipes/bionic_spaceframe.rs`, plate v3 on board v3's layout: real metal values under the hero rig and two soft surround lights, the exposure 3 stops down). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), anchor-relative px). `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural frame when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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
            for sg in [1.0, -1.0] {
                let s = spiral(m, sg, 0.0, PI / 8.0, 64);
                let (p, q) = (s[32], s[33]);
                let (tx, ty) = (q[0] - p[0], q[1] - p[1]);
                let cos = (tx * p[0] + ty * p[1]) / (tx.hypot(ty) * p[0].hypot(p[1]));
                let deg = cos.acos().to_degrees();
                assert!((deg - 45.0).abs() < 0.2, "{deg}");
            }
        }
    }

    #[test]
    fn the_frame_has_at_most_48_members_and_every_member_ends_in_a_node() {
        let f = Frame3::board_v3();
        assert!(f.members.len() <= 48, "{}", f.members.len());
        for m in &f.members {
            assert_eq!(m.pts[0], f.nodes[m.a].at);
            assert_eq!(*m.pts.last().unwrap(), f.nodes[m.b].at);
        }
        let r1 = R0 * ring_step();
        // Board v3: R0 176, so ring 1 at 176 e^(π/8) = 260.66 and ring 2 at 176 e^(π/4) = 386.05.
        assert!((r1 - 260.66).abs() < 0.05, "{r1}");
        assert!((r1 * ring_step() - 386.05).abs() < 0.05, "{}", r1 * ring_step());
    }

    #[test]
    fn a_grown_outline_keeps_its_points_and_its_distance() {
        for o in openings() {
            let base = o.outline.ring(0.0);
            for by in [-2.0, 3.0, 5.0] {
                let ring = o.outline.ring(by);
                assert_eq!(ring.len(), base.len(), "{}", o.name);
                for p in ring {
                    let d = o.outline.sd(p);
                    assert!((d - by).abs() < 0.02, "{} at {p:?}: {d} for {by}", o.name);
                }
            }
        }
    }

    #[test]
    fn a_lone_member_is_round() {
        let c = Casting::new();
        // The middle of the beam's right lower chord; the side away from the beam.
        let fr = Frame3::board_v3();
        let t = tubes(&fr);
        let k = fr
            .members
            .iter()
            .position(|m| m.a == fr.find("TF1") && m.b == fr.find("BFR"))
            .unwrap();
        let (p, a) = t[k].axis(200.0);
        let r = t[k].radius(200.0);
        let mut col = Vec::new();
        let top = c.solve(p[0], p[1], &mut col).1;
        assert!((top - p[2] - r).abs() < 0.1, "crest at {top}");
        let n = [-a[1], a[0]];
        let inside = c.solve(p[0] + n[0] * (r - 0.5), p[1] + n[1] * (r - 0.5), &mut col).0;
        let outside = c.solve(p[0] + n[0] * (r + 0.5), p[1] + n[1] * (r + 0.5), &mut col).0;
        assert!(inside < 0.0 && outside > 0.0, "{inside} {outside}");
    }

    #[test]
    fn a_web_thins_away_at_its_ends_and_nowhere_else() {
        for pts in Frame3::board_v3().webs() {
            let t = Tube::web(pts);
            let l = t.length();
            for s in [0.0, l] {
                assert!(t.radius(s) < 0.5, "{} px thick at its end", t.radius(s));
            }
            let middle = t.radius(0.5 * l);
            assert!(middle > 0.8 * WEB_R && middle < 1.2 * WEB_R, "{middle} over {l} px");
        }
    }

    #[test]
    fn the_one_strobe_is_under_42_px_on_the_hub_ring_with_no_bolt_on_it() {
        const { assert!(2.0 * STROBE_R <= 42.0 && STROBE_LENS_R < STROBE_R) };
        const { assert!(STROBE_R < STROBE_BOSS[0]) };
        assert!(
            (STROBE[0].hypot(STROBE[1]) - (GEAR_R + 13.0)).abs() <= 13.0,
            "on the hub ring"
        );
        for b in bolts() {
            let d = (b.at[0] - STROBE[0]).hypot(b.at[1] - STROBE[1]);
            assert!(d > STROBE_R + b.seat, "a bolt sits on the strobe");
        }
    }

    #[test]
    fn the_logo_zone_lies_on_its_plate_and_clears_the_pad_bolts() {
        // Logo zone on the right pad: x 398..542, y 178..214 (board v3.2).
        let plate = pad_plate(1.0);
        for p in [[398.0, 178.0], [542.0, 178.0], [542.0, 214.0], [398.0, 214.0]] {
            assert!(plate.sd(p) < 0.0, "{p:?} hangs over the plate's edge");
        }
        for b in bolts().iter().filter(|b| b.at[1] > 150.0 && b.at[0] > 300.0) {
            assert!(
                plate.sd(b.at) > b.seat + 3.0,
                "pad bolt at {:?} on the plate's rim",
                b.at
            );
        }
    }

    #[test]
    fn the_windows_are_under_the_flash_limit_and_their_rims_clear_the_feet_and_the_beam() {
        for (c, o) in windows() {
            let b = o.bounds(0.0);
            assert!((b[3] - b[1] - 38.0).abs() < 1e-3, "window {} px tall", b[3] - b[1]);
            // The side at half height is the trapezoid's own: 41 px from the centre.
            assert!(o.sd([c[0] + 41.0, c[1]]).abs() < 1e-3 && o.sd([c[0] - 41.0, c[1]]).abs() < 1e-3);
            assert!(c[1] - 19.0 - 5.0 > -312.0 - sag(c[0]) + 8.0 && c[1] + 19.0 + 5.0 < -244.0 - sag(c[0]));
            for bolt in bolts() {
                let gap = o.sd(bolt.at) - bolt.seat;
                assert!(gap > 5.0, "a bolt at {:?} stands on a window's rim ({gap})", bolt.at);
            }
        }
    }

    #[test]
    fn the_joints_sit_on_open_strut() {
        let fr = Frame3::board_v3();
        let t = tubes(&fr);
        let js = joints(&fr, &t);
        assert_eq!(js.len(), JOINTS.len(), "a joint names a member the frame does not have");
        for j in &js {
            let (p, _) = t[j.member].axis(j.s);
            assert!(j.s > 20.0 && j.s < t[j.member].length() - 20.0);
            for n in fr.nodes.iter().filter(|n| n.r > 0.0) {
                let d = (p[0] - n.at[0]).hypot(p[1] - n.at[1]);
                assert!(d > n.r + 16.0, "joint at {p:?} inside {}", n.id);
            }
            for l in LAMPS {
                let d = stadium(l, 95.0, 41.0).sd([p[0], p[1]]);
                assert!(d > 9.0, "joint at {p:?} {d} px from the lamp at {l:?}");
            }
        }
    }

    #[test]
    fn the_casting_stays_inside_the_envelope_and_clears_the_gear() {
        // A coarse grid: the shape, not the plate.
        let mesh = Casting::new().mesh(4.0, None);
        assert!(mesh.faces.len() > 10_000, "{}", mesh.faces.len());
        assert_eq!(mesh.faces.len(), mesh.mats.len());
        let n = mesh.verts.len() as u32;
        assert!(mesh.faces.iter().flatten().all(|&i| i < n));
        for v in &mesh.verts {
            assert!(v.iter().all(|c| c.is_finite()));
            assert!(v[0] > ENV[0] + 40.0 && v[0] < ENV[0] + ENV[2] - 40.0, "{v:?}");
            assert!(v[1] > ENV[1] && v[1] < ENV[1] + ENV[3], "{v:?}");
            assert!(v[0].hypot(v[1]) > GEAR_R - 0.5, "metal inside the gear window at {v:?}");
            assert!(v[2] < SKY - 4.0, "{v:?}");
        }
    }

    #[test]
    fn a_milled_edge_goes_from_a_black_wall_to_the_surface() {
        let r = rim(5.0, 5.5);
        assert_eq!((r[0].0, r[0].2), (0.0, WALL));
        let last = r.last().unwrap();
        assert!((last.0 - 5.0).abs() < 1e-3 && last.1.abs() < 0.05, "{last:?}");
        assert!(r.windows(2).all(|w| w[1].0 >= w[0].0), "the edge folds back");
        // The ledge lies under the land, and every slot is used.
        assert!(r[3].1 < r[1].1);
        for slot in [LIP, LAND, LEDGE, WALL] {
            assert!(r.iter().any(|s| s.2 == slot));
        }
    }

    #[test]
    fn a_bolt_head_has_six_rolled_sides_and_its_corners_cut_down() {
        let h = hex_head(8.0, 7.0);
        let top = h.verts.iter().map(|v| v[2]).fold(0.0_f32, f32::max);
        assert!((top - 7.0).abs() < 1e-3);
        // The corners stand lower than the flats: that is what the chamfer leaves.
        let z = |deg: f32| {
            h.verts
                .iter()
                .filter(|v| v[2] > 0.1 && (v[1].atan2(v[0]).to_degrees() - deg).abs() < 1.0)
                .max_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])))
                .map(|v| v[2])
                .unwrap()
        };
        assert!(z(0.0) < z(30.0) - 0.4, "{} {}", z(0.0), z(30.0));
        // Seen from above it is the hexagon: a corner reaches `r`, a side its flat.
        let reach = |deg: f32| {
            h.verts
                .iter()
                .filter(|v| (v[1].atan2(v[0]).to_degrees() - deg).abs() < 1.0)
                .map(|v| v[0].hypot(v[1]))
                .fold(0.0_f32, f32::max)
        };
        assert!((reach(0.0) - 8.0).abs() < 0.01, "{}", reach(0.0));
        assert!((reach(30.0) - 8.0 * FRAC_PI_6.cos()).abs() < 0.01, "{}", reach(30.0));
    }

    #[test]
    fn the_plate_is_one_scene_with_unique_part_names() {
        let sc = plate_scene(8.0, None);
        let mut names: Vec<&str> = sc.parts.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        let all = names.len();
        names.dedup();
        assert_eq!(all, names.len());
        assert!((sc.rig.exposure - STOPS).abs() < 1e-6);
        // Every slot a mesh uses has its material.
        for p in &sc.parts {
            if let crate::hero::part::Shape::Mesh(m) = &p.shape {
                let most = m.mats.iter().copied().max().unwrap_or(0);
                assert!(usize::from(most) < p.mats.len(), "{}: slot {most}", p.name);
            }
        }
    }
}
