//! EvaBioSync bespoke assets (`assets/clusters/eva_bio_sync/`), set `eva_bio_sync`.
//!
//! The dash's asset order (ComfyUI first, Blender last), from the board that passed round 3
//! (`D:\FH6\dashes\eva_bio_sync\boards\r3_*.png`) and `RESEARCH.md` §8 and §11.5:
//!
//! 1. **ComfyUI:** `confluent_culture_defocus`, the depth behind the wings: a seamless greyscale
//!    4096² plate of an out-of-focus phase-contrast cell monolayer (cobblestone cells with bright
//!    halos). Two seeds, masters only, for the 1:1 vet; the dash tints it to at most 6 %
//!    luminance. It must read apart from NeuralCyberSynapse's neuropil (fibres), so the prompt
//!    rejects every fibre, branch and filament.
//! 2. **Blender:** one wing cell of expanded aluminium honeycomb seen face-on (44 px corner to
//!    corner, flat-top, 1 px foil walls with the bonded-node pair doubled to 2 px, a dark
//!    cavity), off and lit (a domed culture-gel pillow in the cavity, lit from inside with a hot
//!    nucleus); the 300 px pointy-top gear capsule (a machined hexagonal bezel, polished outer
//!    chamfer and a polished inner lip at inset 8, a smoked face under 20 % luminance); and the
//!    36 px round shift lamp with a raised rim (board round 2), off and on. Every sprite is
//!    rendered neutral, so the kit tints it, at the rest key and the two G-swing keys.
//!
//! The hexagon geometry is the hero library's shared [`hex_sweep`] (added for this dash; one
//! hexagon set serves RevueltoCorsa too).
//!
//! `cargo run --release -p asset-forge -- --lane local --masters eva_bio_sync build --set eva_bio_sync`
//! (hold the local GPU lock). `--only culture`, `--only cell`, `--only capsule` or `--only lamp`
//! builds one group. Every job is cached by its fingerprint, so a rebuild with nothing changed
//! uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{hex_sweep, Mesh};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::f32::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/eva_bio_sync";
/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "eva_bio_sync";
/// Image px per 4K px of every Blender render; the runtime files are box-filtered back to 1:1.
const MASTER_SCALE: f32 = 4.0;
/// Light power: the sprites are static parts, so the unlit ones stay under the 0.20 cap.
const POWER: f32 = 0.45;
/// Cycles samples per key.
const SAMPLES: u32 = 192;

/// Wing cell circumradius (4K px): 44 corner to corner (`RESEARCH.md` §11.5).
const CELL_R: f32 = 22.0;
/// Foil wall thickness (px) and the bonded-node pair's factor (two foils).
const FOIL: f32 = 1.0;
const NODE_DOUBLE: f32 = 2.0;
/// Foil wall height (px): enough for the cavity to fall into shadow at the walls.
const WALL_H: f32 = 9.0;
/// The foil's base colour (linear).
const FOIL_BASE: [f32; 3] = [0.42, 0.425, 0.43];
/// Culture-gel pillow: rim and crown height (px) and its glow when lit (low enough that the hot
/// centre stays under white: render 1 at 1.6 clipped 924 of 1348 px).
const GEL_RIM_Z: f32 = 1.0;
const GEL_CROWN_Z: f32 = 5.5;
const GEL_GLOW: f32 = 0.6;

/// Gear capsule circumradius (px): 300 corner to corner, pointy-top.
const CAPSULE_R: f32 = 150.0;
/// Inset of the inner lip (px), as the board.
const LIP_INSET: f32 = 8.0;
/// Roughness of the polished chamfer and lip (a mirror at 0.05 clipped a white line).
const CAPSULE_LIP_ROUGH: f32 = 0.16;

/// Shift lamp: lens radius and the rim's outer radius (px), 36 px across the rim.
const LAMP_LENS_R: f32 = 14.5;
const LAMP_RIM_R: f32 = 18.0;
/// The lit lens's glow, under white for the same reason (render 1 at 2.2 clipped 632 of 1068 px).
const LAMP_GLOW: f32 = 0.8;

/// Size of each culture-plate candidate (px).
const CULTURE_SIZE: usize = 4096;

/// The culture plate's prompt: material only, a cobblestone monolayer, greyscale, no figure.
/// Render 1: at the default magnification the cells came out about 800 px across in the 4096
/// master, too large for the seam repaint to blend (seam score 13.4), or as raised pebbles; so
/// the prompt asks for a low-power field of hundreds of small, flat cells.
const CULTURE_PROMPT: &str = "low magnification 10x phase contrast microscope photograph of a \
    confluent monolayer of hundreds of small epithelial cells, tightly packed cobblestone polygonal \
    cells of similar size, each outlined by a soft bright phase halo, faint round nuclei, flat thin \
    cell layer on glass, slightly out of focus, monochrome greyscale, flat even illumination filling \
    the whole frame, orthographic top-down, seamless tileable texture";

/// What the culture plate rejects: NeuralCyberSynapse's neuropil, stains, any figure, and the
/// pebble relief of render 1's seed a.
const CULTURE_NEGATIVE: &str = "neurons, dendrites, axons, fibres, filaments, branches, network, \
    tree, threads, strands, fluorescent stain, colour, green, red, blue, purple, magenta, petri dish \
    rim, well edge, circle, vignette, scale bar, hexagon, honeycomb, grid, painterly, cartoon, \
    pebbles, stones, rocks, gravel, beads, droplets, bubbles, embossed, relief, 3d render, \
    large cells, close-up";

/// The candidates: one prompt, two seeds, so the 1:1 vet has a choice.
const CULTURE: [Recipe; 2] = [
    Recipe {
        name: "eva_bio_sync_confluent_culture_defocus_a",
        prompt: CULTURE_PROMPT,
        negative: CULTURE_NEGATIVE,
        seed: 640_101,
    },
    Recipe {
        name: "eva_bio_sync_confluent_culture_defocus_b",
        prompt: CULTURE_PROMPT,
        negative: CULTURE_NEGATIVE,
        seed: 640_102,
    },
];

/// Apothem of a hexagon of circumradius `r`.
fn apothem(r: f32) -> f32 {
    r * (PI / 6.0).cos()
}

/// The foil walls of one flat-top cell: 1 px foil, the top and bottom flats (sides 4 and 1, the
/// bonded nodes of an expanded core) two foils thick, `WALL_H` tall.
fn cell_walls() -> Mesh {
    let a = apothem(CELL_R);
    let scale = [1.0, NODE_DOUBLE, 1.0, 1.0, NODE_DOUBLE, 1.0];
    hex_sweep(
        a,
        true,
        scale,
        &[(0.0, 0.0, 0), (0.0, WALL_H, 0), (FOIL, WALL_H, 0), (FOIL, 0.0, 0)],
        false,
    )
}

/// The cavity floor: a flat hexagon filling the cell at z 0.
fn cell_floor() -> Mesh {
    let a = apothem(CELL_R);
    hex_sweep(a, true, [1.0; 6], &[(0.0, 0.0, 0), (a, 0.0, 0)], false)
}

/// The culture-gel pillow inside the walls: a smooth hexagonal dome from `GEL_RIM_Z` at the
/// walls to `GEL_CROWN_Z` at the centre.
fn gel_pillow() -> Mesh {
    let a = apothem(CELL_R) - FOIL * NODE_DOUBLE - 0.2;
    let mut profile = vec![(0.0, 0.0, 0)];
    let n = 10;
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let z = GEL_RIM_Z + (GEL_CROWN_Z - GEL_RIM_Z) * (t * PI * 0.5).sin();
        profile.push((a * t, z, 0));
    }
    hex_sweep(a, true, [1.0; 6], &profile, true)
}

/// The capsule bezel: outer wall, polished outer chamfer, bead-blasted top, polished inner lip
/// at inset [`LIP_INSET`], inner wall, then the smoked face to the centre.
/// Slots: 0 body, 1 polished, 2 face.
fn capsule_mesh() -> Mesh {
    let a = apothem(CAPSULE_R);
    let profile = [
        (0.0, 0.0, 0),
        (0.0, 9.0, 1),
        (1.5, 11.0, 0),
        (LIP_INSET - 1.5, 11.0, 1),
        (LIP_INSET, 9.0, 0),
        (LIP_INSET, 2.0, 2),
        (a, 2.0, 2),
    ];
    hex_sweep(a, false, [1.0; 6], &profile, false)
}

/// The foil: aluminium with a fine bead finish, dulled to a graphite alloy so the unlit cell's
/// brightest pixel stays under the 0.20 static cap (bright aluminium peaked at 0.29).
fn foil() -> Mat {
    mat::machined_alu().color(FOIL_BASE).named("eva_foil")
}

/// The cavity: near-black matte resin that takes no key.
fn cavity() -> Mat {
    mat::matte([0.012, 0.012, 0.013]).set("spec", 0.1).named("eva_cavity")
}

/// One wing cell, unlit or lit.
fn cell(lit: bool) -> Scene {
    let name = if lit { "eva_cell_lit" } else { "eva_cell_off" };
    let frame = Frame::square(0.0, 0.0, 48.0).scaled(MASTER_SCALE);
    let mut s = scene(name, frame);
    s.add(Part::mesh("cell_floor", [0.0, 0.0], 0.0, cell_floor(), vec![cavity()]));
    s.add(Part::mesh("cell_walls", [0.0, 0.0], 0.0, cell_walls(), vec![foil()]));
    if lit {
        let gel = mat::led_cap([1.0, 1.0, 1.0], GEL_GLOW)
            .set("radius", apothem(CELL_R) * 0.9)
            .named("eva_gel_lit");
        s.add(Part::mesh("cell_gel", [0.0, 0.0], 0.0, gel_pillow(), vec![gel]));
    }
    s
}

/// The gear capsule.
fn capsule() -> Scene {
    let frame = Frame::square(0.0, 0.0, 320.0).scaled(MASTER_SCALE);
    let mut s = scene("eva_capsule", frame);
    let body = mat::anodised([0.035, 0.038, 0.042]).named("eva_capsule_body");
    // Satin-polished, so the lip's glint rolls off instead of clipping to a white line.
    let polished = mat::polished(metal::CHROME)
        .rough(CAPSULE_LIP_ROUGH)
        .named("eva_capsule_polished");
    let face = mat::piano_black().rough(0.22).named("eva_capsule_face");
    s.add(Part::mesh(
        "capsule",
        [0.0, 0.0],
        0.0,
        capsule_mesh(),
        vec![body, polished, face],
    ));
    s
}

/// One shift lamp: a domed lens in a raised black-chrome rim.
fn lamp(on: bool) -> Scene {
    let name = if on { "eva_lamp_on" } else { "eva_lamp_off" };
    let frame = Frame::square(0.0, 0.0, 40.0).scaled(MASTER_SCALE);
    let mut s = scene(name, frame);
    let rim = mat::polished(metal::BLACK_CHROME).named("eva_lamp_rim");
    s.add(Part::ring(
        "lamp_rim",
        [0.0, 0.0],
        0.0,
        LAMP_LENS_R,
        LAMP_RIM_R,
        4.0,
        rim.clone(),
    ));
    let glow = if on { LAMP_GLOW } else { 0.0 };
    let lens = mat::led_cap([1.0, 1.0, 1.0], glow)
        .set("radius", LAMP_LENS_R)
        .named(if on { "eva_lamp_lens_on" } else { "eva_lamp_lens_off" });
    s.add(Part::dome(
        "lamp_lens",
        [0.0, 0.0],
        0.0,
        LAMP_LENS_R,
        4.0,
        1.0,
        [lens, rim],
    ));
    s
}

/// A sprite scene: rest key plus the two G-swing keys, beauty only.
fn scene(name: &str, frame: Frame) -> Scene {
    let mut s = Scene::new(name, frame);
    s.rig = s.rig.clone().power(POWER);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s
}

/// Every Blender sprite: group, stem, scene and what it is for.
fn sprites() -> Vec<(&'static str, &'static str, Scene, &'static str)> {
    vec![
        (
            "cell",
            "cell_off",
            cell(false),
            "an unlit wing cell: aluminium honeycomb foil round a dark cavity",
        ),
        (
            "cell",
            "cell_lit",
            cell(true),
            "a lit wing cell: the culture-gel pillow glowing in the cavity, tinted by the kit",
        ),
        (
            "capsule",
            "capsule",
            capsule(),
            "the 300 px gear capsule: machined hexagonal bezel, polished lip, smoked face",
        ),
        (
            "lamp",
            "lamp_off",
            lamp(false),
            "an unlit shift lamp: domed lens in a raised black-chrome rim",
        ),
        (
            "lamp",
            "lamp_on",
            lamp(true),
            "a lit shift lamp, tinted go / caution / shift by the kit",
        ),
    ]
}

/// Builds the culture-plate candidates and the Blender sprites, writes the runtime files, the
/// masters and their previews, and the dash's `ASSETS.md`.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let wants = |group: &str| {
        ctx.only
            .as_deref()
            .is_none_or(|o| group.contains(o) || o.contains(group))
    };
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok();
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut md = String::from(
        "# EvaBioSync assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane local --masters eva_bio_sync build --set eva_bio_sync` (recipe `tools/asset-forge/src/recipes/eva_bio_sync.rs`). Each sprite has three keys: `_0` rest, `_1` and `_2` the G-swing keys.\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );

    if wants("culture") {
        let tex_dir = scratch.join("textures");
        let preview_dir = scratch.join("previews");
        for d in [&tex_dir, &preview_dir] {
            std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
        }
        let comfy_masters = masters.as_ref().map(|d| d.join("comfyui"));
        if let Some(d) = &comfy_masters {
            std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
        }
        for r in &CULTURE {
            println!("  texture {} (seed {})", r.name, r.seed);
            let path = texture::make_texture(&ctx.paths, r, CULTURE_SIZE, &tex_dir)?;
            let im = img::load(&path)?.to_channels(3);
            println!(
                "    {}x{}, tile seam score {:.4}",
                im.w,
                im.h,
                img::tile_seam_score(&im)
            );
            let preview = write_preview(&im, &path, &preview_dir)?;
            if let Some(d) = &comfy_masters {
                for src in [&path, &preview] {
                    let dst = d.join(file_name(src));
                    std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                    println!("    master {}", dst.display());
                }
            }
        }
    }

    let blender_masters = masters.as_ref().map(|d| d.join("blender"));
    if let Some(d) = &blender_masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let mut n = 0;
    for (group, stem, scene, what) in &sprites() {
        if !wants(group) {
            continue;
        }
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let small = img::box_down(&img::load(beauty)?, k as usize);
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let _ = writeln!(
                md,
                "| `{name}` | {}x{} | {bytes} | blender:hero (eva_bio_sync::{stem}, Cycles {} samples, master {w}x{h}) | MIT (asset-forge) | {what} |",
                w / k,
                h / k,
                scene.samples,
            );
            if let Some(d) = &blender_masters {
                let dst = d.join(format!("{stem}_{i}_master.png"));
                std::fs::copy(beauty, &dst).map_err(|e| io_err(&dst, e))?;
            }
            n += 1;
        }
    }
    if n > 0 {
        img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
        println!("  wrote {DIR}/ ({n} runtime files + ASSETS.md)");
    }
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

    fn extent(m: &Mesh) -> (f32, f32) {
        let x = m.verts.iter().map(|v| v[0].abs()).fold(0.0, f32::max);
        let y = m.verts.iter().map(|v| v[1].abs()).fold(0.0, f32::max);
        (x, y)
    }

    #[test]
    fn the_cell_is_44_px_corner_to_corner_and_flat_top() {
        let (x, y) = extent(&cell_walls());
        assert!((x * 2.0 - 44.0).abs() < 1e-3, "corner to corner {}", x * 2.0);
        assert!((y * 2.0 - 38.105).abs() < 1e-2, "flat to flat {}", y * 2.0);
        // The gel sits inside the doubled walls.
        let (gx, gy) = extent(&gel_pillow());
        assert!(gx < x - FOIL && gy < y - FOIL * NODE_DOUBLE);
    }

    #[test]
    fn the_capsule_is_300_px_pointy_top_with_its_lip_at_inset_8() {
        let m = capsule_mesh();
        let (x, y) = extent(&m);
        assert!((y * 2.0 - 300.0).abs() < 1e-2, "corner to corner {}", y * 2.0);
        assert!((x * 2.0 - 259.81).abs() < 1e-2, "flat to flat {}", x * 2.0);
        // Three material slots, and every face has one.
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(m.mats.contains(&2) && m.mats.contains(&1));
    }

    #[test]
    fn every_sprite_scene_has_parts_and_three_keys() {
        for (_, stem, s, _) in sprites() {
            assert!(!s.parts.is_empty(), "{stem}");
            assert!(s.passes.swing, "{stem}");
            assert_eq!(s.rigs().len(), 3, "{stem}");
        }
    }

    #[test]
    fn the_culture_prompt_is_a_monolayer_and_rejects_the_neuropil() {
        assert_ne!(CULTURE[0].seed, CULTURE[1].seed);
        assert!(CULTURE_PROMPT.contains("monolayer") && CULTURE_PROMPT.contains("greyscale"));
        for word in [
            "neurons",
            "dendrites",
            "axons",
            "fibres",
            "branches",
            "colour",
            "pebbles",
        ] {
            assert!(CULTURE_NEGATIVE.contains(word), "{word}");
        }
    }
}
