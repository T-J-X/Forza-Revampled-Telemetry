//! CarplayIsland bespoke assets (`assets/clusters/carplay_island/`, ledger
//! `assets/clusters/carplay_island/ASSETS.md`), set `carplay_island`. The glass is maths in the
//! kit (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`); these assets are what it reflects.
//! They fill the two LIBRARY GAPs of the dash's `RESEARCH.md` §8.
//!
//! Order (ComfyUI first, Blender last):
//! - **Cabin plate (ComfyUI, SDXL + 4x-UltraSharp):** a 4096 × 2048 seamless panorama of a dark
//!   car cabin at night with a few warm practical lights. It hangs on the cyclorama of the
//!   Blender step, so the rims show it only as faint detail between the lights.
//! - **Studio environment (Blender, Cycles):** six 4096 px cube faces from the cluster's position,
//!   resampled to one octahedral map. One light only (board R5: one key light): a long thin
//!   horizontal key strip straight above the line of sight, 53° up from the view axis, so the
//!   island capsule's straight top rim (a facet tilted about 26° towards the viewer) mirrors it
//!   as one continuous line at every width, and the strip's 116° span still reaches the capsule's
//!   rounded ends. Below it, the family's horizon ring, its bright lobe turned to the key.
//!
//! The Blender script is Liquid Glass's (`liquid_glass::STUDIO`, panels as data) and so are the
//! plate, softening and octahedral steps, so the two studios differ only in their lights and
//! their plate. The kit's analytic studio (the fallback when the file is missing) keeps Liquid
//! Glass's two panels; the dash says so in its README.
//!
//! `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island`
//! (hold the local GPU lock while the plate or the faces are stale). The 4K masters go to the
//! `--masters` folder (`D:\FH6\dashes\carplay_island\masters\`).
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img;
use crate::ledger::fingerprint;
use crate::recipes::liquid_glass::{self, PlateSpec};
use serde_json::json;
use std::fmt::Write as _;
use std::path::Path;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/carplay_island";

/// The cabin plate.
const PLATE_PROMPT: &str = "360 degree panorama of the inside of a dark luxury car cabin at night, \
    black leather seats and dashboard, black headliner, a few small warm amber practical lights, \
    faint city lights far away through tinted glass, low key, cinematic, photographic, wide \
    equirectangular panorama";
const PLATE_NEGATIVE: &str = "people, driver, text, logo, watermark, screen, display, bright window, \
    daylight, sun, frame, border, vignette, cartoon, illustration, blurry, jpeg artifacts, tan, brown, orange, cognac leather, beige, badge, emblem, steering wheel, spokes";
const PLATE_SEED: u64 = 18_203;
/// The cabin plate's seam repaint (denoise, band half-width as a fraction of the width): SDXL's
/// cabin is not wrap-consistent, so the band is wider and repainted harder than Liquid Glass's.
const CABIN_SEAM: (f32, f32) = (0.85, 0.12);
/// Plate size (2:1).
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// Radiance of the plate's white on the cyclorama: faint second reflections, well under the key.
const PLATE_RADIANCE: f32 = 0.30;
/// How much of the plate's colour survives on the cyclorama (asset check A4: a warm cabin must not
/// tint the glass at environment gain 16). The plate is a neutral dark cabin.
const PLATE_KEEP_COLOUR: f32 = 0.12;

/// Cube face size, field of view (wider than 90° so bilinear taps never leave a face), Cycles
/// samples and seed.
const FACE_SIZE: usize = 4096;
const FACE_FOV_DEG: f32 = 94.0;
const STUDIO_SAMPLES: u32 = 256;
const BLENDER_SEED: u64 = 18_301;

/// The key strip, in the kit's environment frame (x right, y down the screen, z at the viewer):
/// centre 53.1° up from the view axis, tangent x along the screen's width, half size in tangent
/// units (±58° wide, ±3.4° tall), radiance and edge softness.
const KEY_C: [f32; 3] = [0.0, -0.80, 0.60];
const KEY_TX: [f32; 3] = [1.0, 0.0, 0.0];
const KEY_TY: [f32; 3] = [0.0, 0.60, 0.80];
const KEY_HALF: [f32; 2] = [1.60, 0.06];
const KEY_RADIANCE: [f32; 3] = [8.0, 8.0, 8.0];
const KEY_SOFT: f32 = 0.02;

/// The horizon ring (Liquid Glass's values), its bright lobe at the key's azimuth (straight up
/// the screen) and the cooler lobe opposite.
const RING_ELEV_DEG: f32 = 9.0;
const RING_BASE: f32 = 0.9;
const RING_KEY: [f32; 3] = [5.0, 5.0, 5.0];
const RING_FAR: [f32; 3] = [1.98, 2.2, 2.46];
const RING_KEY_AZ_DEG: f32 = -90.0;
const RING_FAR_AZ_DEG: f32 = 90.0;
const RING_POWER: f32 = 6.0;

/// Cube faces in Blender's frame (x right, y up the screen, z at the viewer): name, forward, up.
const FACES: [(&str, [f32; 3], [f32; 3]); 6] = [
    ("px", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("nx", [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("py", [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]),
    ("ny", [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
    ("pz", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ("nz", [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
];

/// Builds the set: the cabin plate, the Blender studio and the octahedral map.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("carplay_island")?;
    let masters = ctx.paths.masters.clone();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the cabin plate.
    let plate_path = liquid_glass::panorama_plate(
        ctx,
        &scratch,
        &PlateSpec {
            prompt: PLATE_PROMPT,
            negative: PLATE_NEGATIVE,
            seed: PLATE_SEED,
            prefix: "fh6_carplay_island_plate",
            file: "cabin_plate.png",
            size: PLATE_SIZE,
            label: "cabin plate",
            // The cabin is not wrap-consistent out of SDXL: a wider band, repainted harder.
            seam: CABIN_SEAM,
        },
    )?;
    copy_master(
        masters.as_deref(),
        &plate_path,
        "cabin_plate_master.png",
        "the ComfyUI cabin panorama on the Blender cyclorama, sRGB",
        &mut master_rows,
    );

    // 2. Blender: the studio as six cube faces.
    let soft_plate = liquid_glass::soften_plate(&plate_path, &scratch)?;
    desaturate(&soft_plate, PLATE_KEEP_COLOUR)?;
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "size": FACE_SIZE,
        "fov": FACE_FOV_DEG,
        "samples": STUDIO_SAMPLES,
        "plate": soft_plate.to_string_lossy(),
        "plate_radiance": PLATE_RADIANCE,
        "panels": [json!({
            "name": "key", "c": KEY_C, "tx": KEY_TX, "ty": KEY_TY, "half": KEY_HALF,
            "radiance": KEY_RADIANCE, "soft": KEY_SOFT, "grid": false,
        })],
        "ring": json!({
            "elev_deg": RING_ELEV_DEG, "base": RING_BASE, "key": RING_KEY, "far": RING_FAR,
            "key_az": RING_KEY_AZ_DEG, "far_az": RING_FAR_AZ_DEG, "power": RING_POWER,
        }),
        "faces": FACES.iter().map(|(n, f, u)| json!([n, f, u])).collect::<Vec<_>>(),
    });
    let plate_bytes = crate::ctx::read(&soft_plate)?;
    let fp = fingerprint(&[
        liquid_glass::STUDIO.as_bytes(),
        params.to_string().as_bytes(),
        &plate_bytes,
    ]);
    let fp_path = scratch.join("studio.fp");
    let faces_exist = FACES
        .iter()
        .all(|(n, _, _)| scratch.join(format!("studio_{n}.exr")).is_file());
    if faces_exist && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender studio (fresh)");
    } else {
        println!("  blender studio ({FACE_SIZE} px x 6 faces, one key strip)");
        blender::run(&ctx.paths, "carplay_island_studio", liquid_glass::STUDIO, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    // 3. The octahedral environment map and its 16-bit master.
    let env_out = ctx.abs(&format!("{DIR}/studio_env.png"));
    let env_master = scratch.join("studio_env_master.png");
    let env_fp = fingerprint(&[fp.as_bytes(), b"carplay env v1"]);
    let env_fp_path = scratch.join("studio_env.fp");
    let env_fresh =
        env_out.is_file() && env_master.is_file() && std::fs::read_to_string(&env_fp_path).is_ok_and(|s| s == env_fp);
    let mut faces = Vec::with_capacity(FACES.len());
    for (name, _, _) in FACES {
        let file = format!("studio_{name}.exr");
        let path = scratch.join(&file);
        if !env_fresh {
            faces.push(img::load_exr(&path)?.to_channels(3));
        }
        copy_master(
            masters.as_deref(),
            &path,
            &file,
            "one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance",
            &mut master_rows,
        );
    }
    if env_fresh {
        println!("  = environment map (fresh)");
    } else {
        println!("  environment map (4096 px octahedral)");
        let env = liquid_glass::environment(&faces);
        img::save_png(&liquid_glass::encode_env(&env), &env_out, false, true)?;
        img::save_png(&env, &env_master, true, false)?;
        img::write_file(&env_fp_path, env_fp.as_bytes())?;
    }
    copy_master(
        masters.as_deref(),
        &env_master,
        "studio_env_master.png",
        "`studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture",
        &mut master_rows,
    );

    // The cluster's own ledger.
    let env_kb = std::fs::metadata(&env_out).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# CarplayIsland assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island` (recipe `tools/asset-forge/src/recipes/carplay_island.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. The cluster uses the kit's analytic studio when the file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | {env_kb} KB | blender:liquid_glass::STUDIO via carplay_island (Cycles, 6 faces {FACE_SIZE} px, fov {FACE_FOV_DEG}°, {STUDIO_SAMPLES} samples, seed={BLENDER_SEED}): one key strip 116x7° at 53° above the view axis, radiance 8; horizon ring 0..{RING_ELEV_DEG}° (lobe to the key); cyclorama with the ComfyUI cabin plate (comfyui:carplay_island::cabin_plate, SDXL base 1.0 + refiner when installed, 1408x704, 32 steps, seam band ±{}% repainted at denoise {}, 4x-UltraSharp, {}x{}, seed={PLATE_SEED}, prompt=\"{PLATE_PROMPT}\") softened and at radiance {PLATE_RADIANCE}; resampled to octahedral, cleared round the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the island, the cards and the dials' glass reflect (`OpticalGlass` environment, gain 16): the island's top rim mirrors the key strip as one line at every width |",
        CABIN_SEAM.1 * 100.0,
        CABIN_SEAM.0,
        PLATE_SIZE.0,
        PLATE_SIZE.1
    );
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\carplay_island\\masters\\`)\n\n| File | What it is |\n|---|---|\n");
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (studio_env.png + ASSETS.md)");
    Ok(())
}

/// Pulls the plate's colour towards its luminance, keeping `keep` of it, and writes it back.
fn desaturate(path: &Path, keep: f32) -> Result<()> {
    let mut plate = img::load(path)?;
    if plate.c < 3 {
        return Ok(());
    }
    for y in 0..plate.h {
        for x in 0..plate.w {
            let lin = [0, 1, 2].map(|c| img::srgb_decode(plate.get(x, y, c)));
            let l = img::luma(lin[0], lin[1], lin[2]);
            for (c, v) in lin.iter().enumerate() {
                plate.set(x, y, c, img::srgb_encode(l + (v - l) * keep));
            }
        }
    }
    img::save_png(&plate, path, false, true)?;
    Ok(())
}

/// Copies a master to the `--masters` folder (when given) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, what: &str, rows: &mut Vec<String>) {
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: no `--masters` folder)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    #[test]
    fn the_key_strip_frame_is_orthonormal_and_clear_of_the_viewer_cone() {
        for v in [KEY_C, KEY_TX, KEY_TY] {
            assert!((dot(v, v) - 1.0).abs() < 1e-5);
        }
        assert!(dot(KEY_C, KEY_TX).abs() < 1e-6);
        assert!(dot(KEY_C, KEY_TY).abs() < 1e-6);
        assert!(dot(KEY_TX, KEY_TY).abs() < 1e-6);
        // The octahedral map is black within 45° of the viewer; the strip's nearest edge
        // (centre minus half its height) must sit outside that cone.
        let up = KEY_C[2].acos().to_degrees();
        let half_h = KEY_HALF[1].atan().to_degrees();
        assert!(up - half_h > 45.0, "nearest edge {:.1}°", up - half_h);
    }
}
