//! ArNavWayfinder's bespoke assets (`assets/clusters/ar_nav_wayfinder/`, ledger
//! `assets/clusters/ar_nav_wayfinder/ASSETS.md`), set `ar_nav_wayfinder`.
//!
//! Board R3.1 (R0 PASS, Lead · Design, 2026-12-16) names two physical things; everything else
//! on the dash (the rails, the road edges, the gear, the readouts, the ribbon) is live and drawn
//! by the kit. Order (ComfyUI first, Blender last):
//! - **Road ground (ComfyUI SDXL, then a patch blend here):** a greyscale asphalt macro, two
//!   seeds for the 1:1 vet. v3: one SDXL photograph per seed at its native 1024 px (no seam
//!   repaint, no upscaler: v2's repainted centre cross came out as smoother tarmac than the rest,
//!   and 4x-UltraSharp drew hatching into the grit), its lighting evened out, then laid as a
//!   4096 px tile of overlapping patches of that photograph at 1:1 with variance-preserving
//!   blending ([`patch_tile`]), seamless by construction. The dash lays it inside the road edges
//!   in perspective (horizontal bands, world-fixed, so it scrolls with speed and proves the road
//!   is a second depth) at 6 % luminance or less (TASK step 3, RESEARCH §5 item 8 b).
//! - **Next-gate frame (Blender, Cycles):** the hero part of the board's note: two posts and a
//!   lintel machined as one piece of black anodised aluminium, its chamfered edges catching the
//!   upper-left key (the board's "lit left edge"), one continuous frosted acrylic light guide
//!   running round its front face. Two renders of the same parts: `gate_frame.png` (the guide unlit: frosted acrylic over
//!   a black channel) and `gate_glow.png` (the guide lit, emitters only, white). The kit draws
//!   the frame as a nine-slice (the posts keep their on-screen width at any gate distance) and
//!   adds the glow tinted amber for the next gate or ink for a solid far gate. A gate seen only
//!   once stays the kit's dashed outline.
//!
//! `cargo run --release -p asset-forge -- --masters ar_nav_wayfinder build --set
//! ar_nav_wayfinder` (hold the local GPU lock, rule 15). Every step is cached by fingerprint.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{Models, Recipe, NEGATIVE};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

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

/// Ground prompt: road material only, top down, greyscale, no markings. v2: v1 (seeds 361701
/// and 361702) drew rounded river pebbles at too large a scale; this asks for the dense, fine,
/// angular grit of worn tarmac. v3 keeps it and asks for one even field (the patch blend needs
/// no feature that would repeat).
const GROUND_PROMPT: &str = "close-up photograph looking straight down at worn dark tarmac road \
    surface, dense fine angular grit and sand pressed into matte black bitumen, tiny sharp stone \
    chips a few millimetres across, rough porous texture, uniform and even all over, sharp focus, \
    even overcast daylight, flat orthographic view filling the whole frame, monochrome greyscale, \
    seamless tileable texture";

/// Size of the SDXL photograph each ground tile is laid from (px, SDXL's native size).
const GROUND_BASE: usize = 1024;
/// Patch grid of the ground tile: one patch centre every `GROUND_CELL` px of the tile.
const GROUND_CELL: usize = 256;
/// Radius of the box blur (3 passes) that takes the photograph's lighting out (px).
const GROUND_FLATTEN: usize = 40;

/// Ground negative: anything that would read as a picture on the road rather than its grain.
const GROUND_NEGATIVE: &str = "road markings, painted lines, white lines, yellow lines, arrows, \
    cracks, potholes, puddles, water, leaves, tyre marks, manhole, kerb, perspective, horizon, \
    shadow of a person, colour, blue, green, red, brown tint, pebbles, river stones, rounded \
    stones, cobblestones, gravel beach, polished stones, large stones";

/// The ground candidates: one prompt, two seeds.
const GROUND: [Recipe; 2] = [
    Recipe {
        name: "ar_nav_wayfinder_ground_e",
        prompt: GROUND_PROMPT,
        negative: GROUND_NEGATIVE,
        seed: 361_705,
    },
    Recipe {
        name: "ar_nav_wayfinder_ground_f",
        prompt: GROUND_PROMPT,
        negative: GROUND_NEGATIVE,
        seed: 361_706,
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
        let (photo, path) = ground_master(&ctx.paths, r, &tex_dir)?;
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
            &photo,
            &mut master_rows,
            "the SDXL photograph the ground candidate below is laid from, 1024 px sRGB, as ComfyUI wrote it",
        );
        copy_master(
            masters.as_deref(),
            &path,
            &mut master_rows,
            "ground candidate, 4096 px seamless greyscale tile of 1:1 patches of the photograph above",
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
            "| `ground.png` | road ground grain, greyscale, seamless, levels stretched to 0..1 (the dash tints it to 6 % luminance or less) | {s}x{s} | {kb} KB | comfyui:ar_nav_wayfinder::GROUND (SDXL base 1.0 + refiner when installed, {GROUND_BASE} px txt2img, no upscaler) then asset-forge patch_tile ({GROUND_SIZE} px, patch grid {GROUND_CELL} px, lighting flattened at radius {GROUND_FLATTEN}) seed={seed} prompt=\"{GROUND_PROMPT}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the asphalt grain inside the road edges, in perspective, world-fixed. Master `{name}.png` |",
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
            "| `gate_frame.png` | next-gate frame, straight alpha, sRGB; nine-slice border {inset:.3} of the width on every side | {rw}x{rh} | {kb} KB | blender:hero (Cycles {GATE_SAMPLES} samples, ortho, hero rig key -135°, Standard view) parts: two posts and a lintel {GATE_W}x{GATE_H} px, members {GATE_T} px, extruded {GATE_THICK} px, chamfer {GATE_BEVEL} px, black anodised aluminium; one {GUIDE_W} px frosted acrylic light guide (IOR 1.49, roughness 0.35) over a piano-black channel | MIT (asset-forge) | the solid gate frames on the road, drawn as a nine-slice. Master `gate_frame_beauty.png` (4096x2048, 16-bit) |",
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
    // v2: one machined piece (v1's three separate bars read as plastic trim with gaps). v3: the
    // v2 face still mirrored the overhead softbox as a flat mid grey (satin plastic), so the dyed
    // oxide is mostly metal now with no clear coat: the face stays near black with its bead-blast
    // grain, and only the chamfers catch the key.
    let body = mat::anodised([0.012, 0.012, 0.014])
        .set("metallic", 0.8)
        .set("coat", 0.0)
        .rough(0.34);
    // v3: a frosted acrylic diffuser (PMMA, IOR 1.49) in place of v2's mirror sapphire, which
    // showed the softbox's edge as a dark wedge on one post; a diffuser reads even all round.
    let guide = mat::glass([0.95, 0.96, 1.0]).set("ior", 1.49).rough(0.35);
    let floor: Mat = if lit {
        mat::emissive([1.0, 1.0, 1.0], GLOW_STRENGTH)
    } else {
        mat::piano_black()
    };
    let (hw, hh, t) = (GATE_W * 0.5, GATE_H * 0.5, GATE_T);
    // One continuous light guide along the frame's centre line, stopping short of the feet.
    let inset = (t - GUIDE_W) * 0.5;
    let (g_hw, g_top, g_bottom) = (hw - inset, -hh + inset, hh - t * 0.3);
    vec![
        Part::extrude(
            "frame",
            arch(hw, -hh, hh, t, 40.0, 12.0),
            0.0,
            GATE_THICK,
            GATE_BEVEL,
            body,
        ),
        Part::extrude(
            "guide_floor",
            arch(g_hw - 4.0, g_top + 4.0, g_bottom - 4.0, GUIDE_W - 8.0, 56.0, 20.0),
            GATE_THICK,
            1.0,
            0.0,
            floor,
        ),
        Part::extrude(
            "guide",
            arch(g_hw, g_top, g_bottom, GUIDE_W, 60.0, 16.0),
            GATE_THICK + 1.0,
            GUIDE_THICK,
            4.0,
            guide,
        ),
    ]
}

/// A ∩ outline (two posts and a lintel as one piece): outer half width `hw`, top edge `top`,
/// feet at `bottom`, members `t` wide, outer corner radius `r_out`, inner corner radius `r_in`.
/// Points run the way [`Outline::rrect`]'s do (clockwise on screen, y down).
fn arch(hw: f32, top: f32, bottom: f32, t: f32, r_out: f32, r_in: f32) -> Outline {
    const SEGS: usize = 10;
    let arc = |pts: &mut Vec<[f32; 2]>, c: [f32; 2], r: f32, a0: f32, a1: f32| {
        for i in 0..=SEGS {
            let a = (a0 + (a1 - a0) * i as f32 / SEGS as f32).to_radians();
            pts.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
        }
    };
    let mut p = vec![[-hw, bottom]];
    arc(&mut p, [-hw + r_out, top + r_out], r_out, 180.0, 270.0);
    arc(&mut p, [hw - r_out, top + r_out], r_out, 270.0, 360.0);
    p.push([hw, bottom]);
    p.push([hw - t, bottom]);
    arc(&mut p, [hw - t - r_in, top + t + r_in], r_in, 0.0, -90.0);
    arc(&mut p, [-hw + t + r_in, top + t + r_in], r_in, -90.0, -180.0);
    p.push([-hw + t, bottom]);
    Outline { points: p }
}

/// One ground candidate: the SDXL photograph (cached by a fingerprint of its graph) and the
/// 4096 px tile laid from it. Returns (photograph, tile).
fn ground_master(paths: &Paths, r: &Recipe, dir: &Path) -> Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let photo = dir.join(format!("{}_photo.png", r.name));
    let tile = dir.join(format!("{}.png", r.name));
    let mut job = Job::new(r.prompt, &format!("{NEGATIVE}, {}", r.negative), r.seed);
    job.prefix = format!("hero_{}", r.name);
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = crate::ledger::fingerprint(&[graph.as_bytes()]);
    let fp_path = photo.with_extension("fp");
    let fresh = photo.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp);
    if !fresh {
        let c = Comfy::connect(paths)?;
        job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
        let images = c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?;
        c.free();
        let png = images
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", format!("{}: no image", r.name)))?;
        img::write_file(&photo, &png)?;
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    let field = flatten_light(&img::load(&photo)?.to_channels(3));
    let t = patch_tile(&field, GROUND_BASE, GROUND_SIZE, GROUND_CELL, r.seed);
    img::save_png(&t, &tile, true, true)?;
    Ok((photo, tile))
}

/// The photograph's luminance at [`GROUND_BASE`] px with its lighting taken out: each pixel
/// less a wide blur of its surroundings (three box passes of radius [`GROUND_FLATTEN`]), plus
/// the mean, so patches from anywhere in it match in level.
fn flatten_light(src: &Img) -> Vec<f32> {
    let n = GROUND_BASE;
    let s = if src.w == n && src.h == n {
        src.clone()
    } else {
        src.resize(n, n, false)
    };
    let lum: Vec<f32> = (0..n * n)
        .map(|i| {
            let (x, y) = (i % n, i / n);
            grey(s.get(x, y, 0), s.get(x, y, 1), s.get(x, y, 2))
        })
        .collect();
    let mut low = lum.clone();
    for _ in 0..3 {
        low = img::box_blur_wrap(&low, n, n, GROUND_FLATTEN);
    }
    let mean = mean_of(&lum);
    lum.iter().zip(&low).map(|(v, l)| v - l + mean).collect()
}

/// A seamless `size` px greyscale tile laid from an `n`×`n` field: a patch grid of `cell` px
/// (wrapping at `size`, so the tile is seamless by construction), each grid point showing the
/// field round its own random centre, turned or mirrored by one of the eight square symmetries,
/// at 1:1. Each pixel blends its cell's four patches with bilinear weights sharpened to the
/// third power (most pixels come from one patch) and divides by the weights' root sum of
/// squares, so the blend keeps the field's contrast instead of averaging it away.
fn patch_tile(field: &[f32], n: usize, size: usize, cell: usize, seed: u64) -> Img {
    const MARGIN: usize = 16;
    let period = (size / cell.max(1)).max(1);
    let mean = mean_of(field);
    let lo = cell + MARGIN;
    let span = n.saturating_sub(2 * (cell + MARGIN)).max(1);
    let verts: Vec<(isize, isize, u64)> = (0..period * period)
        .map(|k| {
            let h = mix64(seed ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let cx = lo + (h & 0xffff) as usize % span;
            let cy = lo + ((h >> 16) & 0xffff) as usize % span;
            (cx as isize, cy as isize, (h >> 32) & 7)
        })
        .collect();
    let at = |sx: isize, sy: isize| -> f32 {
        if sx < 0 || sy < 0 || sx as usize >= n || sy as usize >= n {
            return mean;
        }
        field.get(sy as usize * n + sx as usize).copied().unwrap_or(mean)
    };
    Img::from_fn(size, size, 3, |x, y| {
        let (ci, cj) = (x / cell, y / cell);
        let fx = (x % cell) as f32 / cell as f32;
        let fy = (y % cell) as f32 / cell as f32;
        let corners = [
            (0, 0, (1.0 - fx) * (1.0 - fy)),
            (1, 0, fx * (1.0 - fy)),
            (0, 1, (1.0 - fx) * fy),
            (1, 1, fx * fy),
        ];
        let total: f32 = corners.iter().map(|c| c.2.powi(3)).sum();
        let (mut acc, mut w2) = (0.0_f32, 0.0_f32);
        for (a, b, w) in corners {
            let w = w.powi(3) / total.max(1e-12);
            if w <= 0.0 {
                continue;
            }
            let (vi, vj) = ((ci + a) % period, (cj + b) % period);
            let Some(&(cx, cy, sym)) = verts.get(vj * period + vi) else {
                continue;
            };
            let dx = x as isize - ((ci + a) * cell) as isize;
            let dy = y as isize - ((cj + b) * cell) as isize;
            let (tx, ty) = symmetry(sym, dx, dy);
            acc += w * (at(cx + tx, cy + ty) - mean);
            w2 += w * w;
        }
        let v = (mean + acc / w2.sqrt().max(1e-6)).clamp(0.0, 1.0);
        [v, v, v, 1.0]
    })
}

/// One of the eight symmetries of the square (`k` 0..7) applied to an offset.
fn symmetry(k: u64, dx: isize, dy: isize) -> (isize, isize) {
    match k & 7 {
        0 => (dx, dy),
        1 => (-dx, dy),
        2 => (dx, -dy),
        3 => (-dx, -dy),
        4 => (dy, dx),
        5 => (-dy, dx),
        6 => (dy, -dx),
        _ => (-dy, -dx),
    }
}

/// The grey with the same luminance as an sRGB-encoded colour, itself sRGB-encoded.
/// ([`img::luma`] returns linear light, and a PNG holds encoded values: saved as it is, the
/// v3 tile came out at a sixth of the photograph's level.)
fn grey(r: f32, g: f32, b: f32) -> f32 {
    img::srgb_encode(img::luma(r, g, b))
}

/// The mean of a field, summed in f64 (an f32 sum of a 4K field drifts).
fn mean_of(v: &[f32]) -> f32 {
    (v.iter().map(|&x| f64::from(x)).sum::<f64>() / v.len().max(1) as f64) as f32
}

/// SplitMix64's finaliser: a well-mixed 64-bit hash of `z`.
fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The runtime ground tile: luminance only, levels stretched so the 2nd and 98th percentiles
/// land on 0 and 1 (the dash sets the final level), seamless at [`GROUND_RUNTIME`] px (the
/// master is seamless, and the resize wraps).
fn ground_tile(src: &Img) -> Img {
    let small = src.resize(GROUND_RUNTIME, GROUND_RUNTIME, true);
    let mut lum: Vec<f32> = (0..small.h)
        .flat_map(|y| (0..small.w).map(move |x| (x, y)))
        .map(|(x, y)| grey(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2)))
        .collect();
    let mut sorted = lum.clone();
    sorted.sort_by(f32::total_cmp);
    let (lo, hi) = levels(&sorted);
    for v in &mut lum {
        *v = ((*v - lo) / (hi - lo).max(1e-4)).clamp(0.0, 1.0);
    }
    Img::from_fn(small.w, small.h, 3, |x, y| {
        let v = lum.get(y * small.w + x).copied().unwrap_or(0.0);
        [v, v, v, 1.0]
    })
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
    fn gate_is_one_frame_with_one_guide() {
        let unlit = gate_parts(false);
        let lit = gate_parts(true);
        assert_eq!(unlit.len(), 3);
        assert_eq!(lit.len(), unlit.len());
        // The guides sit on the members' front faces, above the body.
        let top = unlit.iter().map(Part::top).fold(0.0, f32::max);
        assert!((top - (GATE_THICK + 1.0 + GUIDE_THICK)).abs() < 1e-3);
    }

    #[test]
    fn arch_is_a_closed_ring_round_the_opening_with_the_set_size() {
        let o = arch(900.0, -380.0, 380.0, 180.0, 40.0, 12.0);
        let (x0, y0, x1, y1) = o.bounds();
        assert!((x0 + 900.0).abs() < 1e-3 && (x1 - 900.0).abs() < 1e-3);
        assert!((y0 + 380.0).abs() < 1e-3 && (y1 - 380.0).abs() < 1e-3);
        // Area of the ∩ less what the four rounded corners cut away, within a few per cent.
        let full = 1800.0 * 760.0 - 1440.0 * 580.0;
        assert!((o.area().abs() - full).abs() / full < 0.02, "area {}", o.area());
        assert!(o.area() > 0.0, "clockwise on screen, as Outline::rrect");
        // The opening's middle is not inside the members: no point lies within it.
        assert!(o.points.iter().all(|p| !(p[0].abs() < 700.0 && p[1] > -190.0)));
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
    fn patch_tile_is_seamless_and_keeps_a_flat_field_flat() {
        let n = 96;
        let field: Vec<f32> = (0..n * n).map(|i| (mix64(i as u64) & 0xff) as f32 / 255.0).collect();
        let t = patch_tile(&field, n, 64, 16, 7);
        assert_eq!((t.w, t.h), (64, 64));
        // The step across the wrap is no bigger than a step inside the tile.
        let (mut inner, mut wrap) = (0.0_f32, 0.0_f32);
        for y in 0..64 {
            wrap += (t.get(0, y, 0) - t.get(63, y, 0)).abs();
            inner += (t.get(32, y, 0) - t.get(31, y, 0)).abs();
        }
        assert!(wrap < inner * 1.5 + 1e-3, "wrap {wrap} inner {inner}");
        // At a grid point the pixel is the field at that patch's centre (one patch, 1:1).
        let mean = mean_of(&field);
        assert!((0..64).any(|x| (t.get(x, 0, 0) - mean).abs() > 1e-3));
        let flat = vec![0.4_f32; n * n];
        let f = patch_tile(&flat, n, 32, 8, 3);
        assert!((0..32).all(|x| (f.get(x, x, 0) - 0.4).abs() < 1e-4));
    }

    #[test]
    fn a_grey_photograph_keeps_its_level_in_the_tile() {
        let photo = Img::from_fn(64, 64, 3, |_, _| [0.19, 0.19, 0.19, 1.0]);
        let field = flatten_light(&photo);
        assert!((mean_of(&field) - 0.19).abs() < 1e-3, "{}", mean_of(&field));
        let tile = patch_tile(&field, GROUND_BASE, 32, 8, 5);
        assert!((tile.get(3, 9, 0) - 0.19).abs() < 1e-3);
    }

    #[test]
    fn symmetries_keep_the_offset_length_and_are_all_different() {
        let mut seen = Vec::new();
        for k in 0..8 {
            let (x, y) = symmetry(k, 3, 1);
            assert_eq!(x * x + y * y, 10);
            assert!(!seen.contains(&(x, y)), "{k}");
            seen.push((x, y));
        }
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
