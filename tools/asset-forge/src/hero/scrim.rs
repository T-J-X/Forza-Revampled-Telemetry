//! `asset-forge hero-scrim <out_dir> [--texture <png>] [--direction <png>] [--tile <px>] [--only <scene>]`: the motorsport blanking
//! plate for the OEM scrim (TJX, 2026-12-09: a bolted race-team plate in forged carbon over the
//! car's own dials, shaped per car). Hero samples and an edge kit the scrim code can stretch to
//! any stencil shape, all under the hero rig with the lateral-G swing keys:
//!
//! - `plate_gloss`, `plate_frosted`: the sample plate (the default TwinPod cavity of
//!   `SCRIM-IDEAS` §2, padded: 520 × 264 px, corner radius 28) cut out with its 4 px shadow
//!   gap on transparent film (the runtime lays it over the car's dials; no cowl ships), with countersunk titanium screws (gloss) or Dzus quarter-turn
//!   fasteners (frosted) at the corners.
//! - `body_gloss`, `body_frosted`: a seamless square of the plate's face (one texture tile).
//! - `edge_gloss`, `edge_frosted`: a straight edge one texture tile long (tileable along x and at
//!   the plate's chip scale), [`KIT_OUT`] px of shadow gap and
//!   transparency above the plate's edge and [`KIT_IN`] px of plate below it; the code samples it by the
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
/// The shadow gap round the plate, and the gap floor's height (the plate stands 1.5 px proud of it).
const GAP: f32 = 4.0;
const GAP_FLOOR: f32 = 10.5;
/// The clear coat's roughness: gloss and frosted (satin).
const GLOSS: f32 = 0.02;
const FROST: f32 = 0.32;
/// The frosted finish's fibre roughness. A rough clear coat only spreads its own reflection; the
/// flakes' flashes under it stay sharp (Principled's coat does not blur the base), so the v1
/// frosted plate read exactly as gloss (Asset check, 2026-12-09: p95 / median 8.3 against the
/// real matte cover's 3.7). A satin finish scatters the fibre's own lobe.
const FROST_FIBRE_ROUGH: f32 = 0.9;
/// The frosted finish's brightest-flake reflectance. A rougher fibre sends the key's lobe over
/// more of the face, so the frosted F0 is scaled down to the cap. Previews at runtime 1:1
/// (2026-12-09), roughness / F0 → p95 / median, p95: 0.55 / 0.32 → 10.1, 0.37; 0.85 / 0.32 →
/// 5.4, 0.38; 0.85 / 0.16 → 4.5, 0.19; 1.0 / 0.15 → 3.2, 0.13. The real matte cover reads 3.7
/// and Asset check asked for 3.5 to 5 under the 0.20 cap.
const FROST_FIBRE_LIGHT: f32 = 0.15;
/// Where the forged texture's tile starts on the plate (`mat::forged`'s `origin_px`, object px). At 0 the v3b layout put its
/// largest flake (about 1300 px², one flat grey landmark) in the plate's top-right; here the
/// largest flake inside the plate is about 660 px² (searched over the tile on a 16 px grid).
pub const ORIGIN: [f32; 2] = [-1856.0, -1920.0];
/// The corner sprite's own texture origin. It repeats at all four corners of every plate, so one
/// big flat flake in it is a landmark four times over (Project Lead's 1:1 look, 2026-12-15:
/// at [`ORIGIN`] the corner held a 620 px² flake); here its largest is about 200 px².
const CORNER_ORIGIN: [f32; 2] = [-1856.0, 32.0];
/// The edge kit's cross-section: px of gap and transparency outside the plate's edge, and of plate inside.
pub const KIT_OUT: f32 = 16.0;
/// Px of plate inside the edge in the edge and corner sprites.
pub const KIT_IN: f32 = 48.0;
/// The fasteners: inset from the plate's corner (along both axes) and head radius.
const FASTENER_INSET: f32 = 24.0;
const SCREW_R: f32 = 8.5;
const DZUS_R: f32 = 10.0;
/// Output px per local px: masters at 8x for the hero plate (4160 px wide), sprites likewise.
const SCALE: f32 = 8.0;
/// Cycles samples.
const SAMPLES: u32 = 256;
/// The forged fibre's reflectance range (`mat::forged`'s `dark` and `light`, the F0 of the
/// darkest and brightest flake; with a direction map the fibre is fully metallic and the resin a
/// black dielectric) and its roughness. Measured on quick previews of the v3b plate (2026-12-09,
/// runtime 1:1 face): F0 0.10 gave 18 % bright flakes on a 0.014 floor but grey peaks (p99
/// 0.08); 0.50 with no sky gave the real cover's black-and-silver read but p95 0.27, over the
/// 0.20 static cap; the plate's brightness scales with F0, so 0.32 lands near p95 0.17. A lower
/// roughness (0.24, 0.30) only raised the floor.
const FIBRE_DARK: f32 = 0.003;
const FIBRE_LIGHT: f32 = 0.32;
const FIBRE_ROUGH: f32 = 0.42;
/// The share of the hero rig's overhead sources (`sky`, `sky2` and the HDRI) the scrim scenes
/// keep. A clear coat as wide as the plate mirrors the hero sky (76°, 1.6 spans across) straight
/// into the camera: at the full sky the v2 first look's face measured 0.063 linear everywhere, a
/// stone grey veil that hid the chips and made the gloss and frosted coats look alike, and at
/// 0.15 the resin still sat near 0.014 (2026-12-09). With none the resin is black and the key,
/// rim and kicker carry the flakes, the machined edge and the fasteners.
const SKY_SHARE: f32 = 0.0;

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

/// The plate's forged carbon: the texture, and the fibre-direction map that lets the rig's own
/// key pick which flakes glint (see [`mat::forged`]'s `direction` key).
#[derive(Debug, Clone, Copy)]
pub struct Carbon<'a> {
    /// The seamless grey chip texture.
    pub texture: &'a Path,
    /// Its fibre-direction map (R = cos·0.5+0.5, G = sin·0.5+0.5), if any.
    pub direction: Option<&'a Path>,
    /// The lighting and fibre response.
    pub look: Look,
}

/// The tunable response: the share of the hero rig's overhead sky, and the fibre's roughness and
/// reflectance range (`mat::forged`'s `rough`, `dark` and `light`). `hero-scrim` takes each as a
/// flag so one short `--preview` job can sweep them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The share of `sky`, `sky2` and the HDRI kept.
    pub sky: f32,
    /// The fibre's roughness.
    pub rough: f32,
    /// The darkest flake's reflectance.
    pub dark: f32,
    /// The brightest flake's reflectance.
    pub light: f32,
    /// The fibre's roughness under the frosted coat.
    pub frost: f32,
    /// The brightest flake's reflectance under the frosted coat.
    pub frost_light: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            sky: SKY_SHARE,
            rough: FIBRE_ROUGH,
            dark: FIBRE_DARK,
            light: FIBRE_LIGHT,
            frost: FROST_FIBRE_ROUGH,
            frost_light: FROST_FIBRE_LIGHT,
        }
    }
}

/// What `hero-scrim` renders, from its flags.
#[derive(Debug, Clone, Copy)]
pub struct Opts<'a> {
    /// The forged-carbon texture (missing: the procedural twill).
    pub texture: Option<&'a Path>,
    /// Its fibre-direction map.
    pub direction: Option<&'a Path>,
    /// Local px per texture repeat.
    pub tile: f32,
    /// One scene only.
    pub only: Option<&'a str>,
    /// The lighting and fibre response.
    pub look: Look,
    /// A quick look: [`PREVIEW_SAMPLES`] samples at a quarter of the output scale.
    pub preview: bool,
}

/// `--preview`: samples, and the output-scale divisor (8x masters become 2x).
const PREVIEW_SAMPLES: u32 = 48;
const PREVIEW_DIV: f32 = 4.0;

fn carbon(c: Carbon<'_>, tile: f32, coat_rough: f32, name: &str) -> Mat {
    let frosted = coat_rough > GLOSS;
    let m = mat::forged(&c.texture.to_string_lossy(), tile)
        .rough(if frosted { c.look.frost } else { c.look.rough })
        .set("origin_px", serde_json::json!(ORIGIN))
        .set("dark", c.look.dark)
        .set("light", if frosted { c.look.frost_light } else { c.look.light })
        .set("coat", 1.0)
        .set("coat_rough", coat_rough)
        .named(name);
    match c.direction {
        Some(d) => m.set("direction", d.to_string_lossy().as_ref()),
        None => m,
    }
}

/// The shadow gap and sockets: a light trap. Its rough dielectric sheen caught the key at 0.035
/// linear round the alpha-cut plate (2026-12-09), as grey as the cowl it replaced.
fn gap() -> Mat {
    mat::matte([0.002, 0.002, 0.002]).set("spec", 0.0).named("scrim_gap")
}

fn titanium() -> Mat {
    mat::brushed(metal::TITANIUM)
        .rough(0.3)
        .set("finish", "spun")
        .named("scrim_ti_spun")
}

/// The plate and its shadow gap, for a plate of `w` x `h` centred on `c`, on transparent film.
fn seat(s: &mut Scene, c: [f32; 2], w: f32, h: f32, face: &Mat) {
    s.add(Part::extrude(
        "gap",
        Outline::rrect(c[0], c[1], w + 2.0 * GAP, h + 2.0 * GAP, CORNER_R + GAP, 16),
        0.0,
        GAP_FLOOR + 0.05,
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

/// Builds scene `name` with the forged carbon `c` at `tile` px per repeat, and a
/// one-line description.
fn scene(name: &str, c: Carbon<'_>, tile: f32) -> Option<(Scene, String)> {
    let (gloss, coat) = if name.ends_with("_frosted") {
        (false, FROST)
    } else {
        (true, GLOSS)
    };
    let finish = if gloss { "gloss" } else { "frosted" };
    let [pw, ph] = PLATE;
    let (mut s, what) = match name {
        "plate_gloss" | "plate_frosted" => {
            let fr = Frame::rect(-360.0, -200.0, 720.0, 400.0).scaled(SCALE);
            let mut s = Scene::new(name, fr);
            let face = carbon(c, tile, coat, &format!("scrim_forged_{finish}"));
            seat(&mut s, [0.0, 0.0], pw, ph, &face);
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
                format!("{pw} x {ph} px forged-carbon plate (corner r {CORNER_R}, {PLATE_T} px thick, {PLATE_BEVEL} px machined edge), {finish} clear coat (roughness {coat}), {GAP} px shadow gap, cut out on transparent film (no cowl); {f} inset {FASTENER_INSET} px"),
            )
        }
        "body_gloss" | "body_frosted" => {
            // One texture tile of plate face, nothing else: seamless when the texture is.
            let fr = Frame::rect(0.0, 0.0, tile, tile).scaled(SCALE * 512.0 / tile.max(1.0));
            let mut s = Scene::new(name, fr);
            let face = carbon(c, tile, coat, &format!("scrim_forged_{finish}"));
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
            // The plate's top edge runs along y = 0; gap and transparency above (y < 0), plate below. One texture
            // tile long at the plate's own chip scale, so it tiles along x and matches the body.
            let len = tile;
            let fr = Frame::rect(0.0, -KIT_OUT, len, KIT_OUT + KIT_IN).scaled(SCALE * 512.0 / len.max(1.0));
            let mut s = Scene::new(name, fr);
            let face = carbon(c, tile, coat, &format!("scrim_forged_{finish}"));
            // A plate far wider than the strip, so no corner shows; its centre is below.
            let (bw, bh) = (len * 5.0, len * 2.0);
            seat(&mut s, [len * 0.5, bh * 0.5], bw, bh, &face);
            (s, format!("a straight plate edge, {len} px long (one texture tile, so it tiles along x), {KIT_OUT} px of gap and transparency above and {KIT_IN} px of {finish} plate below"))
        }
        "corner_gloss" | "corner_frosted" => {
            let size = KIT_OUT + KIT_IN;
            // At the body and edge kit's scale, not the plate's 8x: magnified 4 px per texel, the
            // forged map's flake edges stair-stepped and their 1-texel fade read as drawn grey
            // contours (Project Lead's 1:1 look, 2026-12-15).
            let fr = Frame::rect(-KIT_OUT, -KIT_OUT, size, size).scaled(SCALE * 512.0 / tile.max(1.0));
            let mut s = Scene::new(name, fr);
            let face = carbon(c, tile, coat, &format!("scrim_forged_{finish}"))
                .set("origin_px", serde_json::json!(CORNER_ORIGIN));
            let b = tile * 2.0;
            seat(&mut s, [b * 0.5, b * 0.5], b, b, &face);
            (s, format!("the top-left corner of a plate (radius {CORNER_R} px), {KIT_OUT} px of gap and transparency outside and {KIT_IN} px of {finish} plate inside, for 9-slicing a rounded rectangle; its own texture origin {CORNER_ORIGIN:?} (the look line gives the plate's)"))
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
    for l in &mut s.rig.lights {
        if l.name.starts_with("sky") {
            l.power *= c.look.sky;
        }
    }
    s.rig.hdri *= c.look.sky;
    Some((s, what))
}

/// Renders every scene into `<out_dir>/<scene>/` (beauty at the rest key and both swing keys),
/// copies the rest-key plate to `<out_dir>/<scene>.png` and writes `<out_dir>/<scene>.txt`.
pub fn run(paths: &Paths, out_dir: &Path, o: &Opts<'_>) -> Result<()> {
    let Opts {
        texture,
        direction,
        tile,
        only,
        look,
        preview,
    } = *o;
    let tex: PathBuf = texture.map_or_else(|| PathBuf::from("missing_forged_carbon.png"), Path::to_path_buf);
    if !tex.is_file() {
        println!(
            "  no forged-carbon texture ({}): the plate falls back to the procedural twill",
            tex.display()
        );
    }
    std::fs::create_dir_all(out_dir).map_err(|e| io_err(out_dir, e))?;
    for name in SCENES.iter().filter(|n| only.is_none_or(|o| o == **n)) {
        let (mut s, what) = scene(
            name,
            Carbon {
                texture: &tex,
                direction,
                look,
            },
            tile,
        )
        .ok_or_else(|| tool_err("hero-scrim", format!("no scene {name}")))?;
        s.name = format!("scrim_{name}");
        s.samples = SAMPLES;
        if preview {
            s.samples = PREVIEW_SAMPLES;
            s.frame = s.frame.scaled(s.frame.scale / PREVIEW_DIV);
            s.swing.clear();
        }
        s.passes = Passes {
            swing: true,
            ..Passes::BEAUTY
        };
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
            "name: {name}\nrecipe: tools/asset-forge/src/hero/scrim.rs scene(\"{name}\"): {what}\ntexture: {} ({tile} px per repeat), direction map: {}\nlook: sky share {}, fibre roughness {} (frosted {}), reflectance {}..{} (frosted ..{}), texture origin {:?}{}\nrig: Rig::hero, keys -135 (rest, {name}.png){}\nsize: {rx} x {ry} ({} output px per 4K px), 16-bit RGBA PNG, straight alpha, sRGB, Standard view\nsamples: {} (fixed, OptiX denoise), seed 0\nrender time: {secs:.1} s (Blender start-up included)\n{stats}",
            tex.display(),
            direction.map_or_else(|| "none (the texture's baked sheen)".to_owned(), |d| d.display().to_string()),
            look.sky,
            look.rough,
            look.frost,
            look.dark,
            look.light,
            look.frost_light,
            ORIGIN,
            if preview { " (PREVIEW: not a master)" } else { "" },
            if preview {
                String::new()
            } else {
                format!(", -160 and -110 ({name}/beauty_1.png, beauty_2.png)")
            },
            s.frame.scale,
            s.samples,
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
        let tex = Carbon {
            texture: Path::new("t.png"),
            direction: Some(Path::new("d.png")),
            look: Look::default(),
        };
        for name in SCENES {
            let (s, what) = scene(name, tex, 512.0).expect(name);
            assert!(!s.parts.is_empty(), "{name}");
            assert!(!what.is_empty());
            let (rx, ry) = s.frame.resolution();
            assert!(rx >= 256 && ry >= 256 && rx <= 6000 && ry <= 6000, "{name}: {rx}x{ry}");
            let sky: Vec<_> = s.rig.lights.iter().filter(|l| l.name.starts_with("sky")).collect();
            assert!(
                sky.len() == 2 && sky.iter().all(|l| l.power < 0.03),
                "{name}: sky not dimmed"
            );
        }
        assert!(scene("nope", tex, 512.0).is_none());
    }
}
