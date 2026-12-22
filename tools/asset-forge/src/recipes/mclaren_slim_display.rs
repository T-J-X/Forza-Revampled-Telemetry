//! Folding driver's display, cockpit 4.1 and Track 4.2. All coordinates are 4K px at
//! the board origin. Each opening has its own measured cover and backing.
//! All rpm-dependent ink (including the wedge seats and the red end of the rim)
//! belongs to the live display. Nothing on the hardware assumes a particular engine.
//!
//! Run the set with --masters mclaren_slim_display. The optional --only look makes
//! rest-key proofs in scratch. It cannot replace any hardware master or kit sprite.

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::gate::Level;
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Light;
use crate::hero::ship::{self, Ship};
use crate::hero::{texture, Passes, Scene};
use crate::img;
use std::path::Path;

mod housing;
mod instruments;

use housing::Panel;

const DASH: &str = "mclaren_slim_display";
const DIR: &str = "assets/clusters/mclaren_slim_display";

struct Piece {
    stem: &'static str,
    what: &'static str,
    level: Level,
    scene: Scene,
}

fn stage(stem: &str, [x, y, w, h]: [f32; 4], ev: f32) -> Scene {
    let mut sc = Scene::new(&format!("{DASH}_42_{stem}"), Frame::rect(x, y, w, h).scaled(2.0));
    let span = w.max(h);
    sc.rig.exposure = ev;
    sc.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    sc.samples = 320;
    // The slopes reflect the room even on the side away from the hard key.
    for (name, az) in [("over", -90.), ("right", 0.), ("under", 90.), ("left", 180.)] {
        sc.rig
            .lights
            .push(Light::soft(name, az, 30., span * 2.2, span * 1.3, 0.30));
    }
    sc
}

fn plan(tile: &Path) -> Vec<Piece> {
    vec![
        housing::housing(Panel::Cockpit, tile),
        housing::housing(Panel::Track, tile),
        housing::housing(Panel::Strip, tile),
        housing::housing(Panel::Compact, tile),
        instruments::spear(false),
        instruments::spear(true),
    ]
}

fn ledger(rows: &[String]) -> String {
    format!(
        "# McLaren folding display hardware 4.2\n\n\
        Render with `asset-forge --masters mclaren_slim_display build --set mclaren_slim_display`. \
        The file names below use the dash's own folder under assets/clusters. \
        The straight-alpha, 16-bit originals are in masters/hero_mclaren_slim_display_42_<stem>/beauty_<key>.png. \
        The kit loads premultiplied runtime keys. Static hardware uses the standard film limits, with a 0.12 knee and 0.34 ceiling.\n\n\
        ## Upholstery\n\n\
        The 4096 px file masters/v42/alcantara_black.png and its 1024 px base are kept together. \
        The nap runs over the cockpit surround, the Track cheeks and sill, and beneath the folded cowl. \
        Cookbook alcantara_black, seed 61419, SDXL Base 1.0 and Refiner 1.0, 4x-UltraSharp. \
        CreativeML Open RAIL++-M. Both seams are repainted with the padded wrap and checked by tile-vet. \
        The 4.75 px carbon twill is geometric.\n\n\
        ## Plates and moving parts\n\n\
        | File | Type | Size | Disk | Method | Licence | Purpose |\n\
        |---|---|---|---|---|---|---|\n\
        {}\n",
        rows.join("\n")
    )
}

// Keep the proof and runtime under the same highlight curve. Never lift a plate
// after rendering. In particular there is no extra gain on the dark lacquer.
const KNEE: (f32, f32) = (0.12, 0.34);

fn proof(scene: &Scene, paths: &crate::paths::Paths, folder: &Path, level: Level) -> Result<()> {
    let out = scene.render(paths, folder)?;
    let mut im = img::box_down(&img::load(&out.beauty[0])?, 2);
    if level == Level::Normal {
        img::cap_highlights(&mut im, KNEE.0, KNEE.1);
    }
    img::dither_8bit(&mut im, 0);
    img::save_png(&im, &folder.join("one.png"), false, true)?;
    Ok(())
}

/// The actual shoulder at two pixels per unit, with the production light rig
/// still aimed at the whole cowl. Only the camera window changes. Compare the
/// nine combinations of exposure and key size with photo 05 and the film.
fn shoulder(scene: &mut Scene, paths: &crate::paths::Paths, folder: &Path) -> Result<()> {
    let name = scene.name.clone();
    let size = scene.rig.lights[0].size;
    scene.frame = Frame::rect(-730., 54., 260., 146.).scaled(2.);
    for (row, ev) in [-4.0, -4.5, -4.75].into_iter().enumerate() {
        for (col, width) in [0.70, 1.0, 1.35].into_iter().enumerate() {
            let n = 1 + row * 3 + col;
            scene.rig.exposure = ev;
            scene.rig.lights[0].size = size.map(|x| x * width);
            scene.name = format!("{name}_{n}");
            println!("  shoulder {n}: exposure {ev:.2}, key width {width:.2}");
            proof(scene, paths, &folder.join(format!("shoulder_{n}")), Level::Normal)?;
        }
    }
    Ok(())
}

/// Render the two cockpit sizes, the two folding faces and the two needles.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let selection = ctx.only.as_deref();
    let look = selection == Some("look");
    let scratch = ctx.scratch(DASH)?;
    let base = match &ctx.paths.masters {
        Some(dir) => dir.clone(),
        None => crate::lane::masters_dir(DASH)?,
    };
    let folder = base.join("v42");
    let material = texture::recipe("alcantara_black").ok_or_else(|| tool_err("McLaren", "missing Alcantara recipe"))?;
    let tile = texture::make_texture(&ctx.paths, &material, 4096, &folder)?;
    if !tile.is_file() || !folder.join("alcantara_black_base.png").is_file() {
        return Err(tool_err("McLaren", "the 4K nap and its SDXL base must stay together"));
    }
    if selection == Some("nap") {
        return Ok(());
    }
    let parts = plan(&tile);
    if let Some(one) = selection {
        if !look && !parts.iter().any(|j| j.stem == one) {
            return Err(tool_err("McLaren", format!("unknown piece {one}")));
        }
    }
    let mut rows = Vec::new();
    let dir = ctx.abs(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    for Piece {
        stem,
        what,
        level,
        mut scene,
    } in parts
    {
        if !look && selection.is_some_and(|s| s != stem) {
            continue;
        }
        if look {
            scene.name.push_str("_look");
            scene.passes = Passes::BEAUTY;
            scene.samples = 40;
            let mut paths = ctx.paths.clone();
            paths.masters = None;
            let test = scratch.join("look42").join(stem);
            proof(&scene, &paths, &test, level)?;
            if stem == "cowl" {
                shoulder(&mut scene, &paths, &test)?;
            }
        } else {
            let out = scene.render(&ctx.paths, &scratch.join("42").join(stem))?;
            let mut s = Ship::new(DASH, stem, what).level(level);
            if level == Level::Normal {
                s.roll_off = Some(KNEE);
            }
            rows.extend(ship::ship(ctx, &scene, &out, &s)?);
        }
    }
    if selection.is_none() {
        img::write_file(&dir.join("ASSETS.md"), ledger(&rows).as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_and_light_keys_match_the_four_windows_and_two_pointers() {
        let parts = plan(Path::new("nap.png"));
        let expected = [
            ("binnacle", [-720., -280., 1440., 560.], 10, 3),
            ("track", [-740., -200., 1480., 400.], 9, 3),
            ("cowl", [-740., 52., 1480., 148.], 3, 3),
            ("compact", [-600., -270., 1200., 540.], 5, 3),
            ("spear", [-14., -249., 28., 146.], 1, 8),
            ("short", [-14., -251., 28., 113.], 1, 8),
        ];
        assert_eq!(parts.len(), expected.len());
        for (piece, (name, rect, count, keys)) in parts.into_iter().zip(expected) {
            let sc = piece.scene;
            let f = sc.frame;
            assert_eq!(piece.stem, name);
            assert_eq!([f.x, f.y, f.w, f.h], rect);
            assert_eq!(f.scale, 2.);
            assert!(sc.passes.beauty && sc.passes.swing);
            assert_eq!(sc.parts.len(), count);
            assert_eq!(sc.rigs().len(), keys);
            assert_eq!(
                piece.level,
                if matches!(name, "spear" | "short") {
                    Level::Live
                } else {
                    Level::Normal
                }
            );
            if piece.level == Level::Normal {
                assert!(sc.rig.exposure <= -4.0);
            }
            assert_eq!(sc.name, format!("{DASH}_42_{name}"));
            for p in &sc.parts {
                if let crate::hero::part::Shape::Mesh(m) = &p.shape {
                    assert!(m.mats.iter().all(|&i| usize::from(i) < p.mats.len()));
                    assert_eq!(m.mats.len(), m.faces.len());
                    for &[x, y, z] in &m.verts {
                        assert!(x.is_finite() && y.is_finite() && z.is_finite());
                        assert!((f.x..=f.x + f.w).contains(&(x + p.at[0])));
                        assert!((f.y..=f.y + f.h).contains(&(y + p.at[1])));
                    }
                }
            }
        }
    }

    #[test]
    fn static_hardware_has_no_baked_rev_or_limiter_light() {
        for piece in plan(Path::new("nap.png")) {
            if piece.level != Level::Live {
                for m in piece.scene.materials() {
                    assert!(!matches!(m.v["kind"].as_str(), Some("emissive" | "lume" | "led_cap")));
                    assert_eq!(m.v.get("emit_strength").and_then(|s| s.as_f64()).unwrap_or(0.), 0.);
                }
            }
        }
    }

    #[test]
    fn materials_keep_the_reference_tow_pitch_and_the_same_nap_on_both_panels() {
        let file = Path::new("alcantara_black.png");
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            let sc = housing::housing(panel, file).scene;
            let mat = &sc.parts[0].mats;
            assert_eq!(mat[0].v["kind"], "carbon");
            assert_eq!(mat[0].v["tow"], 4.75);
            assert_eq!(mat[0].v["floats"], 1.);
            assert_eq!(mat[1].v["texture"], "alcantara_black.png");
            assert!(mat[1].v["rough"].as_f64().unwrap_or_default() > 0.9);
            assert_eq!(mat[1].v["sheen"], 1.);
            assert!(mat[2].v["rough"].as_f64().is_some_and(|r| r < 0.2));
        }
    }

    #[test]
    fn ledger_links_the_actual_upholstery_and_every_generated_row() {
        let tile = texture::recipe("alcantara_black").expect("upholstery recipe");
        let md = ledger(&["| track_k0.png |".into(), "| spear_k7.png |".into()]);
        for field in [
            "masters/v42/alcantara_black.png",
            "track_k0.png",
            "spear_k7.png",
            "4096",
            "1024",
            &tile.seed.to_string(),
        ] {
            assert!(md.contains(field), "missing {field}");
        }
    }
}
