//! DriftGlass's bespoke assets (`assets/clusters/drift_glass/`, ledger
//! `assets/clusters/drift_glass/ASSETS.md`): the drifting car and the ground it slides over, seen
//! from straight above.
//!
//! - **The car (Blender):** a wide-body drift coupé sculpted in [`car`], lit by one studio that
//!   stays put while the car turns under it. One plate per 15° of yaw, all the way round, so the
//!   cluster can turn the sprite by the slip angle and cross-fade the two nearest plates: the
//!   highlights stay on the light's side and run over the body as it slides. Its brake lamps and
//!   the light in its cabin are emission plates for Add layers, its shadow a soft silhouette, and
//!   the front wheel, tyre and rim, a sprite of its own that steers.
//! - **The kerb (Blender over a ComfyUI paint):** ribbed, painted blocks that repeat along y.
//! - **The road and the smoke (ComfyUI):** a seamless asphalt with its speed-blurred twin and four
//!   puffs of tyre smoke. The limiter's exhaust pops are drawn by the cluster.
//! - **The light on the road ([`glow`], arithmetic):** the underglow in its stages, the headlamp
//!   beams and the brake lamps' pool. The cluster tints and adds them, then multiplies the sum by
//!   the asphalt.
//!
//! `cargo run --release -p asset-forge -- --masters drift_glass build --set drift_glass` (hold the
//! local GPU lock). Each job is cached by its fingerprint, so a rebuild with nothing changed uses
//! no GPU. `--only lights,pictures,car,brake,cabin,wheel,kerb` picks jobs (`lights` needs no
//! GPU at all), and `asphalt`, `kerb_paint` or `smoke` one of the pictures; `DRIFT_GLASS_LOOK`
//! runs a trial ([`look`]).
mod car;
mod glow;
mod look;

use self::car::{Car, Cast, Finish, Panel, FRONT_WHEEL, KERB, PIVOT, PX_PER_M, TYRE};
use self::look::{Develop, Look, Picture};
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use serde_json::json;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/drift_glass";
/// This dash's folder in the masters store.
const MASTERS_SUB: &str = "drift_glass";

/// The car's sprite in car px: x, y, width, height. Mirrors, wing and splitter fit inside it.
const CAR_FRAME: [f32; 4] = [-96.0, -192.0, 192.0, 384.0];
/// The front wheel's sprite, centred on its steering axis.
const WHEEL_FRAME: [f32; 4] = [-16.0, -32.0, 32.0, 64.0];
/// One repeat of the kerb, with a margin on either side for its edges.
const KERB_FRAME: [f32; 4] = [-2.0, -104.0, 48.0, 208.0];
/// Runtime px per car px of every sprite: the largest view, the compact layout, draws the car at
/// 1.25, so no view enlarges one.
const DENSITY: f32 = 1.25;
/// Render px per runtime px of the kerb: its sprite is small, its paint is not.
const KERB_SCALE: f32 = 8.0;
/// Margin round the car's shadows (car px), and car px per px of theirs (a blur needs no more).
const SHADOW_PAD: usize = 48;
const SHADOW_DOWN: usize = 2;
/// Stops under the plates' exposure: a glint eight times over white survives into the 16-bit
/// master, and [`develop`] rolls it off.
const STOPS: f32 = -3.0;
/// The studio aims at the belt line.
const TARGET_Z: f32 = 60.0;
/// Columns of the underglow's atlas.
const GLOW_COLS: usize = 4;
/// ComfyUI master size (px).
const MASTER: usize = 4096;
/// The scrim's forged carbon (Tools · ComfyUI's v3b): flakes and their fibre directions.
const CARBON: &str = r"D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png";
const CARBON_DIRECTION: &str = r"D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_direction.png";
/// One carbon tile (car px): the median flake is 7 px, about 9 cm of car.
const CARBON_TILE: f32 = 400.0;

/// The ComfyUI pictures that ship. A prompt names only the surface or the one subject, so SDXL
/// adds no objects of its own.
fn pictures() -> Vec<Picture> {
    let picture = |name: &str, prompt: &str, negative: &str, seed, tile| Picture {
        name: name.into(),
        prompt: prompt.into(),
        negative: negative.into(),
        seed,
        tile,
    };
    let smoke = "studio photograph of one dense billowing puff of white tyre smoke, soft rounded \
                 cauliflower volume, wispy torn edges fading into darkness, evenly lit from above, \
                 centred and isolated on a pure black background, fine detail";
    let no_smoke = "fire, flame, car, tyre, wheel, person, face, sky, landscape, floor, ground, horizon, \
                    colour, blue, text, frame, border, grey background";
    vec![
        picture(
            "asphalt",
            "aerial drone photograph looking straight down at a dark race track asphalt surface, fine \
             even aggregate grain, faint long black tyre rubber marks, subtle darker patches, flat \
             top-down, soft overcast light, no shadows, seamless tileable texture",
            "road markings, painted lines, white lines, yellow lines, arrows, kerbs, grass, car, wheel, \
             pebbles, stones, gravel, cobblestones, puddles, leaves, manhole, text, frame, colour",
            84_101,
            true,
        ),
        picture(
            "kerb_paint",
            "flat top-down photograph of old white road paint on concrete, chalky, fine hairline cracks, \
             small chips, scuffed with soft grey rubber smears, even diffuse light, seamless tileable \
             texture, material scan",
            "text, arrows, lines, colour, red, yellow, leaves, shadow, depth, holes",
            84_211,
            true,
        ),
        picture("smoke_0", smoke, no_smoke, 84_301, false),
        picture("smoke_1", smoke, no_smoke, 84_302, false),
        picture("smoke_2", smoke, no_smoke, 84_303, false),
        picture("smoke_3", smoke, no_smoke, 84_304, false),
    ]
}

/// What a run produced, for the ledger.
#[derive(Default)]
struct Book {
    rows: Vec<String>,
    masters: Vec<(PathBuf, String)>,
}

/// Builds everything, or a trial's share of it.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let (look, trial) = Look::load()?;
    let mut work = ctx.scratch("drift_glass")?;
    if trial {
        work = work.join("trial");
    }
    let out = if trial { work.join("out") } else { ctx.abs(DIR) };
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let only = ctx.only.clone();
    let wants = |job: &str| only.as_deref().is_none_or(|o| o.split(',').any(|o| o == job));
    let paths = &ctx.paths;
    let mut book = Book::default();

    let pictures: Vec<&Picture> = look
        .pictures
        .iter()
        .filter(|p| wants("pictures") || wants(picture_job(&p.name)))
        .collect();
    if !pictures.is_empty() {
        make_pictures(paths, &pictures, &work.join("comfyui"), &out, &mut book)?;
    }
    if wants("lights") {
        make_lights(&out, &mut book)?;
    }
    if ["car", "brake", "cabin"].into_iter().any(wants) {
        let parts = car_parts(&look)?;
        if wants("car") {
            make_car(paths, &look, &parts, &work, &out, &mut book)?;
            for (name, group) in &look.groups {
                println!("  lamps: {name}");
                let (work, out) = (work.join("groups").join(name), out.join("groups").join(name));
                make_car(
                    paths,
                    &look.under(group),
                    &parts,
                    &ensure(work)?,
                    &ensure(out)?,
                    &mut book,
                )?;
            }
        }
        if wants("brake") {
            make_brake(paths, &look, &parts, &work, &out, &mut book)?;
        }
        if wants("cabin") {
            make_cabin(paths, &look, &parts, &work, &out, &mut book)?;
        }
    }
    if wants("wheel") {
        make_wheel(paths, &look, &work, &out, &mut book)?;
    }
    if wants("kerb") {
        make_kerb(paths, &look, &work, &out, &mut book)?;
    }
    if trial || only.is_some() {
        println!("  {} file(s) in {}; no ledger", book.rows.len(), out.display());
        return Ok(());
    }
    let previews = crate::lane::write_previews(&book.masters, &ensure(work.join("previews"))?, MASTERS_SUB)?;
    write_ledger(ctx, &book, previews)
}

/// The job a picture belongs to: the four puffs of smoke are one.
fn picture_job(name: &str) -> &str {
    name.trim_end_matches(|c: char| c == '_' || c.is_ascii_digit())
}

fn ensure(dir: PathBuf) -> Result<PathBuf> {
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    Ok(dir)
}

// ---------------------------------------------------------------------------------------------
// Blender
// ---------------------------------------------------------------------------------------------

/// Which of the car's own lights burn in a render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lamps {
    /// The daytime lamps only: the car as it always is.
    Day,
    /// The brake lamps too.
    Brake,
    /// The cabin: every pane is lit from inside, and nothing else is.
    Cabin,
}

/// A part ready for Blender.
struct Body {
    name: String,
    finish: Vec<Finish>,
    mesh: Cast,
}

impl From<&Panel> for Body {
    fn from(p: &Panel) -> Self {
        Self {
            name: p.name.into(),
            finish: p.finish.clone(),
            mesh: p.cast(),
        }
    }
}

impl From<car::Solid> for Body {
    fn from(p: car::Solid) -> Self {
        Self {
            name: p.name.into(),
            finish: vec![p.finish],
            mesh: p.mesh,
        }
    }
}

impl Body {
    /// The hero part. The library turns every slot-1 face upwards (a needle's blade relies on
    /// it), so slot 1 goes to the walls and the tops keep the others.
    fn part(&self, look: &Look, lamps: Lamps) -> Part {
        let wall = self.finish.len().saturating_sub(1);
        let slot = |m: u8| match usize::from(m) {
            0 => 0,
            m if m == wall => 1,
            _ => m + 1,
        };
        let mut finish = self.finish.clone();
        if wall > 0 {
            finish.rotate_right(1);
            finish.swap(0, 1);
        }
        let mesh = Mesh {
            verts: self.mesh.verts.clone(),
            faces: self.mesh.faces.clone(),
            mats: self.mesh.mats.iter().map(|&m| slot(m)).collect(),
            smooth: true,
        };
        let mats = finish.iter().map(|&f| material(look, f, lamps)).collect();
        Part::mesh(&self.name, [0.0, 0.0], 0.0, mesh, mats)
    }
}

/// The car's parts: cast here, or read from a trial's file.
fn car_parts(look: &Look) -> Result<Vec<Body>> {
    #[derive(serde::Deserialize)]
    struct Raw {
        name: String,
        finish: Vec<String>,
        verts: Vec<[f32; 3]>,
        faces: Vec<Vec<u32>>,
        mats: Vec<u8>,
    }
    let Some(path) = &look.mesh else {
        return Ok(Car::panels().iter().map(Body::from).collect());
    };
    let text = std::fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    let raw: Vec<Raw> =
        serde_json::from_str(&text).map_err(|e| tool_err("drift_glass", format!("{}: {e}", path.display())))?;
    raw.into_iter()
        .map(|r| {
            let finish = r
                .finish
                .iter()
                .map(|n| {
                    Finish::ALL
                        .into_iter()
                        .find(|f| format!("{f:?}") == *n)
                        .ok_or_else(|| tool_err("drift_glass", format!("{}: no finish {n}", r.name)))
                })
                .collect::<Result<_>>()?;
            Ok(Body {
                name: r.name,
                finish,
                mesh: Cast {
                    verts: r.verts,
                    faces: r.faces,
                    mats: r.mats,
                },
            })
        })
        .collect()
}

/// The hero material of a finish, with these lamps on.
fn material(look: &Look, finish: Finish, lamps: Lamps) -> Mat {
    let braking = lamps == Lamps::Brake;
    let forged = || {
        mat::forged(CARBON, CARBON_TILE)
            .set("direction", CARBON_DIRECTION)
            .set("aniso", 0.6)
            .set("dark", 0.003)
            .set("coat", 1.0)
            .set("coat_rough", 0.04)
    };
    // The library's one builder with a colour texture; [`make_kerb`] adds the paint's file.
    let kerb = |tint: [f32; 3], name: &str| {
        Mat::new("leather", name)
            .set("tile_px", KERB[1] as f32)
            .set("tint", json!(tint))
            .set("grain", 1.2)
            .set("sheen", 0.0)
            .rough(0.5)
    };
    let m = match finish {
        // Two lobes: a satin metallic base under a hard, slightly orange-peeled lacquer.
        Finish::Paint => Mat::new("metal", "dg_paint")
            .color([0.17, 0.18, 0.205])
            .rough(0.4)
            .set("metallic", 0.7)
            .set("coat", 1.0)
            .set("coat_rough", 0.045),
        Finish::Forged => forged().set("light", 0.2).named("dg_forged"),
        Finish::Roof => forged().set("light", 0.07).set("sparkle", 0.5).named("dg_roof"),
        Finish::Satin => mat::matte([0.014, 0.014, 0.016]).rough(0.46).named("dg_satin"),
        // The cage and the pillars stand before the light, so they keep their shapes.
        Finish::Glass if lamps == Lamps::Cabin => mat::emissive([1.0; 3], 1.0).named("dg_glass"),
        Finish::Glass => mat::piano_black()
            .color([0.004, 0.005, 0.007])
            .rough(0.04)
            .named("dg_glass"),
        // Behind the glass, so it carries the glass's own reflection too.
        Finish::Cage => Mat::new("dielectric", "dg_cage")
            .color([0.045, 0.046, 0.05])
            .rough(0.5)
            .set("coat", 1.0)
            .set("coat_rough", 0.0),
        Finish::Void => mat::matte([0.002, 0.002, 0.002])
            .set("spec", 0.0)
            .rough(0.95)
            .named("dg_void"),
        Finish::Alloy => mat::machined_alu().set("grain", 0.6).named("dg_alloy"),
        Finish::Daylight => {
            let on = if lamps == Lamps::Cabin { 0.0 } else { 0.55 };
            mat::emissive([0.80, 0.90, 1.0], on).named("dg_daylight")
        }
        Finish::Reflector => mat::polished(metal::CHROME).named("dg_reflector"),
        Finish::TailLens => mat::jewel([0.16, 0.003, 0.008], if braking { 0.5 } else { 0.0 }, 8.0)
            .set("emit", json!([1.0, 0.012, 0.01]))
            .named("dg_tail_lens"),
        Finish::TailLight => mat::jewel([0.34, 0.01, 0.02], if braking { 7.0 } else { 0.0 }, 8.0)
            .set("emit", json!([1.0, 0.03, 0.02]))
            .named("dg_tail_light"),
        Finish::Titanium => mat::machined_alu()
            .color([0.30, 0.30, 0.46])
            .rough(0.24)
            .set("grain", 0.6)
            .named("dg_titanium"),
        Finish::Rubber => mat::matte([0.016, 0.016, 0.017]).rough(0.62).named("dg_rubber"),
        Finish::KerbRed => kerb([0.46, 0.018, 0.028], "dg_kerb_red"),
        Finish::KerbWhite => kerb([0.62, 0.61, 0.58], "dg_kerb_white"),
    };
    look.finish(m)
}

/// The studio, turned so that the car stands at yaw 0 under the light of yaw `turn`.
fn studio(look: &Look, span: f32, turn: f32) -> Rig {
    const NAMES: [&str; 8] = ["key", "rim", "fill_a", "fill_b", "top", "lamp_5", "lamp_6", "lamp_7"];
    let lights = look
        .lamps
        .iter()
        .zip(NAMES)
        .map(|(l, name)| {
            Light::strip(
                name,
                l.az - turn,
                l.el,
                l.dist * span,
                l.size[0] * span,
                l.size[1] * span,
                l.power,
            )
            .tint(l.tint)
        })
        .collect();
    Rig {
        lights,
        hdri: look.hdri,
        hdri_rot: look.lamps.first().map_or(-135.0, |l| l.az) - turn,
        target: [0.0, 0.0, TARGET_Z],
        exposure: STOPS,
        env: None,
    }
}

/// A scene over `frame` with one beauty per yaw in `turns`.
fn scene(look: &Look, name: &str, frame: [f32; 4], scale: f32, turns: &[f32]) -> Scene {
    let [x, y, w, h] = frame;
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(scale));
    // The studio is the car's own size in every scene, so all the parts share one light.
    let span = CAR_FRAME[3];
    s.rig = studio(look, span, turns.first().copied().unwrap_or(0.0));
    let key = look.lamps.first().map_or(-135.0, |l| l.az);
    s.swing = turns.iter().skip(1).map(|t| key - t).collect();
    s.samples = look.samples;
    s.passes = Passes {
        swing: turns.len() > 1,
        ..Passes::BEAUTY
    };
    s
}

/// The car's plates, one per yaw, and its shadow.
fn make_car(paths: &Paths, look: &Look, parts: &[Body], work: &Path, out: &Path, book: &mut Book) -> Result<()> {
    let turns = look.turns();
    let mut s = scene(look, "drift_glass_car", CAR_FRAME, look.scale * DENSITY, &turns);
    for p in parts {
        s.add(p.part(look, Lamps::Day));
    }
    let r = s.render(paths, &work.join("car"))?;
    let mut bytes = 0;
    let mut plates = Vec::new();
    for (i, beauty) in r.beauty.iter().enumerate() {
        let plate = develop(&img::load(beauty)?, look.car, look.scale);
        bytes += img::save_png(&plate, &out.join(format!("car_{i:02}.png")), false, true)?;
        println!("    car_{i:02} yaw {:>4}: {}", turns[i], Levels::of(&plate));
        book.masters
            .push((beauty.clone(), format!("the car, yaw {}°", turns[i])));
        plates.push(plate);
    }
    let Some(first) = plates.first() else {
        return Ok(());
    };
    book.rows.push(format!(
        "| `car_00.png` to `car_{:02}.png` | the drift coupé from above, nose up, one plate per {}° of yaw under a studio that stays put (sRGB, straight alpha); covers x {}..{}, y {}..{} car px round the car's centre, {PX_PER_M} px per metre; turns about ({}, {}) | {}x{} each | {} KB together | blender:hero (drift_glass::car, Cycles {} samples, ortho at {} px per runtime px and {DENSITY} runtime px per car px, highlights rolled off from {} to {}, box-filtered and sharpened {}) | MIT (asset-forge) | the hero: turned by the slip angle, the two nearest plates cross-faded. Masters `hero_drift_glass_car/beauty_*.png` |",
        plates.len() - 1,
        look.step,
        CAR_FRAME[0],
        CAR_FRAME[0] + CAR_FRAME[2],
        CAR_FRAME[1],
        CAR_FRAME[1] + CAR_FRAME[3],
        PIVOT[0],
        PIVOT[1],
        first.w,
        first.h,
        bytes / 1024,
        s.samples,
        look.scale,
        look.car.knee,
        look.car.cap,
        look.car.sharpen,
    ));
    let used = [
        "turns with the car, offset on the screen away from the light",
        "turns with the car, no offset: it parts the car from the road all round",
    ];
    for ((name, dark), used) in ["car_shadow", "car_contact"].into_iter().zip(shadows(first)).zip(used) {
        let bytes = img::save_png(&dark, &out.join(format!("{name}.png")), false, true)?;
        book.rows.push(format!(
            "| `{name}.png` | the car's silhouette blurred, black, straight alpha; the sprite's frame and {SHADOW_PAD} car px round it, one px per {SHADOW_DOWN} car px | {}x{} | {} KB | asset-forge (drift_glass::shadows, from `car_00.png`'s alpha) | MIT (asset-forge) | {used} |",
            dark.w,
            dark.h,
            bytes / 1024,
        ));
    }
    img::save_png(
        &sheet(&plates, &turns),
        &ensure(work.join("sheets"))?.join("car.png"),
        false,
        true,
    )?;
    Ok(())
}

/// The brake lamps' light alone, as it falls on the lamps, the wing and the diffuser.
fn make_brake(paths: &Paths, look: &Look, parts: &[Body], work: &Path, out: &Path, book: &mut Book) -> Result<()> {
    let mut s = scene(look, "drift_glass_brake", CAR_FRAME, look.scale * DENSITY, &[0.0]);
    s.passes.emission = true;
    for p in parts {
        s.add(p.part(look, Lamps::Brake));
    }
    let r = s.render(paths, &work.join("brake"))?;
    let Some(lit) = &r.emission else {
        return Err(tool_err("blender", "drift_glass_brake: no emission pass"));
    };
    // The daytime lamps emit too, but belong to the car's own plates: keep the tail only.
    let src = img::load(lit)?;
    let from = (src.h as f32 * 0.6) as usize;
    let tail = Img::from_fn(src.w, src.h, 4, |x, y| {
        let on = if y > from { 1.0 } else { 0.0 };
        [
            src.get(x, y, 0) * on,
            src.get(x, y, 1) * on,
            src.get(x, y, 2) * on,
            src.get(x, y, 3),
        ]
    });
    let plate = opaque_to_light(&develop(
        &tail,
        Develop {
            expose: 1.0,
            knee: 0.45,
            cap: 0.8,
            sharpen: 0.0,
        },
        look.scale,
    ));
    let bytes = img::save_png(&plate, &out.join("car_brake.png"), false, true)?;
    println!("    car_brake: {}", Levels::of(&plate));
    book.rows.push(format!(
        "| `car_brake.png` | the brake lamps' light alone on lamps, wing and diffuser; the car's frame | {}x{} | {} KB | blender:hero (drift_glass::brake, emission pass) | MIT (asset-forge) | Add layer over the car while the brake is on. Master `hero_drift_glass_brake/emission.png` |",
        plate.w,
        plate.h,
        bytes / 1024,
    ));
    book.masters.push((lit.clone(), "brake lamps, emission only".into()));
    Ok(())
}

/// The light in the cabin at the shift point, through the panes and round the cage.
fn make_cabin(paths: &Paths, look: &Look, parts: &[Body], work: &Path, out: &Path, book: &mut Book) -> Result<()> {
    let mut s = scene(look, "drift_glass_cabin", CAR_FRAME, look.scale * DENSITY, &[0.0]);
    s.passes.emission = true;
    for p in parts {
        s.add(p.part(look, Lamps::Cabin));
    }
    let r = s.render(paths, &work.join("cabin"))?;
    let Some(lit) = &r.emission else {
        return Err(tool_err("blender", "drift_glass_cabin: no emission pass"));
    };
    let plate = cabin(&img::load(lit)?, look.scale);
    let bytes = img::save_png(&plate, &out.join("car_cabin.png"), false, true)?;
    println!("    car_cabin: {}", Levels::of(&plate));
    book.rows.push(format!(
        "| `car_cabin.png` | the light inside the cabin, through the panes and round the roll cage, falling off towards the pillars; light only, grey; the car's frame | {}x{} | {} KB | blender:hero (drift_glass::cabin, emission pass) | MIT (asset-forge) | Add layer over the car in the shift colour at the shift point, white on the limiter. Master `hero_drift_glass_cabin/emission.png` |",
        plate.w,
        plate.h,
        bytes / 1024,
    ));
    book.masters.push((lit.clone(), "cabin light, emission only".into()));
    Ok(())
}

/// The right front wheel, eight plates round the circle. The left one is the same wheel turned half
/// round, so it takes the plate half a circle on.
fn make_wheel(paths: &Paths, look: &Look, work: &Path, out: &Path, book: &mut Book) -> Result<()> {
    let turns: Vec<f32> = (0..8).map(|i| i as f32 * 45.0).collect();
    let mut s = scene(
        look,
        "drift_glass_wheel",
        WHEEL_FRAME,
        look.scale * 2.0 * DENSITY,
        &turns,
    );
    for p in car::wheel() {
        s.add(Body::from(p).part(look, Lamps::Day));
    }
    let r = s.render(paths, &work.join("wheel"))?;
    let mut strip = Vec::new();
    for (i, beauty) in r.beauty.iter().enumerate() {
        let plate = develop(&img::load(beauty)?, look.wheel, look.scale * 2.0);
        println!("    wheel yaw {:>4}: {}", turns[i], Levels::of(&plate));
        book.masters
            .push((beauty.clone(), format!("front wheel, yaw {}°", turns[i])));
        strip.push(plate);
    }
    let atlas = img::atlas(&strip, 8);
    let bytes = img::save_png(&atlas, &out.join("wheel.png"), false, true)?;
    book.rows.push(format!(
        "| `wheel.png` | the right front wheel from above, tread, shoulders and the rim's outer lip and spokes under {}° of camber, eight yaws side by side (45° apart), each {}x{} centred on the steering axis; the left wheel is the plate for yaw + 180°, turned half round | {}x{} | {} KB | blender:hero (drift_glass::wheel) | MIT (asset-forge) | drawn under the car at (±{}, {}) and turned by the steering; {} x {} car px |",
        car::CAMBER,
        atlas.w / 8,
        atlas.h,
        atlas.w,
        atlas.h,
        bytes / 1024,
        FRONT_WHEEL[0],
        FRONT_WHEEL[1],
        TYRE[0],
        TYRE[1],
    ));
    Ok(())
}

/// One repeat of the kerb.
fn make_kerb(paths: &Paths, look: &Look, work: &Path, out: &Path, book: &mut Book) -> Result<()> {
    let paint = work.join("comfyui").join("kerb_paint.png");
    if !paint.is_file() {
        return Err(tool_err(
            "drift_glass",
            format!("the kerb needs {} (run the pictures job first)", paint.display()),
        ));
    }
    let mut part = Body::from(&car::kerb()).part(look, Lamps::Day);
    for m in &mut part.mats {
        *m = m.clone().set("texture", json!(paint));
    }
    let mut s = scene(look, "drift_glass_kerb", KERB_FRAME, KERB_SCALE * DENSITY, &[0.0]);
    s.add(part);
    let r = s.render(paths, &work.join("kerb"))?;
    let Some(beauty) = r.beauty.first() else {
        return Ok(());
    };
    let plate = develop(&img::load(beauty)?, look.kerb, KERB_SCALE);
    println!("    kerb: {}", Levels::of(&plate));
    let fast = kerb_streak(&plate);
    println!("    kerb at speed: {}", Levels::of(&fast));
    let streak = img::save_png(&fast, &out.join("kerb_fast.png"), false, true)?;
    let bytes = img::save_png(&plate, &out.join("kerb.png"), false, true)?;
    book.rows.push(format!(
        "| `kerb.png` | a circuit kerb from above, the road on its left: ribbed blocks in worn red and white paint; one repeat along y ({} px, four blocks of 0.65 m), {} px wide with a 2 px margin | {}x{} | {} KB | blender:hero (drift_glass::kerb) over comfyui:kerb_paint | MIT (asset-forge); CreativeML Open RAIL++-M output (SDXL) | the learned kerb beside the car. Master `hero_drift_glass_kerb/beauty_0.png` |",
        KERB[1],
        KERB[0],
        plate.w,
        plate.h,
        bytes / 1024,
    ));
    book.rows.push(format!(
        "| `kerb_fast.png` | the same kerb from 20 mph on: every column averaged over one red and one white block, so nothing in it can strobe, with the scuffs drawn out along it; covers the same repeat | {}x{} | {} KB | asset-forge (drift_glass::kerb_streak, from `kerb.png`) | as `kerb.png` | cross-faded with `kerb.png` by speed |",
        fast.w,
        fast.h,
        streak / 1024,
    ));
    book.masters.push((beauty.clone(), "kerb, one repeat".into()));
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Light on the road
// ---------------------------------------------------------------------------------------------

/// The underglow's cells: each stage from the nose to where it ends, so the last is the whole ring.
/// Light at mixed levels `l` is the sum of `(l[k] - l[k + 1]) * cell[k]`: one draw while it is steady.
fn glow_cells() -> Vec<glow::Light> {
    (1..=glow::STAGES).map(|n| glow::underglow(0, n)).collect()
}

/// The plates of [`glow`]: no GPU, no master.
fn make_lights(out: &Path, book: &mut Book) -> Result<()> {
    let cells: Vec<Img> = glow_cells().iter().map(light).collect();
    let mut save = |name: &str, plate: &Img, what: &str, place: [f64; 4], used: &str| -> Result<()> {
        let bytes = img::save_png(plate, &out.join(name), false, true)?;
        let [x, y, w, h] = place;
        book.rows.push(format!(
            "| `{name}` | {what}; irradiance, grey, half resolution; covers x {x}..{}, y {y}..{} car px | {}x{} | {} KB | asset-forge (drift_glass::glow, arithmetic) | MIT (asset-forge) | {used} |",
            x + w,
            y + h,
            plate.w,
            plate.h,
            bytes / 1024,
        ));
        Ok(())
    };
    save(
        "glow.png",
        &img::atlas(&cells, GLOW_COLS),
        "the underglow, the dash's rev light: from the nose back to each of its seven stages, the last the whole ring",
        glow::GLOW_FRAME,
        "Add layer on the road in the shift colour, white on the limiter, then multiplied by the asphalt",
    )?;
    save(
        "beams.png",
        &light(&glow::beams()),
        "both headlamps on the road",
        glow::BEAM_FRAME,
        "Add layer on the road, turned with the car",
    )?;
    save(
        "brake_pool.png",
        &light(&glow::brake()),
        "both brake lamps on the road",
        glow::BRAKE_FRAME,
        "Add layer on the road while the brake is on",
    )
}

/// A plate of light as a picture: sRGB-encoded, which gives its long dark tail the finest steps.
fn light(l: &glow::Light) -> Img {
    Img::from_fn(l.w, l.h, 1, |x, y| {
        [img::srgb_encode(l.v[y * l.w + x].clamp(0.0, 1.0)), 0.0, 0.0, 1.0]
    })
}

// ---------------------------------------------------------------------------------------------
// ComfyUI
// ---------------------------------------------------------------------------------------------

/// Generates the pictures asked for and their runtime files.
fn make_pictures(paths: &Paths, pictures: &[&Picture], dir: &Path, out: &Path, book: &mut Book) -> Result<()> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let mut puffs = Vec::new();
    for &p in pictures {
        let master = if p.tile {
            tile(paths, p, dir)?
        } else {
            let base = base_of(p, dir);
            let master = still(paths, p, &base, dir)?;
            book.masters.push((
                base,
                format!("{}, the 1024 px picture its master was enlarged from", p.name),
            ));
            master
        };
        book.masters
            .push((master.clone(), format!("{} (ComfyUI, seed {})", p.name, p.seed)));
        let src = img::load(&master)?;
        let made = format!(
            "comfyui:drift_glass::{} (SDXL base 1.0 + refiner, 1024², dpmpp_2m karras, 4x-UltraSharp) seed={} prompt=\"{}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)",
            p.name,
            p.seed,
            squash(&p.prompt),
        );
        if p.name == "asphalt" {
            let (still, fast) = roads(&src);
            for (name, what, plate) in [
                ("asphalt.png", "seamless dark asphalt, grey; one tile is 12.8 m", &still),
                ("asphalt_fast.png", "the same asphalt blurred along y, for speed", &fast),
            ] {
                let bytes = img::save_png(plate, &out.join(name), false, true)?;
                book.rows.push(format!(
                    "| `{name}` | {what} | {}x{} | {} KB | {made} | the lit road under the car, scrolled at its speed |",
                    plate.w,
                    plate.h,
                    bytes / 1024,
                ));
            }
        } else if p.name.starts_with("smoke") {
            puffs.push(puff(&src, 256));
        }
    }
    if !puffs.is_empty() {
        let atlas = img::atlas(&puffs, 2);
        let bytes = img::save_png(&atlas, &out.join("smoke.png"), false, true)?;
        let seeds: Vec<String> = pictures
            .iter()
            .filter(|p| p.name.starts_with("smoke"))
            .map(|p| p.seed.to_string())
            .collect();
        let prompt = pictures
            .iter()
            .find(|p| p.name.starts_with("smoke"))
            .map_or_else(String::new, |p| squash(&p.prompt));
        book.rows.push(format!(
            "| `smoke.png` | puffs of tyre smoke, two across, grey with straight alpha | {}x{} | {} KB | comfyui:drift_glass::smoke (SDXL base 1.0 + refiner, 1024², dpmpp_2m karras, 4x-UltraSharp) seeds={} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the smoke off the rear tyres while they slide |",
            atlas.w,
            atlas.h,
            bytes / 1024,
            seeds.join(","),
        ));
    }
    Ok(())
}

/// A seamless tile through the hero library's texture pipeline.
fn tile(paths: &Paths, p: &Picture, dir: &Path) -> Result<PathBuf> {
    // The library's recipes are constants. A picture may come from a trial's file, so its text
    // is leaked: once per picture, in a program that ends after them.
    let keep = |s: &str| -> &'static str { Box::leak(squash(s).into_boxed_str()) };
    let r = Recipe {
        name: keep(&p.name),
        prompt: keep(&p.prompt),
        negative: keep(&p.negative),
        seed: p.seed,
    };
    texture::make_texture(paths, &r, MASTER, dir)
}

/// Where a picture's 1024 px base lies, beside its master.
fn base_of(p: &Picture, dir: &Path) -> PathBuf {
    dir.join(format!("{}_base_1024.png", p.name))
}

/// One subject on black: txt2img and the 4x upscale, cached by its graph. The picture as SDXL made
/// it stays beside the master, so that a reviewer can see that the upscaler added nothing.
fn still(paths: &Paths, p: &Picture, base: &Path, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}.png", p.name));
    let mut job = Job::new(&squash(&p.prompt), &squash(&p.negative), p.seed);
    job.prefix = format!("drift_glass_{}", p.name);
    job.upscale = Some(crate::paths::UPSCALER.into());
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = crate::ledger::fingerprint(&[graph.as_bytes()]);
    let stamp = out.with_extension("fp");
    if out.is_file() && base.is_file() && std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == fp) {
        return Ok(out);
    }
    let c = Comfy::connect(paths)?;
    job.refiner = texture::Models::probe(&c).refiner.map(|m| (m, 0.8));
    // The same graph without its last step; ComfyUI keeps its result, so the second run only enlarges it.
    let upscale = job.upscale.take();
    for (upscale, to) in [(None, base), (upscale, out.as_path())] {
        job.upscale = upscale;
        let images = c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?;
        let bytes = images
            .first()
            .ok_or_else(|| tool_err("comfyui", format!("{}: no image", p.name)))?;
        std::fs::write(to, bytes).map_err(|e| io_err(to, e))?;
    }
    c.free();
    std::fs::write(&stamp, &fp).map_err(|e| io_err(&stamp, e))?;
    println!("  picture {} (seed {})", p.name, p.seed);
    Ok(out)
}

/// The kerb at speed: every column averaged over exactly one red and one white block, so no step is
/// left between the paints, however the repeat is cut. What differs from column to column (scuffs,
/// chips) is a fraction of its strength after that, so it is stretched about its neighbours' mean.
fn kerb_streak(plate: &Img) -> Img {
    const ROWS: usize = 26;
    const SPREAD: usize = 7;
    const STRETCH: f32 = 2.2;
    let (w, h) = (plate.w, plate.h);
    let pair = (h / 2).max(1);
    // Premultiplied light, summed over the pair of blocks that starts at each row.
    let mean = |x: usize, y0: usize| {
        let mut sum = [0.0_f32; 4];
        for y in (0..pair).map(|i| (y0 + i) % h) {
            let a = plate.get(x, y, 3);
            for (ch, s) in sum.iter_mut().enumerate().take(3) {
                *s += img::srgb_decode(plate.get(x, y, ch)) * a;
            }
            sum[3] += a;
        }
        let a = sum[3].max(1e-4);
        ([sum[0] / a, sum[1] / a, sum[2] / a], sum[3] / pair as f32)
    };
    let mut out = Img::from_fn(w, ROWS, 4, |_, _| [0.0; 4]);
    for row in 0..ROWS {
        let columns: Vec<_> = (0..w).map(|x| mean(x, row * h / ROWS)).collect();
        for x in 0..w {
            let (rgb, a) = columns[x];
            let near = &columns[x.saturating_sub(SPREAD)..(x + SPREAD + 1).min(w)];
            let light = |c: [f32; 3]| img::luma(c[0], c[1], c[2]);
            let (sum, weight) = near
                .iter()
                .fold((0.0, 1e-4), |(s, n), (c, a)| (s + light(*c) * a, n + a));
            let k = (1.0 + STRETCH * (light(rgb) / (sum / weight).max(1e-4) - 1.0)).clamp(0.6, 1.5);
            for (ch, v) in rgb.into_iter().enumerate() {
                out.set(x, row, ch, img::srgb_encode(v * k));
            }
            out.set(x, row, 3, a);
        }
    }
    out
}

/// The road at rest and at speed, from the asphalt master: grey, pressed to a dark range that
/// keeps its grain, a quarter of the master's size; and the same with its columns smeared.
fn roads(src: &Img) -> (Img, Img) {
    const MEAN: f32 = 0.05;
    const CAP: f32 = 0.16;
    let small = img::box_down(src, 4);
    let lum = |x: usize, y: usize| {
        let c = |ch: usize| img::srgb_decode(small.get(x, y, ch));
        img::luma(c(0), c(1), c(2))
    };
    let (w, h) = (small.w, small.h);
    let mut sum = 0.0_f64;
    for y in 0..h {
        for x in 0..w {
            sum += f64::from(lum(x, y));
        }
    }
    let k = MEAN / ((sum / (w * h).max(1) as f64) as f32).max(1e-4);
    let grey = |v: f32| {
        let v = img::srgb_encode(roll_off(v, 0.08, CAP));
        [v, v, v, 1.0]
    };
    let still = Img::from_fn(w, h, 1, |x, y| grey(lum(x, y) * k));
    // At speed the grain runs into streaks along the road: a long average down each column. Its
    // contrast is a fraction of the grain's, so it is stretched about the mean.
    let reach = h / 6;
    let rows = 64;
    let fast = Img::from_fn(w, rows, 1, |x, row| {
        let y0 = row * h / rows;
        let mean = (0..reach).map(|i| lum(x, (y0 + i) % h)).sum::<f32>() / reach.max(1) as f32 * k;
        grey((MEAN + (mean - MEAN) * 2.2).max(0.0))
    });
    (still, fast)
}

/// A puff: brightness becomes cover, and the shading stays in its grey.
fn puff(src: &Img, size: usize) -> Img {
    let small = puff_window(src, size);
    Img::from_fn(size, size, 4, |x, y| {
        let l = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        let grey = (0.5 + 0.5 * l).min(1.0);
        [grey, grey, grey, img::smoothstep(0.03, 0.85, l)]
    })
}

/// A subject on black, reduced to `size` px and faded to nothing at the frame, so its square
/// never shows.
fn puff_window(src: &Img, size: usize) -> Img {
    let small = img::box_down(src, (src.w / size).max(1));
    Img::from_fn(size, size, 4, |x, y| {
        let q = |v: usize| (v as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        let r = q(x).hypot(q(y));
        let w = 1.0 - img::smoothstep(0.62, 0.98, r);
        let c = |ch: usize| small.get(x.min(small.w - 1), y.min(small.h - 1), ch) * w;
        [c(0), c(1), c(2), 1.0]
    })
}

// ---------------------------------------------------------------------------------------------
// Development
// ---------------------------------------------------------------------------------------------

/// `y` unchanged up to `knee`, then bent towards `cap`, which it never reaches.
fn roll_off(y: f32, knee: f32, cap: f32) -> f32 {
    if y <= knee || cap <= knee {
        return y;
    }
    let span = cap - knee;
    knee + span * (1.0 - (-(y - knee) / span).exp())
}

/// Turns a 16-bit render into its runtime plate: exposure and highlight roll-off on the master,
/// the reduction to 1 px per 4K px in linear light, and an unsharp pass on the colour (the
/// outline's coverage is left as it is).
fn develop(src: &Img, d: Develop, scale: f32) -> Img {
    let gain = d.expose / STOPS.exp2();
    let mut lit = src.to_channels(4);
    if src.c < 4 {
        lit.data.chunks_exact_mut(4).for_each(|p| p[3] = 1.0);
    }
    for px in lit.data.chunks_exact_mut(4) {
        let lin = [px[0], px[1], px[2]].map(|v| img::srgb_decode(v) * gain);
        let y = img::luma(lin[0], lin[1], lin[2]);
        let k = if y > d.knee {
            roll_off(y, d.knee, d.cap) / y
        } else {
            1.0
        };
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * k);
        }
    }
    let small = img::box_down(&lit, scale.round().max(1.0) as usize);
    sharpen(&small, d.sharpen, d.cap)
}

/// Unsharp in linear light over the four neighbours, weighted by their cover.
fn sharpen(src: &Img, amount: f32, cap: f32) -> Img {
    if amount <= 0.0 {
        return src.clone();
    }
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let a = src.get(x, y, 3);
        let mut out = [0.0, 0.0, 0.0, a];
        if a <= 0.0 {
            return out;
        }
        let near = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (ch, v) in out.iter_mut().enumerate().take(3) {
            let here = img::srgb_decode(src.get(x, y, ch));
            let (mut sum, mut weight) = (0.0, 0.0);
            for (dx, dy) in near {
                let w = src.get_clamp(x as isize + dx, y as isize + dy, 3);
                sum += img::srgb_decode(src.get_clamp(x as isize + dx, y as isize + dy, ch)) * w;
                weight += w;
            }
            let mean = if weight > 1e-4 { sum / weight } else { here };
            *v = img::srgb_encode((here + amount * (here - mean)).clamp(0.0, cap));
        }
        out
    })
}

/// A plate of light: what is black becomes clear, so an Add layer and a Normal one both work.
fn opaque_to_light(src: &Img) -> Img {
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let c = [0, 1, 2].map(|ch| src.get(x, y, ch) * src.get(x, y, 3));
        let a = c[0].max(c[1]).max(c[2]);
        let k = if a > 1e-3 { 1.0 / a } else { 0.0 };
        [c[0] * k, c[1] * k, c[2] * k, a]
    })
}

/// The cabin's light from its emission pass: grey, 1 px per 4K px, and dimmer towards the pillars,
/// as light from the middle of a cabin is.
fn cabin(src: &Img, scale: f32) -> Img {
    let small = img::box_down(src, scale.round().max(1.0) as usize);
    let (w, h) = (small.w, small.h);
    let v: Vec<f32> = (0..w * h)
        .map(|i| {
            let c = |ch: usize| img::srgb_decode(small.get(i % w, i / w, ch.min(small.c - 1)));
            let cover = if small.c == 4 { small.get(i % w, i / w, 3) } else { 1.0 };
            img::luma(c(0), c(1), c(2)) * cover
        })
        .collect();
    let deep = (0..3).fold(v.clone(), |f, _| img::box_blur_wrap(&f, w, h, 7));
    let top = deep.iter().copied().fold(0.0_f32, f32::max).max(1e-4);
    Img::from_fn(w, h, 1, |x, y| {
        let i = y * w + x;
        let l = v[i] * (0.3 + 0.7 * deep[i] / top);
        [img::srgb_encode(l.clamp(0.0, 1.0)), 0.0, 0.0, 1.0]
    })
}

/// The car's two shadows, from its silhouette: the wide soft one, and the dark line where it stands
/// on the road, darkest under the sills and gone 12 car px (15 cm) out.
fn shadows(plate: &Img) -> [Img; 2] {
    let px = plate.w as f32 / CAR_FRAME[2];
    let size = |i: usize| (CAR_FRAME[i] as usize + 2 * SHADOW_PAD) / SHADOW_DOWN;
    let (w, h) = (size(2), size(3));
    let cover: Vec<f32> = (0..w * h)
        .map(|i| {
            let car = |v: usize| ((v as f32 + 0.5) * SHADOW_DOWN as f32 - SHADOW_PAD as f32) * px;
            let (x, y) = (car(i % w), car(i / w));
            if x < 0.0 || y < 0.0 || x >= plate.w as f32 || y >= plate.h as f32 {
                return 0.0;
            }
            plate.sample(x, y, 3, false)
        })
        .collect();
    let soft = |r: usize| (0..3).fold(cover.clone(), |f, _| img::box_blur_wrap(&f, w, h, r));
    let black = |v: &[f32], k: f32| Img::from_fn(w, h, 4, |x, y| [0.0, 0.0, 0.0, (k * v[y * w + x]).clamp(0.0, 0.95)]);
    [black(&soft(9), 0.9), black(&soft(2), 1.5)]
}

/// Linear luminance of a plate's covered pixels: what the static caps are checked against.
struct Levels {
    p5: f32,
    p50: f32,
    p95: f32,
    max: f32,
}

impl Levels {
    fn of(p: &Img) -> Self {
        let mut l: Vec<f32> = p
            .data
            .chunks_exact(p.c.max(1))
            .filter(|px| px.len() < 4 || px[3] > 0.5)
            .map(|px| {
                let c = |i: usize| img::srgb_decode(px[i.min(px.len() - 1)]);
                img::luma(c(0), c(1), c(2))
            })
            .collect();
        l.sort_by(f32::total_cmp);
        let at = |q: f32| {
            l.get(((l.len() as f32 * q) as usize).min(l.len().saturating_sub(1)))
                .copied()
                .unwrap_or(0.0)
        };
        Self {
            p5: at(0.05),
            p50: at(0.5),
            p95: at(0.95),
            max: at(1.0),
        }
    }
}

impl std::fmt::Display for Levels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "luminance p5 {:.3}, p50 {:.3}, p95 {:.3}, max {:.3}",
            self.p5, self.p50, self.p95, self.max
        )
    }
}

/// Every plate as the driver sees it, turned by its own yaw under the one light, on black.
fn sheet(plates: &[Img], turns: &[f32]) -> Img {
    const CELL: usize = 440;
    let cols = plates.len().clamp(1, 6);
    let mut out = Img::from_fn(CELL * cols, CELL * plates.len().div_ceil(cols), 3, |_, _| [0.0; 4]);
    for (i, (p, turn)) in plates.iter().zip(turns).enumerate() {
        let (ox, oy) = ((i % cols) * CELL, (i / cols) * CELL);
        let (sin, cos) = turn.to_radians().sin_cos();
        let half = CELL as f32 * 0.5;
        for y in 0..CELL {
            for x in 0..CELL {
                let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
                let (u, v) = (dx * cos + dy * sin, -dx * sin + dy * cos);
                let (u, v) = (u + p.w as f32 * 0.5, v + p.h as f32 * 0.5);
                if u < 0.0 || v < 0.0 || u >= p.w as f32 || v >= p.h as f32 {
                    continue;
                }
                let a = p.sample(u, v, 3, false);
                for ch in 0..3 {
                    out.set(ox + x, oy + y, ch, p.sample(u, v, ch, false) * a);
                }
            }
        }
    }
    out
}

/// Writes the dash's own ledger.
fn write_ledger(ctx: &Ctx, book: &Book, previews: usize) -> Result<()> {
    let mut md = String::from(
        "# DriftGlass assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters drift_glass build --set drift_glass` (recipe `tools/asset-forge/src/recipes/drift_glass.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &book.rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## Masters (`D:\\FH6\\dashes\\drift_glass\\masters\\`)\n\nCopied by `--masters drift_glass`: the Blender outputs into one sub-folder per job (`hero_drift_glass_<job>`), the ComfyUI pictures into `comfyui/`, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &book.masters {
        let name = path
            .file_name()
            .map_or_else(String::new, |s| s.to_string_lossy().to_string());
        let _ = writeln!(md, "| `{name}` | {what} |");
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} ledger rows)", book.rows.len());
    Ok(())
}

/// Collapses runs of whitespace (prompts wrapped over source lines).
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bodys_walls_take_slot_one_and_its_tops_keep_the_rest() {
        let look = Look::default();
        let body = Body::from(&car::kerb());
        assert_eq!(body.finish, [Finish::KerbRed, Finish::KerbWhite, Finish::Void]);
        let part = body.part(&look, Lamps::Day);
        let names: Vec<&str> = part.mats.iter().map(Mat::name).collect();
        assert_eq!(names, ["dg_kerb_red", "dg_void", "dg_kerb_white"]);
    }

    #[test]
    fn every_finish_has_its_own_material() {
        let look = Look::default();
        let mut names: Vec<String> = Finish::ALL
            .iter()
            .map(|&f| material(&look, f, Lamps::Day).name().to_owned())
            .collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), Finish::ALL.len());
        // A look changes a material by its name, so no lamp may change the name.
        for lamps in [Lamps::Brake, Lamps::Cabin] {
            for f in Finish::ALL {
                assert_eq!(material(&look, f, lamps).name(), material(&look, f, Lamps::Day).name());
            }
        }
    }

    #[test]
    fn each_cell_of_the_glow_atlas_holds_the_one_before_it() {
        let cells = glow_cells();
        assert_eq!(cells.len(), glow::STAGES);
        // So a mix of levels never needs a negative light.
        for pair in cells.windows(2) {
            assert!((0..pair[0].v.len()).all(|i| pair[0].v[i] <= pair[1].v[i] + 1e-4));
        }
        // It never clips, so the light's shape survives, and it uses nearly the whole range.
        let ring = &cells[glow::STAGES - 1];
        let top = ring.v.iter().copied().fold(0.0_f32, f32::max);
        assert!(top <= 1.0 && top > 0.9, "{top}");
        assert!((img::srgb_decode(light(ring).get(0, 0, 0))).abs() < 1e-4);
    }

    #[test]
    fn a_picture_can_be_asked_for_on_its_own() {
        assert_eq!(picture_job("smoke_3"), "smoke");
        assert_eq!(picture_job("kerb_paint"), "kerb_paint");
        assert_eq!(picture_job("asphalt"), "asphalt");
        let look = Look::default();
        assert_eq!(
            look.pictures.iter().filter(|p| picture_job(&p.name) == "smoke").count(),
            4
        );
    }

    #[test]
    fn the_wheel_fits_its_sprite_at_every_yaw() {
        let far = car::wheel()
            .iter()
            .flat_map(|p| p.mesh.verts.iter())
            .map(|v| f64::from(v[0].hypot(v[1])))
            .fold(0.0, f64::max);
        assert!(far < f64::from(WHEEL_FRAME[3]) / 2.0, "{far}");
    }

    #[test]
    fn the_cabins_light_falls_off_towards_the_pillars() {
        let src = Img::from_fn(192, 384, 4, |x, y| {
            let on = if (60..132).contains(&x) && (120..260).contains(&y) {
                1.0
            } else {
                0.0
            };
            [on, on, on, 1.0]
        });
        let p = cabin(&src, 1.0);
        let at = |x, y| img::srgb_decode(p.get(x, y, 0));
        assert!((at(96, 190) - 1.0).abs() < 0.02);
        assert!(at(61, 121) < 0.6 && at(61, 121) > 0.3);
        assert!(at(20, 20) < 1e-4);
    }

    #[test]
    fn the_kerb_at_speed_keeps_no_step_between_its_paints() {
        // Red and white blocks with a scuff down one column, and a clear margin.
        let plate = Img::from_fn(60, 260, 4, |x, y| {
            let paint = if (y / 65) % 2 == 0 {
                [0.6, 0.1, 0.1]
            } else {
                [0.7, 0.7, 0.68]
            };
            let k = if x == 30 { 0.7 } else { 1.0 };
            let a = if (3..57).contains(&x) { 1.0 } else { 0.0 };
            [paint[0] * k, paint[1] * k, paint[2] * k, a]
        });
        let fast = kerb_streak(&plate);
        assert_eq!(fast.w, plate.w);
        let level = |x: usize, y: usize| {
            let c = |ch: usize| img::srgb_decode(fast.get(x, y, ch));
            img::luma(c(0), c(1), c(2))
        };
        for x in 4..56 {
            let column: Vec<f32> = (0..fast.h).map(|y| level(x, y)).collect();
            let (lo, hi) = column
                .iter()
                .fold((f32::MAX, 0.0_f32), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            assert!(hi - lo < 0.01 * hi, "column {x}: {lo} to {hi}");
        }
        // The scuff stays, stronger than its share, and the margin stays clear.
        assert!(level(30, 5) < 0.7 * level(20, 5), "{} {}", level(30, 5), level(20, 5));
        assert!(fast.get(0, 5, 3) < 1e-3 && fast.get(30, 5, 3) > 0.99);
    }

    #[test]
    fn the_contact_shadow_hugs_the_car_and_the_soft_one_reaches_further() {
        let on = |x: usize, y: usize| (60..180).contains(&x) && (60..420).contains(&y);
        let plate = Img::from_fn(240, 480, 4, |x, y| [0.1, 0.1, 0.1, if on(x, y) { 1.0 } else { 0.0 }]);
        let [soft, contact] = shadows(&plate);
        assert_eq!((soft.w, soft.h), (contact.w, contact.h));
        // Car px from the sprite's left edge, half way down the car.
        let at = |s: &Img, x: f32| s.sample((x + SHADOW_PAD as f32) / SHADOW_DOWN as f32, s.h as f32 / 2.0, 3, false);
        // The side stands at car px 48. There the contact shadow is at its darkest that shows, half
        // of its full 1.5 times cover; 14 px out it is gone.
        assert!((at(&contact, 48.0) - 0.75).abs() < 0.06, "{}", at(&contact, 48.0));
        assert!(at(&contact, 34.0) < 0.02, "{}", at(&contact, 34.0));
        assert!(at(&soft, 34.0) > 0.1, "{}", at(&soft, 34.0));
    }

    #[test]
    fn the_car_fits_its_sprite() {
        let [x, y, w, h] = CAR_FRAME.map(f64::from);
        for p in Car::panels() {
            let [x0, y0, x1, y1] = p.bounds;
            assert!(
                x0 >= x && y0 >= y && x1 <= x + w && y1 <= y + h,
                "{} leaves the frame",
                p.name
            );
        }
    }

    #[test]
    fn the_light_stays_put_while_the_car_turns() {
        let look = Look::default();
        let turns = look.turns();
        let s = scene(&look, "t", CAR_FRAME, 1.0, &turns);
        let rigs = s.rigs();
        assert_eq!(rigs.len(), turns.len());
        for (rig, turn) in rigs.iter().zip(&turns) {
            for (l, lamp) in rig.lights.iter().zip(&look.lamps) {
                assert!((l.az + turn - lamp.az).rem_euclid(360.0) < 1e-2 || (l.az + turn - lamp.az).abs() < 1e-2);
            }
        }
    }

    #[test]
    fn developing_never_passes_the_cap_and_keeps_the_darks() {
        let d = Develop {
            expose: 1.0,
            knee: 0.12,
            cap: 0.34,
            sharpen: 0.5,
        };
        let src = Img::from_fn(8, 8, 4, |x, y| {
            let v = img::srgb_encode((x * y) as f32 / 49.0);
            [v, v, v, 1.0]
        });
        let out = develop(&src, d, 1.0);
        let level = |x, y| img::srgb_decode(out.get(x, y, 0));
        assert!((0..64).all(|i| level(i % 8, i / 8) <= d.cap + 1e-3));
        assert!(level(0, 0) < 1e-3);
        assert!((roll_off(0.1, d.knee, d.cap) - 0.1).abs() < 1e-6);
        assert!(roll_off(50.0, d.knee, d.cap) <= d.cap);
    }
}
