//! FaradayMandala's bespoke assets (`assets/clusters/faraday_mandala/`, ledger
//! `assets/clusters/faraday_mandala/ASSETS.md`): the dish's hardware, rendered in Blender through
//! the hero library and drawn by the cluster round everything live, and the picture the liquid metal
//! mirrors, painted in ComfyUI.
//!
//! The liquid metal itself is not an asset: the kit draws it live as standing waves on a conductor
//! (`fh6_kit::OpticalGlass::metal`). What is made here is the rig round it, as board r14 (version B) on
//! the Penpot page `07 · FaradayMandala` lays it out, in local 4K px round the dish's centre, which the
//! cluster draws 10 px over the cockpit anchor. All of it is one Blender scene, so that every part
//! shades and mirrors its neighbours, in the light of TJX's film ([`plate_rig`]):
//!
//! - **The cast body** ([`cast`]): one piece of aluminium that holds the turned scale plate and grows
//!   into both side displays, each a rolled lip, a dark ledge, a fine land and a black wall, with domed
//!   glass over a black panel. The cluster prints the scale on the plate, lets the amber and red zones
//!   into its track, and writes the rpm (left) and the speed (right) under the glass.
//! - **The dish's bezel, the arc's seat and the gear's collar** ([`turned`]), turned round the liquid.
//! - **Two clear glass tubes** ([`turned::ARC`], [`turned::THIN`]): the rev arc in its seat, and a thin
//!   one round the gear. In the plate their cores are dark. The light they give, on themselves and on
//!   the metal beside them, is a picture of its own ([`LAMPS_FILE`]), which the cluster uncovers along
//!   the arc, tints and adds.
//! - **The shade on the liquid** ([`SHADE_FILE`], [`turned::light_on_liquid`]): what the bezel and the
//!   collar keep from it, and the light's fall across the dish. It is a picture of its own under the
//!   plate, so the cluster turns it with the light: laid into the three plates it would lie double
//!   while one hands over to the next.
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
//! **Hardware (Blender, Cycles):** the plate at the three key azimuths of [`SWING`], ortho at
//! [`MASTER_SCALE`] px per 4K px, box-filtered to 1:1, straight alpha: `hardware_0.png` (−135°),
//! `hardware_1.png` (−160°), `hardware_2.png` (−110°) over [`FRAME`]; and [`LAMPS_FILE`] over the same
//! frame, from two renders without any other light. Every metal has its measured reflectance; the
//! exposure is what keeps the plates dark ([`EXPOSURE`]), and the highlights roll off under the static
//! cap ([`HIGHLIGHT_CAP`]).
//!
//! `cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala`
//! (hold the local GPU lock). Each scene is cached by its fingerprint, so a rebuild with nothing
//! changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Profile, ProfilePoint};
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
mod turned;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/faraday_mandala";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "faraday_mandala";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1 px per 4K px.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of a plate (the skill's figure for a 4K beauty).
const SAMPLES: u32 = 384;

/// The plate's frame (local 4K px round the dish's centre, y down): `x0, y0, x1, y1`, as
/// `hardware::FRAME` in `crates/fh6-clusters/src/clusters/faraday_mandala/hardware.rs`. With the dish
/// [`RISE`] px over the cockpit anchor it fills the cockpit envelope's height.
pub const FRAME: [f32; 4] = [-700.0, -310.0, 700.0, 250.0];
/// How far the dish's centre lies over the cockpit anchor (Orchestrator · Abstract, 2026-12-22: the
/// dash sat low in the scrim's window).
pub const RISE: f32 = 10.0;
/// The side displays' housings (mirrored left and right): centre |x|, width, height, corner radius.
/// Their outer edge stops at x ±624, clear of the car's centre screen (closing panels v14f and v15).
pub const POD: [f32; 4] = [465.0, 318.0, 150.0, 64.0];

/// Slots of the parts' materials, in the order of [`materials`].
mod slot {
    /// The casting's own satin.
    pub const BODY: u8 = 0;
    /// Its polished lips, and those of the turned parts.
    pub const LIP: u8 = 1;
    /// A brushed ledge in shade.
    pub const LEDGE: u8 = 2;
    /// The turned scale plate.
    pub const PLATE: u8 = 3;
    /// Black walls.
    pub const WALL: u8 = 4;
    /// A spun land in the casting's metal.
    pub const LAND: u8 = 5;
    /// The plate's recess for the ticks and the amber and red zones.
    pub const TRACK: u8 = 6;
    /// The arc's seat.
    pub const SEAT: u8 = 7;
    /// Black glass.
    pub const GLASS: u8 = 8;
}

/// The runtime plates' highlight roll-off: knee and cap (linear luminance), under Lead · Design's
/// static-highlight cap of 0.35 (2026-12-15).
const HIGHLIGHT_CAP: (f32, f32) = (0.12, 0.34);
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

/// Exposure of the plates (stops). Every metal has its measured reflectance and the lights are those of
/// TJX's film; this is what brings the plates down to the 20% a static part may show.
const EXPOSURE: f32 = -4.5;
/// The film's product table: how much further out every light of [`Rig::hero`] stands, so that it lies
/// evenly over the whole dash, and the elevation and power of the four big soft lights round it, which
/// the rims mirror (the Bugatti recipe, `ec65a6fa`, l.978).
const SPREAD: f32 = 2.2;
const SURROUND: (f32, f32) = (30.0, 0.30);

/// The light of the two tubes, for the cluster to add: red holds the arc in its own colour, green what
/// turns white along its hot top, blue the thin tube round the gear. White is the brightest of a core.
const LAMPS_FILE: &str = "lamps.png";
/// Strips of a lit core from its side to its top, how bright its side is, and how fast it turns hot.
const STRIPS: u8 = 9;
const CORE_SIDE: f32 = 0.16;
const CORE_HOT: f32 = 1.7;
/// How bright a lit core is at its top in [`LAMPS_FILE`]: under white, so that nothing clips.
const CORE_TOP: f32 = 0.95;
/// The arc's light on the metal beside it comes from the core and from a thin line over the glass, as
/// far over it and as thick as this, [`GLOW`] times as bright as the core's top: the tube alone, half
/// sunk in its seat, lit nothing but the seat (look 1).
const GLOW_LINE: (f32, f32) = (1.0, 1.2);
const GLOW: f32 = 2.6;

/// The shade on the liquid for the key at rest, black with alpha, and half the side of its square frame
/// (round the dish's centre): its rim ends unseen under the bezel.
const SHADE_FILE: &str = "shade.png";
pub const SHADE_HALF: f32 = 204.0;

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

    // 2. Blender: the plate at the three key azimuths.
    let scene = hardware_scene();
    let beauty = scene.render(&ctx.paths, &scratch.join("hardware"))?.beauty;
    if beauty.len() != SWING.len() {
        return Err(tool_err(
            "faraday_mandala",
            format!("{} renders of the plate, expected {}", beauty.len(), SWING.len()),
        ));
    }
    let [x0, y0, x1, y1] = FRAME;
    for (i, (master, az)) in beauty.iter().zip(SWING).enumerate() {
        let name = format!("hardware_{i}.png");
        let mut plate = img::box_down(&img::load(master)?, MASTER_SCALE as usize);
        img::cap_highlights(&mut plate, HIGHLIGHT_CAP.0, HIGHLIGHT_CAP.1);
        let p95 = brightness_p95(&plate);
        if p95 > LIMIT_P95 {
            return Err(tool_err(
                "faraday_mandala",
                format!("{name}: luminance p95 {p95:.3} over the static limit {LIMIT_P95}; lower EXPOSURE"),
            ));
        }
        let bytes = img::save_png(&plate, &out_dir.join(&name), false, true)?;
        rows.push(format!(
            "| `{name}` | the hardware as one assembly: cast aluminium body with a turned scale plate and both side displays under domed glass, the dish's bezel, the rev arc and the gear's thin tube as clear glass with dark cores, the gear's collar; open over the liquid; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (faraday_mandala::hardware_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {x0}..{x1}, y {y0}..{y1} round the dish's centre, exposure {EXPOSURE} stops, box-filtered to 1:1 by `img::box_down`, highlights rolled off from {knee} to {cap} by `img::cap_highlights`) seed=0; luminance p95 {p95:.3} | MIT (asset-forge) | drawn over the liquid metal, under the tubes' light, the scale and the readouts, the dish's centre {RISE} px over the cockpit anchor; the cluster shows the azimuth nearest the virtual light. Master `hero_{scene_name}/{file}` (16-bit) |",
            w = plate.w,
            h = plate.h,
            kb = bytes.div_ceil(1024),
            knee = HIGHLIGHT_CAP.0,
            cap = HIGHLIGHT_CAP.1,
            scene_name = scene.name,
            file = file_name(master),
        ));
        masters.push(master.clone());
    }

    // 3. Blender: what the two tubes light up, alone in the dark: the tubes themselves, and the metal.
    let mut lit = Vec::with_capacity(2);
    for (stem, glow) in [("lamps", false), ("lamps_glow", true)] {
        let Some(master) = lamp_scene(glow).render(&ctx.paths, &scratch.join(stem))?.beauty.pop() else {
            return Err(tool_err("faraday_mandala", format!("no render of {stem}")));
        };
        lit.push(img::box_down(&img::load(&master)?, MASTER_SCALE as usize));
        masters.push(master);
    }
    let lamps = join_lamps(&lit[0], &lit[1]);
    let bytes = img::save_png(&lamps, &out_dir.join(LAMPS_FILE), false, true)?;
    rows.push(format!(
        "| `{LAMPS_FILE}` | the light of the two glass tubes over the same frame: red the rev arc, green what turns white along its hot top, blue the thin tube round the gear, each with its light on the metal beside it (sRGB, opaque) | {w}x{h} | {kb} KB | blender:hero (faraday_mandala::lamp_scene, Cycles {SAMPLES} samples, the same parts without any other light; `join_lamps` takes the tubes from the first render and the metal from the second, which has a thin line of light {over} px over the arc, {GLOW} times as bright as its core) seed=0 | MIT (asset-forge) | uncovered along the arc by the revs, tinted and added over the plate. Masters `hero_faraday_mandala_lamps/beauty_0.png`, `hero_faraday_mandala_lamps_glow/beauty_0.png` (16-bit) |",
        w = lamps.w,
        h = lamps.h,
        kb = bytes.div_ceil(1024),
        over = GLOW_LINE.0,
    ));

    // 4. The shade on the liquid.
    let shade = liquid_shade();
    let bytes = img::save_png(&shade, &out_dir.join(SHADE_FILE), false, true)?;
    rows.push(format!(
        "| `{SHADE_FILE}` | the shade on the liquid: the bezel's shadow, broad on the key's side, the collar's away from it, and the light's fall across the dish; key at {az}° (black, straight alpha) | {w}x{h} | {kb} KB | procedural (faraday_mandala::liquid_shade) | MIT (asset-forge) | drawn over the liquid and under the plate, turned with the virtual light |",
        az = SWING[0],
        w = shade.w,
        h = shade.h,
        kb = bytes.div_ceil(1024),
    ));

    // 5. Previews beside the masters, and the ledger.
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

/// How far `(x, y)` lies inside the rounded rectangle `[centre |x|, width, height, corner radius]` on
/// either side (negative outside it).
fn inset([x, y]: [f32; 2], [cx, w, h, r]: [f32; 4]) -> f32 {
    let (u, v) = ((x.abs() - cx).abs() - (0.5 * w - r), y.abs() - (0.5 * h - r));
    r - u.max(0.0).hypot(v.max(0.0)) - u.max(v).min(0.0)
}

/// A turned or brushed metal whose highlight lies in line with the lamp, as on a real turned ring
/// (`across`; the library's own default lies a quarter turn off).
fn grained(m: Mat, rough: f32, name: &str) -> Mat {
    m.rough(rough).set("across", true).named(name)
}

/// The materials of every metal part, by [`slot`]. The body is the film's bead-blasted aluminium with
/// polished edges, its plate a darker turned metal, so that the printed figures stand out on it.
fn materials() -> Vec<Mat> {
    /// The film's natural aluminium (its housing, `ec65a6fa`).
    const ALUMINIUM: [f32; 3] = [0.84, 0.88, 0.95];
    vec![
        mat::machined_alu().color(ALUMINIUM).rough(0.30).named("fm_body"),
        mat::polished(metal::ALUMINIUM).rough(0.15).named("fm_lip"),
        grained(
            mat::brushed([0.16, 0.165, 0.18]).set("aniso", 0.85).set("grain", 0.8),
            0.34,
            "fm_ledge",
        ),
        grained(mat::spun([0.20, 0.204, 0.215]), 0.36, "fm_plate"),
        mat::matte([0.012, 0.012, 0.014]).named("fm_wall"),
        grained(mat::spun(ALUMINIUM), 0.30, "fm_land"),
        grained(mat::spun([0.10, 0.102, 0.11]), 0.42, "fm_track"),
        grained(mat::spun(metal::GUNMETAL), 0.26, "fm_seat"),
        black_glass(),
    ]
}

/// The black glass under the gear and over the side displays.
fn black_glass() -> Mat {
    Mat::new("dielectric", "fm_glass")
        .color([0.0015, 0.0015, 0.002])
        .rough(0.11)
        .set("spec", 0.5)
}

/// The passes of a plate: the beauty at the three key azimuths.
const PASSES: Passes = Passes {
    swing: true,
    ..Passes::BEAUTY
};

/// The lights of TJX's film over the whole dash: the hero rig, its key hard and its two strips low, and
/// four big soft lights round it for the rims, all [`SPREAD`] times as far away; and one long pane
/// straight above, dim, which lies on the flat black glass.
fn plate_rig() -> Rig {
    let (span, key) = (FRAME[2] - FRAME[0], SWING[0]);
    let mut rig = Rig::hero(span, key);
    let (el, power) = SURROUND;
    rig.lights.extend(
        [("wall_t", -90.0), ("wall_r", 0.0), ("wall_b", 90.0), ("wall_l", 180.0)]
            .map(|(name, az)| Light::soft(name, az, el, span * 2.2, span * 1.3, power)),
    );
    rig.lights.push(
        Light::strip("pane", -96.0, 79.5, span * 2.2, span * 1.5, span * 0.15, 0.05)
            .tint([0.93, 0.97, 1.0])
            .fixed(),
    );
    for light in &mut rig.lights {
        light.dist *= SPREAD;
        light.size = light.size.map(|px| px * SPREAD);
    }
    rig.exposure = EXPOSURE;
    rig
}

/// An empty scene over [`FRAME`] under `rig`.
fn scene(name: &str, rig: Rig) -> Scene {
    let [x0, y0, x1, y1] = FRAME;
    let mut s = Scene::new(name, Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE));
    s.rig = rig;
    s.samples = SAMPLES;
    s
}

/// The metal and the clear glass: everything but the tubes' cores.
fn still_parts() -> Vec<Part> {
    let at = [0.0, 0.0];
    let turned = |name: &str, p: Profile| Part::lathe(name, at, 0.0, p, materials());
    let clear = || mat::glass([1.0, 1.0, 1.0]).set("ior", 1.72).named("fm_tube");
    let mut parts = vec![
        Part::mesh("cast", at, 0.0, cast::cast(), materials()),
        turned("bezel", turned::bezel()),
        turned("seat", turned::seat(cast::BORE)),
        turned("collar", turned::collar()),
        Part::mesh(
            "arc_glass",
            at,
            0.0,
            arc_rod(turned::ARC.glass, 6.0, 48, |_| 0),
            vec![clear()],
        ),
        Part::lathe(
            "thin_glass",
            at,
            0.0,
            torus(turned::THIN.glass, 24, |_| 0),
            vec![clear()],
        ),
    ];
    for (side, sx) in [("l", -1.0_f32), ("r", 1.0)] {
        parts.push(Part::mesh(
            &format!("opening_{side}"),
            at,
            0.0,
            cast::opening(sx),
            materials(),
        ));
        let edge = Mat::new("dielectric", "fm_glass_edge")
            .color([0.02, 0.024, 0.028])
            .rough(0.05)
            .set("spec", 1.0)
            .set("coat", 1.0)
            .set("coat_rough", 0.03);
        parts.push(Part::mesh(
            &format!("cover_{side}"),
            at,
            0.0,
            turned::cover_glass(sx),
            vec![black_glass(), edge],
        ));
    }
    parts
}

/// A rod in the arc's place, `past` degrees longer than the scale at each end.
fn arc_rod(rad: f32, past: f32, around: u8, slot: impl Fn(f32) -> u8) -> crate::hero::geom::Mesh {
    let (from, to) = (turned::SCALE_FROM, turned::SCALE_FROM + turned::SCALE_SWEEP);
    turned::rod(turned::ARC, rad, (from - past, to + past), around, slot)
}

/// A full ring in the thin tube's place, turned in one piece so that it has no joint; `slot` as for
/// [`turned::rod`].
fn torus(rad: f32, around: u8, slot: impl Fn(f32) -> u8) -> Profile {
    let mut p = Profile::new();
    let step = std::f32::consts::TAU / f32::from(around);
    p.points = (0..=around)
        .map(|k| {
            // Outside, over the top, inside, and back under the foot.
            let (sin, cos) = (step * f32::from(k)).sin_cos();
            ProfilePoint {
                r: turned::THIN.axis + rad * cos,
                z: turned::THIN.z + rad * sin,
                mat: slot((step * (f32::from(k) + 0.5)).sin()),
                sharp: false,
            }
        })
        .collect();
    p
}

/// The hardware scene over [`FRAME`], both tubes dark: frosted cores in clear glass.
fn hardware_scene() -> Scene {
    let mut s = scene("faraday_mandala_hardware", plate_rig());
    s.passes = PASSES;
    s.parts = still_parts();
    let dark = || mat::matte([0.30, 0.31, 0.33]).rough(0.5).named("fm_core");
    s.add(Part::mesh(
        "arc_core",
        [0.0, 0.0],
        0.0,
        arc_rod(turned::ARC.core, 0.0, 36, |_| 0),
        vec![dark()],
    ));
    s.add(Part::lathe(
        "thin_core",
        [0.0, 0.0],
        0.0,
        torus(turned::THIN.core, 20, |_| 0),
        vec![dark()],
    ));
    s
}

/// The strip of a lit core for the height of its middle (1 = its top; the lower half is as its side).
fn strip(up: f32) -> u8 {
    (up.clamp(0.0, 1.0) * f32::from(STRIPS - 1)).round() as u8
}

/// The materials of a lit core, from its side to its top: brightest along the top, and there partly
/// white. `colour` says which channels of [`LAMPS_FILE`] its light and its white go into.
fn core_strips(name: &str, colour: impl Fn(f32) -> [f32; 3]) -> Vec<Mat> {
    (0..STRIPS)
        .map(|i| {
            let hot = (f32::from(i) / f32::from(STRIPS - 1)).powf(CORE_HOT);
            let light = CORE_TOP * (CORE_SIDE + (1.0 - CORE_SIDE) * hot);
            mat::emissive(colour(hot), light).named(&format!("{name}_{i}"))
        })
        .collect()
}

/// The tubes lit, and nothing else: no other light, no room to mirror. With `glow` a thin line of light
/// over the arc lights the metal beside it; that line hides the tube, so [`join_lamps`] takes the tube
/// from the scene without it.
fn lamp_scene(glow: bool) -> Scene {
    let mut rig = plate_rig();
    rig.lights.clear();
    (rig.hdri, rig.exposure) = (0.0, 0.0);
    let name = if glow {
        "faraday_mandala_lamps_glow"
    } else {
        "faraday_mandala_lamps"
    };
    let mut s = scene(name, rig);
    s.passes = Passes::BEAUTY;
    s.parts = still_parts();
    let at = [0.0, 0.0];
    let arc = core_strips("fm_arc", |hot| [1.0, hot, 0.0]);
    s.add(Part::mesh(
        "arc_core",
        at,
        0.0,
        arc_rod(turned::ARC.core, 0.0, 36, strip),
        arc,
    ));
    let thin = core_strips("fm_thin", |_| [0.0, 0.0, 1.0]);
    s.add(Part::lathe(
        "thin_core",
        at,
        0.0,
        torus(turned::THIN.core, 20, strip),
        thin,
    ));
    if glow {
        let (over, rad) = GLOW_LINE;
        let line = arc_rod(rad, -1.0, 12, |_| 0);
        let light = mat::emissive([1.0, 0.0, 0.0], CORE_TOP * GLOW).named("fm_glow");
        s.add(Part::mesh("glow", at, turned::ARC.glass + over, line, vec![light]));
    }
    s
}

/// [`LAMPS_FILE`] from its two renders: the tubes from `tubes`, all the metal beside them from `glow`.
fn join_lamps(tubes: &Img, glow: &Img) -> Img {
    let on_glass = |r: f32| {
        [turned::ARC, turned::THIN]
            .map(|t| (t.glass + 0.5 - (r - t.axis).abs()).clamp(0.0, 1.0))
            .into_iter()
            .fold(0.0_f32, f32::max)
    };
    Img::from_fn(tubes.w, tubes.h, 3, |x, y| {
        let [px, py] = [x as f32 + 0.5 + FRAME[0], y as f32 + 0.5 + FRAME[1]];
        let k = on_glass(px.hypot(py));
        let of = |im: &Img, c: usize| img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3);
        let mix = |c: usize| img::srgb_encode(of(glow, c) + (of(tubes, c) - of(glow, c)) * k);
        [mix(0), mix(1), mix(2), 1.0]
    })
}

/// [`SHADE_FILE`]: black, as opaque as the light that is missing there.
fn liquid_shade() -> Img {
    let side = 2 * SHADE_HALF as usize;
    let at = |i: usize| i as f32 + 0.5 - SHADE_HALF;
    Img::from_fn(side, side, 4, |x, y| {
        let light = turned::light_on_liquid([at(x), at(y)], SWING[0]);
        [0.0, 0.0, 0.0, 1.0 - light]
    })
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
    use crate::hero::geom::Outline;

    /// The cockpit envelope round its anchor, local px: x −720..720, y −320..240.
    const ENVELOPE: [f32; 4] = [-720.0, -320.0, 720.0, 240.0];

    /// Every point of a part as (x, y); a turned part gives its widest ring's four ends.
    fn seen(part: &Part) -> Vec<[f32; 2]> {
        match &part.shape {
            crate::hero::part::Shape::Mesh(m) => m.verts.iter().map(|v| [v[0], v[1]]).collect(),
            crate::hero::part::Shape::Lathe(p) => {
                let r = p.extents().1;
                vec![[-r, 0.0], [r, 0.0], [0.0, -r], [0.0, r]]
            }
            crate::hero::part::Shape::Extrude { outline, .. } => outline.points.clone(),
        }
    }

    #[test]
    fn every_part_sits_inside_the_frame_and_the_frame_inside_the_cockpit_envelope() {
        let [x0, y0, x1, y1] = FRAME;
        // Drawn RISE px higher, the frame fills the envelope's height.
        assert!(x0 >= ENVELOPE[0] && x1 <= ENVELOPE[2]);
        assert_eq!([y0 - RISE, y1 - RISE], [ENVELOPE[1], ENVELOPE[3]]);
        for part in &hardware_scene().parts {
            for [x, y] in seen(part) {
                let inside = x > x0 && x < x1 && y > y0 - 0.5 && y < y1 + 0.5;
                assert!(inside, "{} reaches ({x}, {y})", part.name);
            }
        }
    }

    #[test]
    fn every_face_has_its_material() {
        for part in hardware_scene().parts.iter().chain(&lamp_scene(true).parts) {
            let slots: Vec<u8> = match &part.shape {
                crate::hero::part::Shape::Mesh(m) => {
                    let n = m.verts.len() as u32;
                    assert!(m.faces.iter().flatten().all(|&i| i < n), "{}", part.name);
                    assert_eq!(m.mats.len(), m.faces.len(), "{}", part.name);
                    m.mats.clone()
                }
                crate::hero::part::Shape::Lathe(p) => p.points.iter().map(|q| q.mat).collect(),
                crate::hero::part::Shape::Extrude { .. } => vec![0],
            };
            let last = slots.into_iter().max().unwrap();
            assert!(usize::from(last) < part.mats.len(), "{}: slot {last}", part.name);
        }
        // The list of metals is in the order of its slots.
        let names: Vec<String> = materials().iter().map(|m| m.name().to_owned()).collect();
        for (at, name) in [
            (slot::BODY, "fm_body"),
            (slot::LIP, "fm_lip"),
            (slot::LEDGE, "fm_ledge"),
            (slot::PLATE, "fm_plate"),
            (slot::WALL, "fm_wall"),
            (slot::LAND, "fm_land"),
            (slot::TRACK, "fm_track"),
            (slot::SEAT, "fm_seat"),
            (slot::GLASS, "fm_glass"),
        ] {
            assert_eq!(names[usize::from(at)], name);
        }
    }

    #[test]
    fn the_inset_is_the_distance_from_a_rounded_outline() {
        let [cx, w, h, r] = POD;
        for by in [-1.5_f32, 0.0, 6.0] {
            for [x, y] in Outline::rrect(-cx, 0.0, w - 2.0 * by, h - 2.0 * by, r - by, 18).points {
                assert!((inset([x, y], POD) - by).abs() < 1e-3, "({x}, {y}) for {by}");
            }
        }
    }

    #[test]
    fn the_plate_is_one_assembly_in_the_films_light_with_its_tubes_dark() {
        let s = hardware_scene();
        assert_eq!((s.rigs().len(), s.parts.len()), (SWING.len(), 6 + 4 + 2));
        assert!(
            !s.to_json(Path::new("out")).to_string().contains("emit_strength"),
            "a lamp is lit"
        );
        // The hero rig stands as far out as in the film, with a wall of light on every side.
        let far = (FRAME[2] - FRAME[0]) * 2.2 * SPREAD;
        assert!((s.rig.lights[0].dist - far).abs() < 1.0);
        assert_eq!(s.rig.lights.iter().filter(|l| l.name.starts_with("wall_")).count(), 4);
        // The pane over the glass stays put while the key turns with lateral G.
        for (light, turns) in [("key", true), ("wall_t", true), ("pane", false)] {
            let rigs = s.rigs();
            let az: Vec<f32> = rigs
                .iter()
                .filter_map(|r| r.lights.iter().find(|l| l.name == light).map(|l| l.az))
                .collect();
            assert_eq!(az.len(), SWING.len(), "{light}");
            assert_eq!(az.iter().any(|a| (a - az[0]).abs() > 1.0), turns, "{light}: {az:?}");
        }
        const { assert!(HIGHLIGHT_CAP.0 < HIGHLIGHT_CAP.1 && HIGHLIGHT_CAP.1 < 0.35) };
    }

    #[test]
    fn the_lamps_are_lit_alone_and_brightest_along_their_tops() {
        let (tubes, glow) = (lamp_scene(false), lamp_scene(true));
        for s in [&tubes, &glow] {
            assert!(s.rig.lights.is_empty() && s.rig.hdri == 0.0 && s.rig.exposure == 0.0);
            assert_eq!(s.rigs().len(), 1 + s.swing.len());
            assert!(!s.passes.swing, "one render is enough");
        }
        assert_eq!(glow.parts.len(), tubes.parts.len() + 1);
        assert_eq!([strip(-1.0), strip(0.0), strip(1.0)], [0, 0, STRIPS - 1]);
        let light = |m: &Mat| m.to_json()["emit_strength"].as_f64().unwrap();
        let core = core_strips("c", |hot| [1.0, hot, 0.0]);
        assert!(core.windows(2).all(|w| light(&w[1]) > light(&w[0])));
        assert!((light(&core[usize::from(STRIPS) - 1]) - f64::from(CORE_TOP)).abs() < 1e-6);
    }

    /// The pixel of a plate at `(x, y)` round the dish's centre.
    fn px(x: f32, y: f32) -> (usize, usize) {
        ((x - FRAME[0]) as usize, (y - FRAME[1]) as usize)
    }

    fn blank(rgba: [f32; 4]) -> Img {
        let (w, h) = ((FRAME[2] - FRAME[0]) as usize, (FRAME[3] - FRAME[1]) as usize);
        Img::from_fn(w, h, 4, |_, _| rgba)
    }

    #[test]
    fn the_lamps_picture_takes_each_tube_and_the_metal_from_its_own_render() {
        let joined = join_lamps(&blank([0.8, 0.4, 0.2, 1.0]), &blank([0.1, 0.0, 0.0, 1.0]));
        let at = |r: f32| {
            let (x, y) = px(r, 0.0);
            [0, 1, 2].map(|c| joined.get(x, y, c))
        };
        for r in [turned::ARC.axis, turned::THIN.axis] {
            let got = at(r);
            assert!(
                (got[0] - 0.8).abs() < 0.01 && (got[1] - 0.4).abs() < 0.01,
                "{r}: {got:?}"
            );
        }
        for r in [60.0, 150.0, 212.0, 260.0] {
            assert!((at(r)[0] - 0.1).abs() < 0.01 && at(r)[1] < 0.01, "{r}: {:?}", at(r));
        }
    }

    #[test]
    fn the_shade_is_deep_under_the_bezel_towards_the_key_and_clear_beside_it() {
        let shade = liquid_shade();
        let at = |x: f32, y: f32| shade.get((x + SHADE_HALF) as usize, (y + SHADE_HALF) as usize, 3);
        assert!(at(-140.0, -140.0) > 0.9 && at(-112.0, -112.0) < 0.1);
        // The far side lies darker, and is not black.
        assert!((0.6..0.85).contains(&at(112.0, 112.0)), "{}", at(112.0, 112.0));
        // Its square ends under the bezel and holds no colour.
        const { assert!(SHADE_HALF > turned::BEZEL.0 + 2.0 && SHADE_HALF < turned::BEZEL.1) };
        assert!((0..shade.w).all(|x| (0..3).all(|c| shade.get(x, x, c) == 0.0)));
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
