//! RevueltoCorsa's bespoke assets (`assets/clusters/revuelto_corsa/`, ledger
//! `assets/clusters/revuelto_corsa/ASSETS.md`): the static hardware under the live vectors, built
//! from the reviewed Penpot board v3.1 (page `07 · RevueltoCorsa`, R0 PASS 2026-12-16) for both
//! looks of the real Revuelto screen, Corsa (the arc and the Y) and Strada (the round dial and
//! the ")(" brackets).
//!
//! Order (texture first, Blender last):
//! - **ComfyUI:** one seamless 4096 px macro of bead-blasted dark anodised alloy
//!   ([`BEAD_BLAST`]), the satin grain of the hex tiles' faces. It drives `mat::forged`'s
//!   luminance-to-colour, metal and roughness mapping between two dark levels, so the tiles read as
//!   a real material at 1:1 and not as a flat procedural fill (asset check A11).
//! - **Blender (Cycles, ortho, 2 px per 4K px, box-filtered to 1:1):** one plate per look over
//!   the cockpit envelope:
//!   - the hex bowl of the real screen's background (ref_01, ref_05): raised hexagonal tiles
//!     with chamfered tops on a 2x2 twill web, laid out with the board's bowl mapping (cells
//!     grow and foreshorten toward the rim), and every tile's top tilted to the bowl's surface so
//!     the rig, not a painted gradient, lights the upper faces and leaves the lower lips dark;
//!   - the light-guide channels of the rev limiter (REV-LIMITER-SPEC: built into the frame):
//!     clear PMMA rods, unlit, in polished black-chrome channels, along the Y's chamfers and the
//!     crown (Corsa) or the brackets and the crown ring (Strada). The kit draws their light;
//!   - the two knurled mode rotors at the bottom edge, the pedal and power slots in black glass,
//!     the G puck's ring, and in Strada the dial's piano-black face in a black-chrome ring and
//!     the two side gauge wells.
//!
//!   The bowl's centre fades to black under the gear (the board's vignette) after the render,
//!   and the build refuses a plate whose static light breaks the 0.20 cap (RL18).
//!
//! The crown light guide sits 28 px outside the Corsa arc (the board drew it at 40 px, which
//! put its top edge 2 to 9 px above the cockpit envelope); the code draws the crown on the same
//! radius. The bowl is recessed: its rim is at the hardware's floor (z = 0) and its centre lies
//! below, so every channel, slot and ring stands above every tile.
//!
//! `cargo run --release -p asset-forge -- --masters revuelto_corsa build --set revuelto_corsa`
//! (hold the local lane's GPU lock). The scene is cached by its fingerprint.
use super::gt7_hood_pro::{file_name, key_azimuth, runtime_png, MASTER_SCALE, SAMPLES};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::Path;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/revuelto_corsa";
/// This dash's masters folder name on the FH6 drive.
const MASTERS_SUB: &str = "revuelto_corsa";

/// The cockpit anchor on the 4K screen; the board is drawn in screen px, the plate in local px.
const ANCHOR: [f32; 2] = [1920.0, 1835.0];

/// The ComfyUI macro of the tiles' faces. The prompt names only the surface finish.
const BEAD_BLAST: Recipe = Recipe {
    name: "revuelto_corsa_bead_blast",
    prompt: "extreme macro photograph of bead blasted dark graphite anodised aluminium, fine \
             uniform matte satin grain of tiny glass bead impact pits, a completely flat metal \
             surface filling the whole frame, top-down, even soft diffuse light, seamless \
             tileable texture, physically based material scan, neutral dark grey",
    negative: "machined lines, brushed streaks, scratches, dents, scuffs, screws, holes, edges, \
               corners, reflections, specular highlights, colour tint, rust, corrosion, dust, \
               fingerprints, fabric, leather pores, carbon weave, hexagons, gradient",
    seed: 67_101,
};
/// Size of the macro (master and the file Blender reads).
const TEXTURE_SIZE: usize = 4096;
/// One repeat of the macro across the tiles, in 4K px (wider than the largest tile by far, so
/// no two neighbouring tiles share a grain).
const TEXTURE_TILE: f32 = 900.0;

/// The look of one plate: Corsa or Strada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    /// The arc, the Y frame and the hex bowl round the gear.
    Corsa,
    /// The round dial, the ")(" brackets and the side gauges.
    Strada,
}

impl Look {
    fn tag(self) -> &'static str {
        match self {
            Look::Corsa => "corsa",
            Look::Strada => "strada",
        }
    }
}

// ---------- the board's geometry (screen px, from gen_v3.mjs v3.1)

/// The Corsa arc: radius and the screen y of its apex (centre straight below).
const ARC_R: f32 = 1486.0;
const ARC_APEX_Y: f32 = 1550.0;
/// The arc's numeral spacing runs over u ∈ [-1, 1], 525.5 px of screen x per unit.
const ARC_U_PX: f32 = 525.5;
/// The light guides' offset outside the arc (see the module notes) and where the Y's chamfers
/// meet it.
const CROWN_DR: f32 = 28.0;
const CHAMFER_U: f32 = 0.9;
/// The crown's half span (u) over the gear: it closes at the shift, strobes on the limiter.
const CROWN_U: f32 = 0.30;
/// The Y's chamfers start at the frame's shoulders.
const SHOULDER: [[f32; 2]; 2] = [[1212.0, 1700.0], [2628.0, 1700.0]];
/// The Corsa tyre bars: 44 px off the chamfer (R0 item 2), from 22 to 78 % of its length.
const TYRE_OFF: f32 = 44.0;
const TYRE_SPAN: [f32; 2] = [0.22, 0.78];

/// Strada: the dial's centre and radius, the brackets' hug radius and their ends.
const DIAL_C: [f32; 2] = [1920.0, 1800.0];
const DIAL_R: f32 = 262.0;
const BRACKET_R: f32 = 279.0;
/// Bracket angles from 12 o'clock, clockwise (the board's `pol`): the top straight meets the
/// ring at 55°, the hug ends at 125°, the crown runs to ±20°.
const BRACKET_TOP_DEG: f32 = 55.0;
const BRACKET_LOW_DEG: f32 = 125.0;
const BRACKET_TIP: [f32; 2] = [355.0, 1557.0];
const BRACKET_FOOT: [f32; 2] = [330.0, 2045.0];
/// The side gauge wells (G left, power right): centre and radius.
const WELLS: [([f32; 2], f32); 2] = [([1468.0, 1772.0], 118.0), ([2372.0, 1772.0], 118.0)];

/// The hex bowl: cell radius before the bowl's magnification, the bowl's centre per look and
/// its normalising radii, the screen box it fills, and the vignette that fades its centre.
const CELL_R: f32 = 15.0;
const BOWL_NORM: [f32; 2] = [640.0, 250.0];
const BOWL_BOX: [f32; 4] = [1196.0, 1500.0, 2644.0, 2090.0];
const VIG_C: [f32; 2] = [1920.0, 1820.0];
const VIG_R: [f32; 2] = [650.0, 300.0];
const VIG_EDGE: [f32; 2] = [0.40, 0.62];
/// The bowl's slope (the board lit each cell by a normal leaning 0.9 toward the centre; the
/// tops here lean at most about 11° at the rim, so the shadows of the hardware stay short) and
/// its radii.
const BOWL_SLOPE: f32 = 0.2;
const BOWL_SLOPE_R: [f32; 2] = [720.0, 320.0];
/// A tile: its radius over the cell, the top's share of it (the rest is the chamfer), its
/// height above the web.
const TILE_SHARE: f32 = 0.90;
const TILE_TOP: f32 = 0.80;
const TILE_H: f32 = 3.0;

/// The light-guide channels: channel and rod widths, heights.
const CHANNEL_W: f32 = 12.0;
const ROD_W: f32 = 7.0;
const CHANNEL_H: f32 = 3.0;
const ROD_H: f32 = 3.0;

/// The mode rotors: centres (screen x) per look, the screen y of their axis, radius.
const ROTOR_Y: f32 = 2074.0;
const ROTORS_CORSA: ([f32; 2], f32) = ([1648.0, 2192.0], 96.0);
const ROTORS_STRADA: ([f32; 2], f32) = ([1460.0, 2380.0], 78.0);

/// The pedal slots (THR left, BRK right): x, top and bottom y, width.
const PEDAL_X: [f32; 2] = [1240.0, 2600.0];
const PEDAL_Y: [f32; 2] = [1735.0, 1985.0];
const SLOT_W: f32 = 14.0;
/// The Corsa power bar's slot (x, y, width, height) and the G puck's ring (centre, radius).
const POWER_SLOT: [f32; 4] = [2256.0, 1930.0, 278.0, 17.0];
const G_RING: ([f32; 2], f32) = ([1490.0, 1902.0], 56.0);

/// Static light cap for the plate (RL18): the 95th percentile of relative luminance over the
/// lit pixels.
const STATIC_CAP: f32 = 0.20;

/// The plate's frame: the cockpit envelope.
fn plate_frame() -> Frame {
    let [x, y, w, h] = frame::COCKPIT.envelope;
    Frame::rect(x, y, w, h).scaled(MASTER_SCALE)
}

/// Screen px to local px round the anchor.
fn local(p: [f32; 2]) -> [f32; 2] {
    [p[0] - ANCHOR[0], p[1] - ANCHOR[1]]
}

/// A point `dr` px outside the Corsa arc at `u` (screen px).
fn on_arc(u: f32, dr: f32) -> [f32; 2] {
    let ang = ((ARC_U_PX * u) / ARC_R).clamp(-1.0, 1.0).asin();
    let cy = ARC_APEX_Y + ARC_R;
    [ANCHOR[0] + (ARC_R + dr) * ang.sin(), cy - (ARC_R + dr) * ang.cos()]
}

/// A point at `deg` (from 12 o'clock, clockwise) and radius `r` round `c` (screen px).
fn polar(c: [f32; 2], deg: f32, r: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [c[0] + r * a.sin(), c[1] - r * a.cos()]
}

/// Samples `n + 1` points along the Corsa arc from `u0` to `u1` at `dr`.
fn arc_points(u0: f32, u1: f32, dr: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| on_arc(u0 + (u1 - u0) * i as f32 / n as f32, dr))
        .collect()
}

/// Samples `n + 1` points on the circle round `c` from `d0` to `d1` degrees.
fn ring_points(c: [f32; 2], r: f32, d0: f32, d1: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| polar(c, d0 + (d1 - d0) * i as f32 / n as f32, r))
        .collect()
}

/// A band `w` px wide along an open polyline (screen px in, local px out), flat ends, mitred
/// joints (the polylines here bend by a degree or two per step).
fn band(points: &[[f32; 2]], w: f32) -> Outline {
    let n = points.len();
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    for i in 0..n {
        let a = points[i.saturating_sub(1)];
        let b = points[(i + 1).min(n - 1)];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (nx, ny) = (-dy / len * w * 0.5, dx / len * w * 0.5);
        let p = local(points[i]);
        left.push([p[0] + nx, p[1] + ny]);
        right.push([p[0] - nx, p[1] - ny]);
    }
    right.reverse();
    left.extend(right);
    // CCW with y down: make the signed area positive in the library's sense.
    let mut o = Outline { points: left };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// A light-guide: a polished black-chrome channel with an unlit clear PMMA rod in it.
fn guide(s: &mut Scene, name: &str, points: &[[f32; 2]]) {
    s.add(Part::extrude(
        &format!("{name}_channel"),
        band(points, CHANNEL_W),
        0.0,
        CHANNEL_H,
        1.0,
        channel_chrome(),
    ));
    s.add(Part::extrude(
        &format!("{name}_rod"),
        band(points, ROD_W),
        CHANNEL_H,
        ROD_H,
        ROD_H * 0.5,
        rod_pmma(),
    ));
}

/// The channels' polished black chrome.
fn channel_chrome() -> Mat {
    mat::polished(metal::BLACK_CHROME).named("rc_channel_chrome")
}

/// The light-guide rods: clear PMMA, unlit (the kit draws the light inside them).
fn rod_pmma() -> Mat {
    mat::led_cap([0.92, 0.92, 0.94], 0.0).named("rc_rod_pmma")
}

/// The black-glass slots.
fn slot_glass() -> Mat {
    mat::piano_black().named("rc_slot_glass")
}

/// The tiles' satin graphite: the macro's luminance between two dark levels.
fn tile_mat(texture: &Path) -> Mat {
    mat::forged(&texture.to_string_lossy(), TEXTURE_TILE)
        .named("rc_tile_graphite")
        .set("dark", 0.030)
        .set("light", 0.075)
        .set("sparkle", 0.55)
        .set("rough", 0.46)
        .set("coat", 0.25)
        .set("coat_rough", 0.30)
}

/// The web between the tiles: a fine 2x2 twill (ref_01's under-pattern), dark.
fn web_mat() -> Mat {
    mat::carbon(4.0).named("rc_web_twill")
}

/// The bowl's centre for a look (screen px).
fn bowl_centre(look: Look) -> [f32; 2] {
    match look {
        Look::Corsa => [1920.0, 1830.0],
        Look::Strada => [1920.0, 1800.0],
    }
}

/// The vignette over the bowl (0 at the centre under the gear, 1 from the rim in), the board's.
fn vignette(p: [f32; 2]) -> f32 {
    let d = ((p[0] - VIG_C[0]) / VIG_R[0]).hypot((p[1] - VIG_C[1]) / VIG_R[1]);
    ((d - VIG_EDGE[0]) / VIG_EDGE[1]).clamp(0.0, 1.0)
}

/// The paraboloid of the bowl at a screen point (0 at the centre, rising toward the rim).
fn bowl_rise(p: [f32; 2]) -> f32 {
    let dx = (p[0] - VIG_C[0]) / BOWL_SLOPE_R[0];
    let dy = (p[1] - VIG_C[1]) / BOWL_SLOPE_R[1];
    0.5 * BOWL_SLOPE * (dx * dx * BOWL_SLOPE_R[0] + dy * dy * BOWL_SLOPE_R[1])
}

/// How deep the bowl goes: its rise at the farthest corner of the box it fills, padded by the
/// largest tile (a tile centred inside the box can reach past it).
fn bowl_depth() -> f32 {
    let pad = CELL_R * (0.70 + 0.42 * 1.5 * 1.5) * TILE_SHARE;
    let [x0, y0, x1, y1] = [
        BOWL_BOX[0] - pad,
        BOWL_BOX[1] - pad,
        BOWL_BOX[2] + pad,
        BOWL_BOX[3] + pad,
    ];
    [[x0, y0], [x1, y0], [x0, y1], [x1, y1]]
        .iter()
        .map(|p| bowl_rise(*p))
        .fold(0.0, f32::max)
}

/// The bowl's surface at a screen point: z = 0 at the deepest rim corner, below it elsewhere.
fn bowl_z(p: [f32; 2]) -> f32 {
    bowl_rise(p) - bowl_depth() - TILE_H
}

/// One tile's centre and radius in the bowl, the board's mapping (cells grow toward the rim
/// and foreshorten along the bowl's radius), as the screen px of its six corners at `share` of
/// the cell.
fn tile_corners(c: [f32; 2], qx: f32, qy: f32, share: f32) -> Option<[[f32; 2]; 6]> {
    let rho = (qx / BOWL_NORM[0]).hypot(qy / BOWL_NORM[1]).min(1.5);
    let m = 0.70 + 0.42 * rho * rho;
    let (px, py) = (c[0] + qx * m, c[1] + qy * m * 0.96);
    if px < BOWL_BOX[0] || px > BOWL_BOX[2] || py < BOWL_BOX[1] || py > BOWL_BOX[3] {
        return None;
    }
    if vignette([px, py]) < 0.05 {
        return None;
    }
    let th = (py - VIG_C[1]).atan2((px - VIG_C[0]) * 0.46);
    let sr = 1.0 - 0.16 * rho.clamp(0.0, 1.0);
    let (co, si) = (th.cos(), th.sin());
    let mm = [
        co * co * sr + si * si,
        co * si * (sr - 1.0),
        co * si * (sr - 1.0),
        si * si * sr + co * co,
    ];
    let r = CELL_R * m * share;
    let mut out = [[0.0; 2]; 6];
    for (i, o) in out.iter_mut().enumerate() {
        let a = core::f32::consts::FRAC_PI_3 * i as f32;
        let (ux, uy) = (r * a.cos(), r * a.sin());
        *o = [px + mm[0] * ux + mm[1] * uy, py + (mm[2] * ux + mm[3] * uy) * 0.96];
    }
    Some(out)
}

/// The hex bowl as one mesh: every tile a chamfered hexagonal frustum whose base and top
/// follow the bowl's surface. Slot 0 = the tops, slot 1 = the chamfers and walls.
fn hex_bowl(look: Look) -> Mesh {
    let c = bowl_centre(look);
    let (w, h) = (1.5 * CELL_R, 3.0_f32.sqrt() * CELL_R);
    let mut mesh = Mesh {
        smooth: false,
        ..Mesh::default()
    };
    for col in -44_i32..=44 {
        let qx = col as f32 * w;
        let mut qy = -16.0 * h + if col.rem_euclid(2) == 1 { h * 0.5 } else { 0.0 };
        while qy <= 16.0 * h {
            if let (Some(base), Some(top)) = (
                tile_corners(c, qx, qy, TILE_SHARE),
                tile_corners(c, qx, qy, TILE_SHARE * TILE_TOP),
            ) {
                let i0 = mesh.verts.len() as u32;
                for p in &base {
                    let l = local(*p);
                    mesh.verts.push([l[0], l[1], bowl_z(*p)]);
                }
                for p in &top {
                    let l = local(*p);
                    mesh.verts.push([l[0], l[1], bowl_z(*p) + TILE_H]);
                }
                mesh.faces.push((0..6).map(|k| i0 + 6 + k).collect());
                mesh.mats.push(0);
                for k in 0..6_u32 {
                    let k1 = (k + 1) % 6;
                    mesh.faces.push(vec![i0 + k, i0 + k1, i0 + 6 + k1, i0 + 6 + k]);
                    mesh.mats.push(1);
                }
            }
            qy += h;
        }
    }
    mesh
}

/// The bowl's web: the twill floor the tiles stand on, a slab over the envelope that follows
/// no slope (the tiles' bases carry the bowl; the floor is far below the key's grazing angle).
fn web(s: &mut Scene) {
    let [x, y, w, h] = frame::COCKPIT.envelope;
    s.add(Part::extrude(
        "web",
        Outline::rrect(x + w * 0.5, y + h * 0.5, w, h, 0.0, 4),
        -bowl_depth() - TILE_H - 2.0,
        2.0,
        0.0,
        web_mat(),
    ));
}

/// A rotor half visible at the bottom edge: knurled ring, spun cap.
fn rotor(s: &mut Scene, name: &str, x: f32, r: f32) {
    let c = local([x, ROTOR_Y]);
    s.add(Part::ring(
        &format!("{name}_knurl"),
        c,
        0.0,
        r - 14.0,
        r,
        8.0,
        mat::knurled(metal::GUNMETAL, 5.0, true).named("rc_rotor_knurl"),
    ));
    s.add(Part::face(
        &format!("{name}_cap"),
        c,
        0.0,
        r - 14.0,
        mat::spun([0.06, 0.06, 0.065]).named("rc_rotor_cap"),
    ));
}

/// A slot `[x, y, w, h]` in screen px, black glass in a black-chrome lip.
fn slot(s: &mut Scene, name: &str, r: [f32; 4]) {
    let c = local([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5]);
    let rad = r[2].min(r[3]) * 0.5;
    s.add(Part::extrude(
        &format!("{name}_lip"),
        Outline::rrect(c[0], c[1], r[2] + 4.0, r[3] + 4.0, rad + 2.0, 8),
        0.0,
        2.0,
        0.8,
        channel_chrome(),
    ));
    s.add(Part::extrude(
        &format!("{name}_glass"),
        Outline::rrect(c[0], c[1], r[2], r[3], rad, 8),
        2.0,
        0.5,
        0.3,
        slot_glass(),
    ));
}

/// The plate of one look.
pub(crate) fn plate(look: Look, texture: &Path) -> Scene {
    let mut s = Scene::new(&format!("revuelto_corsa_plate_{}", look.tag()), plate_frame());
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    web(&mut s);
    s.add(Part::mesh(
        "hex_bowl",
        [0.0, 0.0],
        0.0,
        hex_bowl(look),
        vec![
            tile_mat(texture),
            tile_mat(texture).named("rc_tile_chamfer").set("light", 0.05),
        ],
    ));
    for (i, x) in PEDAL_X.iter().enumerate() {
        let name = if i == 0 { "slot_thr" } else { "slot_brk" };
        slot(
            &mut s,
            name,
            [x - SLOT_W * 0.5, PEDAL_Y[0], SLOT_W, PEDAL_Y[1] - PEDAL_Y[0]],
        );
    }
    match look {
        Look::Corsa => corsa(&mut s),
        Look::Strada => strada(&mut s),
    }
    s
}

/// Corsa: the Y's chamfer guides, the crown, the tyre slots, the power slot, the G ring and the
/// rotors.
fn corsa(s: &mut Scene) {
    for (i, a) in SHOULDER.iter().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let b = on_arc(side * CHAMFER_U, CROWN_DR);
        guide(s, &format!("chamfer_{i}"), &[*a, b]);
        // The arm along the keyline from the chamfer to the crown (lit at stages 2 and 3).
        guide(
            s,
            &format!("arm_{i}"),
            &arc_points(side * CHAMFER_U, side * CROWN_U, CROWN_DR, 40),
        );
        // The tyre bar's slot on its own track, outside the chamfer.
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        let (nx, ny) = (-uy * side, -ux.abs());
        let at = |t: f32| [a[0] + dx * t + nx * TYRE_OFF, a[1] + dy * t + ny * TYRE_OFF];
        let pts = [at(TYRE_SPAN[0]), at(TYRE_SPAN[1])];
        s.add(Part::extrude(
            &format!("tyre_slot_{i}"),
            band(&pts, 13.0),
            0.0,
            2.0,
            0.8,
            channel_chrome(),
        ));
        s.add(Part::extrude(
            &format!("tyre_glass_{i}"),
            band(&pts, 9.0),
            2.0,
            0.5,
            0.3,
            slot_glass(),
        ));
    }
    guide(s, "crown", &arc_points(-CROWN_U, CROWN_U, CROWN_DR, 30));
    slot(s, "slot_power", POWER_SLOT);
    let (gc, gr) = G_RING;
    s.add(Part::ring(
        "g_ring",
        local(gc),
        0.0,
        gr - 3.0,
        gr + 3.0,
        3.0,
        mat::polished(metal::GUNMETAL).named("rc_g_ring"),
    ));
    let (xs, r) = ROTORS_CORSA;
    rotor(s, "rotor_mode", xs[0], r);
    rotor(s, "rotor_power", xs[1], r);
}

/// Strada: the dial's face and ring, the brackets and the crown ring, the side wells and the
/// rotors.
fn strada(s: &mut Scene) {
    let dc = local(DIAL_C);
    s.add(Part::face(
        "dial_face",
        dc,
        0.5,
        DIAL_R,
        mat::piano_black().named("rc_dial_face"),
    ));
    s.add(Part::ring(
        "dial_ring",
        dc,
        0.0,
        DIAL_R,
        DIAL_R + 8.0,
        4.0,
        mat::polished(metal::BLACK_CHROME).named("rc_dial_ring"),
    ));
    for (i, side) in [-1.0_f32, 1.0].iter().enumerate() {
        let tip = [ANCHOR[0] + side * BRACKET_TIP[0], BRACKET_TIP[1]];
        let foot = [ANCHOR[0] + side * BRACKET_FOOT[0], BRACKET_FOOT[1]];
        let top = polar(DIAL_C, side * BRACKET_TOP_DEG, BRACKET_R);
        let low = polar(DIAL_C, side * BRACKET_LOW_DEG, BRACKET_R);
        guide(s, &format!("bracket_top_{i}"), &[tip, top]);
        guide(
            s,
            &format!("bracket_hug_{i}"),
            &ring_points(DIAL_C, BRACKET_R, side * BRACKET_TOP_DEG, side * BRACKET_LOW_DEG, 40),
        );
        guide(s, &format!("bracket_low_{i}"), &[low, foot]);
        guide(
            s,
            &format!("bracket_up_{i}"),
            &ring_points(DIAL_C, BRACKET_R, side * BRACKET_TOP_DEG, side * 20.0, 30),
        );
    }
    guide(s, "crown", &ring_points(DIAL_C, BRACKET_R, -20.0, 20.0, 24));
    for (i, (c, r)) in WELLS.iter().enumerate() {
        let lc = local(*c);
        s.add(Part::face(
            &format!("well_{i}"),
            lc,
            0.0,
            *r,
            mat::piano_black().named("rc_well"),
        ));
        s.add(Part::ring(
            &format!("well_ring_{i}"),
            lc,
            0.0,
            *r,
            r + 5.0,
            3.0,
            mat::polished(metal::BLACK_CHROME).named("rc_well_ring"),
        ));
    }
    let (xs, r) = ROTORS_STRADA;
    rotor(s, "rotor_mode", xs[0], r);
    rotor(s, "rotor_power", xs[1], r);
}

/// Fades the bowl's centre to black (the board's vignette), in place, on a 1:1 plate (straight
/// alpha, sRGB): only the bowl's own area, so the hardware round the gear keeps its light.
fn fade_centre(p: &mut Img) {
    let [ex, ey, _, _] = frame::COCKPIT.envelope;
    for y in 0..p.h {
        for x in 0..p.w {
            let screen = [ANCHOR[0] + ex + x as f32 + 0.5, ANCHOR[1] + ey + y as f32 + 0.5];
            let v = vignette(screen);
            if v >= 1.0 {
                continue;
            }
            let k = v * v * (3.0 - 2.0 * v);
            for ch in 0..3 {
                let lin = img::srgb_decode(p.get(x, y, ch)) * k;
                p.set(x, y, ch, img::srgb_encode(lin));
            }
        }
    }
}

/// The 95th percentile of relative luminance over the lit pixels of a plate.
fn static_p95(p: &Img) -> f32 {
    let mut l: Vec<f32> = Vec::with_capacity(p.w * p.h);
    for y in 0..p.h {
        for x in 0..p.w {
            let a = if p.c > 3 { p.get(x, y, 3) } else { 1.0 };
            let lum = a
                * (0.2126 * img::srgb_decode(p.get(x, y, 0))
                    + 0.7152 * img::srgb_decode(p.get(x, y, 1))
                    + 0.0722 * img::srgb_decode(p.get(x, y, 2)));
            if lum > 0.004 {
                l.push(lum);
            }
        }
    }
    if l.is_empty() {
        return 0.0;
    }
    l.sort_by(f32::total_cmp);
    l[((l.len() - 1) as f32 * 0.95) as usize]
}

/// Copies a master into the dash's masters folder (`sub` = the job).
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// Collapses runs of whitespace (prompts in the ledger).
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Builds the set: the macro, then both plates at three key azimuths.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("revuelto_corsa")?;
    let tex_dir = scratch.join("textures");
    let masters = ctx
        .paths
        .masters
        .clone()
        .or_else(|| crate::lane::masters_dir(MASTERS_SUB).ok());
    let mut rows: Vec<String> = Vec::new();

    // 1. ComfyUI: the tiles' bead-blast macro.
    let macro_tex = texture::make_texture(&ctx.paths, &BEAD_BLAST, TEXTURE_SIZE, &tex_dir)?;
    if let Some(m) = &masters {
        copy_master(m, "comfyui", &macro_tex)?;
    }
    rows.push(format!(
        "| (no runtime file: rendered into `plate_*`) | seamless bead-blast texture | {s}x{s} | master | comfyui:revuelto_corsa::BEAD_BLAST (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the hex tiles' satin graphite (`mat::forged` levels 0.030..0.075, one repeat per {TEXTURE_TILE} px). Master `{file}` |",
        s = TEXTURE_SIZE,
        seed = BEAD_BLAST.seed,
        prompt = squash(BEAD_BLAST.prompt),
        file = file_name(&macro_tex),
    ));

    // 2. Blender: one plate per look, three key azimuths each.
    for look in [Look::Corsa, Look::Strada] {
        let scene = plate(look, &macro_tex);
        let out = scene.render(&ctx.paths, &scratch.join(format!("plate_{}", look.tag())))?;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("plate_{}_{i}.png", look.tag());
            let path = out_dir.join(&name);
            runtime_png(beauty, &path)?;
            let mut p = img::load(&path)?;
            fade_centre(&mut p);
            let p95 = static_p95(&p);
            if p95 > STATIC_CAP {
                return Err(tool_err(
                    "revuelto_corsa",
                    format!("{name}: static light p95 {p95:.3} is over the {STATIC_CAP} cap (RL18)"),
                ));
            }
            let bytes = img::save_png(&p, &path, false, true)?;
            if let Some(m) = &masters {
                copy_master(m, &format!("blender_{}", look.tag()), beauty)?;
            }
            let az = key_azimuth(&scene, i);
            let (w, h) = (p.w, p.h);
            rows.push(format!(
                "| `{name}` | the {tag} look's static hardware: the hex bowl (raised chamfered tiles in bead-blast graphite on a twill web, tops on the bowl's surface, centre faded to black under the gear), the rev limiter's light-guide channels (clear PMMA rods in polished black chrome), the pedal{power} slots in black glass, the knurled mode rotors{extra}; key at {az}° (sRGB, straight alpha), static p95 {p95:.3} | {w}x{h} | {kb} KB | blender:hero (revuelto_corsa::plate, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate_{tag}/{master}` |",
                tag = look.tag(),
                power = if look == Look::Corsa { ", tyre and power" } else { "" },
                extra = if look == Look::Corsa { " and the G ring" } else { ", the dial's piano-black face in its ring and the two side wells" },
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
        }
    }

    let mut md = String::from(
        "# RevueltoCorsa assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters revuelto_corsa build --set revuelto_corsa` (recipe `tools/asset-forge/src/recipes/revuelto_corsa.rs`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bowl_has_tiles_and_leaves_the_centre_under_the_gear_empty() {
        for look in [Look::Corsa, Look::Strada] {
            let m = hex_bowl(look);
            let tiles = m.mats.iter().filter(|&&k| k == 0).count();
            assert!(tiles > 400, "{look:?}: {tiles} tiles");
            assert_eq!(m.faces.len(), tiles * 7);
            let c = local(VIG_C);
            for v in &m.verts {
                let d = (v[0] - c[0]).hypot(v[1] - c[1]);
                assert!(d > 100.0, "{look:?}: a tile corner {d} px from the bowl centre");
            }
        }
    }

    #[test]
    fn every_part_stays_inside_the_cockpit_envelope_band() {
        let [x, y, w, h] = frame::COCKPIT.envelope;
        for look in [Look::Corsa, Look::Strada] {
            let s = plate(look, Path::new("macro.png"));
            // Every tile below the hardware's floor, every part's top above it.
            let bowl = hex_bowl(look);
            assert!(bowl.verts.iter().all(|v| v[2] <= 0.0), "{look:?}: a tile above z = 0");
            assert!(s
                .parts
                .iter()
                .filter(|p| p.name != "hex_bowl" && p.name != "web")
                .all(|p| p.top() >= 0.0));
            // The guides: every channel point inside the envelope (the rotors' lower halves and
            // the web may run to its edges).
            let pts: Vec<[f32; 2]> = arc_points(-CHAMFER_U, CHAMFER_U, CROWN_DR, 60)
                .into_iter()
                .chain(ring_points(DIAL_C, BRACKET_R, -125.0, 125.0, 60))
                .map(local)
                .collect();
            for p in pts {
                assert!(p[0] >= x && p[0] <= x + w, "{look:?} x {p:?}");
                assert!(
                    p[1] - CHANNEL_W * 0.5 >= y,
                    "{look:?}: guide above the envelope at {p:?}"
                );
                assert!(p[1] <= y + h, "{look:?} y {p:?}");
            }
        }
    }

    #[test]
    fn the_tyre_slots_keep_off_the_chamfer_guide() {
        // The gap between the guide channel and the slot is at least 12 px (R0 item 2); the
        // slot sits outside the frame, away from the bowl.
        let gap = TYRE_OFF - CHANNEL_W * 0.5 - 13.0 * 0.5;
        assert!(gap >= 12.0, "{gap}");
    }

    #[test]
    fn the_vignette_is_black_at_the_gear_and_full_at_the_rim() {
        assert!(vignette([1920.0, 1820.0]) < 0.01);
        assert!(vignette([1250.0, 1600.0]) > 0.99);
    }
}
