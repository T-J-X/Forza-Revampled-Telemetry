//! HarmonographDrive's bespoke assets (`assets/clusters/harmonograph_drive/`, ledger
//! `assets/clusters/harmonograph_drive/ASSETS.md`): the still hardware of the two layouts and the
//! weight that slides on the pendulum rods.
//!
//! - **Hardware (Blender, Cycles, the hero library; meshes in [`parts`]):** a brass rail with its
//!   clamps, two bobs with a milled bevel, steel rev channels, the frame of the glass card and the
//!   maker's plate. One plate per layout holds every still part in one scene, so the parts shade
//!   and mirror each other. The colours are measured on the Science Museum's photo of the Newton &
//!   Co. harmonograph (1909-192, `RESEARCH.md` source 4): polished brass with one clean
//!   reflection and dark edges, black painted iron.
//! - **Room (computed, with one ComfyUI picture; [`studio`]):** what the metal mirrors.
//!
//! Every plate is rendered at the rest light and with the room turned 25 degrees either way, at
//! twice its size, and printed ([`develop`]) before it is reduced. The cluster blends the three
//! with lateral G.
//!
//! `cargo run --release -p asset-forge -- --masters harmonograph_drive build --set harmonograph_drive`.
//! The cluster draws its own rail, bobs and channels when the files are missing.
mod parts;
mod studio;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::{bpy, plate_stats, Passes, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use parts::{Finish, Layout, COMPACT, FULL, WEIGHT_VIEW};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/harmonograph_drive";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// Width of the room's panorama.
const PANORAMA: usize = 4096;
/// The masters' size over the runtime size.
const OVER: usize = 2;
/// Blender renders this many stops under, so that no reflection of a window clips in the file.
const STOPS: f32 = -2.5;
/// Linear luminance where the highlights start to roll off.
const KNEE: f32 = 0.11;
/// What they never reach: a still part stays under 0.35 on the OLED.
const CAP: f32 = 0.34;
/// How much of its colour the brightest highlight loses.
const FADE: f32 = 0.08;
/// Polished brass (linear). On the Newton & Co. photo the glints on the ball are 1 : 0.73 : 0.34 and its
/// body, which mirrors a warm room, is 1 : 0.53 : 0.14.
const BRASS: [f32; 3] = [0.90, 0.648, 0.252];

/// The dash's materials.
fn finish() -> Finish {
    let metal = |name: &str, color, rough| mat::polished(color).rough(rough).named(name);
    // Paint, enamel and glass: the coat alone mirrors the room, so the body under it stays dark.
    let coated = |name: &str, color, rough, coat: f32, coat_rough: f32| {
        Mat::new("dielectric", name)
            .color(color)
            .rough(rough)
            .set("spec", 0.0)
            .set("coat", coat)
            .set("coat_rough", coat_rough)
    };
    Finish {
        brass: metal("brass", BRASS, 0.07),
        satin: metal("brass_satin", BRASS, 0.24),
        steel: metal("steel", [0.24, 0.245, 0.26], 0.11),
        dark: metal("steel_dark", [0.17, 0.175, 0.19], 0.20),
        iron: coated("iron", [0.012, 0.012, 0.013], 0.42, 1.0, 0.16),
        black: mat::emissive([0.0; 3], 0.0).named("black"),
        enamel: coated("enamel", [0.002, 0.002, 0.0025], 0.45, 0.3, 0.12),
        lacquer: coated("lacquer", [0.004, 0.004, 0.005], 0.45, 0.3, 0.08),
        opal: coated("opal", [0.13, 0.122, 0.108], 0.35, 1.0, 0.03),
        pipe: coated("pipe", [0.006, 0.006, 0.007], 0.1, 1.0, 0.02),
        glass: coated("glass_edge", [0.010, 0.013, 0.014], 0.05, 1.0, 0.0),
    }
}

/// Parts in the room, seen square on over `view` (x, y, width, height in local px).
fn scene(name: &str, view: [f32; 4], scale: f32, parts: Vec<Part>) -> Scene {
    let [x, y, w, h] = view;
    let mut s = Scene::new(&format!("harmonograph_{name}"), Frame::rect(x, y, w, h).scaled(scale));
    s.samples = SAMPLES;
    s.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    s.rig = Rig {
        lights: Vec::new(),
        hdri: studio::PEAK,
        hdri_rot: 0.0,
        env: None,
        target: [0.0; 3],
        exposure: STOPS,
    };
    s.parts = parts;
    s
}

/// Blender's side of the hero library, with a panorama of the rig's own in place of the bundled
/// studio (the library is due to take one itself, as `Rig::env`).
fn body() -> String {
    bpy::HERO.replace("'studio.exr'", "r.get('env', 'studio.exr')")
}

/// Renders the scene's keys into `out`, unless the same scene and room are already there.
fn render(ctx: &Ctx, s: &Scene, room: &Path, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let body = body();
    let mut params = s.to_json(out);
    if let Some(rigs) = params["rigs"].as_array_mut() {
        for r in rigs {
            r["env"] = room.to_string_lossy().into();
        }
    }
    let plates: Vec<PathBuf> = (0..=s.swing.len())
        .map(|i| out.join(format!("beauty_{i}.png")))
        .collect();
    let seen = std::fs::read(room).map_err(|e| io_err(room, e))?;
    let print = fingerprint(&[
        body.as_bytes(),
        crate::recipes::PRELUDE.as_bytes(),
        params.to_string().as_bytes(),
        &seen,
    ]);
    let stamp = out.join(".fp");
    if std::fs::read_to_string(&stamp).is_ok_and(|p| p == print) && plates.iter().all(|p| p.is_file()) {
        println!("  = blender {} (fresh)", s.name);
        return Ok(plates);
    }
    println!("  blender {}", s.name);
    crate::blender::run(&ctx.paths, &s.name, &body, &params)?;
    for p in &plates {
        let stats = plate_stats(&img::load(p)?);
        if let Some(why) = stats.fault() {
            return Err(tool_err("blender", format!("{}: {why} ({stats})", p.display())));
        }
    }
    img::write_file(&stamp, print.as_bytes())?;
    Ok(plates)
}

/// The print of a render (straight alpha, sRGB): back to full exposure, then the highlights roll
/// off from [`KNEE`] towards [`CAP`] and pale on the way, as the brass on the photo does.
fn develop(render: &Img) -> Img {
    let (gain, span) = ((-STOPS).exp2(), CAP - KNEE);
    let mut out = render.to_channels(4);
    for px in out.data.chunks_exact_mut(4) {
        let light = [px[0], px[1], px[2]].map(|v| img::srgb_decode(v) * gain);
        let y = studio::luma(light);
        let rolled = 1.0 - (-(y - KNEE).max(0.0) / span).exp();
        let (to, pale) = (y.min(KNEE) + span * rolled, FADE * rolled);
        let k = (1.0 - pale) * to / y.max(1e-6);
        for (v, l) in px.iter_mut().zip(light) {
            *v = img::srgb_encode(l * k + to * pale);
        }
    }
    out
}

/// Builds the room, the plates and the weight, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.scratch("harmonograph_drive")?;
    let picture = match studio::workshop(ctx, &scratch) {
        Ok(p) => Some(img::load(&p)?),
        Err(e) => {
            eprintln!("  workshop picture skipped (bare walls instead): {e}");
            None
        }
    };
    let room = scratch.join("workshop_panorama.png");
    let panorama = studio::panorama(picture.as_ref(), PANORAMA);
    img::write_file(&room, &img::encode_png(&panorama, true, true)?)?;
    if let Some(dir) = &ctx.paths.masters {
        let to = dir.join("workshop_panorama.png");
        std::fs::copy(&room, &to).map_err(|e| io_err(&to, e))?;
    }
    let mut rows = Vec::new();
    if picture.is_some() {
        rows.push(format!(
            "| `workshop.png` (master only) | colour | 4096x4096 | - | comfyui: SDXL base 1.0 over the computed lights (denoise {}), 4x-UltraSharp, seed {}, prompt \"{}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the walls and the roof that the metal mirrors |",
            studio::DENOISE,
            studio::SEED,
            studio::PROMPT,
        ));
    }
    rows.push(format!(
        "| `workshop_panorama.png` (master only) | light, equirectangular, white = radiance {} | {PANORAMA}x{} | - | computed (`harmonograph_drive/studio.rs`), no seed | MIT (asset-forge) | Blender's world in the renders below |",
        studio::PEAK,
        PANORAMA / 2,
    ));
    let f = finish();
    let plate = |l: &Layout| (format!("plate_{}", l.name), l.view, 1, parts::hardware(l, &f));
    let weight = ("weight".to_owned(), WEIGHT_VIEW, 2, parts::weight(&f));
    for (name, view, size, hardware) in [plate(&FULL), plate(&COMPACT), weight] {
        let s = scene(&name, view, (size * OVER) as f32, hardware);
        for (i, path) in render(ctx, &s, &room, &scratch.join(&name))?.iter().enumerate() {
            let im = img::box_down(&develop(&img::load(path)?), OVER);
            let file = format!("{name}_k{i}.png");
            let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles, {SAMPLES} samples, seed 0, master `hero_{}/beauty_{i}.png` at {OVER}x), room turned {:+.0}° | MIT (asset-forge) | {} from ({}, {}), {size}x its size on screen |",
                im.w,
                im.h,
                bytes / 1024,
                s.name,
                SWING[i.min(2)] - SWING[0],
                if name == "weight" { "the sliding weight," } else { "every still part," },
                view[0],
                view[1],
            ));
        }
    }
    let mut md = String::from(
        "# HarmonographDrive assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters harmonograph_drive build --set harmonograph_drive` (recipe `tools/asset-forge/src/recipes/harmonograph_drive.rs`). Positions are local 4K px round the cockpit anchor. The cluster draws its own rail, bobs and channels when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (plates, weight, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rooms_panorama_reaches_blender() {
        // The library's text names the bundled studio once; a change there must show up here.
        assert_eq!(bpy::HERO.matches("'studio.exr'").count(), 1);
        assert!(body().contains("r.get('env', 'studio.exr')"));
    }

    #[test]
    fn the_keys_turn_the_room_and_have_no_other_lights() {
        let s = scene("weight", WEIGHT_VIEW, 4.0, parts::weight(&finish()));
        let turns: Vec<f32> = s.rigs().iter().map(|r| r.hdri_rot).collect();
        assert_eq!(turns, [0.0, -25.0, 25.0]);
        assert!(s.rigs().iter().all(|r| r.lights.is_empty()));
    }

    #[test]
    fn the_masters_are_twice_the_runtime_size() {
        for (view, size, want) in [
            (FULL.view, 1, (2880, 1120)),
            (COMPACT.view, 1, (2400, 1080)),
            (WEIGHT_VIEW, 2, (288, 176)),
        ] {
            let s = scene("x", view, (size * OVER) as f32, Vec::new());
            assert_eq!(s.frame.resolution(), want);
        }
    }

    #[test]
    fn every_material_has_its_own_name() {
        let s = scene("full", FULL.view, 2.0, parts::hardware(&FULL, &finish()));
        let used = s.materials();
        for p in &s.parts {
            for m in &p.mats {
                assert!(used.contains(m), "{} shares its name with another material", m.name());
            }
        }
    }

    #[test]
    fn a_print_keeps_the_shadows_and_never_reaches_the_cap() {
        let stop = STOPS.exp2();
        let print = |c: [f32; 3]| {
            let v = c.map(|v| img::srgb_encode(v * stop));
            let d = develop(&Img::from_fn(1, 1, 4, |_, _| [v[0], v[1], v[2], 0.5]));
            assert_eq!(d.get(0, 0, 3), 0.5);
            [0, 1, 2].map(|i| img::srgb_decode(d.get(0, 0, i)))
        };
        // Under the knee a print is the render.
        for (a, b) in print([0.09, 0.05, 0.015]).into_iter().zip([0.09, 0.05, 0.015]) {
            assert!((a - b).abs() < 1e-3, "{a} for {b}");
        }
        // Above it every step stays a step, under the cap, and pales.
        let mut last = (0.0, 0.0);
        for k in [0.1, 0.2, 0.5, 1.0, 2.0, 3.5] {
            let p = print(BRASS.map(|v| v * k));
            let blue = p[2] / p[0];
            let y = studio::luma(p);
            assert!(y > last.0 && y < CAP && blue > last.1 - 1e-4, "{p:?} at {k}");
            last = (y, blue);
        }
        assert!(last.1 < 0.5, "the brightest brass is still brass: {last:?}");
    }
}
