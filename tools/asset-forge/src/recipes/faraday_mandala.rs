//! FaradayMandala's bespoke assets (`assets/clusters/faraday_mandala/`, ledger
//! `assets/clusters/faraday_mandala/ASSETS.md`): the dish's hardware, rendered in Blender through
//! the hero library and drawn by the cluster at full strength round everything live, and the
//! picture the liquid metal mirrors, painted in ComfyUI.
//!
//! The liquid metal itself is not an asset: the kit draws it live as standing waves on a conductor
//! (`fh6_kit::OpticalGlass::metal`). What is made here is the rig round it, as board r13 on the
//! Penpot page `07 · FaradayMandala` lays it out (local 4K px round the cockpit anchor):
//!
//! - **The lip,** R 203 to 216: turned chrome with a polished roll the metal meets, a dark ledge,
//!   a spun land with a faint crown, and a polished outer roll ([`lip_profile`]).
//! - **The lamp channel,** R 217 to 240: a spun gunmetal groove with a bright outer edge
//!   ([`channel_profile`]).
//! - **The lamp band,** R 222 to 238: a bar of black acrylic in that groove, crowned, with rolled
//!   edges ([`band_profile`]). It is black when off; the cluster lights the rpm on it. It was a
//!   frosted opal until v22 (Lead · Design, question 271, 2026-12-22: no speckle, no frost).
//! - **The pods and necks:** gunmetal, the pods brushed and the necks bead-blasted. The pods have a
//!   low crown ([`pod_mesh`]), the necks a barrel top ([`neck_mesh`]), so the light changes across
//!   them, and a facet cut into the bare metal draws one bright line round them ([`edge_steps`]). Each pod
//!   holds an anti-reflection black window behind a sloped, polished edge ([`window_edge_mesh`]);
//!   the cluster writes the rpm (left) and the speed (right) into it.
//! - **The brim,** R 94 to 97: a thin chrome edge round the still middle, with one facet that falls
//!   outwards, so it has one glint, on the key's side ([`brim_profile`]). It is a plate of its own,
//!   because the cluster draws it over the metal.
//! - **No shift lamps** (board r11, Lead · Design's ruling A on the rev-limiter law, 2026-12-15):
//!   the lit band carries the revs, the shift and the limiter.
//!
//! **The lamp head (ComfyUI):** [`LAMP_HEAD`], one round lamp of milky glass with twelve small lamps
//! behind it, seen straight up from the dish in a dark room, painted over the drawing
//! [`lamp_drawing`]. It is our own lamp: the laboratory of the
//! benchmark photograph (Kudrolli and Gollub 1996, Fig. 1) lights the dish from a ring at its side,
//! and there level liquid is dark. Ours stands straight above, so level metal shows it, and that is
//! what joins the lines of the hexagons into one net. [`lamp_env`] turns it into the octahedral map
//! the kit's metal mirrors: brightest at the zenith, falling softly to black by [`LAMP_FADE_DEG`],
//! so the steep flanks stay black.
//!
//! **Hardware (Blender, Cycles):** two scenes at the three key azimuths of [`SWING`], ortho at
//! [`MASTER_SCALE`] px per 4K px, box-filtered to 1:1, straight alpha: `hardware_0.png` (−135°),
//! `hardware_1.png` (−160°), `hardware_2.png` (−110°) over [`FRAME`], and `brim_0.png` to
//! `brim_2.png` over [`BRIM_FRAME`]. Every metal has its measured reflectance; the exposure is what
//! keeps the plates dark ([`EXPOSURE`]), and the highlights roll off under the static cap
//! ([`HIGHLIGHT_CAP`]).
//!
//! `cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala`
//! (hold the local GPU lock). Each scene is cached by its fingerprint, so a rebuild with nothing
//! changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline, Profile, ProfilePoint};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::prebuild::liquid::oct_dir;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

mod cast;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/faraday_mandala";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "faraday_mandala";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1 px per 4K px.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of a plate (the skill's figure for a 4K beauty).
const SAMPLES: u32 = 384;

/// The plate's frame (local 4K px round the cockpit anchor, y down): `x0, y0, x1, y1`, as
/// `hardware::FRAME` in `crates/fh6-clusters/src/clusters/faraday_mandala/hardware.rs`. It is the
/// cockpit envelope's height (the channel's bottom at y 240; the top kept at y −320 from the
/// v14–v21 crown, so the cluster's frame and the scale's numerals keep their places) and the
/// pods' reach (x ±624).
pub const FRAME: [f32; 4] = [-700.0, -320.0, 700.0, 240.0];
/// The brim's frame, as `hardware::BRIM_FRAME`.
pub const BRIM_FRAME: [f32; 4] = [-104.0, -104.0, 104.0, 104.0];
/// The metal's radius, where the lip begins, and the lip's width.
pub const METAL_R: f32 = 203.0;
const LIP_W: f32 = 13.0;
/// The lamp channel's inner and outer radius, and the height of its floor.
const CHANNEL: (f32, f32) = (217.0, 240.0);
const CHANNEL_FLOOR: f32 = 0.4;
/// The lamp band's inner and outer radius, its height over the channel's floor, the radius of its
/// rolled edges and the height of its crown.
pub const BAND: (f32, f32) = (222.0, 238.0);
const BAND_H: f32 = 3.2;
const BAND_ROLL: f32 = 2.0;
const BAND_CROWN: f32 = 0.7;
/// The brim's inner and outer radius, and the slope of its facet, which falls outwards only: a
/// half-round wire shows two glints, one on each side of the ring (Lead - Design asked for one).
pub const BRIM: (f32, f32) = (94.0, 97.0);
const BRIM_TILT_DEG: f32 = 28.0;
/// The pods (mirrored left and right): centre |x|, width, height, corner radius. Their outer edge
/// stops at x ±624, 70 px inside the v14 pods, clear of the car's centre screen (closing panels
/// v14f and v15).
pub const POD: [f32; 4] = [465.0, 318.0, 150.0, 64.0];
/// The bright edge round the pods and along the necks: a facet cut into the bare metal, [`EDGE_W`]
/// wide with its small roll ([`EDGE_ROLL`], a radius). Its slope mirrors the walls of the rig,
/// which stand at [`WALL_EL`], so the line runs all the way round, as on the housing of TJX's film.
const EDGE_ROLL: f32 = 0.4;
const EDGE_W: f32 = 2.0;
const EDGE_TILT_DEG: f32 = 30.0;
/// How high the pods' outline lies over the dial plane (the necks pass beneath it), the height of
/// the crown behind the edge and how far in from the outline the crown would peak; and the
/// segments of each rounded corner.
const POD_LIFT: f32 = 3.0;
const POD_CROWN: f32 = 2.4;
const POD_REACH: f32 = 27.0;
const POD_SEGS: usize = 18;
/// The smoked windows in the pods: centre |x|, width, height, corner radius.
pub const WINDOW: [f32; 4] = [465.0, 296.0, 98.0, 36.0];
/// The polished edge round each window, as a margin round it, and how far the glass lies under the
/// pod's face beside it: a slope down to the glass, so the edge is light on one side and dark on
/// the other. The flat bezel of v22 read as an even grey outline.
const EDGE_MARGIN: f32 = 5.0;
const EDGE_DEPTH: f32 = 1.9;
/// The windows' cover glass: near-mirror, and anti-reflection coated as a production display's is:
/// Blender's specular level 0.06 (F0 about 0.5%, an eighth of bare glass) and no clear coat, so the
/// strips lie on it as a soft sheen and do not wash the digits (v20a render).
const WINDOW_ROUGH: f32 = 0.05;
const WINDOW_SPEC: f32 = 0.06;
/// The necks joining the pods to the dish: centre |x|, width, height, corner radius.
pub const NECK: [f32; 4] = [275.0, 100.0, 90.0, 8.0];
/// The height of the necks' barrel top, and how far their long edges lie under the dial plane, so
/// they pass beneath the pods.
const NECK_CROWN: f32 = 3.5;
const NECK_SINK: f32 = 2.0;
/// The joint where each neck meets the channel's outer wall: a gap this wide (px) that the neck's
/// end follows, over a dark floor this deep, so the neck reads as a part seated against the dish
/// (closing panel v14f). On board r13 the floor lay at the neck's own height, and its two ends
/// showed as slits beside the crown (Orchestrator - Abstract, P3).
const NECK_JOINT_W: f32 = 3.0;
const NECK_JOINT_Z: f32 = -4.0;
/// Segments of the joint's arcs: it follows the channel's curved wall across the neck's height
/// (re-panel on f58ac408, G18: the straight joint left a wedge of up to 5 px against the wall).
const JOINT_SEGS: usize = 16;
/// The joint's near-black, matte; and the walls nobody sees into.
const JOINT: [f32; 3] = [0.006, 0.006, 0.007];
const WALL: [f32; 3] = [0.012, 0.012, 0.014];

/// The runtime plates' highlight roll-off: knee and cap (linear luminance), under Lead · Design's
/// static-highlight cap of 0.35 (2026-12-15).
const HIGHLIGHT_CAP: (f32, f32) = (0.12, 0.34);
/// Elevation of the four dim walls round the dish (degrees).
const WALL_EL: f32 = 30.0;
/// The brightness limit the build checks the runtime files against: the 95th percentile of
/// relative luminance over the covered pixels (static parts stay under the 20% burn-in cap).
const LIMIT_P95: f32 = 0.2;

/// The ComfyUI picture the metal mirrors: one round lamp behind milky glass, brightest in its
/// middle. A lamp with a dark middle would draw a small ring on every crest, where the metal lies
/// level. SDXL paints it over [`lamp_drawing`] at [`LAMP_DENOISE`]: from words alone it drew whole
/// fields of lamps, and over the drawing at 0.6 or more a hole or a screw in the middle (three look
/// sheets, 2026-12-22). The negative keeps out daylight, colour, a room and such fittings.
const LAMP_HEAD: Recipe = Recipe {
    name: "faraday_mandala_lamp_head",
    prompt: "night photograph, one round diffuser of milky opal glass seen straight on, evenly lit from \
             behind, twelve small bulbs glowing softly in a ring through the frosted glass, brightest in \
             the middle, the light fading softly to black towards the edge, thin black metal rim, fine \
             dust and faint streaks on the smooth glass, completely black room, underexposed, black and \
             white, sharp",
    negative: "white background, grey background, bright background, daylight, person, camera, table, \
               wall, window, colour, blue, orange, lens flare, haze, smoke, bokeh, tilted, cropped, \
               off-centre, spiral, rows of lamps, many lamps, dark middle, hole, finial, screw, knob, \
               button, hub, lens, bowl, bottle, stains",
    seed: 81_213,
};
/// How much of the drawing SDXL paints again: enough for real bulbs and glass, too little to move
/// anything.
const LAMP_DENOISE: f32 = 0.36;
/// The drawing, in shares of half its side: the glass disc's radius, how far the bulbs stand from
/// the middle, and how wide each one glows (one standard deviation).
const LAMP_DISC: f32 = 0.84;
const LAMP_BULBS: f32 = 0.5;
const LAMP_GLOW: f32 = 0.075;
/// Size of the picture's master (px).
const TEXTURE_SIZE: usize = 4096;
/// The runtime map: its file, its size (px; one px is about 0.2 degrees at the zenith) and the
/// light its white stands for, as a multiple of the light in the lamp's middle.
const LAMP_ENV_FILE: &str = "lamp_head_env.png";
const LAMP_ENV_SIZE: usize = 512;
pub const LAMP_RANGE: f32 = 2.0;
/// The lamp as the dish sees it (degrees off the zenith): full light up to the first angle, none
/// from the second, a smooth step between them, so every reflection runs from bright to dark
/// (Lead - Design on board r13: the two lights of the metal met in a hard line).
pub const LAMP_FADE_DEG: (f32, f32) = (2.0, 13.0);
/// How much of the picture's own light and shade the map takes (the rest is the smooth step), and
/// the least and the most a part of it may stand to the light around it.
const LAMP_RELIEF: f32 = 0.7;
const LAMP_RELIEF_RANGE: (f32, f32) = (0.4, 2.0);
/// How far the frosted glass spreads each lamp (degrees, one standard deviation).
const LAMP_SOFT_DEG: f32 = 0.35;

/// Exposure of the plates (stops). Every metal has its measured reflectance and the lights are set
/// for that; this is what brings the plates down to the 20% a static part may show.
const EXPOSURE: f32 = -4.5;
/// The brim is exposed two stops lower: its one glint is a tenth of so thin a ring, and it stays
/// darker than the gear and the lit band.
const BRIM_EXPOSURE: f32 = EXPOSURE - 2.0;
/// Roughness of the finishes, chosen on the light sheet of 2026-12-22 (`_look-plate-v25` on the
/// FH6 drive): soft enough that a light becomes a glow with a beginning and an end. The lip's two
/// polished rolls, its spun land, the brushed pods, the blasted necks, the windows' edges, and the
/// acrylic's body and clear coat.
const LIP_INNER_ROUGH: f32 = 0.18;
const LIP_OUTER_ROUGH: f32 = 0.22;
const LAND_ROUGH: f32 = 0.34;
const POD_ROUGH: f32 = 0.34;
const NECK_ROUGH: f32 = 0.38;
const EDGE_ROUGH: f32 = 0.2;
const ACRYLIC_ROUGH: (f32, f32) = (0.2, 0.1);

/// Builds the runtime map and the plates, writes the runtime files, the dash's ledger and the
/// previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("faraday_mandala")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<PathBuf> = Vec::new();

    // 1. ComfyUI: the lamp head, then the map the metal mirrors.
    let tex_dir = scratch.join("textures");
    let drawing = lamp_drawing();
    let head = texture::restyle_patch(&ctx.paths, &drawing, &LAMP_HEAD, LAMP_DENOISE, TEXTURE_SIZE, &tex_dir)?;
    if let Some(m) = &ctx.paths.masters {
        let dest = m.join("comfyui");
        std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
        let base = tex_dir.join(format!("{}_base.png", LAMP_HEAD.name));
        for path in [&head, &base].into_iter().filter(|p| p.is_file()) {
            let to = dest.join(file_name(path));
            std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        }
    }
    let bytes = img::save_png(&lamp_env(&img::load(&head)?), &out_dir.join(LAMP_ENV_FILE), false, true)?;
    rows.push(format!(
        "| `{LAMP_ENV_FILE}` | what the liquid metal mirrors: one lamp of milky glass straight above the dish, twelve dim lamps behind it, in the dark | {n}x{n} | {kb} KB | comfyui:faraday_mandala::LAMP_HEAD (SDXL base 1.0 and refiner 1.0 over the drawing `lamp_drawing` at denoise {LAMP_DENOISE}, ControlNet canny on the drawing, 1024², dpmpp_2m karras, 4x-UltraSharp, not tiled) seed={seed} prompt=\"{prompt}\", then `lamp_env` (octahedral, z at the viewer in the middle, full light to {full}° of the zenith, none from {none}°, black outside; white = {LAMP_RANGE} times the light in its middle) | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp upscaler (CC BY-NC-SA 4.0, non-commercial; kept by TJX 2026-12-09, not for resale); MIT (asset-forge) | the environment of the metal's glass. Master `comfyui/{file}` |",
        n = LAMP_ENV_SIZE,
        full = LAMP_FADE_DEG.0,
        none = LAMP_FADE_DEG.1,
        kb = bytes / 1024,
        seed = LAMP_HEAD.seed,
        prompt = squash(LAMP_HEAD.prompt),
        file = file_name(&head),
    ));
    masters.push(head);

    // 2. Blender: the hardware and the brim at the three key azimuths.
    for (scene, stem, what, used) in [
        (
            hardware_scene(),
            "hardware",
            "the dish hardware: turned chrome lip, spun gunmetal groove, black acrylic lamp band, two brushed gunmetal pods with recessed anti-reflection black windows, joined by bead-blasted necks",
            "drawn at full strength round the live metal, under the lit band and the readouts; the cluster shows the azimuth nearest the virtual light",
        ),
        (
            brim_scene(),
            "brim",
            "the brim: a chrome edge round the still middle, with one facet that falls outwards",
            "drawn over the metal at the same azimuth as the hardware",
        ),
    ] {
        let [x0, y0, x1, y1] = [scene.frame.x, scene.frame.y, scene.frame.x + scene.frame.w, scene.frame.y + scene.frame.h];
        let stops = scene.rig.exposure;
        let beauty = scene.render(&ctx.paths, &scratch.join(stem))?.beauty;
        if beauty.len() != SWING.len() {
            return Err(tool_err(
                "faraday_mandala",
                format!("{} {stem} renders, expected {}", beauty.len(), SWING.len()),
            ));
        }
        for (i, (master, az)) in beauty.iter().zip(SWING).enumerate() {
            let name = format!("{stem}_{i}.png");
            let mut small = img::box_down(&img::load(master)?, MASTER_SCALE as usize);
            img::cap_highlights(&mut small, HIGHLIGHT_CAP.0, HIGHLIGHT_CAP.1);
            let p95 = brightness_p95(&small);
            if p95 > LIMIT_P95 {
                return Err(tool_err(
                    "faraday_mandala",
                    format!("{name}: luminance p95 {p95:.3} over the static limit {LIMIT_P95}; lower EXPOSURE"),
                ));
            }
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (faraday_mandala::{stem}_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {x0}..{x1}, y {y0}..{y1}, exposure {stops} stops, box-filtered to 1:1 by `img::box_down`, highlights rolled off from {knee} to {cap} by `img::cap_highlights`) seed=0; luminance p95 {p95:.3} | MIT (asset-forge) | {used}. Master `hero_{scene_name}/{file}` (16-bit) |",
                w = small.w,
                h = small.h,
                kb = bytes.div_ceil(1024),
                knee = HIGHLIGHT_CAP.0,
                cap = HIGHLIGHT_CAP.1,
                scene_name = scene.name,
                file = file_name(master),
            ));
            masters.push(master.clone());
        }
    }

    // 3. Previews beside the masters, and the ledger.
    let previews = write_previews(ctx.paths.masters.as_deref(), &masters, &scratch.join("previews"))?;
    let mut md = format!(
        "# FaradayMandala assets\n\nWritten by `tools/asset-forge/src/recipes/faraday_mandala.rs` (`asset-forge build --set faraday_mandala`); do not edit by hand. The 4K masters of these files are on the FH6 drive in `D:\\FH6\\dashes\\{MASTERS_SUB}\\masters\\` (the `--masters` folder of the build); a Drive copy under `FH6 WheelDash v2 - 4K Masters/{MASTERS_SUB}/` older than these files is superseded. The retired pictures of the lamp band's opal (the frost of 2026-11-29, seed 73211, and the etch of 2026-12-15, seed 73527) stay in `comfyui/` there as the record: since board r13 the band is black acrylic without a texture. The pre-built kit (studio environment, mercury and chrome matcaps, Fresnel tables) is in `prebuild/`, with its own manifest.\n\n| File | What | Size | Bytes | Recipe and seed | Licence | Use and master |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = out_dir.join("ASSETS.md");
    std::fs::write(&ledger, md).map_err(|e| io_err(&ledger, e))?;
    println!("  faraday_mandala: {} rows, {previews} previews", rows.len());
    Ok(())
}

/// One point of a lathe profile: radius and height (local px), material slot, sharp or smooth.
type Row = (f32, f32, u8, bool);

/// A roll of a lathe profile: `steps` + 1 smooth points on the ellipse round `centre` with the half
/// axes `half`, from `deg.0` to `deg.1` (0 = outward, 90 = up), all of material `slot`.
fn roll(centre: (f32, f32), half: (f32, f32), deg: (f32, f32), steps: u8, slot: u8) -> impl Iterator<Item = Row> {
    (0..=steps).map(move |k| {
        let a = (deg.0 + (deg.1 - deg.0) * f32::from(k) / f32::from(steps)).to_radians();
        (centre.0 + half.0 * a.cos(), centre.1 + half.1 * a.sin(), slot, false)
    })
}

/// The lathe profile through `rows`.
fn profile(rows: impl IntoIterator<Item = Row>) -> Profile {
    let mut p = Profile::new();
    p.points = rows
        .into_iter()
        .map(|(r, z, mat, sharp)| ProfilePoint { r, z, mat, sharp })
        .collect();
    p
}

/// The lip, from the metal out: a polished roll the metal meets, a dark ledge 1.3 px down, a spun
/// land with a faint crown, a polished outer roll that steps down to the lamp channel. Slots: inner
/// roll, land, ledge, outer roll, wall.
fn lip_profile() -> Profile {
    let (r0, r1) = (METAL_R, METAL_R + LIP_W);
    let mut rows: Vec<Row> = vec![(r0, -4.0, 4, true)];
    rows.extend(roll((r0 + 3.2, 1.8), (3.2, 3.2), (180.0, 92.0), 8, 0));
    rows.extend([
        (r0 + 3.4, 5.0, 2, true),
        (r0 + 3.6, 3.7, 2, true),
        (r0 + 4.9, 3.7, 2, true),
        (r0 + 5.1, 5.3, 1, true),
        (r0 + 6.2, 5.62, 1, false),
        (r0 + 7.3, 5.72, 1, false),
        (r0 + 8.4, 5.62, 1, false),
        (r0 + 9.4, 5.4, 3, false),
    ]);
    rows.extend(roll((r1 - 3.6, 2.0), (3.6, 3.4), (88.0, 0.0), 9, 3));
    rows.push((r1, -4.0, 4, true));
    profile(rows)
}

/// The lamp channel: a spun floor between the lip's foot and an outer wall with a bright edge.
/// Slots: floor, walls, edge.
fn channel_profile() -> Profile {
    let (r0, r1) = CHANNEL;
    profile([
        (r0 - 0.8, -4.0, 1, true),
        (r0 - 0.8, CHANNEL_FLOOR, 0, true),
        (r1 - 1.3, CHANNEL_FLOOR, 1, true),
        (r1 - 1.3, 2.6, 2, false),
        (r1 - 1.0, 3.0, 2, false),
        (r1 - 0.4, 3.0, 2, false),
        (r1, 2.6, 1, false),
        (r1, -1.0, 1, true),
    ])
}

/// The lamp band: a black acrylic bar in the channel, its edges rolled at [`BAND_ROLL`], its top
/// crowned by [`BAND_CROWN`], so the light lies along it as one line.
fn band_profile() -> Profile {
    let ((r0, r1), f) = (BAND, BAND_ROLL);
    let (mid, half) = ((r0 + r1) * 0.5, (r1 - r0) * 0.5 - f);
    let mut rows: Vec<Row> = vec![(r0, 0.0, 0, true)];
    rows.extend(roll((r0 + f, BAND_H - f), (f, f), (180.0, 90.0), 6, 0));
    rows.extend(
        [-0.83_f32, -0.58, -0.33, 0.0, 0.33, 0.58, 0.83]
            .map(|t| (mid + half * t, BAND_H + BAND_CROWN * (1.0 - t * t), 0, false)),
    );
    rows.extend(roll((r1 - f, BAND_H - f), (f, f), (90.0, 0.0), 6, 0));
    rows.push((r1, 0.0, 0, true));
    profile(rows)
}

/// The brim at the edge of the still middle, in the lip's chrome: highest at its inner edge, then
/// one facet ([`BRIM_TILT_DEG`]) down to the metal. Every part of it faces outwards, so the key
/// lights it on its own side only.
fn brim_profile() -> Profile {
    let ((r0, r1), slope) = (BRIM, BRIM_TILT_DEG.to_radians().tan());
    let (a, b) = (r0 + 0.3, r1 - 0.4);
    let top = 1.2;
    let foot = top - slope * (b - a);
    profile([
        (r0, -2.0, 0, true),
        (r0, top + 0.02, 0, true),
        (a, top, 0, false),
        (a + 0.15, top - slope * 0.15, 0, false),
        (b - 0.15, foot + slope * 0.15, 0, false),
        (b, foot, 0, false),
        (r1 - 0.1, foot - 0.5, 0, false),
        (r1, foot - 1.0, 0, false),
        (r1, -2.0, 0, true),
    ])
}

/// Steps in from an outline across the bright edge: its small roll, then its flat facet, with a
/// step close to each end of the facet so that smooth shading leaves it flat.
fn edge_steps() -> impl Iterator<Item = f32> {
    let roll =
        (0..=4_u8).map(|k| EDGE_ROLL * (1.0 - (f32::from(k) * 0.25 * (90.0 - EDGE_TILT_DEG)).to_radians().cos()));
    roll.chain([0.4, EDGE_W - 0.15, EDGE_W])
}

/// Height of the bright edge `d` px in from its outline, constant behind it.
fn edge_height(d: f32) -> f32 {
    let (sin, cos) = (90.0 - EDGE_TILT_DEG).to_radians().sin_cos();
    let start = EDGE_ROLL * (1.0 - cos);
    if d < start {
        let u = 1.0 - (d / EDGE_ROLL).max(0.0);
        return EDGE_ROLL * (1.0 - u * u).max(0.0).sqrt();
    }
    EDGE_ROLL * sin + (d.min(EDGE_W) - start) * EDGE_TILT_DEG.to_radians().tan()
}

/// Height of a pod's face `d` px in from its outline: the bright edge, then the low crown.
fn pod_height(d: f32) -> f32 {
    let t = 1.0 - ((d - EDGE_W) / (POD_REACH - EDGE_W)).clamp(0.0, 1.0);
    POD_LIFT + edge_height(d) + POD_CROWN * (1.0 - t * t)
}

/// How far a window's edge begins inside its pod's outline.
fn edge_inset() -> f32 {
    (POD[2] - WINDOW[2]) * 0.5 - EDGE_MARGIN
}

/// One closed ring of a mesh: its points, and the material slot of the faces that lead to it.
type Ring = (Vec<[f32; 3]>, u8);

/// The ring along `outline` at the height `z`.
fn level(outline: Outline, z: f32, slot: u8) -> Ring {
    (outline.points.into_iter().map(|[x, y]| [x, y, z]).collect(), slot)
}

/// A smooth mesh through closed `rings` with the same number of points, outermost first, open in
/// the middle.
fn ring_mesh(rings: impl IntoIterator<Item = Ring>) -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut last: Option<(u32, u32)> = None;
    for (ring, slot) in rings {
        let (first, n) = (m.verts.len() as u32, ring.len() as u32);
        m.verts.extend(ring);
        if let Some((a, _)) = last.filter(|&(_, k)| k == n) {
            m.faces
                .extend((0..n).map(|i| vec![a + i, a + (i + 1) % n, first + (i + 1) % n, first + i]));
            m.mats.resize(m.faces.len(), slot);
        }
        last = Some((first, n));
    }
    m
}

/// The rounded rectangle `[centre x, width, height, corner radius]`, mirrored to side `sx` and
/// grown by `by` on every side.
fn rounded([cx, w, h, r]: [f32; 4], sx: f32, by: f32) -> Outline {
    Outline::rrect(sx * cx, 0.0, w + 2.0 * by, h + 2.0 * by, r + by, POD_SEGS)
}

/// How far `(x, y)` lies inside such a rounded rectangle (negative outside it).
fn inset([x, y]: [f32; 2], [cx, w, h, r]: [f32; 4]) -> f32 {
    let (u, v) = ((x.abs() - cx).abs() - (0.5 * w - r), y.abs() - (0.5 * h - r));
    r - u.max(0.0).hypot(v.max(0.0)) - u.max(v).min(0.0)
}

/// A pod on side `sx`, open at its window: a wall down past the necks, the bright edge (slot 1),
/// then a low crown (slot 0), so the light changes across its frame as on a machined housing. The
/// frame is 26 px wide over the window and 11 px at its ends, so its rings run from the pod's
/// outline to the window's edge, and end just under that edge.
fn pod_mesh(sx: f32) -> Mesh {
    let outer = rounded(POD, sx, -EDGE_W).points;
    let inner = rounded(WINDOW, sx, EDGE_MARGIN - 0.3).points;
    let face = [0.02_f32, 0.08, 0.18, 0.3, 0.45, 0.6, 0.8, 1.0].map(|t| {
        let across = |(a, b): (&[f32; 2], &[f32; 2])| {
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            [p[0], p[1], pod_height(inset(p, POD))]
        };
        (outer.iter().zip(&inner).map(across).collect(), 0)
    });
    ring_mesh(
        std::iter::once(level(rounded(POD, sx, 0.0), -POD_LIFT, 1))
            .chain(edge_steps().map(|d| level(rounded(POD, sx, -d), pod_height(d), 1)))
            .chain(face),
    )
}

/// The polished edge of the window on side `sx`: up over a small roll, then a slope down to the
/// glass.
fn window_edge_mesh(sx: f32) -> Mesh {
    let (m, foot) = (EDGE_MARGIN, pod_height(edge_inset()));
    let steps = [
        (-0.6_f32, -2.0_f32),
        (0.0, 0.3),
        (0.25, 0.75),
        (0.8, 1.1),
        (1.5, 1.2),
        (2.1, 1.05),
        (2.6, 0.7),
        (m + 0.2, -EDGE_DEPTH),
        (m + 0.2, -EDGE_DEPTH - 2.1),
    ];
    ring_mesh(steps.map(|(d, z)| level(rounded(WINDOW, sx, m - d), foot + z, 0)))
}

/// A neck on side `sx`: a bar with the bright edge along both sides (slot 1) and a barrel top (slot
/// 0), so the light changes across it. Its inner end follows the joint at the dish, its outer end
/// lies under the pod.
fn neck_mesh(sx: f32) -> Mesh {
    let (half, flat) = (NECK[2] * 0.5, NECK[2] * 0.5 - EDGE_W);
    let mut ys: Vec<f32> = edge_steps()
        .map(|d| half - d)
        .chain([0.99, 0.93, 0.8, 0.62, 0.42, 0.2, 0.0].map(|t| flat * t))
        .collect();
    ys.extend(ys.clone().iter().rev().skip(1).map(|y| -y));
    let height = |y: f32| {
        let t = (y.abs() / flat).min(1.0);
        edge_height(half - y.abs()) + NECK_CROWN * (1.0 - t * t) - NECK_SINK
    };
    let (seat, outer) = (CHANNEL.1 + NECK_JOINT_W, NECK[0] + NECK[1] * 0.5);
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for &y in &ys {
        let ends = [(seat * seat - y * y).sqrt(), outer];
        m.verts.extend(ends.map(|x| [sx * x, y, height(y)]));
    }
    m.faces = (0..ys.len() as u32 - 1)
        .map(|k| vec![2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2])
        .collect();
    m.mats = ys
        .windows(2)
        .map(|y| u8::from(y[0].abs().min(y[1].abs()) > flat - 1e-3))
        .collect();
    m
}

/// The joint between a neck and the channel's outer wall, on side `sx`: an annular sector from the
/// wall (R [`CHANNEL`].1) out by [`NECK_JOINT_W`], across the neck's height, so it follows the
/// curved wall with no wedge.
fn joint_outline(sx: f32) -> Outline {
    let (r0, r1) = (CHANNEL.1, CHANNEL.1 + NECK_JOINT_W);
    // Each arc spans the neck's height at its own radius, so the joint ends flush with the neck.
    let half = |r: f32| (NECK[2] * 0.5 / r).asin();
    let base = if sx < 0.0 { std::f32::consts::PI } else { 0.0 };
    let at = |r: f32, a: f32| [r * a.cos(), r * a.sin()];
    let arc = |r: f32, from: f32, to: f32| -> Vec<[f32; 2]> {
        (0..=JOINT_SEGS)
            .map(|i| at(r, base + from + (to - from) * i as f32 / JOINT_SEGS as f32))
            .collect()
    };
    let mut points = arc(r1, -half(r1), half(r1));
    points.extend(arc(r0, half(r0), -half(r0)));
    Outline { points }
}

/// A window's glass: black, with an anti-reflection coat and no clear coat ([`WINDOW_ROUGH`],
/// [`WINDOW_SPEC`]), as a production cluster's cover glass is.
fn window_glass() -> Mat {
    mat::piano_black()
        .rough(WINDOW_ROUGH)
        .set("coat", 0.0)
        .set("spec", WINDOW_SPEC)
        .named("fm_window")
}

/// The lip's polished chrome: a roughness that spreads a light into a glow with a beginning and an
/// end, not a hairline.
fn lip_chrome(name: &str, rough: f32) -> Mat {
    mat::polished(metal::CHROME).rough(rough).named(name)
}

/// A turned or brushed metal whose highlight lies in line with the lamp, as on a real turned ring
/// (`across`; the library's own default lies a quarter turn off).
fn grained(m: Mat, rough: f32, name: &str) -> Mat {
    m.rough(rough).set("across", true).named(name)
}

/// The passes of a plate: the beauty at the three key azimuths.
const PASSES: Passes = Passes {
    swing: true,
    ..Passes::BEAUTY
};

/// The plates' lights, mixed on the light sheet of 2026-12-22, where every one of them was rendered
/// alone and measured. A big warm softbox at the key's azimuth with a small one inside it makes the
/// lip's one wide glow; a box overhead lights the crowns of the pods; four dim walls, wide enough to
/// meet at the corners, keep the dark side of the lip from going out and draw the line round the
/// pods; and a faint strip over each window lies on its glass. They aim at the dish's upper half, as
/// [`Rig::hero`] does for a round dial.
fn plate_rig() -> Rig {
    const WARM: [f32; 3] = [1.0, 0.97, 0.92];
    const COOL: [f32; 3] = [0.88, 0.94, 1.0];
    let (s, key) = (FRAME[2] - FRAME[0], SWING[0]);
    let far = s * 2.2;
    let overhead = Light {
        size: [s * 1.6, s * 0.5],
        ..Light::soft("top", -90.0, 74.0, far, s, 0.815)
    };
    let mut lights = vec![
        Light::soft("key", key, 38.0, far, s * 0.8, 2.94).tint(WARM),
        Light::soft("key_core", key, 38.0, far, s * 0.35, 0.68).tint(WARM),
        overhead,
        Light::soft("sky", key + 20.0, 56.0, s * 2.0, s * 0.8, 0.136),
        Light::soft("rim", key + 180.0, 30.0, far, s * 0.35, 0.136).tint(COOL),
        Light::strip("window_l", -125.0, 84.0, s * 2.0, s * 1.2, s * 0.02, 0.027).fixed(),
        Light::strip("window_r", -55.0, 84.0, s * 2.0, s * 1.2, s * 0.02, 0.027).fixed(),
    ];
    lights.extend(
        [
            ("wall_t", -90.0, 0.638),
            ("wall_r", 0.0, 0.638),
            ("wall_b", 90.0, 0.701),
            ("wall_l", 180.0, 0.701),
        ]
        .map(|(name, az, power)| Light {
            size: [s * 3.4, s * 0.7],
            ..Light::soft(name, az, WALL_EL, far, s, power)
        }),
    );
    Rig {
        lights,
        hdri: 0.27,
        hdri_rot: key,
        env: None,
        target: [0.0, -40.0, 0.0],
        exposure: EXPOSURE,
    }
}

/// An empty scene over `frame` (`x0, y0, x1, y1`) under the plate's lights.
fn plate_scene(name: &str, [x0, y0, x1, y1]: [f32; 4]) -> Scene {
    let mut s = Scene::new(name, Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE));
    s.rig = plate_rig();
    s.samples = SAMPLES;
    s.passes = PASSES;
    s
}

/// The hardware scene over [`FRAME`].
fn hardware_scene() -> Scene {
    let mut s = plate_scene("faraday_mandala_hardware", FRAME);
    let wall = || mat::matte(WALL).named("fm_wall");
    s.add(Part::lathe(
        "lip",
        [0.0, 0.0],
        0.0,
        lip_profile(),
        vec![
            lip_chrome("fm_lip_inner", LIP_INNER_ROUGH),
            grained(mat::spun(metal::CHROME), LAND_ROUGH, "fm_lip_land"),
            grained(
                mat::brushed([0.16, 0.165, 0.18]).set("aniso", 0.6),
                0.34,
                "fm_lip_ledge",
            ),
            lip_chrome("fm_lip_outer", LIP_OUTER_ROUGH),
            wall(),
        ],
    ));
    s.add(Part::lathe(
        "channel",
        [0.0, 0.0],
        0.0,
        channel_profile(),
        vec![
            grained(mat::spun(metal::GUNMETAL), 0.3, "fm_channel"),
            wall(),
            mat::polished(metal::GUNMETAL).rough(0.22).named("fm_channel_edge"),
        ],
    ));
    s.add(Part::lathe(
        "band",
        [0.0, 0.0],
        CHANNEL_FLOOR,
        band_profile(),
        vec![mat::piano_black()
            .rough(ACRYLIC_ROUGH.0)
            .set("coat_rough", ACRYLIC_ROUGH.1)
            .named("fm_band")],
    ));
    // One metal in two finishes, so the pods and the necks read as two parts: brushed and blasted.
    let brushed = || grained(mat::brushed(metal::GUNMETAL).set("grain", 0.5), POD_ROUGH, "fm_pod");
    let blasted = || {
        mat::machined_alu()
            .color(metal::GUNMETAL)
            .rough(NECK_ROUGH)
            .set("grain", 0.6)
            .named("fm_neck")
    };
    let cut_edge = || lip_chrome("fm_cut_edge", EDGE_ROUGH);
    for (side, sx) in [("l", -1.0_f32), ("r", 1.0)] {
        let at = [0.0, 0.0];
        let part = |name: &str| format!("{name}_{side}");
        s.add(Part::mesh(
            &part("neck"),
            at,
            0.0,
            neck_mesh(sx),
            vec![blasted(), cut_edge()],
        ));
        s.add(Part::extrude(
            &part("neck_joint"),
            joint_outline(sx),
            NECK_JOINT_Z,
            0.2,
            0.0,
            mat::matte(JOINT).named("fm_neck_joint"),
        ));
        s.add(Part::mesh(
            &part("pod"),
            at,
            0.0,
            pod_mesh(sx),
            vec![brushed(), cut_edge()],
        ));
        s.add(Part::mesh(
            &part("window_edge"),
            at,
            0.0,
            window_edge_mesh(sx),
            vec![mat::polished(metal::GUNMETAL).rough(EDGE_ROUGH).named("fm_window_edge")],
        ));
        s.add(Part::extrude(
            &part("window"),
            Outline::rrect(sx * WINDOW[0], 0.0, WINDOW[1], WINDOW[2], WINDOW[3], 10),
            pod_height(edge_inset()) - EDGE_DEPTH - 1.0,
            1.0,
            0.3,
            window_glass(),
        ));
    }
    s
}

/// The brim's scene over [`BRIM_FRAME`], a stop darker and without the lamp opposite the key, which
/// would light a second glint.
fn brim_scene() -> Scene {
    let mut s = plate_scene("faraday_mandala_brim", BRIM_FRAME);
    s.rig.exposure = BRIM_EXPOSURE;
    s.rig.lights.retain(|l| l.name != "rim");
    s.add(Part::lathe(
        "brim",
        [0.0, 0.0],
        0.0,
        brim_profile(),
        vec![lip_chrome("fm_brim", LIP_INNER_ROUGH)],
    ));
    s
}

/// The drawing that [`LAMP_HEAD`] is painted over, at SDXL's own size: a disc of milky glass,
/// brightest in its middle and dark at its edge, twelve bulbs glowing through it, and a thin rim, in
/// the dark.
fn lamp_drawing() -> Img {
    const SIDE: usize = 1024;
    let bell = |d: f32, sigma: f32| (-0.5 * (d / sigma).powi(2)).exp();
    let across = |i: usize| (i as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
    Img::from_fn(SIDE, SIDE, 3, |x, y| {
        let (u, v) = (across(x), across(y));
        let r = u.hypot(v);
        let t = (r / LAMP_DISC).min(1.0);
        let glass = 0.012 + 0.3 * (1.0 - t * t * (3.0 - 2.0 * t));
        let bulbs: f32 = (0_u8..12)
            .map(|k| (f32::from(k) * std::f32::consts::TAU / 12.0).sin_cos())
            .map(|(sin, cos)| bell((u - LAMP_BULBS * cos).hypot(v - LAMP_BULBS * sin), LAMP_GLOW))
            .sum();
        let inside = ((LAMP_DISC - r) * SIDE as f32 * 0.5 + 0.5).clamp(0.0, 1.0);
        let rim = 0.05 * bell(r - LAMP_DISC - 0.01, 0.006);
        let light = img::srgb_encode(((glass + 0.16 * bulbs) * inside + rim).clamp(0.0, 1.0));
        [light, light, light, 1.0]
    })
}

/// The mean light of `src` round its middle, from the centre (0) to the edge (1) in [`RINGS`] steps.
fn radial_light(src: &Img) -> [f32; RINGS] {
    let (cx, cy) = (src.w as f32 * 0.5, src.h as f32 * 0.5);
    let reach = cx.min(cy).max(1.0);
    let mut sum = [(0.0_f64, 0.0_f64); RINGS];
    for y in 0..src.h {
        for x in 0..src.w {
            let r = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) / reach;
            if let Some(ring) = sum.get_mut((r * RINGS as f32) as usize) {
                ring.0 += f64::from(img::srgb_decode(src.get(x, y, 0)));
                ring.1 += 1.0;
            }
        }
    }
    sum.map(|(light, n)| (light / n.max(1.0)) as f32)
}

/// Steps of [`radial_light`].
const RINGS: usize = 48;

/// The octahedral map of what the metal mirrors, in the kit's frame (x right, y down, z at the
/// viewer in the middle): the lamp `src` straight above the dish. Its fall from the middle to the
/// edge is ours ([`LAMP_FADE_DEG`]), so the waves join into the same net whatever the picture does;
/// the picture gives the relief on it: each point against the mean light at its distance from the
/// middle ([`radial_light`]), by [`LAMP_RELIEF`]. All of it is softened by [`LAMP_SOFT_DEG`], as
/// the milky glass does. The map's white stands for [`LAMP_RANGE`].
fn lamp_env(src: &Img) -> Img {
    let (cx, cy) = (src.w as f32 * 0.5, src.h as f32 * 0.5);
    let (reach, rings) = (cx.min(cy), radial_light(src));
    // Dark parts of the picture have no relief of their own, only noise.
    let quiet = 0.08 * rings.iter().fold(1e-4_f32, |a, &v| a.max(v));
    let round = |r: f32| {
        let at = (r * RINGS as f32 - 0.5).clamp(0.0, RINGS as f32 - 1.0);
        let i = (at as usize).min(RINGS - 2);
        rings[i] + (rings[i + 1] - rings[i]) * (at - i as f32)
    };
    let (full, none) = LAMP_FADE_DEG;
    // The light from `off` degrees off the zenith towards the screen direction (x, y).
    let light = |off: f32, x: f32, y: f32| {
        if off >= none {
            return 0.0;
        }
        let (r, len) = (off / none, x.hypot(y).max(1e-6));
        let seen = img::srgb_decode(src.sample(cx + x / len * r * reach, cy + y / len * r * reach, 0, false));
        let relief = ((seen + quiet) / (round(r) + quiet)).clamp(LAMP_RELIEF_RANGE.0, LAMP_RELIEF_RANGE.1);
        let t = ((off - full) / (none - full)).clamp(0.0, 1.0);
        (1.0 - LAMP_RELIEF + LAMP_RELIEF * relief) * (1.0 - t * t * (3.0 - 2.0 * t))
    };
    let n = LAMP_ENV_SIZE;
    // Many samples a pixel (the master is much finer than the map), weighted as a tent whose
    // spread is the softness: a tent `h` wide on each side has a standard deviation of h/sqrt(6).
    // At the zenith one pixel of the map is 2/n rad wide.
    let half = LAMP_SOFT_DEG.to_radians() * 6.0_f32.sqrt() * n as f32 * 0.5;
    let steps = 12_u8;
    let taps: Vec<(f32, f32)> = (0..steps)
        .map(|k| (f32::from(k) + 0.5) / f32::from(steps) * 2.0 - 1.0)
        .map(|t| (t * half, 1.0 - t.abs()))
        .collect();
    let total = taps.iter().map(|t| t.1).sum::<f32>().powi(2);
    // Nothing lies outside the lamp, so only the middle of the map is worked out.
    let lit = (none.to_radians().tan() * n as f32 * 0.5 + half + 2.0).ceil();
    Img::from_fn(n, n, 3, |x, y| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let mid = n as f32 * 0.5;
        if (px - mid).abs() + (py - mid).abs() > 2.0 * lit {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let mut acc = 0.0_f32;
        for &(dy, wy) in &taps {
            for &(dx, wx) in &taps {
                let d = oct_dir((px + dx) / n as f32, (py + dy) / n as f32);
                acc += wx * wy * light(d[2].clamp(-1.0, 1.0).acos().to_degrees(), d[0], d[1]);
            }
        }
        let v = img::srgb_encode((acc / total / LAMP_RANGE).clamp(0.0, 1.0));
        [v, v, v, 1.0]
    })
}

/// A prompt on one line, for the ledger.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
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

/// Writes a `<job>_<stem>_preview.png` (at most 1024 px wide, flattened on black) for every
/// master into `dir`, and into the masters folder (`--masters`, else this dash's Drive folder
/// when it is mounted). Returns how many were written.
fn write_previews(masters: Option<&Path>, list: &[PathBuf], dir: &Path) -> Result<usize> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let drive = masters
        .map(Path::to_path_buf)
        .or_else(|| crate::lane::masters_dir(MASTERS_SUB).ok());
    let mut n = 0;
    for path in list {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The cockpit envelope, local px: x −720..720, y −320..240.
    const ENVELOPE: [f32; 4] = [-720.0, -320.0, 720.0, 240.0];

    /// The lowest and highest point of `m`.
    fn heights(m: &Mesh) -> (f32, f32) {
        m.verts
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v[2]), hi.max(v[2])))
    }

    #[test]
    fn every_part_sits_inside_the_frame_and_the_frame_inside_the_cockpit_envelope() {
        let [x0, y0, x1, y1] = FRAME;
        assert!(x0 >= ENVELOPE[0] && y0 >= ENVELOPE[1] && x1 <= ENVELOPE[2] && y1 <= ENVELOPE[3]);
        let r = CHANNEL.1;
        for edge in [-x0, -y0, x1, y1] {
            assert!(r <= edge, "the channel fits the frame");
        }
        for sx in [-1.0, 1.0] {
            for m in [pod_mesh(sx), window_edge_mesh(sx), neck_mesh(sx)] {
                assert!(m.verts.iter().all(|v| v[0] > x0 && v[0] < x1 && v[1] > y0 && v[1] < y1));
                assert!(m.verts.iter().all(|v| v[0] * sx > 0.0), "each part stays on its side");
            }
        }
        const { assert!(BRIM.1 < BRIM_FRAME[2]) };
        const { assert!(BRIM.1 < BRIM_FRAME[3]) };
    }

    #[test]
    fn the_rings_nest_from_the_still_middle_to_the_channel() {
        const { assert!(BRIM.0 < BRIM.1 && BRIM.1 < METAL_R) };
        const { assert!(METAL_R + LIP_W < CHANNEL.0 && CHANNEL.0 < BAND.0 && BAND.1 < CHANNEL.1) };
        // The necks reach from the channel into the pods.
        const { assert!(NECK[0] - NECK[1] * 0.5 < CHANNEL.1 && NECK[0] + NECK[1] * 0.5 > POD[0] - POD[1] * 0.5) };
        for (name, p, r0, r1) in [
            ("lip", lip_profile(), METAL_R, METAL_R + LIP_W),
            ("channel", channel_profile(), CHANNEL.0 - 0.8, CHANNEL.1),
            ("band", band_profile(), BAND.0, BAND.1),
            ("brim", brim_profile(), BRIM.0, BRIM.1),
        ] {
            let (a, b, ..) = p.extents();
            assert!((a - r0).abs() < 1e-3 && (b - r1).abs() < 1e-3, "{name}: {a}..{b}");
            // Seen from above no profile folds under itself.
            assert!(p.points.windows(2).all(|w| w[1].r >= w[0].r - 1e-3), "{name} undercuts");
        }
    }

    #[test]
    fn a_pod_is_open_under_its_window_and_the_glass_lies_in_a_sloped_edge() {
        for sx in [-1.0_f32, 1.0] {
            let (pod, edge) = (pod_mesh(sx), window_edge_mesh(sx));
            for m in [&pod, &edge, &neck_mesh(sx)] {
                let n = m.verts.len() as u32;
                assert!(!m.faces.is_empty() && m.faces.iter().flatten().all(|&i| i < n));
                assert_eq!(m.mats.len(), m.faces.len());
            }
            // Every ring meets the next one all the way round.
            let ring = 4 * (POD_SEGS + 1);
            for m in [&pod, &edge] {
                assert_eq!(m.faces.len(), m.verts.len() - ring, "a gap between two rings");
            }
            // The pod stays off the glass all the way round, its ends too, and its innermost ring
            // lies just under the edge.
            for (i, v) in pod.verts.iter().enumerate() {
                let into = inset([v[0], v[1]], WINDOW) + EDGE_MARGIN;
                assert!(into < 0.31, "{v:?} lies {into} px inside the edge");
                assert!(i < pod.verts.len() - ring || into > 0.29, "a gap of {into} px at {v:?}");
            }
            // The edge rises over the pod's face and falls to under it, so it has a light and a dark side.
            let face = pod_height(edge_inset());
            let (lo, hi) = heights(&edge);
            assert!(hi > face + 1.0 && lo < face - EDGE_DEPTH, "{lo}..{hi} round {face}");
        }
        // The crown keeps rising up to the window.
        assert!(pod_height(edge_inset()) > pod_height(10.0) && pod_height(10.0) > pod_height(EDGE_W));
    }

    #[test]
    fn the_inset_is_the_distance_from_a_rounded_outline() {
        for by in [-1.5_f32, 0.0, 6.0] {
            for [x, y] in rounded(POD, -1.0, -by).points {
                assert!((inset([x, y], POD) - by).abs() < 1e-3, "({x}, {y}) for {by}");
            }
        }
    }

    #[test]
    fn a_bright_edge_runs_round_the_pods_and_along_the_necks() {
        // The facet's slope mirrors the walls of light, seen from straight above.
        assert!((90.0 - 2.0 * EDGE_TILT_DEG - WALL_EL).abs() < 1.0);
        let slope = (edge_height(EDGE_W) - edge_height(0.5)) / (EDGE_W - 0.5);
        assert!((slope.atan().to_degrees() - EDGE_TILT_DEG).abs() < 0.1, "{slope}");
        assert!(edge_height(0.0).abs() < 1e-4, "the edge starts at the outline");
        assert!(
            (edge_height(9.0) - edge_height(EDGE_W)).abs() < 1e-4,
            "and is level behind its facet"
        );
        for sx in [-1.0_f32, 1.0] {
            let (pod, neck) = (pod_mesh(sx), neck_mesh(sx));
            // Slot 1 is the bare metal: all of it lies within the edge's width of the outline.
            for (m, side) in [(&pod, POD[2] * 0.5), (&neck, NECK[2] * 0.5)] {
                let cut = m.faces.iter().zip(&m.mats).filter(|&(_, &slot)| slot == 1);
                let ys: Vec<f32> = cut
                    .flat_map(|(f, _)| f.iter().map(|&i| m.verts[i as usize][1].abs()))
                    .collect();
                assert!(ys.iter().any(|&y| (y - side).abs() < 1e-3), "it starts at the outline");
                assert!(m.mats.contains(&0), "the face behind it is brushed");
            }
            let widest = neck
                .faces
                .iter()
                .zip(&neck.mats)
                .filter(|&(_, &slot)| slot == 1)
                .flat_map(|(f, _)| f.iter().map(|&i| neck.verts[i as usize][1].abs()))
                .fold(f32::MAX, f32::min);
            assert!((NECK[2] * 0.5 - EDGE_W - widest).abs() < 1e-3, "{widest}");
            // The necks pass under the pods, and end on the joint's outer arc.
            assert!(heights(&neck).1 < POD_LIFT, "a neck pokes through its pod");
            for v in neck.verts.iter().step_by(2) {
                assert!((v[0].hypot(v[1]) - CHANNEL.1 - NECK_JOINT_W).abs() < 1e-3);
            }
            assert!(
                NECK_JOINT_Z + 0.2 < heights(&neck).0,
                "the joint's floor lies under the neck"
            );
        }
    }

    #[test]
    fn the_brim_falls_outwards_only() {
        let p = brim_profile();
        let top: Vec<_> = p.points.iter().filter(|q| q.z > -1.9).collect();
        assert!(
            top.windows(2).all(|w| w[1].z < w[0].z && w[1].r > w[0].r - 1e-3),
            "a second glint"
        );
        let scene = brim_scene();
        assert!(scene.rig.lights.iter().all(|l| l.name != "rim") && scene.rig.exposure < EXPOSURE);
        assert!(scene.rig.lights.iter().any(|l| l.name == "key"));
    }

    #[test]
    fn the_joints_follow_the_channel_wall() {
        for sx in [-1.0_f32, 1.0] {
            for [x, y] in joint_outline(sx).points {
                let r = x.hypot(y);
                assert!(r > CHANNEL.1 - 1e-3 && r < CHANNEL.1 + NECK_JOINT_W + 1e-3, "r {r}");
                assert!(x * sx > 0.0 && y.abs() <= NECK[2] * 0.5 + 1e-3);
            }
        }
    }

    #[test]
    fn the_scenes_render_the_swing_with_black_acrylic_and_no_lamps() {
        let s = hardware_scene();
        assert_eq!(s.rigs().len(), SWING.len());
        assert_eq!(s.parts.len(), 3 + 10);
        let text = s.to_json(Path::new("out")).to_string();
        for gone in ["fm_lamp", "fm_crown", "fm_opal", "leather"] {
            assert!(!text.contains(gone), "{gone} came back");
        }
        assert!(text.contains("fm_band") && text.contains("fm_window_edge"));
        // The fixtures of the room stay put while the key turns with lateral G.
        for (light, turns) in [("key", true), ("window_l", false), ("window_r", false)] {
            let az: Vec<f32> = s
                .rigs()
                .iter()
                .filter_map(|r| r.lights.iter().find(|l| l.name == light).map(|l| l.az))
                .collect();
            assert_eq!(az.len(), SWING.len(), "{light}");
            assert_eq!(az.iter().any(|a| (a - az[0]).abs() > 1.0), turns, "{light}: {az:?}");
        }
        const { assert!(HIGHLIGHT_CAP.0 < HIGHLIGHT_CAP.1 && HIGHLIGHT_CAP.1 < 0.35) };
        // The brim is a plate of its own under the same lights, but for the lamp opposite the key.
        let b = brim_scene();
        assert_eq!((b.parts.len(), b.rigs().len()), (1, SWING.len()));
        let shared: Vec<_> = s.rig.lights.iter().filter(|l| l.name != "rim").collect();
        assert_eq!(b.rig.lights.iter().collect::<Vec<_>>(), shared);
        assert_eq!(shared.len() + 1, s.rig.lights.len());
    }

    /// The map's light `(dx, dy)` px off its middle, as a multiple of the light in the lamp's middle.
    fn map_light(env: &Img, dx: i32, dy: i32) -> f32 {
        let p = |d: i32| (LAMP_ENV_SIZE as i32 / 2 + d).max(0) as usize;
        img::srgb_decode(env.get(p(dx), p(dy), 0)) * LAMP_RANGE
    }

    #[test]
    fn the_lamp_map_is_black_but_for_the_zenith_and_keeps_the_picture_upright() {
        // Left half dark, right half light, with a bright spot in the upper right quarter.
        let src = Img::from_fn(256, 256, 3, |x, y| {
            let spot = (x as f32 - 192.0).hypot(y as f32 - 64.0) < 20.0;
            let v = img::srgb_encode(if spot {
                0.6
            } else if x >= 128 {
                0.2
            } else {
                0.0
            });
            [v, v, v, 1.0]
        });
        let env = lamp_env(&src);
        assert_eq!((env.w, env.h), (LAMP_ENV_SIZE, LAMP_ENV_SIZE));
        let at = |dx: i32, dy: i32| map_light(&env, dx, dy);
        // Off the lamp, out to the horizon and behind, there is nothing.
        let c = LAMP_ENV_SIZE as i32 / 2;
        let edge = ((LAMP_FADE_DEG.1 + 3.0 * LAMP_SOFT_DEG).to_radians().tan() * c as f32) as i32 + 2;
        for (dx, dy) in [(edge, 0), (-edge, 0), (0, edge), (0, -edge), (c - 1, 0)] {
            assert!(at(dx, dy) < 1e-3, "light at {dx}, {dy}");
        }
        // Right is right, up is up, and the dark side keeps some light.
        let half = edge / 2;
        assert!(
            at(half, 0) > 2.0 * at(-half, 0),
            "right of the picture is right in the map"
        );
        assert!(
            at(half / 2 + 2, -(half / 2) - 2) > at(half / 2 + 2, half / 2 + 2),
            "up is up"
        );
        assert!(at(-half, 0) > 0.1, "{}", at(-half, 0));
    }

    #[test]
    fn the_lamp_falls_softly_from_its_middle_whatever_the_picture_does() {
        // An even picture and one that is bright at its edge only: the fall is the recipe's own.
        for edge_light in [0.2_f32, 0.8] {
            let src = Img::from_fn(256, 256, 3, |x, y| {
                let r = (x as f32 - 127.5).hypot(y as f32 - 127.5) / 128.0;
                let v = img::srgb_encode(0.2 + (edge_light - 0.2) * r.min(1.0));
                [v, v, v, 1.0]
            });
            let env = lamp_env(&src);
            let row: Vec<f32> = (0..70).map(|d| map_light(&env, d, 0)).collect();
            assert!((row[0] - 1.0).abs() < 0.08, "full light in the middle: {}", row[0]);
            assert!(row.windows(2).all(|w| w[1] <= w[0] + 0.01), "it only falls: {row:?}");
            let steepest = row.windows(2).map(|w| w[0] - w[1]).fold(0.0_f32, f32::max);
            assert!(steepest < 0.06, "a hard edge: {steepest}");
            assert!(row[69] < 1e-3);
        }
    }

    #[test]
    fn the_lamp_is_one_centred_light_with_twelve_bulbs() {
        let d = lamp_drawing();
        let at = |u: f32, v: f32| {
            let px = |c: f32| ((c + 1.0) * 0.5 * d.w as f32) as usize;
            img::srgb_decode(d.get(px(u), px(v), 0))
        };
        // Brightest near the middle, no hole in it, black outside the glass.
        assert!(at(0.0, 0.0) > 0.3 && at(0.0, 0.0) > at(0.15, 0.0) && at(0.15, 0.0) > at(0.3, 0.0));
        assert!(at(0.9, 0.0) < 0.01 && at(0.7, 0.7) < 0.01);
        // Twelve bulbs, each brighter than the glass beside it.
        let ring: Vec<f32> = (0_u8..24)
            .map(|k| (f32::from(k) * std::f32::consts::PI / 12.0).sin_cos())
            .map(|(sin, cos)| at(LAMP_BULBS * cos, LAMP_BULBS * sin))
            .collect();
        assert!(ring.chunks(2).all(|c| c[0] > 1.15 * c[1]), "{ring:?}");
        // The words ask for the same lamp, under a seed and a name of its own.
        let p = LAMP_HEAD.prompt.to_ascii_lowercase();
        assert!(p.contains("one round") && p.contains("twelve") && p.contains("black room"));
        assert!(p.contains("brightest in the middle") && LAMP_HEAD.negative.contains("dark middle"));
        assert!(LAMP_HEAD.negative.contains("off-centre") && LAMP_HEAD.negative.contains("colour"));
        assert!(texture::COOKBOOK
            .iter()
            .all(|r| r.seed != LAMP_HEAD.seed && r.name != LAMP_HEAD.name));
    }
}
