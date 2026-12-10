//! Studio environments for the glass families: what clear optical glass reflects
//! (`fh6_kit::OpticalGlass` `Environment::Map`, `docs/specs/optics.md` §7).
//!
//! The pipeline the Liquid Glass pilot built (`recipes/liquid_glass.rs`), with its prompt, sizes
//! and lights as parameters, so a sibling dash makes its own studio instead of copying the
//! pilot's private helpers:
//! 1. [`panorama`]: a seamless 2:1 ComfyUI panorama (SDXL near 1 MP, the left/right seam rolled
//!    to the middle and repainted, 4x-UltraSharp), the picture on the cyclorama;
//! 2. [`soften`]: the panorama blurred in linear light, so a rim that compresses the room into a
//!    few pixels shows soft reflections and not scratches;
//! 3. the Blender studio itself is the pilot's bpy, `recipes::liquid_glass::STUDIO`, which takes
//!    every light as a parameter ([`FACES`] in Blender's frame);
//! 4. [`environment`] and [`encode_env`]: the six cube faces resampled into the octahedral map
//!    that `shape.wgsl` `oct_uv` reads, with the cone round the viewer cleared so every face
//!    tilted under half that angle mirrors black (the numerals' clear zone).
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{tool_err, Result};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Cube faces in Blender's frame (x right, y up the screen, z at the viewer): name, forward, up.
/// The same order and frames as the pilot's studio.
pub const FACES: [(&str, [f32; 3], [f32; 3]); 6] = [
    ("px", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("nx", [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("py", [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]),
    ("ny", [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
    ("pz", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ("nz", [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
];

/// A panorama job: what SDXL is asked for, and where it lands.
#[derive(Debug, Clone)]
pub struct Panorama<'a> {
    /// Positive prompt (describe the room only: never instruments, dials or text).
    pub prompt: &'a str,
    /// Negative prompt.
    pub negative: &'a str,
    pub seed: u64,
    /// Final size, 2:1 (for example 4096 × 2048).
    pub size: (usize, usize),
    /// File stem in the scratch folder and the ComfyUI output prefix.
    pub name: &'a str,
}

/// Half-width of the seam repaint's mask, as a share of the plate's width (full repaint within
/// 0.6 of it, feathered to its edge), and the repaint's denoise. At 0.06 and 0.55 the floor
/// kept a straight break at u = 0.5 (VernierLoupe's closing panel): wider and stronger now.
pub const SEAM_MASK: f32 = 0.12;
pub const SEAM_DENOISE: f32 = 0.75;

/// Generates a seamless panorama: txt2img at 1408 × 704 (refiner when installed), roll by half
/// the width, repaint the seam column (`SEAM_MASK`, `SEAM_DENOISE`) with the 4x upscale, resize to the target
/// and cross-fade the outer columns with the half-shifted copy. Cached by the graph's
/// fingerprint: a rerun with the same prompt, seed and models uses no GPU.
pub fn panorama(ctx: &Ctx, scratch: &Path, p: &Panorama<'_>) -> Result<PathBuf> {
    let out = scratch.join(format!("{}.png", p.name));
    let mut job = Job::new(p.prompt, p.negative, p.seed);
    job.size = (1408, 704);
    job.steps = 32;
    job.prefix = format!("fh6_{}", p.name);
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[
        graph.as_bytes(),
        format!("x-seam v2 {:?} {SEAM_MASK} {SEAM_DENOISE}", p.size).as_bytes(),
    ]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui {} (fresh)", p.name);
        return Ok(out);
    }
    println!("  comfyui {} (SDXL, {}x{})", p.name, p.size.0, p.size.1);
    let c = Comfy::connect(&ctx.paths)?;
    let models = Models::probe(&c);
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    println!(
        "  refiner: {}",
        job.refiner.as_ref().map_or("not installed", |r| r.0.as_str())
    );
    let decode = |bytes: Vec<Vec<u8>>, what: &str| -> Result<Img> {
        let b = bytes
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", format!("{what}: no image")))?;
        let tmp = scratch.join(format!("{}_{what}.png", p.name));
        img::write_file(&tmp, &b)?;
        img::load(&tmp)
    };
    let base = decode(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, "base")?.to_channels(3);
    let (w, h) = (base.w, base.h);
    let rolled = Img::from_fn(w, h, 3, |x, y| {
        let sx = (x + w / 2) % w;
        [base.get(sx, y, 0), base.get(sx, y, 1), base.get(sx, y, 2), 1.0]
    });
    let mask = Img::from_fn(w, h, 3, |x, _| {
        let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() / (w as f32 * SEAM_MASK);
        let v = 1.0 - img::smoothstep(0.6, 1.0, dx);
        [v, v, v, 1.0]
    });
    let up = c.upload_image(
        &format!("fh6_{}_rolled.png", p.name),
        &img::encode_png(&rolled, false, true)?,
    )?;
    let mk = c.upload_image(
        &format!("fh6_{}_seam.png", p.name),
        &img::encode_png(&mask, false, false)?,
    )?;
    let mut seam = job.clone();
    seam.init = Some((up, SEAM_DENOISE));
    seam.mask = Some(mk);
    seam.upscale = Some(crate::paths::UPSCALER.into());
    seam.prefix = format!("fh6_{}_seam", p.name);
    let big = decode(c.run_retry(&sdxl::build(&seam), Duration::from_secs(900))?, "seam")?.to_channels(3);
    c.free();
    let plate = big.resize(p.size.0, p.size.1, false);
    let (pw, ph) = (plate.w, plate.h);
    let band = pw as f32 * 0.02;
    let guarded = Img::from_fn(pw, ph, 3, |x, y| {
        let d = (x as f32 + 0.5).min(pw as f32 - x as f32 - 0.5);
        let k = img::smoothstep(0.0, band, d);
        let sx = (x + pw / 2) % pw;
        let mut px = [0.0_f32, 0.0, 0.0, 1.0];
        for (ch, v) in px.iter_mut().enumerate().take(3) {
            *v = plate.get(x, y, ch) * k + plate.get(sx, y, ch) * (1.0 - k);
        }
        px
    });
    img::save_png(&guarded, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// The panorama blurred in linear light by a Gaussian of `sigma` plate pixels, cached by
/// fingerprint beside the plate as `<stem>_soft.png`.
pub fn soften(plate: &Path, scratch: &Path, sigma: f32) -> Result<PathBuf> {
    let stem = plate
        .file_stem()
        .map_or_else(|| "plate".into(), |s| s.to_string_lossy().into_owned());
    let out = scratch.join(format!("{stem}_soft.png"));
    let src = crate::ctx::read(plate)?;
    let fp = fingerprint(&[&src, format!("soften v1 {sigma}").as_bytes()]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        return Ok(out);
    }
    let mut linear = img::load(plate)?.to_channels(3);
    for v in &mut linear.data {
        *v = img::srgb_decode(*v);
    }
    let mut soft = crate::procedural::blur(&linear, sigma, false);
    for v in &mut soft.data {
        *v = img::srgb_encode(*v);
    }
    img::save_png(&soft, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Radiance from the cube faces (rendered with field of view `fov_deg`) along a kit-frame
/// direction (x right, y down, z at the viewer), bilinear.
pub fn sample_cube(faces: &[Img], fov_deg: f32, d: [f32; 3]) -> [f32; 3] {
    let b = [d[0], -d[1], d[2]];
    let mut best = 0;
    let mut best_dot = f32::MIN;
    for (i, (_, f, _)) in FACES.iter().enumerate() {
        let v = dot(b, *f);
        if v > best_dot {
            best_dot = v;
            best = i;
        }
    }
    let Some(face) = faces.get(best) else {
        return [0.0; 3];
    };
    let (_, f, up) = FACES[best];
    let right = cross(f, up);
    let k = (fov_deg.to_radians() * 0.5).tan();
    let s = dot(b, right) / best_dot / k;
    let t = dot(b, up) / best_dot / k;
    let px = (s * 0.5 + 0.5) * face.w as f32;
    let py = (0.5 - t * 0.5) * face.h as f32;
    [
        face.sample(px, py, 0, false),
        face.sample(px, py, 1, false),
        face.sample(px, py, 2, false),
    ]
}

/// The octahedral environment, `n` × `n`: the cube faces resampled (2 × 2 supersampled), the
/// cone within `clear_deg.0` of the viewer black (fading in by `clear_deg.1`), stored as linear
/// radiance / `range`, clamped to 0..1.
pub fn environment(faces: &[Img], fov_deg: f32, n: usize, range: f32, clear_deg: (f32, f32)) -> Img {
    let (clear0, clear1) = (clear_deg.0.to_radians().cos(), clear_deg.1.to_radians().cos());
    let range = range.max(1e-6);
    Img::from_fn(n, n, 3, |x, y| {
        let mut acc = [0.0_f32; 3];
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let d = crate::prebuild::liquid::oct_dir((x as f32 + dx) / n as f32, (y as f32 + dy) / n as f32);
            let keep = 1.0 - img::smoothstep(clear1, clear0, d[2]);
            let c = sample_cube(faces, fov_deg, d);
            for ch in 0..3 {
                acc[ch] += c[ch].max(0.0) * keep * 0.25;
            }
        }
        [
            (acc[0] / range).clamp(0.0, 1.0),
            (acc[1] / range).clamp(0.0, 1.0),
            (acc[2] / range).clamp(0.0, 1.0),
            1.0,
        ]
    })
}

/// The runtime map: [`environment`]'s linear values sRGB-encoded for 8 bits.
pub fn encode_env(env: &Img) -> Img {
    let mut out = env.clone();
    for v in &mut out.data {
        *v = img::srgb_encode(*v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_direction_finds_its_cube_face() {
        // A face filled with its own index returns that index along its forward axis.
        let faces: Vec<Img> = (0..6)
            .map(|i| Img::from_fn(8, 8, 3, |_, _| [i as f32, i as f32, i as f32, 1.0]))
            .collect();
        for (i, (_, f, _)) in FACES.iter().enumerate() {
            // Blender frame to kit frame (y flips).
            let d = [f[0], -f[1], f[2]];
            assert!((sample_cube(&faces, 94.0, d)[0] - i as f32).abs() < 1e-4, "face {i}");
        }
    }

    #[test]
    fn the_viewer_cone_is_black() {
        let faces: Vec<Img> = (0..6)
            .map(|_| Img::from_fn(8, 8, 3, |_, _| [4.0, 4.0, 4.0, 1.0]))
            .collect();
        let env = environment(&faces, 94.0, 64, 16.0, (44.0, 45.0));
        // The centre of the octahedral map looks straight at the viewer.
        assert!(env.get(32, 32, 0) < 1e-6);
        // A corner looks straight away from the viewer: 4 / 16 of white.
        assert!((env.get(0, 0, 0) - 0.25).abs() < 1e-3);
    }
}
