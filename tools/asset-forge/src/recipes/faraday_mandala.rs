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
//! - **The pods and necks:** brushed gunmetal, one machined body. The pods have a rolled edge and a
//!   low crown ([`pod_mesh`]), the necks a barrel top ([`neck_mesh`]), so the light changes across
//!   them. Each pod holds an anti-reflection black window behind a sloped, polished edge
//!   ([`window_edge_mesh`]); the cluster writes the rpm (left) and the speed (right) into it.
//! - **The brim,** R 94 to 97: a thin half-round wire of the lip's chrome at the edge of the still
//!   middle ([`brim_profile`]), a plate of its own, because the cluster draws it over the metal.
//! - **No shift lamps** (board r11, Lead · Design's ruling A on the rev-limiter law, 2026-12-15):
//!   the lit band carries the revs, the shift and the limiter.
//!
//! **The lamp head (ComfyUI):** [`LAMP_HEAD`], twelve small lamps behind a ring of frosted glass,
//! seen straight up from the dish in a dark room, as the laboratory of the benchmark photograph
//! has it (Kudrolli and Gollub 1996, Fig. 1). [`lamp_env`] turns it into the octahedral map the
//! kit's metal mirrors: the lamp head within [`LAMP_HALF_DEG`] of the zenith, black everywhere
//! else, so a wave shows it only where its surface is nearly level or stands at the wall's angle,
//! and the steep flanks stay black.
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
/// The brim's inner and outer radius.
pub const BRIM: (f32, f32) = (94.0, 97.0);
/// The pods (mirrored left and right): centre |x|, width, height, corner radius. Their outer edge
/// stops at x ±624, 70 px inside the v14 pods, clear of the car's centre screen (closing panels
/// v14f and v15).
pub const POD: [f32; 4] = [465.0, 318.0, 150.0, 64.0];
/// The pods' rolled edge (radius), the height of the crown behind it and how far in from the
/// outline the crown would peak; and the segments of each rounded corner.
const POD_ROLL: f32 = 3.0;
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
/// The necks' rolled long edges (radius), the height of their barrel top, and how far their foot
/// lies under the dial plane, so they pass beneath the pods.
const NECK_ROLL: f32 = 2.0;
const NECK_CROWN: f32 = 3.5;
const NECK_SINK: f32 = 2.0;
/// The joint where each neck meets the channel's outer wall: a dark gap this wide (px), so the
/// neck reads as a part seated against the dish, not a bar painted under it (closing panel v14f).
const NECK_JOINT_W: f32 = 3.0;
/// Segments of the joint's arcs: it follows the channel's curved wall across the neck's height
/// (re-panel on f58ac408, G18: the straight joint left a wedge of up to 5 px against the wall).
const JOINT_SEGS: usize = 16;
/// The joint's near-black, matte; and the walls nobody sees into.
const JOINT: [f32; 3] = [0.006, 0.006, 0.007];
const WALL: [f32; 3] = [0.012, 0.012, 0.014];

/// The runtime plates' highlight roll-off: knee and cap (linear luminance), under Lead · Design's
/// static-highlight cap of 0.35 (2026-12-15).
const HIGHLIGHT_CAP: (f32, f32) = (0.12, 0.34);
/// The brightness limit the build checks the runtime files against: the 95th percentile of
/// relative luminance over the covered pixels (static parts stay under the 20% burn-in cap).
const LIMIT_P95: f32 = 0.2;

/// The ComfyUI picture the metal mirrors. The negative keeps out daylight, colour, a room and a
/// tilted or off-centre view, since the map needs the lamp head round its own middle.
const LAMP_HEAD: Recipe = Recipe {
    name: "faraday_mandala_lamp_head",
    prompt: "night photograph, view straight up into a round ring lamp switched low in a completely \
             black room, perfectly centred, twelve small round lamps glowing dimly behind one ring of \
             frosted glass, soft light between the lamps, a round dark opening in the middle, thin \
             black metal rim, underexposed, deep black surroundings, monochrome, physics laboratory \
             equipment, sharp",
    negative: "white background, grey background, bright background, daylight, person, camera, table, \
               wall, window, colour, blue, orange, lens flare, haze, smoke, bokeh, tilted, cropped, \
               off-centre, spiral, blurry",
    seed: 81_202,
};
/// Size of the picture's master (px).
const TEXTURE_SIZE: usize = 4096;
/// The runtime map: its file, its size (px; one px is about 0.2 degrees at the zenith) and the
/// light its white stands for, as a multiple of the lamp head's mean.
const LAMP_ENV_FILE: &str = "lamp_head_env.png";
const LAMP_ENV_SIZE: usize = 512;
pub const LAMP_RANGE: f32 = 4.0;
/// The lamp head's half width and the width of its soft edge as the dish sees them (degrees off
/// the zenith), and the light of its darkest part as a share of its mean.
pub const LAMP_HALF_DEG: f32 = 8.5;
const LAMP_EDGE_DEG: f32 = 0.8;
const LAMP_FLOOR: f32 = 0.35;
/// How far the frosted glass spreads each lamp (degrees, one standard deviation).
const LAMP_SOFT_DEG: f32 = 0.35;

/// Exposure of the plates (stops). Every metal has its measured reflectance and the lights are set
/// for that; this is what brings the plates down to the 20% a static part may show.
const EXPOSURE: f32 = -4.5;
/// Roughness of the finishes, chosen on the light sheet of 2026-12-22 (`_look-plate-v25` on the
/// FH6 drive): soft enough that a light becomes a glow with a beginning and an end. The lip's two
/// polished rolls, its spun land, the brushed gunmetal, the windows' edges, and the acrylic's body
/// and clear coat.
const LIP_INNER_ROUGH: f32 = 0.18;
const LIP_OUTER_ROUGH: f32 = 0.22;
const LAND_ROUGH: f32 = 0.34;
const POD_ROUGH: f32 = 0.34;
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
    let head = texture::make_patch(&ctx.paths, &LAMP_HEAD, TEXTURE_SIZE, &tex_dir)?;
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
        "| `{LAMP_ENV_FILE}` | what the liquid metal mirrors: twelve dim lamps behind frosted glass, straight above the dish, in the dark | {n}x{n} | {kb} KB | comfyui:faraday_mandala::LAMP_HEAD (SDXL base 1.0 and refiner 1.0, 1024², dpmpp_2m karras, 4x-UltraSharp, not tiled) seed={seed} prompt=\"{prompt}\", then `lamp_env` (octahedral, z at the viewer in the middle, the lamp head within {LAMP_HALF_DEG}° of the zenith, black outside; white = {LAMP_RANGE} times its mean) | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp upscaler (CC BY-NC-SA 4.0, non-commercial; kept by TJX 2026-12-09, not for resale); MIT (asset-forge) | the environment of the metal's glass. Master `comfyui/{file}` |",
        n = LAMP_ENV_SIZE,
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
            "the dish hardware: turned chrome lip, spun gunmetal groove, black acrylic lamp band, two brushed gunmetal pods with recessed anti-reflection black windows, joined by crowned necks",
            "drawn at full strength round the live metal, under the lit band and the readouts; the cluster shows the azimuth nearest the virtual light",
        ),
        (
            brim_scene(),
            "brim",
            "the brim: a half-round chrome wire at the edge of the still middle",
            "drawn over the metal at the same azimuth as the hardware",
        ),
    ] {
        let [x0, y0, x1, y1] = [scene.frame.x, scene.frame.y, scene.frame.x + scene.frame.w, scene.frame.y + scene.frame.h];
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
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (faraday_mandala::{stem}_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {x0}..{x1}, y {y0}..{y1}, exposure {EXPOSURE} stops, box-filtered to 1:1 by `img::box_down`, highlights rolled off from {knee} to {cap} by `img::cap_highlights`) seed=0; luminance p95 {p95:.3} | MIT (asset-forge) | {used}. Master `hero_{scene_name}/{file}` (16-bit) |",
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

/// The brim at the edge of the still middle: a half-round wire of the lip's chrome.
fn brim_profile() -> Profile {
    let (r0, r1) = BRIM;
    let half = (r1 - r0) * 0.5;
    let mut rows: Vec<Row> = vec![(r0, -2.0, 0, true)];
    rows.extend(roll((r0 + half, 0.2), (half, half), (180.0, 0.0), 14, 0));
    rows.push((r1, -2.0, 0, true));
    profile(rows)
}

/// Height of an edge rolled at `radius`, `d` px in from its outline.
fn rolled(d: f32, radius: f32) -> f32 {
    let u = 1.0 - (d / radius).clamp(0.0, 1.0);
    radius * (1.0 - u * u).max(0.0).sqrt()
}

/// Height of a pod's face `d` px in from its outline: the rolled edge, then the low crown.
fn pod_height(d: f32) -> f32 {
    let t = 1.0 - ((d - POD_ROLL) / (POD_REACH - POD_ROLL)).clamp(0.0, 1.0);
    rolled(d, POD_ROLL) + POD_CROWN * (1.0 - t * t)
}

/// How far a window's edge begins inside its pod's outline.
fn edge_inset() -> f32 {
    (POD[2] - WINDOW[2]) * 0.5 - EDGE_MARGIN
}

/// A smooth mesh through closed `rings` with the same number of points, outermost first, open in
/// the middle.
fn ring_mesh(rings: impl IntoIterator<Item = (Outline, f32)>) -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut last: Option<(u32, u32)> = None;
    for (ring, z) in rings {
        let (first, n) = (m.verts.len() as u32, ring.points.len() as u32);
        m.verts.extend(ring.points.into_iter().map(|[x, y]| [x, y, z]));
        if let Some((a, _)) = last.filter(|&(_, k)| k == n) {
            m.faces
                .extend((0..n).map(|i| vec![a + i, a + (i + 1) % n, first + (i + 1) % n, first + i]));
        }
        last = Some((first, n));
    }
    m.mats = vec![0; m.faces.len()];
    m
}

/// A pod on side `sx`, open under its window: a rolled edge, then a low crown, so the light
/// changes across its frame as on a machined housing.
fn pod_mesh(sx: f32) -> Mesh {
    let [cx, w, h, r] = POD;
    let edge = (0..=10_u8).map(|k| POD_ROLL * (1.0 - (f32::from(k) * 9.0).to_radians().cos()));
    let face = [0.08_f32, 0.18, 0.3, 0.45, 0.6, 0.8].map(|t| POD_ROLL + (POD_REACH - POD_ROLL) * t);
    ring_mesh(edge.chain(face).map(|d| {
        let ring = Outline::rrect(sx * cx, 0.0, w - 2.0 * d, h - 2.0 * d, r - d, POD_SEGS);
        (ring, pod_height(d))
    }))
}

/// The polished edge of the window on side `sx`: up over a small roll, then a slope down to the
/// glass.
fn window_edge_mesh(sx: f32) -> Mesh {
    let [cx, w, h, r] = WINDOW;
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
    ring_mesh(steps.map(|(d, z)| {
        let grow = 2.0 * (m - d);
        let ring = Outline::rrect(sx * cx, 0.0, w + grow, h + grow, r + m - d, POD_SEGS);
        (ring, foot + z)
    }))
}

/// A neck on side `sx`: a bar with rolled long edges and a barrel top, so the light changes across
/// it. Its inner end lies under the joint at the dish, its outer end under the pod.
fn neck_mesh(sx: f32) -> Mesh {
    let (half, flat) = (NECK[2] * 0.5, NECK[2] * 0.5 - NECK_ROLL);
    let edge = (0..=6_u8).map(|k| half - NECK_ROLL * (1.0 - (f32::from(k) * 15.0).to_radians().cos()));
    let mut ys: Vec<f32> = edge
        .chain([0.93, 0.8, 0.62, 0.42, 0.2, 0.0].map(|t| flat * t))
        .collect();
    ys.extend(ys.clone().iter().rev().skip(1).map(|y| -y));
    let height = |y: f32| {
        let t = (y.abs() / flat).min(1.0);
        rolled(half - y.abs(), NECK_ROLL) + NECK_CROWN * (1.0 - t * t) - NECK_SINK
    };
    let ends = [NECK[0] - NECK[1] * 0.5, NECK[0] + NECK[1] * 0.5];
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for y in &ys {
        m.verts.extend(ends.map(|x| [sx * x, *y, height(*y)]));
    }
    m.faces = (0..ys.len() as u32 - 1)
        .map(|k| vec![2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2])
        .collect();
    m.mats = vec![0; m.faces.len()];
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
/// lip's one wide glow; a box overhead lights the crowns of the pods; four dim walls keep the dark
/// side of the lip from going out; and a faint strip over each window lies on its glass. They aim
/// at the dish's upper half, as [`Rig::hero`] does for a round dial.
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
            ("wall_t", -90.0, 0.453),
            ("wall_r", 0.0, 0.453),
            ("wall_b", 90.0, 0.498),
            ("wall_l", 180.0, 0.498),
        ]
        .map(|(name, az, power)| Light::soft(name, az, 30.0, far, s * 1.3, power)),
    );
    Rig {
        lights,
        hdri: 0.27,
        hdri_rot: key,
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
    let gunmetal = |name: &str| grained(mat::brushed(metal::GUNMETAL).set("grain", 0.5), POD_ROUGH, name);
    for (side, sx) in [("l", -1.0_f32), ("r", 1.0)] {
        let at = [0.0, 0.0];
        let part = |name: &str| format!("{name}_{side}");
        s.add(Part::mesh(
            &part("neck"),
            at,
            0.0,
            neck_mesh(sx),
            vec![gunmetal("fm_neck")],
        ));
        s.add(Part::extrude(
            &part("neck_joint"),
            joint_outline(sx),
            2.2,
            0.2,
            0.0,
            mat::matte(JOINT).named("fm_neck_joint"),
        ));
        s.add(Part::mesh(
            &part("pod"),
            at,
            0.0,
            pod_mesh(sx),
            vec![gunmetal("fm_pod")],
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

/// The brim's scene over [`BRIM_FRAME`].
fn brim_scene() -> Scene {
    let mut s = plate_scene("faraday_mandala_brim", BRIM_FRAME);
    s.add(Part::lathe(
        "brim",
        [0.0, 0.0],
        0.0,
        brim_profile(),
        vec![lip_chrome("fm_brim", LIP_INNER_ROUGH)],
    ));
    s
}

/// The octahedral map of what the metal mirrors, in the kit's frame (x right, y down, z at the
/// viewer in the middle): the lamp head `src` straight above the dish, [`LAMP_HALF_DEG`] from its
/// middle to its edge, black outside. `src` is scaled to a mean of 1 inside that edge, its brightest
/// hundredth is held (one hot filament would set the whole scale), its dark parts are lifted to
/// [`LAMP_FLOOR`] (the frosted glass between the lamps is never quite dark), and all of it is
/// softened by [`LAMP_SOFT_DEG`], as that glass does. The map's white stands for [`LAMP_RANGE`].
fn lamp_env(src: &Img) -> Img {
    let (cx, cy) = (src.w as f32 * 0.5, src.h as f32 * 0.5);
    let reach = cx.min(cy);
    let mut inside: Vec<f32> = Vec::new();
    for y in 0..src.h {
        for x in 0..src.w {
            if (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) < reach {
                inside.push(img::srgb_decode(src.get(x, y, 0)));
            }
        }
    }
    inside.sort_by(f32::total_cmp);
    let top = inside.get(inside.len() * 99 / 100).copied().unwrap_or(1.0);
    let sum: f64 = inside.iter().map(|v| f64::from(v.min(top))).sum();
    let mean = (sum / inside.len().max(1) as f64).max(1e-6) as f32;
    // The light from `off` degrees off the zenith towards the screen direction (x, y).
    let light = |off: f32, x: f32, y: f32| {
        if off >= LAMP_HALF_DEG {
            return 0.0;
        }
        let r = off / LAMP_HALF_DEG * reach / x.hypot(y).max(1e-6);
        let v = img::srgb_decode(src.sample(cx + x * r, cy + y * r, 0, false)).min(top) / mean;
        (LAMP_FLOOR + (1.0 - LAMP_FLOOR) * v) * ((LAMP_HALF_DEG - off) / LAMP_EDGE_DEG).min(1.0)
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
    // Nothing lies outside the lamp head, so only the middle of the map is worked out.
    let lit = (LAMP_HALF_DEG.to_radians().tan() * n as f32 * 0.5 + half + 2.0).ceil();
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
        const { assert!(BRIM.1 < BRIM_FRAME[2] && BRIM.1 < BRIM_FRAME[3]) };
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
            // The pod's innermost ring lies under the edge, outside the glass.
            let half_h = pod.verts[pod.verts.len() - ring..]
                .iter()
                .map(|v| v[1].abs())
                .fold(0.0, f32::max);
            assert!(
                half_h > WINDOW[2] * 0.5 && half_h < WINDOW[2] * 0.5 + EDGE_MARGIN,
                "{half_h}"
            );
            // The edge rises over the pod's face and falls to under it, so it has a light and a dark side.
            let face = pod_height(edge_inset());
            let (lo, hi) = heights(&edge);
            assert!(hi > face + 1.0 && lo < face - EDGE_DEPTH, "{lo}..{hi} round {face}");
        }
        // The crown keeps rising up to the window, and the edge starts from nothing.
        assert!(pod_height(0.0).abs() < 1e-3 && pod_height(10.0) > pod_height(POD_ROLL));
        assert!(pod_height(edge_inset()) > pod_height(10.0));
        // The necks pass under the pods.
        assert!(heights(&neck_mesh(1.0)).1 < POD_ROLL + POD_CROWN);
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
        // The brim is a plate of its own under the same lights.
        let b = brim_scene();
        assert_eq!((b.parts.len(), b.rigs().len()), (1, SWING.len()));
        assert_eq!(b.rig, s.rig);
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
        let c = LAMP_ENV_SIZE / 2;
        let at = |dx: i32, dy: i32| {
            let p = |d: i32| (c as i32 + d).max(0) as usize;
            img::srgb_decode(env.get(p(dx), p(dy), 0)) * LAMP_RANGE
        };
        // Off the lamp head, out to the horizon and behind, there is nothing.
        let edge = ((LAMP_HALF_DEG + 3.0 * LAMP_SOFT_DEG).to_radians().tan() * c as f32) as i32 + 2;
        for (dx, dy) in [(edge, 0), (-edge, 0), (0, edge), (0, -edge), (c as i32 - 1, 0)] {
            assert!(at(dx, dy) < 1e-3, "light at {dx}, {dy}");
        }
        // Right is right, up is up, and the dark side keeps the floor.
        let half = edge / 2;
        assert!(
            at(half, 0) > 2.0 * at(-half, 0),
            "right of the picture is right in the map"
        );
        assert!(
            at(half / 2 + 2, -(half / 2) - 2) > at(half / 2 + 2, half / 2 + 2),
            "up is up"
        );
        assert!((at(-half, 0) - LAMP_FLOOR).abs() < 0.05, "{}", at(-half, 0));
    }

    #[test]
    fn the_lamp_heads_words_ask_for_a_centred_ring_in_the_dark() {
        let p = LAMP_HEAD.prompt.to_ascii_lowercase();
        assert!(p.contains("centred") && p.contains("twelve") && p.contains("black room"));
        assert!(LAMP_HEAD.negative.contains("off-centre") && LAMP_HEAD.negative.contains("colour"));
        assert!(texture::COOKBOOK
            .iter()
            .all(|r| r.seed != LAMP_HEAD.seed && r.name != LAMP_HEAD.name));
    }
}
