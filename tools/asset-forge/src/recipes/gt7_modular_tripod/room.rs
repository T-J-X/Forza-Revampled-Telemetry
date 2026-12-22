//! What the dash's glass mirrors. A flat window under an orthographic camera reflects one point
//! straight above it, so smoked glass renders as an even grey card. These windows are crowned a
//! little, as a pressed display cover is, and a picture of a dark pit garage hangs above the
//! camera: each glass shows the garage's rows of lights bending over its upper edge.
//!
//! The picture is ComfyUI's: SDXL builds the room on a drawing of where its lights hang
//! ([`layout`]), so the light falls where the glasses need it, and the 4x model enlarges it. It
//! is graded here so the lights are brightest at its top and gone by its middle: the numerals
//! stand on quiet glass. The crown and the picture need two materials the hero library has not
//! got; [`EXTENSION`] adds them to this recipe's own script and leaves the library, and every
//! other recipe's render cache, alone.
use super::MATRIX_TILE_PX;
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::geom::Outline;
use crate::hero::mat::Mat;
use crate::hero::part::Part;
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::hero::{bpy, plate_stats, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The garage. No car, no person, no lettering: only its lights are ever seen, out of focus.
pub(super) const PROMPT: &str = "wide angle photograph inside a dark empty motorsport pit garage at night, four long straight rows of bright white LED tube lights on a black ceiling converging to a vanishing point in the centre, black steel roof trusses, dark walls, polished black floor, everything else in deep black shadow, high contrast, symmetrical one-point perspective, clean, minimal, sharp photographic detail";
const NEGATIVE: &str = "car, vehicle, wheel, tyres, people, text, letters, logo, sign, window, daylight, sky, bright walls, white walls, colour, neon, purple, blue tint, lens flare, fog, blurry, painting, illustration, drawing, clutter, boxes";
pub(super) const SEED: u64 = 400_402;
/// SDXL's size, and the upscaled plate's.
const DRAFT: (u32, u32) = (1216, 832);
/// How much of the drawing SDXL repaints: the lights keep their places, everything else is its.
pub(super) const DENOISE: f32 = 0.80;
pub(super) const PLATE: (usize, usize) = (4864, 3328);

/// The picture's size where it hangs (local px), its centre's height on the dash, and its height
/// above the glass. The camera stands lower, so only mirrors see it.
const CARD: [f32; 2] = [4096.0, 4096.0 * 832.0 / 1216.0];
const CARD_Y: f32 = -40.0;
pub(super) const CARD_Z: f32 = 5000.0;
/// Its brightness where the plate is white.
const RADIANCE: f32 = 8.0;
/// How far it slides along the dash when the light swings 25 degrees with the car's lateral g.
const SLIDE: f32 = 140.0;
const SWING_DEG: f32 = 25.0;

/// The grade, in shares of the picture's height: full light above the first, [`FLOOR`] of it
/// below the second. The rest is black: a value under [`BLACK`] is the room's murk, not a light.
const FADE: [f32; 2] = [0.165, 0.42];
const FLOOR: f32 = 0.10;
const BLACK: f32 = 0.03;

/// The garage's three files.
pub(super) struct Garage {
    /// What SDXL drew.
    pub drawn: PathBuf,
    /// That, enlarged by the 4x model: the master.
    pub raw: PathBuf,
    /// The master graded to its lights, as Blender hangs it.
    pub lights: PathBuf,
}

/// The job's graph, which also saves the picture before the 4x model enlarges it: the asset check
/// holds the two side by side.
fn graph(job: &Job) -> Value {
    let mut graph = sdxl::build(job);
    if let Some(nodes) = graph.as_object_mut() {
        let drawn = nodes
            .values()
            .find(|n| n["class_type"] == "ImageUpscaleWithModel")
            .map(|n| n["inputs"]["image"].clone());
        if let Some(drawn) = drawn {
            let prefix = format!("{}_base", job.prefix);
            nodes.insert(
                "base".into(),
                json!({ "class_type": "SaveImage", "inputs": { "images": drawn, "filename_prefix": prefix } }),
            );
        }
    }
    graph
}

/// A PNG's width and height, from its header.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let word = |at: usize| {
        let b: [u8; 4] = png.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_be_bytes(b))
    };
    Some((word(16)?, word(20)?))
}

/// The garage picture, graded, for [`card`]. The name carries the fingerprint of the job and the
/// grade, because the render cache keys on the scene and not on file contents.
pub(super) fn ceiling(ctx: &Ctx, dir: &Path) -> Result<Garage> {
    let raw = dir.join("gt7mt_pit_garage.png");
    let drawn = dir.join("gt7mt_pit_garage_base.png");
    let mut job = Job::new(PROMPT, NEGATIVE, SEED);
    job.size = DRAFT;
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = "gt7mt_pit_garage".into();
    job.init = Some(("gt7mt_garage_layout.png".into(), DENOISE));
    let drawing = img::encode_png(&layout(), false, true)?;
    let nodes = serde_json::to_string(&graph(&job)).unwrap_or_default();
    let fp = fingerprint(&[nodes.as_bytes(), b"refiner 0.8", &drawing]);
    let fp_path = raw.with_extension("fp");
    if raw.is_file() && drawn.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui pit garage (fresh)");
    } else {
        println!("  comfyui pit garage (SDXL, {}x{})", PLATE.0, PLATE.1);
        let c = Comfy::connect(&ctx.paths)?;
        job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
        job.init = Some((c.upload_image("gt7mt_garage_layout.png", &drawing)?, DENOISE));
        let images = c.run_retry(&graph(&job), Duration::from_secs(600));
        c.free();
        let images = images?;
        // They come back in no fixed order.
        for (path, size) in [(&raw, (PLATE.0 as u32, PLATE.1 as u32)), (&drawn, DRAFT)] {
            let png = images
                .iter()
                .find(|png| png_size(png) == Some(size))
                .ok_or_else(|| tool_err("comfyui", format!("pit garage: no {}x{} picture", size.0, size.1)))?;
            img::write_file(path, png)?;
        }
        img::write_file(&fp_path, fp.as_bytes())?;
    }
    let key = fingerprint(&[fp.as_bytes(), format!("grade v1 {FADE:?} {FLOOR} {BLACK}").as_bytes()]);
    let lights = dir.join(format!("gt7mt_pit_garage_lights_{}.png", &key[..key.len().min(10)]));
    if !lights.is_file() {
        img::save_png(&grade(&img::load(&raw)?), &lights, true, true)?;
    }
    Ok(Garage { drawn, raw, lights })
}

/// The room as the drawing has it, in one-point perspective (metres, the camera at the origin):
/// the tone of what lies `right` of and `up` from the vanishing point (in focal lengths), and
/// whether that is a light. The lights are four rows of tubes under the ceiling, each longer
/// and nearer than the next.
fn drawn(right: f32, up: f32) -> (f32, bool) {
    const ROWS: [f32; 4] = [-3.4, -1.35, 1.35, 3.4];
    const TRUSSES: [f32; 6] = [1.2, 1.7, 2.4, 3.3, 4.6, 6.4];
    let (dark, truss, wall) = (0.021, 0.053, 0.080);
    let mut tone = dark;
    if right.abs() < 4.0 / 9.0 && up > -1.2 / 9.0 && up < 2.2 / 9.0 {
        tone = wall;
    }
    if up <= 0.0 {
        return (tone, false);
    }
    // Where the line of sight meets the trusses' plane, and the lights' a little lower.
    let beam = 2.2 / up;
    if (right * beam).abs() < 5.0 && TRUSSES.iter().any(|z| (*z..z * 1.07).contains(&beam)) {
        tone = truss;
    }
    let far = 2.05 / up;
    let row = ROWS.iter().any(|x| (right * far - x).abs() < 0.085);
    // A tube ends 1.42 times as far away as it starts, and the next starts a tenth further on.
    let tube = 1.42_f32;
    let turn = (far / 0.95).ln() / (tube * 1.10).ln();
    let lit = row && (0.95..8.1).contains(&far) && turn.fract() < tube.ln() / (tube * 1.10).ln();
    (tone, lit)
}

/// The drawing SDXL starts from: [`drawn`] with soft edges and a halo round every light.
fn layout() -> Img {
    const FOCAL: f32 = 620.0 / 2048.0;
    const HORIZON: f32 = 820.0 / 1365.0;
    let (w, h) = (DRAFT.0 as usize, DRAFT.1 as usize);
    let mut tone = vec![0.0_f32; w * h];
    let mut light = vec![0.0_f32; w * h];
    for (i, (t, l)) in tone.iter_mut().zip(&mut light).enumerate() {
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        for s in 0..9 {
            let (dx, dy) = ((s % 3) as f32 / 3.0 + 1.0 / 6.0, (s / 3) as f32 / 3.0 + 1.0 / 6.0);
            let right = ((x + dx) / w as f32 - 0.5) / FOCAL;
            // The same focal length down, on a picture drawn 3:2.
            let up = (HORIZON - (y + dy) / h as f32) / (FOCAL * 2048.0 / 1365.0);
            let (shade, lit) = drawn(right, up);
            *t += shade / 9.0;
            *l += f32::from(u8::from(lit)) / 9.0;
        }
    }
    let blur = |src: &[f32], r: usize| (0..3).fold(src.to_vec(), |b, _| img::box_blur_wrap(&b, w, h, r));
    let (soft, halo) = (blur(&light, 1), blur(&light, 36));
    Img::from_fn(w, h, 3, |x, y| {
        let i = y * w + x;
        let v = (tone[i] + soft[i] + 0.28 * halo[i]).min(1.0);
        [v * 0.94, v * 0.97, v, 1.0]
    })
}

/// The grade: neutral light, its murk cut to black, its brightest lamps at white, fading from
/// the top of the picture to its middle.
fn grade(plate: &Img) -> Img {
    let light = |x: usize, y: usize| img::luma(plate.get(x, y, 0), plate.get(x, y, 1), plate.get(x, y, 2));
    let mut peak = 0.0_f32;
    for y in (0..plate.h).step_by(4) {
        for x in (0..plate.w).step_by(4) {
            peak = peak.max(light(x, y));
        }
    }
    let room = (peak - BLACK).max(1e-3);
    Img::from_fn(plate.w, plate.h, 3, |x, y| {
        let at = (y as f32 + 0.5) / plate.h as f32;
        let fade = FLOOR + (1.0 - FLOOR) * (1.0 - img::smoothstep(FADE[0], FADE[1], at));
        let v = ((light(x, y) - BLACK).max(0.0) / room).min(1.0) * fade;
        // LED tubes at 6500 K beside the rig's warm key: a shade cooler than white.
        [
            img::srgb_encode(v * 0.95),
            img::srgb_encode(v * 0.985),
            img::srgb_encode(v),
            1.0,
        ]
    })
}

/// Smoked display glass over `half` px either side of `at`: the micro-matrix in its body, and a
/// clear crowned surface that mirrors `spread` times its own size of the room (across, down),
/// more towards its rim (`bulge`).
pub(super) fn glass(name: &str, relief: &str, at: [f32; 2], half: [f32; 2], spread: [f32; 2], bulge: f32) -> Mat {
    // A mirror tilted by s sees 2 * s * height further out.
    let crown = spread.map(|m| (m - 1.0) / (2.0 * CARD_Z));
    Mat::new("smoked", name)
        .set("relief", relief)
        .set("tile", MATRIX_TILE_PX)
        .set("lo", super::GLASS_ALBEDO[0])
        .set("hi", super::GLASS_ALBEDO[1])
        .set("bump", super::MATRIX_BUMP)
        .set("coat_rough", super::GLASS_HAZE)
        .set("at", json!([at[0], -at[1]]))
        .set("half", json!(half))
        .set("crown", json!(crown))
        .set("bulge", bulge)
}

/// The picture itself, hung face down over the dash.
pub(super) fn card(picture: &Path) -> Part {
    let m = Mat::new("card", "gt7mt_pit_garage")
        .set("texture", picture.to_string_lossy().to_string())
        .set("radiance", RADIANCE)
        .set("wh", json!(CARD));
    let sheet = super::trim::sheet(&Outline::rrect(0.0, 0.0, CARD[0], CARD[1], 0.0, 1), 0.0);
    Part::mesh(CARD_NAME, [0.0, CARD_Y], CARD_Z, sheet, vec![m])
}
const CARD_NAME: &str = "ceiling";

/// The two materials, and a rig that slides the picture with the light.
const EXTENSION: &str = r"
def mat_smoked(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', 0.35)
    setin(bs, 'Specular IOR Level', 0.0)
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat IOR', 1.5)
    setin(bs, 'Coat Roughness', d['coat_rough'])
    geo = node(nt, 'ShaderNodeNewGeometry')
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Position'], sp.inputs[0])
    x = M(nt, 'MULTIPLY', sp.outputs['X'], 100.0)
    y = M(nt, 'MULTIPLY', sp.outputs['Y'], 100.0)
    im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
    im.image = bpy.data.images.load(d['relief'], check_existing=True)
    im.image.colorspace_settings.name = 'Non-Color'
    lk(nt, vec3(nt, M(nt, 'DIVIDE', x, d['tile']), M(nt, 'DIVIDE', y, d['tile']), 0.0), im.inputs['Vector'])
    bw = node(nt, 'ShaderNodeRGBToBW')
    lk(nt, im.outputs['Color'], bw.inputs[0])
    v = M(nt, 'MULTIPLY_ADD', bw.outputs[0], d['hi'] - d['lo'], d['lo'])
    lk(nt, vec3(nt, v, v, M(nt, 'MULTIPLY', v, 1.12)), bs.inputs['Base Color'])
    bump(nt, bs, bw.outputs[0], d['bump'], 0.5)
    # The crown: the surface leans outwards from the glass's middle, faster near its rim. Only
    # the clear coat takes it, so the matrix under it never ripples the picture.
    u = M(nt, 'SUBTRACT', x, d['at'][0])
    w = M(nt, 'SUBTRACT', y, d['at'][1])
    qx = M(nt, 'DIVIDE', u, d['half'][0])
    qy = M(nt, 'DIVIDE', w, d['half'][1])
    q2 = M(nt, 'ADD', M(nt, 'MULTIPLY', qx, qx), M(nt, 'MULTIPLY', qy, qy))
    g = M(nt, 'MULTIPLY_ADD', q2, d['bulge'], 1.0)
    lx = M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', u, d['crown'][0]), g)
    ly = M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', w, d['crown'][1]), g)
    nm = node(nt, 'ShaderNodeVectorMath', operation='NORMALIZE')
    lk(nt, vec3(nt, lx, ly, 1.0), nm.inputs[0])
    lk(nt, nm.outputs[0], bs.inputs['Coat Normal'])
    return m

def mat_card(d):
    m, nt = new_mat(d['name'])
    x, y, z, r, th = coords(nt)
    im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='CLIP')
    im.image = bpy.data.images.load(d['texture'], check_existing=True)
    u = M(nt, 'MULTIPLY_ADD', x, 1.0 / d['wh'][0], 0.5)
    v = M(nt, 'MULTIPLY_ADD', y, 1.0 / d['wh'][1], 0.5)
    lk(nt, vec3(nt, u, v, 0.0), im.inputs['Vector'])
    emission_out(nt, im.outputs['Color'], d['radiance'])
    return m

BUILDERS['smoked'] = mat_smoked
BUILDERS['card'] = mat_card
library_rig = rig
def rig(sc, r):
    library_rig(sc, r)
    ob = bpy.data.objects.get('ceiling')
    if ob:
        ob.location.x = r.get('card_dx', 0.0) * 0.01
";
/// Where the library's script stops defining and starts building.
const MARKER: &str = "\nsc = reset()\n";

/// The hero library's script with [`EXTENSION`] in it.
fn script() -> Result<String> {
    match bpy::HERO.split_once(MARKER) {
        Some((library, scene)) if !scene.contains(MARKER) => Ok(format!("{library}\n{EXTENSION}{MARKER}{scene}")),
        _ => Err(tool_err("blender", "the hero script's scene marker has changed")),
    }
}

/// Renders `scene` into `out` as [`Scene::render`] does, with this recipe's script: skipped when
/// the same scene is already there, retried once, and refused when a plate comes out blank.
/// Returns the plates, the rest key first.
pub(super) fn render(scene: &Scene, ctx: &Ctx, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let script = script()?;
    let mut params = scene.to_json(out);
    let rest = scene.rig.lights.first().map_or(0.0, |l| l.az);
    if let Some(rigs) = params.get_mut("rigs").and_then(|r| r.as_array_mut()) {
        for (json, rig) in rigs.iter_mut().zip(scene.rigs()) {
            let turn = rig.lights.first().map_or(0.0, |l| l.az) - rest;
            json["card_dx"] = (SLIDE * turn / SWING_DEG).into();
        }
    }
    let text = serde_json::to_string(&params).unwrap_or_default();
    let fp = fingerprint(&[script.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let plates: Vec<PathBuf> = (0..=scene.swing.len())
        .map(|i| out.join(format!("beauty_{i}.png")))
        .collect();
    if std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) && plates.iter().all(|p| p.is_file()) {
        println!("  = blender {} (fresh)", scene.name);
        return Ok(plates);
    }
    let name = format!("hero_{}", scene.name);
    if let Err(first) = crate::blender::run(&ctx.paths, &name, &script, &params) {
        eprintln!("  {name}: retrying once after: {first}");
        std::thread::sleep(Duration::from_secs(20));
        crate::blender::run(&ctx.paths, &name, &script, &params)?;
    }
    for p in &plates {
        let stats = plate_stats(&img::load(p)?);
        if let Some(why) = stats.fault() {
            return Err(tool_err("blender", format!("{}: {why} ({stats})", p.display())));
        }
    }
    std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    Ok(plates)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_librarys_script_takes_the_extension_before_it_builds_the_scene() {
        let s = script().expect("the marker is there once");
        let at = |what: &str| s.find(what).expect(what);
        assert!(at("BUILDERS = {") < at("BUILDERS['smoked']"));
        assert!(at("def rig(sc, r):") < at("library_rig = rig"));
        assert!(at("library_rig = rig") < at(MARKER));
        // Nothing of the library is lost.
        assert_eq!(s.len(), bpy::HERO.len() + EXTENSION.len() + 1);
        assert!(EXTENSION.contains(&format!("'{CARD_NAME}'")));
    }

    #[test]
    fn the_picture_is_saved_before_the_4x_model_too() {
        let mut job = Job::new(PROMPT, NEGATIVE, SEED);
        job.upscale = Some("4x.pth".into());
        job.prefix = "garage".into();
        let g = graph(&job);
        // The class of the node whose picture each file holds.
        let source = |prefix: &str| {
            let save = g.as_object().and_then(|nodes| {
                nodes
                    .values()
                    .find(|n| n["class_type"] == "SaveImage" && n["inputs"]["filename_prefix"] == prefix)
            });
            let id = save.and_then(|n| n["inputs"]["images"][0].as_str()).expect(prefix);
            g[id]["class_type"].clone()
        };
        assert_eq!(source("garage"), "ImageUpscaleWithModel");
        assert_eq!(source("garage_base"), "VAEDecodeTiled");
        // The two are told apart by their size.
        let png = img::encode_png(&layout(), false, true).expect("png");
        assert_eq!(png_size(&png), Some(DRAFT));
        assert_eq!(png_size(b"not a picture"), None);
        assert_eq!((PLATE.0 as u32, PLATE.1 as u32), (DRAFT.0 * 4, DRAFT.1 * 4));
    }

    #[test]
    fn the_drawing_hangs_four_rows_of_lights_over_a_dark_room() {
        let im = layout();
        assert_eq!((im.w, im.h), (1216, 832));
        let row = |y: usize| {
            let on: Vec<bool> = (0..im.w).map(|x| im.get(x, y, 2) > 0.6).collect();
            on.windows(2).filter(|w| !w[0] && w[1]).count()
        };
        // Down the picture: the inner pair alone, then all four rows, then none under the horizon.
        assert_eq!(row(40), 2);
        assert!((120..460).any(|y| row(y) == 4));
        assert!((500..832).all(|y| row(y) == 0));
        // The picture is symmetrical, as the light on both dials has to be.
        for y in (0..im.h).step_by(37) {
            for x in (0..im.w / 2).step_by(41) {
                assert!((im.get(x, y, 1) - im.get(im.w - 1 - x, y, 1)).abs() < 0.02, "{x} {y}");
            }
        }
    }

    #[test]
    fn the_grade_keeps_lamps_at_the_top_and_leaves_the_middle_dark() {
        // A white lamp column over murk.
        let plate = Img::from_fn(60, 100, 3, |x, _| {
            let v = if (20..40).contains(&x) { 0.9 } else { 0.15 };
            [v, v, v, 1.0]
        });
        let g = grade(&plate);
        let light = |x: usize, y: usize| img::srgb_decode(g.get(x, y, 2));
        assert!((light(30, 5) - 1.0).abs() < 0.01);
        assert!((light(30, 60) - FLOOR).abs() < 0.01);
        assert_eq!(light(5, 5), 0.0);
        let mut last = 2.0;
        for y in 0..100 {
            assert!(light(30, y) <= last + 1e-4);
            last = light(30, y);
        }
    }

    #[test]
    fn every_crown_stays_inside_the_picture() {
        // The rim of the widest glass still mirrors the card and not the void beside it.
        for (at, half, spread, bulge) in super::super::glasses() {
            for axis in 0..2 {
                let seen = half[axis] * (1.0 + (spread[axis] - 1.0) * (1.0 + bulge));
                let centre = [0.0, CARD_Y][axis];
                let reach = (at[axis] - centre).abs() + seen + SLIDE * (1 - axis) as f32;
                assert!(
                    reach < CARD[axis] * 0.5 * 1.06,
                    "axis {axis}: {reach} of {}",
                    CARD[axis] * 0.5
                );
            }
        }
    }
}
