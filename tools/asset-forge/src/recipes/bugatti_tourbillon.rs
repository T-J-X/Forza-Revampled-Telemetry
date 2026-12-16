//! BugattiTourbillon's bespoke assets (`assets/clusters/bugatti_tourbillon/`, ledger
//! `assets/clusters/bugatti_tourbillon/ASSETS.md`), set `bugatti_tourbillon`, drawn from board v2.9
//! (the realism rework TJX asked for on 2026-12-16; `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9\`)
//! over the layout of board v2.4 (`crates/fh6-clusters/src/clusters/bugatti_tourbillon/RESEARCH.md`
//! §11.y to §11.zzz).
//!
//! - **Movement plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at
//!   1:1 over the whole envelope: the machined housing (one smooth union of the three dials, a
//!   polished anglage round its edge, bright brushed aluminium flats, as the real car's) with its
//!   four chamfered triangular openings; the stepped polished bezels of the three dials; the black
//!   speed ring, the brushed grey rev ring and the polished inner ring round the movement; the
//!   polished X bridge and its square hub plate with a turned centre; the fourth ruby at 9 o'clock
//!   in its setting, beside the logo zone (board v2.8, reference 04); the D-shaped window lens; the
//!   left dial's three plain black sub-dials sunk in polished bezels; the right dial's titanium X
//!   and its four ruby bearing jewels in gold chatons. Rendered at the rest key and the two G-swing
//!   keys; the cluster blends them with lateral G.
//! - **Sprites (same studio, square ortho frames, pivot at the centre):** the 24-tooth wheel of the
//!   gear train (a toothed rim, crossed spokes, a ruby bearing in a gold chaton), the 40-tooth
//!   centre wheel, the right dial's 18-tooth wheel, the hands' turned hub cap, the 10-leaf pinion,
//!   the rack and the hands (rev, speed, the three sub-dial hands, power and torque). The cluster
//!   turns them at run time, so none of them is baked into the plate. The rev instrument is the
//!   real dial's red zone, which the kit draws (board v2.9: no shift rubies).
//!
//! - **Sub-dial frost (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of frosted
//!   black dial paint, made neutral (luminance only, evened over 16 texture px so no blotch
//!   survives) and laid as an even fine frost on the plain black faces of the left dial's three
//!   sub-dials: each face reads its own untiled window of the master ([`FROST_WINDOWS`], inside a
//!   quadrant, clear of the corners and the seam-repaint cross; Asset check, 2026-12-16) at
//!   [`FROST_SCALE`] master px per 4K px, so its grain is 1 to 2 px and no repeat shows.
//! - **The sub-dial faces are baked constant across the keys** (Lead · Design, stage 4,
//!   2026-12-15 and 2026-12-16: the faces' pattern read in one key and vanished in another;
//!   "bake ... so its pattern is constant across keys and only a gentle sheen moves"): the
//!   rest key's faces, with the frost, go into all three keys, and the swing keys add only a
//!   sheen across each face towards their light ([`bake_sub_faces`]).
//!
//! The plate's light balance (board v2.9, TJX 2026-12-16: the real car's bright aluminium wins
//! over the 0.20 static cap: "if you pause everything until this is finished ... then you will
//! render and do it"): the plate renders [`PLATE_STOPS`] down so the 16-bit master keeps the
//! mirror glints that Standard view would clip at 1.0; the brushed aluminium body is brought to
//! about 0.30 linear (Lead · Design, board v2.9 R0: the lit pixels' median at or under 0.30) and
//! rolls off under [`BODY_CAP`]'s cap, and only the brightest raw glints of the polished anglage,
//! the bridge bevels and the hub become streaks on a soft knee that tops out under 0.75 (fix 2:
//! "highlights through a knee to <= 0.75, never a flat fill") ([`balance_plate`]).
//!
//! Not here: the printed marks, numerals and the red sector (the kit draws them), the sapphire
//! crystal (the kit's `OpticalGlass`), the engraved TOURS MINUTE X1000 (the kit's
//! three-pass recess, board v2.5), the Côtes de Genève stripes and the housing's
//! true through-holes (library gaps, RESEARCH.md §11), and the hood view (no hood board yet).
//!
//! `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon`
//! (local card, under the local GPU lock). The cluster draws its procedural hardware when the
//! files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, BezelSpec, Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/bugatti_tourbillon";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// The ComfyUI sub-dial frost. The prompt names only the surface (a prompt that names a dial
/// makes SDXL draw whole gauges into the grain).
const SUB_GRAIN: Recipe = Recipe {
    name: "bugatti_tourbillon_sub_grain",
    prompt: "extreme macro photograph of frosted black anodised metal, fine uniform sandblasted \
             matte grain with tiny soft sparkle flecks, a completely flat surface filling the \
             whole frame, top-down, even soft diffuse light, seamless tileable texture, \
             physically based material scan",
    negative: "dial, gauge, instrument, clock, watch, speedometer, circle, ring, numerals, numbers, \
               letters, ticks, needle, chrome, metal rim, bezel, scratches, dust, fingerprints, \
               fabric, leather pores, carbon weave, glossy reflections, stripes, brushed lines",
    seed: 25_025,
};
/// Size of the sub-dial frost master.
const GRAIN_SIZE: usize = 4096;
/// One standard deviation of the neutral grain round its mid-grey mean (sRGB-encoded units).
const GRAIN_SPREAD: f32 = 0.08;
/// The window (texture px) over which the grain's mean and spread are evened out: 16 texture px
/// are 2 px at [`FROST_SCALE`], so no blotch of the SDXL macro survives (Asset check,
/// 2026-12-16: "no blotches over about 3 px").
const GRAIN_WINDOW: usize = 16;
/// Version of the grain normalisation, part of the neutral grain's file name.
const GRAIN_NORMALISE: &[u8] = b"bugatti_tourbillon neutral sub grain v2";
/// Master px per 4K px of the frost: a face (112 px) reads 896 master px.
const FROST_SCALE: f32 = 8.0;
/// The mean linear luminance of each sub-dial face (Asset check, 2026-12-16: "keep the mean at
/// about 0.03"): the three faces are the same dial on the real car, so each is brought to this
/// mean from the rest key, whatever the light did to it (the lower face rendered at 0.017).
const FACE_MEAN: f32 = 0.03;
/// The most the bake lifts a face towards [`FACE_MEAN`] (the plain faces render darker than the
/// old guilloché, about 0.006 at the rest key before the bake).
const FACE_GAIN_MAX: f32 = 4.0;
/// The speed hand's length as a share of the centre radius (board v2.8: reference 02 measured
/// with a protractor, the real tip reaches the speed scale).
const SPEED_HAND: f32 = 0.84;
/// The centre wheel's pitch radius: its tips at the cluster's `CENTRE_WHEEL_R` (0.30 R less a
/// wheel's pitch radius less 1 px).
const CENTRE_PITCH_R: f32 = 0.30 * g::C[2] - g::WHEEL[0] - 1.0 - 2.5;
/// The right dial's four wheels under its rubies (board v2.8): pitch radius and the ruby's.
const RIGHT_WHEEL_R: f32 = 0.085 * g::RT[2];
const RIGHT_JEWEL_R: f32 = 0.04 * g::RT[2];
/// Each master px of the frost is held within this many standard deviations of the neutral
/// mean before the 8:1 average.
const FROST_CLAMP: f32 = 2.0;
/// Where each sub-dial's window is centred in the master (fractions of its size): the middles of
/// three quadrants, so every window stays clear of the corners (SDXL's grid objects) and of the
/// seam-repaint cross at the half, and no two faces share a pixel.
const FROST_WINDOWS: [[f32; 2]; 3] = [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75]];
/// The frost's swing in luminance per standard deviation of the neutral grain.
const FROST: f32 = 0.22;
/// The sheen a swing key adds across a sub-dial face (luminance swing at the rim, per unit of
/// the key's move).
const SHEEN: f32 = 0.18;
/// The baked face's radius (local px): inside the sub-dial ring's inner edge.
const FACE_R: f32 = g::SUB_R - 1.0;
/// The plate renders this many stops down (Blender view exposure), so the 16-bit master keeps
/// the glints above 1.0 that Standard view would clip; [`balance_plate`] scales them back.
const PLATE_STOPS: f32 = -3.0;
/// The plate's exposure before the highlight roll-off (linear scale, on the light as it would
/// be at 0 stops): the brushed aluminium body lands at about 0.30 (board v2.9 R0).
const PLATE_EXPOSURE: f32 = 0.38;
/// Raw linear luminance (at 0 stops) from which a mirror glint becomes a streak (fully at
/// [`STREAK_TO`]).
const STREAK_FROM: f32 = 1.6;
/// See [`STREAK_FROM`].
const STREAK_TO: f32 = 3.2;
/// The body's highlight roll-off (knee, cap), linear.
const BODY_CAP: (f32, f32) = (0.45, 0.7);
/// The streaks' soft knee (knee, ceiling, scale), linear: identity to the knee, then
/// `knee + (ceiling - knee) x / (x + scale)`, so a polished edge rises towards 0.75 without a
/// hard clip ("knee, not clamp", Lead · Design 2026-12-16; board v2.9 R0 fix 2).
const STREAK_KNEE: (f32, f32, f32) = (0.55, 0.75, 0.5);

/// The board's layout in local 4K px round the cockpit anchor (1920, 1835), y down. Board v2.4
/// (the layout of v2.3) builds it from a 1000 px design width `W` with its top at 1539: the centre dial at
/// `(1920, 1539 + 0.22 W)`, radius `0.21 W`; the side dials `0.35 W` out and `0.14 W` lower.
mod g {
    /// Centre dial: centre and radius.
    pub const C: [f32; 3] = [0.0, -76.0, 210.0];
    /// Left dial (TYRE °C, BOOST, CARBURANT): centre and radius.
    pub const L: [f32; 3] = [-350.0, 64.0, 140.0];
    /// Right dial (power and torque): centre and radius.
    pub const RT: [f32; 3] = [350.0, 64.0, 135.0];
    /// The housing hull: the three dials' outer circles (dial radius + 30, + 22, + 22) and four
    /// filler circles that give the board's waist curves, blended with `HULL_K`.
    pub const HULL: [(f32, f32, f32); 7] = [
        (0.0, -76.0, 240.0),
        (-350.0, 64.0, 162.0),
        (350.0, 64.0, 157.0),
        (-210.0, -150.0, 120.0),
        (210.0, -150.0, 120.0),
        (-150.0, 100.0, 100.0),
        (150.0, 100.0, 100.0),
    ];
    /// See [`HULL`].
    pub const HULL_K: f32 = 60.0;
    /// The four triangular openings (left pair; the right pair mirrors them).
    pub const TRI: [[[f32; 2]; 3]; 2] = [
        [[-240.0, -206.2], [-318.0, -113.8], [-236.0, -80.2]],
        [[-200.0, 138.0], [-126.0, 62.6], [-88.2, 150.0]],
    ];
    /// The window (gear and speed), the real car's D-shaped lens (board v2.9, reference 02): the
    /// straight top's y, its half width, the round bottom's radius and the top corners' radius.
    pub const WIN: [f32; 4] = [43.7, 121.8, 139.65, 10.0];
    /// The fourth ruby at 9 o'clock, as a share of the centre radius (board v2.8, reference 04);
    /// the logo zone sits beside it, between the ruby and the hub plate.
    pub const JEWEL9_R: f32 = 0.42;
    /// Sub-dial radius and centres (left dial).
    pub const SUB_R: f32 = 57.0;
    /// See [`SUB_R`].
    pub const SUBS: [[f32; 2]; 3] = [[-406.0, 16.4], [-291.2, 22.0], [-343.0, 131.2]];
    /// Gear-train wheel radius (0.095 R) and teeth; its centres sit at 0.30 R, 0°, 90° and 180°.
    pub const WHEEL: [f32; 2] = [19.95, 24.0];
}

/// A point at `r` px and `deg` degrees clockwise from 12 o'clock round `(cx, cy)` (the board's `P`).
fn polar(cx: f32, cy: f32, r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [cx + r * a.sin(), cy - r * a.cos()]
}

/// `points` as an outline in the library's winding (positive area, as `Outline::rrect`).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// `o` rotated `deg` degrees clockwise on screen round `about`.
fn rotated(o: Outline, deg: f32, about: [f32; 2]) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let points = o
        .points
        .iter()
        .map(|p| {
            let (x, y) = (p[0] - about[0], p[1] - about[1]);
            [about[0] + x * c - y * s, about[1] + x * s + y * c]
        })
        .collect();
    outline(points)
}

/// A triangle grown by `pad` px away from its centroid.
fn grown(tri: &[[f32; 2]; 3], pad: f32) -> Outline {
    let cx = (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0;
    let cy = (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0;
    outline(
        tri.iter()
            .map(|p| {
                let (dx, dy) = (p[0] - cx, p[1] - cy);
                let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                [p[0] + dx / l * pad, p[1] + dy / l * pad]
            })
            .collect(),
    )
}

/// The housing hull grown by `pad` px.
fn hull(pad: f32) -> Outline {
    let circles: Vec<(f32, f32, f32)> = g::HULL.iter().map(|&(x, y, r)| (x, y, r + pad)).collect();
    outline(Outline::circle_union(&circles, g::HULL_K, (0.0, -40.0), 900).points)
}

/// The window's outline (board v2.9: the real D-shaped lens, a straight top with rounded corners
/// over a round bottom), grown by `pad` px.
fn window(pad: f32) -> Outline {
    let [top, half, round, corner] = g::WIN;
    let (top, half, round) = (top - pad, half + pad, round + pad);
    // The bottom arc meets each side `corner` px under the top, at x = +/-(half - 1).
    let (sx, sy) = (half - 1.0, top + corner);
    let cy = sy - (round * round - sx * sx).max(0.0).sqrt();
    let a0 = (sy - cy).atan2(sx);
    let a1 = core::f32::consts::PI - a0;
    let mut pts = vec![[-half + corner, top], [half - corner, top]];
    // The right corner: a quadratic from the top edge into the arc's start.
    for k in 1..6 {
        let t = k as f32 / 6.0;
        let u = 1.0 - t;
        pts.push([
            u * u * (half - corner) + 2.0 * u * t * half + t * t * sx,
            u * u * top + 2.0 * u * t * top + t * t * sy,
        ]);
    }
    for k in 0..=32 {
        let a = a0 + (a1 - a0) * k as f32 / 32.0;
        pts.push([round * a.cos(), cy + round * a.sin()]);
    }
    for k in 1..6 {
        let t = k as f32 / 6.0;
        let u = 1.0 - t;
        pts.push([
            u * u * -sx + 2.0 * u * t * -half + t * t * (-half + corner),
            u * u * sy + 2.0 * u * t * top + t * t * top,
        ]);
    }
    outline(pts)
}

/// A toothed rim (a watch wheel's teeth on an annulus from `r_in` to the root `r_root`, teeth up to
/// `r_tip`), `thick` px tall, centred on the origin. Slot 0.
fn toothed_rim(r_in: f32, r_root: f32, r_tip: f32, teeth: usize, thick: f32) -> Mesh {
    let h = 360.0 / teeth as f32;
    // Per tooth: root, root, flank, tip, tip, flank (fractions of the pitch angle and radius).
    let prof: [(f32, f32); 6] = [
        (-0.5, 0.0),
        (-0.32, 0.0),
        (-0.2, 0.75),
        (-0.1, 1.0),
        (0.1, 1.0),
        (0.2, 0.75),
    ];
    let mut outer = Vec::new();
    for i in 0..teeth {
        for &(fa, fr) in &prof {
            let a = (i as f32 + fa) * h;
            outer.push(polar(0.0, 0.0, r_root + (r_tip - r_root) * fr, a));
        }
        outer.push(polar(0.0, 0.0, r_root, (i as f32 + 0.32) * h));
    }
    let n = outer.len();
    let inner: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let p = outer[k];
            let a = p[0].atan2(-p[1]).to_degrees();
            polar(0.0, 0.0, r_in, a)
        })
        .collect();
    // Vertices: outer top, inner top, outer bottom, inner bottom.
    let mut verts = Vec::with_capacity(4 * n);
    for (ring, z) in [(&outer, thick), (&inner, thick), (&outer, 0.0), (&inner, 0.0)] {
        verts.extend(ring.iter().map(|p| [p[0], p[1], z]));
    }
    let (ot, it, ob, ib) = (0, n as u32, 2 * n as u32, 3 * n as u32);
    let mut faces = Vec::with_capacity(4 * n);
    for k in 0..n as u32 {
        let k1 = (k + 1) % n as u32;
        faces.push(vec![ot + k, ot + k1, it + k1, it + k]);
        faces.push(vec![ob + k, ib + k, ib + k1, ob + k1]);
        faces.push(vec![ob + k, ob + k1, ot + k1, ot + k]);
        faces.push(vec![ib + k, it + k, it + k1, ib + k1]);
    }
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// The plate's materials.
mod m {
    use super::{mat, metal, Mat};

    /// The housing's flats: bright brushed aluminium, milled from billet as the real car's
    /// (board v2.9, reference 02; TJX 2026-12-16 lifted the 0.20 cap for this dash).
    pub fn housing() -> Mat {
        mat::brushed([0.58, 0.59, 0.61]).rough(0.34).named("housing_brushed")
    }
    /// The polished anglage round the housing, the openings and every bezel's edge.
    pub fn anglage() -> Mat {
        mat::polished(metal::ALUMINIUM).rough(0.1).named("anglage_polished")
    }
    /// A bezel's bright turned top.
    pub fn bezel_top() -> Mat {
        mat::spun([0.66, 0.67, 0.69]).rough(0.24).named("bezel_top_spun")
    }
    /// A bezel's walls.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).named("wall")
    }
    /// A dial plate of linear colour `c`, finely turned.
    pub fn plate(c: [f32; 3], name: &str) -> Mat {
        mat::spun(c).rough(0.45).named(name)
    }
    /// The centre X bridge's and hub plate's flat faces: dark polished steel that mirrors the dark
    /// cabin (board v2.9 R0 fix 3: faces at or under 0.12, so the white hands never merge with
    /// them); their bright bevels are an anglage underlay ([`bridge_bevel`]).
    pub fn bridge_steel() -> Mat {
        mat::polished([0.05, 0.05, 0.055]).rough(0.2).named("bridge_steel")
    }
    /// The bridges' bright bevels (reference 02).
    pub fn bridge_bevel() -> Mat {
        mat::polished(metal::ALUMINIUM).rough(0.12).named("bridge_bevel")
    }
    /// A screw head (the housing's fasteners).
    pub fn screw() -> Mat {
        mat::polished(metal::STEEL).rough(0.16).named("screw")
    }
    /// The hub's polished turned centre (reference 04).
    pub fn hub_turned() -> Mat {
        mat::spun(metal::STEEL).rough(0.2).named("hub_turned")
    }
    /// Dark brushed titanium (board v2.9a: #5A6067 to #1E2124 across the arm, so the power and
    /// torque hands never merge with it; reference 02 shows a dark X on the right dial).
    pub fn titanium() -> Mat {
        mat::brushed([0.10, 0.095, 0.09]).rough(0.3).named("titanium_brushed")
    }
    /// The ruby of a bearing jewel (the pre-build kit's ruby).
    pub fn ruby() -> Mat {
        mat::jewel([0.42, 0.012, 0.03], 0.0, 6.0).named("jewel_ruby")
    }
    /// A gold chaton.
    pub fn chaton() -> Mat {
        mat::polished(metal::GOLD).named("chaton_gold")
    }
    /// Recess black.
    pub fn recess() -> Mat {
        // Shading-free black: a glossy coat mirrors the studio softbox and reads mid-grey.
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// The gear train's steel (circular graining).
    pub fn train() -> Mat {
        mat::spun(metal::STEEL).rough(0.28).named("train_steel")
    }
}

/// A ruby bearing jewel of radius `r` in a gold chaton at `at`, standing on `z`.
fn bearing(sc: &mut Scene, name: &str, at: [f32; 2], z: f32, r: f32) {
    sc.add(Part::ring(
        &format!("{name}_chaton"),
        at,
        z,
        r * 0.9,
        r * 1.35,
        1.6,
        m::chaton(),
    ));
    sc.add(Part::jewel(
        &format!("{name}_ruby"),
        at,
        z,
        r,
        r * 0.45,
        0.8,
        8,
        [m::ruby(), m::chaton()],
    ));
}

/// A stepped polished bezel round an opening of `r_in` px, `w` px wide, standing on `z`.
fn dial_bezel(sc: &mut Scene, name: &str, at: [f32; 2], z: f32, r_in: f32, w: f32) {
    let spec = BezelSpec {
        r_in,
        r_out: r_in + w,
        height: w * 0.55,
        drop: 3.0,
        chamfer_in: w * 0.25,
        chamfer_out: w * 0.22,
        fillet: 0.8,
        step: w * 0.15,
    };
    sc.add(Part::bezel(
        name,
        at,
        z,
        spec,
        [m::anglage(), m::bezel_top(), m::wall(), m::anglage()],
    ));
}

/// The cockpit movement plate.
fn plate_scene() -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("bugatti_plate_cockpit", fr);
    sc.samples = SAMPLES;
    sc.rig.exposure = PLATE_STOPS;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    // Housing: a polished anglage band under dark brushed flats.
    let top = 14.0;
    sc.add(Part::extrude(
        "housing_anglage",
        hull(3.0),
        -6.0,
        top + 5.0,
        4.0,
        m::anglage(),
    ));
    sc.add(Part::extrude("housing", hull(0.0), -4.0, top + 4.0, 3.0, m::housing()));
    // The housing's fasteners (board v2.9 R0 fix 4): four slotted screw heads on the flats between
    // the dials, clear of the bezels and the openings.
    for (i, at) in [[-255.0_f32, -70.0], [255.0, -70.0], [-150.0, 185.0], [150.0, 185.0]]
        .iter()
        .enumerate()
    {
        sc.add(Part::dome(
            &format!("screw{i}"),
            *at,
            top + 4.0,
            4.0,
            1.4,
            0.6,
            [m::screw(), m::anglage()],
        ));
        let slot = Outline::rrect(at[0], at[1], 6.4, 1.1, 0.4, 2);
        sc.add(Part::extrude(
            &format!("screw{i}_slot"),
            rotated(slot, 35.0 + 50.0 * i as f32, *at),
            top + 5.5,
            0.3,
            0.0,
            m::recess(),
        ));
    }
    // The four triangular openings: a polished chamfer, a dark machined step, then black depth.
    for tri in g::TRI {
        for sx in [1.0_f32, -1.0] {
            let t: [[f32; 2]; 3] = core::array::from_fn(|i| [tri[i][0] * sx, tri[i][1]]);
            let tag = format!(
                "{}{}",
                if sx < 0.0 { "r" } else { "l" },
                if tri[0][1] < 0.0 { "u" } else { "d" }
            );
            sc.add(Part::extrude(
                &format!("opening_{tag}_chamfer"),
                grown(&t, 6.0),
                top - 1.0,
                2.4,
                2.4,
                m::anglage(),
            ));
            sc.add(Part::extrude(
                &format!("opening_{tag}_wall"),
                grown(&t, 2.5),
                top - 0.4,
                2.0,
                0.6,
                mat::brushed([0.05, 0.05, 0.055]).rough(0.3).named("opening_wall"),
            ));
            sc.add(Part::extrude(
                &format!("opening_{tag}"),
                outline(t.to_vec()),
                top,
                1.6,
                0.0,
                m::recess(),
            ));
        }
    }
    let z = top + 0.5;
    // Centre dial: plate, raised rev ring, the X bridge and hub plate, the 9 o'clock jewel, window, bezel.
    let [cx, cy, r] = g::C;
    sc.add(Part::face(
        "centre_plate",
        [cx, cy],
        z,
        r,
        // Board v2.9: the speed ring is black lacquer, as the real dial (a satin coat, so its
        // reflection stays soft under the numerals).
        mat::piano_black().set("coat_rough", 0.3).named("speed_lacquer"),
    ));
    sc.add(Part::ring(
        "rev_ring",
        [cx, cy],
        z,
        r * 0.48,
        r * 0.68,
        3.0,
        // Board v2.9: a brushed grey sunray rev ring (reference 02).
        mat::sunray([0.16, 0.17, 0.18]).named("rev_ring"),
    ));
    // Board v2.9: the polished inner ring round the movement (reference 02).
    sc.add(Part::ring(
        "inner_ring",
        [cx, cy],
        z,
        r * 0.475,
        r * 0.505,
        3.6,
        m::anglage(),
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        let len = r * 0.47;
        let arm = Outline::rrect(cx, cy - len * 0.5, r * 0.08, len + r * 0.08, r * 0.04, 6);
        let bevel = Outline::rrect(
            cx,
            cy - len * 0.5,
            r * 0.08 + 3.6,
            len + r * 0.08 + 3.6,
            r * 0.04 + 1.8,
            6,
        );
        sc.add(Part::extrude(
            &format!("x_bridge_{a:.0}_bevel"),
            rotated(bevel, a, [cx, cy]),
            z + 0.8,
            2.8,
            1.6,
            m::bridge_bevel(),
        ));
        sc.add(Part::extrude(
            &format!("x_bridge_{a:.0}"),
            rotated(arm, a, [cx, cy]),
            z + 1.0,
            3.0,
            1.2,
            m::bridge_steel(),
        ));
    }
    // Board v2.8 (reference 04): a square hub plate with a polished turned centre, and the fourth
    // ruby at 9 o'clock in its own setting (0.42 R), the logo zone beside it with no recess or rim.
    sc.add(Part::extrude(
        "hub_plate_bevel",
        Outline::rrect(cx, cy, 47.6, 47.6, 7.8, 4),
        z + 0.8,
        3.2,
        1.6,
        m::bridge_bevel(),
    ));
    sc.add(Part::extrude(
        "hub_plate",
        Outline::rrect(cx, cy, 44.0, 44.0, 6.0, 4),
        z + 1.0,
        3.4,
        1.0,
        m::bridge_steel(),
    ));
    sc.add(Part::dome(
        "hub",
        [cx, cy],
        z + 4.4,
        15.0,
        2.5,
        1.0,
        [m::hub_turned(), m::anglage()],
    ));
    let jewel9 = polar(cx, cy, r * g::JEWEL9_R, 270.0);
    sc.add(Part::ring(
        "jewel9_setting",
        jewel9,
        z + 0.6,
        r * 0.03,
        r * 0.045,
        1.6,
        m::bridge_steel(),
    ));
    bearing(&mut sc, "jewel9", jewel9, z + 1.2, 0.028 * r);
    sc.add(Part::extrude(
        "window_rim",
        window(2.0),
        z + 3.2,
        1.6,
        0.8,
        mat::polished(metal::ALUMINIUM).rough(0.12).named("window_rim"),
    ));
    // Board v2.9: a glossy black glass lens with a soft reflection (reference 02).
    sc.add(Part::extrude(
        "window",
        window(0.0),
        z + 4.8,
        0.3,
        0.0,
        mat::piano_black().set("coat_rough", 0.15).named("window_lens"),
    ));
    dial_bezel(&mut sc, "centre_bezel", [cx, cy], top, r, 12.0);
    // Left dial: plate, three plain black sub-dials in satin steel rings, bezel (board v2.8,
    // references 02 and 07: the real faces are plain; they are baked constant across the keys
    // afterwards, with the ComfyUI frost: `bake_sub_faces`).
    let [lx, ly, lr] = g::L;
    sc.add(Part::face(
        "left_plate",
        [lx, ly],
        z,
        lr,
        m::plate([0.0044, 0.005, 0.0065], "left_plate"),
    ));
    for (i, s) in g::SUBS.iter().enumerate() {
        sc.add(Part::face(
            &format!("sub{i}_face"),
            *s,
            z + 0.3,
            g::SUB_R,
            // Plain frosted black paint (a dielectric, no spun grain), as the real faces.
            mat::matte([0.03, 0.031, 0.035]).rough(0.6).named("sub_face"),
        ));
        sc.add(Part::ring(
            &format!("sub{i}_ring"),
            *s,
            z,
            g::SUB_R,
            g::SUB_R + 6.0,
            2.6,
            // Board v2.9: each sub-dial sunk in a polished bezel (reference 02); satin enough that
            // the key's highlight runs round it as one soft arc (Lead · Design, 2026-12-16).
            mat::polished(metal::ALUMINIUM).rough(0.2).named("sub_ring"),
        ));
        sc.add(Part::dome(
            &format!("sub{i}_pin"),
            *s,
            z + 0.8,
            4.5,
            1.6,
            0.8,
            [m::anglage(), m::anglage()],
        ));
    }
    dial_bezel(&mut sc, "left_bezel", [lx, ly], top, lr, 9.0);
    // Right dial: plate, titanium X, four ruby bearings, bezel.
    let [rx, ry, rr] = g::RT;
    sc.add(Part::face(
        "right_plate",
        [rx, ry],
        z,
        rr,
        m::plate([0.0037, 0.0044, 0.0056], "right_plate"),
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        let len = rr * 0.42;
        let arm = Outline::rrect(rx, ry - len * 0.5, rr * 0.07, len + rr * 0.07, rr * 0.035, 6);
        sc.add(Part::extrude(
            &format!("right_x_{a:.0}"),
            rotated(arm, a, [rx, ry]),
            z + 0.6,
            2.4,
            1.0,
            m::titanium(),
        ));
    }
    for (i, a) in [0.0_f32, 90.0, 180.0, 270.0].iter().enumerate() {
        bearing(
            &mut sc,
            &format!("right_jewel{i}"),
            polar(rx, ry, rr * 0.28, *a),
            z + 0.6,
            RIGHT_JEWEL_R,
        );
    }
    sc.add(Part::dome(
        "right_hub",
        [rx, ry],
        z + 3.0,
        9.0,
        2.5,
        1.0,
        [mat::polished(metal::STEEL).named("hub_cap"), m::anglage()],
    ));
    dial_bezel(&mut sc, "right_bezel", [rx, ry], top, rr, 9.0);
    sc
}

/// One sprite: a square ortho frame of `size` px round the pivot at the origin.
struct Sprite {
    file: &'static str,
    size: f32,
    what: &'static str,
    parts: Vec<Part>,
}

/// A hand: a faceted blade from `-tail` to `len` px, `w` px wide, with an optional coloured tip
/// from `tip_from` px (slot 0 facets, 1 lume, 2 underside).
fn hand(name: &str, len: f32, tail: f32, w: f32, body: Mat, tip: Option<(f32, Mat)>, lume: bool) -> Vec<Part> {
    let ridge = (w * 0.3).max(0.8);
    let lume_w = if lume { w * 0.5 } else { 0.0 };
    let mut v = vec![Part::mesh(
        name,
        [0.0, 0.0],
        2.0,
        geom::blade(-tail, len, w * 0.5, 0.18, ridge, lume_w),
        vec![
            body.clone(),
            mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
            m::wall(),
        ],
    )];
    if let Some((from, tip_mat)) = tip {
        v.push(Part::mesh(
            &format!("{name}_tip"),
            [0.0, 0.0],
            2.0 + ridge * 0.6,
            geom::blade(from, len - 1.0, w * 0.36, 0.1, ridge * 0.5, 0.0),
            vec![tip_mat, mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"), m::wall()],
        ));
    }
    v.push(Part::dome(
        &format!("{name}_cap"),
        [0.0, 0.0],
        2.0 + ridge,
        (w * 0.9).max(3.0),
        1.5,
        0.6,
        [m::anglage(), m::anglage()],
    ));
    v
}

/// The sprites the cluster turns at run time.
fn sprites() -> Vec<Sprite> {
    let [r, teeth] = g::WHEEL;
    let mut wheel = vec![Part::mesh(
        "wheel_rim",
        [0.0, 0.0],
        0.0,
        toothed_rim(r - 4.5, r - 1.5, r + 2.5, teeth as usize, 2.0),
        vec![m::train()],
    )];
    for a in [45.0_f32, 135.0] {
        wheel.push(Part::extrude(
            &format!("wheel_spoke_{a:.0}"),
            rotated(Outline::rrect(0.0, 0.0, 2.6, 2.0 * (r - 4.0), 1.0, 2), a, [0.0, 0.0]),
            0.2,
            1.6,
            0.4,
            m::train(),
        ));
    }
    let mut wsc = Scene::new("tmp", Frame::square(0.0, 0.0, 8.0));
    bearing(&mut wsc, "wheel_jewel", [0.0, 0.0], 1.8, 0.028 * g::C[2]);
    wheel.extend(wsc.parts);
    // The centre wheel: 40 teeth, its tips 1 px inside the three wheels' pitch circles (the
    // cluster's CENTRE_WHEEL_R), four spokes; its arbor sits under the hub.
    let mut centre_wheel = vec![Part::mesh(
        "centre_wheel_rim",
        [0.0, 0.0],
        0.0,
        toothed_rim(
            CENTRE_PITCH_R - 4.5,
            CENTRE_PITCH_R - 1.5,
            CENTRE_PITCH_R + 2.5,
            40,
            2.0,
        ),
        vec![m::train()],
    )];
    for a in [0.0_f32, 90.0] {
        centre_wheel.push(Part::extrude(
            &format!("centre_wheel_spoke_{a:.0}"),
            rotated(
                Outline::rrect(0.0, 0.0, 3.2, 2.0 * (CENTRE_PITCH_R - 4.0), 1.2, 2),
                a,
                [0.0, 0.0],
            ),
            0.2,
            1.6,
            0.4,
            m::train(),
        ));
    }
    // The right dial's wheel: 18 teeth, two spokes, the plate's ruby in its gold chaton on top
    // (the sprite covers the baked jewel exactly, so the wheel turns under a still stone).
    let mut right_wheel = vec![Part::mesh(
        "right_wheel_rim",
        [0.0, 0.0],
        0.0,
        toothed_rim(RIGHT_WHEEL_R - 3.0, RIGHT_WHEEL_R - 1.2, RIGHT_WHEEL_R + 1.8, 18, 1.6),
        vec![m::train()],
    )];
    for a in [45.0_f32, 135.0] {
        right_wheel.push(Part::extrude(
            &format!("right_wheel_spoke_{a:.0}"),
            rotated(
                Outline::rrect(0.0, 0.0, 2.0, 2.0 * (RIGHT_WHEEL_R - 2.5), 0.8, 2),
                a,
                [0.0, 0.0],
            ),
            0.2,
            1.2,
            0.3,
            m::train(),
        ));
    }
    let mut rsc = Scene::new("tmp", Frame::square(0.0, 0.0, 8.0));
    bearing(&mut rsc, "right_wheel_jewel", [0.0, 0.0], 1.6, RIGHT_JEWEL_R);
    right_wheel.extend(rsc.parts);
    let pinion = vec![
        Part::mesh(
            "pinion",
            [0.0, 0.0],
            0.0,
            toothed_rim(2.0, 7.0, 12.0, 10, 2.4),
            vec![m::train()],
        ),
        Part::dome(
            "pinion_arbor",
            [0.0, 0.0],
            2.4,
            3.0,
            1.2,
            0.5,
            [m::anglage(), m::anglage()],
        ),
    ];
    // The rack: a bar 58.8 px long (0.28 R) with teeth on its left side at the wheel's pitch.
    let (len, pitch, depth, bar) = (0.28 * g::C[2], std::f32::consts::TAU * r / teeth, 2.6, 5.0);
    let mut rack_pts = vec![[0.0, -len * 0.5], [bar, -len * 0.5], [bar, len * 0.5], [0.0, len * 0.5]];
    let n = (len / pitch) as usize;
    for k in (0..n).rev() {
        let y = -len * 0.5 + pitch * (k as f32 + 0.5);
        rack_pts.push([0.0, y + pitch * 0.3]);
        rack_pts.push([-depth, y + pitch * 0.15]);
        rack_pts.push([-depth, y - pitch * 0.15]);
        rack_pts.push([0.0, y - pitch * 0.3]);
    }
    let rack = vec![Part::extrude("rack", outline(rack_pts), 0.0, 2.0, 0.5, m::train())];
    let cr = g::C[2];
    let sub = g::SUB_R;
    let rr = g::RT[2];
    // The real hands are white batons (RESEARCH.md §11.2 item 2): white lacquer over the blade, as
    // PorscheAnalog's hands, so the body stays white in every light key (polished steel mirrored the
    // dark studio in the swing keys and left only the lume lit).
    let lacquer = || mat::enamel([0.86, 0.86, 0.84]).named("hand_lacquer");
    vec![
        // Board v2.9: no shift rubies (the real dial's red zone is the rev instrument; the kit
        // draws it), so no chaton sprites.
        Sprite {
            file: "wheel24",
            size: 2.0 * (r + 6.0),
            what: "the gear train's 24-tooth wheel: toothed rim, crossed spokes, ruby bearing in a gold chaton",
            parts: wheel,
        },
        Sprite {
            file: "wheel40",
            size: 2.0 * (CENTRE_PITCH_R + 6.0),
            what: "the 40-tooth centre wheel on the hub, meshing the three wheels (board v2.8: a sprite, not a printed ring)",
            parts: centre_wheel,
        },
        Sprite {
            file: "wheel18",
            size: 2.0 * (RIGHT_WHEEL_R + 6.0),
            what: "the right dial's 18-tooth wheel, one under each of its four rubies, its ruby in a gold chaton as the plate's (board v2.8)",
            parts: right_wheel,
        },
        Sprite {
            file: "hub_cap",
            size: 30.0,
            what: "the hands' polished turned hub cap (board v2.8, reference 04)",
            parts: vec![Part::dome(
                "hub_cap",
                [0.0, 0.0],
                0.0,
                11.0,
                2.2,
                0.8,
                [m::hub_turned(), m::anglage()],
            )],
        },
        Sprite {
            file: "pinion10",
            size: 32.0,
            what: "the 10-leaf pinion meshing the 12 o'clock wheel",
            parts: pinion,
        },
        Sprite {
            file: "rack",
            size: len + 12.0,
            what: "the rack beside the 3 o'clock wheel (teeth on its left)",
            parts: rack,
        },
        Sprite {
            file: "hand_rpm",
            size: 2.0 * (0.60 * cr + 6.0),
            what: "the rev hand (0.60 R, white lacquered baton with a lume insert, as the real car's)",
            parts: hand("hand_rpm", 0.60 * cr, 0.08 * cr, 8.0, lacquer(), None, true),
        },
        Sprite {
            file: "hand_speed",
            size: 2.0 * (SPEED_HAND * cr + 6.0),
            what: "the speed hand (0.84 R, to the speed scale as the real car's; white lacquered baton with a lume insert)",
            parts: hand("hand_speed", SPEED_HAND * cr, 0.12 * cr, 7.0, lacquer(), None, true),
        },
        Sprite {
            file: "hand_sub",
            size: 2.0 * (0.8 * sub + 6.0),
            what: "a sub-dial hand (0.8 of the sub-dial radius, white lacquer with a lume tip)",
            parts: hand(
                "hand_sub",
                0.8 * sub,
                0.12 * sub,
                3.5,
                lacquer(),
                Some((0.5 * sub, mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"))),
                false,
            ),
        },
        Sprite {
            file: "hand_power",
            size: 2.0 * (0.80 * rr + 6.0),
            what: "the power hand (0.80 of the right dial's radius, white lacquered baton with a lume insert)",
            parts: hand("hand_power", 0.80 * rr, 0.10 * rr, 5.0, lacquer(), None, true),
        },
        Sprite {
            file: "hand_torque",
            size: 2.0 * (0.50 * rr + 6.0),
            what: "the torque hand (0.50 of the right dial's radius, white lacquered baton with a lume insert)",
            parts: hand("hand_torque", 0.50 * rr, 0.08 * rr, 4.0, lacquer(), None, true),
        },
    ]
}

/// Copies the rest key and the swing keys of `out` into the repo as `<file>_k<i>.png`, with a
/// ledger row each.
fn keep(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    file: &str,
    what: &str,
    rows: &mut Vec<String>,
) -> Result<()> {
    let mut ims = Vec::with_capacity(out.beauty.len());
    for path in &out.beauty {
        let mut im = img::load(path)?.to_channels(4);
        // The plate has its own path (`keep_plate`).
        // Asset check 2026-12-16 (Check 4 nit): 2 to 23 % of the movement sprites' pixels clipped
        // at 255. Their steel now rolls off on a soft knee under white, so a polished flank keeps
        // its gradient when the kit lifts the train to board v2.9's bright steel.
        if matches!(
            file,
            "wheel24" | "wheel40" | "wheel18" | "pinion10" | "rack" | "hub_cap"
        ) {
            img::cap_highlights(&mut im, 0.7, 0.95);
        }
        ims.push(im);
    }
    save_keys(ctx, sc, &ims, file, what, rows)
}

/// The plate's keys: each balanced ([`balance_plate`]), then the sub-dial faces baked from the
/// rest key with the frost ([`bake_sub_faces`]).
fn keep_plate(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    frost: &Path,
    what: &str,
    rows: &mut Vec<String>,
) -> Result<()> {
    let mut ims = Vec::with_capacity(out.beauty.len());
    for path in &out.beauty {
        let mut im = img::load(path)?.to_channels(4);
        balance_plate(&mut im);
        ims.push(im);
    }
    let frost = img::load(frost)?;
    if let Some(rest) = ims.first().cloned() {
        let rest_az = crate::hero::rig::SWING[0];
        let azimuths: Vec<f32> = core::iter::once(rest_az).chain(sc.swing.iter().copied()).collect();
        for (i, im) in ims.iter_mut().enumerate() {
            let az = azimuths.get(i).copied().unwrap_or(rest_az);
            bake_sub_faces(im, &rest, &frost, az - rest_az, az)?;
        }
    }
    save_keys(ctx, sc, &ims, "plate_cockpit", what, rows)
}

/// Writes the keys `ims` of `file` and their ledger rows.
fn save_keys(ctx: &Ctx, sc: &Scene, ims: &[img::Img], file: &str, what: &str, rows: &mut Vec<String>) -> Result<()> {
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    for (i, im) in ims.iter().enumerate() {
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0),
        ));
    }
    Ok(())
}

/// The plate's light balance (straight alpha, sRGB-encoded, rendered [`PLATE_STOPS`] down):
/// back to the light at 0 stops, exposure [`PLATE_EXPOSURE`], then every pixel rolls off under
/// [`BODY_CAP`], except the brightest raw glints (from [`STREAK_FROM`], fully at
/// [`STREAK_TO`]), which take the soft [`STREAK_KNEE`] instead. The hue is kept (the linear RGB
/// is scaled); alpha is untouched.
fn balance_plate(im: &mut img::Img) {
    let c = im.c;
    if c < 3 {
        return;
    }
    let roll = |y: f32, (knee, cap): (f32, f32)| {
        if y <= knee {
            y
        } else {
            let span = cap - knee;
            knee + span * (1.0 - (-(y - knee) / span).exp())
        }
    };
    let (knee, ceil, scale) = STREAK_KNEE;
    let streak = |z: f32| {
        if z <= knee {
            z
        } else {
            let x = z - knee;
            knee + (ceil - knee) * x / (x + scale)
        }
    };
    let stops = 2f32.powf(-PLATE_STOPS);
    for px in im.data.chunks_exact_mut(c) {
        let lin = [
            img::srgb_decode(px[0]),
            img::srgb_decode(px[1]),
            img::srgb_decode(px[2]),
        ];
        let y_m = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        if y_m <= 0.0 {
            continue;
        }
        let y = y_m * stops;
        let z = y * PLATE_EXPOSURE;
        let s = ((y - STREAK_FROM) / (STREAK_TO - STREAK_FROM)).clamp(0.0, 1.0);
        let s = s * s * (3.0 - 2.0 * s);
        let base = roll(z, BODY_CAP);
        let out = base + (streak(z) - base) * s;
        let k = out / y_m;
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * k);
        }
    }
}

/// Bakes the left dial's three sub-dial faces of `im` from the rest key `rest`, so their finish
/// and frost are the same in every key: inside [`FACE_R`] (a 1 px feathered edge) each pixel is
/// the rest key's brought to [`FACE_MEAN`], times the frost (the face's own window of the neutral grain `frost`,
/// [`FROST_WINDOWS`] at [`FROST_SCALE`], [`FROST`] per standard deviation), times a sheen of [`SHEEN`] across the face towards
/// the key at screen azimuth `az` that has moved `moved` degrees from the rest key (none at
/// rest). The result rolls off under [`BODY_CAP`]: a face is static.
fn bake_sub_faces(im: &mut img::Img, rest: &img::Img, frost: &img::Img, moved: f32, az: f32) -> Result<()> {
    if im.c < 3 || rest.w != im.w || rest.h != im.h || frost.w == 0 || frost.h == 0 {
        return Err(crate::error::ForgeError::Check {
            asset: "bugatti_tourbillon plate_cockpit".into(),
            message: format!(
                "sub-dial bake: key {}x{}x{}, rest key {}x{}, frost {}x{}",
                im.w, im.h, im.c, rest.w, rest.h, frost.w, frost.h
            ),
        });
    }
    let [ex, ey, _, _] = frame::COCKPIT.envelope;
    let (a0, a1) = ((az - moved).to_radians(), az.to_radians());
    let dir = [a1.cos() - a0.cos(), a1.sin() - a0.sin()];
    let roll = |y: f32| {
        let (knee, cap) = BODY_CAP;
        if y <= knee {
            y
        } else {
            let span = cap - knee;
            knee + span * (1.0 - (-(y - knee) / span).exp())
        }
    };
    // One 4K px of frost: the mean of its FROST_SCALE x FROST_SCALE master px, each first held
    // within FROST_CLAMP standard deviations of the neutral mean, so a pale blob of the SDXL macro
    // that survived the evening cannot make a fleck (Asset check, 2026-12-16), and the 8:1 step
    // does not alias.
    let n = FROST_SCALE as usize;
    let (lo, hi) = (0.5 - FROST_CLAMP * GRAIN_SPREAD, 0.5 + FROST_CLAMP * GRAIN_SPREAD);
    let grain = |win: [f32; 2], dx: f32, dy: f32| {
        let u = win[0] * frost.w as f32 + (dx - 0.5) * FROST_SCALE;
        let v = win[1] * frost.h as f32 + (dy - 0.5) * FROST_SCALE;
        let (x0, y0) = (u.max(0.0) as usize, v.max(0.0) as usize);
        let mut sum = 0.0;
        for y in y0..y0 + n {
            for x in x0..x0 + n {
                sum += frost.get(x.min(frost.w - 1), y.min(frost.h - 1), 0).clamp(lo, hi);
            }
        }
        sum / (n * n) as f32
    };
    for (s, win) in g::SUBS.iter().zip(FROST_WINDOWS) {
        let (cx, cy) = (s[0] - ex, s[1] - ey);
        let x0 = (cx - FACE_R - 1.0).floor().max(0.0) as usize;
        let y0 = (cy - FACE_R - 1.0).floor().max(0.0) as usize;
        let x1 = ((cx + FACE_R + 1.0).ceil() as usize).min(im.w);
        let y1 = ((cy + FACE_R + 1.0).ceil() as usize).min(im.h);
        // The face's mean in the rest key, inside the feather, and the gain to FACE_MEAN.
        let (mut sum, mut count) = (0.0f32, 0u32);
        for py in y0..y1 {
            for px in x0..x1 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= (FACE_R - 1.0) * (FACE_R - 1.0) {
                    let lin = [0, 1, 2].map(|ch| img::srgb_decode(rest.get(px, py, ch)));
                    sum += 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
                    count += 1;
                }
            }
        }
        let mean = if count > 0 { sum / count as f32 } else { 0.0 };
        let gain = if mean > 1e-5 {
            (FACE_MEAN / mean).clamp(0.5, FACE_GAIN_MAX)
        } else {
            1.0
        };
        for py in y0..y1 {
            for px in x0..x1 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let cover = (FACE_R - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let lin = [0, 1, 2].map(|ch| img::srgb_decode(rest.get(px, py, ch)));
                let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
                let f = (1.0 + FROST * (grain(win, dx, dy) - 0.5) / GRAIN_SPREAD).clamp(0.3, 1.7);
                let sheen = 1.0 + SHEEN * (dx * dir[0] + dy * dir[1]) / FACE_R;
                let want = y * gain * f * sheen.max(0.0);
                let k = if y > 0.0 { roll(want) / y } else { 0.0 };
                for (ch, l) in lin.iter().enumerate() {
                    let old = img::srgb_decode(im.get(px, py, ch));
                    im.set(px, py, ch, img::srgb_encode(old + (l * k - old) * cover));
                }
            }
        }
    }
    Ok(())
}

/// A neutral copy of the SDXL grain in `dir` ([`img::neutral_luma`]): luminance only, its mean
/// at mid grey and one standard deviation at [`GRAIN_SPREAD`], so the frost only modulates the
/// faces and never sets how bright the faces are. Named by a fingerprint of the
/// source and of these settings, so the plate re-renders when either changes.
fn neutral_grain(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[
        &bytes,
        GRAIN_NORMALISE,
        &GRAIN_SPREAD.to_le_bytes(),
        &GRAIN_WINDOW.to_le_bytes(),
    ]);
    let out = dir.join(format!("bugatti_tourbillon_sub_grain_neutral_{}.png", &fp[..12]));
    if out.is_file() {
        return Ok(out);
    }
    let flat = img::neutral_luma(&img::load(src)?, GRAIN_WINDOW, GRAIN_SPREAD);
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
}

/// Builds the sub-dial frost (ComfyUI), the movement plate and the sprites (Blender), and writes
/// the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("bugatti_tourbillon")?;
    let mut rows = Vec::new();
    // 1. ComfyUI: the sub-dial frost, made neutral so it only modulates the faces.
    println!("  comfyui sub-dial frost ({GRAIN_SIZE} px, seed {})", SUB_GRAIN.seed);
    let sdxl = texture::make_texture(&ctx.paths, &SUB_GRAIN, GRAIN_SIZE, &scratch.join("textures"))?;
    let grain = neutral_grain(&sdxl, &scratch.join("textures"))?;
    rows.push(format!(
        "| (no runtime file: baked into the plate's sub-dial faces) | seamless sub-dial frost | {s}x{s} | master | comfyui:bugatti_tourbillon::SUB_GRAIN (SDXL base 1.0 + refiner when installed, 1024², half-offset seam repaint, 4x-UltraSharp) seed={seed}, made neutral over {GRAIN_WINDOW} px (`{neutral}`) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | an even fine frost on the plain black faces of the left dial's three sub-dials (each its own untiled window, centred at {FROST_WINDOWS:?} of the master, {FROST_SCALE} master px per 4K px, {FROST} per standard deviation), the same in every key. Master `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\comfyui\\{name}.png` |",
        s = GRAIN_SIZE,
        seed = SUB_GRAIN.seed,
        neutral = grain.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        name = SUB_GRAIN.name,
    ));
    // 2. Blender: the plate and the sprites.
    let plate = plate_scene();
    println!("  blender movement plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep_plate(
        ctx,
        &plate,
        &out,
        &grain,
        "the cockpit movement plate (board v2.9): bright brushed aluminium housing with polished anglage and four chamfered openings, three stepped bezels, a black speed ring, a brushed grey rev ring, a polished inner ring and a polished X bridge over the skeleton's black, a square hub plate with a turned centre, ruby bearings with the fourth at 9 o'clock, the D-shaped window lens, plain black sub-dials in polished bezels with a ComfyUI frost, baked constant across keys; bright satin body with soft-kneed polish streaks",
        &mut rows,
    )?;
    for sp in sprites() {
        let mut sc = Scene::new(&format!("bugatti_{}", sp.file), Frame::square(0.0, 0.0, sp.size));
        sc.samples = SAMPLES;
        sc.passes = Passes {
            beauty: true,
            swing: true,
            data: false,
            ao: false,
            rmh: false,
            emission: false,
        };
        for p in sp.parts {
            sc.add(p);
        }
        println!("  blender sprite {}", sp.file);
        let out = sc.render(&ctx.paths, &scratch.join(sp.file))?;
        keep(ctx, &sc, &out, sp.file, sp.what, &mut rows)?;
    }
    let mut md = String::from(
        "# BugattiTourbillon assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon` (recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`, from board v2.4). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, sprites, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(o: &Outline, p: [f32; 2]) -> bool {
        let mut c = false;
        let n = o.points.len();
        for i in 0..n {
            let (a, b) = (o.points[i], o.points[(i + n - 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                c = !c;
            }
        }
        c
    }

    #[test]
    fn the_openings_sit_inside_the_housing_and_it_inside_the_envelope() {
        let h = hull(0.0);
        for tri in g::TRI {
            for sx in [1.0_f32, -1.0] {
                for p in grown(&tri.map(|q| [q[0] * sx, q[1]]), 3.5).points {
                    assert!(inside(&h, p), "{p:?} outside the housing");
                }
            }
        }
        let (x0, y0, x1, y1) = hull(3.0).bounds();
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        assert!(
            x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
            "{x0} {y0} {x1} {y1}"
        );
    }

    #[test]
    fn outlines_wind_like_the_library() {
        assert!(hull(0.0).area() > 0.0);
        assert!(window(0.0).area() > 0.0);
        assert!(window(2.0).area() > window(0.0).area());
        assert!(Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area() > 0.0);
    }

    #[test]
    fn the_sub_faces_are_the_rest_keys_in_every_key() {
        let [_, _, ew, eh] = frame::COCKPIT.envelope;
        let (w, h) = (ew as usize, eh as usize);
        let flat = |v: f32| img::Img {
            w,
            h,
            c: 4,
            data: [v, v, v, 1.0].repeat(w * h),
        };
        let mut rest = flat(0.2);
        let mut swing = flat(0.6);
        let frost = img::Img {
            w: 4,
            h: 4,
            c: 4,
            data: [0.5, 0.5, 0.5, 1.0].repeat(16),
        };
        let [ex, ey, _, _] = frame::COCKPIT.envelope;
        // The lower face rendered darker in the rest key: every face still ends at FACE_MEAN.
        let low = g::SUBS[2];
        let (lx, ly) = ((low[0] - ex) as usize, (low[1] - ey) as usize);
        let r = g::SUB_R as usize;
        for y in ly - r..ly + r {
            for x in lx - r..lx + r {
                for ch in 0..3 {
                    rest.set(x, y, ch, 0.15);
                }
            }
        }
        bake_sub_faces(&mut swing, &rest, &frost, 0.0, -135.0).expect("same sizes");
        let s = g::SUBS[0];
        let (cx, cy) = ((s[0] - ex) as usize, (s[1] - ey) as usize);
        // The face's centre is the rest key's at FACE_MEAN; outside the face (on its outer side,
        // away from the neighbouring sub-dial) the swing key is untouched.
        assert!((img::srgb_decode(swing.get(cx, cy, 0)) - FACE_MEAN).abs() < 1e-4);
        assert!((img::srgb_decode(swing.get(lx, ly, 0)) - FACE_MEAN).abs() < 1e-4);
        assert!((swing.get(cx - g::SUB_R as usize - 3, cy, 0) - 0.6).abs() < 1e-6);
        // A swing key adds a sheen: one side of the face brighter than the other.
        let mut moved = flat(0.6);
        bake_sub_faces(&mut moved, &rest, &frost, 25.0, -110.0).expect("same sizes");
        let r = (FACE_R * 0.8) as usize;
        assert!((moved.get(cx + r, cy, 0) - moved.get(cx - r, cy, 0)).abs() > 1e-3);
    }

    #[test]
    fn the_balance_gives_bright_satin_and_polish_without_a_clip() {
        let px = |y_m: f32| {
            let v = img::srgb_encode(y_m);
            let mut im = img::Img {
                w: 1,
                h: 1,
                c: 4,
                data: vec![v, v, v, 1.0],
            };
            balance_plate(&mut im);
            img::srgb_decode(im.get(0, 0, 0))
        };
        // The body (0 stops: 0.8 -> 0.30 at exposure 0.38) and a body highlight under the cap.
        let stops = 2f32.powf(PLATE_STOPS);
        assert!((px(0.8 * stops) - 0.304).abs() < 0.01, "{}", px(0.8 * stops));
        assert!(px(1.3 * stops) < 0.7);
        // Streaks: rising but soft, never over 0.75 (board v2.9 R0 fix 2), a mid streak under the tips.
        let (a, b, c) = (px(3.0 * stops), px(6.0 * stops), px(1.0));
        assert!(a < b && b < c && c < 0.75, "{a} {b} {c}");
        assert!(a > 0.6);
    }

    #[test]
    fn the_scene_and_sprites_are_complete() {
        let sc = plate_scene();
        assert!(sc.parts.len() > 40, "{}", sc.parts.len());
        let sp = sprites();
        assert_eq!(sp.len(), 11);
        assert!(sp.iter().all(|s| !s.parts.is_empty() && s.size > 20.0));
        let rim = toothed_rim(15.0, 18.0, 22.0, 24, 2.0);
        assert_eq!(rim.verts.len(), 4 * 24 * 7);
        assert_eq!(rim.faces.len(), 4 * 24 * 7);
    }
}
