//! `asset-forge hero-scrim <out_dir> [--texture <png>] [--tile <px>]`: the motorsport blanking
//! plate for the OEM scrim (TJX, 2026-12-09: a bolted race-team plate in forged carbon over the
//! car's own dials, shaped per car). Hero samples and an edge kit the scrim code can stretch to
//! any stencil shape, all under the hero rig with the lateral-G swing keys:
//!
//! - `plate_gloss`, `plate_frosted`: the sample plate (the default TwinPod cavity of
//!   `SCRIM-IDEAS` §2, padded: 520 × 264 px, corner radius 28) seated flush in a dark cowl
//!   behind a 4 px shadow gap, with countersunk titanium screws (gloss) or Dzus quarter-turn
//!   fasteners (frosted) at the corners.
//! - `body_gloss`, `body_frosted`: a seamless square of the plate's face (one texture tile).
//! - `edge_gloss`, `edge_frosted`: a straight edge, tileable along x, [`KIT_OUT`] px of cowl and
//!   gap above the plate's edge and [`KIT_IN`] px of plate below it; the code samples it by the
//!   stencil's signed distance.
//! - `corner_gloss`, `corner_frosted`: one rounded corner (radius [`CORNER_R`]) on the same
//!   cross-section, for 9-slicing a rounded rectangle.
//! - `screw_ti`, `dzus`: the two fasteners alone on transparent film.
//!
//! Static cap (A10): a flat clear coat mirrors what is straight above it, and a broad lobe
//! catches the 38° key (the Gt7CockpitPro rim-lip lesson), so the plate's face keeps the hero
//! rig's dim sky and the frosted coat stays at roughness [`FROST`]; the sidecar lists each
//! plate's luminance so a reviewer can check the cap.
use super::frame::Frame;
use super::geom::{Outline, Profile};
use super::mat::{self, metal, Mat};
use super::part::Part;
use super::{plate_stats, Passes, Scene};
use crate::error::{io_err, tool_err, Result};
use crate::img;
use crate::paths::Paths;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The sample plate (local px = 4K px): width, height, corner radius, thickness, edge bevel.
pub const PLATE: [f32; 2] = [520.0, 264.0];
/// The plate's corner radius.
pub const CORNER_R: f32 = 28.0;
const PLATE_T: f32 = 12.0;
/// A crisp machined edge: a small rounded chamfer, not a soft pillow.
const PLATE_BEVEL: f32 = 2.5;
/// The shadow gap round the plate, and the cowl's top (the plate stands 1.5 px proud of it).
const GAP: f32 = 4.0;
const COWL_T: f32 = 10.5;
/// The clear coat's roughness: gloss and frosted (satin).
const GLOSS: f32 = 0.02;
const FROST: f32 = 0.32;
/// The edge kit's cross-section: px of cowl and gap outside the plate's edge, and of plate inside.
pub const KIT_OUT: f32 = 16.0;
/// Px of plate inside the edge in the edge and corner sprites.
pub const KIT_IN: f32 = 48.0;
/// The edge strip's length (one texture tile, so it tiles along x).
const EDGE_LEN: f32 = 256.0;
/// The fasteners: inset from the plate's corner (along both axes) and head radius.
const FASTENER_INSET: f32 = 24.0;
const SCREW_R: f32 = 8.5;
const DZUS_R: f32 = 10.0;
/// Output px per local px: masters at 8x for the hero plate (4160 px wide), sprites likewise.
const SCALE: f32 = 8.0;
/// Cycles samples.
const SAMPLES: u32 = 256;
/// The cowl: very dark, slightly grained moulded plastic.
const COWL: [f32; 3] = [0.016, 0.016, 0.018];

// The fasteners and their cups sit inside the plate, clear of the rounded corners.
const _: () = {
    assert!(PLATE[0] * 0.5 - FASTENER_INSET + DZUS_R + 2.5 < PLATE[0] * 0.5);
    assert!(PLATE[1] * 0.5 - FASTENER_INSET + DZUS_R + 2.5 < PLATE[1] * 0.5);
    assert!(FASTENER_INSET > CORNER_R * 0.5);
};

/// Every scene `hero-scrim` renders, in order.
pub const SCENES: [&str; 10] = [
    "plate_gloss",
    "plate_frosted",
    "body_gloss",
    "body_frosted",
    "edge_gloss",
    "edge_frosted",
    "corner_gloss",
    "corner_frosted",
    "screw_ti",
    "dzus",
];

fn carbon(texture: &Path, tile: f32, coat_rough: f32, name: &str) -> Mat {
    mat::forged(&texture.to_string_lossy(), tile)
        .set("coat", 1.0)
        .set("coat_rough", coat_rough)
        .named(name)
}

fn cowl() -> Mat {
    mat::matte(COWL).rough(0.7).named("scrim_cowl")
}

fn gap() -> Mat {
    mat::matte([0.002, 0.002, 0.002]).named("scrim_gap")
}

fn titanium() -> Mat {
    mat::brushed(metal::TITANIUM)
        .rough(0.3)
        .set("finish", "spun")
        .named("scrim_ti_spun")
}

/// The plate, its gap and the cowl, for a plate of `w` x `h` centred on `c`; the cowl fills
/// `cowl` (x, y, w, h).
fn seat(s: &mut Scene, c: [f32; 2], w: f32, h: f32, face: &Mat, cowl_rect: [f32; 4]) {
    let [x, y, cw, ch] = cowl_rect;
    s.add(Part::extrude(
        "cowl",
        Outline::rrect(x + cw * 0.5, y + ch * 0.5, cw, ch, 0.0, 1),
        0.0,
        COWL_T,
        0.0,
        cowl(),
    ));
    s.add(Part::extrude(
        "gap",
        Outline::rrect(c[0], c[1], w + 2.0 * GAP, h + 2.0 * GAP, CORNER_R + GAP, 16),
        0.0,
        COWL_T + 0.05,
        0.0,
        gap(),
    ));
    s.add(Part::extrude(
        "plate",
        Outline::rrect(c[0], c[1], w, h, CORNER_R, 16),
        0.0,
        PLATE_T,
        PLATE_BEVEL,
        face.clone(),
    ));
}

/// A countersunk titanium screw, flush with a surface at height `top`, with a hex socket.
fn screw(s: &mut Scene, name: &str, at: [f32; 2], top: f32) {
    let head = Profile::new()
        .sharp(0.0, top + 0.4, 0)
        .round(SCREW_R * 0.8, top + 0.4, 0, 0.8)
        .round(SCREW_R, top, 0, 0.4)
        .sharp(SCREW_R * 0.55, top - 5.0, 0)
        .build();
    s.add(Part::lathe(&format!("{name}_head"), at, 0.0, head, vec![titanium()]));
    let hex: Vec<[f32; 2]> = (0..6)
        .map(|i| {
            let a = (30.0 + 60.0 * i as f32).to_radians();
            [at[0] + 3.4 * a.cos(), at[1] + 3.4 * a.sin()]
        })
        .collect();
    s.add(Part::extrude(
        &format!("{name}_socket"),
        Outline { points: hex },
        top - 0.6,
        1.1,
        0.0,
        gap(),
    ));
}

/// A Dzus quarter-turn fastener: a domed head with a straight slot in a flush spun receptacle.
fn dzus(s: &mut Scene, name: &str, at: [f32; 2], top: f32) {
    s.add(Part::ring(
        &format!("{name}_cup"),
        at,
        top - 0.6,
        DZUS_R - 0.5,
        DZUS_R + 2.5,
        0.8,
        titanium(),
    ));
    s.add(Part::dome(
        &format!("{name}_head"),
        at,
        top,
        DZUS_R,
        2.8,
        0.4,
        [titanium(), titanium()],
    ));
    s.add(Part::extrude(
        &format!("{name}_slot"),
        Outline::rrect(at[0], at[1], DZUS_R * 1.5, 2.0, 0.9, 4),
        top + 1.2,
        2.4,
        0.0,
        gap(),
    ));
}

/// Builds scene `name` with the forged-carbon texture `tex` at `tile` px per repeat, and a
/// one-line description.
fn scene(name: &str, tex: &Path, tile: f32) -> Option<(Scene, String)> {
    let (gloss, coat) = if name.ends_with("_frosted") {
        (false, FROST)
    } else {
        (true, GLOSS)
    };
    let finish = if gloss { "gloss" } else { "frosted" };
    let [pw, ph] = PLATE;
    let (s, what) = match name {
        "plate_gloss" | "plate_frosted" => {
            let fr = Frame::rect(-360.0, -200.0, 720.0, 400.0).scaled(SCALE);
            let mut s = Scene::new(name, fr);
            let face = carbon(tex, tile, coat, &format!("scrim_forged_{finish}"));
            seat(&mut s, [0.0, 0.0], pw, ph, &face, [fr.x, fr.y, fr.w, fr.h]);
            let (hx, hy) = (pw * 0.5 - FASTENER_INSET, ph * 0.5 - FASTENER_INSET);
            for (i, (sx, sy)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .into_iter()
                .enumerate()
            {
                let at = [sx * hx, sy * hy];
                if gloss {
                    screw(&mut s, &format!("screw{i}"), at, PLATE_T);
                } else {
                    dzus(&mut s, &format!("dzus{i}"), at, PLATE_T);
                }
            }
            let f = if gloss {
                "four countersunk spun-titanium screws with hex sockets"
            } else {
                "four Dzus quarter-turn fasteners in spun-titanium cups"
            };
            (
                s,
                format!("{pw} x {ph} px forged-carbon plate (corner r {CORNER_R}, {PLATE_T} px thick, {PLATE_BEVEL} px machined edge), {finish} clear coat (roughness {coat}), {GAP} px shadow gap, flush in a matte dark cowl; {f} inset {FASTENER_INSET} px"),
            )
        }
        "body_gloss" | "body_frosted" => {
            // One texture tile of plate face, nothing else: seamless when the texture is.
            let fr = Frame::rect(0.0, 0.0, tile, tile).scaled(SCALE * 512.0 / tile.max(1.0));
            let mut s = Scene::new(name, fr);
            let face = carbon(tex, tile, coat, &format!("scrim_forged_{finish}"))
                .set("origin_px", vec![-tile * 0.5, -tile * 0.5]);
            s.add(Part::extrude(
                "plate",
                Outline::rrect(tile * 0.5, tile * 0.5, tile * 3.0, tile * 3.0, 0.0, 1),
                0.0,
                PLATE_T,
                0.0,
                face,
            ));
            (
                s,
                format!(
                    "one {tile} px tile of the plate face, {finish} coat (roughness {coat}), flat, under the hero rig"
                ),
            )
        }
        "edge_gloss" | "edge_frosted" => {
            // The plate's top edge runs along y = 0; cowl above (y < 0), plate below.
            let fr = Frame::rect(0.0, -KIT_OUT, EDGE_LEN, KIT_OUT + KIT_IN).scaled(SCALE);
            let mut s = Scene::new(name, fr);
            let face = carbon(tex, EDGE_LEN, coat, &format!("scrim_forged_{finish}"))
                .set("origin_px", vec![-EDGE_LEN * 2.5, -EDGE_LEN]);
            // A plate far wider than the strip, so no corner shows; its centre is below.
            let (bw, bh) = (EDGE_LEN * 5.0, EDGE_LEN * 2.0);
            seat(
                &mut s,
                [EDGE_LEN * 0.5, bh * 0.5],
                bw,
                bh,
                &face,
                [-EDGE_LEN, -EDGE_LEN, EDGE_LEN * 3.0, EDGE_LEN * 3.0],
            );
            (s, format!("a straight plate edge, {EDGE_LEN} px long (one texture tile, so it tiles along x), {KIT_OUT} px of cowl and gap above and {KIT_IN} px of {finish} plate below"))
        }
        "corner_gloss" | "corner_frosted" => {
            let size = KIT_OUT + KIT_IN;
            let fr = Frame::rect(-KIT_OUT, -KIT_OUT, size, size).scaled(SCALE);
            let mut s = Scene::new(name, fr);
            let face = carbon(tex, tile, coat, &format!("scrim_forged_{finish}"));
            let b = tile * 2.0;
            seat(
                &mut s,
                [b * 0.5, b * 0.5],
                b,
                b,
                &face,
                [-tile, -tile, tile * 3.0, tile * 3.0],
            );
            (s, format!("the top-left corner of a plate (radius {CORNER_R} px), {KIT_OUT} px of cowl and gap outside and {KIT_IN} px of {finish} plate inside, for 9-slicing a rounded rectangle"))
        }
        "screw_ti" | "dzus" => {
            let fr = Frame::square(0.0, 0.0, 32.0).scaled(SCALE * 2.0);
            let mut s = Scene::new(name, fr);
            if name == "screw_ti" {
                screw(&mut s, "screw", [0.0, 0.0], 0.0);
            } else {
                dzus(&mut s, "dzus", [0.0, 0.0], 0.0);
            }
            (
                s,
                format!(
                    "the {} alone on transparent film, 32 px square at 16 output px per px",
                    if name == "dzus" {
                        "Dzus fastener"
                    } else {
                        "countersunk titanium screw"
                    }
                ),
            )
        }
        _ => return None,
    };
    Some((s, what))
}

/// Renders every scene into `<out_dir>/<scene>/` (beauty at the rest key and both swing keys),
/// copies the rest-key plate to `<out_dir>/<scene>.png` and writes `<out_dir>/<scene>.txt`.
pub fn run(paths: &Paths, out_dir: &Path, texture: Option<&Path>, tile: f32, only: Option<&str>) -> Result<()> {
    let tex: PathBuf = texture.map_or_else(|| PathBuf::from("missing_forged_carbon.png"), Path::to_path_buf);
    if !tex.is_file() {
        println!(
            "  no forged-carbon texture ({}): the plate falls back to the procedural twill",
            tex.display()
        );
    }
    std::fs::create_dir_all(out_dir).map_err(|e| io_err(out_dir, e))?;
    for name in SCENES.iter().filter(|n| only.is_none_or(|o| o == **n)) {
        let (mut s, what) =
            scene(name, &tex, tile).ok_or_else(|| tool_err("hero-scrim", format!("no scene {name}")))?;
        s.name = format!("scrim_{name}");
        s.samples = SAMPLES;
        s.passes = Passes::BEAUTY;
        let dir = out_dir.join(name);
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        let t0 = Instant::now();
        let r = s.render(paths, &dir)?;
        let secs = t0.elapsed().as_secs_f32();
        let plate = r
            .beauty
            .first()
            .ok_or_else(|| tool_err("hero-scrim", "no beauty plate"))?;
        let png = out_dir.join(format!("{name}.png"));
        std::fs::copy(plate, &png).map_err(|e| io_err(&png, e))?;
        let mut stats = String::new();
        for (i, b) in r.beauty.iter().enumerate() {
            let st = plate_stats(&img::load(b)?);
            stats.push_str(&format!(
                "key {}: {st}\n",
                if i == 0 {
                    -135
                } else if i == 1 {
                    -160
                } else {
                    -110
                }
            ));
        }
        let (rx, ry) = s.frame.resolution();
        let info = format!(
            "name: {name}\nrecipe: tools/asset-forge/src/hero/scrim.rs scene(\"{name}\"): {what}\ntexture: {} ({tile} px per repeat)\nrig: Rig::hero, keys -135 (rest, {name}.png), -160 and -110 ({name}/beauty_1.png, beauty_2.png)\nsize: {rx} x {ry} ({} output px per 4K px), 16-bit RGBA PNG, straight alpha, sRGB, Standard view\nsamples: {SAMPLES} (fixed, OptiX denoise), seed 0\nrender time: {secs:.1} s (Blender start-up included)\n{stats}",
            tex.display(),
            s.frame.scale,
        );
        let txt = out_dir.join(format!("{name}.txt"));
        std::fs::write(&txt, &info).map_err(|e| io_err(&txt, e))?;
        print!("{info}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_builds_and_frames_its_parts() {
        let tex = Path::new("t.png");
        for name in SCENES {
            let (s, what) = scene(name, tex, 512.0).expect(name);
            assert!(!s.parts.is_empty(), "{name}");
            assert!(!what.is_empty());
            let (rx, ry) = s.frame.resolution();
            assert!(rx >= 256 && ry >= 256 && rx <= 6000 && ry <= 6000, "{name}: {rx}x{ry}");
        }
        assert!(scene("nope", tex, 512.0).is_none());
    }
}
