//! RackFocus's bespoke assets (`assets/clusters/rack_focus/`, ledger
//! `assets/clusters/rack_focus/ASSETS.md`): the physical hardware of the racked slab, built from
//! the reviewed board (`D:\FH6\dashes\rack_focus\boards\`, round 5: the four rev states on the
//! r4 geometry, which passed orch-reviewers at r4).
//!
//! - **The hardware plate (Blender, Cycles):** every static part in one plate registered to the
//!   cockpit envelope (local px round the anchor (1920, 1835)): the polished obsidian slab with
//!   its 1 px top rim, the ten slim pods' black-chrome collars with their unlit smoked lenses in
//!   the top lip, the black-glass carrier of the 60-cell rev bar along the bottom edge, and the
//!   four telltale coins' black-glass domes. The live parts (the lit pods, the lit bar cells, the
//!   digits, the tile frames, the G dot, the input bars) are the cluster's vectors over it, so the
//!   pods and the bar stay one staged sequence from the live shift point (REV-LIMITER-SPEC RL1,
//!   RL15). Rendered orthographic at 2 px per 4K px at the virtual light's rest azimuth and its
//!   swing, then box-filtered to 1:1, with `Gt7HoodPro`'s band rig.
//!
//! `cargo run --release -p asset-forge -- --masters rack_focus build --set rack_focus`
//! (hold the local lane's GPU lock). The scene is cached by its fingerprint.
use super::gt7_hood_pro::{
    band_rig, black_chrome, black_glass, file_name, key_azimuth, runtime_png, slab, smoked_lens, MASTER_SCALE, SAMPLES,
};
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::mat::Mat;
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::PathBuf;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/rack_focus";

/// The plate's frame (local px round the cockpit anchor): the board's 1440 x 560 crop.
const PLATE: [f32; 4] = [-720.0, -315.0, 1440.0, 560.0];

/// The slab (board: the rim runs from x -700 to 700 at y -290 with 28 px corners; the face ends
/// under the bar's numerals): centre, size, corner radius, height and rounded edge.
const SLAB_C: [f32; 2] = [0.0, -48.0];
const SLAB_WH: [f32; 2] = [1400.0, 484.0];
const SLAB_R: f32 = 28.0;
const SLAB_H: f32 = 6.0;
const SLAB_BEVEL: f32 = 5.0;

/// The ten pods (board: pitch 72 from x -324, lens 58 x 34 in a 64 x 40 collar, top y -262).
const PODS: usize = 10;
const POD_X0: f32 = -324.0;
const POD_PITCH: f32 = 72.0;
const POD_CY: f32 = -242.0;
const COLLAR: [f32; 2] = [64.0, 40.0];
const LENS: [f32; 2] = [58.0, 34.0];

/// The rev bar's carrier (board: 60 cells of 18.07 px at pitch 22.07 from x -660, y 150 to 164).
const BAR_C: [f32; 2] = [0.0, 157.0];
const BAR_WH: [f32; 2] = [1336.0, 22.0];

/// The telltale coins (board: r 4 at x -680 + 128 k, y 110).
const COINS: usize = 4;
const COIN_X0: f32 = -680.0;
const COIN_PITCH: f32 = 128.0;
const COIN_Y: f32 = 110.0;
const COIN_R: f32 = 4.0;

// Every part sits inside the plate (checked when the crate compiles).
const _: () = {
    assert!(SLAB_C[0] - SLAB_WH[0] * 0.5 > PLATE[0]);
    assert!(SLAB_C[1] - SLAB_WH[1] * 0.5 > PLATE[1]);
    assert!(SLAB_C[1] + SLAB_WH[1] * 0.5 < PLATE[1] + PLATE[3]);
    assert!(POD_CY - COLLAR[1] * 0.5 > SLAB_C[1] - SLAB_WH[1] * 0.5);
    assert!(BAR_C[1] + BAR_WH[1] * 0.5 < SLAB_C[1] + SLAB_WH[1] * 0.5);
};

/// The prebuilt obsidian texture (ComfyUI, seed 580001, seamless 4096 px) inside this dash's
/// masters folder.
const OBSIDIAN_TEX: &str = "prebuild/textures/obsidian_volcanic_glass.png";
/// One texture tile in local px: wider than the 1400 px face, so the face never shows a repeat
/// (a 520 px tile showed seams and squeezed the flow bands into scratch lines, re-render 1).
const OBSIDIAN_TILE_PX: f32 = 1800.0;
/// The texture's raw value range (p5 to p95, sRGB-encoded, read as Non-Color) stretched to the
/// albedo range below.
const OBSIDIAN_FROM: [f32; 2] = [0.07, 0.27];
/// The face's albedo range: near-black volcanic glass whose flow banding shows faintly in the
/// diffuse light (Asset check A11), with a body median near 0.003 to 0.006 linear (A4).
const OBSIDIAN_ALBEDO: [f32; 2] = [0.0006, 0.004];
/// The relief's bump: faint, so it shows as flow banding in the coat's reflections, never as
/// lit grain (0.35 read as wood-grain scratches, re-render 1).
const OBSIDIAN_BUMP: f32 = 0.1;
/// The share of the band rig's uniform environment the plate keeps (a flat floor on the coat).
const HDRI_KEEP: f32 = 0.15;
/// The share of the band rig's overhead sky softboxes the plate keeps. Every flat face mirrors
/// them, which put one even sRGB 28 to 33/255 floor on the whole slab (a grey card, Asset check
/// A4; re-render 2 still read 0.011 with the albedo and world down). The window and strip
/// lights, which carry the slab's shape as a moving band, are unchanged.
const SKY_KEEP: f32 = 0.25;

/// The obsidian texture, when this PC has the dash's masters.
fn obsidian_texture() -> Option<String> {
    let p = crate::lane::masters_dir("rack_focus").ok()?.join(OBSIDIAN_TEX);
    p.is_file().then(|| p.to_string_lossy().to_string())
}

/// The slab's face: polished black obsidian under a clear coat (the prebuild swatch
/// `polished_obsidian`), its albedo and a fine bump on base and coat driven by the prebuilt
/// obsidian texture, so the studio's reflections ripple over flow banding instead of a flat fill
/// (Asset check A11). The coat is rough enough that the window light's edge reads as a feathered
/// sweep, not a hard horizon line (stage 4 look check, 2026-12-15).
fn obsidian(relief: Option<String>) -> Mat {
    let m = Mat::new("dielectric", "rf_polished_obsidian")
        .color([0.003, 0.003, 0.0035])
        .rough(0.14)
        .set("spec", 0.35)
        .set("coat", 1.0)
        .set("coat_rough", 0.12);
    match relief {
        Some(p) => m
            .set("relief", p)
            .set("relief_tile_px", OBSIDIAN_TILE_PX)
            .set("relief_from", serde_json::json!(OBSIDIAN_FROM))
            .set("relief_dark", OBSIDIAN_ALBEDO[0])
            .set("relief_light", OBSIDIAN_ALBEDO[1])
            .set("relief_bump", OBSIDIAN_BUMP)
            .set("relief_dist_px", 2.0),
        None => m,
    }
}

/// Linear luminance where the highlight shoulder starts.
const KNEE: f32 = 0.06;
/// The shoulder's ceiling: no baked pixel of the static plate reaches it, so every glint line
/// stays under the static cap (0.20; Lead · Design asks for 0.35 max and each glint line's p95
/// at most 0.20).
const CEILING: f32 = 0.20;

/// Maps linear luminance `y` through a soft shoulder: unchanged up to `KNEE`, then easing
/// towards `CEILING` without reaching it.
fn shoulder(y: f32) -> f32 {
    if y <= KNEE {
        return y;
    }
    let room = CEILING - KNEE;
    KNEE + room * (1.0 - (-(y - KNEE) / room).exp())
}

/// Applies `shoulder` to every pixel of a runtime plate (straight alpha, sRGB), scaling the
/// colour so its hue holds, and writes it back. Returns the file's new size.
fn cap_highlights(path: &std::path::Path) -> Result<u64> {
    let mut im = img::load(path)?;
    for y in 0..im.h {
        for x in 0..im.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            if l <= KNEE {
                continue;
            }
            let k = shoulder(l) / l;
            for (ch, v) in lin.iter().enumerate() {
                im.set(x, y, ch, img::srgb_encode(v * k));
            }
        }
    }
    img::save_png(&im, path, false, true)
}

/// Builds the plate, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("rack_focus")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    let relief = obsidian_texture();
    let textured = relief.is_some();
    let scene = plate(relief);
    let out = scene.render(&ctx.paths, &scratch.join("plate"))?;
    let (w, h) = scene.frame.resolution();
    let k = MASTER_SCALE.round().max(1.0) as u32;
    for (i, beauty) in out.beauty.iter().enumerate() {
        let name = format!("plate_{i}.png");
        runtime_png(beauty, &out_dir.join(&name))?;
        let bytes = cap_highlights(&out_dir.join(&name))?;
        let az = key_azimuth(&scene, i);
        rows.push(format!(
            "| `{name}` | the racked slab's static hardware: a near-black polished obsidian slab under a clear coat ({relief}) with its top rim, ten black-chrome pod collars ({cw} x {ch} px) with unlit smoked lenses in the top lip, the rev bar's black-glass carrier and four domed telltale coins; covers the 1440 x 560 envelope; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (rack_focus::plate, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1, highlights eased under {CEILING} linear luminance; Gt7HoodPro's band rig) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/{master}` |",
            relief = if textured {
                "obsidian flow banding from the prebuilt obsidian_volcanic_glass texture, seed 580001"
            } else {
                "plain, the prebuilt texture was missing"
            },
            cw = COLLAR[0],
            ch = COLLAR[1],
            rw = w / k,
            rh = h / k,
            kb = bytes / 1024,
            samples = scene.samples,
            master = file_name(beauty),
        ));
        masters.push((beauty.clone(), format!("plate, key {az}°")));
    }

    let mut md = String::from(
        "# RackFocus assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters rack_focus build --set rack_focus` (recipe `tools/asset-forge/src/recipes/rack_focus.rs`, rig and shared materials from `recipes/gt7_hood_pro.rs`). The pre-built obsidian texture, swatch and pod sprites are in `prebuild/` (`asset-forge prebuild rack_focus`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\rack_focus\\masters\\`, Drive as fallback)\n\nCopied by `--masters rack_focus`, one sub-folder per job (`hero_rack_focus_<stem>`).\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// Pod `i`'s centre x.
fn pod_x(i: usize) -> f32 {
    POD_X0 + POD_PITCH * i as f32
}

/// The slab's static hardware over [`PLATE`].
fn plate(relief: Option<String>) -> Scene {
    let [x, y, w, h] = PLATE;
    let mut s = Scene::new("rack_focus_plate", Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = band_rig(&s.rig);
    s.rig.hdri *= HDRI_KEEP;
    for l in &mut s.rig.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_KEEP;
        }
    }
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };

    s.add(slab(
        "slab",
        SLAB_C,
        SLAB_WH,
        SLAB_R,
        0.0,
        SLAB_H,
        SLAB_BEVEL,
        obsidian(relief),
    ));

    for i in 0..PODS {
        let c = [pod_x(i), POD_CY];
        s.add(slab(
            &format!("pod_collar_{i}"),
            c,
            COLLAR,
            COLLAR[1] * 0.5,
            SLAB_H,
            2.0,
            1.0,
            black_chrome(),
        ));
        s.add(slab(
            &format!("pod_lens_{i}"),
            c,
            LENS,
            LENS[1] * 0.5,
            SLAB_H + 2.0,
            3.0,
            2.5,
            smoked_lens(),
        ));
    }

    s.add(slab("bar_carrier", BAR_C, BAR_WH, 4.0, SLAB_H, 2.0, 1.5, black_glass()));

    for k in 0..COINS {
        let c = [COIN_X0 + 10.0 + COIN_PITCH * k as f32, COIN_Y];
        s.add(Part::dome(
            &format!("coin_{k}"),
            c,
            SLAB_H,
            COIN_R,
            2.0,
            1.0,
            [black_glass(), black_chrome()],
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::rig::SWING;

    #[test]
    fn the_pods_follow_the_board_lip_and_are_mirrored_about_the_centre() {
        let s = plate(None);
        assert_eq!(
            s.parts.iter().filter(|p| p.name.starts_with("pod_collar_")).count(),
            PODS
        );
        assert_eq!(s.parts.iter().filter(|p| p.name.starts_with("pod_lens_")).count(), PODS);
        // Pod 0 and pod 9 sit symmetric about the anchor (x -324 and 324 on the board).
        assert!((pod_x(0) + pod_x(PODS - 1)).abs() < 0.01);
        // The lens is no taller than the 42 px strobe limit (RL13).
        const { assert!(COLLAR[1] <= 42.0 && LENS[1] < COLLAR[1]) };
    }

    #[test]
    fn the_bar_carrier_covers_all_sixty_board_cells() {
        let first = -660.0f32;
        let last = -660.0 + 59.0 * 22.07 + 18.07;
        assert!(BAR_C[0] - BAR_WH[0] * 0.5 <= first && BAR_C[0] + BAR_WH[0] * 0.5 >= last);
        const { assert!(BAR_C[1] - BAR_WH[1] * 0.5 <= 150.0 && BAR_C[1] + BAR_WH[1] * 0.5 >= 164.0) };
    }

    #[test]
    fn the_highlight_shoulder_keeps_every_baked_pixel_under_the_static_cap() {
        assert_eq!(shoulder(0.03), 0.03);
        assert!((shoulder(KNEE) - KNEE).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=1000 {
            let y = shoulder(i as f32 / 1000.0);
            assert!(y >= last && y < CEILING);
            last = y;
        }
        assert!(shoulder(1.0) > 0.18, "a full-white glint still reads as a highlight");
    }

    #[test]
    fn the_obsidian_face_is_near_black_and_textured_when_the_master_is_there() {
        let m = obsidian(Some("obsidian.png".into()));
        assert_eq!(m.v.get("relief").and_then(|v| v.as_str()), Some("obsidian.png"));
        // Asset check A4: the body's albedo stays near black (median 0.003 to 0.006 linear).
        const { assert!(OBSIDIAN_ALBEDO[0] < OBSIDIAN_ALBEDO[1] && OBSIDIAN_ALBEDO[1] <= 0.008) };
        const { assert!(OBSIDIAN_FROM[0] < OBSIDIAN_FROM[1]) };
        const { assert!(HDRI_KEEP > 0.0 && HDRI_KEEP < 1.0 && SKY_KEEP > 0.0 && SKY_KEEP < 1.0) };
        // One tile spans the whole face (no repeat), and the relief stays faint.
        const { assert!(OBSIDIAN_TILE_PX > SLAB_WH[0] && OBSIDIAN_BUMP <= 0.15) };
        assert!(obsidian(None).v.get("relief").is_none());
    }

    #[test]
    fn the_plate_renders_every_swing_azimuth() {
        let s = plate(None);
        assert_eq!(s.rigs().len(), SWING.len());
        assert!(s.passes.beauty && s.passes.swing);
        assert_eq!(s.parts.iter().filter(|p| p.name.starts_with("coin_")).count(), COINS);
    }
}
