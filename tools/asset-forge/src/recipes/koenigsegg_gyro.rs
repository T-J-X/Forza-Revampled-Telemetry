//! KoenigseggGyro's bespoke assets (`assets/clusters/koenigsegg_gyro/`, ledger
//! `assets/clusters/koenigsegg_gyro/ASSETS.md`), set `koenigsegg_gyro`, drawn from board v3 (R0 PASS,
//! Lead · Design 2026-12-15; generator and renders in `D:\FH6\dashes\koenigsegg_gyro\boards\v3\`).
//!
//! The Jesko SmartCluster: a screen in a polished frame that turns with the wheel while its round
//! core stays level (RESEARCH R2, R5), and the analogue G-meter in a chronograph-style housing
//! (R17). So the hardware splits in two:
//! - **G-meter plate (Blender, Cycles, the hero library):** the level hardware at 1:1 over the
//!   cockpit envelope: the G-meter's knurled steel housing, its polished bezel ring, the dark
//!   olive face, the pendulum's pivot boss and the cradle lug that ties it to the cluster's left
//!   flank. Rendered at the rest key and the two G-swing keys; the cluster blends them with
//!   lateral G.
//! - **Frame sprite (same studio, square ortho frame, pivot at the cluster centre):** the
//!   black chrome frame (v1.5) with a 24 px rounded shoulder that carries a reflected band moving with the key, a 6 px polished bright-metal chamfer band round its foot (the chrome slab sits below the body, so only its ring outside the body shows), a turned lip round the screen, the screen's black
//!   recess, the post below it, and the top of the gloss carbon-twill hub with its chrome ring in
//!   front of the frame's lower border (R5). The cluster turns it with the frame angle (board v3:
//!   steer x 0.1, clamped to +-4 degrees).
//! - **Hub twill (ComfyUI, before Blender):** a computed 2x2 twill with exact 3K tows, restyled
//!   by SDXL through ControlNet canny so SDXL adds the filaments and resin and never invents the
//!   weave, then stretched; with a computed tow-direction map on the same tile it drives the hub's
//!   `mat::forged` material (TJX's rule of one bespoke ComfyUI asset per dash; orch-hypercar
//!   2026-12-16 14:20).
//!
//! Not here: the screen's content, the G-meter's ticks, "G" and pendulum (the kit draws them,
//! level), the "Jesko" script on the frame (a model name; the kit's logo zone carries the brand)
//! and the hood view (no hood board yet). OLED: the frame is dark satin with a 3 px polished
//! edge, and every static part rolls its highlights off under 0.2 (p95) before Asset check.
//!
//! `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro`
//! (local card, under the local GPU lock). The cluster draws its procedural hardware when the
//! files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{BezelSpec, Outline};
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/koenigsegg_gyro";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// Board v3's layout in local 4K px round the cockpit anchor (1920, 1835), y down
/// (`gen3.mjs`: `cluster(1920, 1812, 660, ..)`, `gmeter(1432, 1812, 88, ..)`).
mod g {
    /// Screen width and height (5:3).
    pub const W: f32 = 660.0;
    /// See [`W`].
    pub const H: f32 = 0.6 * W;
    /// The screen's corner radius.
    pub const SR: f32 = 0.03 * W;
    /// The frame: width, height, corner radius, and its centre's offset below the pivot.
    pub const BW: f32 = W * 1.12;
    /// See [`BW`].
    pub const BH: f32 = H + 0.13 * W;
    /// See [`BW`].
    pub const BR: f32 = 0.05 * W;
    /// See [`BW`] (by + bh / 2 - cy, with by = cy - H / 2 - 0.09 W).
    pub const BDY: f32 = -H * 0.5 - 0.09 * W + BH * 0.5;
    /// The post under the frame: width, height, and its centre's offset below the pivot.
    pub const PW: f32 = 0.25 * W;
    /// See [`PW`].
    pub const PH: f32 = 0.03 * W + 8.0;
    /// See [`PW`] (post top = frame bottom - 8).
    pub const PDY: f32 = BDY + BH * 0.5 - 8.0 + PH * 0.5;
    /// The G-meter: centre and face radius.
    pub const GC: [f32; 2] = [1432.0 - 1920.0, 1812.0 - 1835.0];
    /// See [`GC`].
    pub const GR: f32 = 88.0;
    /// The carbon-twill hub under the post (RESEARCH R5, photos 1-2: the screen's lower edge sits
    /// just behind the hub's chrome ring): the top of its arc, the chord where the envelope cuts
    /// it, and half that chord, all round the pivot. Turned +-4 degrees, the chord's corners stay
    /// 5 px inside the envelope's floor (local y 240, so 263 round the pivot).
    pub const HUB_TOP: f32 = H * 0.5 + 8.0;
    /// See [`HUB_TOP`].
    pub const HUB_BOT: f32 = 248.0;
    /// See [`HUB_TOP`].
    pub const HUB_HALF: f32 = 140.0;
    /// The chrome ring's width on the hub's arc.
    pub const HUB_RING: f32 = 5.0;
    /// The hub's radius: the circle through the arc's top and the chord's ends.
    pub fn hub_r() -> f32 {
        let s = HUB_BOT - HUB_TOP;
        (HUB_HALF * HUB_HALF + s * s) / (2.0 * s)
    }
}

/// The hub's gloss 2x2 twill (TJX's asset rule: one bespoke ComfyUI asset; orch-hypercar
/// 2026-12-16 14:20). A computed twill with exact tows is restyled by SDXL through ControlNet
/// canny, so SDXL adds the filaments and resin depth and never invents the weave (twill free from
/// SDXL reads as sticks). Tows are 3K, 2.0 mm pitch: 12 px at the screen's 6.1 px per mm.
const TOW_PX: f32 = 12.0;
/// Tows along one texture tile (a whole number of the 2x2 twill's 4-tow repeat, so the half-tile
/// roll of the seam pass keeps the weave's phase).
const TWILL_TOWS: usize = 16;
/// One texture tile in local px.
const TWILL_TILE: f32 = TOW_PX * TWILL_TOWS as f32;
/// The ComfyUI master's side (4K).
const TWILL_SIZE: usize = 4096;
/// The source the restyle reads (SDXL's 1024²).
const TWILL_SRC: usize = 1024;
/// img2img strength over the computed weave: low enough that the tows stay where they are.
const TWILL_DENOISE: f32 = 0.35;
/// Linear levels the computed weave is shown to SDXL at (resin black to the brightest tow):
/// charcoal, as carbon photographs.
const TWILL_LEVELS: [f32; 2] = [0.008, 0.11];
/// The SDXL restyle of the computed weave.
const TWILL: Recipe = Recipe {
    name: "koenigsegg_gyro_hub_twill",
    prompt: "macro photograph of a flat glossy 2x2 twill woven carbon fibre panel, 3K tows in a \
             diagonal twill weave, each tow made of fine parallel black filaments with a silvery \
             satin sheen, deep clear epoxy coat, flat top-down view, even diffuse light, seamless \
             tileable texture, material scan",
    negative: "forged carbon, chopped, marbled, plain weave, checkerboard, rocks, cracks, folds, waves, \
               beige, brown, white specks, hair, fabric fuzz, frayed, iridescent, rainbow, bright, \
               objects",
    seed: 52_011,
};

/// A closed outline wound like the library's (CCW, positive area).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// The cradle lug from the G-meter's lower right to the frame's left flank (board v3 `gmeter`).
fn lug() -> Outline {
    let ([x, y], r) = (g::GC, g::GR);
    outline(vec![
        [x + r * 0.55, y + r * 0.62],
        [x + r + 26.0, y + r * 0.40],
        [x + r + 26.0, y + r * 0.78],
        [x + r * 0.30, y + r * 0.98],
    ])
}

/// The materials.
mod m {
    use super::{mat, Mat};

    /// Polished bright steel: the frame's edge and the G-meter's bezel (RESEARCH R5).
    pub fn chrome() -> Mat {
        mat::polished([0.16, 0.162, 0.17]).rough(0.18).named("chrome")
    }
    /// The frame's body (and the post and lug): black chrome, as the real frame is polished metal
    /// (ref_01, ref_02); dark so its large faces stay under the 0.20 static cap.
    pub fn body() -> Mat {
        mat::polished([0.04, 0.041, 0.045])
            .rough(0.1)
            .named("frame_black_chrome")
    }
    /// The G-meter housing's knurl.
    pub fn knurl() -> Mat {
        mat::knurled([0.08, 0.082, 0.086], 5.0, false).named("housing_knurl")
    }
    /// The G-meter face: dark olive enamel, so the kit's lime ticks carry the colour.
    pub fn face() -> Mat {
        mat::matte([0.020, 0.026, 0.008]).named("gmeter_face")
    }
    /// Recess black (shading-free).
    pub fn recess() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// Walls in shadow.
    pub fn wall() -> Mat {
        mat::matte([0.010, 0.010, 0.011]).named("wall")
    }
    /// The hub's gloss twill: the ComfyUI tile and its tow-direction map under a mirror clear
    /// coat (each tow's anisotropic lobe follows its own fibre, so the key picks out the
    /// diagonal); without them, the library's procedural 12 px twill.
    pub fn hub(tex: Option<&super::HubTex>) -> Mat {
        match tex {
            Some(t) => mat::forged(&t.texture.to_string_lossy(), super::TWILL_TILE)
                .rough(0.3)
                .set("direction", t.direction.to_string_lossy().as_ref())
                .set("coat", 1.0)
                .set("coat_rough", 0.02)
                .named("hub_twill"),
            None => mat::carbon(super::TOW_PX).named("hub_twill_procedural"),
        }
    }
}

/// The hub's textures: the ComfyUI twill (levels stretched) and its tow-direction map.
struct HubTex {
    texture: std::path::PathBuf,
    direction: std::path::PathBuf,
}

/// The hub's arc from the chord's left end to its right at radius `r` round the hub's centre,
/// `n` points, as (x, y) round the pivot.
fn hub_arc(r: f32, n: usize) -> Vec<[f32; 2]> {
    let cy = g::HUB_TOP + g::hub_r();
    let t0 = ((cy - g::HUB_BOT) / r).clamp(-1.0, 1.0).acos();
    (0..=n)
        .map(|i| {
            let t = -t0 + 2.0 * t0 * i as f32 / n as f32;
            [r * t.sin(), cy - r * t.cos()]
        })
        .collect()
}

/// The hub's carbon face: inside the ring, down to the chord.
fn hub_face() -> Outline {
    outline(hub_arc(g::hub_r() - g::HUB_RING, 48))
}

/// The hub's chrome ring: a band along the arc, cut by the chord.
fn hub_ring() -> Outline {
    let mut pts = hub_arc(g::hub_r(), 48);
    let mut inner = hub_arc(g::hub_r() - g::HUB_RING, 48);
    inner.reverse();
    pts.extend(inner);
    outline(pts)
}

/// The computed 2x2 twill on an `n` px tile ([`TWILL_TOWS`] tows a side): the tows' relief as
/// grey (the restyle's source) and, in the same layout, their direction (R = cos·0.5+0.5,
/// G = sin·0.5+0.5, y down; the resin gaps 0.5, 0.5), which `mat::forged` reads.
fn twill(n: usize) -> (img::Img, img::Img) {
    let t = n as f32 / TWILL_TOWS as f32;
    // A filament every 2 px of the 1024 px source.
    let fil = (n as f32 / 512.0).max(1.0);
    let hash = |i: u32| -> f32 {
        let mut h = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        (h & 0xFFFF) as f32 / 65535.0
    };
    let smooth = |e0: f32, e1: f32, v: f32| {
        let k = ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let cell = |x: usize, y: usize| {
        let (fx, fy) = (x as f32 / t, y as f32 / t);
        let (u, v) = (fx.floor() as i64, fy.floor() as i64);
        // Matches the procedural twill (`mat_carbon`): 1 = a tow running across, x.
        let across = (u + v).rem_euclid(4) < 2;
        let cross = if across { fy.fract() } else { fx.fract() };
        let line = if across { y } else { x } as f32 / fil;
        (across, cross, line)
    };
    let grey = img::Img::from_fn(n, n, 3, |x, y| {
        let (across, cross, line) = cell(x, y);
        let bulge = (std::f32::consts::PI * cross).sin().powf(0.8);
        let gap = smooth(0.0, 0.1, cross) * smooth(1.0, 0.9, cross);
        let streak = 0.8 + 0.2 * hash(line as u32);
        let dim = if across { 1.0 } else { 0.62 };
        let k = gap * (0.3 + 0.7 * bulge) * streak * dim;
        let v = TWILL_LEVELS[0] + (TWILL_LEVELS[1] - TWILL_LEVELS[0]) * k;
        [v, v, v, 1.0]
    });
    let dir = img::Img::from_fn(n, n, 3, |x, y| {
        let (across, cross, _) = cell(x, y);
        let len = smooth(0.0, 0.12, cross) * smooth(1.0, 0.88, cross);
        if across {
            [0.5 + 0.5 * len, 0.5, 0.5, 1.0]
        } else {
            [0.5, 0.5 + 0.5 * len, 0.5, 1.0]
        }
    });
    (grey, dir)
}

/// `src`'s luminance stretched between its 1st and 99th percentiles, so the tows span the
/// material's whole colour, sparkle and roughness range.
fn stretched(src: &img::Img) -> img::Img {
    let lum = |x: usize, y: usize| {
        let c = src.c.min(3);
        (0..c).map(|ch| src.get(x, y, ch)).sum::<f32>() / c as f32
    };
    let mut sample: Vec<f32> = (0..src.h)
        .step_by(4)
        .flat_map(|y| (0..src.w).step_by(4).map(move |x| (x, y)))
        .map(|(x, y)| lum(x, y))
        .collect();
    sample.sort_by(f32::total_cmp);
    let at = |q: f32| sample[((sample.len() - 1) as f32 * q) as usize];
    let (lo, hi) = (at(0.01), at(0.99));
    let span = (hi - lo).max(1.0 / 1023.0);
    img::Img::from_fn(src.w, src.h, 3, |x, y| {
        let v = ((lum(x, y) - lo) / span).clamp(0.0, 1.0);
        [v, v, v, 1.0]
    })
}

/// The hub's textures: the computed weave restyled by ComfyUI (cached), stretched, and the
/// direction map; written to `dir`. Returns them and the ComfyUI master's path.
fn hub_textures(ctx: &Ctx, dir: &std::path::Path) -> Result<(HubTex, std::path::PathBuf)> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let (src, _) = twill(TWILL_SRC);
    let master = texture::restyle_texture(&ctx.paths, &src, &TWILL, TWILL_DENOISE, TWILL_SIZE, dir)?;
    let texture = dir.join("koenigsegg_gyro_hub_twill_levels.png");
    img::save_png(&stretched(&img::load(&master)?), &texture, true, true)?;
    let (_, d) = twill(TWILL_SIZE);
    let direction = dir.join("koenigsegg_gyro_hub_twill_direction.png");
    img::save_png(&d, &direction, true, false)?;
    Ok((HubTex { texture, direction }, master))
}

/// The level plate: the G-meter's housing, bezel, face, pivot boss and cradle lug.
fn plate_scene() -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("koenigsegg_plate_cockpit", fr);
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let (c, r) = (g::GC, g::GR);
    sc.add(Part::extrude("lug", lug(), 0.0, 6.0, 1.6, m::body()));
    sc.add(Part::ring("housing", c, 0.0, r - 1.0, r + 7.0, 8.0, m::knurl()));
    let spec = BezelSpec {
        r_in: r * 0.86,
        r_out: r + 1.0,
        height: 10.0,
        drop: 2.0,
        chamfer_in: 2.5,
        chamfer_out: 2.0,
        fillet: 0.8,
        step: 0.0,
    };
    sc.add(Part::bezel(
        "bezel",
        c,
        0.0,
        spec,
        [
            m::chrome(),
            mat::spun([0.05, 0.052, 0.056]).named("bezel_top"),
            m::wall(),
            m::chrome(),
        ],
    ));
    sc.add(Part::face("face", c, 4.0, r * 0.86, m::face()));
    // The pendulum's pivot boss (the kit draws the arm and bob over it).
    sc.add(Part::dome(
        "pivot",
        [c[0], c[1] - r * 0.28],
        4.2,
        5.0,
        2.0,
        0.8,
        [m::chrome(), m::chrome()],
    ));
    sc
}

/// The frame sprite: a square ortho frame round the pivot at the origin, big enough for the
/// frame turned +-4 degrees.
fn frame_parts(hub: Option<&HubTex>) -> Vec<Part> {
    use g::*;
    vec![
        // The hub stands in front of the frame's lower border, as the real screen's lower edge
        // sits behind the hub's chrome ring.
        Part::extrude("hub", hub_face(), -4.0, 18.0, 2.0, m::hub(hub)),
        Part::extrude("hub_ring", hub_ring(), -4.0, 19.0, 1.2, m::chrome()),
        Part::extrude(
            "post",
            Outline::rrect(0.0, PDY, PW, PH, 5.0, 4),
            -32.0,
            8.0,
            1.5,
            m::body(),
        ),
        Part::extrude(
            "post_edge",
            Outline::rrect(0.0, PDY, PW + 4.0, PH + 4.0, 7.0, 4),
            -33.0,
            8.5,
            1.8,
            m::chrome(),
        ),
        Part::extrude(
            "frame_edge",
            Outline::rrect(0.0, BDY, BW + 12.0, BH + 12.0, BR + 6.0, 8),
            -30.0,
            15.0,
            5.0,
            m::chrome(),
        ),
        Part::extrude(
            "frame",
            Outline::rrect(0.0, BDY, BW, BH, BR, 8),
            -19.0,
            30.0,
            24.0,
            m::body(),
        ),
        Part::extrude(
            "screen_lip",
            Outline::rrect(0.0, 0.0, W + 10.0, H + 10.0, SR + 5.0, 6),
            11.0,
            0.8,
            0.4,
            mat::spun([0.04, 0.042, 0.046]).named("screen_lip"),
        ),
        Part::extrude(
            "screen",
            Outline::rrect(0.0, 0.0, W, H, SR, 6),
            11.0,
            1.0,
            0.0,
            m::recess(),
        ),
    ]
}

/// The frame sprite's side: twice the farthest corner from the pivot, plus a margin.
fn frame_size() -> f32 {
    use g::*;
    let hx = BW * 0.5 + 5.0;
    let far_y = (BDY + BH * 0.5 + 5.0)
        .max(PDY + PH * 0.5 + 2.0)
        .max((BDY - BH * 0.5 - 5.0).abs());
    2.0 * (hx.hypot(far_y) + 8.0)
}

fn keep(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    file: &str,
    what: &str,
    rows: &mut Vec<String>,
    post: impl Fn(&mut img::Img),
) -> Result<()> {
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::load(path)?.to_channels(4);
        // Static parts roll their baked highlights off from 0.1 to under 0.195 (0.2 after 8-bit rounding), so every glint's own p95 stays
        // at or under 0.2 and the peak well under 0.35 (Lead · Design, 2026-12-15).
        img::cap_highlights(&mut im, 0.1, 0.195);
        post(&mut im);
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1, highlights rolled off under 0.2) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0),
        ));
    }
    Ok(())
}

/// The hub runs on below the envelope's floor: its alpha fades over the last 14 px above the
/// chord, so the cut never shows as a sliced disc when the frame turns. The sprite is 1:1 with
/// the pivot at its centre; nothing else of the frame reaches below the frame edge (y 230).
fn fade_hub_chord(im: &mut img::Img) {
    let half = im.h as f32 * 0.5;
    for py in 0..im.h {
        let y = py as f32 + 0.5 - half;
        let k = ((g::HUB_BOT - y) / 14.0).clamp(0.0, 1.0);
        if k < 1.0 {
            let a = k * k * (3.0 - 2.0 * k);
            for px in 0..im.w {
                let v = im.get(px, py, 3) * a;
                im.set(px, py, 3, v);
            }
        }
    }
}

/// Builds the set: the level G-meter plate and the turning frame sprite.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("koenigsegg_gyro")?;
    let mut rows = Vec::new();
    let plate = plate_scene();
    println!("  blender G-meter plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep(
        ctx,
        &plate,
        &out,
        "plate_cockpit",
        "the level cockpit plate: the G-meter's knurled steel housing, polished bezel, dark olive face, pivot boss and the cradle lug to the frame's left flank",
        &mut rows,
        |_| {},
    )?;
    // ComfyUI before Blender (AGENTS rule 14): the hub's twill feeds the frame sprite.
    let (hub, master) = hub_textures(ctx, &scratch.join("textures"))?;
    rows.push(format!(
        "| (no runtime file: rendered into `frame_*.png`) | seamless 2x2 twill, colour | {s}x{s} | master | comfyui:hero::texture::restyle_texture (SDXL base 1.0 + refiner, img2img denoise {TWILL_DENOISE} over a computed 2x2 twill of {TWILL_TOWS} tows a side with ControlNet canny 0.55, half-offset seam repaint, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\"; master `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\comfyui\\{file}` | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the gloss carbon-twill hub under the post (RESEARCH R5): levels stretched (1st to 99th percentile), tiled at {TWILL_TILE} px (3K tows, {TOW_PX} px), with a computed tow-direction map on the same tile |",
        s = TWILL_SIZE,
        seed = TWILL.seed,
        prompt = TWILL.prompt.split_whitespace().collect::<Vec<_>>().join(" "),
        file = master
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default(),
    ));
    let mut sc = Scene::new("koenigsegg_frame", Frame::square(0.0, 0.0, frame_size()));
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    for p in frame_parts(Some(&hub)) {
        sc.add(p);
    }
    println!("  blender sprite frame");
    let out = sc.render(&ctx.paths, &scratch.join("frame"))?;
    keep(
        ctx,
        &sc,
        &out,
        "frame",
        "the SmartCluster frame (turns with the wheel): black chrome body with a 24 px rounded shoulder whose reflected band moves with the key (v1.5, asset check 1), a 6 px polished bright-metal chamfer band round it, a turned lip round the screen, the screen's black recess, the post, and the gloss carbon-twill hub (the ComfyUI twill above) with its chrome ring in front of the frame's lower border, faded out over its last 14 px above the envelope's floor; pivot at the cluster centre",
        &mut rows,
        fade_hub_chord,
    )?;
    let mut md = String::from(
        "# KoenigseggGyro assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro` (recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`, from board v3, the Jesko SmartCluster). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px) and holds the level G-meter hardware; the frame sprite is a square frame with the pivot at the cluster centre (local (0, -23)), turned by the cluster with the frame angle. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, frame sprite, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_g_meter_and_lug_fit_the_envelope() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        let (c, r) = (g::GC, g::GR + 7.0);
        assert!(c[0] - r > ex && c[1] - r > ey && c[1] + r < ey + eh, "{c:?}");
        let (x0, y0, x1, y1) = lug().bounds();
        assert!(lug().area() > 0.0);
        assert!(x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh);
        // The lug reaches the frame's left flank (board v3: the cradle ties the meter to the cluster).
        assert!((-g::BW * 0.5 - 30.0..-g::BW * 0.5 + 5.0).contains(&x1), "{x1}");
    }

    #[test]
    fn the_turned_frame_stays_in_the_envelope_and_in_its_sprite() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        let half = frame_size() * 0.5;
        let (s, co) = 4.0_f32.to_radians().sin_cos();
        for p in frame_parts(None) {
            if let crate::hero::part::Shape::Extrude { outline, .. } = &p.shape {
                for q in &outline.points {
                    for sg in [-1.0_f32, 1.0] {
                        let (x, y) = (q[0] * co - q[1] * s * sg, q[0] * s * sg + q[1] * co);
                        assert!(x.abs() < half && y.abs() < half, "{} {x} {y}", p.name);
                        // The cluster centre (the frame's pivot) is local (0, 1812 - 1835).
                        let (ax, ay) = (x, y + 1812.0 - 1835.0);
                        assert!(
                            ax > ex && ay > ey && ax < ex + ew && ay < ey + eh,
                            "{} {ax} {ay}",
                            p.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_scene_and_sprite_are_complete() {
        assert!(plate_scene().parts.len() >= 5);
        assert_eq!(frame_parts(None).len(), 8);
        assert!(frame_size() > g::BW);
    }

    #[test]
    fn the_hub_sits_under_the_screen_and_in_front_of_the_frame_border() {
        // The arc's top clears the screen's lip and covers the frame's lower border.
        const _: () = assert!(g::HUB_TOP > g::H * 0.5 + 5.0 && g::HUB_TOP < g::BDY + g::BH * 0.5);
        let r = g::hub_r();
        // The chord's ends lie on the circle.
        let cy = g::HUB_TOP + r;
        assert!((g::HUB_HALF.hypot(cy - g::HUB_BOT) - r).abs() < 1e-3);
        assert!(hub_face().area() > 0.0 && hub_ring().area() > 0.0);
        // The ring's band is HUB_RING wide at the top.
        let (_, y0, _, _) = hub_ring().bounds();
        assert!((y0 - g::HUB_TOP).abs() < 0.5, "{y0}");
    }

    #[test]
    fn the_twill_repeats_on_its_tile_and_its_half_roll() {
        let n = 256;
        let (grey, dir) = twill(n);
        // 2x2 twill: the weave repeats every 4 tows, so the seam pass's half-tile roll of the
        // restyled tile keeps the weave on the direction map's phase (only the grey's random
        // filament streaks differ, and the seam pass repaints those).
        for y in (0..n).step_by(7) {
            for x in (0..n).step_by(5) {
                let (hx, hy) = ((x + n / 2) % n, (y + n / 2) % n);
                assert!((dir.get(x, y, 0) - dir.get(hx, hy, 0)).abs() < 1e-6);
                assert!((dir.get(x, y, 1) - dir.get(hx, hy, 1)).abs() < 1e-6);
            }
        }
        // The across tows are brighter than the tows that run down (the diagonal reads).
        let mean = |ch_across: bool| {
            let v: Vec<f32> = (0..n)
                .flat_map(|y| (0..n).map(move |x| (x, y)))
                .filter(|&(x, y)| (dir.get(x, y, 0) > 0.9) == ch_across && dir.get(x, y, 0).max(dir.get(x, y, 1)) > 0.9)
                .map(|(x, y)| grey.get(x, y, 0))
                .collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        assert!(mean(true) > mean(false) * 1.3, "{} {}", mean(true), mean(false));
        // Both tow directions are present, and every tow keeps a resin gap at its edges.
        let across = (0..n).filter(|&x| dir.get(x, 3, 0) > 0.75).count();
        let down = (0..n).filter(|&x| dir.get(x, 3, 1) > 0.75).count();
        assert!(across > n / 4 && down > n / 4, "{across} {down}");
        assert!(dir.get(5, 0, 0) <= 0.51 && dir.get(5, 0, 1) <= 0.51);
    }
}
