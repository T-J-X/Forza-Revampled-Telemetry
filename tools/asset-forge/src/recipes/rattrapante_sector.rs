//! RattrapanteSector's bespoke assets (`assets/clusters/rattrapante_sector/`, ledger
//! `assets/clusters/rattrapante_sector/ASSETS.md`), set `rattrapante_sector`, plate v1 drawn from
//! board v3 (R0 PASS, Lead · Design 2026-12-16; renders, generator `gen3.mjs` and the plate recipe
//! in `D:\FH6\dashes\rattrapante_sector\boards\v3\`).
//!
//! The dash is a split-seconds chronograph sector: the hands turn round a pivot hidden 640 px
//! under the cockpit anchor (644 in the hood) over a ±55 degree fan; 12 o'clock is the live shift
//! point and +20 degrees the limiter.
//!
//! - **Plates (Blender, Cycles, the hero library), one per view:** the static hardware at 1:1
//!   over the envelope: the spun grade-5 titanium rail (rounded section, polished radial end
//!   cuts), the sloped black enamel chapter flange with its oxblood enamel sector from 12 o'clock
//!   to the limiter, the applied rose-gold double baton at 12 o'clock with its two inlay channels
//!   (black: the kit lights them amber at shift and strobes them white-hot on the limiter), the
//!   polished steel limiter stop and, in the cockpit, the face of the split-seconds wheel.
//! - **Sprites (same studio):** the faceted rose-gold lance hand with its lume insert, the blued
//!   split hand, one applied baton (the kit places one per 1,000 rpm of the car's own scale), the
//!   polished setting of the sapphire gear lens (drawn over the hands; the crystal itself is the
//!   kit's `OpticalGlass`), and in the cockpit the wheel's teeth, the ruby in its chaton, the
//!   column wheel and the clamp levers open and closed.
//!
//! Hand, baton, lens and teeth sprites are drawn in pivot-relative px (the pivot at the origin,
//! 12 o'clock up the screen); the kit turns them about the pivot. The ruby and the column wheel
//! are centred on themselves; the clamp pair is pivot-relative and stands still.
//!
//! Static outputs roll their baked highlights off from 0.1 to under 0.195 (Lead · Design's
//! static-highlight rule, 2026-12-15); the two hands are live and roll off from 0.45 to under 0.8.
//!
//! Not here: the printed railway, the rpm ticks and numerals (rpm-scaled per car), the lit track
//! (build-up, shift, red sector, coach band), the inlay light, the gear, speed and shot group,
//! the hands' cast shadows and the envelope's bottom fade: all are the dash's own draws. Every
//! finish is a hero-library metal or enamel, so no ComfyUI texture is needed (the spun grain is
//! the library's, the one the pre-build swatch `spun_titanium_arc_rail` proved).
//!
//! `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector`
//! (local card, under the local GPU lock). The cluster draws its procedural hardware when the
//! files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, Outline, Profile, ProfilePoint};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/rattrapante_sector";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// Masters render at 2 px per 4K px (A8) and are box-filtered to the 1:1 runtime files.
const MASTER_SCALE: f32 = 2.0;
/// Half the fan (degrees either side of 12 o'clock).
const FAN: f32 = 55.0;
/// The limiter's angle (degrees clockwise from 12): the red sector runs from 0 to here.
const LIMIT: f32 = 20.0;

/// One view's geometry, in 4K px (board v3 `VIEWS`).
#[derive(Debug, Clone, Copy)]
struct View {
    /// File-name tag.
    tag: &'static str,
    /// The anchor's frame.
    anchor: &'static frame::Anchor,
    /// The pivot's distance under the anchor.
    piv: f32,
    /// The rail's outer radius and width.
    rail: [f32; 2],
    /// The chapter track (enamel flange): inner and outer radius.
    track: [f32; 2],
    /// Applied batons: inner and outer radius, width.
    baton: [f32; 3],
    /// The 12 o'clock double baton: bar width and the gap between the bars.
    double: [f32; 2],
    /// The sapphire gear lens: inner and outer radius, half angle (degrees).
    lens: [f32; 3],
    /// The hand's tip radius (the track's inner edge + 16).
    tip: f32,
    /// The bottom of the envelope, pivot-relative (where the hands start).
    root: f32,
    /// The cockpit's mechanism band.
    mech: bool,
}

/// Cockpit `[3]`, anchor (1920, 1835).
const COCKPIT: View = View {
    tag: "cockpit",
    anchor: &frame::COCKPIT,
    piv: 640.0,
    rail: [878.0, 22.0],
    track: [826.0, 852.0],
    baton: [790.0, 822.0, 14.0],
    double: [9.0, 7.0],
    lens: [500.0, 740.0, 13.0],
    tip: 842.0,
    root: 380.0,
    mech: true,
};

/// Hood `[4]`, anchor (1920, 1760).
const HOOD: View = View {
    tag: "hood",
    anchor: &frame::HOOD,
    piv: 644.0,
    rail: [844.0, 20.0],
    track: [796.0, 820.0],
    baton: [762.0, 792.0, 12.0],
    double: [8.0, 6.0],
    lens: [516.0, 712.0, 13.0],
    tip: 812.0,
    root: 444.0,
    mech: false,
};

/// The cockpit mechanism (board v3 `VIEWS.cockpit`), pivot-relative px.
mod mech {
    /// The split-seconds wheel: rim radius and the teeth's inner radius.
    pub const WHEEL: [f32; 2] = [480.0, 468.0];
    /// Tooth pitch (degrees).
    pub const PITCH: f32 = 0.9;
    /// The teeth drawn either side of 12 o'clock (degrees): past ±34 they are under the envelope.
    pub const TEETH_SPAN: f32 = 36.0;
    /// The clamp jaws' angle either side of 12 o'clock (degrees).
    pub const JAW: f32 = 19.0;
    /// The jaws' gap off the rim when open (px).
    pub const JAW_GAP: f32 = 9.0;
    /// The column wheel: centre and radius.
    pub const COLUMN: [f32; 3] = [-300.0, 204.0 - 640.0, 34.0];
    /// The right lever's pivot screw.
    pub const SCREW: [f32; 2] = [300.0, 204.0 - 640.0];
}

/// Rose gold (5N): no constant in `mat::metal`; between the library's gold and copper, pinker
/// (the board's pink-gold batons `#B08672` / hand `#F6CDB0`). Plate v1's [0.93, 0.68, 0.58]
/// read washed-out pink-grey at 1:1; this F0 keeps the copper in the reflection.
const ROSE: [f32; 3] = [0.80, 0.50, 0.38];
/// Heat-blued steel (the board's `#2E4C9E`).
const BLUED: [f32; 3] = [0.10, 0.17, 0.42];

/// A point `r` px out at `deg` degrees clockwise from 12 o'clock round the origin (y down).
fn polar(r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [r * a.sin(), -r * a.cos()]
}

/// `points` as an outline in the library's winding (positive area).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// `o` moved by `d`.
fn shifted(o: Outline, d: [f32; 2]) -> Outline {
    outline(o.points.iter().map(|p| [p[0] + d[0], p[1] + d[1]]).collect())
}

/// A closed lathe profile swept from `a0` to `a1` degrees round the origin in `steps` stations:
/// the profile's bands keep their slots, the closing band (last point back to the first, the
/// underside) takes `bottom`, the two radial end faces take `cap`. A sharp profile point splits
/// the shading there (its vertices are doubled).
fn sweep(profile: &Profile, a0: f32, a1: f32, steps: usize, cap: u8, bottom: u8) -> geom::Mesh {
    let pts: &[ProfilePoint] = &profile.points;
    let n = pts.len();
    // Column layout: each point gets an incoming and an outgoing column (the same one unless sharp).
    let mut col_in = Vec::with_capacity(n);
    let mut col_out = Vec::with_capacity(n);
    let mut cols: Vec<(f32, f32)> = Vec::new();
    for (i, p) in pts.iter().enumerate() {
        cols.push((p.r, p.z));
        col_in.push(cols.len() - 1);
        if p.sharp && i > 0 && i + 1 < n {
            cols.push((p.r, p.z));
        }
        col_out.push(cols.len() - 1);
    }
    // The closing band gets its own two columns, so the underside never smooths into the walls.
    cols.push((pts[n - 1].r, pts[n - 1].z));
    let close_a = cols.len() - 1;
    cols.push((pts[0].r, pts[0].z));
    let close_b = cols.len() - 1;
    let nc = cols.len();
    let mut verts = Vec::with_capacity(nc * (steps + 1) + 2 * n);
    for k in 0..=steps {
        let a = a0 + (a1 - a0) * k as f32 / steps as f32;
        for &(r, z) in &cols {
            let p = polar(r, a);
            verts.push([p[0], p[1], z]);
        }
    }
    let at = |k: usize, c: usize| (k * nc + c) as u32;
    let mut faces = Vec::new();
    let mut mats = Vec::new();
    for k in 0..steps {
        for i in 0..n - 1 {
            let (c0, c1) = (col_out[i], col_in[i + 1]);
            faces.push(vec![at(k, c0), at(k + 1, c0), at(k + 1, c1), at(k, c1)]);
            mats.push(pts[i].mat);
        }
        faces.push(vec![
            at(k, close_a),
            at(k + 1, close_a),
            at(k + 1, close_b),
            at(k, close_b),
        ]);
        mats.push(bottom);
    }
    // End faces: their own vertices, flat.
    for a in [a0, a1] {
        let base = verts.len() as u32;
        for p in pts {
            let q = polar(p.r, a);
            verts.push([q[0], q[1], p.z]);
        }
        faces.push((0..n as u32).map(|i| base + i).collect());
        mats.push(cap);
    }
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// A rounded band `w` px wide and `h` px high centred on radius `rc` (slot 0 top, 2 walls).
fn band_profile(rc: f32, w: f32, h: f32) -> Profile {
    let (ri, ro) = (rc - 0.5 * w, rc + 0.5 * w);
    Profile::new()
        .sharp(ri, -1.0, 2)
        .round(ri, 0.55 * h, 0, (0.3 * w).min(1.6))
        .round(rc, h, 0, 0.45 * w)
        .round(ro, 0.55 * h, 0, (0.3 * w).min(1.6))
        .sharp(ro, -1.0, 2)
        .build()
}

/// The lens setting's section: a flat top `w` px wide and `h` px high between two 1.2 px polished
/// chamfers, centred on radius `rc` (slot 0 top, 1 chamfers, 2 walls).
fn setting_profile(rc: f32, w: f32, h: f32) -> Profile {
    let (ri, ro) = (rc - 0.5 * w, rc + 0.5 * w);
    Profile::new()
        .sharp(ri, -1.0, 2)
        .sharp(ri, h - 1.2, 1)
        .sharp(ri + 1.2, h, 0)
        .sharp(ro - 1.2, h, 1)
        .sharp(ro, h - 1.2, 2)
        .sharp(ro, -1.0, 2)
        .build()
}

/// The titanium rail's section: a rounded rod with a bright crest (board: dark inner edge, bright
/// crest, falloff). Slot 0 spun titanium, 2 walls.
fn rail_profile(v: &View) -> Profile {
    let [ro, w] = v.rail;
    let ri = ro - w;
    let rc = ri + 0.5 * w;
    Profile::new()
        .sharp(ri, -2.0, 2)
        .round(ri, 1.6, 0, 1.4)
        .round(rc, 5.5, 0, 0.6 * w)
        .round(ro, 1.6, 0, 1.4)
        .sharp(ro, -2.0, 2)
        .build()
}

/// The chapter flange (rehaut): sloped up towards the rail, 6 px over its width. Slot 0 enamel,
/// 2 walls.
fn flange_profile(v: &View) -> Profile {
    let [ri, ro] = v.track;
    Profile::new()
        .sharp(ri, -1.0, 2)
        .round(ri, 0.6, 0, 0.5)
        .round(ro, 6.6, 0, 0.5)
        .sharp(ro, -1.0, 2)
        .build()
}

/// One applied baton along the −y axis (12 o'clock) from `r0` to `r1` px, `w` wide: 1 px walls,
/// two long facets meeting in a ridge `ridge` px high, and a sloped end facet at each end.
/// Slot 0 facets, 2 walls and underside.
fn baton(r0: f32, r1: f32, w: f32, ridge: f32) -> geom::Mesh {
    let (hw, wall) = (0.5 * w, 1.0);
    let top = wall + ridge;
    let verts = vec![
        [-hw, -r0, 0.0],         // 0
        [hw, -r0, 0.0],          // 1
        [hw, -r1, 0.0],          // 2
        [-hw, -r1, 0.0],         // 3
        [-hw, -r0, wall],        // 4
        [hw, -r0, wall],         // 5
        [hw, -r1, wall],         // 6
        [-hw, -r1, wall],        // 7
        [0.0, -(r0 + 2.0), top], // 8 ridge, inner end
        [0.0, -(r1 - 3.0), top], // 9 ridge, outer end
    ];
    let faces = vec![
        vec![4, 7, 9, 8], // left facet
        vec![5, 8, 9, 6], // right facet
        vec![7, 6, 9],    // outer end facet
        vec![4, 8, 5],    // inner end facet
        vec![0, 3, 7, 4], // walls
        vec![1, 5, 6, 2],
        vec![0, 4, 5, 1],
        vec![3, 2, 6, 7],
        vec![0, 1, 2, 3], // underside
    ];
    let mats = vec![0, 0, 0, 0, 2, 2, 2, 2, 2];
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// `m` turned `deg` degrees clockwise about the origin (on screen, y down).
fn turned(mut m: geom::Mesh, deg: f32) -> geom::Mesh {
    let (s, c) = deg.to_radians().sin_cos();
    for v in &mut m.verts {
        let (x, y) = (v[0], v[1]);
        v[0] = x * c - y * s;
        v[1] = x * s + y * c;
    }
    m
}

/// `m` moved by `d` in x and y.
fn moved(mut m: geom::Mesh, d: [f32; 2]) -> geom::Mesh {
    for v in &mut m.verts {
        v[0] += d[0];
        v[1] += d[1];
    }
    m
}

/// Joins meshes into one (slots kept).
fn joined(parts: Vec<geom::Mesh>) -> geom::Mesh {
    let mut out = geom::Mesh {
        smooth: parts.first().is_some_and(|m| m.smooth),
        ..geom::Mesh::default()
    };
    for m in parts {
        let base = out.verts.len() as u32;
        out.verts.extend(m.verts);
        out.faces
            .extend(m.faces.into_iter().map(|f| f.into_iter().map(|i| i + base).collect()));
        out.mats.extend(m.mats);
    }
    out
}

/// The main hand along −y: a shaft `w0` px either side of the centre from `root` to 0.66 of the
/// tip, widening to a lance `wide` px either side at 0.9 of the tip, then to the point at `tip`;
/// two top facets meet in a ridge `ridge` px high. Slot 0 facets, 2 underside.
fn lance(root: f32, tip: f32, w0: f32, wide: f32, ridge: f32) -> geom::Mesh {
    let st = [(root, w0, 0.7), (0.66 * tip, w0, 0.85), (0.9 * tip, wide, 1.0)];
    let mut verts = Vec::new();
    for (r, w, h) in st {
        verts.extend([[-w, -r, 0.0], [0.0, -r, h * ridge], [w, -r, 0.0]]);
    }
    verts.push([0.0, -tip, 0.25 * ridge]); // 9 the point
    let faces = vec![
        vec![0, 1, 4, 3],
        vec![1, 2, 5, 4],
        vec![3, 4, 7, 6],
        vec![4, 5, 8, 7],
        vec![6, 7, 9],
        vec![7, 8, 9],
        vec![2, 1, 0],
        vec![0, 3, 6, 9, 8, 5, 2],
    ];
    let mats = vec![0, 0, 0, 0, 0, 0, 2, 2];
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// The lance's lume insert (slot 1) in its dark sunk surround (slot 3), flat on the ridge.
fn lume_insert(tip: f32, ridge: f32) -> geom::Mesh {
    let (b0, b1) = (0.66 * tip, 0.9 * tip);
    let (i0, it) = (b0 + 8.0, tip - 14.0);
    let pent = |r0: f32, w0: f32, w1: f32, rt: f32, z: f32| -> Vec<[f32; 3]> {
        vec![[-w0, -r0, z], [-w1, -b1, z], [0.0, -rt, z], [w1, -b1, z], [w0, -r0, z]]
    };
    // The surround stays 4 px inside the lance at its widest and the shaft keeps ~3.6 px of rose
    // gold either side of it (Lead · Design stage 4, 2026-12-16: the board's 3-4 px border).
    let mut verts = pent(i0 - 3.0, 1.4, 7.0, it + 4.0, ridge + 0.15);
    verts.extend(pent(i0, 1.6, 5.8, it, ridge + 0.35));
    geom::Mesh {
        verts,
        faces: vec![vec![0, 1, 2, 3, 4], vec![5, 6, 7, 8, 9]],
        mats: vec![3, 1],
        smooth: false,
    }
}

/// A thick two-segment polyline through `pts`, `half` px either side, mitred at the joint.
fn thick_polyline(pts: &[[f32; 2]; 3], half: f32) -> Outline {
    let norm = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-6);
        [-dy / l, dx / l]
    };
    let (n1, n2) = (norm(pts[0], pts[1]), norm(pts[1], pts[2]));
    let m = [n1[0] + n2[0], n1[1] + n2[1]];
    let ml = m[0].hypot(m[1]).max(1e-6);
    let mu = [m[0] / ml, m[1] / ml];
    let k = half / (mu[0] * n1[0] + mu[1] * n1[1]).max(0.3);
    let off = |p: [f32; 2], n: [f32; 2], s: f32| [p[0] + s * n[0], p[1] + s * n[1]];
    outline(vec![
        off(pts[0], n1, half),
        off(pts[1], mu, k),
        off(pts[2], n2, half),
        off(pts[2], n2, -half),
        off(pts[1], mu, -k),
        off(pts[0], n1, -half),
    ])
}

/// The materials.
mod m {
    use super::{mat, metal, Mat, BLUED, ROSE};

    /// `c` scaled by `k`. The studio's softbox mirrored in a bright metal clips the 8-bit master
    /// (plate v1.2: the rail, the lens setting and the hand clipped at 1.0 on 5–40% of their
    /// pixels, and the roll-off made one flat plateau of them), so the metals are toned down until
    /// the raw render stays under the clip and the roll-off keeps the gradation.
    fn tone(c: [f32; 3], k: f32) -> [f32; 3] {
        [c[0] * k, c[1] * k, c[2] * k]
    }

    /// The rail: spun grade-5 titanium, the pre-build swatch's finish.
    pub fn rail() -> Mat {
        mat::spun(tone(metal::TITANIUM, 0.25))
            .rough(0.32)
            .named("rail_spun_titanium")
    }
    /// The rail's machined end cuts: polished titanium.
    pub fn titanium_polished() -> Mat {
        mat::polished(tone(metal::TITANIUM, 0.3))
            .rough(0.22)
            .named("titanium_polished")
    }
    /// The lens setting's flat top: satin turned titanium, so it reads all round (plate v1's
    /// polished round crest lit only a 2 px line).
    pub fn setting() -> Mat {
        mat::spun(tone(metal::TITANIUM, 0.28))
            .rough(0.36)
            .named("lens_setting_satin")
    }
    /// The chapter flange: black satin enamel (the board's flange runs #08080A to #1C1C1F with
    /// the key). Plates v1 (glossy enamel) and v1.1 (satin, specular level 0.3) both read #2B2B2E:
    /// the sheen of the overhead studio, not the paint, so the specular level is 0.05.
    pub fn flange_black() -> Mat {
        mat::matte([0.002, 0.002, 0.0024])
            .rough(0.7)
            .set("spec", 0.05)
            .named("flange_enamel_black")
    }
    /// The printed red sector from 12 o'clock to the limiter: dark oxblood satin enamel (board
    /// #2C080A to #4E1215).
    pub fn flange_red() -> Mat {
        mat::matte([0.03, 0.0026, 0.0032])
            .rough(0.7)
            .set("spec", 0.05)
            .named("flange_enamel_red")
    }
    /// Applied batons and the ruby's chaton: satin-polished rose gold.
    pub fn rose_gold() -> Mat {
        mat::polished(tone(ROSE, 0.55)).rough(0.24).named("rose_gold")
    }
    /// The hand: polished rose gold.
    pub fn hand_gold() -> Mat {
        mat::polished(tone(ROSE, 0.42)).rough(0.22).named("hand_rose_gold")
    }
    /// The hand's sunk lume surround.
    pub fn hand_dark() -> Mat {
        mat::matte([0.035, 0.022, 0.017]).rough(0.6).named("hand_dark")
    }
    /// Day lume (the kit tints it amber at shift and limiter).
    pub fn lume() -> Mat {
        mat::lume([0.62, 0.60, 0.54], 0.0).named("lume")
    }
    /// Heat-blued steel: the split hand and the screws.
    pub fn blued() -> Mat {
        mat::polished(BLUED).rough(0.24).named("blued_steel")
    }
    /// The limiter stop: bright polished steel (board #A29E97).
    pub fn steel_bright() -> Mat {
        mat::polished(tone(metal::STEEL, 0.4))
            .rough(0.24)
            .named("steel_polished")
    }
    /// The movement's steel (teeth, levers, column wheel): dark polished steel, so only the
    /// chamfers that face the key light up (board body #25282C; plate v1's bright steel capped
    /// to one flat grey).
    pub fn steel() -> Mat {
        mat::polished([0.15, 0.145, 0.14]).rough(0.26).named("steel_dark")
    }
    /// The split-seconds wheel's face: spun titanium at the board's 0.42 gain.
    pub fn wheel_face() -> Mat {
        mat::spun([0.16, 0.15, 0.135]).rough(0.32).named("wheel_face_spun")
    }
    /// The inlay channels and screw slots: shading-free black.
    pub fn recess() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// Walls in shadow.
    pub fn wall() -> Mat {
        mat::matte([0.010, 0.010, 0.011]).named("wall")
    }
}

/// A part at the pivot of `v` in the plate (anchor-relative px).
fn at_pivot(v: &View) -> [f32; 2] {
    [0.0, v.piv]
}

/// The static plate of one view.
fn plate_scene(v: &View) -> Scene {
    let fr = Frame::envelope(v.anchor);
    let mut sc = Scene::new(&format!("rattrapante_plate_{}", v.tag), fr.scaled(MASTER_SCALE));
    sc.samples = SAMPLES;
    sc.passes = beauty_only();
    let piv = at_pivot(v);
    // The rail, cut square at ±55 degrees; its end faces are polished.
    sc.add(Part::mesh(
        "rail",
        piv,
        4.0,
        sweep(&rail_profile(v), -FAN, FAN, 440, 1, 2),
        vec![m::rail(), m::titanium_polished(), m::wall()],
    ));
    // The flange: black from the fan's start to 12 o'clock, oxblood from 12 to the limiter.
    sc.add(Part::mesh(
        "flange_black",
        piv,
        0.0,
        sweep(&flange_profile(v), -FAN, 0.0, 220, 2, 2),
        vec![m::flange_black(), m::wall(), m::wall()],
    ));
    sc.add(Part::mesh(
        "flange_red",
        piv,
        0.0,
        sweep(&flange_profile(v), 0.0, LIMIT, 80, 2, 2),
        vec![m::flange_red(), m::wall(), m::wall()],
    ));
    // The 12 o'clock double baton (the shift index), bars a little longer than the others, each
    // with an inlay channel down its middle.
    let [bi, bo, _] = v.baton;
    let [bw, gap] = v.double;
    let off = 0.5 * (bw + gap);
    let (r0, r1) = (bi, bo + 2.0);
    for (tag, sg) in [("l", -1.0_f32), ("r", 1.0)] {
        sc.add(Part::mesh(
            &format!("double_baton_{tag}"),
            piv,
            1.0,
            moved(baton(r0, r1, bw, 1.6), [sg * off, 0.0]),
            vec![m::rose_gold(), m::wall(), m::wall()],
        ));
        sc.add(Part::extrude(
            &format!("inlay_{tag}"),
            shifted(
                Outline::rrect(sg * off, -0.5 * (r0 + r1), 3.6, r1 - r0 - 10.0, 1.5, 4),
                piv,
            ),
            3.7,
            0.2,
            0.0,
            m::recess(),
        ));
    }
    // The limiter stop: a polished steel pin across the track at +20 degrees.
    let [ti, to] = v.track;
    sc.add(Part::mesh(
        "limiter_stop",
        piv,
        1.0,
        turned(baton(ti - 4.0, to + 1.0, 2.6, 0.8), LIMIT),
        vec![m::steel_bright(), m::wall(), m::wall()],
    ));
    if v.mech {
        // The split-seconds wheel's face, inside its teeth (the teeth are a sprite).
        let [_, teeth] = mech::WHEEL;
        let face = Profile::new()
            .sharp(360.0, -1.0, 2)
            .sharp(360.0, 1.0, 0)
            .round(teeth - 8.0, 1.0, 0, 1.0)
            .sharp(teeth - 8.0, -1.0, 2)
            .build();
        sc.add(Part::mesh(
            "wheel_face",
            piv,
            0.0,
            sweep(&face, -42.0, 42.0, 220, 2, 2),
            vec![m::wheel_face(), m::wall(), m::wall()],
        ));
    }
    sc
}

/// Beauty and the two swing keys only.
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

/// One sprite: an ortho frame in sprite px.
struct Sprite {
    file: String,
    frame: Frame,
    what: &'static str,
    /// Live (turns every frame): its highlights roll off higher.
    live: bool,
    parts: Vec<Part>,
}

/// The sprites of one view.
fn sprites(v: &View) -> Vec<Sprite> {
    let o = [0.0, 0.0];
    let mut out = Vec::new();
    // Main hand: frame from the envelope's bottom to past the tip, 30 px wide.
    let hand = vec![
        Part::mesh(
            "hand",
            o,
            3.0,
            lance(v.root, v.tip, 5.0, 11.0, 2.6),
            vec![m::hand_gold(), m::lume(), m::wall(), m::hand_dark()],
        ),
        Part::mesh(
            "hand_lume",
            o,
            3.0,
            lume_insert(v.tip, 2.6),
            vec![m::hand_gold(), m::lume(), m::wall(), m::hand_dark()],
        ),
    ];
    out.push(Sprite {
        file: format!("hand_{}", v.tag),
        frame: Frame::rect(-16.0, -(v.tip + 6.0), 32.0, v.tip + 6.0 - v.root + 4.0),
        what: "the faceted rose-gold lance hand with its day-lume insert in a dark sunk surround (pivot-relative, 12 o'clock)",
        live: true,
        parts: hand,
    });
    // Split hand: a blued steel line 2.2 px wide, 2 px past the main hand's tip.
    let split_len = v.tip + 2.0 - v.root;
    out.push(Sprite {
        file: format!("split_{}", v.tag),
        frame: Frame::rect(-6.0, -(v.tip + 6.0), 12.0, v.tip + 6.0 - v.root + 4.0),
        what: "the blued steel split-seconds hand, 2.2 px (pivot-relative, 12 o'clock)",
        live: true,
        parts: vec![Part::extrude(
            "split_hand",
            Outline::rrect(0.0, -(v.root + 0.5 * split_len), 2.2, split_len, 1.1, 4),
            5.0,
            1.2,
            0.4,
            m::blued(),
        )],
    });
    // One applied baton at 12 o'clock.
    let [bi, bo, bw] = v.baton;
    out.push(Sprite {
        file: format!("baton_{}", v.tag),
        frame: Frame::rect(-0.5 * bw - 4.0, -(bo + 4.0), bw + 8.0, bo - bi + 8.0),
        what: "one applied rose-gold baton, two facets and sloped ends (pivot-relative, 12 o'clock; the kit places one per 1,000 rpm)",
        live: false,
        parts: vec![Part::mesh(
            "baton",
            o,
            1.0,
            baton(bi, bo, bw, 1.6),
            vec![m::rose_gold(), m::wall(), m::wall()],
        )],
    });
    // The sapphire lens's polished setting: a 7 px rounded band round the annular sector.
    let [l0, l1, lh] = v.lens;
    let prof = |rc: f32| setting_profile(rc, 7.0, 2.6);
    // The arcs run 0.5 px-wide bars past the sides; the sides run 3.5 px past the arcs.
    let side_extra = (3.5 / l0).to_degrees();
    let mut setting = vec![
        sweep(&prof(l1), -lh - side_extra, lh + side_extra, 120, 2, 2),
        sweep(&prof(l0), -lh - side_extra, lh + side_extra, 90, 2, 2),
    ];
    for sg in [-1.0_f32, 1.0] {
        // A radial side: the band profile swept along the radius, built as a narrow sweep turned
        // to the side's angle (the bar is straight to well under a pixel at these radii).
        let side = side_bar(l0 - 3.5, l1 + 3.5, 7.0, 2.6);
        setting.push(turned(side, sg * lh));
    }
    let lens_w = 2.0 * (l1 + 8.0) * lh.to_radians().sin() + 24.0;
    out.push(Sprite {
        file: format!("lens_setting_{}", v.tag),
        frame: Frame::rect(
            -0.5 * lens_w,
            -(l1 + 10.0),
            lens_w,
            l1 + 10.0 - (l0 - 10.0) * lh.to_radians().cos() + 6.0,
        ),
        what:
            "the polished titanium setting of the sapphire gear lens, all round (pivot-relative; drawn over the hands)",
        live: false,
        parts: vec![Part::mesh(
            "lens_setting",
            o,
            8.0,
            joined(setting),
            vec![m::setting(), m::titanium_polished(), m::wall()],
        )],
    });
    if v.mech {
        out.extend(mech_sprites());
    }
    out
}

/// A straight radial bar along −y from `r0` to `r1`, `w` wide and `h` high with the setting's
/// section (the lens setting's sides). Slot 0 top, 1 chamfers, 2 walls.
fn side_bar(r0: f32, r1: f32, w: f32, h: f32) -> geom::Mesh {
    // Cross-section across x: the setting profile built round r = w (a profile clamps r at 0),
    // then moved back to the centre line.
    let p = setting_profile(w, w, h);
    let n = p.points.len();
    let mut verts = Vec::new();
    for r in [r0, r1] {
        for q in &p.points {
            verts.push([q.r - w, -r, q.z]);
        }
    }
    let mut faces = Vec::new();
    let mut mats = Vec::new();
    for (i, q) in p.points.iter().enumerate().take(n - 1) {
        faces.push(vec![i as u32, (i + 1) as u32, (n + i + 1) as u32, (n + i) as u32]);
        mats.push(q.mat);
    }
    faces.push(vec![(n - 1) as u32, 0, n as u32, (2 * n - 1) as u32]);
    mats.push(2);
    faces.push((0..n as u32).collect());
    mats.push(2);
    faces.push((n as u32..2 * n as u32).collect());
    mats.push(2);
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// The cockpit mechanism's sprites: the teeth, the ruby, the column wheel, the clamp open and
/// closed.
fn mech_sprites() -> Vec<Sprite> {
    let o = [0.0, 0.0];
    let [rim, teeth_r] = mech::WHEEL;
    // The teeth: 3 px radial bars every 0.9 degrees, from the teeth's root to the rim, and a
    // polished ring 7 px inside them.
    let mut teeth = Vec::new();
    let n = (mech::TEETH_SPAN / mech::PITCH).round() as i32;
    for k in -n..=n {
        let tooth = baton(teeth_r, rim + 1.0, 3.0, 0.8);
        teeth.push(turned(tooth, k as f32 * mech::PITCH));
    }
    let ring = sweep(
        &band_profile(teeth_r - 7.0, 1.6, 0.8),
        -mech::TEETH_SPAN,
        mech::TEETH_SPAN,
        160,
        2,
        2,
    );
    let tx = rim * mech::TEETH_SPAN.to_radians().sin() + 10.0;
    let mut out = vec![Sprite {
        file: "wheel_teeth".into(),
        frame: Frame::rect(-tx, -(rim + 8.0), 2.0 * tx, rim + 8.0 - 392.0),
        what: "the split-seconds wheel's polished steel teeth (0.9 degree pitch) and the polished ring inside them (pivot-relative; the kit turns it by the wheel's phase, under one pitch)",
        live: false,
        parts: vec![
            Part::mesh("teeth", o, 1.5, joined(teeth), vec![m::steel(), m::wall(), m::wall()]),
            Part::mesh("teeth_ring", o, 1.0, ring, vec![m::steel(), m::wall(), m::wall()]),
        ],
    }];
    // The ruby in its rose-gold chaton with three blued screws at 25 px (centred on the chaton).
    let mut ruby = vec![
        Part::dome("chaton", o, 1.0, 15.0, 2.2, 1.2, [m::rose_gold(), m::wall()]),
        Part::jewel(
            "ruby",
            o,
            3.6,
            8.5,
            4.2,
            0.8,
            8,
            [mat::jewel([0.55, 0.02, 0.06], 0.0, 0.0).named("ruby"), m::wall()],
        ),
    ];
    for k in 0..3 {
        let p = polar(25.0, 180.0 + 120.0 * k as f32);
        ruby.push(Part::dome(
            &format!("ruby_screw{k}"),
            p,
            1.0,
            4.5,
            1.8,
            0.6,
            [m::blued(), m::wall()],
        ));
        ruby.push(
            Part::extrude(
                &format!("ruby_screw{k}_slot"),
                Outline::rrect(p[0], p[1], 7.2, 1.3, 0.6, 2),
                3.0,
                0.2,
                0.0,
                m::recess(),
            )
            .rotated(40.0 + 120.0 * k as f32),
        );
    }
    out.push(Sprite {
        file: "ruby".into(),
        frame: Frame::square(0.0, 0.0, 2.0 * (25.0 + 5.0 + 4.0)),
        what: "the ruby in its rose-gold chaton held by three blued screws (centred on the chaton; the kit carries it round with the wheel)",
        live: false,
        parts: ruby,
    });
    // The column wheel: seven castellations, a core and a blued screw (centred on the wheel).
    let cr = mech::COLUMN[2];
    let mut col = vec![Part::ring("column_core", o, 0.0, 0.0, 0.72 * cr, 3.0, m::steel())];
    let column = Profile::new()
        .sharp(0.7 * cr, -1.0, 2)
        .round(0.7 * cr, 4.0, 0, 0.8)
        .round(cr, 4.0, 0, 1.2)
        .sharp(cr, -1.0, 2)
        .build();
    for k in 0..7 {
        let a = k as f32 * 360.0 / 7.0;
        col.push(Part::mesh(
            &format!("column{k}"),
            o,
            0.0,
            sweep(&column, a - 13.0, a + 13.0, 16, 0, 2),
            vec![m::steel(), m::wall(), m::wall()],
        ));
    }
    col.push(Part::dome(
        "column_screw",
        o,
        3.0,
        0.33 * cr,
        2.2,
        0.6,
        [m::blued(), m::wall()],
    ));
    col.push(Part::extrude(
        "column_screw_slot",
        Outline::rrect(0.0, 0.0, 0.56 * cr, 1.6, 0.7, 2),
        5.6,
        0.2,
        0.0,
        m::recess(),
    ));
    out.push(Sprite {
        file: "column_wheel".into(),
        frame: Frame::square(0.0, 0.0, 2.0 * (cr + 6.0)),
        what: "the 7-column wheel in polished steel with a blued screw (centred on the wheel; the kit steps it 1/14 turn per event)",
        live: false,
        parts: col,
    });
    // The clamp: two angular polished-steel levers whose jaw pads bite the wheel's rim, the right
    // one on its blued pivot screw; open (9 px off the rim) and closed.
    for (tag, gap) in [("open", mech::JAW_GAP), ("closed", 0.0)] {
        out.push(Sprite {
            file: format!("clamp_{tag}"),
            frame: Frame::rect(-292.0, -506.0, 612.0, 112.0),
            what: if gap > 0.0 {
                "the clamp levers, jaws open 9 px off the rim, with the right lever's pivot screw (pivot-relative, stands still)"
            } else {
                "the clamp levers, jaws closed on the rim, with the right lever's pivot screw (pivot-relative, stands still)"
            },
            live: false,
            parts: clamp_parts(gap),
        });
    }
    out
}

/// The two levers (bar 17 px, chamfered), their jaw pads and the right lever's pivot screw.
fn clamp_parts(gap: f32) -> Vec<Part> {
    let rim = mech::WHEEL[0];
    let mut parts = Vec::new();
    for (tag, sg) in [("l", -1.0_f32), ("r", 1.0)] {
        let a = sg * mech::JAW;
        let u = polar(1.0, a);
        let tg = [a.to_radians().cos(), a.to_radians().sin()];
        let j = polar(rim + 1.0 + gap, a);
        let p0 = [j[0] + 10.0 * u[0], j[1] + 10.0 * u[1]];
        let p1 = [p0[0] + sg * 46.0, p0[1] - 22.0];
        let [cx, cy, cr] = mech::COLUMN;
        let end = if sg < 0.0 {
            [cx + 0.95 * cr, cy - 4.0]
        } else {
            mech::SCREW
        };
        parts.push(Part::extrude(
            &format!("lever_{tag}"),
            thick_polyline(&[p0, p1, end], 8.5),
            2.0,
            3.5,
            2.2,
            m::steel(),
        ));
        let q = |t: f32, w: f32| [j[0] + t * tg[0] + w * u[0], j[1] + t * tg[1] + w * u[1]];
        parts.push(Part::extrude(
            &format!("jaw_{tag}"),
            outline(vec![q(-18.0, 0.0), q(18.0, 0.0), q(15.0, 14.0), q(-15.0, 14.0)]),
            1.0,
            4.0,
            1.0,
            m::steel(),
        ));
    }
    let s = mech::SCREW;
    parts.push(Part::ring("lever_screw_seat", s, 5.0, 0.0, 13.0, 1.5, m::steel()));
    parts.push(Part::dome(
        "lever_screw",
        s,
        6.5,
        7.0,
        1.8,
        0.6,
        [m::blued(), m::wall()],
    ));
    parts.push(
        Part::extrude(
            "lever_screw_slot",
            Outline::rrect(s[0], s[1], 12.0, 1.6, 0.7, 2),
            8.6,
            0.2,
            0.0,
            m::recess(),
        )
        .rotated(-18.0),
    );
    parts
}

/// Adds a ±0.5 LSB triangular dither to the colour channels (encoded, 0..1) before the 8-bit
/// quantise, so a soft roll-off does not band. Deterministic per pixel and `seed`.
fn dither(im: &mut img::Img, seed: u32) {
    let c = im.c;
    for (n, px) in im.data.chunks_exact_mut(c).enumerate() {
        for (ch, v) in px.iter_mut().take(3).enumerate() {
            let h = |k: u32| {
                let mut x =
                    (n as u32).wrapping_mul(0x9E37_79B9) ^ seed.wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35);
                x ^= x >> 16;
                x = x.wrapping_mul(0x7FEB_352D);
                x ^= x >> 15;
                x = x.wrapping_mul(0x846C_A68B);
                x ^= x >> 16;
                x as f32 / u32::MAX as f32
            };
            let t = h(2 * ch as u32) + h(2 * ch as u32 + 1) - 1.0;
            *v = (*v + t * 0.5 / 255.0).clamp(0.0, 1.0);
        }
    }
}

/// Copies the rest key and the swing keys of `out` into the repo as `<file>_k<i>.png`, with a
/// ledger row each.
fn keep(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    file: &str,
    what: &str,
    live: bool,
    rows: &mut Vec<String>,
) -> Result<()> {
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    let fr = sc.frame;
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::box_down(&img::load(path)?.to_channels(4), MASTER_SCALE.round().max(1.0) as usize);
        // Static parts roll their baked highlights off from 0.1 to under 0.195 (Lead · Design,
        // 2026-12-15); the hands turn every frame and roll off from 0.45 to under 0.8. The plate's
        // polished rail crest keeps its gradation with a knee of 0.2 under the 0.35 soft cap, dithered
        // before the 8-bit quantise (Asset check, 2026-12-16: a 0.1 knee made a 6 px plateau at 0.19).
        let cap = if live {
            img::cap_highlights(&mut im, 0.45, 0.8);
            "live, highlights rolled off under 0.8"
        } else if file.starts_with("plate_") {
            img::cap_highlights(&mut im, 0.2, 0.34);
            dither(&mut im, i as u32);
            "highlights rolled off from 0.2 to under 0.34, dithered"
        } else {
            img::cap_highlights(&mut im, 0.1, 0.195);
            "highlights rolled off under 0.2"
        };
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\rattrapante_sector\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1 at 2x then box-filtered, frame ({:.0}, {:.0}) {:.0}x{:.0} px, {cap}); key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            fr.x,
            fr.y,
            fr.w,
            fr.h,
            keys.get(i).copied().unwrap_or(0.0)
        ));
    }
    Ok(())
}

/// Builds both plates and every sprite, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("rattrapante_sector")?;
    let mut rows = Vec::new();
    for v in [COCKPIT, HOOD] {
        let plate = plate_scene(&v);
        println!("  blender plate {} ({} parts)", v.tag, plate.parts.len());
        let out = plate.render(&ctx.paths, &scratch.join(format!("plate_{}", v.tag)))?;
        let what = if v.mech {
            "the cockpit plate (board v3): spun titanium rail with polished end cuts, black enamel chapter flange sloped to the rail, oxblood enamel sector 12 o'clock to the limiter, rose-gold double baton at 12 with two black inlay channels, polished steel limiter stop, the split-seconds wheel's spun face"
        } else {
            "the hood plate (board v3): spun titanium rail with polished end cuts, black enamel chapter flange, oxblood enamel sector to the limiter, rose-gold double baton at 12 with two black inlay channels, polished steel limiter stop"
        };
        keep(ctx, &plate, &out, &format!("plate_{}", v.tag), what, false, &mut rows)?;
        for sp in sprites(&v) {
            let mut sc = Scene::new(&format!("rattrapante_{}", sp.file), sp.frame.scaled(MASTER_SCALE));
            sc.samples = SAMPLES;
            sc.passes = beauty_only();
            for p in sp.parts {
                sc.add(p);
            }
            println!("  blender sprite {}", sp.file);
            let out = sc.render(&ctx.paths, &scratch.join(&sp.file))?;
            keep(ctx, &sc, &out, &sp.file, sp.what, sp.live, &mut rows)?;
        }
    }
    let mut md = String::from(
        "# RattrapanteSector assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector` (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`, plate v1 from board v3). Each plate covers its view's envelope at 1:1 (cockpit 1440x560 from (-720, -320), hood 1760x400 from (-880, -220), anchor-relative px; the hands' pivot is 640 px under the cockpit anchor and 644 under the hood's). Sprite frames are given in the ledger: hand, split, baton, lens-setting, teeth and clamp frames are pivot-relative (12 o'clock up), the ruby and column wheel are centred on themselves. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plates, sprites, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_mesh(m: &geom::Mesh) {
        assert_eq!(m.faces.len(), m.mats.len());
        let n = m.verts.len() as u32;
        assert!(m.faces.iter().flatten().all(|&i| i < n));
        assert!(m.faces.iter().all(|f| f.len() >= 3));
    }

    #[test]
    fn the_rail_and_flange_fit_each_envelope() {
        for v in [COCKPIT, HOOD] {
            let [ex, ey, ew, eh] = v.anchor.envelope;
            for prof in [rail_profile(&v), flange_profile(&v)] {
                let m = sweep(&prof, -FAN, FAN, 110, 1, 2);
                check_mesh(&m);
                for p in &m.verts {
                    let (x, y) = (p[0], p[1] + v.piv);
                    // The rail runs off the bottom (that is the fade); it never leaves the sides
                    // or the top.
                    assert!(x > ex && x < ex + ew && y > ey, "{} {x} {y}", v.tag);
                }
                assert!(m.verts.iter().any(|p| p[1] + v.piv < ey + eh));
            }
        }
    }

    #[test]
    fn the_sweep_keeps_the_profile_radii() {
        let p = rail_profile(&COCKPIT);
        let m = sweep(&p, -10.0, 10.0, 8, 1, 2);
        for v in &m.verts {
            let r = v[0].hypot(v[1]);
            assert!((856.0 - 1e-2..=878.0 + 1e-2).contains(&r), "{r}");
        }
        // Every profile band is a quad per station, plus the underside, plus two end faces.
        let bands = p.points.len() - 1;
        assert_eq!(m.faces.len(), 8 * (bands + 1) + 2);
    }

    #[test]
    fn the_batons_match_the_board() {
        let b = baton(790.0, 822.0, 14.0, 1.6);
        check_mesh(&b);
        let xs: Vec<f32> = b.verts.iter().map(|v| v[0]).collect();
        let w = xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
        assert!((w - 14.0).abs() < 1e-4);
        let top = b.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        assert!((top - 2.6).abs() < 1e-4);
        // The double baton's two bars sit 9 px wide with a 7 px gap either side of 12 o'clock.
        let [bw, gap] = COCKPIT.double;
        assert!((0.5 * (bw + gap) - 8.0).abs() < 1e-4);
    }

    #[test]
    fn the_hand_tapers_to_a_point_at_its_tip() {
        let h = lance(380.0, 842.0, 5.0, 11.0, 1.6);
        check_mesh(&h);
        let tip = h.verts.iter().map(|v| -v[1]).fold(f32::MIN, f32::max);
        assert!((tip - 842.0).abs() < 1e-3);
        let wide = h.verts.iter().map(|v| v[0].abs()).fold(f32::MIN, f32::max);
        assert!((wide - 11.0).abs() < 1e-4);
        let l = lume_insert(842.0, 1.6);
        check_mesh(&l);
        // The lume sits on the blade with a rose-gold border of at least 3.5 px at its widest.
        assert!(l.verts.iter().all(|v| v[0].abs() <= 11.0 - 3.5 && -v[1] < 842.0));
    }

    #[test]
    fn the_sprites_hold_their_parts() {
        for v in [COCKPIT, HOOD] {
            for sp in sprites(&v) {
                assert!(!sp.parts.is_empty(), "{}", sp.file);
                let f = sp.frame;
                assert!(f.w > 0.0 && f.h > 0.0, "{}", sp.file);
            }
        }
        assert_eq!(sprites(&COCKPIT).len(), 4 + 5);
        assert_eq!(sprites(&HOOD).len(), 4);
        // The hand's frame reaches past its tip and down to the envelope's bottom.
        let h = &sprites(&COCKPIT)[0];
        assert!(h.frame.y < -COCKPIT.tip && h.frame.y + h.frame.h > -COCKPIT.root);
    }

    #[test]
    fn the_lens_setting_runs_all_round_the_sector() {
        let [l0, l1, lh] = COCKPIT.lens;
        let side = turned(side_bar(l0 - 3.5, l1 + 3.5, 7.0, 3.0), lh);
        check_mesh(&side);
        for p in &side.verts {
            let a = p[0].atan2(-p[1]).to_degrees();
            let r = p[0].hypot(p[1]);
            // Within half the band's width of the side's line, along the whole radial span.
            assert!((r * (a - lh).to_radians().sin()).abs() <= 3.5 + 1e-3);
            assert!(r > l0 - 4.0 && r < l1 + 4.0);
        }
    }

    #[test]
    fn the_clamp_fits_its_frame_open_and_closed() {
        for gap in [mech::JAW_GAP, 0.0] {
            for p in clamp_parts(gap) {
                if let crate::hero::part::Shape::Extrude { outline, .. } = &p.shape {
                    let (x0, y0, x1, y1) = outline.bounds();
                    assert!(
                        x0 > -292.0 && x1 < 320.0 && y0 > -506.0 && y1 < -394.0,
                        "{} {x0} {y0} {x1} {y1}",
                        p.name
                    );
                }
            }
        }
    }

    #[test]
    fn the_scenes_are_complete() {
        assert!(plate_scene(&COCKPIT).parts.len() == 9);
        assert!(plate_scene(&HOOD).parts.len() == 8);
    }
}
