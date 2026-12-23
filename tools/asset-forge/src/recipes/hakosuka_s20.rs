//! HakosukaS20 bespoke assets (`assets/clusters/hakosuka_s20/`), set `hakosuka_s20`: the instruments of
//! the 1971 car as board r6 has them. Six dials deep in padded vinyl, the counters and the gear on its
//! drum are one lit scene ([`scene::unit`]), and every file is a layer of it ([`scene::layers`]):
//!
//! - `plate_k<0..2>.png`: every still part, in the light of three key angles.
//! - `gear_shade_k<n>.png`, `counter_shade_k<n>.png`: the shadow of the windows on the live figures.
//! - `lamps_<0..2>.png`: what the lamps add, on black: the jewel and the lamps at the ends of the gear's
//!   slot; the BRAKE lens and the line round the gear; a piece of the coloured band.
//! - `pointer_big_k<0..7>.png`, `pointer_small_k<n>.png`: the pointers in white, lit from eight sides.
//! - `over_k<n>.png`: hubs and raised plates, which lie over the pointers.
//! - `glass_k<n>.png`: what the cover glasses mirror, on black.
//! - `figures.ttf`: the car's own figures, for the scales and the gear.
//!
//! The cluster prints the scales, the figures and the names itself, colours the pointers and the lamps,
//! and has a drawn fallback for each file. `build --set hakosuka_s20 --only <stem>` draws one layer
//! (`figures` writes the font alone, with no card); the last build, without `--only`, finds them all up to
//! date and writes the list.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::gate::Level;
use crate::hero::ship::{self, Ship};
use crate::hero::Rendered;
use crate::img::{self, Img};
use crate::lane;
use scene::{Kind, Layer};
use std::fmt::Write as _;

mod font;
mod grain;
mod print;
mod scene;

const DASH: &str = "hakosuka_s20";
const DIR: &str = "assets/clusters/hakosuka_s20";
const FONT: &str = "figures.ttf";
/// Side of the vinyl's height map in px, and its seed.
const VINYL: (usize, u64) = (2048, 4812);

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let letters = font::figures()?;
    img::write_file(&ctx.abs(&format!("{DIR}/{FONT}")), &letters)?;
    if ctx.only.as_deref() == Some("figures") {
        return Ok(());
    }
    let scratch = ctx.scratch(DASH)?;
    let skin = scratch.join("vinyl.png");
    img::save_png(&grain::vinyl(VINYL.0, VINYL.1), &skin, false, true)?;
    let layers = scene::layers(&skin)?;
    if let Some(only) = ctx.only.as_deref().filter(|o| layers.iter().all(|l| l.stem != *o)) {
        let stems: Vec<&str> = layers.iter().map(|l| l.stem).collect();
        return Err(tool_err(
            DASH,
            format!("no layer is called {only}: figures, {}", stems.join(", ")),
        ));
    }
    let mut rows = vec![format!(
        "| `{FONT}` | font | 16 glyphs | {} KB | traced from the car's own dial, written by `font.rs` | MIT (asset-forge) | the figures of the scales, the gear, RPM, MPH and X100 |",
        letters.len() / 1024,
    )];
    for l in layers
        .iter()
        .filter(|l| ctx.only.as_deref().is_none_or(|o| o == l.stem))
    {
        println!("  {}: {}", l.stem, l.what);
        let out = l.scene.render(&ctx.paths, &scratch.join(l.stem))?;
        rows.extend(export(ctx, l, &out)?);
    }
    if ctx.only.is_some() {
        return Ok(());
    }
    let mut md = String::from(
        "# HakosukaS20 assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set hakosuka_s20` (recipe `tools/asset-forge/src/recipes/hakosuka_s20.rs`), all from one scene in one light. Lit parts are straight-alpha colour, lights are on black for an Add layer, shades are black with alpha. Masters at twice the size: `D:\\FH6\\dashes\\hakosuka_s20\\masters\\`.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}

/// Files a layer's masters and writes its runtime pictures, one ledger row for each.
fn export(ctx: &Ctx, l: &Layer, out: &Rendered) -> Result<Vec<String>> {
    match l.kind {
        Kind::Plate => return ship::ship(ctx, &l.scene, out, &Ship::new(DASH, l.stem, l.what).film()),
        Kind::Moving => return ship::ship(ctx, &l.scene, out, &Ship::new(DASH, l.stem, l.what).level(Level::Live)),
        Kind::Light | Kind::Lamps | Kind::Shade => {}
    }
    // Lights and shades are neither metal nor print: the cluster sets their strength, so no cap holds here.
    if ctx.paths.masters.is_none() {
        lane::sink_dir(&lane::masters_dir(DASH)?, &format!("hero_{}", l.scene.name), &out.dir)?;
    }
    pictures(l, out)?
        .into_iter()
        .map(|(file, im)| {
            let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
            Ok(format!(
                "| `{file}` | {} | {}x{} | {} KB | blender:hero (Cycles {} samples, seed 0, master `hero_{}/`) | MIT (asset-forge) | {} |",
                if l.kind == Kind::Shade { "shade, black with alpha" } else { "light on black" },
                im.w,
                im.h,
                bytes / 1024,
                l.scene.samples,
                l.scene.name,
                l.what,
            ))
        })
        .collect()
}

/// The runtime pictures of a light or a shade, at 1:1 and dithered.
fn pictures(l: &Layer, out: &Rendered) -> Result<Vec<(String, Img)>> {
    let small = |im: &Img, seed: usize| {
        let mut im = img::box_down(im, 2);
        img::dither_8bit(&mut im, seed as u32);
        im
    };
    if l.kind != Kind::Lamps {
        let each = out.beauty.iter().enumerate();
        return each
            .map(|(i, p)| Ok((format!("{}_k{i}.png", l.stem), small(&img::load(p)?.to_channels(4), i))))
            .collect();
    }
    let light = out
        .emission
        .as_ref()
        .ok_or_else(|| tool_err(DASH, "the lamps came out without their light pass"))?;
    let groups = img::split_groups(&img::load(light)?);
    let named = groups.iter().enumerate();
    Ok(named
        .map(|(i, g)| (format!("{}_{i}.png", l.stem), small(g, i)))
        .collect())
}
