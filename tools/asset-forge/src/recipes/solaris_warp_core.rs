//! SolarisWarpCore bespoke assets (`assets/clusters/solaris_warp_core/`), set `solaris_warp_core`:
//! the brushed-titanium coil hardware of the twin plasma columns, rendered in Blender.
//!
//! The board (round 4) draws each column as 110 px wide hoops seen slightly from above, with the
//! plasma between the back and the front half of each hoop. So the hoop is two sprites (back,
//! front) the dash composites round its plasma, and the end winding is one sprite of three turns.
//!
//! v2 (2026-12-16, for the asset gate): each sprite at the rest key and both lateral-G swing keys
//! (A7); a soft studio so the bar's body reads as grey titanium rather than black with white
//! streaks, rendered dim enough that no master clips; then graded in linear light under a soft
//! knee to a ceiling under 0.35 and dithered before the 8-bit runtime copy (A10, A11). The back
//! half runs a little past both ends of its half turn and every cut end is capped, so no hollow
//! tube end shows beside the plasma. The graded masters go to `masters\graded\`.
//!
//! `cargo run --release -p asset-forge -- --lane local --masters solaris_warp_core build --set solaris_warp_core`
//!
//! v3 is on its way (2026-12-22): the column as one scene under the film's light ([`column`]). Its look
//! test is the job `--only column_look` and writes nothing into `assets/`.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::f32::consts::{PI, TAU};
use std::fmt::Write as _;
use std::path::PathBuf;

mod column;
mod viewport;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/solaris_warp_core";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "solaris_warp_core";
/// Image px per 4K px of every render; the runtime files are box-filtered back to 1:1.
const MASTER_SCALE: f32 = 4.0;
/// Radius of the hoop's centre line (4K px): 110 px overall with the tube.
const RING_R: f32 = 49.0;
/// Radius of the titanium bar the hoop is turned from (4K px).
const TUBE_R: f32 = 5.5;
/// Tilt toward the camera (degrees): shows the hoop as the board's flat ellipse.
const TILT_DEG: f32 = 6.0;
/// Light power of the whole rig: low enough that no master clips (v1 rendered at 0.40 and 4-5 %
/// of every sprite's pixels clipped to white). The grade below sets the final level.
const POWER: f32 = 0.16;
/// The studio: the hero rig with its key softened and its sky raised, so the brushed bar mirrors
/// a broad soft source along its crown (a grey body) instead of one hot key (black with streaks).
/// Factors on the hero rig's key, sky, sky2, rim and kick lights, and on its HDRI.
const STUDIO: [(&str, f32); 5] = [("key", 0.35), ("sky", 2.6), ("sky2", 2.0), ("rim", 0.6), ("kick", 0.6)];
/// HDRI factor of the studio.
const STUDIO_HDRI: f32 = 2.0;
/// Linear gain of the grade (after the dim render).
const GAIN: f32 = 1.0;
/// Linear luminance where the soft knee starts.
const KNEE: f32 = 0.12;
/// Linear luminance the knee rolls off towards and never reaches (under the gate's 0.35).
const CEIL: f32 = 0.32;
/// The plasma striation plate (KPR9: raw material words only). SDXL restyles a computed axial
/// layout ([`striation_source`]): a free txt2img drew tangled fibres in every direction (v1,
/// rejected in the thread's own pre-check, 2026-12-16).
const STRIATION: Recipe = Recipe {
    name: "solaris_plasma_striation",
    prompt: "long exposure photograph of a glowing ionised gas column, soft vertical streaks of light, \
             smooth luminous gas with faint parallel striations running top to bottom, uneven density, \
             gentle glow, monochrome, pure black background, macro, seamless tileable texture",
    negative: "gauge, dial, instrument, glass tube, electrodes, lightning bolt, sparks, branches, hair, \
               fur, cobweb, spider web, fibres, threads, tangled, feathers, spiral, horizontal lines, \
               diagonal lines, grid, colour, rainbow, stars, bokeh, person",
    seed: 46_024,
};
/// Denoise of the restyle over the computed layout: enough for SDXL's glow and grain, little
/// enough that the streaks stay axial.
const STRIATION_DENOISE: f32 = 0.45;
/// Streaks in the computed layout.
const STRIATION_STREAKS: usize = 90;
/// One standard deviation of the neutral striation luma about mid grey.
const STRIATION_SPREAD: f32 = 0.16;
/// Wrapping window (texels of the 4096 px master) that evens the striations' mean and contrast.
const STRIATION_WINDOW: usize = 256;
/// Runtime size of the striation tile.
const STRIATION_RUNTIME: usize = 1024;
/// Radians the back half runs past each end of its half turn, under the front half.
const BACK_OVERLAP: f32 = 0.10;
/// Pitch between the three turns of an end winding (4K px).
const TURN_PITCH: f32 = 10.0;
/// Segments round the ring and round the bar.
const SEG_U: usize = 192;
const SEG_V: usize = 32;

/// A torus arc from `from` to `to` (radians round the ring; 0..π is the half nearest the camera),
/// its ring lying flat and tilted [`TILT_DEG`] toward the camera, centred `dy` px down screen.
fn ring_arc(from: f32, to: f32, dy: f32) -> Mesh {
    let (sin_t, cos_t) = TILT_DEG.to_radians().sin_cos();
    let nu = (((to - from) / TAU) * SEG_U as f32).round().max(2.0) as usize;
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..=nu {
        let u = from + (to - from) * i as f32 / nu as f32;
        for j in 0..SEG_V {
            let v = TAU * j as f32 / SEG_V as f32;
            let radial = RING_R + TUBE_R * v.cos();
            let (x, y, z) = (radial * u.cos(), TUBE_R * v.sin(), radial * u.sin());
            m.verts
                .push([x, y * cos_t + z * sin_t + dy, z * cos_t - y * sin_t + RING_R + TUBE_R]);
        }
    }
    for i in 0..nu {
        for j in 0..SEG_V {
            let a = (i * SEG_V + j) as u32;
            let b = (i * SEG_V + (j + 1) % SEG_V) as u32;
            let c = ((i + 1) * SEG_V + (j + 1) % SEG_V) as u32;
            let d = ((i + 1) * SEG_V + j) as u32;
            m.faces.push(vec![a, b, c, d]);
            m.mats.push(0);
        }
    }
    // A part turn gets a flat cap on each cut end (the bar's sawn face), wound opposite at the
    // two ends so both face outwards.
    if (to - from).abs() < TAU - 1e-4 {
        let first: Vec<u32> = (0..SEG_V as u32).rev().collect();
        let last: Vec<u32> = (0..SEG_V).map(|j| (nu * SEG_V + j) as u32).collect();
        m.faces.push(first);
        m.mats.push(0);
        m.faces.push(last);
        m.mats.push(0);
    }
    m
}

/// The studio rig on a scene: the hero rig with [`STUDIO`]'s factors, then [`POWER`].
fn studio(s: &mut Scene) {
    let mut rig = s.rig.clone();
    for light in &mut rig.lights {
        if let Some(&(_, k)) = STUDIO.iter().find(|(name, _)| *name == light.name) {
            light.power *= k;
        }
    }
    rig.hdri *= STUDIO_HDRI;
    s.rig = rig.power(POWER);
}

/// The grade, on straight-alpha sRGB: linear gain, then luminance above [`KNEE`] rolls off
/// exponentially towards [`CEIL`] (hue kept), so no static pixel reaches the gate's 0.35 and the
/// speculars keep their gradient (a ridge, not a plateau).
fn grade(img: &mut Img) {
    let c = img.c;
    if c < 3 {
        return;
    }
    let span = CEIL - KNEE;
    for px in img.data.chunks_exact_mut(c) {
        let lin = [
            img::srgb_decode(px[0]) * GAIN,
            img::srgb_decode(px[1]) * GAIN,
            img::srgb_decode(px[2]) * GAIN,
        ];
        let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        let k = if y > KNEE {
            (KNEE + span * (1.0 - (-(y - KNEE) / span).exp())) / y
        } else {
            1.0
        };
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * k);
        }
    }
}

/// A repeatable value in [0, 1) for pixel `(x, y)`, channel `ch` (integer hash).
fn hash_unit(x: u32, y: u32, ch: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ ch.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// ±½ LSB of 8-bit noise on the colour of every covered pixel, so the 8-bit runtime copy shows
/// no contour rings in the bar's smooth gradients.
fn dither_8bit(img: &mut Img) {
    let c = img.c;
    let w = img.w.max(1);
    for (i, px) in img.data.chunks_exact_mut(c).enumerate() {
        if c == 4 && px[3] <= 0.0 {
            continue;
        }
        let (x, y) = ((i % w) as u32, (i / w) as u32);
        for (ch, v) in px.iter_mut().take(c.min(3)).enumerate() {
            *v = (*v + (hash_unit(x, y, ch as u32) - 0.5) / 255.0).clamp(0.0, 1.0);
        }
    }
}

/// A sprite scene of `h` px height holding the given arcs, centred on the column's axis.
fn sprite(name: &str, h: f32, arcs: &[(f32, f32, f32)]) -> Scene {
    let frame = Frame::rect(-64.0, -h * 0.5, 128.0, h).scaled(MASTER_SCALE);
    let mut s = Scene::new(name, frame);
    studio(&mut s);
    s.samples = 192;
    s.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    for (i, &(from, to, dy)) in arcs.iter().enumerate() {
        s.add(Part::mesh(
            &format!("{name}_{i}"),
            [0.0, 0.0],
            0.0,
            ring_arc(from, to, dy),
            vec![mat::brushed(mat::metal::TITANIUM).named("brushed_titanium")],
        ));
    }
    s
}

/// The three sprites: stem, scene and what each is.
fn jobs() -> [(&'static str, Scene, &'static str); 3] {
    [
        (
            "hoop_back",
            sprite(
                "solaris_hoop_back",
                32.0,
                &[(PI - BACK_OVERLAP, TAU + BACK_OVERLAP, 0.0)],
            ),
            "far half of a coil hoop, drawn behind the plasma",
        ),
        (
            "hoop_front",
            sprite("solaris_hoop_front", 32.0, &[(0.0, PI, 0.0)]),
            "near half of a coil hoop, drawn over the plasma",
        ),
        (
            "end_winding",
            sprite(
                "solaris_end_winding",
                52.0,
                &[(0.0, TAU, -TURN_PITCH), (0.0, TAU, 0.0), (0.0, TAU, TURN_PITCH)],
            ),
            "end cap of a column: three tight turns of the same bar",
        ),
    ]
}

/// Renders the coil sprites, writes the runtime files, their previews and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    if let Some(only) = ctx.only.as_deref() {
        if only == column::LOOK {
            column::look(ctx)?;
            return viewport::look(ctx, &["machine", "machine_light"]);
        }
        if let Some(scene) = viewport::SCENES.into_iter().find(|s| *s == only) {
            return viewport::look(ctx, &[scene]);
        }
    }
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("solaris_warp_core")?;
    let graded_dir = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("graded"));
    if let Some(d) = &graded_dir {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let mut masters: Vec<(PathBuf, String)> = Vec::new();
    let mut md = String::from(
        "# SolarisWarpCore assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane local --masters solaris_warp_core build --set solaris_warp_core` (recipe `tools/asset-forge/src/recipes/solaris_warp_core.rs`).\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );
    for (stem, scene, what) in &jobs() {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let mut master = img::load(beauty)?;
            grade(&mut master);
            if let Some(d) = &graded_dir {
                img::save_png(&master, &d.join(&name), true, true)?;
            }
            let mut small = img::box_down(&master, k as usize);
            dither_8bit(&mut small);
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let _ = writeln!(
                md,
                "| `{name}` | {}x{} | {bytes} | blender:hero (solaris_warp_core::{stem}, Cycles {} samples, key {} of 3: azimuth {}°; grade knee {KNEE} ceiling {CEIL}, seed-free) | MIT (asset-forge) | {what} |",
                w / k,
                h / k,
                scene.samples,
                i,
                crate::hero::rig::SWING.get(i).copied().unwrap_or(0.0),
            );
            masters.push((beauty.clone(), (*what).to_string()));
        }
    }
    striation(ctx, &scratch, &out_dir, &mut md)?;
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;
    let _ = writeln!(md, "\n{previews} preview(s) written beside the masters.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", masters.len());
    Ok(())
}

/// A repeatable stream of values in [0, 1) (splitmix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// The computed layout SDXL restyles: [`STRIATION_STREAKS`] soft streaks along y, each a gaussian
/// ridge across x whose centre wanders a few px and whose strength rises and falls along y, over a
/// wide haze of the same streaks. Every term is periodic in 1024 px both ways, so it tiles.
fn striation_source() -> Img {
    const N: usize = 1024;
    let n = N as f32;
    let mut rng = Rng(STRIATION.seed);
    let mut acc = vec![0.0_f32; N * N];
    for _ in 0..STRIATION_STREAKS {
        let x0 = rng.range(0.0, n);
        let sigma = rng.range(0.8_f32.ln(), 7.0_f32.ln()).exp();
        let amp = rng.next().powi(2).max(0.01);
        let (k1, k2) = ((1.0 + rng.range(0.0, 3.0).floor()), (2.0 + rng.range(0.0, 4.0).floor()));
        let (a1, a2) = (rng.range(1.0, 6.0), rng.range(0.3, 2.0));
        let (p1, p2) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
        let m = 1.0 + rng.range(0.0, 4.0).floor();
        let (ps, pw) = (rng.range(0.0, TAU), rng.range(1.0, 4.0));
        let reach = (sigma * 4.0).ceil() as i64;
        for y in 0..N {
            let fy = y as f32 / n;
            let xc = x0 + a1 * (TAU * k1 * fy + p1).sin() + a2 * (TAU * k2 * fy + p2).sin();
            let strength = amp * (0.25 + 0.75 * (0.5 + 0.5 * (TAU * m * fy + ps).sin()).powf(pw));
            let c = xc.round() as i64;
            for dx in -reach..=reach {
                let xi = (c + dx).rem_euclid(N as i64) as usize;
                let d = (c + dx) as f32 - xc;
                acc[y * N + xi] += strength * (-0.5 * (d / sigma).powi(2)).exp();
            }
        }
    }
    let streaks = Img {
        w: N,
        h: N,
        c: 1,
        data: acc,
    };
    let haze = crate::procedural::blur(&streaks, 20.0, true);
    Img::from_fn(N, N, 3, |x, y| {
        let v = 1.0 - (-(streaks.get(x, y, 0) * 0.8 + haze.get(x, y, 0) * 1.2)).exp();
        let e = img::srgb_encode(v.clamp(0.0, 1.0));
        [e, e, e, 1.0]
    })
}

/// Generates the plasma striation tile (ComfyUI, cached by its graph), its neutral luma master
/// and the runtime copy, and adds the ledger row.
fn striation(ctx: &Ctx, scratch: &std::path::Path, out_dir: &std::path::Path, md: &mut String) -> Result<()> {
    let tile = texture::restyle_texture(
        &ctx.paths,
        &striation_source(),
        &STRIATION,
        STRIATION_DENOISE,
        4096,
        &scratch.join("comfyui"),
    )?;
    let neutral = img::neutral_luma(&img::load(&tile)?, STRIATION_WINDOW, STRIATION_SPREAD).to_channels(1);
    if let Ok(d) = crate::lane::masters_dir(MASTERS_SUB) {
        let d = d.join("comfyui");
        std::fs::create_dir_all(&d).map_err(|e| io_err(&d, e))?;
        let raw = d.join(format!("{}.png", STRIATION.name));
        std::fs::copy(&tile, &raw).map_err(|e| io_err(&raw, e))?;
        img::save_png(&neutral, &d.join("plasma_striation_luma_4096.png"), true, false)?;
    }
    let mut small = neutral.resize(STRIATION_RUNTIME, STRIATION_RUNTIME, true);
    dither_8bit(&mut small);
    let name = "plasma_striation_luma.png";
    let bytes = img::save_png(&small, &out_dir.join(name), false, false)?;
    let _ = writeln!(
        md,
        "| `{name}` | {STRIATION_RUNTIME}x{STRIATION_RUNTIME} | {bytes} | comfyui:sdxl restyle at denoise {STRIATION_DENOISE} of a computed axial layout ({STRIATION_STREAKS} streaks; seed {}), seam pass, 4x-UltraSharp, neutral luma window {STRIATION_WINDOW} spread {STRIATION_SPREAD}; master 4096 px) | CreativeML Open RAIL++-M output (SDXL); upscaler 4x-UltraSharp, non-commercial (kept, TJX 2026-12-09); MIT (asset-forge) | the plasma filament's striation dressing, scrolled by distance |",
        STRIATION.seed,
    );
    println!("  wrote {DIR}/{name}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_half_is_nearer_the_camera_than_the_back_half() {
        let mean_z = |m: &Mesh| m.verts.iter().map(|v| v[2]).sum::<f32>() / m.verts.len() as f32;
        assert!(mean_z(&ring_arc(0.0, PI, 0.0)) > mean_z(&ring_arc(PI, TAU, 0.0)));
    }

    #[test]
    fn the_grade_keeps_darks_and_rolls_highlights_off_under_the_ceiling() {
        let mut img = Img::from_fn(4, 1, 4, |x, _| {
            let v = [0.05, 0.4, 0.8, 1.0][x];
            [v, v, v, 1.0]
        });
        grade(&mut img);
        let y: Vec<f32> = img.data.chunks_exact(4).map(|p| img::luma(p[0], p[1], p[2])).collect();
        assert!((y[0] - img::srgb_decode(0.05)).abs() < 1e-4, "{y:?}");
        assert!(y.windows(2).all(|w| w[1] > w[0]), "monotonic: {y:?}");
        assert!(y.iter().all(|&v| v < CEIL + 1e-4), "{y:?}");
    }

    #[test]
    fn a_half_turn_has_two_caps_and_a_full_turn_none() {
        let quads = |m: &Mesh| m.faces.iter().filter(|f| f.len() == 4).count();
        let half = ring_arc(0.0, PI, 0.0);
        assert_eq!(half.faces.len() - quads(&half), 2);
        let full = ring_arc(0.0, TAU, 0.0);
        assert_eq!(full.faces.len(), quads(&full));
    }

    #[test]
    fn the_striation_source_runs_along_y_and_tiles() {
        let src = striation_source();
        let at = |x: usize, y: usize| src.get(x % src.w, y % src.h, 0);
        let (mut along, mut across, mut wrap_x, mut wrap_y) = (0.0, 0.0, 0.0, 0.0);
        for i in 0..src.w {
            along += (at(i, 10) - at(i, 11)).abs();
            across += (at(10, i) - at(11, i)).abs();
            wrap_x += (at(src.w - 1, i) - at(0, i)).abs();
            wrap_y += (at(i, src.h - 1) - at(i, 0)).abs();
        }
        assert!(across > along * 4.0, "streaks run along y: {along} vs {across}");
        assert!(
            wrap_x < across * 1.5 && wrap_y < across * 1.5,
            "{wrap_x} {wrap_y} {across}"
        );
    }

    #[test]
    fn dither_stays_within_half_an_lsb() {
        let mut img = Img::from_fn(8, 8, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
        dither_8bit(&mut img);
        assert!(img
            .data
            .chunks_exact(4)
            .all(|p| (p[0] - 0.5).abs() <= 0.5 / 255.0 + 1e-6));
    }

    #[test]
    fn a_hoop_spans_the_boards_110_px_and_every_face_has_a_material() {
        let m = ring_arc(0.0, TAU, 0.0);
        let max_x = m.verts.iter().map(|v| v[0]).fold(f32::MIN, f32::max);
        assert!((max_x * 2.0 - 109.0).abs() < 1.0);
        assert_eq!(m.faces.len(), m.mats.len());
    }
}
