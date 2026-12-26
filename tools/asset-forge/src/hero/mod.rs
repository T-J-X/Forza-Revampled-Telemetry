//! Hero asset library (asset pipeline v2): physical instrument hardware rendered in Blender at
//! full strength and registered 1:1 to the kit's local 4K px, plus ComfyUI texture and detail
//! passes. Cluster recipes call this instead of writing their own bpy.
//!
//! ```ignore
//! let mut s = Scene::new("porsche_hw", Frame::envelope(&frame::COCKPIT));
//! s.rig = Rig::hero(1300.0, -135.0);
//! s.add(Part::bezel("tach", [0.0, -14.0], 0.0, BezelSpec::ring(226.0, 18.0), [...]));
//! let out = s.render(&paths, &dir)?; // beauty_0..2.png, normal.png, height.png, depth.png …
//! ```
//!
//! - [`frame`]: camera matching (ortho, pixel-exact; or a lens), anchors and envelopes.
//! - [`rig`]: calibrated studio rigs in the kit's light convention, plus the G-swing azimuths.
//! - [`mat`]: the PBR cookbook as data (metals by measured F0, finishes, glass, leather …).
//! - [`geom`]: lathe profiles with fillets, outlines, needle blades, all in px.
//! - [`edge`]: the machined edge (lip, ledge, land, wall), cut into a plate or turned as a rim.
//! - [`film`]: the build of TJX's Tourbillon film as ready parts and metals.
//! - [`hand`]: hands and needles, lit from all round.
//! - [`lens`]: lenses, lamp caps and stones, unlit and as a light layer.
//! - [`lettering`]: words and scales cut into the metal or standing proud of it.
//! - [`part`]: bezels, faces, rings, crystals, domes, housings, needles, stitches.
//! - [`bpy`]: the Blender side, a Rust string constant.
//! - [`ship`]: a render's light keys to runtime files, finished and measured; [`gate`]: the
//!   limits Tools · Asset check reads, also as `asset-forge gate <png>...`.
//! - [`look`]: `asset-forge hero-scene`, trials of lights, finishes and edges with no build.
//! - [`sketch`]: `--sketch <folder>`, a scene's shape and light in half a minute without the card.
//! - [`sdxl`] and [`texture`]: ComfyUI graphs (txt2img, refiner, ControlNet, seamless, detail
//!   pass) and the per-material prompt cookbook.
//! - [`tile`]: joining a texture's wrap, and the test a tile passes before it is filed.
//! - [`carbon`]: forged carbon, computed.
pub mod bpy;
pub mod carbon;
pub mod demo;
pub mod edge;
pub mod film;
mod film_proof;
pub mod frame;
pub mod gate;
pub mod geom;
pub mod hand;
pub mod lens;
pub mod lettering;
pub mod look;
pub mod mat;
pub mod part;
pub mod rig;
pub mod scrim;
pub mod sdxl;
pub mod ship;
pub mod sketch;
pub mod smoke;
pub mod texture;
pub mod tile;

use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::paths::Paths;
use frame::Frame;
use mat::Mat;
use part::Part;
use rig::Rig;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Which passes to render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passes {
    /// Beauty at the rest key.
    pub beauty: bool,
    /// Beauty at every extra key azimuth too (the G swing).
    pub swing: bool,
    /// Normal, height and ControlNet depth.
    pub data: bool,
    /// Ambient occlusion.
    pub ao: bool,
    /// Roughness / metallic / height.
    pub rmh: bool,
    /// Emitters only (lume, LEDs), for an Add layer.
    pub emission: bool,
}

impl Passes {
    /// Every pass.
    pub const ALL: Passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: true,
        emission: true,
    };
    /// Just the rest-key beauty (previews, swatches).
    pub const BEAUTY: Passes = Passes {
        beauty: true,
        swing: false,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
}

/// A hero scene: parts, a frame, rigs and passes.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    /// Name (scratch script and log names).
    pub name: String,
    /// What the camera sees.
    pub frame: Frame,
    /// The rest rig.
    pub rig: Rig,
    /// Extra key azimuths for the swing passes (each re-aims the rest rig's lights).
    pub swing: Vec<f32>,
    /// The parts.
    pub parts: Vec<Part>,
    /// Cycles samples for beauty.
    pub samples: u32,
    /// Passes.
    pub passes: Passes,
    /// AO distance (px).
    pub ao_px: f32,
    /// Lights that stand still while the swing turns the rest, by name: a lamp of the car, a window.
    pub still: Vec<&'static str>,
    /// The driver's eye, when a parallel camera should still show each flat face its own piece of
    /// the room: `[x, y, distance]` in local px. `None` leaves every shading normal alone.
    pub eye: Option<[f32; 3]>,
}

/// Where a render's passes landed.
#[derive(Debug, Clone, PartialEq)]
pub struct Rendered {
    /// The output folder.
    pub dir: PathBuf,
    /// Beauty plates, rest key first, then one per swing azimuth.
    pub beauty: Vec<PathBuf>,
    /// Tangent-space normal map (RGBA16, OpenGL convention: +G = up the screen).
    pub normal: Option<PathBuf>,
    /// Height (16-bit grey + alpha).
    pub height: Option<PathBuf>,
    /// ControlNet depth (8-bit grey, near = white, black background).
    pub depth: Option<PathBuf>,
    /// Ambient occlusion (16-bit grey + alpha).
    pub ao: Option<PathBuf>,
    /// Roughness, metallic, height (RGBA16).
    pub rmh: Option<PathBuf>,
    /// Emitters only (RGBA16).
    pub emission: Option<PathBuf>,
}

impl Scene {
    /// An empty scene with the hero rig sized to the frame.
    #[must_use]
    pub fn new(name: &str, frame: Frame) -> Self {
        let [cx, cy] = frame.centre();
        Self {
            name: name.into(),
            frame,
            rig: Rig::hero(frame.w.max(frame.h), rig::SWING[0]).at(cx, cy, 0.0),
            swing: rig::SWING[1..].to_vec(),
            parts: Vec::new(),
            samples: 256,
            passes: Passes::ALL,
            ao_px: 30.0,
            still: Vec::new(),
            eye: None,
        }
    }

    /// Adds a part.
    pub fn add(&mut self, p: Part) -> &mut Self {
        self.parts.push(p);
        self
    }

    /// This scene as a light pass: the studio off, and only what the lit parts give and throw on the
    /// rest, for a layer to add. The exposure is 0, so a lamp of strength 1 is white. The unlit
    /// materials lose their tint, so a lamp in the red channel lights them as much as one in the blue
    /// (see [`img::split_groups`]).
    #[must_use]
    pub fn light_pass(mut self) -> Self {
        self.name.push_str("_light");
        self.passes = Passes {
            beauty: false,
            emission: true,
            ..Passes::BEAUTY
        };
        self.swing.clear();
        self.rig.exposure = 0.0;
        for m in self.parts.iter_mut().flat_map(|p| &mut p.mats) {
            m.neutral();
        }
        self
    }

    /// The shadows of this scene on what the kit draws at height `z` (the picture of a screen, a dial that
    /// is drawn live), one per light key: black, with the shadow as alpha. The kit lays it over the live
    /// picture, which then lies *in* its frame. Nothing else of the scene is in it.
    #[must_use]
    pub fn shadow_pass(mut self, z: f32) -> Self {
        self.name.push_str("_shadow");
        for p in &mut self.parts {
            p.seen = part::Seen::No;
        }
        let f = self.frame;
        let [cx, cy] = f.centre();
        let plane = geom::Outline::rrect(cx, cy, f.w * 1.5, f.h * 1.5, 0.0, 1);
        let white = mat::matte([0.8, 0.8, 0.8]).named("shadow_plane");
        // A hair over the glass that lies there, or the glass would shade it.
        self.parts
            .push(Part::extrude("shadow_plane", plane, z - 0.7, 1.0, 0.0, white).shadow_only());
        self.passes = Passes {
            swing: self.passes.swing,
            ..Passes::BEAUTY
        };
        self
    }

    /// The named parts alone, `stops` brighter, in the light and the shadows of this scene: numerals and
    /// marks that read white on a dark plate, with real sides. What lies in front of them cuts its hole,
    /// so the kit lays this layer over the plate. Leave the same parts in the plate: then no edge shows.
    /// Print is held to [`gate::Level::Print`].
    #[must_use]
    pub fn print_pass(mut self, names: &[&str], stops: f32) -> Self {
        self.name.push_str("_print");
        for p in self.parts.iter_mut().filter(|p| !names.contains(&p.name.as_str())) {
            p.seen = part::Seen::Hole;
        }
        self.rig.exposure += stops;
        self.passes = Passes {
            swing: self.passes.swing,
            ..Passes::BEAUTY
        };
        self
    }

    /// Every distinct material used by the parts (by name; first definition wins).
    #[must_use]
    pub fn materials(&self) -> Vec<Mat> {
        let mut out: Vec<Mat> = Vec::new();
        for p in &self.parts {
            for m in &p.mats {
                if !out.iter().any(|o| o.name() == m.name()) {
                    out.push(m.clone());
                }
            }
        }
        out
    }

    /// The rest rig plus one rig per swing azimuth (the key, sky and rims all turn with it, except
    /// lights marked [`rig::Light::fixed`] or named in [`Scene::still`]).
    #[must_use]
    pub fn rigs(&self) -> Vec<Rig> {
        let rest = self.rig.clone();
        let base = rest.lights.first().map_or(rig::SWING[0], |l| l.az);
        let mut v = vec![rest.clone()];
        for &az in &self.swing {
            let mut r = rest.clone();
            for l in r
                .lights
                .iter_mut()
                .filter(|l| !l.fixed && !self.still.contains(&l.name))
            {
                l.az += az - base;
            }
            r.hdri_rot += az - base;
            v.push(r);
        }
        v
    }

    /// Height range (px) for the data passes: the dial plane minus a margin up to the top part.
    #[must_use]
    pub fn height_range(&self) -> [f32; 2] {
        let top = self.parts.iter().map(Part::top).fold(1.0, f32::max);
        [-10.0, top]
    }

    /// The parameters Blender reads.
    #[must_use]
    pub fn to_json(&self, dir: &Path) -> Value {
        let [h0, h1] = self.height_range();
        let mut out = json!({
            "out": dir.to_string_lossy(),
            "frame": self.frame.to_json(),
            "rigs": self.rigs().iter().map(Rig::to_json).collect::<Vec<_>>(),
            "materials": self.materials().iter().map(Mat::to_json).collect::<Vec<_>>(),
            "parts": self.parts.iter().map(Part::to_json).collect::<Vec<_>>(),
            "samples": self.samples,
            "passes": {
                "beauty": self.passes.beauty, "swing": self.passes.swing, "data": self.passes.data,
                "ao": self.passes.ao, "rmh": self.passes.rmh, "emission": self.passes.emission,
            },
            "height_range": [h0 * frame::PX, h1 * frame::PX],
            "ao_distance": self.ao_px * frame::PX,
        });
        // Only when set, so the scenes without it keep their JSON.
        if let (Some([x, y, d]), Some(o)) = (self.eye, out.as_object_mut()) {
            let eye = json!({ "x": x * frame::PX, "y": -y * frame::PX, "distance": d * frame::PX });
            o.insert("eye".into(), eye);
        }
        out
    }

    /// Renders into `out` (skipped when the same scene was already rendered there), then
    /// converts the EXR data passes to PNG. GPU jobs run one at a time; a failed render is
    /// retried once (another chat may have been holding the 8 GB card). A run with `--sketch` draws the
    /// scene as [`sketch`] does instead, and stops.
    pub fn render(&self, paths: &Paths, out: &Path) -> Result<Rendered> {
        let mut params = self.to_json(out);
        sound(&self.name, &params)?;
        if let Some(picture) = &self.rig.env {
            // Without the picture Blender would light the plate with an even grey and not say so. A
            // new picture under the old name is a new scene, so its contents count for the stamp.
            let bytes = std::fs::read(picture).map_err(|e| io_err(picture, e))?;
            params["env_print"] = crate::ledger::fingerprint(&[&bytes]).into();
        }
        let text = serde_json::to_string(&params).unwrap_or_default();
        let fp = crate::ledger::fingerprint(&[
            bpy::script_for(&text).as_bytes(),
            crate::recipes::PRELUDE.as_bytes(),
            text.as_bytes(),
        ]);
        let fp_path = out.join(".fp");
        let n_beauty = match (self.passes.beauty, self.passes.swing) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 1 + self.swing.len(),
        };
        let beauty: Vec<PathBuf> = (0..n_beauty).map(|i| out.join(format!("beauty_{i}.png"))).collect();
        let light = self.passes.emission.then(|| out.join("emission.png"));
        let fresh = std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp)
            && beauty.iter().chain(&light).all(|p| p.is_file());
        if !fresh {
            if let Some(folder) = &paths.sketch {
                return Err(sketch::show(self, folder)?);
            }
            std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
            let name = format!("hero_{}", self.name);
            if let Err(first) = crate::blender::run(paths, &name, bpy::HERO, &params) {
                eprintln!("  {name}: retrying once after: {first}");
                std::thread::sleep(std::time::Duration::from_secs(20));
                crate::blender::run(paths, &name, bpy::HERO, &params)?;
            }
            convert_passes(out)?;
            // A plate with nothing in it (camera off the parts, film or alpha lost) is a failed
            // render, not a master: refuse it here, before a dash composites blank film.
            // The one picture that is black by nature is a shadow: there only the alpha counts.
            let shadow = self.parts.iter().any(|p| p.seen == part::Seen::Shadow);
            for b in &beauty {
                let st = plate_stats(&img::load(b)?);
                if let Some(why) = st.fault().filter(|_| !shadow || st.coverage < 1e-5) {
                    return Err(crate::error::tool_err(
                        "blender",
                        format!("{}: {why} ({st})", b.display()),
                    ));
                }
            }
            std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
        }
        let some = |n: &str| Some(out.join(n)).filter(|p| p.is_file());
        Ok(Rendered {
            dir: out.to_path_buf(),
            beauty,
            normal: some("normal.png"),
            height: some("height.png"),
            depth: some("depth.png"),
            ao: some("ao.png"),
            rmh: some("rmh.png"),
            emission: some("emission.png"),
        })
    }
}

/// What a beauty plate holds: the share of pixels with alpha, and how bright they are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateStats {
    /// Share of pixels with alpha above 2 % (0..1).
    pub coverage: f32,
    /// Mean linear luminance of the covered pixels (straight colour).
    pub mean_luma: f32,
    /// Brightest covered pixel's linear luminance.
    pub peak_luma: f32,
}

impl PlateStats {
    /// Why the plate is unusable, if it is: blank film (no alpha anywhere) or black hardware
    /// (covered, but no light reached it, so no highlight anywhere).
    #[must_use]
    pub fn fault(&self) -> Option<&'static str> {
        if self.coverage < 1e-5 {
            Some("blank film: no pixel has alpha")
        } else if self.peak_luma < 0.01 {
            Some("black plate: the parts are there but no light reached them")
        } else {
            None
        }
    }
}

impl std::fmt::Display for PlateStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "coverage {:.1} %, mean luma {:.3}, peak luma {:.3}",
            self.coverage * 100.0,
            self.mean_luma,
            self.peak_luma
        )
    }
}

/// Measures a straight-alpha, sRGB-encoded plate as [`img::load`] returns it.
#[must_use]
pub fn plate_stats(p: &Img) -> PlateStats {
    let (mut covered, mut sum, mut peak) = (0usize, 0.0f64, 0.0f32);
    for y in 0..p.h {
        for x in 0..p.w {
            let a = if p.c >= 4 { p.get(x, y, 3) } else { 1.0 };
            if a > 0.02 {
                let l = img::luma(p.get(x, y, 0), p.get(x, y, 1), p.get(x, y, 2));
                covered += 1;
                sum += f64::from(l);
                peak = peak.max(l);
            }
        }
    }
    let n = (p.w * p.h).max(1);
    PlateStats {
        coverage: covered as f32 / n as f32,
        mean_luma: if covered > 0 {
            (sum / covered as f64) as f32
        } else {
            0.0
        },
        peak_luma: peak,
    }
}

/// Un-premultiplies an EXR emission pass (Cycles writes associated alpha).
fn straight(img: &Img) -> Img {
    Img::from_fn(img.w, img.h, 4, |x, y| {
        let a = img.get(x, y, 3);
        let k = if a > 1e-4 { 1.0 / a } else { 0.0 };
        [img.get(x, y, 0) * k, img.get(x, y, 1) * k, img.get(x, y, 2) * k, a]
    })
}

/// Turns `data.exr`, `ao.exr` and `rmh.exr` into the PNGs the kit and ComfyUI use.
fn convert_passes(out: &Path) -> Result<()> {
    let data = out.join("data.exr");
    if data.is_file() {
        let d = straight(&img::load_exr(&data)?);
        let normal = Img::from_fn(d.w, d.h, 4, |x, y| {
            let (nx, ny) = (d.get(x, y, 0) * 2.0 - 1.0, d.get(x, y, 1) * 2.0 - 1.0);
            let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
            let a = d.get(x, y, 3);
            if a < 1e-4 {
                [0.5, 0.5, 1.0, 0.0]
            } else {
                [nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5, a]
            }
        });
        img::save_png(&normal, &out.join("normal.png"), true, false)?;
        let height = Img::from_fn(d.w, d.h, 2, |x, y| {
            [d.get(x, y, 2).clamp(0.0, 1.0), d.get(x, y, 3), 0.0, 0.0]
        });
        img::save_png(&height, &out.join("height.png"), true, false)?;
        let depth = Img::from_fn(d.w, d.h, 3, |x, y| {
            let v = (d.get(x, y, 2).clamp(0.0, 1.0) * 0.85 + 0.15) * d.get(x, y, 3).clamp(0.0, 1.0);
            [v, v, v, 1.0]
        });
        img::save_png(&depth, &out.join("depth.png"), false, false)?;
    }
    let ao = out.join("ao.exr");
    if ao.is_file() {
        let d = straight(&img::load_exr(&ao)?);
        let g = Img::from_fn(d.w, d.h, 2, |x, y| {
            [d.get(x, y, 0).clamp(0.0, 1.0), d.get(x, y, 3), 0.0, 0.0]
        });
        img::save_png(&g, &out.join("ao.png"), true, false)?;
    }
    let rmh = out.join("rmh.exr");
    if rmh.is_file() {
        let d = straight(&img::load_exr(&rmh)?);
        img::save_png(&d, &out.join("rmh.png"), true, false)?;
    }
    Ok(())
}

/// Refuses a scene with a number that is none, such as 0 / 0 or the root of a negative one. JSON has `null`
/// for it, and Blender would stop there: seconds after the start, but an hour or more into the card's line.
fn sound(scene: &str, params: &Value) -> Result<()> {
    fn broken(v: &Value) -> bool {
        match v {
            Value::Null => true,
            Value::Array(a) => a.iter().any(broken),
            Value::Object(o) => o.values().any(broken),
            _ => false,
        }
    }
    for (key, v) in params.as_object().into_iter().flatten() {
        let named = v.as_array().and_then(|a| a.iter().find(|e| broken(e)));
        let what = match named.and_then(|e| e.get("name")).and_then(Value::as_str) {
            Some(name) => format!("{key} \"{name}\""),
            None if broken(v) => key.clone(),
            None => continue,
        };
        let why = "has a number that is none (0 / 0, or the root or the power of a negative one)";
        return Err(tool_err("scene", format!("{scene}: {what} {why}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::geom::{BezelSpec, Profile};

    #[test]
    fn scene_json_dedupes_materials_and_turns_every_light_for_the_swing() {
        let mut s = Scene::new("t", Frame::square(0.0, 0.0, 600.0));
        let ti = mat::polished(mat::metal::TITANIUM);
        s.add(Part::bezel(
            "b",
            [0.0, 0.0],
            0.0,
            BezelSpec::ring(226.0, 18.0),
            [ti.clone(), ti.clone(), ti.clone(), ti],
        ));
        s.add(Part::face("f", [0.0, 0.0], 0.0, 226.0, mat::sunray([0.05, 0.05, 0.05])));
        let j = s.to_json(Path::new("out"));
        assert_eq!(j["materials"].as_array().map(Vec::len), Some(2));
        assert_eq!(j["rigs"].as_array().map(Vec::len), Some(3));
        let rigs = s.rigs();
        for (r, az) in rigs.iter().zip(rig::SWING) {
            assert!((r.lights[0].az - az).abs() < 1e-4);
        }
        // The rim stays opposite the key in every swing rig.
        for r in &rigs {
            assert!(((r.lights[3].az - r.lights[0].az) - 180.0).abs() < 1e-4);
        }
    }

    #[test]
    fn a_fixed_light_stays_put_in_the_swing_rigs() {
        let mut s = Scene::new("t", Frame::square(0.0, 0.0, 600.0));
        s.rig
            .lights
            .push(rig::Light::strip("window", 30.0, 80.0, 1200.0, 600.0, 20.0, 0.1).fixed());
        let rigs = s.rigs();
        assert_eq!(rigs.len(), 1 + s.swing.len());
        for r in &rigs {
            let w = r.lights.last().map(|l| l.az);
            assert_eq!(w, Some(30.0));
        }
        // The key still turns.
        assert!(rigs.windows(2).all(|p| p[0].lights[0].az != p[1].lights[0].az));
    }

    #[test]
    fn a_named_light_stands_still_while_the_key_swings() {
        let mut s = Scene::new("t", Frame::square(0.0, 0.0, 600.0));
        s.rig = s.rig.surround(600.0);
        s.still = vec!["cyc_n"];
        let rigs = s.rigs();
        let az = |r: &Rig, name: &str| r.lights.iter().find(|l| l.name == name).map(|l| l.az);
        assert!(rigs.iter().all(|r| az(r, "cyc_n") == Some(-90.0)));
        assert_eq!(az(&rigs[1], "cyc_e"), Some(rig::SWING[1] - rig::SWING[0]));
    }

    #[test]
    fn plate_stats_flag_blank_film_and_black_hardware_and_pass_a_lit_plate() {
        let blank = Img::new(8, 8, 4);
        assert_eq!(plate_stats(&blank).fault(), Some("blank film: no pixel has alpha"));
        let black = Img::from_fn(8, 8, 4, |_, _| [0.0, 0.0, 0.0, 1.0]);
        assert!(plate_stats(&black)
            .fault()
            .is_some_and(|f| f.starts_with("black plate")));
        let lit = Img::from_fn(8, 8, 4, |x, _| {
            let v = if x == 0 { 0.8 } else { 0.1 };
            [v, v, v, if x < 4 { 1.0 } else { 0.0 }]
        });
        let st = plate_stats(&lit);
        assert_eq!(st.fault(), None);
        assert!((st.coverage - 0.5).abs() < 1e-6);
        assert!(st.peak_luma > 0.5);
    }

    #[test]
    fn a_number_that_is_none_is_named_before_the_wait_for_the_card() {
        let mut s = Scene::new("odd", Frame::rect(0.0, 0.0, 10.0, 10.0));
        let disc = || Profile::new().sharp(0.0, 1.0, 0).sharp(2.0, 1.0, 0).sharp(2.0, 0.0, 0);
        s.add(Part::lathe(
            "sound",
            [5.0, 5.0],
            0.0,
            disc(),
            vec![mat::matte([0.1; 3])],
        ));
        assert!(sound(&s.name, &s.to_json(Path::new("out"))).is_ok());
        s.add(Part::lathe(
            "bent",
            [5.0, 5.0],
            (-1.0f32).sqrt(),
            disc(),
            vec![mat::matte([0.1; 3])],
        ));
        let why = sound(&s.name, &s.to_json(Path::new("out"))).unwrap_err().to_string();
        assert!(why.contains("odd: parts \"bent\" has a number that is none"), "{why}");
        assert!(sketch::draw(&s).unwrap_err().to_string().contains("bent"));
    }
}
