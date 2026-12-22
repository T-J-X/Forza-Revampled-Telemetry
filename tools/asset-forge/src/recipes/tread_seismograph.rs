//! TreadSeismograph's bespoke assets (`assets/clusters/tread_seismograph/`), set
//! `tread_seismograph`.
//!
//! Step 1 of the dash's asset order (ComfyUI first, Blender last): the smoked-paper soot ground
//! of the four wheel records and the rpm strip (board R2, `D:\FH6\dashes\tread_seismograph\boards\R2\`;
//! `RESEARCH.md` §8 LIBRARY GAP 1 and §1 B1, B7: Wiechert's record is written on an endless sheet
//! of smoked paper, fixed in shellac). SDXL makes the organic part only: the carbon-black deposit,
//! its fine grain and faint smoke-density swirls, flat-lit. The dash takes the luminance, scales
//! its modulation to at most 3% (DESIGN_BAR §4) and lays it on each strip in world units, so the
//! grain scrolls with the record. Nothing here draws a trace, a line or a figure.
//!
//! The candidates are masters only (no runtime file yet): they go to the dash's masters folder
//! (`D:\FH6\dashes\tread_seismograph\masters\comfyui\` when the FH6 drive is connected) with a
//! 1024 px preview each, for the 1:1 vet and Tools · Asset check before one is picked.
//!
//! Step 2, Blender: the recorder's steel hardware as one ortho sprite atlas (board R2, Lead ·
//! Design's stage-4 checks of 2026-12-16): the four drums with turned ends and a polished knee,
//! the two bridge beams (one drawn bar, scaled per row by the dash), the pen carriage, the pen
//! arm with its ink nib, the rpm stylus head, its PMMA tip and the limiter end-stop with its lens.
//! The parts are modelled at twice their on-screen size in the cockpit view and rendered at
//! [`SPRITE_SCALE`], so each master is four times its on-screen size; the runtime files are box
//! filtered down by [`RUNTIME_DOWN`]. Each sprite has a rest key and the two G-swing keys. Lenses
//! and the tip are clear and unlit: the dash adds the stage colour, the glow and the strobe.
//!
//! `cargo run --release -p asset-forge -- --masters tread_seismograph build --set
//! tread_seismograph` (hold the local GPU lock; `--only soot` or `--only sprites` runs one step).
//! Each texture is cached by its fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The dash's runtime asset folder (repo-relative).
const DIR: &str = "assets/clusters/tread_seismograph";

/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "tread_seismograph";

/// Size of each candidate master (px).
const SOOT_SIZE: usize = 4096;

/// Shared positive prompt: the material only, flat-lit, from straight above.
const SOOT_PROMPT: &str = "macro photograph of a uniform matte coating of lamp black carbon soot \
    on smooth paper, fine powdery velvety micro grain evenly spread over the whole surface, like \
    black velvet or matte charcoal pigment, uniform even tone, very low contrast, near black, flat \
    top-down orthographic view filling the whole frame, even diffuse light, seamless tileable texture";

/// Shared negative prompt: anything the dash must draw itself, and anything that is not soot.
const SOOT_NEGATIVE: &str = "text, numbers, letters, writing, scratches, lines, traces, graph, \
    grid, ruling, stripes, fibres, paper texture fibres, wrinkles, folds, burn holes, embers, fire, \
    flame, sparks, smoke, clouds, fog, mist, swirls, plumes, billows, large shapes, blotches, \
    gradient, glossy, specular highlight, vignette, colour, brown, sepia, blue, perspective, \
    edges, border, frame, watermark";

/// The candidates: one prompt, two seeds, so the 1:1 vet has a choice. Round 2 (2026-12-16):
/// round 1's prompt asked for "smoke density clouds" and SDXL drew smoke clouds (seeds 630 101 and
/// 630 102 rejected at the 1:1 vet), so the prompt now asks for a uniform powdery coat.
const SOOT: [Recipe; 2] = [
    Recipe {
        name: "tread_seismograph_soot_c",
        prompt: SOOT_PROMPT,
        negative: SOOT_NEGATIVE,
        seed: 630_103,
    },
    Recipe {
        name: "tread_seismograph_soot_d",
        prompt: SOOT_PROMPT,
        negative: SOOT_NEGATIVE,
        seed: 630_104,
    },
];

/// Builds the soot-ground candidates, then the steel sprite atlas.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    build_soot(ctx)?;
    if ctx.only.as_deref().is_none_or(|o| SPRITES_NAME.contains(o)) {
        build_sprites(ctx)?;
    }
    Ok(())
}

/// Builds the soot-ground candidates and copies them, with previews, to the masters folder.
fn build_soot(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.paths.scratch.join(MASTERS_SUB);
    let tex_dir = scratch.join("textures");
    let preview_dir = scratch.join("previews");
    for d in [&tex_dir, &preview_dir] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("comfyui"));
    if let Some(d) = &masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    for r in &SOOT {
        if ctx.only.as_deref().is_some_and(|o| !r.name.contains(o)) {
            continue;
        }
        println!("  texture {} (seed {})", r.name, r.seed);
        let path = texture::make_texture(&ctx.paths, r, SOOT_SIZE, &tex_dir)?;
        let im = img::load(&path)?.to_channels(3);
        println!(
            "    {} {}x{}, tile seam score {:.4}",
            path.display(),
            im.w,
            im.h,
            img::tile_seam_score(&im)
        );
        let preview = write_preview(&im, &path, &preview_dir)?;
        if let Some(d) = &masters {
            for src in [&path, &preview] {
                let dst = d.join(file_name(src));
                std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
        }
    }
    Ok(())
}

/// The sprite step's name (for `--only`).
const SPRITES_NAME: &str = "tread_seismograph_sprites";

/// Output px per local px of the atlas render (the parts are already modelled at twice their
/// on-screen size, so a master is four times it).
const SPRITE_SCALE: f32 = 2.0;

/// Box-filter factor from a master to its runtime file (twice the on-screen size).
const RUNTIME_DOWN: usize = 2;

/// Cycles samples for the atlas.
const SPRITE_SAMPLES: u32 = 384;

/// The atlas frame (local px of the render, not screen positions).
const ATLAS: [f32; 4] = [-720.0, -200.0, 1440.0, 400.0];

/// One sprite of the atlas: its file stem, its cell `(x, y, w, h)` in atlas px, and where the
/// dash anchors it (the cell centre is the anchor for every sprite).
struct Cell {
    name: &'static str,
    rect: [f32; 4],
    what: &'static str,
}

/// The cells. Each holds one part with at least 8 px of clear margin.
const CELLS: [Cell; 7] = [
    Cell {
        name: "beam",
        rect: [-690.0, -180.0, 1380.0, 40.0],
        what: "bridge beam: a drawn steel bar with turned end bosses; the dash scales it per bridge row (front pens, rear pens)",
    },
    Cell {
        name: "drum",
        rect: [-640.0, -96.0, 340.0, 72.0],
        what: "record drum: the smoked paper wrapped round a steel roller with turned ends, a polished chamfer and knee, clamp rings and axle stubs; centre = the paper's contact line",
    },
    Cell {
        name: "pen_carriage",
        rect: [-244.0, -96.0, 88.0, 72.0],
        what: "pen carriage: brushed-steel block on the bridge, blackened cap screws, polished pivot boss",
    },
    Cell {
        name: "stop_block",
        rect: [-104.0, -108.0, 48.0, 96.0],
        what: "limiter end-stop: steel block with a clear lens (the dash strobes the lens only, RL15 at the live limiter_rpm)",
    },
    Cell {
        name: "stylus_head",
        rect: [8.0, -90.0, 64.0, 80.0],
        what: "rpm stylus head: steel saddle riding the rail, needle up to the trace line; centre = the rail contact point",
    },
    Cell {
        name: "stylus_tip",
        rect: [124.0, -100.0, 52.0, 80.0],
        what: "rpm stylus tip: clear PMMA capsule in a polished rim; the dash lights it in the stage colour and locks it violet from shift_rpm",
    },
    Cell {
        name: "pen_arm",
        rect: [288.0, -92.0, 264.0, 264.0],
        what: "pen arm: faceted steel arm with a counterweight and an ink nib; points up, pivot at the image centre (the kit rotates it)",
    },
];

/// One station of a turned profile along the screen's x axis: position `x` and radius `r` (px),
/// the material slot of the band from here to the next station, and whether the surface breaks
/// here (a hard edge gets its own ring, so smooth shading does not round it).
#[derive(Debug, Clone, Copy)]
struct Station {
    x: f32,
    r: f32,
    mat: u8,
    hard: bool,
}

/// Shorthand for a station.
const fn st(x: f32, r: f32, mat: u8, hard: bool) -> Station {
    Station { x, r, mat, hard }
}

/// A left half profile mirrored about x = 0 into the whole part (the last left station's band
/// crosses the middle).
fn mirrored(left: &[Station]) -> Vec<Station> {
    let n = left.len();
    let mut all = left.to_vec();
    for m in 0..n {
        let src = left[n - 1 - m];
        let mat = if m + 1 < n { left[n - 2 - m].mat } else { src.mat };
        all.push(Station { x: -src.x, mat, ..src });
    }
    all
}

/// Revolves a profile about an axis along the screen's x, resting on the dial plane (the lowest
/// point at z = 0, the crown at z = 2 × the largest radius, seen from above along the centre
/// line). Both ends are closed by flat caps in slot `cap`. Polygons face outwards.
fn turned(profile: &[Station], segs: usize, cap: u8) -> Mesh {
    let segs = segs.max(8);
    let lift = profile.iter().fold(0.0_f32, |m, s| m.max(s.r));
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let ring = |mesh: &mut Mesh, s: &Station| -> u32 {
        let base = mesh.verts.len() as u32;
        for j in 0..segs {
            let a = std::f32::consts::TAU * j as f32 / segs as f32;
            mesh.verts.push([s.x, s.r * a.cos(), lift + s.r * a.sin()]);
        }
        base
    };
    let n = profile.len();
    // Ring entering and leaving each station (the same ring unless the station is hard).
    let mut rings = Vec::with_capacity(n);
    for (i, s) in profile.iter().enumerate() {
        let inn = ring(&mut mesh, s);
        let out = if s.hard && i > 0 && i + 1 < n {
            ring(&mut mesh, s)
        } else {
            inn
        };
        rings.push((inn, out));
    }
    let k = segs as u32;
    for i in 0..n.saturating_sub(1) {
        let (a, b) = (rings[i].1, rings[i + 1].0);
        for j in 0..k {
            let j1 = (j + 1) % k;
            mesh.faces.push(vec![a + j, a + j1, b + j1, b + j]);
            mesh.mats.push(profile[i].mat);
        }
    }
    // Flat caps on rings of their own: the left one faces −x, the right one +x.
    if let (Some(first), Some(last)) = (profile.first(), profile.last()) {
        let l = ring(&mut mesh, first);
        mesh.faces.push((0..k).rev().map(|j| l + j).collect());
        mesh.mats.push(cap);
        let r = ring(&mut mesh, last);
        mesh.faces.push((0..k).map(|j| r + j).collect());
        mesh.mats.push(cap);
    }
    mesh
}

/// Slots of the turned parts.
const TURN: u8 = 0;
const KNEE: u8 = 1;
const PAPER: u8 = 2;
const AXLE: u8 = 3;
const BAR: u8 = 2;

/// The record drum's left half (twice on-screen px): axle stub, end face, chamfer into a
/// rounded knee, the turned shoulder, a raised clamp ring, then the paper over the barrel.
const DRUM_LEFT: [Station; 11] = [
    st(-156.0, 6.5, AXLE, true),
    st(-142.0, 6.5, TURN, true),
    st(-142.0, 17.0, KNEE, true),
    st(-138.6, 20.9, KNEE, false),
    st(-137.7, 21.75, KNEE, false),
    st(-136.5, 22.0, TURN, true),
    st(-124.0, 22.0, TURN, true),
    st(-124.0, 22.8, KNEE, true),
    st(-120.0, 22.8, TURN, true),
    st(-120.0, 22.4, PAPER, true),
    st(-60.0, 22.4, PAPER, false),
];

/// The bridge beam's left half: a turned end boss with a chamfered knee, then the drawn bar.
const BEAM_LEFT: [Station; 7] = [
    st(-668.0, 5.0, TURN, true),
    st(-668.0, 9.0, KNEE, true),
    st(-666.6, 10.2, KNEE, false),
    st(-665.0, 10.5, TURN, true),
    st(-654.0, 10.5, TURN, true),
    st(-654.0, 7.0, BAR, true),
    st(-300.0, 7.0, BAR, false),
];

/// The stylus needle: a turned rod along x, tip at −x; rotated 90° clockwise it points up the
/// screen from the saddle.
const NEEDLE: [Station; 4] = [
    st(-28.0, 0.7, 0, true),
    st(-14.0, 1.6, 0, false),
    st(0.0, 2.6, 0, true),
    st(2.0, 2.6, 0, true),
];

/// The pen arm: a tapered turned rod from the nib (−x) through the pivot (x = 0) to a short
/// counterweight; rotated 90° clockwise it points up the screen with its pivot at the cell centre.
const PEN_ARM: [Station; 7] = [
    st(-118.0, 1.0, 0, true),
    st(-60.0, 1.6, 0, false),
    st(-6.0, 2.3, 0, true),
    st(-6.0, 3.4, 0, true),
    st(12.0, 3.4, 0, true),
    st(12.0, 2.0, 0, true),
    st(14.0, 2.0, 0, true),
];

/// The materials (linear colours; measured steel F0).
fn turned_steel() -> Mat {
    mat::polished(metal::STEEL).rough(0.16).named("ts_turned_steel")
}
fn knee_steel() -> Mat {
    mat::polished(metal::STEEL).named("ts_knee_steel")
}
fn brushed_steel() -> Mat {
    mat::brushed(metal::STEEL).named("ts_brushed_steel")
}
fn blackened() -> Mat {
    mat::polished(metal::GUNMETAL).rough(0.22).named("ts_blackened")
}
fn paper() -> Mat {
    mat::matte([0.004, 0.004, 0.0045]).named("ts_smoked_paper")
}
/// Clear glass: transparent in the film, so a lens keeps only its reflections and the dash's
/// colour, glow and strobe drawn under the sprite show through.
fn lens() -> Mat {
    mat::glass([1.0, 1.0, 1.0]).named("ts_clear_lens")
}

/// The centre of a cell.
fn centre(c: &Cell) -> [f32; 2] {
    [c.rect[0] + c.rect[2] * 0.5, c.rect[1] + c.rect[3] * 0.5]
}

/// The atlas scene: every part in its cell.
fn atlas_scene() -> Scene {
    let [x, y, w, h] = ATLAS;
    let mut sc = Scene::new(
        "tread_seismograph_sprites",
        Frame::rect(x, y, w, h).scaled(SPRITE_SCALE),
    );
    sc.samples = SPRITE_SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let at = |name: &str| CELLS.iter().find(|c| c.name == name).map_or([0.0, 0.0], centre);

    let beam = at("beam");
    sc.add(Part::mesh(
        "beam",
        [beam[0], beam[1]],
        0.0,
        turned(&mirrored(&BEAM_LEFT), 48, KNEE),
        vec![turned_steel(), knee_steel(), brushed_steel()],
    ));

    let drum = at("drum");
    sc.add(Part::mesh(
        "drum",
        [drum[0], drum[1]],
        0.0,
        turned(&mirrored(&DRUM_LEFT), 64, AXLE),
        vec![turned_steel(), knee_steel(), paper(), blackened()],
    ));

    let [cx, cy] = at("pen_carriage");
    sc.add(Part::extrude(
        "pen_carriage",
        Outline::rrect(cx, cy, 60.0, 36.0, 6.0, 8),
        0.0,
        16.0,
        3.0,
        brushed_steel(),
    ));
    sc.add(Part::dome(
        "pen_pivot",
        [cx, cy + 10.0],
        16.0,
        6.0,
        3.0,
        1.5,
        [knee_steel(), turned_steel()],
    ));
    for sx in [-1.0, 1.0] {
        sc.add(Part::dome(
            "pen_screw",
            [cx + sx * 20.0, cy - 9.0],
            16.0,
            3.2,
            1.6,
            0.6,
            [blackened(), blackened()],
        ));
    }

    let [cx, cy] = at("stop_block");
    sc.add(Part::extrude(
        "stop_block",
        Outline::rrect(cx, cy, 24.0, 80.0, 4.0, 6),
        0.0,
        10.0,
        2.0,
        brushed_steel(),
    ));
    sc.add(Part::extrude(
        "stop_lens_well",
        Outline::rrect(cx, cy, 16.0, 68.0, 4.0, 6),
        6.0,
        3.0,
        0.6,
        mat::piano_black(),
    ));
    sc.add(Part::extrude(
        "stop_lens",
        Outline::rrect(cx, cy, 16.0, 68.0, 4.0, 6),
        9.0,
        2.5,
        1.2,
        lens(),
    ));

    // The stylus head: a saddle wider at the rail, its needle up to the trace line.
    let [cx, cy] = at("stylus_head");
    let saddle = Outline {
        points: vec![
            [cx + 20.0, cy + 22.0],
            [cx - 20.0, cy + 22.0],
            [cx - 14.0, cy - 8.0],
            [cx + 14.0, cy - 8.0],
        ],
    };
    sc.add(Part::extrude("stylus_saddle", saddle, 0.0, 12.0, 2.5, brushed_steel()));
    sc.add(
        Part::mesh(
            "stylus_needle",
            [cx, cy - 6.0],
            6.0,
            turned(&NEEDLE, 24, 0),
            vec![brushed_steel()],
        )
        .rotated(90.0),
    );

    let [cx, cy] = at("stylus_tip");
    sc.add(Part::extrude(
        "stylus_tip",
        Outline::rrect(cx, cy, 32.0, 60.0, 16.0, 12),
        0.0,
        6.0,
        5.0,
        lens(),
    ));

    // The pen arm points up the screen from its pivot (the cell centre), as the kit's sprites do.
    let [cx, cy] = at("pen_arm");
    sc.add(Part::mesh("pen_arm", [cx, cy], 0.0, turned(&PEN_ARM, 24, 0), vec![brushed_steel()]).rotated(90.0));
    sc.add(Part::dome(
        "pen_arm_hub",
        [cx, cy],
        2.0,
        4.6,
        2.4,
        1.0,
        [knee_steel(), turned_steel()],
    ));
    sc.add(Part::dome(
        "pen_nib",
        [cx, cy - 118.0],
        0.0,
        4.2,
        3.2,
        1.0,
        [mat::piano_black(), knee_steel()],
    ));
    sc
}

/// A cell's pixel box in the atlas render.
fn cell_px(c: &Cell) -> [usize; 4] {
    let px = |v: f32| (v * SPRITE_SCALE).round().max(0.0) as usize;
    [
        px(c.rect[0] - ATLAS[0]),
        px(c.rect[1] - ATLAS[1]),
        px(c.rect[2]),
        px(c.rect[3]),
    ]
}

/// Renders the atlas, writes each sprite's runtime file per key and the masters, and the dash's
/// own ledger.
fn build_sprites(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch(MASTERS_SUB)?.join("sprites");
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("blender"));
    if let Some(d) = &masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let sc = atlas_scene();
    println!(
        "  blender sprite atlas ({} parts, {SPRITE_SAMPLES} samples)",
        sc.parts.len()
    );
    let out = sc.render(&ctx.paths, &scratch)?;
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    let mut rows = Vec::new();
    for (k, beauty) in out.beauty.iter().enumerate() {
        let im = img::load(beauty)?.to_channels(4);
        if let Some(d) = &masters {
            let dst = d.join(format!("atlas_k{k}.png"));
            std::fs::copy(beauty, &dst).map_err(|e| io_err(&dst, e))?;
            println!("    master {}", dst.display());
        }
        for c in &CELLS {
            let [x0, y0, w, h] = cell_px(c);
            let (w, h) = (w.min(im.w.saturating_sub(x0)), h.min(im.h.saturating_sub(y0)));
            let master = im.crop(x0, y0, w, h);
            let small = img::box_down(&master, RUNTIME_DOWN);
            let file = format!("{}_k{k}.png", c.name);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&small, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SPRITE_SAMPLES} samples, seed 0 (Blender's default), ortho atlas at {SPRITE_SCALE}x, cell {:?}, box-filtered /{RUNTIME_DOWN}; master `masters\\blender\\atlas_k{k}.png`) key azimuth {:.0}° | MIT (asset-forge) | {} |",
                small.w,
                small.h,
                bytes / 1024,
                c.rect,
                keys.get(k).copied().unwrap_or(0.0),
                c.what,
            ));
        }
    }
    let mut md = String::from(
        "# TreadSeismograph assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters tread_seismograph build --set tread_seismograph` (recipe `tools/asset-forge/src/recipes/tread_seismograph.rs`). The sprites are cut from one ortho Blender atlas; each runtime file is twice its on-screen size in the cockpit view, and `_k0` is the rest key, `_k1` and `_k2` the G-swing keys the dash blends by lateral G. Lenses and the stylus tip are clear and unlit: the dash adds colour, glow and the limiter strobe. The dash draws its procedural parts when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &SOOT {
        let _ = writeln!(
            md,
            "| `{}.png` (master only: `masters\\comfyui\\`) | colour, seamless | {SOOT_SIZE}x{SOOT_SIZE} | master | comfyui:hero::texture::make_texture (SDXL base 1.0 + refiner, seam pass, 4x-UltraSharp) seed={} prompt=\"{}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | soot ground candidate for the paper strips (pending the 1:1 vet and Asset check) |",
            r.name, r.seed, r.prompt,
        );
    }
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (sprites + ASSETS.md)");
    Ok(())
}

/// Writes a 1024 px preview of one master; returns its path.
fn write_preview(src: &Img, path: &Path, dir: &Path) -> Result<PathBuf> {
    let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
    let (w, h) = (
        ((src.w as f32 * scale).round() as usize).max(1),
        ((src.h as f32 * scale).round() as usize).max(1),
    );
    let small = src.resize(w, h, false);
    let stem = path
        .file_stem()
        .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
    let out = dir.join(format!("{stem}_preview.png"));
    img::save_png(&small, &out, false, true)?;
    Ok(out)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_have_distinct_names_and_seeds() {
        assert_ne!(SOOT[0].name, SOOT[1].name);
        assert_ne!(SOOT[0].seed, SOOT[1].seed);
        for r in &SOOT {
            assert!(r.name.starts_with("tread_seismograph_"));
        }
    }

    #[test]
    fn prompt_is_flat_lit_material_and_rejects_what_the_dash_draws() {
        for word in ["soot", "paper", "uniform", "flat top-down", "seamless tileable"] {
            assert!(SOOT_PROMPT.contains(word), "{word}");
        }
        for word in [
            "text",
            "scratches",
            "lines",
            "traces",
            "grid",
            "glossy",
            "colour",
            "smoke",
            "clouds",
        ] {
            assert!(SOOT_NEGATIVE.contains(word), "{word}");
        }
    }
    #[test]
    fn cells_sit_inside_the_atlas_and_do_not_overlap() {
        let [ax, ay, aw, ah] = ATLAS;
        for c in &CELLS {
            let [x, y, w, h] = c.rect;
            assert!(x >= ax && y >= ay && x + w <= ax + aw && y + h <= ay + ah, "{}", c.name);
        }
        for (i, a) in CELLS.iter().enumerate() {
            for b in &CELLS[i + 1..] {
                let apart = a.rect[0] + a.rect[2] <= b.rect[0]
                    || b.rect[0] + b.rect[2] <= a.rect[0]
                    || a.rect[1] + a.rect[3] <= b.rect[1]
                    || b.rect[1] + b.rect[3] <= a.rect[1];
                assert!(apart, "{} overlaps {}", a.name, b.name);
            }
        }
    }

    #[test]
    fn turned_parts_are_closed_and_face_outwards() {
        for profile in [
            mirrored(&DRUM_LEFT),
            mirrored(&BEAM_LEFT),
            NEEDLE.to_vec(),
            PEN_ARM.to_vec(),
        ] {
            let m = turned(&profile, 32, 0);
            assert_eq!(m.faces.len(), m.mats.len());
            // Closed once the split rings of the hard edges are welded: every edge is shared by
            // exactly two polygons, in opposite directions.
            let key = |v: u32| {
                let p = m.verts[v as usize];
                [
                    (p[0] * 1000.0).round() as i64,
                    (p[1] * 1000.0).round() as i64,
                    (p[2] * 1000.0).round() as i64,
                ]
            };
            let mut edges = std::collections::HashMap::new();
            for f in &m.faces {
                for i in 0..f.len() {
                    let (a, b) = (key(f[i]), key(f[(i + 1) % f.len()]));
                    *edges.entry((a, b)).or_insert(0) += 1;
                }
            }
            for (&(a, b), &n) in &edges {
                assert_eq!(n, 1, "edge {a:?}-{b:?} used twice the same way");
                assert!(edges.contains_key(&(b, a)), "open edge {a:?}-{b:?}");
            }
            // Outwards: every polygon of a band along x (not an end face) in the upper half faces
            // the camera (+z).
            let lift = profile.iter().fold(0.0_f32, |acc, s| acc.max(s.r));
            let mut upper = 0;
            for f in m.faces.iter().filter(|f| f.len() == 4) {
                let p = |i: usize| m.verts[f[i] as usize];
                let xs = [p(0)[0], p(1)[0], p(2)[0], p(3)[0]];
                let span = xs.iter().fold(f32::MIN, |a, &x| a.max(x)) - xs.iter().fold(f32::MAX, |a, &x| a.min(x));
                if span < 0.01 || (0..4).any(|i| p(i)[2] <= lift + 0.01) {
                    continue;
                }
                let (a, b, c) = (p(0), p(1), p(2));
                let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let e2 = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
                assert!(e1[0] * e2[1] - e1[1] * e2[0] > 0.0, "an upper polygon faces down");
                upper += 1;
            }
            assert!(upper > 0);
        }
    }

    #[test]
    fn mirrored_profile_is_symmetric() {
        let all = mirrored(&DRUM_LEFT);
        let n = all.len();
        for i in 0..n {
            assert!((all[i].x + all[n - 1 - i].x).abs() < 1e-4);
            assert!((all[i].r - all[n - 1 - i].r).abs() < 1e-4);
        }
        // The band k from the left and the band k from the right use the same material.
        for k in 0..n - 1 {
            assert_eq!(all[k].mat, all[n - 2 - k].mat, "band {k}");
        }
    }

    #[test]
    fn atlas_holds_every_part() {
        let sc = atlas_scene();
        for name in [
            "beam",
            "drum",
            "pen_carriage",
            "stop_block",
            "stop_lens",
            "stylus_saddle",
            "stylus_tip",
            "pen_arm",
            "pen_nib",
        ] {
            assert!(sc.parts.iter().any(|p| p.name == name), "{name}");
        }
        assert!(sc.passes.swing);
    }
}
