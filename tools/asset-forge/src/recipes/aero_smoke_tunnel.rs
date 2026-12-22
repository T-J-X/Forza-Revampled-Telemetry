//! AeroSmokeTunnel's own assets (`assets/clusters/aero_smoke_tunnel/`, ledger
//! `assets/clusters/aero_smoke_tunnel/ASSETS.md`), for the cockpit and the compact layout:
//!
//! - **Plate (Blender, Cycles):** the milled frame with its window, the clay car on its turntable
//!   and the smoke rake with its glass manifold, as one lit assembly, once for each of the three key
//!   azimuths the dash fades between under lateral G.
//! - **Rev light (Blender, Cycles):** the same manifold with light in its bore and nothing else lit.
//!   The dash uncovers it along the tube with the revs and gives it its colour.
//!
//! Masters are rendered at twice the screen size; their highlights are rolled off under the static
//! brightness cap and they are averaged down to 1 px per local px. No maker's mark is in any file.
//!
//! `cargo run --release -p asset-forge -- --masters aero_smoke_tunnel build --set aero_smoke_tunnel`
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::rig::SWING;
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use layout::Layout;
use std::path::Path;

mod car;
mod layout;
mod scene;
mod solid;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/aero_smoke_tunnel";
/// Render px per local px.
const SCALE: usize = 2;
const SAMPLES: u32 = 256;
/// Static hardware stays at or under the second value; its highlights bend from the first on
/// (AGENTS.md's rule for parts that never change: 0.35 for baked highlights, 95 % of it under 0.20).
const ROLL_OFF: [f32; 2] = [0.12, 0.35];

/// Bends luminance over `knee` smoothly towards `cap`. One factor for all three channels keeps the
/// colour of the metal.
fn roll_off(src: &Img, [knee, cap]: [f32; 2]) -> Img {
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let rgb = [0, 1, 2].map(|c| img::srgb_decode(src.get(x, y, c)));
        let lum = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        let k = if lum > knee {
            (knee + (cap - knee) * (1.0 - (-(lum - knee) / (cap - knee)).exp())) / lum
        } else {
            1.0
        };
        let [r, g, b] = rgb.map(|v| img::srgb_encode((v * k).min(1.0)));
        [r, g, b, src.get(x, y, 3)]
    })
}

/// One file of the set: writes it and returns its ledger row.
fn ship(ctx: &Ctx, file: &str, image: &Img, generator: &str, used: &str) -> Result<String> {
    let bytes = img::save_png(image, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
    Ok(format!(
        "| `{file}` | colour, straight alpha | {}x{} | {} KB | {generator} | MIT (asset-forge) | {used} |",
        image.w,
        image.h,
        bytes / 1024
    ))
}

/// The files of one layout.
fn plates(ctx: &Ctx, scratch: &Path, l: &Layout) -> Result<Vec<String>> {
    let [x, y, w, h] = l.view.map(|v| v as f32);
    let shoot = |lit: bool| {
        let pass = if lit { "rev_light" } else { "plate" };
        let mut s = Scene::new(
            &format!("aero_{}_{pass}", l.name),
            Frame::rect(x, y, w, h).scaled(SCALE as f32),
        );
        s.rig = scene::rig(SWING[0]);
        s.parts = scene::parts(l, lit);
        s.samples = SAMPLES;
        s.passes = Passes {
            swing: !lit,
            emission: lit,
            ..Passes::BEAUTY
        };
        s.render(&ctx.paths, &scratch.join(format!("{}_{pass}", l.name)))
    };
    let from = format!("asset-forge:aero_smoke_tunnel, Blender Cycles {SAMPLES} samples, master {SCALE}x");
    let place = format!("x {x:.0}, y {y:.0}, 1 px per local px");
    let mut rows = Vec::new();
    for (path, key) in shoot(false)?.beauty.iter().zip(SWING) {
        let image = img::box_down(&roll_off(&img::load(path)?.to_channels(4), ROLL_OFF), SCALE);
        let file = format!("{}_plate_{}.png", l.name, rows.len());
        rows.push(ship(
            ctx,
            &file,
            &image,
            &format!("{from}, key {key:.0}°"),
            &format!("the hardware of the {} layout; {place}", l.name),
        )?);
    }
    let light = shoot(true)?
        .emission
        .ok_or_else(|| tool_err("blender", "no emission pass for the rev light"))?;
    rows.push(ship(
        ctx,
        &format!("{}_rev_light.png", l.name),
        &img::box_down(&img::load(&light)?.to_channels(4), SCALE),
        &from,
        &format!("the manifold full of light, uncovered with the revs; {place}"),
    )?);
    Ok(rows)
}

/// Builds the set and writes its ledger. Renders whose scene did not change come from the forge's
/// scratch.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let dir = ctx.abs(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let scratch = ctx.scratch("aero_smoke_tunnel")?;
    let mut rows = Vec::new();
    for l in [layout::full(), layout::compact()] {
        rows.extend(plates(ctx, &scratch, &l)?);
    }
    let ledger = format!(
        "# AeroSmokeTunnel assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters aero_smoke_tunnel build --set aero_smoke_tunnel` (recipe `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs`). The dash draws procedural parts when a file is missing. No maker's mark is in any file.\n\n| File | Kind | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|---|\n{}\n",
        rows.join("\n")
    );
    img::write_file(&dir.join("ASSETS.md"), ledger.as_bytes())?;
    println!("  wrote {DIR}/ASSETS.md ({} rows)", rows.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_roll_off_under_the_cap_and_keep_their_colour() {
        let [knee, cap] = ROLL_OFF;
        let linear = [[0.05, 0.05, 0.06], [0.2, 0.16, 0.1], [1.0, 0.9, 0.8], [1.0, 1.0, 1.0]];
        let src = Img::from_fn(4, 1, 4, |x, _| {
            let [r, g, b] = linear[x].map(img::srgb_encode);
            [r, g, b, 1.0]
        });
        let out = roll_off(&src, ROLL_OFF);
        let mut last = 0.0;
        for (x, was) in linear.iter().enumerate() {
            let now = [0, 1, 2].map(|c| img::srgb_decode(out.get(x, 0, c)));
            let lum = 0.2126 * now[0] + 0.7152 * now[1] + 0.0722 * now[2];
            assert!(lum > last && lum <= cap, "{lum} at {x}");
            assert!((now[0] / now[2] - was[0] / was[2]).abs() < 0.01);
            if x == 0 {
                assert!(lum < knee && (now[0] - was[0]).abs() < 1.0e-3);
            }
            last = lum;
        }
    }

    #[test]
    fn every_part_of_both_layouts_lies_inside_its_plate() {
        for l in [layout::full(), layout::compact()] {
            let [x0, y0, w, h] = l.view;
            for p in scene::parts(&l, false) {
                let crate::hero::part::Shape::Mesh(m) = &p.shape else {
                    continue;
                };
                // The floor and the recess run on under the frame.
                for v in m
                    .verts
                    .iter()
                    .filter(|_| !matches!(p.name.as_str(), "floor" | "recess"))
                {
                    let (x, y) = (f64::from(v[0]) - x0, f64::from(v[1]) - y0);
                    assert!(
                        (0.0..=w).contains(&x) && (0.0..=h).contains(&y),
                        "{} {} {v:?}",
                        l.name,
                        p.name
                    );
                    assert!(v.iter().all(|c| c.is_finite()));
                }
            }
        }
    }
}
