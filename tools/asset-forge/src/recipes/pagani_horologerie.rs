//! PaganiHorologerie's bespoke assets (`assets/clusters/pagani_horologerie/`, ledger
//! `assets/clusters/pagani_horologerie/ASSETS.md`), set `pagani_horologerie`, drawn from board v2
//! (`crates/fh6-clusters/src/clusters/pagani_horologerie/RESEARCH.md`, "Board v2 and its
//! departures"; renders and generator in `D:\FH6\dashes\pagani_horologerie\boards\v2\`).
//!
//! - **Binnacle plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at
//!   1:1 over the whole envelope: the crescent binnacle that wraps both dials and rises in a brow
//!   over the screen, its straight flutes at 30° (real ribs, one part each, clipped to the
//!   crescent) and its polished edge; the screen's black recess; the two shoulder slots; the oval logo plaque; the LIFTER button; and the two
//!   dials: a ribbed collar, a polished rim, a clous-de-Paris face, a turned cone, the engraved
//!   oval plaque and the 6 o'clock porthole's ring and well. Rendered at the rest key and the two
//!   G-swing keys; the cluster blends them with lateral G.
//! - **Sprites (same studio, square ortho frames, pivot at the centre):** the needle with its hub,
//!   the porthole's 30-tooth crown wheel, and the porthole bridge with its blued screws and
//!   sapphire jewel (drawn above the wheel). The cluster turns the needle and the wheel.
//!
//! Not here: the marks and numerals (the kit draws them), the TFT screen's content, the lamps'
//! light (the kit lights the lenses), and the hood view (no hood board yet). Every surface is
//! machined metal, glass or a jewel, so no ComfyUI texture is needed.
//!
//! `cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie`
//! (local card, under the local GPU lock). The cluster draws its procedural hardware when the
//! files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, BezelSpec, Mesh, Outline, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/pagani_horologerie";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// Board v2's layout in local 4K px round the cockpit anchor (1920, 1835), y down: dial diameter
/// `D` = 340, the dials at y 1852 and `1.35 D` either side, the screen `1.3 D` by `1.18 D` above.
mod g {
    /// Dial diameter.
    pub const D: f32 = 340.0;
    /// Dial radius.
    pub const R: f32 = D * 0.5;
    /// Dial centre y.
    pub const DY: f32 = 17.0;
    /// Dial centres x.
    pub const LX: f32 = -1.35 * D;
    /// See [`LX`].
    pub const RX: f32 = 1.35 * D;
    /// Screen: width, height, left, top.
    pub const SW: f32 = 1.3 * D;
    /// See [`SW`].
    pub const SH: f32 = 1.18 * D;
    /// See [`SW`].
    pub const SX: f32 = -SW * 0.5;
    /// See [`SW`].
    pub const SY: f32 = DY - R - 0.40 * D;
    /// The binnacle's top (brow), bottom and sides.
    pub const TOP: f32 = SY - 26.0;
    /// See [`TOP`].
    pub const BOT: f32 = DY + R + 0.14 * D;
    /// See [`TOP`].
    pub const XL: f32 = LX - R - 0.22 * D;
    /// Flute pitch and width (px) and their angle from vertical (degrees, leaning right).
    pub const FLUTE: [f32; 3] = [7.0, 3.4, 30.0];
    /// The porthole: centre below the dial centre and radius.
    pub const PORT: [f32; 2] = [0.33 * D, 0.15 * D];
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

/// An ellipse centred on `(cx, cy)`.
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, n: usize) -> Outline {
    outline(
        (0..n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / n as f32;
                [cx + rx * a.cos(), cy + ry * a.sin()]
            })
            .collect(),
    )
}

/// A cubic Bézier from `p0` to `p3`, sampled at `n` points after `p0`.
fn cubic(out: &mut Vec<[f32; 2]>, p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], n: usize) {
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        out.push([
            a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
            a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
        ]);
    }
}

/// The crescent binnacle (the board's path, mirrored exactly), grown by `pad` px along the
/// vertex normals.
fn binnacle(pad: f32) -> Outline {
    use g::*;
    let xr = -XL;
    let mut p = vec![[XL, DY]];
    cubic(
        &mut p,
        [XL, DY],
        [XL, DY - R - 40.0],
        [LX - 40.0, DY - R - 70.0],
        [SX - 40.0, DY - R - 40.0],
        40,
    );
    cubic(
        &mut p,
        [SX - 40.0, DY - R - 40.0],
        [SX - 30.0, TOP + 40.0],
        [SX, TOP],
        [0.0, TOP],
        30,
    );
    cubic(
        &mut p,
        [0.0, TOP],
        [SX + SW, TOP],
        [SX + SW + 30.0, TOP + 40.0],
        [SX + SW + 40.0, DY - R - 40.0],
        30,
    );
    cubic(
        &mut p,
        [SX + SW + 40.0, DY - R - 40.0],
        [RX + 40.0, DY - R - 70.0],
        [xr, DY - R - 40.0],
        [xr, DY],
        40,
    );
    cubic(&mut p, [xr, DY], [xr, BOT], [RX, BOT + 10.0], [RX - R * 0.6, BOT], 30);
    let mut line = Vec::new();
    for k in 1..=20 {
        let t = k as f32 / 20.0;
        line.push([(RX - R * 0.6) + (LX + R * 0.6 - (RX - R * 0.6)) * t, BOT]);
    }
    p.extend(line);
    cubic(&mut p, [LX + R * 0.6, BOT], [LX, BOT + 10.0], [XL, BOT], [XL, DY], 30);
    p.pop();
    let o = outline(p);
    if pad == 0.0 {
        return o;
    }
    // Grow along the averaged edge normals (outward for a positive-area outline in y-down).
    let n = o.points.len();
    let pts = (0..n)
        .map(|i| {
            let (a, b, c) = (o.points[(i + n - 1) % n], o.points[i], o.points[(i + 1) % n]);
            let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            // For the library's positive-area winding the outward normal is (dy, -dx).
            [b[0] + dy / l * pad, b[1] - dx / l * pad]
        })
        .collect();
    outline(pts)
}

/// The flutes: one straight rib per `FLUTE` pitch at 30° from vertical, clipped to the binnacle
/// shrunk by `inset` px. Returns each rib's centre, length.
fn flutes(inset: f32) -> Vec<([f32; 2], f32)> {
    let [pitch, _, lean] = g::FLUTE;
    let shape = binnacle(-inset);
    let (s, c) = lean.to_radians().sin_cos();
    let dir = [s, -c];
    let n = shape.points.len();
    let mut out = Vec::new();
    let y0 = g::BOT + 40.0;
    let mut k = 0;
    loop {
        let x0 = g::XL - 400.0 + pitch * k as f32;
        k += 1;
        if x0 > -g::XL + 40.0 {
            break;
        }
        // Intersections of the line p(t) = (x0, y0) + t dir with every edge.
        let mut ts = Vec::new();
        for i in 0..n {
            let (a, b) = (shape.points[i], shape.points[(i + 1) % n]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let den = dir[0] * e[1] - dir[1] * e[0];
            if den.abs() < 1e-9 {
                continue;
            }
            let w = [a[0] - x0, a[1] - y0];
            let t = (w[0] * e[1] - w[1] * e[0]) / den;
            let u = (w[0] * dir[1] - w[1] * dir[0]) / den;
            if (0.0..1.0).contains(&u) {
                ts.push(t);
            }
        }
        ts.sort_by(|a, b| a.total_cmp(b));
        for pair in ts.chunks_exact(2) {
            let len = pair[1] - pair[0];
            if len > 6.0 {
                let mid = 0.5 * (pair[0] + pair[1]);
                out.push(([x0 + dir[0] * mid, y0 + dir[1] * mid], len));
            }
        }
    }
    out
}

/// A toothed rim (teeth from `r_root` to `r_tip` on an annulus from `r_in`), `thick` px tall,
/// centred on the origin. Slot 0.
fn toothed_rim(r_in: f32, r_root: f32, r_tip: f32, teeth: usize, thick: f32) -> Mesh {
    let h = 360.0 / teeth as f32;
    let prof: [(f32, f32); 6] = [
        (-0.5, 0.0),
        (-0.25, 0.0),
        (-0.12, 1.0),
        (0.12, 1.0),
        (0.25, 0.0),
        (0.4, 0.0),
    ];
    let mut outer = Vec::new();
    for i in 0..teeth {
        for &(fa, fr) in &prof {
            outer.push(polar(0.0, 0.0, r_root + (r_tip - r_root) * fr, (i as f32 + fa) * h));
        }
    }
    let n = outer.len();
    let inner: Vec<[f32; 2]> = outer
        .iter()
        .map(|p| polar(0.0, 0.0, r_in, p[0].atan2(-p[1]).to_degrees()))
        .collect();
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

/// The materials.
mod m {
    use super::{mat, Mat};

    /// The binnacle's body: dark satin aluminium.
    pub fn body() -> Mat {
        mat::anodised([0.016, 0.017, 0.018]).rough(0.5).named("binnacle_satin")
    }
    /// The flutes' crowns: polished dark aluminium, so each rib catches a thin line of the key.
    pub fn flute() -> Mat {
        mat::polished([0.052, 0.054, 0.058]).rough(0.28).named("flute_polished")
    }
    /// Polished steel (edges, rims, chrome).
    pub fn chrome() -> Mat {
        mat::polished([0.095, 0.097, 0.102]).rough(0.27).named("chrome")
    }
    /// The collars' radial ribs.
    pub fn collar() -> Mat {
        mat::knurled([0.09, 0.092, 0.096], 10.2, true).named("collar_ribs")
    }
    /// Recess black.
    pub fn recess() -> Mat {
        // Shading-free black: a glossy coat mirrors the studio softbox and reads mid-grey.
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// Walls in shadow.
    pub fn wall() -> Mat {
        mat::matte([0.010, 0.010, 0.011]).named("wall")
    }
    /// The dial face: clous de Paris on near-black (the pre-build kit's pattern at 12 px).
    pub fn face() -> Mat {
        mat::guilloche([0.012, 0.012, 0.013], "clous", 12.0).named("dial_clous")
    }
    /// The turned cone.
    pub fn cone() -> Mat {
        mat::spun([0.05, 0.052, 0.056]).rough(0.3).named("cone_spun")
    }
    /// The movement's steel.
    pub fn train() -> Mat {
        mat::spun([0.16, 0.162, 0.17]).rough(0.34).named("train_steel")
    }
}

/// One dial's static hardware at `(cx, cy)`.
fn dial(sc: &mut Scene, tag: &str, cx: f32, cy: f32, z: f32) {
    let r = g::R;
    // Collar: radial ribs from R+13 to R+37 with a polished outer edge.
    sc.add(Part::ring(
        &format!("{tag}_collar"),
        [cx, cy],
        z,
        r + 12.0,
        r + 37.0,
        3.0,
        m::collar(),
    ));
    sc.add(Part::ring(
        &format!("{tag}_collar_edge"),
        [cx, cy],
        z,
        r + 36.0,
        r + 40.0,
        3.6,
        m::chrome(),
    ));
    // Rim: a polished raised lip round the face.
    let spec = BezelSpec {
        r_in: r,
        r_out: r + 11.0,
        height: 6.0,
        drop: 3.0,
        chamfer_in: 3.0,
        chamfer_out: 2.5,
        fillet: 0.8,
        step: 0.0,
    };
    sc.add(Part::bezel(
        &format!("{tag}_rim"),
        [cx, cy],
        z,
        spec,
        [
            m::chrome(),
            mat::spun([0.03, 0.031, 0.034]).named("rim_top"),
            m::wall(),
            m::chrome(),
        ],
    ));
    sc.add(Part::face(&format!("{tag}_face"), [cx, cy], z, r, m::face()));
    // Cone: turned, rising 9 px to the hub.
    let cone = Profile::new()
        .sharp(0.0, 9.0, 0)
        .round(0.33 * g::D * 0.4, 7.0, 0, 6.0)
        .sharp(0.33 * g::D, 0.8, 0)
        .sharp(0.33 * g::D, 0.0, 0)
        .build();
    sc.add(Part::lathe(
        &format!("{tag}_cone"),
        [cx, cy],
        z + 0.2,
        cone,
        vec![m::cone()],
    ));
    // The engraved oval plaque above the hub.
    let (py, rx, ry) = (cy - r * 0.25, r * 0.2, r * 0.06);
    sc.add(Part::extrude(
        &format!("{tag}_plaque_rim"),
        ellipse(cx, py, rx + 1.5, ry + 1.5, 48),
        z + 6.5,
        1.4,
        0.6,
        m::chrome(),
    ));
    sc.add(Part::extrude(
        &format!("{tag}_plaque"),
        ellipse(cx, py, rx, ry, 48),
        z + 7.9,
        0.3,
        0.0,
        mat::spun([0.04, 0.042, 0.046]).named("plaque"),
    ));
    // The porthole at 6 o'clock: polished ring and the dark well the crown wheel turns in.
    let [dy, pr] = g::PORT;
    let at = [cx, cy + dy];
    sc.add(Part::face(
        &format!("{tag}_port_well"),
        at,
        z + 0.3,
        pr + 2.0,
        m::recess(),
    ));
    sc.add(Part::ring(
        &format!("{tag}_port_ring"),
        at,
        z + 0.3,
        pr + 1.0,
        pr + 5.0,
        3.0,
        m::chrome(),
    ));
}

/// The cockpit binnacle plate.
fn plate_scene() -> Scene {
    use g::*;
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("pagani_plate_cockpit", fr);
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let top = 14.0;
    sc.add(Part::extrude(
        "binnacle_edge",
        binnacle(2.0),
        -6.0,
        top + 5.0,
        4.0,
        m::chrome(),
    ));
    sc.add(Part::extrude(
        "binnacle",
        binnacle(0.0),
        -4.0,
        top + 4.0,
        4.0,
        m::body(),
    ));
    let [_, w, lean] = FLUTE;
    for (i, (c, len)) in flutes(10.0).iter().enumerate() {
        let rib = Outline::rrect(c[0], c[1], w, *len, w * 0.5, 2);
        sc.add(Part::extrude(
            &format!("flute{i}"),
            rotated(rib, lean, *c),
            top,
            1.2,
            0.5,
            m::flute(),
        ));
    }
    // The screen's recess (the kit draws the TFT inside it).
    sc.add(Part::extrude(
        "screen_bezel",
        Outline::rrect(0.0, SY + SH * 0.5, SW + 14.0, SH + 14.0, 11.0, 6),
        top,
        1.8,
        0.8,
        mat::polished([0.12, 0.125, 0.13]).named("screen_bezel"),
    ));
    sc.add(Part::extrude(
        "screen",
        Outline::rrect(0.0, SY + SH * 0.5, SW + 12.0, SH + 12.0, 10.0, 6),
        top + 1.8,
        0.3,
        0.0,
        m::recess(),
    ));
    // The shoulder slots.
    for x in [SX - 24.0, SX + SW + 24.0] {
        sc.add(Part::extrude(
            &format!("slot_{}", if x < 0.0 { "l" } else { "r" }),
            Outline::rrect(x, DY - R - 20.0 + 35.0, 30.0, 70.0, 14.0, 6),
            top,
            0.4,
            0.0,
            m::recess(),
        ));
    }
    // No lamp row in the brow (board v3, REV-LIMITER-SPEC: the tach's chapter ring carries the shift).
    // The oval logo plaque under the screen.
    let ly = SY + SH + 40.0;
    sc.add(Part::extrude(
        "logo_rim",
        ellipse(0.0, ly, 88.0, 28.0, 72),
        top,
        1.6,
        0.7,
        m::chrome(),
    ));
    sc.add(Part::extrude(
        "logo_plaque",
        ellipse(0.0, ly, 86.0, 26.0, 72),
        top + 1.6,
        0.3,
        0.0,
        mat::spun([0.06, 0.062, 0.066]).named("logo_plaque"),
    ));
    // The LIFTER button below the left dial.
    let b = polar(LX, DY, R + 50.0, -140.0);
    sc.add(Part::face(
        "lifter_well",
        b,
        top,
        30.0,
        mat::spun([0.04, 0.042, 0.045]).named("lifter_well"),
    ));
    sc.add(Part::ring("lifter_ring", b, top, 28.0, 31.0, 2.0, m::chrome()));
    sc.add(Part::dome(
        "lifter",
        b,
        top + 0.5,
        19.0,
        6.0,
        1.5,
        [mat::polished(metal::GUNMETAL).named("lifter_cap"), m::chrome()],
    ));
    dial(&mut sc, "rpm", LX, DY, top);
    dial(&mut sc, "speed", RX, DY, top);
    sc
}

/// One sprite: a square ortho frame of `size` px round the pivot at the origin.
struct Sprite {
    file: &'static str,
    size: f32,
    what: &'static str,
    parts: Vec<Part>,
}

/// The sprites the cluster turns at run time.
fn sprites() -> Vec<Sprite> {
    let (r, d) = (g::R, g::D);
    let pr = g::PORT[1];
    let needle = vec![
        Part::mesh(
            "needle",
            [0.0, 0.0],
            2.0,
            geom::blade(-0.04 * d, 0.92 * r, 0.06 * d * 0.2, 0.06, 1.4, 0.0),
            vec![
                mat::brushed([0.70, 0.78, 0.92]).rough(0.30).named("needle_ice"),
                mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
                m::wall(),
            ],
        ),
        Part::dome(
            "hub",
            [0.0, 0.0],
            3.0,
            0.085 * d,
            7.0,
            2.0,
            [mat::polished(metal::GUNMETAL).named("hub_cap"), m::chrome()],
        ),
    ];
    let mut wheel = vec![
        Part::mesh(
            "crown_rim",
            [0.0, 0.0],
            0.0,
            toothed_rim(pr * 0.66, pr * 0.72, pr * 0.86, 30, 2.0),
            vec![m::train()],
        ),
        Part::face(
            "crown_disc",
            [0.0, 0.0],
            0.0,
            pr * 0.66,
            mat::spun([0.012, 0.013, 0.015]).named("crown_disc"),
        ),
    ];
    for k in 0..5 {
        let a = 72.0 * k as f32 + 12.0;
        let c = polar(0.0, 0.0, pr * 0.41, a);
        let spoke = Outline::rrect(c[0], c[1], 3.5, pr * 0.5, 1.7, 2);
        wheel.push(Part::extrude(
            &format!("crown_spoke{k}"),
            rotated(spoke, a, c),
            0.4,
            1.4,
            0.4,
            m::train(),
        ));
    }
    let mut bridge = vec![Part::extrude(
        "port_bridge",
        Outline::rrect(0.0, 0.0, pr * 1.9, pr * 0.32, 4.0, 4),
        2.6,
        2.2,
        0.8,
        mat::polished([0.12, 0.125, 0.13]).named("bridge"),
    )];
    for u in [-0.7_f32, 0.7] {
        bridge.push(Part::dome(
            &format!("screw_{}", if u < 0.0 { "l" } else { "r" }),
            [u * pr, 0.0],
            4.8,
            3.2,
            1.4,
            0.4,
            [mat::polished([0.03, 0.07, 0.32]).named("blued_screw"), m::chrome()],
        ));
    }
    bridge.push(Part::ring(
        "jewel_chaton",
        [0.0, 0.0],
        4.8,
        pr * 0.15,
        pr * 0.22,
        1.4,
        mat::polished(metal::GOLD).named("chaton_gold"),
    ));
    bridge.push(Part::jewel(
        "jewel",
        [0.0, 0.0],
        4.8,
        pr * 0.17,
        pr * 0.08,
        0.8,
        8,
        [
            mat::jewel([0.10, 0.20, 0.55], 0.0, pr * 0.17).named("jewel_sapphire"),
            mat::polished(metal::GOLD).named("chaton_gold"),
        ],
    ));
    vec![
        Sprite {
            file: "needle",
            size: 2.0 * (0.92 * r + 6.0),
            what: "the needle (to 0.92 R, icy polished steel) and its hub",
            parts: needle,
        },
        Sprite {
            file: "crown_wheel",
            size: 2.0 * (pr + 4.0),
            what: "the porthole's 30-tooth crown wheel with five spokes",
            parts: wheel,
        },
        Sprite {
            file: "port_bridge",
            size: 2.0 * (pr + 4.0),
            what: "the porthole bridge: blued screws and a sapphire jewel in a gold chaton, drawn above the wheel",
            parts: bridge,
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
        let im = img::load(path)?.to_channels(4);
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\pagani_horologerie\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0),
        ));
    }
    Ok(())
}

/// Builds the binnacle plate and the sprites, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("pagani_horologerie")?;
    let mut rows = Vec::new();
    let plate = plate_scene();
    println!("  blender binnacle plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep(
        ctx,
        &plate,
        &out,
        "plate_cockpit",
        "the cockpit binnacle plate: fluted crescent with a polished edge, screen recess, shoulder slots, logo plaque, LIFTER button, two dials (ribbed collar, polished rim, clous face, turned cone, plaque, porthole)",
        &mut rows,
    )?;
    for sp in sprites() {
        let mut sc = Scene::new(&format!("pagani_{}", sp.file), Frame::square(0.0, 0.0, sp.size));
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
        "# PaganiHorologerie assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie` (recipe `tools/asset-forge/src/recipes/pagani_horologerie.rs`, from board v3). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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

    #[test]
    fn the_binnacle_fits_the_envelope_and_winds_like_the_library() {
        let o = binnacle(2.0);
        assert!(o.area() > 0.0);
        let (x0, y0, x1, y1) = o.bounds();
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        assert!(
            x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
            "{x0} {y0} {x1} {y1}"
        );
        // Growing moves the outline outward.
        assert!(binnacle(2.0).area() > binnacle(0.0).area());
    }

    #[test]
    fn the_flutes_cover_the_crescent_inside_its_edge() {
        let f = flutes(10.0);
        assert!(f.len() > 150, "{}", f.len());
        let inner = binnacle(-9.0);
        let (x0, y0, x1, y1) = inner.bounds();
        for (c, len) in &f {
            assert!(*len > 6.0);
            assert!(c[0] > x0 && c[0] < x1 && c[1] > y0 && c[1] < y1, "{c:?}");
        }
    }

    #[test]
    fn the_scene_and_sprites_are_complete() {
        assert!(plate_scene().parts.len() > 200);
        let sp = sprites();
        assert_eq!(sp.len(), 3);
        assert!(sp.iter().all(|s| !s.parts.is_empty() && s.size > 20.0));
    }
}
