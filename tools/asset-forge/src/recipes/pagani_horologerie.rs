//! PaganiHorologerie's bespoke assets (`assets/clusters/pagani_horologerie/`, ledger
//! `assets/clusters/pagani_horologerie/ASSETS.md`), set `pagani_horologerie`, drawn from board v2
//! (`crates/fh6-clusters/src/clusters/pagani_horologerie/RESEARCH.md`, "Board v2 and its
//! departures"; renders and generator in `D:\FH6\dashes\pagani_horologerie\boards\v2\`).
//!
//! - **Binnacle plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at
//!   1:1 over the whole envelope: the crescent binnacle that wraps both dials and rises in a brow
//!   over the screen, in dark aluminium with fine diagonal flutes (plate v6, Lead · Design R3: ref_01's
//!   fluting, 3.54 px, lattice-locked), and its polished edge; the screen's black recess; the two
//!   shoulder slots; the oval logo plaque; the LIFTER button on a lobe of the binnacle; and the two
//!   dials: a ribbed collar, a polished rim, a satin-black spun chapter ring, a polished domed
//!   silver centre, the engraved oval plaque and the 6 o'clock porthole's ring and well. Rendered at the rest key and the two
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
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// The crescent's flute pitch: one period on every 5 px of x + y (plate v6).
const FLUTE_PITCH: f32 = 5.0 / core::f32::consts::SQRT_2;
/// The LIFTER button's lobe (plate v6, R3 item 4): the binnacle's outline grows round a circle of
/// this radius at the button, with a fillet, so the button sits on the binnacle and not on black.
const LIFTER_LOBE_R: f32 = 42.0;
const LIFTER_FILLET: f32 = 14.0;
/// The engraved plaque's height above the pivot (plate v6: 62 px, clear of the 0.17 hub).
const PLAQUE_RISE: f32 = 62.0;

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
    cubic(&mut p, [LX + R * 0.6, BOT], [LX, BOT + 10.0], [XL, BOT], [XL, DY], 120);
    p.pop();
    let o = outline(lifter_lobe(p));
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

/// The LIFTER button's centre (below the left dial).
fn lifter_at() -> [f32; 2] {
    polar(g::LX, g::DY, g::R + 50.0, -140.0)
}

/// The lobe's centre: a little out and down from the button, so the rim runs round it evenly.
fn lobe_at() -> [f32; 2] {
    let b = lifter_at();
    [b[0] - 6.0, b[1] + 4.0]
}

/// Grows the outline round the LIFTER lobe (plate v6, Lead · Design R3 item 4): a point closer to
/// the lobe's centre than its radius moves out to a smooth maximum of its distance and the radius
/// (a fillet of [`LIFTER_FILLET`]), faded out by three fillets away, so the outline wraps the lobe
/// and blends back into the crescent with no kink.
fn lifter_lobe(points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let c = lobe_at();
    let (r, k) = (LIFTER_LOBE_R, LIFTER_FILLET);
    points
        .into_iter()
        .map(|q| {
            let (dx, dy) = (q[0] - c[0], q[1] - c[1]);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 1e-3 || d > r + 3.0 * k {
                return q;
            }
            let smax = (d + r + ((d - r) * (d - r) + k * k).sqrt()) * 0.5;
            let t = ((r + 3.0 * k - d) / k).clamp(0.0, 1.0);
            let fade = t * t * (3.0 - 2.0 * t);
            let to = d + (smax - d).max(0.0) * fade;
            [c[0] + dx / d * to, c[1] + dy / d * to]
        })
        .collect()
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
    use super::{mat, Mat, FLUTE_PITCH};

    /// The binnacle's body (plate v6, Lead · Design R3 item 2): dark aluminium with fine diagonal
    /// flutes as on ref_01, 5 / sqrt(2) px apart (locked to the pixel lattice, no beat), shallow,
    /// with an anisotropic highlight along them that moves with the key.
    pub fn body() -> Mat {
        mat::guilloche([0.030, 0.031, 0.034], "flute", FLUTE_PITCH)
            .rough(0.40)
            .set("depth", 0.45)
            .set("aniso", 0.8)
            .named("binnacle_fluted")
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
    /// The chapter ring (plate v6, Lead · Design R3 item 1): satin black, spun, so the key draws
    /// a soft radial streak across it (no clous: the Utopia's ring is plain).
    pub fn face() -> Mat {
        mat::spun([0.013, 0.0133, 0.0142]).rough(0.42).named("dial_satin_black")
    }
    /// The centre (plate v6, R3 item 1): polished silver, domed, mirroring the studio's softbox as
    /// one crisp band. Polished, not spun: a spun grain smeared the band into blotchy arcs. The
    /// silver's reflectance is held at 0.3 so the body sits near 0.1 and only the band reaches the
    /// 0.195 static cap (at 0.62 the whole dome reflected 0.36 and the cap flattened it to one grey).
    pub fn cone() -> Mat {
        mat::polished([0.30, 0.305, 0.315]).rough(0.10).named("centre_silver")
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
    // The porthole at 6 o'clock (v4.7, pre-check of v4.6): a bore through the face and the cone,
    // so its floor sits under the turned cone and nothing of the dial runs on inside it.
    let [dy, pr] = g::PORT;
    // The satin-black chapter ring (spun, so it is not turned: its grain is round the pivot).
    sc.add(Part::mesh(
        &format!("{tag}_face"),
        [cx, cy],
        z,
        bored(&|_| 0.0, r, [0.0, dy], pr + 4.0, None, 1536, 2),
        vec![m::face(), m::face()],
    ));
    // The centre: a polished silver dome rising 16 px to the hub, with the porthole's bore and its
    // turned wall.
    let cone = Profile::new()
        .sharp(0.0, 16.0, 0)
        .round(0.33 * g::D * 0.5, 12.5, 0, 24.0)
        .round(0.33 * g::D * 0.86, 5.0, 0, 10.0)
        .sharp(0.33 * g::D, 0.8, 0)
        .sharp(0.33 * g::D, 0.0, 0)
        .build();
    let height = |q: f32| profile_z(&cone, q);
    sc.add(Part::mesh(
        &format!("{tag}_cone"),
        [cx, cy],
        z + 0.2,
        bored(&height, 0.33 * g::D, [0.0, dy], pr + 5.0, Some(-0.2), 2048, 28),
        vec![m::cone(), m::cone()],
    ));
    // The engraved oval plaque above the hub, standing on the dome: its base is the dome's height
    // at the plaque's inner edge (the dome falls away outward, so the outer edge stands proud).
    let (py, rx, ry) = (cy - PLAQUE_RISE, r * 0.2, r * 0.06);
    let pz = z + 0.2 + profile_z(&cone, PLAQUE_RISE - ry - 1.5) - 0.3;
    sc.add(Part::extrude(
        &format!("{tag}_plaque_rim"),
        ellipse(cx, py, rx + 1.5, ry + 1.5, 48),
        pz,
        1.4,
        0.6,
        m::chrome(),
    ));
    sc.add(Part::extrude(
        &format!("{tag}_plaque"),
        ellipse(cx, py, rx, ry, 48),
        pz + 1.4,
        0.3,
        0.0,
        mat::spun([0.04, 0.042, 0.046]).named("plaque"),
    ));
    // In the bore: a polished ring set into the face (3.6 px proud, under two thirds of the dial rim, its
    // outer side chamfered down so it throws no ring of shadow on the chapter ring), a dark turned wall
    // inside it, and a bead-blast near-black floor at face level (about 0.005), darker than the centre and the ring.
    // From above, the cone's turned wall drops into the bore on the hub side and the ring's wall
    // shades the floor on the key side: a well, not a cap (v4.6 stood 6.6 px over the face).
    let at = [cx, cy + dy];
    sc.add(Part::face(
        &format!("{tag}_port_well"),
        at,
        z + 0.05,
        pr + 2.0,
        Mat::new("metal", "port_floor")
            .color([0.006, 0.0062, 0.0068])
            .rough(0.6)
            .set("finish", "bead")
            .set("grain", 1.0)
            .named("port_floor_frosted"),
    ));
    let ring = Profile::new()
        .sharp(pr + 1.0, -0.6, 0)
        .round(pr + 1.0, 3.6, 1, 0.7)
        .round(pr + 2.6, 3.6, 1, 0.8)
        .sharp(pr + 6.5, 0.0, 1)
        .sharp(pr + 6.5, -0.6, 1)
        .build();
    sc.add(Part::lathe(
        &format!("{tag}_port_ring"),
        at,
        z,
        ring,
        vec![
            // A vertical inner wall that throws the key-side shadow onto the floor. Plates v4.9
            // (a 1.8 px flare) and v5.0 (a 4 px matte chamfer) tried to show the wall from
            // above: the flare stayed invisible and lost the shadow, and the chamfer read as
            // one wide flat bright ring at 1:1.
            mat::spun([0.012, 0.0125, 0.014]).rough(0.45).named("port_wall"),
            m::chrome(),
        ],
    ));
}

/// `p` turned `deg` degrees counter-clockwise on screen round the origin: where a point has to sit
/// on a part turned `deg` clockwise ([`Part::rotated`]) to land at `p`.
#[cfg(test)]
fn unturned(p: [f32; 2], deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c + p[1] * s, -p[0] * s + p[1] * c]
}

/// The height of a built lathe profile at radius `r` (its outward walk; walls are skipped).
fn profile_z(p: &Profile, r: f32) -> f32 {
    for w in p.points.windows(2) {
        let (a, b) = (w[0], w[1]);
        if b.r > a.r && r >= a.r && r <= b.r {
            return a.z + (r - a.r) / (b.r - a.r) * (b.z - a.z);
        }
    }
    p.points.last().map_or(0.0, |q| q.z)
}

/// A turned surface round the origin, `height(r)` px high out to `r_out`, with a round hole of
/// radius `hr` at `hole` (local px) bored through it. Built ray by ray from the axis (`rays`
/// rays, `steps` points along each run): a ray through the hole stops at the hole's near edge and
/// starts again at its far edge, so both circles are exact. `wall_to` adds the bore's wall from
/// the near edge down to that height. Every polygon is slot 1, which Blender turns to face up.
fn bored(
    height: &dyn Fn(f32) -> f32,
    r_out: f32,
    hole: [f32; 2],
    hr: f32,
    wall_to: Option<f32>,
    rays: usize,
    steps: usize,
) -> Mesh {
    let d = hole[0].hypot(hole[1]);
    let ah = hole[1].atan2(hole[0]);
    let tangent = (d * d - hr * hr).max(0.0).sqrt();
    let block = 2 * steps + 2;
    let mut verts = vec![[0.0, 0.0, height(0.0)]];
    let mut ends = Vec::with_capacity(rays);
    for k in 0..rays {
        let phi = std::f32::consts::TAU * k as f32 / rays as f32;
        let (s, c) = phi.sin_cos();
        let (q, p) = (phi - ah).sin_cos();
        let (q, p) = (d * q, d * p);
        let hit = p > 0.0 && q.abs() < hr;
        let (r1, r2) = if hit {
            let w = (hr * hr - q * q).sqrt();
            (p - w, p + w)
        } else {
            (tangent, tangent)
        };
        let (a_end, b0) = (r1.min(r_out), r2.min(r_out));
        for i in 1..=steps {
            let r = a_end * i as f32 / steps as f32;
            verts.push([r * c, r * s, height(r)]);
        }
        // A ray whose far run is empty (the hole reaches past `r_out`) parks that run on the near
        // edge, unused, so no vertex sits in the hole.
        let far = b0 < r_out - 1e-4;
        for i in 0..=steps {
            let r = if far {
                b0 + (r_out - b0) * i as f32 / steps as f32
            } else {
                a_end
            };
            verts.push([r * c, r * s, height(r)]);
        }
        verts.push([a_end * c, a_end * s, wall_to.unwrap_or(0.0)]);
        ends.push((hit && a_end < r_out, far));
    }
    let at = |k: usize, j: usize| (1 + k * block + j) as u32;
    let mut faces = Vec::new();
    for k in 0..rays {
        let k1 = (k + 1) % rays;
        faces.push(vec![0, at(k, 0), at(k1, 0)]);
        for i in 0..steps - 1 {
            faces.push(vec![at(k, i), at(k, i + 1), at(k1, i + 1), at(k1, i)]);
        }
        // The far run joins its neighbour only where both have one: where the hole crosses `r_out`
        // that leaves a wedge under one ray's spacing, over the face.
        if ends[k].1 && ends[k1].1 {
            for i in steps..2 * steps {
                faces.push(vec![at(k, i), at(k, i + 1), at(k1, i + 1), at(k1, i)]);
            }
        }
        if wall_to.is_some() && ends[k].0 && ends[k1].0 {
            let (e, w) = (steps - 1, 2 * steps + 1);
            faces.push(vec![at(k, e), at(k, w), at(k1, w), at(k1, e)]);
        }
    }
    let mats = vec![1; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The cockpit binnacle plate.
fn plate_scene() -> Scene {
    use g::*;
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("pagani_plate_cockpit", fr);
    sc.samples = SAMPLES;
    // v4.3 (stage 4): a softer key at the same elevation, so the clous pyramids keep two lit sides in
    // every swing key (a higher key at 52 degrees mirrored straight off the facet facing it and
    // flashed white triangles; the hard 38-degree key lit one side in k2 and read as sawtooth rows).
    if let Some(key) = sc.rig.lights.first_mut() {
        key.size = [key.size[0] * 2.4, key.size[1] * 2.4];
        key.power *= 0.8;
    }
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
    // The LIFTER button below the left dial, on the binnacle's lobe (plate v6).
    let b = lifter_at();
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

/// The hub dome's radius (plate v6, R3 item 1): 0.17 of the dial's 420 px outer ring across, as
/// on the car (it was 0.085 D, about 0.12 of the ring at 1:1).
const HUB_R: f32 = 36.0;

/// One sprite: a square ortho frame of `size` px round the pivot at the origin.
struct Sprite {
    file: &'static str,
    size: f32,
    what: &'static str,
    parts: Vec<Part>,
    /// Lit evenly from all round (`ring_rig`), for a sprite the cluster turns whole: a keyed
    /// highlight would turn with it.
    ring_lit: bool,
}

/// Twelve equal soft lights all round at 50 degrees up, a dim sky and no key: a part lit with
/// no direction, so the cluster can turn its sprite without its highlight turning too (the
/// crown wheel, R1 gate OOP3). The swing keys turn the ring by 25 degrees, which leaves it the
/// same to within its 30-degree pitch.
fn ring_rig(span: f32) -> Rig {
    const NAMES: [&str; 12] = [
        "ring00", "ring01", "ring02", "ring03", "ring04", "ring05", "ring06", "ring07", "ring08", "ring09", "ring10",
        "ring11",
    ];
    let s = span.max(100.0);
    Rig {
        lights: NAMES
            .iter()
            .enumerate()
            .map(|(k, &n)| Light::soft(n, 30.0 * k as f32, 50.0, s * 2.2, s * 0.5, 0.22))
            .collect(),
        hdri: 0.08,
        hdri_rot: 0.0,
        target: [0.0, 0.0, 0.0],
        exposure: 0.0,
    }
}

/// The sprites the cluster turns at run time.
/// The jewel's chaton: dark satin gold, so the static bridge stays under the 0.20 cap
/// (asset check 1, A10: p95 0.50 with mirror gold; 0.22-0.24 at plate v4, so darker again in v4.1).
fn chaton_gold() -> Mat {
    mat::polished([0.20, 0.15, 0.06]).rough(0.46).named("chaton_gold")
}

fn sprites() -> Vec<Sprite> {
    let (r, d) = (g::R, g::D);
    let pr = g::PORT[1];
    let needle = vec![Part::mesh(
        "needle",
        [0.0, 0.0],
        2.0,
        geom::blade(-0.04 * d, 0.92 * r, 0.06 * d * 0.2, 0.06, 1.4, 0.0),
        vec![
            // A lit icy blade: brighter and rougher than v4.2's (peak 150-160 sRGB, with
            // flat white plateaus in k1), rolled off under 0.75 in `keep`.
            mat::brushed([0.82, 0.88, 0.98]).rough(0.42).named("needle_ice"),
            mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
            m::wall(),
        ],
    )];
    // The hub is its own sprite, drawn unturned so its key highlight stays with the key (R1
    // gate OOP3, V18 L4); satin, so the highlight rolls off softly (M7).
    let hub = vec![Part::dome(
        "hub",
        [0.0, 0.0],
        3.0,
        HUB_R,
        8.5,
        2.2,
        [mat::polished(metal::GUNMETAL).rough(0.26).named("hub_cap"), m::chrome()],
    )];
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
        mat::polished([0.045, 0.047, 0.05]).rough(0.38).named("bridge"),
    )];
    for u in [-0.7_f32, 0.7] {
        bridge.push(Part::dome(
            &format!("screw_{}", if u < 0.0 { "l" } else { "r" }),
            [u * pr, 0.0],
            4.8,
            3.2,
            1.4,
            0.4,
            [
                mat::polished([0.015, 0.035, 0.16]).rough(0.34).named("blued_screw"),
                m::chrome(),
            ],
        ));
    }
    bridge.push(Part::ring(
        "jewel_chaton",
        [0.0, 0.0],
        4.8,
        pr * 0.15,
        pr * 0.22,
        1.4,
        chaton_gold(),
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
            mat::jewel([0.025, 0.05, 0.16], 0.0, pr * 0.17)
                .rough(0.36)
                .named("jewel_sapphire"),
            chaton_gold(),
        ],
    ));
    vec![
        Sprite {
            file: "needle",
            size: 2.0 * (0.92 * r + 6.0),
            what: "the needle blade and counterweight (to 0.92 R, lit icy brushed steel), turned by the cluster",
            parts: needle,
            ring_lit: false,
        },
        Sprite {
            file: "hub",
            size: 2.0 * (HUB_R + 4.0),
            what: "the needle hub (satin gunmetal dome, chrome rim, 0.17 of the dial's outer ring: plate v6), drawn unturned over the needle",
            parts: hub,
            ring_lit: false,
        },
        Sprite {
            file: "crown_wheel",
            size: 2.0 * (pr + 4.0),
            what: "the porthole's 30-tooth crown wheel with five spokes, lit evenly all round so it can turn",
            parts: wheel,
            ring_lit: true,
        },
        Sprite {
            file: "port_bridge",
            size: 2.0 * (pr + 4.0),
            what: "the porthole bridge: blued screws and a sapphire jewel in a dark satin gold chaton (v4.2), drawn above the wheel",
            parts: bridge,
            ring_lit: false,
        }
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
        // Static parts roll their baked highlights off from 0.1 to under 0.195 (0.2 after 8-bit rounding), so every glint's own p95 stays
        // at or under 0.2 and the peak well under 0.35 (Lead · Design, 2026-12-15); the
        // needles are live and exempt.
        // The needle blade is live and exempt from that rule, but rolls off from 0.45 to under
        // 0.75 so no key bakes a flat white plateau (R1 gate V18 M7).
        let cap = if file.starts_with("needle") {
            img::cap_highlights(&mut im, 0.45, 0.75);
            ", blade highlights rolled off under 0.75"
        } else {
            img::cap_highlights(&mut im, 0.1, 0.195);
            ", highlights rolled off under 0.2"
        };
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\pagani_horologerie\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1{cap}) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0)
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
        "the cockpit binnacle plate: finely fluted crescent (diagonal, 3.54 px) with a polished edge, screen recess, shoulder slots, logo plaque, LIFTER button on a filleted lobe, two dials (ribbed collar, polished rim, satin-black spun chapter ring, polished domed silver centre, plaque, and the 6 o'clock porthole: bored through the ring and centre, a flat dark floor at face level under a polished ring, where the live crown wheel turns)",
        &mut rows
    )?;
    for sp in sprites() {
        let mut sc = Scene::new(&format!("pagani_{}", sp.file), Frame::square(0.0, 0.0, sp.size));
        if sp.ring_lit {
            sc.rig = ring_rig(sp.size);
        }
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
        "# PaganiHorologerie assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie` (recipe `tools/asset-forge/src/recipes/pagani_horologerie.rs`, from board v3). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n"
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
    fn the_scene_and_sprites_are_complete() {
        assert_eq!(plate_scene().parts.len(), 29);
        let sp = sprites();
        assert_eq!(sp.len(), 4);
        assert!(sp.iter().all(|s| !s.parts.is_empty() && s.size > 20.0));
        // Only the crown wheel, which the cluster turns whole, is lit with no direction; the
        // hub is its own sprite, not part of the turned needle.
        let ring: Vec<_> = sp.iter().filter(|s| s.ring_lit).map(|s| s.file).collect();
        assert_eq!(ring, ["crown_wheel"]);
        assert!(sp.iter().any(|s| s.file == "hub"));
        let needle = sp.iter().find(|s| s.file == "needle").map(|s| s.parts.len());
        assert_eq!(needle, Some(1));
        // The ring rig: twelve equal lights, 30 degrees apart.
        let rig = ring_rig(80.0);
        assert_eq!(rig.lights.len(), 12);
        assert!(rig.lights.iter().all(|l| (l.power - rig.lights[0].power).abs() < 1e-6));
        assert!((rig.lights[1].az - rig.lights[0].az - 30.0).abs() < 1e-4);
    }

    #[test]
    fn the_lifter_button_sits_on_the_binnacle_lobe() {
        // Lead · Design R3 item 4: nothing of the button hangs over black. Every point of its
        // chrome ring (31 px) plus 6 px of face lies inside the outline.
        let o = binnacle(0.0);
        let inside = |q: [f32; 2]| {
            let n = o.points.len();
            let mut c = false;
            for i in 0..n {
                let (a, b) = (o.points[i], o.points[(i + 1) % n]);
                if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    c = !c;
                }
            }
            c
        };
        let b = lifter_at();
        for k in 0..72 {
            let a = k as f32 * 5.0;
            assert!(
                inside(polar(b[0], b[1], 37.0, a)),
                "the button's edge at {a} degrees is over black"
            );
        }
    }

    #[test]
    fn the_porthole_is_bored_through_the_face_and_the_cone() {
        let [dy, pr] = g::PORT;
        // Turned back by the face's 45 degrees, the bore lands on the porthole.
        let b = unturned([0.0, dy], 45.0);
        let (s, c) = 45.0_f32.to_radians().sin_cos();
        let on_screen = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
        assert!(on_screen[0].abs() < 1e-3 && (on_screen[1] - dy).abs() < 1e-3);
        let r = g::R;
        let face = bored(&|_| 0.0, r, b, pr + 4.0, None, 1536, 2);
        let cone = bored(
            &|q| 9.0 - q * 0.07,
            0.33 * g::D,
            [0.0, dy],
            pr + 5.0,
            Some(-0.2),
            2048,
            28,
        );
        for (m, hole, hr, r_out) in [(&face, b, pr + 4.0, r), (&cone, [0.0, dy], pr + 5.0, 0.33 * g::D)] {
            // Nothing of the surface sits inside the bore or past its rim, and the bore's edge is round.
            let dist = |v: &[f32; 3]| (v[0] - hole[0]).hypot(v[1] - hole[1]);
            assert!(m.verts.iter().all(|v| dist(v) > hr - 0.01));
            assert!(m.verts.iter().all(|v| v[0].hypot(v[1]) < r_out + 0.01));
            assert!(m.verts.iter().filter(|v| (dist(v) - hr).abs() < 0.01).count() > 100);
            assert_eq!(m.faces.len(), m.mats.len());
            let n = m.verts.len() as u32;
            assert!(m.faces.iter().flatten().all(|&i| i < n));
        }
        // The cone's bore has its wall down to the face.
        assert!(cone.verts.iter().any(|v| (v[2] + 0.2).abs() < 1e-6));
    }
}
