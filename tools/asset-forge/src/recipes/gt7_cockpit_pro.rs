//! Gt7CockpitPro's bespoke assets (`assets/clusters/gt7_cockpit_pro/`, ledger
//! `assets/clusters/gt7_cockpit_pro/ASSETS.md`): the physical hardware of the cockpit meter,
//! built from the reviewed Penpot board (page `07 · Gt7CockpitPro`, round 10: the arch ticks
//! widened to 9 px at r6 and the 14 px static rim of r10) in the same materials as `Gt7HoodPro`'s plate, so the two
//! views read as one instrument.
//!
//! - **The hardware plate (Blender, Cycles):** every static part in one plate registered to the
//!   cockpit envelope (local px round the anchor (1920, 1835)): the arch's black-glass carrier on
//!   a polished black-chrome plinth with 95 radial smoked LED lenses, the steering rail with its
//!   notch and stops, the brake and throttle slots, the G puck's concave black-glass dish in a polished
//!   ring, and the SLIDE lamp's domed black-glass lens in its ring. The live parts (the lit LEDs,
//!   the digits, the steering dot, the pedal fills, the G dot, the lamp's light) are the cluster's
//!   vectors over it. Rendered orthographic at 2 px per 4K px at the virtual light's rest azimuth
//!   and its swing, then box-filtered to 1:1, with `Gt7HoodPro`'s band rig and materials.
//!
//! `cargo run --release -p asset-forge -- --masters gt7_cockpit_pro build --set gt7_cockpit_pro`
//! (hold the local lane's GPU lock). The scene is cached by its fingerprint.
use super::gt7_hood_pro::{
    arc_band, band_rig, black_chrome, black_glass, file_name, key_azimuth, runtime_png, slab, smoked_lens,
    MASTER_SCALE, SAMPLES,
};
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Outline, Profile};
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::PathBuf;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/gt7_cockpit_pro";

/// The plate's frame (local px round the cockpit anchor): the whole 1440 x 560 envelope.
const PLATE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];

/// The arch (board: a circle of outer radius 1126 centred (720, 1166) in the envelope, so (0, 846)
/// local): centre, the ticks' outer radius and length, the half angle and the tick count.
const ARCH_C: [f32; 2] = [0.0, 846.0];
const ARCH_R: f32 = 1126.0;
const TICK_LEN: f32 = 30.0;
const HALF_DEG: f32 = 33.4;
const TICKS: usize = 95;
/// Each lens: width (9 px at the r6 review, gaps about half a tick), corner radius, height and
/// rounded edge above the carrier.
const TICK_W: f32 = 9.0;
const TICK_R: f32 = 4.5;
const LENS_H: f32 = 2.0;
const LENS_BEVEL: f32 = 2.0;
/// The carrier runs this far past the end ticks and this far round them radially; the plinth
/// shows this far round the carrier.
const CARRIER_OVER_DEG: f32 = 1.1;
const CARRIER_PAD: f32 = 5.0;
const PLINTH: f32 = 4.0;
/// Heights and rounded edges (px), as `Gt7HoodPro`'s bar.
const PLINTH_H: f32 = 4.0;
const PLINTH_BEVEL: f32 = 3.5;
const CARRIER_H: f32 = 8.0;
const CARRIER_BEVEL: f32 = 6.0;

/// The arch's static rim (board r10: a 14 px line on the circle of radius 1087 round the arch's
/// centre, half-angle 33.9°): a brushed-steel lip under the lenses, the one lit metal edge of the
/// arch, so the scale reads as print at idle. Radius, width, half angle, height and rounded edge.
const RIM_R: f32 = 1087.0;
const RIM_W: f32 = 14.0;
const RIM_HALF_DEG: f32 = 33.9;
const RIM_H: f32 = 5.0;
/// A hairline chamfer: at 2 px the bevel faces caught the low lights in key -110 at p95 0.5 on
/// the lip's inner and outer edges (r 1081, 1093), over the 0.20 cap.
const RIM_BEVEL: f32 = 0.5;
/// The lip's steel, half of plain steel's reflectance: the G-swing keys (-160 and -110) caught a
/// plain-steel lip at 0.4 to 0.8 luminance, a static arc over the 0.20 cap in a held corner
/// (asset check 2, A10).
const RIM_STEEL: [f32; 3] = [0.336, 0.317, 0.292];
/// A fine brush, so the lip's flat top mirrors only the high sky and catches the 38° key and the
/// 52° window light outside its lobe (Tools · Blender, 2026-12-09). At roughness 0.5 those two
/// lights put 0.11 and 0.07 on the top in key -160 through the broad lobe, which is why a rougher
/// lip measured brighter. Measured lip-top luminance (r 1082..1092, median / p95, keys -135,
/// -160, -110): roughness 0.5, aniso 0.3: 0.21/0.29, 0.26/0.39, 0.18/0.24; roughness 0.20,
/// aniso 0.85: 0.05/0.07, 0.08/0.14, 0.05/0.05; roughness 0.15: 0.06/0.08 worst, but the
/// brush streaks fade; 0.25: 0.13/0.21 in key -160, over the cap.
const RIM_ROUGH: f32 = 0.20;
/// The brush's anisotropy: the stock brush, which keeps the streaks along the arc at 1:1.
const RIM_ANISO: f32 = 0.85;

/// The steering rail (board: 400 x 2 at (520, 23)): half length, centre y, height.
const RAIL: [f32; 3] = [200.0, -296.0, 6.0];

/// The pedal slots (board: 24 x 98 at x 218 and 1198, top 240): centre x of each, centre y,
/// outer (base) size, slot size.
const SLOTS_X: [f32; 2] = [-490.0, 490.0];
const SLOT_CY: f32 = -31.0;
const SLOT_OUTER: [f32; 2] = [32.0, 106.0];
const SLOT_INNER: [f32; 2] = [24.0, 98.0];

/// The G puck (board: the 1 g ring, diameter 128, centred (170, 440)): centre, the dish radius
/// and the ring's outer radius.
const PUCK_C: [f32; 2] = [-550.0, 120.0];
const PUCK_R: [f32; 2] = [64.0, 68.0];
/// The dish: its rim height, its depth at the centre (a spherical cap, so its normals tilt up to
/// about 12° and it mirrors a band of the studio: a soft gradient toward the key and a specular
/// arc on the far wall), the lathe's samples, and the ring's height over it.
const DISH_RIM_Z: f32 = 7.0;
const DISH_SAG: f32 = 7.0;
const DISH_STEPS: usize = 64;
const PUCK_RING_H: f32 = 8.0;

/// The SLIDE lamp (board: diameter 64 at (1150, 440)): centre, the lens radius and the ring's
/// outer radius.
const LAMP_C: [f32; 2] = [430.0, 120.0];
const LAMP_R: [f32; 2] = [32.0, 36.0];

// Every part sits inside the plate (checked when the crate compiles).
const _: () = {
    assert!(RAIL[1] - RAIL[2] > PLATE[1]);
    assert!(PUCK_C[0] - PUCK_R[1] > PLATE[0]);
    assert!(PUCK_C[1] + PUCK_R[1] < PLATE[1] + PLATE[3]);
    assert!(LAMP_C[0] + LAMP_R[1] < PLATE[0] + PLATE[2]);
    assert!(PUCK_RING_H > DISH_RIM_Z);
    assert!(SLOT_CY + SLOT_OUTER[1] * 0.5 < PLATE[1] + PLATE[3]);
};

/// Builds the plate, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gt7_cockpit_pro")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    let scene = plate();
    let out = scene.render(&ctx.paths, &scratch.join("plate"))?;
    let (w, h) = scene.frame.resolution();
    let k = MASTER_SCALE.round().max(1.0) as u32;
    for (i, beauty) in out.beauty.iter().enumerate() {
        let name = format!("plate_{i}.png");
        let bytes = runtime_png(beauty, &out_dir.join(&name))?;
        let az = key_azimuth(&scene, i);
        rows.push(format!(
            "| `{name}` | the meter's static hardware: an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with {TICKS} radial smoked LED lenses ({TICK_W} x {TICK_LEN} px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (gt7_cockpit_pro::plate, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/{master}` |",
            rw = w / k,
            rh = h / k,
            kb = bytes / 1024,
            samples = scene.samples,
            master = file_name(beauty),
        ));
        masters.push((beauty.clone(), format!("plate, key {az}°")));
    }

    let mut md = String::from(
        "# Gt7CockpitPro assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gt7_cockpit_pro build --set gt7_cockpit_pro` (recipe `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`, materials and rig shared with `recipes/gt7_hood_pro.rs`). The pre-built arch lens sprite and anti-glare texture are in `prebuild/` (`asset-forge prebuild gt7_cockpit_pro`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\gt7_cockpit_pro\\masters\\`, Drive as fallback)\n\nCopied by `--masters gt7_cockpit_pro`, one sub-folder per job (`hero_gt7_cockpit_pro_<stem>`).\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// Tick `i`'s angle from straight up, degrees clockwise.
fn tick_deg(i: usize) -> f32 {
    -HALF_DEG + 2.0 * HALF_DEG * (i as f32 + 0.5) / TICKS as f32
}

/// A rounded rectangle `w` x `h` (long side radial) centred at radius `r` on the arch, turned to
/// `deg` from straight up.
fn radial_rrect(deg: f32, r: f32, w: f32, h: f32, radius: f32) -> Outline {
    let base = Outline::rrect(0.0, 0.0, w, h, radius, 6);
    let (s, c) = deg.to_radians().sin_cos();
    // The tick's centre: up is -y on screen.
    let cx = ARCH_C[0] + r * s;
    let cy = ARCH_C[1] - r * c;
    let points = base
        .points
        .iter()
        .map(|p| [cx + p[0] * c - p[1] * s, cy + p[0] * s + p[1] * c])
        .collect();
    Outline { points }
}

/// The G puck's dish: a spherical cap from its centre (depth [`DISH_SAG`]) out to the rim at
/// [`DISH_RIM_Z`], then down the outer wall. Smooth between the samples, sharp at the rim.
fn dish_profile() -> Profile {
    let r = PUCK_R[0];
    let mut p = Profile::new().sharp(0.0, DISH_RIM_Z - DISH_SAG, 0);
    for i in 1..DISH_STEPS {
        let t = i as f32 / DISH_STEPS as f32;
        p = p.round(r * t, DISH_RIM_Z - DISH_SAG * (1.0 - t * t), 0, 0.3);
    }
    p.sharp(r, DISH_RIM_Z, 0).sharp(r, 0.0, 0).build()
}

/// The meter's static hardware over [`PLATE`].
fn plate() -> Scene {
    let [x, y, w, h] = PLATE;
    let mut s = Scene::new("gt7_cockpit_pro_plate", Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = band_rig(&s.rig);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };

    // The arch: plinth, carrier and 95 radial lenses. `arc_band` measures degrees clockwise from
    // 3 o'clock with y down, so straight up is 270°.
    let mid_r = ARCH_R - TICK_LEN * 0.5;
    let carrier_w = TICK_LEN + 2.0 * CARRIER_PAD;
    let (a0, a1) = (270.0 - HALF_DEG - CARRIER_OVER_DEG, 270.0 + HALF_DEG + CARRIER_OVER_DEG);
    s.add(Part::extrude(
        "arch_plinth",
        arc_band(ARCH_C, mid_r, carrier_w + 2.0 * PLINTH, a0, a1, 192),
        0.0,
        PLINTH_H,
        PLINTH_BEVEL,
        black_chrome(),
    ));
    s.add(Part::extrude(
        "arch_carrier",
        arc_band(ARCH_C, mid_r, carrier_w, a0, a1, 192),
        0.0,
        CARRIER_H,
        CARRIER_BEVEL,
        black_glass(),
    ));
    s.add(Part::extrude(
        "arch_rim",
        arc_band(ARCH_C, RIM_R, RIM_W, 270.0 - RIM_HALF_DEG, 270.0 + RIM_HALF_DEG, 192),
        0.0,
        RIM_H,
        RIM_BEVEL,
        mat::brushed(RIM_STEEL)
            .rough(RIM_ROUGH)
            .set("aniso", RIM_ANISO)
            .named("gt_brushed_steel_rim"),
    ));
    for i in 0..TICKS {
        s.add(Part::extrude(
            &format!("lens_{i:02}"),
            radial_rrect(tick_deg(i), mid_r, TICK_W, TICK_LEN, TICK_R),
            CARRIER_H,
            LENS_H,
            LENS_BEVEL,
            smoked_lens(),
        ));
    }

    // The steering rail with a centre notch and a stop at each end.
    let [rail_half, rail_y, rail_h] = RAIL;
    s.add(slab(
        "steer_rail",
        [0.0, rail_y],
        [2.0 * rail_half, rail_h],
        rail_h * 0.5,
        0.0,
        3.0,
        2.5,
        black_glass(),
    ));
    s.add(slab(
        "steer_notch",
        [0.0, rail_y],
        [3.0, 10.0],
        1.5,
        0.0,
        4.0,
        1.4,
        black_chrome(),
    ));
    for (i, sx) in [-1.0f32, 1.0].into_iter().enumerate() {
        s.add(slab(
            &format!("steer_stop_{i}"),
            [sx * (rail_half - 3.0), rail_y],
            [6.0, 10.0],
            3.0,
            0.0,
            4.0,
            2.5,
            black_chrome(),
        ));
    }

    // The pedal slots.
    for (i, sx) in SLOTS_X.iter().enumerate() {
        let c = [*sx, SLOT_CY];
        s.add(slab(
            &format!("slot_base_{i}"),
            c,
            SLOT_OUTER,
            6.0,
            0.0,
            PLINTH_H,
            PLINTH_BEVEL,
            black_chrome(),
        ));
        s.add(slab(
            &format!("slot_{i}"),
            c,
            SLOT_INNER,
            SLOT_INNER[0] * 0.5,
            0.0,
            7.0,
            6.0,
            black_glass(),
        ));
    }

    // The G puck: a concave black-glass dish in a polished gunmetal ring (the 0.5 g ring and
    // the axes are the cluster's vectors).
    s.add(Part::lathe(
        "puck_dish",
        PUCK_C,
        0.0,
        dish_profile(),
        vec![black_glass()],
    ));
    s.add(Part::ring(
        "puck_ring",
        PUCK_C,
        0.0,
        PUCK_R[0],
        PUCK_R[1],
        PUCK_RING_H,
        mat::polished(metal::GUNMETAL).named("gt_polished_gunmetal"),
    ));

    // The SLIDE lamp: a domed black-glass lens in a black-chrome ring, as the hood's telltales.
    s.add(Part::ring(
        "lamp_ring",
        LAMP_C,
        0.0,
        LAMP_R[0],
        LAMP_R[1],
        4.0,
        black_chrome(),
    ));
    s.add(Part::dome(
        "lamp_lens",
        LAMP_C,
        0.0,
        LAMP_R[0],
        6.0,
        1.0,
        [black_glass(), black_chrome()],
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::rig::SWING;

    #[test]
    fn the_lenses_follow_the_board_arch_with_gaps_of_about_half_a_tick() {
        let s = plate();
        assert_eq!(s.parts.iter().filter(|p| p.name.starts_with("lens_")).count(), TICKS);
        let pitch = (ARCH_R - TICK_LEN * 0.5) * (2.0 * HALF_DEG).to_radians() / TICKS as f32;
        let gap = pitch - TICK_W;
        assert!(gap > 0.3 * TICK_W && gap < 0.7 * TICK_W, "pitch {pitch} gap {gap}");
        // The crest's outer edge sits at y -280, the board's arch top.
        assert!((ARCH_C[1] - ARCH_R + 280.0).abs() < 0.5);
        // The rim (board r10): its centre line crosses the crest at y -241 and reaches the
        // board's end point (113.7, 263.8) in the envelope, (-606.3, -56.2) local.
        assert!((ARCH_C[1] - RIM_R + 241.0).abs() < 0.5);
        let (sn, cs) = RIM_HALF_DEG.to_radians().sin_cos();
        assert!((RIM_R * sn - 606.3).abs() < 2.0 && (ARCH_C[1] - RIM_R * cs + 56.2).abs() < 2.0);
        assert_eq!(s.parts.iter().filter(|p| p.name == "arch_rim").count(), 1);
    }

    #[test]
    fn a_radial_lens_is_centred_on_its_radius_and_turned_to_its_angle() {
        let o = radial_rrect(30.0, 1000.0, 9.0, 30.0, 4.5);
        let n = o.points.len() as f32;
        let cx = o.points.iter().map(|p| p[0]).sum::<f32>() / n;
        let cy = o.points.iter().map(|p| p[1]).sum::<f32>() / n;
        let (s, c) = 30f32.to_radians().sin_cos();
        assert!((cx - 1000.0 * s).abs() < 0.5 && (cy - (ARCH_C[1] - 1000.0 * c)).abs() < 0.5);
        for p in &o.points {
            let r = ((p[0] - ARCH_C[0]).powi(2) + (p[1] - ARCH_C[1]).powi(2)).sqrt();
            assert!((985.0..=1015.5).contains(&r), "{r}");
        }
    }

    #[test]
    fn the_puck_is_a_concave_dish_under_its_ring() {
        let p = dish_profile();
        let (r0, r1, z0, z1) = p.extents();
        assert!(r0.abs() < 1e-3 && (r1 - PUCK_R[0]).abs() < 1e-3);
        assert!((z0 - 0.0).abs() < 1e-3 && (z1 - DISH_RIM_Z).abs() < 1e-3);
        // The centre is the lowest point of the top: it is a dish, not a face.
        assert!((p.points[0].z - (DISH_RIM_Z - DISH_SAG)).abs() < 1e-3);
        assert_eq!(plate().parts.iter().filter(|p| p.name == "puck_dish").count(), 1);
    }

    #[test]
    fn the_plate_renders_every_swing_azimuth() {
        let s = plate();
        assert_eq!(s.rigs().len(), SWING.len());
        assert!(s.passes.beauty && s.passes.swing);
    }
}
