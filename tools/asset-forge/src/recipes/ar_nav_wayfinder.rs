//! ArNavWayfinder's bespoke assets (`assets/clusters/ar_nav_wayfinder/`, ledger
//! `assets/clusters/ar_nav_wayfinder/ASSETS.md`), set `ar_nav_wayfinder`.
//!
//! Board R3.1 (R0 PASS, Lead · Design, 2026-12-16) names two physical things; everything else
//! on the dash (the rails, the road edges, the gear, the readouts, the ribbon) is live and drawn
//! by the kit. Order (ComfyUI first, Blender last):
//! - **Road ground (ComfyUI, SDXL + 4x-UltraSharp):** a seamless greyscale asphalt macro, two
//!   seeds for the 1:1 vet. The dash lays it inside the road edges in perspective (horizontal
//!   bands, world-fixed, so it scrolls with speed and proves the road is a second depth) at 6 %
//!   luminance or less (TASK step 3, RESEARCH §5 item 8 b).
//! - **Next-gate frame (Blender, Cycles):** the hero part of the board's note: two posts and a
//!   lintel of black anodised aluminium with chamfered, machined edges that catch the upper-left
//!   key (the board's "lit left edge"), each member carrying a clear sapphire light guide on its
//!   front face. Two renders of the same parts: `gate_frame.png` (the guides unlit: sapphire over
//!   a black channel) and `gate_glow.png` (the guides lit, emitters only, white). The kit draws
//!   the frame as a nine-slice (the posts keep their on-screen width at any gate distance) and
//!   adds the glow tinted amber for the next gate or ink for a solid far gate. A gate seen only
//!   once stays the kit's dashed outline.
//!
//! `cargo run --release -p asset-forge -- --masters ar_nav_wayfinder build --set
//! ar_nav_wayfinder` (hold the local GPU lock, rule 15). Every step is cached by fingerprint.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Runtime folder (repo-relative).
const DIR: &str = "assets/clusters/ar_nav_wayfinder";

/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "ar_nav_wayfinder";

/// Size of each ground master (px).
const GROUND_SIZE: usize = 4096;

/// Size of the runtime ground tile (px).
const GROUND_RUNTIME: usize = 1024;

/// The ground candidate the runtime tile is made from (index into [`GROUND`]); set after the
/// 1:1 vet.
const GROUND_PICK: usize = 0;

/// Ground prompt: road material only, top down, greyscale, no markings.
const GROUND_PROMPT: &str = "top-down macro photograph of a dry dark asphalt road surface, fine \
    crushed stone aggregate bound in black bitumen, small polished stones catching soft light, \
    even overcast light, flat orthographic view filling the whole frame, monochrome greyscale, \
    seamless tileable texture";

/// Ground negative: anything that would read as a picture on the road rather than its grain.
const GROUND_NEGATIVE: &str = "road markings, painted lines, white lines, yellow lines, arrows, \
    cracks, potholes, puddles, water, leaves, tyre marks, manhole, kerb, perspective, horizon, \
    shadow of a person, colour, blue, green, red, brown tint";

/// The ground candidates: one prompt, two seeds.
const GROUND: [Recipe; 2] = [
    Recipe {
        name: "ar_nav_wayfinder_ground_a",
        prompt: GROUND_PROMPT,
        negative: GROUND_NEGATIVE,
        seed: 361_701,
    },
    Recipe {
        name: "ar_nav_wayfinder_ground_b",
        prompt: GROUND_PROMPT,
        negative: GROUND_NEGATIVE,
        seed: 361_702,
    },
];

/// Gate frame geometry, local px round the frame's centre (y down). Outer size.
const GATE_W: f32 = 1800.0;
/// Outer height.
const GATE_H: f32 = 760.0;
/// Width of a post and depth of the lintel (the nine-slice border).
const GATE_T: f32 = 180.0;
/// Extrusion thickness toward the viewer.
const GATE_THICK: f32 = 140.0;
/// Machined chamfer on every member's front edges.
const GATE_BEVEL: f32 = 22.0;
/// Light-guide width on each member's front face.
const GUIDE_W: f32 = 44.0;
/// Light-guide height above the member's face.
const GUIDE_THICK: f32 = 10.0;
/// Margin round the frame inside the render (room for the chamfer highlights).
const GATE_MARGIN: f32 = 124.0;
/// Output px per local px of the master (4096 x 2048).
const GATE_SCALE: f32 = 2.0;
/// Runtime size of the frame and glow (px).
const GATE_RUNTIME: (usize, usize) = (512, 256);
/// Cycles samples for both renders.
const GATE_SAMPLES: u32 = 384;
/// Emission strength of the lit guides' channel floor.
const GLOW_STRENGTH: f32 = 6.0;

/// Builds the ground candidates and the runtime tile, the gate frame and its glow, copies the
/// masters to the masters store and writes the dash's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok();
    let mut rows = Vec::new();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the road ground.
    let tex_dir = scratch.join("textures");
    let mut ground_paths = Vec::with_capacity(GROUND.len());
    for r in &GROUND {
        if ctx
            .only
            .as_deref()
            .is_some_and(|o| !r.name.contains(o) && o != "ground")
        {
            continue;
        }
        println!("  texture {} (seed {})", r.name, r.seed);
        let path = texture::make_texture(&ctx.paths, r, GROUND_SIZE, &tex_dir)?;
        let im = img::load(&path)?.to_channels(3);
        println!(
            "    {} {}x{}, tile seam score {:.4}",
            path.display(),
            im.w,
            im.h,
            img::tile_seam_score(&im)
        );
        let preview = write_preview(&im, &path, &scratch.join("previews"))?;
        copy_master(
            masters.as_deref(),
            &path,
            &mut master_rows,
            "ComfyUI ground candidate, 4096 px seamless sRGB",
        );
        copy_master(
            masters.as_deref(),
            &preview,
            &mut master_rows,
            "1024 px preview of the ground candidate above",
        );
        ground_paths.push((r, path));
    }
    if let Some((r, path)) = ground_paths.iter().find(|(r, _)| r.name == GROUND[GROUND_PICK].name) {
        let tile = ground_tile(&img::load(path)?.to_channels(3));
        let rel = format!("{DIR}/ground.png");
        let bytes = img::save_png(&tile, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `ground.png` | road ground grain, greyscale, seamless, levels stretched to 0..1 (the dash tints it to 6 % luminance or less) | {s}x{s} | {kb} KB | comfyui:ar_nav_wayfinder::GROUND (SDXL base 1.0 + refiner when installed, seam pass at denoise 0.55, 4x-UltraSharp, {GROUND_SIZE} px) seed={seed} prompt=\"{GROUND_PROMPT}\" | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp (CC BY-NC-SA 4.0, kept by TJX 2026-12-09); MIT (asset-forge) | the asphalt grain inside the road edges, in perspective, world-fixed. Master `{name}.png` |",
            s = GROUND_RUNTIME,
            kb = bytes / 1024,
            seed = r.seed,
            name = r.name,
        ));
    }

    // 2. Blender: the next-gate frame, unlit and lit.
    if ctx.only.as_deref().is_none_or(|o| o == "gate") {
        let frame_dir = scratch.join("gate_frame");
        let glow_dir = scratch.join("gate_glow");
        let unlit = gate_scene("ar_nav_wayfinder_gate_frame", false).render(&ctx.paths, &frame_dir)?;
        let lit = gate_scene("ar_nav_wayfinder_gate_glow", true).render(&ctx.paths, &glow_dir)?;
        let beauty = unlit
            .beauty
            .first()
            .cloned()
            .unwrap_or_else(|| frame_dir.join("beauty_0.png"));
        let glow = lit.emission.clone().unwrap_or_else(|| glow_dir.join("emission.png"));
        let (rw, rh) = GATE_RUNTIME;
        let frame_img = img::load(&beauty)?.to_channels(4).resize(rw, rh, false);
        let glow_img = glow_mask(&img::load(&glow)?).resize(rw, rh, false);
        let fb = img::save_png(&frame_img, &ctx.abs(&format!("{DIR}/gate_frame.png")), false, true)?;
        let gb = img::save_png(&glow_img, &ctx.abs(&format!("{DIR}/gate_glow.png")), false, true)?;
        let inset = (GATE_T + GATE_MARGIN) / (GATE_W + 2.0 * GATE_MARGIN);
        rows.push(format!(
            "| `gate_frame.png` | next-gate frame, straight alpha, sRGB; nine-slice border {inset:.3} of the width on every side | {rw}x{rh} | {kb} KB | blender:hero (Cycles {GATE_SAMPLES} samples, ortho, hero rig key -135°, Standard view) parts: two posts and a lintel {GATE_W}x{GATE_H} px, members {GATE_T} px, extruded {GATE_THICK} px, chamfer {GATE_BEVEL} px, black anodised aluminium; {GUIDE_W} px sapphire light guides (IOR 1.77) over a piano-black channel | MIT (asset-forge) | the solid gate frames on the road, drawn as a nine-slice. Master `gate_frame_beauty.png` (4096x2048, 16-bit) |",
            kb = fb / 1024,
        ));
        rows.push(format!(
            "| `gate_glow.png` | the lit light guides only, white, straight alpha (alpha = light), sRGB | {rw}x{rh} | {kb} KB | blender:hero, the same parts with the channel floors emissive (strength {GLOW_STRENGTH}), emission pass | MIT (asset-forge) | added over `gate_frame.png`, tinted amber (next gate) or ink (solid far gate). Master `gate_glow_emission.png` (4096x2048, 16-bit) |",
            kb = gb / 1024,
        ));
        copy_master_as(
            masters.as_deref(),
            &beauty,
            "gate_frame_beauty.png",
            &mut master_rows,
            "Blender beauty of the unlit gate frame, 4096x2048, 16-bit straight alpha",
        );
        copy_master_as(
            masters.as_deref(),
            &glow,
            "gate_glow_emission.png",
            &mut master_rows,
            "Blender emission pass of the lit light guides, 4096x2048, 16-bit",
        );
    }

    // The dash's own ledger.
    let mut md = String::from(
        "# ArNavWayfinder assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters ar_nav_wayfinder build --set ar_nav_wayfinder` (recipe `tools/asset-forge/src/recipes/ar_nav_wayfinder.rs`, local GPU lane). The dash draws the road edges, rails, gear and readouts itself; without these files it draws a flat road fill and the kit's vector gate frames.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str(
        "\n## 4K masters (`D:\\FH6\\dashes\\ar_nav_wayfinder\\masters\\`)\n\n| File | What it is |\n|---|---|\n",
    );
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (runtime files + ASSETS.md)");
    Ok(())
}

/// The gate frame: two posts and a lintel with a light guide on each member. `lit` makes the
/// guides' channel floors emissive and renders the emission pass too.
fn gate_scene(name: &str, lit: bool) -> Scene {
    let (w, h) = (GATE_W + 2.0 * GATE_MARGIN, GATE_H + 2.0 * GATE_MARGIN);
    let mut s = Scene::new(name, Frame::rect(-w * 0.5, -h * 0.5, w, h).scaled(GATE_SCALE));
    s.samples = GATE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: false,
        data: false,
        ao: false,
        rmh: false,
        emission: lit,
    };
    for p in gate_parts(lit) {
        s.add(p);
    }
    s
}

/// The parts of [`gate_scene`].
fn gate_parts(lit: bool) -> Vec<Part> {
    let body = mat::anodised([0.018, 0.019, 0.022]);
    let floor: Mat = if lit {
        mat::emissive([1.0, 1.0, 1.0], GLOW_STRENGTH)
    } else {
        mat::piano_black()
    };
    let (hw, hh, t) = (GATE_W * 0.5, GATE_H * 0.5, GATE_T);
    let post_x = hw - t * 0.5;
    let lintel_y = -hh + t * 0.5;
    let lintel_w = GATE_W - 2.0 * t;
    let mut parts = Vec::new();
    for (side, sx) in [("l", -1.0), ("r", 1.0)] {
        parts.push(Part::extrude(
            &format!("post_{side}"),
            Outline::rrect(sx * post_x, 0.0, t, GATE_H, GATE_BEVEL, 6),
            0.0,
            GATE_THICK,
            GATE_BEVEL,
            body.clone(),
        ));
    }
    parts.push(Part::extrude(
        "lintel",
        Outline::rrect(0.0, lintel_y, lintel_w, t, GATE_BEVEL * 0.5, 6),
        0.0,
        GATE_THICK,
        GATE_BEVEL,
        body,
    ));
    // Light guides: a thin channel floor under a clear sapphire cover, centred on each member.
    let guides = [
        ("guide_l", -post_x, 0.0, GUIDE_W, GATE_H - t * 0.6),
        ("guide_r", post_x, 0.0, GUIDE_W, GATE_H - t * 0.6),
        ("guide_top", 0.0, lintel_y, lintel_w - t * 0.6, GUIDE_W),
    ];
    for (n, cx, cy, gw, gh) in guides {
        parts.push(Part::extrude(
            &format!("{n}_floor"),
            Outline::rrect(cx, cy, gw - 8.0, gh - 8.0, 6.0, 4),
            GATE_THICK,
            1.0,
            0.0,
            floor.clone(),
        ));
        parts.push(Part::extrude(
            n,
            Outline::rrect(cx, cy, gw, gh, GUIDE_W * 0.5, 6),
            GATE_THICK + 1.0,
            GUIDE_THICK,
            4.0,
            mat::sapphire(),
        ));
    }
    parts
}

/// The runtime ground tile: luminance only, levels stretched so the 2nd and 98th percentiles
/// land on 0 and 1 (the dash sets the final level), seamless at [`GROUND_RUNTIME`] px.
fn ground_tile(src: &Img) -> Img {
    let small = src.resize(GROUND_RUNTIME, GROUND_RUNTIME, true);
    let mut lum: Vec<f32> = (0..small.h)
        .flat_map(|y| (0..small.w).map(move |x| (x, y)))
        .map(|(x, y)| img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2)))
        .collect();
    let mut sorted = lum.clone();
    sorted.sort_by(f32::total_cmp);
    let (lo, hi) = levels(&sorted);
    for v in &mut lum {
        *v = ((*v - lo) / (hi - lo).max(1e-4)).clamp(0.0, 1.0);
    }
    let out = Img::from_fn(small.w, small.h, 3, |x, y| {
        let v = lum[y * small.w + x];
        [v, v, v, 1.0]
    });
    img::make_seamless(&out, 0.04)
}

/// The 2nd and 98th percentiles of sorted values (0 and 1 when empty).
fn levels(sorted: &[f32]) -> (f32, f32) {
    if sorted.is_empty() {
        return (0.0, 1.0);
    }
    let at = |q: f32| sorted[((sorted.len() - 1) as f32 * q).round() as usize];
    (at(0.02), at(0.98))
}

/// The glow as white light with its brightness in alpha (straight), so the kit's tint sets the
/// colour and the alpha the amount.
fn glow_mask(src: &Img) -> Img {
    let src = src.to_channels(4);
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let l = img::luma(src.get(x, y, 0), src.get(x, y, 1), src.get(x, y, 2)) * src.get(x, y, 3);
        [1.0, 1.0, 1.0, l.clamp(0.0, 1.0)]
    })
}

/// Writes a 1024 px preview of one master; returns its path.
fn write_preview(src: &Img, path: &Path, dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
    let (w, h) = (
        ((src.w as f32 * scale).round() as usize).max(1),
        ((src.h as f32 * scale).round() as usize).max(1),
    );
    let small = src.resize(w, h, false);
    let out = dir.join(format!("{}_preview.png", stem(path)));
    img::save_png(&small, &out, false, true)?;
    Ok(out)
}

/// Copies a master under its own name and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, rows: &mut Vec<String>, what: &str) {
    let name = src
        .file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string());
    copy_master_as(masters, src, &name, rows, what);
}

/// Copies a master under `name` (when the masters store is there) and notes it for the ledger.
fn copy_master_as(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>, what: &str) {
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => String::new(),
            Err(e) => format!(" (copy failed: {e})"),
        },
        None => " (masters store not connected; in the forge scratch)".into(),
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

/// A path's file stem.
fn stem(p: &Path) -> String {
    p.file_stem()
        .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_candidates_have_distinct_names_and_seeds() {
        assert_ne!(GROUND[0].name, GROUND[1].name);
        assert_ne!(GROUND[0].seed, GROUND[1].seed);
        assert!(GROUND_PICK < GROUND.len());
        for r in &GROUND {
            assert!(r.name.starts_with("ar_nav_wayfinder_"));
        }
    }

    #[test]
    fn ground_prompt_is_greyscale_grain_without_markings() {
        assert!(GROUND_PROMPT.contains("greyscale"));
        assert!(GROUND_PROMPT.contains("seamless"));
        for word in ["road markings", "perspective", "colour", "cracks"] {
            assert!(GROUND_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn gate_has_two_posts_a_lintel_and_three_guides() {
        let unlit = gate_parts(false);
        let lit = gate_parts(true);
        assert_eq!(unlit.len(), 3 + 3 * 2);
        assert_eq!(lit.len(), unlit.len());
        // The guides sit on the members' front faces, above the body.
        let top = unlit.iter().map(Part::top).fold(0.0, f32::max);
        assert!((top - (GATE_THICK + 1.0 + GUIDE_THICK)).abs() < 1e-3);
    }

    #[test]
    fn gate_master_is_4k_wide_and_runtime_keeps_its_aspect() {
        let s = gate_scene("t", false);
        let (rx, ry) = s.frame.resolution();
        assert_eq!(rx, 4096);
        assert_eq!(ry, 2016);
        let aspect_master = rx as f32 / ry as f32;
        let aspect_runtime = GATE_RUNTIME.0 as f32 / GATE_RUNTIME.1 as f32;
        assert!((aspect_master - aspect_runtime).abs() < 0.04);
        assert!(gate_scene("t", true).passes.emission);
        assert!(!s.passes.emission);
    }

    #[test]
    fn levels_take_the_2nd_and_98th_percentiles() {
        let v: Vec<f32> = (0..=100).map(|i| i as f32 / 100.0).collect();
        let (lo, hi) = levels(&v);
        assert!((lo - 0.02).abs() < 1e-6);
        assert!((hi - 0.98).abs() < 1e-6);
        assert_eq!(levels(&[]), (0.0, 1.0));
    }

    #[test]
    fn glow_mask_is_white_with_light_in_alpha() {
        let src = Img::from_fn(2, 1, 4, |x, _| {
            if x == 0 {
                [0.0, 0.0, 0.0, 1.0]
            } else {
                [1.0, 1.0, 1.0, 1.0]
            }
        });
        let m = glow_mask(&src);
        assert!(m.get(0, 0, 3) < 1e-6);
        assert!(m.get(1, 0, 3) > 0.99);
        assert!((m.get(0, 0, 0) - 1.0).abs() < 1e-6);
    }
}
