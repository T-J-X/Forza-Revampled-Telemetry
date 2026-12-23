//! Folding driver's display, cockpit 4.1 and Track 4.2. All coordinates are 4K px at
//! the board origin. Each opening has its own measured cover and backing.
//! All rpm-dependent ink (including the wedge seats and the red end of the rim)
//! belongs to the live display. Nothing on the hardware assumes a particular engine.
//!
//! Run the set with --masters mclaren_slim_display. The optional --only look makes
//! rest-key proofs in scratch. Use --only rim-look for the four seats alone.
//! Neither proof replaces a hardware master or a kit sprite.

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::gate::Level;
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::ship::{self, Ship};
use crate::hero::{texture, Passes, Scene};
use crate::img;
use std::path::Path;

mod housing;
mod instruments;

use housing::Panel;

const DASH: &str = "mclaren_slim_display";
const DIR: &str = "assets/clusters/mclaren_slim_display";

// Each of the 24 static production keys has room for 1.5 EV at the film limits.
// Match the study in linear light and leave the eight views of each live pointer alone.
const DAYLIGHT: f32 = 1.5;

fn output(stem: &'static str, what: &'static str, level: Level) -> Ship<'static> {
    let spec = Ship::new(DASH, stem, what).level(level);
    if level == Level::Normal {
        spec.film().gain(DAYLIGHT)
    } else {
        spec
    }
}

struct Piece {
    stem: &'static str,
    what: &'static str,
    level: Level,
    scene: Scene,
}

fn stage(stem: &str, [x, y, w, h]: [f32; 4]) -> Scene {
    let mut sc = Scene::new(&format!("{DASH}_42_{stem}"), Frame::rect(x, y, w, h).scaled(2.0));
    let span = w.max(h);
    let [cx, cy] = sc.frame.centre();
    sc.rig = Rig::film(span).at(cx, cy, 0.);
    // The camera stays parallel. The driver's eye puts a different part
    // of the room into each patch of glass while keeping the printed fit.
    sc.eye = Some([cx, cy - 280., 2_400.]);
    sc.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    sc.samples = 320;
    sc
}

/// The polished coat follows the shape of the light source. Use long,
/// feathered sources on the folded rail, two above the cheeks and two
/// weaker ones along the sill. Only the material beneath them is woven.
/// This is a room reflected by the clear coat, never a screen layer.
fn folded_room() -> img::Img {
    img::Img::from_fn(1024, 512, 3, |i, j| {
        let lon = ((i as f32 + 0.5) / 1024. - 0.5) * std::f32::consts::TAU;
        let lat = (0.5 - (j as f32 + 0.5) / 512.) * std::f32::consts::PI;
        let (s, c) = lat.sin_cos();
        // Project a direction onto each light's tangent plane. There
        // is no longitude discontinuity at either end of the image.
        let softbox = |az: f32, el: f32, half_w: f32, half_h: f32, twist: f32| {
            let (sa, ca) = (lon - az.to_radians()).sin_cos();
            let (se, ce) = el.to_radians().sin_cos();
            let z = s * se + c * ce * ca;
            if z <= 0. {
                return 0.;
            }
            let (st, ct) = twist.to_radians().sin_cos();
            let (u, v) = (c * sa, s * ce - c * ca * se);
            let x = (u * ct + v * st) / (z * half_w.to_radians().tan());
            let y = (v * ct - u * st) / (z * half_h.to_radians().tan());
            (-(x.powi(4) + y * y)).exp()
        };
        let k = 0.0008
            + 0.74 * softbox(17., 61., 17., 6., -18.)
            + 0.88 * softbox(-23., 46., 19., 5., -39.)
            + 0.34 * softbox(-83., 57., 14., 5., -8.)
            + 0.24 * softbox(38., 36., 15., 3., -6.);
        [k * 0.98, k * 0.99, k, 1.]
    })
}

fn folded(mut piece: Piece, room: &Path) -> Piece {
    piece.scene.rig = piece.scene.rig.with_env(room);
    piece.scene.rig.hdri = 74.;
    piece
}

fn plan(tile: &Path, room: &Path) -> Vec<Piece> {
    vec![
        housing::housing(Panel::Cockpit, tile),
        housing::housing(Panel::Track, tile),
        folded(housing::housing(Panel::Strip, tile), room),
        housing::housing(Panel::Compact, tile),
        housing::rim(Panel::Cockpit),
        housing::rim(Panel::Track),
        folded(housing::rim(Panel::Strip), room),
        housing::rim(Panel::Compact),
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
        The kit loads premultiplied runtime keys. The daylight keys add 1.5 stops to the master in linear light, \
        with a 0.12 knee and 0.34 ceiling. The two pointers keep their rendered exposure.\n\n\
        The four _rim sets retain the glass, black backing and bezel in register with the dressed sets. \
        Only the upholstered sets carry the moulded outer trim and the Track hinges.\n\n\
        ## Upholstery\n\n\
        The 4096 px file masters/v42/alcantara_black.png and its 1024 px base are kept together. \
        The nap runs over the cockpit surround, the Track cheeks and sill, and beneath the folded cowl. \
        Cookbook alcantara_black, seed 61419, SDXL Base 1.0 and Refiner 1.0, 4x-UltraSharp. \
        CreativeML Open RAIL++-M. Both seams are repainted with the padded wrap and checked by tile-vet. \
        The 4.75 px carbon twill is geometric. The folded cover and its bare seat share a \
        1024 by 512 procedural studio light, projected on the clear coat.\n\n\
        ## Plates and moving parts\n\n\
        | File | Type | Size | Disk | Method | Licence | Purpose |\n\
        |---|---|---|---|---|---|---|\n\
        {}\n",
        rows.join("\n")
    )
}

fn proof(scene: &Scene, paths: &crate::paths::Paths, folder: &Path, level: Level) -> Result<()> {
    let out = scene.render(paths, folder)?;
    let master = img::load(&out.beauty[0])?;
    let im = if level == Level::Normal {
        ship::film(&master, 0)
    } else {
        let mut im = img::box_down(&master, 2);
        img::dither_8bit(&mut im, 0);
        im
    };
    img::save_png(&im, &folder.join("one.png"), false, true)?;
    Ok(())
}

/// The actual shoulder at two pixels per unit, with the production light rig
/// still aimed at the whole cowl. Only the camera window changes. Compare the
/// nine material pairings at fixed exposure with photo 05 and the film.
fn shoulder(scene: &mut Scene, paths: &crate::paths::Paths, folder: &Path) -> Result<()> {
    let name = scene.name.clone();
    scene.frame = Frame::rect(-730., 54., 260., 146.).scaled(2.);
    for (row, twill) in [0.21_f32, 0.29, 0.37].into_iter().enumerate() {
        for (col, land) in [0.24_f32, 0.33, 0.42].into_iter().enumerate() {
            let n = 1 + row * 3 + col;
            let finishes = &mut scene.parts[0].mats;
            finishes[0] = finishes[0].clone().rough(twill);
            finishes[3] = finishes[3].clone().rough(land);
            scene.name = format!("{name}_{n}");
            println!("  shoulder {n}: twill {twill:.2}, gunmetal land {land:.2}");
            proof(scene, paths, &folder.join(format!("shoulder_{n}")), Level::Normal)?;
        }
    }
    Ok(())
}

/// Render the two cockpit sizes, the two folding faces and the two needles.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let selection = ctx.only.as_deref();
    let rim_look = selection == Some("rim-look");
    let look = rim_look || selection == Some("look");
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
    let room = scratch.join("strip-room.png");
    if matches!(selection, None | Some("look" | "rim-look" | "cowl" | "cowl_rim")) {
        img::save_png(&folded_room(), &room, true, true)?;
    }
    let parts = plan(&tile, &room);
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
            if stem.ends_with("_rim") != rim_look {
                continue;
            }
            scene.name.push_str("_look");
            scene.passes = Passes::BEAUTY;
            // Preview the daylight at film exposure. Keep the needle's
            // calibrated lamp and all production masters at -4.5 EV.
            if level == Level::Normal {
                scene.rig.exposure += DAYLIGHT;
            }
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
            let s = output(stem, what, level);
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
        let parts = plan(Path::new("nap.png"), Path::new("strip-room.png"));
        let expected = [
            ("binnacle", [-720., -280., 1440., 560.], 10, 3),
            ("track", [-740., -200., 1480., 400.], 9, 3),
            ("cowl", [-740., 52., 1480., 148.], 3, 3),
            ("compact", [-600., -270., 1200., 540.], 5, 3),
            ("binnacle_rim", [-720., -280., 1440., 560.], 10, 3),
            ("track_rim", [-740., -200., 1480., 400.], 3, 3),
            ("cowl_rim", [-740., 52., 1480., 148.], 3, 3),
            ("compact_rim", [-600., -270., 1200., 540.], 5, 3),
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
            let settings = output(piece.stem, piece.what, piece.level);
            assert_eq!(settings.gain, if piece.level == Level::Normal { 1.5 } else { 0.0 });
            if piece.level == Level::Normal {
                assert_eq!(settings.roll_off, Some(ship::FILM_KNEE));
            }
            let [x, y] = f.centre();
            let studio = Rig::film(f.w.max(f.h)).at(x, y, 0.);
            assert_eq!(sc.rig.target, studio.target);
            assert_eq!(sc.rig.exposure, studio.exposure);
            if piece.level == Level::Live {
                assert_eq!(sc.rig, studio);
                assert_eq!(sc.swing, [-90., -45., 0., 45., 90., 135., 180.]);
            }
            assert_eq!(sc.eye, Some([x, y - 280., 2_400.]));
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
    fn housing_and_bare_seat_share_the_sweep_and_keep_their_own_lamp_sizes() {
        let file = Path::new("nap.png");
        for (panel, key, power, width, overhead) in [
            (Panel::Cockpit, -135., 5.7, 0.97, -49.),
            (Panel::Compact, -135., 5.7, 0.97, -49.),
            (Panel::Track, -151., 4.25, 1.33, -139.),
            (Panel::Strip, -146., 3.76, 2.30, -139.),
        ] {
            let scene = housing::housing(panel, file).scene;
            let room = scene.rigs();
            assert_eq!(room, housing::rim(panel).scene.rigs());
            assert_eq!(room.len(), 3);
            let span = scene.frame.w;
            let reference = Rig::film(span);
            for (rig, turn) in room.iter().zip([0., -12., 12.]) {
                assert_eq!(rig.hdri_rot, reference.hdri_rot + turn);
                assert_eq!(rig.lights.len(), reference.lights.len());
                for (light, source) in rig.lights.iter().zip(&reference.lights) {
                    assert_eq!(light.name, source.name);
                    assert_eq!(light.color, source.color);
                    assert!(light.power > 0. && light.dist > span);
                    assert!(light.size.iter().all(|&value| value > 0.));
                }
                assert_eq!(rig.lights[0].name, "key");
                assert_eq!(rig.lights[0].az, key + turn);
                assert_eq!(rig.lights[0].power, power);
                assert_eq!(rig.lights[0].size[0], width * span);
                let strip = rig.lights.iter().find(|l| l.name == "sky2").unwrap();
                assert_eq!(strip.az, overhead + turn);
            }
        }
    }

    #[test]
    fn folded_light_has_two_soft_shoulders_and_a_dark_floor() {
        let room = folded_room();
        assert_eq!((room.w, room.h, room.c), (1024, 512, 3));
        assert!(room.data.iter().all(|&v| (0.0..=1.0).contains(&v)));
        let light = |az: f32, el: f32| {
            let x = ((0.5 + az / 360.) * room.w as f32) as usize;
            let y = ((0.5 - el / 180.) * room.h as f32) as usize;
            room.data[(y * room.w + x) * 3 + 1]
        };
        for (az, el) in [(17., 61.), (-23., 46.)] {
            let peak = light(az, el);
            let edge = light(az, el + 6.);
            assert!(peak > 0.7 && edge < peak && edge > 0.05);
        }
        assert!(light(0., 0.) < 0.001);
        for row in room.data.chunks_exact(room.w * 3) {
            assert!((row[0] - row[row.len() - 3]).abs() < 0.0001);
        }
    }

    #[test]
    fn only_the_two_folded_faces_reflect_the_extra_window() {
        let room = Path::new("strip-room.png");
        let pieces = plan(Path::new("nap.png"), room);
        let mut pair = Vec::new();
        for piece in &pieces {
            if matches!(piece.stem, "cowl" | "cowl_rim") {
                for key in piece.scene.rigs() {
                    assert_eq!(key.env.as_deref(), Some(room));
                    assert_eq!(key.hdri, 74.);
                }
                pair.push(piece.scene.rigs());
            } else {
                assert!(piece.scene.rig.env.is_none());
            }
        }
        assert_eq!(pair.len(), 2);
        assert_eq!(pair[0], pair[1]);
    }

    #[test]
    fn static_hardware_has_no_baked_rev_or_limiter_light() {
        for piece in plan(Path::new("nap.png"), Path::new("strip-room.png")) {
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
            assert_eq!(mat[1].v["tile_px"], 1460.);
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
