//! T50Floodlit's bespoke assets (`assets/clusters/t50_floodlit/`, ledger
//! `assets/clusters/t50_floodlit/ASSETS.md`), set `t50_floodlit`: plate v4 from board v5 (R0 PASS
//! 2026-12-22; generator, renders and measurements in `D:\FH6\dashes\t50_floodlit\boards\v5\`).
//!
//! 1. **Suede (ComfyUI, SDXL):** one seamless 4096 px master of split suede, evened out to a
//!    neutral nap. It covers the hood's underside in black and the sill in blue, where the car
//!    wears it. SDXL paints the material only; every form is modelled.
//! 2. **Hardware (Blender, Cycles, the hero library):** the whole cockpit view in one scene at
//!    true heights ([`plate`]), under the rest key and the two G-swing keys. Metals keep their real
//!    colour and the scene is exposed three stops down, so broad sources model every surface; every
//!    still highlight then rolls off. The compact layout cuts its pod out of the same picture and
//!    lays its larger gear cap over it.
//! 3. **Lamps:** the light of the face's six hidden lamps, one picture per lamp with every other
//!    light off, in the drive's blue and in the shift's amber. The cluster adds them, each at its
//!    own level, so the build-up and the shift change the light and never the hardware. The
//!    limiter's red wall is one more picture.
//! 4. **Sprites:** the twelve o'clock strobe's lens, the tyre lamp unlit and lit, the scale's
//!    raised block at twelve angles, and the needle lit from either side.
//!
//! Live and therefore not here: the numerals, the rail and ticks, the gear, the panes' figures.
//!
//! `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (local
//! card, under the local GPU lock). The cluster draws its procedural hardware when the files are
//! missing.
mod plate;
mod sculpt;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::bpy::HERO;
use crate::hero::frame::{Frame, PX};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{plate_stats, Passes, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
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
/// Where a still highlight starts to roll off, and what it never reaches (linear luminance).
const METAL: [f32; 2] = [0.12, 0.35];
/// Exposure of the studio passes (stops).
const EXPOSURE: f32 = -3.0;
/// The hidden lamps under the lip: degrees clockwise from twelve and strength (board v5, read off
/// the car's night photo).
const LAMPS: [[f32; 2]; 6] = [
    [326.0, 0.85],
    [62.0, 1.0],
    [96.0, 0.5],
    [178.0, 0.55],
    [208.0, 0.4],
    [292.0, 0.45],
];
/// The lamps' colours: the drive, the shift and the limiter.
const BLUE: [f32; 3] = [0.085, 0.40, 1.0];
const AMBER: [f32; 3] = [1.0, 0.27, 0.03];
const RED: [f32; 3] = [1.0, 0.035, 0.015];
/// How far the brightest streak is driven: strong light pales, to the eye as to a camera.
const HEAT: f32 = 2.6;
/// The lamps' radius and height over the face.
const LAMP: [f32; 2] = [224.0, 50.0];
/// The strobe's box round the lens at twelve: half its width, and its radii. All of its light
/// stays inside, so it covers less than 42 px on its longest side.
const STROBE: [f32; 3] = [20.0, 239.0, 254.0];
/// The block sprites: one every 30 degrees, and each cell's width and height.
const TURNS: usize = 12;
const CELL: [usize; 2] = [16, 34];
/// The gear cap's radius in the compact layout.
const COMPACT_CAP: f32 = 106.0;
/// The needle: where it leaves the gear cap, where its red tip starts and where it ends, and half
/// its width at both ends.
const NEEDLE: [f32; 3] = [79.5, 188.0, 197.0];
const NEEDLE_HALF: [f32; 2] = [5.0, 2.5];

/// The suede. The prompt names the raw material only, so SDXL paints no instrument into it.
const SUEDE: Recipe = Recipe {
    name: "t50_suede",
    prompt: "extreme macro photograph of fine split suede leather, short dense velvety nap, tiny soft fibres \
             brushed lightly in one direction, faint patches where the nap lies the other way, uniform matte \
             charcoal colour, a completely flat fabric surface filling the whole frame, top-down, even soft \
             diffuse light, seamless tileable texture, physically based material scan",
    negative: "stitching, seams, quilting, piping, holes, perforation, leather pores, pebble grain, wrinkles, \
               folds, creases, woven fabric, knit, long fur, carpet, hair, stains, scratches, plastic, glossy \
               reflections",
    seed: 50_120,
};
/// The suede master's side.
const SUEDE_SIZE: usize = 4096;
/// The neutral copy: its window (px) and the spread of one deviation.
const NAP: (usize, f32) = (64, 0.14);

/// The film light: the library's hero rig, plus four broad faint sources round the horizon so the
/// tilted faces mirror something, exposed three stops down.
fn film() -> Rig {
    let span = COCKPIT[2];
    let mut rig = Rig::hero(span, SWING[0]).at(0.0, 10.0, 0.0);
    rig.exposure = EXPOSURE;
    rig.hdri_rot = 0.0;
    for (name, az) in [("below", 90.0), ("right", 0.0), ("above", -90.0), ("left", 180.0)] {
        rig.lights
            .push(Light::soft(name, az, 30.0, span * 2.2, span * 1.3, 0.30));
    }
    rig
}

/// Local px to Blender's units, y up.
fn blender([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x * PX, -y * PX, z * PX]
}

/// One hidden lamp, every other light off: a strip under the lip that grazes the face, and a
/// fainter one that washes the conical wall behind it.
fn lamp(deg: f32) -> Value {
    let on = |r: f32, z: f32| {
        let [x, y] = polar(r, deg);
        blender([x, y, z])
    };
    let strip = |name: &str, at: [f32; 3], aim: [f32; 3], size: [f32; 2], energy: f32| {
        json!({
            "name": name, "loc": at, "target": aim, "size": size.map(|v| v * PX),
            "energy": energy, "color": [1.0, 1.0, 1.0], "strip": true,
        })
    };
    json!({
        "lights": [
            strip("lamp", on(LAMP[0], LAMP[1]), on(150.0, 0.0), [40.0, 4.0], 60.0),
            strip("wash", on(206.0, 62.0), on(232.0, 30.0), [70.0, 6.0], 30.0),
        ],
        "hdri": 0.0, "hdri_rot": 0.0, "exposure": 0.0,
    })
}

/// No light but the parts' own.
fn dark() -> Value {
    json!({ "lights": [], "hdri": 0.0, "hdri_rot": 0.0, "exposure": 0.0 })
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
    let mut images = Vec::with_capacity(files.len());
    for f in &files {
        let im = img::load(f)?;
        if let Some(why) = plate_stats(&im).fault() {
            return Err(tool_err("blender", format!("{}: {why}", f.display())));
        }
        images.push(im);
    }
    std::fs::write(&mark, &fp).map_err(|e| io_err(&mark, e))?;
    Ok(images)
}

/// How far a lamp's streak leaves the lamp's own angle at radius `r` (degrees): the driver's eye
/// stands 9 degrees over the dial's axis, so a turned face mirrors the lamp a little beside it.
/// `far` is the second streak, across the dial.
fn bend(lamp: f32, r: f32, far: bool) -> f32 {
    const REACH: f32 = 222.0;
    let from = polar(REACH, lamp);
    let tilt = 9.0_f32.to_radians().sin();
    let mut off = 0.0;
    for _ in 0..30 {
        let th = if far { lamp + 180.0 + off } else { lamp - off };
        let p = polar(r, th);
        let d = ((from[0] - p[0]).powi(2) + (from[1] - p[1]).powi(2) + 256.0).sqrt();
        off = (d * tilt * th.to_radians().sin() / REACH)
            .clamp(-1.0, 1.0)
            .asin()
            .to_degrees();
    }
    off
}

/// Linear light of a picture's pixel at `(x, y)` px round its centre, `scale` px per 4K px.
fn light(im: &Img, x: f32, y: f32, scale: f32) -> f32 {
    let (u, v) = (x * scale + im.w as f32 * 0.5, y * scale + im.h as f32 * 0.5);
    let at = |ch: usize| im.sample(u, v, ch, false);
    img::luma(
        img::srgb_decode(at(0)),
        img::srgb_decode(at(1)),
        img::srgb_decode(at(2)),
    ) * at(3)
}

/// A lamp's light on the pod at 1:1 (linear, row by row), its streaks bent as the driver sees them.
fn light_field(im: &Img, deg: f32) -> Vec<f32> {
    let side = POD as usize;
    let table: Vec<[f32; 2]> = (0..=plate::FACE as usize + 1)
        .map(|r| [bend(deg, r as f32, false), bend(deg, r as f32, true)])
        .collect();
    let at = |x: f32, y: f32| {
        let r = x.hypot(y);
        if r <= plate::CAP + 0.5 || r >= plate::FACE - 0.5 {
            return light(im, x, y, MASTER as f32);
        }
        let th = x.atan2(-y).to_degrees();
        let [near, far] = table[r as usize];
        let turn = lerp(-far, near, 0.5 + 0.5 * (th - deg).to_radians().cos());
        let [sx, sy] = polar(r, th + turn);
        light(im, sx, sy, MASTER as f32)
    };
    (0..side * side)
        .map(|i| {
            let x = (i % side) as f32 - POD * 0.5;
            let y = (i / side) as f32 - POD * 0.5;
            0.25 * (at(x + 0.25, y + 0.25) + at(x + 0.75, y + 0.25) + at(x + 0.25, y + 0.75) + at(x + 0.75, y + 0.75))
        })
        .collect()
}

/// The gain that takes the brightest `share` of the light on the turned face to 1.
fn full_scale(fields: &[Vec<f32>], share: f32) -> f32 {
    let side = POD as usize;
    let mut lit: Vec<f32> = fields
        .iter()
        .flat_map(|f| f.iter().enumerate())
        .filter(|(i, _)| {
            let x = (i % side) as f32 + 0.5 - POD * 0.5;
            let y = (i / side) as f32 + 0.5 - POD * 0.5;
            (plate::CAP + 4.0..plate::FACE - 4.0).contains(&x.hypot(y))
        })
        .map(|(_, &v)| v)
        .collect();
    if lit.is_empty() {
        return 1.0;
    }
    lit.sort_by(f32::total_cmp);
    let k = ((1.0 - share) * (lit.len() - 1) as f32) as usize;
    1.0 / lit[k].max(1e-4)
}

/// The colour of `v` times the light of a full streak.
fn glow(v: f32, colour: [f32; 3]) -> [f32; 3] {
    colour.map(|c| img::srgb_encode(1.0 - (-HEAT * v * c).exp()))
}

/// The six lamps' pictures in one colour, three to a row.
fn lamp_sheet(fields: &[Vec<f32>], gain: f32, colour: [f32; 3]) -> Img {
    let side = POD as usize;
    let cells: Vec<Img> = fields
        .iter()
        .zip(LAMPS)
        .map(|(f, [_, strength])| {
            Img::from_fn(side, side, 3, |x, y| {
                let [r, g, b] = glow(f[y * side + x] * gain * strength, colour);
                [r, g, b, 1.0]
            })
        })
        .collect();
    img::atlas(&cells, 3)
}

/// The conical wall in the limiter's red, opaque: the light of all six lamps together.
fn red_wall(fields: &[Vec<f32>], gain: f32) -> Img {
    let side = POD as usize;
    Img::from_fn(side, side, 4, |x, y| {
        let r = (x as f32 + 0.5 - POD * 0.5).hypot(y as f32 + 0.5 - POD * 0.5);
        let sum: f32 = fields
            .iter()
            .zip(LAMPS)
            .map(|(f, [_, strength])| f[y * side + x] * strength)
            .sum();
        let [cr, cg, cb] = glow(sum * gain, RED);
        [
            cr,
            cg,
            cb,
            ease((r - plate::FACE) / 1.5) * ease((plate::WALL - r) / 1.5),
        ]
    })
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
        let v = light(im, x, y - centre, MASTER as f32) / img::srgb_decode(peak);
        let v = img::srgb_encode((v * fade).clamp(0.0, 1.0));
        [v, v, v, 1.0]
    })
}

/// The part of `im` round `(cx, cy)` px, turned `deg` back to upright: `w` x `h` px at 1:1 with
/// straight alpha, 4 x 4 samples a pixel.
fn upright(im: &Img, [cx, cy]: [f32; 2], deg: f32, [w, h]: [usize; 2]) -> Img {
    let (s, c) = deg.to_radians().sin_cos();
    let scale = FINE as f32;
    Img::from_fn(w, h, 4, |px, py| {
        let mut sum = [0.0_f32; 4];
        for k in 0..16 {
            let u = px as f32 + ((k % 4) as f32 + 0.5) / 4.0 - w as f32 * 0.5;
            let v = py as f32 + ((k / 4) as f32 + 0.5) / 4.0 - h as f32 * 0.5;
            let (x, y) = (cx + u * c - v * s, cy + u * s + v * c);
            let (mx, my) = (x * scale + im.w as f32 * 0.5, y * scale + im.h as f32 * 0.5);
            let a = im.sample(mx, my, 3, false);
            for (ch, acc) in sum.iter_mut().enumerate().take(3) {
                *acc += img::srgb_decode(im.sample(mx, my, ch, false)) * a;
            }
            sum[3] += a;
        }
        let a = sum[3].max(1e-6);
        let rgb = [sum[0], sum[1], sum[2]].map(|v| img::srgb_encode(v / a));
        [rgb[0], rgb[1], rgb[2], sum[3] / 16.0]
    })
}

/// The needle, pointing up: two milled facets that meet in a ridge over a dark edge, and a red tip.
fn needle() -> Vec<Part> {
    let [r0, r1, r2] = NEEDLE;
    let half = |r: f32| lerp(NEEDLE_HALF[0], NEEDLE_HALF[1], (r - r0) / (r2 - r0));
    let row = |r: f32| -> Vec<[f32; 3]> {
        let w = half(r);
        [(-1.0, 0.0), (-0.86, 1.0), (0.0, 3.4), (0.86, 1.0), (1.0, 0.0)]
            .map(|(x, z)| [x * w, -r, z])
            .to_vec()
    };
    let edge = |j: usize| u8::from(j == 1 || j == 2);
    let blade = sculpt::net(&[row(r1), row(r0)], false, edge, |_| true);
    let tip = sculpt::net(&[row(r2), row(r1)], false, edge, |_| true);
    let o = [0.0, 0.0];
    vec![
        Part::mesh("needle", o, 0.0, blade, vec![plate::m::black(), plate::m::needle()]),
        Part::mesh(
            "needle_tip",
            o,
            0.0,
            tip,
            vec![plate::m::black(), plate::m::needle_tip()],
        ),
    ]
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
}

/// How a picture was made, for its row.
fn blender_row(sc: &Scene, pass: usize, note: &str) -> String {
    format!(
        "blender:hero (Cycles, {SAMPLES} samples, seed 0, orthographic; master `hero_{}\\beauty_{pass}.png`) {note}",
        sc.name
    )
}

/// Makes the suede, its neutral copy and its row, and returns the neutral copy.
fn suede(ctx: &Ctx, rows: &mut Rows) -> Result<PathBuf> {
    let dir = ctx.scratch("t50_floodlit")?.join("comfyui");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let master = texture::make_texture(&ctx.paths, &SUEDE, SUEDE_SIZE, &dir)?;
    let bytes = std::fs::read(&master).map_err(|e| io_err(&master, e))?;
    let (window, spread) = NAP;
    let fp = fingerprint(&[&bytes, &window.to_le_bytes(), &spread.to_le_bytes()]);
    let neutral = dir.join(format!("{}_neutral_{}.png", SUEDE.name, &fp[..12]));
    if !neutral.is_file() {
        img::save_png(
            &img::neutral_luma(&img::load(&master)?, window, spread),
            &neutral,
            false,
            true,
        )?;
    }
    if let Some(masters) = &ctx.paths.masters {
        let to = masters.join("comfyui");
        std::fs::create_dir_all(&to).map_err(|e| io_err(&to, e))?;
        for file in [&master, &neutral] {
            if let Some(name) = file.file_name() {
                let copy = to.join(name);
                std::fs::copy(file, &copy).map_err(|e| io_err(&copy, e))?;
            }
        }
    }
    rows.0.push(format!(
        "| (no runtime file: rendered into the plate) | seamless suede texture | {SUEDE_SIZE}x{SUEDE_SIZE} | master | comfyui:t50_floodlit::SUEDE (SDXL base and refiner 1.0, 1024 px, dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp; master `comfyui\\{}.png`, neutral copy beside it) seed={} prompt=\"{}\" | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp upscaler | the hood's underside (black) and the sill (blue), one repeat per {} px |",
        SUEDE.name,
        SUEDE.seed,
        SUEDE.prompt,
        plate::NAP_TILE
    ));
    Ok(neutral)
}

/// The still hardware: the cockpit plate, and the compact layout's gear cap.
fn hardware(ctx: &Ctx, rows: &mut Rows, nap: &Path) -> Result<()> {
    let [x, y, w, h] = COCKPIT;
    let mut parts = plate::pod();
    parts.push(plate::cap(plate::CAP));
    parts.extend(plate::lamp_window(false));
    parts.extend(plate::wings(nap));
    let views = [
        (
            scene("t50_cockpit", Frame::rect(x, y, w, h), MASTER, parts),
            "cockpit",
            "the cockpit view's still hardware: the pod with its turned face and gear cap, leather brows, suede underside and sill, vents, bars, screens, struts and switches; the compact layout cuts its pod out of it",
        ),
        (
            scene(
                "t50_cap",
                Frame::square(0.0, 0.0, 2.0 * COMPACT_CAP + 4.0),
                MASTER,
                vec![plate::cap(COMPACT_CAP)],
            ),
            "cap",
            "the compact layout's larger gear cap",
        ),
    ];
    let [knee, cap] = METAL;
    for (sc, file, what) in &views {
        for (i, im) in render(ctx, sc, studio(sc))?.iter().enumerate() {
            let mut im = img::box_down(im, MASTER);
            img::cap_highlights(&mut im, knee, cap);
            let note = format!("at the key {:.0} degrees, highlights rolled off under {cap}", SWING[i]);
            rows.save(
                ctx,
                &format!("{file}_k{i}.png"),
                "colour, straight alpha",
                &im,
                &blender_row(sc, i, &note),
                what,
            )?;
        }
    }
    Ok(())
}

/// The hidden lamps' light in both colours, the limiter's red wall and the strobe's lens.
fn lamps(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let mut parts = plate::pod();
    parts.push(plate::cap(plate::CAP));
    parts.extend(plate::lamp_window(false));
    let sc = scene("t50_lamps", Frame::square(0.0, 0.0, POD), MASTER, parts);
    let images = render(ctx, &sc, LAMPS.iter().map(|&[deg, _]| lamp(deg)).collect())?;
    let fields: Vec<Vec<f32>> = images
        .iter()
        .zip(LAMPS)
        .map(|(im, [deg, _])| light_field(im, deg))
        .collect();
    let gain = full_scale(&fields, 0.002);
    let note = format!(
        "passes 0 to 5, one hidden lamp each at 326, 62, 96, 178, 208 and 292 degrees with every other light off; streaks bent for an eye 9 degrees over the axis, times {gain:.2}, then the lamp's strength and colour"
    );
    for (file, colour, what) in [
        (
            "light_blue.png",
            BLUE,
            "the lamps' light in the drive, one cell per lamp",
        ),
        (
            "light_amber.png",
            AMBER,
            "the lamps' light at the shift, one cell per lamp",
        ),
    ] {
        rows.save(
            ctx,
            file,
            "light, added",
            &lamp_sheet(&fields, gain, colour),
            &blender_row(&sc, 0, &note),
            what,
        )?;
    }
    rows.save(
        ctx,
        "wall_red.png",
        "colour, straight alpha",
        &red_wall(&fields, gain),
        &blender_row(&sc, 0, "the conical wall of the same six passes together, in red"),
        "the wall on the limiter",
    )?;
    let mut parts = plate::pod();
    parts.extend(plate::lamp_window(true));
    let centre = -0.5 * (STROBE[1] + STROBE[2]);
    let sc = scene(
        "t50_strobe",
        Frame::rect(-40.0, centre - 24.0, 80.0, 48.0),
        MASTER,
        parts,
    );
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
    Ok(())
}

/// The scale's raised block at every 30 degrees, side by side and upright, the tyre lamp and the
/// needle.
fn sprites(ctx: &Ctx, rows: &mut Rows) -> Result<()> {
    let [knee, cap] = METAL;
    let mats = || vec![plate::m::block(), plate::m::block_edge(), plate::m::black()];
    let parts = (0..TURNS)
        .map(|k| {
            let deg = 360.0 / TURNS as f32 * k as f32;
            Part::mesh(&format!("block_{k}"), [0.0, 0.0], 0.0, plate::block(), mats()).rotated(deg)
        })
        .collect();
    let sc = scene("t50_blocks", Frame::square(0.0, 0.0, 448.0), FINE, parts);
    if let Some(im) = render(ctx, &sc, vec![sc.rig.to_json()])?.first() {
        let [w, h] = CELL;
        let mut row = Img::new(w * TURNS, h, 4);
        for k in 0..TURNS {
            let deg = 360.0 / TURNS as f32 * k as f32;
            let centre = polar(0.5 * (plate::BLOCK[0] + plate::BLOCK[1]), deg);
            row.paste(&upright(im, centre, deg, CELL), k * w, 0);
        }
        img::cap_highlights(&mut row, knee, cap);
        rows.save(
            ctx,
            "blocks.png",
            "colour, straight alpha",
            &row,
            &blender_row(
                &sc,
                0,
                "twelve cells, one every 30 degrees clockwise from twelve, each turned upright",
            ),
            "the raised blocks of the scale: the nearest cell, turned to its thousand",
        )?;
    }
    let mut parts = plate::tell_tale("unlit", [-16.0, 0.0], false);
    parts.extend(plate::tell_tale("lit", [16.0, 0.0], true));
    let sc = scene("t50_tell_tale", Frame::rect(-32.0, -16.0, 64.0, 32.0), FINE, parts);
    if let Some(im) = render(ctx, &sc, vec![sc.rig.to_json()])?.first() {
        let mut im = img::box_down(im, FINE);
        img::cap_highlights(&mut im, 0.3, 0.7);
        rows.save(
            ctx,
            "tyre_lamp.png",
            "colour, straight alpha",
            &im,
            &blender_row(&sc, 0, "two cells, the lamp unlit and lit"),
            "the cold-tyre lamp, where the car keeps its oil lamp",
        )?;
    }
    let reach = NEEDLE[2] + 5.0;
    let (w, h) = (16.0, reach - NEEDLE[0] + 4.0);
    let sc = scene("t50_needle", Frame::rect(-0.5 * w, -reach, w, h), FINE, needle());
    let sides = [("needle_l", 180.0), ("needle_r", 0.0)];
    let rigs = sides
        .iter()
        .map(|&(_, az)| Rig::hero(300.0, az).at(0.0, -130.0, 0.0).to_json())
        .collect();
    for (i, (im, (file, az))) in render(ctx, &sc, rigs)?.iter().zip(sides).enumerate() {
        let mut im = img::box_down(im, FINE);
        img::cap_highlights(&mut im, 0.45, 0.8);
        rows.save(
            ctx,
            &format!("{file}.png"),
            "colour, straight alpha",
            &im,
            &blender_row(
                &sc,
                i,
                &format!("with the key at {az:.0} degrees, highlights rolled off under 0.8"),
            ),
            "the needle; the two lit sides blend as it turns under the fixed key",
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
    hardware(ctx, &mut rows, &nap)?;
    lamps(ctx, &mut rows)?;
    sprites(ctx, &mut rows)?;
    let mut md = format!(
        "# T50Floodlit assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (recipe `tools/asset-forge/src/recipes/t50_floodlit.rs` and its folder, plate v4 from board v5). The masters are in `D:\\FH6\\dashes\\t50_floodlit\\masters\\`. Positions are 4K px round the dial centre: the cockpit plate covers {}x{} from ({}, {}), each lamp cell and the red wall {POD}x{POD} round the centre (lamps at 326, 62, 96 / 178, 208, 292 degrees clockwise from twelve). `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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
            Shape::Mesh(m) => m.verts.clone(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn the_wings_mirror_each_other_on_the_plate_and_outside_the_dial() {
        let [x, y, w, h] = COCKPIT;
        let parts = plate::wings(Path::new("suede.png"));
        for pair in parts.chunks(2) {
            let (r, l) = (verts(&pair[0]), verts(&pair[1]));
            assert_eq!(r.len(), l.len());
            assert!(r.iter().zip(&l).all(|(a, b)| a[0] == -b[0] && a[1..] == b[1..]));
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
    fn the_face_is_turned_between_the_cap_and_the_wall() {
        let p = plate::face_profile();
        let grooves = p.points.iter().filter(|q| q.sharp).count();
        assert!((30..60).contains(&grooves), "{grooves} grooves");
        assert!(p.points.windows(2).all(|w| w[1].r > w[0].r));
        assert!(p.points.iter().all(|q| q.z <= 0.0 && q.z > -1.0));
        assert_eq!(p, plate::face_profile(), "the same grooves on every build");
    }

    #[test]
    fn a_streak_runs_to_its_lamp_and_bends_most_at_the_sides() {
        // At twelve and six the eye, the lamp and the axis lie in one plane.
        for far in [false, true] {
            assert!(bend(180.0, 150.0, far).abs() < 0.2);
        }
        // Near the lamp the streak meets it; across the dial it leaves it.
        assert!(bend(96.0, 206.0, false).abs() < 3.0);
        assert!(bend(96.0, 206.0, true).abs() > 8.0);
        for [a, _] in LAMPS {
            for r in [90.0, 150.0, 200.0] {
                assert!(bend(a, r, true).abs() < 25.0);
            }
        }
    }

    #[test]
    fn a_lamp_picture_keeps_its_streak_on_the_lamp() {
        // A picture with one straight streak from the cap to the rim at the lamp's angle.
        let deg = 62.0;
        let n = POD as usize * MASTER;
        let im = Img::from_fn(n, n, 4, |x, y| {
            let (x, y) = (x as f32 + 0.5 - n as f32 * 0.5, y as f32 + 0.5 - n as f32 * 0.5);
            let off = (x.atan2(-y).to_degrees() - deg + 540.0).rem_euclid(360.0) - 180.0;
            let v = if off.abs() < 1.5 { 1.0 } else { 0.0 };
            [v, v, v, 1.0]
        });
        let field = light_field(&im, deg);
        let side = POD as usize;
        let at = |r: f32, a: f32| {
            let [x, y] = polar(r, a);
            field[(y + POD * 0.5) as usize * side + (x + POD * 0.5) as usize]
        };
        for r in [100.0, 150.0, 200.0] {
            assert!(at(r, deg - bend(deg, r, false)) > 0.9, "the streak at {r} px");
            assert!(at(r, deg + 12.0) < 0.05);
        }
        assert!((full_scale(&[field], 0.002) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn strong_light_pales_and_no_light_stays_black() {
        assert_eq!(glow(0.0, BLUE), [0.0; 3]);
        let [r, g, b] = glow(1.0, BLUE);
        assert!(r < g && g < b && b < 1.0, "{r} {g} {b}");
        // The dimmer the light, the deeper its colour.
        let faint = glow(0.05, BLUE);
        assert!(faint[1] / faint[2] < g / b);
    }

    #[test]
    fn the_red_wall_covers_the_wall_only() {
        let side = POD as usize;
        let wall = red_wall(&vec![vec![0.5; side * side]; LAMPS.len()], 1.0);
        let alpha = |r: f32| wall.get((r + POD * 0.5) as usize, side / 2, 3);
        assert!(alpha(219.0) > 0.99);
        assert!(alpha(150.0) == 0.0 && alpha(240.0) == 0.0);
        assert!(wall.get((219.0 + POD * 0.5) as usize, side / 2, 0) > 0.8);
        assert!(wall.get((219.0 + POD * 0.5) as usize, side / 2, 1) < 0.5);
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
    fn a_turned_cell_comes_back_upright() {
        // A white bar 6 px wide at 90 degrees lies flat in the picture and stands in its cell.
        let n = 448 * FINE;
        let im = Img::from_fn(n, n, 4, |x, y| {
            let x = (x as f32 + 0.5 - n as f32 * 0.5) / FINE as f32;
            let y = (y as f32 + 0.5 - n as f32 * 0.5) / FINE as f32;
            let on = (plate::BLOCK[0]..plate::BLOCK[1]).contains(&x) && y.abs() < 3.0;
            [1.0, 1.0, 1.0, if on { 1.0 } else { 0.0 }]
        });
        let cell = upright(&im, polar(203.5, 90.0), 90.0, CELL);
        assert!(cell.get(8, 17, 3) > 0.99 && cell.get(8, 5, 3) > 0.99);
        assert!(cell.get(1, 17, 3) < 0.01 && cell.get(8, 1, 3) < 0.01);
    }

    #[test]
    fn the_needle_points_up_with_a_red_tip() {
        let parts = needle();
        assert_eq!(parts.len(), 2);
        let top = |p: &Part| verts(p).iter().map(|v| -v[1]).fold(f32::MIN, f32::max);
        assert_eq!(top(&parts[0]), NEEDLE[1]);
        assert_eq!(top(&parts[1]), NEEDLE[2]);
        // It ends in a flat of 5 px, not in a hairline.
        let tip = verts(&parts[1])
            .iter()
            .filter(|v| -v[1] == NEEDLE[2])
            .map(|v| v[0])
            .fold(0.0, f32::max);
        assert_eq!(tip, NEEDLE_HALF[1]);
    }
}
