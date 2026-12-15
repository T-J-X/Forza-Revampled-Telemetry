//! `asset-forge hero-smoke`: one small hero-library render that proves the whole Blender path
//! (asset-forge → headless Blender 5.3 → Cycles on the GPU → plate on disk) in well under a
//! minute. It renders the hero demo's hardware plate (leather hood, sunray faces, titanium
//! bezels, sapphire jewels) with the procedural leather, at a quarter of the cockpit envelope,
//! rest key only, and fails unless Blender rendered on the GPU and the plate is lit hardware.
//! Run it through `gpu-lock run --lane local`; it writes only under the scratch folder.
use super::{demo, plate_stats, Passes};
use crate::error::{io_err, tool_err, Result};
use crate::img;
use crate::paths::Paths;
use std::time::Instant;

/// The scene name (and so the scratch log `blender/hero_<NAME>.log`).
const NAME: &str = "smoke_hw";

/// Renders the smoke plate and prints device, time and plate stats.
pub fn run(paths: &Paths, cpu_ok: bool) -> Result<()> {
    let out = paths.scratch.join("hero-smoke");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    // Always render: drop the cache stamp so a fresh plate proves the path today.
    let stamp = out.join(".fp");
    if stamp.is_file() {
        std::fs::remove_file(&stamp).map_err(|e| io_err(&stamp, e))?;
    }
    let mut s = demo::hardware(None, 0.25, 32);
    s.name = NAME.into();
    s.passes = Passes::BEAUTY;
    s.swing.clear();
    let t0 = Instant::now();
    let r = s.render(paths, &out)?;
    let secs = t0.elapsed().as_secs_f32();
    let log = paths.scratch.join("blender").join(format!("hero_{NAME}.log"));
    let text = std::fs::read_to_string(&log).map_err(|e| io_err(&log, e))?;
    let device = text
        .lines()
        .find_map(|l| l.strip_prefix("[forge] device "))
        .map_or("unknown", |l| l.split_whitespace().next().unwrap_or("unknown"))
        .to_owned();
    let plate = r
        .beauty
        .first()
        .ok_or_else(|| tool_err("hero-smoke", "no beauty plate"))?;
    let im = img::load(plate)?;
    let st = plate_stats(&im);
    println!("  blender: {}", paths.blender.display());
    println!("  device: {device} (Cycles; the denoiser follows it: OptiX on GPU)");
    println!("  plate: {} ({}x{}), {st}", plate.display(), im.w, im.h);
    println!("  time: {secs:.1} s for the render job, Blender start-up included");
    if device != "GPU" && !cpu_ok {
        return Err(tool_err(
            "hero-smoke",
            format!("Cycles fell back to {device}; log {}", log.display()),
        ));
    }
    if let Some(why) = st.fault() {
        return Err(tool_err("hero-smoke", why));
    }
    println!("hero-smoke: ok");
    Ok(())
}

/// The five proof renders (`asset-forge hero-proof <name> <out_dir>`): one cookbook material
/// each, on the part it is made for, 4096 × 4096, rest key, 256 samples, the hero rig.
pub const PROOFS: [&str; 5] = [
    "polished_bezel",
    "sunray_dial",
    "knurled_crown",
    "sapphire_crystal",
    "led_cap",
];

/// Local px across the proof frame; the output is 4096 px, so 4 output px per local px.
const PROOF_SPAN: f32 = 1024.0;

/// Builds proof scene `name` and a one-line description of its recipe.
fn proof_scene(name: &str) -> Option<(super::Scene, &'static str)> {
    use super::frame::Frame;
    use super::geom::{BezelSpec, Profile};
    use super::mat::{self, metal};
    use super::part::Part;
    let fr = Frame::square(0.0, 0.0, PROOF_SPAN).scaled(4096.0 / PROOF_SPAN);
    let c = [0.0, 0.0];
    let (s, recipe) = match name {
        "polished_bezel" => {
            let mut s = super::Scene::new(name, fr);
            // The top is crowned so its reflection of the strip rolls off either side.
            dark_studio(&mut s);
            s.add(Part::face("well", c, 0.0, 332.0, mat::piano_black()));
            let p = mat::polished(metal::STEEL).named("steel_polished");
            let crowned = Profile::new()
                .sharp(330.0, -48.0, 2)
                .round(330.0, 48.0, 0, 2.0)
                .round(352.0, 66.0, 1, 2.0)
                .round(372.0, 73.0, 1, 3.0)
                .round(394.0, 76.0, 1, 3.0)
                .round(416.0, 73.0, 1, 3.0)
                .round(436.0, 64.0, 3, 2.0)
                .round(450.0, 46.0, 2, 2.0)
                .sharp(450.0, -48.0, 2)
                .build();
            s.add(Part::lathe(
                "bezel",
                c,
                0.0,
                crowned,
                vec![p.clone(), p.clone(), p.clone(), p],
            ));
            (s, "mat::polished(metal::STEEL) on a lathe bezel r 330-450 with a crowned top (12 px rise) and 45 deg chamfers, over a piano-black well; hero rig with its overhead sky narrowed to a strip (dark studio)")
        }
        "sunray_dial" => {
            let mut s = super::Scene::new(name, fr);
            dark_studio(&mut s);
            let steel = mat::polished(metal::STEEL).named("steel_polished");
            s.add(Part::face("dial", c, 0.0, 452.0, mat::sunray([0.30, 0.31, 0.33])));
            s.add(Part::ring("rehaut", c, 0.0, 452.0, 482.0, 6.0, steel.clone()));
            // A real sunray dial has a hub over the centre, where the radial grain converges.
            s.add(Part::dome("hub", c, 0.0, 26.0, 14.0, 4.0, [steel.clone(), steel]));
            (
                s,
                "mat::sunray([0.30, 0.31, 0.33]) on Part::face r 452, a polished steel ring 452-482 px and a polished hub r 26 over the centre; hero rig with its overhead sky narrowed to a strip (dark studio)",
            )
        }
        "knurled_crown" => {
            let mut s = super::Scene::new(name, fr.persp(85.0, 38.0));
            // Dark studio and a domed cap: a flat mirror cap showed the key softbox as one flat
            // grey patch (Asset check A10, 2026-12-09); a dome shrinks it to a highlight.
            dark_studio(&mut s);
            let crown = Profile::new()
                .sharp(0.0, 166.0, 0)
                .round(70.0, 164.0, 0, 6.0)
                .round(140.0, 158.0, 0, 6.0)
                .round(200.0, 150.0, 0, 6.0)
                .round(230.0, 136.0, 1, 4.0)
                .round(360.0, 40.0, 1, 4.0)
                .round(372.0, 20.0, 2, 3.0)
                .sharp(372.0, -10.0, 2)
                .build();
            s.add(Part::lathe(
                "crown",
                c,
                0.0,
                crown,
                vec![
                    mat::polished(metal::TITANIUM).named("ti_polished"),
                    mat::knurled(metal::TITANIUM, 12.0, false),
                    mat::brushed(metal::GUNMETAL),
                ],
            ));
            s.add(Part::face("plinth", c, -10.0, 470.0, mat::piano_black()));
            (s, "mat::knurled(metal::TITANIUM, 12 px, diamond) on the conical flank of a lathe crown (r 372, h 150), domed polished titanium cap, 85 mm lens tilted 38 deg; hero rig with its overhead sky narrowed to a strip (dark studio)")
        }
        "sapphire_crystal" => {
            let mut s = super::Scene::new(name, fr);
            // A black dial with thin light rings (OLED black, under the static cap): the rings
            // show the dome's magnification and the edge refraction; the dark studio keeps
            // the crystal's reflection to one band.
            dark_studio(&mut s);
            s.add(Part::face(
                "card",
                c,
                0.0,
                440.0,
                mat::matte([0.012, 0.012, 0.013]).named("dial_black"),
            ));
            for (i, (r0, r1)) in [
                (60.0, 66.0),
                (130.0, 136.0),
                (200.0, 206.0),
                (270.0, 276.0),
                (340.0, 346.0),
                (372.0, 375.0),
            ]
            .into_iter()
            .enumerate()
            {
                s.add(Part::ring(
                    &format!("band{i}"),
                    c,
                    0.0,
                    r0,
                    r1,
                    0.6,
                    mat::ink([0.32, 0.32, 0.31]).named("print_grey"),
                ));
            }
            s.add(Part::crystal("crystal", c, 6.0, 400.0, 24.0, 34.0, mat::sapphire()));
            let p = mat::polished(metal::STEEL).named("steel_polished");
            s.add(Part::bezel(
                "bezel",
                c,
                0.0,
                BezelSpec::ring(400.0, 60.0),
                [p.clone(), p.clone(), p.clone(), p],
            ));
            (s, "mat::sapphire() (IOR 1.77, 120 nm AR film) as Part::crystal r 400, 24 px thick, 34 px dome, over a matte black dial printed with six thin grey rings so the magnification and edge refraction show, in a polished steel bezel; hero rig with its overhead sky narrowed to a strip (dark studio)")
        }
        "led_cap" => {
            let mut s = super::Scene::new(name, fr);
            s.add(Part::face("well", c, 0.0, 470.0, mat::piano_black()));
            s.add(Part::dome(
                "cap",
                c,
                0.0,
                300.0,
                130.0,
                34.0,
                [
                    mat::led_cap([0.9, 0.06, 0.02], 3.0),
                    mat::polished(metal::CHROME).named("chrome_polished"),
                ],
            ));
            s.add(Part::ring("housing", c, 0.0, 300.0, 380.0, 40.0, mat::machined_alu()));
            (s, "mat::led_cap([0.9, 0.06, 0.02], glow 3.0) (PMMA IOR 1.49) on Part::dome r 300, h 130, chrome collar, machined aluminium housing, piano-black well")
        }
        _ => return None,
    };
    Some((s, recipe))
}

/// Renders proof `name` into `<out_dir>/<name>/`, copies the plate to `<out_dir>/<name>.png`
/// and writes `<out_dir>/<name>.txt` with recipe, seed, device, time and plate stats.
pub fn proof(paths: &Paths, name: &str, out_dir: &std::path::Path) -> Result<()> {
    let (mut s, recipe) = proof_scene(name).ok_or_else(|| {
        tool_err(
            "hero-proof",
            format!("unknown proof {name}; one of {}", PROOFS.join(", ")),
        )
    })?;
    s.samples = 256;
    s.passes = Passes::BEAUTY;
    s.swing.clear();
    let dir = out_dir.join(name);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let stamp = dir.join(".fp");
    if stamp.is_file() {
        std::fs::remove_file(&stamp).map_err(|e| io_err(&stamp, e))?;
    }
    let t0 = Instant::now();
    let r = s.render(paths, &dir)?;
    let secs = t0.elapsed().as_secs_f32();
    let log = paths.scratch.join("blender").join(format!("hero_{name}.log"));
    let text = std::fs::read_to_string(&log).map_err(|e| io_err(&log, e))?;
    let device = text
        .lines()
        .find_map(|l| l.strip_prefix("[forge] device "))
        .map_or("unknown", |l| l.split_whitespace().next().unwrap_or("unknown"))
        .to_owned();
    let version = text
        .lines()
        .find(|l| l.starts_with("Blender "))
        .unwrap_or("Blender ?")
        .to_owned();
    let plate = r
        .beauty
        .first()
        .ok_or_else(|| tool_err("hero-proof", "no beauty plate"))?;
    let im = img::load(plate)?;
    let st = plate_stats(&im);
    if device != "GPU" {
        return Err(tool_err(
            "hero-proof",
            format!("Cycles ran on {device}; log {}", log.display()),
        ));
    }
    let png = out_dir.join(format!("{name}.png"));
    std::fs::copy(plate, &png).map_err(|e| io_err(&png, e))?;
    let (rx, ry) = s.frame.resolution();
    let info = format!(
        "name: {name}\nrecipe: tools/asset-forge/src/hero/smoke.rs proof_scene(\"{name}\"): {recipe}\nrig: Rig::hero, rest key -135 deg, no swing\nsize: {rx} x {ry}, 16-bit RGBA PNG, straight alpha, sRGB, Standard view\nsamples: {} (fixed, OptiX denoise)\nseed: 0 (Cycles seed from the forge prelude; hero scenes pass none)\nversion: {version}\ndevice: {device} (OptiX)\nrender time: {secs:.1} s (Blender start-up included)\nplate: {st}\n",
        s.samples
    );
    let txt = out_dir.join(format!("{name}.txt"));
    std::fs::write(&txt, &info).map_err(|e| io_err(&txt, e))?;
    print!("{info}");
    Ok(())
}

/// A dark studio for mirror and sunray faces: the hero rig's broad overhead sky becomes a
/// narrow strip at the same place. A flat polished face, a clear coat or a sunray dial mirrors
/// the broad sky as one even grey (Asset check A2/A10, 2026-12-09); a strip gives one bright
/// band that rolls off into black, which is how a studio shows a mirror.
fn dark_studio(s: &mut super::Scene) {
    for l in &mut s.rig.lights {
        if l.name == "sky" {
            l.size = [l.size[0], l.size[0] * 0.07];
            l.strip = true;
            l.power = 0.05;
        }
    }
}
