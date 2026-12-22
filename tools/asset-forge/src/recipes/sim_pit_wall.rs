//! SimPitWall's bespoke assets (`assets/clusters/sim_pit_wall/`, ledger
//! `assets/clusters/sim_pit_wall/ASSETS.md`): the pit-wall analysis screen built as a laboratory
//! X-Y recorder, from board r5b (`D:\FH6\dashes\sim_pit_wall\boards\src\r5b\`, with the changes
//! Lead · Design asked for on 2026-12-22). The reference is a real Coulter X-Y Recorder II
//! (`D:\FH6\dashes\sim_pit_wall\research\references\ref_14_coulter_xy_recorder_ii.jpg`): a ruler
//! beam across the top, a brushed lower rail, and an arm that slides along both.
//!
//! Order (ComfyUI first, Blender last; AGENTS.md rule 14):
//! - **Granite (ComfyUI):** one SDXL macro of a black granite surface plate ([`GRANITE`]: base,
//!   refiner, 4x upscale to 4096 px), its brightness made neutral before Blender reads it. The
//!   beds' rims are cut from it. One tile is wider than the widest rim and each stone part names
//!   where on the tile it is cut ([`granite`]), so no tile edge falls on the stone and the seam
//!   repaint is left out: both seeds of the r4 grain (650401, 650402) failed on the cross and the
//!   crack streaks which that pass leaves.
//! - **Plates (Blender, Cycles):** everything that stands still, one lit assembly at true heights
//!   for each layout, registered to local px: `plate_<i>.png` over the cockpit envelope (the rev
//!   recorder, the g-g recorder and the report's clamp bar) and `compact_<i>.png` over the compact
//!   1200 x 540 box (the rev recorder at twice the thickness, for the openings that shrink it).
//! - **Sprites (Blender):** what moves: the rev arm, its pen carriage, the g-g slide and its tip
//!   carriage, and the compact arm and carriage. The cluster places them and draws their shadows,
//!   the lit tips, the hairline and the index marks.
//!
//! Every picture has three keys, [`SWING`]: `_0` is −135°, `_1` −160°, `_2` −110°; the cluster
//! cross-fades them with the virtual light. Print, numerals, ticks, the trace, the lit pipe and the
//! digits are the cluster's own drawing over the plates.
//!
//! `cargo run --release -p asset-forge -- --masters sim_pit_wall build --set sim_pit_wall`
//! (hold the local lane). The granite and every scene are cached by their fingerprints. The build
//! measures each runtime picture ([`Gate`]) and writes the files git keeps only when all of them
//! pass; a set that fails goes to `target/asset-forge/sim_pit_wall/rejected/` to be looked at.
//!
//! The hero library has no stone, and its brushed metal stretches the highlight along the grain, so
//! this recipe adds two material builders to the hero bpy ([`BPY_MATERIALS`]) and renders the
//! scenes itself ([`render`]), as `recipes/bosch_ddu.rs` does.
use super::gt7_hood_pro::{file_name, key_azimuth};
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{Models, Recipe, NEGATIVE};
use crate::hero::{plate_stats, Passes, Scene};
use crate::img::{self, Img};
use crate::paths::{Paths, UPSCALER};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/sim_pit_wall";
/// Cycles samples of every picture.
const SAMPLES: u32 = 256;
/// Render px per runtime px: the plates, and the small sprites.
const PLATE_SCALE: f32 = 2.0;
const SPRITE_SCALE: f32 = 4.0;

/// The full plate's frame (local px round the cockpit anchor, y down): `x, y, w, h`.
const PLATE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];
/// The compact plate's frame: the compact box (`COMPACT-BOX.md`), origin at its centre.
const COMPACT: [f32; 4] = [-600.0, -270.0, 1200.0, 540.0];

// ------------------------------------------------------------------------------------------------
// Geometry: board r5b in local px (its frame px minus the anchor (1920, 1835))
// ------------------------------------------------------------------------------------------------

/// A rounded rectangle in local px: left, top, width, height and corner radius.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
}

/// Segments of one rounded corner.
const CORNER: usize = 8;

impl Rect {
    const fn new(x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        Self { x, y, w, h, r }
    }

    /// Moved in by `d` px on every side (out for a negative `d`); the corner radius follows.
    fn inset(self, d: f32) -> Self {
        Self::new(
            self.x + d,
            self.y + d,
            self.w - 2.0 * d,
            self.h - 2.0 * d,
            (self.r - d).max(0.0),
        )
    }

    /// Its outline, clockwise on screen from the top-left corner. Every rectangle has the same
    /// number of points in the same order, so two of them can be joined by quads. A straight side
    /// starts and ends with a support point, so the smooth normals of a corner stay at the corner.
    fn outline(self) -> Vec<[f32; 2]> {
        let r = self.r.min(self.w * 0.5).min(self.h * 0.5).max(0.02);
        let support = |side: f32| ((side - 2.0 * r) * 0.3).clamp(0.0, 1.5);
        let (sx, sy) = (support(self.w), support(self.h));
        let (x0, y0, x1, y1) = (self.x, self.y, self.x + self.w, self.y + self.h);
        // Each corner: its centre, the angle it starts at, and the support points before and after.
        let corners = [
            ([x0 + r, y0 + r], 180.0_f32, [0.0, sy], [sx, 0.0]),
            ([x1 - r, y0 + r], 270.0, [-sx, 0.0], [0.0, sy]),
            ([x1 - r, y1 - r], 0.0, [0.0, -sy], [-sx, 0.0]),
            ([x0 + r, y1 - r], 90.0, [sx, 0.0], [0.0, -sy]),
        ];
        let mut points = Vec::with_capacity(corners.len() * (CORNER + 3));
        for ([cx, cy], from, before, after) in corners {
            let at = |k: usize| {
                let a = (from + 90.0 * k as f32 / CORNER as f32).to_radians();
                [cx + r * a.cos(), cy + r * a.sin()]
            };
            let (first, last) = (at(0), at(CORNER));
            points.push([first[0] + before[0], first[1] + before[1]]);
            points.extend((0..=CORNER).map(at));
            points.push([last[0] + after[0], last[1] + after[1]]);
        }
        points
    }

    /// `x, y, w, h`.
    const fn area(self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
}

/// The rev recorder: the ruler beam, the bed under the power trace, the light pipe's channel and
/// the lower rail.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RevBench {
    beam: Rect,
    /// The ruler's matte tape, let into the beam.
    tape: Rect,
    /// The end blocks that join the beam to the rail.
    cheeks: [Rect; 2],
    /// The black bed, from under the beam to the rail.
    bed: Rect,
    /// The bed's stone, at its two ends only.
    stone: [Rect; 2],
    /// Left and right end of the channel.
    channel: [f32; 2],
    /// Top and height of the channel's upper lip.
    lip: [f32; 2],
    /// Top and height of the light pipe.
    pipe: [f32; 2],
    rail: Rect,
    /// The rail's black window (the peak figure, or the live shift point).
    window: Rect,
    /// The beam's and the rail's rolled outer edge, and the polished cut round the tape and the
    /// window. Together they have to fit into the metal that is left beside the pocket.
    beam_edge: [f32; 2],
    rail_edge: [f32; 2],
    /// Screws: centre and radius.
    screws: &'static [[f32; 3]],
    /// How many times thicker than on the full layout the edges and heights are.
    k: f32,
}

/// The full layout (board `A`).
const REV: RevBench = RevBench {
    beam: Rect::new(-698.0, -318.0, 1396.0, 54.0, 7.0),
    tape: Rect::new(-684.0, -312.0, 1368.0, 43.0, 2.0),
    cheeks: [
        Rect::new(-698.0, -270.0, 28.0, 111.0, 3.0),
        Rect::new(670.0, -270.0, 28.0, 111.0, 3.0),
    ],
    bed: Rect::new(-670.0, -268.0, 1340.0, 107.0, 0.0),
    stone: [
        Rect::new(-670.0, -264.0, 11.0, 72.0, 0.5),
        Rect::new(659.0, -264.0, 11.0, 72.0, 0.5),
    ],
    channel: [-670.0, 670.0],
    lip: [-192.0, 5.0],
    pipe: [-187.0, 22.0],
    rail: Rect::new(-698.0, -161.0, 1396.0, 28.0, 5.0),
    window: Rect::new(122.0, -158.5, 554.0, 23.0, 2.0),
    beam_edge: [2.6, 1.3],
    rail_edge: [1.5, 0.8],
    screws: &[
        [-684.0, -238.0, 6.5],
        [-684.0, -182.0, 6.5],
        [684.0, -238.0, 6.5],
        [684.0, -182.0, 6.5],
        [-687.0, -147.0, 5.0],
        [687.0, -147.0, 5.0],
    ],
    k: 1.0,
};

/// The compact layout (board `K`, its half units doubled).
const REV_COMPACT: RevBench = RevBench {
    beam: Rect::new(-560.0, -258.0, 1120.0, 86.0, 14.0),
    tape: Rect::new(-542.0, -252.8, 1084.0, 74.8, 4.0),
    cheeks: [
        Rect::new(-560.0, -182.0, 36.0, 146.0, 6.0),
        Rect::new(524.0, -182.0, 36.0, 146.0, 6.0),
    ],
    bed: Rect::new(-524.0, -178.0, 1048.0, 140.0, 0.0),
    stone: [
        Rect::new(-524.0, -172.0, 12.0, 130.0, 1.0),
        Rect::new(512.0, -172.0, 12.0, 130.0, 1.0),
    ],
    channel: [-512.0, 512.0],
    lip: [-88.0, 6.0],
    pipe: [-82.0, 40.0],
    rail: Rect::new(-560.0, -38.0, 1120.0, 52.0, 10.0),
    window: Rect::new(194.4, -33.2, 339.2, 42.4, 4.0),
    beam_edge: [3.0, 1.8],
    rail_edge: [2.8, 1.6],
    screws: &[
        [-542.0, -132.0, 11.0],
        [-542.0, -68.0, 11.0],
        [542.0, -132.0, 11.0],
        [542.0, -68.0, 11.0],
    ],
    k: 2.0,
};

/// The g-g recorder (board `B`): a tray with the stone let into it, a ruler down the left side and
/// one across the top.
mod gg {
    use super::Rect;

    pub const TRAY: Rect = Rect::new(-698.0, -121.0, 368.0, 354.0, 6.0);
    /// The stone's outer edge; the plot's black bed is cut out of it.
    pub const STONE: Rect = Rect::new(-644.0, -81.0, 306.0, 306.0, 1.0);
    pub const BED: Rect = Rect::new(-634.0, -71.0, 284.0, 284.0, 0.0);
    pub const SIDE: Rect = Rect::new(-698.0, -101.0, 54.0, 334.0, 6.0);
    pub const SIDE_TAPE: Rect = Rect::new(-692.0, -75.0, 43.0, 298.0, 2.0);
    pub const TOP: Rect = Rect::new(-698.0, -129.0, 368.0, 48.0, 6.0);
    pub const TOP_TAPE: Rect = Rect::new(-640.0, -124.0, 302.0, 39.0, 2.0);
    pub const SCREW: [f32; 3] = [-671.0, -105.0, 7.0];
}

/// The channel report's clamp bar (board `C`), its tape and its screw.
const CLAMP: Rect = Rect::new(270.0, -129.0, 428.0, 36.0, 6.0);
const CLAMP_TAPE: Rect = Rect::new(280.0, -124.0, 390.0, 27.0, 2.0);
const CLAMP_SCREW: [f32; 3] = [683.0, -111.0, 6.0];

/// Heights of the parts' tops, px over the drawing plane (the compact layout doubles them).
mod z {
    /// The beds' floor and the foot of every part.
    pub const FLOOR: f32 = -14.0;
    /// The light pipe's axis.
    pub const PIPE: f32 = -8.0;
    pub const STONE: f32 = -2.0;
    /// The axis of the channel's rounded upper lip.
    pub const LIP: f32 = 0.0;
    pub const TRAY: f32 = 5.0;
    pub const RAIL: f32 = 12.0;
    pub const CHEEK: f32 = 15.0;
    pub const CLAMP: f32 = 16.0;
    /// The g-g ruler down the left side; the one across the top lies over it.
    pub const SIDE: f32 = 17.0;
    pub const BEAM: f32 = 22.0;
}

// ------------------------------------------------------------------------------------------------
// Meshes
// ------------------------------------------------------------------------------------------------

/// One smooth band of a lofted body: the outlines it runs through, each at its height. The edge
/// between two bands stays hard.
struct Band {
    slot: u8,
    through: Vec<(Rect, f32)>,
}

/// A body made of bands from the outside in, closed by a flat `cap` (outline, height, slot).
fn loft(bands: &[Band], cap: Option<(Rect, f32, u8)>) -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let ring = |m: &mut Mesh, rect: Rect, z: f32| {
        let first = m.verts.len() as u32;
        m.verts.extend(rect.outline().into_iter().map(|[x, y]| [x, y, z]));
        (first, m.verts.len() as u32 - first)
    };
    for band in bands {
        let mut outer: Option<(u32, u32)> = None;
        for &(rect, z) in &band.through {
            let inner = ring(&mut m, rect, z);
            if let Some((a, n)) = outer {
                // Counter-clockwise seen from above, so the faces look up and out.
                for i in 0..n {
                    let j = (i + 1) % n;
                    m.faces.push(vec![a + i, inner.0 + i, inner.0 + j, a + j]);
                    m.mats.push(band.slot);
                }
            }
            outer = Some(inner);
        }
    }
    if let Some((rect, z, slot)) = cap {
        let (a, n) = ring(&mut m, rect, z);
        m.faces.push((0..n).rev().map(|i| a + i).collect());
        m.mats.push(slot);
    }
    m
}

/// The upper half of a rod of radius `r` that lies in the drawing plane, its axis from `a` to `b`
/// at height `z`. Slot 0.
fn rod(a: [f32; 2], b: [f32; 2], z: f32, r: f32) -> Mesh {
    const SEGS: u32 = 28;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy).max(1e-3);
    let side = [-dy / len, dx / len];
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for k in 0..=SEGS {
        let (s, c) = (180.0 * k as f32 / SEGS as f32 - 90.0).to_radians().sin_cos();
        for p in [a, b] {
            m.verts
                .push([p[0] + side[0] * r * s, p[1] + side[1] * r * s, z + r * c]);
        }
    }
    for k in 0..SEGS {
        m.faces.push(vec![2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1]);
        m.mats.push(0);
    }
    m
}

/// Material slots of a [`Block`].
const BODY: u8 = 0;
const EDGE: u8 = 1;
const WALL: u8 = 2;
const SUNK: u8 = 3;
/// Segments of a rolled edge.
const ROLL: usize = 8;

/// A machined block: its outline, the height of its top, the radius its outer edge is rolled over
/// and the pocket cut into it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Block {
    rect: Rect,
    top: f32,
    roll: f32,
    pocket: Option<Pocket>,
}

/// A pocket: its opening, its depth and the width of the polished 45° cut round it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pocket {
    rect: Rect,
    depth: f32,
    cut: f32,
}

impl Block {
    const fn new(rect: Rect, top: f32, roll: f32) -> Self {
        Self {
            rect,
            top,
            roll,
            pocket: None,
        }
    }

    const fn cut(mut self, rect: Rect, depth: f32, cut: f32) -> Self {
        self.pocket = Some(Pocket { rect, depth, cut });
        self
    }

    /// The mesh, standing on `floor`.
    fn mesh(&self, floor: f32) -> Mesh {
        let roll = (0..=ROLL)
            .map(|k| {
                let (s, c) = (90.0 * k as f32 / ROLL as f32).to_radians().sin_cos();
                (self.rect.inset(self.roll * (1.0 - c)), self.top - self.roll * (1.0 - s))
            })
            .collect();
        let mut bands = vec![
            Band {
                slot: WALL,
                through: vec![(self.rect, floor), (self.rect, self.top - self.roll)],
            },
            Band {
                slot: EDGE,
                through: roll,
            },
        ];
        let face = self.rect.inset(self.roll);
        let Some(p) = self.pocket else {
            return loft(&bands, Some((face, self.top, BODY)));
        };
        let lip = p.rect.inset(-p.cut);
        bands.push(Band {
            slot: BODY,
            through: vec![(face, self.top), (lip, self.top)],
        });
        bands.push(Band {
            slot: EDGE,
            through: vec![(lip, self.top), (p.rect, self.top - p.cut)],
        });
        bands.push(Band {
            slot: WALL,
            through: vec![(p.rect, self.top - p.cut), (p.rect, self.top - p.depth)],
        });
        loft(&bands, Some((p.rect, self.top - p.depth, SUNK)))
    }

    /// As a part; `mats` are the face, the edges, the walls and the pocket's floor.
    fn part(&self, name: &str, floor: f32, mats: [Mat; 4]) -> Part {
        Part::mesh(name, [0.0, 0.0], 0.0, self.mesh(floor), mats.to_vec())
    }
}

/// A flat plate at height `z`.
fn flat(name: &str, rect: Rect, z: f32, m: Mat) -> Part {
    Part::mesh(name, [0.0, 0.0], 0.0, loft(&[], Some((rect, z, 0))), vec![m])
}

/// A rod as a part.
fn rod_part(name: &str, a: [f32; 2], b: [f32; 2], z: f32, r: f32, m: Mat) -> Part {
    Part::mesh(name, [0.0, 0.0], 0.0, rod(a, b, z, r), vec![m])
}

/// A cap screw of radius `r` standing on a surface at `z`: a dark relief round it, a crowned head
/// and a six-lobe drive turned by `deg`.
fn screw(name: &str, [x, y, r]: [f32; 3], z: f32, deg: f32) -> Vec<Part> {
    let at = [x, y];
    let lobes = (0..48)
        .map(|k| {
            let a = core::f32::consts::TAU * k as f32 / 48.0;
            let q = r * (0.42 + 0.11 * (6.0 * a).cos());
            let t = a + deg.to_radians();
            [x + q * t.cos(), y + q * t.sin()]
        })
        .collect();
    let h = r * 0.24;
    vec![
        Part::ring(&format!("{name}_relief"), at, z - 0.4, r, r * 1.22, 0.5, m::black()),
        Part::dome(name, at, z - 0.1, r, h, r * 0.10, [m::steel(), m::steel()]),
        Part::extrude(
            &format!("{name}_drive"),
            Outline { points: lobes },
            z + h * 0.5,
            h * 0.8,
            0.0,
            m::black(),
        ),
    ]
}

// ------------------------------------------------------------------------------------------------
// Materials
// ------------------------------------------------------------------------------------------------

/// The materials. Touching parts never share a finish (film-grade rule): beaded beams, cast end
/// blocks, a brushed rail, polished cuts and rods, beaded steel carriages, a turned bronze bush.
mod m {
    use super::{mat, metal, Mat};

    /// Black titanium, the metal of the bench (film still 03).
    const BLACK_TITANIUM: [f32; 3] = [0.085, 0.086, 0.096];

    /// Beaded black titanium: the beams and the clamp bar.
    pub fn titanium() -> Mat {
        mat::machined_alu()
            .color(BLACK_TITANIUM)
            .rough(0.36)
            .named("spw_titanium")
    }
    /// The same metal with a coarser, darker cast skin: the end blocks and the g-g tray.
    pub fn cast() -> Mat {
        mat::machined_alu()
            .color([0.062, 0.063, 0.070])
            .rough(0.46)
            .set("grain", 1.8)
            .named("spw_cast")
    }
    /// The same metal brushed straight along the rail.
    pub fn rail() -> Mat {
        Mat::new("spw_brushed", "spw_rail")
            .color(BLACK_TITANIUM)
            .rough(0.30)
            .set("aniso", 0.85)
            .set("grain", 1.0)
    }
    /// Its polished cuts and rolled edges.
    pub fn edge() -> Mat {
        mat::polished([0.24, 0.24, 0.265]).rough(0.15).named("spw_edge")
    }
    /// A part's walls.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).set("spec", 0.2).named("spw_wall")
    }
    /// The rulers' matte tape and the rail's window.
    pub fn tape() -> Mat {
        mat::matte([0.0025, 0.0025, 0.003]).set("spec", 0.1).named("spw_tape")
    }
    /// Unlit black: the beds, a screw's drive, a bore.
    pub fn black() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("spw_black")
    }
    /// Beaded steel: the screws and the carriages.
    pub fn steel() -> Mat {
        mat::machined_alu()
            .color([0.50, 0.508, 0.525])
            .rough(0.34)
            .named("spw_steel")
    }
    /// The carriages' polished edges.
    pub fn steel_edge() -> Mat {
        mat::polished(metal::STEEL).rough(0.16).named("spw_steel_edge")
    }
    /// The arms' polished rods.
    pub fn rod() -> Mat {
        mat::polished(metal::STEEL).rough(0.12).named("spw_rod")
    }
    /// The pens' turned bronze bush.
    pub fn bronze() -> Mat {
        mat::spun([0.72, 0.45, 0.21]).rough(0.24).named("spw_bronze")
    }
    /// The unlit light pipe: smoked acrylic under a clear skin.
    pub fn pipe() -> Mat {
        mat::matte([0.0025, 0.0027, 0.0033])
            .rough(0.30)
            .set("coat", 1.0)
            .set("coat_rough", 0.08)
            .named("spw_pipe")
    }
}

/// Lapped black granite, cut from the neutral texture `texture`: one tile per `tile` px, the part's
/// lower left corner (`corner`, local px) `cut` px into it.
fn granite(name: &str, texture: &Path, tile: f32, corner: [f32; 2], cut: [f32; 2]) -> Mat {
    Mat::new("spw_granite", name)
        .color(GRANITE_DARK)
        .rough(0.34)
        .set("light", serde_json::json!(GRANITE_LIGHT))
        .set("texture", texture.to_string_lossy().to_string())
        .set("tile_px", tile)
        // Blender's y points up.
        .set(
            "origin_px",
            serde_json::json!([corner[0] - cut[0], -corner[1] - cut[1]]),
        )
        .set("spread", GRANITE_SPREAD)
        .set("from_sd", GRANITE_CRYSTALS[0])
        .set("to_sd", GRANITE_CRYSTALS[1])
}

/// The stone's matrix and its palest crystals (linear albedo).
const GRANITE_DARK: [f32; 3] = [0.040, 0.041, 0.043];
const GRANITE_LIGHT: [f32; 3] = [0.46, 0.45, 0.43];
/// Where on the texture's brightness (in deviations from its mean) a crystal starts to show and
/// where it is at its palest.
const GRANITE_CRYSTALS: [f32; 2] = [0.5, 2.4];
/// One tile on the g-g rim and on the full bed's ends, and on the compact bed's ends (local px). At
/// 341 px the master has 12 px per 4K px, so SDXL's crystals come out one to three px across.
const GRANITE_TILE: f32 = 341.0;
const GRANITE_TILE_COMPACT: f32 = 560.0;
/// Where the g-g rim is cut from its tile: centred.
const GG_CUT: [f32; 2] = [17.5, 17.5];
/// Where the bed's two ends are cut from theirs.
const END_CUTS: [[f32; 2]; 2] = [[60.0, 40.0], [230.0, 180.0]];

/// The granite macro: a surface plate as metrology shops use, seen from above.
const GRANITE: Recipe = Recipe {
    name: "granite_lapped_black",
    prompt: "macro photograph of a lapped black granite surface plate, black gabbro, very fine even \
             crystal grain, near-black matrix with small dark grey crystals and a few tiny pale \
             feldspar and mica crystals, sharp micro detail, flat top-down, even diffuse light, \
             material scan",
    negative: "veins, marble, swirls, cracks, scratches, large stones, gravel, sand, holes, glossy \
               reflection, glitter, stars, night sky, bokeh, white granite, colour",
    seed: 650_501,
};
/// One standard deviation of the neutral granite round its mid-grey mean, and the window (radius,
/// texture px) over which mean and deviation are evened out: several crystals wide.
const GRANITE_SPREAD: f32 = 0.12;
const GRANITE_WINDOW: usize = 160;
/// Version of that normalisation; a change re-renders the scenes that read the file.
const GRANITE_NORMALISE: &[u8] = b"sim_pit_wall granite neutral v1";

/// bpy added to the hero script before it builds the scene. Both builders use the hero script's
/// helpers (`principled`, `coords`, `M`, `vec3`, `node`, `lk`, `noise`, `bump`, `setin`).
pub const BPY_MATERIALS: &str = r#"
def mat_spw_brushed(d):
    # Straight-brushed metal, the grain along x. A brushed face throws its highlight across the
    # grain, and Cycles stretches the lobe along the tangent, so the tangent runs along y: a light
    # then draws one band across the bar where it stands, instead of a veil along the whole bar.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    base = d.get('color', (0.1, 0.1, 0.1))
    rough = float(d.get('rough', 0.3))
    g = max(float(d.get('grain', 1.0)), 0.5)
    def hair(width, length, layer):
        return noise(nt, vec3(nt, M(nt, 'DIVIDE', x, length), M(nt, 'DIVIDE', y, width), layer), 1.0, 2.0)
    # Hairlines, brush marks and the broad bands of a hand-dressed face, each with its own length.
    h = M(nt, 'MULTIPLY', hair(g, g * 70.0, 0.0), 0.5)
    h = M(nt, 'MULTIPLY_ADD', hair(g * 2.4, g * 240.0, 11.3), 0.3, h)
    h = M(nt, 'MULTIPLY_ADD', hair(g * 7.0, g * 900.0, 23.1), 0.2, h)
    mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
    lk(nt, h, mx.inputs[0])
    mx.inputs[6].default_value = (base[0] * 0.55, base[1] * 0.55, base[2] * 0.55, 1.0)
    mx.inputs[7].default_value = (base[0] * 1.45, base[1] * 1.45, base[2] * 1.45, 1.0)
    lk(nt, mx.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Metallic', 1.0)
    lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), 0.3, rough), 0.05), bs.inputs['Roughness'])
    setin(bs, 'Anisotropic', float(d.get('aniso', 0.85)))
    lk(nt, vec3(nt, 0.0, 1.0, 0.0), bs.inputs['Tangent'])
    bump(nt, bs, h, 0.3, g * 0.4)
    return m

def mat_spw_granite(d):
    # Lapped granite from the neutral texture (mean 0.5, one deviation = 'spread'): a dark matrix
    # whose brightest grains are pale crystals, the matrix a little rougher than the crystals. The
    # texture is mapped flat in local px, one tile per 'tile_px' from 'origin_px'.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
    im.image = bpy.data.images.load(d['texture'], check_existing=True)
    im.image.colorspace_settings.name = 'Non-Color'
    tile = float(d['tile_px'])
    ox, oy = d['origin_px']
    u = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', x, float(ox)), tile)
    v = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', y, float(oy)), tile)
    lk(nt, vec3(nt, u, v, 0.0), im.inputs['Vector'])
    bw = node(nt, 'ShaderNodeRGBToBW')
    lk(nt, im.outputs['Color'], bw.inputs[0])
    sd = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', bw.outputs[0], 0.5), max(float(d.get('spread', 0.1)), 1e-3))
    grain = node(nt, 'ShaderNodeMapRange', clamp=True, interpolation_type='SMOOTHSTEP')
    lk(nt, sd, grain.inputs['Value'])
    grain.inputs['From Min'].default_value = float(d.get('from_sd', 0.5))
    grain.inputs['From Max'].default_value = float(d.get('to_sd', 2.4))
    k = grain.outputs['Result']
    dark, light = d['color'], d['light']
    mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
    lk(nt, k, mx.inputs[0])
    mx.inputs[6].default_value = (dark[0], dark[1], dark[2], 1.0)
    mx.inputs[7].default_value = (light[0], light[1], light[2], 1.0)
    lk(nt, mx.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'IOR', 1.54)
    rough = float(d.get('rough', 0.34))
    lk(nt, M(nt, 'MULTIPLY_ADD', k, -0.14, rough), bs.inputs['Roughness'])
    bump(nt, bs, bw.outputs[0], 0.12, 0.4)
    return m

BUILDERS['spw_brushed'] = mat_spw_brushed
BUILDERS['spw_granite'] = mat_spw_granite
"#;

/// Where [`BPY_MATERIALS`] goes in the hero script: just before it builds the materials.
const HERO_ANCHOR: &str = "sc = reset()\nfor d in P['materials']:";

// ------------------------------------------------------------------------------------------------
// Light
// ------------------------------------------------------------------------------------------------

/// The scenes are rendered this many stops down, so a glint keeps its gradient in the 16-bit
/// master; [`level`] brings them back.
const STOPS: f32 = -2.0;
/// The runtime pictures' exposure, and the knee their highlights roll off on: nothing baked passes
/// [`CAP`] (Lead · Design's ceiling for a baked highlight).
const EXPOSURE: f32 = 1.0;
const KNEE: f32 = 0.12;
const CAP: f32 = 0.35;

/// Powers of the lights (see [`rig`]).
const KEY: f32 = 0.30;
const SKY: f32 = 0.02;
const POOL: f32 = 0.045;
const NORTH: f32 = 0.017;
const SURROUND: f32 = 0.032;
/// The share of the hero rig's rim and kick strips that is kept: they are narrow, so at their full
/// power every corner they touch is a flat white dot.
const STRIPS: f32 = 0.012;
/// The studio world, for the round parts.
const HDRI: f32 = 0.04;

/// The bench's light for hardware `span` px across round `at`, from film still 03 (black titanium:
/// a near-black face, one thin line on the top edge, one soft pool in the middle).
///
/// A flat face seen from straight above mirrors only what stands over it, so a big overhead softbox
/// turns every face one even grey. Here a small softbox (`pool`) stands over the middle of the
/// bench, so the light falls off towards the ends, over a faint `sky`. `north` is as narrow, low
/// behind the bench: it draws the beam's top edge as a line that fades. Four soft lights round the
/// horizon keep the other edges from falling to black.
fn rig(span: f32, at: [f32; 2]) -> Rig {
    let k = SWING[0];
    let mut r = Rig::hero(span, k).at(at[0], at[1], 0.0);
    r.lights.retain(|l| matches!(l.name, "key" | "rim" | "kick"));
    for l in &mut r.lights {
        if l.name == "key" {
            l.power = KEY;
        } else {
            l.power *= STRIPS;
        }
    }
    let lamp = |name: &'static str, turn: f32, el: f32, dist: f32, size: f32, power: f32| {
        Light::soft(name, k + turn, el, span * dist, span * size, power)
    };
    r.lights.extend([
        lamp("sky", 20.0, 76.0, 2.0, 1.6, SKY),
        lamp("pool", 15.0, 82.0, 1.2, 0.30, POOL),
        lamp("north", 43.0, 30.0, 2.2, 0.45, NORTH),
        lamp("cyc_n", 45.0, 30.0, 2.2, 1.3, SURROUND),
        lamp("cyc_e", 135.0, 30.0, 2.2, 1.3, SURROUND),
        lamp("cyc_s", 225.0, 30.0, 2.2, 1.3, SURROUND),
        lamp("cyc_w", -45.0, 30.0, 2.2, 1.3, SURROUND),
    ]);
    r.hdri = HDRI;
    r.exposure = STOPS;
    r
}

/// The span and the centre of each layout's hardware: its sprites take the same light.
const FULL_LIGHT: (f32, [f32; 2]) = (1440.0, [0.0, -40.0]);
const COMPACT_LIGHT: (f32, [f32; 2]) = (1120.0, [0.0, -122.0]);

// ------------------------------------------------------------------------------------------------
// The pictures
// ------------------------------------------------------------------------------------------------

/// A limit a runtime picture has to keep: the `q` quantile of the luminance (over black) of the
/// pixels inside `area` (local px) stays between `low` and `high`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Gate {
    what: &'static str,
    area: [f32; 4],
    q: f32,
    low: f32,
    high: f32,
}

impl Gate {
    const fn at_most(what: &'static str, area: [f32; 4], q: f32, high: f32) -> Self {
        Self {
            what,
            area,
            q,
            low: 0.0,
            high,
        }
    }

    /// The reading on `im`, a 1:1 picture over `frame`. Only covered pixels count.
    fn read(&self, im: &Img, frame: [f32; 4]) -> f32 {
        let span = |from: f32, len: f32, origin: f32, limit: usize| {
            let a = (from - origin).round().max(0.0) as usize;
            let b = (from + len - origin).round().max(0.0) as usize;
            a.min(limit)..b.min(limit)
        };
        let [x, y, w, h] = self.area;
        let mut lum = Vec::new();
        for py in span(y, h, frame[1], im.h) {
            for px in span(x, w, frame[0], im.w) {
                let a = if im.c > 3 { im.get(px, py, 3) } else { 1.0 };
                if a > 0.5 {
                    lum.push(img::luma(im.get(px, py, 0), im.get(px, py, 1), im.get(px, py, 2)) * a);
                }
            }
        }
        quantile(&mut lum, self.q)
    }

    fn holds(&self, reading: f32) -> bool {
        (self.low..=self.high).contains(&reading)
    }
}

/// The `q` quantile of `v` (0 when empty).
fn quantile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)).round() as usize;
    v[i.min(v.len() - 1)]
}

/// The two limits every baked picture keeps (Asset check A10): the brightest pixel and the 95th
/// percentile.
fn highlight_gates(frame: [f32; 4]) -> [Gate; 2] {
    [
        Gate::at_most("brightest", frame, 1.0, CAP),
        Gate::at_most("95th percentile", frame, 0.95, 0.20),
    ]
}

/// One picture of the set: its file stem, its frame (local px), its scale, its light, its parts and
/// the limits it has to keep.
struct Piece {
    file: &'static str,
    what: &'static str,
    frame: [f32; 4],
    scale: f32,
    light: (f32, [f32; 2]),
    parts: Vec<Part>,
    gates: Vec<Gate>,
}

impl Piece {
    fn scene(&self) -> Scene {
        let [x, y, w, h] = self.frame;
        let mut s = Scene::new(
            &format!("sim_pit_wall_{}", self.file),
            Frame::rect(x, y, w, h).scaled(self.scale),
        );
        s.rig = rig(self.light.0, self.light.1);
        s.samples = SAMPLES;
        s.passes = Passes {
            beauty: true,
            swing: true,
            data: false,
            ao: false,
            rmh: false,
            emission: false,
        };
        for p in &self.parts {
            s.add(p.clone());
        }
        s
    }
}

/// The rail with its window and the ruler beam with its tape.
fn rev_blocks(b: &RevBench) -> [Block; 2] {
    let k = b.k;
    let [roll, cut] = b.rail_edge;
    let rail = Block::new(b.rail, z::RAIL * k, roll).cut(b.window, 7.0 * k, cut);
    let [roll, cut] = b.beam_edge;
    let beam = Block::new(b.beam, z::BEAM * k, roll).cut(b.tape, 5.0 * k, cut);
    [rail, beam]
}

/// The g-g recorder's tray, stone, side ruler and top ruler. The stone sits in the tray with a
/// hair's joint round it.
fn gg_blocks() -> [Block; 4] {
    [
        Block::new(gg::TRAY, z::TRAY, 3.0).cut(gg::STONE.inset(-0.6), 12.0, 1.2),
        Block::new(gg::STONE, z::STONE, 0.7).cut(gg::BED, z::STONE - z::FLOOR, 0.9),
        Block::new(gg::SIDE, z::SIDE, 2.4).cut(gg::SIDE_TAPE, 5.0, 1.2),
        Block::new(gg::TOP, z::BEAM, 2.4).cut(gg::TOP_TAPE, 5.0, 1.2),
    ]
}

/// The channel report's clamp bar.
fn clamp_block() -> Block {
    Block::new(CLAMP, z::CLAMP, 2.4).cut(CLAMP_TAPE, 5.0, 1.2)
}

/// The rev recorder's fixed parts, its bed's ends cut from the granite `stone`.
fn rev_parts(b: &RevBench, stone: &Path, tile: f32) -> Vec<Part> {
    let k = b.k;
    let floor = z::FLOOR * k;
    let block = |rect: Rect, top: f32, roll: f32| Block::new(rect, top * k, roll * k);
    let metal_part =
        |name: &str, b: Block, face: Mat, sunk: Mat| b.part(name, floor, [face, m::edge(), m::wall(), sunk]);
    let [rail, beam] = rev_blocks(b);
    let mut v = vec![flat("rev_bed", b.bed, floor, m::black())];
    for (i, (&r, cut)) in b.stone.iter().zip(END_CUTS).enumerate() {
        let g = granite(&format!("spw_granite_end_{i}"), stone, tile, [r.x, r.y + r.h], cut);
        v.push(block(r, z::STONE, 0.7).part(&format!("rev_stone_{i}"), floor, [g.clone(), g, m::wall(), m::black()]));
    }
    let [x0, x1] = b.channel;
    let line = |[top, h]: [f32; 2]| (top + h * 0.5, h * 0.5);
    let (y, r) = line(b.lip);
    v.push(rod_part("rev_lip", [x0, y], [x1, y], z::LIP * k, r, m::edge()));
    let (y, r) = line(b.pipe);
    v.push(rod_part("rev_pipe", [x0, y], [x1, y], z::PIPE * k, r, m::pipe()));
    v.push(metal_part("rev_rail", rail, m::rail(), m::tape()));
    for (i, &r) in b.cheeks.iter().enumerate() {
        v.push(metal_part(
            &format!("rev_cheek_{i}"),
            block(r, z::CHEEK, 2.4),
            m::cast(),
            m::black(),
        ));
    }
    v.push(metal_part("rev_beam", beam, m::titanium(), m::tape()));
    for (i, &s) in b.screws.iter().enumerate() {
        // The first four hold the end blocks, any others the rail.
        let on = if i < 4 { z::CHEEK } else { z::RAIL } * k;
        v.extend(screw(&format!("rev_screw_{i}"), s, on, 17.0 + 23.0 * i as f32));
    }
    v
}

/// The g-g recorder's fixed parts, its bed's rim cut from the granite `stone`.
fn gg_parts(stone: &Path) -> Vec<Part> {
    let floor = z::FLOOR;
    let metal_part =
        |name: &str, b: Block, face: Mat, sunk: Mat| b.part(name, floor, [face, m::edge(), m::wall(), sunk]);
    let r = gg::STONE;
    let g = granite("spw_granite_rim", stone, GRANITE_TILE, [r.x, r.y + r.h], GG_CUT);
    let [tray, rim, side, top] = gg_blocks();
    let mut v = vec![
        metal_part("gg_tray", tray, m::cast(), m::black()),
        rim.part("gg_stone", floor, [g.clone(), g, m::wall(), m::black()]),
        metal_part("gg_side_beam", side, m::titanium(), m::tape()),
        metal_part("gg_top_beam", top, m::titanium(), m::tape()),
    ];
    v.extend(screw("gg_screw", gg::SCREW, z::BEAM, 11.0));
    v
}

/// The channel report's fixed parts.
fn clamp_parts() -> Vec<Part> {
    let mats = [m::titanium(), m::edge(), m::wall(), m::tape()];
    let mut v = vec![clamp_block().part("clamp_bar", z::FLOOR, mats)];
    v.extend(screw("clamp_screw", CLAMP_SCREW, z::CLAMP, 41.0));
    v
}

/// The rev arm: a shoe on the beam, two rods and a shoe on the channel's lip, round x 0 at the
/// arm's own height.
fn arm_parts(top: Rect, bottom: Rect, rods: [f32; 2], span: [f32; 2], k: f32) -> Vec<Part> {
    let [at, r] = rods;
    let shoe = |name: &str, rect: Rect| {
        Block::new(rect, 9.0 * k, 2.0 * k).part(name, 0.0, [m::steel(), m::steel_edge(), m::wall(), m::black()])
    };
    let mut v: Vec<Part> = [-at, at]
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            rod_part(
                &format!("arm_rod_{i}"),
                [x, span[0]],
                [x, span[1]],
                4.0 * k,
                r,
                m::rod(),
            )
        })
        .collect();
    v.push(shoe("arm_top_shoe", top));
    v.push(shoe("arm_bottom_shoe", bottom));
    v
}

/// A pen's bush at `at` on a carriage whose top is at `z`: a turned bronze ring round a black bore of
/// radius `bore`. The cluster draws the lit tip in it.
fn bush(at: [f32; 2], z: f32, bore: f32, rim: f32) -> Vec<Part> {
    vec![
        Part::face("bush_seat", at, z + 0.1, rim * 1.14, m::black()),
        Part::ring("bush_ring", at, z, bore, rim, rim * 0.22, m::bronze()),
        Part::face("bush_bore", at, z + 0.2, bore, m::black()),
    ]
}

/// The rev pen's carriage round its own tip.
fn pen_parts(body: Rect, bore: f32, rim: f32, k: f32) -> Vec<Part> {
    let mut v = vec![Block::new(body, 9.0 * k, 2.4 * k).part(
        "pen_carriage",
        0.0,
        [m::steel(), m::steel_edge(), m::wall(), m::black()],
    )];
    v.extend(bush([0.0, 0.0], 9.0 * k, bore, rim));
    v
}

/// The g-g slide round its rod: the rod, its shoe on the tray and its index shoe on the top ruler.
/// The plot's point stands 16 px to the rod's left.
fn slide_parts() -> Vec<Part> {
    let shoe = |name: &str, rect: Rect| {
        Block::new(rect, 9.0, 2.0).part(name, 0.0, [m::steel(), m::steel_edge(), m::wall(), m::black()])
    };
    vec![
        rod_part("slide_rod", [0.0, -83.0], [0.0, 223.0], 4.0, 2.0, m::rod()),
        shoe("slide_top_shoe", Rect::new(-24.0, -84.0, 33.0, 9.0, 2.6)),
        shoe("slide_bottom_shoe", Rect::new(-9.0, 219.0, 18.0, 9.0, 2.4)),
    ]
}

/// The g-g tip's carriage round the rod: a block on the rod, a bracket and the bush at the point.
fn tip_parts() -> Vec<Part> {
    let mats = || [m::steel(), m::steel_edge(), m::wall(), m::black()];
    let mut v = vec![
        Block::new(Rect::new(-16.0, -3.5, 12.0, 7.0, 1.5), 6.0, 1.2).part("tip_bracket", 0.0, mats()),
        Block::new(Rect::new(-8.0, -11.0, 16.0, 22.0, 3.6), 9.0, 2.4).part("tip_carriage", 0.0, mats()),
    ];
    v.extend(bush([-16.0, 0.0], 6.0, 7.6, 9.4));
    v
}

/// Every picture of the set, its stone cut from the neutral granite `stone`.
fn pieces(stone: &Path) -> Vec<Piece> {
    let sprite = |file, what, frame: [f32; 4], light, parts| Piece {
        file,
        what,
        frame,
        scale: SPRITE_SCALE,
        light,
        parts,
        gates: highlight_gates(frame).to_vec(),
    };
    let mut full = rev_parts(&REV, stone, GRANITE_TILE);
    full.extend(gg_parts(stone));
    full.extend(clamp_parts());
    let mut gates = highlight_gates(PLATE).to_vec();
    gates.extend(rev_gates(&REV));
    gates.extend([
        Gate::at_most("g-g bed", gg::BED.inset(4.0).area(), 0.99, 0.002),
        Gate::at_most("g-g ruler tape", gg::TOP_TAPE.inset(5.0).area(), 0.99, 0.006),
        // The rim below the plot, clear of both arrises.
        Gate {
            what: "granite, median",
            area: [-600.0, 215.0, 240.0, 8.0],
            q: 0.5,
            low: 0.015,
            high: 0.05,
        },
        Gate {
            what: "granite, crystals",
            area: [-600.0, 215.0, 240.0, 8.0],
            q: 0.99,
            low: 0.05,
            high: 0.20,
        },
    ]);
    let mut compact_gates = highlight_gates(COMPACT).to_vec();
    compact_gates.extend(rev_gates(&REV_COMPACT));
    vec![
        Piece {
            file: "plate",
            what: "the bench's fixed hardware, full layout: the rev recorder (ruler beam, end blocks, channel with the unlit light pipe, brushed rail with its window), the g-g recorder (tray, granite rim, two ruler beams) and the report's clamp bar",
            frame: PLATE,
            scale: PLATE_SCALE,
            light: FULL_LIGHT,
            parts: full,
            gates,
        },
        Piece {
            file: "compact",
            what: "the bench's fixed hardware, compact layout: the rev recorder at twice the thickness",
            frame: COMPACT,
            scale: PLATE_SCALE,
            light: COMPACT_LIGHT,
            parts: rev_parts(&REV_COMPACT, stone, GRANITE_TILE_COMPACT),
            gates: compact_gates,
        },
        sprite(
            "arm",
            "the rev arm: two polished rods between a shoe on the ruler and a shoe on the channel's lip, round the rev position",
            [-20.0, -274.0, 40.0, 90.0],
            FULL_LIGHT,
            arm_parts(
                Rect::new(-15.0, -269.0, 30.0, 9.0, 2.6),
                Rect::new(-14.0, -196.0, 28.0, 8.0, 2.4),
                [6.0, 2.0],
                [-262.0, -190.0],
                1.0,
            ),
        ),
        sprite(
            "pen",
            "the power pen's carriage with its bronze bush, round the tip",
            [-20.0, -15.0, 40.0, 30.0],
            FULL_LIGHT,
            pen_parts(Rect::new(-14.0, -9.0, 28.0, 18.0, 4.0), 4.6, 6.4, 1.0),
        ),
        sprite(
            "slide",
            "the g-g slide: one polished rod with its index shoe and its lower shoe, round the rod",
            [-30.0, -90.0, 46.0, 324.0],
            FULL_LIGHT,
            slide_parts(),
        ),
        sprite(
            "tip",
            "the g-g tip's carriage, bracket and bronze bush, round the rod",
            [-30.0, -16.0, 44.0, 32.0],
            FULL_LIGHT,
            tip_parts(),
        ),
        sprite(
            "compact_arm",
            "the compact rev arm, round the rev position",
            [-32.0, -188.0, 64.0, 114.0],
            COMPACT_LIGHT,
            arm_parts(
                Rect::new(-24.0, -180.0, 48.0, 15.0, 4.8),
                Rect::new(-22.0, -94.0, 44.0, 12.0, 4.0),
                [10.0, 3.2],
                [-170.0, -86.0],
                1.6,
            ),
        ),
        sprite(
            "compact_pen",
            "the compact power pen's carriage with its bronze bush, round the tip",
            [-30.0, -22.0, 60.0, 44.0],
            COMPACT_LIGHT,
            pen_parts(Rect::new(-22.0, -14.0, 44.0, 28.0, 6.0), 8.0, 10.6, 1.6),
        ),
    ]
}

/// The limits on a rev recorder: black under the trace and the ruler's numerals, and a rail dark
/// enough for its print (Lead · Design: median at most 0.045).
fn rev_gates(b: &RevBench) -> [Gate; 4] {
    let k = b.k;
    let [x0, x1] = b.channel;
    let top = b.beam.y + b.beam.h + 6.0 * k;
    let print = [
        b.rail.x + 22.0 * k,
        b.rail.y + 3.0 * k,
        (b.window.x - b.rail.x) * 0.45,
        b.rail.h - 6.0 * k,
    ];
    [
        Gate::at_most(
            "bed under the trace",
            [x0 + 16.0 * k, top, x1 - x0 - 32.0 * k, b.lip[0] - 4.0 * k - top],
            0.99,
            0.002,
        ),
        Gate::at_most("ruler tape", b.tape.inset(5.0 * k).area(), 0.99, 0.006),
        Gate::at_most("rail under its print", print, 0.5, 0.045),
        Gate::at_most("rail window", b.window.inset(4.0 * k).area(), 0.99, 0.006),
    ]
}

// ------------------------------------------------------------------------------------------------
// The build
// ------------------------------------------------------------------------------------------------

/// A finished runtime picture.
struct Shot {
    name: String,
    image: Img,
    row: String,
}

/// Builds the granite and every picture, measures them, and writes the runtime files and the
/// cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("sim_pit_wall")?;

    // 1. ComfyUI: the granite.
    let stone = granite_texture(&ctx.paths, &scratch.join("textures"))?;
    let mut rows = vec![format!(
        "| (no runtime file: cut into the plates' rims) | black granite macro | 4096x4096 | master | comfyui:sim_pit_wall::GRANITE (SDXL base 1.0 + refiner, 1024², 4x-UltraSharp, no seam pass) seed={seed}, made neutral over a {GRANITE_WINDOW} px window (deviation {GRANITE_SPREAD}): `{file}` | CreativeML Open RAIL++-M output (SDXL; upscaler CC BY-NC-SA 4.0); MIT (asset-forge) | the g-g bed's rim and the rev bed's two ends; one tile covers {GRANITE_TILE} px |",
        seed = GRANITE.seed,
        file = file_name(&stone),
    )];
    if let Some(m) = &ctx.paths.masters {
        copy_master(m, "comfyui", &stone)?;
    }

    // 2. Blender: the plates and the sprites, levelled, reduced to 1:1 and measured.
    let (mut shots, mut faults) = (Vec::new(), Vec::new());
    for piece in pieces(&stone) {
        let scene = piece.scene();
        let beauty = render(&scene, &ctx.paths, &scratch.join(piece.file))?;
        for (i, master) in beauty.iter().enumerate() {
            let mut im = img::load(master)?.to_channels(4);
            level(&mut im);
            let image = img::box_down(&im, piece.scale.round().max(1.0) as usize);
            let name = format!("{}_{i}.png", piece.file);
            let mut readings = String::new();
            for g in &piece.gates {
                let v = g.read(&image, piece.frame);
                let ok = g.holds(v);
                let _ = write!(
                    readings,
                    "{}{} {v:.4}",
                    if readings.is_empty() { "" } else { ", " },
                    g.what
                );
                if !ok {
                    faults.push(format!("{name}: {} {v:.4}, allowed {} to {}", g.what, g.low, g.high));
                }
            }
            println!("  {name}: {readings}");
            let az = key_azimuth(&scene, i);
            let row = format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {w}x{h} | {{bytes}} KB | blender:hero (sim_pit_wall::pieces, Cycles {SAMPLES} samples, seed 0, ortho at {scale} px per local px, levelled at exposure {EXPOSURE} with a {KNEE} to {CAP} knee, box-filtered to 1:1); {readings} | MIT (asset-forge) | frame x {x}, y {y} in local px; cross-faded with the virtual light. Master `hero_{scene}/{file}` |",
                what = piece.what,
                w = image.w,
                h = image.h,
                scale = piece.scale,
                x = piece.frame[0],
                y = piece.frame[1],
                scene = scene.name,
                file = file_name(master),
            );
            shots.push(Shot { name, image, row });
        }
    }
    if !faults.is_empty() {
        let dir = scratch.join("rejected");
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        for s in &shots {
            img::save_png(&s.image, &dir.join(&s.name), false, true)?;
        }
        return Err(tool_err(
            "sim_pit_wall",
            format!(
                "{} reading(s) outside the limits; the set is in {}:\n  {}",
                faults.len(),
                dir.display(),
                faults.join("\n  ")
            ),
        ));
    }
    for s in &shots {
        let bytes = img::save_png(&s.image, &out_dir.join(&s.name), false, true)?;
        rows.push(s.row.replace("{bytes}", &(bytes / 1024).to_string()));
    }

    // 3. The cluster's own ledger.
    let mut md = String::from(
        "# SimPitWall assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters sim_pit_wall build --set sim_pit_wall` (recipe `tools/asset-forge/src/recipes/sim_pit_wall.rs`, hero library `tools/asset-forge/src/hero/`) from board r5b. The pre-built kit is in `prebuild/` (`asset-forge prebuild sim_pit_wall`). `_0` is the rest key (−135°), `_1` the key at −160°, `_2` at −110°. The cluster draws its procedural hardware when a file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## Masters\n\nIn `D:\\FH6\\dashes\\sim_pit_wall\\masters\\` (Drive as the fallback), copied by `--masters sim_pit_wall`: the SDXL macro and its neutral copy in `comfyui/`, the 16-bit Blender outputs in one `hero_sim_pit_wall_<picture>/` folder each.\n");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} pictures + ASSETS.md)", shots.len());
    Ok(())
}

/// The neutral granite in `dir`: the SDXL macro (made once per prompt, seed and models), then its
/// brightness evened out ([`img::neutral_luma`]). The file's name carries the fingerprint of both
/// steps, so the scenes that read it re-render when one changes.
fn granite_texture(paths: &Paths, dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let raw = dir.join(format!("{}.png", GRANITE.name));
    let mut job = Job::new(
        GRANITE.prompt,
        &format!("{NEGATIVE}, {}", GRANITE.negative),
        GRANITE.seed,
    );
    job.prefix = "sim_pit_wall_granite".into();
    job.upscale = Some(UPSCALER.into());
    let graph = serde_json::to_string(&sdxl::build(&job)).map_err(|e| tool_err("sim_pit_wall", e.to_string()))?;
    let fp = crate::ledger::fingerprint(&[graph.as_bytes()]);
    let fp_path = raw.with_extension("fp");
    if raw.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) {
        println!("  granite: cached");
    } else {
        println!("  comfyui granite, seed {}", GRANITE.seed);
        let c = Comfy::connect(paths)?;
        job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
        let made = c.run_retry(&sdxl::build(&job), Duration::from_secs(900));
        // The models leave the card before Blender needs it, also after a failure.
        c.free();
        let png = made?
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", "granite: no image"))?;
        img::write_file(&raw, &png)?;
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    let fp = crate::ledger::fingerprint(&[
        GRANITE_NORMALISE,
        fp.as_bytes(),
        &GRANITE_WINDOW.to_le_bytes(),
        &GRANITE_SPREAD.to_le_bytes(),
    ]);
    let out = dir.join(format!("{}_neutral_{}.png", GRANITE.name, &fp[..12.min(fp.len())]));
    if !out.is_file() {
        let flat = img::neutral_luma(&img::load(&raw)?, GRANITE_WINDOW, GRANITE_SPREAD);
        img::save_png(&flat, &out, false, true)?;
    }
    Ok(out)
}

/// Levels a master (straight alpha, sRGB-encoded, rendered [`STOPS`] down): back to 0 stops, times
/// [`EXPOSURE`], and from [`KNEE`] rolled off so that nothing passes [`CAP`]. The hue stays (the
/// linear RGB is scaled) and alpha is untouched.
fn level(im: &mut Img) {
    let c = im.c;
    if c < 3 {
        return;
    }
    let gain = EXPOSURE * 2f32.powf(-STOPS);
    let span = CAP - KNEE;
    for px in im.data.chunks_exact_mut(c) {
        let lin = [
            img::srgb_decode(px[0]),
            img::srgb_decode(px[1]),
            img::srgb_decode(px[2]),
        ];
        let raw = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        if raw <= 0.0 {
            continue;
        }
        let y = raw * gain;
        let out = if y <= KNEE {
            y
        } else {
            KNEE + span * (1.0 - (-(y - KNEE) / span).exp())
        };
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * out / raw);
        }
    }
}

/// The hero script with [`BPY_MATERIALS`] added before it builds the scene.
fn script() -> Result<String> {
    let hero = crate::hero::bpy::HERO;
    if hero.matches(HERO_ANCHOR).count() != 1 {
        return Err(tool_err(
            "sim_pit_wall",
            "the hero bpy changed: the point where the recipe adds its materials is gone",
        ));
    }
    Ok(hero.replacen(HERO_ANCHOR, &format!("{BPY_MATERIALS}\n{HERO_ANCHOR}"), 1))
}

/// Renders the scene's beauty passes into `out` with the hero script plus [`BPY_MATERIALS`], as
/// `Scene::render` does: skipped when the same scene was already rendered there (fingerprint of
/// the script and the parameters, which name the granite by its own fingerprint), retried once
/// after a failure, and refused when a picture is blank or black. With `--masters` a cached render
/// is copied to the masters folder too (a fresh one is copied by `blender::run`). Returns the
/// beauty files, rest key first.
fn render(scene: &Scene, paths: &Paths, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let source = script()?;
    let params = scene.to_json(out);
    let text = serde_json::to_string(&params).map_err(|e| tool_err("sim_pit_wall", e.to_string()))?;
    let fp = crate::ledger::fingerprint(&[source.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let n = if scene.passes.swing { 1 + scene.swing.len() } else { 1 };
    let beauty: Vec<PathBuf> = (0..n).map(|i| out.join(format!("beauty_{i}.png"))).collect();
    let fresh = std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) && beauty.iter().all(|p| p.is_file());
    let name = format!("hero_{}", scene.name);
    if fresh {
        println!("  {name}: cached");
        if let Some(m) = &paths.masters {
            let copied = crate::lane::sink_dir(m, &name, out)?;
            println!("  masters: {copied} file(s) from {name} copied to {}", m.display());
        }
        return Ok(beauty);
    }
    println!("  blender {name}");
    if let Err(first) = crate::blender::run(paths, &name, &source, &params) {
        eprintln!("  {name}: retrying once after: {first}");
        std::thread::sleep(Duration::from_secs(20));
        crate::blender::run(paths, &name, &source, &params)?;
    }
    for b in &beauty {
        let st = plate_stats(&img::load(b)?);
        if let Some(why) = st.fault() {
            return Err(tool_err("blender", format!("{}: {why} ({st})", b.display())));
        }
    }
    std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    Ok(beauty)
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    const BENCHES: [(&RevBench, [f32; 4]); 2] = [(&REV, PLATE), (&REV_COMPACT, COMPACT)];

    /// A rectangle's right and bottom edge.
    fn far(r: Rect) -> [f32; 2] {
        [r.x + r.w, r.y + r.h]
    }

    fn inside(inner: Rect, outer: Rect) -> bool {
        let ([ax, ay], [bx, by]) = (far(inner), far(outer));
        inner.x >= outer.x && inner.y >= outer.y && ax <= bx && ay <= by
    }

    /// The box a part takes up (local px): left, top, right and bottom.
    fn extent(part: &Part) -> [f32; 4] {
        let [x, y] = part.at;
        let around = |points: &mut dyn Iterator<Item = [f32; 2]>| {
            points.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |[l, t, r, b], [px, py]| {
                [l.min(px), t.min(py), r.max(px), b.max(py)]
            })
        };
        match &part.shape {
            Shape::Lathe(profile) => {
                let r = profile.extents().1;
                [x - r, y - r, x + r, y + r]
            }
            Shape::Extrude { outline, .. } => around(&mut outline.points.iter().copied()),
            Shape::Mesh(m) => around(&mut m.verts.iter().map(|v| [x + v[0], y + v[1]])),
        }
    }

    /// Twice the signed area of a face seen from above in Blender (y up): positive when it looks up.
    fn looks_up(m: &Mesh, face: &[u32]) -> f32 {
        let p: Vec<[f32; 3]> = face.iter().map(|&i| m.verts[i as usize]).collect();
        (0..p.len())
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                a[0] * -b[1] - b[0] * -a[1]
            })
            .sum()
    }

    #[test]
    fn the_full_layout_sits_where_board_r5b_draws_it() {
        // Board r5b, frame px: A { x 1222, y 1517, w 1396, beam 54, yTop 1571, yLip 1643, yS 1648,
        // yB 1670, rail 1674, railH 28 }, B { x 1222, y 1706, x0 1286, y0 1764, size 284, rim 12,
        // lip 8 }, C { x 2190, y 1706, w 428, beam 36 }; the anchor is (1920, 1835).
        let local = |x: f32, y: f32| [x - 1920.0, y - 1835.0];
        let corner = |r: Rect| [r.x, r.y];
        assert_eq!(corner(REV.beam), local(1222.0, 1517.0));
        assert_eq!(far(REV.beam), local(2618.0, 1571.0));
        assert_eq!([REV.channel[0], REV.lip[0]], local(1250.0, 1643.0));
        assert_eq!([REV.channel[1], REV.pipe[0]], local(2590.0, 1648.0));
        assert_eq!(REV.lip[0] + REV.lip[1], REV.pipe[0]);
        assert_eq!(REV.pipe[0] + REV.pipe[1], 1670.0 - 1835.0);
        assert_eq!(corner(REV.rail), local(1222.0, 1674.0));
        assert_eq!(far(REV.rail)[1], 1702.0 - 1835.0);
        assert_eq!(corner(REV.window), local(2042.0, 1676.5));
        assert_eq!(corner(gg::BED), local(1286.0, 1764.0));
        assert_eq!(far(gg::BED), local(1570.0, 2048.0));
        assert_eq!(far(gg::STONE), local(1582.0, 2060.0));
        assert_eq!(far(gg::TRAY), local(1590.0, 2068.0));
        assert_eq!(corner(gg::TOP), local(1222.0, 1706.0));
        assert_eq!(corner(CLAMP), local(2190.0, 1706.0));
        assert_eq!(far(CLAMP), local(2618.0, 1742.0));
        // At least 8 px of black between the rail and the gear's cap line (frame y 1710).
        assert!(1710.0 - 1835.0 - far(REV.rail)[1] >= 8.0);
    }

    #[test]
    fn the_compact_layout_is_the_board_s_half_units_doubled() {
        // Board K: x -280, w 560, y -129, beam 43, x0 -256, yLip -44, yS -41, yB -21, rail -19, railH 26.
        assert_eq!(REV_COMPACT.beam.area(), [-560.0, -258.0, 1120.0, 86.0]);
        assert_eq!(REV_COMPACT.channel, [-512.0, 512.0]);
        assert_eq!(REV_COMPACT.lip, [-88.0, 6.0]);
        assert_eq!(REV_COMPACT.pipe, [-82.0, 40.0]);
        assert_eq!(REV_COMPACT.rail.area(), [-560.0, -38.0, 1120.0, 52.0]);
    }

    #[test]
    fn every_bench_lies_inside_its_frame_and_every_pocket_clear_of_its_block_s_edge() {
        for (b, [x, y, w, h]) in BENCHES {
            let frame = Rect::new(x, y, w, h, 0.0);
            for r in [b.beam, b.cheeks[0], b.cheeks[1], b.rail, b.bed] {
                assert!(inside(r, frame), "{r:?}");
            }
            for s in b.stone {
                assert!(inside(s, b.bed), "{s:?}");
            }
        }
        for r in [gg::TRAY, gg::TOP, gg::SIDE, CLAMP] {
            assert!(inside(r, Rect::new(PLATE[0], PLATE[1], PLATE[2], PLATE[3], 0.0)));
        }
        let blocks = BENCHES.iter().flat_map(|(b, _)| rev_blocks(b));
        for b in blocks.chain(gg_blocks()).chain([clamp_block()]) {
            let p = b.pocket.expect("a pocket");
            // Some flat metal is left between the rolled edge and the cut, all the way round.
            assert!(
                inside(p.rect.inset(-p.cut - 0.1), b.rect.inset(b.roll)),
                "{:?} in {:?}",
                p.rect,
                b.rect
            );
            assert!(p.cut < p.depth);
        }
    }

    #[test]
    fn the_parts_stack_from_the_bed_up() {
        const {
            assert!(z::FLOOR < z::PIPE && z::PIPE < z::STONE && z::STONE < z::LIP && z::LIP < z::TRAY);
            assert!(z::TRAY < z::RAIL && z::RAIL < z::CHEEK && z::CHEEK < z::BEAM);
            assert!(z::TRAY < z::SIDE && z::SIDE < z::BEAM && z::TRAY < z::CLAMP);
        }
    }

    #[test]
    fn an_outline_has_the_same_points_for_every_rectangle_and_keeps_to_its_edges() {
        let n = Rect::new(0.0, 0.0, 100.0, 20.0, 4.0).outline().len();
        for r in [
            Rect::new(-5.0, 3.0, 40.0, 8.0, 0.0),
            Rect::new(0.0, 0.0, 6.0, 6.0, 3.0),
            Rect::new(0.0, 0.0, 6.0, 6.0, 50.0),
        ] {
            let p = r.outline();
            assert_eq!(p.len(), n);
            let [x1, y1] = far(r);
            assert!(p
                .iter()
                .all(|q| q[0] > r.x - 1e-3 && q[0] < x1 + 1e-3 && q[1] > r.y - 1e-3 && q[1] < y1 + 1e-3));
        }
        // Clockwise on screen: the signed area with y down is positive.
        let p = Rect::new(0.0, 0.0, 100.0, 20.0, 4.0).outline();
        let area: f32 = (0..n)
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % n]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum::<f32>()
            * 0.5;
        assert!(
            (area - (2000.0 - 16.0 * (4.0 - std::f32::consts::PI))).abs() < 1.0,
            "{area}"
        );
    }

    #[test]
    fn a_block_closes_looks_up_and_holds_its_pocket() {
        let body = Rect::new(0.0, 0.0, 100.0, 40.0, 6.0);
        let sunk = Rect::new(10.0, 8.0, 70.0, 24.0, 2.0);
        let mesh = Block::new(body, 20.0, 2.5).cut(sunk, 6.0, 1.2).mesh(-5.0);
        assert_eq!(mesh.faces.len(), mesh.mats.len());
        assert!(mesh.faces.iter().flatten().all(|&i| (i as usize) < mesh.verts.len()));
        for (f, &slot) in mesh.faces.iter().zip(&mesh.mats) {
            // Only the walls stand upright; every other face can be seen from above.
            if slot != WALL {
                assert!(looks_up(&mesh, f) > -1e-3, "slot {slot}");
            }
        }
        // The flat faces cover what the drawing shows: the top less its rolled edge and the pocket's
        // cut, and the pocket's floor.
        let area = |slot: u8| -> f32 {
            mesh.faces
                .iter()
                .zip(&mesh.mats)
                .filter(|(_, &s)| s == slot)
                .map(|(f, _)| looks_up(&mesh, f) * 0.5)
                .sum()
        };
        assert!((area(SUNK) - 70.0 * 24.0).abs() < 5.0);
        assert!(
            (area(BODY) - (95.0 * 35.0 - 72.4 * 26.4)).abs() < 25.0,
            "{}",
            area(BODY)
        );
        let heights = |want: f32| mesh.verts.iter().any(|v| (v[2] - want).abs() < 1e-4);
        assert!(heights(20.0) && heights(14.0) && heights(-5.0));
        assert!(mesh.verts.iter().all(|v| v[2] <= 20.0 + 1e-4));
    }

    #[test]
    fn a_rod_is_round_and_looks_up_whichever_way_it_lies() {
        for (a, b) in [([0.0, 0.0], [50.0, 0.0]), ([3.0, 80.0], [3.0, -10.0])] {
            let m = rod(a, b, 4.0, 2.0);
            assert!(m.faces.iter().all(|f| looks_up(&m, f) > -1e-3));
            let top = m.verts.iter().fold(f32::MIN, |t, v| t.max(v[2]));
            assert!((top - 6.0).abs() < 1e-3);
            for v in &m.verts {
                let off = if a[1] == b[1] { v[1] - a[1] } else { v[0] - a[0] };
                assert!((off.hypot(v[2] - 4.0) - 2.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn no_edge_of_the_granite_tile_falls_on_the_stone() {
        let clear = |r: Rect, tile: f32, cut: [f32; 2]| {
            cut[0] > 0.0 && cut[1] > 0.0 && cut[0] + r.w < tile && cut[1] + r.h < tile
        };
        assert!(clear(gg::STONE, GRANITE_TILE, GG_CUT));
        for (b, tile) in [(&REV, GRANITE_TILE), (&REV_COMPACT, GRANITE_TILE_COMPACT)] {
            for (&r, cut) in b.stone.iter().zip(END_CUTS) {
                assert!(clear(r, tile, cut), "{r:?}");
            }
        }
        // The origin is where the tile starts, in Blender's y-up px.
        let g = granite("g", Path::new("g.png"), 341.0, [-644.0, 225.0], [17.5, 17.5]);
        let origin: Vec<f64> = g.v["origin_px"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_f64)
            .collect();
        assert_eq!(origin, [-661.5, -242.5]);
    }

    #[test]
    fn the_hero_script_takes_both_builders_once() {
        let s = script().unwrap_or_default();
        assert_eq!(s.matches("BUILDERS['spw_granite']").count(), 1);
        assert_eq!(s.matches("BUILDERS['spw_brushed']").count(), 1);
        assert_eq!(s.matches(HERO_ANCHOR).count(), 1);
    }

    #[test]
    fn every_picture_renders_its_three_keys_and_its_file_name_is_its_own() {
        let all = pieces(Path::new("granite.png"));
        assert_eq!(all.len(), 8);
        for (i, p) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|q| q.file != p.file), "{}", p.file);
            let s = p.scene();
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing && !s.passes.emission);
            // The master is a whole number of runtime pixels.
            let (w, h) = s.frame.resolution();
            let k = p.scale as u32;
            assert_eq!([w % k, h % k], [0, 0], "{}", p.file);
            // One material per name: a second definition under the same name would be dropped.
            for a in p.parts.iter().flat_map(|q| &q.mats) {
                for b in p.parts.iter().flat_map(|q| &q.mats) {
                    assert!(a.name() != b.name() || a == b, "{}: {}", p.file, a.name());
                }
            }
        }
    }

    #[test]
    fn every_picture_holds_its_parts_and_a_sprite_leaves_room_round_them() {
        for p in pieces(Path::new("granite.png")) {
            let room = if p.scale == SPRITE_SCALE { 2.0 } else { 0.0 };
            let [x, y, w, h] = p.frame;
            for part in &p.parts {
                let [l, t, r, b] = extent(part);
                assert!(
                    l >= x + room && t >= y + room && r <= x + w - room && b <= y + h - room,
                    "{} {}: {:?}",
                    p.file,
                    part.name,
                    [l, t, r, b]
                );
            }
        }
    }

    #[test]
    fn no_wide_softbox_stands_over_the_bench_at_full_power() {
        let r = rig(FULL_LIGHT.0, FULL_LIGHT.1);
        assert_eq!(r.lights.first().map(|l| l.name), Some("key"));
        // What a flat face would mirror (relative radiance: power times (distance / size)²).
        let radiance = |l: &Light| l.power * (l.dist / l.size[0]).powi(2);
        for l in r.lights.iter().filter(|l| l.el > 60.0) {
            let wide = l.size[0] > FULL_LIGHT.0;
            assert!(!wide || radiance(l) < 0.05, "{}: {}", l.name, radiance(l));
        }
        assert!(r
            .lights
            .iter()
            .any(|l| l.name == "pool" && l.size[0] < FULL_LIGHT.0 * 0.5));
    }

    fn grey(linear: f32) -> f32 {
        img::srgb_encode(linear)
    }

    #[test]
    fn levelling_brings_the_stops_back_keeps_the_hue_and_never_passes_the_cap() {
        let mut im = Img::from_fn(4, 1, 4, |x, _| match x {
            0 => [0.0, 0.0, 0.0, 1.0],
            1 => [grey(0.02), grey(0.02), grey(0.02), 0.5],
            2 => [grey(0.10), grey(0.05), grey(0.05), 1.0],
            _ => [1.0, 1.0, 1.0, 1.0],
        });
        level(&mut im);
        let lum = |x: usize| img::luma(im.get(x, 0, 0), im.get(x, 0, 1), im.get(x, 0, 2));
        assert_eq!(lum(0), 0.0);
        assert!((lum(1) - 0.02 * 4.0 * EXPOSURE).abs() < 2e-3, "{}", lum(1));
        assert_eq!(im.get(1, 0, 3), 0.5);
        let ratio = img::srgb_decode(im.get(2, 0, 0)) / img::srgb_decode(im.get(2, 0, 1));
        assert!((ratio - 2.0).abs() < 0.02, "{ratio}");
        assert!(lum(3) <= CAP + 1e-3 && lum(3) > CAP * 0.95, "{}", lum(3));
    }

    #[test]
    fn the_gates_catch_a_veil_on_a_bed_a_hot_glint_and_a_rail_too_bright_for_its_print() {
        let (w, h) = (PLATE[2] as usize, PLATE[3] as usize);
        let plate = |bed: f32, rail: f32, glint: f32| {
            Img::from_fn(w, h, 4, |x, y| {
                let (lx, ly) = (x as f32 + 0.5 + PLATE[0], y as f32 + 0.5 + PLATE[1]);
                let on = |r: Rect| lx > r.x && ly > r.y && lx < r.x + r.w && ly < r.y + r.h;
                let v = if x == 700 && y == 5 {
                    glint
                } else if on(REV.window) || on(REV.tape) {
                    0.0
                } else if on(REV.rail) {
                    rail
                } else {
                    bed
                };
                [grey(v), grey(v), grey(v), 1.0]
            })
        };
        let faults = |im: &Img| {
            highlight_gates(PLATE)
                .into_iter()
                .chain(rev_gates(&REV))
                .filter(|g| !g.holds(g.read(im, PLATE)))
                .map(|g| g.what)
                .collect::<Vec<_>>()
        };
        assert!(faults(&plate(0.0, 0.03, 0.3)).is_empty());
        assert_eq!(faults(&plate(0.01, 0.03, 0.3)), ["bed under the trace"]);
        assert_eq!(faults(&plate(0.0, 0.08, 0.3)), ["rail under its print"]);
        assert_eq!(faults(&plate(0.0, 0.03, 0.9)), ["brightest"]);
    }

    #[test]
    fn a_gate_reads_only_its_own_area_and_only_covered_pixels() {
        let im = Img::from_fn(10, 10, 4, |x, _| {
            let v = if x < 5 { 0.1 } else { 0.5 };
            [grey(v), grey(v), grey(v), if x == 0 { 0.0 } else { 1.0 }]
        });
        let frame = [-5.0, -5.0, 10.0, 10.0];
        let left = Gate::at_most("left", [-5.0, -5.0, 5.0, 10.0], 1.0, 1.0);
        assert!((left.read(&im, frame) - 0.1).abs() < 2e-3);
        let empty = Gate::at_most("outside", [40.0, 40.0, 5.0, 5.0], 1.0, 1.0);
        assert_eq!(empty.read(&im, frame), 0.0);
    }
}
