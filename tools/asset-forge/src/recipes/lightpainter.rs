//! Lightpainter's bespoke assets (`assets/clusters/lightpainter/`, ledger `ASSETS.md` there), set
//! `lightpainter`, after board R3.1: a camera on a tripod by the road keeps its shutter open while
//! the car drives, and the lamps draw the road into the night.
//!
//! What the dash lights live is made here once, neutral and unlit by any colour:
//! - **The night asphalt and the verge** (ComfyUI, then [`ground`]): pictures of old asphalt and
//!   of rubble laid over 80 metres and raked by the car's low lamps.
//! - **The guard stones** ([`masonry`], [`stones`], then Blender): eight blocks of split stones
//!   in deep mortar, with their shadows and the iron bars between them.
//! - **The light itself** (computed, [`cells`]): how a lamp pool, a stop lamp and a lamp line look
//!   at each exposure.
//! - All of them lie in one texture ([`atlas`]), so that the dash draws the whole road at once.
//! - **The viewfinder** (Blender, [`relief`]): the exposure scale as the focus ring of a lens with
//!   its steel index, and the brackets in black titanium, for three layouts and three light keys.
//! - **The lens star** (computed, [`star`]).
//!
//! The ComfyUI pictures are plain 1024 px pictures. They are never repainted or enlarged to make
//! a tile: [`ground`] lays them so that no joint shows.
//!
//! `cargo run --release -p asset-forge -- --masters lightpainter build --set lightpainter`, on the
//! PC's card through `gpu-lock run`.
mod atlas;
mod cells;
mod ground;
mod masonry;
mod relief;
mod star;
mod stones;

use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{Models, NEGATIVE};
use crate::hero::{mat, Passes, Scene};
use crate::img::{self, Img};
use crate::ktx2w::{self, Encoding};
use atlas::{Atlas, Ends, Packed};
use ground::Quilt;
use relief::{Finder, Relief, FINDERS};
use serde_json::{json, Map, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/lightpainter";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "lightpainter";
/// Width of the road's texture, and the most it may be high.
const WIDE: usize = 2048;
/// Clear texels round a cell with a soft edge.
const CLEAR: usize = 10;
/// Cycles samples of the stones and of the viewfinder.
const STONE_SAMPLES: u32 = 96;
const HARDWARE_SAMPLES: u32 = 256;
/// Pixels rendered for one 4K pixel of the viewfinder.
const FINE: usize = 2;
/// Exposure of the viewfinder's studio, stops: the metal keeps its real values, the picture is dark.
const EXPOSURE: f32 = -3.0;
/// Metres between two vertices of a stone.
const STEP: f32 = 1.0 / 128.0;

/// A material that ComfyUI draws: one plain picture for each seed.
struct Picture {
    name: &'static str,
    prompt: &'static str,
    negative: &'static str,
    seeds: &'static [u64],
}

/// The surface from close by: the asphalt's grain.
const GRAIN: Picture = Picture {
    name: "asphalt",
    prompt: "orthographic top-down macro photograph of an old mountain road surface, coarse asphalt \
        concrete, exposed crushed stone aggregate of mixed sizes packed in dark worn bitumen, dry, matte, \
        flat even overcast light, photogrammetry material scan, 8k",
    negative: "grass, plants, leaves, moss, insects, road markings, paint, tyres, water, puddle, large \
        crack, person, bricks, tiles, sand",
    seeds: &[71_207, 71_219],
};
/// The surface from above: stains, cracks and wear over metres. A prompt with a road, a mountain
/// or a drone in it draws a landscape.
const WEAR: Picture = Picture {
    name: "wear",
    prompt: "flat texture photograph of old dark grey asphalt surface seen from directly above, fine \
        smooth grain, two or three thin wandering hairline cracks, soft cloudy mottling, faint darker \
        stains, even overcast light, material scan filling the whole frame",
    negative: "landscape, horizon, aerial view, hills, mountains, sky, street, road, lane, white line, \
        paint, letters, tyre tracks, car, person, tree, deep shadow, perspective, tiles, bricks, paving \
        stones, cracked mud, dry lake bed, moss, water, leaves, frame",
    seeds: &[75_101, 75_107, 75_119],
};
/// The loose stones beside the road.
const RUBBLE: Picture = Picture {
    name: "rubble",
    prompt: "orthographic front photograph of an old alpine road guard wall, rough rubble masonry of \
        rounded fieldstones the size of a fist to a head, set close together in recessed dark mortar, \
        weathered grey and buff granite, dry, matte, flat even overcast light, photogrammetry material \
        scan filling the whole frame, 8k",
    negative: "brick wall, ashlar, rectangular blocks, tiles, regular pattern, grass, plants, moss, ivy, \
        sky, road, person, window, door, pebbles on the ground",
    seeds: &[72_201, 72_219],
};

/// Draws a material's pictures (skipped when the same graph has drawn them already).
fn pictures(ctx: &Ctx, dir: &Path, p: &Picture) -> Result<Vec<PathBuf>> {
    let mut out = Vec::with_capacity(p.seeds.len());
    for seed in p.seeds {
        let path = dir.join(format!("{}_{seed}.png", p.name));
        let mut job = Job::new(p.prompt, &format!("{NEGATIVE}, {}", p.negative), *seed);
        job.prefix = format!("lightpainter_{}", p.name);
        let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
        let mark = crate::ledger::fingerprint(&[graph.as_bytes()]);
        let mark_path = path.with_extension("fp");
        if !(path.is_file() && std::fs::read_to_string(&mark_path).is_ok_and(|s| s.trim() == mark)) {
            let c = Comfy::connect(&ctx.paths)?;
            job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
            let picture = c
                .run_retry(&sdxl::build(&job), Duration::from_secs(900))?
                .into_iter()
                .next()
                .ok_or_else(|| tool_err("comfyui", format!("{} {seed}: no picture", p.name)))?;
            img::write_file(&path, &picture)?;
            std::fs::write(&mark_path, &mark).map_err(|e| io_err(&mark_path, e))?;
        }
        out.push(path);
    }
    Ok(out)
}

/// Pictures as a material of mean 1: changes slower than `reach` texels evened out.
fn material(paths: &[PathBuf], reach: usize, spread: f32) -> Result<Vec<Img>> {
    paths
        .iter()
        .map(|p| Ok(ground::flatten(&img::load(p)?, reach, spread)))
        .collect()
}

/// The stones as the camera sees them from the road and from behind, 80 metres each.
fn walls(ctx: &Ctx, scratch: &Path, grain: &Img) -> Result<Vec<(&'static str, Img)>> {
    let (skins, out) = (scratch.join("skins"), scratch.join("stones"));
    for d in [&skins, &out] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let grid = stones::Block::grid(STEP);
    let (mut files, mut parts) = (Vec::new(), vec![stones::BODY.as_bytes().to_vec()]);
    for k in 0..8u32 {
        let (heights, greys) = masonry::wall(grain, grid, STEP, 900 + k);
        let block = stones::Block::new(&heights, &greys, STEP);
        let path = skins.join(format!("stone_{k}.f32"));
        parts.push(block.bytes());
        img::write_file(&path, &block.bytes())?;
        files.push(path);
    }
    let request = stones::request(&out, &files, grid, STONE_SAMPLES);
    parts.push(request.to_string().into_bytes());
    let mark = crate::ledger::fingerprint(&parts.iter().map(Vec::as_slice).collect::<Vec<_>>());
    let mark_path = out.join("stones.fp");
    let shots = |view: &str, light: &str| -> Vec<PathBuf> {
        (0..stones::STRIPS)
            .map(|s| stones::shot(&out, view, light, s))
            .collect()
    };
    let last = stones::shot(&out, "out", "skim", stones::STRIPS - 1);
    if !(last.is_file() && std::fs::read_to_string(&mark_path).is_ok_and(|s| s.trim() == mark)) {
        crate::blender::run(&ctx.paths, "lightpainter_stones", stones::BODY, &request)?;
        std::fs::write(&mark_path, &mark).map_err(|e| io_err(&mark_path, e))?;
    }
    let sheet = |view: &str, light: &str| -> Result<Img> {
        let strips: Result<Vec<Img>> = shots(view, light).iter().map(|p| img::load_exr(p)).collect();
        let behind = view == "out";
        Ok(stones::join(&strips?, stones::View { behind }))
    };
    let [(seen, front), (hidden, back)] = stones::LEVELS;
    let lit = stones::grade(&stones::beam(&sheet("in", "key")?), &sheet("in", "sky")?, front);
    let strong = stones::pressed(&lit, front[0]);
    Ok(vec![
        (seen, lit),
        ("hot", strong),
        (
            hidden,
            stones::bounced(&stones::grade(&sheet("out", "sky")?, &sheet("out", "skim")?, back)),
        ),
    ])
}

/// Everything the road is drawn from in one texture.
fn texture(roads: &[Img], verge: &Img, walls: &[(&str, Img)]) -> Result<Packed> {
    let mut a = Atlas::new(WIDE, WIDE);
    for (class, sheet) in roads.iter().enumerate() {
        for (along, across) in ground::USED {
            let cell = ground::road_cell(sheet, class, along, across);
            let past = if along < 2 { 6 } else { 24 };
            a.put(&format!("road{class}{along}{across}"), &cell, Ends::Repeat(past), CLEAR);
        }
    }
    for (side, sheet) in walls {
        for level in 0..stones::DENSITY.len() {
            let past = if level < 2 { 6 } else { 12 };
            a.put(
                &format!("wall_{side}{level}"),
                &stones::cell(sheet, level),
                Ends::Repeat(past),
                CLEAR,
            );
        }
    }
    for level in 0..ground::VERGE.len() {
        a.put(
            &format!("verge{level}"),
            &ground::verge_cell(verge, level),
            Ends::Repeat(6),
            CLEAR,
        );
    }
    for (name, cell) in cells::all() {
        a.put(&name, &cell, Ends::Hold(2), 1);
    }
    a.pack()
        .map_err(|name| tool_err("lightpainter", format!("{name} does not fit the road's texture")))
}

/// Where each cell lies: left, top, width, height.
fn places(p: &Packed) -> Value {
    let cells: Map<String, Value> = p
        .slots
        .iter()
        .map(|(name, s)| (name.clone(), json!([s.x, s.y, s.w, s.h])))
        .collect();
    Value::Object(cells)
}

/// What the dash has to know about the cells; its tests hold these numbers against its own.
fn meta() -> Value {
    json!({
        "period": ground::PERIOD,
        "road": {
            "half": ground::CLASS, "along": ground::ALONG, "rows": ground::ROWS, "mean": ground::MEAN,
        },
        "verge": { "wide": ground::VERGE_WIDE, "density": ground::VERGE },
        "wall": {
            "pitch": stones::PITCH, "gap": stones::GAP, "high": stones::HIGH, "lit": stones::LIT,
            "density": stones::DENSITY, "rows": stones::ROWS, "face": stones::LEVELS[0].1[0],
            "top": stones::LEVELS[1].1[1],
        },
        "light": {
            "low": cells::EXPOSURE.low, "px": cells::EXPOSURE.px, "half": cells::LIGHT[0], "density": cells::LIGHT[1],
            "bends": (0..cells::BENDS).map(cells::bend).collect::<Vec<_>>(), "fresh": cells::FRESH,
        },
        "slide": { "half": cells::SLIDE[0], "density": cells::SLIDE[1], "split": cells::SPLIT },
        "stop": { "low": cells::STRENGTH.low, "px": cells::STRENGTH.px },
        "hatch": { "long": cells::HATCH[0], "wide": cells::HATCH[1], "density": cells::HATCH[2] },
        "lamp": {
            "low": cells::LAMP_EXPOSURE.low, "px": cells::LAMP_EXPOSURE.px, "reach": cells::LAMP_REACH,
            "sizes": cells::LAMP_SIZES,
        },
    })
}

/// The viewfinder of one layout: bead-blasted black titanium with polished cuts, in a studio
/// whose lights stand round it, so that every edge mirrors one of them.
fn viewfinder(f: &Finder) -> Scene {
    let [w, h] = f.size;
    let mut sc = Scene::new(
        &format!("lightpainter_viewfinder_{}", f.name),
        Frame::rect(0.0, 0.0, w, h).scaled(FINE as f32),
    );
    let span = w.max(h);
    sc.rig = Rig::hero(span, SWING[0]).at(w / 2.0, h / 2.0, 0.0);
    for (name, az) in [("top", -90.0), ("right", 0.0), ("bottom", 90.0), ("left", 180.0)] {
        sc.rig
            .lights
            .push(Light::soft(name, az, 30.0, span * 2.2, span * 1.3, 0.30));
    }
    sc.rig.exposure = EXPOSURE;
    sc.samples = HARDWARE_SAMPLES;
    sc.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    let wall = mat::matte([0.012, 0.012, 0.014]).named("lightpainter_wall");
    let mats = [
        mat::machined_alu()
            .color([0.085, 0.086, 0.096])
            .rough(0.36)
            .named("lightpainter_titanium"),
        wall.clone(),
        mat::polished([0.24, 0.24, 0.265]).rough(0.15).named("lightpainter_cut"),
    ];
    // The band with the figures is black lacquer, so that they read; the metal round it is not.
    let lacquer = [
        mat::matte([0.016, 0.016, 0.018])
            .rough(0.42)
            .named("lightpainter_lacquer"),
        wall.clone(),
        mats[2].clone(),
    ];
    let steel = [
        mat::machined_alu()
            .color([0.21, 0.21, 0.22])
            .rough(0.30)
            .named("lightpainter_steel"),
        wall.clone(),
        mat::polished([0.42, 0.42, 0.44])
            .rough(0.12)
            .named("lightpainter_steel_cut"),
    ];
    // The lens lamp is dark glass until the limiter lights it.
    let [x, y, r] = f.lens;
    let glass = mat::piano_black().named("lightpainter_glass");
    sc.add(Part::dome(
        "lens",
        [x, y],
        f.front(x).0 - 7.0,
        r - 3.0,
        6.0,
        1.0,
        [glass, wall],
    ));
    let mut add = |name: &str, r: Relief, mats: &[mat::Mat; 3]| {
        let mesh = Mesh {
            verts: r.verts,
            faces: r.faces,
            mats: r.mats,
            smooth: true,
        };
        sc.add(Part::mesh(name, [0.0, 0.0], 0.0, mesh, mats.to_vec()));
    };
    add("grip", f.grip_relief(), &mats);
    add("scale", f.scale_relief(), &lacquer);
    add("index", f.index_relief(), &steel);
    for k in 0..4 {
        add(&format!("bracket{k}"), f.bracket_relief(k), &mats);
    }
    sc
}

/// Renders one viewfinder and cuts out its pieces, one list for each light key.
fn hardware(ctx: &Ctx, scratch: &Path, f: &Finder) -> Result<Vec<Vec<Img>>> {
    let r = viewfinder(f).render(&ctx.paths, &scratch.join(format!("viewfinder_{}", f.name)))?;
    r.beauty
        .iter()
        .map(|p| {
            let whole = img::load(p)?;
            Ok(f.pieces()
                .iter()
                .map(|(_, [x, y, w, h])| img::box_down(&whole.crop(x * FINE, y * FINE, w * FINE, h * FINE), FINE))
                .collect())
        })
        .collect()
}

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    let scratch = ctx.scratch("lightpainter")?;
    let drawn = scratch.join("pictures");
    for d in [&out_dir, &drawn] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the three materials.
    let mut sets = Vec::new();
    for p in [&GRAIN, &WEAR, &RUBBLE] {
        let set = pictures(ctx, &drawn, p)?;
        masters.extend(set.iter().map(|path| {
            let what = format!(
                "ComfyUI picture of the {} (SDXL base and refiner, plain 1024 px)",
                p.name
            );
            (path.clone(), what)
        }));
        sets.push(set);
    }
    crate::comfy::free_local_vram(&ctx.paths);

    // 2. The ground, raked by the lamps.
    let (grain, wear) = (material(&sets[0], 40, 0.35)?, material(&sets[1], 140, 0.20)?);
    let mut roads = Vec::new();
    for class in 0..ground::CLASS.len() {
        let large = Quilt {
            pics: &wear,
            metres: 12.0,
            cell: [10.0, 30.0],
            fade: [1.5, 0.0],
            seed: 10 + class as u32,
        };
        let small = Quilt {
            pics: &grain,
            metres: 5.0,
            cell: [4.0, 4.0],
            fade: [0.6, 0.6],
            seed: 20 + class as u32,
        };
        roads.push(ground::road(class, &large, &small, [96, 6]));
    }
    // Loose stones a hand to a foot long.
    let loose = material(&sets[2], 160, 0.45)?;
    let verge = ground::verge(
        &Quilt {
            pics: &loose,
            metres: 3.6,
            cell: [2.5, 2.5],
            fade: [0.4, 0.4],
            seed: 30,
        },
        48,
    );

    // 3. The stones.
    let walls = walls(ctx, &scratch, &grain[0])?;

    // 4. One texture for the road.
    let packed = texture(&roads, &verge, &walls)?;
    let bytes = ktx2w::encode(&packed.image, Encoding::Srgb, true, false);
    let size = img::write_file(&out_dir.join("road.ktx2"), &bytes)?;
    let table = json!({
        "size": [packed.image.w, packed.image.h], "cells": places(&packed), "meta": meta(),
    });
    img::write_file(&out_dir.join("road_atlas.json"), pretty(&table).as_bytes())?;
    rows.push(format!(
        "| `road.ktx2`, places in `road_atlas.json` | road surface, verge, guard stones and lamp light, {n} cells (sRGB, premultiplied, one level) | {w}x{h} | {kb} KB | comfyui:lightpainter pictures (SDXL base 1.0 and refiner, 1024 px, dpmpp_2m karras 30 steps cfg 6.0, no seam pass and no upscale) seeds asphalt {a:?}, wear {s:?}, rubble {r:?}; calc:lightpainter::ground, masonry, cells; blender:lightpainter_stones (Cycles {STONE_SAMPLES} samples, ortho from {down}) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the lit road: the light is laid under and over these cells live, nothing of it is baked in |",
        n = packed.slots.len(),
        w = packed.image.w,
        h = packed.image.h,
        kb = size / 1024,
        a = GRAIN.seeds,
        s = WEAR.seeds,
        r = RUBBLE.seeds,
        down = "the road and from behind",
    ));
    let mut sheets: Vec<(String, Img, String)> = Vec::new();
    for (class, sheet) in roads.iter().enumerate() {
        let what = format!(
            "80 m of asphalt, {} m wide, raked by the lamps: the share of the light it keeps",
            2.0 * ground::CLASS[class]
        );
        sheets.push((format!("road_{class}.png"), sheet.clone(), what));
    }
    sheets.push(("verge.png".into(), verge, "80 m of verge, premultiplied, linear".into()));
    for (side, sheet) in &walls {
        let what = format!("80 m of guard stones, {side} view, in four strips of 4096 px, premultiplied, linear");
        sheets.push((format!("stones_{side}.png"), strips(sheet), what));
    }
    sheets.push((
        "road_atlas.png".into(),
        packed.image,
        "the road's texture as a picture".into(),
    ));
    for (name, sheet, what) in sheets {
        let path = scratch.join(name);
        img::save_png(&sheet, &path, true, false)?;
        masters.push((path, what));
    }

    // 5. The viewfinder: three layouts, three light keys.
    let mut a = Atlas::new(WIDE, WIDE);
    let mut at = Map::new();
    let mut notes = Vec::new();
    for f in &FINDERS {
        let (keys, gain) = relief::develop(&hardware(ctx, &scratch, f)?);
        for (key, pieces) in keys.iter().enumerate() {
            let [p95, peak] = relief::levels(pieces);
            notes.push(format!(
                "{} key {}°: p95 {p95:.3}, peak {peak:.3}",
                f.name,
                SWING.get(key).unwrap_or(&SWING[0])
            ));
            for ((name, place), piece) in f.pieces().iter().zip(pieces) {
                a.put(&format!("{name}_{key}"), piece, Ends::Cut, 8);
                at.insert(name.clone(), json!(place));
            }
        }
        notes.push(format!("{} exposure × {gain:.2}", f.name));
        for (key, az) in SWING.iter().enumerate() {
            masters.push((
                scratch
                    .join(format!("viewfinder_{}", f.name))
                    .join(format!("beauty_{key}.png")),
                format!("{} viewfinder, key {az}°, {FINE} px per 4K px", f.name),
            ));
        }
    }
    let packed = a
        .pack()
        .map_err(|name| tool_err("lightpainter", format!("{name} does not fit the viewfinder's texture")))?;
    let bytes = ktx2w::encode(&packed.image, Encoding::Srgb, true, true);
    let size = img::write_file(&out_dir.join("viewfinder.ktx2"), &bytes)?;
    let table = json!({
        "size": [packed.image.w, packed.image.h], "cells": places(&packed), "at": at,
    });
    img::write_file(&out_dir.join("viewfinder.json"), pretty(&table).as_bytes())?;
    rows.push(format!(
        "| `viewfinder.ktx2`, places in `viewfinder.json` | exposure scale as the focus ring of a lens with its steel index, and four corner brackets in black titanium, three layouts, three light keys (sRGB, premultiplied) | {w}x{h} | {kb} KB | blender:hero (lightpainter::viewfinder, Cycles {HARDWARE_SAMPLES} samples, {FINE} px per 4K px, {EXPOSURE} stops, knee .12 to .35) seed=0; {notes} | MIT (asset-forge) | the still metal round the live light |",
        w = packed.image.w,
        h = packed.image.h,
        kb = size / 1024,
        notes = notes.join("; "),
    ));

    // 6. The lens star.
    let star = star::star(512);
    let path = scratch.join("star18_512.png");
    img::save_png(&star, &path, true, false)?;
    masters.push((path, "eighteen-ray lens star, 512 px (16-bit)".into()));
    let small = img::box_down(&star, 2);
    let size = img::save_png(&small, &out_dir.join("star18_256.png"), false, false)?;
    rows.push(format!(
        "| `star18_256.png` | eighteen-ray lens star, luminance = alpha (linear, peak 1) | 256x256 | {kb} KB | calc:lightpainter::star (|FFT|² of a {blades}-sided opening, averaged over {waves} wavelengths ± {band}, shown at intensity^{gamma}, faded out at the edge) seed=0 | MIT (asset-forge) | the star on the lamps |",
        kb = size / 1024,
        blades = star::BLADES,
        waves = star::WAVES,
        band = star::BAND,
        gamma = star::GAMMA,
    ));

    // 7. Masters and the cluster's own ledger.
    let store = ctx
        .paths
        .masters
        .clone()
        .or_else(|| crate::lane::masters_dir(MASTERS_SUB).ok());
    let mut md = String::from(
        "# Lightpainter assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters lightpainter build --set lightpainter` (recipe `tools/asset-forge/src/recipes/lightpainter.rs`). Without the files the cluster draws a plain procedural road and viewfinder.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## Masters (`D:\\FH6\\dashes\\lightpainter\\masters\\`)\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let name = master_name(&scratch, path);
        if let Some(store) = &store {
            let to = store.join(&name);
            std::fs::create_dir_all(store).map_err(|e| io_err(store, e))?;
            std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        }
        let _ = writeln!(md, "| `{name}` | {what} |");
    }
    img::write_file(&out_dir.join("ASSETS.md"), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime textures + ASSETS.md)", rows.len());
    Ok(())
}

/// The 80 metres of stones as four strips, one under the other.
fn strips(sheet: &Img) -> Img {
    let w = sheet.w / stones::STRIPS;
    Img::from_fn(w, sheet.h * stones::STRIPS, 4, |x, y| {
        [0, 1, 2, 3].map(|ch| sheet.get(x + y / sheet.h * w, y % sheet.h, ch))
    })
}

/// JSON with one line for each entry, so that a change shows in a diff.
fn pretty(v: &Value) -> String {
    let mut text = serde_json::to_string_pretty(v).unwrap_or_default();
    text.push('\n');
    text
}

/// A master's own name: the folders under the scratch folder joined to it.
fn master_name(scratch: &Path, path: &Path) -> String {
    let own = path.strip_prefix(scratch).unwrap_or(path);
    let parts: Vec<String> = own.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    parts.join("_")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn even(w: usize, h: usize, v: [f32; 4]) -> Img {
        Img::from_fn(w, h, 4, |_, _| v)
    }

    #[test]
    fn the_whole_road_fits_one_texture() {
        let roads: Vec<Img> = ground::ROWS
            .iter()
            .map(|h| Img::from_fn(1920, *h, 1, |_, _| [0.62; 4]))
            .collect();
        let verge = even(960, 60, [0.1, 0.1, 0.1, 0.2]);
        let wall = even(1024 * stones::STRIPS, stones::PICTURE[1], [0.5, 0.5, 0.5, 1.0]);
        let walls = [("in", wall.clone()), ("hot", wall.clone()), ("out", wall)];
        let p = texture(&roads, &verge, &walls).expect("it fits");
        assert_eq!((p.image.w, p.image.h <= WIDE), (WIDE, true), "{} rows", p.image.h);
        let cells = places(&p);
        let cells = cells.as_object().expect("a table");
        assert_eq!(cells.len(), 3 * ground::USED.len() + 3 * 4 + 3 + cells::all().len());
        for name in [
            "road001",
            "road242",
            "wall_in0",
            "wall_hot2",
            "wall_out3",
            "verge2",
            "light1_0",
            "burn1_16",
            "burn0_3",
            "front0",
            "hatch",
        ] {
            let c = cells
                .get(name)
                .and_then(Value::as_array)
                .unwrap_or_else(|| panic!("{name} is missing"));
            let n: Vec<u64> = c.iter().filter_map(Value::as_u64).collect();
            assert!(
                n[0] + n[2] <= WIDE as u64 && n[1] + n[3] <= p.image.h as u64,
                "{name} {n:?}"
            );
        }
    }

    #[test]
    fn the_viewfinder_renders_at_twice_the_size_under_three_keys() {
        for f in &FINDERS {
            let sc = viewfinder(f);
            assert_eq!(sc.rigs().len(), SWING.len());
            // The lens lamp, the ring's two bands, the index and four brackets.
            assert_eq!(sc.parts.len(), 8);
            let (w, h) = sc.frame.resolution();
            assert_eq!([w as f32, h as f32], [2.0 * f.size[0], 2.0 * f.size[1]]);
            // Titanium, lacquer, steel, two polished cuts, the dark walls and the lamp's glass.
            assert_eq!(sc.materials().len(), 7);
        }
    }

    #[test]
    fn a_master_in_a_folder_keeps_the_folders_name() {
        let s = Path::new("scratch");
        assert_eq!(
            master_name(s, &s.join("viewfinder_hood").join("beauty_1.png")),
            "viewfinder_hood_beauty_1.png"
        );
        assert_eq!(master_name(s, &s.join("verge.png")), "verge.png");
    }
}
