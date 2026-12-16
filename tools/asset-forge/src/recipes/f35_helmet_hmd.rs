//! F35HelmetHmd's bespoke assets (`assets/clusters/f35_helmet_hmd/`), set `f35_helmet_hmd`.
//!
//! The real helmet draws its stroke symbology over the DAS infrared and night-vision video of
//! the world (`RESEARCH.md` R1, R10; reference 8, the F-15E LANTIRN frame, is the public
//! analogue). The dash has no sensor video, so its replacement is a dim night cloud deck below
//! the horizon inside the attitude window (`RESEARCH.md` section 5, replacement B; section 8,
//! the night cloud-deck gap). It is scenery, never presented as sensor data (the family's
//! honesty rule): no target, track, map or traffic is ever drawn on it.
//!
//! Order (texture first, Blender last; `CLUSTER_PROMPT.md` "Asset rules"):
//! - **ComfyUI (SDXL img2img over a computed layout, ControlNet canny, the seam pass, the 4x
//!   upscale):** a seamless 4096 px top-down tile of a moonlit stratocumulus deck in
//!   thermal-infrared greyscale. A free txt2img (round 1, tiles `_a` and `_b`, seeds 280101 and
//!   280102) drew perspective skies with a horizon, a seam cross, colour speckle and dark borders,
//!   so round 2 restyles a computed, seamless, top-down cell layout ([`cell_layout`]: two periodic
//!   Worley layers, bright cells and dark lanes) at two denoise levels ([`DECK`]), and keeps only
//!   the luminance. Round 2 (`_c`, `_d`) read as cracked mud on a visible grid at 1:1, so
//!   round 3 (`_e`, `_f`) warps the layout, widens and softens the gaps and rejects ground words.
//!   Masters only; Tools · Asset check passes one before anything uses it.
//! - **Blender (Cycles):** the passed tile on a 120 km deck seen from 3.2 km up, the camera level
//!   with the horizon, emission only with an exponential extinction to a faint horizon glow, so
//!   the deck has real perspective, cell size falling to the horizon and a soft limb ([`BAND_BPY`]).
//!   It renders a 4096 x 1024 luminance band with the horizon on row [`HORIZON_ROW`]; the dash
//!   draws it under the conformal horizon line, inside the attitude window's faded edges, tinted
//!   the stroke hue and held under the 0.20 static cap.
//!
//! `cargo run --release -p asset-forge -- --masters f35_helmet_hmd build --set f35_helmet_hmd`
//! (hold the local lane's GPU lock). `--only cloud_deck` runs the ComfyUI stage alone; `--only
//! deck_band` runs the Blender stage, which needs [`PASSED_TILE`] set to the tile that passed.
//! Each stage is cached by its fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{io_err, tool_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use serde_json::json;
use std::path::{Path, PathBuf};

/// This dash's folder name inside the masters store, and its asset set.
const SET: &str = "f35_helmet_hmd";

/// Runtime folder (repo-relative).
const DIR: &str = "assets/clusters/f35_helmet_hmd";

/// Size of each ComfyUI tile master (px).
const TILE_SIZE: usize = 4096;

/// The deck tile's positive prompt: a top-down night cloud deck in infrared greyscale.
const DECK_PROMPT: &str = "high altitude aerial photograph looking straight down at a night \
    stratocumulus cloud deck, thermal infrared camera image, monochrome greyscale, soft rounded \
    cloud cells of varied size separated by dark gaps, gentle moonlight from one side, fine wispy \
    edges, flat orthographic top-down view filling the whole frame, even exposure, seamless \
    tileable texture";

/// The deck tile's negative prompt: land, sea, lights, sky and any tint.
const DECK_NEGATIVE: &str = "horizon, sky, stars, moon, sun, aircraft, wing, contrail, land, \
    mountains, sea, coastline, city lights, roads, map, grid, symbols, colour, green, blue, orange, \
    tint, storm, lightning, painterly, brush strokes, hatching, cartoon, cracked mud, dry earth, \
    stone, pavement, cobblestones, scales, leather, crackle, cracks, tiles, grid of cells";

/// One tile candidate: the SDXL recipe, the computed layout's seed and the img2img denoise.
struct Tile {
    recipe: Recipe,
    layout_seed: u64,
    denoise: f32,
}

/// The round 2 candidates: one layout, two denoise levels, so the 1:1 vet has a choice between
/// a layout held close (`_c`) and more of SDXL's cloud detail (`_d`).
const DECK: [Tile; 2] = [
    Tile {
        recipe: Recipe {
            name: "f35_helmet_hmd_cloud_deck_e",
            prompt: DECK_PROMPT,
            negative: DECK_NEGATIVE,
            seed: 280_105,
        },
        layout_seed: 280_302,
        denoise: 0.55,
    },
    Tile {
        recipe: Recipe {
            name: "f35_helmet_hmd_cloud_deck_f",
            prompt: DECK_PROMPT,
            negative: DECK_NEGATIVE,
            seed: 280_106,
        },
        layout_seed: 280_302,
        denoise: 0.7,
    },
];

/// The computed layout's size (px; SDXL works at 1024) and its two cell layers per tile.
const LAYOUT_SIZE: usize = 1024;
const CELLS_MAJOR: i64 = 7;
const CELLS_MINOR: i64 = 17;

/// The tile Tools · Asset check passed (a [`DECK`] name), or `None` until one has. The Blender
/// stage refuses to run without it (the asset gate: no master is used before it passes).
const PASSED_TILE: Option<&str> = None;

/// The band's render size (px) and the row of its horizon.
const BAND_W: u32 = 4096;
const BAND_H: u32 = 1024;
const HORIZON_ROW: u32 = 256;
/// Camera: height above the deck (m), lens (mm on a 36 mm sensor), samples.
const CAM_HEIGHT_M: f32 = 3200.0;
const LENS_MM: f32 = 14.0;
const SAMPLES: u32 = 256;
/// Deck: plane half size (m), one texture tile (m), and the extinction length (m) that fades the
/// far deck into the horizon glow.
const DECK_HALF_M: f32 = 120_000.0;
const TILE_M: f32 = 14_000.0;
/// The tile turned off the view axis (degrees), so its repeats do not line up into rows.
const TILE_ROT_DEG: f32 = 23.0;
const EXTINCTION_M: f32 = 26_000.0;
/// Emission scale of the deck and of the horizon glow (linear, before the runtime normalise).
const DECK_EMISSION: f32 = 1.0;
const HORIZON_GLOW: f32 = 0.08;

/// Runtime band size (px): half the master, enough for the 560 x 240 window at 1:1 with the
/// roll and pitch margins.
const RUNTIME_W: usize = 2048;
const RUNTIME_H: usize = 512;

// The horizon sits in the band's upper half, with the deck below it, and the runtime band keeps
// the master's aspect.
const _: () = assert!(HORIZON_ROW > 0 && HORIZON_ROW < BAND_H / 2);
const _: () = assert!(RUNTIME_W * BAND_H as usize == RUNTIME_H * BAND_W as usize);

/// Builds the set: the ComfyUI tiles, then (once a tile has passed) the Blender band.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.paths.scratch.join(SET);
    let tex_dir = scratch.join("textures");
    let preview_dir = scratch.join("previews");
    for d in [&tex_dir, &preview_dir] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let masters = crate::lane::masters_dir(SET).ok();
    let want = |stage: &str| {
        ctx.only
            .as_deref()
            .is_none_or(|o| stage.contains(o) || o.contains(stage))
    };
    if want("cloud_deck") {
        build_tiles(ctx, &tex_dir, &preview_dir, masters.as_deref())?;
    }
    if want("deck_band") {
        match PASSED_TILE {
            Some(tile) => build_band(
                ctx,
                &scratch,
                &tex_dir.join(format!("{tile}_grey.png")),
                masters.as_deref(),
            )?,
            None => println!("  deck_band: waiting for Tools · Asset check to pass a cloud-deck tile"),
        }
    }
    Ok(())
}

/// The ComfyUI stage: each candidate tile, its preview and its master copy.
fn build_tiles(ctx: &Ctx, tex_dir: &Path, preview_dir: &Path, masters: Option<&Path>) -> Result<()> {
    let comfy = masters.map(|d| d.join("comfyui"));
    if let Some(d) = &comfy {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    for t in &DECK {
        let r = &t.recipe;
        if ctx
            .only
            .as_deref()
            .is_some_and(|o| o != "cloud_deck" && !r.name.contains(o))
        {
            continue;
        }
        println!(
            "  texture {} (seed {}, layout {}, denoise {})",
            r.name, r.seed, t.layout_seed, t.denoise
        );
        let layout = cell_layout(LAYOUT_SIZE, t.layout_seed);
        let layout_path = tex_dir.join(format!("{}_layout.png", r.name));
        img::save_png(&layout, &layout_path, false, true)?;
        let raw = texture::restyle_texture(&ctx.paths, &layout, r, t.denoise, TILE_SIZE, tex_dir)?;
        let im = grey(&img::load(&raw)?.to_channels(3));
        let path = tex_dir.join(format!("{}_grey.png", r.name));
        img::save_png(&im, &path, false, true)?;
        println!(
            "    {} {}x{}, tile seam score {:.4}, mean luma {:.3}",
            path.display(),
            im.w,
            im.h,
            img::tile_seam_score(&im),
            mean_luma(&im)
        );
        let preview = write_preview(&im, &path, preview_dir)?;
        if let Some(d) = &comfy {
            for src in [&path, &preview, &layout_path, &raw] {
                let dst = d.join(file_name(src));
                std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
        }
    }
    Ok(())
}

/// The Blender stage: the perspective deck band from the passed tile, its 16-bit master and the
/// runtime luminance band with its ledger row.
fn build_band(ctx: &mut Ctx, scratch: &Path, tile: &Path, masters: Option<&Path>) -> Result<()> {
    if !tile.is_file() {
        return Err(tool_err(
            "f35_helmet_hmd",
            format!("passed tile missing: {}", tile.display()),
        ));
    }
    let out = scratch.join("band");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let params = band_params(&out, tile);
    let tile_bytes = crate::ctx::read(tile)?;
    let fp = fingerprint(&[BAND_BPY.as_bytes(), params.to_string().as_bytes(), &tile_bytes]);
    let beauty = out.join("deck_band.exr");
    let fp_path = out.join("deck_band.fp");
    if beauty.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender deck band (fresh)");
    } else {
        println!("  blender deck band ({BAND_W} x {BAND_H}, {SAMPLES} samples)");
        crate::blender::run(&ctx.paths, "f35_helmet_hmd_deck_band", BAND_BPY, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }
    let hdr = img::load_exr(&beauty)?.to_channels(3);
    let band = normalise(&hdr);
    let master = out.join("deck_band_master.png");
    img::save_png(&band, &master, true, false)?;
    if let Some(d) = masters {
        let dst_dir = d.join("blender");
        std::fs::create_dir_all(&dst_dir).map_err(|e| io_err(&dst_dir, e))?;
        for src in [&master, &beauty] {
            let dst = dst_dir.join(file_name(src));
            std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
            println!("    master {}", dst.display());
        }
    }
    let runtime = band.resize(RUNTIME_W, RUNTIME_H, false).to_channels(1);
    let tile_name = file_name(tile);
    ctx.image(
        "f35_helmet_hmd_deck_band",
        &format!("{DIR}/deck_band.png"),
        &runtime,
        Format::Png8,
        Spec::new(
            SET,
            "color",
            format!(
                "asset-forge f35_helmet_hmd: Blender Cycles {SAMPLES} spp, deck {} km from {} m, lens {LENS_MM} mm, \
                 tile {tile_name} ({TILE_M} m), extinction {EXTINCTION_M} m; horizon row {} of {RUNTIME_H}",
                DECK_HALF_M * 2.0 / 1000.0,
                CAM_HEIGHT_M,
                HORIZON_ROW as usize * RUNTIME_H / BAND_H as usize
            ),
            "F35HelmetHmd",
        )
        .qa("grey luminance, sRGB-encoded for near-black precision, normalised to p99.5 = 1; the dash tints it and caps it at 0.20 static"),
    )?;
    Ok(())
}

/// The Blender parameters for one band render.
fn band_params(out: &Path, tile: &Path) -> serde_json::Value {
    json!({
        "out": out.to_string_lossy(),
        "seed": 280_201,
        "tile": tile.to_string_lossy(),
        "w": BAND_W,
        "h": BAND_H,
        "horizon_row": HORIZON_ROW,
        "cam_height": CAM_HEIGHT_M,
        "lens": LENS_MM,
        "samples": SAMPLES,
        "deck_half": DECK_HALF_M,
        "tile_m": TILE_M,
        "tile_rot_deg": TILE_ROT_DEG,
        "extinction": EXTINCTION_M,
        "deck_emission": DECK_EMISSION,
        "horizon_glow": HORIZON_GLOW,
    })
}

/// Linear luminance of a linear RGB render, scaled so its 99.5th percentile is 1 and clipped.
fn normalise(hdr: &Img) -> Img {
    let mut lum: Vec<f32> = (0..hdr.h)
        .flat_map(|y| (0..hdr.w).map(move |x| (x, y)))
        .map(|(x, y)| 0.2126 * hdr.get(x, y, 0) + 0.7152 * hdr.get(x, y, 1) + 0.0722 * hdr.get(x, y, 2))
        .collect();
    let mut sorted = lum.clone();
    sorted.sort_by(f32::total_cmp);
    let p = sorted
        .get(((sorted.len() as f32) * 0.995) as usize)
        .copied()
        .unwrap_or(1.0)
        .max(1e-6);
    for v in &mut lum {
        *v = (*v / p).clamp(0.0, 1.0);
    }
    Img::from_fn(hdr.w, hdr.h, 3, |x, y| {
        let v = lum.get(y * hdr.w + x).copied().unwrap_or(0.0);
        [v, v, v, 1.0]
    })
}

/// A seamless top-down stratocumulus layout (sRGB grey, `size` px square): two periodic Worley
/// layers ([`CELLS_MAJOR`] and [`CELLS_MINOR`] cells per tile) sampled through a periodic fBm
/// domain warp, so the cells lose the grid's rows and columns and vary in size. Each cell is a
/// soft dome falling to a broad dark gap at its border (F2 - F1), with its own brightness (the
/// dimmest are thin cloud or open gaps), and periodic fBm puffs inside, so SDXL keeps a top-down
/// deck of rounded cloud cells, not cracked ground (round 2's reading).
fn cell_layout(size: usize, seed: u64) -> Img {
    use crate::procedural::fbm;
    let major = CellField::new(CELLS_MAJOR, seed);
    let minor = CellField::new(CELLS_MINOR, seed.wrapping_add(17));
    let n = size.max(1) as f32;
    Img::from_fn(size, size, 3, |x, y| {
        let (u, v) = ((x as f32 + 0.5) / n, (y as f32 + 0.5) / n);
        let wu = u + 0.07 * fbm(u, v, 3, 3, 0.5, seed.wrapping_add(41));
        let wv = v + 0.07 * fbm(u, v, 3, 3, 0.5, seed.wrapping_add(43));
        let (gap_a, tone_a) = major.at(wu, wv);
        let (gap_b, tone_b) = minor.at(wu + 0.013, wv - 0.009);
        let body_a = img::smoothstep(0.0, 0.55, gap_a) * img::smoothstep(0.35, 0.8, tone_a);
        let body_b = img::smoothstep(0.0, 0.5, gap_b) * img::smoothstep(0.3, 0.9, tone_b);
        let puffs = 0.5 + 0.5 * fbm(u, v, 24, 5, 0.6, seed.wrapping_add(31));
        let lum = (0.62 * body_a + 0.38 * body_b) * (0.55 + 0.45 * puffs);
        let s = encode_srgb(lum.clamp(0.0, 1.0));
        [s, s, s, 1.0]
    })
}

/// A periodic Worley field: one jittered point per cell of an `n` x `n` grid over the unit tile.
struct CellField {
    n: i64,
    seed: u64,
}

impl CellField {
    fn new(n: i64, seed: u64) -> Self {
        Self { n: n.max(1), seed }
    }

    /// The jittered point (in cell units) and the tone of cell (cx, cy), wrapped to the grid.
    fn point(&self, cx: i64, cy: i64) -> (f32, f32, f32) {
        let (wx, wy) = (cx.rem_euclid(self.n), cy.rem_euclid(self.n));
        let key = self.seed ^ ((wx as u64) << 20) ^ (wy as u64).wrapping_mul(0x9E37_79B9);
        let mut rng = crate::procedural::Rng::new(key);
        let jx = 0.05 + 0.9 * rng.f32();
        let jy = 0.05 + 0.9 * rng.f32();
        let tone = 0.3 + 0.7 * rng.f32();
        (cx as f32 + jx, cy as f32 + jy, tone)
    }

    /// At (u, v) in the unit tile: the gap F2 - F1 in cell units (0 on a lane) and the nearest
    /// cell's tone.
    fn at(&self, u: f32, v: f32) -> (f32, f32) {
        let (px, py) = (u * self.n as f32, v * self.n as f32);
        let (cx, cy) = (px.floor() as i64, py.floor() as i64);
        let (mut f1, mut f2, mut tone) = (f32::MAX, f32::MAX, 0.0);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (fx, fy, t) = self.point(cx + dx, cy + dy);
                let d = ((fx - px).powi(2) + (fy - py).powi(2)).sqrt();
                if d < f1 {
                    f2 = f1;
                    f1 = d;
                    tone = t;
                } else if d < f2 {
                    f2 = d;
                }
            }
        }
        (f2 - f1, tone)
    }
}

/// Linear to sRGB encoding of one value.
fn encode_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// The luminance of an sRGB image as grey (sRGB-encoded), so SDXL's colour speckle drops out.
fn grey(im: &Img) -> Img {
    Img::from_fn(im.w, im.h, 3, |x, y| {
        let s = encode_srgb(img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2)));
        [s, s, s, 1.0]
    })
}

/// Mean sRGB-decoded luminance of an image.
fn mean_luma(im: &Img) -> f32 {
    let n = (im.w * im.h).max(1) as f32;
    let mut s = 0.0;
    for y in 0..im.h {
        for x in 0..im.w {
            s += img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2));
        }
    }
    s / n
}

/// A short content fingerprint (FNV-1a 64 over the parts).
fn fingerprint(parts: &[&[u8]]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.iter() {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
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

/// The Blender body: a deck plane with the tile as emission, fading by view distance into a
/// faint horizon glow, a black sky, and a level camera whose horizon falls on `horizon_row`.
const BAND_BPY: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=0)
sc.render.resolution_x = int(ARGS['w'])
sc.render.resolution_y = int(ARGS['h'])
sc.render.resolution_percentage = 100
sc.render.film_transparent = False
sc.view_settings.view_transform = 'Standard'
sc.view_settings.look = 'None'
sc.render.image_settings.file_format = 'OPEN_EXR'
sc.render.image_settings.color_depth = '32'
sc.render.image_settings.color_mode = 'RGB'

world = bpy.data.worlds.new('night')
world.use_nodes = True
bg = world.node_tree.nodes.get('Background')
bg.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
bg.inputs['Strength'].default_value = 0.0
sc.world = world

half = float(ARGS['deck_half'])
bpy.ops.mesh.primitive_plane_add(size=2.0 * half, location=(0.0, 0.0, 0.0))
deck = bpy.context.active_object
deck.name = 'deck'
m = bpy.data.materials.new('deck')
m.use_nodes = True
nt = m.node_tree
for n in list(nt.nodes):
    nt.nodes.remove(n)
out = nt.nodes.new('ShaderNodeOutputMaterial')
emit = nt.nodes.new('ShaderNodeEmission')
geo = nt.nodes.new('ShaderNodeNewGeometry')
sep = nt.nodes.new('ShaderNodeSeparateXYZ')
uvm = nt.nodes.new('ShaderNodeMapping')
uvm.vector_type = 'POINT'
s = 1.0 / float(ARGS['tile_m'])
uvm.inputs['Scale'].default_value = (s, s, s)
uvm.inputs['Rotation'].default_value = (0.0, 0.0, math.radians(float(ARGS['tile_rot_deg'])))
tex = nt.nodes.new('ShaderNodeTexImage')
tex.image = bpy.data.images.load(ARGS['tile'])
tex.image.colorspace_settings.name = 'sRGB'
tex.extension = 'REPEAT'
tex.interpolation = 'Cubic'
cam_data = nt.nodes.new('ShaderNodeCameraData')
# fade = exp(-distance / extinction)
div = nt.nodes.new('ShaderNodeMath'); div.operation = 'DIVIDE'
div.inputs[1].default_value = float(ARGS['extinction'])
neg = nt.nodes.new('ShaderNodeMath'); neg.operation = 'MULTIPLY'
neg.inputs[1].default_value = -1.0
ex = nt.nodes.new('ShaderNodeMath'); ex.operation = 'EXPONENT'
inv = nt.nodes.new('ShaderNodeMath'); inv.operation = 'SUBTRACT'
inv.inputs[0].default_value = 1.0
# colour = tile * fade * deck_emission + (1 - fade) * horizon_glow
lum = nt.nodes.new('ShaderNodeRGBToBW')
near = nt.nodes.new('ShaderNodeMath'); near.operation = 'MULTIPLY'
k = nt.nodes.new('ShaderNodeMath'); k.operation = 'MULTIPLY'
k.inputs[1].default_value = float(ARGS['deck_emission'])
glow = nt.nodes.new('ShaderNodeMath'); glow.operation = 'MULTIPLY'
glow.inputs[1].default_value = float(ARGS['horizon_glow'])
add = nt.nodes.new('ShaderNodeMath'); add.operation = 'ADD'
L = nt.links
L.new(geo.outputs['Position'], uvm.inputs['Vector'])
L.new(uvm.outputs['Vector'], tex.inputs['Vector'])
L.new(tex.outputs['Color'], lum.inputs['Color'])
L.new(cam_data.outputs['View Distance'], div.inputs[0])
L.new(div.outputs[0], neg.inputs[0])
L.new(neg.outputs[0], ex.inputs[0])
L.new(ex.outputs[0], inv.inputs[1])
L.new(lum.outputs['Val'], near.inputs[0])
L.new(ex.outputs[0], near.inputs[1])
L.new(near.outputs[0], k.inputs[0])
L.new(inv.outputs[0], glow.inputs[0])
L.new(k.outputs[0], add.inputs[0])
L.new(glow.outputs[0], add.inputs[1])
L.new(add.outputs[0], emit.inputs['Strength'])
emit.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
L.new(emit.outputs['Emission'], out.inputs['Surface'])
deck.data.materials.append(m)

# A level camera; the horizon (pitch 0) falls on horizon_row by a vertical lens shift.
w = int(ARGS['w']); h = int(ARGS['h'])
cam = bpy.data.cameras.new('cam')
cam.lens = float(ARGS['lens'])
cam.sensor_fit = 'HORIZONTAL'
cam.sensor_width = 36.0
cam.clip_start = 1.0
cam.clip_end = 4.0 * half
# shift_y is in units of the larger side; the horizon sits at the centre with no shift, so move
# it up from the centre row to horizon_row.
cam.shift_y = -((h * 0.5 - float(ARGS['horizon_row'])) / float(max(w, h)))
co = bpy.data.objects.new('cam', cam)
sc.collection.objects.link(co)
co.location = (0.0, 0.0, float(ARGS['cam_height']))
co.rotation_euler = Euler((math.radians(90.0), 0.0, 0.0), 'XYZ')
sc.camera = co

sc.render.filepath = os.path.join(OUT, 'deck_band.exr')
bpy.ops.render.render(write_still=True)
log('wrote', sc.render.filepath)
print('FORGE-OK')
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_have_distinct_names_and_seeds() {
        assert_ne!(DECK[0].recipe.name, DECK[1].recipe.name);
        assert_ne!(DECK[0].recipe.seed, DECK[1].recipe.seed);
        for t in &DECK {
            assert!(t.recipe.name.starts_with("f35_helmet_hmd_cloud_deck_"));
        }
    }

    #[test]
    fn prompt_asks_for_top_down_greyscale_deck_and_rejects_scene_and_tint() {
        assert!(DECK_PROMPT.contains("straight down"));
        assert!(DECK_PROMPT.contains("greyscale"));
        for word in ["horizon", "city lights", "map", "green", "tint", "symbols"] {
            assert!(DECK_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn no_band_before_a_tile_passes() {
        assert!(PASSED_TILE.is_none_or(|t| DECK.iter().any(|d| d.recipe.name == t)));
    }

    #[test]
    fn normalise_maps_p995_to_one() {
        let im = Img::from_fn(100, 10, 3, |x, _| {
            let v = x as f32 / 99.0 * 4.0;
            [v, v, v, 1.0]
        });
        let n = normalise(&im);
        assert!((n.get(99, 0, 0) - 1.0).abs() < 1e-6);
        assert!(n.get(0, 0, 0).abs() < 1e-6);
        assert!(n.get(50, 0, 0) > 0.4 && n.get(50, 0, 0) < 0.6);
    }

    #[test]
    fn fingerprint_changes_with_any_part() {
        assert_ne!(fingerprint(&[b"a", b"b"]), fingerprint(&[b"ab"]));
        assert_eq!(fingerprint(&[b"x"]), fingerprint(&[b"x"]));
    }

    #[test]
    fn cell_layout_tiles_seamlessly_and_has_lanes_and_cells() {
        for field in [CellField::new(CELLS_MAJOR, 7), CellField::new(CELLS_MINOR, 24)] {
            for i in 0..64 {
                let t = i as f32 / 64.0;
                let (a, b) = (field.at(0.0, t), field.at(1.0, t));
                assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-6, "u seam at {t}");
                let (a, b) = (field.at(t, 0.0), field.at(t, 1.0));
                assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-6, "v seam at {t}");
            }
        }
        let im = cell_layout(256, 7);
        let (mut lo, mut hi) = (1.0f32, 0.0f32);
        for y in 0..256 {
            for x in 0..256 {
                lo = lo.min(im.get(x, y, 0));
                hi = hi.max(im.get(x, y, 0));
            }
        }
        assert!(lo < 0.1 && hi > 0.6, "range {lo}..{hi}");
    }

    #[test]
    fn grey_removes_colour() {
        let im = Img::from_fn(4, 1, 3, |x, _| [x as f32 / 3.0, 0.2, 0.9, 1.0]);
        let g = grey(&im);
        for x in 0..4 {
            assert!((g.get(x, 0, 0) - g.get(x, 0, 2)).abs() < 1e-6);
        }
    }
}
