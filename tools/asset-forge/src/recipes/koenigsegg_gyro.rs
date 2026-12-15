//! KoenigseggGyro's bespoke assets (`assets/clusters/koenigsegg_gyro/`, ledger
//! `assets/clusters/koenigsegg_gyro/ASSETS.md`), set `koenigsegg_gyro`, drawn from board v3 (R0 PASS,
//! Lead · Design 2026-12-15; generator and renders in `D:\FH6\dashes\koenigsegg_gyro\boards\v3\`).
//!
//! The Jesko SmartCluster: a screen in a polished frame that turns with the wheel while its round
//! core stays level (RESEARCH R2, R5), and the analogue G-meter in a chronograph-style housing
//! (R17). So the hardware splits in two:
//! - **G-meter plate (Blender, Cycles, the hero library):** the level hardware at 1:1 over the
//!   cockpit envelope: the G-meter's knurled steel housing, its polished bezel ring, the dark
//!   olive face, the pendulum's pivot boss and the cradle lug that ties it to the cluster's left
//!   flank. Rendered at the rest key and the two G-swing keys; the cluster blends them with
//!   lateral G.
//! - **Frame sprite (same studio, square ortho frame, pivot at the cluster centre):** the
//!   black chrome frame (v1.5) with a 24 px rounded shoulder that carries a reflected band moving with the key, a 6 px polished bright-metal chamfer band round its foot (the chrome slab sits below the body, so only its ring outside the body shows), a turned lip round the screen, the screen's black
//!   recess and the post below it. The cluster turns it with the frame angle (board v3: steer x
//!   0.1, clamped to +-4 degrees).
//!
//! Not here: the screen's content, the G-meter's ticks, "G" and pendulum (the kit draws them,
//! level), the "Jesko" script on the frame (a model name; the kit's logo zone carries the brand)
//! and the hood view (no hood board yet). Every surface is machined metal, so no ComfyUI texture
//! is needed. OLED: the frame is dark satin with a 3 px polished edge, and the plate is probed
//! against the 0.20 static cap (p95) before Asset check.
//!
//! `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro`
//! (local card, under the local GPU lock). The cluster draws its procedural hardware when the
//! files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{BezelSpec, Outline};
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/koenigsegg_gyro";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// Board v3's layout in local 4K px round the cockpit anchor (1920, 1835), y down
/// (`gen3.mjs`: `cluster(1920, 1812, 660, ..)`, `gmeter(1432, 1812, 88, ..)`).
mod g {
    /// Screen width and height (5:3).
    pub const W: f32 = 660.0;
    /// See [`W`].
    pub const H: f32 = 0.6 * W;
    /// The screen's corner radius.
    pub const SR: f32 = 0.03 * W;
    /// The frame: width, height, corner radius, and its centre's offset below the pivot.
    pub const BW: f32 = W * 1.12;
    /// See [`BW`].
    pub const BH: f32 = H + 0.13 * W;
    /// See [`BW`].
    pub const BR: f32 = 0.05 * W;
    /// See [`BW`] (by + bh / 2 - cy, with by = cy - H / 2 - 0.09 W).
    pub const BDY: f32 = -H * 0.5 - 0.09 * W + BH * 0.5;
    /// The post under the frame: width, height, and its centre's offset below the pivot.
    pub const PW: f32 = 0.25 * W;
    /// See [`PW`].
    pub const PH: f32 = 0.03 * W + 8.0;
    /// See [`PW`] (post top = frame bottom - 8).
    pub const PDY: f32 = BDY + BH * 0.5 - 8.0 + PH * 0.5;
    /// The G-meter: centre and face radius.
    pub const GC: [f32; 2] = [1432.0 - 1920.0, 1812.0 - 1835.0];
    /// See [`GC`].
    pub const GR: f32 = 88.0;
}

/// A closed outline wound like the library's (CCW, positive area).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// The cradle lug from the G-meter's lower right to the frame's left flank (board v3 `gmeter`).
fn lug() -> Outline {
    let ([x, y], r) = (g::GC, g::GR);
    outline(vec![
        [x + r * 0.55, y + r * 0.62],
        [x + r + 26.0, y + r * 0.40],
        [x + r + 26.0, y + r * 0.78],
        [x + r * 0.30, y + r * 0.98],
    ])
}

/// The materials.
mod m {
    use super::{mat, Mat};

    /// Polished bright steel: the frame's edge and the G-meter's bezel (RESEARCH R5).
    pub fn chrome() -> Mat {
        mat::polished([0.16, 0.162, 0.17]).rough(0.18).named("chrome")
    }
    /// The frame's body (and the post and lug): black chrome, as the real frame is polished metal
    /// (ref_01, ref_02); dark so its large faces stay under the 0.20 static cap.
    pub fn body() -> Mat {
        mat::polished([0.04, 0.041, 0.045])
            .rough(0.1)
            .named("frame_black_chrome")
    }
    /// The G-meter housing's knurl.
    pub fn knurl() -> Mat {
        mat::knurled([0.08, 0.082, 0.086], 5.0, false).named("housing_knurl")
    }
    /// The G-meter face: dark olive enamel, so the kit's lime ticks carry the colour.
    pub fn face() -> Mat {
        mat::matte([0.020, 0.026, 0.008]).named("gmeter_face")
    }
    /// Recess black (shading-free).
    pub fn recess() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// Walls in shadow.
    pub fn wall() -> Mat {
        mat::matte([0.010, 0.010, 0.011]).named("wall")
    }
}

/// The level plate: the G-meter's housing, bezel, face, pivot boss and cradle lug.
fn plate_scene() -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("koenigsegg_plate_cockpit", fr);
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let (c, r) = (g::GC, g::GR);
    sc.add(Part::extrude("lug", lug(), 0.0, 6.0, 1.6, m::body()));
    sc.add(Part::ring("housing", c, 0.0, r - 1.0, r + 7.0, 8.0, m::knurl()));
    let spec = BezelSpec {
        r_in: r * 0.86,
        r_out: r + 1.0,
        height: 10.0,
        drop: 2.0,
        chamfer_in: 2.5,
        chamfer_out: 2.0,
        fillet: 0.8,
        step: 0.0,
    };
    sc.add(Part::bezel(
        "bezel",
        c,
        0.0,
        spec,
        [
            m::chrome(),
            mat::spun([0.05, 0.052, 0.056]).named("bezel_top"),
            m::wall(),
            m::chrome(),
        ],
    ));
    sc.add(Part::face("face", c, 4.0, r * 0.86, m::face()));
    // The pendulum's pivot boss (the kit draws the arm and bob over it).
    sc.add(Part::dome(
        "pivot",
        [c[0], c[1] - r * 0.28],
        4.2,
        5.0,
        2.0,
        0.8,
        [m::chrome(), m::chrome()],
    ));
    sc
}

/// The frame sprite: a square ortho frame round the pivot at the origin, big enough for the
/// frame turned +-4 degrees.
fn frame_parts() -> Vec<Part> {
    use g::*;
    vec![
        Part::extrude(
            "post",
            Outline::rrect(0.0, PDY, PW, PH, 5.0, 4),
            -32.0,
            8.0,
            1.5,
            m::body(),
        ),
        Part::extrude(
            "post_edge",
            Outline::rrect(0.0, PDY, PW + 4.0, PH + 4.0, 7.0, 4),
            -33.0,
            8.5,
            1.8,
            m::chrome(),
        ),
        Part::extrude(
            "frame_edge",
            Outline::rrect(0.0, BDY, BW + 12.0, BH + 12.0, BR + 6.0, 8),
            -30.0,
            15.0,
            5.0,
            m::chrome(),
        ),
        Part::extrude(
            "frame",
            Outline::rrect(0.0, BDY, BW, BH, BR, 8),
            -19.0,
            30.0,
            24.0,
            m::body(),
        ),
        Part::extrude(
            "screen_lip",
            Outline::rrect(0.0, 0.0, W + 10.0, H + 10.0, SR + 5.0, 6),
            11.0,
            0.8,
            0.4,
            mat::spun([0.04, 0.042, 0.046]).named("screen_lip"),
        ),
        Part::extrude(
            "screen",
            Outline::rrect(0.0, 0.0, W, H, SR, 6),
            11.0,
            1.0,
            0.0,
            m::recess(),
        ),
    ]
}

/// The frame sprite's side: twice the farthest corner from the pivot, plus a margin.
fn frame_size() -> f32 {
    use g::*;
    let hx = BW * 0.5 + 5.0;
    let far_y = (BDY + BH * 0.5 + 5.0)
        .max(PDY + PH * 0.5 + 2.0)
        .max((BDY - BH * 0.5 - 5.0).abs());
    2.0 * (hx.hypot(far_y) + 8.0)
}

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
        // at or under 0.2 and the peak well under 0.35 (Lead · Design, 2026-12-15).
        img::cap_highlights(&mut im, 0.1, 0.195);
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1, highlights rolled off under 0.2) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0),
        ));
    }
    Ok(())
}

/// Builds the set: the level G-meter plate and the turning frame sprite.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("koenigsegg_gyro")?;
    let mut rows = Vec::new();
    let plate = plate_scene();
    println!("  blender G-meter plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep(
        ctx,
        &plate,
        &out,
        "plate_cockpit",
        "the level cockpit plate: the G-meter's knurled steel housing, polished bezel, dark olive face, pivot boss and the cradle lug to the frame's left flank",
        &mut rows,
    )?;
    let mut sc = Scene::new("koenigsegg_frame", Frame::square(0.0, 0.0, frame_size()));
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    for p in frame_parts() {
        sc.add(p);
    }
    println!("  blender sprite frame");
    let out = sc.render(&ctx.paths, &scratch.join("frame"))?;
    keep(
        ctx,
        &sc,
        &out,
        "frame",
        "the SmartCluster frame (turns with the wheel): black chrome body with a 24 px rounded shoulder whose reflected band moves with the key (v1.5, asset check 1), a 6 px polished bright-metal chamfer band round it, a turned lip round the screen, the screen's black recess and the post; pivot at the cluster centre",
        &mut rows,
    )?;
    let mut md = String::from(
        "# KoenigseggGyro assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro` (recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`, from board v3, the Jesko SmartCluster). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px) and holds the level G-meter hardware; the frame sprite is a square frame with the pivot at the cluster centre (local (0, -23)), turned by the cluster with the frame angle. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, frame sprite, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_g_meter_and_lug_fit_the_envelope() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        let (c, r) = (g::GC, g::GR + 7.0);
        assert!(c[0] - r > ex && c[1] - r > ey && c[1] + r < ey + eh, "{c:?}");
        let (x0, y0, x1, y1) = lug().bounds();
        assert!(lug().area() > 0.0);
        assert!(x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh);
        // The lug reaches the frame's left flank (board v3: the cradle ties the meter to the cluster).
        assert!((-g::BW * 0.5 - 30.0..-g::BW * 0.5 + 5.0).contains(&x1), "{x1}");
    }

    #[test]
    fn the_turned_frame_stays_in_the_envelope_and_in_its_sprite() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        let half = frame_size() * 0.5;
        let (s, co) = 4.0_f32.to_radians().sin_cos();
        for p in frame_parts() {
            if let crate::hero::part::Shape::Extrude { outline, .. } = &p.shape {
                for q in &outline.points {
                    for sg in [-1.0_f32, 1.0] {
                        let (x, y) = (q[0] * co - q[1] * s * sg, q[0] * s * sg + q[1] * co);
                        assert!(x.abs() < half && y.abs() < half, "{} {x} {y}", p.name);
                        // The cluster centre (the frame's pivot) is local (0, 1812 - 1835).
                        let (ax, ay) = (x, y + 1812.0 - 1835.0);
                        assert!(
                            ax > ex && ay > ey && ax < ex + ew && ay < ey + eh,
                            "{} {ax} {ay}",
                            p.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_scene_and_sprite_are_complete() {
        assert!(plate_scene().parts.len() >= 5);
        assert_eq!(frame_parts().len(), 6);
        assert!(frame_size() > g::BW);
    }
}
