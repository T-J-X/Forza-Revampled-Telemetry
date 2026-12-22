//! AmgMbuxClassic's bespoke assets, plates v4 (`assets/clusters/amg_mbux_classic/`, ledger
//! `assets/clusters/amg_mbux_classic/ASSETS.md`), for board v3.5
//! (`D:\FH6\dashes\amg_mbux_classic\boards\v3_5\`, generator `gen5.mjs.txt`). The AMG MBUX
//! "Classic" style is a picture on a screen, so the plates are the still parts of that picture,
//! measured off photos 01, 02 and 05 of `research\references\`:
//!
//! - **The ring (`ring_*`, Blender):** the thin polished ring round each dial, one plate for
//!   both. It is 5 px wide across the top, 1.5 px at the sides, and open at the bottom, where the
//!   small gauge sits ([`ring_width`], [`RING_END`]). One swept piece of polished chrome with a
//!   crowned face and a bevel at each edge ([`ring_slope`]), lit by a run of soft lights at the
//!   kit's key azimuth ([`ring_rig`]), so its light falls away from the top left as in the photos.
//! - **The dial faces (`face_speedo.png`, `face_tach.png`):** the board's navy gradient, the
//!   landscape behind it, the dark middle the figures stand on, and the clear glass over the
//!   upper half ([`face_plate`]).
//! - **The page's picture (`page_land.png`):** the same landscape in the window between the dials.
//! - **The landscape (ComfyUI):** still sand dunes in the last blue light, no cloud and no road,
//!   so it is another place than Superscreen's and Supersport's. SDXL paints over a sketch that
//!   this recipe draws ([`sketch`]), `4x-UltraSharp` enlarges it, and [`grade`] sets its light and
//!   lets it fall to black above and below. One picture runs behind all three windows.
//! - **The page's frame (`page_*`, Blender):** the rounded glass frame of the centre page, as in
//!   plates v3.
//!
//! Nothing live is baked: no numeral, tick, hairline, needle, red zone, gauge, label or glow.
//!
//! Brightness: every file is measured after it is box-filtered, and the build refuses to write one
//! over its [`Level`]. The faces, the picture and the frame stay under the 0.20 cap for still
//! parts. The ring is drawn at the car's own brightness (Lead · Design, 2026-12-22 07:48: "ring
//! 0.68, constant, with Face light"): its highlights stay under 0.75, and the Face light setting
//! dims the plate as a whole.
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
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::{Passes, Scene};
use crate::img::{self, smoothstep, Img};
use crate::ledger::fingerprint;
use crate::recipes::porsche_analog::{
    file_name, key_azimuth, note_data_masters, MASTER_SCALE, SPRITE_SAMPLES, TUBE_SAMPLES,
};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_classic";
/// This dash's folder name in the masters store.
const MASTERS_SUB: &str = "amg_mbux_classic";

/// The cockpit anchor on the 4K screen and its envelope in local px (`frame::COCKPIT`): every
/// board coordinate below is a screen px minus the anchor.
const ANCHOR: [f32; 2] = frame::COCKPIT.screen;
const ENVELOPE: [f32; 4] = frame::COCKPIT.envelope;

/// The dials' centres (board v3.5: (1486, 1790) and (2354, 1790)), in local px.
const SPEEDO_AT: [f32; 2] = [1486.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
const TACH_AT: [f32; 2] = [2354.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
/// The board draws a dial in the car's own units, where the ring's outer edge is 211; a dial of
/// 225 px is that drawing times this.
const UNIT: f32 = RING_OUT / 211.0;

/// The ring's outer edge (px).
const RING_OUT: f32 = 225.0;
/// The ring is open at the bottom: it ends this many degrees either side of 12 o'clock.
const RING_END: f32 = 146.4;
/// Degrees between two stations along the ring, points across it, and how high it stands over the
/// dial plane (px).
const RING_STEP: f32 = 0.5;
const RING_ROWS: usize = 26;
const RING_LIFT: f32 = 10.0;
/// The ring's roughness: polished, but soft enough that its highlight is a gradient and no line.
const RING_ROUGH: f32 = 0.16;
/// The ring's sprite side: the ring plus a margin each side (px).
const RING_SPRITE: f32 = 2.0 * (RING_OUT + MARGIN);
/// Empty margin round the hardware in its sprite (px).
const MARGIN: f32 = 8.0;

/// The centre of the ring's run of lights (degrees clockwise from 3 o'clock on screen), their
/// elevation and distance. [`Scene::rigs`] turns every light by the first one's azimuth, so the
/// light at the kit's rest azimuth (-135) comes first.
const RING_KEY_AZ: f32 = -115.0;
const RING_KEY_EL: f32 = 38.0;
const RING_LIGHT_DIST: f32 = 2.2 * ENVELOPE[2];
/// The run: degrees from its centre, and power. Two neighbours are 20 degrees apart.
const RING_KEYS: [(&str, f32, f32); 6] = [
    ("key0", -20.0, 0.052),
    ("key1", -40.0, 0.020),
    ("key2", 0.0, 0.074),
    ("key3", 20.0, 0.074),
    ("key4", 40.0, 0.060),
    ("key5", 60.0, 0.028),
];
/// Low lights that lift the ring's dark sides and its two ends: azimuth, width (share of the
/// distance) and power.
const RING_LOWS: [(&str, f32, f32, f32); 5] = [
    ("low0", 60.0, 1.3, 0.010),
    ("low1", 120.0, 1.3, 0.010),
    ("low2", RING_KEY_AZ, 1.2, 0.050),
    ("low3", 0.0, 1.2, 0.008),
    ("low4", 180.0, 1.2, 0.008),
];
/// The ring's studio world.
const RING_WORLD: f32 = 0.012;

/// The dial faces, in the car's units: the disc the picture is clipped to, the gradient's own
/// radius, and the black ground that reaches under the ring's thinnest part, so nothing behind the
/// cluster shows between the face and the ring.
const FACE_CLIP: f32 = 205.0;
const FACE_R: f32 = 205.5;
const FACE_GROUND: f32 = 210.0;
/// The faces' sprite side (px).
const FACE_SPRITE: f32 = 452.0;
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
/// The glass over the face: its inner radius, its wall's outer radius, how far the wall's ends are
/// rounded, and the reflection (colour and strength by radius) with its soft lower edge.
const GLASS_IN: f32 = 196.2;
const GLASS_OUT: f32 = 203.4;
const GLASS_END: [f32; 2] = [6.0, 7.0];
const REFLECTION: [(f32, [f32; 4]); 3] = [
    (0.25, rgba(0x9D_B8D6, 0.0)),
    (0.7, rgba(0x9D_B8D6, 0.030)),
    (1.0, rgba(0xA9_C2DC, 0.085)),
];
const REFLECTION_AT: f32 = 8.0;
const REFLECTION_R: f32 = 196.0;
const REFLECTION_EDGE: [(f32, [f32; 1]); 4] = [(0.0, [1.0]), (0.35, [0.7686]), (0.7, [0.2902]), (1.0, [0.0])];
const REFLECTION_EDGE_Y: [f32; 2] = [-46.0, 24.0];
const GLASS_WALL: ([f32; 3], f32) = (hex(0xA9_C2DC), 0.12);
/// The bright line on the wall's inner edge: radius, width, colour, strength.
const GLASS_LINE: (f32, f32, [f32; 3], f32) = (196.7, 1.2, hex(0xC6_D8EA), 0.13);

/// The centre page (board: x 1730..2110, y 1640..1900, corner R 20) in local px `(x, y, w, h)`,
/// and its glass edge: the edge's width and height, the width of its flat land, and the segments
/// per corner.
const PAGE: [f32; 4] = [1730.0 - ANCHOR[0], 1640.0 - ANCHOR[1], 380.0, 260.0];
const PAGE_R: f32 = 20.0;
const PAGE_EDGE_W: f32 = 6.0;
const PAGE_EDGE_H: f32 = 3.0;
const PAGE_LAND_W: f32 = 2.4;
const PAGE_SEGS: usize = 8;
/// The window inside the frame that shows the landscape, and its corner radius.
const WINDOW: [f32; 4] = [PAGE[0] + 3.0, PAGE[1] + 3.0, 374.0, 254.0];
const WINDOW_R: f32 = 18.0;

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
const LAND_HORIZON: f32 = 0.339;
const LAND_USED: f32 = 1.0;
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
}

/// The cap for still parts (Tools · Asset check A10).
const STILL: Level = Level {
    p95: 0.2,
    peak: 0.35,
    knee: 0.2,
    cap: 0.34,
};
/// The landscape and the faces: they are a ground, so they stay under 0.195 everywhere, which is
/// also the Face light setting's darkest level.
const GROUND: Level = Level {
    p95: 0.195,
    peak: 0.195,
    knee: LAND_KNEE,
    cap: LAND_CAP,
};
/// The ring, at the car's own brightness (Lead · Design, 2026-12-22 07:48).
const RING: Level = Level {
    p95: 0.75,
    peak: 0.75,
    knee: 0.45,
    cap: 0.74,
};
/// The ring must be bright too: its 95th percentile is at least this.
const RING_P95_MIN: f32 = 0.45;
/// Seed of the ±0.5 LSB dither every runtime file gets before its 8-bit quantise.
const DITHER_SEED: u32 = 0x00A3_C1A5;

/// The page frame's studio: the hero rig sized to the cockpit envelope and aimed at its centre,
/// with its overhead skies at [`SKY_SHARE`], its world at [`HDRI_SHARE`] and every light then at
/// [`PLATE_POWER`].
const STUDIO_SPAN: f32 = ENVELOPE[2];
const STUDIO_AT: [f32; 2] = [ENVELOPE[0] + ENVELOPE[2] * 0.5, ENVELOPE[1] + ENVELOPE[3] * 0.5];
const PLATE_POWER: f32 = 0.3;
const SKY_SHARE: f32 = 0.35;
const HDRI_SHARE: f32 = 0.5;

// The dials clear the page's frame, the ring ends short of the small gauge (147.2 degrees), the
// face fits its sprite and reaches under the ring, and the window sits inside the frame (checked
// when the crate compiles).
const _: () = {
    assert!(SPEEDO_AT[0] + RING_OUT < PAGE[0] - PAGE_EDGE_W * 0.5);
    assert!(TACH_AT[0] - RING_OUT > PAGE[0] + PAGE[2] + PAGE_EDGE_W * 0.5);
    assert!(RING_END < 147.2);
    assert!(FACE_CLIP < FACE_R && FACE_R < FACE_GROUND && FACE_GROUND * UNIT < FACE_SPRITE * 0.5);
    assert!(GLASS_IN < GLASS_OUT && GLASS_OUT < FACE_CLIP);
    assert!(PAGE_LAND_W < PAGE_EDGE_W);
    assert!(WINDOW[2] <= PAGE[2] - PAGE_EDGE_W && WINDOW[3] <= PAGE[3] - PAGE_EDGE_W);
    assert!(GROUND.cap < GROUND.peak && STILL.cap < STILL.peak && RING.cap < RING.peak);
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

/// One Blender job: the file stem, the scene, what it is, how the cluster uses it, how bright it
/// may be, and the least its 95th percentile may be.
struct Plate {
    stem: &'static str,
    scene: Scene,
    what: String,
    used: &'static str,
    level: Level,
    at_least: f32,
}

/// One still picture composed from the landscape, at [`MASTER_SCALE`].
struct Picture {
    stem: &'static str,
    master: Img,
    what: String,
    used: &'static str,
}

/// How the cluster draws the ring.
const RING_USE: &str = "drawn over each dial at its centre; the cluster cross-fades the azimuths with the virtual light and scales the plate with the Face light setting";
/// How the cluster draws the page's frame.
const FRAME_USE: &str = "drawn at full strength over the page's picture at its frame's rect; the cluster cross-fades the azimuths with the virtual light";
/// How the cluster draws a dial face.
const FACE_USE: &str = "the ground of the dial, under the live hairlines, ticks, numerals, needle and figures";
/// How the cluster draws the page's picture.
const PAGE_USE: &str = "the ground of the centre page, under its live menu or trip figures";

/// Builds the landscape and the pictures made from it, then the ring and the page's frame,
/// measures every runtime file against its [`Level`], and writes the runtime files, the cluster's
/// ledger and the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // ComfyUI first: the landscape, then the still pictures composed from it.
    let raw = landscape(ctx, &scratch)?;
    let land = grade(&img::load(&raw)?.to_channels(3));
    let graded = scratch.join("landscape_graded.png");
    img::save_png(&land, &graded, true, true)?;
    let big = image_size(&raw)?;
    rows.push(format!(
        "| (no runtime file: it is in the three pictures below) | landscape: still sand dunes in the last blue light, no cloud, no road | {bw}x{bh} | master | comfyui:amg_mbux_classic::landscape (SDXL base 1.0, dpmpp_2m karras 30 steps cfg 6, {sw}x{sh}, painted at denoise {LAND_DENOISE} over the recipe's own sketch, 4x-UltraSharp) seed={LAND_SEED} prompt=\"{LAND_PROMPT}\", then placed (horizon at {HORIZON} of {eh} px), faded to black above and below, and set to luminance {LAND_TOP} at its {q} quantile | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp CC BY-NC-SA 4.0; MIT (asset-forge) | the scene behind both dials and the page. Masters `comfyui/{file}`, `comfyui/{graded}` |",
        bw = big.0,
        bh = big.1,
        sw = LAND_SIZE.0,
        sh = LAND_SIZE.1,
        eh = ENVELOPE[3],
        q = LAND_TOP_AT,
        file = file_name(&raw),
        graded = file_name(&graded),
    ));
    masters.push((raw, "the landscape as ComfyUI enlarged it".into()));
    masters.push((
        graded,
        "the landscape placed, faded and graded (16-bit, 2 px per 4K px)".into(),
    ));
    for (i, picture) in pictures(&land).into_iter().enumerate() {
        let master = scratch.join(format!("{}_master.png", picture.stem));
        img::save_png(&picture.master, &master, true, true)?;
        let name = format!("{}.png", picture.stem);
        let small = img::box_down(&picture.master, master_scale());
        let m = write_runtime(&out_dir, &name, small, &GROUND, 0.0, DITHER_SEED + 16 + i as u32)?;
        rows.push(format!(
            "| `{name}` | {what} (sRGB, straight alpha) | {size} | {kb} KB | asset-forge:amg_mbux_classic::pictures from the landscape above, box-filtered from {MASTER_SCALE} px per 4K px; {light} | as the landscape | {used}. Master `comfyui/{file}` |",
            what = picture.what,
            size = m.size(),
            kb = m.bytes / 1024,
            light = m.light(&GROUND),
            used = picture.used,
            file = file_name(&master),
        ));
        masters.push((master, picture.what));
    }
    if let Some(dir) = &ctx.paths.masters {
        for (path, _) in &masters {
            copy_master(dir, "comfyui", path)?;
        }
    }

    // Blender: the ring and the page's frame, three key azimuths each.
    for plate in plates() {
        let scene = &plate.scene;
        let out = scene.render(&ctx.paths, &scratch.join(plate.stem))?;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{}_{i}.png", plate.stem);
            let small = img::box_down(&img::load(beauty)?, master_scale());
            let m = write_runtime(
                &out_dir,
                &name,
                small,
                &plate.level,
                plate.at_least,
                DITHER_SEED + i as u32,
            )?;
            let az = key_azimuth(scene, i);
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {size} | {kb} KB | blender:hero (amg_mbux_classic::{stem}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1) seed=0 (Cycles seed fixed, not animated); {light} | MIT (asset-forge) | {used}. Master `hero_{scene_name}/{file}` |",
                what = plate.what,
                size = m.size(),
                kb = m.bytes / 1024,
                stem = plate.stem,
                samples = scene.samples,
                light = m.light(&plate.level),
                used = plate.used,
                scene_name = scene.name,
                file = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{}, key {az}°", plate.stem)));
        }
        note_data_masters(plate.stem, &out, &mut masters);
    }

    // Previews beside the masters (the Blender masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // The cluster's own ledger.
    let mut md = String::from(
        "# AmgMbuxClassic assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic` (recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs`, hero library `tools/asset-forge/src/hero/`), plates v4 for board v3.5 (`D:\\FH6\\dashes\\amg_mbux_classic\\boards\\v3_5\\`). Every file is a still part of the picture: the hairlines, ticks, numerals, needles, red zone, limiter block, small gauges, page figures and every other readout are the cluster's live vectors. Every file was measured after box-filtering (linear luminance over the pixels with alpha of a half or more), and the build refuses to write one over its limit; highlights roll off under the peak (`img::cap_highlights`), and every file is dithered by up to half an 8-bit step before it is quantised (`img::dither_8bit`). The ring is drawn at the car's own brightness, with Lead · Design's yes of 2026-12-22 07:48, and follows the Face light setting. The cluster draws a fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## Masters (`D:\\FH6\\dashes\\amg_mbux_classic\\masters\\` on the FH6 drive, else Google Drive `FH6 WheelDash v2 - 4K Masters/amg_mbux_classic/`)\n\nCopied by `--masters amg_mbux_classic`: the landscape and the composed pictures into `comfyui/`, the Blender outputs into one sub-folder per job (`hero_amg_mbux_classic_<stem>`), and a `*_preview.png` beside each for the tracker.\n\n| Master | What it is |\n|---|---|\n");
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

/// Rolls off the highlights of one runtime file, dithers it, measures it and writes it. A file
/// over its level, or duller than `at_least` at its 95th percentile, is refused.
fn write_runtime(dir: &Path, name: &str, mut im: Img, level: &Level, at_least: f32, seed: u32) -> Result<Written> {
    img::cap_highlights(&mut im, level.knee, level.cap);
    // Last before the 8-bit quantise: the dark grades would otherwise store as contour rings.
    img::dither_8bit(&mut im, seed);
    let (p95, peak) = (luminance_p95(&im), luminance_peak(&im));
    if p95 > level.p95 || peak >= level.peak {
        return Err(tool_err(
            "amg_mbux_classic",
            format!(
                "{name}: too bright (luminance p95 {p95:.3}, limit {}; peak {peak:.3}, limit {})",
                level.p95, level.peak
            ),
        ));
    }
    if p95 < at_least {
        return Err(tool_err(
            "amg_mbux_classic",
            format!("{name}: too dull (luminance p95 {p95:.3}, at least {at_least})"),
        ));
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

/// Coverage of an edge at a signed distance in the car's units (inside is positive).
fn edge(d: f32) -> f32 {
    (0.5 + d * UNIT * MASTER_SCALE).clamp(0.0, 1.0)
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
    // The glass, over the upper half only: a reflection that fades out at its lower edge, the
    // wall that stands round it, and the thin bright line where the two meet.
    let [y0, y1] = REFLECTION_EDGE_Y;
    let soft = ramp(&REFLECTION_EDGE, (y - y0) / (y1 - y0))[0];
    let shine = ramp(&REFLECTION, x.hypot(y - REFLECTION_AT) / REFLECTION_R);
    over(
        &mut c,
        [shine[0], shine[1], shine[2]],
        shine[3] * soft * edge(GLASS_IN - r),
    );
    let half = edge(-y);
    let [ex, ey] = GLASS_END;
    let (u, v) = ((x.abs() - (GLASS_OUT - ex)) / ex, (y + ey) / ey);
    let end = if u > 0.0 && v > 0.0 {
        edge((1.0 - u.hypot(v)) * ex)
    } else {
        1.0
    };
    let wall = edge(r - GLASS_IN).min(edge(GLASS_OUT - r)).min(end).min(half);
    over(&mut c, GLASS_WALL.0, GLASS_WALL.1 * wall);
    let (line_r, line_w, line, strength) = GLASS_LINE;
    over(
        &mut c,
        line,
        strength * edge(line_w * 0.5 - (r - line_r).abs()).min(half),
    );
    c
}

/// The picture of the dial whose centre is `at` (local px): the face over its black ground, with
/// `land` (the graded landscape over the envelope) behind it. [`FACE_SPRITE`] px square at
/// [`MASTER_SCALE`].
fn face_plate(land: &Img, at: [f32; 2]) -> Img {
    let n = (FACE_SPRITE * MASTER_SCALE) as usize;
    let half = FACE_SPRITE * 0.5;
    Img::from_fn(n, n, 4, |i, j| {
        let (px, py) = (
            (i as f32 + 0.5) / MASTER_SCALE - half,
            (j as f32 + 0.5) / MASTER_SCALE - half,
        );
        let (x, y) = (px / UNIT, py / UNIT);
        let r = x.hypot(y);
        let ground = edge(FACE_GROUND - r);
        if ground <= 0.0 {
            return [0.0; 4];
        }
        let (lx, ly) = (
            (at[0] + px - ENVELOPE[0]) * MASTER_SCALE,
            (at[1] + py - ENVELOPE[1]) * MASTER_SCALE,
        );
        let c = face_colour([0, 1, 2].map(|ch| land.sample(lx, ly, ch, false)), x, y);
        let shown = edge(FACE_CLIP - r);
        [c[0] * shown, c[1] * shown, c[2] * shown, ground]
    })
}

/// The page's picture: the graded landscape in the window between the dials, its corners rounded.
/// At [`MASTER_SCALE`].
fn window_plate(land: &Img) -> Img {
    let [x0, y0, w, h] = WINDOW;
    let (left, top) = (x0 - ENVELOPE[0], y0 - ENVELOPE[1]);
    Img::from_fn((w * MASTER_SCALE) as usize, (h * MASTER_SCALE) as usize, 4, |i, j| {
        let (px, py) = ((i as f32 + 0.5) / MASTER_SCALE, (j as f32 + 0.5) / MASTER_SCALE);
        let (qx, qy) = (
            (px - w * 0.5).abs() - (w * 0.5 - WINDOW_R),
            (py - h * 0.5).abs() - (h * 0.5 - WINDOW_R),
        );
        let outside = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - WINDOW_R;
        let a = (0.5 - outside * MASTER_SCALE).clamp(0.0, 1.0);
        let (lx, ly) = ((left + px) * MASTER_SCALE, (top + py) * MASTER_SCALE);
        let c = [0, 1, 2].map(|ch| land.sample(lx, ly, ch, false));
        [c[0], c[1], c[2], a]
    })
}

/// The still pictures made from the graded landscape, in build order.
fn pictures(land: &Img) -> Vec<Picture> {
    let face = |gauge: &str, at: [f32; 2]| {
        format!(
            "{gauge} face: navy gradient, the landscape behind it, the dark middle and the clear glass over the upper half, on a black ground to R {ground:.0}; {FACE_SPRITE} px square centred on local ({x}, {y})",
            ground = FACE_GROUND * UNIT,
            x = at[0],
            y = at[1],
        )
    };
    vec![
        Picture {
            stem: "face_speedo",
            master: face_plate(land, SPEEDO_AT),
            what: face("speedometer", SPEEDO_AT),
            used: FACE_USE,
        },
        Picture {
            stem: "face_tach",
            master: face_plate(land, TACH_AT),
            what: face("rev counter", TACH_AT),
            used: FACE_USE,
        },
        Picture {
            stem: "page_land",
            master: window_plate(land),
            what: format!(
                "the landscape in the page's window, corner R {WINDOW_R}; local x {x0}..{x1}, y {y0}..{y1}",
                x0 = WINDOW[0],
                x1 = WINDOW[0] + WINDOW[2],
                y0 = WINDOW[1],
                y1 = WINDOW[1] + WINDOW[3],
            ),
            used: PAGE_USE,
        },
    ]
}

// ---- The hardware ----------------------------------------------------------------------------

/// Every Blender plate, in build order.
fn plates() -> Vec<Plate> {
    let page = page_scene();
    let f = page.frame;
    vec![
        Plate {
            stem: "ring",
            scene: ring_scene(),
            what: format!(
                "the dials' ring: one swept piece of polished chrome, outer edge R {RING_OUT}, {w0:.1} px wide at the top and {w1:.1} px at the sides, open below {RING_END}° either side of 12 o'clock; {RING_SPRITE} px square centred on the dial",
                w0 = ring_width(-6.0),
                w1 = ring_width(120.0),
            ),
            used: RING_USE,
            level: RING,
            at_least: RING_P95_MIN,
        },
        Plate {
            stem: "page",
            what: format!(
                "centre page glass edge: rounded frame (corner R {PAGE_R}) round local x {x0}..{x1}, y {y0}..{y1}, gloss black-glass chamfers each side of a bead-blasted black-anodised land, each face with a crisp edge, {PAGE_EDGE_W} px wide; frame x {fx0}..{fx1}, y {fy0}..{fy1}",
                x0 = PAGE[0],
                x1 = PAGE[0] + PAGE[2],
                y0 = PAGE[1],
                y1 = PAGE[1] + PAGE[3],
                fx0 = f.x,
                fx1 = f.x + f.w,
                fy0 = f.y,
                fy1 = f.y + f.h,
            ),
            scene: page,
            used: FRAME_USE,
            level: STILL,
            at_least: 0.0,
        },
    ]
}

/// The ring's width (px) at `d` degrees from 12 o'clock, clockwise: widest at the top, as photos
/// 01 and 02 measure it.
fn ring_width(d: f32) -> f32 {
    (1.4 + 3.4 * smoothstep(92.0, 52.0, (d + 6.0).abs())) * UNIT
}

/// The slope (degrees, falling outwards is positive) across the ring's section at `t`, 0 at its
/// inner edge and 1 at its outer edge: a narrow inner bevel, a broad crown, an outer bevel.
fn ring_slope(t: f32) -> f32 {
    -20.0 + 46.0 * smoothstep(0.06, 0.16, t) + 14.0 * smoothstep(0.80, 0.88, t)
}

/// The ring's section as `(t, height)` points for a ring one px wide, closer together at its
/// edges.
fn ring_section() -> Vec<(f32, f32)> {
    const FINE: usize = 800;
    let mut fall = Vec::with_capacity(FINE + 1);
    fall.push(0.0_f32);
    for k in 0..FINE {
        let t = (k as f32 + 0.5) / FINE as f32;
        fall.push(fall[k] - ring_slope(t).to_radians().tan() / FINE as f32);
    }
    (0..RING_ROWS)
        .map(|k| {
            let t = (1.0 - (std::f32::consts::PI * k as f32 / (RING_ROWS - 1) as f32).cos()) * 0.5;
            let at = (t * FINE as f32).round() as usize;
            (t, fall[at.min(FINE)])
        })
        .collect()
}

/// The ring's top surface, swept along its arc: absolute local px round the dial's centre.
fn ring_mesh() -> Mesh {
    let section = ring_section();
    let stations = (2.0 * RING_END / RING_STEP).round().max(1.0) as usize;
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..=stations {
        let d = -RING_END + 2.0 * RING_END * i as f32 / stations as f32;
        let (w, a) = (ring_width(d), d.to_radians());
        for &(t, z) in &section {
            let r = RING_OUT - w * (1.0 - t);
            mesh.verts.push([r * a.sin(), -r * a.cos(), RING_LIFT + z * w]);
        }
    }
    let row = section.len() as u32;
    for i in 0..stations as u32 {
        for j in 0..row - 1 {
            let p = i * row + j;
            mesh.faces.push(vec![p, p + row, p + row + 1, p + 1]);
            mesh.mats.push(0);
        }
    }
    mesh
}

/// The ring's light: a run of six soft lights that overlap, so the chrome shows one long gradient
/// from bright at the top left to dark at the sides, and low lights that keep the dark sides from
/// going out.
fn ring_rig() -> Rig {
    let d = RING_LIGHT_DIST;
    let el = RING_KEY_EL.to_radians();
    // Wide enough that two neighbours, 20 degrees apart, overlap by a quarter.
    let width = 2.0 * d * el.cos() * 10.0_f32.to_radians().tan() * 1.25;
    let mut lights: Vec<Light> = RING_KEYS
        .iter()
        .map(|&(name, off, power)| Light {
            size: [width, d * 0.42],
            ..Light::soft(name, RING_KEY_AZ + off, RING_KEY_EL, d, width, power).tint([1.0, 0.985, 0.965])
        })
        .collect();
    lights.extend(RING_LOWS.iter().map(|&(name, az, wide, power)| Light {
        size: [d * wide, d * 0.16],
        ..Light::soft(name, az, 10.0, d, d * wide, power).tint([0.82, 0.90, 1.0])
    }));
    Rig {
        lights,
        hdri: RING_WORLD,
        hdri_rot: SWING[0],
        target: [0.0, 0.0, 0.0],
        exposure: 0.0,
    }
}

/// The ring, centred on its sprite: one plate serves both dials.
fn ring_scene() -> Scene {
    let mut s = Scene::new(
        "amg_mbux_classic_ring",
        Frame::square(0.0, 0.0, RING_SPRITE).scaled(MASTER_SCALE),
    );
    s.rig = ring_rig();
    s.samples = SPRITE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: false,
        rmh: false,
        emission: false,
    };
    let chrome = mat::polished(metal::CHROME).rough(RING_ROUGH).named("amc_ring_chrome");
    s.add(Part::mesh("ring", [0.0, 0.0], 0.0, ring_mesh(), vec![chrome]));
    s
}

/// The page frame's rig: the hero rig over the cockpit envelope, dimmed.
fn studio() -> Rig {
    let mut r = Rig::hero(STUDIO_SPAN, SWING[0]).at(STUDIO_AT[0], STUDIO_AT[1], 0.0);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.hdri *= HDRI_SHARE;
    r.power(PLATE_POWER)
}

/// One cross-section point of a swept part: offset (px, outwards), height (px), and the material
/// slot of the band from this point to the next. Every point is a hard edge.
type SectionPoint = (f32, f32, u8);

/// The centre page's path (its rounded rectangle, clockwise on screen).
fn page_path() -> Vec<[f32; 2]> {
    let o = Outline::rrect(
        PAGE[0] + PAGE[2] * 0.5,
        PAGE[1] + PAGE[3] * 0.5,
        PAGE[2],
        PAGE[3],
        PAGE_R,
        PAGE_SEGS,
    );
    let mut pts = o.points.clone();
    if o.area() < 0.0 {
        pts.reverse();
    }
    pts
}

/// The page edge's cross-section: inner chamfer (slot 1, glass), flat land (slot 2), outer
/// chamfer (slot 1); the floor is slot 0.
fn page_section() -> [SectionPoint; 4] {
    let (hw, hl) = (PAGE_EDGE_W * 0.5, PAGE_LAND_W * 0.5);
    [(-hw, 0.0, 1), (-hl, PAGE_EDGE_H, 2), (hl, PAGE_EDGE_H, 1), (hw, 0.0, 0)]
}

/// Sweeps the closed `section` round the closed `path` (clockwise on screen, so the offset runs
/// outwards); the band from each section point to the next takes that point's slot. Every section
/// point gets two vertex columns at the same place, joined by a zero-width band, so the smooth
/// shading runs only along the path and never across a hard edge, while the solid stays closed.
/// The result is a closed solid whose faces point outwards in Blender's y-up, in absolute local
/// px.
fn sweep(path: &[[f32; 2]], section: &[SectionPoint]) -> Mesh {
    let n = path.len();
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    if n < 3 || section.len() < 3 {
        return mesh;
    }
    let cols: Vec<SectionPoint> = section
        .iter()
        .flat_map(|&(d, z, slot)| [(d, z, 0), (d, z, slot)])
        .collect();
    let unit = |v: [f32; 2]| {
        let l = v[0].hypot(v[1]).max(1e-6);
        [v[0] / l, v[1] / l]
    };
    for i in 0..n {
        let (prev, at, next) = (path[(i + n - 1) % n], path[i], path[(i + 1) % n]);
        let (a, b) = (
            unit([at[0] - prev[0], at[1] - prev[1]]),
            unit([next[0] - at[0], next[1] - at[1]]),
        );
        let t = unit([a[0] + b[0], a[1] + b[1]]);
        // Clockwise on screen (y down), the outward normal is (t.y, -t.x).
        for &(d, z, _) in &cols {
            mesh.verts.push([at[0] + t[1] * d, at[1] - t[0] * d, z]);
        }
    }
    let m = cols.len();
    let v = |i: usize, j: usize| ((i % n) * m + j % m) as u32;
    for i in 0..n {
        for (j, &(_, _, slot)) in cols.iter().enumerate() {
            mesh.faces
                .push(vec![v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)]);
            mesh.mats.push(slot);
        }
    }
    if signed_volume(&mesh) < 0.0 {
        for f in &mut mesh.faces {
            f.reverse();
        }
    }
    mesh
}

/// The signed volume of a mesh in Blender's y-up (positive when its faces point outwards).
fn signed_volume(m: &Mesh) -> f32 {
    let p = |i: u32| {
        let q = m.verts.get(i as usize).copied().unwrap_or([0.0; 3]);
        [q[0], -q[1], q[2]]
    };
    let mut vol = 0.0;
    for f in &m.faces {
        for k in 1..f.len().saturating_sub(1) {
            let (a, b, c) = (p(f[0]), p(f[k]), p(f[k + 1]));
            let cross = [
                b[1] * c[2] - b[2] * c[1],
                b[2] * c[0] - b[0] * c[2],
                b[0] * c[1] - b[1] * c[0],
            ];
            vol += (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
        }
    }
    vol
}

/// A frame round a mesh's footprint plus [`MARGIN`], on whole px, with an even width and height.
fn frame_round(m: &Mesh) -> Frame {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for v in &m.verts {
        x0 = x0.min(v[0]);
        y0 = y0.min(v[1]);
        x1 = x1.max(v[0]);
        y1 = y1.max(v[1]);
    }
    let (x, y) = ((x0 - MARGIN).floor(), (y0 - MARGIN).floor());
    let even = |s: f32| if s % 2.0 == 0.0 { s } else { s + 1.0 };
    let (w, h) = (even((x1 + MARGIN).ceil() - x), even((y1 + MARGIN).ceil() - y));
    Frame::rect(x, y, w, h)
}

/// The page edge's chamfers: black glass under a gloss coat that is not a mirror.
fn page_glass() -> Mat {
    Mat::new("dielectric", "amc_page_glass")
        .color([0.004, 0.004, 0.005])
        .rough(0.3)
        .set("coat", 1.0)
        .set("coat_rough", 0.18)
}

/// The centre page's glass edge.
fn page_scene() -> Scene {
    let mesh = sweep(&page_path(), &page_section());
    let mut s = Scene::new("amg_mbux_classic_page", frame_round(&mesh).scaled(MASTER_SCALE));
    s.rig = studio();
    s.samples = TUBE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    let floor = mat::matte([0.006, 0.006, 0.007]).named("amc_floor");
    let land = mat::anodised([0.012, 0.013, 0.016]).named("amc_page_land");
    s.add(Part::mesh(
        "page_edge",
        [0.0, 0.0],
        0.0,
        mesh,
        vec![floor, page_glass(), land],
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;
    use std::collections::HashMap;

    fn mesh_of(p: &Part) -> &Mesh {
        let Shape::Mesh(m) = &p.shape else {
            panic!("{} is a mesh, not {:?}", p.name, p.shape);
        };
        m
    }

    /// Every edge is shared by exactly two faces running opposite ways (a closed solid).
    fn closed(m: &Mesh) -> bool {
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for f in &m.faces {
            for k in 0..f.len() {
                *edges.entry((f[k], f[(k + 1) % f.len()])).or_default() += 1;
            }
        }
        edges
            .iter()
            .all(|(&(a, b), &n)| n == 1 && edges.get(&(b, a)) == Some(&1))
    }

    /// The z of a face's normal in Blender's y-up (Newell's method, not normalised).
    fn normal_z(m: &Mesh, f: &[u32]) -> f32 {
        (0..f.len())
            .map(|k| {
                let (a, b) = (m.verts[f[k] as usize], m.verts[f[(k + 1) % f.len()] as usize]);
                (a[0] - b[0]) * -(a[1] + b[1])
            })
            .sum()
    }

    /// A graded landscape of one flat colour, small enough for a test.
    fn flat_land(v: f32) -> Img {
        Img::from_fn(
            (ENVELOPE[2] * MASTER_SCALE) as usize,
            (ENVELOPE[3] * MASTER_SCALE) as usize,
            3,
            |_, _| [v, v, v, 1.0],
        )
    }

    #[test]
    fn the_part_list_is_the_boards_still_parts() {
        let plates = plates();
        let stems: Vec<&str> = plates.iter().map(|p| p.stem).collect();
        assert_eq!(stems, ["ring", "page"]);
        assert_eq!(plates[0].scene.parts.len(), 1);
        assert_eq!(plates[1].scene.parts.len(), 1);
        assert_ne!(plates[0].scene.name, plates[1].scene.name);
        for p in &plates {
            assert!(p.at_least < p.level.p95 && p.level.cap < p.level.peak, "{}", p.stem);
            assert!(!p.scene.passes.emission && !p.scene.passes.rmh, "{}", p.stem);
            // Three key azimuths, the rest first, and nothing in the scene emits light or is red.
            assert_eq!(p.scene.rigs().len(), SWING.len(), "{}", p.stem);
            for (i, az) in SWING.iter().enumerate() {
                assert_eq!(key_azimuth(&p.scene, i), *az, "{}", p.stem);
            }
            for m in p.scene.materials() {
                let kind = m.v.get("kind").and_then(|k| k.as_str()).unwrap_or("");
                assert!(matches!(kind, "metal" | "dielectric"), "{}: {kind}", m.name());
                assert!(m.v.get("emit_strength").is_none(), "{} glows", m.name());
            }
        }
        let names: Vec<&str> = pictures(&flat_land(0.0)).iter().map(|p| p.stem).collect();
        assert_eq!(names, ["face_speedo", "face_tach", "page_land"]);
    }

    #[test]
    fn everything_sits_where_the_board_draws_it() {
        assert_eq!(SPEEDO_AT, [-434.0, -45.0]);
        assert_eq!(TACH_AT, [434.0, -45.0]);
        assert_eq!(PAGE, [-190.0, -195.0, 380.0, 260.0]);
        assert_eq!(WINDOW, [-187.0, -192.0, 374.0, 254.0]);
        assert_eq!(RING_SPRITE, 466.0);
        let [ex, ey, ew, eh] = ENVELOPE;
        for p in plates() {
            let f = p.scene.frame;
            let (w, h) = f.resolution();
            assert_eq!((w % 2, h % 2), (0, 0), "{}: {w}x{h}", p.stem);
            assert_eq!(f.scale, MASTER_SCALE, "{}", p.stem);
            assert!(f.w.fract() == 0.0 && f.h.fract() == 0.0 && f.x.fract() == 0.0 && f.y.fract() == 0.0);
        }
        // The ring's sprite is centred on its dial, and on both dials it stays in the envelope.
        for at in [SPEEDO_AT, TACH_AT] {
            assert!(at[0] - RING_OUT >= ex && at[0] + RING_OUT <= ex + ew);
            assert!(at[1] - RING_OUT >= ey && at[1] + RING_OUT <= ey + eh);
        }
        let f = page_scene().frame;
        assert_eq!((f.x, f.y, f.w, f.h), (-201.0, -206.0, 402.0, 282.0));
    }

    #[test]
    fn the_ring_is_five_px_at_the_top_and_open_at_the_bottom() {
        // Photos 01 and 02: broad across the top, a third of that at the sides and below.
        assert!((ring_width(0.0) - 4.8 * UNIT).abs() < 1e-3);
        assert!((ring_width(-46.0) - 4.8 * UNIT).abs() < 0.02);
        for d in [-RING_END, -110.0, 100.0, RING_END] {
            assert!((ring_width(d) - 1.4 * UNIT).abs() < 1e-3, "{d}: {}", ring_width(d));
        }
        let scene = ring_scene();
        let m = mesh_of(&scene.parts[0]);
        let mut end = 0.0_f32;
        for v in &m.verts {
            let (r, d) = (v[0].hypot(v[1]), v[0].atan2(-v[1]).to_degrees());
            end = end.max(d.abs());
            let w = ring_width(d);
            assert!(r <= RING_OUT + 1e-2 && r >= RING_OUT - w - 1e-2, "r {r} at {d}");
            assert!((v[2] - RING_LIFT).abs() < 5.0, "z {} at {d}", v[2]);
        }
        assert!((end - RING_END).abs() < 0.01, "ends at {end}");
        // It is one smooth sheet, a face per material slot, and every face looks at the viewer.
        assert!(m.smooth && m.faces.len() == m.mats.len());
        for f in &m.faces {
            assert!(normal_z(m, f) > 0.0, "a face looks away");
        }
    }

    #[test]
    fn the_rings_section_is_a_bevel_a_crown_and_a_bevel() {
        let s = ring_section();
        assert_eq!(s.len(), RING_ROWS);
        assert_eq!((s[0].0, s[RING_ROWS - 1].0), (0.0, 1.0));
        assert!(s.windows(2).all(|p| p[1].0 > p[0].0));
        // It rises from the inner edge, then falls to the outer one.
        let top = s.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        assert!(top > 0.0 && s[RING_ROWS - 1].1 < -0.3, "{s:?}");
        assert!((ring_slope(0.0) + 20.0).abs() < 1e-4);
        assert!((ring_slope(0.5) - 26.0).abs() < 1e-4);
        assert!((ring_slope(1.0) - 40.0).abs() < 1e-4);
    }

    #[test]
    fn the_rings_light_starts_at_the_kits_azimuth_and_swings() {
        let r = ring_rig();
        assert_eq!(r.lights[0].az, SWING[0]);
        assert_eq!(r.hdri_rot, SWING[0]);
        // The run is brightest at its middle and dies away at both ends.
        let power = |name: &str| r.lights.iter().find(|l| l.name == name).map_or(0.0, |l| l.power);
        assert!(power("key1") < power("key0") && power("key0") < power("key2"));
        assert!(power("key5") < power("key4") && power("key4") < power("key3"));
        let rigs = ring_scene().rigs();
        for (rig, az) in rigs.iter().zip(SWING) {
            assert_eq!(rig.lights.len(), r.lights.len());
            for (l, rest) in rig.lights.iter().zip(&r.lights) {
                assert!((l.az - rest.az - (az - SWING[0])).abs() < 1e-4, "{}", l.name);
                assert_eq!(l.power, rest.power);
            }
        }
        // The ring is polished chrome, but its highlight is wide enough to be a gradient.
        let ring = ring_scene();
        let m = ring.materials();
        assert_eq!(m[0].v.get("finish").and_then(|f| f.as_str()), Some("polished"));
        assert!(m[0].v.get("rough").and_then(serde_json::Value::as_f64).unwrap_or(0.0) >= 0.1);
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
        // The glass reflects above the middle only, and its lower edge is soft.
        assert!(at(0.0, -150.0, 0.0) > at(0.0, 150.0, 0.0));
        let steps: Vec<f32> = (-8..=4).map(|i| at(120.0, i as f32 * 8.0, 0.0)).collect();
        for p in steps.windows(2) {
            assert!((p[1] - p[0]).abs() < 0.004, "a step in the reflection: {steps:?}");
        }
    }

    #[test]
    fn a_dial_face_fills_the_gap_under_the_ring_and_nothing_more() {
        let im = face_plate(&flat_land(0.3), SPEEDO_AT);
        let n = im.w;
        assert_eq!((im.w, im.h), (904, 904));
        let alpha = |r: f32| {
            let x = n as f32 * 0.5 + r * UNIT * MASTER_SCALE;
            im.get(x as usize, n / 2, 3)
        };
        // Opaque from the middle to past the ring's thinnest inner edge, then nothing.
        let thin = RING_OUT / UNIT - 1.4;
        assert_eq!(alpha(0.0), 1.0);
        assert_eq!(alpha(thin), 1.0);
        assert_eq!(alpha(FACE_GROUND + 1.0), 0.0);
        // Between the picture's edge and the ring the ground is black.
        let x = (n as f32 * 0.5 + (FACE_CLIP + 2.5) * UNIT * MASTER_SCALE) as usize;
        assert_eq!(
            [im.get(x, n / 2, 0), im.get(x, n / 2, 1), im.get(x, n / 2, 2)],
            [0.0; 3]
        );
    }

    #[test]
    fn the_window_is_the_landscape_with_round_corners() {
        let im = window_plate(&flat_land(0.4));
        assert_eq!((im.w, im.h), (748, 508));
        assert_eq!(im.get(0, 0, 3), 0.0);
        assert_eq!(im.get(im.w - 1, im.h - 1, 3), 0.0);
        assert_eq!(im.get(im.w / 2, 0, 3), 1.0);
        assert_eq!(im.get(im.w / 2, im.h / 2, 3), 1.0);
        assert!((im.get(im.w / 2, im.h / 2, 0) - 0.4).abs() < 1e-3);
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
    fn a_file_over_its_level_or_too_dull_is_refused() {
        let dir = std::env::temp_dir().join("fh6-forge-amc-gate");
        std::fs::create_dir_all(&dir).expect("a folder for the test");
        let grey = |v: f32| Img::from_fn(8, 8, 4, |_, _| [v, v, v, 1.0]);
        // Mid grey is luminance 0.214: over the still parts' p95, and too dull for the ring.
        assert!(write_runtime(&dir, "a.png", grey(0.5), &STILL, 0.0, 1).is_err());
        assert!(write_runtime(&dir, "b.png", grey(0.5), &RING, RING_P95_MIN, 1).is_err());
        let ok = write_runtime(&dir, "c.png", grey(0.75), &RING, RING_P95_MIN, 1).expect("in range");
        assert!(ok.p95 > RING_P95_MIN && ok.peak < RING.peak && ok.size() == "8x8");
        // A white glint rolls off under the peak.
        let ok = write_runtime(&dir, "d.png", grey(1.0), &RING, 0.0, 1).expect("rolled off");
        assert!(ok.peak < RING.peak);
        let _ = std::fs::remove_dir_all(&dir);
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

    #[test]
    fn the_pages_edge_is_a_closed_frame_round_the_boards_rectangle() {
        let page = page_scene();
        let m = mesh_of(&page.parts[0]);
        assert!(m.smooth && !m.faces.is_empty() && m.faces.len() == m.mats.len());
        assert!(closed(m) && signed_volume(m) > 0.0);
        for (f, &slot) in m.faces.iter().zip(&m.mats) {
            // The library flips slot 1's downward faces (needle lume); none of ours points down.
            assert!(slot != 1 || normal_z(m, f) >= -1e-3, "a slot-1 face points down");
        }
        assert!(Outline { points: page_path() }.area() > 0.0);
        let x = m.verts.iter().map(|v| v[0]);
        let (x0, x1) = (x.clone().fold(f32::MAX, f32::min), x.fold(f32::MIN, f32::max));
        assert!((x0 - (PAGE[0] - PAGE_EDGE_W * 0.5)).abs() < 0.05);
        assert!((x1 - (PAGE[0] + PAGE[2] + PAGE_EDGE_W * 0.5)).abs() < 0.05);
        // Its glass is no mirror, and its studio is the hero rig turned down.
        assert!(page_glass().v.get("coat_rough").and_then(serde_json::Value::as_f64) >= Some(0.15));
        assert!((studio().lights[0].power - 1.6 * PLATE_POWER).abs() < 1e-4);
    }
}
