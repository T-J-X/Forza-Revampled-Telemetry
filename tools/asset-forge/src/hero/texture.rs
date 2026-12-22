//! ComfyUI texture work for hero parts: the per-material prompt cookbook, textures in three modes
//! and the detail pass over a Blender beauty (img2img at low denoise, ControlNet depth when the
//! model is installed).
//!
//! - [`make_texture`] and [`restyle_texture`]: a tile that repeats both ways.
//! - [`make_panorama`]: a 2:1 environment that repeats left to right.
//! - [`make_patch`]: a texture that is used once and never repeats.
//!
//! A repeating texture is made as txt2img → rolled by half → its old borders, now a cross through
//! the centre, repainted and given the picture's own grain and tone → the picture's pixels put
//! back everywhere else → the same for the two ends of the cross, where they do not meet across the
//! wrap → 4x upscale with the far side as padding → [`tile::vet`] and [`tile::drift`]. A texture
//! that fails a test stops the build.
//!
//! Every job is cached next to its output with a `.fp` fingerprint of the graph, so reruns are
//! free and a changed prompt or seed regenerates. Jobs run one at a time and VRAM is freed
//! afterwards so Blender can have the card back.
use super::sdxl::{self, Control, Job};
use super::tile::{self, Wrap};
use crate::comfy::Comfy;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::paths::Paths;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A cookbook entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    /// File stem.
    pub name: &'static str,
    /// Positive prompt.
    pub prompt: &'static str,
    /// Negative prompt (added to [`NEGATIVE`]).
    pub negative: &'static str,
    /// Seed.
    pub seed: u64,
}

/// What every texture prompt rejects.
pub const NEGATIVE: &str = "text, watermark, logo, signature, frame, border, vignette, perspective, \
    shadow gradient, lighting falloff, object, seam, blurry, jpeg artifacts, cartoon, illustration";

/// Default prompt for the detail pass over rendered instrument hardware.
pub const DETAIL_PROMPT: &str = "macro product photograph of a luxury sports car instrument cluster, \
    machined titanium bezels with fine knurling, brushed sunburst metal dial faces, black pebble-grain \
    leather hood with contrast stitching, sharp micro detail, studio lighting, pure black background";

/// What the detail pass rejects: anything that would redraw the geometry or add content.
pub const DETAIL_NEGATIVE: &str = "text, numbers, letters, logo, watermark, extra gauges, extra needles, \
    distorted circles, warped geometry, blurry, noise, jpeg artifacts, cartoon, illustration, glow, bloom";

/// The texture cookbook. Metals, guilloché and carbon are better procedural in Blender (exact,
/// resolution-free, anisotropic); SDXL earns its place on organic surfaces.
pub const COOKBOOK: &[Recipe] = &[
    Recipe {
        name: "leather_black_pebble",
        prompt: "macro photograph of black full-grain automotive nappa leather, fine pebble grain, \
                 subtle natural creases, soft even diffuse studio light, flat top-down, seamless \
                 tileable texture, 8k material scan",
        negative: "stitching, seams, holes, perforation, shiny plastic",
        seed: 61_207,
    },
    Recipe {
        name: "leather_cognac",
        prompt: "macro photograph of cognac brown aniline leather, natural grain, rich tan colour \
                 variation, flat top-down, seamless tileable texture, even diffuse light, material scan",
        negative: "stitching, seams, holes, shiny plastic",
        seed: 61_311,
    },
    Recipe {
        name: "alcantara_black",
        prompt: "macro photograph of black alcantara suede microfibre, soft nap, faint directional \
                 sheen, flat top-down, seamless tileable texture, even diffuse light, material scan",
        negative: "stitching, seams, holes, leather pores",
        seed: 61_419,
    },
    Recipe {
        name: "enamel_grand_feu",
        prompt: "macro photograph of deep blue grand feu enamel watch dial, glassy depth, tiny \
                 suspended bubbles, flat top-down, seamless tileable texture, even light",
        negative: "numerals, hands, indices",
        seed: 61_523,
    },
    Recipe {
        name: "carbon_forged",
        prompt: "macro photograph of forged carbon fibre composite, marbled chopped fibre flakes \
                 under clear resin, flat top-down, seamless tileable texture, even light",
        negative: "woven pattern, twill",
        seed: 61_631,
    },
];

/// Finds a cookbook entry.
#[must_use]
pub fn recipe(name: &str) -> Option<Recipe> {
    COOKBOOK.iter().copied().find(|r| r.name == name)
}

/// Environments for [`make_panorama`]. Their negative prompt is the whole one: [`NEGATIVE`] is for
/// flat surfaces and rejects the light an environment is made of.
pub const PLATES: &[Recipe] = &[Recipe {
    name: "vision_studio_plate",
    prompt: "wide photograph of a minimal white architectural studio cyclorama, soft diffuse skylight \
             from above, gentle warm-to-cool light gradient across seamless curved walls, calm, \
             high dynamic range environment, photoreal",
    negative: "text, watermark, logo, people, furniture, objects, windows, harsh shadows, clutter, frame, \
               border, seam, blurry, cartoon, illustration",
    seed: 61_961,
}];

/// Finds an environment.
#[must_use]
pub fn plate(name: &str) -> Option<Recipe> {
    PLATES.iter().copied().find(|r| r.name == name)
}

/// Optional models found on this ComfyUI (refiner, ControlNet depth / canny).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Models {
    /// SDXL refiner checkpoint, when installed.
    pub refiner: Option<String>,
    /// ControlNet depth model.
    pub depth: Option<String>,
    /// ControlNet canny model.
    pub canny: Option<String>,
}

impl Models {
    /// Probes ComfyUI's model folders. Missing models just switch features off.
    #[must_use]
    pub fn probe(c: &Comfy) -> Self {
        let ckpts = c.models("checkpoints");
        let cns = c.models("controlnet");
        let pick = |list: &[String], keys: &[&str]| {
            list.iter()
                .find(|n| {
                    let l = n.to_ascii_lowercase();
                    keys.iter().all(|k| l.contains(k))
                })
                .cloned()
        };
        Self {
            refiner: pick(&ckpts, &["refiner"]),
            depth: pick(&cns, &["depth"]).or_else(|| pick(&cns, &["union"])),
            canny: pick(&cns, &["canny"]).or_else(|| pick(&cns, &["union"])),
        }
    }
}

fn cached(out: &Path, job: &Job) -> (bool, String) {
    let graph = serde_json::to_string(&sdxl::build(job)).unwrap_or_default();
    let fp = crate::ledger::fingerprint(&[graph.as_bytes()]);
    let fp_path = out.with_extension("fp");
    let fresh = out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp);
    (fresh, fp)
}

fn stamp(out: &Path, fp: &str) -> Result<()> {
    let p = out.with_extension("fp");
    std::fs::write(&p, fp).map_err(|e| io_err(&p, e))
}

/// Whether [`file`] filed the texture at `out`: it writes the numbers to `<name>.vet`.
fn vetted(out: &Path, fp: &str) -> bool {
    std::fs::read_to_string(out.with_extension("vet")).is_ok_and(|s| s.lines().next() == Some(fp))
}

/// A cached texture is used as it is, one from the old seam pass too: it may have passed its
/// check, so making it again is its dash's choice. That pass (2026-11-27 to 2026-12-22) left
/// SDXL's noise in everything outside the cross, which the upscaler drew as shards, and covered
/// the borders with a copy of the cross.
fn reuse(out: PathBuf, fp: &str) -> PathBuf {
    if !vetted(&out, fp) {
        println!(
            "  ! {} is from the old seam pass: noise and shards outside its centre cross, borders copied \
             from it. Delete its .fp file to make it again",
            out.display()
        );
    }
    out
}

fn first_image(bytes: Vec<Vec<u8>>, what: &str) -> Result<Img> {
    let b = bytes
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", format!("{what}: no image")))?;
    let tmp = std::env::temp_dir().join(format!("forge_{what}.png"));
    std::fs::write(&tmp, &b).map_err(|e| io_err(&tmp, e))?;
    let img = img::load(&tmp)?;
    let _ = std::fs::remove_file(&tmp);
    Ok(img)
}

/// Rolls an image by half its size both ways (the seams move to the centre cross).
#[must_use]
pub fn half_offset(src: &Img) -> Img {
    tile::roll(src, Wrap::Tile)
}

/// The repaint mask for the seam pass: white in a soft band round the centre cross.
#[must_use]
pub fn seam_mask(w: usize, h: usize, band: f32) -> Img {
    tile::seam_mask(w, h, band, Wrap::Tile)
}

/// Half-width of the band repainted over the old borders, as a share of the size.
const SEAM_BAND: f32 = 0.08;
/// How hard that band is repainted.
const SEAM_DENOISE: f32 = 0.55;
/// Far side added round a repeating picture for the upscaler, in px: twice the overlap of its own
/// 512 px tiles.
const WRAP_PAD: usize = 64;
/// What [`crate::paths::UPSCALER`] multiplies a picture's size by.
const UPSCALE: usize = 4;

/// Runs a graph that makes one picture.
fn run(c: &Comfy, r: &Recipe, graph: &Value) -> Result<Img> {
    Ok(first_image(c.run_retry(graph, Duration::from_secs(900))?, r.name)?.to_channels(3))
}

/// `picture` through the 4x upscaler.
fn enlarge(c: &Comfy, r: &Recipe, picture: &Img) -> Result<Img> {
    let png = img::encode_png(picture, false, true)?;
    let up = c.upload_image(&format!("{}_1x.png", r.name), &png)?;
    run(
        c,
        r,
        &sdxl::upscale(&up, crate::paths::UPSCALER, &format!("hero_{}_4x", r.name)),
    )
}

/// Files the picture SDXL drew next to its texture, as `<name>_base.png`: Tools · Asset check
/// compares the two (check A12).
fn file_base(base: &Img, dir: &Path, name: &str) -> Result<()> {
    img::save_png(base, &dir.join(format!("{name}_base.png")), false, true)?;
    Ok(())
}

/// Runs `job`, joins its picture across the wrap, upscales it to `size`, and tests and files it.
fn make(c: &Comfy, r: &Recipe, job: &Job, size: (usize, usize), wrap: Wrap, out: &Path, fp: &str) -> Result<()> {
    // `picture` with what is under `mask` painted again.
    let repaint = |picture: &Img, mask: &Img, pass: &str| -> Result<Img> {
        let png = img::encode_png(picture, false, true)?;
        let up = c.upload_image(&format!("{}_{pass}.png", r.name), &png)?;
        let png = img::encode_png(mask, false, false)?;
        let mk = c.upload_image(&format!("{}_{pass}_mask.png", r.name), &png)?;
        let mut again = job.clone();
        again.control = None;
        again.init = Some((up, SEAM_DENOISE));
        again.mask = Some(mk);
        again.prefix = format!("hero_{}_{pass}", r.name);
        Ok(tile::join(picture, &run(c, r, &sdxl::build(&again))?, mask, wrap))
    };
    let base = run(c, r, &sdxl::build(job))?;
    let rolled = tile::roll(&base, wrap);
    let (w, h) = (rolled.w, rolled.h);
    let mut joined = repaint(&rolled, &tile::seam_mask(w, h, SEAM_BAND, wrap), "seam")?;
    if wrap == Wrap::Tile && !tile::ends_meet(&joined, SEAM_BAND) {
        let ends = repaint(&tile::turn(&joined, 1), &tile::ends_mask(w, h, SEAM_BAND), "ends")?;
        joined = tile::turn(&ends, -1);
    }
    let big = enlarge(c, r, &tile::pad(&joined, WRAP_PAD, wrap))?;
    c.free();
    let mut t = tile::unpad(&big, (joined.w, joined.h), WRAP_PAD, UPSCALE, wrap).ok_or_else(|| {
        tool_err(
            "comfyui",
            format!("{}: {}x{} is not a {UPSCALE}x upscale", r.name, big.w, big.h),
        )
    })?;
    drop(big);
    if (t.w, t.h) != size {
        t = t.resize(size.0, size.1, wrap == Wrap::Tile);
    }
    file(&t, &base, wrap, out, fp)
}

/// Tests a repeating texture and files it with the picture SDXL drew (`<name>_base.png`, not
/// rolled), its 2x2 sheet, its numbers and its stamp. One that fails stops the build: it is kept
/// as `<name>_refused.png` to look at, without a stamp.
fn file(t: &Img, base: &Img, wrap: Wrap, out: &Path, fp: &str) -> Result<()> {
    let mut report = tile::vet(t, wrap);
    report.drift = Some(tile::drift(base, t, SEAM_BAND, wrap));
    let faults = report.faults();
    let mut name = out.file_stem().and_then(|s| s.to_str()).unwrap_or("texture").to_owned();
    println!("  texture {name}: {report}");
    if !faults.is_empty() {
        name.push_str("_refused");
    }
    let at = |tail: &str| out.with_file_name(format!("{name}{tail}.png"));
    let sheet = at("_2x2");
    img::save_png(t, &at(""), false, true)?;
    file_base(base, out.parent().unwrap_or(Path::new("")), &name)?;
    img::save_png(&tile::sheet(t, wrap), &sheet, false, true)?;
    if !faults.is_empty() {
        return Err(tool_err(
            "tile",
            format!(
                "{}. Look at {}, then change the seed or the prompt",
                faults.join("; "),
                sheet.display()
            ),
        ));
    }
    let numbers = out.with_extension("vet");
    std::fs::write(&numbers, format!("{fp}\n{report}\n")).map_err(|e| io_err(&numbers, e))?;
    stamp(out, fp)
}

/// Generates the cookbook texture `r` as a seamless tile of `size` px (sRGB PNG in `dir`).
pub fn make_texture(paths: &Paths, r: &Recipe, size: usize, dir: &Path) -> Result<PathBuf> {
    let job = Job::new(r.prompt, &format!("{NEGATIVE}, {}", r.negative), r.seed);
    generate(paths, r, job, (size, size), Wrap::Tile, dir)
}

/// Generates the cookbook texture `r` as a patch of `size` px that is not made seamless: the SDXL
/// base image straight through the 4x upscaler, with no seam repaint, for a part that maps one
/// region of the patch clear of its edges and never repeats it. The seam pass of
/// [`make_texture`] repaints a cross through the tile's centre, and on a uniform grain that cross
/// shows as a tone step (FaradayMandala closing panel v15, finding 7).
pub fn make_patch(paths: &Paths, r: &Recipe, size: usize, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}.png", r.name));
    let mut job = Job::new(r.prompt, &format!("{NEGATIVE}, {}", r.negative), r.seed);
    job.prefix = format!("hero_{}", r.name);
    job.upscale = Some(crate::paths::UPSCALER.into());
    let (fresh, fp) = cached(&out, &job);
    if fresh {
        return Ok(out);
    }
    let c = Comfy::connect(paths)?;
    let models = Models::probe(&c);
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    // The upscale is a step of its own, so the picture before it can be filed too.
    job.upscale = None;
    let base = run(&c, r, &sdxl::build(&job))?;
    let mut t = enlarge(&c, r, &base)?;
    c.free();
    if t.w != size || t.h != size {
        t = t.resize(size, size, true);
    }
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    img::save_png(&t, &out, false, true)?;
    file_base(&base, dir, r.name)?;
    stamp(&out, &fp)?;
    println!("  texture {} (patch, not tiled)", r.name);
    Ok(out)
}

/// Generates the environment `r` as a 2:1 panorama of `width` px that repeats left to right (sRGB
/// PNG in `dir`), for the cyclorama of a Blender studio.
pub fn make_panorama(paths: &Paths, r: &Recipe, width: usize, dir: &Path) -> Result<PathBuf> {
    let mut job = Job::new(r.prompt, r.negative, r.seed);
    job.size = (1408, 704);
    generate(paths, r, job, (width, width / 2), Wrap::Panorama, dir)
}

/// [`make`] from text alone, cached by the graph.
fn generate(paths: &Paths, r: &Recipe, mut job: Job, size: (usize, usize), wrap: Wrap, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}.png", r.name));
    job.prefix = format!("hero_{}", r.name);
    let (fresh, fp) = cached(&out, &job);
    if fresh {
        return Ok(reuse(out, &fp));
    }
    let c = Comfy::connect(paths)?;
    job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
    make(&c, r, &job, size, wrap, &out, &fp)?;
    Ok(out)
}

/// Generates the cookbook texture `r` as a patch of `size` px that is not made seamless: the SDXL
/// base image straight through the 4x upscaler, with no seam repaint, for a part that maps one
/// region of the patch clear of its edges and never repeats it. The seam pass of
/// [`make_texture`] repaints a cross through the tile's centre, and on a uniform grain that cross
/// shows as a tone step (FaradayMandala closing panel v15, finding 7).
pub fn make_patch(paths: &Paths, r: &Recipe, size: usize, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}.png", r.name));
    let mut job = Job::new(r.prompt, &format!("{NEGATIVE}, {}", r.negative), r.seed);
    job.prefix = format!("hero_{}", r.name);
    job.upscale = Some(crate::paths::UPSCALER.into());
    let (fresh, fp) = cached(&out, &job);
    if fresh {
        return Ok(out);
    }
    let c = Comfy::connect(paths)?;
    let models = Models::probe(&c);
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    let up = first_image(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, r.name)?;
    c.free();
    let mut t = up.to_channels(3);
    if t.w != size || t.h != size {
        t = t.resize(size, size, true);
    }
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    img::save_png(&t, &out, false, true)?;
    stamp(&out, &fp)?;
    println!("  texture {} (patch, not tiled)", r.name);
    Ok(out)
}

/// Restyles a seamless, computed source tile with SDXL so it reads as a photographed material
/// while every feature stays where the source put it: img2img at `denoise` over the source
/// (downsized to SDXL's 1024²), guided by ControlNet canny on the same source when a canny model
/// is installed, then joined, upscaled to `size` and tested like [`make_texture`].
/// A computed layout keeps SDXL from inventing the structure (the failure of a free txt2img on
/// chopped carbon: coal chunks, liquid folds); SDXL adds the sheen, filaments and resin depth.
/// Cached by the graph and the source pixels (sRGB PNG in `dir`).
pub fn restyle_texture(paths: &Paths, src: &Img, r: &Recipe, denoise: f32, size: usize, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}.png", r.name));
    let small = src.to_channels(3).resize(1024, 1024, true);
    let src_png = img::encode_png(&small, false, true)?;
    let src_fp = crate::ledger::fingerprint(&[&src_png]);
    let src_name = format!("{}_src_{}.png", r.name, &src_fp[..src_fp.len().min(12)]);
    let c = Comfy::connect(paths)?;
    let models = Models::probe(&c);
    let mut job = Job::new(r.prompt, &format!("{NEGATIVE}, {}", r.negative), r.seed);
    job.prefix = format!("hero_{}", r.name);
    job.init = Some((src_name.clone(), denoise));
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    if let Some(model) = models.canny.clone() {
        job.control = Some(Control {
            model,
            image: src_name.clone(),
            canny: true,
            strength: 0.55,
            end: 0.8,
        });
    }
    let (fresh, fp) = cached(&out, &job);
    if fresh {
        return Ok(reuse(out, &fp));
    }
    let name = c.upload_image(&src_name, &src_png)?;
    job.init = Some((name.clone(), denoise));
    if let Some(ctl) = job.control.as_mut() {
        ctl.image = name;
    }
    println!(
        "  restyle {}: denoise {denoise}, refiner {}, controlnet canny {}",
        r.name,
        job.refiner.is_some(),
        job.control.is_some()
    );
    make(&c, r, &job, (size, size), Wrap::Tile, &out, &fp)?;
    Ok(out)
}

/// The detail pass: SDXL img2img over a Blender beauty (flattened on OLED black) at low
/// `denoise`, guided by the depth pass through ControlNet when a depth model is installed.
/// The beauty's alpha is kept, so the result drops into the same `ImagePaint` rect.
pub fn detail_pass(
    paths: &Paths,
    beauty: &Path,
    depth: Option<&Path>,
    prompt: &str,
    denoise: f32,
    seed: u64,
    out: &Path,
) -> Result<PathBuf> {
    let src = img::load(beauty)?;
    let flat = Img::from_fn(src.w, src.h, 3, |x, y| {
        let a = src.get(x, y, 3);
        [src.get(x, y, 0) * a, src.get(x, y, 1) * a, src.get(x, y, 2) * a, 1.0]
    });
    // SDXL wants about a megapixel; work at that size and scale back.
    let k = (1_048_576.0 / (src.w * src.h) as f32).sqrt().min(1.0);
    let (w, h) = (
        ((src.w as f32 * k) as u32 / 8 * 8).max(64),
        ((src.h as f32 * k) as u32 / 8 * 8).max(64),
    );
    let mut job = Job::new(prompt, DETAIL_NEGATIVE, seed);
    job.size = (w, h);
    job.steps = 30;
    let stem = out.file_stem().and_then(|s| s.to_str()).unwrap_or("detail").to_owned();
    // The cache key covers the source pixels, the depth pass and which models are installed.
    let src_bytes = std::fs::read(beauty).map_err(|e| io_err(beauty, e))?;
    let depth_bytes = match depth {
        Some(d) => Some(std::fs::read(d).map_err(|e| io_err(d, e))?),
        None => None,
    };
    let src_fp = crate::ledger::fingerprint(&[&src_bytes, depth_bytes.as_deref().unwrap_or_default()]);
    job.prefix = format!("hero_detail_{}", &src_fp[..src_fp.len().min(12)]);
    let src_name = format!("{stem}_src.png");
    let depth_name = format!("{stem}_depth.png");
    let c = Comfy::connect(paths)?;
    let models = Models::probe(&c);
    job.init = Some((src_name.clone(), denoise));
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    if let (Some(model), Some(_)) = (models.depth.clone(), &depth_bytes) {
        job.control = Some(Control {
            model,
            image: depth_name.clone(),
            canny: false,
            strength: 0.65,
            end: 0.85,
        });
    }
    let (fresh, fp) = cached(out, &job);
    if fresh {
        return Ok(out.to_path_buf());
    }
    let name = c.upload_image(&src_name, &img::encode_png(&flat, false, true)?)?;
    job.init = Some((name, denoise));
    if let (Some(ctl), Some(bytes)) = (job.control.as_mut(), &depth_bytes) {
        ctl.image = c.upload_image(&depth_name, bytes)?;
    }
    println!(
        "  detail pass {stem}: refiner {}, controlnet depth {}",
        job.refiner.is_some(),
        job.control.is_some()
    );
    let res = first_image(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, &stem)?;
    c.free();
    let res = res.resize(src.w, src.h, false);
    let done = Img::from_fn(src.w, src.h, 4, |x, y| {
        let a = src.get(x, y, 3);
        let un = |ch: usize| {
            if a > 1e-3 {
                (res.get(x, y, ch) / a).min(1.0)
            } else {
                0.0
            }
        };
        [un(0), un(1), un(2), a]
    });
    img::save_png(&done, out, true, true)?;
    stamp(out, &fp)?;
    Ok(out.to_path_buf())
}

/// A neutral copy of the seamless macro `src` in `dir`, by [`neutralise`], for a material that
/// takes only the grain of an SDXL macro, not how dark or how coarse SDXL drew it. It is named
/// `<src stem>_neutral_<fingerprint>.png`, the fingerprint of the source and of `version`,
/// `spread` and `window`, so a Blender scene that reads it re-renders when any of them changes,
/// and an existing file is reused.
pub fn neutral_file(src: &Path, dir: &Path, version: &[u8], spread: f32, window: usize) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[&bytes, version, &spread.to_le_bytes(), &window.to_le_bytes()]);
    let stem = src
        .file_stem()
        .map_or_else(|| "texture".into(), |s| s.to_string_lossy());
    let out = dir.join(format!("{stem}_neutral_{}.png", &fp[..12.min(fp.len())]));
    if out.is_file() {
        return Ok(out);
    }
    let flat = neutralise(&img::load(src)?, spread, window);
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
}

/// The luminance of `src` with its local mean moved to 0.5 and its local standard deviation to
/// `spread` (clamped at 2.5 deviations), both measured over a box of radius `window` texels that
/// wraps at the edges, as the tile does. The local measure evens out what is coarser than the
/// window: the smoother cross SDXL's seam repaint leaves, and large folds or clouds.
#[must_use]
pub fn neutralise(src: &Img, spread: f32, window: usize) -> Img {
    let (w, h) = (src.w, src.h);
    let lum: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let ch = |c: usize| src.get(x, y, c.min(src.c.max(1) - 1));
            img::luma(ch(0), ch(1), ch(2))
        })
        .collect();
    let mean = box_blur_wrap(&lum, w, h, window);
    let dev: Vec<f32> = lum.iter().zip(&mean).map(|(l, m)| (l - m) * (l - m)).collect();
    let var = box_blur_wrap(&dev, w, h, window);
    Img::from_fn(w, h, 3, |x, y| {
        let i = y * w + x;
        let sd = var[i].max(0.0).sqrt().max(1e-4);
        let z = ((lum[i] - mean[i]) / sd).clamp(-2.5, 2.5);
        let v = 0.5 + z * spread;
        [v, v, v, 1.0]
    })
}

/// A box blur of radius `r` texels over a `w`×`h` field that wraps at its edges (running sums,
/// one pass across and one down).
#[must_use]
pub fn box_blur_wrap(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let n = (2 * r + 1) as f64;
    let pass = |src: &[f32], lines: usize, len: usize, at: &dyn Fn(usize, usize) -> usize| -> Vec<f32> {
        let mut out = vec![0.0_f32; src.len()];
        if len == 0 {
            return out;
        }
        let wrap = |k: isize| k.rem_euclid(len as isize) as usize;
        for line in 0..lines {
            let mut acc: f64 = (-(r as isize)..=r as isize)
                .map(|k| f64::from(src[at(line, wrap(k))]))
                .sum();
            for i in 0..len {
                out[at(line, i)] = (acc / n) as f32;
                acc += f64::from(src[at(line, wrap(i as isize + r as isize + 1))]);
                acc -= f64::from(src[at(line, wrap(i as isize - r as isize))]);
            }
        }
        out
    };
    let across = pass(src, h, w, &|line, i| line * w + i);
    pass(&across, w, h, &|line, i| i * w + line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_neutral_texture_has_the_fixed_mean_and_spread() {
        // A wrapping box blur keeps a constant field constant.
        let flat = box_blur_wrap(&[0.25; 12], 4, 3, 1);
        assert!(flat.iter().all(|v| (v - 0.25).abs() < 1e-6));
        // A noisy, dark, colour-tinted source comes out grey, mean 0.5, deviation the spread.
        let mut seed = 12_345_u32;
        let src = Img::from_fn(128, 128, 3, |_, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let v = 0.1 + 0.05 * (seed >> 8) as f32 / (1 << 24) as f32;
            [v * 1.2, v, v * 0.8, 1.0]
        });
        let out = neutralise(&src, 0.08, 48);
        let vals: Vec<f32> = out.data.chunks(out.c).map(|p| p[0]).collect();
        assert!(out
            .data
            .chunks(out.c)
            .all(|p| (p[0] - p[1]).abs() < 1e-6 && (p[1] - p[2]).abs() < 1e-6));
        let mean = vals.iter().sum::<f32>() / vals.len() as f32;
        let sd = (vals.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / vals.len() as f32).sqrt();
        assert!((mean - 0.5).abs() < 0.01, "mean {mean}");
        assert!((sd - 0.08).abs() < 0.01, "spread {sd}");
    }

    #[test]
    fn half_offset_moves_the_corner_to_the_centre() {
        let src = Img::from_fn(4, 4, 1, |x, y| {
            [if x == 0 && y == 0 { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]
        });
        let r = half_offset(&src);
        assert_eq!(r.get(2, 2, 0), 1.0);
        assert_eq!(r.get(0, 0, 0), 0.0);
    }

    #[test]
    fn seam_mask_is_white_on_the_cross_and_black_in_the_quadrants() {
        let m = seam_mask(256, 256, 0.08);
        assert!(m.get(128, 30, 0) > 0.99);
        assert!(m.get(30, 128, 0) > 0.99);
        assert!(m.get(30, 30, 0) < 0.01);
    }

    #[test]
    fn cookbook_is_unique_and_findable() {
        for r in COOKBOOK {
            assert_eq!(recipe(r.name), Some(*r));
        }
        for r in PLATES {
            assert_eq!((plate(r.name), recipe(r.name)), (Some(*r), None));
        }
        for r in COOKBOOK.iter().chain(PLATES) {
            assert!(COOKBOOK.iter().chain(PLATES).filter(|o| o.seed == r.seed).count() == 1);
        }
    }

    /// An empty folder for one test.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("forge_texture_{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_tile_that_fails_stops_the_build_and_gets_no_stamp() {
        let dir = folder("refused");
        let out = dir.join("carbon.png");
        // A ramp: its left and right edges cannot meet.
        let ramp = Img::from_fn(64, 64, 3, |x, _| {
            let v = x as f32 / 63.0;
            [v, v, v, 1.0]
        });
        let said = file(&ramp, &ramp, Wrap::Tile, &out, "abc").unwrap_err().to_string();
        assert!(said.contains("left and right edges do not meet"), "{said}");
        assert!(dir.join("carbon_refused.png").is_file() && dir.join("carbon_refused_2x2.png").is_file());
        assert!(!out.exists() && !out.with_extension("fp").exists() && !vetted(&out, "abc"));
    }

    #[test]
    fn a_tile_that_is_not_the_picture_sdxl_drew_stops_the_build() {
        let dir = folder("drift");
        let out = dir.join("leather.png");
        let wave = |x: usize, turns: f32| (x as f32 * turns * std::f32::consts::TAU / 128.0).sin();
        let drawn = Img::from_fn(128, 128, 3, |x, y| [0.5 + 0.2 * wave(x, 2.0) * wave(y, 2.0); 4]);
        // Whole waves of noise: the edges still meet, and nothing else is wrong with it.
        let noisy = Img::from_fn(128, 128, 3, |x, y| {
            [drawn.get(x, y, 0) + 0.05 * wave(x, 6.0) * wave(y, 6.0); 4]
        });
        file(&drawn, &drawn, Wrap::Panorama, &out, "abc").unwrap();
        let said = file(&noisy, &drawn, Wrap::Panorama, &out, "abc")
            .unwrap_err()
            .to_string();
        assert!(said.contains("not the picture SDXL drew"), "{said}");
        assert!(dir.join("leather_refused.png").is_file() && dir.join("leather_refused_base.png").is_file());
    }

    #[test]
    fn a_sound_tile_is_filed_with_its_sheet_and_its_numbers() {
        let dir = folder("filed");
        let out = dir.join("leather.png");
        let job = Job::new("leather", "plastic", 1);
        let (fresh, fp) = cached(&out, &job);
        assert!(!fresh);
        let flat = Img::from_fn(64, 64, 3, |_, _| [0.3, 0.3, 0.3, 1.0]);
        let drawn = Img::from_fn(16, 16, 3, |_, _| [0.3, 0.3, 0.3, 1.0]);
        file(&flat, &drawn, Wrap::Tile, &out, &fp).unwrap();
        assert!(dir.join("leather_2x2.png").is_file());
        assert_eq!(img::load(&dir.join("leather_base.png")).unwrap().w, 16);
        assert!(cached(&out, &job).0 && vetted(&out, &fp));
    }

    #[test]
    fn a_tile_of_the_old_seam_pass_stays_cached_but_is_known() {
        let dir = folder("old");
        let out = dir.join("leather.png");
        let job = Job::new("leather", "plastic", 1);
        let fp = cached(&out, &job).1;
        std::fs::write(&out, b"a tile that passed its check").unwrap();
        stamp(&out, &fp).unwrap();
        assert!(cached(&out, &job).0, "nothing is made again unasked");
        assert!(!vetted(&out, &fp));
    }
}
