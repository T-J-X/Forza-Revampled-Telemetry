//! ShibuyaChromaticPrisma bespoke assets, set `shibuya_chromatic_prisma`.
//!
//! The prism is clear `OpticalGlass` (N-BK7) in the kit; the glass is maths
//! (`docs/specs/optics.md`). What it mirrors is a rain-night street instead of the pilot's studio
//! (research section 9, LIBRARY GAP, and `TASK.md` step "ComfyUI").
//!
//! Order (ComfyUI first, Blender last):
//! - **Rain-night street panorama (ComfyUI, SDXL + 4x upscaler):** a 4096 × 2048
//!   equirectangular plate of a dark wet city street at night, distant neon at low radiance,
//!   seamless left to right. It is raw material: no car, no text, no people. It becomes the
//!   cyclorama picture of the Blender environment (the next step, which reuses the Liquid Glass
//!   STUDIO rig), so it is what the prism's faces and bevel mirror.
//!
//! The plate is a master, not a runtime file: it goes to the forge scratch and, with
//! `--masters shibuya_chromatic_prisma`, to `D:\FH6\dashes\shibuya_chromatic_prisma\masters\`.
//! The runtime file is the octahedral environment the Blender step makes from it.
//!
//! `cargo run --release -p asset-forge -- --masters shibuya_chromatic_prisma build --set
//! shibuya_chromatic_prisma` (hold the local GPU lock: the plate runs on ComfyUI).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img;
use crate::ledger::fingerprint;
use std::path::{Path, PathBuf};

/// The rain-night street plate: a raw-material prompt (research: signs mirrored in the wet road
/// as long vertical streaks, neon far away and dim, no subject).
const PLATE_PROMPT: &str = "360 degree equirectangular panorama of an empty narrow Tokyo side street at 3 am \
    in heavy rain, almost black night, only a few small dim distant neon glows far down the street, dark unlit \
    closed shutters, glossy black wet asphalt with long thin vertical light reflections, deep black sky, \
    strongly underexposed, very low key night photograph, wide equirectangular panorama";
const PLATE_NEGATIVE: &str = "billboard, large screen, bright sign, signage, shop window light, people, umbrella, car, \
    vehicle, text, letters, legible text, signage typography, logo, watermark, daylight, sun, sky glow, frame, border, vignette, cartoon, illustration, \
    painting, mosaic, blurry, jpeg artifacts, oversaturated, fisheye circle";
/// Seed of the plate (the dash's asset seeds start at 260 000; 260 001 is the prebuild street
/// grain).
const PLATE_SEED: u64 = 260_102;
/// Shared panorama recipe.
const PLATE: Recipe = Recipe {
    name: "rain_night_plate",
    prompt: PLATE_PROMPT,
    negative: PLATE_NEGATIVE,
    seed: PLATE_SEED,
};
/// Plate size (2:1 equirectangular).
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// Master file name.
const PLATE_MASTER: &str = "rain_night_plate_master.png";

/// Builds the set: the rain-night street plate.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.scratch("shibuya_chromatic_prisma")?;
    // Explicit --force invalidates just the scratch fingerprint, not the master or the art.
    if ctx.force {
        let stamp = scratch.join("rain_night_plate.fp");
        match std::fs::remove_file(&stamp) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_err(&stamp, e)),
        }
    }
    let plate = texture::make_panorama(&ctx.paths, &PLATE, PLATE_SIZE.0, &scratch)?;
    rain_environment(ctx, &scratch, &plate)?;
    let shown = img::load(&plate)?;
    println!("  plate {}x{} at {}", shown.w, shown.h, plate.display());
    if let Some(masters) = &ctx.paths.masters {
        let dst = masters.join(PLATE_MASTER);
        std::fs::copy(&plate, &dst).map_err(|e| io_err(&dst, e))?;
        println!("  master {}", dst.display());
    } else {
        println!("  no --masters: the plate stays in the forge scratch");
    }
    Ok(())
}

/// Blender seed of the environment.
const ENV_SEED: u64 = 260_301;
/// Cycles samples per pixel of each cube face.
const ENV_SAMPLES: u32 = 192;
/// Gaussian sigma (plate pixels, linear light) that melts the plate's streets into rain-blurred
/// reflections: the upscaler's mosaic is hidden, the wet road and dark walls stay.
const ENV_PLATE_SOFTEN_PX: f32 = 22.0;
/// Radiance of the plate's white on the cyclorama (a 3 am street is dark).
const ENV_PLATE_RADIANCE: f32 = 0.22;
/// Output name of the octahedral environment (runtime) and its 16-bit master.
const ENV_FILE: &str = "shibuya_env.png";
const ENV_MASTER: &str = "shibuya_env_master.png";

/// A neon glint: a long strip light at `theta` degrees off the viewer and azimuth `phi` (kit
/// frame: x right, y down, z at the viewer), half sizes in tangent units and linear radiance.
/// All sit outside the 45 degree clear cone round the viewer.
struct Glint {
    name: &'static str,
    theta: f32,
    phi: f32,
    half: [f32; 2],
    radiance: [f32; 3],
}

const GLINTS: [Glint; 6] = [
    Glint {
        name: "magenta",
        theta: 58.0,
        phi: 200.0,
        half: [0.90, 0.07],
        radiance: [10.0, 0.8, 6.0],
    },
    Glint {
        name: "cyan",
        theta: 62.0,
        phi: 330.0,
        half: [1.10, 0.06],
        radiance: [0.6, 5.5, 10.0],
    },
    Glint {
        name: "amber",
        theta: 70.0,
        phi: 100.0,
        half: [1.40, 0.05],
        radiance: [10.0, 4.2, 0.6],
    },
    Glint {
        name: "red",
        theta: 75.0,
        phi: 20.0,
        half: [0.70, 0.05],
        radiance: [9.0, 0.5, 0.6],
    },
    Glint {
        name: "teal",
        theta: 55.0,
        phi: 265.0,
        half: [0.80, 0.05],
        radiance: [0.8, 7.0, 3.0],
    },
    Glint {
        name: "white",
        theta: 66.0,
        phi: 150.0,
        half: [1.00, 0.04],
        radiance: [6.0, 6.0, 6.4],
    },
];

/// The glint's panel parameters (the Liquid Glass studio script's frame).
fn glint_panel(g: &Glint) -> serde_json::Value {
    let (t, p) = (g.theta.to_radians(), g.phi.to_radians());
    let c = [t.sin() * p.cos(), t.sin() * p.sin(), t.cos()];
    let tx = [-p.sin(), p.cos(), 0.0];
    let ty = [t.cos() * p.cos(), t.cos() * p.sin(), -t.sin()];
    serde_json::json!({
        "name": g.name, "c": c, "tx": tx, "ty": ty, "half": g.half,
        "radiance": g.radiance, "soft": 0.02, "grid": false,
    })
}

/// The rain-blurred plate for the cyclorama.
fn soft_env_plate(plate: &Path, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("rain_plate_soft.png");
    let mut linear = img::load(plate)?.to_channels(3);
    for v in &mut linear.data {
        *v = img::srgb_decode(*v);
    }
    let mut soft = crate::procedural::blur(&linear, ENV_PLATE_SOFTEN_PX, true);
    for v in &mut soft.data {
        *v = img::srgb_encode(*v);
    }
    img::save_png(&soft, &out, false, true)?;
    Ok(out)
}

/// Renders the rain-night environment in Blender (the Liquid Glass studio script: black world,
/// the softened plate on the cyclorama, the neon glints as emissive strips), resamples the six
/// cube faces into the octahedral map the kit reflects, and writes it and its 16-bit master.
fn rain_environment(ctx: &Ctx, scratch: &Path, plate: &Path) -> Result<()> {
    use super::liquid_glass::{
        encode_env, environment, ENV_RANGE, ENV_SIZE, FACES, FACE_FOV_DEG, FACE_SIZE, STUDIO, VIEWER_CLEAR,
    };
    let soft = soft_env_plate(plate, scratch)?;
    let params = serde_json::json!({
        "out": scratch.to_string_lossy(),
        "seed": ENV_SEED,
        "size": FACE_SIZE,
        "fov": FACE_FOV_DEG,
        "samples": ENV_SAMPLES,
        "plate": soft.to_string_lossy(),
        "plate_radiance": ENV_PLATE_RADIANCE,
        "panels": GLINTS.iter().map(glint_panel).collect::<Vec<_>>(),
        "faces": FACES.iter().map(|(n, f, u)| serde_json::json!([n, f, u])).collect::<Vec<_>>(),
    });
    let plate_bytes = crate::ctx::read(&soft)?;
    let fp = fingerprint(&[STUDIO.as_bytes(), params.to_string().as_bytes(), &plate_bytes]);
    let fp_path = scratch.join("env.fp");
    let faces_exist = FACES
        .iter()
        .all(|(n, _, _)| scratch.join(format!("studio_{n}.exr")).is_file());
    if !ctx.force && faces_exist && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender rain environment (fresh)");
    } else {
        println!(
            "  blender rain environment ({FACE_SIZE} px x 6 faces, {} glints)",
            GLINTS.len()
        );
        crate::blender::run(&ctx.paths, "shibuya_rain_env", STUDIO, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }
    let mut faces = Vec::with_capacity(FACES.len());
    for (name, _, _) in FACES {
        faces.push(img::load_exr(&scratch.join(format!("studio_{name}.exr")))?.to_channels(3));
    }
    let env = environment(&faces);
    println!("  octahedral environment {ENV_SIZE} px, white = radiance {ENV_RANGE}, clear cone {VIEWER_CLEAR:?}");
    let env_out = ctx.abs(&format!("assets/clusters/shibuya_chromatic_prisma/{ENV_FILE}"));
    if let Some(dir) = env_out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    }
    img::save_png(&encode_env(&env), &env_out, false, true)?;
    let master = scratch.join(ENV_MASTER);
    img::save_png(&env, &master, true, false)?;
    if let Some(masters) = &ctx.paths.masters {
        let dst = masters.join(ENV_MASTER);
        std::fs::copy(&master, &dst).map_err(|e| io_err(&dst, e))?;
        println!("  master {}", dst.display());
        for (name, _, _) in FACES {
            let file = format!("studio_{name}.exr");
            let dst = masters.join(format!("shibuya_{file}"));
            std::fs::copy(scratch.join(&file), &dst).map_err(|e| io_err(&dst, e))?;
        }
    }
    Ok(())
}
