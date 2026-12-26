//! AbyssalShearBloom bespoke assets (`assets/clusters/abyssal_shear_bloom/`), set
//! `abyssal_shear_bloom`: the glass hardware of the board r2 composition (R0 PASS, 2026-12-16).
//!
//! The board draws one long channel (the tentacle) feeding one oval cell: the silhouette of
//! *Noctiluca scintillans*. The water is the kit's (shear light only); this recipe makes what
//! holds it:
//! - `walls_*`: the smoked-glass wall swept along the water's outline (13 px wide, 8 px tall,
//!   rounded crown), at the rest key and both lateral-G swing keys. Static parts: graded in
//!   linear light under a soft knee to a ceiling under 0.35 (Lead · Design, R0 PASS: "rims on a
//!   knee to <= 0.35"), dithered before the 8-bit copy.
//! - `walls_lit.png`: the same wall over an emissive strip in the shear layer just inside it, so
//!   the glass shows how it carries the water's light. The dash reveals it with a mask up to the
//!   rpm front; it is live light, not a static part, so it is not graded.
//! - `photophore_*`: the pole photophore: a 24 x 30 px clear lens over a silvered reflector cup in
//!   a dark pigment collar, unlit at the three keys and lit once (the limiter body).
//! - `plankton_grain_luma.png`: a ComfyUI plate of suspended light specks (KPR9 raw material
//!   words only) that breaks the emission into sparks at <= 3 % luminance; it never draws the
//!   figure.
//!
//! `cargo run --release -p asset-forge -- --lane local --masters abyssal_shear_bloom build --set abyssal_shear_bloom`
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::f32::consts::{PI, TAU};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/abyssal_shear_bloom";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "abyssal_shear_bloom";

// ---- the board r2 geometry (local px round the cockpit anchor, y down) ----
/// Tentacle inlet: the x where the rounded cap ends.
const CH_X0: f32 = -700.0;
/// Tentacle inner half-height.
const CH_H: f32 = 58.0;
/// Cell centre x and semi-axes.
const CELL_X: f32 = 350.0;
const CELL_A: f32 = 280.0;
const CELL_B: f32 = 220.0;
/// Wall width outward from the water (px) and height (px above the dial plane).
const WALL_W: f32 = 13.0;
const WALL_H: f32 = 8.0;
/// Path sample spacing along the outline (px).
const STEP: f32 = 2.0;
/// The shear layer the lit plate's emissive strip fills: from `LIT_IN` to `LIT_OUT` px inside
/// the wall (the board's 22 px layer, lit where shear > 0.62 of the wall shear).
const LIT_IN: f32 = 1.0;
const LIT_OUT: f32 = 22.0;
/// The dinoflagellate emission (475 nm), linear.
const BIO_BLUE: [f32; 3] = [0.0, 0.42, 1.0];

/// Image px per 4K px: walls (2880 x 1120 masters) and the photophore sprite.
const WALL_SCALE: f32 = 2.0;
const PHOTO_SCALE: f32 = 8.0;
/// Photophore centre (on the membrane at the right pole) and lens half-axes.
const PHOTO_AT: [f32; 2] = [CELL_X + CELL_A + 4.0, 0.0];
const LENS_RX: f32 = 12.0;
const LENS_RY: f32 = 15.0;
/// Collar outer radius as a multiple of the lens radius.
const COLLAR_K: f32 = 1.14;

/// Light power of the rig: low enough that no master clips; the grade sets the level.
const POWER: f32 = 0.18;
/// Linear luminance where the soft knee starts, and the ceiling it rolls off towards.
const KNEE: f32 = 0.12;
const CEIL: f32 = 0.32;

/// The plankton grain plate (KPR9: raw material words only).
const GRAIN: Recipe = Recipe {
    name: "abyssal_plankton_grain",
    prompt: "macro long exposure photograph of countless tiny glowing plankton specks suspended in \
             dark sea water, scattered pinpoints of light of varied size and brightness, uneven \
             clustered density, a few soft out of focus specks among sharp ones, monochrome, pure \
             black background, seamless tileable texture",
    negative: "gauge, dial, instrument, fish, jellyfish, waves, horizon, shoreline, stars, galaxy, \
               nebula, lines, streaks, grid, colour, rainbow, hexagon bokeh, person, text",
    seed: 66_047,
};
/// Runtime size of the grain tile.
const GRAIN_RUNTIME: usize = 1024;

/// The closed outline of the water (tentacle + cell), clockwise on screen, sampled every
/// [`STEP`] px, with the outward unit normal at each sample.
fn water_outline() -> Vec<([f32; 2], [f32; 2])> {
    // Where the tentacle's walls meet the membrane.
    let jx = CELL_X - CELL_A * (1.0 - (CH_H / CELL_B).powi(2)).sqrt();
    let cap_cx = CH_X0 + CH_H;
    let mut pts: Vec<[f32; 2]> = Vec::new();
    let line = |pts: &mut Vec<[f32; 2]>, a: [f32; 2], b: [f32; 2]| {
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / STEP).ceil().max(1.0) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            pts.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    };
    // Top wall, right to left.
    line(&mut pts, [jx, -CH_H], [cap_cx, -CH_H]);
    // Inlet cap: from the top (-90°) round the left (180°) to the bottom (+90°).
    let n = (PI * CH_H / STEP).ceil() as usize;
    for i in 0..n {
        let a = -PI / 2.0 - PI * i as f32 / n as f32;
        pts.push([cap_cx + CH_H * a.cos(), CH_H * a.sin()]);
    }
    // Bottom wall, left to right.
    line(&mut pts, [cap_cx, CH_H], [jx, CH_H]);
    // Membrane: from the bottom junction round the right pole to the top junction.
    let t0 = (CH_H / CELL_B).asin();
    let (a0, a1) = (PI - t0, -(PI - t0));
    let arc = CELL_A.max(CELL_B) * (a0 - a1).abs();
    let n = (arc / STEP).ceil() as usize;
    for i in 0..n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        pts.push([CELL_X + CELL_A * a.cos(), CELL_B * a.sin()]);
    }
    let m = pts.len();
    (0..m)
        .map(|i| {
            let p = pts[(i + m - 1) % m];
            let q = pts[(i + 1) % m];
            let (tx, ty) = (q[0] - p[0], q[1] - p[1]);
            let l = tx.hypot(ty).max(1e-6);
            let mut nrm = [ty / l, -tx / l];
            // Outward: away from the water.
            let probe = [pts[i][0] + nrm[0] * 3.0, pts[i][1] + nrm[1] * 3.0];
            if in_water(probe) {
                nrm = [-nrm[0], -nrm[1]];
            }
            (pts[i], nrm)
        })
        .collect()
}

/// Is a point inside the water (tentacle or cell)?
fn in_water(p: [f32; 2]) -> bool {
    let cap_cx = CH_X0 + CH_H;
    let in_cell = ((p[0] - CELL_X) / CELL_A).powi(2) + (p[1] / CELL_B).powi(2) < 1.0;
    let in_ch = p[1].abs() < CH_H && p[0] >= cap_cx && p[0] <= CELL_X;
    let in_cap = (p[0] - cap_cx).hypot(p[1]) < CH_H;
    in_cell || in_ch || in_cap
}

/// The wall's cross-section: (outward offset, height), inner face first, a rounded crown.
fn wall_profile() -> Vec<[f32; 2]> {
    let (w, h) = (WALL_W, WALL_H);
    vec![
        [0.0, 0.0],
        [0.0, 0.55 * h],
        [0.1 * w, 0.88 * h],
        [0.3 * w, h],
        [0.7 * w, h],
        [0.9 * w, 0.88 * h],
        [w, 0.55 * h],
        [w, 0.0],
    ]
}

/// A closed sweep of `profile` (offset along the outward normal, height) round `path`.
fn sweep(path: &[([f32; 2], [f32; 2])], profile: &[[f32; 2]], mat: u8) -> Mesh {
    let k = profile.len();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for (p, n) in path {
        for [o, z] in profile {
            m.verts.push([p[0] + n[0] * o, p[1] + n[1] * o, *z]);
        }
    }
    let ring = path.len();
    for i in 0..ring {
        let j = (i + 1) % ring;
        for s in 0..k - 1 {
            let a = (i * k + s) as u32;
            let b = (i * k + s + 1) as u32;
            let c = (j * k + s + 1) as u32;
            let d = (j * k + s) as u32;
            m.faces.push(vec![a, b, c, d]);
            m.mats.push(mat);
        }
    }
    m
}

/// A flat strip from `inner` to `outer` px inside the wall, `z` px up: the lit plate's emitter.
fn shear_strip(path: &[([f32; 2], [f32; 2])], inner: f32, outer: f32, z: f32) -> Mesh {
    sweep(path, &[[-outer, z], [-inner, z]], 0)
}

/// A profile `(r, z)` revolved round the z axis, stretched to `(sx, sy)` on screen.
fn revolve(profile: &[[f32; 2]], sx: f32, sy: f32, mat: u8) -> Mesh {
    const SEG: usize = 96;
    let k = profile.len();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..SEG {
        let a = TAU * i as f32 / SEG as f32;
        for [r, z] in profile {
            m.verts.push([r * a.cos() * sx, r * a.sin() * sy, *z]);
        }
    }
    for i in 0..SEG {
        let j = (i + 1) % SEG;
        for s in 0..k - 1 {
            m.faces.push(vec![
                (i * k + s) as u32,
                (j * k + s) as u32,
                (j * k + s + 1) as u32,
                (i * k + s + 1) as u32,
            ]);
            m.mats.push(mat);
        }
    }
    m
}

/// The photophore's three parts: lens dome (slot 0), reflector cup (slot 1), collar (slot 2),
/// in lens-radius units of [`LENS_RX`] stretched to the 24 x 30 px body.
fn photophore_meshes() -> [Mesh; 3] {
    let (sx, sy) = (1.0, LENS_RY / LENS_RX);
    let r = LENS_RX;
    // Clear lens: a low dome from the collar seat to its crown.
    let lens: Vec<[f32; 2]> = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            let rr = r * (1.0 - t);
            [rr, 4.0 + 5.0 * (1.0 - (rr / r).powi(2)).sqrt()]
        })
        .collect();
    // Silvered cup under the lens: a shallow dish.
    let cup: Vec<[f32; 2]> = (0..=12)
        .map(|i| {
            let rr = r * 0.98 * i as f32 / 12.0;
            [rr, 0.5 + 3.0 * (rr / r).powi(2)]
        })
        .collect();
    // Pigment collar round the lens seat.
    let collar = vec![
        [r * 0.98, 3.6],
        [r * 1.0, 4.6],
        [r * (COLLAR_K - 0.04), 4.9],
        [r * COLLAR_K, 3.8],
        [r * COLLAR_K, 0.0],
    ];
    [
        revolve(&lens, sx, sy, 0),
        revolve(&cup, sx, sy, 1),
        revolve(&collar, sx, sy, 2),
    ]
}

/// The wall material: smoked glass, so only its rims and the water's light show.
fn wall_glass() -> Mat {
    mat::glass([0.30, 0.36, 0.44]).named("smoked_glass")
}

/// The rig at [`POWER`].
fn rig(s: &mut Scene) {
    s.rig = s.rig.clone().power(POWER);
}

/// The wall scene over the whole envelope; with `lit`, the emissive shear strip under it.
fn walls_scene(lit: bool) -> Scene {
    let name = if lit { "abyssal_walls_lit" } else { "abyssal_walls" };
    let mut s = Scene::new(name, Frame::rect(-720.0, -280.0, 1440.0, 560.0).scaled(WALL_SCALE));
    rig(&mut s);
    s.samples = 256;
    s.passes = Passes {
        swing: !lit,
        ..Passes::BEAUTY
    };
    let path = water_outline();
    s.add(Part::mesh(
        "walls",
        [0.0, 0.0],
        0.0,
        sweep(&path, &wall_profile(), 0),
        vec![wall_glass()],
    ));
    if lit {
        s.add(Part::mesh(
            "shear_layer",
            [0.0, 0.0],
            0.0,
            shear_strip(&path, LIT_IN, LIT_OUT, 0.5),
            vec![mat::emissive(BIO_BLUE, 6.0).named("shear_light")],
        ));
    }
    s
}

/// The photophore scene; `glow` 0 is unlit.
fn photophore_scene(glow: f32) -> Scene {
    let name = if glow > 0.0 {
        "abyssal_photophore_lit"
    } else {
        "abyssal_photophore"
    };
    let frame = Frame::square(PHOTO_AT[0], PHOTO_AT[1], 48.0).scaled(PHOTO_SCALE);
    let mut s = Scene::new(name, frame);
    rig(&mut s);
    s.samples = 256;
    s.passes = Passes {
        swing: glow <= 0.0,
        ..Passes::BEAUTY
    };
    let [lens, cup, collar] = photophore_meshes();
    s.add(Part::mesh(
        "lens",
        PHOTO_AT,
        0.0,
        lens,
        vec![mat::led_cap(BIO_BLUE, glow).named("photophore_lens")],
    ));
    s.add(Part::mesh(
        "cup",
        PHOTO_AT,
        0.0,
        cup,
        vec![mat::polished(mat::metal::CHROME).named("reflector_cup")],
    ));
    s.add(Part::mesh(
        "collar",
        PHOTO_AT,
        0.0,
        collar,
        vec![mat::enamel([0.035, 0.028, 0.022]).named("pigment_collar")],
    ));
    s
}

/// The grade, on straight-alpha sRGB: luminance above [`KNEE`] rolls off exponentially towards
/// [`CEIL`] (hue kept), so no static pixel reaches the gate's 0.35.
fn grade(img: &mut Img) {
    let c = img.c;
    if c < 3 {
        return;
    }
    let span = CEIL - KNEE;
    for px in img.data.chunks_exact_mut(c) {
        let lin = [
            img::srgb_decode(px[0]),
            img::srgb_decode(px[1]),
            img::srgb_decode(px[2]),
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

/// A repeatable value in [0, 1) for pixel `(x, y)`, channel `ch`.
fn hash_unit(x: u32, y: u32, ch: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ ch.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// ±½ LSB of 8-bit noise on every covered pixel, so the runtime copy shows no contour rings.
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

/// One render job: file stem, scene, whether it is a static part (graded), what it is.
struct Job {
    stem: &'static str,
    scene: Scene,
    graded: bool,
    what: &'static str,
}

fn jobs() -> Vec<Job> {
    vec![
        Job {
            stem: "walls",
            scene: walls_scene(false),
            graded: true,
            what: "smoked-glass wall of the tentacle and cell (static; knee to 0.32)",
        },
        Job {
            stem: "walls_lit",
            scene: walls_scene(true),
            graded: false,
            what: "the wall carrying the shear layer's light; revealed by the dash up to the rpm front",
        },
        Job {
            stem: "photophore",
            scene: photophore_scene(0.0),
            graded: true,
            what: "pole photophore, unlit: clear lens, silvered cup, pigment collar (static)",
        },
        Job {
            stem: "photophore_lit",
            scene: photophore_scene(14.0),
            graded: false,
            what: "pole photophore, lit: the limiter strobe's body (24 x 30 px)",
        },
    ]
}

/// Renders the plates, writes the runtime files, their previews and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("abyssal_shear_bloom")?;
    let graded_dir = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("graded"));
    if let Some(d) = &graded_dir {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let mut masters: Vec<(PathBuf, String)> = Vec::new();
    let mut md = String::from(
        "# AbyssalShearBloom assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane local --masters abyssal_shear_bloom build --set abyssal_shear_bloom` (recipe `tools/asset-forge/src/recipes/abyssal_shear_bloom.rs`).\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );
    grain(ctx, &scratch, &out_dir, &mut md)?;
    for job in jobs() {
        let out = job.scene.render(&ctx.paths, &scratch.join(job.stem))?;
        let (w, h) = job.scene.frame.resolution();
        let k = job.scene.frame.scale.round().max(1.0) as usize;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{}_{i}.png", job.stem);
            let mut master = img::load(beauty)?;
            if job.graded {
                grade(&mut master);
            }
            if let Some(d) = &graded_dir {
                img::save_png(&master, &d.join(&name), true, true)?;
            }
            let mut small = img::box_down(&master, k);
            dither_8bit(&mut small);
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let grade_note = if job.graded {
                format!("grade knee {KNEE} ceiling {CEIL}")
            } else {
                "live light, ungraded".to_string()
            };
            let _ = writeln!(
                md,
                "| `{name}` | {}x{} | {bytes} | blender:hero (abyssal_shear_bloom::{}, Cycles {} samples, key {i}: azimuth {}°; {grade_note}; seed-free) | MIT (asset-forge) | {} |",
                w as usize / k,
                h as usize / k,
                job.stem,
                job.scene.samples,
                crate::hero::rig::SWING.get(i).copied().unwrap_or(0.0),
                job.what,
            );
            masters.push((beauty.clone(), job.what.to_string()));
        }
    }
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;
    let _ = writeln!(md, "\n{previews} preview(s) written beside the masters.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} plates + grain + ASSETS.md)", masters.len());
    Ok(())
}

/// Generates the plankton grain tile (ComfyUI, cached by its graph), its luma master and the
/// runtime copy, and adds the ledger row.
fn grain(ctx: &Ctx, scratch: &Path, out_dir: &Path, md: &mut String) -> Result<()> {
    let tile = texture::make_texture(&ctx.paths, &GRAIN, 4096, &scratch.join("comfyui"))?;
    let luma = img::load(&tile)?.to_channels(1);
    if let Ok(d) = crate::lane::masters_dir(MASTERS_SUB) {
        let d = d.join("comfyui");
        std::fs::create_dir_all(&d).map_err(|e| io_err(&d, e))?;
        let raw = d.join(format!("{}.png", GRAIN.name));
        std::fs::copy(&tile, &raw).map_err(|e| io_err(&raw, e))?;
        img::save_png(&luma, &d.join("plankton_grain_luma_4096.png"), true, false)?;
    }
    let mut small = luma.resize(GRAIN_RUNTIME, GRAIN_RUNTIME, true);
    dither_8bit(&mut small);
    let name = "plankton_grain_luma.png";
    let bytes = img::save_png(&small, &out_dir.join(name), false, false)?;
    let _ = writeln!(
        md,
        "| `{name}` | {GRAIN_RUNTIME}x{GRAIN_RUNTIME} | {bytes} | comfyui:sdxl (seed {}, seam pass, 4x-UltraSharp; master 4096 px) | CreativeML Open RAIL++-M output (SDXL); upscaler 4x-UltraSharp, non-commercial (kept, TJX 2026-12-09); MIT (asset-forge) | plankton sparks: modulates the shear emission at <= 3 % luminance; never draws the figure |",
        GRAIN.seed,
    );
    println!("  wrote {DIR}/{name}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_is_closed_evenly_sampled_and_its_normals_point_out_of_the_water() {
        let path = water_outline();
        assert!(path.len() > 1000);
        for w in path.windows(2) {
            let d = (w[1].0[0] - w[0].0[0]).hypot(w[1].0[1] - w[0].0[1]);
            assert!(d <= STEP * 1.6 + 1e-3, "gap {d} at {:?}", w[0].0);
        }
        let (first, last) = (path[0].0, path[path.len() - 1].0);
        assert!((first[0] - last[0]).hypot(first[1] - last[1]) <= STEP * 1.6);
        for (p, n) in &path {
            assert!((n[0].hypot(n[1]) - 1.0).abs() < 1e-3);
            assert!(
                !in_water([p[0] + n[0] * 4.0, p[1] + n[1] * 4.0]),
                "normal points into the water at {p:?}"
            );
        }
    }

    #[test]
    fn the_outline_spans_the_boards_tentacle_and_cell_inside_the_envelope() {
        let path = water_outline();
        let min_x = path.iter().map(|(p, _)| p[0]).fold(f32::MAX, f32::min);
        let max_x = path.iter().map(|(p, _)| p[0]).fold(f32::MIN, f32::max);
        let max_y = path.iter().map(|(p, _)| p[1].abs()).fold(0.0, f32::max);
        assert!((min_x - CH_X0).abs() < 1.0, "{min_x}");
        assert!((max_x - (CELL_X + CELL_A)).abs() < 1.0, "{max_x}");
        assert!(max_y + WALL_W < 280.0, "{max_y}");
        assert!(max_x + WALL_W < 720.0);
    }

    #[test]
    fn the_wall_has_a_face_per_quad_and_a_crown_at_its_height() {
        let path = water_outline();
        let m = sweep(&path, &wall_profile(), 0);
        assert_eq!(m.faces.len(), m.mats.len());
        assert_eq!(m.faces.len(), path.len() * (wall_profile().len() - 1));
        let top = m.verts.iter().map(|v| v[2]).fold(0.0, f32::max);
        assert!((top - WALL_H).abs() < 1e-4);
    }

    #[test]
    fn the_lit_strip_lies_in_the_water() {
        let path = water_outline();
        let m = shear_strip(&path, LIT_IN, LIT_OUT, 0.5);
        let inside = m.verts.iter().filter(|v| in_water([v[0], v[1]])).count();
        assert!(
            inside as f32 > 0.97 * m.verts.len() as f32,
            "{inside} of {}",
            m.verts.len()
        );
    }

    #[test]
    fn the_photophore_lens_body_is_24_by_30_px() {
        let [lens, _, collar] = photophore_meshes();
        let ext = |m: &Mesh, i: usize| m.verts.iter().map(|v| v[i].abs()).fold(0.0, f32::max) * 2.0;
        assert!((ext(&lens, 0) - 24.0).abs() < 0.1);
        assert!((ext(&lens, 1) - 30.0).abs() < 0.1);
        assert!(ext(&collar, 1) <= 42.0, "collar stays under the RL13 strip height");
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
    fn dither_stays_within_half_an_lsb() {
        let mut img = Img::from_fn(8, 8, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
        dither_8bit(&mut img);
        assert!(img
            .data
            .chunks_exact(4)
            .all(|p| (p[0] - 0.5).abs() <= 0.5 / 255.0 + 1e-6));
    }
}
