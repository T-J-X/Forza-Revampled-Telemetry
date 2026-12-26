//! CarplayIsland bespoke assets (`assets/clusters/carplay_island/`, ledger
//! `assets/clusters/carplay_island/ASSETS.md`), set `carplay_island`. Everything solid round the
//! dash's light and print comes out of one studio, that of TJX's film render ([`scene`]): metal,
//! wells and glass. The dash draws the rest live, between these pictures.
//!
//! Order (ComfyUI first, Blender last):
//! - **Cabin plate (ComfyUI, SDXL):** a 4096 × 2048 seamless panorama of a dark car cabin at
//!   night with a few warm practical lights, with the grain that SDXL drew ([`own_grain`]). It
//!   hangs behind the driver in the scene, out of focus, and every glass mirrors its own piece of it.
//! - **Dials (Blender, [`dial`]):** two for each layout, each a well under a crystal, at the virtual
//!   light's rest azimuth and its ±25° swing. Two pictures come of one dial. Its body holds the metal
//!   under the three lights and the scale's own light in one ([`body`]): the dash draws it over the
//!   light it opens up to the value. Its cover holds what the crystal mirrors and the shadow the rim
//!   throws on the print ([`cover`]): the dash draws it over the figures, so they stand behind glass.
//! - **Pane and light bar (Blender, [`glass`]):** two thick slabs under the same three lights, as
//!   the light they mirror ([`mirrored`]), and the light in the bar ([`rod_light`]).
//! - **Plan-view car (Blender, [`car`]):** a generic grand tourer at three lights of its own, two
//!   thin strips over its flanks among them, and its brake lamps alone.
//!
//! No figure and no letter is in any picture: the dash prints them all.
//!
//! Every picture that never moves is held to the shared plate gate (`hero::gate`), and a build with
//! a fault ends in an error that names them all. The plate is a panorama of the shared texture step
//! (`hero::texture::make_panorama`). The dash draws a stand-in for every file that is missing.
//!
//! `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island`
//! (hold the local GPU lock while a render is stale). The masters go to the `--masters` folder
//! (`D:\FH6\dashes\carplay_island\masters\`).
mod car;
mod dial;
mod glass;
mod scene;

use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::gate::{self, Level};
use crate::hero::texture::{self, Recipe};
use crate::hero::tile::{self, Wrap};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::procedural::blur;
use serde_json::json;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/carplay_island";

/// The cabin plate.
const CABIN: Recipe = Recipe {
    name: "carplay_island_cabin",
    prompt: "360 degree panorama of the inside of a dark luxury car cabin at night, \
             black leather seats and dashboard, black headliner, a few small warm amber practical lights, \
             faint city lights far away through tinted glass, low key, cinematic, photographic, wide \
             equirectangular panorama",
    negative: "people, driver, text, logo, watermark, screen, display, bright window, daylight, sun, \
               frame, border, vignette, cartoon, illustration, blurry, jpeg artifacts, tan, brown, \
               orange, cognac leather, beige, badge, emblem, steering wheel, spokes",
    seed: 18_203,
};
/// Width of the cabin plate in px; it is half as tall.
const PLATE_WIDTH: usize = 4096;
/// Half-width of the band round its seam that the cabin plate takes from the shared panorama
/// step, as a share of the width: all that the step paints again (0.08), under the solid part.
const SEAM_KEPT: f32 = 0.13;
/// Blur of the plate (px of its 4096): the cabin lies far out of focus, and the lamps and lines of a
/// sharp one would stand in the glass as specks.
const PLATE_SOFTEN_PX: f32 = 28.0;
/// How much of the plate's colour survives in the glass (asset check A4: a warm cabin must not tint
/// it). The plate is a neutral dark cabin.
const PLATE_KEEP_COLOUR: f32 = 0.12;

/// The dial pictures cover 500 × 500 4K pixels round the dial's centre, the pane's and the bar's a
/// little more than the glass, all rendered at 4 times that; the car's covers 2.30 × 4.90 m, 310 px
/// long, rendered at 8 times.
const DIAL_PX: usize = 500;
const SCALE: usize = 4;
const CAR_PX: [usize; 2] = [146, 310];
const CAR_SCALE: usize = 8;
const CAR_VIEW_M: [f32; 2] = [2.308, 4.90];
const SCENE_SEED: u64 = 18_411;
const CAR_SEED: u64 = 18_401;
/// 64 render pixels make one of the car's, and each takes this many samples. In the studio 16 make one of
/// a dial's or the pane's.
const CAR_SAMPLES: u32 = 192;
const STUDIO_SAMPLES: u32 = 64;
/// The virtual light's swing, rest first: degrees for dials and glass, metres of the key for the car,
/// whose light rests right of the centre line. A wider swing would flatten the car on one side
/// and lose it on the other.
const SWINGS_DEG: [f32; 3] = [0.0, -25.0, 25.0];
const CAR_SWINGS_M: [f32; 3] = [0.0, -0.35, 0.35];
/// The film's exposure is −3 stops. Under the caps for parts that never move the metal takes 1.1 stops
/// less, and the glass, which is darker, as much as the film.
const DIAL_EXPOSURE: f32 = -4.1;
const GLASS_EXPOSURE: f32 = -3.0;

/// The two dials of one layout, which differ only in where they stand: the light in their scales is
/// one picture.
struct Pair {
    name: &'static str,
    /// The outer and the inner edge of the scale's glass (4K px).
    scale: (f32, f32),
    /// Each dial and its centre: x right, y up from the middle of the dash (4K px).
    dials: [(&'static str, f32, f32); 2],
}
const PAIRS: [Pair; 2] = [
    Pair {
        name: "full",
        scale: (204.4, 131.6),
        dials: [("speed", -472.0, 30.0), ("rev", 472.0, 30.0)],
    },
    Pair {
        name: "compact",
        scale: (189.5, 142.7),
        dials: [("compact_speed", -352.0, -38.0), ("compact_rev", 352.0, -38.0)],
    },
];

/// The two slabs of glass: centre, size and, for the pane, the radius of its corners (4K px, y up).
const PANE: [f32; 5] = [0.0, 18.0, 426.0, 396.0, 58.0];
const BAR: [f32; 4] = [0.0, 290.0, 184.0, 40.0];
/// What their pictures cover, round their centres. The bar's also serves the compact layout, where it
/// stands a third larger, so it is kept at twice its size.
const PANE_PX: [usize; 2] = [446, 416];
const BAR_PX: [usize; 2] = [208, 64];
const BAR_KEPT: usize = 2;
/// How wide the edge of the pane rolls, and how far it drops (4K px).
const PANE_EDGE: [f32; 2] = [15.0, 13.0];
/// The slabs of glass, and how many pixels of its picture the dash keeps for one of the screen.
const SLABS: [(&str, usize); 2] = [("pane", 1), ("bar", BAR_KEPT)];
/// A lamp over the two slabs, which are rendered under each one alone: a new balance needs no new render.
struct Lamp {
    /// Its name in the scene.
    name: &'static str,
    /// How much of it each of the [`SLABS`] mirrors, as a multiple of what the scene has it at.
    share: [f32; 2],
    /// Whether it moves when the light swings.
    swings: bool,
}
/// The long soft boxes over the upper left and the lower right corner of each slab and the thin ones in
/// the middle of them, the film's key, its skies and walls, the ceiling over the dash and the cabin.
const LAMPS: [Lamp; 8] = [
    Lamp::new("soft_w", [1.6, 1.0]),
    Lamp::new("soft_c", [2.2, 1.4]),
    Lamp::new("line_w", [0.6, 0.5]),
    Lamp::new("line_c", [1.0, 0.6]),
    Lamp::new("key", [1.0, 1.0]),
    Lamp::new("room", [0.2, 0.2]),
    Lamp::new("ceiling", [0.25, 0.15]),
    Lamp {
        swings: false,
        ..Lamp::new("cabin", [0.5, 0.3])
    },
];

impl Lamp {
    const fn new(name: &'static str, share: [f32; 2]) -> Self {
        Self {
            name,
            share,
            swings: true,
        }
    }

    /// The picture of `slab` under this lamp alone, with the light at place `k` of [`SWINGS_DEG`].
    fn file(&self, slab: &str, k: usize) -> String {
        format!("{slab}_{}_{}.png", self.name, if self.swings { k } else { 0 })
    }
}
/// The light in the bar: how far its end stands inside the glass's, how thick the light guide is,
/// and what its picture covers: that much beyond the end, the end itself, and a piece of the even
/// middle for the dash to stretch.
const BAR_INSET: f32 = 16.0;
const BAR_LIGHT: f32 = 12.0;
/// How brightly the light guide shines out of its sides, onto the bed that lights the glass round it.
const BAR_SIDE: f32 = 1.0;
const LIGHT_OUT: usize = 28;
const LIGHT_END: usize = 16;
const LIGHT_MIDDLE: usize = 40;

/// Exposure and roll-off of the parts that never move, on linear luminance: under `knee` the
/// render as it is, above it an exponential shoulder that never passes `top`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tone {
    gain: f32,
    knee: f32,
    top: f32,
}
const METAL_TONE: Tone = Tone {
    gain: 1.0,
    knee: 0.12,
    top: 0.35,
};
/// The crystals stand a little brighter against their metal than the film's exposure has them.
const CRYSTAL_TONE: Tone = Tone {
    gain: 1.5,
    knee: 0.12,
    top: 0.35,
};
/// The glass mirrors as its [`LAMPS`] are set, and no more than the metal shows.
const GLASS_TONE: Tone = Tone {
    gain: 1.0,
    knee: 0.12,
    top: 0.35,
};
/// How much of the shadow the rim throws on the print is kept: the figures stay readable in it.
const SHADE: f32 = 0.8;
/// How far a master is softened before it is reduced, in pixels of the small picture.
const SOFTEN_PX: f32 = 0.4;
/// The car's roll-off. Its gain follows from [`CAR_P95`] in [`car_curve`].
const CAR_TONE: Tone = Tone {
    gain: 1.0,
    knee: 0.0,
    top: 0.35,
};
/// The car's grade: its mid tones come up by `amount` round luminance `at`, over `width` in the
/// logarithm. The lit half of roof and bonnet stands there; the dark side and the thin strips stay
/// where they are. More would bring the roof to one even grey.
const CAR_LIFT: Lift = Lift {
    amount: 0.40,
    at: 0.08,
    width: 0.5,
};
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lift {
    amount: f32,
    at: f32,
    width: f32,
}
/// Where 95 % of the car's lit pixels end under every light key: a little under [`STATIC_P95`].
const CAR_P95: f32 = 0.192;
/// The brake lamps' picture, and how much brighter red must be than green wherever it gives light:
/// a white lamp or a veil of the room would tint the whole car whenever the driver brakes.
const BRAKE: &str = "car_brake.png";
const BRAKE_RED: f32 = 8.0;
/// The rule for static parts (WOLED burn-in, 0.20): 95 % of a part's lit pixels at most this
/// bright. It is the dashes' own Dark level (`common::face_light::STILL_DARK`), so the metal and
/// the car are the same in every Face light.
const STATIC_P95: f32 = 0.195;
/// How bright the ground edges of the scale's glass glow, where the light guide's middle is 0.76: its
/// light comes out there, as in any lit sheet.
const EDGE_LIGHT: f32 = 1.0;
/// White of a light picture, as a multiple of the lit floor's median: the glowing edges have room
/// above it.
const LIGHT_WHITE: f32 = 1.10;
/// The roll-off of a light picture round that median, which it leaves where it is: the brightest
/// edges come to rest under white and keep their shape, where a cut would make them flat.
const LIGHT_TONE: Tone = Tone {
    gain: 1.079,
    knee: 0.85,
    top: LIGHT_WHITE,
};

/// Builds the set: the cabin plate, then the dials, the glass and the car that stand in its room.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("carplay_island")?;
    let masters = ctx.paths.masters.clone();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the cabin plate.
    let drawn = texture::make_panorama(&ctx.paths, &CABIN, PLATE_WIDTH, &scratch)?;
    let base = scratch.join(format!("{}_base.png", CABIN.name));
    let plate_path = cabin_plate(&drawn, &base, &scratch)?;
    copy_master(
        masters.as_deref(),
        &plate_path,
        "cabin_plate_master.png",
        "the ComfyUI cabin panorama on the Blender cyclorama, sRGB: SDXL's picture enlarged, its seam from the 4x upscale",
        &mut master_rows,
    );
    copy_master(
        masters.as_deref(),
        &base,
        "cabin_plate_base.png",
        "the picture SDXL drew, before its seam and its upscale (1408 x 704 px, sRGB)",
        &mut master_rows,
    );

    // 2. Blender: the dials of both layouts.
    let cabin = cabin_light(&plate_path, &scratch)?;
    let room = fingerprint(&[&crate::ctx::read(&cabin)?]);
    let studio = |samples: u32| {
        json!({
            "out": scratch.to_string_lossy(),
            "seed": SCENE_SEED,
            "samples": samples,
            "scale": SCALE,
            "swings": SWINGS_DEG,
            "cabin": cabin.to_string_lossy(),
            "cabin_picture": room,
        })
    };
    let mut parts = Vec::new();
    for pair in &PAIRS {
        let (ro, ri) = pair.scale;
        let params = with(
            studio(STUDIO_SAMPLES),
            json!({
                "dials": pair.dials.iter().map(|(n, x, y)| json!([n, x, y])).collect::<Vec<_>>(),
                "ro": ro,
                "ri": ri,
                "span": DIAL_PX,
                "exposure": DIAL_EXPOSURE,
                "light": pair.name,
                "edge_light": EDGE_LIGHT,
            }),
        );
        let light = format!("{}_light.png", pair.name);
        let keys = |name: &str, what: &str| [0, 1, 2].map(|k| format!("{name}_{what}_{k}.png"));
        let mut files = vec![light.clone()];
        for (name, _, _) in pair.dials {
            files.extend(keys(name, "metal"));
            files.extend(keys(name, "gleam"));
            files.push(format!("{name}_print.png"));
        }
        let script = [scene::SCENE, dial::SCRIPT].concat();
        render(
            ctx,
            &scratch,
            &format!("carplay_island_dials_{}", pair.name),
            &script,
            &params,
            &files,
        )?;
        for file in &files {
            copy_master(
                masters.as_deref(),
                &scratch.join(file),
                file,
                "a dial pass of the Blender scene, 16-bit",
                &mut master_rows,
            );
        }
        let light = light_picture(&img::load(&scratch.join(light))?, ro, ri);
        for (name, _, _) in pair.dials {
            let metal = lit_by(&scratch, &keys(name, "metal"), METAL_TONE)?;
            parts.push(Part::save_body(ctx, &format!("dial_{name}.png"), &metal, &light)?);
            let gleam = lit_by(&scratch, &keys(name, "gleam"), CRYSTAL_TONE)?;
            let paper = reduced(&img::load(&scratch.join(format!("{name}_print.png")))?, SCALE);
            parts.push(Part::save_cover(ctx, &format!("cover_{name}.png"), &gleam, &paper, ro)?);
        }
    }

    // 3. Blender: the pane, the bar and its light.
    let light_px = [LIGHT_OUT + LIGHT_END + LIGHT_MIDDLE, BAR_PX[1]];
    let params = with(
        studio(STUDIO_SAMPLES),
        json!({
            "pane": PANE,
            "bar": BAR,
            "pane_px": PANE_PX,
            "bar_px": BAR_PX,
            "exposure": GLASS_EXPOSURE,
            "inset": BAR_INSET,
            "light": BAR_LIGHT,
            "light_px": light_px,
            "light_out": LIGHT_OUT,
            "side": BAR_SIDE,
            "roll": PANE_EDGE[0],
            "drop": PANE_EDGE[1],
            "lights": LAMPS.iter().map(|l| json!([l.name, l.swings])).collect::<Vec<_>>(),
        }),
    );
    let guide = ["bar_body.png", "bar_core.png"].map(str::to_owned);
    let mut files = guide.to_vec();
    for lamp in &LAMPS {
        for k in 0..if lamp.swings { SWINGS_DEG.len() } else { 1 } {
            files.extend(SLABS.map(|(slab, _)| lamp.file(slab, k)));
        }
    }
    let script = [scene::SCENE, glass::SCRIPT].concat();
    render(ctx, &scratch, "carplay_island_glass", &script, &params, &files)?;
    for file in &files {
        copy_master(
            masters.as_deref(),
            &scratch.join(file),
            file,
            "the pane or the light bar under one lamp, or the bar's own light, 16-bit",
            &mut master_rows,
        );
    }
    for (i, (slab, kept)) in SLABS.into_iter().enumerate() {
        let mut light = Vec::with_capacity(SWINGS_DEG.len());
        for k in 0..SWINGS_DEG.len() {
            let mut lit = Vec::with_capacity(LAMPS.len());
            for lamp in &LAMPS {
                let master = img::load(&scratch.join(lamp.file(slab, k)))?;
                lit.push((reduced(&master, SCALE / kept), lamp.share[i]));
            }
            light.push(tone(&together(&lit), GLASS_TONE));
        }
        parts.push(Part::save_glass(ctx, &format!("{slab}.png"), &light, SCALE / kept)?);
    }
    let [body_light, core_light] = guide.map(|file| img::load(&scratch.join(file)));
    parts.push(Part::save_rod_light(ctx, &body_light?, &core_light?)?);

    // 4. Blender: the car.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": CAR_SEED,
        "size": [CAR_PX[0] * CAR_SCALE, CAR_PX[1] * CAR_SCALE],
        "view": CAR_VIEW_M,
        "samples": CAR_SAMPLES,
        "swings": CAR_SWINGS_M,
    });
    let files = ["car_0.png", "car_1.png", "car_2.png", BRAKE].map(str::to_owned);
    render(ctx, &scratch, "carplay_island_car", car::SCRIPT, &params, &files)?;
    // Every light key is exposed to the same brightness: in a corner the light moves over the car,
    // and the car never gets brighter or darker.
    for file in &files {
        let master = scratch.join(file);
        copy_master(
            masters.as_deref(),
            &master,
            file,
            "a pass of the plan-view car, 16-bit",
            &mut master_rows,
        );
        let down = reduced(&img::load(&master)?, CAR_SCALE);
        let level = light_of(&down).0;
        let graded = if file == BRAKE {
            down
        } else {
            graded(&down, car_curve(level))
        };
        parts.push(Part::save_car(ctx, file, graded)?);
    }
    // Only now, so that one bad picture never costs the renders after it.
    let faults: Vec<String> = parts.iter().filter_map(Part::fault).collect();
    if !faults.is_empty() {
        return Err(tool_err("carplay_island", faults.join("\n  ")));
    }

    // The cluster's own ledger.
    let mut md = String::from(
        "# CarplayIsland assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island` (recipe `tools/asset-forge/src/recipes/carplay_island.rs`). Dials, pane and light bar come out of one studio, that of TJX's film render; the dash draws its light, its print and its figures between these pictures, and a stand-in for each one that is missing.\n\n",
    );
    let _ = writeln!(
        md,
        "Every glass mirrors one ComfyUI plate, the dark cabin behind the driver (comfyui:carplay_island::CABIN through hero::texture::make_panorama: SDXL base 1.0 + refiner when installed, 1408x704, joined across the wrap, {PLATE_WIDTH}x{}, 4x-UltraSharp across the seam and a cubic filter elsewhere, seed={}, prompt=\"{}\"; CreativeML Open RAIL++-M output), softened by {PLATE_SOFTEN_PX} px, {}% of its colour kept.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|",
        PLATE_WIDTH / 2,
        CABIN.seed,
        CABIN.prompt,
        PLATE_KEEP_COLOUR * 100.0
    );
    for part in &parts {
        let _ = writeln!(md, "{}", part.row());
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\carplay_island\\masters\\`)\n\n| File | What it is |\n|---|---|\n");
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} pictures, ASSETS.md)", parts.len());
    Ok(())
}

/// `base` with the entries of `more`.
fn with(mut base: serde_json::Value, more: serde_json::Value) -> serde_json::Value {
    if let (Some(base), serde_json::Value::Object(more)) = (base.as_object_mut(), more) {
        base.extend(more);
    }
    base
}

/// A part under the three places of the light, at 1:1 and through `t`.
fn lit_by(scratch: &Path, files: &[String; 3], t: Tone) -> Result<Vec<Img>> {
    files
        .iter()
        .map(|file| Ok(tone(&reduced(&img::load(&scratch.join(file))?, SCALE), t)))
        .collect()
}

/// Runs one Blender scene unless every file it writes is already there for the same script and
/// parameters.
fn render(
    ctx: &Ctx,
    scratch: &Path,
    name: &str,
    script: &str,
    params: &serde_json::Value,
    files: &[String],
) -> Result<()> {
    let fp = fingerprint(&[script.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = scratch.join(format!("{name}.fp"));
    if files.iter().all(|f| scratch.join(f).is_file()) && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender {name} (fresh)");
        return Ok(());
    }
    println!("  blender {name} ({} passes)", files.len());
    blender::run(&ctx.paths, name, script, params)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(())
}

/// The roll-off of `t` for linear luminance `y`.
fn shoulder(y: f32, t: Tone) -> f32 {
    let y = y * t.gain;
    let room = t.top - t.knee;
    if y <= t.knee {
        y
    } else {
        t.knee + room * (1.0 - (-(y - t.knee) / room).exp())
    }
}

/// The linear luminance of a pixel of an sRGB-encoded picture. `img::luma` decodes the pixel
/// itself: a value that is already linear would be decoded twice and read far too dark.
fn luminance(im: &Img, x: usize, y: usize) -> f32 {
    img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2))
}

/// Exposes a straight-alpha, sRGB-encoded picture through `t`, keeping its hues.
fn tone(im: &Img, t: Tone) -> Img {
    graded(im, |y| shoulder(y, t))
}

/// Takes a straight-alpha, sRGB-encoded picture through `curve`, which maps linear luminance to
/// linear luminance and is close to a line at 0, keeping its hues.
fn graded(im: &Img, curve: impl Fn(f32) -> f32) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let l = luminance(im, x, y).max(1e-6);
        let k = curve(l) / l;
        let [r, g, b] = [0, 1, 2].map(|c| img::srgb_encode((img::srgb_decode(im.get(x, y, c)) * k).min(1.0)));
        [r, g, b, im.get(x, y, 3)]
    })
}

/// A straight-alpha, sRGB-encoded render master at `1 / k` of its size: [`img::box_down`] after a
/// blur of [`SOFTEN_PX`], in linear light and weighted by coverage as that is. The box alone turns
/// an edge thinner than a pixel, such as the chamfer round a dial, into a row of beads.
fn reduced(master: &Img, k: usize) -> Img {
    let last = master.c.max(1) - 1;
    let light = Img::from_fn(master.w, master.h, 4, |x, y| {
        let a = if master.c > 3 { master.get(x, y, 3) } else { 1.0 };
        let [r, g, b] = [0, 1, 2].map(|c: usize| img::srgb_decode(master.get(x, y, c.min(last))) * a);
        [r, g, b, a]
    });
    let soft = blur(&light, SOFTEN_PX * k as f32, false);
    let soft = Img::from_fn(soft.w, soft.h, 4, |x, y| {
        let a = soft.get(x, y, 3);
        let [r, g, b] = [0, 1, 2].map(|c| img::srgb_encode(soft.get(x, y, c) / a.max(1e-6)));
        [r, g, b, a]
    });
    img::box_down(&soft, k)
}

/// `y` with the mid tones brought up by `lift`.
fn lifted(y: f32, lift: Lift) -> f32 {
    let u = (y.max(1e-6) / lift.at).ln() / lift.width;
    y * (1.0 + lift.amount * (-0.5 * u * u).exp())
}

/// The car's exposure and grade for a light key: `level`, which 95 % of its lit pixels stay under,
/// comes out at [`CAR_P95`].
fn car_curve(level: f32) -> impl Fn(f32) -> f32 {
    let curve = |y: f32| shoulder(lifted(y, CAR_LIFT), CAR_TONE);
    // The curve only rises, so halving finds the exposure.
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if curve(mid) < CAR_P95 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let gain = hi / level.max(1e-4);
    move |y: f32| curve(y * gain)
}

/// The scale's light as a neutral picture at 1:1, normalised to the median of the lit floor
/// between the edges `ro` and `ri` of its glass (4K px), white at [`LIGHT_WHITE`] times that and
/// rolled off by [`LIGHT_TONE`].
fn light_picture(master: &Img, ro: f32, ri: f32) -> Img {
    let down = reduced(master, SCALE);
    let mut floor = ring(&down, ri + 8.0, ro - 6.0);
    let median = percentile(&mut floor, 0.5).max(1e-4);
    Img::from_fn(down.w, down.h, 3, |x, y| {
        let v = img::srgb_encode(shoulder(luminance(&down, x, y) / median, LIGHT_TONE) / LIGHT_WHITE);
        [v, v, v, 1.0]
    })
}

/// A pixel of a dial's picture as seen from the dial's axis.
fn from_axis(x: usize, y: usize) -> (f32, f32) {
    let half = DIAL_PX as f32 / 2.0;
    (x as f32 + 0.5 - half, y as f32 + 0.5 - half)
}

/// The luminance of every pixel of a dial's picture between two radii.
fn ring(im: &Img, inner: f32, outer: f32) -> Vec<f32> {
    let mut found = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let (dx, dy) = from_axis(x, y);
            if (inner..outer).contains(&dx.hypot(dy)) {
                found.push(luminance(im, x, y));
            }
        }
    }
    found
}

/// The hue of some rows of a picture at luminance 1, weighted by their light. The dash puts it back,
/// because the pictures of three lights in one are grey.
fn hue(im: &Img, rows: std::ops::Range<usize>) -> [f32; 3] {
    let mut sum = [0.0_f64; 3];
    let mut weight = 0.0_f64;
    for (y, x) in rows.flat_map(|y| (0..im.w).map(move |x| (y, x))) {
        let l = f64::from(luminance(im, x, y) * im.get(x, y, 3));
        weight += l * l;
        for (c, sum) in sum.iter_mut().enumerate() {
            *sum += l * f64::from(img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3));
        }
    }
    sum.map(|v| (v / weight.max(1e-12)) as f32)
}

/// The two hues of a dial's metal: above the middle of the picture under the key at `rest`, and below
/// it, where the metal mirrors the cooler kick (`METAL` and `METAL_KICK` in the dash's `hardware.rs`).
fn metal_hues(rest: &Img) -> [[f32; 3]; 2] {
    let half = rest.h / 2;
    [hue(rest, 0..half), hue(rest, half..rest.h)]
}

/// A pixel of a part under the light at −25°, 0 and +25° ([`SWINGS_DEG`] holds them rest first), as
/// light over black.
fn three_lights(lit: &[Img], x: usize, y: usize) -> [f32; 3] {
    [1, 0, 2].map(|k: usize| lit.get(k).map_or(0.0, |im| luminance(im, x, y) * im.get(x, y, 3)))
}

/// `light` as a picture that covers `kept` of what lies under it holds it. `kept` is in steps of the
/// file's own 8 bits, so the light is divided by just the coverage it is multiplied with.
fn over(light: [f32; 3], kept: f32) -> [f32; 4] {
    let [r, g, b] = light.map(|l| img::srgb_encode((l / kept.max(1.0 / 255.0)).min(1.0)));
    [r, g, b, kept]
}

/// One picture for a dial's body: red, green and blue are the light of its `metal` under the key at
/// −25°, 0 and +25°, and alpha is the share of the light under the picture that the scale's glass
/// keeps back, 1 less the scale's `light`. The dash lays it over the light it draws and mixes the
/// three by where the key stands (the kit's `Relight`).
fn body(metal: &[Img], light: &Img) -> Img {
    Img::from_fn(light.w, light.h, 4, |x, y| {
        let through = img::srgb_decode(light.get(x, y, 0)).clamp(0.0, 1.0);
        over(three_lights(metal, x, y), ((1.0 - through) * 255.0).round() / 255.0)
    })
}

/// One picture for what lies over a dial's figures: red, green and blue are what its crystal mirrors
/// (`gleam`) with the light at −25°, 0 and +25°, and alpha is the shadow the rim throws on the print,
/// read off white `paper` in its place, or as much as the light needs where that is more. `ro` is the
/// outer edge of the scale's glass (4K px).
fn cover(gleam: &[Img], paper: &Img, ro: f32) -> Img {
    // The paper ends with the print. From there to the crystal's seat its shadow goes on as it is.
    let (print, seat) = (ro - 1.4, ro + 17.6);
    let half = DIAL_PX as f32 / 2.0;
    let full = percentile(&mut ring(paper, 0.0, 90.0), 0.5).max(1e-4);
    Img::from_fn(paper.w, paper.h, 4, |x, y| {
        let (dx, dy) = from_axis(x, y);
        let r = dx.hypot(dy).max(1e-3);
        let k = (print / r).min(1.0);
        let [red, green, blue] = [0, 1, 2].map(|c| paper.sample(half + dx * k, half + dy * k, c, false));
        let shadow = (1.0 - img::luma(red, green, blue) / full).clamp(0.0, 1.0);
        let shade = SHADE * shadow * ((seat - r) / 2.0).clamp(0.0, 1.0);
        let light = three_lights(gleam, x, y).map(|l| l * (seat - 0.5 - r).clamp(0.0, 1.0));
        let most = light.into_iter().fold(0.0, f32::max);
        over(light, (shade.max(most) * 255.0).ceil().min(255.0) / 255.0)
    })
}

/// A part under several lamps at once: the sum of its pictures under each alone, by their shares, as
/// light over black.
fn together(lit: &[(Img, f32)]) -> Img {
    let (w, h) = lit.first().map_or((0, 0), |(im, _)| (im.w, im.h));
    Img::from_fn(w, h, 4, |x, y| {
        let sum = |c: usize| -> f32 {
            lit.iter()
                .map(|(im, share)| share * img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3))
                .sum()
        };
        let [r, g, b] = [0, 1, 2].map(|c| img::srgb_encode(sum(c).min(1.0)));
        [r, g, b, 1.0]
    })
}

/// One picture for the light a slab of glass mirrors: red, green and blue are that light with the
/// lamps at −25°, 0 and +25°. The dash adds it to what lies behind the glass.
fn mirrored(glass: &[Img]) -> Img {
    let (w, h) = glass.first().map_or((0, 0), |im| (im.w, im.h));
    Img::from_fn(w, h, 3, |x, y| {
        let [r, g, b] = three_lights(glass, x, y).map(|l| img::srgb_encode(l.min(1.0)));
        [r, g, b, 1.0]
    })
}

/// The light in the bar, at [`BAR_KEPT`] times its size: the left end of the light guide as the glass
/// shows it, over the bright line along its middle alone, each with white where it is brightest. The
/// dash sets that end where the light ends and stretches the even piece behind it. In green that piece
/// keeps its light, in blue it falls to nothing and in red it rises from nothing by as much, so that a
/// light in one colour can turn into one in another.
fn rod_light(all: &Img, line: &Img) -> Img {
    let [all, line] = [all, line].map(|master| {
        let im = reduced(master, SCALE / BAR_KEPT);
        let end = (LIGHT_OUT + LIGHT_END) * BAR_KEPT;
        // Along the middle the guide is even: one level for each row, the mean of what was rendered.
        let light = |x: usize, y: usize| luminance(&im, x, y) * im.get(x, y, 3);
        let even: Vec<f32> = (0..im.h)
            .map(|y| (end..im.w).map(|x| light(x, y)).sum::<f32>() / (im.w - end).max(1) as f32)
            .collect();
        let white = even.iter().copied().fold(1e-4, f32::max);
        Img::from_fn(im.w, im.h, 3, |x, y| {
            let (level, left) = if x < end {
                (light(x, y), 1.0)
            } else {
                (even[y], 1.0 - (x - end) as f32 / (im.w - 1 - end).max(1) as f32)
            };
            let level = (level / white).min(1.0);
            let flat = img::srgb_encode(level);
            [
                img::srgb_encode(level * (1.0 - left)),
                flat,
                img::srgb_encode(level * left),
                1.0,
            ]
        })
    });
    Img::from_fn(all.w, all.h + line.h, 3, |x, y| {
        let (im, y) = if y < all.h { (&all, y) } else { (&line, y - all.h) };
        [0, 1, 2, 2].map(|c| im.get(x, y, c))
    })
}

/// The `q` quantile of `values` (0 for none).
fn percentile(values: &mut [f32], q: f32) -> f32 {
    values.sort_unstable_by(f32::total_cmp);
    let last = values.len().saturating_sub(1);
    values.get((last as f32 * q).round() as usize).copied().unwrap_or(0.0)
}

/// How bright a picture's lit pixels are: the luminance 95 % of them stay under, and the
/// brightest one.
fn light_of(im: &Img) -> (f32, f32) {
    let mut lit = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let l = luminance(im, x, y);
            if (im.c < 4 || im.get(x, y, 3) > 0.5) && l > 0.002 {
                lit.push(l);
            }
        }
    }
    let p95 = percentile(&mut lit, 0.95);
    (p95, lit.last().copied().unwrap_or(0.0))
}

/// How many times brighter red is than green in the lit pixel where it is the least; 0 when no
/// pixel is lit.
fn least_red(im: &Img) -> f32 {
    let mut least = f32::INFINITY;
    for y in 0..im.h {
        for x in 0..im.w {
            let a = if im.c < 4 { 1.0 } else { im.get(x, y, 3) };
            let [r, g] = [0, 1].map(|c| img::srgb_decode(im.get(x, y, c)) * a);
            if r.max(g) > 0.002 {
                least = least.min(r / g.max(1e-6));
            }
        }
    }
    if least.is_finite() {
        least
    } else {
        0.0
    }
}

/// How bright a picture that never moves is, and why Asset check would send it back.
#[derive(Debug, Clone, Default)]
struct Light {
    p95: f32,
    max: f32,
    faults: Vec<String>,
}

impl Light {
    /// Measures `im`. A part that never moves must keep the static rule and pass the plate gate:
    /// the fix for a fault is its light or its [`Tone`], never a looser rule.
    fn of(name: &str, im: &Img) -> Self {
        let (p95, max) = light_of(im);
        let report = gate::check(im, Level::Normal);
        println!("  {name}: {report}");
        let mut faults = report.faults();
        if p95 > STATIC_P95 {
            faults.push(format!("95 % of its lit pixels stay under {p95:.3}, not {STATIC_P95}"));
        }
        Self { p95, max, faults }
    }

    /// The brighter of two, with the faults of both.
    fn or(mut self, other: Self) -> Self {
        self.faults.extend(other.faults);
        Self {
            p95: self.p95.max(other.p95),
            max: self.max.max(other.max),
            ..self
        }
    }
}

/// `im` with a noise of one 8-bit step, so that a smooth dark gradient shows no rings.
fn dithered(mut im: Img) -> Img {
    img::dither_8bit(&mut im, SCENE_SEED as u32);
    im
}

/// `im` as its file holds it, in 8 bits.
fn stored(mut im: Img) -> Img {
    for v in &mut im.data {
        *v = (*v * 255.0).round() / 255.0;
    }
    im
}

/// One runtime picture and what the ledger says about it.
struct Part {
    file: String,
    size: (usize, usize),
    bytes: u64,
    /// What its channels hold.
    kind: &'static str,
    /// The scene it comes from, that scene's seed and how much larger the master is.
    scene: (&'static str, u64, usize),
    /// What was done to the picture after it was reduced.
    grade: String,
    light: Light,
    /// Whether it is a light the dash moves; the rules for parts that never move leave it alone.
    live: bool,
    what: String,
}

impl Part {
    /// Writes the body of a dial: [`body`] of its `metal` and the scale's `light`. Each position of
    /// the key is measured by itself, as the driver sees it.
    fn save_body(ctx: &Ctx, file: &str, metal: &[Img], light: &Img) -> Result<Self> {
        let hues = metal.first().map_or([[1.0; 3]; 2], metal_hues);
        let [key, kick] = hues.map(|[r, g, b]| format!("{r:.3}, {g:.3}, {b:.3}"));
        Self {
            what: format!(
                "body of a dial: red, green and blue are its metal under the key at -25, 0 and +25 deg, in grey (hue at luminance 1, put back by the dash: {key} towards the key, {kick} away from it), alpha is what the scale's glass keeps back of the light under it (all of it but the scale's own light, white = {LIGHT_WHITE:.2} x the floor's median); one fill over the dash's live light"
            ),
            ..Self::under_three_lights(file, metal, ("dial", SCENE_SEED, SCALE))
        }
        .write(ctx, stored(dithered(body(metal, light))))
    }

    /// Writes what lies over the figures of a dial: [`cover`] of what its crystal mirrors and of the
    /// `paper` under it.
    fn save_cover(ctx: &Ctx, file: &str, gleam: &[Img], paper: &Img, ro: f32) -> Result<Self> {
        let [r, g, b] = gleam.first().map_or([1.0; 3], |im| hue(im, 0..im.h));
        Self {
            what: format!(
                "crystal of a dial, over its figures: red, green and blue are what it mirrors with the light at -25, 0 and +25 deg, in grey (hue at luminance 1: {r:.3}, {g:.3}, {b:.3}), alpha is {SHADE} of the shadow the rim throws on the print, or as much as that light needs"
            ),
            ..Self::under_three_lights(file, gleam, ("dial", SCENE_SEED, SCALE))
        }
        .write(ctx, stored(dithered(cover(gleam, paper, ro))))
    }

    /// Writes the light a slab of glass mirrors, from a master `scale` times as large.
    fn save_glass(ctx: &Ctx, file: &str, glass: &[Img], scale: usize) -> Result<Self> {
        let [r, g, b] = glass.first().map_or([1.0; 3], |im| hue(im, 0..im.h));
        Self {
            kind: "packed, sRGB",
            what: format!(
                "what a slab of glass mirrors, in its face and in its rolled edge: red, green and blue are that light with the lamps at -25, 0 and +25 deg, in grey (hue at luminance 1: {r:.3}, {g:.3}, {b:.3}), added to what lies behind it"
            ),
            ..Self::under_three_lights(file, glass, ("glass", SCENE_SEED, scale))
        }
        .write(ctx, stored(dithered(mirrored(glass))))
    }

    /// Writes the light in the bar: [`rod_light`] of all of it and of the bright line in it.
    fn save_rod_light(ctx: &Ctx, all: &Img, line: &Img) -> Result<Self> {
        Self {
            file: "bar_light.png".to_owned(),
            size: (0, 0),
            bytes: 0,
            kind: "light, sRGB, white where it is brightest",
            scene: ("glass", SCENE_SEED, SCALE / BAR_KEPT),
            grade: String::new(),
            light: Light::default(),
            live: true,
            what: format!(
                "left end of the light in the bar as its glass shows it ({LIGHT_OUT} px beyond the end, {LIGHT_END} px of it, {LIGHT_MIDDLE} px to stretch), above all of it, below the line along its middle alone; along the stretch green holds its level, blue falls to nothing and red rises from nothing"
            ),
        }
        .write(ctx, stored(dithered(rod_light(all, line))))
    }

    /// A part whose picture holds it under the three lights of `lit`, each measured as the driver
    /// sees it.
    fn under_three_lights(file: &str, lit: &[Img], scene: (&'static str, u64, usize)) -> Self {
        let light = lit.iter().zip(SWINGS_DEG).fold(Light::default(), |worst, (im, deg)| {
            worst.or(Light::of(
                &format!("{file} with the light at {deg} deg"),
                &stored(dithered(im.clone())),
            ))
        });
        Self {
            file: file.to_owned(),
            size: (0, 0),
            bytes: 0,
            kind: "packed, sRGB, straight alpha",
            scene,
            grade: String::new(),
            light,
            live: false,
            what: String::new(),
        }
    }

    /// Writes one picture of the car.
    fn save_car(ctx: &Ctx, file: &str, im: Img) -> Result<Self> {
        let brake = file == BRAKE;
        // One step of noise in the green would turn the faintest red of the lamps grey.
        let im = stored(if brake { im } else { dithered(im) });
        let light = if brake {
            let (p95, max) = light_of(&im);
            let red = least_red(&im);
            let faults = (red < BRAKE_RED)
                .then(|| format!("red is only {red:.1} times brighter than green, not {BRAKE_RED}"))
                .into_iter()
                .collect();
            Light { p95, max, faults }
        } else {
            Light::of(file, &im)
        };
        let Lift { amount, at, .. } = CAR_LIFT;
        let (grade, what) = if brake {
            (
                String::new(),
                "the brake lamps alone and the light they throw, added by the brake pedal",
            )
        } else {
            (
                format!(", exposed for a p95 of {CAR_P95}, its mid tones lifted by {amount} round {at}"),
                "plan-view car under one light key (rest, left, right), cross-faded by the virtual light",
            )
        };
        Self {
            file: file.to_owned(),
            size: (0, 0),
            bytes: 0,
            kind: "sprite, sRGB, straight alpha",
            scene: ("car", CAR_SEED, CAR_SCALE),
            grade,
            light,
            live: brake,
            what: what.to_owned(),
        }
        .write(ctx, im)
    }

    fn write(mut self, ctx: &Ctx, im: Img) -> Result<Self> {
        self.size = (im.w, im.h);
        self.bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{}", self.file)), false, true)?;
        println!(
            "  {}: {}x{}, p95 {:.3}, brightest {:.3}, {} KB",
            self.file,
            im.w,
            im.h,
            self.light.p95,
            self.light.max,
            self.bytes / 1024
        );
        Ok(self)
    }

    /// Its faults in one line, if it has any.
    fn fault(&self) -> Option<String> {
        let faults = &self.light.faults;
        (!faults.is_empty()).then(|| format!("{}: {}", self.file, faults.join("; ")))
    }

    /// The ledger's row.
    fn row(&self) -> String {
        let (script, seed, scale) = self.scene;
        let samples = if script == "car" { CAR_SAMPLES } else { STUDIO_SAMPLES };
        let light = if self.live {
            String::new()
        } else {
            let Light { p95, max, .. } = self.light;
            format!(" (relative luminance: p95 {p95:.3}, brightest {max:.3})")
        };
        format!(
            "| `{}` | {} | {}x{} | {} KB | blender:carplay_island::{script} (Cycles, {samples} samples, seed={seed}), box-filtered from the {scale}x master{} | MIT (asset-forge) | {}{light} |",
            self.file,
            self.kind,
            self.size.0,
            self.size.1,
            self.bytes / 1024,
            self.grade,
            self.what
        )
    }
}

/// The cabin plate: [`own_grain`] of the panorama `drawn` by the shared step and SDXL's first
/// picture `base`, held to the same tests as every panorama.
fn cabin_plate(drawn: &Path, base: &Path, scratch: &Path) -> Result<PathBuf> {
    let base = img::load(base)?.to_channels(3);
    let plate = own_grain(&base, &img::load(drawn)?.to_channels(3));
    let mut report = tile::vet(&plate, Wrap::Panorama);
    report.drift = Some(tile::drift(&base, &plate, SEAM_KEPT, Wrap::Panorama));
    println!("  cabin_plate.png: {report}");
    let faults = report.faults();
    if !faults.is_empty() {
        return Err(tool_err(
            "carplay_island",
            format!("cabin_plate.png: {}", faults.join("; ")),
        ));
    }
    let out = scratch.join("cabin_plate.png");
    img::save_png(&plate, &out, false, true)?;
    Ok(out)
}

/// The panorama `drawn` with the grain that SDXL drew: `base`, enlarged, everywhere but round the
/// seam, which only `drawn` has joined. The 4x upscaler makes hard ridges of a fine weave, such as
/// that of the seats.
fn own_grain(base: &Img, drawn: &Img) -> Img {
    let own = enlarge(&tile::roll(base, Wrap::Panorama), drawn.w, drawn.h);
    let seam = tile::seam_mask(drawn.w, drawn.h, SEAM_KEPT, Wrap::Panorama);
    Img::from_fn(drawn.w, drawn.h, 3, |x, y| {
        let k = seam.get(x, y, 0);
        let [r, g, b] = [0, 1, 2].map(|ch| own.get(x, y, ch) * (1.0 - k) + drawn.get(x, y, ch) * k);
        [r, g, b, 1.0]
    })
}

/// A picture that repeats left to right, enlarged to `w` x `h` px by a Catmull-Rom filter.
fn enlarge(src: &Img, w: usize, h: usize) -> Img {
    // The source pixel before the centre of pixel `v` of `n`, and the weights of the four round it.
    let taps = |v: usize, n: usize, from: usize| -> (isize, [f32; 4]) {
        let at = (v as f32 + 0.5) * from as f32 / n as f32 - 0.5;
        let t = at - at.floor();
        let weights = [
            ((-0.5 * t + 1.0) * t - 0.5) * t,
            (1.5 * t - 2.5) * t * t + 1.0,
            ((-1.5 * t + 2.0) * t + 0.5) * t,
            (0.5 * t - 0.5) * t * t,
        ];
        (at.floor() as isize - 1, weights)
    };
    let columns: Vec<_> = (0..w).map(|x| taps(x, w, src.w)).collect();
    let rows: Vec<_> = (0..h).map(|y| taps(y, h, src.h)).collect();
    Img::from_fn(w, h, src.c, |x, y| {
        let ((x0, across), (y0, down)) = (columns[x], rows[y]);
        let mut out = [0.0_f32; 4];
        for (j, ky) in (0..).zip(down) {
            let sy = (y0 + j).clamp(0, src.h as isize - 1);
            for (i, kx) in (0..).zip(across) {
                for (ch, v) in out.iter_mut().enumerate().take(src.c) {
                    *v += kx * ky * src.get_wrap(x0 + i, sy, ch);
                }
            }
        }
        out.map(|v| v.clamp(0.0, 1.0))
    })
}

/// The cabin plate as the cyclorama shows it: blurred by [`PLATE_SOFTEN_PX`] in linear light, with
/// [`PLATE_KEEP_COLOUR`] of its colour. A quarter of the plate's size holds all that is left of it.
fn cabin_light(plate: &Path, scratch: &Path) -> Result<PathBuf> {
    const SHRINK: usize = 4;
    let out = scratch.join("cabin_light.png");
    let small = img::box_down(&img::load(plate)?.to_channels(3), SHRINK);
    let sigma = PLATE_SOFTEN_PX / SHRINK as f32;
    // The panorama meets itself at its left and right edges, but not at its top and bottom ones.
    let pad = (3.0 * sigma).ceil() as usize;
    let wide = Img::from_fn(small.w + 2 * pad, small.h, 3, |x, y| {
        let sx = (x + small.w - pad) % small.w;
        let [r, g, b] = [0, 1, 2].map(|ch| img::srgb_decode(small.get(sx, y, ch)));
        [r, g, b, 1.0]
    });
    let soft = blur(&wide, sigma, false);
    let light = Img::from_fn(small.w, small.h, 3, |x, y| {
        let rgb = [0, 1, 2].map(|ch| soft.get(x + pad, y, ch));
        let grey = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        let [r, g, b] = rgb.map(|v| img::srgb_encode(grey + (v - grey) * PLATE_KEEP_COLOUR));
        [r, g, b, 1.0]
    });
    img::save_png(&light, &out, false, true)?;
    Ok(out)
}

/// Copies a master to the `--masters` folder (when given) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, what: &str, rows: &mut Vec<String>) {
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: no `--masters` folder)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_picture_holds_a_figure_or_a_letter() {
        for script in [scene::SCENE, dial::SCRIPT, glass::SCRIPT, car::SCRIPT] {
            assert!(!script.contains("'FONT'") && !script.contains("fonts.load"));
        }
    }

    #[test]
    fn every_picture_holds_its_whole_part() {
        for Pair {
            scale: (ro, ri), dials, ..
        } in &PAIRS
        {
            // The land round the rim ends 39.8 px beyond the scale's glass.
            assert!(ri < ro && ro + 39.8 < DIAL_PX as f32 / 2.0);
            let [(_, x0, y0), (_, x1, y1)] = dials;
            assert!(x0 + x1 == 0.0 && y0 == y1, "the dials stand level and even");
        }
        let around = |[w, h]: [usize; 2], size: [f32; 2]| w as f32 >= size[0] + 16.0 && h as f32 >= size[1] + 16.0;
        assert!(around(PANE_PX, [PANE[2], PANE[3]]) && around(BAR_PX, [BAR[2], BAR[3]]));
        const { assert!(SCALE.is_multiple_of(BAR_KEPT)) };
    }

    #[test]
    fn the_params_of_a_scene_hold_the_studio_and_their_own() {
        let both = with(json!({"seed": 1, "out": "a"}), json!({"out": "b", "ro": 2.0}));
        assert_eq!(both, json!({"seed": 1, "out": "b", "ro": 2.0}));
    }

    #[test]
    fn the_shoulder_is_smooth_monotone_and_never_passes_its_top() {
        for t in [METAL_TONE, CRYSTAL_TONE, GLASS_TONE, CAR_TONE] {
            let mut last = -1.0;
            for i in 0..=400 {
                let y = shoulder(i as f32 * 0.01, t);
                assert!(y >= last && y <= t.top, "{y} after {last}");
                last = y;
            }
            let (a, b) = (
                shoulder((t.knee - 1e-3).max(0.0) / t.gain, t),
                shoulder((t.knee + 1e-3) / t.gain, t),
            );
            assert!((b - a - 2e-3).abs() < 1.1e-3, "a step at the knee: {a} to {b}");
        }
    }

    #[test]
    fn a_dials_body_gives_back_its_metal_under_every_light_and_the_light_of_its_scale() {
        // Three keys with one hue, over a channel that lets through nothing, a little, most.
        let grey = [[0.02, 0.20], [0.05, 0.11], [0.10, 0.03]];
        let hue = [0.9, 1.0, 1.0 + 0.1 * 0.2126 / 0.0722];
        let through = [0.0, 0.3, 0.92];
        let metal = grey.map(|row| {
            Img::from_fn(3, 2, 4, |x, y| {
                let l = row[y] * (1.0 - through[x]);
                let [r, g, b] = hue.map(|h| img::srgb_encode(h * l));
                [r, g, b, 1.0]
            })
        });
        let light = Img::from_fn(3, 2, 3, |x, _| {
            let v = img::srgb_encode(through[x]);
            [v, v, v, 1.0]
        });
        let packed = body(&metal, &light);
        for (y, x) in (0..2).flat_map(|y| (0..3).map(move |x| (y, x))) {
            let kept = packed.get(x, y, 3);
            assert!((1.0 - kept - through[x]).abs() < 0.5 / 255.0 + 1e-5, "{x}: {kept}");
            for (channel, key) in [1, 0, 2].into_iter().enumerate() {
                let own = img::srgb_decode(packed.get(x, y, channel)) * kept;
                let want = grey[key][y] * (1.0 - through[x]);
                assert!((own - want).abs() < 1e-4, "{x}, {y}, key {key}: {own} not {want}");
            }
        }
        for found in metal_hues(&metal[0]) {
            assert!(found.iter().zip(hue).all(|(f, h)| (f - h).abs() < 1e-3), "{found:?}");
        }
    }

    #[test]
    fn the_cars_grade_rises_and_lifts_only_the_mid_tones() {
        let plain = |y: f32| shoulder(y, CAR_TONE);
        let mut before = 0.0;
        for i in 1..=600 {
            let y = 0.001 * i as f32;
            let graded = shoulder(lifted(y, CAR_LIFT), CAR_TONE);
            assert!(graded > before, "falls at {y}");
            before = graded;
        }
        for (y, least, most) in [(0.012, 1.0, 1.02), (0.08, 1.3, 1.4), (0.35, 1.0, 1.03)] {
            let gain = shoulder(lifted(y, CAR_LIFT), CAR_TONE) / plain(y);
            assert!(gain >= least && gain <= most, "{y}: {gain}");
        }
    }

    #[test]
    fn every_light_key_of_the_car_comes_out_equally_bright() {
        let car = |bright: f32| {
            Img::from_fn(64, 4, 4, |x, _| {
                let v = img::srgb_encode(bright * (x as f32 + 1.0) / 64.0);
                [v, v, v, 1.0]
            })
        };
        for bright in [0.05, 0.3, 0.6, 0.9] {
            let key = car(bright);
            let got = light_of(&graded(&key, car_curve(light_of(&key).0))).0;
            assert!((got - CAR_P95).abs() < 0.002, "{bright}: {got}");
        }
        const { assert!(CAR_P95 < STATIC_P95) };
    }

    #[test]
    fn a_white_lamp_a_veil_or_a_dark_lamp_is_no_brake_light() {
        let lamp = |r: f32, g: f32| {
            Img::from_fn(4, 1, 4, |x, _| match x {
                0 => [r, g, g, 1.0].map(img::srgb_encode),
                _ => [0.0, 0.0, 0.0, 1.0],
            })
        };
        assert!(least_red(&lamp(0.3, 0.02)) >= BRAKE_RED);
        for (r, g) in [(0.9, 0.4), (0.01, 0.01), (0.0, 0.0)] {
            assert!(least_red(&lamp(r, g)) < BRAKE_RED, "{r} and {g}");
        }
    }

    #[test]
    fn the_light_picture_keeps_its_floor_and_the_shape_of_its_edges() {
        // A flat grey master: every floor pixel is the median, so it lands at 1 / LIGHT_WHITE.
        let side = DIAL_PX * SCALE;
        let master = Img::from_fn(side, side, 3, |_, _| [0.5, 0.5, 0.5, 1.0]);
        let (ro, ri) = PAIRS[0].scale;
        let im = light_picture(&master, ro, ri);
        let v = img::srgb_decode(im.get(DIAL_PX / 2, 80, 0));
        assert!((v - 1.0 / LIGHT_WHITE).abs() < 0.01, "{v}");
        let mut last = 0.0;
        for k in 0..=16 {
            let v = shoulder(0.1 * k as f32, LIGHT_TONE);
            assert!(v < LIGHT_WHITE && (k == 0 || v > last + 0.001), "{k}: {v}");
            last = v;
        }
    }

    #[test]
    fn a_cover_gives_back_what_the_crystal_mirrors_and_the_rims_shadow() {
        let (ro, _) = PAIRS[0].scale;
        let grey = |v: f32| [v, v, v, 1.0].map(img::srgb_encode);
        let gleam = [0.02, 0.01, 0.05].map(|l| Img::from_fn(DIAL_PX, DIAL_PX, 4, |_, _| grey(l)));
        // The left half of the paper lies in half shade, but for the middle.
        let paper = Img::from_fn(DIAL_PX, DIAL_PX, 3, |x, y| {
            let (dx, dy) = from_axis(x, y);
            grey(if dx < -120.0 && dx.hypot(dy) > 100.0 { 0.2 } else { 0.4 })
        });
        let packed = cover(&gleam, &paper, ro);
        let half = DIAL_PX / 2;
        for (x, dark) in [(half + 150, 0.0), (half - 150, 0.5 * SHADE)] {
            let kept = packed.get(x, half, 3);
            assert!((kept - f32::max(dark, 0.05)).abs() < 1.5 / 255.0, "{x}: {kept}");
            for (channel, want) in [0.01, 0.02, 0.05].into_iter().enumerate() {
                let light = img::srgb_decode(packed.get(x, half, channel)) * kept;
                assert!((light - want).abs() < 3e-4, "{x}, {channel}: {light} not {want}");
            }
        }
        // Beyond the crystal's seat there is nothing.
        assert_eq!(packed.get(half + 230, half, 3), 0.0);
    }

    #[test]
    fn a_part_under_all_lamps_is_the_sum_of_its_pictures() {
        let at = |level: f32, alpha: f32| {
            let v = img::srgb_encode(level);
            Img::from_fn(3, 2, 4, |_, _| [v, v, v, alpha])
        };
        let sum = together(&[(at(0.10, 1.0), 2.0), (at(0.30, 0.5), 1.0), (at(0.90, 1.0), 0.0)]);
        assert!((luminance(&sum, 1, 1) - 0.35).abs() < 1e-3 && sum.get(1, 1, 3) == 1.0);
        assert!((luminance(&together(&[(at(0.9, 1.0), 3.0)]), 0, 0) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_scene_knows_every_lamp_of_the_glass_and_each_picture_has_one_name() {
        let mut names = Vec::new();
        for lamp in &LAMPS {
            assert!(glass::SCRIPT.contains(&format!("'{}': [", lamp.name)), "{}", lamp.name);
            assert!(lamp.share.iter().all(|share| *share >= 0.0));
            names.extend(SLABS.map(|(slab, _)| lamp.file(slab, 0)));
            assert_eq!(lamp.swings, lamp.file("pane", 1) != lamp.file("pane", 0));
        }
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 2 * LAMPS.len());
    }

    #[test]
    fn the_light_in_the_bar_is_even_in_green_and_blue_hands_it_over_to_red() {
        let [w, h] = [LIGHT_OUT + LIGHT_END + LIGHT_MIDDLE, BAR_PX[1]].map(|n| n * SCALE);
        // A bright line with a little noise along it, dark before the light's end.
        let master = Img::from_fn(w, h, 4, |x, y| {
            let on = x >= LIGHT_OUT * SCALE && y.abs_diff(h / 2) < 3 * SCALE;
            let v = img::srgb_encode(if on { 0.6 + 0.02 * ((x / 7) % 2) as f32 } else { 0.0 });
            [v, v, v, 1.0]
        });
        let im = rod_light(&master, &master);
        assert_eq!((im.w, im.h), (w * BAR_KEPT / SCALE, 2 * h * BAR_KEPT / SCALE));
        let end = (LIGHT_OUT + LIGHT_END) * BAR_KEPT;
        for row in [im.h / 4, 3 * im.h / 4] {
            let level = |x: usize, c: usize| img::srgb_decode(im.get(x, row, c));
            assert!((level(end, 1) - 1.0).abs() < 1e-3 && level(4, 1) < 1e-3);
            for x in end..im.w {
                assert_eq!(im.get(x, row, 1), im.get(end, row, 1), "uneven at {x}");
                assert!(level(x, 2) <= level(x - 1, 2) + 0.05);
                assert!((level(x, 0) + level(x, 2) - level(x, 1)).abs() < 0.02, "a step at {x}");
            }
            assert!(level(im.w - 1, 2) < 1e-3 && (level(end, 2) - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn the_cabin_plate_keeps_the_grain_sdxl_drew_and_the_joined_seam() {
        // SDXL drew a fine weave; the upscale is one even grey.
        let weave = |x: usize, y: usize| if (x / 2 + y / 2).is_multiple_of(2) { 0.6 } else { 0.3 };
        let base = Img::from_fn(352, 176, 3, |x, y| [weave(x, y); 4]);
        let drawn = Img::from_fn(1024, 512, 3, |_, _| [0.9; 4]);
        let plate = own_grain(&base, &drawn);
        assert_eq!((plate.w, plate.h), (drawn.w, drawn.h));
        let rolled = tile::roll(&base, Wrap::Panorama);
        let (mut apart, mut n) = (0.0_f32, 0.0_f32);
        for y in 0..plate.h {
            assert!((plate.get(512, y, 0) - 0.9).abs() < 1e-3, "the seam at {y}");
            for x in 0..300 {
                // Bilinear reading of SDXL's own picture at the same place.
                let at = |v: usize| (v as f32 + 0.5) * 352.0 / 1024.0;
                apart += (plate.get(x, y, 0) - rolled.sample(at(x), at(y), 0, true)).abs();
                n += 1.0;
            }
            // The two ends are neighbours: no step between them that the weave does not have.
            assert!(
                (plate.get(0, y, 0) - plate.get(1023, y, 0)).abs() < 0.2,
                "the wrap at {y}"
            );
        }
        assert!(apart / n < 0.05, "{} from SDXL's weave", apart / n);
    }

    #[test]
    fn a_line_thinner_than_a_pixel_loses_its_beads_and_none_of_its_light() {
        // A line half a small pixel wide that climbs one small pixel in ten.
        let (k, side) = (4, 160);
        let master = Img::from_fn(side, side, 4, |x, y| {
            let on = (y as f32 - 70.0 - 0.1 * x as f32).abs() < 1.0;
            let v = if on { 0.8 } else { 0.0 };
            [v, v, v, 1.0]
        });
        // The brightest pixel of each column, and all the light, away from the borders.
        let measure = |im: &Img| {
            let column = |x: usize| (0..im.h).map(move |y| (x, y));
            let (mut low, mut high, mut sum) = (f32::MAX, 0.0_f32, 0.0_f32);
            for x in 8..im.w - 8 {
                let peak = column(x).map(|(x, y)| luminance(im, x, y)).fold(0.0, f32::max);
                (low, high) = (low.min(peak), high.max(peak));
                sum += column(x).map(|(x, y)| luminance(im, x, y)).sum::<f32>();
            }
            (high / low, sum)
        };
        let (boxed, soft) = (measure(&img::box_down(&master, k)), measure(&reduced(&master, k)));
        assert!(
            boxed.0 > 1.6 && soft.0 < 0.85 * boxed.0,
            "beads: {} from {}",
            soft.0,
            boxed.0
        );
        assert!(
            (soft.1 / boxed.1 - 1.0).abs() < 0.01,
            "light: {} from {}",
            soft.1,
            boxed.1
        );
    }

    #[test]
    fn a_percentile_of_nothing_is_zero() {
        assert_eq!(percentile(&mut [], 0.95), 0.0);
        assert_eq!(percentile(&mut [3.0, 1.0, 2.0], 0.5), 2.0);
    }
}
