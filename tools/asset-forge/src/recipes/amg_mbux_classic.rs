//! AmgMbuxClassic's bespoke assets, plates v5 (`assets/clusters/amg_mbux_classic/`, ledger
//! `assets/clusters/amg_mbux_classic/ASSETS.md`), for board v4.0
//! (`D:\FH6\dashes\amg_mbux_classic\boards\v4_0\`). The AMG MBUX "Classic" style is a picture behind
//! black glass, and what stands round that picture is real: a satin metal frame, a dark wall down to
//! the glass, and a machined rim with a well under it for each dial. TJX, 2026-12-22, as the Project
//! Lead passed it on: "keep going, make them all look like the blender renders".
//!
//! - **The metal (Blender):** the frame, both rims and wells, the satin faces and the black glass are one
//!   scene ([`scene::metal`]) in the film's light. Three more pictures of it are what the glass mirrors
//!   ([`scene::mirror`]) and the metal's shadow on the page and in the wells ([`scene::shadow`]).
//! - **The pictures behind the glass ([`ground`]):** the board's navy dial faces with the landscape in
//!   them, the dark middle the figures stand on and the clear pane over the upper half, and the same
//!   landscape between the dials, open and soft at its ends.
//! - **The landscape (ComfyUI):** still sand dunes in the last blue light, no cloud and no road, so it is
//!   another place than Superscreen's and Supersport's. SDXL paints over a sketch that this recipe
//!   draws ([`sketch`]), `4x-UltraSharp` enlarges it, and [`grade`] sets its light and lets it fall to
//!   black above and below. One picture runs on behind the page and both dials.
//! - **The plate ([`plate`]):** all of that laid together, once in its frame (`plate.png`) and once with
//!   the housing switched off, where the dials keep their rims and the page stays open
//!   (`plate_open.png`).
//! - **What turns ([`scene::needle`], [`scene::glow`]):** the needle as a sprite, and the light it throws
//!   on its dial as another that the kit adds to the plate. Both are neutral: the needle's colour is the
//!   driver's to choose.
//!
//! Nothing live is baked: no numeral, letter, tick, hairline, needle, red zone, gauge or label.
//!
//! Brightness: every file is measured after it is box-filtered, and the build refuses to write one over
//! its [`Level`]: a still part's 95th percentile stays under 0.20 and its highlights under 0.35.
//!
//! `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic`
//! (on the PC's card, holding the local lane through `gpu-lock`). The landscape is cached by its
//! graph and each Blender scene by its own fingerprint, so a rebuild with nothing changed uses no
//! GPU. With `--masters` the 2x masters and the enlarged landscape go to the dash's masters folder
//! (`D:\FH6\dashes\amg_mbux_classic\masters\` on the FH6 drive, the Google Drive folder when the
//! disk is absent), with a `*_preview.png` beside each for the tracker. The build also rewrites
//! the shared ledgers (`assets/ASSETS.md`, `assets/assets.json`, `assets/forge.lock.json` and
//! `assets/contact-sheet.html`): restore them or leave them uncommitted, because the coordinator
//! regenerates them on `main` (AGENTS.md rule 16), and commit only
//! `assets/clusters/amg_mbux_classic/`.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame;
use crate::hero::gate;
use crate::hero::sdxl::{self, Job};
use crate::hero::Scene;
use crate::img::{self, smoothstep, Img};
use crate::ledger::fingerprint;
use crate::recipes::porsche_analog::{file_name, MASTER_SCALE};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod scene;
mod shape;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_classic";
/// This dash's folder name in the masters store.
const MASTERS_SUB: &str = "amg_mbux_classic";

/// The cockpit anchor on the 4K screen and its envelope in local px (`frame::COCKPIT`): every
/// board coordinate below is a screen px minus the anchor.
const ANCHOR: [f32; 2] = frame::COCKPIT.screen;
const ENVELOPE: [f32; 4] = frame::COCKPIT.envelope;

/// The dials' centres (board: (1486, 1790) and (2354, 1790)), in local px.
const SPEEDO_AT: [f32; 2] = [1486.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
const TACH_AT: [f32; 2] = [2354.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
/// The board draws a dial in the car's own units, where the ring's outer edge was 211; a dial of 225 px
/// is that drawing times this.
const UNIT: f32 = 225.0 / 211.0;

/// The dial faces: the gradient's own radius (the car's units).
const FACE_R: f32 = 205.5;
/// The navy face: a radial gradient whose centre sits up and left, as the light does (offset and
/// radius in [`FACE_R`]).
const FACE_GRADIENT_AT: [f32; 2] = [-0.16, -0.52];
const FACE_GRADIENT_R: f32 = 1.6;
const FACE_NAVY: [(f32, [f32; 3]); 4] = [
    (0.0, hex(0x0E_1F33)),
    (0.4, hex(0x08_1222)),
    (0.8, hex(0x03_060D)),
    (1.0, hex(0x02_0409)),
];
/// A dark wash over the gradient, then the landscape screened over it at this strength.
const FACE_WASH: ([f32; 3], f32) = (hex(0x01_0306), 0.45);
const FACE_LAND: f32 = 0.66;
/// The dark middle under the gear and the speed: black's strength by radius.
const FACE_MIDDLE: [(f32, [f32; 1]); 4] = [(0.0, [0.82]), (0.38, [0.74]), (0.78, [0.12]), (1.0, [0.0])];
/// The clear pane over the upper half (photos 01 and 02): the reflection on it (colour and strength by
/// radius).
const REFLECTION: [(f32, [f32; 4]); 3] = [
    (0.25, rgba(0x9D_B8D6, 0.0)),
    (0.7, rgba(0x9D_B8D6, 0.030)),
    (1.0, rgba(0xA9_C2DC, 0.085)),
];
const REFLECTION_AT: f32 = 8.0;
const REFLECTION_R: f32 = 196.0;
/// The pane ends below in a clear edge that sags towards the middle, where it is lost in the dark
/// (all four dials of photos 01 and 02): how far under the dial's centre it would hang there, how
/// it rises to the rim (`y = SAG - RISE * x * x`), and how wide the edge is (px).
const FOOT_SAG: f32 = 12.3;
const FOOT_RISE: f32 = 3.17e-4;
const FOOT_SOFT: f32 = 1.4;

/// The needle's sprite and the sprite of the light it throws, round the pivot of a needle that points up
/// (px: x, y, width, height). They turn, so their files have two texels per px; the masters have twice
/// as many again.
const NEEDLE_BOX: [f32; 4] = [-8.0, -216.0, 16.0, 136.0];
const GLOW_BOX: [f32; 4] = [-110.0, -236.0, 220.0, 176.0];
const TURNED: f32 = 2.0;
const NEEDLE_SCALE: f32 = 4.0 * TURNED;
const GLOW_SCALE: f32 = 2.0 * TURNED;

/// The picture between the dials (local px: x, y, width, height), and how it softens to nothing at
/// its ends (the board's masks: encoded strength by the share of its height and width). It passes
/// under both dials and the frame, so it only ends where they cover it or where it is black.
const PAGE: [f32; 4] = [1580.0 - ANCHOR[0], 1570.0 - ANCHOR[1], 680.0, 355.0];
const PAGE_DOWN: [(f32, [f32; 1]); 6] = [
    (0.0, [0.0]),
    (0.16, [0.4157]),
    (0.32, [1.0]),
    (0.62, [1.0]),
    (0.82, [0.4784]),
    (1.0, [0.0]),
];
const PAGE_ACROSS: [(f32, [f32; 1]); 4] = [(0.0, [0.0]), (0.22, [1.0]), (0.78, [1.0]), (1.0, [0.0])];

/// The landscape covers the envelope at [`MASTER_SCALE`]; its horizon is this many px below the
/// envelope's top edge (screen y 1702).
const HORIZON: f32 = 187.0;
/// The picture falls to black above and below: the band it fades in over at the top, and where it
/// starts to sink below the horizon and how long that takes (px).
const SKY_FADE: [f32; 2] = [62.0, 122.0];
const FLOOR_FADE: [f32; 2] = [95.0, 150.0];
const FLOOR_POWER: f32 = 0.8;

/// The landscape's generation: the prompt, the seed, how much of the sketch SDXL repaints, and
/// the base size.
const LAND_PROMPT: &str = "wide panoramic photograph of smooth sand dunes at deep blue hour long after sunset, long sweeping dune ridges with crisp wind carved crests, clear empty cloudless sky, smooth gradient from deep navy blue overhead to a pale steel blue glow low along the horizon, cool blue light grazing the dune faces, fine wind ripples in the sand, dark shadowed foreground, minimal, serene, very wide angle, long exposure, ultra detailed, sharp focus";
const LAND_NEGATIVE: &str = "clouds, haze bands, stars, moon, sun, sun disc, people, footprints, tracks, road, path, trees, plants, grass, water, lake, sea, buildings, vehicles, animals, text, watermark, logo, frame, border, orange, red, pink, warm light, daylight, cartoon, painting, blurry, noise, grain, oversaturated";
const LAND_SEED: u64 = 6101;
const LAND_DENOISE: f32 = 0.72;
const LAND_SIZE: (u32, u32) = (1536, 600);
/// Where the horizon lies in the finished picture (share of its height), and the share of its
/// width that is used.
const LAND_HORIZON: f32 = 0.365;
const LAND_USED: f32 = 0.95;
/// The picture's light on the screen: the brightest half per cent of it lands on this luminance,
/// and nothing passes the cap.
const LAND_TOP: f32 = 0.082;
const LAND_TOP_AT: f32 = 0.995;
const LAND_KNEE: f32 = 0.12;
const LAND_CAP: f32 = 0.19;

/// The sketch SDXL paints over: where the last light stands (px across the envelope) and how wide
/// it spreads.
const GLOW_AT: f32 = 640.0;
const GLOW_WIDE: f32 = 430.0;
/// The sketch's exposure.
const SKETCH_GAIN: f32 = 3.2;
/// The seed of the sketch's noise.
const SKETCH_SEED: u32 = 61;

/// One dune of the sketch, far to near.
struct Dune {
    /// Its ridge below the horizon (px), how high its waves are and how long.
    base: f32,
    height: f32,
    period: f32,
    /// Which stretch of the noise it uses.
    seed: u32,
    /// Its body in the dark, the light on its crest, how strong that light is and how far down
    /// the slope it reaches (px).
    body: [f32; 3],
    crest: [f32; 3],
    light: f32,
    fall: f32,
}

const DUNES: [Dune; 4] = [
    Dune {
        base: -7.0,
        height: 13.0,
        period: 190.0,
        seed: 24,
        body: hex(0x0B_1D31),
        crest: hex(0x4A_82AC),
        light: 0.62,
        fall: 24.0,
    },
    Dune {
        base: 9.0,
        height: 21.0,
        period: 260.0,
        seed: 35,
        body: hex(0x05_0E18),
        crest: hex(0x37_698D),
        light: 0.66,
        fall: 34.0,
    },
    Dune {
        base: 34.0,
        height: 25.0,
        period: 330.0,
        seed: 46,
        body: hex(0x03_080F),
        crest: hex(0x23_4C6B),
        light: 0.60,
        fall: 50.0,
    },
    Dune {
        base: 76.0,
        height: 27.0,
        period: 400.0,
        seed: 57,
        body: hex(0x02_050A),
        crest: hex(0x15_3348),
        light: 0.55,
        fall: 80.0,
    },
];

/// How bright a still part may be (linear luminance): the 95th percentile and the peak the build
/// accepts, and the roll-off that keeps its highlights under the peak.
struct Level {
    p95: f32,
    peak: f32,
    knee: f32,
    cap: f32,
    /// What Asset check holds the file to.
    gate: gate::Level,
}

/// The landscape and the faces on their own: they are a ground, so they stay under 0.195 everywhere,
/// which is also the Face light setting's darkest level.
const GROUND: Level = Level {
    p95: 0.195,
    peak: 0.195,
    knee: LAND_KNEE,
    cap: LAND_CAP,
    gate: gate::Level::Normal,
};
/// The plate: a still part's own limits. The metal rolls off on its own first ([`METAL_KNEE`]), so here
/// only what the glass mirrors on top of it can.
const PLATE: Level = Level {
    p95: 0.20,
    peak: 0.35,
    knee: METAL_CAP,
    cap: 0.34,
    gate: gate::Level::Normal,
};
/// The needle and its light move, so they cannot burn in: only a white-hot core is rolled off.
const MOVING: Level = Level {
    p95: 1.0,
    peak: 1.01,
    knee: 0.6,
    cap: 0.98,
    gate: gate::Level::Live,
};
/// The metal's highlights roll off from here towards there, as the film's do on an OLED, and its body
/// keeps the light Cycles gave it. So the frame's lit metal stays at [`METAL_P95`] by itself (Lead ·
/// Design with board v4.0), not only as a small part of a mostly black plate.
const METAL_KNEE: f32 = 0.05;
const METAL_CAP: f32 = 0.235;
const METAL_P95: f32 = 0.195;
/// Metal counts as lit from this luminance on.
const LIT: f32 = 0.002;
/// How much of the picture's light the metal's full shadow takes.
const SHADE: f32 = 0.75;
/// Seed of the ±0.5 LSB dither every runtime file gets before its 8-bit quantise.
const DITHER_SEED: u32 = 0x00A3_C1A5;

// The dials clear each other and the page's picture runs on under both (checked when the crate compiles).
const _: () = {
    assert!(SPEEDO_AT[0] + shape::HOLE < 0.0 && TACH_AT[0] - shape::HOLE > 0.0);
    assert!(PAGE[0] < SPEEDO_AT[0] + shape::HOLE && PAGE[0] + PAGE[2] > TACH_AT[0] - shape::HOLE);
    assert!(GROUND.cap < GROUND.peak && PLATE.cap < PLATE.peak && SHADE <= 1.0);
    assert!(METAL_KNEE < METAL_CAP && METAL_CAP < PLATE.cap);
};

/// An sRGB colour from its hex number (encoded, 0 to 1).
const fn hex(v: u32) -> [f32; 3] {
    [
        ((v >> 16) & 0xFF) as f32 / 255.0,
        ((v >> 8) & 0xFF) as f32 / 255.0,
        (v & 0xFF) as f32 / 255.0,
    ]
}

/// The same with a strength.
const fn rgba(v: u32, a: f32) -> [f32; 4] {
    let c = hex(v);
    [c[0], c[1], c[2], a]
}

/// Builds the landscape, the pictures behind the glass and the four renders of the display, lays them
/// together, measures both plates against their [`Level`], and writes them, the cluster's ledger and
/// the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // ComfyUI first: the landscape, then the pictures composed from it.
    let raw = landscape(ctx, &scratch)?;
    let land = grade(&img::load(&raw)?.to_channels(3));
    let graded = scratch.join("landscape_graded.png");
    img::save_png(&land, &graded, true, true)?;
    let behind = ground(&land);
    let ground_file = scratch.join("ground_master.png");
    img::save_png(&behind, &ground_file, true, true)?;
    let big = image_size(&raw)?;
    let landscape_row = format!(
        "| (no runtime file: it is in both plates) | landscape: still sand dunes in the last blue light, no cloud, no road | {bw}x{bh} | master | comfyui:amg_mbux_classic::landscape (SDXL base 1.0, dpmpp_2m karras 30 steps cfg 6, {sw}x{sh}, painted at denoise {LAND_DENOISE} over the recipe's own sketch, 4x-UltraSharp) seed={LAND_SEED} prompt=\"{LAND_PROMPT}\", then placed (horizon at {HORIZON} of {eh} px), faded to black above and below, and set to luminance {LAND_TOP} at its {q} quantile | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp CC BY-NC-SA 4.0; MIT (asset-forge) | the scene behind both dials and the page. Masters `comfyui/{file}`, `comfyui/{graded}`, and `comfyui/{ground}` with the dials' faces |",
        bw = big.0,
        bh = big.1,
        sw = LAND_SIZE.0,
        sh = LAND_SIZE.1,
        eh = ENVELOPE[3],
        q = LAND_TOP_AT,
        file = file_name(&raw),
        graded = file_name(&graded),
        ground = file_name(&ground_file),
    );
    masters.push((raw, "the landscape as ComfyUI enlarged it".into()));
    masters.push((
        graded,
        "the landscape placed, faded and graded (16-bit, 2 px per 4K px)".into(),
    ));
    masters.push((
        ground_file,
        "the pictures behind the glass: both dial faces and the page (16-bit, 2 px per 4K px)".into(),
    ));
    if let Some(dir) = &ctx.paths.masters {
        for (path, _) in &masters {
            copy_master(dir, "comfyui", path)?;
        }
    }

    // Blender: the display and its light, four pictures of one set of parts, then what turns on it. A
    // picture is box-filtered from its master to its runtime size.
    let mut take = |s: &Scene, down: f32, what: &str| -> Result<Img> {
        let out = s.render(&ctx.paths, &scratch.join(&s.name))?;
        let beauty = out
            .beauty
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("blender", format!("{} has no picture", s.name)))?;
        let im = img::load(&beauty)?.to_channels(4);
        masters.push((beauty, what.to_owned()));
        Ok(img::box_down(&im, down.round() as usize))
    };
    let metal = scene::metal();
    let mut lit = take(
        &metal,
        MASTER_SCALE,
        "the metal, the wells and the satin faces as Cycles rendered them",
    )?;
    img::cap_highlights(&mut lit, METAL_KNEE, METAL_CAP);
    let renders = Renders {
        metal: lit,
        mirror: take(&scene::mirror(), MASTER_SCALE, "what the cover glass mirrors")?,
        on_page: take(
            &scene::shadow(shape::GLASS_TOP, "on_page"),
            MASTER_SCALE,
            "the metal's shadow on the page",
        )?,
        in_wells: take(
            &scene::shadow(shape::FLOOR, "in_wells"),
            MASTER_SCALE,
            "the metal's shadow in the wells",
        )?,
    };
    let frame = frame_p95(&renders);
    if frame > METAL_P95 {
        let what = format!("the frame's metal is too bright (luminance p95 {frame:.3}, limit {METAL_P95})");
        return Err(tool_err("amg_mbux_classic", what));
    }
    let (needle, glow) = (scene::needle(), scene::glow());
    let turning = [
        (
            "needle.png",
            needle_sprite(&take(&needle, NEEDLE_SCALE / TURNED, "the needle, pointing up")?),
            &needle,
            "a needle of glowing acrylic, lit alike from all sides because it turns; it fades out towards the pivot. Its colour, its white core and its shadow are drawn live",
        ),
        (
            "glow.png",
            glow_sprite(&take(
                &glow,
                GLOW_SCALE / TURNED,
                "the light the needle throws on its dial",
            )?),
            &glow,
            "the light the needle throws on the face, the well's wall and the lip over its tip, in white; added to the plate in the needle's colour and turned with it",
        ),
    ];
    let behind = img::box_down(&behind, master_scale());
    let mut rows = vec![landscape_row];
    for (i, (name, framed, use_)) in PLATES.into_iter().enumerate() {
        let im = plate(&behind, &renders, framed);
        let m = write_runtime(&out_dir, name, im, &PLATE, DITHER_SEED + i as u32, dither_faded)?;
        rows.push(format!(
            "| `{name}` | the still picture of the display over the cockpit envelope (sRGB, straight alpha) | {size} | {kb} KB | blender:hero (amg_mbux_classic::scene, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, the film's light and five windows) seed=0 (Cycles seed fixed, not animated), laid together with the pictures behind the glass by asset-forge:amg_mbux_classic::plate and box-filtered to 1:1; the metal's highlights roll off from {METAL_KNEE} towards {METAL_CAP}, so the frame's lit metal on its own is at p95 {frame:.3} (limit {METAL_P95}); {light} | MIT (asset-forge), the landscape as above | {use_}. Masters `hero_{scene}/` and its three neighbours |",
            size = m.size(),
            kb = m.bytes / 1024,
            samples = metal.samples,
            light = m.light(&PLATE),
            scene = metal.name,
        ));
    }
    for (i, (name, im, scene, use_)) in turning.into_iter().enumerate() {
        let m = write_runtime(&out_dir, name, im, &MOVING, DITHER_SEED + 16 + i as u32, dither_faded)?;
        rows.push(format!(
            "| `{name}` | a part that turns, for a needle that points up (sRGB, straight alpha, {TURNED} texels per 4K px) | {size} | {kb} KB | blender:hero (amg_mbux_classic::scene, Cycles {samples} samples, ortho at {scale} px per 4K px) seed=0 (Cycles seed fixed, not animated), box-filtered | MIT (asset-forge) | {use_}. Master `hero_{scene}/` |",
            size = m.size(),
            kb = m.bytes / 1024,
            samples = scene.samples,
            scale = scene.frame.scale,
            scene = scene.name,
        ));
    }

    // Previews beside the masters (the Blender masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // The cluster's own ledger.
    let mut md = String::from(
        "# AmgMbuxClassic assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic` (recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs` with its two modules, hero library `tools/asset-forge/src/hero/`), plates v5 for board v4.0 (`D:\\FH6\\dashes\\amg_mbux_classic\\boards\\v4_0\\`). Every file is a still part of the picture: the hairlines, ticks, numerals, needles, red zone, limiter block, small gauges, page figures and every other readout are the cluster's live vectors, and no figure or letter is in a file. Every file was measured after box-filtering (linear luminance over the pixels with alpha of a half or more), and the build refuses to write one over its limit or with a long face of one even tone (`hero::gate`); highlights roll off under the peak (`img::cap_highlights`), and every file is dithered by up to half an 8-bit step before it is quantised. The cluster draws a fallback for a file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## Masters (`D:\\FH6\\dashes\\amg_mbux_classic\\masters\\` on the FH6 drive, else Google Drive `FH6 WheelDash v2 - 4K Masters/amg_mbux_classic/`)\n\nCopied by `--masters amg_mbux_classic`: the landscape and the composed pictures into `comfyui/`, the Blender renders into `hero_amg_mbux_classic_*/`, and a `*_preview.png` beside each for the tracker.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} ledger rows + ASSETS.md)", rows.len());
    Ok(())
}

/// The masters' px per runtime px.
fn master_scale() -> usize {
    MASTER_SCALE.round().max(1.0) as usize
}

/// An image file's size.
fn image_size(path: &Path) -> Result<(usize, usize)> {
    img::load(path).map(|im| (im.w, im.h))
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// What a runtime file measured when it was written.
struct Written {
    w: usize,
    h: usize,
    bytes: u64,
    p95: f32,
    peak: f32,
}

impl Written {
    fn size(&self) -> String {
        format!("{}x{}", self.w, self.h)
    }

    fn light(&self, level: &Level) -> String {
        format!(
            "luminance p95 {:.3} (limit {}), peak {:.3} (under {}; highlights roll off from {} towards {})",
            self.p95, level.p95, self.peak, level.peak, level.knee, level.cap
        )
    }
}

/// Rolls off the highlights of one runtime file, dithers it, measures it and writes it. A file over its
/// level, or one that Asset check would send back, is refused.
fn write_runtime(
    dir: &Path,
    name: &str,
    mut im: Img,
    level: &Level,
    seed: u32,
    dither: fn(&mut Img, u32),
) -> Result<Written> {
    img::cap_highlights(&mut im, level.knee, level.cap);
    // Last before the 8-bit quantise: the dark grades would otherwise store as contour rings.
    dither(&mut im, seed);
    let (p95, peak) = (luminance_p95(&im), luminance_peak(&im));
    let mut faults = gate::check(&im, level.gate).faults();
    if p95 > level.p95 || peak >= level.peak {
        faults.push(format!(
            "too bright (luminance p95 {p95:.3}, limit {}; peak {peak:.3}, limit {})",
            level.p95, level.peak
        ));
    }
    if !faults.is_empty() {
        return Err(tool_err("amg_mbux_classic", format!("{name}: {}", faults.join("; "))));
    }
    let bytes = img::save_png(&im, &dir.join(name), false, true)?;
    Ok(Written {
        w: im.w,
        h: im.h,
        bytes,
        p95,
        peak,
    })
}

/// Dithers a picture that runs out by its alpha, after that fade. The kit multiplies the 8-bit
/// colour by the alpha and stores the product in 8 bits again, so noise laid before the fade leaves
/// one-level contours where the dark dunes end: straight edges on a black screen. One threshold
/// serves the three channels of a pixel, so that the last level is grain without colour.
fn dither_faded(im: &mut Img, seed: u32) {
    if im.c != 4 {
        return img::dither_8bit(im, seed);
    }
    let w = im.w.max(1);
    for (i, px) in im.data.chunks_exact_mut(4).enumerate() {
        let a = (px[3] * 255.0).round() / 255.0;
        if a <= 0.0 {
            continue;
        }
        let u = img::hash_unit((i % w) as u32, (i / w) as u32, 0, seed);
        for v in px.iter_mut().take(3) {
            let shown = (img::srgb_encode(img::srgb_decode(*v) * a) * 255.0 + u).floor();
            *v = img::srgb_encode(img::srgb_decode(shown / 255.0) / a);
        }
    }
}

/// The relative luminance (linear) of pixel `(x, y)` of a straight-alpha sRGB image.
fn luminance(im: &Img, x: usize, y: usize) -> f32 {
    let ch = |c: usize| im.get(x, y, c.min(im.c.saturating_sub(1)));
    img::luma(ch(0), ch(1), ch(2))
}

/// The highest relative luminance of any pixel with some alpha (or of any pixel, with none).
fn luminance_peak(im: &Img) -> f32 {
    let mut peak = 0.0_f32;
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c <= 3 || im.get(x, y, 3) > 0.0 {
                peak = peak.max(luminance(im, x, y));
            }
        }
    }
    peak
}

/// The 95th percentile of the relative luminance over the pixels with alpha of a half or more.
fn luminance_p95(im: &Img) -> f32 {
    let mut all = Vec::with_capacity(im.w * im.h);
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c <= 3 || im.get(x, y, 3) >= 0.5 {
                all.push(luminance(im, x, y));
            }
        }
    }
    quantile(&mut all, 0.95)
}

/// The `q` quantile of `v` (0 when empty).
fn quantile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)).round() as usize;
    v[i.min(v.len() - 1)]
}

// ---- The landscape -------------------------------------------------------------------------

/// A colour in linear light.
fn linear(c: [f32; 3]) -> [f32; 3] {
    c.map(img::srgb_decode)
}

/// Smooth value noise in -1..1 along a line, one new value every `period` px.
fn noise(x: f32, period: f32, seed: u32) -> f32 {
    let t = (x / period).max(0.0);
    let i = t.floor();
    let f = t - i;
    let f = f * f * (3.0 - 2.0 * f);
    let at = |k: u32| 2.0 * img::hash_unit(k, seed, 0, SKETCH_SEED) - 1.0;
    at(i as u32) * (1.0 - f) + at(i as u32 + 1) * f
}

impl Dune {
    /// Its ridge line at `x` (px across the envelope), in px below the envelope's top edge.
    fn ridge(&self, x: f32) -> f32 {
        let long = noise(x, self.period, self.seed);
        let short = noise(x, self.period * 0.37, self.seed + 11);
        HORIZON + self.base - self.height * (long * 0.75 + short * 0.25)
    }

    /// The ridge's slope at `x`.
    fn slope(&self, x: f32) -> f32 {
        let (a, b) = ((x - 0.5).max(0.0), x + 0.5);
        (self.ridge(b) - self.ridge(a)) / (b - a)
    }
}

/// The sketch SDXL paints over: a clear sky with the last light low on the horizon, and four
/// ranks of dunes whose crests catch it. `w` x `h` px, the envelope centred in it.
fn sketch(w: usize, h: usize) -> Img {
    let s = ENVELOPE[2] / w.max(1) as f32;
    let top = (h as f32 * s - ENVELOPE[3]) * 0.5;
    let ridges: Vec<Vec<(f32, f32)>> = DUNES
        .iter()
        .map(|d| {
            (0..w)
                .map(|i| {
                    let x = (i as f32 + 0.5) * s;
                    (d.ridge(x), d.slope(x))
                })
                .collect()
        })
        .collect();
    let dunes: Vec<([f32; 3], [f32; 3])> = DUNES.iter().map(|d| (linear(d.body), linear(d.crest))).collect();
    let (deep, blue, pale) = (linear(hex(0x0B_2A52)), linear(hex(0x3F_7FB4)), linear(hex(0xCF_E0E8)));
    Img::from_fn(w, h, 3, |i, j| {
        let (x, y) = ((i as f32 + 0.5) * s, (j as f32 + 0.5) * s - top);
        let glow = (-((x - GLOW_AT) / GLOW_WIDE).powi(2)).exp() * 0.82 + 0.18;
        let up = ((HORIZON - y) / 150.0).clamp(0.0, 1.3);
        let sky = [
            (-up * 2.6).exp() * 1.05 * glow,
            (-up * 7.5).exp() * 0.62 * glow,
            (-up * 26.0).exp() * 0.26 * glow,
        ];
        let mut c = [0.0_f32; 4];
        for ch in 0..3 {
            c[ch] = deep[ch] * sky[0] + blue[ch] * sky[1] + pale[ch] * sky[2];
        }
        for ((dune, line), (body, crest)) in DUNES.iter().zip(&ridges).zip(&dunes) {
            let (ridge, slope) = line[i];
            let cover = ((y - ridge) * 1.2 + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            // A face turned to the light catches it, and the light sinks down the slope.
            let face = (0.40 - 3.4 * slope * ((x - GLOW_AT) / 160.0).tanh()).clamp(0.04, 1.0);
            let depth = ((y - ridge) / dune.fall).clamp(0.0, 3.0);
            let lit = (-depth * 3.2).exp() * face * dune.light * glow;
            let dark = (0.35 + 0.65 * glow) * (-depth * 0.55).exp();
            for ch in 0..3 {
                c[ch] = c[ch] * (1.0 - cover) + (body[ch] * dark + crest[ch] * lit) * cover;
            }
        }
        for v in c.iter_mut().take(3) {
            *v = img::srgb_encode(*v * SKETCH_GAIN);
        }
        c[3] = 1.0;
        c
    })
}

/// Makes the landscape: the sketch, SDXL over it, enlarged four times. Cached by its graph and
/// its sketch. Returns the enlarged picture.
fn landscape(ctx: &Ctx, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("landscape.png");
    let drawn = img::encode_png(&sketch(LAND_SIZE.0 as usize, LAND_SIZE.1 as usize), false, true)?;
    let graph = serde_json::to_string(&sdxl::build(&land_job(SKETCH_FILE.into()))).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), &drawn]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui landscape (fresh)");
        return Ok(out);
    }
    println!(
        "  comfyui landscape (SDXL {}x{}, enlarged 4x)",
        LAND_SIZE.0, LAND_SIZE.1
    );
    let comfy = Comfy::connect(&ctx.paths)?;
    let sketch = comfy.upload_image(SKETCH_FILE, &drawn)?;
    let made = comfy.run_retry(&sdxl::build(&land_job(sketch)), Duration::from_secs(900));
    comfy.free();
    let picture = made?
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", "landscape: no image".to_owned()))?;
    img::write_file(&out, &picture)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// The sketch's name in ComfyUI's input folder.
const SKETCH_FILE: &str = "fh6_amg_mbux_classic_sketch.png";

/// The landscape's ComfyUI job over the uploaded `sketch`.
fn land_job(sketch: String) -> Job {
    let mut job = Job::new(LAND_PROMPT, LAND_NEGATIVE, LAND_SEED);
    job.size = LAND_SIZE;
    job.init = Some((sketch, LAND_DENOISE));
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = "fh6_amg_mbux_classic_land".into();
    job
}

/// How much of the picture's light is left at `y` px below the envelope's top edge: none at the
/// top and at the foot, all of it round the horizon.
fn fade(y: f32) -> f32 {
    let sky = smoothstep(SKY_FADE[0], SKY_FADE[1], y);
    let sunk = ((y - HORIZON - FLOOR_FADE[0]) / FLOOR_FADE[1]).clamp(0.0, 1.0);
    sky * (1.0 - sunk.powf(FLOOR_POWER))
}

/// Places the enlarged picture on the envelope with its horizon at [`HORIZON`], lets it fall to
/// black above and below, and sets its light ([`LAND_TOP`], [`LAND_CAP`]). RGB, at
/// [`MASTER_SCALE`].
fn grade(raw: &Img) -> Img {
    let (w, h) = (
        (ENVELOPE[2] * MASTER_SCALE) as usize,
        (ENVELOPE[3] * MASTER_SCALE) as usize,
    );
    // The widest crop of the envelope's shape the picture holds, at most LAND_USED of its width.
    let shape = ENVELOPE[3] / ENVELOPE[2];
    let cw = (raw.w as f32 * LAND_USED).min(raw.h as f32 / shape);
    let ch = cw * shape;
    let x0 = (raw.w as f32 - cw) * 0.5;
    let y0 = (raw.h as f32 * LAND_HORIZON - ch * HORIZON / ENVELOPE[3]).clamp(0.0, (raw.h as f32 - ch).max(0.0));
    let mut land = raw
        .crop(x0 as usize, y0 as usize, cw as usize, ch as usize)
        .resize(w, h, false);
    for (i, px) in land.data.chunks_exact_mut(land.c).enumerate() {
        let k = fade(((i / w) as f32 + 0.5) / MASTER_SCALE);
        for v in px.iter_mut().take(3) {
            *v = img::srgb_decode(*v) * k;
        }
    }
    let mut light: Vec<f32> = land
        .data
        .chunks_exact(land.c)
        .map(|p| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2])
        .collect();
    let gain = LAND_TOP / quantile(&mut light, LAND_TOP_AT).max(1e-4);
    for v in &mut land.data {
        *v = img::srgb_encode(*v * gain);
    }
    img::cap_highlights(&mut land, LAND_KNEE, LAND_CAP);
    land
}

// ---- The pictures on the screen --------------------------------------------------------------

/// The value of a gradient at `t`: straight lines between its stops, flat outside them.
fn ramp<const N: usize>(stops: &[(f32, [f32; N])], t: f32) -> [f32; N] {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return [0.0; N];
    };
    if t <= first.0 {
        return first.1;
    }
    for pair in stops.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        if t < t1 {
            let k = (t - t0) / (t1 - t0);
            return std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k);
        }
    }
    last.1
}

/// Lays `colour` over `under` at strength `a`. The pictures are mixed in encoded sRGB, as the
/// board was, so they match the board that was approved.
fn over(under: &mut [f32; 3], colour: [f32; 3], a: f32) {
    for (v, c) in under.iter_mut().zip(colour) {
        *v += (c - *v) * a;
    }
}

/// The dial face's colour at `(x, y)` from its centre (the car's units), with `land` behind it.
fn face_colour(land: [f32; 3], x: f32, y: f32) -> [f32; 3] {
    let r = x.hypot(y);
    let [gx, gy] = FACE_GRADIENT_AT;
    let mut c = ramp(
        &FACE_NAVY,
        (x - gx * FACE_R).hypot(y - gy * FACE_R) / (FACE_GRADIENT_R * FACE_R),
    );
    over(&mut c, FACE_WASH.0, FACE_WASH.1);
    for (v, l) in c.iter_mut().zip(land) {
        *v += FACE_LAND * l * (1.0 - *v);
    }
    over(&mut c, [0.0; 3], ramp(&FACE_MIDDLE, r / FACE_R)[0]);
    // The pane over the upper half only: a reflection with a clear lower edge.
    let shine = ramp(&REFLECTION, x.hypot(y - REFLECTION_AT) / REFLECTION_R);
    over(&mut c, [shine[0], shine[1], shine[2]], shine[3] * glass_foot(x, y));
    c
}

/// How much of the reflection there is at `(x, y)`: all of it above the glass's lower edge.
fn glass_foot(x: f32, y: f32) -> f32 {
    (0.5 + (FOOT_SAG - FOOT_RISE * x * x - y) * UNIT / FOOT_SOFT).clamp(0.0, 1.0)
}

/// The page's picture at `(x, y)` (local px): the graded landscape between the dials, soft at its ends.
/// The board fades it over black in sRGB, and what that leaves is its light. Its alpha runs out later
/// than its light: so it shows the same over the black plate that covers the car's own dials and over a
/// clear frame, where a half-covered light would show darker.
fn page_colour(land: [f32; 3], x: f32, y: f32) -> [f32; 4] {
    let [x0, y0, w, h] = PAGE;
    let shown = ramp(&PAGE_ACROSS, (x - x0) / w)[0] * ramp(&PAGE_DOWN, (y - y0) / h)[0];
    let cover = 1.0 - (1.0 - shown).powi(4);
    let [r, g, b] = land.map(|v| img::srgb_encode(img::srgb_decode(v * shown) / cover.max(1e-6)));
    [r, g, b, cover]
}

/// How bright the frame's metal is on its own: the 95th percentile of its lit pixels, outside the dials
/// and the open glass.
fn frame_p95(r: &Renders) -> f32 {
    let [x0, y0, ..] = ENVELOPE;
    let mut lit = Vec::new();
    for j in 0..r.metal.h {
        for i in 0..r.metal.w {
            let [dx, dy] = dial_at(x0 + i as f32 + 0.5, y0 + j as f32 + 0.5);
            let metal = r.metal.get(i, j, 3) >= 0.5 && r.mirror.get(i, j, 3) < 0.5;
            let light = luminance(&r.metal, i, j);
            if metal && dx.hypot(dy) > shape::HOLE && light > LIT {
                lit.push(light);
            }
        }
    }
    quantile(&mut lit, 0.95)
}

/// Which dial's well `(x, y)` (local px) may lie in, and where it lies round that dial's centre.
fn dial_at(x: f32, y: f32) -> [f32; 2] {
    let [cx, cy] = if x < 0.0 { SPEEDO_AT } else { TACH_AT };
    [x - cx, y - cy]
}

/// The pictures behind the glass over the whole envelope, at [`MASTER_SCALE`]: each dial's face as far
/// as its well is open, and the page between them.
fn ground(land: &Img) -> Img {
    let [x0, y0, w, h] = ENVELOPE;
    let to = |v: f32| (v * MASTER_SCALE) as usize;
    Img::from_fn(to(w), to(h), 4, |i, j| {
        let (u, v) = (i as f32 + 0.5, j as f32 + 0.5);
        let (x, y) = (x0 + u / MASTER_SCALE, y0 + v / MASTER_SCALE);
        let behind = [0, 1, 2].map(|ch| land.sample(u, v, ch, false));
        let [dx, dy] = dial_at(x, y);
        let well = open_well(dx, dy);
        if well <= 0.0 {
            return page_colour(behind, x, y);
        }
        let [r, g, b] = face_colour(behind, dx / UNIT, dy / UNIT);
        [r, g, b, well]
    })
}

/// How open a well is `(x, y)` px from its dial's centre: 1 over its floor, 0 from its wall outwards.
fn open_well(x: f32, y: f32) -> f32 {
    let foot = shape::well_foot(x.atan2(-y).to_degrees());
    (0.5 + (foot - x.hypot(y)) * MASTER_SCALE).clamp(0.0, 1.0)
}

// ---- The plates --------------------------------------------------------------------------------

/// The runtime files: name, whether the frame and the cover glass are in it, and what draws it.
const PLATES: [(&str, bool, &str); 2] = [
    (
        "plate.png",
        true,
        "the ground of the whole dash with its housing on, under every live line, figure and needle",
    ),
    (
        "plate_open.png",
        false,
        "the same with the housing switched off in the OSD: the dials keep their rims and the page is open",
    ),
];

/// The four pictures Blender takes of the display, box-filtered to 1:1.
struct Renders {
    /// The metal, the wells and the satin faces, over a glass that shows nothing.
    metal: Img,
    /// What the cover glass mirrors; its alpha is where the glass lies open.
    mirror: Img,
    /// The metal's shadow on the page and in the wells (the alpha of each).
    on_page: Img,
    in_wells: Img,
}

/// The light of pixel `(i, j)` of a straight-alpha picture (linear, times its alpha), and the alpha.
fn light_of(im: &Img, i: usize, j: usize) -> ([f32; 3], f32) {
    let a = im.get(i, j, 3);
    ([0, 1, 2].map(|ch| img::srgb_decode(im.get(i, j, ch)) * a), a)
}

/// Lays the display together at 1:1. The metal keeps its light; the pictures behind the glass lie in its
/// shadow, and the glass adds what it mirrors. With `framed` false the housing is off: what lies outside
/// the dials' rims is the open page alone.
fn plate(ground: &Img, r: &Renders, framed: bool) -> Img {
    let [x0, y0, ..] = ENVELOPE;
    Img::from_fn(ground.w, ground.h, 4, |i, j| {
        let [dx, dy] = dial_at(x0 + i as f32 + 0.5, y0 + j as f32 + 0.5);
        let round = (0.5 + shape::HOLE - 0.4 - dx.hypot(dy)).clamp(0.0, 1.0);
        let (metal, cover) = light_of(&r.metal, i, j);
        let (glint, open) = light_of(&r.mirror, i, j);
        let (picture, shown) = light_of(ground, i, j);
        // In a rim's hole the well's own depth has hidden what its wall covers.
        let lit = |shadow: &Img| 1.0 - SHADE * shadow.get(i, j, 3);
        let (light, alpha) = if framed {
            let k = round * lit(&r.in_wells) + (1.0 - round) * open * lit(&r.on_page);
            let light = [0, 1, 2].map(|c| metal[c] + picture[c] * k + glint[c]);
            (light, cover)
        } else {
            let k = round * lit(&r.in_wells) + (1.0 - round);
            let light = [0, 1, 2].map(|c| metal[c] * round + picture[c] * k);
            (light, round + (1.0 - round) * shown)
        };
        let [red, green, blue] = light.map(|v| img::srgb_encode((v / alpha.max(1e-6)).min(1.0)));
        [red, green, blue, alpha]
    })
}

/// The needle fades out towards its pivot over this many px from its inner end, as on the car.
const NEEDLE_FADE: f32 = 60.0;

/// The needle as the kit turns it.
fn needle_sprite(im: &Img) -> Img {
    let [x0, y0, ..] = NEEDLE_BOX;
    Img::from_fn(im.w, im.h, 4, |i, j| {
        let [u, v] = [i, j].map(|k| (k as f32 + 0.5) / TURNED);
        let along = ((x0 + u).hypot(y0 + v) - shape::BLADE[0]) / NEEDLE_FADE;
        let [r, g, b] = [0, 1, 2].map(|c| im.get(i, j, c));
        [r, g, b, im.get(i, j, 3) * along.clamp(0.0, 1.0).powf(1.3)]
    })
}

/// How far the needle's light takes to run out at the ends of its sprite (px).
const GLOW_SOFT: f32 = 26.0;

/// The needle's light as the kit adds it to a dial: it ends at the rim's outer edge and runs out softly at
/// the other ends of its box. Its alpha is its own brightness, so that it covers nothing.
fn glow_sprite(im: &Img) -> Img {
    let [x0, y0, w, h] = GLOW_BOX;
    Img::from_fn(im.w, im.h, 4, |i, j| {
        let [u, v] = [i, j].map(|k| (k as f32 + 0.5) / TURNED);
        let rim = (0.5 + (shape::HOLE - (x0 + u).hypot(y0 + v)) * TURNED).clamp(0.0, 1.0);
        let ends = smoothstep(0.0, GLOW_SOFT, u.min(w - u).min(h - v));
        let light = light_of(im, i, j).0.map(|c| (c * rim * ends).min(1.0));
        let a = img::srgb_encode(light[0].max(light[1]).max(light[2]));
        let [r, g, b] = light.map(|c| img::srgb_encode((c / a.max(1e-6)).min(1.0)));
        [r, g, b, a]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A graded landscape of one flat colour, small enough for a test.
    fn flat_land(v: f32) -> Img {
        Img::from_fn(
            (ENVELOPE[2] * MASTER_SCALE) as usize,
            (ENVELOPE[3] * MASTER_SCALE) as usize,
            3,
            |_, _| [v, v, v, 1.0],
        )
    }

    /// A render of one flat grey and one cover.
    fn sheet(v: f32, a: f32) -> Img {
        Img::from_fn(ENVELOPE[2] as usize, ENVELOPE[3] as usize, 4, |_, _| [v, v, v, a])
    }

    /// The luminance of a picture at a local px, over black.
    fn shown(im: &Img, x: f32, y: f32) -> f32 {
        let [i, j] = [x - ENVELOPE[0], y - ENVELOPE[1]].map(|v| v as usize);
        img::luma(im.get(i, j, 0), im.get(i, j, 1), im.get(i, j, 2)) * im.get(i, j, 3)
    }

    #[test]
    fn everything_sits_where_the_board_draws_it() {
        assert_eq!(SPEEDO_AT, [-434.0, -45.0]);
        assert_eq!(TACH_AT, [434.0, -45.0]);
        assert_eq!(PAGE, [-340.0, -265.0, 680.0, 355.0]);
        let [ex, ey, ew, eh] = ENVELOPE;
        for at in [SPEEDO_AT, TACH_AT] {
            assert!(at[0] - shape::HOLE >= ex && at[0] + shape::HOLE <= ex + ew);
            assert!(at[1] - shape::HOLE >= ey && at[1] + shape::HOLE <= ey + eh);
        }
        assert!(PAGE[1] >= ey && PAGE[1] + PAGE[3] <= ey + eh);
        // Every picture Blender takes has the plate's size, so that a pixel is the same place in all.
        for s in [scene::metal(), scene::mirror(), scene::shadow(shape::FLOOR, "in_wells")] {
            assert_eq!(s.frame.resolution(), (2880, 1120), "{}", s.name);
        }
    }

    /// The page's picture and the wells' lie in the metal's shadow, the glass adds its mirror image, and
    /// the metal keeps its own light.
    #[test]
    fn the_plate_lays_the_pictures_behind_the_glass_in_the_metals_shadow() {
        let behind = sheet(0.4, 1.0);
        let of = |metal: f32, glint: f32, open: f32, page: f32, well: f32| Renders {
            metal: sheet(metal, 1.0),
            mirror: sheet(glint, open),
            on_page: sheet(0.0, page),
            in_wells: sheet(0.0, well),
        };
        let picture = img::srgb_decode(0.4);
        let (page, well) = ([0.0, 0.0], [SPEEDO_AT[0] + 30.0, SPEEDO_AT[1]]);
        let at = |r: &Renders, framed: bool, [x, y]: [f32; 2]| shown(&plate(&behind, r, framed), x, y);
        let near = |a: f32, b: f32| (a - b).abs() < 2e-3;
        // Open glass in full light, then in half and in full shadow.
        for shade in [0.0, 0.5, 1.0] {
            let r = of(0.0, 0.0, 1.0, shade, 0.0);
            assert!(near(at(&r, true, page), picture * (1.0 - SHADE * shade)), "{shade}");
            assert!(near(at(&r, true, well), picture), "{shade}");
            let r = of(0.0, 0.0, 1.0, 0.0, shade);
            assert!(near(at(&r, true, page), picture), "{shade}");
            assert!(near(at(&r, true, well), picture * (1.0 - SHADE * shade)), "{shade}");
        }
        // Where metal hides the glass there is only the metal.
        assert!(near(
            at(&of(0.3, 0.0, 0.0, 0.0, 0.0), true, page),
            img::srgb_decode(0.3)
        ));
        // A pane on the glass adds its light.
        let both = at(&of(0.0, 0.2, 1.0, 0.0, 0.0), true, page);
        assert!(near(both, picture + img::srgb_decode(0.2)), "{both}");
    }

    /// With the housing off the page shows nothing of the frame, the glass or the shadow, and the dials
    /// look the same as with it on.
    #[test]
    fn with_the_housing_off_the_dials_stand_alone_on_the_open_page() {
        let behind = Img::from_fn(ENVELOPE[2] as usize, ENVELOPE[3] as usize, 4, |i, _| {
            let shown = if (400..1040).contains(&i) { 0.5 } else { 0.0 };
            [0.4, 0.4, 0.4, shown]
        });
        let r = Renders {
            metal: sheet(0.3, 1.0),
            // The glass has a hole for each dial.
            mirror: Img::from_fn(ENVELOPE[2] as usize, ENVELOPE[3] as usize, 4, |i, j| {
                let [dx, dy] = dial_at(ENVELOPE[0] + i as f32, ENVELOPE[1] + j as f32);
                let open = if dx.hypot(dy) > shape::HOLE { 1.0 } else { 0.0 };
                [0.2, 0.2, 0.2, open]
            }),
            on_page: sheet(0.0, 1.0),
            in_wells: sheet(0.0, 0.3),
        };
        let (on, off) = (plate(&behind, &r, true), plate(&behind, &r, false));
        let alpha = |im: &Img, x: f32, y: f32| im.get((x - ENVELOPE[0]) as usize, (y - ENVELOPE[1]) as usize, 3);
        // Outside the envelope's shape and the dials there is nothing, on the page the picture alone.
        assert_eq!(alpha(&off, 0.0, 0.0), 0.5);
        assert!((shown(&off, 0.0, 0.0) - img::srgb_decode(0.4) * 0.5).abs() < 2e-3);
        assert_eq!(alpha(&off, 700.0, 200.0), 0.0);
        assert_eq!(alpha(&on, 0.0, 0.0), 1.0);
        for at in [SPEEDO_AT, TACH_AT] {
            for (dx, dy) in [(0.0, 0.0), (150.0, -120.0), (0.0, -shape::HOLE + 2.0)] {
                let [x, y] = [at[0] + dx, at[1] + dy];
                assert_eq!(alpha(&off, x, y), 1.0, "{x} {y}");
                assert!((shown(&off, x, y) - shown(&on, x, y)).abs() < 1e-4, "{x} {y}");
            }
        }
    }

    /// The needle's light covers nothing, ends with the rim, and shows as much as the render had.
    #[test]
    fn the_needles_light_ends_with_the_rim() {
        let [x0, y0, w, h] = GLOW_BOX;
        let size = [w, h].map(|v| (v * TURNED) as usize);
        let im = glow_sprite(&Img::from_fn(size[0], size[1], 4, |_, _| [0.5, 0.1, 0.1, 1.0]));
        let at = |x: f32, y: f32| {
            let [i, j] = [x - x0, y - y0].map(|v| (v * TURNED) as usize);
            let a = im.get(i, j, 3);
            (img::srgb_decode(im.get(i, j, 0)) * a, a)
        };
        assert!((at(0.0, -200.0).0 - img::srgb_decode(0.5)).abs() < 2e-3);
        assert!((at(0.0, -shape::HOLE + 1.0).0 - img::srgb_decode(0.5)).abs() < 2e-3);
        assert_eq!(at(0.0, -shape::HOLE - 1.0), (0.0, 0.0));
        for (x, y) in [(x0 + 0.5, -180.0), (x0 + w - 1.0, -180.0), (0.0, y0 + h - 1.0)] {
            assert!(at(x, y).0 < 2e-3, "{x} {y}: {:?}", at(x, y));
        }
        // The needle is whole at its tip and gone at its inner end.
        let [_, ny, nw, nh] = NEEDLE_BOX;
        let size = [nw, nh].map(|v| (v * TURNED) as usize);
        let needle = needle_sprite(&Img::from_fn(size[0], size[1], 4, |_, _| [0.4, 0.4, 0.4, 1.0]));
        let cover = |r: f32| needle.get(size[0] / 2, ((-r - ny) * TURNED) as usize, 3);
        assert!(cover(shape::BLADE[1]) == 1.0 && cover(shape::BLADE[0] - 1.0) == 0.0);
        assert!((0.3..0.5).contains(&cover(shape::BLADE[0] + 0.5 * NEEDLE_FADE)));
        // The needle's sprite holds the whole blade and a clear edge round it.
        let [nx, ny, nw, nh] = NEEDLE_BOX;
        assert!(nx < -6.0 && nx + nw > 6.0 && ny < -shape::BLADE[1] - 4.0 && ny + nh > -shape::BLADE[0] + 2.0);
    }

    #[test]
    fn a_dial_face_is_dark_in_the_middle_and_clear_at_its_rim() {
        let at = |x: f32, y: f32, land: f32| {
            let c = face_colour([land; 3], x, y);
            img::luma(c[0], c[1], c[2])
        };
        // The middle hides the landscape, so the gear and the speed stand on near black.
        assert!(at(0.0, 60.0, 0.45) < 0.02, "{}", at(0.0, 60.0, 0.45));
        assert!(at(0.0, 60.0, 0.45) < at(-150.0, 60.0, 0.45));
        // The landscape shows between the numerals and the rim.
        assert!(at(-150.0, 30.0, 0.45) > at(-150.0, 30.0, 0.0) + 0.01);
        // The glass reflects above the middle only.
        assert!(at(0.0, -150.0, 0.0) > at(0.0, 150.0, 0.0));
    }

    /// The car's glass ends in a clear edge at both sides: 1.2 to 3.9 times the light just above it
    /// (photos 01 and 02), and is lost in the dark of the middle.
    #[test]
    fn the_glass_ends_in_a_clear_edge_that_sags_to_the_middle() {
        let light = |x: f32, y: f32| {
            let [r, g, b] = face_colour([0.1; 3], x, y);
            img::luma(r, g, b)
        };
        let foot = |x: f32| FOOT_SAG - FOOT_RISE * x * x;
        for x in [-190.0, -170.0, -150.0, 150.0, 170.0, 190.0] {
            let (above, below) = (light(x, foot(x) - 2.0), light(x, foot(x) + 2.0));
            assert!((1.3..=3.9).contains(&(above / below)), "at {x}: {above} over {below}");
        }
        for x in [0.0, 25.0, 45.0] {
            let step = light(x, foot(x) - 2.0) - light(x, foot(x) + 2.0);
            assert!(step.abs() < 4e-4, "the edge shows in the middle, at {x}: {step}");
        }
    }

    #[test]
    fn a_well_shows_its_face_and_nothing_round_it() {
        let im = ground(&flat_land(0.3));
        assert_eq!((im.w, im.h), (2880, 1120));
        let at = |x: f32, y: f32, ch: usize| {
            let [i, j] = [x - ENVELOPE[0], y - ENVELOPE[1]].map(|v| (v * MASTER_SCALE) as usize);
            im.get(i, j, ch)
        };
        for [cx, cy] in [SPEEDO_AT, TACH_AT] {
            assert_eq!(at(cx, cy, 3), 1.0);
            // The face reaches the wall's foot at the top, where the gauge does not stand in the way.
            assert_eq!(at(cx, cy - shape::well_foot(0.0) + 1.0, 3), 1.0);
        }
        // Under the outer half of a rim the page would lie: it is hidden there, and black at the far side.
        assert_eq!(at(SPEEDO_AT[0] - shape::HOLE - 4.0, SPEEDO_AT[1], 3), 0.0);
    }

    #[test]
    fn the_pages_picture_is_open_and_soft_at_its_ends() {
        let [px, py, pw, ph] = PAGE;
        let at = |x: f32, y: f32| page_colour([0.4; 3], px + x * pw, py + y * ph);
        for (x, y) in [(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0), (-0.2, 0.5), (0.5, 1.3)] {
            assert!(at(x, y)[3] < 0.008, "an edge at {x}, {y}");
        }
        assert_eq!(at(0.5, 0.5)[3], 1.0);
        // The board's fade, over the plate in the game and over a clear frame.
        for (x, y, shown) in [
            (0.5, 0.5, 1.0),
            (0.5, 0.16, 0.4157),
            (0.5, 0.82, 0.4784),
            (0.11, 0.5, 0.5),
        ] {
            let [r, _, _, a] = at(x, y);
            let light = img::srgb_decode(r) * a;
            let (plate, clear) = (img::srgb_encode(light), img::srgb_encode(light / a) * a);
            assert!((plate - 0.4 * shown).abs() < 2e-3, "{x} {y}: {plate}");
            assert!((clear - 0.4 * shown).abs() < 0.012, "{x} {y}: {clear}");
        }
        // No step anywhere along its middle row and column.
        for i in 1..1360 {
            let step = |k: i32| at(k as f32 / 1360.0, 0.5)[3];
            assert!((step(i) - step(i - 1)).abs() < 0.02);
        }
        for j in 1..710 {
            let step = |k: i32| at(0.5, k as f32 / 710.0)[3];
            assert!((step(j) - step(j - 1)).abs() < 0.03);
        }
    }

    #[test]
    fn the_pages_picture_runs_out_as_grain_and_not_in_steps() {
        // A dark dune of one and a half levels whose alpha falls to nothing over 120 rows.
        let dark = 1.5 / 255.0;
        let dune = || Img::from_fn(600, 120, 4, |_, y| [dark, dark, dark, 1.0 - y as f32 / 120.0]);
        // What the kit shows over black, row by row, and its largest step from one row to the next.
        let shown = |im: &Img, x: usize, y: usize| {
            let eight = |ch: usize| (im.get(x, y, ch) * 255.0).round() / 255.0;
            (img::srgb_encode(img::srgb_decode(eight(1)) * eight(3)) * 255.0).round()
        };
        let step = |im: &Img| {
            let row = |y: usize| (0..im.w).map(|x| shown(im, x, y)).sum::<f32>() / im.w as f32;
            (1..im.h).map(|y| (row(y) - row(y - 1)).abs()).fold(0.0, f32::max)
        };
        let (mut before, mut after) = (dune(), dune());
        img::dither_8bit(&mut before, 5);
        dither_faded(&mut after, 5);
        assert!(step(&before) > 0.35, "{}", step(&before));
        assert!(step(&after) < 0.2, "{}", step(&after));
        // The light stays the same.
        let sum = |im: &Img| {
            (0..im.h)
                .map(|y| (0..im.w).map(|x| shown(im, x, y)).sum::<f32>())
                .sum::<f32>()
        };
        assert!(
            (sum(&after) / (600.0 * 120.0 * 0.756) - 1.0).abs() < 0.03,
            "{}",
            sum(&after)
        );
        // Without alpha it is the plain dither.
        let flat = Img::from_fn(8, 8, 3, |_, _| [dark, dark, dark, 1.0]);
        let (mut a, mut b) = (flat.clone(), flat);
        dither_faded(&mut a, 5);
        img::dither_8bit(&mut b, 5);
        assert_eq!(a.data, b.data);
    }

    #[test]
    fn the_landscape_is_dark_above_and_below_and_stays_under_its_cap() {
        assert_eq!(fade(0.0), 0.0);
        assert!((fade(HORIZON) - 1.0).abs() < 1e-5);
        assert!(fade(HORIZON + FLOOR_FADE[0] + FLOOR_FADE[1]).abs() < 1e-5);
        assert!(fade(ENVELOPE[3]) <= 0.0);
        // Graded from the sketch itself: the light lies at the horizon, the top half per cent sits
        // on its level, and no pixel passes the still parts' limit.
        let raw = sketch(480, 188);
        let land = grade(&raw);
        assert_eq!((land.w, land.h, land.c), (2880, 1120, 3));
        let row = |y: f32| {
            let j = (y * MASTER_SCALE) as usize;
            (0..land.w).map(|i| luminance(&land, i, j)).sum::<f32>() / land.w as f32
        };
        assert!(
            row(HORIZON - 14.0) > 4.0 * row(80.0),
            "the sky brightens to the horizon"
        );
        assert!(row(HORIZON - 14.0) > 4.0 * row(330.0), "the foreground is dark");
        assert!(luminance_peak(&land) < GROUND.peak, "{}", luminance_peak(&land));
        assert!(luminance_peak(&land) > LAND_TOP);
    }

    #[test]
    fn the_sketch_has_no_seam_in_its_ridges() {
        for d in &DUNES {
            for i in 0..1439 {
                let (a, b) = (d.ridge(i as f32), d.ridge(i as f32 + 1.0));
                assert!((a - b).abs() < 1.5, "a step of {} at {i}", b - a);
                assert!((a - HORIZON - d.base).abs() <= d.height + 1e-3);
            }
        }
    }

    #[test]
    fn the_landscape_job_is_one_wide_picture_over_the_sketch() {
        let job = land_job("sketch.png".into());
        assert_eq!(job.size.0 % 8 + job.size.1 % 8, 0);
        let shape = job.size.1 as f32 / job.size.0 as f32;
        assert!(
            shape >= ENVELOPE[3] / ENVELOPE[2],
            "the picture is too low for the envelope"
        );
        assert_eq!(job.init, Some(("sketch.png".to_owned(), LAND_DENOISE)));
        assert_eq!(job.upscale.as_deref(), Some(crate::paths::UPSCALER));
        for word in ["cloud", "road", "people", "text"] {
            assert!(LAND_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn a_plate_that_is_too_bright_or_one_even_grey_is_refused() {
        let dir = std::env::temp_dir().join("fh6-forge-amc-gate");
        std::fs::create_dir_all(&dir).expect("a folder for the test");
        // Light that runs over the part, `top` at its brightest (sRGB).
        let lit = |top: f32| {
            Img::from_fn(200, 60, 4, |x, _| {
                let v = top * (0.2 + 0.8 * (x as f32 / 200.0).powi(3));
                [v, v, v, 1.0]
            })
        };
        let write = |name: &str, im: Img, level: &Level| write_runtime(&dir, name, im, level, 1, dither_faded);
        let ok = write("a.png", lit(0.5), &PLATE).expect("in range");
        assert!(ok.p95 <= PLATE.p95 && ok.peak < PLATE.peak && ok.size() == "200x60");
        // A white glint rolls off under the peak, but a part that is bright all over does not pass.
        assert!(write("b.png", lit(1.0), &PLATE).is_err());
        // A level whose roll-off lies over its own limit refuses the file.
        let loose = Level { cap: 0.6, ..PLATE };
        assert!(write("c.png", lit(0.9), &loose).is_err());
        // One even grey is no metal, however dark it is.
        let grey = Img::from_fn(200, 60, 4, |_, _| [0.35, 0.35, 0.35, 1.0]);
        assert!(write("d.png", grey, &PLATE).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_frames_metal_is_measured_without_the_dials_the_glass_and_the_dark() {
        let [x0, y0, w, h] = ENVELOPE;
        let (w, h) = (w as usize, h as usize);
        // White over both dials and the open glass (the envelope's lower half), nothing in its first
        // rows, and the frame's own light everywhere else.
        let own = 0.45;
        let open = |j: usize| j >= h / 2;
        let metal = Img::from_fn(w, h, 4, |i, j| {
            let [dx, dy] = dial_at(x0 + i as f32 + 0.5, y0 + j as f32 + 0.5);
            let v = match j {
                _ if open(j) || dx.hypot(dy) <= shape::HOLE => 1.0,
                0..=4 => 0.0,
                _ => own,
            };
            [v, v, v, 1.0]
        });
        let none = || Img::from_fn(1, 1, 4, |_, _| [0.0; 4]);
        let renders = Renders {
            metal,
            mirror: Img::from_fn(w, h, 4, |_, j| [0.0, 0.0, 0.0, f32::from(u8::from(open(j)))]),
            on_page: none(),
            in_wells: none(),
        };
        assert!((frame_p95(&renders) - img::srgb_decode(own)).abs() < 1e-3);
    }

    #[test]
    fn the_brightness_gate_measures_the_covered_pixels() {
        let im = Img::from_fn(40, 20, 4, |x, _| {
            if x < 20 {
                [1.0, 1.0, 1.0, 0.0]
            } else {
                [0.5, 0.5, 0.5, 1.0]
            }
        });
        assert!((luminance_p95(&im) - img::srgb_decode(0.5)).abs() < 1e-3);
        assert!((luminance_peak(&im) - img::srgb_decode(0.5)).abs() < 1e-3);
        assert_eq!(quantile(&mut [3.0, 1.0, 2.0], 0.5), 2.0);
        assert_eq!(quantile(&mut [], 0.95), 0.0);
    }
}
