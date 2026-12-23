//! T50Floodlit's bespoke assets (`assets/clusters/t50_floodlit/`, ledger
//! `assets/clusters/t50_floodlit/ASSETS.md`), set `t50_floodlit`: plate v4 from board v5 (R0 PASS
//! 2026-12-22; generator, renders and measurements in `D:\FH6\dashes\t50_floodlit\boards\v5\`).
//!
//! 1. **Suede (ComfyUI, SDXL):** one seamless 4096 px master of brushed suede, restyled from a computed
//!    start picture ([`nap`]) that has the strokes and the contrast of the car's own. It covers the
//!    hood's underside in black and the sill in blue, where the car wears it. SDXL paints the material
//!    only; every form is modelled.
//! 2. **Housing (Blender, Cycles, the hero library):** everything that stands round the dial, in
//!    one scene at true heights ([`plate`]), under the rest key and the two G-swing keys, with the
//!    light of a windscreen above it. Every still highlight then rolls off, and each key is read as
//!    Asset check reads it before it is written. The dial is cut out of it. The compact layout takes
//!    its pod from the same picture.
//! 3. **The lamps' light:** the dial has no light of its own, so its face, blocks and cap are rendered
//!    under one hidden lamp with every other light off, in white light on grey metal. The dial is
//!    round, so one lamp turned to six places gives all six; on the face each keeps the two streaks
//!    the car's night photo shows, at their own strengths. The wall's light is worked out from that
//!    photo ([`grade`]). The cluster adds the pictures, each in its lamp's live colour and level:
//!    blue, amber, gold or the limiter's red. While all six shine in one colour it draws one picture
//!    of them all instead ([`whole`]). The cap alone also has a picture in the housing's light, which
//!    grazes it: without that its turned top would be plain black.
//! 4. **Sprites:** the needle, the twelve o'clock strobe's lens, the tyre lamp unlit and lit.
//!
//! Live and therefore not here: the numerals, the rail and ticks, the gear, the panes' figures.
//!
//! `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (local
//! card, under the local GPU lock). The cluster draws its procedural hardware when the files are
//! missing.
mod grade;
mod nap;
mod plate;
mod print;
mod sculpt;
mod strip;
mod whole;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::bpy::HERO;
use crate::hero::frame::{Frame, PX};
use crate::hero::gate::{self, Level};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{plate_stats, Passes, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::prebuild::fx::noise3;
use sculpt::{ease, lerp, polar};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/t50_floodlit";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// The masters' px per 4K px (A8), box-filtered to the 1:1 runtime files.
const MASTER: usize = 2;
/// The sprites' px per 4K px in the masters: they are turned and resampled.
const FINE: usize = 4;
/// The cockpit plate: x, y, width and height (px) round the dial centre.
const COCKPIT: [f32; 4] = [-744.0, -294.0, 1488.0, 608.0];
/// The side of the square pictures round the dial.
const POD: f32 = 540.0;
/// The lip's inner edge (px from the centre). Inside it only the lamps light anything.
const GLASS: f32 = 234.0;
/// The sides of the face's six cells and of the wall's picture (px).
const FACE_CELL: usize = 416;
const WALL_CELL: usize = 472;
/// Where a still highlight starts to roll off, and what it never reaches (linear luminance): the
/// library's own values. A lower knee flattens the crest of every rounded edge.
const METAL: [f32; 2] = [0.20, 0.34];
/// Exposure of the studio passes (stops): the housing is as light as on photo 08.
const EXPOSURE: f32 = -1.6;
/// A hidden lamp under the lip, and the two streaks it makes on the turned face: the first on its own
/// side of the hub, the second opposite.
struct Lamp {
    /// Degrees clockwise from twelve.
    deg: f32,
    /// How bright each streak is, against the brightest of the twelve.
    ray: [f32; 2],
    /// How many times brighter each is at the rim than half way out.
    rim: [f32; 2],
}

/// The six lamps, read off the car's night photo (ref 01). The strongest streak there is over ten times
/// the weakest: 0.33 against 0.03 of full white.
const LAMPS: [Lamp; 6] = [
    Lamp {
        deg: 326.0,
        ray: [0.61, 0.48],
        rim: [1.2, 1.0],
    },
    Lamp {
        deg: 62.0,
        ray: [0.42, 0.10],
        rim: [2.0, 1.4],
    },
    Lamp {
        deg: 96.0,
        ray: [0.76, 0.14],
        rim: [1.5, 1.6],
    },
    Lamp {
        deg: 178.0,
        ray: [0.30, 0.40],
        rim: [1.0, 1.0],
    },
    Lamp {
        deg: 208.0,
        ray: [0.21, 0.06],
        rim: [1.0, 1.0],
    },
    Lamp {
        deg: 292.0,
        ray: [0.26, 1.0],
        rim: [1.2, 1.0],
    },
];
/// What the brightest streak is in the picture: the rim gains and the turning marks need the rest.
const CREST: f32 = 0.75;
/// The light a streak throws beside itself: shares, and widths in degrees. The cuts alone give the
/// car's streak down to a tenth of its peak; a face is never clean, so 5 degrees off the car still
/// keeps a twentieth.
const SKIRT: [[f32; 2]; 2] = [[0.90, 0.15], [0.10, 5.0]];
/// How uneven the lathe left the face from ring to ring, fine and coarse.
const MARKS: [f32; 2] = [0.30, 0.22];
/// The lamp as the turned face mirrors it: how far off it stands (px), how high over the dial
/// (degrees), and its side (px). A streak on the car is as bright at the hub as at the rim and
/// 3 degrees wide all the way, which only a lamp far away gives.
const FAR: [f32; 3] = [9000.0, 40.0, 100.0];
/// Its power: the picture's brightest part stays under full scale.
const FAR_POWER: f32 = 0.06;
/// The same lamp as the cap sees it: strips close under the lip at this
/// radius and height, this many degrees apart.
const NEAR: [f32; 3] = [205.0, 62.0, 8.0];
/// The strips' power for the cap, whose edge mirrors them.
const CAP_POWER: f32 = 0.010;
/// How bright the dash draws the full scale of each light picture in cruise (its blue, linear): the
/// measure for [`deep`].
const FACE_LIGHT: f32 = 0.65;
const CAP_LIGHT: f32 = 0.80;
const BLOCK_LIGHT: f32 = 0.50;
/// The strobe's box round the lens at twelve: half its width, and its radii. All of its light
/// stays inside, so it covers less than 42 px on its longest side.
const STROBE: [f32; 3] = [20.0, 239.0, 254.0];
/// A block's cell, width and height.
const CELL: [usize; 2] = [16, 34];
/// The gear cap stands deep in the tube: this much of the housing's light reaches it, so that its turned
/// top reads 0.02 to 0.035, as the hub's does on the car at night (photo 01).
const CAP_DAY: f32 = 0.18;
/// The gear cap's radius in the compact layout.
const COMPACT_CAP: f32 = 106.0;
/// The needle: where it leaves the gear cap, where its red tip starts and where it ends, and half
/// its width at both ends. On the car (photo 08) it is a parallel blade that stops short of the
/// raised blocks.
const NEEDLE: [f32; 3] = [79.5, 171.0, 179.0];
const NEEDLE_HALF: [f32; 2] = [3.2, 3.2];
/// The power of the two lights beside it, and how bright its flanks are in the picture: as bright as
/// the print, as on the car's photo.
const NEEDLE_POWER: f32 = 0.7;
const NEEDLE_LIGHT: f32 = 0.93;
/// The lit wall as the light on the blocks: its radius, its middle's height and how high it stands (px).
const LIT_WALL: [f32; 3] = [226.0, 30.0, 44.0];
const BLOCK_POWER: f32 = 0.25;

/// The suede. The prompt names the raw material only, so SDXL paints no instrument into it.
const SUEDE: Recipe = Recipe {
    name: "t50_suede",
    prompt: "macro photograph of brushed suede upholstery, short soft nap stroked by hand, lighter and darker \
             strokes where the pile lies in different directions, very fine fuzzy fibres, matte, dark grey, one \
             flat taut panel, seen from straight above, even diffuse light",
    negative: "folds, wrinkles, creases, draped cloth, stitching, leather grain, pebbled, holes, long fur, animal, \
               hair strands, woven, glossy, scratches",
    seed: 50_141,
};
/// How much of the start picture SDXL may paint over. More turns the nap into fur (0.5) or
/// smooth leather (0.65).
const RESTYLE: f32 = 0.35;
/// The suede master's side.
const SUEDE_SIZE: usize = 4096;
/// The neutral copy: its window (px) and the spread of one deviation. The window is wide, so the long
/// strokes stay.
const NAP: (usize, f32) = (1400, 0.05);
/// The same for the strip under the screens: the car's shows no broad strokes there (photo 08).
const FINE_NAP: (usize, f32) = (70, 0.05);

/// The housing's light. Look test 7 rendered every light alone, and their powers were solved so that
/// the pod's rim is as bright all the way round as on photo 08, together with the frame's metal and
/// its section: two windows and two doors, high on the left and the right.
fn film() -> Rig {
    let span = COCKPIT[2];
    let lights = [
        ("window_l", -122.0, 30.0, [1.20, 0.80], 0.267),
        ("window_r", -58.0, 30.0, [1.20, 0.80], 0.392),
        ("window_m", -90.0, 30.0, [0.50, 0.80], 0.278),
        ("door_l", -142.0, 55.0, [0.90, 0.90], 0.776),
        ("door_r", -38.0, 55.0, [0.90, 0.90], 0.533),
        ("sky", -115.0, 76.0, [1.76, 1.76], 0.046),
        ("key", -135.0, 38.0, [0.35, 0.35], 0.054),
        ("floor", 90.0, 30.0, [1.30, 0.80], 0.008),
        // The passenger's side, for the fine line on the rim's inner roll at half past ten.
        ("seat", 45.0, 70.0, [0.35, 0.35], 0.035),
    ];
    let light = |(name, az, el, [w, h], power): (&'static str, f32, f32, [f32; 2], f32)| {
        Light::strip(name, az, el, span * 2.2, span * w, span * h, power)
    };
    Rig {
        lights: lights.into_iter().map(light).collect(),
        hdri: 0.060,
        hdri_rot: 0.0,
        target: [0.0, 10.0, 0.0],
        exposure: EXPOSURE,
        env: None,
    }
}

/// Local px to Blender's units, y up.
fn blender([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x * PX, -y * PX, z * PX]
}

/// Lights only, with no studio round them.
fn lit(lights: Vec<Value>) -> Value {
    json!({ "lights": lights, "hdri": 0.0, "hdri_rot": 0.0, "exposure": 0.0 })
}

/// A light of `power` at `at`, aimed at `aim` (px round the dial centre), `size` px wide and high.
/// It reaches `aim` as bright from any distance, as the library's rigs count power.
fn lamp(name: &str, at: [f32; 3], aim: [f32; 3], size: [f32; 2], power: f32) -> Value {
    let far = (0..3).map(|k| ((at[k] - aim[k]) * PX).powi(2)).sum::<f32>();
    json!({
        "name": name, "loc": blender(at), "target": blender(aim), "size": size.map(|v| v * PX),
        "energy": power * 10.0 * far, "color": [1.0, 1.0, 1.0], "strip": true,
    })
}

/// The hidden lamp at twelve for the turned face.
fn far_lamp() -> Value {
    let [far, height, side] = FAR;
    let (up, out) = height.to_radians().sin_cos();
    lit(vec![lamp(
        "far",
        [0.0, -far * out, far * up],
        [0.0; 3],
        [side; 2],
        FAR_POWER,
    )])
}

/// How bright the lamp's strip `off` degrees beside it is: a hot middle in a long soft tail.
fn bell(off: f32) -> f32 {
    1.75 * (-(off / 19.0).powi(2)).exp() + 0.26 * (-(off / 50.0).powi(2)).exp()
}

/// The hidden lamp at twelve for what stands up from the face: strips under the lip, each turned to
/// `aim` (radius and height, px) at its own angle: a strip shines to its front only.
fn near_lamp(aim: [f32; 2], power: f32) -> Value {
    let [r, z, step] = NEAR;
    let strips = (-15_i8..=15).map(|k| {
        let off = f32::from(k) * step;
        let ([x, y], [u, v]) = (polar(r, off), polar(aim[0], off));
        let width = step.to_radians() * r;
        lamp(
            &format!("near_{k}"),
            [x, y, z],
            [u, v, aim[1]],
            [width, 5.0],
            power * bell(off),
        )
    });
    lit(strips.collect())
}

/// No light but the parts' own.
fn dark() -> Value {
    lit(Vec::new())
}

/// `parts` seen through `frame`, `scale` master px per 4K px, under the film light.
fn scene(name: &str, frame: Frame, scale: usize, parts: Vec<Part>) -> Scene {
    let mut sc = Scene::new(name, frame.scaled(scale as f32));
    sc.samples = SAMPLES;
    sc.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    sc.rig = film();
    sc.parts = parts;
    sc
}

/// The studio at the rest key and at the two swing keys.
fn studio(sc: &Scene) -> Vec<Value> {
    sc.rigs().iter().map(Rig::to_json).collect()
}

/// Renders `sc` once per rig in one Blender launch. The pictures of an unchanged scene are reused.
fn render(ctx: &Ctx, sc: &Scene, rigs: Vec<Value>) -> Result<Vec<Img>> {
    render_apart(ctx, sc, rigs, 1)
}

/// Why the pictures of one key are of no use, if they are. Each may hold a part of the lamps only, and one
/// part alone may be all but dark.
fn fault(key: &[Img]) -> Option<&'static str> {
    let faults: Option<Vec<_>> = key.iter().map(|im| plate_stats(im).fault()).collect();
    faults.and_then(|all| all.first().copied())
}

/// [`render`], with the light of each key in `groups` pictures.
fn render_apart(ctx: &Ctx, sc: &Scene, rigs: Vec<Value>, groups: usize) -> Result<Vec<Img>> {
    let groups = groups.max(1);
    let out = ctx.scratch("t50_floodlit")?.join(&sc.name);
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let files: Vec<PathBuf> = (0..rigs.len()).map(|i| out.join(format!("beauty_{i}.png"))).collect();
    println!("  blender {}: {} parts, {} lights", sc.name, sc.parts.len(), rigs.len());
    let mut params = sc.to_json(&out);
    if let Some(p) = params.as_object_mut() {
        p.insert("rigs".into(), Value::Array(rigs));
    }
    let fp = fingerprint(&[
        HERO.as_bytes(),
        super::PRELUDE.as_bytes(),
        params.to_string().as_bytes(),
    ]);
    let mark = out.join(".fp");
    let fresh = std::fs::read_to_string(&mark).is_ok_and(|s| s.trim() == fp) && files.iter().all(|f| f.is_file());
    if !fresh {
        crate::blender::run(&ctx.paths, &format!("hero_{}", sc.name), HERO, &params)?;
    }
    let images = files.iter().map(|f| img::load(f)).collect::<Result<Vec<_>>>()?;
    for (key, first) in images.chunks(groups).zip(files.iter().step_by(groups)) {
        if let Some(why) = fault(key) {
            return Err(tool_err("blender", format!("{}: {why}", first.display())));
        }
    }
    std::fs::write(&mark, &fp).map_err(|e| io_err(&mark, e))?;
    Ok(images)
}

/// Linear light of a picture's pixel at `(x, y)` px round its centre, `scale` px per 4K px.
fn light(im: &Img, x: f32, y: f32, scale: f32) -> f32 {
    let (u, v) = (x * scale + im.w as f32 * 0.5, y * scale + im.h as f32 * 0.5);
    let at = |ch: usize| im.sample(u, v, ch, false);
    img::luma(at(0), at(1), at(2)) * at(3)
}

/// The light of `im` in a square of `side` px round the dial centre, turned `deg` clockwise: linear,
/// row by row, 3 x 3 samples a pixel.
fn turned(im: &Img, deg: f32, side: usize) -> Vec<f32> {
    let (s, c) = deg.to_radians().sin_cos();
    let half = side as f32 * 0.5;
    (0..side * side)
        .map(|i| {
            let sum: f32 = (0..9)
                .map(|k| {
                    let x = (i % side) as f32 + ((k % 3) as f32 + 0.5) / 3.0 - half;
                    let y = (i / side) as f32 + ((k / 3) as f32 + 0.5) / 3.0 - half;
                    light(im, x * c + y * s, y * c - x * s, MASTER as f32)
                })
                .sum();
            sum / 9.0
        })
        .collect()
}

/// How far pixel `i` of a square of `side` px stands from its centre.
fn radius(i: usize, side: usize) -> f32 {
    let half = side as f32 * 0.5;
    ((i % side) as f32 + 0.5 - half).hypot((i / side) as f32 + 0.5 - half)
}

/// The gain that takes the brightest 0.2 % of the light between the radii `band` to 1.
fn full_scale(field: &[f32], side: usize, band: [f32; 2]) -> f32 {
    let mut found: Vec<f32> = field
        .iter()
        .enumerate()
        .filter(|&(i, _)| (band[0]..band[1]).contains(&radius(i, side)))
        .map(|(_, &v)| v)
        .collect();
    found.sort_by(f32::total_cmp);
    let k = (0.998 * found.len().saturating_sub(1) as f32) as usize;
    found.get(k).map_or(1.0, |v| 1.0 / v.max(1e-4))
}

/// The green of the lamps' light where its blue is drawn at the level `b`, as a share of the green of
/// full light. Weak light is deeper in colour and strong light turns to cyan. Measured on the car's
/// photo, where the wall and the face agree: green over blue is 0.28 up to a blue of 0.12, 0.33 at 0.2,
/// 0.40 at 0.3, 0.50 at 0.5 and 0.65 from 0.75 on. The drive's own colour in the dash says 0.42, the
/// middle of that range, so the dash draws the green of these pictures 0.65 / 0.42 times as strong.
/// Green is the second channel of the shift's amber too, which turns to yellow the same way.
fn deep(b: f32) -> f32 {
    0.43 + 0.57 * ((b - 0.12) / 0.63).clamp(0.0, 1.0)
}

/// `field` times `gain` as a picture of white light, cut to the ring `band` with soft edges. The dash draws
/// its full scale at the level `drawn`.
fn light_cell(field: &[f32], side: usize, gain: f32, band: [f32; 2], drawn: f32) -> Img {
    Img::from_fn(side, side, 3, |x, y| {
        let i = y * side + x;
        let r = radius(i, side);
        let edge = ease(r - band[0] + 0.5) * ease(band[1] + 0.5 - r);
        let v = (field[i] * gain).clamp(0.0, 1.0) * edge;
        let (full, green) = (img::srgb_encode(v), img::srgb_encode(v * deep(v * drawn)));
        [full, green, full, 1.0]
    })
}

/// Columns of the unrolled face, an eighth of a degree each, and its rows a px.
const TURN: usize = 2880;
const ROWS: usize = 2;

/// The light of a picture round its centre, unrolled: [`TURN`] columns clockwise from twelve in every
/// row, [`ROWS`] rows a px outwards as far as `reach`.
fn unrolled(im: &Img, reach: f32) -> Vec<Vec<f32>> {
    (0..(reach * ROWS as f32) as usize)
        .map(|j| {
            let r = (j as f32 + 0.5) / ROWS as f32;
            (0..TURN)
                .map(|i| {
                    let [x, y] = polar(r, i as f32 * 360.0 / TURN as f32);
                    light(im, x, y, MASTER as f32)
                })
                .collect()
        })
        .collect()
}

/// The weights of [`SKIRT`], from the middle out to one side; both sides together make 1.
fn skirt() -> Vec<f32> {
    let step = 360.0 / TURN as f32;
    let raw: Vec<f32> = (0_u8..=96)
        .map(|k| {
            let off = f32::from(k) * step;
            SKIRT
                .iter()
                .map(|[share, width]| share / width * (-0.5 * (off / width).powi(2)).exp())
                .sum()
        })
        .collect();
    let all = 2.0 * raw.iter().sum::<f32>() - raw[0];
    raw.iter().map(|w| w / all).collect()
}

/// A row of the unrolled face, each streak on its skirt.
fn softened(row: &[f32], skirt: &[f32]) -> Vec<f32> {
    let n = row.len();
    (0..n)
        .map(|i| {
            let beside = skirt.iter().enumerate().skip(1);
            let sides: f32 = beside.map(|(k, w)| w * (row[(i + k) % n] + row[(i + n - k) % n])).sum();
            row[i] * skirt.first().unwrap_or(&1.0) + sides
        })
        .collect()
}

/// How bright the two streaks of the lamp at twelve are, on its own side and opposite.
fn crests(disc: &[Vec<f32>]) -> [f32; 2] {
    [0, TURN / 2].map(|i| {
        let rows = disc.iter().skip(90 * ROWS).take(100 * ROWS);
        let (sum, n) = rows.fold((0.0, 0.0), |(s, n), row| (s + row[i], n + 1.0));
        sum / f32::max(n, 1.0)
    })
}

/// How the lathe marks brighten or dim the ring at `r` px.
fn marks(r: f32) -> f32 {
    let ring = |width: f32, seed: u32| noise3(r / width, 0.5, 0.0, [1024, 1, 1], seed);
    1.0 + MARKS[0] * ring(1.1, 5) + MARKS[1] * ring(3.1, 6)
}

/// How bright `lamp` is at `r` px and `off` degrees from it, against the brightest streak: one value
/// along each of its two streaks, blended where neither is.
fn strength(lamp: &Lamp, crests: [f32; 2], r: f32, off: f32) -> f32 {
    let out = ease((r / plate::FACE - 0.55) / 0.4);
    let [near, far] = [0, 1].map(|k| lamp.ray[k] * lerp(1.0, lamp.rim[k], out) / crests[k].max(1e-5));
    lerp(far, near, ease(0.5 + off.to_radians().cos()))
}

/// The light of `lamp` on the turned face, from the unrolled light of the one at twelve: 1 is the
/// brightest streak.
fn face_light(disc: &[Vec<f32>], crests: [f32; 2], lamp: &Lamp) -> Vec<f32> {
    let half = FACE_CELL as f32 * 0.5;
    let seen = |r: f32, off: f32| -> f32 {
        let (row, col) = (
            (r * ROWS as f32 - 0.5).max(0.0),
            (off / 360.0 * TURN as f32).rem_euclid(TURN as f32),
        );
        let (j, i) = (row as usize, col as usize);
        let at = |j: usize| {
            disc.get(j)
                .map_or(0.0, |d| lerp(d[i % TURN], d[(i + 1) % TURN], col.fract()))
        };
        lerp(at(j), at(j + 1), row.fract())
    };
    (0..FACE_CELL * FACE_CELL)
        .map(|i| {
            let sum: f32 = (0..9)
                .map(|k| {
                    let x = (i % FACE_CELL) as f32 + ((k % 3) as f32 + 0.5) / 3.0 - half;
                    let y = (i / FACE_CELL) as f32 + ((k / 3) as f32 + 0.5) / 3.0 - half;
                    let (r, off) = (x.hypot(y), x.atan2(-y).to_degrees() - lamp.deg);
                    seen(r, off) * strength(lamp, crests, r, off) * marks(r)
                })
                .sum();
            sum / 9.0
        })
        .collect()
}

/// The housing with the dial cut out: the lamps light the dial, never the studio.
fn without_dial(im: &mut Img, centre: [f32; 2]) {
    for y in 0..im.h {
        for x in 0..im.w {
            let r = (x as f32 + 0.5 - centre[0]).hypot(y as f32 + 0.5 - centre[1]);
            let keep = ease((r - GLASS + 1.0) / 1.5);
            im.set(x, y, 3, im.get(x, y, 3) * keep);
        }
    }
}

/// Rounds a finished picture to the 8-bit steps its file holds, with the noise that keeps a dark
/// gradient from storing as contour rings.
fn finish(mut im: Img, seed: u32) -> Img {
    img::dither_8bit(&mut im, seed);
    for v in &mut im.data {
        *v = (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
    }
    im
}

/// Reads a finished part as Asset check does and returns its numbers for the ledger. One that would
/// come back is an error, so nothing is written.
fn checked(name: &str, im: &Img, level: Level) -> Result<String> {
    let report = gate::check(im, level);
    println!("  {name}: {report}");
    let faults = report.faults();
    if !faults.is_empty() {
        return Err(tool_err("gate", format!("{name}: {}", faults.join("; "))));
    }
    Ok(format!(
        "; gate {}: median {:.3}, p95 {:.3}, max {:.3}",
        level.name(),
        report.median,
        report.p95,
        report.max
    ))
}

/// The strobe's light at 1:1, faded out before the edge of its box.
fn strobe_plate(im: &Img, centre: f32) -> Img {
    let [half, r0, r1] = STROBE;
    let (w, h) = (2 * half as usize, (r1 - r0).ceil() as usize + 2);
    let peak = (0..im.w * im.h)
        .map(|i| {
            img::luma(
                im.get(i % im.w, i / im.w, 0),
                im.get(i % im.w, i / im.w, 1),
                im.get(i % im.w, i / im.w, 2),
            )
        })
        .fold(1e-3, f32::max);
    Img::from_fn(w, h, 3, |px, py| {
        let x = px as f32 + 0.5 - half;
        let y = -(r1 + 1.0) + py as f32 + 0.5;
        let r = x.hypot(y);
        // The box is straight at its foot and the lamp is an arc, so the foot fades by height.
        let fade = ease((half - 0.5 - x.abs()) / 2.5) * ease((-y - r0) / 2.0) * ease((r1 - r) / 2.0);
        let v = light(im, x, y - centre, MASTER as f32) / peak;
        let v = img::srgb_encode((v * fade).clamp(0.0, 1.0));
        [v, v, v, 1.0]
    })
}

/// The needle, pointing up: white flanks either side of a grey ridge, a dark edge, and a red tip.
fn needle() -> Vec<Part> {
    let [r0, r1, r2] = NEEDLE;
    let half = |r: f32| lerp(NEEDLE_HALF[0], NEEDLE_HALF[1], (r - r0) / (r2 - r0));
    let row = |r: f32| -> Vec<[f32; 3]> {
        let w = half(r);
        [
            (-1.0, 0.0),
            (-0.9, 1.2),
            (-0.17, 2.2),
            (0.17, 2.2),
            (0.9, 1.2),
            (1.0, 0.0),
        ]
        .map(|(x, z)| [x * w, -r, z])
        .to_vec()
    };
    let slot = |j: usize| [0, 1, 2, 1, 0].get(j).copied().unwrap_or(0);
    let blade = sculpt::net(&[row(r1), row(r0)], false, slot, |_| true);
    let tip = sculpt::net(&[row(r2), row(r1)], false, slot, |_| true);
    let (o, black, red) = ([0.0, 0.0], plate::m::black(), plate::m::needle_tip());
    let white = vec![black.clone(), plate::m::needle(), plate::m::needle_ridge()];
    vec![
        Part::mesh("needle", o, 0.0, blade, white),
        Part::mesh("needle_tip", o, 0.0, tip, vec![black, red.clone(), red]),
    ]
}

/// The needle as bright as on the car: its flanks at [`NEEDLE_LIGHT`], everything else with them.
fn as_bright_as_the_print(im: &mut Img) {
    let half = im.h / 2;
    let flank = |x: usize, y: usize| {
        let [r, g, b, a] = [0, 1, 2, 3].map(|ch| im.get(x, y, ch));
        if a > 0.99 {
            img::luma(r, g, b)
        } else {
            0.0
        }
    };
    // The lower half has no red in it, and the flanks are the brightest of the rest.
    let mut found: Vec<f32> = (half..im.h)
        .flat_map(|y| (0..im.w).map(move |x| (x, y)))
        .map(|(x, y)| flank(x, y))
        .collect();
    found.sort_by(f32::total_cmp);
    let lit = found.get(found.len() * 9 / 10).copied().unwrap_or(0.0);
    let gain = NEEDLE_LIGHT / lit.max(1e-3);
    for px in im.data.chunks_exact_mut(4) {
        for v in px.iter_mut().take(3) {
            *v = img::srgb_encode((img::srgb_decode(*v) * gain).min(1.0));
        }
    }
}

/// The ledger as it is written, one row per file.
struct Rows(Vec<String>);

impl Rows {
    /// Writes a runtime picture (8-bit sRGB PNG) and its row.
    fn save(&mut self, ctx: &Ctx, name: &str, kind: &str, im: &Img, how: &str, what: &str) -> Result<()> {
        let bytes = img::save_png(im, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
        self.0.push(format!(
            "| `{name}` | {kind} | {}x{} | {} KB | {how} | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes.div_ceil(1024)
        ));
        Ok(())
    }

    /// Writes the picture of all six lamps that belongs to `name.png`.
    fn together(&mut self, ctx: &Ctx, name: &str, im: &Img, seed: u32) -> Result<()> {
        self.save(
            ctx,
            &format!("{name}_all.png"),
            "light, added",
            &finish(im.clone(), seed),
            &format!("computed from `{name}.png`: all six lamps at their strengths, full scale 1.6"),
            "drawn instead of six passes while the lamps shine in one colour",
        )
    }
}

/// How a picture was made, for its row.
fn blender_row(sc: &Scene, pass: usize, note: &str) -> String {
    format!(
        "blender:hero (Cycles, {SAMPLES} samples, seed 0, orthographic; master `hero_{}\\beauty_{pass}.png`) {note}",
        sc.name
    )
}

/// Makes the suede, its two neutral copies ([`NAP`], [`FINE_NAP`]) and its row, and returns the copies.
fn suede(ctx: &Ctx, rows: &mut Rows) -> Result<[PathBuf; 2]> {
    let dir = ctx.scratch("t50_floodlit")?.join("comfyui");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let start = nap::start(1024);
    let begun = dir.join(format!("{}_start.png", SUEDE.name));
    img::save_png(&start, &begun, false, true)?;
    let master = texture::restyle_texture(&ctx.paths, &start, &SUEDE, RESTYLE, SUEDE_SIZE, &dir)?;
    let base = dir.join(format!("{}_base.png", SUEDE.name));
    let bytes = std::fs::read(&master).map_err(|e| io_err(&master, e))?;
    let even = |(window, spread): (usize, f32)| -> Result<PathBuf> {
        let fp = fingerprint(&[&bytes, &window.to_le_bytes(), &spread.to_le_bytes()]);
        let neutral = dir.join(format!("{}_neutral_{}.png", SUEDE.name, &fp[..12]));
        if !neutral.is_file() {
            let im = img::neutral_luma(&img::load(&master)?, window, spread);
            img::save_png(&im, &neutral, false, true)?;
        }
        Ok(neutral)
    };
    let naps = [even(NAP)?, even(FINE_NAP)?];
    if let Some(masters) = &ctx.paths.masters {
        let to = masters.join("comfyui");
        std::fs::create_dir_all(&to).map_err(|e| io_err(&to, e))?;
        for file in [&begun, &base, &master, &naps[0], &naps[1]] {
            if let Some(name) = file.file_name() {
                let copy = to.join(name);
                std::fs::copy(file, &copy).map_err(|e| io_err(&copy, e))?;
            }
        }
    }
    rows.0.push(format!(
        "| (no runtime file: rendered into the plate) | seamless suede texture | {SUEDE_SIZE}x{SUEDE_SIZE} | master | comfyui:t50_floodlit::SUEDE (a computed start picture, seed {}, restyled by SDXL base and refiner 1.0 at denoise {RESTYLE} with the canny ControlNet at 0.55, 1024 px, dpmpp_2m karras, joined across its edges, 4x-UltraSharp; master `comfyui\\{}.png`, its start picture, 1024 px base and two neutral copies beside it) seed={} prompt=\"{}\" | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp upscaler | the hood's underside (black), one repeat per {} px, and the strip under the screens (navy), per {} px |",
        nap::SEED,
        SUEDE.name,
        SUEDE.seed,
        SUEDE.prompt,
        plate::NAP_TILE,
        strip::LOOK.tile
    ));
    Ok(naps)
}

/// The suede strip under the screens at the three keys, box-filtered to 1:1.
fn strips(ctx: &Ctx, nap: &Path) -> Result<(Scene, Vec<Img>)> {
    let [x, y, w, h] = strip::FRAME;
    let parts = strip::parts(nap, [&strip::LOOK; 2]);
    let mut sc = scene("t50_strip", Frame::rect(x, y, w, h), FINE, parts);
    // Each px on screen is the middle of sixteen, and of four groups of lights.
    sc.samples = SAMPLES / 4;
    let rigs: Vec<Value> = strip::passes(&sc.rigs()).iter().map(Rig::to_json).collect();
    let groups = rigs.len() / SWING.len();
    let keys = render_apart(ctx, &sc, rigs, groups)?
        .chunks(groups)
        .map(|key| {
            let mut lit = strip::mixed(key, FINE);
            strip::calm(&mut lit, FINE);
            strip::dye(&mut lit, FINE);
            img::box_down(&lit, FINE)
        })
        .collect();
    Ok((sc, keys))
}

/// Everything round the dial, under the studio at the three keys.
fn housing(ctx: &Ctx, rows: &mut Rows, [nap, fine_nap]: &[PathBuf; 2]) -> Result<()> {
    let [x, y, w, h] = COCKPIT;
    let mut parts = plate::pod();
    parts.extend(plate::lamp_window(false));
    parts.push(plate::shroud());
    parts.extend(plate::wings(nap));
    let sc = scene("t50_housing", Frame::rect(x, y, w, h), MASTER, parts);
    let [knee, cap] = METAL;
    let mut keys = Vec::new();
    let (strip_scene, strips) = strips(ctx, fine_nap)?;
    let groups = strip::GROUPS.len();
    for (i, (im, strip)) in render(ctx, &sc, studio(&sc))?.iter().zip(&strips).enumerate() {
        let mut im = img::box_down(im, MASTER);
        without_dial(&mut im, [-x, -y]);
        let dial = [-x, -y];
        grade::navy(&mut im, dial);
        grade::shade_vanes(&mut im, dial);
        grade::dark_foot(&mut im, dial);
        grade::screen_bars(&mut im, dial);
        grade::gleam(&mut im, dial, SWING[i] - SWING[0]);
        grade::dark_knobs(&mut im, dial);
        grade::blast(&mut im, dial);
        strip::lay(&mut im, strip, dial);
        img::cap_highlights(&mut im, knee, cap);
        print::lay(ctx, &mut im, COCKPIT)?;
        let name = format!("housing_k{i}.png");
        let im = finish(im, i as u32);
        let read = checked(&name, &im, Level::Normal)?;
        keys.push((name, im, read));
    }
    for (i, (name, im, read)) in keys.iter().enumerate() {
        let note = format!(
            "at the key {:.0} degrees, box-filtered to 1:1, the strip under the screens from its own scene at {FINE} px a px (master `hero_{}`, pictures {} to {}, a picture for each group of lights), its light turned round the fold as on photo 02 and falling off outwards as on photo 08, half of the nap's relief taken out, the leather turned to 210 degrees, the vanes, the rim's foot, the screen bars and the knobs' faces shaded, the rim's light laid as on photo 08, the metal's grain laid on, highlights rolled off from {knee} towards {cap}, dithered, cut out inside {GLASS} px{read}",
            SWING[i],
            strip_scene.name,
            groups * i,
            groups * (i + 1) - 1
        );
        rows.save(
            ctx,
            name,
            "colour, straight alpha",
            im,
            &blender_row(&sc, i, &note),
            "the pod's tube and lip, leather brows, suede underside and sill, vents, bars, screens, struts and switches; the compact layout cuts its pod out of it",
        )?;
    }
    Ok(())
}

/// The lamps' light on the turned face, one cell per lamp.
fn dial_light(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let sc = scene("t50_face", Frame::square(0.0, 0.0, POD), MASTER, vec![plate::face()]);
    let Some(face) = render(ctx, &sc, vec![far_lamp()])?.pop() else {
        return Err(tool_err("blender", "the face has no picture"));
    };
    let weights = skirt();
    let disc: Vec<Vec<f32>> = unrolled(&face, plate::FACE + 2.0)
        .iter()
        .map(|row| softened(row, &weights))
        .collect();
    let bright = crests(&disc);
    let band = [plate::CAP - 20.0, plate::FACE - 0.5];
    let cells: Vec<Img> = LAMPS
        .iter()
        .map(|l| light_cell(&face_light(&disc, bright, l), FACE_CELL, CREST, band, FACE_LIGHT))
        .collect();
    let [far, height, _] = FAR;
    rows.save(
        ctx,
        "face.png",
        "light, added",
        &finish(img::atlas(&cells, 3), 3),
        &blender_row(
            &sc,
            0,
            &format!("one lamp {far:.0} px off and {height:.0} degrees up, every other light off, turned to 326, 62, 96, 178, 208 and 292 degrees; each streak at its strength on the car's night photo, the brightest at {CREST}"),
        ),
        "each lamp's streaks on the turned face, tinted and added live",
    )?;
    rows.together(ctx, "face", &whole::stacked(&cells), 13)
}

/// The lamps' light on the conical wall, one lamp at twelve and all six, and the wall's own grain.
fn lit_wall(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let wall = finish(grade::wall(WALL_CELL, deep), 4);
    rows.together(ctx, "wall", &whole::turned(&wall), 14)?;
    rows.save(
        ctx,
        "wall.png",
        "light, added",
        &wall,
        "computed from the car's night photo (ref 01): the foot at 0.45 of the lip, the darkest place at 0.4 of the brightest",
        "a lamp's light on the conical wall, turned to its place, tinted and added live",
    )?;
    rows.save(
        ctx,
        "wall_grain.png",
        "black, straight alpha",
        &finish(grade::wall_grain(WALL_CELL), 7),
        "computed: the grain of a blasted surface, as strong as on the car's night photo (ref 01)",
        "lies still over the light on the wall and over the red step on it",
    )
}

/// The gear caps of both layouts, under one lamp at twelve (tops dark, sides lit) and in the light that
/// falls on the housing.
fn caps(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    for (name, r) in [("cap", plate::CAP), ("cap_compact", COMPACT_CAP)] {
        let side = 2 * r as usize + 4;
        let sc = scene(
            &format!("t50_{name}"),
            Frame::square(0.0, 0.0, side as f32),
            MASTER,
            vec![plate::cap(r)],
        );
        let Some(im) = render(ctx, &sc, vec![near_lamp([r - 3.0, 3.0], CAP_POWER)])?.pop() else {
            continue;
        };
        let field = turned(&im, 0.0, side);
        let gain = full_scale(&field, side, [r - 8.0, r]);
        let cap = finish(light_cell(&field, side, gain, [0.0, r], CAP_LIGHT), 5);
        rows.together(ctx, name, &whole::turned(&cap), 15)?;
        rows.save(
            ctx,
            &format!("{name}.png"),
            "light, added",
            &cap,
            &blender_row(&sc, 0, &format!("one lamp at twelve, times {gain:.2}")),
            "a lamp's light on the gear cap, turned to its place, tinted and added live",
        )?;
    }
    caps_by_day(ctx, rows)
}

/// The gear cap under the studio at the three keys: the sheen on its turned top. The compact layout's is
/// the same cap, drawn larger.
fn caps_by_day(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let sc = scene(
        "t50_cap_day",
        Frame::square(0.0, 0.0, 2.0 * plate::CAP + 4.0),
        MASTER,
        vec![plate::cap(plate::CAP)],
    );
    let keys = render(ctx, &sc, studio(&sc))?;
    let [knee, cap] = METAL;
    for (name, r) in [("cap", plate::CAP), ("cap_compact", COMPACT_CAP)] {
        let side = 2 * r as usize + 4;
        let cells: Vec<Img> = keys
            .iter()
            .map(|im| {
                let mut im = im.resize(side, side, false);
                for px in im.data.chunks_exact_mut(4) {
                    for v in px.iter_mut().take(3) {
                        *v = img::srgb_encode(img::srgb_decode(*v) * CAP_DAY);
                    }
                }
                img::cap_highlights(&mut im, knee, cap);
                im
            })
            .collect();
        let file = format!("{name}_day.png");
        let im = finish(img::atlas(&cells, cells.len()), 6);
        let read = checked(&file, &im, Level::Normal)?;
        let note = format!("at the housing's three keys side by side, box-filtered to size, {CAP_DAY} of the housing's light, highlights rolled off from {knee} towards {cap}, dithered{read}");
        rows.save(
            ctx,
            &file,
            "colour, straight alpha",
            &im,
            &blender_row(&sc, 0, &note),
            "the turned metal of the gear cap in the light that reaches it down the tube, tinted by the lit wall and added under the lamps' light",
        )?;
    }
    Ok(())
}

/// One raised block at twelve, lit from the half ring at its left and from the one at its right.
fn blocks(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let [w, h] = CELL;
    let mid = 0.5 * (plate::BLOCK[0] + plate::BLOCK[1]);
    let mats = vec![
        plate::m::block(),
        plate::m::block_edge(),
        plate::m::block_end(),
        plate::m::black(),
    ];
    let part = Part::mesh("block", [0.0, 0.0], 0.0, plate::block(), mats);
    let frame = Frame::rect(-0.5 * w as f32, -mid - 0.5 * h as f32, w as f32, h as f32);
    let sc = scene("t50_block", frame, FINE, vec![part]);
    // A block's edges mirror the lit wall beside it, so the wall is the light: all of it shines inward,
    // and most of all the patch that the edge on its side mirrors.
    let wall = |side: f32| {
        let [r, z, high] = LIT_WALL;
        let strips = (1_u8..=21).map(|k| {
            let off = 8.0 * f32::from(k);
            let [x, y] = polar(r, side * off);
            let near = 0.25 + 4.0 * (-((off - 28.0) / 14.0).powi(2)).exp();
            let size = [8_f32.to_radians() * r, high];
            lamp(&format!("wall_{k}"), [x, y, z], [0.0, 0.0, z], size, BLOCK_POWER * near)
        });
        lit(strips.collect())
    };
    let sides: Vec<Img> = render(ctx, &sc, vec![wall(-1.0), wall(1.0)])?
        .iter()
        .map(|im| img::box_down(im, FINE))
        .collect();
    let peak = sides
        .iter()
        .flat_map(|im| (0..w * h).map(move |i| img::srgb_decode(im.get(i % w, i / w, 1)) * im.get(i % w, i / w, 3)))
        .fold(1e-3, f32::max);
    let cells: Vec<Img> = sides
        .iter()
        .map(|im| {
            Img::from_fn(w, h, 3, |x, y| {
                let v = img::srgb_decode(im.get(x, y, 1)) * im.get(x, y, 3) / peak;
                let (full, green) = (img::srgb_encode(v), img::srgb_encode(v * deep(v * BLOCK_LIGHT)));
                [full, green, full, 1.0]
            })
        })
        .collect();
    rows.save(
        ctx,
        "block.png",
        "light, added",
        &img::atlas(&cells, 2),
        &blender_row(
            &sc,
            0,
            "two cells, lit by the left half of the lit wall and by its right half",
        ),
        "the raised block at each thousand, turned to its place, tinted and added live",
    )
}

/// The strobe's lens, the tyre lamp and the needle.
fn sprites(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let mut parts = plate::pod();
    parts.extend(plate::lamp_window(true));
    let centre = -0.5 * (STROBE[1] + STROBE[2]);
    let frame = Frame::rect(-40.0, centre - 24.0, 80.0, 48.0);
    let sc = scene("t50_strobe", frame, MASTER, parts);
    if let Some(im) = render(ctx, &sc, vec![dark()])?.first() {
        rows.save(
            ctx,
            "strobe.png",
            "grey light, added",
            &strobe_plate(im, centre),
            &blender_row(
                &sc,
                0,
                "the twelve o'clock lens lit from behind, faded out inside 40 px",
            ),
            "the limiter's strobe",
        )?;
    }
    let mut parts = plate::tell_tale("unlit", [-16.0, 0.0], false);
    parts.extend(plate::tell_tale("lit", [16.0, 0.0], true));
    let sc = scene("t50_tell_tale", Frame::rect(-32.0, -16.0, 64.0, 32.0), FINE, parts);
    if let Some(im) = render(ctx, &sc, vec![sc.rig.to_json()])?.first() {
        let mut im = img::box_down(im, FINE);
        img::cap_highlights(&mut im, 0.3, 0.7);
        let im = finish(im, 6);
        let read = checked("tyre_lamp.png", &im, Level::Live)?;
        rows.save(
            ctx,
            "tyre_lamp.png",
            "colour, straight alpha",
            &im,
            &blender_row(&sc, 0, &format!("two cells, the lamp unlit and lit{read}")),
            "the cold-tyre lamp, where the car keeps its oil lamp",
        )?;
    }
    let reach = NEEDLE[2] + 5.0;
    let (w, h) = (16.0, reach - NEEDLE[0] + 4.0);
    let sc = scene("t50_needle", Frame::rect(-0.5 * w, -reach, w, h), FINE, needle());
    let sides = [-1.0, 1.0].map(|k| {
        lamp(
            &format!("side_{k}"),
            [k * 200.0, -130.0, 110.0],
            [0.0, -130.0, 2.0],
            [60.0, 240.0],
            NEEDLE_POWER,
        )
    });
    if let Some(im) = render(ctx, &sc, vec![lit(sides.to_vec())])?.first() {
        let mut im = img::box_down(im, FINE);
        as_bright_as_the_print(&mut im);
        let im = finish(im, 7);
        let read = checked("needle.png", &im, Level::Live)?;
        rows.save(
            ctx,
            "needle.png",
            "colour, straight alpha",
            &im,
            &blender_row(
                &sc,
                0,
                &format!(
                    "lit from both sides alike, so it looks the same at every angle; flanks at {NEEDLE_LIGHT}{read}"
                ),
            ),
            "the needle, turned to the revs",
        )?;
    }
    Ok(())
}

/// Builds every picture and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let dir = ctx.abs(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let mut rows = Rows(Vec::new());
    let nap = suede(ctx, &mut rows)?;
    housing(ctx, &mut rows, &nap)?;
    dial_light(ctx, &mut rows)?;
    lit_wall(ctx, &mut rows)?;
    caps(ctx, &mut rows)?;
    blocks(ctx, &mut rows)?;
    sprites(ctx, &mut rows)?;
    let mut md = format!(
        "# T50Floodlit assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (recipe `tools/asset-forge/src/recipes/t50_floodlit.rs` and its folder, plate v4 from board v5). The masters are in `D:\\FH6\\dashes\\t50_floodlit\\masters\\`. Positions are 4K px round the dial centre: the housing covers {}x{} from ({}, {}); the face's cells (lamps at 326, 62, 96 / 178, 208, 292 degrees clockwise from twelve), the wall and the caps stand round the centre, the wall and the caps with their lamp at twelve; the block and the needle point up. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys; the dial is cut out of them, so the cluster draws its own black disc under it. The pictures of light (`face`, `wall`, the caps, the block) are white light, and the cluster tints and adds them. Their green runs lower than their red and blue on purpose: weak light is deeper in colour than strong light on the car's photo, so do not even it out, and tint them with the lamp's plain colour. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
        COCKPIT[2], COCKPIT[3], COCKPIT[0], COCKPIT[1]
    );
    for r in &rows.0 {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} rows)", rows.0.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    fn verts(p: &Part) -> Vec<[f32; 3]> {
        match &p.shape {
            Shape::Mesh(m) => m.verts.iter().map(|v| [v[0] + p.at[0], v[1] + p.at[1], v[2]]).collect(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn one_dark_group_of_lights_is_fine_and_a_dark_key_is_not() {
        let plain = |v: f32| Img::from_fn(4, 4, 4, |_, _| [v, v, v, 1.0]);
        assert_eq!(fault(&[plain(0.5), plain(0.0)]), None);
        assert!(fault(&[plain(0.0), plain(0.05)]).is_some());
        assert!(fault(&[plain(0.0)]).is_some());
    }

    #[test]
    fn the_wings_mirror_each_other_on_the_plate_and_outside_the_dial() {
        let [x, y, w, h] = COCKPIT;
        let parts = plate::wings(Path::new("suede.png"));
        for pair in parts.chunks(2) {
            let (r, l) = (verts(&pair[0]), verts(&pair[1]));
            assert_eq!(r.len(), l.len());
            let same = |a: f32, b: f32| (a - b).abs() < 1e-3;
            assert!(r.iter().zip(&l).all(|(a, b)| same(a[0], -b[0]) && same(a[1], b[1])));
            // Two hides never fold alike: only the brows differ, and only by the depth of a fold.
            let apart = r.iter().zip(&l).map(|(a, b)| (a[2] - b[2]).abs()).fold(0.0, f32::max);
            if pair[0].name.starts_with("brow") {
                assert!((0.2..4.0).contains(&apart), "{apart}");
            } else {
                assert_eq!(apart, 0.0, "{}", pair[0].name);
            }
        }
        for p in &parts {
            let v = verts(p);
            assert!(!v.is_empty(), "{}", p.name);
            for [px, py, _] in v {
                assert!(
                    px > x && px < x + w && py > y && py < y + h,
                    "{} leaves the plate at {px} {py}",
                    p.name
                );
                // The pod's ring covers everything under 257 px; no wing shows inside it.
                assert!(px.hypot(py) > 200.0, "{} stands in the dial at {px} {py}", p.name);
            }
        }
    }

    #[test]
    fn the_panel_under_the_dial_stays_on_the_plate_and_out_of_the_dial() {
        let [x, y, w, h] = COCKPIT;
        let shroud = verts(&plate::shroud());
        assert!(!shroud.is_empty());
        for [px, py, _] in shroud {
            assert!(px > x && px < x + w && py > y && py < y + h, "{px} {py}");
            assert!(px.hypot(py) > GLASS + 5.0, "the panel stands in the dial at {px} {py}");
        }
    }

    #[test]
    fn a_block_has_a_flat_top_between_its_edges_and_a_bevel_at_its_inner_end() {
        let m = plate::block();
        assert_eq!(m.faces.len(), m.mats.len());
        // The area of a slot, seen from above.
        let area = |slot: u8| -> f32 {
            let of = |f: &Vec<u32>| {
                let q: Vec<[f32; 3]> = f.iter().map(|&i| m.verts[i as usize]).collect();
                let n = q.len();
                0.5 * (0..n)
                    .map(|i| q[i][0] * q[(i + 1) % n][1] - q[(i + 1) % n][0] * q[i][1])
                    .sum::<f32>()
                    .abs()
            };
            m.faces
                .iter()
                .zip(&m.mats)
                .filter(|(_, &s)| s == slot)
                .map(|(f, _)| of(f))
                .sum()
        };
        let [r0, r1] = plate::BLOCK;
        let (top, edges, end, sides) = (area(0), area(1), area(2), area(3));
        assert!((top + edges + end - 9.8 * (r1 - r0)).abs() < 0.1, "{top} {edges} {end}");
        assert!((end - 9.8 * 3.2).abs() < 0.1 && top > edges && sides < 0.01);
        assert!(m.verts.iter().all(|v| v[2] >= -1.0 && v[2] < 21.0));
    }

    #[test]
    fn weak_light_is_deeper_in_colour_as_on_the_cars_photo() {
        // Green over blue on photo 01, on the wall and on the face, by the strength of the blue.
        for (blue, green) in [
            (0.06, 0.28),
            (0.20, 0.33),
            (0.32, 0.40),
            (0.50, 0.50),
            (0.75, 0.65),
            (2.0, 0.65),
        ] {
            assert!((0.65 * deep(blue) - green).abs() < 0.02, "at a blue of {blue}");
        }
    }

    #[test]
    fn the_band_has_a_notch_at_every_place_but_the_key() {
        let parts = plate::pod();
        let band = parts.iter().find(|p| p.name == "band").map(verts).unwrap_or_default();
        // The middle of the tilted face, all the way round: a notch lies deeper than the face.
        let floor: Vec<f32> = band
            .iter()
            .filter(|v| (v[0].hypot(v[1]) - 262.7).abs() < 0.01 && v[2] < 62.0)
            .map(|v| v[0].atan2(-v[1]).to_degrees().rem_euclid(360.0))
            .collect();
        let mut places: Vec<i32> = floor.iter().map(|a| (a / 2.25).round() as i32).collect();
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), 153, "160 places less the seven the key block takes");
        assert!(places.iter().all(|&k| k > 3 && k < 157));
    }

    #[test]
    fn the_face_is_turned_finer_than_the_screen() {
        let p = plate::face_profile();
        let grooves = p.points.iter().filter(|q| q.sharp).count();
        assert!((250..320).contains(&grooves), "{grooves} grooves");
        assert!(p.points.windows(2).all(|w| w[1].r > w[0].r));
        assert!(p.points.iter().all(|q| q.z <= 0.0 && q.z > -1.0));
        assert_eq!(p, plate::face_profile(), "the same grooves on every build");
        // Some flank of the cuts mirrors a lamp FAR[1] degrees up straight at the driver.
        let steepest = p
            .points
            .windows(2)
            .map(|w| ((w[1].z - w[0].z) / (w[1].r - w[0].r)).abs())
            .fold(0.0, f32::max);
        assert!(steepest > ((90.0 - FAR[1]) * 0.5).to_radians().tan(), "{steepest}");
    }

    /// A dial's picture with one straight streak through the hub, from twelve to six.
    fn streaked() -> Img {
        let n = POD as usize * MASTER;
        Img::from_fn(n, n, 4, |x, _| {
            let v = if (x as f32 + 0.5 - n as f32 * 0.5).abs() < 6.0 {
                0.8
            } else {
                0.0
            };
            [v, v, v, 1.0]
        })
    }

    /// The value of a square cell at radius `r` and `deg` degrees clockwise from twelve.
    fn at(field: &[f32], side: usize, r: f32, deg: f32) -> f32 {
        let [x, y] = polar(r, deg);
        let half = side as f32 * 0.5;
        field[(y + half) as usize * side + (x + half) as usize]
    }

    #[test]
    fn light_is_read_as_light() {
        let im = Img::from_fn(8, 8, 4, |_, _| [0.5, 0.5, 0.5, 0.5]);
        assert!((light(&im, 0.0, 0.0, 1.0) - 0.5 * 0.214).abs() < 1e-3);
    }

    #[test]
    fn one_lamp_turns_to_every_place() {
        let field = turned(&streaked(), 62.0, FACE_CELL);
        for r in [100.0, 150.0, 200.0] {
            assert!(at(&field, FACE_CELL, r, 62.0) > 0.5, "the streak at {r} px");
            assert!(at(&field, FACE_CELL, r, 71.0) < 0.05);
        }
    }

    #[test]
    fn every_streak_has_the_strength_of_the_cars() {
        let weights = skirt();
        assert!((2.0 * weights.iter().sum::<f32>() - weights[0] - 1.0).abs() < 1e-3);
        let disc: Vec<Vec<f32>> = unrolled(&streaked(), plate::FACE + 2.0)
            .iter()
            .map(|row| softened(row, &weights))
            .collect();
        let bright = crests(&disc);
        for lamp in &LAMPS {
            let field = face_light(&disc, bright, lamp);
            for (k, turn) in [(0, 0.0), (1, 180.0)] {
                // Over many rings, so that the lathe marks cancel.
                let along: f32 = (0..40)
                    .map(|j| at(&field, FACE_CELL, 90.0 + j as f32, lamp.deg + turn))
                    .sum();
                let got = along / 40.0 / lamp.ray[k];
                assert!((0.7..1.6).contains(&got), "lamp {} streak {k}: {got}", lamp.deg);
                assert!(lamp.ray[k] * lamp.rim[k] * CREST < 0.87, "no room for the lathe marks");
            }
        }
        let [weak, strong] = LAMPS
            .iter()
            .flat_map(|l| l.ray)
            .fold([1.0_f32, 0.0], |[a, b], v| [a.min(v), b.max(v)]);
        assert!(strong > 10.0 * weak, "over ten times from the weakest to the strongest");
    }

    #[test]
    fn the_lathe_marks_are_as_strong_as_on_the_car() {
        let ring: Vec<f32> = (80..206)
            .map(|r| (0..8).map(|k| marks(r as f32 + k as f32 / 8.0)).sum::<f32>() / 8.0)
            .collect();
        let mean = ring.iter().sum::<f32>() / ring.len() as f32;
        let spread = (ring.iter().map(|v| (v / mean - 1.0).powi(2)).sum::<f32>() / ring.len() as f32).sqrt();
        assert!((0.02..0.09).contains(&spread), "{spread}");
    }

    #[test]
    fn a_picture_of_light_keeps_to_its_ring_and_weak_light_deepens() {
        let side = 40;
        let cell = light_cell(&vec![0.05; side * side], side, 2.0, [8.0, 16.0], 1.0);
        let value = |x: usize, ch: usize| img::srgb_decode(cell.get(x, side / 2, ch));
        assert!((value(32, 0) - 0.1).abs() < 1e-3);
        assert!(value(32, 1) < 0.8 * value(32, 0), "weak light keeps less green");
        assert_eq!((value(22, 0), value(38, 0)), (0.0, 0.0));
        let full = light_cell(&vec![1.0; side * side], side, 1.0, [8.0, 16.0], 1.0);
        assert!((full.get(32, side / 2, 1) - full.get(32, side / 2, 0)).abs() < 1e-6);
    }

    #[test]
    fn the_brightest_light_becomes_full_scale() {
        let side = 100;
        let field: Vec<f32> = (0..side * side)
            .map(|i| if radius(i, side) < 30.0 { 0.25 } else { 9.0 })
            .collect();
        assert!((full_scale(&field, side, [0.0, 30.0]) - 4.0).abs() < 1e-3);
        assert_eq!(full_scale(&field, side, [500.0, 600.0]), 1.0);
    }

    #[test]
    fn the_studio_lights_nothing_inside_the_lip() {
        let mut im = Img::from_fn(600, 600, 4, |_, _| [0.5; 4]);
        without_dial(&mut im, [300.0, 300.0]);
        assert_eq!([im.get(300, 300, 3), im.get(300 + 231, 300, 3)], [0.0; 2]);
        assert_eq!(im.get(300 + 236, 300, 3), 0.5, "the lip stays whole");
        assert_eq!(im.get(300 + 236, 300, 0), 0.5);
    }

    #[test]
    fn a_part_that_would_come_back_is_not_written() {
        // Turned metal with a soft crest over 4% of it, then the same with its highlight left alone.
        let bar = |peak: f32| {
            Img::from_fn(120, 120, 4, |x, y| {
                let d = (y as f32 - 60.0) / 3.0;
                let grain = 1.0 + 0.2 * (img::hash_unit(x as u32, y as u32, 0, 9) - 0.5);
                let v = img::srgb_encode((0.012 + peak * (-0.5 * d * d).exp()) * grain);
                [v, v, v, 1.0]
            })
        };
        let mut soft = bar(0.25);
        img::cap_highlights(&mut soft, METAL[0], METAL[1]);
        assert!(checked("soft", &finish(soft, 0), Level::Normal).is_ok_and(|read| read.contains("normal")));
        assert!(checked("glaring", &bar(0.9), Level::Normal).is_err());
        assert!(checked("needle", &bar(0.9), Level::Live).is_ok());
    }

    #[test]
    fn a_lamp_is_brightest_at_its_own_place() {
        assert!((-8_i8..8).all(|k| (bell(f32::from(k) * 8.0) < bell(f32::from(k + 1) * 8.0)) == (k < 0)));
        let near = near_lamp([plate::CAP - 3.0, 3.0], CAP_POWER);
        assert_eq!(near["lights"].as_array().map(Vec::len), Some(31));
        // A streak as bright at the cap as at the rim needs a lamp many dials away.
        const { assert!(FAR[0] > 30.0 * plate::FACE) };
    }

    #[test]
    fn the_strobe_stays_inside_its_box() {
        let im = Img::from_fn(160, 96, 4, |_, _| [1.0; 4]);
        let s = strobe_plate(&im, -0.5 * (STROBE[1] + STROBE[2]));
        assert!(s.w <= 42 && s.h <= 42);
        for x in 0..s.w {
            for y in 0..s.h {
                if x == 0 || y == 0 || x + 1 == s.w || y + 1 == s.h {
                    assert!(s.get(x, y, 0) < 0.01, "light at the box's edge {x} {y}");
                }
            }
        }
        assert!(s.get(s.w / 2, s.h / 2, 0) > 0.95);
    }

    #[test]
    fn the_needle_is_as_white_as_the_print() {
        // Grey flanks beside a darker ridge, and a red tip in the upper half.
        let mut im = Img::from_fn(28, 40, 4, |x, y| match (x, y) {
            (12..=15, _) => [0.5, 0.5, 0.5, 1.0],
            (_, 0..=3) => [0.7, 0.1, 0.1, 1.0],
            _ => [0.75, 0.75, 0.75, 1.0],
        });
        as_bright_as_the_print(&mut im);
        let light = |x: usize, y: usize| img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2));
        assert!((light(3, 30) - NEEDLE_LIGHT).abs() < 0.01);
        assert!(light(13, 30) < 0.5 * NEEDLE_LIGHT, "the ridge stays grey");
        assert!(im.get(3, 1, 0) > 4.0 * im.get(3, 1, 1), "the tip stays red");
    }

    #[test]
    fn the_needle_points_up_with_a_red_tip() {
        let parts = needle();
        assert_eq!(parts.len(), 2);
        let top = |p: &Part| verts(p).iter().map(|v| -v[1]).fold(f32::MIN, f32::max);
        assert_eq!(top(&parts[0]), NEEDLE[1]);
        assert_eq!(top(&parts[1]), NEEDLE[2]);
        // It ends in a flat, not in a hairline, and short of the raised blocks.
        const { assert!(NEEDLE[2] < plate::BLOCK[0] - 5.0) };
        let tip = verts(&parts[1])
            .iter()
            .filter(|v| -v[1] == NEEDLE[2])
            .map(|v| v[0])
            .fold(0.0, f32::max);
        assert_eq!(tip, NEEDLE_HALF[1]);
    }
}
