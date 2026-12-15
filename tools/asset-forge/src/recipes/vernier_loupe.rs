//! VernierLoupe's bespoke assets (`assets/clusters/vernier_loupe/`, ledger
//! `assets/clusters/vernier_loupe/ASSETS.md`). The loupe, the speed slab, the gear prism and the
//! G-lens are maths in the kit (`fh6_kit::OpticalGlass`, `docs/specs/optics.md` §2, §4, §7); the
//! family's asset rule allows only what the glass reflects and bends, never a texture inside the
//! glass.
//!
//! Order (ComfyUI first, Blender last):
//! - **Optics bench panorama (ComfyUI, SDXL + 4x-UltraSharp):** a 4096 × 2048 seamless panorama
//!   of a dark optical laboratory (black velvet, a long bench in shadow, one far warm lamp). It
//!   is the picture on the cyclorama of the Blender studio, so it is what the lens rims mirror
//!   between the lights.
//! - **Loupe studio (Blender, Cycles):** the family's studio (the key strip upper left and the
//!   cool far strip, in exactly the directions of the kit's analytic studio, and the horizon
//!   ring) plus this dash's own light: a jeweller's ring lamp, a closed ring of 48 emissive
//!   panels at 14° above the screen. A round lens mirrors it as one thin closed circle inside
//!   its rim (faces tilted 38°), the catchlight of a loupe under a ring lamp, so the loupe and the
//!   G-lens read as precision optics. Rendered as six 4096 px cube faces and
//!   resampled into the octahedral map the kit reads, black within 44° of the viewer.
//!
//! `cargo run --release -p asset-forge -- build --set vernier_loupe` on the local card (hold the
//! local lock with `gpu-lock run --lane local`; Runpod closed on 2026-12-08; a build that finds every step fresh uses no GPU).
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::studio::{self, Panorama, FACES};
use crate::img;
use crate::ledger::fingerprint;
use crate::recipes::liquid_glass::STUDIO;
use serde_json::json;
use std::f32::consts::{FRAC_1_SQRT_2, PI};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/vernier_loupe";
/// This dash's name in the masters store (`crate::lane::masters_dir`).
const MASTERS_SUB: &str = "vernier_loupe";

/// The panorama: the room only (no instrument, dial, scale or text, which SDXL would turn into
/// ghost numerals on the rims).
const PLATE_PROMPT: &str = "360 degree panorama of the inside of a dark precision optics laboratory at night, \
    matte black velvet walls, a long black workbench in deep shadow, a single small warm lamp far away, \
    faint cool light from a distant doorway, thin haze, polished black floor with faint reflections, \
    low key, dark unlit ceiling, cinematic, photographic, wide equirectangular panorama";
const PLATE_NEGATIVE: &str = "people, text, logo, watermark, numbers, letters, sign, signage, placard, poster, \
    label, exit sign, clock, watch, dial, gauge, ruler, scale, ceiling panel, ceiling light, fluorescent tube, light strip, bright window, daylight, frame, border, vignette, cartoon, illustration, blurry, jpeg artifacts";
const PLATE_SEED: u64 = 31_019;
/// The 1:1 look at the plate and the map this recipe last made (seed 31019), written into the
/// ledger. A new seed or prompt needs a new look and a new note.
const VETTING: &str = "\n## 1:1 vetting (seed 31019, 2026-11-30)\n\n- Plate, `visual-review crop` at 1x and 2x: the wrap shows no seam; the centre (u = 0.5) shows a straight vertical break in the floor tones and the bright bottom band (plate x 2048, y 1340 to 2048; found by the closing audit, 2026-12-01: the seam repaint does not reach the floor; at radiance 0.12 behind a 6 px soften it was not seen in the renders, and a wider repaint mask is a recipe follow-up); the old sign region and both bench walls carry no readable lettering, sign or placard (SDXL leaves glyph-like box textures on the benches, unreadable at 1:1, and the map shows the plate at radiance 0.12 behind a 6 px soften). The ceiling panels stay bright in the plate itself; at 0.12 they read as dim reflections only.\n- Environment map: no seam at the octahedral folds; the ring lamp is one closed even circle at radiance [1.3, 1.2, 1.05]; black within 44° of the viewer.\n- Not recorded by the build: whether the SDXL refiner was installed on the pod (the job uses it when present), and a tile seam score (`studio::panorama` prints none).\n- Regenerated on the local card on 2026-12-08 (Runpod closed): the same seed gives the same picture, mean dE 0.81 against the cloud plate with 4.5% of pixels over dE 3, so the look above holds; the lamp is 1.5° wide and falls off away from the key.\n";
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// Radiance of the plate's white on the cyclorama, and its softening (Gaussian sigma, plate px)
/// before it goes there. The family's radiance is 0.30 (`recipes/liquid_glass.rs`); at 0.30 this
/// plate's ceiling panels lifted every lens body (direction-check panel), so it ran at 0.12, where no render showed it (closing panel). With the ceiling kept dark in the prompt it runs at the family's 0.30 with a 3 px soften.
const PLATE_RADIANCE: f32 = 0.30;
const PLATE_SOFTEN_PX: f32 = 3.0;

/// Octahedral map size, cube face size and field of view (wider than 90° so bilinear taps never
/// leave a face).
const ENV_SIZE: usize = 4096;
const FACE_SIZE: usize = 4096;
const FACE_FOV_DEG: f32 = 94.0;
/// Radiance that 8-bit white stores (the family's `ENV_RANGE`; the cluster's env gain).
const ENV_RANGE: f32 = 16.0;
/// Directions within 44° of the viewer are black, fading in by 45°: every face tilted under 22°
/// mirrors black, the numerals' clear zone.
const VIEWER_CLEAR: (f32, f32) = (44.0, 45.0);
const BLENDER_SEED: u64 = 31_301;
const STUDIO_SAMPLES: u32 = 256;

/// The family's horizon ring (`recipes/liquid_glass.rs`): 0..9° above the screen, radiance 0.9
/// plus lobes towards the key (−135°) and the far strip (45°).
const RING_ELEV_DEG: f32 = 4.0;
/// This dash runs the base at 0.4 (the family 0.9): a fixed lens's rim mirrors it all round, so
/// at 0.9 the gear lens's rim was a static band over the 0.2 cap (direction check, V11). The v2 redesign
/// (2026-12-08) runs no base and a band 0..4° above the screen: a face tilted 43° to 45° (the
/// gear prism's facets, the loupe dome's shoulder) mirrored the band as a flat grey body at
/// luminance 0.37, where the coordinator asked for true black bodies (option 1 (b)); the key and
/// far lobes still light the rims at grazing.
const RING_BASE: f32 = 0.0;
const RING_KEY: [f32; 3] = [5.0, 5.0, 5.0];
const RING_FAR: [f32; 3] = [1.98, 2.2, 2.46];
const RING_KEY_AZ_DEG: f32 = -135.0;
const RING_FAR_AZ_DEG: f32 = 45.0;
const RING_POWER: f32 = 6.0;

/// The jeweller's ring lamp: `LAMP_SEGMENTS` panels round the view axis at `LAMP_ELEV_DEG` above
/// the screen, `LAMP_WIDTH_DEG` wide, warm white. A face tilted θ mirrors the direction 90° − 2θ
/// above the screen, so the lamp draws a closed circle where a lens tilts 38°: on a hemisphere of
/// radius R at 0.62 R, outside the 22° clear zone (0.375 R) that holds the numerals and the
/// loupe's index.
const LAMP_ELEV_DEG: f32 = 14.0;
const LAMP_WIDTH_DEG: f32 = 1.5;
const LAMP_SEGMENTS: usize = 48;
const LAMP_RADIANCE: [f32; 3] = [1.3, 1.2, 1.05];
/// The lamp is brightest towards the key strip (`RING_KEY_AZ_DEG`) and falls as
/// `cos^LAMP_POWER` of the azimuth from it to `LAMP_FLOOR` of the peak: a lit arc on the key's
/// side, which moves with the studio as lateral G swings it, not an even closed circle that
/// reads as a painted second rim (closing review: category orchestrator; direction check: TA).
const LAMP_POWER: f32 = 2.0;
const LAMP_FLOOR: f32 = 0.08;
/// Each lamp panel is this much wider than its share of the circle: the overlap is wider than the
/// soft fade at the panel ends, so the ring shows no dark notch between panels.
const LAMP_OVERLAP: f32 = 1.15;

/// One emissive panel in the kit's environment frame (x right, y down, z at the viewer), in the
/// parameter shape `STUDIO` takes.
#[derive(Debug, Clone, Copy)]
struct Panel {
    c: [f32; 3],
    tx: [f32; 3],
    ty: [f32; 3],
    half: [f32; 2],
    radiance: [f32; 3],
    soft: f32,
}

/// The family's two strips, as the pilot's studio and the kit's analytic studio place them.
const KEY: Panel = Panel {
    c: [-0.5417, -0.5417, 0.6428],
    tx: [FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0],
    ty: [0.4545, 0.4545, 0.7660],
    half: [0.75, 0.08],
    radiance: [8.0, 8.0, 8.0],
    soft: 0.02,
};
const STRIP: Panel = Panel {
    c: [0.6409, 0.6409, 0.4226],
    tx: [-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0],
    ty: [-0.2988, -0.2988, 0.9063],
    half: [1.30, 0.06],
    radiance: [4.2, 4.7, 5.2],
    soft: 0.02,
};

/// The ring lamp's panels: segment `i` centred at azimuth `2π i / n` (clockwise on the screen
/// from 3 o'clock), each just wider than its share of the circle so neighbours overlap.
fn lamp_panels() -> Vec<Panel> {
    let e = LAMP_ELEV_DEG.to_radians();
    let (se, ce) = e.sin_cos();
    let half_w = ce * (PI / LAMP_SEGMENTS as f32).tan() * LAMP_OVERLAP;
    let half_h = (LAMP_WIDTH_DEG.to_radians() * 0.5).tan();
    (0..LAMP_SEGMENTS)
        .map(|i| {
            let a = 2.0 * PI * i as f32 / LAMP_SEGMENTS as f32;
            let (sa, ca) = a.sin_cos();
            let toward_key = (a - RING_KEY_AZ_DEG.to_radians()).cos().max(0.0).powf(LAMP_POWER);
            let level = LAMP_FLOOR + (1.0 - LAMP_FLOOR) * toward_key;
            Panel {
                c: [ce * ca, ce * sa, se],
                tx: [-sa, ca, 0.0],
                ty: [-se * ca, -se * sa, ce],
                half: [half_w, half_h],
                radiance: LAMP_RADIANCE.map(|v| v * level),
                soft: 0.15 * half_h,
            }
        })
        .collect()
}

/// The plate's ceiling fade, as shares of its height (y 0 at the top, the horizon at 0.5): black
/// above `CEILING_DARK`, the plate as made below `CEILING_CLEAR`, a smoothstep between. SDXL
/// lights the ceiling with fluorescent panels against the prompt's "dark unlit ceiling" and its
/// negative (the panel's KPR8, 2026-12-09); the studio's own strips are the only lights above. The
/// panels hang down to 0.38 of the height, so the fade starts there (0.30 left them at half
/// their light, 1:1 vetting 2026-12-15).
const CEILING_DARK: f32 = 0.38;
const CEILING_CLEAR: f32 = 0.46;
/// The same fade under the floor: SDXL's floor carries bright white patches straight below
/// (the plate's bottom band); the plate as made down to `FLOOR_CLEAR`, black from `FLOOR_DARK`. Its
/// white wedge lies at 0.92 to 0.96, so it is black from 0.92.
const FLOOR_CLEAR: f32 = 0.84;
const FLOOR_DARK: f32 = 0.92;

/// The light the plate keeps at height share `v` (0 at the top): 0 on the ceiling and under
/// the floor, 1 between `CEILING_CLEAR` and `FLOOR_CLEAR`.
fn ceiling_keep(v: f32) -> f32 {
    img::smoothstep(CEILING_DARK, CEILING_CLEAR, v) * (1.0 - img::smoothstep(FLOOR_CLEAR, FLOOR_DARK, v))
}

/// Fades the softened plate's ceiling to black (`ceiling_keep`, in linear light) into
/// `<stem>_dark.png` next to it.
fn darken_ceiling(soft: &Path) -> Result<PathBuf> {
    let out = soft.with_file_name(format!(
        "{}_dark.png",
        soft.file_stem()
            .map_or_else(|| "plate".into(), |s| s.to_string_lossy().into_owned())
    ));
    let mut plate = img::load(soft)?.to_channels(3);
    let h = plate.h.max(1) as f32;
    for y in 0..plate.h {
        let keep = ceiling_keep((y as f32 + 0.5) / h);
        for x in 0..plate.w {
            for ch in 0..3 {
                let v = img::srgb_decode(plate.get(x, y, ch)) * keep;
                plate.set(x, y, ch, img::srgb_encode(v));
            }
        }
    }
    img::save_png(&plate, &out, false, true)?;
    Ok(out)
}

/// Builds the panorama, the Blender studio and the environment map, copies the masters to
/// Drive and writes the dash's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("vernier_loupe")?;
    let masters = masters_dir();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the optics bench panorama.
    let plate = studio::panorama(
        ctx,
        &scratch,
        &Panorama {
            prompt: PLATE_PROMPT,
            negative: PLATE_NEGATIVE,
            seed: PLATE_SEED,
            size: PLATE_SIZE,
            name: "vernier_loupe_plate",
        },
    )?;
    copy_master(
        masters.as_deref(),
        &plate,
        "optics_bench_plate_master.png",
        &mut master_rows,
    );
    let soft = darken_ceiling(&studio::soften(&plate, &scratch, PLATE_SOFTEN_PX)?)?;

    // 2. Blender: the loupe studio as six cube faces (the family's bpy, this dash's lights).
    let panel_json = |name: String, p: &Panel| {
        json!({"name": name, "c": p.c, "tx": p.tx, "ty": p.ty, "half": p.half,
               "radiance": p.radiance, "soft": p.soft, "grid": false})
    };
    let mut panels = vec![panel_json("key".into(), &KEY), panel_json("strip".into(), &STRIP)];
    for (i, p) in lamp_panels().iter().enumerate() {
        panels.push(panel_json(format!("lamp{i:02}"), p));
    }
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "size": FACE_SIZE,
        "fov": FACE_FOV_DEG,
        "samples": STUDIO_SAMPLES,
        "plate": soft.to_string_lossy(),
        "plate_radiance": PLATE_RADIANCE,
        "panels": panels,
        "ring": json!({
            "elev_deg": RING_ELEV_DEG, "base": RING_BASE, "key": RING_KEY, "far": RING_FAR,
            "key_az": RING_KEY_AZ_DEG, "far_az": RING_FAR_AZ_DEG, "power": RING_POWER,
        }),
        "faces": FACES.iter().map(|(n, f, u)| json!([n, f, u])).collect::<Vec<_>>(),
    });
    let plate_bytes = crate::ctx::read(&soft)?;
    let fp = fingerprint(&[STUDIO.as_bytes(), params.to_string().as_bytes(), &plate_bytes]);
    let fp_path = scratch.join("studio.fp");
    let faces_exist = FACES
        .iter()
        .all(|(n, _, _)| scratch.join(format!("studio_{n}.exr")).is_file());
    if faces_exist && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender loupe studio (fresh)");
    } else {
        println!("  blender loupe studio ({FACE_SIZE} px x 6 faces, ring lamp of {LAMP_SEGMENTS})");
        blender::run(&ctx.paths, "vernier_loupe_studio", STUDIO, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    // 3. The octahedral environment map and its 16-bit master (the same picture).
    let env_out = ctx.abs(&format!("{DIR}/loupe_studio_env.png"));
    let env_master = scratch.join("loupe_studio_env_master.png");
    let env_fp = fingerprint(&[
        fp.as_bytes(),
        format!("env v1 {ENV_SIZE} {ENV_RANGE} {VIEWER_CLEAR:?} {FACE_FOV_DEG}").as_bytes(),
    ]);
    let env_fp_path = scratch.join("loupe_studio_env.fp");
    let env_fresh =
        env_out.is_file() && env_master.is_file() && std::fs::read_to_string(&env_fp_path).is_ok_and(|s| s == env_fp);
    let mut faces = Vec::with_capacity(FACES.len());
    for (name, _, _) in FACES {
        let file = format!("studio_{name}.exr");
        let path = scratch.join(&file);
        if !env_fresh {
            faces.push(img::load_exr(&path)?.to_channels(3));
        }
        copy_master(masters.as_deref(), &path, &format!("loupe_{file}"), &mut master_rows);
    }
    if env_fresh {
        println!("  = environment map (fresh)");
    } else {
        println!("  environment map ({ENV_SIZE} px octahedral)");
        let env = studio::environment(&faces, FACE_FOV_DEG, ENV_SIZE, ENV_RANGE, VIEWER_CLEAR);
        img::save_png(&studio::encode_env(&env), &env_out, false, true)?;
        img::save_png(&env, &env_master, true, false)?;
        img::write_file(&env_fp_path, env_fp.as_bytes())?;
    }
    copy_master(
        masters.as_deref(),
        &env_master,
        "loupe_studio_env_master.png",
        &mut master_rows,
    );
    let (seam_denoise, seam_mask) = (studio::SEAM_DENOISE, studio::SEAM_MASK);
    let env_kb = std::fs::metadata(&env_out).map_or(0, |m| m.len() / 1024);

    // The dash's own ledger.
    let mut md = String::from(
        "# VernierLoupe assets\n\nBuilt on the local card by `cargo run --release -p asset-forge -- build --set vernier_loupe` (Runpod closed on 2026-12-08) (recipe `tools/asset-forge/src/recipes/vernier_loupe.rs`, studio helpers `tools/asset-forge/src/hero/studio.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. Without it the cluster uses the kit's analytic studio plus `OpticalGlass::ring` for the ring lamp.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `loupe_studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance {ENV_RANGE} | {ENV_SIZE}x{ENV_SIZE} | {env_kb} KB | blender:vernier_loupe (the family bpy `liquid_glass::STUDIO`, Cycles, 6 faces {FACE_SIZE} px, fov {FACE_FOV_DEG}°, {STUDIO_SAMPLES} samples, seed={BLENDER_SEED}): key strip 74x9° radiance 8, far strip 105x7° radiance 4.7, horizon ring 0..{RING_ELEV_DEG}°, jeweller's ring lamp of {LAMP_SEGMENTS} panels at {LAMP_ELEV_DEG}° elevation, {LAMP_WIDTH_DEG}° wide, peak radiance {LAMP_RADIANCE:?} towards the key ({RING_KEY_AZ_DEG}°), falling as cos^{LAMP_POWER} of the azimuth from it to {LAMP_FLOOR} of the peak (a lit arc, not a drawn circle); cyclorama with the ComfyUI optics bench panorama (comfyui:vernier_loupe_plate, SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, seam repainted at denoise {seam_denoise} over {seam_mask} of the width each side, 4x-UltraSharp, {}x{}, seed={PLATE_SEED}, prompt \"{PLATE_PROMPT}\", softened {PLATE_SOFTEN_PX} px, its ceiling faded to black from {CEILING_CLEAR} to {CEILING_DARK} of the height and its floor from {FLOOR_CLEAR} to {FLOOR_DARK}) at radiance {PLATE_RADIANCE}; resampled to octahedral, black within {}° of the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the loupe, the gear lens, the pods and the G-lens reflect (`OpticalGlass` environment, gain {ENV_RANGE}): the family's two strips and this dash's ring-lamp arc inside every round rim, brightest towards the key |",
        PLATE_SIZE.0, PLATE_SIZE.1, VIEWER_CLEAR.0
    );
    let _ = write!(md, "{VETTING}");
    md.push_str("\n## 4K masters (the FH6 drive `FH6\\dashes\\vernier_loupe\\masters\\`, or the Google Drive folder `FH6 WheelDash v2 - 4K Masters/vernier_loupe/` without it)\n\n| File | What it is |\n|---|---|\n");
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (1 file + ASSETS.md)");
    Ok(())
}

/// The masters folder for this dash, when the Drive folder is mounted.
fn masters_dir() -> Option<PathBuf> {
    // The shared store: the FH6 drive's `dashes\vernier_loupe\masters` first, else the Drive
    // folder (`crate::lane::masters_dir`).
    let dir = match crate::lane::masters_dir(MASTERS_SUB) {
        Ok(dir) => dir,
        Err(e) => {
            println!("  {e}; masters stay in the forge scratch");
            return None;
        }
    };
    match std::fs::create_dir_all(&dir) {
        Ok(()) => Some(dir),
        Err(e) => {
            eprintln!("  masters folder {} not created: {e}", dir.display());
            None
        }
    }
}

/// Copies a master to Drive (when mounted) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>) {
    let what = if name.starts_with("optics_bench_plate") {
        "the ComfyUI optics bench panorama on the Blender cyclorama (sRGB, 4096 x 2048)"
    } else if name == "loupe_studio_env_master.png" {
        "`loupe_studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture"
    } else {
        "one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance"
    };
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: Drive folder not mounted)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_keeps_the_room_and_drops_the_ceiling_and_the_floor_patches() {
        assert_eq!(ceiling_keep(0.0), 0.0);
        assert_eq!(ceiling_keep(CEILING_DARK), 0.0);
        assert_eq!(ceiling_keep(0.5), 1.0);
        assert_eq!(ceiling_keep(FLOOR_CLEAR), 1.0);
        assert_eq!(ceiling_keep(1.0), 0.0);
        let mut last = 0.0;
        for i in 0..=50 {
            let k = ceiling_keep(CEILING_DARK + (0.5 - CEILING_DARK) * i as f32 / 50.0);
            assert!(k >= last && (0.0..=1.0).contains(&k), "{k}");
            last = k;
        }
    }

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    #[test]
    fn lamp_panels_are_orthonormal_frames_on_the_ring() {
        let e = LAMP_ELEV_DEG.to_radians();
        for p in lamp_panels() {
            for v in [p.c, p.tx, p.ty] {
                assert!((dot(v, v) - 1.0).abs() < 1e-5);
            }
            assert!(dot(p.c, p.tx).abs() < 1e-5 && dot(p.c, p.ty).abs() < 1e-5 && dot(p.tx, p.ty).abs() < 1e-5);
            // Every centre sits at the lamp's elevation above the screen.
            assert!((p.c[2] - e.sin()).abs() < 1e-5);
        }
    }

    #[test]
    fn the_lamp_lights_faces_outside_the_numerals_clear_zone() {
        // A face tilted θ mirrors 90° − 2θ above the screen: the lamp's band of faces must lie
        // beyond the 22° clear zone and the lamp itself outside the cleared cone round the viewer.
        let lowest = LAMP_ELEV_DEG + LAMP_WIDTH_DEG * 0.5;
        let tilt = (90.0 - lowest) * 0.5;
        assert!(tilt > 22.0, "lamp lights faces tilted {tilt}°");
        assert!(90.0 - lowest > VIEWER_CLEAR.1);
    }

    #[test]
    fn neighbouring_lamp_panels_overlap() {
        let panels = lamp_panels();
        let (a, b) = (panels[0], panels[1]);
        // Chord between neighbouring centres against the two half widths.
        let d = [b.c[0] - a.c[0], b.c[1] - a.c[1], b.c[2] - a.c[2]];
        assert!(dot(d, d).sqrt() < a.half[0] + b.half[0]);
    }
}
