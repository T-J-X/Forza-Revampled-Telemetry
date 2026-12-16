//! RetroCyber's bespoke assets (`assets/clusters/retro_cyber/`, ledger
//! `assets/clusters/retro_cyber/ASSETS.md`), for the Toyota Supra A70 Panoramic Digital Meter,
//! rebuilt for the rework of issue #102 on the hero library (`tools/asset-forge/src/hero/`):
//!
//! - **Phosphor grain (ComfyUI, SDXL + 4x-UltraSharp):** [`texture::restyle_texture`] of a
//!   computed, tileable powder layout ([`powder_source`]): SDXL restyles it as a fine powdery
//!   granular coating (the prompt names the material, never the display, so SDXL draws no
//!   object) and the hero seam pass keeps it seamless; then it is high-passed and mapped to a [`PLATE_RANGE`] display-level modulation.
//!   The cluster tiles it through every lit bar and segment, so the phosphor glows unevenly
//!   between the mesh cells. The 4096 px tile is kept as the master.
//! - **Surround (Blender, Cycles, hero rig):** the A70's stepped moulding round the lens, one
//!   scene per view: a rounded anodised-graphite moulding ([`Part::extrude`], [`mat::anodised`])
//!   with a polished gunmetal lip on its inner edge ([`mat::polished`]), the stepped shoulder
//!   where the lens sits. The outline is the lens's smooth union of a low strip and a raised part
//!   ([`lens_sdf`]), the same numbers as the cluster's `Geom`. Rendered top-down and orthographic
//!   at [`MASTER_SCALE`] px per 4K px under [`Rig::hero`], once per key azimuth of [`LIGHTS`],
//!   16-bit; the runtime file is box-filtered to 1 px per 4K px with the lens's inside cut out of
//!   the alpha, so the cluster draws the ring only.
//!
//! `cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber`, on the
//! PC's card (rule 15) under `gpu-lock run --lane local`. The texture and the Blender scenes are
//! cached by their fingerprints, so a rebuild with nothing changed uses no GPU. The files are
//! written straight to the cluster's folder with its own ledger; the shared `assets/ASSETS.md` is
//! not touched.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/retro_cyber";
/// Blender master scale: image px per 4K local px.
const MASTER_SCALE: f32 = 2.0;
/// Key-light azimuths (degrees, screen convention: clockwise from 3 o'clock, y down): the rest
/// key first, then the swing. The cluster blends the two plates with lateral G.
const LIGHTS: [(&str, f32); 2] = [("l160", -160.0), ("l110", -110.0)];
/// Margin round the surround in the render (local px).
const MARGIN: f32 = 4.0;
/// Cycles samples for the surround (the skill's figure for a 4K beauty).
const SAMPLES: u32 = 384;
/// Moulding height and its rounded bevel (local px).
const MOULD_THICK: f32 = 10.0;
/// The polished lip: its width inside the moulding and its height above it (local px).
const LIP: (f32, f32) = (5.0, 2.5);
/// Linear tint of the anodised graphite.
const GRAPHITE: [f32; 3] = [0.030, 0.031, 0.034];
/// The hero rig's power for the surround: a static part stays at or under 0.20 relative
/// luminance at p95 on the OLED (DESIGN_BAR section 4), so the rig is turned down from its
/// catalogue calibration (at 1.0 the moulding measured p95 0.25 to 0.36).
const RIG_POWER: f32 = 0.45;
/// The lip's roughness: soft enough that its highlight rolls off instead of clipping to white.
const LIP_ROUGH: f32 = 0.2;

/// One view's lens outline, as in the cluster's `Geom`, in 4K local px round the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ViewShape {
    pub(crate) name: &'static str,
    /// The lens's bounds (x0, y0, x1, y1).
    pub(crate) lens: [f32; 4],
    /// Corner radius.
    pub(crate) r: f32,
    /// The low strip's top edge.
    pub(crate) strip_top: f32,
    /// The raised part's left and right edges.
    pub(crate) hump: (f32, f32),
    /// Moulding width outside the lens.
    pub(crate) ring: f32,
    /// The view's envelope (x0, y0, x1, y1): nothing may render outside it.
    pub(crate) envelope: [f32; 4],
}

pub(crate) const VIEWS: [ViewShape; 2] = [
    ViewShape {
        name: "cockpit",
        lens: [-698.0, -298.0, 698.0, 210.0],
        r: 36.0,
        strip_top: -172.0,
        hump: (-550.0, 340.0),
        ring: 21.0,
        envelope: [-720.0, -320.0, 720.0, 240.0],
    },
    ViewShape {
        name: "hood",
        lens: [-862.0, -202.0, 862.0, 150.0],
        r: 30.0,
        strip_top: -140.0,
        hump: (-722.0, 442.0),
        ring: 17.0,
        envelope: [-880.0, -220.0, 880.0, 180.0],
    },
];
/// Blend length of the outline's smooth union.
const LENS_BLEND: f32 = 24.0;
/// How far the raised part reaches down into the strip.
const HUMP_OVERLAP: f32 = 80.0;
/// Points on each outline.
const OUTLINE_POINTS: usize = 1440;

/// The phosphor grain: a material, never an object (SDXL draws whatever the prompt names). A
/// free txt2img drew shards and a seam cross (first build, 2026-12-16), so SDXL restyles a
/// computed powder layout ([`powder_source`]) at [`RESTYLE_DENOISE`] instead.
const PHOSPHOR: Recipe = Recipe {
    name: "retro_cyber_phosphor",
    prompt: "extreme macro photograph of a fine powdery granular mineral coating, tiny packed \
             crystalline grains of uneven brightness, soft mottled sparkle, flat even diffuse light, \
             monochrome grey, flat top-down, seamless tileable texture, material scan",
    negative: "bubbles, foam, domes, spheres, cells, circles, droplets, pebbles, stones, \
               objects, colour",
    seed: 61_906,
};
/// How far SDXL may move off the computed layout.
const RESTYLE_DENOISE: f32 = 0.38;
/// Grains in the computed layout, and their radius range in source px (1024 px tile).
const GRAINS: usize = 150_000;
const GRAIN_R: (f32, f32) = (0.7, 1.9);
/// Master tile size (the 4x upscale).
const TEXTURE_SIZE: usize = 4096;
/// Shipped plate size (tiled at 80 local px in the cluster, so grains are 1–3 px).
const PLATE_SIZE: usize = 1024;
/// Display-level range of the modulation (darkest grain .. brightest): wide enough that the
/// grain shows between the mesh cells at 1:1 (finding F21).
const PLATE_RANGE: (f32, f32) = (0.64, 1.0);

/// Signed distance to a rounded rectangle `[x0, y0, x1, y1]` with corner radius `r`.
fn rrect_sdf(p: (f32, f32), b: [f32; 4], r: f32) -> f32 {
    let (cx, cy) = ((b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5);
    let (hx, hy) = ((b[2] - b[0]) * 0.5 - r, (b[3] - b[1]) * 0.5 - r);
    let (qx, qy) = ((p.0 - cx).abs() - hx, (p.1 - cy).abs() - hy);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}

/// Polynomial smooth minimum (blend width `k`).
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// Signed distance to the lens's stepped outline (negative inside): a low strip across the whole
/// width joined to a raised part over the centre by a smooth union.
pub(crate) fn lens_sdf(v: &ViewShape, p: (f32, f32)) -> f32 {
    let [x0, y0, x1, y1] = v.lens;
    let strip = rrect_sdf(p, [x0, v.strip_top, x1, y1], v.r);
    let hump = rrect_sdf(p, [v.hump.0, y0, v.hump.1, v.strip_top + HUMP_OVERLAP], v.r);
    smin(strip, hump, LENS_BLEND)
}

/// The outline at distance `offset` outside the lens, sampled along rays from a point inside
/// the raised part (the shape is star-shaped from there). Each ray marches in from outside to
/// the first point inside, then bisects.
pub(crate) fn outline(v: &ViewShape, offset: f32) -> Outline {
    let o = ((v.hump.0 + v.hump.1) * 0.5, v.strip_top + 20.0);
    let far = (v.lens[2] - v.lens[0]).max(v.lens[3] - v.lens[1]) + 4.0 * v.ring;
    let f = |t: f32, (dx, dy): (f32, f32)| lens_sdf(v, (o.0 + dx * t, o.1 + dy * t)) - offset;
    let mut points = Vec::with_capacity(OUTLINE_POINTS);
    for i in 0..OUTLINE_POINTS {
        // Counter-clockwise on screen with y down: angle decreasing.
        let a = -(i as f32) / OUTLINE_POINTS as f32 * std::f32::consts::TAU;
        let d = (a.cos(), a.sin());
        let (mut hi, step) = (far, 1.0);
        while hi > 0.0 && f(hi, d) > 0.0 {
            hi -= step;
        }
        let (mut lo_in, mut hi_out) = (hi.max(0.0), hi + step);
        for _ in 0..24 {
            let mid = (lo_in + hi_out) * 0.5;
            if f(mid, d) > 0.0 {
                hi_out = mid;
            } else {
                lo_in = mid;
            }
        }
        let t = (lo_in + hi_out) * 0.5;
        points.push([o.0 + d.0 * t, o.1 + d.1 * t]);
    }
    Outline { points }
}

/// The render frame of a view: the lens, its ring and a margin, in local px.
pub(crate) fn frame_rect(v: &ViewShape) -> [f32; 4] {
    let e = v.ring + MARGIN;
    [v.lens[0] - e, v.lens[1] - e, v.lens[2] + e, v.lens[3] + e]
}

/// The surround scene of one view: the anodised moulding and the polished lip.
fn surround_scene(v: &ViewShape) -> Scene {
    let [x0, y0, x1, y1] = frame_rect(v);
    let mut s = Scene::new(
        &format!("retro_cyber_surround_{}", v.name),
        Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE),
    );
    let [cx, cy] = s.frame.centre();
    s.rig = Rig::hero((x1 - x0).max(y1 - y0), LIGHTS[0].1)
        .at(cx, cy, 0.0)
        .power(RIG_POWER);
    s.swing = LIGHTS[1..].iter().map(|(_, a)| *a).collect();
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s.add(Part::extrude(
        "moulding",
        outline(v, v.ring),
        0.0,
        MOULD_THICK,
        v.ring * 0.42,
        mat::anodised(GRAPHITE),
    ));
    s.add(Part::extrude(
        "lip",
        outline(v, LIP.0),
        MOULD_THICK,
        LIP.1,
        LIP.1 * 0.8,
        mat::polished(metal::GUNMETAL).rough(LIP_ROUGH),
    ));
    s
}

/// The runtime surround: the 16-bit master box-filtered to 1 px per 4K px (premultiplied while
/// it is averaged), with the lens's inside cut out of the alpha (a 1 px feather on the outline),
/// so the cluster draws the ring only.
fn runtime_surround(master: &Img, v: &ViewShape) -> Img {
    let [x0, y0, x1, y1] = frame_rect(v);
    let k = MASTER_SCALE.round().max(1.0) as usize;
    let (w, h) = (((x1 - x0).round()) as usize, ((y1 - y0).round()) as usize);
    let src = master.to_channels(4);
    Img::from_fn(w, h, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = ((x * k + dx).min(src.w - 1), (y * k + dy).min(src.h - 1));
                let a = src.get(sx, sy, 3);
                for (c, slot) in acc.iter_mut().enumerate().take(3) {
                    *slot += src.get(sx, sy, c) * a;
                }
                acc[3] += a;
            }
        }
        let n = (k * k) as f32;
        let a = acc[3] / n;
        let p = (x0 + x as f32 + 0.5, y0 + y as f32 + 0.5);
        let cut = (lens_sdf(v, p) + 0.5).clamp(0.0, 1.0);
        if a <= 1e-5 {
            return [0.0; 4];
        }
        [acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3], a * cut]
    })
}

/// A grey modulation from the seamless texture: luma, high-passed (the 1/32-scale blur removes
/// lighting gradients), then the 2nd..98th percentile mapped to `range`. The source is already
/// seamless, so every resize wraps.
fn modulation(tile: &Img, n: usize, range: (f32, f32)) -> Img {
    let small = tile.resize(n, n, true);
    let grey: Vec<f32> = (0..n * n)
        .map(|i| {
            img::luma(
                small.get(i % n, i / n, 0),
                small.get(i % n, i / n, 1),
                small.get(i % n, i / n, 2),
            )
        })
        .collect();
    let grey_img = Img::from_fn(n, n, 1, |x, y| [grey[y * n + x], 0.0, 0.0, 0.0]);
    let low = grey_img.resize(n / 32, n / 32, true).resize(n, n, true);
    let mut hp: Vec<f32> = (0..n * n).map(|i| grey[i] - low.data[i]).collect();
    let mut sorted = hp.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    for v in &mut hp {
        let k = ((*v - lo) / span).clamp(0.0, 1.0);
        *v = range.0 + (range.1 - range.0) * k;
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = hp[y * n + x];
        [v, v, v, 0.0]
    })
}

/// A computed, tileable powder layout of `n` px: [`GRAINS`] soft round grains of random size
/// and brightness on a dim ground, wrapped at the edges, from a fixed seed (splitmix64).
fn powder_source(n: usize, seed: u64) -> Img {
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut acc = vec![0.28_f32; n * n];
    let nf = n as f32;
    for _ in 0..GRAINS {
        let (cx, cy) = (next() * nf, next() * nf);
        let r = GRAIN_R.0 + (GRAIN_R.1 - GRAIN_R.0) * next() * next();
        let b = 0.25 + 0.75 * next();
        let reach = (r * 2.0).ceil() as isize;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (px, py) = (cx.floor() as isize + dx, cy.floor() as isize + dy);
                let (fx, fy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let w = (-(fx * fx + fy * fy) / (r * r)).exp();
                if w < 0.02 {
                    continue;
                }
                let (x, y) = (px.rem_euclid(n as isize) as usize, py.rem_euclid(n as isize) as usize);
                let v = &mut acc[y * n + x];
                *v = v.max(0.28 + (b - 0.28) * w);
            }
        }
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = acc[y * n + x];
        [v, v, v, 0.0]
    })
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let name = path
        .file_name()
        .ok_or_else(|| tool_err("masters", format!("no file name in {}", path.display())))?;
    let to = dest.join(name);
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// Builds the ComfyUI grain first, then the Blender surround of each view, and writes the
/// cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("retro_cyber")?;
    let mut rows = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the phosphor grain.
    let tex = texture::restyle_texture(
        &ctx.paths,
        &powder_source(1024, PHOSPHOR.seed),
        &PHOSPHOR,
        RESTYLE_DENOISE,
        TEXTURE_SIZE,
        &scratch.join("textures"),
    )?;
    let tile = img::load(&tex)?.to_channels(3);
    let plate = modulation(&tile, PLATE_SIZE, PLATE_RANGE);
    let rel = format!("{DIR}/phosphor_grain.png");
    let bytes = img::save_png(&plate, &ctx.abs(&rel), false, true)?;
    rows.push(format!(
        "| `phosphor_grain.png` | grey modulation, tileable | {s}x{s} | {kb} KB | comfyui:hero::texture::restyle_texture over retro_cyber::powder_source ({grains} grains, r {gr0}–{gr1} px, seed {seed}) at denoise {RESTYLE_DENOISE} (SDXL base 1.0 + 4x-UltraSharp, half-offset seam repaint) seed={seed} prompt=\"{prompt}\" → grey, high-pass, {r0}–{r1} display level, tile seam score {score:.3} | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp (CC BY-NC-SA 4.0, non-commercial, TJX 2026-12-09); MIT (asset-forge) | tinted fill of every lit bar and segment. Master `comfyui/{master}` |",
        s = PLATE_SIZE,
        kb = bytes / 1024,
        seed = PHOSPHOR.seed,
        grains = GRAINS,
        gr0 = GRAIN_R.0,
        gr1 = GRAIN_R.1,
        prompt = PHOSPHOR.prompt.split_whitespace().collect::<Vec<_>>().join(" "),
        r0 = PLATE_RANGE.0,
        r1 = PLATE_RANGE.1,
        score = img::tile_seam_score(&plate),
        master = tex.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
    ));
    masters.push((
        tex.clone(),
        format!("phosphor grain (ComfyUI, seamless {TEXTURE_SIZE} px)"),
    ));
    if let Some(m) = &ctx.paths.masters {
        copy_master(m, "comfyui", &tex)?;
    }

    // 2. Blender: the surround of each view, one plate per key azimuth.
    for v in &VIEWS {
        let [fx0, fy0, fx1, fy1] = frame_rect(v);
        let [ex0, ey0, ex1, ey1] = v.envelope;
        if fx0 < ex0 - MARGIN || fx1 > ex1 + MARGIN || fy0 < ey0 - MARGIN || fy1 > ey1 + MARGIN {
            return Err(tool_err(
                "retro_cyber",
                format!("the {} surround leaves its envelope", v.name),
            ));
        }
        let scene = surround_scene(v);
        let out = scratch.join(format!("surround_{}", v.name));
        println!("  blender surround_{} ({} azimuths)", v.name, LIGHTS.len());
        let rendered = scene.render(&ctx.paths, &out)?;
        if rendered.beauty.len() != LIGHTS.len() {
            return Err(tool_err(
                "blender",
                format!(
                    "{} surround renders for {}, expected {}",
                    rendered.beauty.len(),
                    v.name,
                    LIGHTS.len()
                ),
            ));
        }
        for ((light, az), master) in LIGHTS.iter().zip(&rendered.beauty) {
            let im = img::load(master)?;
            let small = runtime_surround(&im, v);
            let file = format!("surround_{}_{light}.png", v.name);
            let bytes = img::save_png(&small, &out_dir.join(&file), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha, lens cut out | {w}x{h} | {kb} KB | blender:hero (retro_cyber::surround_scene: extrude moulding {ring} px wide {MOULD_THICK} px high, mat::anodised graphite; extrude lip {lw} px, mat::polished gunmetal; Rig::hero key {az}°, Cycles {SAMPLES} samples, ortho {MASTER_SCALE} px per 4K px over x {fx0}..{fx1}, y {fy0}..{fy1}, 16-bit master box-filtered to 1:1) seed=0 | MIT (asset-forge) | the A70 moulding round the lens; blended with the other azimuth by lateral G. Master `hero_retro_cyber_surround_{view}/{mname}` |",
                w = small.w,
                h = small.h,
                kb = bytes / 1024,
                ring = v.ring,
                lw = LIP.0,
                view = v.name,
                mname = master.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            ));
            masters.push((
                master.clone(),
                format!(
                    "{} surround, key {az}° (Blender, 16-bit, {MASTER_SCALE} px per 4K px)",
                    v.name
                ),
            ));
        }
    }

    // 3. The cluster's own ledger.
    let mut md = String::from(
        "# RetroCyber assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber` (recipe `tools/asset-forge/src/recipes/retro_cyber.rs`, hero library `tools/asset-forge/src/hero/`) on the PC's card. The cluster draws a procedural fallback for each when the file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let count = rows.len();
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\retro_cyber\\masters\\`, copied by `--masters retro_cyber`)\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let _ = writeln!(md, "| `{name}` | {what} |");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ ({count} files + ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_is_the_lens_edge_and_the_ring_stays_inside_the_envelope() {
        for v in &VIEWS {
            let lens = outline(v, 0.0);
            assert_eq!(lens.points.len(), OUTLINE_POINTS);
            for p in &lens.points {
                assert!(
                    lens_sdf(v, (p[0], p[1])).abs() < 0.05,
                    "{}: {p:?} is off the lens edge",
                    v.name
                );
            }
            let ring = outline(v, v.ring);
            let [ex0, ey0, ex1, ey1] = v.envelope;
            for p in &ring.points {
                assert!(
                    p[0] >= ex0 && p[0] <= ex1 && p[1] >= ey0 && p[1] <= ey1,
                    "{}: {p:?} leaves the envelope",
                    v.name
                );
            }
            let [fx0, fy0, fx1, fy1] = frame_rect(v);
            assert!(fx0 >= ex0 - MARGIN && fx1 <= ex1 + MARGIN && fy0 >= ey0 - MARGIN && fy1 <= ey1 + MARGIN);
        }
    }

    #[test]
    fn the_lens_is_stepped_a_raised_centre_over_a_low_strip() {
        for v in &VIEWS {
            let centre_top = ((v.hump.0 + v.hump.1) * 0.5, v.lens[1] + 4.0);
            let side_top = (v.lens[0] + 60.0, v.lens[1] + 4.0);
            let side_strip = (v.lens[0] + 60.0, v.strip_top + 8.0);
            assert!(lens_sdf(v, centre_top) < 0.0, "{}: the raised part", v.name);
            assert!(lens_sdf(v, side_top) > 0.0, "{}: no raised part over the side", v.name);
            assert!(lens_sdf(v, side_strip) < 0.0, "{}: the low strip", v.name);
        }
    }

    #[test]
    fn the_runtime_surround_cuts_the_lens_out_and_keeps_the_ring() {
        let v = &VIEWS[1];
        let [x0, y0, x1, y1] = frame_rect(v);
        let k = MASTER_SCALE as usize;
        let (w, h) = (((x1 - x0) as usize) * k, ((y1 - y0) as usize) * k);
        let master = Img::from_fn(w, h, 4, |_, _| [0.2, 0.2, 0.2, 1.0]);
        let out = runtime_surround(&master, v);
        assert_eq!((out.w, out.h), ((x1 - x0) as usize, (y1 - y0) as usize));
        let at = |lx: f32, ly: f32| out.get((lx - x0) as usize, (ly - y0) as usize, 3);
        assert!(at(0.0, 0.0) < 1e-6, "the lens's inside is cut out");
        assert!(at(v.lens[0] - v.ring * 0.5, 0.0) > 0.99, "the ring stays");
    }

    #[test]
    fn the_powder_source_is_fixed_by_its_seed_tiles_and_has_fine_grains() {
        let a = powder_source(128, 7);
        let b = powder_source(128, 7);
        assert_eq!(a.data, b.data);
        assert!(img::tile_seam_score(&a) < 2.0);
        let (lo, hi) = a
            .data
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!(lo >= 0.27 && hi <= 1.0 && hi - lo > 0.4);
    }

    #[test]
    fn the_modulation_spans_the_plate_range_and_tiles() {
        let n = 128;
        let tile = Img::from_fn(n, n, 3, |x, y| {
            let v = ((x * 7 + y * 13) % 17) as f32 / 17.0;
            [v, v, v, 0.0]
        });
        let m = modulation(&tile, 64, PLATE_RANGE);
        let (lo, hi) = m
            .data
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(lo >= PLATE_RANGE.0 - 1e-4 && hi <= PLATE_RANGE.1 + 1e-4);
        assert!(hi - lo > 0.3, "the grain uses the range");
    }
}
