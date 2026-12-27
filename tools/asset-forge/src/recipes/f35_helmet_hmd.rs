//! F35HelmetHmd's bespoke assets (`assets/clusters/f35_helmet_hmd/`), set `f35_helmet_hmd`.
//!
//! The real helmet draws its stroke symbology over the DAS infrared and night-vision video of
//! the world (`RESEARCH.md` R1, R10; reference 8, the F-15E LANTIRN frame, is the public
//! analogue). The dash has no sensor video, so its replacement is a dim night cloud deck below
//! the horizon, behind the lower half of the cockpit page (`RESEARCH.md` section 5, replacement
//! B; sections 11.12 and 11.13). It is scenery, never presented as sensor data (the family's
//! honesty rule): no target, track, map or traffic is ever drawn on it.
//!
//! Order (texture first, Blender last; `CLUSTER_PROMPT.md` "Asset rules"):
//! - **ComfyUI (SDXL img2img over a computed layout, a periodic fix, the 4x upscale):** a seamless
//!   4096 px top-down tile of a closed-cell stratocumulus deck, graded to a night infrared tone
//!   ([`finish`]). The rounds before it, and why each one went:
//!   - 1 (`_a`, `_b`, free txt2img): perspective skies with a horizon, a seam cross, colour speckle.
//!   - 2 (`_c`, `_d`, restyle over Worley cells): cracked mud on a visible grid.
//!   - 3 (`_e`, `_f`, warped cells, wider gaps): Tools · Asset check sent `_f` back on 2026-12-21
//!     (A11: the shared half-offset seam pass drew a lattice at 2 x 2) and on 2026-12-22 (A4,
//!     against NASA's MODIS photo of the deck off Chile, 2017-11-28): separate heads made of hard
//!     balls with wide dark gaps, where the real deck is broad soft mounds that touch, with thin
//!     grey veil between them, narrow torn gaps and wispy edges.
//!   - 4 (`_g` to `_j`, [`DECK`]): [`deck_layout`] computes that form, SDXL restyles it as a
//!     satellite photograph, and [`periodic_restyle`] makes it tile without the seam pass.
//!
//!   Masters only; Tools · Asset check passes one before anything uses it.
//! - **Blender (Cycles):** the passed tile as a real cloud volume ([`BAND_BPY`]): a slab of
//!   scattering density whose top follows the tile (mound height, torn gaps), broken up by noise and
//!   billows, on a deck curved with the earth, lit by a low moon, seen from [`CAM_HEIGHT_M`] above
//!   with a level camera. [`haze`] then fades it by distance into a faint airglow at the limb. The
//!   flat emissive plane before it had no relief, a displaced mesh read as snow dunes.
//!   It renders a 4096 x 1024 luminance band with the level line on row [`HORIZON_ROW`] and the
//!   deck's limb below it by the real dip angle; the dash draws it at 1:1 under the conformal horizon
//!   line with faded edges, tinted the stroke hue and held under the 0.20 static cap.
//!
//! `cargo run --release -p asset-forge -- --masters f35_helmet_hmd build --set f35_helmet_hmd`
//! (hold the local lane's GPU lock). `--only cloud_deck` runs the ComfyUI stage alone; `--only
//! deck_band` runs the Blender stage, which needs [`PASSED_TILE`] set to the tile that passed.
//! Each stage is cached by its fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::comfy::Comfy;
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl::{self, Control, Job};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use crate::paths::Paths;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// This dash's folder name inside the masters store, and its asset set.
const SET: &str = "f35_helmet_hmd";

/// Runtime folder (repo-relative).
const DIR: &str = "assets/clusters/f35_helmet_hmd";

/// Size of each ComfyUI tile master (px).
const TILE_SIZE: usize = 4096;

/// The deck tile's positive prompt: the real thing, a satellite photograph of closed-cell
/// stratocumulus in greyscale. The night comes from [`finish`], not from the prompt: SDXL draws
/// clouds best at a normal exposure.
const DECK_PROMPT: &str = "satellite photograph looking straight down at a closed-cell stratocumulus \
    cloud deck over a dark ocean, greyscale, broad soft cloud mounds touching each other, thin \
    translucent grey veil of cloud between the mounds, a few narrow torn gaps with wispy feathered \
    edges, fine cloud filaments, smooth diffuse light, natural cloud texture, remote sensing image, \
    flat orthographic top-down view filling the whole frame, even exposure";

/// The deck tile's negative prompt: scenes, tints, the ball and cauliflower look of round 3, and
/// the ground looks of round 2.
const DECK_NEGATIVE: &str = "cauliflower, broccoli, popcorn, cotton balls, balls, spheres, bubbles, \
    foam, beads, hard edges, sharp outlines, cumulus towers, horizon, sky, stars, moon, sun, aircraft, \
    wing, contrail, land, mountains, coastline, city lights, roads, map, grid, symbols, colour, green, \
    blue, orange, tint, hurricane, lightning, painterly, brush strokes, hatching, cartoon, cracked mud, \
    dry earth, stone, marble, ice, snow, fur, leather, scales, crackle, tiles";

/// One tile candidate: the SDXL recipe, the computed layout's seed, the img2img denoise, the
/// ControlNet canny guide on the layout (strength, end of its schedule) and the refiner.
struct Tile {
    recipe: Recipe,
    layout_seed: u64,
    denoise: f32,
    canny: Option<(f32, f32)>,
    refiner: bool,
}

/// One round 4 candidate; they all share the prompt.
const fn deck_tile(
    name: &'static str,
    seed: u64,
    layout_seed: u64,
    denoise: f32,
    canny: Option<(f32, f32)>,
    refiner: bool,
) -> Tile {
    Tile {
        recipe: Recipe {
            name,
            prompt: DECK_PROMPT,
            negative: DECK_NEGATIVE,
            seed,
        },
        layout_seed,
        denoise,
        canny,
        refiner,
    }
}

/// The round 4 candidates: the two best of twelve layouts (clear mounds that touch, small and well
/// spread gaps, no straight valley), each held close and then given more of SDXL's own cloud. The
/// canny guide is off or weak: at round 3's 0.55 it traced every lobe into a hard-edged ball.
const DECK: [Tile; 4] = [
    deck_tile("f35_helmet_hmd_cloud_deck_g", 280_107, 280_441, 0.42, None, false),
    deck_tile("f35_helmet_hmd_cloud_deck_h", 280_108, 280_441, 0.55, None, true),
    deck_tile("f35_helmet_hmd_cloud_deck_i", 280_109, 280_449, 0.48, None, true),
    deck_tile(
        "f35_helmet_hmd_cloud_deck_j",
        280_110,
        280_449,
        0.65,
        Some((0.25, 0.5)),
        true,
    ),
];

/// The wrap margin (px at SDXL's 1024) put round the periodic 1024 tile before the 4x upscale,
/// so the upscaler sees cloud continuing across every edge; the crop takes it off again.
const WRAP_PAD: usize = 64;
/// The upscale model's factor.
const UPSCALE: usize = 4;
/// The upscaler's edge softening: a periodic three-pass box blur of this radius at 4096 px (close
/// to a Gaussian of sigma 6.5 px, about 1.6 px of SDXL's 1024) mixed in at this weight.
const SOFTEN_RADIUS: usize = 6;
const SOFTEN_MIX: f32 = 0.5;

/// The night grade on the linear luminance (p99.5 = 1): black point, gamma and peak. They land the
/// deck on the tone Tools · Asset check called fine on round 3 (linear p5 0.011, p95 0.565).
const NIGHT_BLACK: f32 = 0.05;
const NIGHT_GAMMA: f32 = 2.0;
const NIGHT_PEAK: f32 = 0.78;

/// The computed layout's size (px; SDXL works at 1024), its mounds per tile side (the broad ones
/// and the small ones on their backs) and the share of the deck torn open to the dark sea.
const LAYOUT_SIZE: usize = 1024;
const MOUNDS_BROAD: i64 = 9;
const MOUNDS_SMALL: i64 = 22;
const OPEN_SHARE: f32 = 0.018;

/// The tile Tools · Asset check passed (a [`DECK`] name), or `None` until one has. The Blender
/// stage refuses to run without it (the asset gate: no master is used before it passes).
const PASSED_TILE: Option<&str> = None;

/// The page's one scale (`RESEARCH.md` 11.12): the ladder, the flight path marker and this picture
/// all sit at 18 px per degree at 4K, as the real page has them all at one scale.
const PAGE_PX_PER_DEG: f32 = 18.0;
/// The band's render size (px), the row of its level line (pitch 0) and the camera's focal length
/// (px), which puts the runtime band, drawn at 1:1, on the page's scale.
const BAND_W: u32 = 4096;
const BAND_H: u32 = 1024;
const HORIZON_ROW: u32 = 288;
const FOCAL_PX: f32 = PAGE_PX_PER_DEG * 57.295_78 * (BAND_W as f32 / RUNTIME_W as f32);
/// Cycles samples, and the volume bounces that carry light into the shaded sides.
const SAMPLES: u32 = 48;
const BOUNCES: u32 = 8;
/// The earth's radius (m): it curves the deck and puts the limb below the level line.
const EARTH_R_M: f32 = 6_371_000.0;
/// Camera height above the deck's floor level (z = 0), and how far the volume reaches (m); [`haze`] covers
/// what lies between there and the limb.
const CAM_HEIGHT_M: f32 = 700.0;
const FAR_M: f32 = 45_000.0;
/// How far the slab reaches below and above that level (m): above every mound, below the camera.
const SLAB_BASE_M: f32 = 150.0;
const SLAB_TOP_M: f32 = 620.0;
/// The tile's ground size (m) and its turn off the view axis; the same tile again, larger and
/// turned the other way, varies the mounds from place to place, so no repeat lines up into rows.
const TILE_M: f32 = 9_000.0;
const TILE_ROT_DEG: f32 = 23.0;
const MIX_SCALE: f32 = 2.7;
const MIX_ROT_DEG: f32 = -37.0;
/// Cloud-top height: mounds from the tile and the broad swell from its larger copy (m).
const RELIEF_M: f32 = 340.0;
const SWELL_M: f32 = 180.0;
/// Break-up of the tops: fractal noise and smooth billows, each its size and height (m).
const NOISE_M: (f32, f32) = (420.0, 180.0);
const BILLOW_M: (f32, f32) = (330.0, 120.0);
/// The cloud's edge: the depth over which it thickens (m), and its scattering per metre.
const EDGE_M: f32 = 70.0;
const SIGMA: f32 = 0.02;
/// Cloud droplets scatter forward (Henyey-Greenstein g), and the sky's own light on the deck.
const ANISOTROPY: f32 = 0.55;
const AMBIENT: f32 = 0.04;
/// The moon: azimuth from the view axis, elevation (degrees) and strength.
const MOON: (f32, f32, f32) = (-70.0, 14.0, 4.0);
/// The haze: the distance over which the deck fades by 1 / e (m), the airglow it fades into (of
/// the deck's p99.5) and the angle over which that glow dies out above the limb (degrees).
const HAZE_M: f32 = 20_000.0;
const AIRGLOW: f32 = 0.10;
const AIRGLOW_DEG: f32 = 0.6;

/// Runtime band size (px): half the master, wide enough at 1:1 for the 1760 px hood page, and deep
/// enough for the cockpit's deck, with the roll and pitch margins.
const RUNTIME_W: usize = 2048;
const RUNTIME_H: usize = 512;

// The horizon sits in the band's upper half, with the deck below it, and the runtime band keeps
// the master's aspect.
const _: () = assert!(HORIZON_ROW > 0 && HORIZON_ROW < BAND_H / 2);
const _: () = assert!((HORIZON_ROW as usize * RUNTIME_H).is_multiple_of(BAND_H as usize));
const _: () = assert!(SLAB_TOP_M < CAM_HEIGHT_M);
const _: () = assert!(RUNTIME_W * BAND_H as usize == RUNTIME_H * BAND_W as usize);
// The periodic fix runs its FFT at the layout's and the master's sizes, and the upscale maps one
// onto the other.
const _: () = assert!(LAYOUT_SIZE.is_power_of_two() && TILE_SIZE.is_power_of_two());
const _: () = assert!(LAYOUT_SIZE * UPSCALE == TILE_SIZE && WRAP_PAD < LAYOUT_SIZE / 2);

/// Builds the set: the ComfyUI tiles, then (once a tile has passed) the Blender band.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.paths.scratch.join(SET);
    let tex_dir = scratch.join("textures");
    let preview_dir = scratch.join("previews");
    for d in [&tex_dir, &preview_dir] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let masters = crate::lane::masters_dir(SET).ok();
    let want = |stage: &str| {
        ctx.only
            .as_deref()
            .is_none_or(|o| stage.contains(o) || o.contains(stage))
    };
    if want("cloud_deck") {
        build_tiles(ctx, &tex_dir, &preview_dir, masters.as_deref())?;
    }
    if want("deck_band") {
        match PASSED_TILE {
            Some(tile) => build_band(
                ctx,
                &scratch,
                &tex_dir.join(format!("{tile}_grey.png")),
                masters.as_deref(),
            )?,
            None => println!("  deck_band: waiting for Tools · Asset check to pass a cloud-deck tile"),
        }
    }
    Ok(())
}

/// The ComfyUI stage: each candidate tile, its preview and its master copy.
fn build_tiles(ctx: &Ctx, tex_dir: &Path, preview_dir: &Path, masters: Option<&Path>) -> Result<()> {
    let comfy = masters.map(|d| d.join("comfyui"));
    if let Some(d) = &comfy {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    for t in &DECK {
        let r = &t.recipe;
        if ctx
            .only
            .as_deref()
            .is_some_and(|o| o != "cloud_deck" && !r.name.contains(o))
        {
            continue;
        }
        println!(
            "  texture {} (seed {}, layout {}, denoise {}, canny {:?}, refiner {})",
            r.name, r.seed, t.layout_seed, t.denoise, t.canny, t.refiner
        );
        let layout = deck_layout(LAYOUT_SIZE, t.layout_seed);
        let layout_path = tex_dir.join(format!("{}_layout.png", r.name));
        img::save_png(&layout, &layout_path, false, true)?;
        let raw = periodic_restyle(&ctx.paths, &layout, t, tex_dir)?;
        let im = finish(&img::load(&raw)?.to_channels(3))?;
        let path = tex_dir.join(format!("{}_grey.png", r.name));
        img::save_png(&im, &path, false, true)?;
        println!("    {} {}x{}: {}", path.display(), im.w, im.h, tile_report(&im));
        let preview = write_preview(&im, &path, preview_dir)?;
        if let Some(d) = &comfy {
            let sdxl_out = tex_dir.join(format!("{}_sdxl.png", r.name));
            let periodic = tex_dir.join(format!("{}_periodic.png", r.name));
            for src in [&path, &preview, &layout_path, &raw, &sdxl_out, &periodic] {
                if !src.is_file() {
                    continue;
                }
                let dst = d.join(file_name(src));
                std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
        }
    }
    Ok(())
}

/// The tile's colour master (sRGB PNG `{name}.png` in `dir`), periodic by construction: SDXL
/// img2img at the tile's denoise over the computed periodic layout, with the tile's own canny guide
/// and refiner (the first half of [`texture::restyle_texture`], without its half-offset seam
/// pass); then [`periodic_component`] on each channel, which removes
/// the small jump SDXL leaves across the wrap as a smooth correction and copies nothing; then the
/// 4x upscale over the tile padded by [`WRAP_PAD`] with its own wrapped edges, cropped back to
/// [`TILE_SIZE`]. The SDXL output and its periodic version are kept beside it for the record.
/// Cached by the graphs, the layout pixels and the pad.
fn periodic_restyle(paths: &Paths, layout: &Img, t: &Tile, dir: &Path) -> Result<PathBuf> {
    let r = &t.recipe;
    let out = dir.join(format!("{}.png", r.name));
    let src_png = img::encode_png(&layout.to_channels(3), false, true)?;
    let src_fp = fingerprint(&[&src_png]);
    let src_name = format!("{}_src_{}.png", r.name, &src_fp[..12]);
    let c = Comfy::connect(paths)?;
    let models = texture::Models::probe(&c);
    let mut job = Job::new(r.prompt, &format!("{}, {}", texture::NEGATIVE, r.negative), r.seed);
    job.prefix = format!("hero_{}", r.name);
    job.init = Some((src_name.clone(), t.denoise));
    if t.refiner {
        job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    }
    if let (Some(model), Some((strength, end))) = (models.canny.clone(), t.canny) {
        job.control = Some(Control {
            model,
            image: src_name.clone(),
            canny: true,
            strength,
            end,
        });
    }
    let up_prefix = format!("hero_{}_up", r.name);
    let fp = fingerprint(&[
        sdxl::build(&job).to_string().as_bytes(),
        &src_png,
        upscale_graph("pad", &up_prefix).to_string().as_bytes(),
        &WRAP_PAD.to_le_bytes(),
        &UPSCALE.to_le_bytes(),
    ]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) {
        println!("  = {} (fresh)", r.name);
        return Ok(out);
    }
    let name = c.upload_image(&src_name, &src_png)?;
    job.init = Some((name.clone(), t.denoise));
    if let Some(ctl) = job.control.as_mut() {
        ctl.image = name;
    }
    println!(
        "  restyle {}: denoise {}, refiner {}, controlnet canny {}, no seam pass",
        r.name,
        t.denoise,
        job.refiner.is_some(),
        job.control.is_some()
    );
    let base = first_image(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, dir, r.name)?.to_channels(3);
    img::save_png(&base, &dir.join(format!("{}_sdxl.png", r.name)), false, true)?;
    let periodic = periodic_rgb(&base)?;
    img::save_png(&periodic, &dir.join(format!("{}_periodic.png", r.name)), false, true)?;
    println!(
        "    periodic fix: wrap seam {:.4} -> {:.4}",
        img::tile_seam_score(&base),
        img::tile_seam_score(&periodic)
    );
    let padded = wrap_pad(&periodic, WRAP_PAD);
    let pad_name = c.upload_image(
        &format!("{}_pad_{}.png", r.name, &fp[..12]),
        &img::encode_png(&padded, false, true)?,
    )?;
    let up = first_image(
        c.run_retry(&upscale_graph(&pad_name, &up_prefix), Duration::from_secs(900))?,
        dir,
        r.name,
    )?
    .to_channels(3);
    c.free();
    if up.w != padded.w * UPSCALE || up.h != padded.h * UPSCALE {
        return Err(tool_err(
            "f35_helmet_hmd",
            format!(
                "upscale gave {}x{}, wanted {}x{}",
                up.w,
                up.h,
                padded.w * UPSCALE,
                padded.h * UPSCALE
            ),
        ));
    }
    let off = WRAP_PAD * UPSCALE;
    let tile = Img::from_fn(TILE_SIZE, TILE_SIZE, 3, |x, y| {
        [
            up.get(x + off, y + off, 0),
            up.get(x + off, y + off, 1),
            up.get(x + off, y + off, 2),
            1.0,
        ]
    });
    img::save_png(&tile, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    println!(
        "    upscaled {}x{}, wrap seam {:.4}",
        tile.w,
        tile.h,
        img::tile_seam_score(&tile)
    );
    Ok(out)
}

/// The ComfyUI graph that 4x upscales one uploaded image with the repo's upscale model.
fn upscale_graph(image: &str, prefix: &str) -> serde_json::Value {
    json!({
        "1": { "class_type": "LoadImage", "inputs": { "image": image } },
        "2": { "class_type": "UpscaleModelLoader", "inputs": { "model_name": crate::paths::UPSCALER } },
        "3": { "class_type": "ImageUpscaleWithModel", "inputs": { "upscale_model": ["2", 0], "image": ["1", 0] } },
        "4": { "class_type": "SaveImage", "inputs": { "images": ["3", 0], "filename_prefix": prefix } },
    })
}

/// The first image ComfyUI returned, decoded (through a file in `dir`, removed again).
fn first_image(bytes: Vec<Vec<u8>>, dir: &Path, what: &str) -> Result<Img> {
    let b = bytes
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", format!("{what}: no image")))?;
    let tmp = dir.join(format!("{what}_incoming.png"));
    img::write_file(&tmp, &b)?;
    let im = img::load(&tmp)?;
    let _ = std::fs::remove_file(&tmp);
    Ok(im)
}

/// `src` with a margin of `pad` px on every side, filled from its own opposite edges.
fn wrap_pad(src: &Img, pad: usize) -> Img {
    let (w, h) = (src.w + 2 * pad, src.h + 2 * pad);
    Img::from_fn(w, h, src.c, |x, y| {
        let (sx, sy) = (x as isize - pad as isize, y as isize - pad as isize);
        let mut px = [0.0, 0.0, 0.0, 1.0];
        for (ch, v) in px.iter_mut().enumerate().take(src.c) {
            *v = src.get_wrap(sx, sy, ch);
        }
        px
    })
}

/// [`periodic_component`] on each colour channel of an RGB image.
fn periodic_rgb(src: &Img) -> Result<Img> {
    let (w, h) = (src.w, src.h);
    let mut chans = Vec::with_capacity(3);
    for ch in 0..3 {
        let plane = channel(src, ch);
        chans.push(periodic_component(&plane, w, h).ok_or_else(|| size_err(w, h))?);
    }
    Ok(Img::from_fn(w, h, 3, |x, y| {
        let at = |c: usize| chans.get(c).and_then(|p| p.get(y * w + x)).copied().unwrap_or(0.0);
        [at(0).clamp(0.0, 1.0), at(1).clamp(0.0, 1.0), at(2).clamp(0.0, 1.0), 1.0]
    }))
}

/// The grey master from the colour upscale: its linear luminance (SDXL's tint drops out) scaled to
/// p99.5 = 1, the upscaler's crisp edges softened by a periodic blur ([`SOFTEN_RADIUS`],
/// [`SOFTEN_MIX`]), [`periodic_component`] again, so the master wraps whatever the upscaler's own
/// tiling left at the edges, then the [`night`] grade. sRGB-encoded.
fn finish(colour: &Img) -> Result<Img> {
    let (w, h) = (colour.w, colour.h);
    let mut lum = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            lum.push(img::luma(colour.get(x, y, 0), colour.get(x, y, 1), colour.get(x, y, 2)));
        }
    }
    let white = quantile(&lum, 0.995).max(1e-6);
    let mut blur = lum.clone();
    for _ in 0..3 {
        blur = img::box_blur_wrap(&blur, w, h, SOFTEN_RADIUS);
    }
    for (v, b) in lum.iter_mut().zip(&blur) {
        *v = (*v + (b - *v) * SOFTEN_MIX) / white;
    }
    drop(blur);
    let p = periodic_component(&lum, w, h).ok_or_else(|| size_err(w, h))?;
    Ok(Img::from_fn(w, h, 3, |x, y| {
        let s = img::srgb_encode(night(p.get(y * w + x).copied().unwrap_or(0.0)));
        [s, s, s, 1.0]
    }))
}

/// The night grade of one linear luminance: the torn gaps go black, the veil stays a thin grey and
/// the mound tops stay below white.
fn night(l: f32) -> f32 {
    NIGHT_PEAK * ((l - NIGHT_BLACK).max(0.0) / (1.0 - NIGHT_BLACK)).powf(NIGHT_GAMMA)
}

/// The `q` quantile (0..1) of `v`, 0 when it is empty.
fn quantile(v: &[f32], q: f32) -> f32 {
    let mut s = v.to_vec();
    s.sort_by(f32::total_cmp);
    quantile_of_sorted(&s, q)
}

/// The `q` quantile (0..1) of a rising slice, 0 when it is empty.
fn quantile_of_sorted(s: &[f32], q: f32) -> f32 {
    let i = (s.len() as f32 * q) as usize;
    s.get(i.min(s.len().saturating_sub(1))).copied().unwrap_or(0.0)
}

/// The numbers Tools · Asset check asks for: linear percentiles, clipped pixels, the wrap step
/// against the interior, and how far the edges are from a copy of the tile's centre lines (round
/// 3's seam pass made them equal, a difference of 0).
fn tile_report(im: &Img) -> String {
    let mut lum = channel(im, 0);
    for v in &mut lum {
        *v = img::srgb_decode(*v);
    }
    lum.sort_by(f32::total_cmp);
    let clipped = lum.iter().rev().take_while(|v| **v >= 1.0).count();
    let mut copy = 0.0_f32;
    for y in 0..im.h {
        copy += (im.get(0, y, 0) - im.get(im.w / 2, y, 0)).abs();
    }
    for x in 0..im.w {
        copy += (im.get(x, 0, 0) - im.get(x, im.h / 2, 0)).abs();
    }
    format!(
        "linear p5 {:.3}, p50 {:.3}, p95 {:.3}, max {:.3}, {clipped} clipped, wrap step {:.3} of the interior's, \
         edge against centre lines {:.3}",
        quantile_of_sorted(&lum, 0.05),
        quantile_of_sorted(&lum, 0.5),
        quantile_of_sorted(&lum, 0.95),
        quantile_of_sorted(&lum, 1.0),
        img::tile_seam_score(im),
        copy / ((im.w + im.h) as f32).max(1.0)
    )
}

fn size_err(w: usize, h: usize) -> crate::error::ForgeError {
    tool_err(
        "f35_helmet_hmd",
        format!("periodic fix needs power-of-two sides, got {w}x{h}"),
    )
}

/// One channel of an image as a row-major plane.
fn channel(src: &Img, ch: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(src.w * src.h);
    for y in 0..src.h {
        for x in 0..src.w {
            out.push(src.get(x, y, ch));
        }
    }
    out
}

/// The periodic component of a `w` x `h` plane (Moisan 2011, "Periodic plus smooth image
/// decomposition"): `u - s`, where `s` is the smooth field whose discrete Laplacian is zero
/// inside and which carries the jumps between opposite edges, solved exactly in the Fourier
/// domain. The result wraps with no jump and no copied or blended content; the change is a
/// smooth ramp, largest at the edges. `None` unless both sides are powers of two (at least 2).
fn periodic_component(u: &[f32], w: usize, h: usize) -> Option<Vec<f32>> {
    if w < 2 || h < 2 || !w.is_power_of_two() || !h.is_power_of_two() || u.len() != w * h {
        return None;
    }
    let at = |x: usize, y: usize| u[y * w + x];
    let mut re = vec![0.0_f32; w * h];
    let mut im = vec![0.0_f32; w * h];
    for x in 0..w {
        let d = at(x, h - 1) - at(x, 0);
        re[x] += d;
        re[(h - 1) * w + x] -= d;
    }
    for y in 0..h {
        let d = at(w - 1, y) - at(0, y);
        re[y * w] += d;
        re[y * w + w - 1] -= d;
    }
    fft2(&mut re, &mut im, w, h, false);
    let tau = std::f64::consts::TAU;
    for r in 0..h {
        let cr = 2.0 * (tau * r as f64 / h as f64).cos();
        for q in 0..w {
            let i = r * w + q;
            if q == 0 && r == 0 {
                re[i] = 0.0;
                im[i] = 0.0;
                continue;
            }
            let den = (2.0 * (tau * q as f64 / w as f64).cos() + cr - 4.0) as f32;
            re[i] /= den;
            im[i] /= den;
        }
    }
    fft2(&mut re, &mut im, w, h, true);
    Some(u.iter().zip(&re).map(|(a, s)| a - s).collect())
}

/// An in-place 2D FFT of a row-major `w` x `h` complex plane (both sides powers of two); the
/// inverse is scaled by 1 / (w h).
fn fft2(re: &mut [f32], im: &mut [f32], w: usize, h: usize, inverse: bool) {
    let tw_w = twiddles(w, inverse);
    for (row_re, row_im) in re.chunks_exact_mut(w).zip(im.chunks_exact_mut(w)) {
        fft(row_re, row_im, &tw_w);
    }
    let tw_h = twiddles(h, inverse);
    let (mut col_re, mut col_im) = (vec![0.0_f32; h], vec![0.0_f32; h]);
    for x in 0..w {
        for y in 0..h {
            col_re[y] = re[y * w + x];
            col_im[y] = im[y * w + x];
        }
        fft(&mut col_re, &mut col_im, &tw_h);
        for y in 0..h {
            re[y * w + x] = col_re[y];
            im[y * w + x] = col_im[y];
        }
    }
    if inverse {
        let k = 1.0 / (w * h) as f32;
        for v in re.iter_mut().chain(im.iter_mut()) {
            *v *= k;
        }
    }
}

/// The `n / 2` twiddle factors e^(∓2πik/n) of a radix-2 FFT of size `n`.
fn twiddles(n: usize, inverse: bool) -> Vec<(f64, f64)> {
    let sign = if inverse { 1.0 } else { -1.0 };
    (0..n / 2)
        .map(|k| {
            let (s, c) = (sign * std::f64::consts::TAU * k as f64 / n as f64).sin_cos();
            (c, s)
        })
        .collect()
}

/// An in-place iterative radix-2 FFT of one complex line (length a power of two), unscaled.
fn fft(re: &mut [f32], im: &mut [f32], tw: &[(f64, f64)]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let step = n / len;
        for start in (0..n).step_by(len) {
            for k in 0..half {
                let (c, s) = tw.get(k * step).copied().unwrap_or((1.0, 0.0));
                let (a, b) = (start + k, start + k + half);
                let (xr, xi) = (f64::from(re[b]), f64::from(im[b]));
                let tr = (xr * c - xi * s) as f32;
                let ti = (xr * s + xi * c) as f32;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// The Blender stage: the perspective deck band from the passed tile, its 16-bit master and the
/// runtime luminance band with its ledger row.
fn build_band(ctx: &mut Ctx, scratch: &Path, tile: &Path, masters: Option<&Path>) -> Result<()> {
    if !tile.is_file() {
        return Err(tool_err(
            "f35_helmet_hmd",
            format!("passed tile missing: {}", tile.display()),
        ));
    }
    let out = scratch.join("band");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let params = band_params(&out, tile);
    let tile_bytes = crate::ctx::read(tile)?;
    let fp = fingerprint(&[BAND_BPY.as_bytes(), params.to_string().as_bytes(), &tile_bytes]);
    let beauty = out.join("deck_band.exr");
    let fp_path = out.join("deck_band.fp");
    if beauty.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender deck band (fresh)");
    } else {
        println!("  blender deck band ({BAND_W} x {BAND_H}, {SAMPLES} samples)");
        crate::blender::run(&ctx.paths, "f35_helmet_hmd_deck_band", BAND_BPY, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }
    let hdr = img::load_exr(&beauty)?.to_channels(3);
    let band = normalise(&haze(&normalise(&hdr)));
    let master = out.join("deck_band_master.png");
    img::save_png(&band, &master, true, false)?;
    if let Some(d) = masters {
        let dst_dir = d.join("blender");
        std::fs::create_dir_all(&dst_dir).map_err(|e| io_err(&dst_dir, e))?;
        for src in [&master, &beauty] {
            let dst = dst_dir.join(file_name(src));
            std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
            println!("    master {}", dst.display());
        }
    }
    let runtime = band.resize(RUNTIME_W, RUNTIME_H, false).to_channels(1);
    let tile_name = file_name(tile);
    ctx.image(
        "f35_helmet_hmd_deck_band",
        &format!("{DIR}/deck_band.png"),
        &runtime,
        Format::Png8,
        Spec::new(
            SET,
            "color",
            format!(
                "asset-forge f35_helmet_hmd: Blender Cycles {SAMPLES} spp, cloud volume from {tile_name} ({TILE_M} m a tile, \
                 {RELIEF_M} m of relief), camera {CAM_HEIGHT_M} m above the deck, {PAGE_PX_PER_DEG} px a degree at {RUNTIME_W}, moon \
                 {MOON:?}, haze {HAZE_M} m; level line on row {} of {RUNTIME_H}",
                HORIZON_ROW as usize * RUNTIME_H / BAND_H as usize
            ),
            "F35HelmetHmd",
        )
        .qa("grey luminance, sRGB-encoded for near-black precision, normalised to p99.5 = 1; the dash tints it and caps it at 0.20 static"),
    )?;
    Ok(())
}

/// The Blender parameters for one band render.
fn band_params(out: &Path, tile: &Path) -> serde_json::Value {
    json!({
        "out": out.to_string_lossy(),
        "seed": 280_201,
        "tile": tile.to_string_lossy(),
        "w": BAND_W,
        "h": BAND_H,
        "level_row": HORIZON_ROW,
        "focal_px": FOCAL_PX,
        "samples": SAMPLES,
        "bounces": BOUNCES,
        "earth_r": EARTH_R_M,
        "cam_height": CAM_HEIGHT_M,
        "far": FAR_M,
        "slab_base": SLAB_BASE_M,
        "slab_top": SLAB_TOP_M,
        "tile_m": TILE_M,
        "tile_rot_deg": TILE_ROT_DEG,
        "mix_scale": MIX_SCALE,
        "mix_rot_deg": MIX_ROT_DEG,
        "relief": RELIEF_M,
        "swell": SWELL_M,
        "noise": [NOISE_M.0, NOISE_M.1],
        "billow": [BILLOW_M.0, BILLOW_M.1],
        "edge": EDGE_M,
        "sigma": SIGMA,
        "g": ANISOTROPY,
        "ambient": AMBIENT,
        "moon": [MOON.0, MOON.1, MOON.2],
    })
}

/// Aerial perspective, row by row: the level camera sees each row of the deck at one distance (the
/// curved deck, its relief left out), so the row fades by exp(-distance / [`HAZE_M`]) into the
/// airglow. Above the limb there is only that glow, dying out over [`AIRGLOW_DEG`].
fn haze(band: &Img) -> Img {
    Img::from_fn(band.w, band.h, 3, |x, y| {
        let scale = FOCAL_PX * band.h as f32 / BAND_H as f32;
        let level = HORIZON_ROW as f32 * band.h as f32 / BAND_H as f32;
        let down = (y as f32 + 0.5 - level) / scale;
        let v = match deck_distance_m(down) {
            Some(d) => {
                let t = (-d / HAZE_M).exp();
                band.get(x, y, 0) * t + AIRGLOW * (1.0 - t)
            }
            None => {
                let limb = (2.0 * CAM_HEIGHT_M / EARTH_R_M).sqrt();
                let edge = 1.0 - (-limb * EARTH_R_M / HAZE_M).exp();
                AIRGLOW * edge * ((down - limb) / AIRGLOW_DEG.to_radians()).exp()
            }
        };
        [v, v, v, 1.0]
    })
}

/// The distance (m) at which a ray `down` below level (tangent) meets the curved deck, or `None`
/// above the limb.
fn deck_distance_m(down: f32) -> Option<f32> {
    let (down, r) = (f64::from(down), f64::from(EARTH_R_M));
    let disc = down * down - 2.0 * f64::from(CAM_HEIGHT_M) / r;
    (down > 0.0 && disc >= 0.0).then(|| (r * (down - disc.sqrt())) as f32)
}

/// Linear luminance of a linear RGB render, scaled so its 99.5th percentile is 1 and clipped.
fn normalise(hdr: &Img) -> Img {
    let mut lum: Vec<f32> = (0..hdr.h)
        .flat_map(|y| (0..hdr.w).map(move |x| (x, y)))
        .map(|(x, y)| 0.2126 * hdr.get(x, y, 0) + 0.7152 * hdr.get(x, y, 1) + 0.0722 * hdr.get(x, y, 2))
        .collect();
    let mut sorted = lum.clone();
    sorted.sort_by(f32::total_cmp);
    let p = sorted
        .get(((sorted.len() as f32) * 0.995) as usize)
        .copied()
        .unwrap_or(1.0)
        .max(1e-6);
    for v in &mut lum {
        *v = (*v / p).clamp(0.0, 1.0);
    }
    Img::from_fn(hdr.w, hdr.h, 3, |x, y| {
        let v = lum.get(y * hdr.w + x).copied().unwrap_or(0.0);
        [v, v, v, 1.0]
    })
}

/// A seamless top-down closed-cell stratocumulus deck (sRGB grey at a normal exposure, `size` px
/// square), built from cloud depth so that its form is the real deck's:
/// - broad soft mounds that merge instead of standing apart, with small ones on their backs
///   ([`Mounds`]; the veil is their floor), pushed about by a large warp and torn by a fine one;
/// - fBm sampled through its own warp, so it runs in wisps and not in blobs;
/// - low-frequency patches where the deck thins, the tearing and the turbulence grow and fine dark
///   threads run through it: [`OPEN_SHARE`] of the tile, all of it there, is torn open;
/// - depth to reflectance as t / (t + c), so thick cloud saturates and thin cloud stays grey, and a
///   gentle side light on the mounds only (on the fine texture it read as crumpled paper).
///
/// Measured against the MODIS photo of the deck off Chile (NASA, 2017-11-28; region 300, 2900,
/// 1000 x 750 at 1:1): the contrast at 1 to 8 px is within a fifth of the photo's at the same mound
/// size, and the skew is near 0 like the photo's, where round 3 had 3 to 5 times the contrast and a
/// skew of +1 (bright balls on black).
fn deck_layout(size: usize, seed: u64) -> Img {
    use crate::procedural::fbm;
    let n = size.max(1) as f32;
    let f = |u: f32, v: f32, base: i64, octaves: u32, gain: f32, s: u64| {
        fbm(u, v, base, octaves, gain, seed.wrapping_add(s))
    };
    let broad = Mounds::new(MOUNDS_BROAD, seed, 7.0, 0.24, (0.55, 0.95), (0.55, 1.0));
    let small = Mounds::new(MOUNDS_SMALL, seed.wrapping_add(17), 5.0, 0.10, (0.6, 0.95), (0.3, 1.0));
    let mut depth = Vec::with_capacity(size * size);
    let mut relief = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let (u, v) = ((x as f32 + 0.5) / n, (y as f32 + 0.5) / n);
            let thin = img::smoothstep(-0.05, 0.30, f(u, v, 2, 3, 0.5, 61));
            let tear = 0.010 * (1.0 + 1.5 * thin);
            let wu = u + 0.05 * f(u, v, 3, 3, 0.5, 41) + tear * f(u, v, 14, 4, 0.6, 45);
            let wv = v + 0.05 * f(u, v, 3, 3, 0.5, 43) + tear * f(u, v, 14, 4, 0.6, 47);
            let r = 0.72 * broad.at(wu, wv) + 0.24 * (small.at(wu + 0.013, wv - 0.009) - 0.45);
            let au = u + 0.05 * f(u, v, 6, 4, 0.55, 71);
            let av = v + 0.05 * f(u, v, 6, 4, 0.55, 73);
            let wisps = 0.30 * (1.0 + 2.2 * thin) * f(au, av, 7, 6, 0.62, 31);
            let thread = (-(f(au, av, 11, 5, 0.6, 81) / 0.05).powi(2)).exp();
            depth.push(r + wisps - thin * (0.28 + 0.14 * thread));
            relief.push(r);
        }
    }
    let sea_level = quantile(&depth, OPEN_SHARE);
    let reflect: Vec<f32> = depth
        .iter()
        .map(|d| {
            let t = (d - sea_level).max(0.0);
            t / (t + 0.9)
        })
        .collect();
    let white = quantile(&reflect, 0.995).max(1e-6);
    // The side light reads the relief's slope over 6/768 of a tile, across the wrap.
    let step = (size * 3 / 768).max(1);
    let slope = 4.0 * (6.0 / 768.0) * n / (2 * step) as f32;
    let at = |x: usize, y: usize| relief.get((y % size) * size + x % size).copied().unwrap_or(0.0);
    let mut lit = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let i = y * size + x;
            let gx = at(x + step, y) - at(x + size - step, y);
            let gy = at(x, y + step) - at(x, y + size - step);
            let shade = (1.0 - slope * (0.6 * gx + 0.8 * gy)).clamp(0.5, 1.5);
            let d = depth.get(i).copied().unwrap_or(0.0) - sea_level;
            let r = reflect.get(i).copied().unwrap_or(0.0) / white * shade;
            lit.push(DARK_SEA + (r - DARK_SEA) * img::smoothstep(0.0, 0.06, d));
        }
    }
    let top = quantile(&lit, 0.995).max(1e-6);
    Img::from_fn(size, size, 3, |x, y| {
        let s = img::srgb_encode(lit.get(y * size + x).copied().unwrap_or(0.0) / top);
        [s, s, s, 1.0]
    })
}

/// The sea's reflectance in a torn gap of [`deck_layout`] (the photo's darkest 1 % is 0.06).
const DARK_SEA: f32 = 0.07;

/// A periodic field of soft mounds that merge: one jittered mound per cell of an `n` x `n` grid
/// over the unit tile, each a paraboloid with its own height and radius, joined by a log-sum-exp
/// over a floor. Where two mounds meet there is a soft valley and never a crease or a gap.
struct Mounds {
    n: i64,
    /// Sharpness of the join (higher: closer to the plain maximum).
    k: f32,
    floor: f32,
    /// Per cell: the point's offset in the cell (x, y), the height, and 1 / radius².
    cells: Vec<[f32; 4]>,
}

impl Mounds {
    fn new(n: i64, seed: u64, k: f32, floor: f32, radius: (f32, f32), height: (f32, f32)) -> Self {
        let n = n.max(1);
        let mut cells = Vec::with_capacity((n * n) as usize);
        for wy in 0..n {
            for wx in 0..n {
                let key = seed ^ ((wx as u64) << 20) ^ (wy as u64).wrapping_mul(0x9E37_79B9);
                let mut rng = crate::procedural::Rng::new(key);
                let (jx, jy) = (0.05 + 0.9 * rng.f32(), 0.05 + 0.9 * rng.f32());
                let a = height.0 + (height.1 - height.0) * rng.f32();
                let r = radius.0 + (radius.1 - radius.0) * rng.f32();
                cells.push([jx, jy, a, 1.0 / (r * r)]);
            }
        }
        Self { n, k, floor, cells }
    }

    /// The height at (u, v) in the unit tile, periodic in both.
    fn at(&self, u: f32, v: f32) -> f32 {
        let (px, py) = (u * self.n as f32, v * self.n as f32);
        let (cx, cy) = (px.floor() as i64, py.floor() as i64);
        let mut sum = (self.k * self.floor).exp();
        for iy in cy - 2..=cy + 2 {
            for ix in cx - 2..=cx + 2 {
                let cell = iy.rem_euclid(self.n) * self.n + ix.rem_euclid(self.n);
                let Some([jx, jy, a, inv]) = self.cells.get(cell as usize) else {
                    continue;
                };
                let (ex, ey) = (ix as f32 + jx - px, iy as f32 + jy - py);
                sum += (self.k * (a - (ex * ex + ey * ey) * inv)).exp();
            }
        }
        sum.ln() / self.k
    }
}

/// A short content fingerprint (FNV-1a 64 over the parts).
fn fingerprint(parts: &[&[u8]]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.iter() {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Writes a 1024 px preview of one master; returns its path.
fn write_preview(src: &Img, path: &Path, dir: &Path) -> Result<PathBuf> {
    let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
    let (w, h) = (
        ((src.w as f32 * scale).round() as usize).max(1),
        ((src.h as f32 * scale).round() as usize).max(1),
    );
    let small = src.resize(w, h, false);
    let stem = path
        .file_stem()
        .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
    let out = dir.join(format!("{stem}_preview.png"));
    img::save_png(&small, &out, false, true)?;
    Ok(out)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

/// The Blender body: a slab of scattering volume. Its density is on below a cloud top, off above it:
/// the top is the tile's mounds plus a broad swell, noise and billows, less the earth's curve; where
/// the tile is torn open there is no cloud. A low moon and a trace of sky light it; the camera sees
/// a black sky.
const BAND_BPY: &str = r#"
sc = reset()
if gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=int(ARGS['bounces'])) != 'GPU':
    raise SystemExit('the cloud volume needs the GPU')
sc.cycles.volume_bounces = int(ARGS['bounces'])
sc.cycles.diffuse_bounces = 0
W, H, F = int(ARGS['w']), int(ARGS['h']), float(ARGS['focal_px'])
sc.render.resolution_x = W
sc.render.resolution_y = H
sc.render.resolution_percentage = 100
sc.render.film_transparent = False
sc.view_settings.view_transform = 'Standard'
sc.view_settings.look = 'None'
sc.render.image_settings.file_format = 'OPEN_EXR'
sc.render.image_settings.color_depth = '32'
sc.render.image_settings.color_mode = 'RGB'

# The slab, down to where the curved deck lies at the far end.
far, two_r = float(ARGS['far']), 2.0 * float(ARGS['earth_r'])
half = far * (0.55 * W / F) + 2000.0
z_low = -float(ARGS['slab_base']) - far * far / two_r
z_high = float(ARGS['slab_top'])
bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, far / 2.0 - 500.0, (z_low + z_high) / 2.0))
slab = bpy.context.active_object
slab.name = 'deck'
slab.scale = (2.0 * half, far + 1000.0, z_high - z_low)
bpy.ops.object.transform_apply(location=True, scale=True)

mat = bpy.data.materials.new('cloud')
mat.use_nodes = True
nt = mat.node_tree
for n in list(nt.nodes):
    nt.nodes.remove(n)

def op(kind, a, b=0.0):
    n = nt.nodes.new('ShaderNodeMath')
    n.operation = kind
    for i, v in enumerate((a, b)):
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = v
        else:
            nt.links.new(v, n.inputs[i])
    return n.outputs[0]

pos = nt.nodes.new('ShaderNodeNewGeometry').outputs['Position']
xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
nt.links.new(pos, xyz.inputs[0])
x, y, z = xyz.outputs[0], xyz.outputs[1], xyz.outputs[2]
drop = op('DIVIDE', op('ADD', op('MULTIPLY', x, x), op('MULTIPLY', y, y)), two_r)

def coords(scale, offset=(0.0, 0.0, 0.0), turn=0.0):
    n = nt.nodes.new('ShaderNodeMapping')
    n.inputs['Scale'].default_value = scale
    n.inputs['Location'].default_value = offset
    n.inputs['Rotation'].default_value = (0.0, 0.0, math.radians(turn))
    nt.links.new(pos, n.inputs['Vector'])
    return n.outputs[0]

image = bpy.data.images.load(ARGS['tile'])
image.colorspace_settings.name = 'sRGB'

def tile(size, turn, offset, power):
    n = nt.nodes.new('ShaderNodeTexImage')
    n.image = image
    n.extension = 'REPEAT'
    n.interpolation = 'Linear'
    nt.links.new(coords((1.0 / size, 1.0 / size, 0.0), offset, turn), n.inputs[0])
    bw = nt.nodes.new('ShaderNodeRGBToBW')
    nt.links.new(n.outputs[0], bw.inputs[0])
    return op('POWER', bw.outputs[0], power)

def noise(size):
    n = nt.nodes.new('ShaderNodeTexNoise')
    n.inputs['Scale'].default_value = 1.0
    n.inputs['Detail'].default_value = 5.0
    n.inputs['Roughness'].default_value = 0.6
    nt.links.new(coords((1.0 / size, 1.0 / size, 1.3 / size), (3.7, 2.59, 1.11)), n.inputs['Vector'])
    return op('SUBTRACT', n.outputs[0], 0.5)

def billow(size):
    n = nt.nodes.new('ShaderNodeTexVoronoi')
    n.feature = 'SMOOTH_F1'
    n.inputs['Scale'].default_value = 1.0
    n.inputs['Smoothness'].default_value = 0.6
    nt.links.new(coords((1.0 / size,) * 3, (1.3, 0.91, 0.39)), n.inputs['Vector'])
    return op('SUBTRACT', 0.5, n.outputs['Distance'])

# Height of the cloud top above the floor level.
size = float(ARGS['tile_m'])
mounds = tile(size, float(ARGS['tile_rot_deg']), (0.0, 0.0, 0.0), 0.6)
broad = tile(size * float(ARGS['mix_scale']), float(ARGS['mix_rot_deg']), (0.31, 0.17, 0.0), 0.5)
body = op('MULTIPLY', mounds, op('ADD', op('MULTIPLY', broad, 0.8), 0.55))
top = op('ADD', op('MULTIPLY', body, float(ARGS['relief'])),
         op('MULTIPLY', op('SUBTRACT', broad, 0.5), float(ARGS['swell'])))
top = op('ADD', top, op('MULTIPLY', noise(float(ARGS['noise'][0])), float(ARGS['noise'][1])))
top = op('ADD', top, op('MULTIPLY', billow(float(ARGS['billow'][0])), float(ARGS['billow'][1])))

# Density: soft at the top, none in the torn gaps, none under the slab's base.
soft = nt.nodes.new('ShaderNodeMapRange')
soft.interpolation_type = 'SMOOTHSTEP'
level = op('ADD', z, drop)
nt.links.new(op('DIVIDE', op('SUBTRACT', top, level), float(ARGS['edge'])), soft.inputs['Value'])
cloud = op('MULTIPLY', op('GREATER_THAN', body, 0.05), op('GREATER_THAN', level, -float(ARGS['slab_base'])))
scatter = nt.nodes.new('ShaderNodeVolumeScatter')
scatter.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
scatter.inputs['Anisotropy'].default_value = float(ARGS['g'])
nt.links.new(op('MULTIPLY', op('MULTIPLY', soft.outputs[0], cloud), float(ARGS['sigma'])), scatter.inputs['Density'])
out = nt.nodes.new('ShaderNodeOutputMaterial')
nt.links.new(scatter.outputs[0], out.inputs['Volume'])
slab.data.materials.append(mat)

# The sky lights the deck a little, and the camera sees it black.
world = bpy.data.worlds.new('night')
world.use_nodes = True
sc.world = world
wt = world.node_tree
for n in list(wt.nodes):
    wt.nodes.remove(n)
path = wt.nodes.new('ShaderNodeLightPath')
glow = wt.nodes.new('ShaderNodeBackground')
glow.inputs['Strength'].default_value = float(ARGS['ambient'])
black = wt.nodes.new('ShaderNodeBackground')
black.inputs['Strength'].default_value = 0.0
mix = wt.nodes.new('ShaderNodeMixShader')
sky = wt.nodes.new('ShaderNodeOutputWorld')
wt.links.new(path.outputs['Is Camera Ray'], mix.inputs[0])
wt.links.new(glow.outputs[0], mix.inputs[1])
wt.links.new(black.outputs[0], mix.inputs[2])
wt.links.new(mix.outputs[0], sky.inputs[0])

azimuth, elevation, strength = ARGS['moon']
azimuth, elevation = math.radians(azimuth), math.radians(elevation)
sun = bpy.data.lights.new('moon', 'SUN')
sun.angle = math.radians(1.0)
sun.energy = strength
moon = bpy.data.objects.new('moon', sun)
sc.collection.objects.link(moon)
toward = Vector((math.sin(azimuth) * math.cos(elevation), math.cos(azimuth) * math.cos(elevation), math.sin(elevation)))
moon.rotation_euler = toward.to_track_quat('Z', 'Y').to_euler()

# A level camera; a vertical lens shift (in units of the width) puts the level line on its row.
cam = bpy.data.cameras.new('cam')
cam.sensor_fit = 'HORIZONTAL'
cam.sensor_width = 36.0
cam.lens = F / W * 36.0
cam.clip_start = 10.0
cam.clip_end = 1.0e6
cam.shift_y = -(H * 0.5 - float(ARGS['level_row'])) / float(W)
co = bpy.data.objects.new('cam', cam)
sc.collection.objects.link(co)
co.location = (0.0, 0.0, float(ARGS['cam_height']))
co.rotation_euler = Euler((math.radians(90.0), 0.0, 0.0), 'XYZ')
sc.camera = co

sc.render.filepath = os.path.join(OUT, 'deck_band.exr')
bpy.ops.render.render(write_still=True)
log('wrote', sc.render.filepath)
print('FORGE-OK')
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_have_distinct_names_and_seeds() {
        for (i, a) in DECK.iter().enumerate() {
            for b in DECK.iter().skip(i + 1) {
                assert_ne!(a.recipe.name, b.recipe.name);
            }
        }
        for t in &DECK {
            assert!(t.recipe.name.starts_with("f35_helmet_hmd_cloud_deck_"));
        }
    }

    #[test]
    fn prompt_asks_for_the_real_deck_and_rejects_scene_tint_and_balls() {
        for word in ["straight down", "greyscale", "touching", "veil", "torn gaps", "wispy"] {
            assert!(DECK_PROMPT.contains(word), "{word}");
        }
        for word in [
            "horizon",
            "city lights",
            "map",
            "green",
            "tint",
            "symbols",
            "cauliflower",
            "spheres",
        ] {
            assert!(DECK_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn no_band_before_a_tile_passes() {
        assert!(PASSED_TILE.is_none_or(|t| DECK.iter().any(|d| d.recipe.name == t)));
    }

    #[test]
    fn haze_puts_the_limb_at_the_real_dip_and_keeps_the_near_deck() {
        // The dip of the horizon from 700 m up is 0.85 degrees, and the limb is 94 km away.
        let dip = (2.0 * CAM_HEIGHT_M / EARTH_R_M).sqrt();
        assert!((dip.to_degrees() - 0.849).abs() < 0.01);
        assert!(deck_distance_m(dip * 0.99).is_none() && deck_distance_m(-0.1).is_none());
        let limb = deck_distance_m(dip * 1.0001).unwrap_or(0.0);
        assert!((90_000.0..96_000.0).contains(&limb), "limb {limb}");
        // Ten degrees down the flat-earth distance is right to a percent.
        let near = deck_distance_m(10.0_f32.to_radians().tan()).unwrap_or(0.0);
        assert!((near / (CAM_HEIGHT_M / 10.0_f32.to_radians().tan()) - 1.0).abs() < 0.01);

        let white = Img::from_fn(8, 1024, 3, |_, _| [1.0, 1.0, 1.0, 1.0]);
        let h = haze(&white);
        assert_eq!((h.w, h.h), (8, 1024));
        for y in 1..h.h {
            let (a, b) = (h.get(4, y - 1, 0), h.get(4, y, 0));
            assert!(b >= a - 1e-4, "row {y}: {a} then {b}");
        }
        assert!(h.get(4, 0, 0) < 0.02 && h.get(4, h.h - 1, 0) > 0.7);
    }

    #[test]
    fn band_is_conformal_at_runtime() {
        let runtime = FOCAL_PX * RUNTIME_W as f32 / BAND_W as f32;
        assert!((runtime * 1.0_f32.to_radians().tan() - PAGE_PX_PER_DEG).abs() < 0.01);
        // The hood page (1760 px) rolled 10 degrees with its 400 px of height still lies inside.
        let (c, s) = (10.0_f32.to_radians().cos(), 10.0_f32.to_radians().sin());
        assert!(1760.0 * c + 400.0 * s < RUNTIME_W as f32);
    }

    #[test]
    fn band_script_reads_only_the_parameters_it_is_given() {
        let params = band_params(Path::new("out"), Path::new("tile.png"));
        let mut rest = BAND_BPY;
        while let Some(at) = rest.find("ARGS['") {
            rest = &rest[at + 6..];
            let name = rest.split('\'').next().unwrap_or("");
            assert!(params.get(name).is_some(), "ARGS['{name}'] has no parameter");
        }
    }

    #[test]
    fn normalise_maps_p995_to_one() {
        let im = Img::from_fn(100, 10, 3, |x, _| {
            let v = x as f32 / 99.0 * 4.0;
            [v, v, v, 1.0]
        });
        let n = normalise(&im);
        assert!((n.get(99, 0, 0) - 1.0).abs() < 1e-6);
        assert!(n.get(0, 0, 0).abs() < 1e-6);
        assert!(n.get(50, 0, 0) > 0.4 && n.get(50, 0, 0) < 0.6);
    }

    #[test]
    fn fingerprint_changes_with_any_part() {
        assert_ne!(fingerprint(&[b"a", b"b"]), fingerprint(&[b"ab"]));
        assert_eq!(fingerprint(&[b"x"]), fingerprint(&[b"x"]));
    }

    #[test]
    fn mounds_tile_and_never_fall_below_the_veil() {
        let m = Mounds::new(MOUNDS_BROAD, 7, 7.0, 0.24, (0.55, 0.95), (0.55, 1.0));
        for i in 0..64 {
            let t = i as f32 / 64.0;
            assert!((m.at(0.0, t) - m.at(1.0, t)).abs() < 1e-3, "u seam at {t}");
            assert!((m.at(t, 0.0) - m.at(t, 1.0)).abs() < 1e-3, "v seam at {t}");
            assert!(m.at(t, 0.37) >= 0.24);
        }
    }

    /// The form Tools · Asset check asked for against the MODIS photo (A4, 2026-12-22): a closed
    /// deck whose dark part is grey veil, with a few torn gaps, and not bright balls on black.
    #[test]
    fn deck_layout_is_a_closed_veiled_deck_that_tiles() {
        for t in [&DECK[0], &DECK[2]] {
            check_deck_form(t.layout_seed);
        }
    }

    fn check_deck_form(seed: u64) {
        let im = deck_layout(192, seed);
        let lum: Vec<f32> = channel(&im, 0).into_iter().map(img::srgb_decode).collect();
        let (p25, p50) = (quantile(&lum, 0.25), quantile(&lum, 0.5));
        assert!(p50 > 0.45 && p25 > 0.33, "p25 {p25} p50 {p50}");
        let open = lum.iter().filter(|v| **v < 0.12).count() as f32 / lum.len() as f32;
        assert!((0.01..0.06).contains(&open), "open share {open}");
        let mean = lum.iter().sum::<f32>() / lum.len() as f32;
        let var = lum.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / lum.len() as f32;
        let skew = lum.iter().map(|v| (v - mean).powi(3)).sum::<f32>() / lum.len() as f32 / var.powf(1.5);
        assert!(skew < 0.3, "skew {skew}");
        let seam = img::tile_seam_score(&im);
        assert!(seam < 1.6, "seam {seam}");
    }

    #[test]
    fn finish_drops_colour_and_grades_to_night() {
        let im = Img::from_fn(64, 64, 3, |x, y| {
            let v = 0.5 + 0.45 * ((x as f32 * 0.2).sin() * (y as f32 * 0.15).cos());
            [v, v * 0.8, v * 0.6, 1.0]
        });
        let g = finish(&im).unwrap_or_else(|_| Img::new(0, 0, 3));
        assert_eq!((g.w, g.h), (64, 64));
        for y in 0..64 {
            for x in 0..64 {
                assert!((g.get(x, y, 0) - g.get(x, y, 2)).abs() < 1e-6);
            }
        }
        assert!(night(NIGHT_BLACK) == 0.0 && night(0.0) == 0.0);
        assert!((night(1.0) - NIGHT_PEAK).abs() < 1e-6);
        // Round 3's approved tone: the photo-like p5 and p95 of the layout land on 0.011 and 0.565.
        assert!((night(0.162) - 0.011).abs() < 0.003);
        assert!((night(0.857) - 0.565).abs() < 0.02);
    }

    #[test]
    fn tile_report_sees_a_copied_centre() {
        let copied = Img::from_fn(32, 32, 3, |x, y| {
            let v = ((x % 16) * 3 + (y % 16)) as f32 / 64.0;
            [v, v, v, 1.0]
        });
        assert!(tile_report(&copied).ends_with("edge against centre lines 0.000"));
        assert!(!tile_report(&deck_layout(64, 3)).ends_with("0.000"));
    }

    #[test]
    fn fft_round_trips_and_finds_a_tone() {
        let (w, h) = (16, 8);
        let src: Vec<f32> = (0..w * h).map(|i| ((i * 7919) % 101) as f32 / 101.0).collect();
        let (mut re, mut im) = (src.clone(), vec![0.0; w * h]);
        fft2(&mut re, &mut im, w, h, false);
        fft2(&mut re, &mut im, w, h, true);
        for (a, b) in src.iter().zip(&re) {
            assert!((a - b).abs() < 1e-5);
        }
        // cos(2π 3x / 16) puts its energy in bins 3 and 13 of every row.
        let mut re: Vec<f32> = (0..w * h)
            .map(|i| (std::f32::consts::TAU * 3.0 * (i % w) as f32 / w as f32).cos())
            .collect();
        let mut im = vec![0.0; w * h];
        fft2(&mut re, &mut im, w, h, false);
        let mag = |q: usize| (re[q].powi(2) + im[q].powi(2)).sqrt();
        assert!((mag(3) - (w * h / 2) as f32).abs() < 1e-2);
        assert!((mag(13) - (w * h / 2) as f32).abs() < 1e-2);
        assert!(mag(4) < 1e-2);
    }

    #[test]
    fn periodic_component_closes_the_wrap_and_keeps_the_inside() {
        let (w, h) = (64, 32);
        // A strong ramp (a jump of 0.8 across the wrap) with fine detail on top.
        let u: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                0.1 + 0.8 * x / w as f32 + 0.05 * (x * 1.7 + y * 0.9).sin()
            })
            .collect();
        let p = periodic_component(&u, w, h).unwrap_or_default();
        assert_eq!(p.len(), w * h);
        let at = |v: &[f32], x: usize, y: usize| v[y * w + x];
        let seam = |v: &[f32]| {
            (0..h)
                .map(|y| (at(v, 0, y) - at(v, w - 1, y)).abs())
                .fold(0.0, f32::max)
        };
        let inner = |v: &[f32]| {
            (0..h)
                .map(|y| (at(v, w / 2, y) - at(v, w / 2 - 1, y)).abs())
                .fold(0.0, f32::max)
        };
        assert!(seam(&u) > 0.7);
        assert!(seam(&p) <= inner(&u) * 2.0, "seam {} inner {}", seam(&p), inner(&u));
        // The correction is harmonic inside: the Laplacian of p matches u's away from the edges.
        let lap = |v: &[f32], x: usize, y: usize| {
            at(v, x - 1, y) + at(v, x + 1, y) + at(v, x, y - 1) + at(v, x, y + 1) - 4.0 * at(v, x, y)
        };
        for y in 2..h - 2 {
            for x in 2..w - 2 {
                assert!((lap(&u, x, y) - lap(&p, x, y)).abs() < 1e-3, "({x}, {y})");
            }
        }
        assert!(periodic_component(&u[..w * h - 1], w, h).is_none());
        assert!(periodic_component(&vec![0.0; 48 * 32], 48, 32).is_none());
    }

    #[test]
    fn wrap_pad_fills_from_the_opposite_edges() {
        let src = Img::from_fn(8, 4, 3, |x, y| {
            let v = (y * 8 + x) as f32 / 32.0;
            [v, v, v, 1.0]
        });
        let p = wrap_pad(&src, 2);
        assert_eq!((p.w, p.h), (12, 8));
        assert_eq!(p.get(0, 0, 0), src.get(6, 2, 0));
        assert_eq!(p.get(11, 7, 0), src.get(1, 1, 0));
        assert_eq!(p.get(2, 2, 0), src.get(0, 0, 0));
    }

    #[test]
    fn upscale_graph_links_resolve() {
        let g = upscale_graph("in.png", "out");
        let nodes = g.as_object().map_or(0, serde_json::Map::len);
        assert_eq!(nodes, 4);
        assert_eq!(g["3"]["inputs"]["image"][0], "1");
        assert_eq!(g["4"]["inputs"]["images"][0], "3");
        assert_eq!(g["2"]["inputs"]["model_name"], crate::paths::UPSCALER);
    }

    /// CPU dry run of the computed layout, at a normal exposure and graded to night, for the vet
    /// against the photo before the GPU run: `F35_OUT=<dir> cargo test -p asset-forge --release
    /// f35_dry_run_layout -- --ignored --nocapture`.
    #[test]
    #[ignore = "writes review images to F35_OUT"]
    fn f35_dry_run_layout() {
        let Ok(out) = std::env::var("F35_OUT") else {
            return;
        };
        let out = Path::new(&out);
        std::fs::create_dir_all(out).expect("out dir");
        let mut seeds: Vec<u64> = DECK.iter().map(|t| t.layout_seed).collect();
        seeds.dedup();
        for seed in seeds {
            let layout = deck_layout(LAYOUT_SIZE, seed);
            println!("day {seed}: {}", tile_report(&layout));
            img::save_png(&layout, &out.join(format!("layout_{seed}_day.png")), false, true).expect("save");
            let g = finish(&layout).expect("finish");
            println!("night {seed}: {}", tile_report(&g));
            img::save_png(&g, &out.join(format!("layout_{seed}_night.png")), false, true).expect("save");
        }
    }

    /// CPU dry run of the periodic fix and the finish on a 1024 px SDXL output, for the 1:1
    /// and 2 x 2 vet before the GPU run: `F35_SDXL=<png> F35_OUT=<dir> cargo test -p asset-forge
    /// --release f35_dry_run_periodic -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads a local SDXL output named by F35_SDXL"]
    fn f35_dry_run_periodic_fix() {
        let (Ok(src), Ok(out)) = (std::env::var("F35_SDXL"), std::env::var("F35_OUT")) else {
            return;
        };
        let out = Path::new(&out);
        std::fs::create_dir_all(out).expect("out dir");
        let base = img::load(Path::new(&src)).expect("load").to_channels(3);
        let periodic = periodic_rgb(&base).expect("periodic");
        let g = finish(&periodic).expect("finish");
        println!(
            "seam: sdxl {:.4} periodic {:.4} finished {:.4}",
            img::tile_seam_score(&base),
            img::tile_seam_score(&periodic),
            img::tile_seam_score(&g)
        );
        img::save_png(&g, &out.join("dry_finished.png"), false, true).expect("save");
        let tile2 = Img::from_fn(g.w * 2, g.h * 2, 3, |x, y| {
            let v = g.get(x % g.w, y % g.h, 0);
            [v, v, v, 1.0]
        });
        img::save_png(&tile2, &out.join("dry_finished_2x2.png"), false, true).expect("save");
        let raw2 = Img::from_fn(base.w * 2, base.h * 2, 3, |x, y| {
            let v = base.get(x % base.w, y % base.h, 0);
            [v, v, v, 1.0]
        });
        img::save_png(&raw2, &out.join("dry_sdxl_2x2.png"), false, true).expect("save");
    }
}
