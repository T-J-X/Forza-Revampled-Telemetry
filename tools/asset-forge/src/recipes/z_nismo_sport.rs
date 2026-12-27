//! ZNismoSport bespoke assets (`assets/clusters/z_nismo_sport/`), set `z_nismo_sport`: the housing of
//! the 2024 Nissan Z NISMO after board R5, rendered in Blender on the hero library.
//!
//! - `housing_k0.png` to `_k2.png`: dash top, three pods with their hoods and hubs, metal line, black
//!   wall and lens rim as one lit scene, in the three light keys the kit blends between. It covers the
//!   board's own rectangle, [`housing::FRAME`], at one pixel to a pixel.
//! - `ring_light.png`: what the screen's ring of light throws on that housing, as a grey picture on
//!   black. The dash adds it in the ring's own colour, as strong as the ring burns.
//!
//! No figure, letter, logo, needle or red zone is in a plate: the dash draws those live. The dash top's
//! leather is computed ([`housing::leather_tile`]). The parts before R5 (pods v5.1 and their ComfyUI
//! grain) had a recipe of their own, in Git at `7fb10d4f`.
mod housing;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::ship::{self, Ship};
use crate::hero::Rendered;
use crate::img;
use std::fmt::Write as _;

const SET: &str = "z_nismo_sport";
const DIR: &str = "assets/clusters/z_nismo_sport";
/// Render px per 4K px, and Cycles samples.
const SCALE: f32 = 2.0;
const SAMPLES: u32 = 256;
const LEATHER_SEED: u32 = 5704;

/// Builds the set: the computed leather first, then the two renders that use it, and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let dir = ctx.abs(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let scratch = ctx.scratch(SET)?;
    let grain = scratch.join(format!("leather_{LEATHER_SEED}.png"));
    img::save_png(
        &housing::leather_tile(1024, housing::PEBBLES, LEATHER_SEED),
        &grain,
        true,
        true,
    )?;

    let plate = housing::scene(&grain, SCALE, SAMPLES);
    let out = plate.render(&ctx.paths, &scratch.join("housing"))?;
    let what = "the housing under everything the dash draws; the three keys blend with the light's azimuth";
    let mut rows = ship::ship(ctx, &plate, &out, &Ship::new(SET, "housing", what).film())?;

    let lit = housing::spill(&grain, SCALE, SAMPLES);
    let out = lit.render(&ctx.paths, &scratch.join("ring_light"))?;
    rows.push(ring_light(ctx, &out)?);

    let mut md = String::from(
        "# ZNismoSport assets\n\nBuilt by `asset-forge build --set z_nismo_sport` (recipe `tools/asset-forge/src/recipes/z_nismo_sport.rs`). Each plate covers local x -720 to 720 and y -330 to 240 round the cockpit anchor (1920, 1835), one pixel to a pixel.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}

/// Writes the ring's light on the housing at 1:1, stretched to the range of a file, and returns its row.
fn ring_light(ctx: &Ctx, out: &Rendered) -> Result<String> {
    let path = out
        .emission
        .as_ref()
        .ok_or_else(|| tool_err("blender", "no light pass"))?;
    let [grey, ..] = img::split_groups(&img::box_down(&img::load(path)?.to_channels(4), SCALE as usize));
    let peak = grey.data.chunks(4).map(|p| img::srgb_decode(p[0])).fold(0.0, f32::max);
    if peak <= 1e-4 {
        return Err(tool_err("blender", "the ring of light throws nothing on the housing"));
    }
    let gain = 0.95 / peak;
    let mut im = img::Img::from_fn(grey.w, grey.h, 3, |x, y| {
        let v = img::srgb_encode(img::srgb_decode(grey.get(x, y, 0)) * gain);
        [v, v, v, 0.0]
    });
    img::dither_8bit(&mut im, LEATHER_SEED);
    let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/ring_light.png")), false, true)?;
    Ok(format!(
        "| `ring_light.png` | light on black, to add | {}x{} | {} KB | blender:hero light pass (Cycles {SAMPLES} samples, seed 0; a white ring of strength 1 on the screen), box-filtered to 1:1, times {gain:.2} | MIT (asset-forge) | what the screen's ring throws on the housing, tinted and dimmed by the dash |",
        im.w,
        im.h,
        bytes / 1024,
    ))
}
