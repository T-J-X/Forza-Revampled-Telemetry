//! AmgMbuxClassic's bespoke assets, plates v4 (`assets/clusters/amg_mbux_classic/`, ledger
//! `assets/clusters/amg_mbux_classic/ASSETS.md`), for board v3.7
//! (`D:\FH6\dashes\amg_mbux_classic\boards\v3_7\`). The AMG MBUX "Classic" style is a picture on
//! a screen, so the plates are the still parts of that picture, measured off photos 01, 02 and 05
//! of `research\references\` with the ticks' circle as the ruler:
//!
//! - **The ring (`ring.png`, Blender):** the thin polished ring round each dial, one plate for
//!   both, open at the bottom where the small gauge sits ([`RING_END`]). Its inner edge is one
//!   circle. A narrow land runs along that edge and is lit all the way round; the chamfer outside
//!   it is lit across the top only ([`land_light`], [`chamfer_light`]). So the ring reads 5 px
//!   wide at the top and 1.5 px at the sides, as in the photos. It is one swept piece of polished
//!   chrome ([`ring_mesh`]) in a jeweller's tent ([`tent`]). The bright outer line of the glass
//!   over the dial, a black gap inside the ring, is in the same file ([`glass_line`]).
//! - **The dial faces (`face_speedo.png`, `face_tach.png`):** the board's navy gradient, the
//!   landscape behind it, the dark middle the figures stand on, and the clear glass over the
//!   upper half ([`face_plate`]).
//! - **The page's picture (`page_land.png`):** the same landscape between the dials, open and
//!   soft at its ends ([`page_plate`]).
//! - **The landscape (ComfyUI):** still sand dunes in the last blue light, no cloud and no road,
//!   so it is another place than Superscreen's and Supersport's. SDXL paints over a sketch that
//!   this recipe draws ([`sketch`]), `4x-UltraSharp` enlarges it, and [`grade`] sets its light and
//!   lets it fall to black above and below. One picture runs on behind the page and both dials.
//!
//! Nothing live is baked: no numeral, tick, hairline, needle, red zone, gauge, label or glow.
//!
//! Brightness: every file is measured after it is box-filtered, and the build refuses to write one
//! over its [`Level`]. The faces and the picture stay under the 0.20 cap for still parts. The ring
//! is drawn at the car's own brightness (Lead · Design, 2026-12-22 07:48: "ring 0.68, constant,
//! with Face light"): its highlights stay under 0.75, and the Face light setting dims the file as a
//! whole. It is a picture on a screen, so its light stands still and one render is enough.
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
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::sdxl::{self, Job};
use crate::hero::{Passes, Scene};
use crate::img::{self, smoothstep, Img};
use crate::ledger::fingerprint;
use crate::recipes::porsche_analog::{file_name, MASTER_SCALE, SPRITE_SAMPLES};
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

/// The dials' centres (board: (1486, 1790) and (2354, 1790)), in local px.
const SPEEDO_AT: [f32; 2] = [1486.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
const TACH_AT: [f32; 2] = [2354.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
/// The board draws a dial in the car's own units, where the ring's outer edge is 211; a dial of
/// 225 px is that drawing times this.
const UNIT: f32 = RING_OUT / 211.0;

/// The ring's outer edge (px), and its inner edge and the width of the land along that edge (the
/// car's units; photo 01 has the inner edge at 206.1 and photo 02 at 207.3).
const RING_OUT: f32 = 225.0;
const RING_IN: f32 = 206.2;
const RING_LAND: f32 = 1.35;
/// The ring is open at the bottom: it ends this many degrees either side of 12 o'clock.
const RING_END: f32 = 146.4;
/// How the ring falls outwards (degrees): the land, and the chamfer from its inner to its outer
/// edge. A part that falls by `s` degrees mirrors what stands `90 - 2 s` degrees high.
const LAND_FALL: f32 = 11.5;
const CHAMFER_FALL: [f32; 2] = [20.0, 34.0];
/// The land and the chamfer meet over this share of the ring's width.
const RING_BEND: [f32; 2] = [-0.02, 0.04];
/// Degrees between two stations along the ring, how high it stands over the dial plane (px), and
/// the roughness of its two bands. Of the eight finishes of look test 2 this one is the blackest
/// outside the line at the sides, and no edge of the light shows in it.
const RING_STEP: f32 = 0.5;
const RING_LIFT: f32 = 10.0;
const LAND_ROUGH: f32 = 0.10;
const CHAMFER_ROUGH: f32 = 0.10;
/// The ring's sprite side: the ring plus a margin each side (px).
const RING_SPRITE: f32 = 2.0 * (RING_OUT + MARGIN);
/// Empty margin round the hardware in its sprite (px).
const MARGIN: f32 = 8.0;

/// The ring's brightest light (linear luminance).
const RING_TOP: f32 = 0.70;
/// The jeweller's tent round the ring: how far it stands (px), the degrees between two of its
/// panels along the ring, the elevations of its rows, how many steps its brightness has and the
/// brightest of them, and its colour.
const TENT_DIST: f32 = 2.2 * ENVELOPE[2];
const TENT_STEP: f32 = 3.0;
const TENT_ROWS: [f32; 17] = [
    8.0, 20.0, 24.0, 28.0, 32.0, 36.0, 40.0, 44.0, 48.0, 52.0, 56.0, 60.0, 64.0, 68.0, 72.0, 76.0, 80.0,
];
const TENT_LEVELS: usize = 48;
const TENT_MOST: f32 = 1.35;
const TENT_TINT: [f32; 3] = [0.985, 0.995, 1.03];
/// Under this elevation the tent is dim, so the ring's outermost edge falls into the dark.
const TENT_FOOT: f32 = 20.0;
const TENT_FLOOR: f32 = 0.004;
/// The chamfer's light where it is black in the photos.
const CHAMFER_DARK: f32 = 0.003;
/// How much of the light on it polished chrome hands on (`metal::CHROME`).
const CHROME_LUMA: f32 = 0.553;

/// The dial faces, in the car's units: the disc the picture is clipped to, the gradient's own
/// radius, and the black ground that reaches under the ring, so nothing behind the cluster shows
/// in the gap between the face and the ring.
const FACE_CLIP: f32 = 204.2;
const FACE_R: f32 = 205.5;
const FACE_GROUND: f32 = 210.3;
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
/// The clear glass over the upper half (photos 01 and 02): the reflection on it (colour and
/// strength by radius), the wall that stands round it, and how far the wall's two ends are
/// rounded.
const REFLECTION: [(f32, [f32; 4]); 3] = [
    (0.25, rgba(0x9D_B8D6, 0.0)),
    (0.7, rgba(0x9D_B8D6, 0.030)),
    (1.0, rgba(0xA9_C2DC, 0.085)),
];
const REFLECTION_AT: f32 = 8.0;
const REFLECTION_R: f32 = 196.0;
/// The glass ends below in a clear edge that sags towards the middle, where it is lost in the dark
/// (all four dials of photos 01 and 02): how far under the dial's centre it would hang there, how
/// it rises to the rim (`y = SAG - RISE * x * x`), and how wide the edge is (px).
const FOOT_SAG: f32 = 12.3;
const FOOT_RISE: f32 = 3.17e-4;
const FOOT_SOFT: f32 = 1.4;
const WALL_IN: f32 = 197.6;
const WALL_OUT: f32 = 203.1;
const WALL_END: [f32; 2] = [5.5, 6.5];
const WALL_COLOUR: [f32; 3] = [0.80, 0.88, 1.0];
/// The thin line where the wall stands on the dial. It shows at the sides and runs on down the rim
/// below the glass: its radius, its width and its strength.
const SEAT_AT: f32 = 197.2;
const SEAT_WIDTH: f32 = 1.0;
const SEAT_LIGHT: f32 = 0.085;
/// The wall's bright outer line: its radius, its width and its colour.
const LINE_AT: f32 = 203.65;
const LINE_WIDTH: f32 = 1.1;
const LINE_COLOUR: [f32; 3] = [0.92, 0.96, 1.0];
/// What the line's light lies on: the face at the rim, about (encoded).
const LINE_GROUND: [f32; 3] = hex(0x0A_1220);

/// The picture between the dials (local px: x, y, width, height), and how it softens to nothing at
/// its ends (the board's masks: encoded strength by the share of its height and width). It passes
/// under both dials, so it only ends where they cover it or where it is black.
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
}

/// The landscape and the faces: they are a ground, so they stay under 0.195 everywhere, which is
/// also the Face light setting's darkest level.
const GROUND: Level = Level {
    p95: 0.195,
    peak: 0.195,
    knee: LAND_KNEE,
    cap: LAND_CAP,
};
/// The ring and the glass's line, at the car's own brightness (Lead · Design, 2026-12-22 07:48).
const RING: Level = Level {
    p95: 0.75,
    peak: 0.75,
    knee: 0.62,
    cap: 0.74,
};
/// The ring must be bright too: its 95th percentile is at least this.
const RING_P95_MIN: f32 = 0.45;
/// Seed of the ±0.5 LSB dither every runtime file gets before its 8-bit quantise.
const DITHER_SEED: u32 = 0x00A3_C1A5;

// The dials clear each other, the ring ends short of the small gauge (147.2 degrees), the glass
// ends on the face, a black gap parts it from the ring, the ground reaches under the ring, and the
// page's picture runs on under both dials (checked when the crate compiles).
const _: () = {
    assert!(SPEEDO_AT[0] + RING_OUT < 0.0 && TACH_AT[0] - RING_OUT > 0.0);
    assert!(RING_END < 147.2);
    assert!(WALL_IN < WALL_OUT && LINE_AT + LINE_WIDTH * 0.5 <= FACE_CLIP + 1e-3);
    assert!(FACE_CLIP + 1.5 < RING_IN && RING_IN + RING_LAND < FACE_GROUND);
    assert!(FACE_CLIP < FACE_R && FACE_GROUND * UNIT < FACE_SPRITE * 0.5);
    assert!(PAGE[0] < SPEEDO_AT[0] + RING_OUT && PAGE[0] + PAGE[2] > TACH_AT[0] - RING_OUT);
    assert!(TENT_LEVELS > 1 && TENT_LEVELS <= 254);
    assert!(GROUND.cap < GROUND.peak && RING.cap < RING.peak && RING_TOP < RING.cap);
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

/// One still picture composed from the landscape, at [`MASTER_SCALE`].
struct Picture {
    stem: &'static str,
    master: Img,
    /// How it is dithered: before its 8-bit quantise, or after its fade too.
    dither: fn(&mut Img, u32),
    what: String,
    used: &'static str,
}

/// How the cluster draws the ring.
const RING_USE: &str = "drawn over each dial's face at its centre, and dimmed as a whole by the Face light setting";
/// How the cluster draws a dial face.
const FACE_USE: &str = "the ground of the dial, under the live hairlines, ticks, numerals, needle and figures";
/// How the cluster draws the page's picture.
const PAGE_USE: &str =
    "the ground of the open centre page, under the dials and its live menu or trip figures (dithered after its fade)";

/// Builds the landscape and the pictures made from it, then the ring, measures every runtime file
/// against its [`Level`], and writes the runtime files, the cluster's ledger and the previews.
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
        let seed = DITHER_SEED + 16 + i as u32;
        let m = write_runtime(&out_dir, &name, small, &GROUND, 0.0, seed, picture.dither)?;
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

    // Blender: the ring, then the glass's line laid beside it.
    let scene = ring_scene();
    let out = scene.render(&ctx.paths, &scratch.join("ring"))?;
    let beauty = out
        .beauty
        .first()
        .ok_or_else(|| tool_err("blender", "the ring has no picture".to_owned()))?;
    let mut ring = img::load(beauty)?.to_channels(4);
    add_glass_line(&mut ring);
    let master = scratch.join("ring_master.png");
    img::save_png(&ring, &master, true, true)?;
    let small = img::box_down(&ring, master_scale());
    let m = write_runtime(
        &out_dir,
        "ring.png",
        small,
        &RING,
        RING_P95_MIN,
        DITHER_SEED,
        img::dither_8bit,
    )?;
    rows.push(format!(
        "| `ring.png` | the dials' ring: one swept piece of polished chrome from R {RING_IN} to 211 (the car's units, {UNIT:.3} px each), a land {RING_LAND} wide lit all the way round and a chamfer lit across the top, open below {RING_END}° either side of 12 o'clock; and the glass's bright outer line at R {LINE_AT}, over the upper half; {RING_SPRITE} px square centred on the dial (sRGB, straight alpha) | {size} | {kb} KB | blender:hero (amg_mbux_classic::ring_scene, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, one light, box-filtered to 1:1) seed=0 (Cycles seed fixed, not animated); the line asset-forge:amg_mbux_classic::add_glass_line; {light} | MIT (asset-forge) | {RING_USE}. Masters `hero_{scene_name}/{render}`, `comfyui/{file}` |",
        size = m.size(),
        kb = m.bytes / 1024,
        samples = scene.samples,
        light = m.light(&RING),
        scene_name = scene.name,
        render = file_name(beauty),
        file = file_name(&master),
    ));
    if let Some(dir) = &ctx.paths.masters {
        copy_master(dir, "comfyui", &master)?;
    }
    masters.push((beauty.clone(), "the ring as Cycles rendered it".into()));
    masters.push((master, "the ring with the glass's line (16-bit, 2 px per 4K px)".into()));

    // Previews beside the masters (the Blender masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // The cluster's own ledger.
    let mut md = String::from(
        "# AmgMbuxClassic assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic` (recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs`, hero library `tools/asset-forge/src/hero/`), plates v4 for board v3.7 (`D:\\FH6\\dashes\\amg_mbux_classic\\boards\\v3_7\\`). Every file is a still part of the picture: the hairlines, ticks, numerals, needles, red zone, limiter block, small gauges, page figures and every other readout are the cluster's live vectors. Every file was measured after box-filtering (linear luminance over the pixels with alpha of a half or more), and the build refuses to write one over its limit; highlights roll off under the peak (`img::cap_highlights`), and every file is dithered by up to half an 8-bit step before it is quantised (`img::dither_8bit`). The ring and the glass's line are drawn at the car's own brightness, with Lead · Design's yes of 2026-12-22 07:48, and follow the Face light setting. The cluster draws a fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## Masters (`D:\\FH6\\dashes\\amg_mbux_classic\\masters\\` on the FH6 drive, else Google Drive `FH6 WheelDash v2 - 4K Masters/amg_mbux_classic/`)\n\nCopied by `--masters amg_mbux_classic`: the landscape and the composed pictures into `comfyui/`, the Blender render into `hero_amg_mbux_classic_ring/`, and a `*_preview.png` beside each for the tracker.\n\n| Master | What it is |\n|---|---|\n");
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
fn write_runtime(
    dir: &Path,
    name: &str,
    mut im: Img,
    level: &Level,
    at_least: f32,
    seed: u32,
    dither: fn(&mut Img, u32),
) -> Result<Written> {
    img::cap_highlights(&mut im, level.knee, level.cap);
    // Last before the 8-bit quantise: the dark grades would otherwise store as contour rings.
    dither(&mut im, seed);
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
    let shown = edge(FACE_CLIP - r);
    for v in &mut c {
        *v *= shown;
    }
    // The glass, over the upper half only: a reflection with a clear lower edge, the wall that
    // stands round it, and the thin line the wall stands on.
    let shine = ramp(&REFLECTION, x.hypot(y - REFLECTION_AT) / REFLECTION_R);
    over(
        &mut c,
        [shine[0], shine[1], shine[2]],
        shine[3] * glass_foot(x, y) * edge(WALL_IN - r),
    );
    let wall = edge(r - WALL_IN).min(edge(WALL_OUT - r)) * glass_end(x, y);
    let a = from_noon(x, y);
    over(&mut c, WALL_COLOUR, wall_light(a) * wall);
    over(
        &mut c,
        WALL_COLOUR,
        seat_light(a) * edge(SEAT_WIDTH * 0.5 - (r - SEAT_AT).abs()),
    );
    c
}

/// How much of the reflection there is at `(x, y)`: all of it above the glass's lower edge.
fn glass_foot(x: f32, y: f32) -> f32 {
    (0.5 + (FOOT_SAG - FOOT_RISE * x * x - y) * UNIT / FOOT_SOFT).clamp(0.0, 1.0)
}

/// Degrees from 12 o'clock, to either side, of the point `(x, y)` from a dial's centre.
fn from_noon(x: f32, y: f32) -> f32 {
    x.atan2(-y).to_degrees().abs()
}

/// How much of the glass's wall there is at `(x, y)`: all of it above the middle, with its two
/// ends rounded, and nothing below.
fn glass_end(x: f32, y: f32) -> f32 {
    let [ex, ey] = WALL_END;
    let (u, v) = ((x.abs() - (FACE_CLIP - ex)) / ex, (y + ey) / ey);
    let round = if u > 0.0 && v > 0.0 {
        edge((1.0 - u.hypot(v)) * ex)
    } else {
        1.0
    };
    round * edge(-y)
}

/// The strength of the wall's light and of its outer line, `a` degrees from 12 o'clock (encoded).
fn wall_light(a: f32) -> f32 {
    0.115 + 0.175 * smoothstep(80.0, 12.0, a)
}

fn line_light(a: f32) -> f32 {
    0.19 + 0.47 * smoothstep(84.0, 0.0, a).powf(1.35)
}

/// The strength of the thin line the wall stands on.
fn seat_light(a: f32) -> f32 {
    SEAT_LIGHT * smoothstep(20.0, 75.0, a) * smoothstep(134.0, 84.0, a)
}

/// The bright outer line of the glass's wall at `(x, y)` from a dial's centre (the car's units):
/// its colour, already mixed over the wall and the face, and its cover.
fn glass_line(x: f32, y: f32) -> [f32; 4] {
    let r = x.hypot(y);
    let cover = edge(LINE_WIDTH * 0.5 - (r - LINE_AT).abs()) * glass_end(x, y);
    let a = from_noon(x, y);
    let mut c = LINE_GROUND;
    over(&mut c, WALL_COLOUR, wall_light(a));
    over(&mut c, LINE_COLOUR, line_light(a));
    [c[0], c[1], c[2], cover]
}

/// Adds the glass's line to the ring's render, where the ring is not.
fn add_glass_line(ring: &mut Img) {
    let half = RING_SPRITE * 0.5;
    let (w, h) = (ring.w, ring.h);
    for j in 0..h {
        for i in 0..w {
            let at = |v: usize| ((v as f32 + 0.5) / MASTER_SCALE - half) / UNIT;
            let line = glass_line(at(i), at(j));
            let k = (j * w + i) * ring.c;
            if line[3] > ring.data[k + 3] {
                ring.data[k..k + 4].copy_from_slice(&line);
            }
        }
    }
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
        [c[0], c[1], c[2], ground]
    })
}

/// The page's picture: the graded landscape between the dials, soft at its ends. At
/// [`MASTER_SCALE`]. The board fades it over black in sRGB, and what that leaves is its light. Its
/// alpha runs out later than its light: so it shows the same over the black plate that covers the
/// car's own dials and over a clear frame, where a half-covered light would show darker.
fn page_plate(land: &Img) -> Img {
    let [x0, y0, w, h] = PAGE;
    let (left, top) = (x0 - ENVELOPE[0], y0 - ENVELOPE[1]);
    Img::from_fn((w * MASTER_SCALE) as usize, (h * MASTER_SCALE) as usize, 4, |i, j| {
        let (px, py) = ((i as f32 + 0.5) / MASTER_SCALE, (j as f32 + 0.5) / MASTER_SCALE);
        let shown = ramp(&PAGE_ACROSS, px / w)[0] * ramp(&PAGE_DOWN, py / h)[0];
        let (lx, ly) = ((left + px) * MASTER_SCALE, (top + py) * MASTER_SCALE);
        let cover = 1.0 - (1.0 - shown).powi(4);
        let c = [0, 1, 2].map(|ch| {
            let light = img::srgb_decode(land.sample(lx, ly, ch, false) * shown);
            img::srgb_encode(light / cover.max(1e-6))
        });
        [c[0], c[1], c[2], cover]
    })
}

/// The still pictures made from the graded landscape, in build order.
fn pictures(land: &Img) -> Vec<Picture> {
    let face = |gauge: &str, at: [f32; 2]| {
        format!(
            "{gauge} face: navy gradient, the landscape behind it, the dark middle and the clear glass with its wall over the upper half, on a black ground to R {ground:.0}; {FACE_SPRITE} px square centred on local ({x}, {y})",
            ground = FACE_GROUND * UNIT,
            x = at[0],
            y = at[1],
        )
    };
    vec![
        Picture {
            stem: "face_speedo",
            master: face_plate(land, SPEEDO_AT),
            dither: img::dither_8bit,
            what: face("speedometer", SPEEDO_AT),
            used: FACE_USE,
        },
        Picture {
            stem: "face_tach",
            master: face_plate(land, TACH_AT),
            dither: img::dither_8bit,
            what: face("rev counter", TACH_AT),
            used: FACE_USE,
        },
        Picture {
            stem: "page_land",
            master: page_plate(land),
            dither: dither_faded,
            what: format!(
                "the landscape between the dials, open and soft at its ends; local x {x0}..{x1}, y {y0}..{y1}",
                x0 = PAGE[0],
                x1 = PAGE[0] + PAGE[2],
                y0 = PAGE[1],
                y1 = PAGE[1] + PAGE[3],
            ),
            used: PAGE_USE,
        },
    ]
}

// ---- The hardware ----------------------------------------------------------------------------

/// How much of the light at 12 o'clock is left `a` degrees from it while both bands are lit
/// (photo 02: 0.93 at 10 degrees, 0.85 at 30, 0.81 at 50).
fn crown(a: f32) -> f32 {
    0.80 + 0.20 * (-a / 18.0).exp()
}

/// The light on the ring's land `a` degrees from 12 o'clock (linear luminance): bright across the
/// top, a crisp line at 0.27 down the sides, dim at the two ends.
fn land_light(a: f32) -> f32 {
    RING_TOP * (0.15 + 0.24 * smoothstep(146.0, 128.0, a) + 0.61 * smoothstep(88.0, 60.0, a) * crown(a))
}

/// The light on the ring's chamfer: across the top only, black from 85 degrees on (Lead · Design,
/// 2026-12-22 14:34).
fn chamfer_light(a: f32) -> f32 {
    CHAMFER_DARK + 0.65 * smoothstep(84.0, 56.0, a) * crown(a)
}

/// How far the ring falls outwards (degrees) at `t`, 0 at its inner edge and 1 at its outer one:
/// the flat land, then the chamfer, which gets steeper.
fn ring_fall(t: f32) -> f32 {
    let land = RING_LAND / (211.0 - RING_IN);
    let [from, to] = CHAMFER_FALL;
    LAND_FALL
        + (from - LAND_FALL) * smoothstep(land + RING_BEND[0], land + RING_BEND[1], t)
        + (to - from) * ((t - land) / (1.0 - land)).clamp(0.0, 1.0)
}

/// The ring's section as `(t, height)` points for a ring one px wide, closest together where the
/// land meets the chamfer.
fn ring_section() -> Vec<(f32, f32)> {
    const FINE: usize = 1600;
    let mut height = Vec::with_capacity(FINE + 1);
    height.push(0.0_f32);
    for k in 0..FINE {
        let t = (k as f32 + 0.5) / FINE as f32;
        height.push(height[k] - ring_fall(t).to_radians().tan() / FINE as f32);
    }
    let land = RING_LAND / (211.0 - RING_IN);
    let stops = [(0.0, 6), (land - 0.03, 8), (land + 0.05, 17), (1.0, 0)];
    let mut section: Vec<f32> = stops
        .windows(2)
        .flat_map(|pair| {
            let ((a, n), (b, _)) = (pair[0], pair[1]);
            (0..n).map(move |i| a + (b - a) * i as f32 / n as f32)
        })
        .collect();
    section.push(1.0);
    section
        .into_iter()
        .map(|t| (t, height[((t * FINE as f32).round() as usize).min(FINE)]))
        .collect()
}

/// The ring's top surface, swept along its arc: absolute local px round the dial's centre. Slot 0
/// is the land, slot 1 the chamfer.
fn ring_mesh() -> Mesh {
    let section = ring_section();
    let width = RING_OUT - RING_IN * UNIT;
    let land = RING_LAND / (211.0 - RING_IN);
    let stations = (2.0 * RING_END / RING_STEP).round().max(1.0) as usize;
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..=stations {
        let a = (-RING_END + 2.0 * RING_END * i as f32 / stations as f32).to_radians();
        for &(t, z) in &section {
            let r = RING_OUT - width * (1.0 - t);
            mesh.verts.push([r * a.sin(), -r * a.cos(), RING_LIFT + z * width]);
        }
    }
    let row = section.len() as u32;
    for i in 0..stations as u32 {
        for (j, pair) in (0u32..).zip(section.windows(2)) {
            let p = i * row + j;
            mesh.faces.push(vec![p, p + row, p + row + 1, p + 1]);
            mesh.mats.push(u8::from((pair[0].0 + pair[1].0) * 0.5 >= land + 0.01));
        }
    }
    mesh
}

/// The light the tent shows `d` degrees from 12 o'clock at elevation `el`, before the ring takes
/// its share of it. The land mirrors the upper rows and the chamfer the lower ones, and the
/// chamfer's light sinks towards its outer edge.
fn tent_light(d: f32, el: f32) -> f32 {
    let [inner, outer] = CHAMFER_FALL.map(|s| 90.0 - 2.0 * s);
    let between = (inner + 90.0 - 2.0 * LAND_FALL) * 0.5 + 2.0;
    let wanted = if el >= between {
        land_light(d.abs())
    } else if el >= TENT_FOOT {
        let k = ((el - outer + 3.0) / (inner - outer + 3.0)).clamp(0.0, 1.0);
        chamfer_light(d.abs()) * (0.60 + 0.43 * k)
    } else {
        TENT_FLOOR
    };
    wanted / CHROME_LUMA
}

/// The tent: a band of small panels round the ring, far outside the picture, each as bright as the
/// part of the ring that mirrors it should be. A lamp would show its edges in the polish; this has
/// none. One material per brightness step.
fn tent() -> (Mesh, Vec<Mat>) {
    let around = (360.0 / TENT_STEP).round() as u32;
    let mut mesh = Mesh::default();
    for el in TENT_ROWS {
        let (sin, cos) = el.to_radians().sin_cos();
        let r = RING_OUT + TENT_DIST * cos;
        for i in 0..around {
            let a = (i as f32 * TENT_STEP).to_radians();
            mesh.verts.push([r * a.sin(), -r * a.cos(), TENT_DIST * sin]);
        }
    }
    let steps = (TENT_LEVELS - 1) as f32;
    for (k, pair) in (0u32..).zip(TENT_ROWS.windows(2)) {
        let el = (pair[0] + pair[1]) * 0.5;
        for i in 0..around {
            let d = (i as f32 + 0.5) * TENT_STEP;
            let light = tent_light(if d > 180.0 { d - 360.0 } else { d }, el);
            let next = (i + 1) % around;
            mesh.faces.push(vec![
                k * around + i,
                k * around + next,
                (k + 1) * around + next,
                (k + 1) * around + i,
            ]);
            mesh.mats
                .push(((light / TENT_MOST).clamp(0.0, 1.0).sqrt() * steps).round() as u8);
        }
    }
    let mats = (0..TENT_LEVELS)
        .map(|q| {
            let level = (q as f32 / steps).powi(2) * TENT_MOST;
            mat::emissive(TENT_TINT, level).named(&format!("amc_tent_{q:02}"))
        })
        .collect();
    (mesh, mats)
}

/// The ring in its tent, centred on its sprite: one plate serves both dials, and nothing but the
/// tent lights it.
fn ring_scene() -> Scene {
    let mut s = Scene::new(
        "amg_mbux_classic_ring",
        Frame::square(0.0, 0.0, RING_SPRITE).scaled(MASTER_SCALE),
    );
    s.rig = Rig {
        lights: Vec::new(),
        hdri: 0.0,
        hdri_rot: 0.0,
        target: [0.0, 0.0, 0.0],
        exposure: 0.0,
        env: None,
    };
    s.swing.clear();
    s.samples = SPRITE_SAMPLES;
    s.passes = Passes::BEAUTY;
    let chrome = |rough: f32, name: &str| mat::polished(metal::CHROME).rough(rough).named(name);
    s.add(Part::mesh(
        "ring",
        [0.0, 0.0],
        0.0,
        ring_mesh(),
        vec![
            chrome(LAND_ROUGH, "amc_ring_land"),
            chrome(CHAMFER_ROUGH, "amc_ring_chamfer"),
        ],
    ));
    let (panels, mats) = tent();
    s.add(Part::mesh("tent", [0.0, 0.0], 0.0, panels, mats));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    fn mesh_of(p: &Part) -> &Mesh {
        let Shape::Mesh(m) = &p.shape else {
            panic!("{} is a mesh, not {:?}", p.name, p.shape);
        };
        m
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
        let names: Vec<&str> = pictures(&flat_land(0.0)).iter().map(|p| p.stem).collect();
        assert_eq!(names, ["face_speedo", "face_tach", "page_land"]);
        // One light and one picture: a ring on a screen does not move its shine.
        let s = ring_scene();
        assert_eq!(s.rigs().len(), 1);
        assert_eq!(s.passes, Passes::BEAUTY);
        let parts: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(parts, ["ring", "tent"]);
        // The ring is polished metal, and only the tent gives light, with no colour in it.
        for m in &s.parts[0].mats {
            assert_eq!(m.v.get("finish").and_then(|f| f.as_str()), Some("polished"));
            assert!(m.v.get("emit_strength").is_none(), "{} glows", m.name());
        }
        assert_eq!(s.materials().len(), 2 + TENT_LEVELS);
        let [r, g, b] = TENT_TINT;
        assert!((r - g).abs() < 0.05 && (b - g).abs() < 0.05);
    }

    #[test]
    fn everything_sits_where_the_board_draws_it() {
        assert_eq!(SPEEDO_AT, [-434.0, -45.0]);
        assert_eq!(TACH_AT, [434.0, -45.0]);
        assert_eq!(PAGE, [-340.0, -265.0, 680.0, 355.0]);
        assert_eq!(RING_SPRITE, 466.0);
        let [ex, ey, ew, eh] = ENVELOPE;
        let f = ring_scene().frame;
        assert_eq!(f.resolution(), (932, 932));
        assert_eq!(f.scale, MASTER_SCALE);
        // The ring's sprite is centred on its dial, and on both dials it stays in the envelope.
        for at in [SPEEDO_AT, TACH_AT] {
            assert!(at[0] - RING_OUT >= ex && at[0] + RING_OUT <= ex + ew);
            assert!(at[1] - RING_OUT >= ey && at[1] + RING_OUT <= ey + eh);
        }
        assert!(PAGE[1] >= ey && PAGE[1] + PAGE[3] <= ey + eh);
    }

    #[test]
    fn the_ring_has_one_inner_edge_and_is_open_at_the_bottom() {
        let scene = ring_scene();
        let m = mesh_of(&scene.parts[0]);
        let mut end = 0.0_f32;
        let (mut least, mut most) = (f32::MAX, 0.0_f32);
        for v in &m.verts {
            let (r, d) = (v[0].hypot(v[1]) / UNIT, v[0].atan2(-v[1]).to_degrees());
            end = end.max(d.abs());
            (least, most) = (least.min(r), most.max(r));
            assert!((v[2] - RING_LIFT).abs() < 5.0, "z {} at {d}", v[2]);
        }
        assert!((least - RING_IN).abs() < 1e-2 && (most - 211.0).abs() < 1e-2);
        assert!((end - RING_END).abs() < 0.01, "ends at {end}");
        // It is one smooth sheet of two bands, and every face looks at the viewer.
        assert!(m.smooth && m.faces.len() == m.mats.len());
        let mut land_out = 0.0_f32;
        for (f, &slot) in m.faces.iter().zip(&m.mats) {
            assert!(normal_z(m, f) > 0.0, "a face looks away");
            if slot == 0 {
                for &v in f {
                    let v = m.verts[v as usize];
                    land_out = land_out.max(v[0].hypot(v[1]) / UNIT - RING_IN);
                }
            }
        }
        assert!((land_out - RING_LAND).abs() < 0.25, "the land is {land_out} wide");
    }

    #[test]
    fn the_rings_section_is_a_flat_land_and_a_chamfer() {
        let s = ring_section();
        assert_eq!((s[0].0, s[s.len() - 1].0), (0.0, 1.0));
        // It falls outwards all the way, ever steeper.
        assert!(s.windows(2).all(|p| p[1].0 > p[0].0 && p[1].1 < p[0].1));
        assert!((ring_fall(0.0) - LAND_FALL).abs() < 1e-4);
        assert!((ring_fall(0.1) - LAND_FALL).abs() < 1e-4);
        assert!((ring_fall(1.0) - CHAMFER_FALL[1]).abs() < 1e-4);
        assert!((0..100).all(|i| ring_fall(i as f32 / 100.0) <= ring_fall((i + 1) as f32 / 100.0) + 1e-5));
    }

    /// Photos 01 and 02: the light of each degree of the ring, as a share of that at 12 o'clock.
    #[test]
    fn the_rings_light_is_the_photos() {
        let chamfer = 211.0 - RING_IN - RING_LAND;
        let all = |a: f32| land_light(a) * RING_LAND + chamfer_light(a) * 0.82 * chamfer;
        for (a, share) in [
            (10.0, 0.93),
            (30.0, 0.85),
            (50.0, 0.81),
            (60.0, 0.77),
            (70.0, 0.56),
            (90.0, 0.16),
            (110.0, 0.14),
            (120.0, 0.14),
        ] {
            assert!((all(a) / all(0.0) - share).abs() < 0.05, "{a}: {}", all(a) / all(0.0));
        }
        // Down the sides only the land is left, a line at 0.25 to 0.30 with black outside it.
        for a in 85..=125 {
            assert!(
                (0.25..=0.30).contains(&land_light(a as f32)),
                "{a}: {}",
                land_light(a as f32)
            );
            assert!(chamfer_light(a as f32) <= CHAMFER_DARK + 1e-6, "{a}");
        }
        assert!((0..=140).all(|a| land_light(a as f32) > 0.12) && land_light(0.0) <= RING_TOP + 1e-6);
    }

    #[test]
    fn the_tent_stands_outside_the_picture_and_lights_both_bands() {
        let scene = ring_scene();
        let m = mesh_of(&scene.parts[1]);
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(m.mats.iter().all(|&q| usize::from(q) < TENT_LEVELS));
        let half = RING_SPRITE * 0.5;
        for v in &m.verts {
            assert!(v[0].abs().max(v[1].abs()) > half || v[0].hypot(v[1]) > half * 1.5);
        }
        // What each band mirrors is the light it should show.
        for d in [0.0, 40.0, 75.0, 110.0] {
            let land = tent_light(d, 90.0 - 2.0 * LAND_FALL) * CHROME_LUMA;
            assert!((land - land_light(d)).abs() < 1e-4, "{d}");
            let chamfer = tent_light(d, 90.0 - 2.0 * CHAMFER_FALL[0]) * CHROME_LUMA;
            assert!((chamfer - chamfer_light(d) * 1.03).abs() < 1e-4, "{d}");
        }
        // The same to both sides.
        for (d, el) in [(20.0, 66.0), (70.0, 40.0), (130.0, 66.0)] {
            assert_eq!(tent_light(d, el), tent_light(-d, el));
        }
        // Its brightest step holds the brightest light the ring is to show.
        assert!(tent_light(0.0, 66.0) <= TENT_MOST && tent_light(0.0, 50.0) <= TENT_MOST);
    }

    #[test]
    fn the_glass_line_stands_inside_the_ring_over_the_upper_half() {
        let at = |r: f32, d: f32| {
            let (sin, cos) = d.to_radians().sin_cos();
            glass_line(r * sin, -r * cos)
        };
        assert_eq!(at(LINE_AT, 0.0)[3], 1.0);
        assert_eq!(at(LINE_AT, 60.0)[3], 1.0);
        for (r, d) in [(LINE_AT, 100.0), (LINE_AT, 180.0), (205.2, 0.0), (201.0, 0.0)] {
            assert_eq!(at(r, d)[3], 0.0, "{r} at {d}");
        }
        // At the top it is dimmer than the ring (0.5 to 0.6 of it in the photos, once the lens has
        // softened a line this thin), and it fades to the sides.
        let light = |d: f32| {
            let c = at(LINE_AT, d);
            img::luma(c[0], c[1], c[2])
        };
        let share = light(0.0) / RING_TOP;
        assert!((0.6..0.8).contains(&share), "{share}");
        assert!(light(0.0) > light(45.0) && light(45.0) > light(80.0));
        // It never lies on the ring.
        let mut ring = Img::from_fn(932, 932, 4, |_, _| [0.0, 0.0, 0.0, 1.0]);
        add_glass_line(&mut ring);
        assert!(ring.data.chunks_exact(4).all(|p| p == [0.0, 0.0, 0.0, 1.0]));
        let mut empty = Img::new(932, 932, 4);
        add_glass_line(&mut empty);
        assert!(empty.data.chunks_exact(4).any(|p| p[3] == 1.0));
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
    /// (photos 01 and 02), lost in the dark of the middle, and level with the wall's rounded ends.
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
        assert!(foot(WALL_IN).abs() < 0.5, "{}", foot(WALL_IN));
        // The thin line runs on down the rim below the glass, and is gone before the gauge.
        let line = |a: f32| {
            let at = |r: f32| light(r * a.to_radians().sin(), -r * a.to_radians().cos());
            at(SEAT_AT) / at(SEAT_AT - 3.0)
        };
        assert!(line(96.0) > 2.0 && line(106.0) > 1.6, "{} {}", line(96.0), line(106.0));
        assert!((line(136.0) - 1.0).abs() < 0.1 && (line(8.0) - 1.0).abs() < 0.1);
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
        // Opaque from the middle to under the ring, then nothing.
        assert_eq!(alpha(0.0), 1.0);
        assert_eq!(alpha(RING_IN + RING_LAND), 1.0);
        assert_eq!(alpha(FACE_GROUND + 1.0), 0.0);
        // Between the picture's edge and the ring the ground is black.
        let x = (n as f32 * 0.5 + (FACE_CLIP + 1.0) * UNIT * MASTER_SCALE) as usize;
        assert_eq!(
            [im.get(x, n / 2, 0), im.get(x, n / 2, 1), im.get(x, n / 2, 2)],
            [0.0; 3]
        );
    }

    #[test]
    fn the_pages_picture_is_open_and_soft_at_its_ends() {
        let im = page_plate(&flat_land(0.4));
        assert_eq!((im.w, im.h), (1360, 710));
        let alpha = |x: f32, y: f32| im.get((x * (im.w - 1) as f32) as usize, (y * (im.h - 1) as f32) as usize, 3);
        for (x, y) in [(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)] {
            assert!(alpha(x, y) < 0.008, "an edge at {x}, {y}");
        }
        assert_eq!(alpha(0.5, 0.5), 1.0);
        // The board's fade, over the plate in the game and over a clear frame.
        for (x, y, shown) in [
            (0.5, 0.5, 1.0),
            (0.5, 0.16, 0.4157),
            (0.5, 0.82, 0.4784),
            (0.11, 0.5, 0.5),
        ] {
            let (i, j) = ((x * im.w as f32) as usize, (y * im.h as f32) as usize);
            let a = im.get(i, j, 3);
            let light = img::srgb_decode(im.get(i, j, 0)) * a;
            let (plate, clear) = (img::srgb_encode(light), img::srgb_encode(light / a) * a);
            assert!((plate - 0.4 * shown).abs() < 2e-3, "{x} {y}: {plate}");
            assert!((clear - 0.4 * shown).abs() < 0.012, "{x} {y}: {clear}");
        }
        // No step anywhere along its middle row and column.
        for i in 1..im.w {
            assert!((im.get(i, im.h / 2, 3) - im.get(i - 1, im.h / 2, 3)).abs() < 0.02);
        }
        for j in 1..im.h {
            assert!((im.get(im.w / 2, j, 3) - im.get(im.w / 2, j - 1, 3)).abs() < 0.03);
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
    fn a_file_over_its_level_or_too_dull_is_refused() {
        let dir = std::env::temp_dir().join("fh6-forge-amc-gate");
        std::fs::create_dir_all(&dir).expect("a folder for the test");
        let grey = |v: f32| Img::from_fn(8, 8, 4, |_, _| [v, v, v, 1.0]);
        let plain = img::dither_8bit;
        // Mid grey is luminance 0.214: rolled off under the ground's limit, and too dull for the
        // ring. A level whose roll-off lies over its own limit refuses it.
        let loose = Level {
            knee: 0.3,
            cap: 0.4,
            ..GROUND
        };
        assert!(write_runtime(&dir, "a.png", grey(0.5), &loose, 0.0, 1, plain).is_err());
        assert!(write_runtime(&dir, "a.png", grey(0.5), &GROUND, 0.0, 1, plain).is_ok());
        assert!(write_runtime(&dir, "b.png", grey(0.5), &RING, RING_P95_MIN, 1, plain).is_err());
        let ok = write_runtime(&dir, "c.png", grey(0.75), &RING, RING_P95_MIN, 1, plain).expect("in range");
        assert!(ok.p95 > RING_P95_MIN && ok.peak < RING.peak && ok.size() == "8x8");
        // A white glint rolls off under the peak.
        let ok = write_runtime(&dir, "d.png", grey(1.0), &RING, 0.0, 1, plain).expect("rolled off");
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
}
