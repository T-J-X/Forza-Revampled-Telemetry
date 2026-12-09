//! KineticLiquidMetal's bespoke assets (`assets/clusters/kinetic_liquid_metal/`, ledger
//! `assets/clusters/kinetic_liquid_metal/ASSETS.md`). The drop, its oil film and the shift beads
//! are maths in the kit and the cluster (`docs/specs/optics.md`, the cluster's `physics.rs`);
//! the assets are the machined hardware the liquid lies in.
//!
//! Order (ComfyUI first, Blender last):
//! - **Track grain (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of a
//!   bead-blasted black anodised surface, made neutral (luminance only, a fixed mean and spread)
//!   before Blender reads it. It is the colour and relief of the track's top face, so the track
//!   reads as matte blasted metal under the studio and not as a flat black band.
//! - **Track and collar (Blender, Cycles):** the machined 240° track the tach thread runs on,
//!   open at the bottom (an extruded arc with a bevelled edge that catches the studio), and the
//!   collar the glass boss under the gear is set in (a lathe-turned ring with a diamond-cut
//!   chamfer). One sprite over the drop's zone, rendered orthographic at [`MASTER_SCALE`] px per
//!   4K px at the hero rig's rest key, then box-filtered to 1 px per 4K px.
//!
//! `cargo run --release -p asset-forge -- --masters kinetic_liquid_metal build --set kinetic_liquid_metal`
//! (hold the GPU lock of the lane you run on). The SDXL texture and the Blender scene are cached
//! by fingerprint, so a rebuild with nothing changed uses no GPU. With `--masters` the Blender
//! outputs and the 4096 px texture are copied to the Drive masters folder; this recipe also
//! writes a `*_preview.png` beside them for the tracker. The cluster draws a procedural track
//! when the file is missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Outline, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/kinetic_liquid_metal";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "kinetic_liquid_metal";

/// Render scale (image px per 4K px). The runtime file is the same picture box-filtered to 1 px
/// per 4K px, so nothing is scaled up when the cluster draws it.
const MASTER_SCALE: f32 = 4.0;
/// Cycles samples.
const SAMPLES: u32 = 384;

/// Radius of the track's centre line (local 4K px round the drop's centre): the cluster's
/// `TRACK_R`, which its tests pin.
pub const TRACK_R: f32 = 232.0;
/// Full width of the track's top face (the thread is 15 px wide and runs on it).
pub const TRACK_W: f32 = 28.0;
/// Where the track starts (degrees clockwise from 3 o'clock) and how far it sweeps: the
/// cluster's `TRACK_START_DEG` and `TRACK_SWEEP_DEG`.
pub const TRACK_START: f32 = 150.0;
/// See [`TRACK_START`].
pub const TRACK_SWEEP: f32 = 240.0;
/// Height of the track above the plane and the width of its bevel (px).
const TRACK_H: f32 = 6.0;
/// See [`TRACK_H`].
const TRACK_BEVEL: f32 = 2.0;
/// Inner and outer radius of the boss collar: the cluster's `BOSS_R` and `COLLAR_R`.
pub const COLLAR_IN: f32 = 84.0;
/// See [`COLLAR_IN`].
pub const COLLAR_OUT: f32 = 100.0;
/// Heights of the collar (px above the plane): its inner wall's top, its land, and its foot.
const COLLAR_TOP: f32 = 7.0;
/// See [`COLLAR_TOP`].
const COLLAR_LAND: f32 = 4.0;
/// See [`COLLAR_TOP`].
const COLLAR_FOOT: f32 = -3.0;
/// Fillet on the machined edges (px): catches a thin highlight.
const FILLET: f32 = 0.6;
/// Size of the sprite (square, local px): the track's outer edge with a margin for its bevel.
pub const SPRITE: f32 = 2.0 * (TRACK_R + 0.5 * TRACK_W + 6.0);

/// The blasted track face. Raw material only (DESIGN_BAR §5.1): no instrument words, so SDXL
/// draws no numerals into the grain. The name and seed are the cached grain of the first build.
const TRACK_GRAIN: Recipe = Recipe {
    name: "kinetic_liquid_metal_cap_grain",
    prompt: "extreme macro photograph of bead blasted black anodised aluminium, a fine uniform \
             satin matte grain of tiny glass bead impacts, a completely flat metal surface filling \
             the whole frame, top-down, even soft diffuse light, seamless tileable texture, \
             physically based material scan",
    negative: "machined grooves, brushed lines, scratches, dents, dust, fingerprints, rust, paint, \
               carbon weave, fabric, leather, screws, holes, text, chrome, mirror reflections, \
               coloured tint",
    seed: 70_727,
};
/// Size of the grain texture (master and the one Blender reads).
const GRAIN_SIZE: usize = 4096;
/// One repeat of the grain on the track (local px): coarse enough that the blasting shows as a
/// satin speckle at 1:1 on the 4K frame.
const GRAIN_TILE: f32 = 96.0;
/// One standard deviation of the neutral grain round its mid-grey mean (sRGB-encoded units).
const GRAIN_SPREAD: f32 = 0.07;
/// Colour the neutral grain multiplies (linear): black anodising, a touch blue as the dye is.
const FACE_TINT: [f32; 3] = [0.018, 0.019, 0.022];
/// Relief of the grain (px): the bump distance the leather builder scales.
const GRAIN_RELIEF: f32 = 0.5;

/// Builds the grain and the track sprite, writes the runtime file and the cluster's ledger, and
/// writes the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("kinetic_liquid_metal")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 0. The studio the metal mirrors: the shared liquid-metal studio plus a front fill. The
    //    drop is a flat-topped puddle seen from straight above, so its top mirrors the direction
    //    of the viewer, which the shared studio keeps black (for clear glass over black). A soft
    //    box behind the camera, as in a product shot of chrome, lights that top, so the oil
    //    film's rings show over a lit mirror (the board's bright silver drop).
    let env_master = scratch.join("studio_env_master.png");
    let master = front_fill_env(ENV_MASTER);
    img::save_png(&master, &env_master, true, false)?;
    let runtime = crate::prebuild::liquid::encode_srgb(&master.resize(ENV_RUNTIME, ENV_RUNTIME, false));
    let env_bytes = img::save_png(&runtime, &out_dir.join("studio_env.png"), false, true)?;
    rows.push(format!(
        "| `studio_env.png` | environment, octahedral (z at the viewer in the centre, the kit's `oct_uv`); sRGB 8-bit; white = radiance {range} | {ENV_RUNTIME}x{ENV_RUNTIME} | {kb} KB | computed: kinetic_liquid_metal::front_fill_env = prebuild::liquid::studio plus a front fill: a soft disc {FILL_DEG}° across centred {FILL_TILT}° above the viewer, radiance {FILL_RADIANCE} (brighter at its top), 2x2 supersampled | MIT (asset-forge) | what the drop and the thread mirror: the shared studio's lights at the rim, the front fill on the flat top. Master `studio_env_master.png` (16-bit linear, {ENV_MASTER}²) |",
        range = crate::prebuild::liquid::ENV_RANGE,
        kb = env_bytes / 1024,
    ));
    masters.push((
        env_master,
        "studio with the front fill, 16-bit linear octahedral".into(),
    ));

    // 1. ComfyUI: the blasted grain, made neutral so the face's darkness comes from the
    //    material's tint and not from how dark SDXL drew the metal.
    let sdxl = texture::make_texture(&ctx.paths, &TRACK_GRAIN, GRAIN_SIZE, &scratch.join("textures"))?;
    let grain = neutral_grain(&sdxl, &scratch.join("textures"))?;
    masters.push((sdxl.clone(), "track grain (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        grain.clone(),
        "track grain made neutral (luminance only, mid-grey mean, fixed spread): the file Blender reads".into(),
    ));
    rows.push(format!(
        "| (no runtime file: rendered into `track.png`) | seamless blasted-metal texture | {s}x{s} | master | comfyui:kinetic_liquid_metal::TRACK_GRAIN (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the colour and relief of the track's top face (one repeat per {GRAIN_TILE} px). Master `{file}` |",
        s = GRAIN_SIZE,
        seed = TRACK_GRAIN.seed,
        prompt = squash(TRACK_GRAIN.prompt),
        file = file_name(&grain),
    ));

    // 2. Blender: the track and the collar at the rest key.
    let scene = track_scene(&grain);
    let out = scene.render(&ctx.paths, &scratch.join("track"))?;
    let (w, h) = scene.frame.resolution();
    let k = MASTER_SCALE.round().max(1.0) as u32;
    if let Some(beauty) = out.beauty.first() {
        let name = "track.png";
        let bytes = runtime_png(beauty, &out_dir.join(name))?;
        rows.push(format!(
            "| `{name}` | machined 240° track (blasted black anodised top, bevelled edges) and the boss collar (diamond-cut chamfer, black land), seen from the front (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (kinetic_liquid_metal::track_scene, track r {TRACK_R} w {TRACK_W} from {TRACK_START}° over {TRACK_SWEEP}°, collar r {COLLAR_IN}..{COLLAR_OUT}, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; hero rig at its rest key) | MIT (asset-forge) | the track under the tach thread and the collar round the glass boss, drawn centred on the drop's centre and dimmed to the static-luminance cap. Master `track/{master}` |",
            rw = w / k,
            rh = h / k,
            kb = bytes / 1024,
            master = file_name(beauty),
        ));
        masters.push((beauty.clone(), "track and collar, rest key".into()));
    }
    for (p, what) in [
        (&out.normal, "track and collar, tangent-space normal (16-bit)"),
        (&out.height, "track and collar, height (16-bit)"),
        (&out.ao, "track and collar, ambient occlusion (16-bit)"),
    ] {
        if let Some(p) = p {
            masters.push((p.clone(), what.into()));
        }
    }

    // 3. Previews beside the masters (the masters themselves are copied by `--masters`).
    let previews = write_previews(&masters, &scratch.join("previews"))?;

    // 4. The cluster's own ledger.
    let mut md = String::from(
        "# KineticLiquidMetal assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters kinetic_liquid_metal build --set kinetic_liquid_metal` (recipe `tools/asset-forge/src/recipes/kinetic_liquid_metal.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural track when the file is missing. It also reads two files of the shared pre-built kit, `prebuild/computed/liquid_metal_studio_env.png` (what the metal mirrors) and `prebuild/computed/oil_on_mercury_film.png` (the oil film's colour), listed in `prebuild/manifest.json`.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/kinetic_liquid_metal/`)\n\nCopied by `--masters kinetic_liquid_metal`: the Blender outputs into `hero_kinetic_liquid_metal_track/`, the ComfyUI master into `comfyui/`, and a `*_preview.png` beside each for the tracker.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime file + ASSETS.md)", rows.len() - 1);
    Ok(())
}

/// The studio map's master and runtime sizes (px a side).
const ENV_MASTER: usize = 4096;
/// See [`ENV_MASTER`].
const ENV_RUNTIME: usize = 2048;
/// The front fill: its angular diameter (degrees), how far above the viewer its centre sits
/// (toward the top of the screen) and its radiance (in the studio's units, where the key strip
/// is 10): dim enough that the lit top stays under the gear in the glance order.
const FILL_DEG: f32 = 56.0;
/// See [`FILL_DEG`].
const FILL_TILT: f32 = 8.0;
/// See [`FILL_DEG`].
const FILL_RADIANCE: f32 = 0.9;

/// The radiance of the dash's studio along the unit direction `d` (the kit frame: z at the
/// viewer, y down the screen): the shared liquid-metal studio plus the front fill.
fn front_fill(d: [f32; 3]) -> [f32; 3] {
    let mut c = crate::prebuild::liquid::studio(d);
    let (s, k) = FILL_TILT.to_radians().sin_cos();
    let centre = [0.0, -s, k];
    let cosang = (d[0] * centre[0] + d[1] * centre[1] + d[2] * centre[2]).clamp(-1.0, 1.0);
    let ang = cosang.acos().to_degrees();
    let half = 0.5 * FILL_DEG;
    // A soft edge over its last 8°, and a little brighter toward the top of the screen.
    let edge = ((half - ang) / 8.0).clamp(0.0, 1.0);
    let edge = edge * edge * (3.0 - 2.0 * edge);
    let top = (0.85 - 0.3 * d[1]).clamp(0.6, 1.1);
    let w = edge * top * FILL_RADIANCE;
    for (ci, tint) in c.iter_mut().zip([0.97, 0.99, 1.0]) {
        *ci += w * tint;
    }
    c
}

/// The dash's studio as an `n` × `n` octahedral map: linear radiance ÷ the shared range,
/// clamped to 0..1, 2x2 supersampled.
fn front_fill_env(n: usize) -> Img {
    use crate::prebuild::liquid::{oct_dir, ENV_RANGE};
    const SS: [(f32, f32); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
    Img::from_fn(n, n, 3, |x, y| {
        let mut acc = [0.0_f32; 3];
        for (dx, dy) in SS {
            let c = front_fill(oct_dir((x as f32 + dx) / n as f32, (y as f32 + dy) / n as f32));
            for i in 0..3 {
                acc[i] += c[i] * 0.25;
            }
        }
        [
            (acc[0] / ENV_RANGE).clamp(0.0, 1.0),
            (acc[1] / ENV_RANGE).clamp(0.0, 1.0),
            (acc[2] / ENV_RANGE).clamp(0.0, 1.0),
            1.0,
        ]
    })
}

/// The track's outline: a band of [`TRACK_W`] round [`TRACK_R`] from [`TRACK_START`] over
/// [`TRACK_SWEEP`], with round ends, walked counter-clockwise (positive shoelace area in local
/// px, y down, as the hero library's outlines are).
fn track_outline() -> Outline {
    let (ro, ri, rm, hw) = (TRACK_R + 0.5 * TRACK_W, TRACK_R - 0.5 * TRACK_W, TRACK_R, 0.5 * TRACK_W);
    let a0 = TRACK_START.to_radians();
    let a1 = (TRACK_START + TRACK_SWEEP).to_radians();
    let arc_steps = 240;
    let cap_steps = 16;
    let mut points = Vec::with_capacity(2 * (arc_steps + cap_steps + 2));
    let at = |r: f32, a: f32| [r * a.cos(), r * a.sin()];
    for i in 0..=arc_steps {
        points.push(at(ro, a0 + (a1 - a0) * i as f32 / arc_steps as f32));
    }
    // The end cap round the end of the centre line, from the outer edge to the inner edge.
    let e = at(rm, a1);
    for i in 1..cap_steps {
        let t = a1 + std::f32::consts::PI * i as f32 / cap_steps as f32;
        points.push([e[0] + hw * t.cos(), e[1] + hw * t.sin()]);
    }
    for i in 0..=arc_steps {
        points.push(at(ri, a1 - (a1 - a0) * i as f32 / arc_steps as f32));
    }
    let s = at(rm, a0);
    for i in 1..cap_steps {
        let t = a0 + std::f32::consts::PI + std::f32::consts::PI * i as f32 / cap_steps as f32;
        points.push([s[0] + hw * t.cos(), s[1] + hw * t.sin()]);
    }
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// The collar's lathe profile, walked from its inner wall outward: the inner wall up to its top
/// (slot 1, polished), the diamond-cut chamfer down to the land (slot 1), the turned black land
/// (slot 0) and the outer wall (slot 0).
fn collar_profile() -> Profile {
    Profile::new()
        .sharp(COLLAR_IN, COLLAR_FOOT, 1)
        .round(COLLAR_IN, COLLAR_TOP, 1, FILLET)
        .round(COLLAR_IN + (COLLAR_TOP - COLLAR_LAND), COLLAR_LAND, 0, FILLET)
        .round(COLLAR_OUT, COLLAR_LAND, 0, FILLET)
        .sharp(COLLAR_OUT, COLLAR_FOOT, 0)
        .build()
}

/// The track's material: the neutral SDXL grain tinted black anodised.
fn track_mat(grain: &Path) -> Mat {
    mat::leather(FACE_TINT, GRAIN_RELIEF)
        .named("klm_track_face")
        .set("texture", grain.to_string_lossy().to_string())
        .set("tile_px", GRAIN_TILE)
        .set("tint", serde_json::json!(FACE_TINT))
        .set("sheen", 0.0)
        .rough(0.55)
}

/// The track and collar sprite: one square frame of [`SPRITE`] round the drop's centre.
fn track_scene(grain: &Path) -> Scene {
    let mut s = Scene::new(
        "kinetic_liquid_metal_track",
        Frame::square(0.0, 0.0, SPRITE).scaled(MASTER_SCALE),
    );
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: false,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    s.add(Part::extrude(
        "track",
        track_outline(),
        0.0,
        TRACK_H,
        TRACK_BEVEL,
        track_mat(grain),
    ));
    s.add(Part::lathe(
        "collar",
        [0.0, 0.0],
        0.0,
        collar_profile(),
        vec![
            mat::spun(metal::BLACK_CHROME).rough(0.3).named("klm_collar_land"),
            mat::polished(metal::ALUMINIUM).named("klm_collar_chamfer"),
        ],
    ));
    s
}

/// Box-filters a master beauty (straight alpha, sRGB-encoded) to 1 px per 4K px and writes it
/// as an optimised 8-bit sRGB PNG. Colour is averaged in linear light weighted by coverage, so
/// edges keep their colour. Returns the file's size.
fn runtime_png(master: &Path, out: &Path) -> Result<u64> {
    let src = img::load(master)?;
    let k = MASTER_SCALE.round().max(1.0) as usize;
    let (w, h) = (src.w / k, src.h / k);
    let small = Img::from_fn(w, h, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = (x * k + dx, y * k + dy);
                let a = if src.c > 3 { src.get(sx, sy, 3) } else { 1.0 };
                for (ch, v) in acc.iter_mut().enumerate().take(3) {
                    *v += img::srgb_decode(src.get(sx, sy, ch)) * a;
                }
                acc[3] += a;
            }
        }
        let a = acc[3] / (k * k) as f32;
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [
            img::srgb_encode(acc[0] * inv),
            img::srgb_encode(acc[1] * inv),
            img::srgb_encode(acc[2] * inv),
            a,
        ]
    });
    img::save_png(&small, out, false, true)
}

/// A neutral copy of the SDXL grain in `dir`: luminance only, its mean at mid grey and one
/// standard deviation at [`GRAIN_SPREAD`] (clamped at 2.5 deviations). It is named by a
/// fingerprint of the source and of the spread, so the Blender scene re-renders when either
/// changes.
fn neutral_grain(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[&bytes, b"neutral-v1", &GRAIN_SPREAD.to_le_bytes()]);
    let out = dir.join(format!("cap_grain_neutral_{}.png", &fp[..fp.len().min(12)]));
    if out.is_file() {
        return Ok(out);
    }
    let im = img::load(src)?;
    let lum: Vec<f32> = (0..im.w * im.h)
        .map(|i| {
            let (x, y) = (i % im.w, i / im.w);
            if im.c >= 3 {
                img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2))
            } else {
                im.get(x, y, 0)
            }
        })
        .collect();
    let neutral = neutralise(&lum, GRAIN_SPREAD);
    let grey = Img {
        w: im.w,
        h: im.h,
        c: 1,
        data: neutral,
    };
    img::save_png(&grey.to_channels(3), &out, true, false)?;
    Ok(out)
}

/// `values` moved to a mean of 0.5 and a standard deviation of `spread`, clamped at 2.5
/// deviations either side.
fn neutralise(values: &[f32], spread: f32) -> Vec<f32> {
    let n = values.len().max(1) as f32;
    let mean = values.iter().sum::<f32>() / n;
    let var = values.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
    let sd = var.sqrt().max(1e-6);
    values
        .iter()
        .map(|v| 0.5 + ((v - mean) / sd).clamp(-2.5, 2.5) * spread)
        .collect()
}

/// Writes a `<job>_<stem>_preview.png` (at most 1024 px wide, flattened on black) for every
/// master into `dir`, and into the Drive masters folder when it is mounted. Returns how many were
/// written.
fn write_previews(masters: &[(PathBuf, String)], dir: &Path) -> Result<usize> {
    let drive = crate::lane::masters_dir(MASTERS_SUB).ok();
    let mut n = 0;
    for (path, _) in masters {
        let Ok(src) = img::load(path) else {
            continue;
        };
        let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
        let (w, h) = (
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
        );
        let small = src.resize(w, h, false);
        let flat = Img::from_fn(w, h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            [
                small.get(x, y, 0) * a,
                small.get(x, y, 1) * a,
                small.get(x, y, 2) * a,
                1.0,
            ]
        });
        let stem = path
            .file_stem()
            .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
        let job = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| format!("{}_", s.to_string_lossy()));
        let name = format!("{job}{stem}_preview.png");
        img::save_png(&flat, &dir.join(&name), false, true)?;
        if let Some(d) = &drive {
            if let Err(e) = std::fs::copy(dir.join(&name), d.join(&name)) {
                eprintln!("  preview {name} not copied to Drive: {e}");
            }
        }
        n += 1;
    }
    Ok(n)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

/// A prompt on one line, with runs of spaces collapsed.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_track_is_a_240_degree_band_open_at_the_bottom() {
        let o = track_outline();
        assert!(o.area() > 0.0, "counter-clockwise");
        let (x0, y0, x1, y1) = o.bounds();
        let ro = TRACK_R + 0.5 * TRACK_W;
        // The top of the band reaches the outer radius; the gap is at the bottom.
        assert!((y0 + ro).abs() < 1.0, "top {y0}");
        assert!((x0 + ro).abs() < 1.0 && (x1 - ro).abs() < 1.0, "sides {x0}..{x1}");
        let end_y = TRACK_R * TRACK_START.to_radians().sin() + 0.5 * TRACK_W;
        assert!((y1 - end_y).abs() < 1.0, "the band ends at 150° and 30°: bottom {y1}");
        // Area of the band plus its two round ends.
        let band = TRACK_SWEEP.to_radians() * TRACK_R * TRACK_W;
        let ends = std::f32::consts::PI * (0.5 * TRACK_W).powi(2);
        assert!((o.area() - (band + ends)).abs() / (band + ends) < 0.01);
    }

    #[test]
    fn the_sprite_holds_the_track_and_the_collar_at_four_px_per_4k_px() {
        let s = track_scene(Path::new("grain.png"));
        assert!((s.frame.w - SPRITE).abs() < 1e-4 && (s.frame.h - SPRITE).abs() < 1e-4);
        assert_eq!(s.frame.centre(), [0.0, 0.0]);
        let (w, h) = s.frame.resolution();
        assert_eq!((w, h), (2016, 2016), "4 px per 4K px over the 504 px sprite");
        let (r_min, r_max, _, z_max) = collar_profile().extents();
        assert!((r_min - COLLAR_IN).abs() < 1e-4 && (r_max - COLLAR_OUT).abs() < 1e-4);
        assert!(
            z_max <= COLLAR_TOP && z_max > COLLAR_LAND + 1.0,
            "top {z_max}: the fillet rounds the wall's top"
        );
        const { assert!(COLLAR_OUT < TRACK_R - 0.5 * TRACK_W, "the collar sits inside the track") };
    }

    #[test]
    fn the_neutral_grain_has_a_mid_grey_mean_and_the_set_spread() {
        let values: Vec<f32> = (0..4096)
            .map(|i| ((i * 37 % 101) as f32 / 101.0).powf(1.7) * 0.2)
            .collect();
        let out = neutralise(&values, GRAIN_SPREAD);
        let n = out.len() as f32;
        let mean = out.iter().sum::<f32>() / n;
        let sd = (out.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n).sqrt();
        assert!((mean - 0.5).abs() < 0.005, "mean {mean}");
        assert!((sd - GRAIN_SPREAD).abs() < 0.005, "spread {sd}");
        assert!(out.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_grain_prompt_names_only_the_raw_material() {
        let p = TRACK_GRAIN.prompt.to_lowercase();
        for word in ["gauge", "dial", "speedometer", "tachometer", "number", "digit"] {
            assert!(!p.contains(word), "{word} in the prompt");
        }
    }
}
