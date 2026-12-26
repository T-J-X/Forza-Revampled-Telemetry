//! LfaV10Nurburgring's bespoke assets (`assets/clusters/lfa_v10_nurburgring/`, ledger
//! `assets/clusters/lfa_v10_nurburgring/ASSETS.md`): the hardware of the Lexus LFA's meter, after
//! board v4 (`D:\FH6\dashes\lfa_v10_nurburgring\boards\v4\`).
//!
//! The real meter is a TFT behind a motor-driven metal ring. The ring's section, light pipes and
//! lugs are measured on the press photo `ref_13` (`RESEARCH.md` section 11.1): a thin glossy lip,
//! six steps up from the glass, a satin inner bevel and a beaded outer bevel that meet at a crest,
//! and 12 round-ended light pipes in raised metal lugs.
//!
//! Order (ComfyUI first, Blender last):
//! - **Paper grain (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of a matte white
//!   printed dial face, made neutral (luminance only, a fixed mean and a small spread). The
//!   cluster's white SPORT face is one constant level (Lead · Design's terms: ≤ 0.75, no rpm
//!   lift). The grain modulates that level by a few percent at a 1024 px tile, so the face reads
//!   as a printed surface and not as a flat fill. Its runtime copy is the neutral grain
//!   box-filtered to 1024 px.
//! - **Ring (Blender, Cycles):** [`ring_profile`] revolved, with [`lugs`], [`gaskets`] and
//!   [`pipes`] as meshes. It is rendered orthographic at 2 px per 4K px, three times:
//!   - the metal at the rest key and the two swing keys, its highlights bent under the cap
//!     ([`knee`]) and box-filtered to 1:1;
//!   - the light of the 12 pipes alone (all lit, white). The cluster adds it pipe by pipe in the
//!     colour of the rev stage;
//!   - the light a white face throws on the ring, without the face. The cluster adds it in the
//!     colours the face has at that moment, so the barrel mirrors the red bath as the real one does.
//! - **The red bath and the limiter arc** have no asset: they are light on the display, drawn by
//!   the kit.
//!
//! `cargo run --release -p asset-forge -- --masters lfa_v10_nurburgring build --set lfa_v10_nurburgring`
//! (hold the local GPU lock). The SDXL texture is cached by its fingerprint and each Blender scene
//! by its own, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Profile, ProfilePoint};
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/lfa_v10_nurburgring";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "lfa_v10_nurburgring";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of the metal, and of the two passes that hold only light.
const RING_SAMPLES: u32 = 256;
const LIGHT_SAMPLES: u32 = 128;

/// The glass edge: the ring's inner radius (px from the dial's centre, board v4 `RI`).
pub const GLASS_R: f32 = 227.0;
/// Where the two bevels meet.
pub const CREST_R: f32 = 250.0;
/// The metal's outer radius (board v4 `RO`).
pub const RIM_R: f32 = 270.0;
/// The lugs' outer end: they stand proud of the rim.
pub const LUG_R: f32 = 274.0;
/// The six steps between the lip and the inner bevel.
const STEP_R0: f32 = 229.6;
const STEP_R1: f32 = 241.0;
const STEPS: usize = 6;
/// A step's rise, the round of its edge and the dark line behind it (px).
const STEP_RISE: f32 = 2.45;
const STEP_EDGE: f32 = 0.12;
const STEP_GROOVE: f32 = 0.40;
/// The bevels' tilts from the dial plane (degrees). The camera looks straight down, so a face
/// tilted `t` mirrors what stands at elevation `90 - 2t`: 28° for the inner bevel, 22° for the
/// outer one. The window of [`window_rig`] stands between the two.
const TILT_IN: f32 = 31.0;
const TILT_OUT: f32 = 34.0;
/// The crest's round (px) and the height of the round's centre.
const CREST_ROUND: f32 = 0.5;
const CREST_Z: f32 = 21.6;
/// Every wall ends below the display, so no light leaks under the ring.
const FOOT_Z: f32 = -2.0;

/// Number of light pipes: the first at 12 o'clock, then every 30° clockwise.
pub const PIPES: usize = 12;
/// A pipe's inner and outer ends (px from the centre) and its half width.
pub const PIPE_R0: f32 = 245.6;
/// See [`PIPE_R0`].
pub const PIPE_R1: f32 = 264.0;
/// See [`PIPE_R0`].
pub const PIPE_HALF: f32 = 2.25;
/// The half width of the dark gasket round a pipe.
const GASKET_HALF: f32 = 2.95;
/// A lug's inner end and half width.
const LUG_R0: f32 = 248.8;
const LUG_HALF: f32 = 6.1;
/// The round of a lug's outer corners.
const LUG_CORNER: f32 = 3.4;
/// Empty margin round the ring in its sprite (px): [`SPRITE`] is the runtime file's side.
const SPRITE: f32 = 560.0;

/// Material slots of the ring's parts.
const LIP: u8 = 0;
const TREAD: u8 = 1;
const GAP: u8 = 2;
const BEVEL_IN: u8 = 3;
const BEVEL_OUT: u8 = 4;
const EDGE: u8 = 5;
const WALL: u8 = 6;
const FACET: u8 = 7;
const LUG_TOP: u8 = 8;
const GASKET: u8 = 9;
const PIPE: u8 = 10;

/// The highlights' knee and cap (relative luminance): below the knee the metal is as rendered,
/// above it the light bends towards the cap and never passes it. These are the levels board v4 asks
/// Lead · Design for, as an exception for a recreation.
const KNEE: f32 = 0.45;
const CAP: f32 = 0.75;

/// The paper grain (ComfyUI).
const PAPER_GRAIN: Recipe = Recipe {
    name: "lfa_v10_nurburgring_paper_grain",
    prompt: "extreme macro photograph of a matte white printed instrument dial face, very fine uniform \
             satin paper micro grain with faint soft fibres, a completely flat evenly lit surface \
             filling the frame, top-down, seamless texture",
    negative: "glossy, reflections, scratches, dust, stains, numbers, letters, ticks, gradient, \
               colour cast, pattern, weave, wood",
    seed: 61_090_216,
};
/// Size of the SDXL master (px).
const GRAIN_SIZE: usize = 4096;
/// Size of the runtime tile (px): the master box-filtered by 4.
const GRAIN_RUNTIME: usize = 1024;
/// One standard deviation of the neutral grain round its mid-grey mean (sRGB-encoded units): the
/// cluster maps it to a few percent of the face's level, so it reads as paper and never as a
/// pattern or a flicker under the orbit.
const GRAIN_SPREAD: f32 = 0.04;
/// The window (radius, texture px) over which the grain's mean and spread are evened out.
const GRAIN_WINDOW: usize = 48;
/// Version of the grain normalisation, part of the neutral grain's file name.
const GRAIN_NORMALISE: &[u8] = b"lfa_v10_nurburgring neutral paper grain v1";

/// Builds the paper grain and the ring's plates, writes the runtime files and the cluster's
/// ledger, and writes the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("lfa_v10_nurburgring")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the paper grain, made neutral, and its runtime tile.
    let sdxl = texture::make_texture(&ctx.paths, &PAPER_GRAIN, GRAIN_SIZE, &scratch.join("textures"))?;
    let grain = neutral_grain(&sdxl, &scratch.join("textures"))?;
    masters.push((sdxl.clone(), "paper grain (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        grain.clone(),
        "paper grain made neutral (luminance only, mid-grey mean, fixed spread)".into(),
    ));
    let tile = img::box_down(&img::load(&grain)?, GRAIN_SIZE / GRAIN_RUNTIME);
    let tile_name = "paper_grain.png";
    let tile_bytes = img::save_png(&tile, &out_dir.join(tile_name), false, true)?;
    rows.push(format!(
        "| `{tile_name}` | seamless neutral paper grain (luminance only, mean mid grey, spread {GRAIN_SPREAD}) | {GRAIN_RUNTIME}x{GRAIN_RUNTIME} | {kb} KB | comfyui:lfa_v10_nurburgring::PAPER_GRAIN (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\"; img::neutral_luma window {GRAIN_WINDOW}; box-filtered by 4 | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | modulates the white SPORT face's constant level by a few percent (Face light Real and Dim). Master `{file}` |",
        kb = tile_bytes / 1024,
        seed = PAPER_GRAIN.seed,
        prompt = squash(PAPER_GRAIN.prompt),
        file = file_name(&grain),
    ));

    // 2. Blender: the metal at the rest key and the two swing keys.
    let ring = ring_scene();
    let side = (SPRITE * MASTER_SCALE).round() as u32;
    let out = ring.render(&ctx.paths, &scratch.join("ring"))?;
    for (i, beauty) in out.beauty.iter().enumerate() {
        let name = format!("ring_{i}.png");
        let small = knee(&halve(beauty)?, KNEE, CAP);
        let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
        let az = SWING.get(i).copied().unwrap_or(SWING[0]);
        rows.push(format!(
            "| `{name}` | the ring's metal, lugs and unlit pipes; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (lfa_v10_nurburgring::ring, Cycles {RING_SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1, highlights bent from {KNEE} towards {CAP}) | MIT (asset-forge) | drawn over the display; the cluster cross-fades the keys with the virtual light. Master `ring/{master}` |",
            w = small.w,
            h = small.h,
            kb = bytes / 1024,
            master = file_name(beauty),
        ));
        masters.push((beauty.clone(), format!("ring, key {az}°, {side} px")));
    }

    // 3. Blender: the pipes' light alone, and a white face's light on the ring alone.
    for (scene, name, what, used) in [
        (
            lamp_scene(),
            "ring_lamps.png",
            "the light of the 12 pipes, all lit and white, with their glow on the lugs and bevels",
            "added pipe by pipe in the rev stage's colour",
        ),
        (
            glow_scene(),
            "ring_glow.png",
            "the light a white face throws on the lip, the steps and the bevels, without the face",
            "added in the colours the face shows at that moment",
        ),
    ] {
        let folder = name.trim_end_matches(".png");
        let out = scene.render(&ctx.paths, &scratch.join(folder))?;
        let Some(light) = out.emission else {
            return Err(crate::error::tool_err("blender", format!("{folder}: no emission pass")));
        };
        let mut small = halve(&light)?;
        if name == "ring_glow.png" {
            clear_inside(&mut small, GLASS_R + 0.3);
        }
        let bytes = img::save_png(&small, &out_dir.join(name), false, true)?;
        rows.push(format!(
            "| `{name}` | {what} (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (lfa_v10_nurburgring::{folder}, emission pass, Cycles {LIGHT_SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1) | MIT (asset-forge) | {used}. Master `{folder}/{master}` |",
            w = small.w,
            h = small.h,
            kb = bytes / 1024,
            master = file_name(&light),
        ));
        masters.push((light, format!("{what}, {side} px")));
    }

    // 4. Previews beside the masters (the masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // 5. The cluster's own ledger.
    let mut md = String::from(
        "# LfaV10Nurburgring assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters lfa_v10_nurburgring build --set lfa_v10_nurburgring` (recipe `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs`, hero library `tools/asset-forge/src/hero/`). The red bath and the limiter arc are drawn procedurally by the cluster; it draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str(
        "\n## 4K masters (`D:\\FH6\\dashes\\lfa_v10_nurburgring\\masters\\`)\n\n| Master | What it is |\n|---|---|\n",
    );
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The metal, with the pipes unlit, at the rest key and the two swing keys.
fn ring_scene() -> Scene {
    let mut s = scene("lfa_v10_nurburgring_ring", RING_SAMPLES);
    s.passes.swing = true;
    // The scene turns every light by the difference to the first light's azimuth, and the first
    // light here is the window, which stands 15° before the key.
    s.swing = SWING[1..].iter().map(|az| az - WINDOW_LEAD).collect();
    s.rig = window_rig(SWING[0]);
    s.parts = ring_parts(pipe_off());
    s
}

/// The 12 pipes lit and white; only what they emit and throw on the metal is kept.
fn lamp_scene() -> Scene {
    let mut s = scene("lfa_v10_nurburgring_lamps", LIGHT_SAMPLES);
    s.passes.emission = true;
    s.parts = ring_parts(mat::emissive([1.0, 1.0, 1.0], 2.0).named("lfa_pipe_on"));
    s
}

/// A white face under the ring; only its light is kept. The face itself is cut out afterwards.
fn glow_scene() -> Scene {
    let mut s = scene("lfa_v10_nurburgring_glow", LIGHT_SAMPLES);
    s.passes.emission = true;
    s.parts = ring_parts(pipe_off());
    // The SPORT annulus: from the black disc's edge to the glass edge.
    let face = Profile::new().sharp(FACE_IN, 0.0, 0).sharp(GLASS_R, 0.0, 0);
    s.add(Part::lathe(
        "face",
        [0.0, 0.0],
        0.0,
        face,
        vec![mat::emissive([1.0, 1.0, 1.0], 1.0).named("lfa_face")],
    ));
    s
}

/// The inner radius of the white annulus on the display (px).
const FACE_IN: f32 = 152.0;

/// A scene of this set: the sprite's square frame, no passes but the beauty plate.
fn scene(name: &str, samples: u32) -> Scene {
    let mut s = Scene::new(name, Frame::square(0.0, 0.0, SPRITE).scaled(MASTER_SCALE));
    s.samples = samples;
    s.passes = Passes::BEAUTY;
    s
}

/// How far the window stands before the key (degrees).
const WINDOW_LEAD: f32 = 15.0;

/// The light of the press photo: one hard-edged window low at the left. It lights the outer bevel
/// on its own side and the inner bevel on the opposite side; everything else stays near black.
/// A faint ceiling shows in the steps and the lugs' tops, a thin cool strip answers the window
/// from the other side, and three dim fills keep the rest of the bevels off black.
fn window_rig(key: f32) -> Rig {
    let s = SPRITE;
    let window = Light {
        name: "window",
        az: key - WINDOW_LEAD,
        el: 24.0,
        dist: s * 2.2,
        size: [s * 2.4, s],
        power: 1.5,
        color: [1.0, 0.985, 0.96],
        strip: false,
        fixed: false,
    };
    let fill = |name, az: f32| Light::soft(name, az + key - SWING[0], 24.0, s * 2.2, s * 1.3, 0.07);
    Rig {
        lights: vec![
            window,
            Light::soft("ceiling", key, 84.0, s * 2.0, s * 1.1, 0.15).tint([0.96, 0.98, 1.0]),
            Light::strip("strip", key + 168.0, 22.0, s * 2.2, s * 1.1, s * 0.12, 0.12).tint([0.84, 0.92, 1.0]),
            fill("fill0", -60.0),
            fill("fill1", 30.0),
            fill("fill2", 120.0),
        ],
        hdri: 0.04,
        hdri_rot: key,
        env: None,
        target: [0.0, 0.0, 0.0],
        // The metals keep their real colours; the exposure brings them down to the dash's levels.
        exposure: -3.0,
    }
}

/// The ring's four parts with `pipe` as the pipes' material.
fn ring_parts(pipe: Mat) -> Vec<Part> {
    let mats = ring_mats(pipe);
    vec![
        Part::lathe("ring", [0.0, 0.0], 0.0, ring_profile(), mats.clone()),
        Part::mesh("lugs", [0.0, 0.0], 0.0, lugs(), mats.clone()),
        Part::mesh("gaskets", [0.0, 0.0], 0.0, gaskets(), mats.clone()),
        Part::mesh("pipes", [0.0, 0.0], 0.0, pipes(), mats),
    ]
}

/// A pipe with no light in it: clear plastic over a dark bore.
fn pipe_off() -> Mat {
    mat::matte([0.055, 0.055, 0.06])
        .rough(0.30)
        .set("coat", 1.0)
        .set("coat_rough", 0.10)
        .named("lfa_pipe_off")
}

/// The ring's materials, by slot. Neighbours never share a finish: turned steps, a finer turned
/// inner bevel, a beaded outer bevel, polished edges and dark gaps.
fn ring_mats(pipe: Mat) -> Vec<Mat> {
    let bead = |name: &str, rough: f32| {
        Mat::new("metal", name)
            .color([0.66, 0.642, 0.612])
            .rough(rough)
            .set("finish", "bead")
            .set("grain", 0.42)
    };
    vec![
        mat::polished([0.80, 0.79, 0.77]).rough(0.15).named("lfa_lip"),
        mat::spun([0.62, 0.60, 0.575])
            .rough(0.32)
            .set("aniso", 0.85)
            .named("lfa_step"),
        mat::matte([0.012, 0.012, 0.014]).named("lfa_gap"),
        mat::spun([0.72, 0.705, 0.68])
            .rough(0.19)
            .set("aniso", 0.4)
            .named("lfa_bevel_in"),
        bead("lfa_bevel_out", 0.19),
        mat::polished([0.78, 0.765, 0.74]).rough(0.15).named("lfa_edge"),
        mat::matte([0.012, 0.012, 0.014]).named("lfa_wall"),
        mat::polished([0.70, 0.685, 0.66]).rough(0.20).named("lfa_facet"),
        bead("lfa_lug_top", 0.22),
        mat::matte([0.006, 0.006, 0.007])
            .rough(0.6)
            .set("spec", 0.2)
            .named("lfa_gasket"),
        pipe,
    ]
}

/// The clockwise angle (degrees from 12 o'clock) of pipe `k`.
#[must_use]
pub fn pipe_angle(k: usize) -> f32 {
    (k % PIPES) as f32 * 360.0 / PIPES as f32
}

/// The highest point of the metal (px above the display).
#[must_use]
pub fn crest_z() -> f32 {
    CREST_Z + CREST_ROUND
}

/// Appends an arc round `(cr, cz)` from `a0` to `a1` degrees (0 = outward, 90 = up) in `n` steps.
fn arc(p: &mut Profile, (cr, cz): (f32, f32), radius: f32, a0: f32, a1: f32, n: usize, mat: u8) {
    for i in 0..=n {
        let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
        push_point(p, cr + radius * a.cos(), cz + radius * a.sin(), mat, false);
    }
}

/// Appends a point; one that repeats the last point only takes over its band's material.
fn push_point(p: &mut Profile, r: f32, z: f32, mat: u8, sharp: bool) {
    if let Some(q) = p.points.last_mut() {
        if (q.r - r).abs() < 1e-3 && (q.z - z).abs() < 1e-3 {
            q.mat = mat;
            q.sharp |= sharp;
            return;
        }
    }
    p.points.push(ProfilePoint { r, z, mat, sharp });
}

/// The ring's section, from the glass outwards: the lip, six steps, the inner bevel, the crest,
/// the outer bevel and the rim. Every edge that can catch the window is a small round.
#[must_use]
pub fn ring_profile() -> Profile {
    let mut p = Profile::new();
    // The lip: 2.1 px wide with a full round on both edges.
    push_point(&mut p, GLASS_R, FOOT_Z, WALL, true);
    arc(&mut p, (GLASS_R + 0.7, 2.4), 0.7, 180.0, 90.0, 4, LIP);
    arc(&mut p, (GLASS_R + 1.4, 2.4), 0.7, 90.0, 0.0, 4, LIP);
    push_point(&mut p, GLASS_R + 2.1, 1.6, GAP, true);
    // The steps: each rises, turns over a small polished edge and ends in a dark line.
    let pitch = (STEP_R1 - STEP_R0) / STEPS as f32;
    let z0 = 2.2;
    for i in 0..STEPS {
        let r = STEP_R0 + i as f32 * pitch;
        let foot = z0 + i as f32 * STEP_RISE;
        let top = foot + STEP_RISE;
        push_point(&mut p, r, foot - 0.6, GAP, true);
        push_point(&mut p, r, top - STEP_EDGE, EDGE, true);
        arc(
            &mut p,
            (r + STEP_EDGE, top - STEP_EDGE),
            STEP_EDGE,
            180.0,
            90.0,
            2,
            EDGE,
        );
        push_point(&mut p, r + STEP_EDGE + 0.01, top, TREAD, true);
        push_point(&mut p, r + pitch - STEP_GROOVE, top, GAP, true);
        push_point(&mut p, r + pitch - STEP_GROOVE + 0.02, top - 0.6, GAP, true);
    }
    // The two bevels run into the crest's round at a tangent.
    let up = |tilt: f32| (90.0 + tilt).to_radians();
    let inner = (
        CREST_R + CREST_ROUND * up(TILT_IN).cos(),
        CREST_Z + CREST_ROUND * up(TILT_IN).sin(),
    );
    let outer = (
        CREST_R + CREST_ROUND * up(-TILT_OUT).cos(),
        CREST_Z + CREST_ROUND * up(-TILT_OUT).sin(),
    );
    let r_in = STEP_R1 + 0.55;
    let z_in = inner.1 - (inner.0 - r_in) * TILT_IN.to_radians().tan();
    let q = 0.3;
    push_point(&mut p, STEP_R1, z0 + STEPS as f32 * STEP_RISE - 0.6, GAP, true);
    let c = (r_in - q * up(TILT_IN).cos(), z_in - q * up(TILT_IN).sin());
    arc(&mut p, c, q, 180.0, 90.0 + TILT_IN, 3, EDGE);
    push_point(&mut p, r_in, z_in, BEVEL_IN, true);
    push_point(&mut p, inner.0, inner.1, EDGE, true);
    arc(
        &mut p,
        (CREST_R, CREST_Z),
        CREST_ROUND,
        90.0 + TILT_IN,
        90.0 - TILT_OUT,
        6,
        EDGE,
    );
    push_point(&mut p, outer.0, outer.1, BEVEL_OUT, true);
    let r_out = RIM_R - 0.4;
    let z_out = outer.1 - (r_out - outer.0) * TILT_OUT.to_radians().tan();
    let q = 0.75;
    push_point(&mut p, r_out, z_out, EDGE, true);
    let c = (r_out - q * up(-TILT_OUT).cos(), z_out - q * up(-TILT_OUT).sin());
    arc(&mut p, c, q, 90.0 - TILT_OUT, 0.0, 4, EDGE);
    let rim = c.0 + q;
    push_point(&mut p, rim, c.1 - 0.01, WALL, true);
    push_point(&mut p, rim, FOOT_Z, WALL, true);
    p
}

/// The point `along` px out from the centre on pipe `k`'s axis and `side` px clockwise of it
/// (screen px, y down).
fn at(k: usize, along: f32, side: f32) -> [f32; 2] {
    let (s, c) = pipe_angle(k).to_radians().sin_cos();
    [along * s + side * c, -along * c + side * s]
}

/// Stacks one outline per level at each of the 12 positions and closes it with a cap.
/// `levels` holds `(inset, z, material of the band that starts here)`, `cap` the cap's material;
/// `outline` gives the points `(along, side)` for an inset. An open outline (a lug, whose inner
/// end runs into the crest) gets no face between its last and first point.
fn stack(
    levels: &[(f32, f32, u8)],
    cap: u8,
    closed: bool,
    smooth: bool,
    outline: impl Fn(f32) -> Vec<[f32; 2]>,
) -> Mesh {
    let mut m = Mesh {
        smooth,
        ..Mesh::default()
    };
    for k in 0..PIPES {
        let base = m.verts.len() as u32;
        let mut n = 0u32;
        for &(inset, z, _) in levels {
            let pts = outline(inset);
            n = pts.len() as u32;
            for [along, side] in pts {
                let [x, y] = at(k, along, side);
                m.verts.push([x, y, z]);
            }
        }
        let edges = if closed { n } else { n.saturating_sub(1) };
        for (j, &(_, _, mat)) in levels.iter().enumerate().take(levels.len().saturating_sub(1)) {
            let (a, b) = (base + j as u32 * n, base + (j as u32 + 1) * n);
            for i in 0..edges {
                let i2 = (i + 1) % n;
                m.faces.push(vec![a + i, a + i2, b + i2, b + i]);
                m.mats.push(mat);
            }
        }
        let top = base + (levels.len() as u32).saturating_sub(1) * n;
        m.faces.push((top..top + n).collect());
        m.mats.push(cap);
    }
    m
}

/// The 12 lugs: a block across the crest with a rounded outer end, a polished 40° facet all round
/// and a beaded top.
#[must_use]
pub fn lugs() -> Mesh {
    let top = crest_z() + 0.45;
    let levels = [
        (0.0, FOOT_Z, WALL),
        (0.0, top - 4.2, EDGE),
        (0.12, top - 3.9, EDGE),
        (0.42, top - 3.55, FACET),
        (3.05, top - 0.95, EDGE),
        (3.25, top - 0.78, EDGE),
        (3.5, top - 0.72, LUG_TOP),
    ];
    stack(&levels, LUG_TOP, false, false, |d| {
        const N: usize = 8;
        let r = (LUG_CORNER - d).max(0.05);
        let (along, side) = (LUG_R - d - r, LUG_HALF - d - r);
        let mut pts = vec![[LUG_R0, -(LUG_HALF - d)]];
        for (from, sign) in [(-90.0_f32, -1.0_f32), (0.0, 1.0)] {
            for i in 0..=N {
                let a = (from + 90.0 * i as f32 / N as f32).to_radians();
                pts.push([along + r * a.cos(), sign * side + r * a.sin()]);
            }
        }
        pts.push([LUG_R0, LUG_HALF - d]);
        pts
    })
}

/// A round-ended slot shape along the axis, from `r0` to `r1`, `half` px to each side.
fn capsule(r0: f32, r1: f32, half: f32) -> impl Fn(f32) -> Vec<[f32; 2]> {
    move |d| {
        const N: usize = 10;
        let r = half - d;
        let mut pts = Vec::with_capacity(2 * (N + 1));
        for (centre, from) in [(r1 - half, -90.0_f32), (r0 + half, 90.0)] {
            for i in 0..=N {
                let a = (from + 180.0 * i as f32 / N as f32).to_radians();
                pts.push([centre + r * a.cos(), r * a.sin()]);
            }
        }
        pts
    }
}

/// The dark seal round each pipe, a hair above the crest.
#[must_use]
pub fn gaskets() -> Mesh {
    let z = crest_z();
    let levels = [(0.0, z - 1.0, GASKET), (0.0, z + 0.5, GASKET), (0.1, z + 0.52, GASKET)];
    stack(
        &levels,
        GASKET,
        true,
        false,
        capsule(PIPE_R0 - 0.7, PIPE_R1 + 0.7, GASKET_HALF),
    )
}

/// The 12 light pipes: round-ended, with a domed top.
#[must_use]
pub fn pipes() -> Mesh {
    let z = crest_z();
    let levels = [
        (0.0, z + 0.4, PIPE),
        (0.0, z + 0.62, PIPE),
        (0.25, z + 0.95, PIPE),
        (0.7, z + 1.2, PIPE),
        (1.3, z + 1.32, PIPE),
    ];
    stack(&levels, PIPE, true, true, capsule(PIPE_R0, PIPE_R1, PIPE_HALF))
}

/// A master box-filtered to 1 px per 4K px.
fn halve(master: &Path) -> Result<Img> {
    Ok(img::box_down(
        &img::load(master)?,
        MASTER_SCALE.round().max(1.0) as usize,
    ))
}

/// Bends every pixel brighter than `knee` towards `cap` (relative luminance). One factor on the
/// linear light of the three channels, so the metal keeps its hue. Darker pixels stay as they are.
fn knee(src: &Img, knee: f32, cap: f32) -> Img {
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let px = [src.get(x, y, 0), src.get(x, y, 1), src.get(x, y, 2)];
        let a = if src.c >= 4 { src.get(x, y, 3) } else { 1.0 };
        let l = img::luma(px[0], px[1], px[2]);
        if l <= knee {
            return [px[0], px[1], px[2], a];
        }
        let k = knee_curve(l, knee, cap) / l;
        let [r, g, b] = px.map(|v| img::srgb_encode(img::srgb_decode(v) * k));
        [r, g, b, a]
    })
}

/// The bend itself: the identity up to `knee`, then an exponential approach to `cap` with the same
/// slope at the knee.
fn knee_curve(l: f32, knee: f32, cap: f32) -> f32 {
    if l <= knee {
        return l;
    }
    let room = (cap - knee).max(1e-3);
    knee + room * (1.0 - (-(l - knee) / room).exp())
}

/// Clears everything inside radius `r` px of the sprite's centre: the display draws itself there.
fn clear_inside(m: &mut Img, r: f32) {
    let (cx, cy) = (m.w as f32 * 0.5, m.h as f32 * 0.5);
    for y in 0..m.h {
        for x in 0..m.w {
            if (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) < r {
                for ch in 0..m.c {
                    m.set(x, y, ch, 0.0);
                }
            }
        }
    }
}

/// A neutral copy of the SDXL grain in `dir` ([`img::neutral_luma`]), named by a fingerprint of
/// the source and of these settings.
fn neutral_grain(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[
        &bytes,
        GRAIN_NORMALISE,
        &GRAIN_SPREAD.to_le_bytes(),
        &GRAIN_WINDOW.to_le_bytes(),
    ]);
    let out = dir.join(format!("lfa_v10_nurburgring_paper_grain_neutral_{}.png", &fp[..12]));
    if out.is_file() {
        return Ok(out);
    }
    let flat = img::neutral_luma(&img::load(src)?, GRAIN_WINDOW, GRAIN_SPREAD);
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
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

    /// The profile's height at radius `r`, read on the upper surface.
    fn height(p: &Profile, r: f32) -> f32 {
        let mut z = f32::MIN;
        for w in p.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            if (a.r.min(b.r)..=a.r.max(b.r)).contains(&r) && (b.r - a.r).abs() > 1e-6 {
                z = z.max(a.z + (b.z - a.z) * (r - a.r) / (b.r - a.r));
            }
        }
        z
    }

    #[test]
    fn the_section_steps_up_to_one_crest_and_falls_to_the_rim() {
        let p = ring_profile();
        let (r_min, r_max, z_min, z_max) = p.extents();
        assert!((r_min - GLASS_R).abs() < 1e-3);
        assert!((r_max - RIM_R).abs() < 0.2, "rim at {r_max}");
        assert!((z_min - FOOT_Z).abs() < 1e-3);
        assert!((z_max - crest_z()).abs() < 1e-3);
        // The six treads, each higher than the last.
        let pitch = (STEP_R1 - STEP_R0) / STEPS as f32;
        let treads: Vec<f32> = (0..STEPS)
            .map(|i| height(&p, STEP_R0 + (i as f32 + 0.5) * pitch))
            .collect();
        for w in treads.windows(2) {
            assert!((w[1] - w[0] - STEP_RISE).abs() < 1e-2, "{treads:?}");
        }
        // The bevels rise to the crest and fall from it at their own tilts.
        let slope = |a: f32, b: f32| ((height(&p, b) - height(&p, a)) / (b - a)).atan().to_degrees();
        assert!((slope(244.0, 248.0) - TILT_IN).abs() < 0.1);
        assert!((slope(253.0, 265.0) + TILT_OUT).abs() < 0.1);
        assert!(
            height(&p, STEP_R1 + 1.0) > treads[STEPS - 1],
            "the bevel starts above the steps"
        );
    }

    #[test]
    fn no_point_of_the_section_is_repeated() {
        for w in ring_profile().points.windows(2) {
            assert!(
                (w[0].r - w[1].r).abs() > 1e-4 || (w[0].z - w[1].z).abs() > 1e-4,
                "{w:?}"
            );
        }
    }

    /// The vertices of position `k` of a stacked mesh.
    fn copy(m: &Mesh, k: usize) -> &[[f32; 3]] {
        let n = m.verts.len() / PIPES;
        &m.verts[k * n..(k + 1) * n]
    }

    #[test]
    fn pipe_zero_is_at_twelve_and_the_pipes_run_clockwise() {
        let m = pipes();
        let centre = |k: usize| {
            let v = copy(&m, k);
            let n = v.len() as f32;
            [
                v.iter().map(|p| p[0]).sum::<f32>() / n,
                v.iter().map(|p| p[1]).sum::<f32>() / n,
            ]
        };
        let mid = 0.5 * (PIPE_R0 + PIPE_R1);
        let [x, y] = centre(0);
        assert!(x.abs() < 1e-2 && (y + mid).abs() < 0.1, "pipe 0 at {x}, {y}");
        let [x, y] = centre(3);
        assert!(
            (x - mid).abs() < 0.1 && y.abs() < 1e-2,
            "pipe 3 (three o'clock) at {x}, {y}"
        );
        let [x, y] = centre(6);
        assert!(
            x.abs() < 1e-2 && (y - mid).abs() < 0.1,
            "pipe 6 (six o'clock) at {x}, {y}"
        );
    }

    #[test]
    fn a_pipe_starts_on_the_inner_bevel_crosses_the_crest_and_sits_in_its_lug() {
        const { assert!(PIPE_R0 > STEP_R1 && PIPE_R0 < CREST_R && PIPE_R1 > CREST_R && PIPE_R1 < RIM_R) };
        const { assert!(PIPE_HALF < GASKET_HALF && GASKET_HALF < LUG_HALF) };
        let top = |m: &Mesh| m.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        let (lug, seal, pipe) = (top(&lugs()), top(&gaskets()), top(&pipes()));
        assert!(
            pipe > seal && seal > lug && lug < crest_z(),
            "pipe {pipe}, seal {seal}, lug {lug}"
        );
        let reach = lugs().verts.iter().map(|v| v[0].hypot(v[1])).fold(0.0, f32::max);
        assert!((reach - LUG_R).abs() < 0.2, "the lugs reach {reach}");
        assert!(reach < SPRITE * 0.5, "the lugs fit the sprite");
    }

    #[test]
    fn every_mesh_face_is_simple_and_has_its_material() {
        for m in [lugs(), gaskets(), pipes()] {
            assert_eq!(m.faces.len(), m.mats.len());
            assert!(m.mats.iter().all(|&s| usize::from(s) < ring_mats(pipe_off()).len()));
            for f in &m.faces {
                assert!(f.len() >= 4);
                assert!(f.iter().all(|&i| (i as usize) < m.verts.len()));
                let mut seen = f.clone();
                seen.sort_unstable();
                seen.dedup();
                assert_eq!(seen.len(), f.len(), "a face uses a vertex twice");
            }
        }
    }

    #[test]
    fn the_swing_turns_the_whole_rig_by_25_degrees_each_way() {
        let s = ring_scene();
        let rigs = s.rigs();
        assert_eq!(rigs.len(), 3);
        for (r, az) in rigs.iter().zip(SWING) {
            assert!((r.lights[0].az - (az - WINDOW_LEAD)).abs() < 1e-3);
            assert!((r.lights[1].az - az).abs() < 1e-3, "the ceiling turns with the window");
        }
        let (w, h) = s.frame.resolution();
        assert_eq!((w, h), (1120, 1120), "a 560 px sprite at 2 px per 4K px");
    }

    #[test]
    fn the_window_stands_where_both_bevels_mirror_it() {
        let el = window_rig(SWING[0]).lights[0].el;
        // A softbox `s` high at 2.2 `s` covers about 13° to each side of its middle.
        for tilt in [TILT_IN, TILT_OUT] {
            assert!(
                (90.0 - 2.0 * tilt - el).abs() < 10.0,
                "tilt {tilt} misses the window at {el}"
            );
        }
    }

    #[test]
    fn the_knee_keeps_dark_metal_and_never_passes_the_cap() {
        for l in [0.0, 0.1, 0.3, KNEE] {
            assert!((knee_curve(l, KNEE, CAP) - l).abs() < 1e-6);
        }
        let mut last = KNEE;
        for i in 1..=100 {
            let v = knee_curve(KNEE + i as f32 * 0.05, KNEE, CAP);
            assert!(v >= last && v <= CAP, "{v}");
            last = v;
        }
        let bright = Img::from_fn(2, 1, 4, |x, _| {
            if x == 0 {
                [1.0, 0.92, 0.84, 1.0]
            } else {
                [0.2, 0.2, 0.2, 0.5]
            }
        });
        let out = knee(&bright, KNEE, CAP);
        assert!(img::luma(out.get(0, 0, 0), out.get(0, 0, 1), out.get(0, 0, 2)) <= CAP + 1e-4);
        let light = |m: &Img, ch: usize| img::srgb_decode(m.get(0, 0, ch));
        for ch in 0..2 {
            let ratio = |m: &Img| light(m, ch) / light(m, 2);
            assert!((ratio(&out) - ratio(&bright)).abs() < 1e-3, "the hue holds");
        }
        assert!((out.get(1, 0, 0) - 0.2).abs() < 1e-6 && (out.get(1, 0, 3) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_glow_plate_is_empty_over_the_display() {
        let mut m = Img::from_fn(560, 560, 4, |_, _| [1.0; 4]);
        clear_inside(&mut m, GLASS_R + 0.3);
        assert!(m.get(280, 280, 3) == 0.0 && m.get(280, 280 - 226, 3) == 0.0);
        assert!(m.get(280, 280 - 229, 3) == 1.0);
    }

    #[test]
    fn the_paper_grain_runtime_tile_is_a_whole_fraction_of_the_master() {
        assert_eq!(GRAIN_SIZE % GRAIN_RUNTIME, 0);
        const { assert!(GRAIN_SPREAD > 0.0 && GRAIN_SPREAD < 0.08) };
    }
}
