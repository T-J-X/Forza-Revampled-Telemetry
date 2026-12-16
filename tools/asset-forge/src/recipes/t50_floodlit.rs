//! T50Floodlit's bespoke assets (`assets/clusters/t50_floodlit/`, ledger
//! `assets/clusters/t50_floodlit/ASSETS.md`), set `t50_floodlit`, plate v2 drawn from board v4.1
//! (R0 PASS 2026-12-15; renders and generator in `D:\FH6\dashes\t50_floodlit\boards\v4.1\`;
//! the gap list against plate v1 is `D:\FH6\dashes\t50_floodlit\renders\2026-12-15_plate_check\GAPS.md`).
//!
//! - **Pod plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at 1:1
//!   over the whole envelope: the satin-black pod tube round the dial with its raised reeded
//!   knurl lip (a plain band over the scale's gap at 3 o'clock), the dark machined bezel with the
//!   two smoked lamp lenses set into it (baked: hardware is there in every state; the kit lights
//!   the strobe core inside them), the near-black face and the oil tell-tale's lens; and the two
//!   low panes either side, each a satin hood with an arched brow and its vent slots, a thin
//!   keyline lip and the black recess of its screen, the inner edge curving round the pod. Rendered at the rest key and
//!   the two G-swing keys; the cluster blends them with lateral G.
//! - **Sprites (same studio, square ortho frames, pivot at the centre):** the tapered milled
//!   aluminium needle with its 13 px red tip, and the dark gunmetal spun Ø200 gear cap the needle
//!   passes under (drawn above the needle; the kit prints the gear on it).
//!
//! Static outputs roll their baked highlights off from 0.1 to under 0.195 (Lead · Design's
//! static-highlight rule, 2026-12-15); the needle is live and exempt.
//!
//! Not here: the two hidden rim lamps' flood, their crescents on the bezel and the needle's two
//! projected shadows (the dash's own light maths, which also ramps the lamps to the shift colour), the marks and numerals, the panes' content, and the hood view (no hood board yet). Every
//! finish is a satin coat, anodise or turned metal from the hero library (no leather or carbon:
//! the real car has neither here), so no ComfyUI texture is needed.
//!
//! `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (local
//! card, under the local GPU lock). The cluster draws its procedural hardware when the files are
//! missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, Outline, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/t50_floodlit";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// Masters render at 2 px per 4K px (A8) and are box-filtered to the 1:1 runtime files.
const MASTER_SCALE: f32 = 2.0;

/// Board v3's layout in local 4K px round the cockpit anchor (1920, 1835), y down: a 440 px dial
/// whose centre is at y 1785, the pod tube `0.6 D` round it, the 420x268 panes either side.
mod g {
    /// Dial diameter and radius.
    pub const D: f32 = 440.0;
    /// See [`D`].
    pub const R: f32 = D * 0.5;
    /// Dial centre.
    pub const C: [f32; 2] = [0.0, -50.0];
    /// Pod tube radius.
    pub const POD: f32 = 0.6 * D;
    /// Pane width, height, centre y and the panes' centre offset in x.
    pub const PANE: [f32; 4] = [420.0, 268.0, 91.2, 0.6 * D + 210.0 + 14.0];
    /// The radius the panes' inner edge follows round the pod.
    pub const RC: f32 = 0.6 * D + 16.0;
    /// The scale: 0 at `START` degrees clockwise from 12, then `SWEEP` degrees to 13 (ref_01).
    pub const START: f32 = 137.0;
    /// See [`START`].
    pub const SWEEP: f32 = 271.0;
    /// The machined bezel's width outside the face.
    pub const BEZEL: f32 = 22.0;
    /// How far the bezel's crowned top rises over its flat edges (plate v3.4).
    pub const CROWN: f32 = 1.6;
    /// The knurled lip: radii and the gap (degrees clockwise from 12) where it is open, which is
    /// the scale's own gap.
    pub const KNURL: [f32; 4] = [R + BEZEL + 2.0, R + BEZEL + 12.0, START + SWEEP - 360.0, START];
    /// Gear-cap radius (spec: a Ø200 cap).
    pub const HUB: f32 = 100.0;
    /// The smoked lamp lenses' inner and outer radii (board v4.1's 219 moved out to 224 so the
    /// lens clears the bezel's 3 px inner chamfer).
    pub const LENS: [f32; 2] = [224.0, 239.0];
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

/// One pane (`side` -1 left, 1 right) grown by `pad` px: a rectangle whose inner edge follows the
/// circle of radius `RC` round the pod, clamped 36 px into the pane.
fn pane(side: f32, pad: f32) -> Outline {
    let [pw, ph, pcy, pdx] = g::PANE;
    let cx = side * pdx;
    let (x0, y0, y1) = (cx - pw * 0.5, pcy - ph * 0.5, pcy + ph * 0.5);
    let outer = if side < 0.0 { x0 - pad } else { x0 + pw + pad };
    let edge = |y: f32| inner_x(side, y) - side * pad;
    // The outer corners round at 12 px (board v4.1), concentric for a grown outline.
    let rr = 12.0 + pad;
    let (ya, yb) = (y0 - pad, y1 + pad);
    let mut pts: Vec<[f32; 2]> = (0..=8)
        .map(|k| {
            let t = std::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
            [outer - side * rr + side * rr * t.cos(), ya + rr - rr * t.sin()]
        })
        .collect();
    // 96 steps: at 24 the inner curve stair-stepped at 1:1 (plate check 2026-12-15, A11).
    for k in 0..=96 {
        let y = y0 - pad + (y1 - y0 + 2.0 * pad) * k as f32 / 96.0;
        // Shrink the inner edge with the pad too: a grown pane moves away from the pod.
        pts.push([edge(y) - side * 2.0 * pad, y]);
    }
    pts.extend((0..=8).map(|k| {
        let t = std::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
        [outer - side * rr + side * rr * t.sin(), yb - rr + rr * t.cos()]
    }));
    outline(pts)
}

/// The x of a pane's inner edge at `y`: the circle of radius `RC` round the pod, clamped 36 px
/// into the pane.
fn inner_x(side: f32, y: f32) -> f32 {
    let [pw, _, _, pdx] = g::PANE;
    let x0 = side * pdx - pw * 0.5;
    let dx = (g::RC * g::RC - (y - g::C[1]).powi(2)).max(0.0).sqrt();
    if side < 0.0 {
        (g::C[0] - dx).min(x0 + pw + 36.0)
    } else {
        (g::C[0] + dx).max(x0 - 36.0)
    }
}

/// The brow of a pane's hood (board v4.1 `hood`): a quadratic from the inner edge at `y0 - 34`
/// through `y0 - 40` to the outer corner at `y0 - 14`. Returns its y at `x`, and the brow's x
/// range (inner, outer); the control point sits at mid x, so x runs linearly with the parameter.
fn brow(side: f32) -> (f32, f32, impl Fn(f32) -> f32) {
    let [pw, ph, pcy, pdx] = g::PANE;
    let y0 = pcy - ph * 0.5;
    let ox = side * pdx + side * (pw * 0.5 + 12.0);
    let (ax, ex) = (inner_x(side, y0 - 34.0), ox - side * 34.0);
    let y = move |x: f32| {
        let t = ((x - ax) / (ex - ax)).clamp(0.0, 1.0);
        (1.0 - t).powi(2) * (y0 - 34.0) + 2.0 * (1.0 - t) * t * (y0 - 40.0) + t * t * (y0 - 14.0)
    };
    (ax, ex, y)
}

/// A pane's hood: the arched brow, 34 px outer corners, the bottom 12 px under the pane and the
/// inner edge 16 px short of the pod, so black shows between them (board v4.1; plate v3.4 ran
/// it 30 px under the pod and the brow butted the pod).
fn hood(side: f32) -> Outline {
    let [pw, ph, pcy, pdx] = g::PANE;
    let (y0, y1) = (pcy - ph * 0.5, pcy + ph * 0.5);
    let ox = side * pdx + side * (pw * 0.5 + 12.0);
    let (ax, ex, by) = brow(side);
    let mut pts = Vec::new();
    for k in 0..=48 {
        let x = ax + (ex - ax) * k as f32 / 48.0;
        pts.push([x, by(x)]);
    }
    // Outer top corner: radius 34 from the brow's end down to the outer side.
    let (tc, rr) = ([ox - side * 34.0, y0 - 14.0 + 34.0], 34.0_f32);
    for k in 1..=12 {
        let a = (k as f32 / 12.0) * std::f32::consts::FRAC_PI_2;
        pts.push([tc[0] + side * rr * a.sin(), tc[1] - rr * a.cos()]);
    }
    // Outer bottom corner.
    let bc = [ox - side * 34.0, y1 + 12.0 - 34.0];
    for k in 0..=12 {
        let a = (k as f32 / 12.0) * std::f32::consts::FRAC_PI_2;
        pts.push([bc[0] + side * rr * a.cos(), bc[1] + rr * a.sin()]);
    }
    // The inner edge, bottom to top, 16 px short of the pod.
    for k in 0..=48 {
        let y = y1 + 12.0 - (y1 + 12.0 - (y0 - 34.0)) * k as f32 / 48.0;
        pts.push([inner_x(side, y), y]);
    }
    outline(pts)
}

/// An annular window from `a0` to `a1` degrees (clockwise from 12) between radii `r0` and `r1`
/// round the dial centre, with round ends.
fn lens(a0: f32, a1: f32, r0: f32, r1: f32) -> Outline {
    let [cx, cy] = g::C;
    let (rm, hw) = (0.5 * (r0 + r1), 0.5 * (r1 - r0));
    let mut pts = Vec::new();
    for k in 0..=32 {
        pts.push(polar(cx, cy, r1, a0 + (a1 - a0) * k as f32 / 32.0));
    }
    // Round end at a1: a half circle from the outer radius to the inner one.
    let e1 = polar(cx, cy, rm, a1);
    let t1 = a1.to_radians();
    for k in 1..12 {
        let u = std::f32::consts::PI * k as f32 / 12.0;
        let (radial, along) = (u.cos(), u.sin());
        // Radial unit (sin t, -cos t) and the clockwise tangent (cos t, sin t).
        pts.push([
            e1[0] + hw * (radial * t1.sin() + along * t1.cos()),
            e1[1] + hw * (-radial * t1.cos() + along * t1.sin()),
        ]);
    }
    for k in 0..=32 {
        pts.push(polar(cx, cy, r0, a1 - (a1 - a0) * k as f32 / 32.0));
    }
    let e0 = polar(cx, cy, rm, a0);
    let t0 = a0.to_radians();
    for k in 1..12 {
        let u = std::f32::consts::PI * k as f32 / 12.0;
        let (radial, along) = (-u.cos(), -u.sin());
        pts.push([
            e0[0] + hw * (radial * t0.sin() + along * t0.cos()),
            e0[1] + hw * (-radial * t0.cos() + along * t0.sin()),
        ]);
    }
    outline(pts)
}

/// The needle's tapered body along the screen's −y axis, pivot at the origin: centre-line
/// stations `r` (base, cap edge, tip end) with half widths `w`, two top facets meeting in a ridge
/// `ridge` px high. Slot 0 = facets, slot 2 = underside (the slot layout of `geom::blade`).
fn needle_blade(r: [f32; 3], w: [f32; 3], ridge: f32) -> geom::Mesh {
    let mut verts = Vec::new();
    // Stations from the tip end to the base: left, ridge, right.
    for (i, (ri, wi)) in [(r[2], w[2]), (r[1], w[1]), (r[0], w[0])].into_iter().enumerate() {
        let h = [0.6, 1.0, 0.8][i] * ridge;
        verts.extend([[-wi, -ri, 0.0], [0.0, -ri, h], [wi, -ri, 0.0]]);
    }
    let faces = vec![
        // Left and right facets, tip end to cap edge, then cap edge to base.
        vec![0, 1, 4, 3],
        vec![1, 2, 5, 4],
        vec![3, 4, 7, 6],
        vec![4, 5, 8, 7],
        // End caps (tip end facing up the screen, base facing down).
        vec![2, 1, 0],
        vec![6, 7, 8],
        // Underside.
        vec![0, 3, 6, 8, 5, 2],
    ];
    let mats = vec![0, 0, 0, 0, 0, 0, 2];
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// The bezel's section: inner wall, polished inner chamfer, crowned top, outer chamfer, outer
/// wall (slots 0 chamfer, 1 top, 2 walls, 3 outer chamfer): `BezelSpec`'s shape with a crown.
fn bezel_profile() -> Profile {
    let (ri, ro, h, ci, co, f, drop) = (g::R, g::R + g::BEZEL, 9.0, 3.0, 2.0, 0.8, 4.0);
    let mid = ri + ci + (ro - co - ri - ci) * 0.5;
    Profile::new()
        .sharp(ri, -drop, 2)
        .round(ri, h - ci, 0, f)
        .round(ri + ci, h, 1, f)
        .round(mid, h + g::CROWN, 1, 7.0)
        .round(ro - co, h, 3, f)
        .round(ro, h - co, 2, f)
        .sharp(ro, -drop, 2)
        .build()
}

/// The black gap between a pane's screen keyline and the pod (board v4.1: black, not hood): from
/// the keyline's inner edge to 2 px under the pod's wall, down the pane's height.
fn pod_gap(side: f32) -> Outline {
    let [_, ph, pcy, _] = g::PANE;
    let (y0, y1) = (pcy - ph * 0.5 - 2.0, pcy + ph * 0.5 + 2.0);
    let pod_x = |y: f32| {
        let dy = y - g::C[1];
        g::C[0] + side * (g::POD * g::POD - dy * dy).max(0.0).sqrt() - side * 2.0
    };
    let screen_x = |y: f32| inner_x(side, y) - side * 6.0;
    let mut pts = Vec::new();
    for k in 0..=48 {
        let y = y0 + (y1 - y0) * k as f32 / 48.0;
        pts.push([screen_x(y), y]);
    }
    for k in (0..=48).rev() {
        let y = y0 + (y1 - y0) * k as f32 / 48.0;
        // Never past the screen's edge: where the pod reaches the screen there is no gap.
        let (sx, px) = (screen_x(y), pod_x(y));
        pts.push([if side < 0.0 { px.max(sx) } else { px.min(sx) }, y]);
    }
    outline(pts)
}

/// A smoked lamp lens as a dome: the annular pill of [`lens`] (from `a0` to `a1` degrees, radii
/// `r0` to `r1` round the pod centre) with height `h * sqrt(1 - s^2)`, where `s` is the distance
/// from its centre line over half its width: round across the band and round over each end.
/// Every polygon is slot 1, which Blender turns to face up.
fn lens_dome(a0: f32, a1: f32, r0: f32, r1: f32, h: f32) -> geom::Mesh {
    let (mid, hw) = (0.5 * (r0 + r1), 0.5 * (r1 - r0));
    // A parabolic section: its edge meets the seat at about 45 degrees, not on end.
    let z = |s: f32| h * (1.0 - s * s).max(0.0);
    let (n, m) = (64usize, 12usize);
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let mut faces: Vec<Vec<u32>> = Vec::new();
    // The band: n + 1 stations along the arc, m + 1 across it.
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        for j in 0..=m {
            let t = -1.0 + 2.0 * j as f32 / m as f32;
            let p = polar(0.0, 0.0, mid + t * hw, a);
            verts.push([p[0], p[1], z(t)]);
        }
    }
    let row = (m + 1) as u32;
    for i in 0..n as u32 {
        for j in 0..m as u32 {
            faces.push(vec![
                i * row + j,
                i * row + j + 1,
                (i + 1) * row + j + 1,
                (i + 1) * row + j,
            ]);
        }
    }
    // The ends: half discs round each end of the centre line, rings out to the band's edge.
    for (a, out) in [(a0, -1.0_f32), (a1, 1.0)] {
        let c = polar(0.0, 0.0, mid, a);
        let ur = polar(0.0, 0.0, 1.0, a);
        // The arc's tangent towards the outside of this end.
        let ut = [-out * ur[1], out * ur[0]];
        let base = verts.len() as u32;
        verts.push([c[0], c[1], h]);
        let (rings, arc) = (6usize, 24usize);
        for k in 1..=rings {
            let rho = hw * k as f32 / rings as f32;
            for l in 0..=arc {
                let psi = std::f32::consts::PI * (l as f32 / arc as f32 - 0.5);
                let (sn, cs) = psi.sin_cos();
                let d = [cs * ut[0] + sn * ur[0], cs * ut[1] + sn * ur[1]];
                verts.push([c[0] + rho * d[0], c[1] + rho * d[1], z(rho / hw)]);
            }
        }
        let at = |k: usize, l: usize| base + 1 + ((k - 1) * (arc + 1) + l) as u32;
        for l in 0..arc {
            faces.push(vec![base, at(1, l), at(1, l + 1)]);
        }
        for k in 1..rings {
            for l in 0..arc {
                faces.push(vec![at(k, l), at(k + 1, l), at(k + 1, l + 1), at(k, l + 1)]);
            }
        }
    }
    let mats = vec![1; faces.len()];
    geom::Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The needle's red tip over the blade's last 13 px: 3.2 px where it takes over, 1.6 px at its end.
fn tip_blade(r: f32) -> geom::Mesh {
    needle_blade([0.89 * r - 2.0, 0.92 * r, 0.95 * r], [1.6, 1.25, 0.8], 0.25)
}

/// The materials.
mod m {
    use super::{mat, metal, Mat};

    /// The pod tube: satin black paint with a low-IOR coat, no grain. Plate v1's leather read
    /// 0.066, v2's anodise 0.03 and v3's 0.006 paint 0.021 (the studio lights the diffuse about
    /// 3x); the board is 0.006–0.012, so the paint is 0.002.
    pub fn pod() -> Mat {
        mat::matte([0.002, 0.0021, 0.0024])
            .rough(0.6)
            .set("ior", 1.15)
            .named("pod_satin_black")
    }
    /// The panes' hoods: the same satin black (v2's anodise read 0.034–0.063, grey frames).
    pub fn hood() -> Mat {
        mat::matte([0.0014, 0.0015, 0.0017])
            .rough(0.65)
            .set("ior", 1.15)
            .named("hood_satin")
    }
    /// The machined bezel: black anodised, a dielectric satin whose catchlight swings with the
    /// key. Spun metal read 0.14 everywhere at base 0.02 (v2) and at 0.0045 (v3): the
    /// anisotropic lobe gathers the studio at grazing angles whatever the base, and the highlight
    /// roll-off flattened it to one 0.134 plateau. Board v4.1: mean 0.027, p95 0.062.
    /// v3.1's satin (roughness 0.28) still mirrored the overhead studio at 0.134 on the flat top,
    /// so the coat is rough enough to spread it: the key swings a broad sheen across the top.
    pub fn bezel() -> Mat {
        // Turned dark gunmetal: the concentric grain throws a sheen across the ring that swings
        // with the key (board v4.1 about 12x round the ring; the matte coat of v3.6 was 3x).
        mat::spun([0.03, 0.031, 0.034]).rough(0.34).named("bezel_turned")
    }
    /// The smoked lamp lenses set into the bezel (about #15110F): a low glossy dome so one soft
    /// reflection runs along each.
    pub fn lens() -> Mat {
        // Smoked glass, a dielectric: a dark metal's Fresnel ran to white at the dome's edge and
        // drew a grey outline round both lenses (plate v3.4).
        mat::matte([0.012, 0.009, 0.0075])
            .rough(0.18)
            .set("ior", 1.5)
            .named("lamp_lens_smoked")
    }
    /// The bezel's polished inner chamfer, the edge the lamps graze.
    pub fn chamfer() -> Mat {
        // Satin enough that the studio does not sparkle in it (v3.3 had firefly speckle).
        mat::polished(metal::GUNMETAL).rough(0.16).named("bezel_chamfer")
    }
    /// The knurled lip's reeds: dark satin metal over the black pod between them.
    pub fn knurl() -> Mat {
        mat::matte([0.002, 0.0021, 0.0024])
            .rough(0.55)
            .set("ior", 1.25)
            .named("knurl_reed")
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
}

/// The cockpit pod plate.
fn plate_scene() -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("t50_plate_cockpit", fr.scaled(MASTER_SCALE));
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
    // The panes: satin hood with an arched brow, vent slots, keyline lip, screen recess.
    let [pw, _, pcy, pdx] = g::PANE;
    for side in [-1.0_f32, 1.0] {
        let tag = if side < 0.0 { "l" } else { "r" };
        sc.add(Part::extrude(
            &format!("pane_{tag}_hood"),
            hood(side),
            -4.0,
            top + 4.0,
            5.0,
            m::hood(),
        ));
        sc.add(Part::extrude(
            &format!("pane_{tag}_lip"),
            pane(side, 2.0),
            top,
            1.6,
            0.6,
            mat::matte([0.006, 0.0063, 0.0072])
                .rough(0.85)
                .set("ior", 1.15)
                .named("pane_keyline"),
        ));
        sc.add(Part::extrude(
            &format!("pane_{tag}_screen"),
            pane(side, 0.0),
            top + 1.6,
            0.3,
            0.0,
            m::recess(),
        ));
        sc.add(Part::extrude(
            &format!("pane_{tag}_gap"),
            pod_gap(side),
            top + 0.02,
            0.3,
            0.0,
            m::recess(),
        ));
        let (x0, y0) = (side * pdx - pw * 0.5, pcy - g::PANE[1] * 0.5);
        let (_, _, by) = brow(side);
        for k in 0..26 {
            let vx = x0 + 24.0 + 16.0 * k as f32;
            if vx > x0 + pw - 24.0 {
                break;
            }
            // Keep the slots on the hood clear of the pod side.
            if (vx - g::C[0]).abs() < g::RC + 28.0 {
                continue;
            }
            // On the brow, following its arch: halfway between the brow and the screen's top.
            let vy = 0.5 * (by(vx + 4.5) + y0) - 2.0;
            sc.add(Part::extrude(
                &format!("pane_{tag}_vent{k}"),
                Outline::rrect(vx + 4.5, vy, 9.0, 4.0, 2.0, 2),
                top,
                0.3,
                0.0,
                m::recess(),
            ));
        }
    }
    // The pod tube: satin black from the lip to its outer wall, rising above the panes.
    let [cx, cy] = g::C;
    sc.add(Part::ring(
        "pod",
        [cx, cy],
        -4.0,
        g::R + 10.0,
        g::POD,
        top + 12.0,
        m::pod(),
    ));
    // The knurled lip: straight radial reeds every 2 degrees (ref_08), thin dark ridges 1.8 px wide
    // with a round top standing 2 px proud of the pod, so the period reads at every angle as fine
    // light lines on the black (v2's reeded bump map read as rope, v3's 4.3 px bars as bright
    // studs). Open over the scale's gap, where the plain pod shows.
    let [k0, k1, gap0, gap1] = g::KNURL;
    for k in 0..180 {
        let a = 2.0 * k as f32;
        if a > gap0 - 1.0 && a < gap1 + 1.0 {
            continue;
        }
        let c = polar(cx, cy, 0.5 * (k0 + k1), a);
        let reed = Outline::rrect(c[0], c[1], 1.8, k1 - k0, 0.8, 4);
        sc.add(Part::extrude(
            &format!("knurl{k}"),
            rotated(reed, a, c),
            top + 8.0,
            2.0,
            0.8,
            m::knurl(),
        ));
    }
    // The chunky machined bezel round the face: a polished inner chamfer and a crowned top, so the
    // key lights the side of the ring that faces it and the sheen swings with it (board v4.1 runs
    // 0.005 at 12 o'clock to 0.062 at 7-8 o'clock; v3.3's flat top read one even 0.026 ring).
    // Plates v2 to v3.2 had the polished chamfer on the top slot by mistake: that, not the
    // bezel's finish, was the 0.134 plateau.
    sc.add(Part::lathe(
        "bezel",
        [cx, cy],
        top + 3.0,
        bezel_profile(),
        vec![m::chamfer(), m::bezel(), m::wall(), m::bezel()],
    ));
    // The two smoked lamp lenses set into the bezel (board v4.1), flush with its top: the kit
    // lights the strobe core inside them on the limiter.
    for (tag, a0, a1) in [("l", -53.0_f32, -15.0_f32), ("r", 45.0, 79.0)] {
        // A black seat round each lens, then the lens as a true dome across its width and round its
        // ends (v3.1's bevelled slab read flat inside), standing 1.8 px proud of the bezel, so the
        // reflection runs along its crest and the shading changes across it.
        sc.add(Part::extrude(
            &format!("lamp_seat_{tag}"),
            lens(a0 - 0.5, a1 + 0.5, g::LENS[0] - 1.2, g::LENS[1] + 1.2),
            top + 10.9 + g::CROWN,
            1.2,
            0.0,
            m::wall(),
        ));
        sc.add(Part::mesh(
            &format!("lamp_lens_{tag}"),
            [cx, cy],
            top + 10.4 + g::CROWN,
            lens_dome(a0, a1, g::LENS[0], g::LENS[1], 3.4),
            vec![m::lens(), m::lens()],
        ));
    }
    // The face: near-black navy flat paint with no grain and almost no coat (floor at or under
    // 0.003: v3's 0.0025 satin read 0.012, the studio lights the diffuse about 3x; no spun or
    // sunray anisotropy to bake a static bow-tie; the lamps and the kit's streaks bring it up at
    // run time).
    sc.add(Part::face(
        "face",
        [cx, cy],
        top,
        g::R,
        mat::matte([0.0003, 0.0006, 0.0013])
            .rough(0.9)
            .set("ior", 1.02)
            .named("face_satin"),
    ));
    // The oil tell-tale's lens above the cap.
    let oil = [cx, cy - 150.0];
    // A satin setting (the polished one sparkled with fireflies) and a dark smoked amber lens: the
    // kit lights it; unlit it stays dark (v3.1's grey cap read 0.12, static).
    sc.add(Part::ring(
        "oil_setting",
        oil,
        top,
        7.0,
        9.0,
        1.2,
        mat::polished(metal::GUNMETAL).rough(0.35).named("oil_setting"),
    ));
    sc.add(Part::dome(
        "oil_lens",
        oil,
        top,
        7.0,
        2.4,
        0.5,
        [
            mat::matte([0.012, 0.0032, 0.0007])
                .rough(0.4)
                .set("ior", 1.3)
                .named("oil_lens"),
            mat::polished(metal::GUNMETAL).rough(0.35).named("oil_setting"),
        ],
    ));
    sc
}

/// One sprite: a square ortho frame of `size` px round the pivot at the origin.
struct Sprite {
    file: &'static str,
    size: f32,
    what: &'static str,
    parts: Vec<Part>,
}

/// The sprites: the needle (turned at run time) and the gear cap above it.
fn sprites() -> Vec<Sprite> {
    let r = g::R;
    let needle = vec![
        Part::mesh(
            "needle",
            [0.0, 0.0],
            2.0,
            needle_blade([-12.0, g::HUB, 0.89 * r], [3.4, 4.5, 1.6], 1.2),
            vec![
                // Darker and rougher than the library's aluminium: its key clipped half the
                // blade to white (plates v3.3 and v3.4).
                mat::machined_alu()
                    .color([0.4, 0.4, 0.42])
                    .rough(0.48)
                    .named("needle_milled"),
                mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
                m::wall(),
            ],
        ),
        Part::mesh(
            "needle_tip",
            [0.0, 0.0],
            2.6,
            // A flat ridge (0.25 px) keeps the facets off the key's mirror angle, and the enamel has
            // no clear coat (its white sheen over the red read coral, about 252/90/79), so the tip
            // reads red. It ends 1.6 px wide, not in a hairline point.
            tip_blade(r),
            vec![
                // Signal red (board #E0262B): a matte paint with a weak specular, so the key
                // does not wash it towards coral as the enamel's sheen did (v3.6 205,75,75).
                mat::matte([0.42, 0.004, 0.006])
                    .rough(0.75)
                    .set("ior", 1.1)
                    .named("tip_red"),
                mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
                m::wall(),
            ],
        ),
    ];
    let cap = vec![
        Part::dome(
            "gear_cap",
            [0.0, 0.0],
            6.0,
            g::HUB - 3.0,
            4.0,
            3.0,
            [
                mat::spun([0.03, 0.034, 0.04]).rough(0.3).named("cap_gunmetal"),
                m::wall(),
            ],
        ),
        // The polished rim: a round-topped ring the key runs round ("a dark cap with a bright
        // rim"; v2's chamfer was the dome's vertical collar, invisible from above).
        Part::ring(
            "gear_cap_rim",
            [0.0, 0.0],
            6.0,
            g::HUB - 4.0,
            g::HUB,
            4.6,
            mat::polished([0.16, 0.165, 0.175])
                .rough(0.22)
                .named("cap_rim_polished"),
        ),
    ];
    vec![
        Sprite {
            file: "needle",
            size: 2.0 * (0.95 * r + 6.0),
            what: "the tapered milled aluminium needle (9 px at the base) with its 13 px red tip",
            parts: needle,
        },
        Sprite {
            file: "gear_cap",
            size: 2.0 * (g::HUB + 6.0),
            what: "the dark gunmetal spun Ø200 gear cap over the hub with a polished rim (drawn above the needle)",
            parts: cap,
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
        let mut im = img::box_down(&img::load(path)?.to_channels(4), MASTER_SCALE.round().max(1.0) as usize);
        // Static parts roll their baked highlights off from 0.1 to under 0.195 (0.2 after 8-bit
        // rounding), so every glint's own p95 stays at or under 0.2 (Lead · Design, 2026-12-15);
        // the needle is live and exempt from that rule, but its milled blade rolls off from 0.45
        // to under 0.8 so no key bakes it to flat white (plates v3.3 to v3.5 clipped half of it).
        let cap = if file == "needle" {
            img::cap_highlights(&mut im, 0.45, 0.8);
            ", blade highlights rolled off under 0.8"
        } else {
            img::cap_highlights(&mut im, 0.1, 0.195);
            ", highlights rolled off under 0.2"
        };
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\t50_floodlit\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1{cap}) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0)
        ));
    }
    Ok(())
}

/// Builds the pod plate and the sprites, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("t50_floodlit")?;
    let mut rows = Vec::new();
    let plate = plate_scene();
    println!("  blender pod plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep(
        ctx,
        &plate,
        &out,
        "plate_cockpit",
        "the cockpit pod plate v3 (board v4.1): satin black pod with a knurl lip of straight radial reeds open over the scale gap, dark machined bezel with two smoked lamp lenses, near-black satin face, oil lens, two panes (satin hood with an arched brow, vents, keyline lip, screen recess)",
        &mut rows
    )?;
    for sp in sprites() {
        let mut sc = Scene::new(
            &format!("t50_{}", sp.file),
            Frame::square(0.0, 0.0, sp.size).scaled(MASTER_SCALE),
        );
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
    // The face's sunburst is not a render: the cluster's own test writes it from board v4.1's
    // ray table, so the build only lists it.
    let sun = ctx.abs(&format!("{DIR}/sunburst.png"));
    let sun_kb = std::fs::metadata(&sun).map_or(0, |m| m.len() / 1024);
    rows.push(format!(
        "| `sunburst.png` | grey multiply mask, straight alpha | 512x512 | {sun_kb} KB | `T50_WRITE_SUNBURST=1 cargo test -p fh6-clusters --lib the_sunburst_asset_matches_its_generator` (board v4.1's gen41.mjs ray table and circular grain, no seed) | MIT (fh6-clusters) | the face's sunburst rays, multiplied over the lamps' flood |"
    ));
    let mut md = String::from(
        "# T50Floodlit assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (recipe `tools/asset-forge/src/recipes/t50_floodlit.rs`, plate v2 from board v4.1). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n"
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
    fn everything_fits_the_envelope() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        for side in [-1.0_f32, 1.0] {
            for o in [pane(side, 10.0), hood(side)] {
                assert!(o.area() > 0.0);
                let (x0, y0, x1, y1) = o.bounds();
                assert!(
                    x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
                    "{x0} {y0} {x1} {y1}"
                );
            }
        }
        assert!(g::C[1] - g::POD > ey && g::C[1] + g::POD < ey + eh);
    }

    #[test]
    fn the_pane_edge_clears_the_pod() {
        for side in [-1.0_f32, 1.0] {
            for p in pane(side, 0.0).points {
                let d = ((p[0] - g::C[0]).powi(2) + (p[1] - g::C[1]).powi(2)).sqrt();
                assert!(d >= g::POD - 1.0, "{p:?} at {d}");
            }
        }
    }

    #[test]
    fn the_scene_and_sprites_are_complete() {
        let sc = plate_scene();
        assert!(sc.parts.len() > 30, "{}", sc.parts.len());
        // No leather or carbon left (board v4.1, the real car), and no plain band over the gap.
        assert!(sc.parts.iter().all(|p| p.name != "knurl_gap"));
        for p in &sc.parts {
            assert!(!p.name.contains("frame"), "{}", p.name);
        }
        // The knurl stays open over the scale's gap.
        let [_, _, gap0, gap1] = g::KNURL;
        assert!((gap1 - gap0 - (360.0 - g::SWEEP)).abs() < 1e-3);
        assert_eq!(sprites().len(), 2);
    }

    #[test]
    fn the_lamp_lenses_sit_in_the_bezel() {
        let [cx, cy] = g::C;
        for (a0, a1) in [(-53.0_f32, -15.0_f32), (45.0, 79.0)] {
            let o = lens(a0, a1, g::LENS[0], g::LENS[1]);
            assert!(o.area() > 0.0);
            for p in &o.points {
                let d = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
                assert!(d > g::LENS[0] - 0.5 && d < g::LENS[1] + 0.5, "{p:?} at {d}");
            }
        }
    }

    #[test]
    fn the_needle_tapers_without_a_hairline() {
        let r = g::R;
        let n = needle_blade([-12.0, g::HUB, 0.89 * r], [3.4, 4.5, 1.6], 1.2);
        // 9 px where it leaves the cap, 3.2 px where the red tip takes over.
        assert!((n.verts[5][0] - n.verts[3][0] - 9.0).abs() < 1e-3);
        assert!((n.verts[2][0] - n.verts[0][0] - 3.2).abs() < 1e-3);
        assert_eq!(n.faces.len(), n.mats.len());
        // The red tip: 3.2 px where it takes over, 1.6 px at its end (no hairline point).
        let t = tip_blade(r);
        assert!((t.verts[8][0] - t.verts[6][0] - 3.2).abs() < 1e-3);
        assert!((t.verts[2][0] - t.verts[0][0] - 1.6).abs() < 1e-3);
    }

    #[test]
    fn the_lamp_lens_is_a_dome_inside_its_outline() {
        let (a0, a1) = (45.0_f32, 79.0_f32);
        let d = lens_dome(a0, a1, g::LENS[0], g::LENS[1], 3.4);
        let (mid, hw) = (0.5 * (g::LENS[0] + g::LENS[1]), 0.5 * (g::LENS[1] - g::LENS[0]));
        // Every vertex lies within half a width of the centre arc (round ends included), and the
        // height falls from the crest to the edge.
        let c0 = polar(0.0, 0.0, mid, a0);
        let c1 = polar(0.0, 0.0, mid, a1);
        for v in &d.verts {
            let r = v[0].hypot(v[1]);
            let a = v[0].atan2(-v[1]).to_degrees();
            let to_arc = if (a0..=a1).contains(&a) {
                (r - mid).abs()
            } else {
                (v[0] - c0[0])
                    .hypot(v[1] - c0[1])
                    .min((v[0] - c1[0]).hypot(v[1] - c1[1]))
            };
            assert!(to_arc < hw + 0.05, "vertex {v:?} is {to_arc} px off the centre line");
            let s = (to_arc / hw).min(1.0);
            assert!((v[2] - 3.4 * (1.0 - s * s)).abs() < 0.05);
        }
        assert!(d.verts.iter().any(|v| (v[2] - 3.4).abs() < 1e-3));
        assert_eq!(d.faces.len(), d.mats.len());
        // The end caps meet the band: each cap's outer ring ends on the band's last station.
        let n = d.verts.len() as u32;
        assert!(d.faces.iter().flatten().all(|&i| i < n));
    }

    #[test]
    fn the_screen_recess_has_round_outer_corners() {
        for side in [-1.0_f32, 1.0] {
            let [pw, ph, pcy, pdx] = g::PANE;
            let outer = side * pdx + side * pw * 0.5;
            let o = pane(side, 0.0);
            // No point sits on the square corner; the arc's midpoint is 12 px (1 - 1/sqrt 2) in.
            for y in [pcy - ph * 0.5, pcy + ph * 0.5] {
                assert!(o
                    .points
                    .iter()
                    .all(|p| (p[0] - outer).abs() > 0.5 || (p[1] - y).abs() > 0.5));
            }
            let d = 12.0 * (1.0 - std::f32::consts::FRAC_1_SQRT_2);
            assert!(o.points.iter().any(|p| (p[0] - (outer - side * d)).abs() < 0.2));
        }
    }

    #[test]
    fn the_brow_arches_up_towards_the_pod() {
        for side in [-1.0_f32, 1.0] {
            let (ax, ex, by) = brow(side);
            assert!(by(ax) < by(ex), "the brow must rise towards the pod");
            assert!((ax - ex).abs() > 100.0);
        }
    }
}
