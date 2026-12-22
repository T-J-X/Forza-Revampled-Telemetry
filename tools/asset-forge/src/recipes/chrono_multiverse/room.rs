//! The room the liquid mirrors: a dark laboratory at night, one picture made with SDXL. A real
//! crown's blacks are not empty. Every spike carries the whole room, small and faint, and every
//! valley carries the spikes' own mirror images of it. Five lamps on a black set cannot give that.
//!
//! The picture is a full turn round the crown: the viewer's side in the middle, and its left and
//! right edges behind the crown, where the rail's own glow and a black flag stand. [`light`] fades
//! both edges to black there, so the join never shows and nothing is repainted over it (the seam
//! repaint is what damaged the ComfyUI plates of 2026-11-27 to 2026-12-22).
//!
//! `CHRONO_ROOM` may name a JSON file with a list of [`Room`]s to try; `build --set
//! chrono_multiverse --only room` makes them and leaves the runtime file alone.
use super::liquid::smooth;
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::procedural::blur;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Names a JSON file with the rooms to try instead of the standard one.
const ROOM_FILE: &str = "CHRONO_ROOM";

/// The standard room. Large soft lights, because thin ones read as scratches on a spike; cool and
/// neutral, because orange is the shift signal.
const PROMPT: &str = "360 degree equirectangular panorama inside a large dark physics laboratory at night, tall \
    industrial windows with faint cool moonlight, a few large soft white light panels on stands switched low, \
    black silhouettes of workbenches and tall equipment racks, dark ceiling with soft square ceiling lights, \
    black floor, deep shadows, low key, neutral cool light, photographic, high dynamic range, wide panorama";
const NEGATIVE: &str = "people, camera, text, logo, watermark, screen, neon, orange light, red light, warm light, \
    colourful, bright floor, white walls, daylight, sun, thin wires, frame, border, vignette, cartoon, \
    illustration, blurry, jpeg artifacts";
const SEED: u64 = 230_401;

/// The master's size (2:1), and SDXL's before its 4x upscale.
const PLATE: (usize, usize) = (4096, 2048);
const MADE: (u32, u32) = (1408, 704);
/// The runtime map's size: the liquid shrinks the room far below this.
pub const MAP: (usize, usize) = (1024, 512);

/// Softening of the map (Gaussian sigma in map px), and the light that counts as black.
const SOFTEN: f32 = 1.2;
const BLACK: f32 = 0.006;
/// The share of the room's visible directions that may reach full light.
const WHITE_AT: f32 = 0.995;
/// The join: black within the first angle of straight behind, full light from the second (degrees).
const JOIN: [f64; 2] = [6.0, 24.0];
/// The floor: full light above the first elevation, black below the second. The rail hides it.
const FLOOR: [f64; 2] = [-3.0, -14.0];
/// The zenith, where a panorama pinches: full light below the first, black at the second.
const ZENITH: [f64; 2] = [74.0, 86.0];

/// A room to make.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Room {
    /// Names its files: lower case letters, digits and `_`.
    pub name: String,
    pub prompt: String,
    pub seed: u64,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            name: "room".to_owned(),
            prompt: PROMPT.to_owned(),
            seed: SEED,
        }
    }
}

/// The rooms to make, and whether they are only being tried: those of the file `CHRONO_ROOM`
/// names, or the standard one.
pub fn rooms() -> Result<(Vec<Room>, bool)> {
    let Some(path) = std::env::var_os(ROOM_FILE) else {
        return Ok((vec![Room::default()], false));
    };
    let path = Path::new(&path);
    let text = std::fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    let rooms = parse(&text).map_err(|e| ForgeError::Usage(format!("{ROOM_FILE} {}: {e}", path.display())))?;
    Ok((rooms, true))
}

/// Reads a list of rooms and checks their names.
fn parse(text: &str) -> std::result::Result<Vec<Room>, String> {
    let rooms: Vec<Room> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    match rooms.iter().find(|r| !super::plain_name(&r.name)) {
        Some(r) => Err(format!("the room name {:?} is not lower case, digits and _", r.name)),
        None if rooms.is_empty() => Err("no room in the list".to_owned()),
        None => Ok(rooms),
    }
}

/// Makes the picture of `room` in `dir`, or takes the one already made from the same prompt, seed
/// and models.
pub fn plate(ctx: &Ctx, room: &Room, dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let out = dir.join(format!("{}.png", room.name));
    let mut job = job(room);
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), b"room v1"]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui {} (fresh)", room.name);
        return Ok(out);
    }
    println!(
        "  comfyui {} (SDXL {}x{}, upscaled to {}x{})",
        room.name, MADE.0, MADE.1, PLATE.0, PLATE.1
    );
    let c = Comfy::connect(&ctx.paths)?;
    job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
    let made = c.run_retry(&sdxl::build(&job), Duration::from_secs(900));
    // Blender gets the card back also when the job failed.
    c.free();
    let bytes = made?
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", format!("{}: no image", room.name)))?;
    let raw = dir.join(format!("{}_raw.png", room.name));
    img::write_file(&raw, &bytes)?;
    let plate = img::load(&raw)?.to_channels(3).resize(PLATE.0, PLATE.1, false);
    img::save_png(&plate, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// The SDXL job: text to picture near 1 MP and a 4x upscale. No mask, so no seam pass.
fn job(room: &Room) -> Job {
    let mut job = Job::new(&room.prompt, NEGATIVE, room.seed);
    job.size = MADE;
    job.steps = 32;
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = format!("fh6_chrono_multiverse_{}", room.name);
    job
}

/// The direction of a map px centre (degrees): azimuth 0 toward the viewer and 90 to the right,
/// elevation above the rail.
fn direction(x: f64, y: f64) -> [f64; 2] {
    let (w, h) = (MAP.0 as f64, MAP.1 as f64);
    [(x / w - 0.5) * 360.0, (0.5 - y / h) * 180.0]
}

/// How much of the room counts in a direction (degrees), 0 to 1.
fn gate([az, el]: [f64; 2]) -> f64 {
    smooth(JOIN[0], JOIN[1], 180.0 - az.abs()) * smooth(FLOOR[1], FLOOR[0], el) * smooth(ZENITH[1], ZENITH[0], el)
}

/// The room's light from every direction as one channel, linear, 0 to 1: a [`MAP`]-sized panorama
/// of the picture's luminance. The colour is the key's, so no second colour enters the dash.
#[must_use]
pub fn light(plate: &Img) -> Img {
    let (w, h) = MAP;
    let mut linear = Img::from_fn(plate.w, plate.h, 1, |x, y| {
        let c = [0, 1, 2].map(|k| img::srgb_decode(plate.get(x, y, k.min(plate.c.saturating_sub(1)))));
        [super::luminance(c), 0.0, 0.0, 1.0]
    });
    linear = blur(&linear.resize(w, h, false), SOFTEN, false);
    let open = |x: usize, y: usize| gate(direction(x as f64 + 0.5, y as f64 + 0.5)) as f32;
    let mut seen: Vec<f32> = (0..w * h)
        .filter(|i| open(i % w, i / w) > 0.5)
        .map(|i| linear.data[i])
        .collect();
    seen.sort_by(f32::total_cmp);
    let white = seen
        .get((seen.len().saturating_sub(1) as f32 * WHITE_AT) as usize)
        .copied()
        .unwrap_or(1.0);
    let span = (white - BLACK).max(1e-3);
    Img::from_fn(w, h, 1, |x, y| {
        let v = ((linear.get(x, y, 0) - BLACK) / span).clamp(0.0, 1.0);
        [v * open(x, y), 0.0, 0.0, 1.0]
    })
}

/// The share of the full light from a direction (degrees), read from [`light`]'s map.
#[must_use]
pub fn share(light: &Img, az: f64, el: f64) -> f64 {
    let x = (az / 360.0 + 0.5) * light.w as f64;
    let y = ((0.5 - el / 180.0) * light.h as f64).clamp(0.5, light.h as f64 - 0.5);
    f64::from(light.sample(x as f32, y as f32, 0, true))
}

/// The map as the runtime file holds it: 8 bits, sRGB, so the dark steps stay fine.
#[must_use]
pub fn encoded(light: &Img) -> Img {
    Img::from_fn(light.w, light.h, 1, |x, y| {
        [img::srgb_encode(light.get(x, y, 0)), 0.0, 0.0, 1.0]
    })
}

/// What a map holds, for the log: the mean light, and the shares of the visible room above a tenth
/// and above half of the full light.
#[must_use]
pub fn summary(light: &Img) -> String {
    let seen: Vec<f32> = (0..light.w * light.h)
        .filter(|i| gate(direction((i % light.w) as f64 + 0.5, (i / light.w) as f64 + 0.5)) > 0.5)
        .map(|i| light.data[i])
        .collect();
    let n = seen.len().max(1) as f32;
    let above = |t: f32| seen.iter().filter(|&&v| v > t).count() as f32 / n * 100.0;
    format!(
        "mean {:.3}, {:.1}% above a tenth, {:.1}% above half",
        seen.iter().sum::<f32>() / n,
        above(0.1),
        above(0.5)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grey picture with one white window: 20 degrees wide round `az`, 30 to 50 degrees up.
    fn picture(az: f64) -> Img {
        Img::from_fn(MAP.0, MAP.1, 3, |x, y| {
            let [a, e] = direction(x as f64 + 0.5, y as f64 + 0.5);
            let v = if (a - az).abs() < 10.0 && (30.0..50.0).contains(&e) {
                1.0
            } else {
                0.25
            };
            [v, v, v, 1.0]
        })
    }

    #[test]
    fn a_window_is_mirrored_from_where_it_stands() {
        let l = light(&picture(-60.0));
        assert_eq!((l.w, l.h, l.c), (MAP.0, MAP.1, 1));
        assert!(share(&l, -60.0, 40.0) > 0.99);
        // sRGB 0.25 is linear 0.051; the black point takes a little off.
        let wall = share(&l, 30.0, 40.0);
        assert!((wall - 0.0452).abs() < 0.002, "{wall}");
        assert!(share(&l, 60.0, 40.0) < 0.06);
    }

    #[test]
    fn the_join_the_floor_and_the_zenith_are_black() {
        let l = light(&picture(180.0));
        for (az, el) in [(179.9, 40.0), (-179.9, 40.0), (0.0, -20.0), (0.0, 88.0)] {
            assert!(share(&l, az, el) < 1e-3, "{az} {el}");
        }
        assert!(share(&l, 0.0, 5.0) > 0.02 && share(&l, 90.0, 60.0) > 0.02);
        // Both edges are black, so the map wraps without a line.
        for y in 0..l.h {
            assert_eq!(l.get(0, y, 0) + l.get(l.w - 1, y, 0), 0.0);
        }
    }

    #[test]
    fn a_black_room_stays_black_and_the_file_keeps_the_dark_steps() {
        let l = light(&Img::new(MAP.0, MAP.1, 3));
        assert!(l.data.iter().all(|&v| v == 0.0));
        let e = encoded(&light(&picture(0.0)));
        let wall = e.get(MAP.0 / 4, 160, 0);
        assert!(wall > 0.2 && wall < 0.26, "{wall}");
    }

    #[test]
    fn the_room_is_made_in_one_pass_without_a_mask() {
        let j = job(&Room::default());
        assert!(j.mask.is_none() && j.init.is_none() && j.upscale.is_some());
        assert_eq!(j.size.0, j.size.1 * 2);
        assert_eq!(j.size.0 as usize * 4 / PLATE.0, 1, "the upscale covers the master");
        for word in ["gauge", "dial", "speedometer", "tachometer", "numeral"] {
            assert!(!j.prompt.contains(word), "{word}");
        }
    }

    #[test]
    fn a_room_file_overrides_only_what_it_names() {
        let r = parse(r#"[{"name": "lab_2", "seed": 7}]"#).unwrap();
        assert_eq!((r[0].seed, r[0].prompt.as_str()), (7, PROMPT));
        assert!(parse(r#"[{"name": "Lab"}]"#).is_err());
        assert!(parse("[]").is_err());
        assert!(parse(r#"[{"name": "a", "size": 1}]"#).is_err());
    }
}
