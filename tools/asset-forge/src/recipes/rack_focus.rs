//! RackFocus's bespoke assets (`assets/clusters/rack_focus/`, ledger
//! `assets/clusters/rack_focus/ASSETS.md`): a monolith of polished, struck obsidian whose top lip
//! is the barrel of a cine lens (Blender, Cycles).
//!
//! The dash pulls focus, so the hardware comes in the same three planes: the barrel with the ten
//! shift-light windows, the strobe jewel, and the iris and drive rings (plane 0); the stone with
//! the rev bar and the tyre seats milled into it (plane 1); and the other instruments sunk in the
//! stone (plane 2). Each view is one scene, so the planes shade, shadow and mirror each other; a
//! second render of the same scene in flat colours says which pixel belongs to which plane, and
//! the picture is cut by it. The obsidian is black, so all it shows is the studio: [`studio`]
//! paints that, and a render per light azimuth lets it swing with lateral G.
//!
//! Nothing live is baked in: no digit, scale numeral, lit lamp or lit cell. What a lamp, a cell
//! and the jewel look like when lit comes as separate white light sprites, which the dash tints
//! and adds; the drive ring comes in twelve steps of one tooth, because it turns with the focus.
//!
//! `cargo run --release -p asset-forge -- --masters rack_focus build --set rack_focus`
//! (hold the local lane's GPU lock). Every scene is cached by its fingerprint.
mod plate;
mod stone;
mod studio;

use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::procedural::Rng;
use plate::{Layout, Rail};
use std::fmt::Write as _;
use std::path::Path;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/rack_focus";
/// The dash's name in the masters store.
const NAME: &str = "rack_focus";

/// Masters are rendered at 2 px per 4K px and averaged down.
const SCALE: usize = 2;
const SAMPLES: u32 = 256;

/// The studio is exposed three stops down, so the masters hold its highlights, and developed up
/// again by `GAIN`.
const EXPOSURE: f32 = -3.0;
const GAIN: f32 = 3.04;
/// Where a highlight starts to roll off, and what it never reaches (linear luminance).
const KNEE: f32 = 0.12;
const CAP: f32 = 0.35;

/// The seamless flow-banding texture (ComfyUI, seed 580001) in the dash's masters folder.
const RELIEF: &str = "prebuild/textures/obsidian_volcanic_glass.png";

/// One runtime picture: its file stem and its rectangle in the view's own local px.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cut {
    plane: Plane,
    /// Left, top, width, height in the scene's coordinates.
    rect: [i32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plane {
    Rail,
    Stone,
    Wells,
}

impl Plane {
    const fn stem(self) -> &'static str {
        match self {
            Plane::Rail => "rail",
            Plane::Stone => "stone",
            Plane::Wells => "wells",
        }
    }
}

/// The three planes of a view.
fn cuts(l: &Layout) -> [Cut; 3] {
    let [rail, stone, wells] = match l.name {
        "hood" => [[-864, -302, 1728, 94], [-880, -262, 1760, 360], [-842, -200, 1466, 240]],
        "compact" => [[-560, -308, 1120, 104], [-600, -262, 1200, 488], [50, -158, 492, 200]],
        _ => [[-664, -304, 1328, 96], [-704, -262, 1408, 502], [-670, -170, 1248, 280]],
    };
    [(Plane::Rail, rail), (Plane::Stone, stone), (Plane::Wells, wells)].map(|(plane, rect)| Cut { plane, rect })
}

/// The light sprites: file stem, and rectangle in the scene.
fn lights(l: &Layout) -> Vec<(&'static str, [i32; 4])> {
    let [x, y, w, h] = l.bar;
    let box_of = |c: [f64; 2], half: [i32; 2]| {
        let [cx, cy] = c.map(|v| v.round() as i32);
        [cx - half[0], cy - half[1], half[0] * 2, half[1] * 2]
    };
    let rail = stone::RAIL_Y;
    let mut out = vec![("lit_bar", box_of([x, y], [(w * 0.5) as i32 + 4, (h * 0.5) as i32 + 4]))];
    // The lamps are the same in every view, so one view gives them all.
    if let (Rail::Long(0.0), Some(&lamp)) = (l.rail, l.lamps.first()) {
        out.push(("lit_pod", box_of([plate::pod_x(plate::LIT_POD), rail], [72, 48])));
        out.push(("lit_jewel", box_of([0.0, rail], [21, 21])));
        out.push(("lit_lamp", box_of(lamp, [19, 19])));
    }
    out
}

fn scene(name: &str, frame: [f64; 4], parts: Vec<Part>, exposure: f32, samples: u32) -> Scene {
    let [x, y, w, h] = frame.map(|v| v as f32);
    let mut s = Scene::new(&format!("{NAME}_{name}"), Frame::rect(x, y, w, h).scaled(SCALE as f32));
    // The parts bring their own light; nothing else shines.
    s.rig = Rig {
        lights: Vec::new(),
        hdri: 0.0,
        hdri_rot: 0.0,
        target: [0.0; 3],
        exposure,
    };
    s.swing = Vec::new();
    s.passes = Passes::BEAUTY;
    s.samples = samples;
    s.parts = parts;
    s
}

/// How wide the view's face is against the cockpit's: the crescent runs along all of it.
fn wide(l: &Layout) -> f64 {
    let of = |s: &[stone::Slab]| s.iter().map(|s| s.x1).fold(0.0, f64::max);
    of(&l.slabs) / 700.0
}

fn studio_at(key: usize, wide: f64) -> Part {
    studio::dome(f64::from(SWING[key] - SWING[0]), wide)
}

/// The same parts in flat colours: red for the barrel, blue for the stone and what is read under
/// load, green for the other sunk instruments.
fn matte(l: &Layout) -> Vec<Part> {
    let flat = |mut parts: Vec<Part>, name: &str, rgb: [f32; 3]| {
        for p in &mut parts {
            for m in &mut p.mats {
                *m = mat::emissive(rgb, 1.0).named(name);
            }
        }
        parts
    };
    // The tyre seats go with the stone, so their temperatures can be read through a corner.
    let (seats, wells): (Vec<_>, Vec<_>) = plate::wells(l).into_iter().partition(|p| p.name.starts_with("seat"));
    let mut stone = plate::stone(l, None);
    stone.extend(seats);
    let mut out = flat(plate::rail(l), "matte_rail", [1.0, 0.0, 0.0]);
    out.extend(flat(wells, "matte_wells", [0.0, 1.0, 0.0]));
    out.extend(flat(stone, "matte_stone", [0.0, 0.0, 1.0]));
    out
}

/// Rolls a linear luminance off under [`CAP`]: unchanged up to [`KNEE`].
fn shoulder(y: f32) -> f32 {
    if y <= KNEE {
        return y;
    }
    let room = CAP - KNEE;
    KNEE + room * (1.0 - (-(y - KNEE) / room).exp())
}

/// Brings a master to its runtime size as premultiplied linear light, `gain` up, with its
/// highlights rolled off when `soft`.
fn develop(path: &Path, gain: f32, soft: bool) -> Result<Img> {
    let src = img::load(path)?;
    Ok(develop_image(&src, gain, soft))
}

fn develop_image(src: &Img, gain: f32, soft: bool) -> Img {
    let n = (SCALE * SCALE) as f32;
    Img::from_fn(src.w / SCALE, src.h / SCALE, 4, |x, y| {
        let mut sum = [0.0_f32; 4];
        for i in 0..SCALE * SCALE {
            let (sx, sy) = (x * SCALE + i % SCALE, y * SCALE + i / SCALE);
            let a = src.get(sx, sy, 3);
            let c = [0, 1, 2].map(|k| img::srgb_decode(src.get(sx, sy, k)) * gain);
            let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            let k = if soft && l > KNEE { shoulder(l) / l } else { 1.0 };
            for (s, v) in sum.iter_mut().zip([c[0] * k * a, c[1] * k * a, c[2] * k * a, a]) {
                *s += v / n;
            }
        }
        sum
    })
}

/// The part of a developed view that belongs to `plane`, by the developed matte, still
/// premultiplied.
///
/// At a border the pixel holds both planes. Each keeps the pixel's colour, so the two together
/// give the render back; the stone is black where another plane covers it, which is what the
/// barrel's and the wells' own shadows leave there once the planes slide.
fn plane(view: &Img, matte: &Img, plane: Plane, under_rail: usize) -> Img {
    Img::from_fn(view.w, view.h, 4, |x, y| {
        let c = [0, 1, 2, 3].map(|k| view.get(x, y, k));
        let [r, g, b] = [0, 1, 2].map(|k| matte.get(x, y, k));
        let all = (r + g + b).max(1e-6);
        let share = |s: f32| [c[0] * s / all, c[1] * s / all, c[2] * s / all, s.min(1.0)];
        match plane {
            Plane::Rail => share(r),
            Plane::Wells => share(g),
            Plane::Stone => {
                let cover = b + g + if y >= under_rail { r } else { 0.0 };
                if b > 0.02 {
                    [c[0], c[1], c[2], cover.min(1.0)]
                } else {
                    [0.0, 0.0, 0.0, cover.min(1.0)]
                }
            }
        }
    })
}

/// Cuts `rect` (scene px) out of a picture of `frame`; what lies outside the frame stays empty.
fn crop(p: &Img, frame: [f64; 4], rect: [i32; 4]) -> Img {
    let (x0, y0) = (rect[0] - frame[0] as i32, rect[1] - frame[1] as i32);
    Img::from_fn(rect[2] as usize, rect[3] as usize, 4, |x, y| {
        let (x, y) = (x as i32 + x0, y as i32 + y0);
        if x < 0 || y < 0 || x as usize >= p.w || y as usize >= p.h {
            return [0.0; 4];
        }
        [0, 1, 2, 3].map(|k| p.get(x as usize, y as usize, k))
    })
}

/// Light left outside `rect`, as a share of all the light: a cut must not lose any.
fn lost(p: &Img, frame: [f64; 4], rect: [i32; 4]) -> f32 {
    let sum = |p: &Img| p.data.chunks_exact(4).map(|c| c[3]).sum::<f32>();
    1.0 - sum(&crop(p, frame, rect)) / sum(p).max(1e-6)
}

/// Premultiplied linear light to a runtime PNG (sRGB, straight alpha). The stone's crescent runs
/// over some twenty steps of an 8-bit code, so the dark end is dithered by up to one step, or it
/// would band on an OLED.
fn save(p: &Img, path: &Path) -> Result<u64> {
    img::save_png(&encode(p), path, false, true)
}

fn encode(p: &Img) -> Img {
    let mut rng = Rng::new(580_002);
    Img::from_fn(p.w, p.h, 4, |x, y| {
        let a = p.get(x, y, 3);
        let noise = (rng.f32() - rng.f32()) / 255.0;
        if a <= 0.5 / 255.0 {
            return [0.0; 4];
        }
        let c = [0, 1, 2].map(|k| img::srgb_encode(p.get(x, y, k) / a));
        let peak = c[0].max(c[1]).max(c[2]);
        let k = if peak > 0.5 / 255.0 && peak < 0.16 { noise } else { 0.0 };
        [c[0] + k, c[1] + k, c[2] + k, a]
    })
}

/// One row of the ledger.
fn row(name: &str, what: &str, size: [i32; 2], bytes: u64, master: &str) -> String {
    format!(
        "| `{name}` | {what} | {}x{} | {} KB | blender:hero ({master}, Cycles, ortho at {SCALE} px per 4K px, 16-bit, averaged to 1:1; highlights rolled off under {CAP} linear luminance) | MIT (asset-forge) |",
        size[0],
        size[1],
        bytes.div_ceil(1024),
    )
}

/// Builds the three views, the light sprites and the ring's steps, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch(NAME)?;
    let relief = crate::lane::masters_dir(NAME)
        .ok()
        .map(|d| d.join(RELIEF))
        .filter(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned());
    if relief.is_none() {
        eprintln!("  {RELIEF} is missing: the stone renders without its flow banding");
    }
    let mut rows = Vec::new();
    let beauty = |name: &str, frame: [f64; 4], parts: Vec<Part>, exposure: f32, samples: u32| -> Result<_> {
        let s = scene(name, frame, parts, exposure, samples);
        let out = s.render(&ctx.paths, &scratch.join(name))?;
        Ok(out.beauty.into_iter().next().unwrap_or_default())
    };

    for l in [Layout::cockpit(), Layout::hood(), Layout::compact()] {
        let mask = develop(
            &beauty(&format!("{}_matte", l.name), l.frame, matte(&l), 0.0, 64)?,
            1.0,
            false,
        )?;
        let under_rail = (stone::RAIL_Y - l.frame[1]) as usize;
        for key in 0..SWING.len() {
            let mut parts = plate::rail(&l);
            parts.extend(plate::stone(&l, relief.clone()));
            parts.extend(plate::wells(&l));
            parts.push(studio_at(key, wide(&l)));
            let job = format!("{}_{key}", l.name);
            let view = develop(&beauty(&job, l.frame, parts, EXPOSURE, SAMPLES)?, GAIN, true)?;
            for c in cuts(&l) {
                let whole = plane(&view, &mask, c.plane, under_rail);
                let gone = lost(&whole, l.frame, c.rect);
                if gone > 1e-4 {
                    eprintln!(
                        "  {} {}: {:.2} % lies outside its cut",
                        l.name,
                        c.plane.stem(),
                        gone * 100.0
                    );
                }
                let name = format!("{}_{}_{key}.png", l.name, c.plane.stem());
                let bytes = save(&crop(&whole, l.frame, c.rect), &out_dir.join(&name))?;
                let what = format!(
                    "{} at ({}, {}) in the scene, key light at {}°",
                    match c.plane {
                        Plane::Rail => "plane 0, the lens barrel with its unlit lamps,",
                        Plane::Stone => "plane 1, the obsidian with the unlit rev bar and the tyre seats,",
                        Plane::Wells => "plane 2, the G dish, pedal slots and telltales,",
                    },
                    c.rect[0],
                    c.rect[1],
                    SWING[key],
                );
                rows.push(row(
                    &name,
                    &what,
                    [c.rect[2], c.rect[3]],
                    bytes,
                    &format!("rack_focus::{job}"),
                ));
            }
        }
        let job = format!("{}_lit", l.name);
        let glow = develop(&beauty(&job, l.frame, plate::lit(&l), 0.0, SAMPLES)?, 1.0, false)?;
        for (stem, rect) in lights(&l) {
            let name = if stem == "lit_bar" {
                format!("{}_{stem}.png", l.name)
            } else {
                format!("{stem}.png")
            };
            let mut sprite = crop(&glow, l.frame, rect);
            if stem == "lit_pod" {
                sprite = fade_out(&sprite, 24, 4);
            }
            let bytes = save(&sprite, &out_dir.join(&name))?;
            let what = format!(
                "light only, white, to be tinted and added: `{stem}` at ({}, {})",
                rect[0], rect[1]
            );
            rows.push(row(
                &name,
                &what,
                [rect[2], rect[3]],
                bytes,
                &format!("rack_focus::{job}"),
            ));
        }
    }

    for key in 0..SWING.len() {
        let (frame, parts) = turning(key);
        let job = format!("turning_{key}");
        let view = develop(&beauty(&job, frame, parts, EXPOSURE, SAMPLES)?, GAIN, true)?;
        let [w, h] = [TURN_CELL[0] * plate::PHASES as i32, TURN_CELL[1]];
        let name = format!("drive_{key}.png");
        let strip = with_blur(&crop(&view, frame, [frame[0] as i32, frame[1] as i32, w, h]));
        let bytes = save(&strip, &out_dir.join(&name))?;
        let what = format!(
            "the drive ring in {} steps of one tooth, left to right, then their mean (the ring in motion), key light at {}°",
            plate::PHASES,
            SWING[key]
        );
        rows.push(row(
            &name,
            &what,
            [strip.w as i32, h],
            bytes,
            &format!("rack_focus::{job}"),
        ));
        println!(
            "  paint on the iris ring, key {key}: {}",
            paint_curve(&view, w as usize)
        );
    }

    let mut md = String::from(LEDGER);
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

const LEDGER: &str = "# RackFocus assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters rack_focus build --set rack_focus` (recipe `tools/asset-forge/src/recipes/rack_focus.rs`). The 16-bit masters, at twice this size, go to `D:\\FH6\\dashes\\rack_focus\\masters\\`, one folder per job. The obsidian's flow banding is the prebuilt `obsidian_volcanic_glass.png` there (ComfyUI SDXL, seed 580001; `prebuild/` lists it). The cluster draws a plain fallback for every file that is missing.\n\nPlanes: the picture of each view is cut by focal plane, because the dash racks them separately. The hood's scene coordinates are its local ones less 82 px in y, the compact box's less 44.\n\n## Runtime files (in git)\n\n| File | What it is | Size | Bytes | Generator | Licence |\n|---|---|---|---|---|---|\n";

/// Takes a light sprite down to nothing over its outer `x` and `y` px, so its box never shows.
fn fade_out(sprite: &Img, x: usize, y: usize) -> Img {
    let ease = |at: usize, end: usize, over: usize| {
        let d = (at.min(end - 1 - at) as f32 + 0.5) / over as f32;
        let t = d.min(1.0);
        t * t * (3.0 - 2.0 * t)
    };
    Img::from_fn(sprite.w, sprite.h, 4, |px, py| {
        let k = ease(px, sprite.w, x) * ease(py, sprite.h, y);
        [0, 1, 2, 3].map(|c| sprite.get(px, py, c) * k)
    })
}

/// A step's cell in the drive ring's strip: the ring and its two grooves.
const TURN_CELL: [i32; 2] = [75, 96];
/// Steps stand this far apart in the scene, so none sees its neighbour.
const TURN_PITCH: f64 = 75.0;

/// The drive ring at every step, then the iris ring in white paint, each lit as on the barrel.
fn turning(key: usize) -> ([f64; 4], Vec<Part>) {
    let left = -TURN_PITCH * 0.5 * (plate::PHASES as f64 + 1.0);
    let mut parts = Vec::new();
    for i in 0..plate::PHASES {
        let x = left + TURN_PITCH * i as f64 + 6.0;
        parts.extend(plate::drive(x, i as f64 / plate::PHASES as f64, &format!("drive_{i}")));
    }
    let x = left + TURN_PITCH * plate::PHASES as f64 + 4.0;
    parts.push(plate::iris(x, Some(plate::paint())));
    parts.push(studio_at(key, 1.0));
    let frame = [
        left,
        stone::RAIL_Y - 48.0,
        TURN_PITCH * (plate::PHASES as f64 + 1.0),
        96.0,
    ];
    (frame, parts)
}

/// The steps, and after them their mean: the ring when it turns too fast to show its teeth.
fn with_blur(steps: &Img) -> Img {
    let (n, cell) = (plate::PHASES, steps.w / plate::PHASES);
    Img::from_fn(steps.w + cell, steps.h, 4, |x, y| {
        [0, 1, 2, 3].map(|k| match x.checked_sub(steps.w) {
            None => steps.get(x, y, k),
            Some(x) => (0..n).map(|i| steps.get(x + i * cell, y, k)).sum::<f32>() / n as f32,
        })
    })
}

/// How bright white paint is round the iris ring, at the heights the dash's strips use: linear
/// luminance from the top edge down, every 4 px. The dash lights its scale with it.
fn paint_curve(view: &Img, from: usize) -> String {
    let (a, b) = (from + 20, from + 50);
    (4..=92)
        .step_by(4)
        .map(|y| {
            let sum: f32 = (a..b)
                .map(|x| 0.2126 * view.get(x, y, 0) + 0.7152 * view.get(x, y, 1) + 0.0722 * view.get(x, y, 2))
                .sum();
            format!("{:.3}", sum / (b - a) as f32)
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_ends_with_the_mean_of_its_steps() {
        let n = plate::PHASES;
        let steps = Img::from_fn(3 * n, 2, 4, |x, _| [(x / 3) as f32, 0.5, 0.0, 1.0]);
        let strip = with_blur(&steps);
        assert_eq!((strip.w, strip.h), (3 * n + 3, 2));
        assert_eq!(strip.get(3 * n - 1, 1, 0), (n - 1) as f32);
        for x in 3 * n..strip.w {
            assert!((strip.get(x, 1, 0) - (n - 1) as f32 * 0.5).abs() < 1e-5);
            assert!((strip.get(x, 0, 1) - 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn a_lights_box_never_shows() {
        let flat = Img::from_fn(144, 96, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
        let faded = fade_out(&flat, 24, 4);
        assert_eq!(faded.get(72, 48, 0), 0.5);
        for (x, y) in [(0, 48), (143, 48), (72, 0), (72, 95)] {
            assert!(faded.get(x, y, 0) < 0.03, "({x}, {y})");
        }
    }

    #[test]
    fn every_cut_lies_in_its_frame_and_holds_its_hardware() {
        for l in [Layout::cockpit(), Layout::hood(), Layout::compact()] {
            let [fx, fy, fw, fh] = l.frame;
            let mut all: Vec<[i32; 4]> = cuts(&l).iter().map(|c| c.rect).collect();
            all.extend(lights(&l).into_iter().map(|v| v.1));
            for r in &all {
                let [x, y, w, h] = r.map(f64::from);
                assert!(
                    x >= fx && y >= fy && x + w <= fx + fw && y + h <= fy + fh,
                    "{} {r:?}",
                    l.name
                );
            }
            let [x, y, w, h] = cuts(&l)[2].rect.map(f64::from);
            let holds = |c: [f64; 2], half: [f64; 2]| {
                (0..2).all(|k| c[k] - half[k] >= [x, y][k] + 1.0 && c[k] + half[k] <= [x + w, y + h][k] - 1.0)
            };
            assert!(holds(l.dish, [plate::DISH_R * l.sunk; 2]));
            assert!(l
                .pedals
                .iter()
                .all(|&c| holds(c, plate::PEDAL.map(|v| v * 0.5 * l.sunk))));
            assert!(l.seats.iter().all(|&c| holds(c, plate::SEAT.map(|v| v * 0.5))));
            assert!(l.lamps.iter().all(|&c| holds(c, [plate::LAMP_R; 2])));
        }
    }

    #[test]
    fn the_stones_flat_top_hides_behind_the_barrel() {
        for l in [Layout::cockpit(), Layout::hood(), Layout::compact()] {
            let end = match l.rail {
                Rail::Long(e) => 660.0 + e,
                Rail::Short(k) => 515.0 * k,
            };
            for y in [-252.0, -240.0, -226.0, -216.0] {
                for x in [-end - 1.0, end + 1.0] {
                    assert!(l.slabs.iter().all(|s| s.outline(x, y) <= 0.0), "{} at {x}, {y}", l.name);
                }
            }
        }
    }

    #[test]
    fn the_jewels_light_stays_in_the_strobe_box() {
        let all = lights(&Layout::cockpit());
        let [.., w, h] = all.iter().find(|v| v.0 == "lit_jewel").expect("the jewel").1;
        assert!(w <= 42 && h <= 42);
        assert!(plate::JEWEL_R * 2.0 < 42.0);
        // The compact box shows it at 0.90 at most, where 46 local px are 42 on the screen.
        assert!(matches!(Layout::compact().rail, Rail::Short(k) if f64::from(w) * k <= 46.0));
    }

    #[test]
    fn highlights_roll_off_under_the_cap_and_the_body_is_left_alone() {
        assert_eq!(shoulder(0.08), 0.08);
        let mut last = 0.0;
        for i in 0..=2000 {
            let y = shoulder(i as f32 / 200.0);
            assert!(y >= last && y < CAP + 1e-6);
            last = y;
        }
        assert!(shoulder(1.0) > 0.3);
    }

    #[test]
    fn the_planes_put_back_together_give_the_picture() {
        // One row: rail, a rail and stone border, stone, a stone and well border, well, stone edge.
        let mix = [
            [1.0, 0.0, 0.0],
            [0.4, 0.0, 0.6],
            [0.0, 0.0, 1.0],
            [0.0, 0.3, 0.7],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 0.5],
        ];
        let matte = Img::from_fn(6, 1, 4, |x, _| [mix[x][0], mix[x][1], mix[x][2], mix[x].iter().sum()]);
        let view = Img::from_fn(6, 1, 4, |x, _| {
            [
                0.1 * (x as f32 + 1.0) * matte.get(x, 0, 3),
                0.0,
                0.0,
                matte.get(x, 0, 3),
            ]
        });
        let [stone, wells, rail] = [Plane::Stone, Plane::Wells, Plane::Rail].map(|p| plane(&view, &matte, p, 0));
        for x in 0..6 {
            let mut got = [stone.get(x, 0, 0), stone.get(x, 0, 3)];
            for over in [&wells, &rail] {
                let a = over.get(x, 0, 3);
                got = [over.get(x, 0, 0) + got[0] * (1.0 - a), a + got[1] * (1.0 - a)];
            }
            assert!(
                (got[0] - view.get(x, 0, 0)).abs() < 1e-6 && (got[1] - view.get(x, 0, 3)).abs() < 1e-6,
                "{x}"
            );
        }
    }

    #[test]
    fn dithering_keeps_the_mean_and_leaves_black_and_bright_alone() {
        let v = 0.0042_f32;
        let p = Img::from_fn(
            64,
            64,
            4,
            |x, _| if x < 32 { [v, v, v, 1.0] } else { [0.0, 0.0, 0.0, 1.0] },
        );
        let e = encode(&p);
        let q = |x: usize, y: usize| (e.get(x, y, 0) * 255.0).round() / 255.0;
        let mean = (0..64 * 32).map(|i| img::srgb_decode(q(i % 32, i / 32))).sum::<f32>() / 2048.0;
        assert!((mean / v - 1.0).abs() < 0.04, "{mean}");
        assert!((0..64).all(|y| q(40, y) == 0.0));
        let bright = encode(&Img::from_fn(8, 8, 4, |_, _| [0.2, 0.2, 0.2, 1.0]));
        assert!(bright.data.chunks_exact(4).all(|c| c[0] == bright.data[0]));
    }

    #[test]
    fn the_matte_names_each_plane_once() {
        let m = matte(&Layout::cockpit());
        for (name, part) in [
            ("matte_rail", "iris"),
            ("matte_wells", "dish"),
            ("matte_stone", "bar_cells"),
        ] {
            let p = m.iter().find(|p| p.name == part).expect("the part is there");
            assert!(p.mats.iter().all(|m| m.name() == name));
        }
    }
}
