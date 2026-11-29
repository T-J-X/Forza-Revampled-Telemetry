//! FaradayMandala's bespoke assets (`assets/clusters/faraday_mandala/`, ledger
//! `assets/clusters/faraday_mandala/ASSETS.md`): the dish's hardware, rendered in Blender through
//! the hero library and drawn by the cluster at full strength under everything live (the liquid
//! metal, the lit arc of the lamp band, the lit shift lamps).
//!
//! The liquid metal itself is not an asset: the kit draws it live as standing waves on a
//! conductor (`fh6_kit::OpticalGlass::metal`), lit by its ring light. What is rendered here is
//! the rig round it, as the Penpot board `07 · FaradayMandala` lays it out (local 4K px round the
//! cockpit anchor):
//!
//! - **The lip:** a turned chrome bezel from R 203 (the metal's edge) to R 216, its inner chamfer
//!   polished, its top spun.
//! - **The lamp channel:** a spun gunmetal ring R 217..240 that holds the lamp band.
//! - **The lamp band's diffuser:** a frosted opal ring R 222..238 over the lamps, its frost the
//!   ComfyUI texture below. Unlit it reads as dark frosted glass; the cluster lights its rpm arc
//!   on top of it.
//! - **The shift lamps:** 11 PMMA lamp caps (Ø28, pitch 70) on a line at y −306, each in a
//!   black chrome collar, unlit. The cluster draws the lit ones on top.
//!
//! Order (ComfyUI first, Blender last):
//! - **Frosted opal (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of
//!   sandblasted opal glass, made neutral (luminance only, mid-grey mean, fixed spread) before
//!   Blender reads it as the diffuser's frost (colour and bump).
//! - **Hardware (Blender, Cycles):** one plate at the three key azimuths of [`SWING`], ortho at
//!   [`MASTER_SCALE`] px per 4K px, box-filtered to 1:1: `hardware_0.png` (−135°),
//!   `hardware_1.png` (−160°), `hardware_2.png` (−110°), straight alpha, frame [`FRAME`].
//!
//! `cargo run --release -p asset-forge -- --lane cloud --masters faraday_mandala build --set faraday_mandala`
//! (hold the GPU lock of the lane you run on). The texture and the scene are cached by their
//! fingerprints, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::BezelSpec;
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/faraday_mandala";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "faraday_mandala";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1 px per 4K px.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of the plate (the skill's figure for a 4K beauty).
const SAMPLES: u32 = 384;

/// The plate's frame (local 4K px round the cockpit anchor, y down): `x0, y0, x1, y1`, as the
/// runtime's `HARDWARE_FRAME` in `crates/fh6-clusters/src/clusters/faraday_mandala/mod.rs`. It
/// holds the lamp row (x ±364, y −320..−292) and the dish to R 240.
pub const FRAME: [f32; 4] = [-380.0, -330.0, 380.0, 250.0];

/// The metal's radius, where the lip begins, and the lip's width.
pub const METAL_R: f32 = 203.0;
const LIP_W: f32 = 13.0;
/// The lamp channel's inner and outer radius and height above the dial plane.
const CHANNEL: (f32, f32, f32) = (217.0, 240.0, 2.0);
/// The diffuser's inner and outer radius (the lit band) and height.
pub const BAND: (f32, f32) = (222.0, 238.0);
const BAND_H: f32 = 3.2;
/// The shift lamps: count, pitch, the row's y and the cap's radius, height and collar.
pub const LAMPS: usize = 11;
pub const LAMP_PITCH: f32 = 70.0;
pub const LAMP_Y: f32 = -306.0;
pub const LAMP_R: f32 = 14.0;
const LAMP_H: f32 = 4.5;
const LAMP_COLLAR: f32 = 1.6;

/// Linear colours: the diffuser's tint over the neutral frost (a dark frosted opal, so the static
/// ring stays far below the static cap), and the unlit lamp caps' warm PMMA.
const OPAL_TINT: [f32; 3] = [0.055, 0.052, 0.048];
const LAMP_CAP: [f32; 3] = [0.09, 0.075, 0.055];
/// One repeat of the frost on the diffuser (local px) and its grain for the bump.
const OPAL_TILE: f32 = 220.0;
const OPAL_GRAIN: f32 = 0.8;
/// The rig's power over the plate: the static hardware stays dark under the live light.
const PLATE_LIGHT: f32 = 0.45;
/// The brightness limit the build checks the runtime files against: the 95th percentile of
/// relative luminance over the covered pixels (static parts stay under the 20% burn-in cap).
const LIMIT_P95: f32 = 0.2;

/// The ComfyUI macro. The prompt names only the raw material.
const OPAL_FROST: Recipe = Recipe {
    name: "faraday_mandala_opal_frost",
    prompt: "extreme macro photograph of sandblasted opal glass, fine uniform frosted diffusing grain, \
             milky translucent white glass surface filling the whole frame, top-down, even soft \
             diffuse light, seamless tileable texture, physically based material scan, neutral grey",
    negative: "scratches, cracks, bubbles, edges, corners, reflections, specular highlights, colour \
               tint, dust, fingerprints, fabric, leather pores, metal, wood, stone, gradient",
    seed: 73_211,
};
/// Size of the macro (master and the one Blender reads).
const TEXTURE_SIZE: usize = 4096;
/// One standard deviation of the neutral macro round its mid-grey mean (sRGB-encoded units).
const TEXTURE_SPREAD: f32 = 0.08;
/// Version of the normalisation; part of the neutral file's name.
const TEXTURE_NORMALISE: &[u8] = b"faraday_mandala neutral opal frost v1 (global spread)";

/// Builds the frost and the hardware plate, writes the runtime files, the dash's ledger and the
/// previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("faraday_mandala")?;
    let tex_dir = scratch.join("textures");
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the frost, made neutral so the diffuser's brightness comes from its tint.
    let sdxl = texture::make_texture(&ctx.paths, &OPAL_FROST, TEXTURE_SIZE, &tex_dir)?;
    let neutral = neutral_texture(&sdxl, &tex_dir)?;
    masters.push((sdxl.clone(), "opal frost macro (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        neutral.clone(),
        "opal frost made neutral: the file Blender reads".into(),
    ));
    if let Some(m) = &ctx.paths.masters {
        for (path, _) in &masters {
            copy_master(m, "comfyui", path)?;
        }
    }
    rows.push(format!(
        "| (no runtime file: rendered into the hardware plate) | seamless frosted opal glass | {s}x{s} | master | comfyui:faraday_mandala::OPAL_FROST (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\", then neutral (luminance, mean 0.5, deviation {TEXTURE_SPREAD}) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the lamp band diffuser's frost: its colour variation and bump (one repeat per {OPAL_TILE} px). Master `{file}` |",
        s = TEXTURE_SIZE,
        seed = OPAL_FROST.seed,
        prompt = squash(OPAL_FROST.prompt),
        file = file_name(&neutral),
    ));

    // 2. Blender: the hardware at the three key azimuths.
    let scene = hardware_scene(&neutral);
    let beauty = render(&scene, &ctx.paths, &scratch.join("hardware"))?;
    if beauty.len() != SWING.len() {
        return Err(tool_err(
            "faraday_mandala",
            format!("{} hardware renders, expected {}", beauty.len(), SWING.len()),
        ));
    }
    let (w, h) = scene.frame.resolution();
    let k = MASTER_SCALE.round().max(1.0) as u32;
    for (i, master) in beauty.iter().enumerate() {
        let name = format!("hardware_{i}.png");
        let small = box_filter(&img::load(master)?, k as usize);
        let p95 = brightness_p95(&small);
        if p95 > LIMIT_P95 {
            return Err(tool_err(
                "faraday_mandala",
                format!("{name}: luminance p95 {p95:.3} over the static limit {LIMIT_P95}; lower PLATE_LIGHT"),
            ));
        }
        let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
        let az = key_azimuth(&scene, i);
        rows.push(format!(
            "| `{name}` | the dish hardware: chrome lip R {METAL_R}..{lip}, spun gunmetal lamp channel, frosted opal diffuser R {b0}..{b1}, 11 unlit PMMA lamp caps in black chrome collars; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (faraday_mandala::hardware_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {fx0}..{fx1}, y {fy0}..{fy1}, box-filtered to 1:1; hero rig without its studio HDRI at {PLATE_LIGHT} power) seed=0; luminance p95 {p95:.3} | MIT (asset-forge) | drawn at full strength under the live metal, the lit band and the lit lamps; the cluster cross-fades the azimuths with the virtual light. Master `hardware/{master}` |",
            lip = METAL_R + LIP_W,
            b0 = BAND.0,
            b1 = BAND.1,
            rw = w / k,
            rh = h / k,
            kb = bytes / 1024,
            fx0 = FRAME[0],
            fx1 = FRAME[2],
            fy0 = FRAME[1],
            fy1 = FRAME[3],
            master = file_name(master),
        ));
        masters.push((master.clone(), format!("hardware, key {az}°")));
    }

    // 3. Previews beside the masters, and the ledger.
    let previews = write_previews(ctx.paths.masters.as_deref(), &masters, &scratch.join("previews"))?;
    let mut md = String::from(
        "# FaradayMandala assets\n\nWritten by `tools/asset-forge/src/recipes/faraday_mandala.rs` (`asset-forge build --set faraday_mandala`); do not edit by hand. The 4K masters are in the Drive folder `FH6 WheelDash v2 - 4K Masters/faraday_mandala/` (`comfyui/` and `hardware/`). The pre-built kit (studio environment, mercury and chrome matcaps, Fresnel tables) is in `prebuild/`, with its own manifest.\n\n| File | What | Size | Bytes | Recipe and seed | Licence | Use and master |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = out_dir.join("ASSETS.md");
    std::fs::write(&ledger, md).map_err(|e| io_err(&ledger, e))?;
    println!("  faraday_mandala: {} rows, {previews} previews", rows.len());
    Ok(())
}

/// The centre of shift lamp `i` (0 = leftmost), local 4K px.
#[must_use]
pub fn lamp_centre(i: usize) -> [f32; 2] {
    let half = (LAMPS as f32 - 1.0) * 0.5;
    [(i as f32 - half) * LAMP_PITCH, LAMP_Y]
}

/// The hardware scene over [`FRAME`].
fn hardware_scene(frost: &Path) -> Scene {
    let [x0, y0, x1, y1] = FRAME;
    let mut s = Scene::new(
        "faraday_mandala_hardware",
        Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE),
    );
    s.rig = plate_rig();
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s.add(Part::bezel(
        "lip",
        [0.0, 0.0],
        0.0,
        BezelSpec::ring(METAL_R, LIP_W),
        [
            mat::polished(metal::CHROME).named("fm_lip_chamfer"),
            mat::spun(metal::CHROME).named("fm_lip_top"),
            mat::brushed(metal::GUNMETAL).named("fm_lip_wall"),
            mat::polished(metal::CHROME).named("fm_lip_outer"),
        ],
    ));
    s.add(Part::ring(
        "channel",
        [0.0, 0.0],
        0.0,
        CHANNEL.0,
        CHANNEL.1,
        CHANNEL.2,
        mat::spun(metal::GUNMETAL).named("fm_channel"),
    ));
    let opal = mat::leather(OPAL_TINT, OPAL_GRAIN)
        .named("fm_opal")
        .set("texture", frost.to_string_lossy().to_string())
        .set("tile_px", OPAL_TILE)
        .set("tint", serde_json::json!(OPAL_TINT));
    s.add(Part::ring(
        "diffuser",
        [0.0, 0.0],
        CHANNEL.2,
        BAND.0,
        BAND.1,
        BAND_H,
        opal,
    ));
    for i in 0..LAMPS {
        s.add(Part::dome(
            &format!("lamp_{i:02}"),
            lamp_centre(i),
            0.0,
            LAMP_R,
            LAMP_H,
            LAMP_COLLAR,
            [
                mat::led_cap(LAMP_CAP, 0.0).named("fm_lamp_cap"),
                mat::polished(metal::BLACK_CHROME).named("fm_lamp_collar"),
            ],
        ));
    }
    s
}

/// The hero rig aimed at the frame's centre, without its studio HDRI (the dish's surround is
/// black), at [`PLATE_LIGHT`]. The key leads, so the swing passes turn every light.
fn plate_rig() -> Rig {
    let span = (FRAME[2] - FRAME[0]).max(FRAME[3] - FRAME[1]);
    let centre = [(FRAME[0] + FRAME[2]) * 0.5, (FRAME[1] + FRAME[3]) * 0.5];
    let mut rig = Rig::hero(span, SWING[0]).at(centre[0], centre[1], 0.0);
    rig.hdri = 0.0;
    rig.power(PLATE_LIGHT)
}

/// Renders the scene's beauty passes into `out` with the hero script, as `Scene::render` does
/// (cached by the fingerprint of the script and the parameters, retried once), but without the
/// data passes this plate does not use. With `--masters` a cached render is copied to the
/// masters folder too (a fresh one is copied by `blender::run`). Returns the beauty files, rest
/// key first.
fn render(scene: &Scene, paths: &Paths, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let source = crate::hero::bpy::HERO;
    let params = scene.to_json(out);
    let text = serde_json::to_string(&params).map_err(|e| tool_err("faraday_mandala", e.to_string()))?;
    let fp = crate::ledger::fingerprint(&[source.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let n = if scene.passes.swing { 1 + scene.swing.len() } else { 1 };
    let beauty: Vec<PathBuf> = (0..n).map(|i| out.join(format!("beauty_{i}.png"))).collect();
    let fresh = std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) && beauty.iter().all(|p| p.is_file());
    let name = format!("hero_{}", scene.name);
    if fresh {
        println!("  {name}: cached");
        if let Some(m) = &paths.masters {
            let copied = crate::lane::sink_dir(m, &name, out)?;
            println!("  masters: {copied} file(s) from {name} copied to {}", m.display());
        }
    } else {
        println!("  blender {name}");
        if let Err(first) = crate::blender::run(paths, &name, source, &params) {
            eprintln!("  {name}: retrying once after: {first}");
            std::thread::sleep(std::time::Duration::from_secs(20));
            crate::blender::run(paths, &name, source, &params)?;
        }
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    Ok(beauty)
}

/// The key azimuth (degrees) of beauty pass `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// Box-filters a master (straight alpha, sRGB-encoded) by `k`: colour averaged in linear light
/// weighted by coverage, so edges keep their colour.
fn box_filter(src: &Img, k: usize) -> Img {
    let k = k.max(1);
    let (w, h) = (src.w / k, src.h / k);
    let alpha = src.c > 3;
    Img::from_fn(w, h, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = (x * k + dx, y * k + dy);
                let a = if alpha { src.get(sx, sy, 3) } else { 1.0 };
                for (ch, v) in acc.iter_mut().enumerate().take(3) {
                    *v += img::srgb_decode(src.get(sx, sy, ch.min(src.c - 1))) * a;
                }
                acc[3] += a;
            }
        }
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [
            img::srgb_encode(acc[0] * inv),
            img::srgb_encode(acc[1] * inv),
            img::srgb_encode(acc[2] * inv),
            acc[3] / (k * k) as f32,
        ]
    })
}

/// The 95th percentile of relative luminance (linear) over the pixels of `im` whose alpha is at
/// least one half (0 when there are none).
fn brightness_p95(im: &Img) -> f32 {
    let mut all: Vec<f32> = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c > 3 && im.get(x, y, 3) < 0.5 {
                continue;
            }
            let ch = |c: usize| img::srgb_decode(im.get(x, y, c.min(im.c - 1)));
            all.push(0.2126 * ch(0) + 0.7152 * ch(1) + 0.0722 * ch(2));
        }
    }
    if all.is_empty() {
        return 0.0;
    }
    all.sort_by(f32::total_cmp);
    let i = ((all.len() - 1) as f32 * 0.95).round() as usize;
    all[i.min(all.len() - 1)]
}

/// A neutral copy of the SDXL macro in `dir`: luminance only, its mean at mid grey and one
/// standard deviation at [`TEXTURE_SPREAD`] (clamped at 2.5 deviations). It is named by a
/// fingerprint of the source and of these settings, so the scene re-renders when either changes.
fn neutral_texture(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[&bytes, TEXTURE_NORMALISE, &TEXTURE_SPREAD.to_le_bytes()]);
    let out = dir.join(format!(
        "faraday_mandala_opal_frost_neutral_{}.png",
        &fp[..12.min(fp.len())]
    ));
    if out.is_file() {
        return Ok(out);
    }
    let flat = neutralise(&img::load(src)?);
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
}

/// The luminance of `src` with its mean moved to 0.5 and its deviation to [`TEXTURE_SPREAD`].
fn neutralise(src: &Img) -> Img {
    let (w, h) = (src.w, src.h);
    let lum: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let ch = |c: usize| src.get(x, y, c.min(src.c.max(1) - 1));
            img::luma(ch(0), ch(1), ch(2))
        })
        .collect();
    let n = lum.len().max(1) as f64;
    let mean = lum.iter().map(|&l| f64::from(l)).sum::<f64>() / n;
    let var = lum.iter().map(|&l| (f64::from(l) - mean).powi(2)).sum::<f64>() / n;
    let sd = var.sqrt().max(1e-4);
    Img::from_fn(w, h, 3, |x, y| {
        let z = ((f64::from(lum[y * w + x]) - mean) / sd).clamp(-2.5, 2.5) as f32;
        let v = 0.5 + z * TEXTURE_SPREAD;
        [v, v, v, 1.0]
    })
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// Writes a `<job>_<stem>_preview.png` (at most 1024 px wide, flattened on black) for every
/// master into `dir`, and into the masters folder (`--masters`, else this dash's Drive folder
/// when it is mounted). Returns how many were written.
fn write_previews(masters: Option<&Path>, list: &[(PathBuf, String)], dir: &Path) -> Result<usize> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let drive = masters
        .map(Path::to_path_buf)
        .or_else(|| crate::lane::masters_dir(MASTERS_SUB).ok());
    let mut n = 0;
    for (path, _) in list {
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
            let ch = |c: usize| small.get(x, y, c.min(small.c - 1)) * a;
            [ch(0), ch(1), ch(2), 1.0]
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
    fn every_part_sits_inside_the_frame_and_the_cockpit_envelope() {
        let [x0, y0, x1, y1] = FRAME;
        // The cockpit envelope, local px: x −720..720, y −320..240.
        assert!(x0 >= -720.0 && x1 <= 720.0 && y0 >= -330.0 && y1 <= 250.0);
        for i in 0..LAMPS {
            let [cx, cy] = lamp_centre(i);
            assert!(cx - LAMP_R > x0 && cx + LAMP_R < x1, "lamp {i} x {cx}");
            assert!(cy - LAMP_R > y0 && cy + LAMP_R < y1, "lamp {i} y {cy}");
            assert!(cy - LAMP_R >= -320.0, "lamp {i} leaves the envelope's top");
        }
        let r = CHANNEL.1;
        assert!(-r > y0 && r < y1 && -r > x0 && r < x1, "the channel fits the frame");
        assert!(r <= 240.0, "the channel fits the envelope's bottom");
    }

    #[test]
    fn the_rings_nest_from_the_metal_outwards() {
        assert!(METAL_R + LIP_W < CHANNEL.0);
        assert!(CHANNEL.0 < BAND.0 && BAND.1 < CHANNEL.1);
        // The board's lamps: lamp 1 at x 1556..1584 and lamp 11 at 2256..2284 (4K px).
        assert!((lamp_centre(0)[0] + 1920.0 - 1570.0).abs() < 1e-3);
        assert!((lamp_centre(LAMPS - 1)[0] + 1920.0 - 2270.0).abs() < 1e-3);
    }

    #[test]
    fn the_scene_renders_the_swing_and_names_the_frost() {
        let s = hardware_scene(Path::new("frost.png"));
        assert_eq!(s.rigs().len(), SWING.len());
        let j = s.to_json(Path::new("out"));
        let text = j.to_string();
        assert!(text.contains("frost.png"), "the diffuser reads the frost");
        assert_eq!(s.parts.len(), 3 + LAMPS);
    }

    #[test]
    fn neutralise_sets_the_mean_and_the_spread() {
        let src = Img::from_fn(64, 64, 3, |x, y| {
            let v = 0.2 + 0.3 * (((x * 7 + y * 13) % 17) as f32 / 16.0);
            [v, v, v, 1.0]
        });
        let n = neutralise(&src);
        let vals: Vec<f32> = (0..64 * 64).map(|i| n.get(i % 64, i / 64, 0)).collect();
        let mean = vals.iter().sum::<f32>() / vals.len() as f32;
        let sd = (vals.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / vals.len() as f32).sqrt();
        assert!((mean - 0.5).abs() < 0.01, "mean {mean}");
        assert!((sd - TEXTURE_SPREAD).abs() < 0.01, "spread {sd}");
    }
}
