//! AeroSmokeTunnel's own assets (`assets/clusters/aero_smoke_tunnel/`, ledger
//! `assets/clusters/aero_smoke_tunnel/ASSETS.md`), for the cockpit and the compact layout:
//!
//! - **Ceiling (ComfyUI, SDXL):** the wind tunnel's lit ceiling from straight below, the picture that
//!   the clay car's glass mirrors. Porsche's photo of the clay model shows the same rows of lights
//!   across its screens. Only the 4096 px master is kept; the dash loads the plate it is baked into.
//! - **Plate (Blender, Cycles):** the milled frame with its window, the clay car on its turntable
//!   and the smoke rake with its glass manifold, as one lit assembly, once for each of the three key
//!   azimuths the dash fades between under lateral G.
//! - **Rev light and strobe (Blender, Cycles):** the same scene in the dark with only the smoke in the
//!   manifold shining, and with only the lens at its end. The dash uncovers the first along the tube
//!   with the revs and gives it its colour; the second is the limiter's strobe.
//!
//! Masters are rendered at twice the screen size; their highlights are rolled off under the static
//! brightness cap and they are averaged down to 1 px per local px. No maker's mark is in any file.
//!
//! `cargo run --release -p asset-forge -- --masters aero_smoke_tunnel build --set aero_smoke_tunnel`
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::rig::SWING;
use crate::hero::sdxl::{self, Job};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use layout::Layout;
use scene::Glow;
use std::path::Path;
use std::time::Duration;

mod car;
mod layout;
mod mirror;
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
/// The clay car copies Porsche's own photos (R12), so it may keep the light of a recreated part
/// (Lead · Design, 2026-12-22: base 0.30, highlights 0.75).
const CAR_ROLL_OFF: [f32; 2] = [0.30, 0.75];

const CEILING_PROMPT: &str = "photograph looking straight up at the ceiling of an automotive wind tunnel \
    test section, seven long parallel rows of bright white LED strip lights set flush in satin grey painted steel \
    panels, fine panel seams, small round access ports, perfectly symmetrical, flat orthographic view, clean \
    engineering interior, dark gaps between the rows, high dynamic range";
const CEILING_NEGATIVE: &str = "text, watermark, logo, people, car, vehicle, fisheye, vanishing point, floor, \
    furniture, windows, sky, colour cast, blur, cartoon, painting, noise";
const CEILING_SEED: u64 = 59101;
/// Light of the ceiling's lamps against a white surface in the studio. Glass returns 4 % of it.
const CEILING_LEVEL: f32 = 12.0;

/// The ceiling: SDXL at 1024 px and 4x-UltraSharp to a 4096 px master, kept in the scratch until its
/// graph changes.
fn ceiling(ctx: &Ctx, scratch: &Path) -> Result<Img> {
    let out = scratch.join("ceiling.png");
    let mut job = Job::new(CEILING_PROMPT, CEILING_NEGATIVE, CEILING_SEED);
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = "fh6_aero_smoke_tunnel_ceiling".into();
    let graph = sdxl::build(&job);
    let print = fingerprint(&[graph.to_string().as_bytes()]);
    let kept = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&kept).is_ok_and(|s| s == print) {
        println!("  = comfyui ceiling (fresh)");
        return img::load(&out);
    }
    println!("  comfyui ceiling (SDXL, 4096 px)");
    let c = Comfy::connect(&ctx.paths)?;
    let picture = c.run_retry(&graph, Duration::from_secs(900));
    c.free();
    let bytes = picture?
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", "no picture of the ceiling"))?;
    img::write_file(&out, &bytes)?;
    img::write_file(&kept, print.as_bytes())?;
    img::load(&out)
}

/// The plate with the ceiling in the car's glass, turned by `turn` degrees with the light. `view` is
/// what the plate shows, in local px.
fn glaze(plate: &Img, l: &Layout, turn: f64, ceiling: &Img) -> Img {
    Img::from_fn(plate.w, plate.h, 4, |x, y| {
        let own = [0, 1, 2, 3].map(|c| plate.get(x, y, c));
        // A light tube is about 1 px wide on the glass, so one look for each quarter of a px.
        let mut seen = [0.0_f32; 3];
        for [dx, dy] in [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]] {
            let at = |i: usize, d: f64, from: f64| from + (i as f64 + d) / SCALE as f64;
            let (px, py) = (at(x, dx, l.view[0]), at(y, dy, l.view[1]));
            let (px, py) = ((px - l.car[0]) / l.car_scale, (py - l.car[1]) / l.car_scale);
            let Some(g) = mirror::glint(px, py, turn) else {
                continue;
            };
            // Past its edge the picture goes on as its mirror image.
            let fold = |v: f64| {
                let v = v.rem_euclid(2.0);
                (if v > 1.0 { 2.0 - v } else { v }) as f32
            };
            let (u, v) = (fold(g.at[0]) * ceiling.w as f32, fold(g.at[1]) * ceiling.h as f32);
            for (c, s) in seen.iter_mut().enumerate() {
                *s += 0.25 * CEILING_LEVEL * g.share as f32 * img::srgb_decode(ceiling.sample(u, v, c, false));
            }
        }
        let lit = |c: usize| {
            if seen[c] > 0.0 {
                img::srgb_encode(img::srgb_decode(own[c]) + seen[c])
            } else {
                own[c]
            }
        };
        [lit(0), lit(1), lit(2), own[3]]
    })
}

/// Bends luminance over `knee` smoothly towards `cap`, both picked per pixel. One factor for all
/// three channels keeps the colour of the metal.
fn roll_off(src: &Img, limits: impl Fn(usize, usize) -> [f32; 2]) -> Img {
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let [knee, cap] = limits(x, y);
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
fn plates(ctx: &Ctx, scratch: &Path, l: &Layout, ceiling: &Img) -> Result<Vec<String>> {
    let [x, y, w, h] = l.view.map(|v| v as f32);
    let shoot = |glow: Glow, pass: &str| {
        let mut s = Scene::new(
            &format!("aero_{}_{pass}", l.name),
            Frame::rect(x, y, w, h).scaled(SCALE as f32),
        );
        s.rig = scene::rig(SWING[0]);
        s.parts = scene::parts(l, glow);
        s.samples = SAMPLES;
        s.passes = Passes {
            swing: glow == Glow::Nothing,
            emission: glow != Glow::Nothing,
            ..Passes::BEAUTY
        };
        s.render(&ctx.paths, &scratch.join(format!("{}_{pass}", l.name)))
    };
    let from = format!("asset-forge:aero_smoke_tunnel, Blender Cycles {SAMPLES} samples, master {SCALE}x");
    let place = format!("x {x:.0}, y {y:.0}, 1 px per local px");
    let mut rows = Vec::new();
    let limits = |x: usize, y: usize| {
        let at = |i: usize, from: f64| from + (i as f64 + 0.5) / SCALE as f64;
        if scene::on_car(l, at(x, l.view[0]), at(y, l.view[1])) {
            CAR_ROLL_OFF
        } else {
            ROLL_OFF
        }
    };
    for (path, key) in shoot(Glow::Nothing, "plate")?.beauty.iter().zip(SWING) {
        let lit = glaze(&img::load(path)?.to_channels(4), l, f64::from(key - SWING[0]), ceiling);
        let image = img::box_down(&roll_off(&lit, limits), SCALE);
        let file = format!("{}_plate_{}.png", l.name, rows.len());
        rows.push(ship(
            ctx,
            &file,
            &image,
            &format!("{from}, key {key:.0}°"),
            &format!("the hardware of the {} layout; {place}", l.name),
        )?);
    }
    for (glow, pass, used) in [
        (
            Glow::Tube,
            "rev_light",
            "the manifold full of light, uncovered with the revs",
        ),
        (Glow::Lens, "strobe", "the lens at its end, lit on the limiter only"),
    ] {
        let light = shoot(glow, pass)?
            .emission
            .ok_or_else(|| tool_err("blender", format!("no emission pass for {pass}")))?;
        rows.push(ship(
            ctx,
            &format!("{}_{pass}.png", l.name),
            &img::box_down(&img::load(&light)?.to_channels(4), SCALE),
            &from,
            &format!("{used}; {place}"),
        )?);
    }
    Ok(rows)
}

/// Builds the set and writes its ledger. Renders whose scene did not change come from the forge's
/// scratch.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let dir = ctx.abs(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let scratch = ctx.scratch("aero_smoke_tunnel")?;
    let sky = ceiling(ctx, &scratch)?;
    let mut rows = Vec::new();
    for l in [layout::full(), layout::compact()] {
        rows.extend(plates(ctx, &scratch, &l, &sky)?);
    }
    let ledger = format!(
        "# AeroSmokeTunnel assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters aero_smoke_tunnel build --set aero_smoke_tunnel` (recipe `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs`). The dash draws procedural parts when a file is missing. No maker's mark is in any file.\n\nThe car's glass mirrors `ceiling.png` (ComfyUI: SDXL base 1.0, seed {CEILING_SEED}, 4x-UltraSharp, master 4096 px, CreativeML Open RAIL++-M), baked into the plates.\n\n| File | Kind | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|---|\n{}\n",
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
        let out = roll_off(&src, |_, _| ROLL_OFF);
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
    fn the_ceiling_shows_in_the_cars_glass_only() {
        let (l, white) = (layout::full(), Img::from_fn(8, 8, 3, |_, _| [1.0; 4]));
        let px = |v: f64| (v * SCALE as f64) as usize;
        let black = Img::from_fn(px(l.view[2]), px(l.view[3]), 4, |_, _| [0.0; 4]);
        let out = glaze(&black, &l, 0.0, &white);
        // A point of the car, in the car's own px.
        let seen = |x: f64, y: f64| {
            let (x, y) = (l.car[0] + x * l.car_scale, l.car[1] + y * l.car_scale);
            img::srgb_decode(out.get(px(x - l.view[0]), px(y - l.view[1]), 1))
        };
        let screen = seen(0.0, -20.0);
        assert!(screen > 0.9 * 0.04 * CEILING_LEVEL, "the windscreen shows {screen}");
        assert!(seen(0.0, -80.0) <= 0.0, "the bonnet is clay");
        assert!(seen(200.0, 0.0) <= 0.0, "the floor is black");
    }

    #[test]
    fn every_part_of_both_layouts_lies_inside_its_plate() {
        for l in [layout::full(), layout::compact()] {
            let [x0, y0, w, h] = l.view;
            for p in scene::parts(&l, Glow::Nothing) {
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
