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
//! - **The cast body** ([`cast`]): one piece of aluminium with a fine rail and groove along its outline.
//!   It holds the turned scale plate and grows into both side displays, each a rolled lip, a dark ledge,
//!   a fine land and a black wall, with domed glass over a black panel. The cluster prints the scale on
//!   the plate, lets the amber and red zones into its track, and writes the rpm (left) and the speed
//!   (right) under the glass.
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
/// The second light of the metal, broad and soft, low on the key's side: the angle off the zenith it begins
/// at and half the width of that edge, the angles beside the key's azimuth its light falls between (all in
/// degrees), and its light as a multiple of the lamp's in its middle. Only the steepest slope that faces the
/// key sees it, so each cell of the net holds one crescent, all on one side, and black lies between it and
/// the dot in the cell's middle (gate, 2026-12-22, look 2, point 1).
const LOW_FROM_DEG: (f32, f32) = (17.4, 1.7);
const LOW_BESIDE_DEG: (f32, f32) = (4.0, 56.0);
const LOW_LIGHT: f32 = 1.27;

/// Exposure of the plates (stops). Every metal has its measured reflectance and the lights are those of
/// TJX's film; this is what brings the plates down to the 20% a static part may show. At -4.5 the body lay
/// at half the film's light (look 2, `beside_film.py`).
const EXPOSURE: f32 = -4.14;
/// The film's product table: how much further out every light of [`Rig::hero`] stands, so that it lies
/// evenly over the whole dash (the Bugatti recipe, `ec65a6fa`, l.978).
const SPREAD: f32 = 2.2;
/// The elevation and the power of the one big soft light in front of the dash, which its lower rims
/// mirror. The film's table has four of them, one on each side; three gave the housing one even grey.
const FRONT: (f32, f32) = (30.0, 0.24);
/// The broad lights over the housing, which stay put while the key turns: azimuth, elevation (degrees) and
/// distance (local px), length and width, power. They stand so near that the metal under them is bright
/// and fades along the housing: lit from afar alone, a level face shows one value. Weighed one by one
/// beside TJX's film: there the housing's outer 20 px have .135 on the left and .109 on the right, its
/// upper edge falls from .18 at the left end to .04, and its faces lie at about .04. Weigh them on a
/// Blender render: `--sketch` shows the metal beside so near a lamp up to three times too dark.
const HOUSING_LIGHTS: [(&str, [f32; 3], [f32; 2], f32); 5] = [
    ("pod_l", [-176.0, 13.0, 920.0], [600.0, 400.0], 1.2),
    ("edge_t", [-125.0, 40.0, 850.0], [700.0, 400.0], 1.04),
    ("edge_b", [160.0, 20.0, 750.0], [500.0, 300.0], 0.72),
    ("edge_r", [-4.0, 14.0, 900.0], [500.0, 120.0], 1.0),
    ("arm_r", [0.0, 39.8, 468.6], [320.0, 150.0], 0.12),
];

/// The light of the two tubes, for the cluster to add: red holds the arc in its own colour, green what
/// turns white along its hot top, blue the thin tube round the gear. White is the brightest of a core.
const LAMPS_FILE: &str = "lamps.png";
/// Strips of a lit core from its side to its top, how bright its side is, and how fast it turns hot.
const STRIPS: u8 = 17;
const CORE_SIDE: f32 = 0.16;
const CORE_HOT: f32 = 1.7;
/// How narrow the line is that turns white along the top (a power of the core's own heat): as wide as the
/// core it made the tube a flat stroke, at 4 it is a filament of about 4 px.
const CORE_LINE: f32 = 4.0;
/// How bright a lit core is at its top in [`LAMPS_FILE`]: under white, so that nothing clips.
const CORE_TOP: f32 = 0.95;
/// The arc's light on the metal beside it comes from the core and from a thin line over the glass, as
/// far over it and as thick as this, [`GLOW`] times as bright as the core's top: the tube alone, half
/// sunk in its seat, lit nothing but the seat (look 1).
const GLOW_LINE: (f32, f32) = (1.0, 1.2);
const GLOW: f32 = 2.6;

/// The rod of coloured glass in the scale's track, where the amber and the red zone run. The cluster
/// uncovers it from a car's first shift stage to its limiter, so it is rendered along the whole scale, in
/// two pictures (Project Lead, 2026-12-22: a painted strip looked flat beside a real tube). The first is
/// the rod over a black core: what its glass mirrors, under each of the three keys a channel.
const ZONE_FILE: &str = "zone.png";
/// The second is its colour, for the cluster to lay on it: red what the core shows of its tint in the
/// studio's light, green the core alight and its light on the plate, blue the line along its hot top.
const ZONE_LIGHT_FILE: &str = "zone_light.png";
/// The tint's brightest twentieth stands at this value in [`ZONE_LIGHT_FILE`].
const TINT_TOP: f32 = 0.9;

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
        "| `{LAMP_ENV_FILE}` | what the liquid metal mirrors: one lamp of milky glass straight above the dish, twelve dim lamps behind it, and a broad soft light low on the key's side, in the dark | {n}x{n} | {kb} KB | comfyui:faraday_mandala::LAMP_HEAD (SDXL base 1.0 and refiner 1.0 over the drawing `lamp_drawing` at denoise {LAMP_DENOISE}, ControlNet canny on the drawing, 1024², dpmpp_2m karras, 4x-UltraSharp, not tiled) seed={seed} prompt=\"{prompt}\", then `lamp_env` (octahedral, z at the viewer in the middle, full light to {full}° of the zenith, none from {none}°; the low light from {low}° off the zenith within {beside}° of the key's azimuth at {LOW_LIGHT} times the lamp's middle; white = {LAMP_RANGE} times the light in the lamp's middle) | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp upscaler (CC BY-NC-SA 4.0, non-commercial; kept by TJX 2026-12-09, not for resale); MIT (asset-forge) | the environment of the metal's glass. Master `comfyui/{file}` |",
        n = LAMP_ENV_SIZE,
        full = LAMP_FADE_DEG.0,
        none = LAMP_FADE_DEG.1,
        low = LOW_FROM_DEG.0,
        beside = LOW_BESIDE_DEG.1,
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

    // 3. Blender: what the two tubes light up, alone in the dark: the tubes themselves, and the metal; then
    //    the zones' rod, dark over a black and over a white core, and lit.
    let mut one = |scene: Scene| -> Result<Img> {
        let Some(master) = scene.render(&ctx.paths, &scratch.join(&scene.name))?.beauty.pop() else {
            return Err(tool_err("faraday_mandala", format!("no render of {}", scene.name)));
        };
        let im = img::box_down(&img::load(&master)?, MASTER_SCALE as usize);
        masters.push(master);
        Ok(im)
    };
    let lit = [one(lamp_scene(Lit::Tubes, false))?, one(lamp_scene(Lit::Tubes, true))?];
    let white = one(zone_scene(true))?;
    let zone_lit = [one(lamp_scene(Lit::Zone, false))?, one(lamp_scene(Lit::Zone, true))?];
    let dark = zone_scene(false)
        .render(&ctx.paths, &scratch.join("faraday_mandala_zone"))?
        .beauty;
    let mut keys = Vec::with_capacity(SWING.len());
    for master in dark {
        keys.push(img::box_down(&img::load(&master)?, MASTER_SCALE as usize));
        masters.push(master);
    }
    let [k0, k1, k2] = keys.as_slice() else {
        return Err(tool_err(
            "faraday_mandala",
            format!("{} renders of the zones' rod, expected {}", keys.len(), SWING.len()),
        ));
    };
    let capped = [k0, k1, k2].map(|im| {
        let mut im = im.clone();
        img::cap_highlights(&mut im, HIGHLIGHT_CAP.0, HIGHLIGHT_CAP.1);
        im
    });
    let [rest, left, right] = SWING;
    for (name, im, what, from) in [
        (
            ZONE_FILE,
            join_zone([&capped[1], &capped[0], &capped[2]]),
            format!("the rod of clear glass in the scale's track over a black core: its brightness with the key at {left}° in red, {rest}° in green, {right}° in blue"),
            "`zone_scene(false)` through `join_zone`. Masters `hero_faraday_mandala_zone/`",
        ),
        (
            ZONE_LIGHT_FILE,
            join_zone_light(&white, k0, &zone_lit[0], &zone_lit[1]),
            "the colour of that rod: red its tint in the studio's light, green its core alight with its light on the plate, blue the line along its hot top".to_owned(),
            "`zone_scene(true)` less `zone_scene(false)`, and `lamp_scene(Lit::Zone, ..)`, through `join_zone_light`. Masters `hero_faraday_mandala_tint/`, `hero_faraday_mandala_zone_lamps/`, `hero_faraday_mandala_zone_lamps_glow/`",
        ),
    ] {
        let bytes = img::save_png(&im, &out_dir.join(name), false, true)?;
        rows.push(format!(
            "| `{name}` | {what} (sRGB, opaque) | {w}x{h} | {kb} KB | blender:hero (Cycles {SAMPLES} samples, the same assembly, rig and exposure as the plate) seed=0 | MIT (asset-forge) | uncovered from a car's first shift stage to its limiter, in the caution and the warning colour. {from} (16-bit) |",
            w = im.w,
            h = im.h,
            kb = bytes.div_ceil(1024),
        ));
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
        // Dark and finely turned: a rougher plate shone like a fan towards every low light and took the
        // figures printed on it under 2.5:1 at the glance.
        grained(mat::spun([0.07, 0.0714, 0.0756]), 0.26, "fm_plate"),
        mat::matte([0.012, 0.012, 0.014]).named("fm_wall"),
        grained(mat::spun(ALUMINIUM), 0.30, "fm_land"),
        grained(mat::spun([0.028, 0.0286, 0.031]), 0.30, "fm_track"),
        grained(mat::spun(metal::GUNMETAL), 0.26, "fm_seat"),
        black_glass(),
    ]
}

/// The black glass under the gear and over the side displays.
fn black_glass() -> Mat {
    Mat::new("dielectric", "fm_glass")
        .color([0.0015, 0.0015, 0.002])
        .rough(0.11)
        .set("spec", 0.35)
}

/// The passes of a plate: the beauty at the three key azimuths.
const PASSES: Passes = Passes {
    swing: true,
    ..Passes::BEAUTY
};

/// The lights of TJX's film over the whole dash: the hero rig, its key hard and its two strips low, a big
/// soft light in front of it for the rims, all [`SPREAD`] times as far away; one long pane straight above,
/// dim, which lies on the black glass; and the [`HOUSING_LIGHTS`].
fn plate_rig() -> Rig {
    let (span, key) = (FRAME[2] - FRAME[0], SWING[0]);
    let mut rig = Rig::hero(span, key);
    for light in &mut rig.lights {
        // Less of the key and the skies, which lift every face alike, and more of the low rim.
        light.power *= match light.name {
            "key" => 0.65,
            "rim" => 1.2,
            "kick" => 0.6,
            _ => 0.9,
        };
    }
    let (el, power) = FRONT;
    rig.lights
        .push(Light::soft("front", 90.0, el, span * 2.2, span * 1.3, power));
    rig.lights.push(
        Light::strip("pane", -96.0, 79.5, span * 2.2, span * 1.5, span * 0.15, 0.045)
            .tint([0.93, 0.97, 1.0])
            .fixed(),
    );
    for light in &mut rig.lights {
        light.dist *= SPREAD;
        light.size = light.size.map(|px| px * SPREAD);
    }
    rig.lights.extend(
        HOUSING_LIGHTS.map(|(name, [az, el, dist], [len, wide], power)| {
            Light::strip(name, az, el, dist, len, wide, power).fixed()
        }),
    );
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

/// The clear glass of the tubes.
fn clear_glass() -> Mat {
    mat::glass([1.0, 1.0, 1.0]).set("ior", 1.72).named("fm_tube")
}

/// The metal and the clear glass: everything but the tubes' cores.
fn still_parts() -> Vec<Part> {
    let at = [0.0, 0.0];
    let turned = |name: &str, p: Profile| Part::lathe(name, at, 0.0, p, materials());
    let mut parts = vec![
        Part::mesh("cast", at, 0.0, cast::cast(), materials()),
        turned("bezel", turned::bezel()),
        turned("seat", turned::seat(cast::BORE)),
        turned("collar", turned::collar()),
        Part::mesh(
            "arc_glass",
            at,
            0.0,
            scale_rod(turned::ARC, turned::ARC.glass, 3.0, 48, |_| 0),
            vec![clear_glass()],
        ),
        Part::mesh("arc_caps", at, 0.0, turned::caps(), materials()),
        Part::lathe(
            "thin_glass",
            at,
            0.0,
            torus(turned::THIN.glass, 24, |_| 0),
            vec![clear_glass()],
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

/// A rod with the radius `rad` along `tube`'s circle, `past` degrees longer than the scale at each end.
fn scale_rod(tube: turned::Tube, rad: f32, past: f32, around: u8, slot: impl Fn(f32) -> u8) -> crate::hero::geom::Mesh {
    let (from, to) = (turned::SCALE_FROM, turned::SCALE_FROM + turned::SCALE_SWEEP);
    turned::rod(tube, rad, (from - past, to + past), around, slot)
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
    let dark = || mat::matte([0.21, 0.217, 0.23]).rough(0.5).named("fm_core");
    s.add(Part::mesh(
        "arc_core",
        [0.0, 0.0],
        0.0,
        scale_rod(turned::ARC, turned::ARC.core, 0.0, 36, |_| 0),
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

/// The materials of a lit core, from its side to its top: brightest along the top, and white in a thin
/// line there. `colour` says which channels of [`LAMPS_FILE`] its light and its white go into.
fn core_strips(name: &str, colour: impl Fn(f32) -> [f32; 3]) -> Vec<Mat> {
    (0..STRIPS)
        .map(|i| {
            let hot = (f32::from(i) / f32::from(STRIPS - 1)).powf(CORE_HOT);
            let light = CORE_TOP * (CORE_SIDE + (1.0 - CORE_SIDE) * hot);
            mat::emissive(colour(hot.powf(CORE_LINE)), light).named(&format!("{name}_{i}"))
        })
        .collect()
}

/// The rod of the zones in the plate's track: its clear glass over a core of `core`'s materials, `around`
/// faces round it, by [`strip`] where they are more than one.
fn zone_rod(core: Vec<Mat>, around: u8) -> [Part; 2] {
    let lit = core.len() > 1;
    let part = |name: &str, mesh, mats| Part::mesh(name, [0.0, 0.0], 0.0, mesh, mats);
    [
        part(
            "zone_glass",
            scale_rod(turned::ZONE, turned::ZONE.glass, 1.0, 40, |_| 0),
            vec![clear_glass()],
        ),
        part(
            "zone_core",
            scale_rod(turned::ZONE, turned::ZONE.core, 0.4, around, |up| {
                if lit {
                    strip(up)
                } else {
                    0
                }
            }),
            core,
        ),
    ]
}

/// The hardware with the zones' rod in it, dark: over a black core for [`ZONE_FILE`], or (`tint`) over a
/// white one, whose light, less the black one's, is what a tint shows.
fn zone_scene(tint: bool) -> Scene {
    let mut s = hardware_scene();
    let (name, grey) = if tint { ("tint", 0.8) } else { ("zone", 0.004) };
    s.name = format!("faraday_mandala_{name}");
    if tint {
        s.passes = Passes::BEAUTY;
    }
    s.parts.extend(zone_rod(
        vec![mat::matte([grey; 3]).rough(0.5).named("fm_zone_core")],
        32,
    ));
    s
}

/// What is alight in a [`lamp_scene`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lit {
    /// The rev arc and the thin tube round the gear.
    Tubes,
    /// The rod of the amber and red zones.
    Zone,
}

/// Tubes alight, and nothing else: no other light, no room to mirror. With `glow` a thin line of light over
/// the arc or the rod lights the metal beside it; that line hides the tube, so [`join_lamps`] takes the tube
/// from the scene without it.
fn lamp_scene(lit: Lit, glow: bool) -> Scene {
    let mut rig = plate_rig();
    rig.lights.clear();
    (rig.hdri, rig.exposure) = (0.0, 0.0);
    let stem = if lit == Lit::Tubes { "lamps" } else { "zone_lamps" };
    let mut s = scene(
        &format!("faraday_mandala_{stem}{}", if glow { "_glow" } else { "" }),
        rig,
    );
    s.passes = Passes::BEAUTY;
    s.parts = still_parts();
    let at = [0.0, 0.0];
    // The tube that the line of light lies over, and the channel its light goes into.
    let (tube, channel) = match lit {
        Lit::Tubes => {
            let arc = core_strips("fm_arc", |hot| [1.0, hot, 0.0]);
            let rod = scale_rod(turned::ARC, turned::ARC.core, 0.0, 72, strip);
            s.add(Part::mesh("arc_core", at, 0.0, rod, arc));
            let thin = core_strips("fm_thin", |_| [0.0, 0.0, 1.0]);
            s.add(Part::lathe(
                "thin_core",
                at,
                0.0,
                torus(turned::THIN.core, 40, strip),
                thin,
            ));
            (turned::ARC, [1.0, 0.0, 0.0])
        }
        Lit::Zone => {
            s.parts
                .extend(zone_rod(core_strips("fm_zone", |hot| [0.0, 1.0, hot]), 72));
            (turned::ZONE, [0.0, 1.0, 0.0])
        }
    };
    if glow {
        let (over, rad) = GLOW_LINE;
        let line = scale_rod(tube, rad, -1.0, 12, |_| 0);
        let light = mat::emissive(channel, CORE_TOP * GLOW).named("fm_glow");
        s.add(Part::mesh("glow", at, tube.glass + over, line, vec![light]));
    }
    s
}

/// The light in a channel of a render, linear.
fn light_of(im: &Img, x: usize, y: usize, c: usize) -> f32 {
    img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3)
}

/// How much of the pixel `(x, y)` of a picture over [`FRAME`] one of `tubes` covers.
fn on_glass(tubes: &[turned::Tube], x: usize, y: usize) -> f32 {
    let r = (x as f32 + 0.5 + FRAME[0]).hypot(y as f32 + 0.5 + FRAME[1]);
    let over = |t: &turned::Tube| (t.glass + 0.5 - (r - t.axis).abs()).clamp(0.0, 1.0);
    tubes.iter().map(over).fold(0.0, f32::max)
}

/// [`ZONE_FILE`]: the rod over its black core, the brightness under each key in a channel of its own (the
/// kit's `Relight` wants the key swung left, at rest, swung right), and nothing beside the rod.
fn join_zone(keys: [&Img; 3]) -> Img {
    Img::from_fn(keys[0].w, keys[0].h, 3, |x, y| {
        let k = (2.0 * on_glass(&[turned::ZONE], x, y)).min(1.0);
        let [r, g, b] = keys.map(|im| {
            let lum = 0.2126 * light_of(im, x, y, 0) + 0.7152 * light_of(im, x, y, 1) + 0.0722 * light_of(im, x, y, 2);
            img::srgb_encode(lum * k)
        });
        [r, g, b, 1.0]
    })
}

/// [`ZONE_LIGHT_FILE`]: the tint is what the white core shows more than the black one, the light comes from
/// the lit rod, and from `glow` on the metal beside it.
fn join_zone_light(white: &Img, black: &Img, lit: &Img, glow: &Img) -> Img {
    let zone = [turned::ZONE];
    let more = |x: usize, y: usize| (light_of(white, x, y, 1) - light_of(black, x, y, 1)).max(0.0);
    let mut all: Vec<f32> = (0..white.w * white.h)
        .map(|i| (i % white.w, i / white.w))
        .filter(|&(x, y)| on_glass(&zone, x, y) >= 1.0)
        .map(|(x, y)| more(x, y))
        .filter(|&v| v > 1e-4)
        .collect();
    all.sort_by(f32::total_cmp);
    let top = all.get(all.len() * 19 / 20).copied().unwrap_or(1.0);
    Img::from_fn(white.w, white.h, 3, |x, y| {
        let k = on_glass(&zone, x, y);
        let mix = |c: usize| {
            let (a, b) = (light_of(glow, x, y, c), light_of(lit, x, y, c));
            img::srgb_encode(a + (b - a) * k)
        };
        let tint = (more(x, y) / top * TINT_TOP).min(1.0) * k;
        [img::srgb_encode(tint), mix(1), mix(2), 1.0]
    })
}

/// [`LAMPS_FILE`] from its two renders: the tubes from `tubes`, all the metal beside them from `glow`.
fn join_lamps(tubes: &Img, glow: &Img) -> Img {
    Img::from_fn(tubes.w, tubes.h, 3, |x, y| {
        let k = on_glass(&[turned::ARC, turned::THIN], x, y);
        let mix = |c: usize| {
            let (a, b) = (light_of(glow, x, y, c), light_of(tubes, x, y, c));
            img::srgb_encode(a + (b - a) * k)
        };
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
/// the milky glass does. The low light ([`LOW_LIGHT`]) lies round it on the key's side, down to the horizon.
/// The map's white stands for [`LAMP_RANGE`].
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
    let low = |off: f32, x: f32, y: f32| {
        let beside = (y.atan2(x).to_degrees() - SWING[0]).rem_euclid(360.0);
        let step = |from: f32, to: f32, v: f32| {
            let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let (from, half) = LOW_FROM_DEG;
        LOW_LIGHT
            * step(from - half, from + half, off)
            * (1.0 - step(LOW_BESIDE_DEG.0, LOW_BESIDE_DEG.1, beside.min(360.0 - beside)))
            * (1.0 - step(70.0, 90.0, off))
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
    // Outside the lamp there is only the low light, which needs no softening.
    let lit = (none.to_radians().tan() * n as f32 * 0.5 + half + 2.0).ceil();
    Img::from_fn(n, n, 3, |x, y| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let mid = n as f32 * 0.5;
        if (px - mid).abs() + (py - mid).abs() > 2.0 * lit {
            let d = oct_dir(px / n as f32, py / n as f32);
            let off = d[2].clamp(-1.0, 1.0).acos().to_degrees();
            let v = img::srgb_encode(low(off, d[0], d[1]) / LAMP_RANGE);
            return [v, v, v, 1.0];
        }
        let mut acc = 0.0_f32;
        for &(dy, wy) in &taps {
            for &(dx, wx) in &taps {
                let d = oct_dir((px + dx) / n as f32, (py + dy) / n as f32);
                let off = d[2].clamp(-1.0, 1.0).acos().to_degrees();
                acc += wx * wy * (light(off, d[0], d[1]) + low(off, d[0], d[1]));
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
        let lamps = [Lit::Tubes, Lit::Zone].map(|lit| lamp_scene(lit, true).parts);
        for part in zone_scene(false).parts.iter().chain(lamps.iter().flatten()) {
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
        assert_eq!((s.rigs().len(), s.parts.len()), (SWING.len(), 7 + 4 + 2));
        assert!(
            !s.to_json(Path::new("out")).to_string().contains("emit_strength"),
            "a lamp is lit"
        );
        // The hero rig stands as far out as in the film, and the left display has the most light.
        let far = (FRAME[2] - FRAME[0]) * 2.2 * SPREAD;
        assert!((s.rig.lights[0].dist - far).abs() < 1.0);
        let power = |name: &str| s.rig.lights.iter().find(|l| l.name == name).map_or(0.0, |l| l.power);
        assert!(power("pod_l") > power("edge_r") && power("edge_r") > 0.0);
        // The pane over the glass and the housing's own lights stay put while the key turns with lateral G.
        for (light, turns) in [("key", true), ("front", true), ("pane", false), ("pod_l", false)] {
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
        let (tubes, glow) = (lamp_scene(Lit::Tubes, false), lamp_scene(Lit::Tubes, true));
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
    fn the_lamp_map_holds_two_lights_and_keeps_the_picture_upright() {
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
        // Off the lamp there is nothing but the low light on the key's side, up and to the left.
        let c = LAMP_ENV_SIZE as i32 / 2;
        let edge = ((LAMP_FADE_DEG.1 + 3.0 * LAMP_SOFT_DEG).to_radians().tan() * c as f32) as i32 + 2;
        for (dx, dy) in [(edge, 0), (0, edge), (c - 1, 0), (0, c - 1)] {
            assert!(at(dx, dy) < 1e-3, "light at {dx}, {dy}");
        }
        // In the map a point d px along both axes from the middle looks atan(d·√2 / (c − 2d)) off the zenith.
        let off = |d: i32| (d as f32 * 2.0_f32.sqrt()).atan2((c - 2 * d) as f32).to_degrees();
        let dark = (1..c / 2).take_while(|&d| off(d) < LOW_FROM_DEG.0 - LOW_FROM_DEG.1);
        let gap = dark.filter(|&d| off(d) > LAMP_FADE_DEG.1 + 3.0 * LAMP_SOFT_DEG);
        assert!(
            gap.inspect(|&d| assert!(at(-d, -d) < 0.02)).count() >= 2,
            "black between the two lights"
        );
        let lit = (1..c / 2)
            .find(|&d| off(d) > LOW_FROM_DEG.0 + LOW_FROM_DEG.1)
            .unwrap_or(1);
        assert!(
            (at(-lit - 2, -lit - 2) - LOW_LIGHT).abs() < 0.03,
            "{}",
            at(-lit - 2, -lit - 2)
        );
        assert!(
            at(lit + 2, lit + 2) < 1e-3 && at(-lit - 2, lit + 2) < 1e-3,
            "on the key's side only"
        );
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
