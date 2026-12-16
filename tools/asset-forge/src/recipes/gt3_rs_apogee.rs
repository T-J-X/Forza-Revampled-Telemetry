//! Gt3RsApogee's bespoke assets (`assets/clusters/gt3_rs_apogee/`, ledger
//! `assets/clusters/gt3_rs_apogee/ASSETS.md`): the physical hardware of the 992.1 GT3 RS cluster,
//! the car sold with the Manthey Kit (board v10.4, Penpot page `07 · Gt3RsApogee`; RESEARCH.md
//! section 12), rendered in Blender through the hero library and drawn by the cluster at full
//! strength under its live vectors (ticks, numerals, the ring's tint and sweep, needle tint,
//! the window's figures, the GT3 RS wordmark).
//!
//! Blender only (no ComfyUI: the hero cookbook has every surface this cluster needs):
//! - **Rev counter (`tach_*`):** the machined bezel (polished inner chamfer, turned gunmetal top, black-chrome outer chamfer), the matte black tick track, the raised numeral ring in a
//!   satin light-grey lacquer (the cluster tints it Racing Yellow: mustard at rest, RS yellow
//!   where the revs have lit it, D11), the polished chrome inner ring, the black face and the
//!   digital window's glossy black cover with its straight top edge (ref 02). The batons, ticks,
//!   numerals and the "GT3 RS" wordmark are drawn by the cluster (live, or in the OFL face, D12).
//! - **Needle (`needle_*`):** a faceted lacquer blade from the pivot with a short tail, pointing
//!   up, rendered with the key every 45° (the cluster tints it with the needle role).
//! - **Hub (`hub_*`):** the polished silver domed hub cap.
//! - **Screen (`screen_*`):** one 7-inch side screen as angled glass (Lead · Design's plate term
//!   (a)): the black OLED field under a black cover glass with one soft reflection, its edge a
//!   real bevel that catches the key on the arc facing it (the G29 graded chamfer, rendered, not
//!   painted), in a satin black frame. The cluster draws the screen's figures over it and angles
//!   it to the driver.
//! - **Pillar (`pillar_*`):** the dark moulded pillar the round counter stands on.
//!
//! `cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee`
//! (hold `gpu.lock` through `gpu-lock run --lane local`). Each Blender scene is cached by its
//! fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{self, BezelSpec, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::SWING;
use crate::hero::{Passes, Rendered, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/gt3_rs_apogee";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "gt3_rs_apogee";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
const TACH_SAMPLES: u32 = 256;
const SPRITE_SAMPLES: u32 = 192;
/// Empty margin round a sprite's hardware (px).
const MARGIN: f32 = 8.0;

/// The rev counter's radii (local 4K px round the pivot), as board v8.3 draws them.
const BEZEL_IN: f32 = 251.0;
const BEZEL_OUT: f32 = 268.0;
const BEZEL_H: f32 = 22.0;
/// The tick track runs from the bezel in to [`NUMERAL_OUT`]; the numeral ring (board v10.4: r 180,
/// 60 wide) from there in to [`NUMERAL_IN`], standing [`NUMERAL_STEP`] above the track.
const NUMERAL_OUT: f32 = 210.0;
const NUMERAL_IN: f32 = 150.0;
const NUMERAL_STEP: f32 = 2.5;
/// The chrome inner ring between the numeral ring and the face (radii, height).
const CHROME_RING: (f32, f32, f32) = (146.0, 151.0, 3.5);
/// The domed hub cap (radius, height, collar): board v10.4 draws a 19 px cap in a 22 px dark
/// collar (22/268 = 0.082 of the bezel, ref 02 about 0.084).
const HUB: (f32, f32, f32) = (19.0, 5.0, 3.0);
/// The needle: tail past the pivot (it stops 16 px above the window), tip in the tick track,
/// half width at the widest point (board v10.4).
const NEEDLE_TAIL: f32 = 22.0;
const NEEDLE_TIP: f32 = 246.0;
const NEEDLE_HALF_W: f32 = 7.0;
const NEEDLE_RIDGE: f32 = 2.4;
const NEEDLE_SWING: [f32; 7] = [-90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0];
/// The digital window: its straight top edge (px below the pivot) and the face radius it is
/// cut to (board v10.4: top at +38, face r 148, held 1 px inside the chrome ring).
const WINDOW_TOP: f32 = 38.0;
const WINDOW_R: f32 = 145.0;
/// The side screen's cover glass and frame (px, before the cluster angles it), and the pillar's
/// block (board v10.4: screens 840 x 456, r 10; pillar 568 x 500, r 8).
const SCREEN: (f32, f32, f32) = (840.0, 456.0, 10.0);
const SCREEN_FRAME: f32 = 6.0;
/// The cover glass's edge bevel (px; the graded chamfer) and its roughness (one soft reflection).
const COVER_BEVEL: f32 = 1.8;
const COVER_ROUGH: f32 = 0.14;
const PILLAR: (f32, f32, f32) = (568.0, 500.0, 8.0);
/// The cluster sits under the cowl: the dial scenes get the hero rig at this power.
const CABIN: f32 = 0.45;

const _: () = {
    assert!(NEEDLE_TAIL > HUB.0);
    assert!(NEEDLE_TIP < BEZEL_IN);
    assert!(NUMERAL_IN < NUMERAL_OUT && NUMERAL_OUT < BEZEL_IN);
    assert!(CHROME_RING.1 <= NUMERAL_IN + 1.0);
    assert!(WINDOW_TOP > NEEDLE_TAIL + 8.0 && WINDOW_R < CHROME_RING.0);
};

/// Builds the scenes, writes the runtime files and the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gt3_rs_apogee")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    let jobs: [(Scene, &str, &str); 5] = [
        (
            tach(),
            "tach",
            "rev counter: machined bezel, matte tick track, light-grey lacquer numeral ring (tinted Racing Yellow by the cluster), chrome inner ring, black face, the digital window's glossy black cover",
        ),
        (needle(), "needle", "needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -252..32 round the pivot"),
        (hub(), "hub", "flat brushed-silver hub cap; 64 px square"),
        (screen(), "screen", "side screen: black OLED field under a black cover glass with one soft reflection and a bevelled (graded) edge, satin black frame (the cluster angles it to the driver)"),
        (pillar(), "pillar", "the dark moulded pillar behind the rev counter"),
    ];
    for (scene, stem, what) in &jobs {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let bytes = runtime_png(beauty, &out_dir.join(&name))?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (gt3_rs_apogee::{stem}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `{stem}/{master}` |",
                az = key_azimuth(scene, i),
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {}°", key_azimuth(scene, i))));
        }
        note_data_masters(stem, &out, &mut masters);
    }

    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    let mut md = String::from(
        "# Gt3RsApogee assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee` (recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. Target: the 992.1 GT3 RS cluster, the car sold with the Manthey Kit (board v10.4).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\gt3_rs_apogee\\masters\\`)\n\nCopied by `--masters gt3_rs_apogee`, one sub-folder per job, with a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The bezel: polished inner chamfer, turned gunmetal top, black walls, black-chrome outer chamfer.
fn bezel() -> Part {
    let spec = BezelSpec {
        r_in: BEZEL_IN,
        r_out: BEZEL_OUT,
        height: BEZEL_H,
        drop: BEZEL_H * 0.35,
        chamfer_in: 5.0,
        chamfer_out: 4.0,
        fillet: 0.8,
        step: 0.0,
    };
    Part::bezel(
        "tach_bezel",
        [0.0, 0.0],
        0.0,
        spec,
        [
            mat::polished(metal::ALUMINIUM).rough(0.12).named("gt3_chamfer"),
            // Turned gunmetal: reads as machined metal (Lead · Design's plate term (b)) and
            // stays dark enough for the static cap.
            mat::spun(metal::GUNMETAL).rough(0.3).named("gt3_bezel_top"),
            mat::matte([0.008, 0.008, 0.009]).named("gt3_wall"),
            mat::polished(metal::BLACK_CHROME).named("gt3_outer_chamfer"),
        ],
    )
}

/// The rev counter's hardware at the origin.
fn tach() -> Scene {
    let size = 2.0 * (BEZEL_OUT + MARGIN);
    let mut s = Scene::new("gt3_rs_apogee_tach", Frame::square(0.0, 0.0, size).scaled(MASTER_SCALE));
    s.rig = s.rig.clone().power(CABIN);
    s.samples = TACH_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    // Matte black face and tick track (one lathe), the lacquered numeral ring on it.
    s.add(Part::face(
        "tach_face",
        [0.0, 0.0],
        0.0,
        BEZEL_IN,
        mat::matte([0.0015, 0.0015, 0.0018])
            .rough(0.85)
            .set("spec", 0.15)
            .named("gt3_face"),
    ));
    s.add(Part::ring(
        "numeral_ring",
        [0.0, 0.0],
        0.0,
        NUMERAL_IN,
        NUMERAL_OUT,
        NUMERAL_STEP,
        // A light neutral lacquer, so the cluster's tint gives the ring its Racing Yellow.
        mat::matte([0.78, 0.78, 0.76])
            .rough(0.42)
            .set("spec", 0.45)
            .named("gt3_ring_lacquer"),
    ));
    s.add(Part::ring(
        "chrome_ring",
        [0.0, 0.0],
        0.0,
        CHROME_RING.0,
        CHROME_RING.1,
        CHROME_RING.2,
        mat::polished(metal::CHROME).rough(0.08).named("gt3_chrome_ring"),
    ));
    s.add(Part::extrude(
        "window_cover",
        window_outline(),
        0.0,
        0.4,
        0.15,
        mat::enamel([0.004, 0.005, 0.01]).rough(0.12).named("gt3_window_cover"),
    ));
    s.add(bezel());
    s
}

/// The digital window's outline: the face's circle below its straight top edge (y down).
fn window_outline() -> Outline {
    let a0 = WINDOW_TOP.atan2((WINDOW_R * WINDOW_R - WINDOW_TOP * WINDOW_TOP).sqrt());
    let a1 = std::f32::consts::PI - a0;
    let n = 48;
    let points = (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            [WINDOW_R * a.cos(), WINDOW_R * a.sin()]
        })
        .collect();
    Outline { points }
}

/// A sprite scene over `frame` (local px round the pivot or centre).
fn sprite(name: &str, frame: Frame) -> Scene {
    let mut s = Scene::new(name, frame.scaled(MASTER_SCALE));
    s.samples = SPRITE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: false,
        rmh: false,
        emission: false,
    };
    s
}

/// The needle, pointing up from its pivot, widest at the pivot, with a short tail.
fn needle() -> Scene {
    let mut s = sprite("gt3_rs_apogee_needle", Frame::rect(-14.0, -252.0, 28.0, 284.0));
    s.swing = NEEDLE_SWING.to_vec();
    let widest = NEEDLE_TAIL / (NEEDLE_TAIL + NEEDLE_TIP);
    let blade = geom::blade(-NEEDLE_TAIL, NEEDLE_TIP, NEEDLE_HALF_W, widest, NEEDLE_RIDGE, 0.0);
    s.add(Part::mesh(
        "needle",
        [0.0, 0.0],
        0.0,
        blade,
        vec![
            mat::enamel([0.86, 0.86, 0.84]).named("gt3_lacquer"),
            mat::enamel([0.86, 0.86, 0.84]).named("gt3_lacquer"),
            mat::matte([0.02, 0.02, 0.02]).named("gt3_needle_under"),
        ],
    ));
    s
}

/// The flat brushed-silver hub cap of the 992.1 RS (a tall polished dome read as a ball bearing).
fn hub() -> Scene {
    let mut s = sprite("gt3_rs_apogee_hub", Frame::square(0.0, 0.0, 64.0));
    s.swing = SWING[1..].to_vec();
    let cap = mat::brushed(metal::ALUMINIUM).rough(0.3).named("gt3_hub");
    s.add(Part::dome(
        "hub",
        [0.0, 0.0],
        0.0,
        HUB.0,
        HUB.1,
        HUB.2,
        [cap.clone(), cap],
    ));
    s
}

/// One side screen: a satin black frame (four bars) round the black cover glass, whose bevelled
/// edge is the graded chamfer (G29: it catches the key only where it faces it).
fn screen() -> Scene {
    let (w, h, r) = SCREEN;
    let mut s = sprite(
        "gt3_rs_apogee_screen",
        Frame::rect(-w * 0.5 - MARGIN, -h * 0.5 - MARGIN, w + 2.0 * MARGIN, h + 2.0 * MARGIN),
    );
    s.swing = SWING[1..].to_vec();
    s.rig = s.rig.clone().power(CABIN);
    let frame_mat = mat::matte([0.012, 0.012, 0.014]).rough(0.55).named("gt3_screen_frame");
    let f = SCREEN_FRAME;
    for (name, cx, cy, bw, bh) in [
        ("frame_top", 0.0, -h * 0.5 + f * 0.5, w, f),
        ("frame_bottom", 0.0, h * 0.5 - f * 0.5, w, f),
        ("frame_left", -w * 0.5 + f * 0.5, 0.0, f, h),
        ("frame_right", w * 0.5 - f * 0.5, 0.0, f, h),
    ] {
        s.add(Part::extrude(
            name,
            Outline::rrect(cx, cy, bw, bh, f * 0.5, 4),
            0.0,
            3.0,
            0.8,
            frame_mat.clone(),
        ));
    }
    // The OLED field under the cover: black glass (one smooth dielectric over an absorbing black
    // body, no clear coat, so there is one reflection, softened by its roughness), as the DDU's.
    let cover = Mat::new("dielectric", "gt3_cover_glass")
        .color([0.0012, 0.0013, 0.0016])
        .rough(COVER_ROUGH);
    s.add(Part::extrude(
        "cover_glass",
        Outline::rrect(0.0, 0.0, w - 2.0 * f + 1.0, h - 2.0 * f + 1.0, r, 8),
        0.0,
        2.6,
        COVER_BEVEL,
        cover,
    ));
    s
}

/// The pillar: a dark moulded block with softened edges.
fn pillar() -> Scene {
    let (w, h, r) = PILLAR;
    let mut s = sprite(
        "gt3_rs_apogee_pillar",
        Frame::rect(-w * 0.5 - MARGIN, -h * 0.5 - MARGIN, w + 2.0 * MARGIN, h + 2.0 * MARGIN),
    );
    s.swing = SWING[1..].to_vec();
    s.rig = s.rig.clone().power(CABIN);
    s.add(Part::extrude(
        "pillar",
        Outline::rrect(0.0, 0.0, w, h, r, 6),
        0.0,
        10.0,
        3.0,
        mat::matte([0.006, 0.006, 0.007])
            .rough(0.6)
            .set("spec", 0.3)
            .named("gt3_pillar"),
    ));
    s
}

/// The key azimuth (degrees) of beauty pass `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// Box-filters a master beauty to 1 px per 4K px and writes it as an 8-bit sRGB PNG.
fn runtime_png(master: &Path, out: &Path) -> Result<u64> {
    let src = img::load(master)?;
    let small = img::box_down(&src, MASTER_SCALE.round().max(1.0) as usize);
    img::save_png(&small, out, false, true)
}

/// Notes the data passes of a scene (normal, height, AO) as masters.
fn note_data_masters(stem: &str, r: &Rendered, masters: &mut Vec<(PathBuf, String)>) {
    for (p, what) in [
        (&r.normal, "tangent-space normal (16-bit)"),
        (&r.height, "height (16-bit)"),
        (&r.ao, "ambient occlusion (16-bit)"),
    ] {
        if let Some(p) = p {
            masters.push((p.clone(), format!("{stem}, {what}")));
        }
    }
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    #[test]
    fn the_window_sits_in_the_face_below_the_hub_and_tail() {
        let w = window_outline();
        let (x0, y0, x1, y1) = w.bounds();
        assert!((y0 - WINDOW_TOP).abs() < 0.01, "top {y0}");
        assert!((y1 - WINDOW_R).abs() < 0.01, "bottom {y1}");
        assert!((x0 + x1).abs() < 0.01, "centred {x0}..{x1}");
        for p in &w.points {
            assert!((p[0] * p[0] + p[1] * p[1]).sqrt() <= WINDOW_R + 0.01);
        }
        assert!(y0 > HUB.0 + 8.0 && y0 > NEEDLE_TAIL + 8.0);
        let t = tach();
        assert!(t
            .parts
            .iter()
            .any(|p| p.name == "window_cover" && matches!(p.shape, Shape::Extrude { .. })));
    }

    #[test]
    fn the_sprites_are_whole_pixels_and_the_needle_turns_all_round() {
        for sc in [tach(), needle(), hub(), screen(), pillar()] {
            let (w, h) = sc.frame.resolution();
            assert_eq!(w % 2, 0, "{}", sc.name);
            assert_eq!(h % 2, 0, "{}", sc.name);
        }
        let n = needle();
        assert_eq!(n.swing.len() + 1, 8);
        for (i, az) in n.swing.iter().enumerate() {
            assert!((az - (SWING[0] + 45.0 * (i + 1) as f32)).abs() < 1e-4);
        }
        assert!(tach().materials().iter().any(|m| m.name() == "gt3_chrome_ring"));
    }
}
