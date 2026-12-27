//! AmgOneF1's bespoke assets (`assets/clusters/amg_one_f1/`, ledger
//! `assets/clusters/amg_one_f1/ASSETS.md`): the top bar of the Mercedes-AMG ONE's yoke, the one
//! place the real car carries its shift lights (press photos 22C0211_054 and _047, the dash's
//! `RESEARCH.md`).
//!
//! 1. **ComfyUI:** [`ALCANTARA`], a seamless 4096 px macro of the grips' black suede microfibre
//!    (the cookbook's `alcantara_black` prompt, raw material only, so SDXL paints no glyphs into
//!    it), made by [`suede_texture`]: txt2img and the 4x upscale, then `img::make_seamless`, and
//!    checked block by block ([`nap_evenness`]). It leaves out `texture::make_texture`'s masked
//!    seam repaint, which redrew this fine nap as four unlike blocks with crystal shapes in them
//!    (the v5 master, rejected at 1:1).
//! 2. **Blender:** [`bar_scene`], the carbon top bar with its twelve frosted LED lens caps (a raised lip round a smoked face) in thin black seats,
//!    its ends under the alcantara grips that wrap them, in the hero library's materials
//!    (`mat::carbon` with the fibre's own reflectance and a 3K tow; the grips in the textured
//!    leather builder with the suede sheen, since `mat::alcantara` takes no image) under the
//!    bar's own rig ([`bar_rig`]). Rendered orthographic at [`MASTER_SCALE`] px per 4K px at the
//!    three key azimuths of `rig::SWING` and box-filtered to 1 px per 4K px: `wheel_bar_0.png`
//!    (−135°), `wheel_bar_1.png` (−160°), `wheel_bar_2.png` (−110°), straight alpha, frame
//!    [`FRAME`] (the runtime's `BAR_FRAME` in `crates/fh6-clusters/src/clusters/amg_one_f1/mod.rs`).
//!    The runtime files pass [`soft_knee`], so no pixel of the static plate is above the OLED
//!    static cap; the masters stay as rendered.
//!
//! `cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1`
//! (on the PC's card, holding the local lane's GPU lock). The texture and the Blender scene are each cached
//! by a fingerprint, so a rebuild with nothing changed uses no GPU. With `--masters` the Blender
//! outputs and the texture go to the dash's masters folder on the FH6 drive.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Outline, Profile, ProfilePoint};
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{self, Models, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_one_f1";

/// The plate's frame in local 4K px round the cockpit anchor `[x0, y0, x1, y1]`: the bar and its
/// grips, cut at the cockpit envelope's floor (y 240), where the yoke's grips run on down.
pub const FRAME: [f32; 4] = [-660.0, 126.0, 660.0, 240.0];
/// Render scale (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples.
const SAMPLES: u32 = 384;

/// The carbon bar: centre, size (px). A plain rectangle: its ends lie under the grips, and a
/// four-point outline lets the bevel run its full width (short corner edges clamp it).
pub const BAR: [f32; 4] = [0.0, 205.0, 900.0, 66.0];
const BAR_THICK: f32 = 14.0;
/// The bar's rolled edge (px): wide enough for one soft highlight along the top, as on the car.
const BAR_BEVEL: f32 = 10.0;
/// The twelve lenses: count, first centre x, pitch, centre y (px).
pub const LEDS: usize = 12;
pub const LED_X0: f32 = -297.0;
pub const LED_PITCH: f32 = 54.0;
pub const LED_Y: f32 = 208.0;
/// Lens radius (px): 40 px across, the least a shift symbol may be (`fh6-visual-review` V8), and
/// 0.74 of the pitch (22C0211_054 at 6x measures 0.66 to 0.74, rim to rim).
pub const LED_R: f32 = 20.0;
/// The outer radius and height of the thin black seat ring round each lens (px).
const SEAT_R: f32 = 21.5;
const SEAT_H: f32 = 0.9;
/// The lens cap's shape (px above its base): a shallow smoked face of radius `LENS_FACE_R`,
/// `LENS_FACE_Z` high at its centre and `LENS_FACE_EDGE` at its edge, inside a rounded frosted
/// lip `LENS_LIP_W` wide that starts `LENS_LIP_Z` up and rises `LENS_LIP_H` more. 22C0211_054 at
/// 6x shows each unlit lens as a pale ring round a greyer face; a plain dome of one grey read as
/// a flat disc beside it (look-dev rounds 11 and 12).
const LENS_FACE_R: f32 = 17.4;
const LENS_FACE_Z: f32 = 5.6;
const LENS_FACE_EDGE: f32 = 3.2;
const LENS_LIP_W: f32 = 2.6;
const LENS_LIP_Z: f32 = 3.0;
const LENS_LIP_H: f32 = 3.4;
/// The lens's base height (px), just under the bar's face, so the cap stands out of the carbon
/// as the real lenses do.
const LENS_Z: f32 = BAR_THICK - 0.5;

/// The right-hand grip's outline (px, mirrored for the left): its inner edge, the top of that
/// edge (above the bar's top at y 172, so no corner of the bar shows beside it), its floor, the
/// corner radius, the crest of the top edge, the outer end and where the floor's curve ends.
const GRIP_INNER: f32 = 392.0;
const GRIP_INNER_TOP: f32 = 160.0;
const GRIP_FLOOR: f32 = 238.0;
const GRIP_CORNER: f32 = 30.0;
const GRIP_CREST: [f32; 2] = [560.0, 136.0];
const GRIP_OUTER: [f32; 2] = [656.0, 140.0];
const GRIP_TAIL_X: f32 = 610.0;
/// Outline point spacing (px): even, because the bevel clamps to the shortest edge.
const GRIP_SPACING: f32 = 8.0;
/// Grip thickness and pillow bevel (px); the grips start behind the bar and stand above it.
const GRIP_THICK: f32 = 40.0;
const GRIP_BEVEL: f32 = 20.0;
const GRIP_Z: f32 = -8.0;
/// One repeat of the alcantara texture across this many px.
const ALCANTARA_TILE: f32 = 90.0;
/// The suede's tint, multiplied into the SDXL tile. The tile is a black suede (mean about 0.01
/// linear), so 5 puts the grips' albedo near 0.05, the real grips' charcoal under studio light.
const ALCANTARA_TINT: [f32; 3] = [5.0, 5.0, 5.2];
/// Carbon tow width (px): a 3K weave at the bar's real scale, about 2.9 px per mm.
const TOW: f32 = 3.0;
/// The fibre's own reflectance and the clear coat's roughness. `mat::carbon`'s default colour
/// (0.018) leaves the metallic fibre almost nothing to reflect, so the twill showed only as
/// relief; at 0.12 the tows that run across the light turn bright and the weave reads.
const CARBON_COLOR: [f32; 3] = [0.055, 0.055, 0.06];
const CARBON_ROUGH: f32 = 0.16;
/// The face's colour given to `mat::led_cap`, whose unlit base is 0.035 + 0.16 × colour: 1.5 makes
/// a smoked grey (albedo 0.28, a little blue) under the cap's clear coat.
const LENS_COLOR: [f32; 3] = [0.12, 0.12, 0.15];
const LENS_ROUGH: f32 = 0.05;
/// The lip: frosted, uncoated plastic that scatters the light all the way round.
const LENS_LIP_COLOR: [f32; 3] = [0.55, 0.561, 0.605];
const LENS_LIP_ROUGH: f32 = 0.65;
const LENS_LIP_SSS: f64 = 0.3;
const TEXTURE_SIZE: usize = 4096;

/// The soft knee of the runtime files (linear relative luminance): pixels above [`KNEE`] are
/// rolled off toward [`STATIC_LIMIT`], the OLED static cap (`visual-review static`).
const KNEE: f32 = 0.14;
const STATIC_LIMIT: f32 = 0.20;

/// The nap check of [`suede_texture`]: over a 16 x 16 grid of blocks, the brightest block's mean
/// may be at most this many times the darkest's, and the busiest block's contrast at most this
/// many times the calmest's. An even nap measures about 1.25 and 1.3; a tile with a patch of
/// another texture in it goes well past both.
const NAP_MEAN_RATIO: f32 = 1.4;
const NAP_CONTRAST_RATIO: f32 = 1.6;

/// The grips' suede: the cookbook's `alcantara_black` prompt and negative (raw material only, no
/// "gauge", "dial" or the like, or SDXL paints ghost numerals into it; `kit-and-prebuild-reuse-gate`
/// KPR9) with this dash's own seed, picked from four candidates at 1:1.
pub const ALCANTARA: Recipe = Recipe {
    name: "amg_one_alcantara_nap",
    prompt: "macro photograph of black alcantara suede microfibre, soft nap, faint directional \
             sheen, flat top-down, seamless tileable texture, even diffuse light, material scan",
    negative: "stitching, seams, holes, leather pores",
    seed: 52_101,
};

/// The centre of lens `i` (local px).
#[must_use]
pub fn led_centre(i: usize) -> [f32; 2] {
    [LED_X0 + LED_PITCH * i as f32, LED_Y]
}

/// Builds the alcantara texture and the bar plates, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_one_f1")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the grips' alcantara.
    let (suede, nap) = suede_texture(&ctx.paths, &scratch.join("textures"))?;
    if let Some(m) = &ctx.paths.masters {
        copy_into(&m.join("comfyui"), &suede)?;
    }
    masters.push((suede.clone(), "alcantara nap macro (ComfyUI, seamless 4096 px)".into()));
    rows.push(format!(
        "| (no runtime file: rendered into the bar's grips) | seamless alcantara texture | {s}x{s} | master | comfyui:amg_one_f1::suede_texture (SDXL base 1.0 + refiner when installed, 1024², 4x-UltraSharp, then img::make_seamless at 0.04; no masked seam repaint, which redrew the nap as unlike blocks) seed={seed} prompt=\"{prompt}\"; block means within {mean:.2}x, block contrast within {contrast:.2}x, seam score {seam:.3} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the yoke grips' suede colour and relief (one repeat per {ALCANTARA_TILE} px). Master `comfyui/{file}` |",
        s = TEXTURE_SIZE,
        seed = ALCANTARA.seed,
        prompt = squash(ALCANTARA.prompt),
        mean = nap.mean_ratio,
        contrast = nap.contrast_ratio,
        seam = nap.seam,
        file = file_name(&suede),
    ));

    // 2. Blender: the bar at the three key azimuths.
    let scene = bar_scene(&suede);
    let rendered = scene.render(&ctx.paths, &scratch.join("wheel_bar"))?;
    if let Some(m) = &ctx.paths.masters {
        let copied = crate::lane::sink_dir(m, "hero_amg_one_f1_wheel_bar", &rendered.dir)?;
        println!("  masters: {copied} file(s) of the bar copied to {}", m.display());
    }
    if rendered.beauty.len() != SWING.len() {
        return Err(tool_err(
            "amg_one_f1",
            format!("{} bar renders, expected {}", rendered.beauty.len(), SWING.len()),
        ));
    }
    let k = MASTER_SCALE.round().max(1.0) as usize;
    for (i, master) in rendered.beauty.iter().enumerate() {
        let name = format!("wheel_bar_{i}.png");
        let mut small = img::box_down(&img::load(master)?, k);
        let before = luminance_stats(&small);
        soft_knee(&mut small);
        let after = luminance_stats(&small);
        let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
        let az = SWING.get(i).copied().unwrap_or(SWING[0]);
        println!(
            "  {name}: luminance p95 {:.3}, max {:.3} (as rendered {:.3}, {:.3})",
            after.p95, after.max, before.p95, before.max
        );
        rows.push(format!(
            "| `{name}` | the yoke's carbon top bar, 12 frosted LED lens caps (a pale lip round a smoked face) in thin black seats, alcantara grips over its ends; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (amg_one_f1::bar_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {x0}..{x1}, y {y0}..{y1}, box-filtered to 1:1; amg_one_f1::bar_rig; mat::carbon tow {TOW} px (3K at the bar's scale), fibre colour {fibre}, coat roughness {CARBON_ROUGH}; soft knee from {KNEE} toward {STATIC_LIMIT}) seed=0; covered-pixel luminance p95 {p95:.3}, max {max:.3} (as rendered {rp95:.3}, {rmax:.3}) | MIT (asset-forge) | drawn at full light under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/{master}` |",
            w = small.w,
            h = small.h,
            kb = bytes / 1024,
            x0 = FRAME[0],
            x1 = FRAME[2],
            y0 = FRAME[1],
            y1 = FRAME[3],
            fibre = CARBON_COLOR[0],
            p95 = after.p95,
            max = after.max,
            rp95 = before.p95,
            rmax = before.max,
            master = file_name(master),
        ));
        masters.push((master.clone(), format!("wheel bar, key {az}°")));
    }

    // 3. The cluster's own ledger.
    let mut md = String::from(
        "# AmgOneF1 assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1` (recipe `tools/asset-forge/src/recipes/amg_one_f1.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws its procedural bar when the files are missing. The bar renders cover the runtime's `BAR_FRAME`, x −660..660, y 126..240 in local 4K px, at 1 px per px; `wheel_bar_1` is the key at the smaller azimuth, as the runtime blends it.\n\nShared files used: none at run time. The prebuilt `carbon_twill_rim` swatch (`assets/clusters/amg_one_f1/prebuild/manifest.json`) is the same hero material, `mat::carbon`; the bar re-makes it in its own render with a 4 px tow (a 3K weave at the bar's real scale, where the swatch's 12 px read coarse at 1:1) and with the fibre's reflectance raised from 0.018 to 0.12, because at 0.018 the weave showed only as relief and read as a basket. The bar has its own rig for the same reason: a narrow overhead strip across the bar lights the tows that run along it and leaves the others dark, which is how a twill reads on the car.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (the FH6 drive, `D:\\FH6\\dashes\\amg_one_f1\\masters\\`)\n\nCopied by `--masters amg_one_f1`: the Blender outputs into `hero_amg_one_f1_wheel_bar/`, the ComfyUI texture into `comfyui/`. `comfyui/amg_one_alcantara_grip.png` in that folder is the rejected v5 texture (unlike blocks, invented shapes); nothing uses it.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rendered.beauty.len());
    Ok(())
}

/// What [`suede_texture`] measured on its tile.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Nap {
    /// Brightest block mean over the darkest.
    mean_ratio: f32,
    /// Busiest block contrast over the calmest.
    contrast_ratio: f32,
    /// `img::tile_seam_score`.
    seam: f32,
}

/// The grips' suede tile (sRGB PNG in `dir`): one txt2img with the 4x upscale, resized to
/// [`TEXTURE_SIZE`] and made seamless by `img::make_seamless` alone. A fine, even nap has no
/// feature for a seam to cut, so the cross-fade is enough, and SDXL never gets a second pass in
/// which to invent shapes. The tile is refused unless its nap is even ([`nap_evenness`]).
/// Cached by the graph's fingerprint.
fn suede_texture(paths: &Paths, dir: &Path) -> Result<(PathBuf, Nap)> {
    let out = dir.join(format!("{}.png", ALCANTARA.name));
    let mut job = Job::new(
        ALCANTARA.prompt,
        &format!("{}, {}", texture::NEGATIVE, ALCANTARA.negative),
        ALCANTARA.seed,
    );
    job.prefix = format!("hero_{}", ALCANTARA.name);
    job.upscale = Some(crate::paths::UPSCALER.into());
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = crate::ledger::fingerprint(&[graph.as_bytes(), b"txt2img, 4x, make_seamless 0.04"]);
    let fp_path = out.with_extension("fp");
    let fresh = out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp);
    let tile = if fresh {
        img::load(&out)?.to_channels(3)
    } else {
        let c = Comfy::connect(paths)?;
        job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
        let images = c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?;
        c.free();
        let png = images
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", format!("{}: no image", ALCANTARA.name)))?;
        std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
        let raw = dir.join(format!("{}_raw.png", ALCANTARA.name));
        std::fs::write(&raw, &png).map_err(|e| io_err(&raw, e))?;
        let mut t = img::load(&raw)?.to_channels(3);
        if t.w != TEXTURE_SIZE || t.h != TEXTURE_SIZE {
            t = t.resize(TEXTURE_SIZE, TEXTURE_SIZE, true);
        }
        img::make_seamless(&t, 0.04)
    };
    let (mean_ratio, contrast_ratio) = nap_evenness(&tile);
    let nap = Nap {
        mean_ratio,
        contrast_ratio,
        seam: img::tile_seam_score(&tile),
    };
    println!(
        "  texture {}: block means within {:.2}x, block contrast within {:.2}x, seam score {:.4}",
        ALCANTARA.name, nap.mean_ratio, nap.contrast_ratio, nap.seam
    );
    if nap.mean_ratio > NAP_MEAN_RATIO || nap.contrast_ratio > NAP_CONTRAST_RATIO {
        return Err(tool_err(
            "amg_one_f1",
            format!(
                "{}: the nap is not even (block means {:.2}x, limit {NAP_MEAN_RATIO}; block contrast {:.2}x, limit {NAP_CONTRAST_RATIO})",
                ALCANTARA.name, nap.mean_ratio, nap.contrast_ratio
            ),
        ));
    }
    if !fresh {
        img::save_png(&tile, &out, false, true)?;
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    Ok((out, nap))
}

/// How even a texture is over a 16 x 16 grid of blocks: the brightest block's mean over the
/// darkest's, and the largest block standard deviation over the smallest (both on the encoded
/// values' channel mean, as the eye compares patches of a dark tile). 1.0 is perfectly even.
fn nap_evenness(im: &Img) -> (f32, f32) {
    const GRID: usize = 16;
    let (bw, bh) = (im.w / GRID, im.h / GRID);
    if bw == 0 || bh == 0 {
        return (1.0, 1.0);
    }
    let channels = im.c.clamp(1, 3);
    let (mut mean_lo, mut mean_hi) = (f32::MAX, 0.0_f32);
    let (mut dev_lo, mut dev_hi) = (f32::MAX, 0.0_f32);
    for by in 0..GRID {
        for bx in 0..GRID {
            let (mut sum, mut sum2) = (0.0_f64, 0.0_f64);
            for y in by * bh..(by + 1) * bh {
                for x in bx * bw..(bx + 1) * bw {
                    let v = (0..channels).map(|ch| im.get(x, y, ch)).sum::<f32>() / channels as f32;
                    sum += f64::from(v);
                    sum2 += f64::from(v) * f64::from(v);
                }
            }
            let n = (bw * bh) as f64;
            let mean = sum / n;
            let dev = (sum2 / n - mean * mean).max(0.0).sqrt();
            mean_lo = mean_lo.min(mean as f32);
            mean_hi = mean_hi.max(mean as f32);
            dev_lo = dev_lo.min(dev as f32);
            dev_hi = dev_hi.max(dev as f32);
        }
    }
    (mean_hi / mean_lo.max(1e-4), dev_hi / dev_lo.max(1e-4))
}

/// The bar's own rig (the first light is the key at −135°, which `Scene::rigs` turns the whole
/// rig by for the swing plates):
///
/// - a faint warm key at the kit's rest azimuth, so the lens crowns and the grips' pillow lean
///   the way the kit's light does; faint, because on the weave's relief it breaks into specks;
/// - a narrow strip overhead, across the bar and 58° up: in a top-down view the tows that run
///   along the bar mirror it and the tows across it do not, so the twill reads as bright floats
///   on dark ones. Lower than about 50° neither family reflects it, and a box that reaches the
///   zenith lights both, which reads as a basket;
/// - a broad low box from the same side, which the bar's rolled top edge mirrors as one soft
///   highlight along its length.
fn bar_rig() -> Rig {
    let [x0, y0, x1, y1] = FRAME;
    Rig {
        lights: vec![
            Light::soft("key", SWING[0], 33.0, 2900.0, 1200.0, 0.10).tint([1.0, 0.97, 0.92]),
            Light::soft("glint", SWING[0] + 6.0, 77.0, 2600.0, 100.0, 0.04).tint([1.0, 0.98, 0.94]),
            Light {
                name: "top",
                az: -90.0,
                el: 58.0,
                dist: 2200.0,
                size: [2000.0, 600.0],
                power: 0.30,
                color: [1.0, 1.0, 1.0],
                strip: false,
                fixed: false,
            },
            Light {
                name: "roll",
                az: -90.0,
                el: 20.0,
                dist: 2200.0,
                size: [3600.0, 2600.0],
                power: 0.08,
                color: [1.0, 1.0, 1.0],
                strip: false,
                fixed: false,
            },
        ],
        hdri: 0.006,
        hdri_rot: SWING[0],
        env: None,
        target: [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0],
        exposure: 0.0,
    }
}

/// The bar scene over [`FRAME`], the grips in the suede `texture`.
fn bar_scene(texture: &Path) -> Scene {
    let [x0, y0, x1, y1] = FRAME;
    let mut s = Scene::new(
        "amg_one_f1_wheel_bar",
        Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE),
    );
    s.rig = bar_rig();
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let suede = mat::leather([0.055, 0.055, 0.06], 1.2)
        .named("amg_one_alcantara")
        .rough(0.92)
        .set("sheen", 1.0)
        .set("texture", texture.to_string_lossy().into_owned())
        .set("tile_px", ALCANTARA_TILE)
        .set("tint", serde_json::json!(ALCANTARA_TINT));
    for side in [-1.0_f32, 1.0] {
        let name = if side < 0.0 { "grip_l" } else { "grip_r" };
        s.add(Part::extrude(
            name,
            grip_outline(side),
            GRIP_Z,
            GRIP_THICK,
            GRIP_BEVEL,
            suede.clone(),
        ));
    }
    s.add(Part::extrude(
        "bar",
        bar_outline(),
        0.0,
        BAR_THICK,
        BAR_BEVEL,
        mat::carbon(TOW).color(CARBON_COLOR).rough(CARBON_ROUGH),
    ));
    // The lens's seat: a thin black ring just proud of the carbon, and the lens's skirt.
    let seat = mat::matte([0.006, 0.006, 0.007]).named("amg_one_seat");
    // Lens caps standing out of the carbon: a pale frosted lip round a smoked face when off
    // (22C0211_054 at 6x).
    let lens = mat::led_cap(LENS_COLOR, 0.0).rough(LENS_ROUGH).named("amg_one_lens");
    let lip = mat::matte(LENS_LIP_COLOR)
        .rough(LENS_LIP_ROUGH)
        .set("sss", LENS_LIP_SSS)
        .named("amg_one_lens_lip");
    for i in 0..LEDS {
        s.add(Part::ring(
            &format!("seat_{i:02}"),
            led_centre(i),
            BAR_THICK - 0.4,
            LED_R,
            SEAT_R,
            SEAT_H,
            seat.clone(),
        ));
        s.add(Part::lathe(
            &format!("lens_{i:02}"),
            led_centre(i),
            LENS_Z,
            lens_profile(),
            vec![lens.clone(), seat.clone(), lip.clone()],
        ));
    }
    s
}

/// The lens cap's lathe profile, from the axis out: the smoked face (slot 0), the frosted lip
/// (slot 2) and the dark skirt down into the seat (slot 1).
fn lens_profile() -> Profile {
    const STEPS: usize = 10;
    let mut p = Profile::new();
    let mut push = |r: f32, z: f32, mat: u8, sharp: bool| p.points.push(ProfilePoint { r, z, mat, sharp });
    for k in 0..=STEPS {
        let a = FRAC_PI_2 * k as f32 / STEPS as f32;
        push(
            LENS_FACE_R * a.sin(),
            LENS_FACE_EDGE + (LENS_FACE_Z - LENS_FACE_EDGE) * a.cos(),
            0,
            false,
        );
    }
    let half = LENS_LIP_W / 2.0;
    for k in 0..=STEPS {
        let t = PI * (1.0 - k as f32 / STEPS as f32);
        push(
            LED_R - half + half * t.cos(),
            LENS_LIP_Z + LENS_LIP_H * t.sin(),
            2,
            false,
        );
    }
    push(LED_R, 0.0, 1, true);
    push(LED_R, -1.0, 1, true);
    p
}

/// Turns `points` the way the hero library's outlines run (mirroring flips the turn).
fn oriented(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    let reference = Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area().signum();
    if o.area().signum() != reference {
        o.points.reverse();
    }
    o
}

/// The bar's outline: four corners.
fn bar_outline() -> Outline {
    let [cx, cy, w, h] = BAR;
    let (hw, hh) = (w / 2.0, h / 2.0);
    oriented(vec![
        [cx - hw, cy - hh],
        [cx + hw, cy - hh],
        [cx + hw, cy + hh],
        [cx - hw, cy + hh],
    ])
}

/// One grip of the yoke (`side` −1 left, +1 right). It wraps the bar's end: a rounded inner
/// edge that stands above the bar's top, a top edge that rises to the grip's crest and runs out
/// to its rounded end, which turns down and back inside the plate's frame (x 660, y 240), so the
/// grip ends in a curve, never in the frame's straight cut.
fn grip_outline(side: f32) -> Outline {
    let (xi, yt, yb, cr) = (GRIP_INNER, GRIP_INNER_TOP, GRIP_FLOOR, GRIP_CORNER);
    let (crest, outer) = (GRIP_CREST, GRIP_OUTER);
    let mut p: Vec<[f32; 2]> = vec![[xi, yb - cr], [xi, yt + cr]];
    cubic(&mut p, [[xi, yt + cr], [xi, yt], [xi, yt], [xi + cr, yt - 2.0]], 8);
    cubic(
        &mut p,
        [
            [xi + cr, yt - 2.0],
            [xi + 60.0, yt - 12.0],
            [crest[0] - 50.0, crest[1]],
            crest,
        ],
        12,
    );
    cubic(
        &mut p,
        [crest, [crest[0] + 70.0, crest[1]], [outer[0], outer[1] - 26.0], outer],
        12,
    );
    cubic(
        &mut p,
        [
            outer,
            [outer[0], outer[1] + 30.0],
            [GRIP_TAIL_X + 44.0, yb - 8.0],
            [GRIP_TAIL_X, yb],
        ],
        10,
    );
    p.push([xi + cr, yb]);
    cubic(&mut p, [[xi + cr, yb], [xi, yb], [xi, yb], [xi, yb - cr]], 6);
    // The last cubic ends on the first point.
    p.pop();
    let p = resample(&p, GRIP_SPACING);
    oriented(p.into_iter().map(|[x, y]| [x * side, y]).collect())
}

/// Appends `n` points of the cubic Bézier `c` (after its start point) to `out`.
fn cubic(out: &mut Vec<[f32; 2]>, c: [[f32; 2]; 4], n: usize) {
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        out.push([
            w[0] * c[0][0] + w[1] * c[1][0] + w[2] * c[2][0] + w[3] * c[3][0],
            w[0] * c[0][1] + w[1] * c[1][1] + w[2] * c[2][1] + w[3] * c[3][1],
        ]);
    }
}

/// Points about `spacing` px apart round the closed outline `p`.
fn resample(p: &[[f32; 2]], spacing: f32) -> Vec<[f32; 2]> {
    let n = p.len();
    if n < 3 || spacing <= 0.0 {
        return p.to_vec();
    }
    let seg: Vec<f32> = (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            (b[0] - a[0]).hypot(b[1] - a[1])
        })
        .collect();
    let total: f32 = seg.iter().sum();
    let count = ((total / spacing).round() as usize).max(8);
    let mut out = Vec::with_capacity(count);
    let (mut i, mut acc) = (0_usize, 0.0_f32);
    for k in 0..count {
        let t = total * k as f32 / count as f32;
        while i + 1 < n && acc + seg[i] < t {
            acc += seg[i];
            i += 1;
        }
        let f = if seg[i] > 0.0 {
            ((t - acc) / seg[i]).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (a, b) = (p[i], p[(i + 1) % n]);
        out.push([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]);
    }
    out
}

/// Rolls a relative luminance above [`KNEE`] off toward [`STATIC_LIMIT`] (never past it), with
/// the slope 1 at the knee so no step shows.
fn knee(y: f32) -> f32 {
    if y <= KNEE {
        return y;
    }
    let room = STATIC_LIMIT - KNEE;
    KNEE + room * (1.0 - (-(y - KNEE) / room).exp())
}

/// Applies [`knee`] to every pixel's luminance, keeping its hue (sRGB-encoded image, straight
/// alpha, so the alpha is left alone).
fn soft_knee(im: &mut Img) {
    if im.c < 3 {
        return;
    }
    for y in 0..im.h {
        for x in 0..im.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)));
            let lum = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            if lum > KNEE {
                let k = knee(lum) / lum;
                for (ch, v) in lin.iter().enumerate() {
                    im.set(x, y, ch, img::srgb_encode(v * k));
                }
            }
        }
    }
}

/// The covered pixels' relative luminance (linear).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Luminance {
    p95: f32,
    max: f32,
}

/// The 95th percentile and the maximum of the covered pixels' relative luminance, as a guard on
/// the static cap.
fn luminance_stats(im: &Img) -> Luminance {
    let mut v: Vec<f32> = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let a = if im.c > 3 { im.get(x, y, 3) } else { 1.0 };
            if a > 0.5 {
                // `img::luma` decodes the sRGB values itself.
                let ch = |c: usize| im.get(x, y, c.min(im.c - 1));
                v.push(img::luma(ch(0), ch(1), ch(2)));
            }
        }
    }
    if v.is_empty() {
        return Luminance { p95: 0.0, max: 0.0 };
    }
    let max = v.iter().copied().fold(0.0_f32, f32::max);
    let at = ((v.len() - 1) as f32 * 0.95) as usize;
    let p95 = *v.select_nth_unstable_by(at, f32::total_cmp).1;
    Luminance { p95, max }
}

/// Copies `path` into `dir`.
fn copy_into(dir: &Path, path: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let dest = dir.join(file_name(path));
    std::fs::copy(path, &dest).map_err(|e| io_err(&dest, e))?;
    Ok(())
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_stays_inside_the_cockpit_envelope() {
        let [x0, y0, x1, y1] = FRAME;
        assert!(x0 >= -720.0 && x1 <= 720.0 && y0 >= -320.0 && y1 <= 240.0);
        let [bx, by, bw, bh] = BAR;
        assert!(bx - bw / 2.0 >= x0 && bx + bw / 2.0 <= x1 && by - bh / 2.0 >= y0 && by + bh / 2.0 <= y1);
    }

    #[test]
    fn the_frame_and_the_lens_row_are_the_clusters() {
        // crates/fh6-clusters/src/clusters/amg_one_f1/mod.rs asserts the same numbers for its
        // `BAR_FRAME` and lens row, so a change on either side fails a test.
        assert_eq!(FRAME, [-660.0, 126.0, 660.0, 240.0]);
        assert_eq!((LED_X0, LED_PITCH, LED_Y, LED_R), (-297.0, 54.0, 208.0, 20.0));
        assert_eq!(BAR, [0.0, 205.0, 900.0, 66.0]);
    }

    #[test]
    fn the_twelve_lenses_sit_centred_on_the_bar_clear_of_the_grips() {
        let first = led_centre(0)[0];
        let last = led_centre(LEDS - 1)[0];
        assert!((first + last).abs() < 1e-3, "symmetric about x 0");
        assert!(
            last + SEAT_R < GRIP_INNER - GRIP_BEVEL,
            "the last lens is clear of the grip's roll"
        );
        const _: () = assert!(
            LED_Y - SEAT_R > BAR[1] - BAR[3] / 2.0 + BAR_BEVEL,
            "lenses sit below the rolled top edge"
        );
        const _: () = assert!(LED_Y + SEAT_R < BAR[1] + BAR[3] / 2.0, "lenses sit on the bar");
        const _: () = assert!(LED_PITCH > 2.0 * SEAT_R, "seats do not touch");
        const _: () = assert!(2.0 * LED_R >= 40.0, "a shift symbol is at least 40 px");
        let share = 2.0 * LED_R / LED_PITCH;
        assert!((0.66..=0.75).contains(&share), "the real lens-to-pitch ratio: {share}");
        const _: () = assert!(
            BAR_THICK - 0.4 + SEAT_H > BAR_THICK,
            "the seat ring shows above the face"
        );
    }

    #[test]
    fn the_lenses_stand_proud_of_the_bar() {
        const _: () = assert!(LENS_Z + LENS_LIP_Z > BAR_THICK, "the lip starts above the face");
        const _: () = assert!(
            LENS_LIP_Z + LENS_LIP_H > LENS_FACE_Z,
            "the lip stands above the face it rings"
        );
        const _: () = assert!(LENS_FACE_R + LENS_LIP_W <= LED_R, "the face and the lip fit the lens");
        let profile = lens_profile();
        assert!(
            profile.points.windows(2).all(|w| w[1].r >= w[0].r - 1e-4),
            "the profile runs outwards"
        );
        assert!(
            profile.points.iter().all(|q| q.r <= LED_R + 1e-4),
            "nothing wider than the lens"
        );
        let top = LENS_Z + LENS_LIP_Z + LENS_LIP_H;
        assert!(top - BAR_THICK <= 7.0, "a button, not a post: {top}");
    }

    #[test]
    fn the_bars_ends_lie_under_the_grips() {
        let half = BAR[2] / 2.0;
        assert!(half > GRIP_INNER + GRIP_BEVEL, "the bar runs on under the grip's roll");
        const _: () = assert!(
            GRIP_INNER_TOP < BAR[1] - BAR[3] / 2.0,
            "the grip's inner edge covers the bar's top corner"
        );
        const _: () = assert!(GRIP_FLOOR >= BAR[1] + BAR[3] / 2.0, "and its bottom corner");
        const _: () = assert!(GRIP_Z + GRIP_THICK > BAR_THICK, "the grip stands above the bar");
    }

    #[test]
    fn the_grips_end_inside_the_frame() {
        let [x0, y0, x1, y1] = FRAME;
        for side in [-1.0, 1.0] {
            for [x, y] in grip_outline(side).points {
                assert!(x > x0 && x < x1 && y > y0 && y < y1, "({x}, {y})");
            }
        }
    }

    #[test]
    fn the_outlines_turn_like_the_libraries() {
        let reference = Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area().signum();
        for side in [-1.0, 1.0] {
            assert_eq!(grip_outline(side).area().signum(), reference);
        }
        assert_eq!(bar_outline().area().signum(), reference);
    }

    #[test]
    fn the_grips_outline_is_evenly_spaced() {
        // The bevel clamps to the shortest edge, so no edge may be much shorter than the rest.
        let o = grip_outline(1.0);
        let n = o.points.len();
        let lens: Vec<f32> = (0..n)
            .map(|i| {
                let (a, b) = (o.points[i], o.points[(i + 1) % n]);
                (b[0] - a[0]).hypot(b[1] - a[1])
            })
            .collect();
        let shortest = lens.iter().copied().fold(f32::MAX, f32::min);
        let longest = lens.iter().copied().fold(0.0_f32, f32::max);
        assert!(
            shortest > GRIP_SPACING * 0.6 && longest < GRIP_SPACING * 1.2,
            "{shortest}..{longest}"
        );
    }

    #[test]
    fn the_key_leads_the_rig_at_the_kits_rest_azimuth() {
        // `Scene::rigs` turns every light by the swing azimuth minus the first light's.
        let rig = bar_rig();
        assert_eq!(rig.lights.first().map(|l| (l.name, l.az)), Some(("key", SWING[0])));
        let [x0, y0, x1, y1] = FRAME;
        assert_eq!(rig.target, [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0]);
    }

    #[test]
    fn the_knee_keeps_the_plate_under_the_static_cap() {
        assert_eq!(knee(0.0), 0.0);
        assert_eq!(knee(KNEE), KNEE);
        let mut last = KNEE;
        for k in 1..=200 {
            let y = KNEE + k as f32 * 0.01;
            let v = knee(y);
            assert!(v > last - 1e-7 && v <= STATIC_LIMIT, "{y} -> {v}");
            last = v;
        }
        // Slope 1 at the knee: no step.
        assert!((knee(KNEE + 1e-3) - (KNEE + 1e-3)).abs() < 1e-4);
        let mut im = Img::from_fn(2, 1, 4, |x, _| {
            if x == 0 {
                [0.2, 0.2, 0.2, 1.0]
            } else {
                [0.9, 0.9, 1.0, 1.0]
            }
        });
        soft_knee(&mut im);
        assert!((im.get(0, 0, 0) - 0.2).abs() < 1e-6, "a dark pixel is left alone");
        let after = luminance_stats(&im);
        assert!(after.max < STATIC_LIMIT, "{}", after.max);
        assert!(im.get(1, 0, 2) > im.get(1, 0, 0), "the hue is kept");
        assert_eq!(im.get(1, 0, 3), 1.0, "the alpha is kept");
    }

    #[test]
    fn an_even_nap_passes_and_a_patch_fails() {
        // A deterministic fine grain.
        let grain = |x: usize, y: usize| {
            let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
            let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
            0.08 + 0.04 * ((h >> 8) & 0xFF) as f32 / 255.0
        };
        let even = Img::from_fn(256, 256, 3, |x, y| {
            let v = grain(x, y);
            [v, v, v, 1.0]
        });
        let (mean, contrast) = nap_evenness(&even);
        assert!(
            mean < NAP_MEAN_RATIO && contrast < NAP_CONTRAST_RATIO,
            "{mean} {contrast}"
        );
        // One quarter in another texture: brighter and smoother.
        let patched = Img::from_fn(256, 256, 3, |x, y| {
            let v = if x < 128 && y < 128 {
                0.16 + (grain(x, y) - 0.1) * 0.2
            } else {
                grain(x, y)
            };
            [v, v, v, 1.0]
        });
        let (mean, contrast) = nap_evenness(&patched);
        assert!(
            mean > NAP_MEAN_RATIO && contrast > NAP_CONTRAST_RATIO,
            "{mean} {contrast}"
        );
    }

    #[test]
    fn the_texture_prompt_is_the_cookbooks_and_names_only_the_material() {
        let book = texture::recipe("alcantara_black");
        assert_eq!(
            book.map(|r| (r.prompt, r.negative)),
            Some((ALCANTARA.prompt, ALCANTARA.negative))
        );
        let p = ALCANTARA.prompt.to_lowercase();
        for word in ["gauge", "dial", "speedometer", "tachometer", "cluster", "number"] {
            assert!(!p.contains(word), "{word}");
        }
    }
}
