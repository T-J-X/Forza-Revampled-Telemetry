//! BugattiTourbillon's bespoke assets (`assets/clusters/bugatti_tourbillon/`, ledger
//! `assets/clusters/bugatti_tourbillon/ASSETS.md`), set `bugatti_tourbillon`, drawn from board v2.4
//! (the plate) and v2.5 (the shift chatons; `D:\FH6\dashes\bugatti_tourbillon\boards\v2.5\NOTES.md`)
//! (`crates/fh6-clusters/src/clusters/bugatti_tourbillon/RESEARCH.md` §11.y to §11.zzz; renders
//! and generator in `D:\FH6\dashes\bugatti_tourbillon\boards\v2.4\`).
//!
//! - **Movement plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at
//!   1:1 over the whole envelope: the machined housing (one smooth union of the three dials, a
//!   polished anglage round its edge, dark brushed flats) with its four triangular openings; the
//!   stepped polished bezels of the three dials; the dial plates; the raised rev ring; the brushed
//!   titanium X bridge and its hub; the logo-zone recess; the gear/speed window; the left dial's
//!   three clous-de-Paris sub-dials in their rings; the right dial's titanium X and its four ruby
//!   bearing jewels in gold chatons. Rendered at the rest key and the two G-swing keys; the
//!   cluster blends them with lateral G.
//! - **Sprites (same studio, square ortho frames, pivot at the centre):** the 24-tooth wheel of the
//!   gear train (a toothed rim, crossed spokes, a ruby bearing in a gold chaton), the 10-leaf
//!   pinion, the rack, the hands (rev, speed, the three sub-dial hands, power and torque), and the
//!   shift rubies' gold chaton, smoked and lit (board v2.5b: seven in one row on the chapter ring's
//!   outer edge from the car's live shift rpm to its limiter, drawn smaller on a narrow band). The
//!   cluster turns them at run time, so none of them is baked into the plate.
//!
//! - **Sub-dial grain (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of frosted
//!   black dial paint, made neutral (luminance only) and read by the left dial's three sub-dial
//!   faces as their colour and fine relief. It replaces the procedural clous de Paris, whose
//!   pyramids read in one key and vanished in another (Lead · Design's stage-4 look,
//!   2026-12-15: "keep the face texture constant; the key should move only the light"): a grain
//!   in the albedo stays the same in every key.
//!
//! The plate's light balance (Lead · Design, stage 4, 2026-12-15): the body is taken down to a
//! p95 of about 0.08 linear and only the brightest mirror glints of the anglage, the bridges and
//! the hub (the sharp streaks) rise towards 0.34; everything else rolls off under 0.2, so the
//! glint p95 stays at or under 0.20 ([`balance_plate`]).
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

/// The ComfyUI sub-dial texture. The prompt names only the surface (a prompt that names a dial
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
/// Size of the sub-dial texture (master and the one Blender reads).
const GRAIN_SIZE: usize = 4096;
/// One repeat of the grain on the sub-dials (local px).
const GRAIN_TILE: f32 = 768.0;
/// One standard deviation of the neutral grain round its mid-grey mean (sRGB-encoded units).
const GRAIN_SPREAD: f32 = 0.08;
/// The window (texture px) over which the grain's mean and spread are evened out.
const GRAIN_WINDOW: usize = 48;
/// The faces' relief (the leather material's grain parameter).
const GRAIN_RELIEF: f32 = 2.0;
/// Version of the grain normalisation, part of the neutral grain's file name.
const GRAIN_NORMALISE: &[u8] = b"bugatti_tourbillon neutral sub grain v1";
/// The sub-dial albedo is this tint over the neutral grain (mean 0.214 linear): about 0.01,
/// frosted black.
const SUB_TINT: [f32; 3] = [0.045, 0.048, 0.055];
/// The plate's exposure before the highlight roll-off (linear scale): the body's p95 lands at
/// about 0.08 (Lead · Design, stage 4: 0.06 to 0.10).
const PLATE_EXPOSURE: f32 = 0.5;
/// Raw linear luminance from which a mirror glint becomes a streak (full at [`STREAK_TO`]).
const STREAK_FROM: f32 = 0.8;
/// See [`STREAK_FROM`].
const STREAK_TO: f32 = 1.0;
/// The body's highlight roll-off (knee, cap) and the streaks' (knee, cap), linear.
const BODY_CAP: (f32, f32) = (0.1, 0.2);
const STREAK_CAP: (f32, f32) = (0.2, 0.345);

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
    /// The window (gear and speed): top y, bottom y, top width, side inset, bottom sag.
    pub const WIN: [f32; 5] = [43.7, 127.7, 243.6, 18.0, 14.0];
    /// The logo zone's centre (0.30 R at 270°) and its outer and inner square sizes.
    pub const LOGO: [f32; 4] = [-63.0, -76.0, 56.0, 48.0];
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

/// The window's outline (the board's trapezoid with a sagging bottom), grown by `pad` px.
fn window(pad: f32) -> Outline {
    let [y0, y1, w, inset, sag] = g::WIN;
    let (hx, top, low) = (w * 0.5 + pad, y0 - pad, y1 - 30.0);
    let mut pts = vec![[-hx, top], [hx, top], [hx - inset, low]];
    // The quadratic bottom from (hx - inset, low) through the control (0, y1 + sag).
    let (p0, c, p2) = ([hx - inset, low], [0.0, y1 + sag + pad], [-(hx - inset), low]);
    for k in 1..24 {
        let t = k as f32 / 24.0;
        let u = 1.0 - t;
        pts.push([
            u * u * p0[0] + 2.0 * u * t * c[0] + t * t * p2[0],
            u * u * p0[1] + 2.0 * u * t * c[1] + t * t * p2[1],
        ]);
    }
    pts.push([-(hx - inset), low]);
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

    /// The housing's flats: dark brushed metal (the board's static budget keeps them under 20%).
    pub fn housing() -> Mat {
        mat::brushed([0.104, 0.104, 0.116]).rough(0.42).named("housing_brushed")
    }
    /// The polished anglage round the housing and on every bezel's edge.
    pub fn anglage() -> Mat {
        mat::polished([0.112, 0.114, 0.12])
            .rough(0.24)
            .named("anglage_polished")
    }
    /// A bezel's dark turned top.
    pub fn bezel_top() -> Mat {
        mat::spun(metal::GUNMETAL).rough(0.32).named("bezel_top_spun")
    }
    /// A bezel's walls.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).named("wall")
    }
    /// A dial plate of linear colour `c`, finely turned.
    pub fn plate(c: [f32; 3], name: &str) -> Mat {
        mat::spun(c).rough(0.45).named(name)
    }
    /// Brushed titanium, darkened to the board's #5E646B.
    pub fn titanium() -> Mat {
        mat::brushed([0.24, 0.22, 0.20]).rough(0.3).named("titanium_brushed")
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
fn plate_scene(grain: &Path) -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("bugatti_plate_cockpit", fr);
    sc.samples = SAMPLES;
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
    // The four triangular openings: a polished chamfer round a black recess.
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
                grown(&t, 3.5),
                top - 1.0,
                2.4,
                1.6,
                m::anglage(),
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
    // Centre dial: plate, raised rev ring, the X bridge and hub, logo recess, window, bezel.
    let [cx, cy, r] = g::C;
    sc.add(Part::face(
        "centre_plate",
        [cx, cy],
        z,
        r,
        m::plate([0.013, 0.014, 0.018], "centre_plate"),
    ));
    sc.add(Part::ring(
        "rev_ring",
        [cx, cy],
        z,
        r * 0.48,
        r * 0.68,
        3.0,
        m::plate([0.025, 0.027, 0.032], "rev_ring"),
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        let len = r * 0.47;
        let arm = Outline::rrect(cx, cy - len * 0.5, r * 0.08, len + r * 0.08, r * 0.04, 6);
        sc.add(Part::extrude(
            &format!("x_bridge_{a:.0}"),
            rotated(arm, a, [cx, cy]),
            z + 1.0,
            3.0,
            1.2,
            m::titanium(),
        ));
    }
    sc.add(Part::dome(
        "hub",
        [cx, cy],
        z + 4.0,
        17.0,
        3.5,
        1.5,
        [mat::polished(metal::GUNMETAL).named("hub_cap"), m::anglage()],
    ));
    let [lx, ly, lo, li] = g::LOGO;
    sc.add(Part::extrude(
        "logo_rim",
        Outline::rrect(lx, ly, lo, lo, 4.0, 4),
        z,
        1.6,
        0.8,
        mat::polished(metal::GUNMETAL).named("logo_rim"),
    ));
    sc.add(Part::extrude(
        "logo_recess",
        Outline::rrect(lx, ly, li, li, 3.0, 4),
        z + 1.6,
        0.2,
        0.0,
        m::recess(),
    ));
    sc.add(Part::extrude(
        "window_rim",
        window(2.0),
        z + 3.2,
        1.6,
        0.8,
        mat::polished(metal::GUNMETAL).named("window_rim"),
    ));
    sc.add(Part::extrude("window", window(0.0), z + 4.8, 0.3, 0.0, m::recess()));
    dial_bezel(&mut sc, "centre_bezel", [cx, cy], top, r, 12.0);
    // Left dial: plate, three frosted sub-dials (the ComfyUI grain) in steel rings, bezel.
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
            mat::leather([0.01, 0.01, 0.011], GRAIN_RELIEF)
                .named("sub_frosted")
                .set("texture", grain.to_string_lossy().to_string())
                .set("tile_px", GRAIN_TILE)
                .set("tint", serde_json::json!(SUB_TINT))
                .set("sheen", 0.0)
                .rough(0.55),
        ));
        sc.add(Part::ring(
            &format!("sub{i}_ring"),
            *s,
            z,
            g::SUB_R,
            g::SUB_R + 4.0,
            2.0,
            mat::polished([0.11, 0.12, 0.13]).named("sub_ring"),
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
            rr * 0.04,
        );
    }
    sc.add(Part::dome(
        "right_hub",
        [rx, ry],
        z + 3.0,
        9.0,
        2.5,
        1.0,
        [mat::polished(metal::GUNMETAL).named("hub_cap"), m::anglage()],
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
    let steel = || mat::polished(metal::STEEL).named("hand_steel");
    let dark = || mat::polished(metal::BLACK_CHROME).named("hand_dark");
    let accent = mat::enamel([0.79, 0.45, 0.07]).named("hand_accent");
    // Board v2.5: a shift ruby (r 4.4 px) in a polished gold chaton (r 7 px) on a dark seat, smoked
    // (no glow) and lit: the largest size. The cluster places seven by the car's shift and limiter rpm
    // and scales them down on a narrow band (board v2.5b: chaton r = min(7, 0.48 x pitch)).
    let chaton = |colour: [f32; 3], emit: [f32; 3], glow: f32, collar: Mat| {
        vec![
            Part::ring("shift_chaton", [0.0, 0.0], 0.0, 4.0, 7.0, 1.8, collar),
            Part::face("shift_seat", [0.0, 0.0], 0.1, 4.0, m::recess()),
            Part::jewel(
                "shift_ruby",
                [0.0, 0.0],
                0.4,
                4.4,
                2.0,
                0.6,
                12,
                [
                    mat::jewel(colour, glow, 4.4)
                        .set("emit", serde_json::json!(emit))
                        .named("shift_ruby"),
                    m::chaton(),
                ],
            ),
        ]
    };
    vec![
        // Board v2.6: smoked (a dark stone, no glow), lit pink (the build-up and the shift) and
        // white-hot (the limiter's on phase: the core blows to white inside the ruby rim).
        Sprite {
            file: "shift_chaton_off",
            size: 22.0,
            what: "a shift ruby in its gold chaton, smoked (board v2.6)",
            parts: chaton(
                [0.05, 0.004, 0.008],
                [1.0, 1.0, 1.0],
                0.0,
                mat::brushed([0.22, 0.15, 0.07]).named("chaton_antique"),
            ),
        },
        Sprite {
            file: "shift_chaton_lit",
            size: 22.0,
            what: "a shift ruby in its gold chaton, lit pink (board v2.6)",
            parts: chaton([0.42, 0.012, 0.03], [1.0, 0.18, 0.36], 0.8, m::chaton()),
        },
        Sprite {
            file: "shift_chaton_hot",
            size: 22.0,
            what: "a shift ruby in its gold chaton, white-hot on the limiter (board v2.6)",
            parts: chaton([0.42, 0.012, 0.03], [1.0, 0.89, 0.92], 3.0, m::chaton()),
        },
        Sprite {
            file: "wheel24",
            size: 2.0 * (r + 6.0),
            what: "the gear train's 24-tooth wheel: toothed rim, crossed spokes, ruby bearing in a gold chaton",
            parts: wheel,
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
            what: "the rev hand (0.60 R, polished steel, accent tip from 0.40 R)",
            parts: hand(
                "hand_rpm",
                0.60 * cr,
                0.08 * cr,
                8.0,
                steel(),
                Some((0.40 * cr, accent.clone())),
                false,
            ),
        },
        Sprite {
            file: "hand_speed",
            size: 2.0 * (0.74 * cr + 6.0),
            what: "the speed hand (0.74 R, dark polished stem, lume beyond 0.62 R)",
            parts: hand(
                "hand_speed",
                0.74 * cr,
                0.12 * cr,
                7.0,
                dark(),
                Some((0.62 * cr, mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"))),
                false,
            ),
        },
        Sprite {
            file: "hand_sub",
            size: 2.0 * (0.8 * sub + 6.0),
            what: "a sub-dial hand (0.8 of the sub-dial radius, lume tip)",
            parts: hand(
                "hand_sub",
                0.8 * sub,
                0.12 * sub,
                3.5,
                steel(),
                Some((0.5 * sub, mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"))),
                false,
            ),
        },
        Sprite {
            file: "hand_power",
            size: 2.0 * (0.80 * rr + 6.0),
            what: "the power hand (0.80 of the right dial's radius)",
            parts: hand(
                "hand_power",
                0.80 * rr,
                0.10 * rr,
                5.0,
                steel(),
                Some((0.55 * rr, accent.clone())),
                false,
            ),
        },
        Sprite {
            file: "hand_torque",
            size: 2.0 * (0.50 * rr + 6.0),
            what: "the torque hand (0.50 of the right dial's radius)",
            parts: hand("hand_torque", 0.50 * rr, 0.08 * rr, 4.0, steel(), None, true),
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
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::load(path)?.to_channels(4);
        // Lead · Design's static-highlight rule (2026-12-15): a static part's peak stays under
        // 0.35 and its glint p95 at or under 0.20. The plate keeps a dark body with sparse sharp
        // streaks (stage 4); the smoked chaton is a static state too (asset check A10) and rolls
        // off under 0.195. The live parts (hands, train, lit chatons) move or change state, so
        // they keep their glints.
        if file == "plate_cockpit" {
            balance_plate(&mut im);
        } else if file == "shift_chaton_off" {
            img::cap_highlights(&mut im, 0.1, 0.195);
        }
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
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

/// The plate's light balance (straight alpha, sRGB-encoded): exposure [`PLATE_EXPOSURE`], then
/// every pixel rolls off under [`BODY_CAP`], except the brightest raw glints (from
/// [`STREAK_FROM`], fully at [`STREAK_TO`]), which roll off under [`STREAK_CAP`] instead. The hue
/// is kept (the linear RGB is scaled); alpha is untouched.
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
    for px in im.data.chunks_exact_mut(c) {
        let lin = [img::srgb_decode(px[0]), img::srgb_decode(px[1]), img::srgb_decode(px[2])];
        let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        if y <= 0.0 {
            continue;
        }
        let z = y * PLATE_EXPOSURE;
        let s = ((y - STREAK_FROM) / (STREAK_TO - STREAK_FROM)).clamp(0.0, 1.0);
        let s = s * s * (3.0 - 2.0 * s);
        let base = roll(z, BODY_CAP);
        let out = base + (roll(z, STREAK_CAP) - base) * s;
        let k = out / y;
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * k);
        }
    }
}

/// A neutral copy of the SDXL grain in `dir` ([`img::neutral_luma`]): luminance only, its mean
/// at mid grey and one standard deviation at [`GRAIN_SPREAD`], so the faces' brightness comes
/// from [`SUB_TINT`] and not from how dark SDXL drew the surface. Named by a fingerprint of the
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

/// Builds the sub-dial grain (ComfyUI), the movement plate and the sprites (Blender), and writes
/// the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("bugatti_tourbillon")?;
    let mut rows = Vec::new();
    // 1. ComfyUI: the sub-dial grain, made neutral so the faces' brightness is the material's.
    println!("  comfyui sub-dial grain ({GRAIN_SIZE} px, seed {})", SUB_GRAIN.seed);
    let sdxl = texture::make_texture(&ctx.paths, &SUB_GRAIN, GRAIN_SIZE, &scratch.join("textures"))?;
    let grain = neutral_grain(&sdxl, &scratch.join("textures"))?;
    rows.push(format!(
        "| (no runtime file: rendered into the plate's sub-dial faces) | seamless sub-dial texture | {s}x{s} | master | comfyui:bugatti_tourbillon::SUB_GRAIN (SDXL base 1.0 + refiner when installed, 1024², half-offset seam repaint, 4x-UltraSharp) seed={seed}, made neutral (`{neutral}`) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the colour and fine relief of the left dial's three sub-dial faces (one repeat per {GRAIN_TILE} px). Master `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\comfyui\\{name}.png` |",
        s = GRAIN_SIZE,
        seed = SUB_GRAIN.seed,
        neutral = grain.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        name = SUB_GRAIN.name,
    ));
    // 2. Blender: the plate and the sprites.
    let plate = plate_scene(&grain);
    println!("  blender movement plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep(
        ctx,
        &plate,
        &out,
        "plate_cockpit",
        "the cockpit movement plate: housing with anglage and four openings, three stepped bezels, dial plates, rev ring, titanium X bridges, ruby bearings, logo recess, window, frosted sub-dials (ComfyUI grain); dark body with sparse streaks",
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
        assert!(Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area() > 0.0);
    }

    #[test]
    fn the_scene_and_sprites_are_complete() {
        let sc = plate_scene(Path::new("grain.png"));
        assert!(sc.parts.len() > 40, "{}", sc.parts.len());
        let sp = sprites();
        assert_eq!(sp.len(), 11);
        assert!(sp.iter().all(|s| !s.parts.is_empty() && s.size > 20.0));
        let rim = toothed_rim(15.0, 18.0, 22.0, 24, 2.0);
        assert_eq!(rim.verts.len(), 4 * 24 * 7);
        assert_eq!(rim.faces.len(), 4 * 24 * 7);
    }
}
