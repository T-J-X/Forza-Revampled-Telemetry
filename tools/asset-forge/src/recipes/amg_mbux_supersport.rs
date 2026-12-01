//! AmgMbuxSupersport's bespoke assets (`assets/clusters/amg_mbux_supersport/`, ledger
//! `assets/clusters/amg_mbux_supersport/ASSETS.md`), for the AMG Supersport tunnel of the
//! second-generation MBUX driver display:
//!
//! - **Hills (ComfyUI, SDXL + 4x-UltraSharp):** a wide blue-hour panorama of low, layered
//!   mountain ridges (landscape only: no display words in the prompt, `KPR9`). The recipe keeps
//!   the ridge layers, screens them into the display's dotted halftone and cuts one sprite per
//!   side of the tunnel, at 1:1 in local 4K px. The cluster tints them with the palette and
//!   lights them with the engine's load. They are the real display's hills behind both rev
//!   scales; dusk clouds belong to `AmgMbuxSuperscreen` and are not drawn here.
//! - **Tunnel relief (Blender, Cycles, the hero library):** the tunnel's hardware as a relief
//!   registered pixel-exact on the cockpit envelope: two anodised wall panels from the mesh to the
//!   frame, thirteen raised machined ribs (eleven, plus a wider one at the mesh and at the frame),
//!   the polished frame rim, the floor panel with its lane
//!   rails, and the two dark rails the torque and power arcs run on. Rendered neutral grey at
//!   three key azimuths (the virtual light's swing) so the cluster tints it with the palette's
//!   tunnel colour and crossfades the lights by lateral G.
//!
//! Every outline comes from the same numbers as the cluster's `Geom`
//! (`crates/fh6-clusters/src/clusters/amg_mbux_supersport/geom.rs`): the vanishing point, the mesh,
//! frame and arc radii, the floor ray and the top clip.
//!
//! `cargo run --release -p asset-forge -- --lane cloud --masters amg_mbux_supersport build --set amg_mbux_supersport`.
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::Outline;
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_supersport";

// The cluster's geometry (local 4K px round the cockpit anchor, y down; `Geom` in geom.rs).
/// Vanishing point.
const VP: [f32; 2] = [0.0, -20.0];
/// Mesh (the tunnel's far end) radius.
const R_MESH: f32 = 195.0;
/// Frame (the outer ring) radius.
const R_FRAME: f32 = 590.0;
/// Torque and power arc radius.
const R_ARC: f32 = 640.0;
/// Floor ray, degrees below the horizontal.
const FLOOR_DEG: f32 = 17.4;
/// Top clip of the tunnel (local y).
const CLIP_TOP: f32 = -300.0;
/// The floor's front edge (local y) and the sag of its curve.
const FLOOR_FRONT: f32 = 145.0;
const FLOOR_SAG: f32 = 8.0;
/// Torque and power arcs: from the top tip to the zero, degrees (− above the horizontal).
const ARC_TOP_DEG: f32 = -24.0;
const ARC_ZERO_DEG: f32 = 4.0;
/// Rib spacing: `0..=RIBS` builds `RIBS + 1` ribs from the mesh to the frame.
const RIBS: usize = 12;
/// Lanes on the floor (rails), symmetric about the centre line.
const LANES: i32 = 3;

/// Render scale of the masters (the runtime plate is 1:1).
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples for the beauty passes.
const SAMPLES: u32 = 256;

/// The hills: a landscape panorama only (SDXL draws what the prompt names).
const HILLS_PROMPT: &str = "wide panoramic landscape photograph of low layered mountain ridges at blue hour, rolling hills receding into soft haze, dark silhouettes against a clear deep blue sky, minimal, calm, high detail, sharp ridge lines";
const HILLS_NEGATIVE: &str = "text, letters, numbers, digits, watermark, logo, frame, border, sun, moon, stars, clouds, buildings, houses, roads, trees, people, animals, vehicles, water, snow, lowres, blurry, jpeg artifacts";
const HILLS_SEED: u64 = 4908;
/// Panorama size before the 4x upscale (about one megapixel).
const HILLS_GEN: (u32, u32) = (1536, 640);
/// One side's hills sprite: local rect (x0, y0, w, h) on the left; the right is its mirror.
pub const HILLS_RECT: (f32, f32, f32, f32) = (-596.0, -152.0, 372.0, 170.0);
/// Halftone pitch of the hills (local px) and the dot radius range.
const HILLS_PITCH: f32 = 6.0;

/// A point at radius `r`, angle `deg` (0 = horizontal outwards, + = below) on side `sgn`.
fn at(r: f32, deg: f32, sgn: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [VP[0] + sgn * r * a.cos(), VP[1] + r * a.sin()]
}

/// The angle (degrees, − above) where the circle of radius `r` meets the top clip, or −90.
fn top_deg(r: f32) -> f32 {
    let s = ((VP[1] - CLIP_TOP) / r).min(1.0);
    -s.asin().to_degrees()
}

/// An outline with positive screen area (clockwise on screen), as the hero library wants.
fn outline(mut points: Vec<[f32; 2]>) -> Outline {
    let o = Outline { points: points.clone() };
    if o.area() < 0.0 {
        points.reverse();
    }
    Outline { points }
}

/// A band of half-width `hw` along the arc of radius `r` from `a0` to `a1` degrees on side `sgn`.
fn arc_band(r: f32, hw: f32, a0: f32, a1: f32, sgn: f32, n: usize) -> Outline {
    let mut pts = Vec::with_capacity(2 * n + 2);
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        pts.push(at(r + hw, a, sgn));
    }
    for i in (0..=n).rev() {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        pts.push(at(r - hw, a, sgn));
    }
    outline(pts)
}

/// One side's wall panel: from the floor ray up the frame to the top clip, along the clip to the
/// centre line, down to the mesh and round the mesh back to the floor ray.
fn wall_panel(sgn: f32) -> Outline {
    let mut pts = Vec::new();
    let top = top_deg(R_FRAME);
    let n = 96;
    for i in 0..=n {
        let a = FLOOR_DEG + (top - FLOOR_DEG) * i as f32 / n as f32;
        pts.push(at(R_FRAME, a, sgn));
    }
    pts.push([VP[0] + sgn * 0.5, CLIP_TOP]);
    pts.push([VP[0] + sgn * 0.5, VP[1] - R_MESH]);
    let m = 64;
    for i in 0..=m {
        let a = -90.0 + (FLOOR_DEG + 90.0) * i as f32 / m as f32;
        pts.push(at(R_MESH, a, sgn));
    }
    outline(pts)
}

/// The floor: between the floor rays, from the mesh to the curved front edge.
fn floor_panel() -> Outline {
    let fx = (FLOOR_FRONT - VP[1]) / FLOOR_DEG.to_radians().tan();
    let mut pts = vec![at(R_MESH, FLOOR_DEG, -1.0), at(R_MESH, FLOOR_DEG, 1.0)];
    let n = 48;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let x = fx - 2.0 * fx * t;
        pts.push([x, FLOOR_FRONT + FLOOR_SAG * (1.0 - (x / fx).powi(2))]);
    }
    outline(pts)
}

/// A lane rail: a thin wedge from the mesh to the front edge at fraction `k` of the half-width.
fn lane_rail(k: f32) -> Outline {
    let fx = (FLOOR_FRONT - VP[1]) / FLOOR_DEG.to_radians().tan();
    let mesh = at(R_MESH, FLOOR_DEG, 1.0);
    let (x0, y0) = (k * mesh[0], mesh[1]);
    let x1 = k * fx;
    let y1 = FLOOR_FRONT + FLOOR_SAG * (1.0 - k * k);
    outline(vec![
        [x0 - 0.6, y0],
        [x0 + 0.6, y0],
        [x1 + 2.2, y1 - 1.0],
        [x1 - 2.2, y1 - 1.0],
    ])
}

/// The tunnel relief scene (neutral grey; the cluster tints it).
fn tunnel_scene() -> Scene {
    let mut s = Scene::new(
        "amg_mbux_supersport_tunnel",
        Frame::envelope(&frame::COCKPIT).scaled(MASTER_SCALE),
    );
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    let panel = mat::anodised([0.16, 0.16, 0.17]).named("sss_panel");
    let rib = mat::brushed(metal::ALUMINIUM).named("sss_rib");
    let rim = mat::polished(metal::ALUMINIUM).named("sss_rim");
    let floor = mat::anodised([0.30, 0.30, 0.31]).named("sss_floor");
    let rail = mat::polished(metal::NICKEL).named("sss_rail");
    let arc_rail = mat::anodised([0.08, 0.08, 0.085]).named("sss_arc_rail");
    for (side, sgn) in [("l", -1.0_f32), ("r", 1.0_f32)] {
        s.add(Part::extrude(
            &format!("wall_{side}"),
            wall_panel(sgn),
            0.0,
            2.0,
            1.2,
            panel.clone(),
        ));
        for i in 0..=RIBS {
            let r = R_MESH + (R_FRAME - R_MESH) * i as f32 / RIBS as f32;
            let hw = if i == 0 || i == RIBS { 2.4 } else { 1.5 };
            s.add(Part::extrude(
                &format!("rib_{side}_{i}"),
                arc_band(r, hw, FLOOR_DEG, top_deg(r + hw), sgn, 72),
                2.0,
                2.6,
                1.2,
                rib.clone(),
            ));
        }
        s.add(Part::extrude(
            &format!("rim_{side}"),
            arc_band(R_FRAME + 4.0, 5.0, FLOOR_DEG, top_deg(R_FRAME + 9.0), sgn, 96),
            2.0,
            6.0,
            2.4,
            rim.clone(),
        ));
        s.add(Part::extrude(
            &format!("arc_rail_{side}"),
            arc_band(R_ARC, 3.0, ARC_ZERO_DEG, ARC_TOP_DEG, sgn, 64),
            0.0,
            3.0,
            1.4,
            arc_rail.clone(),
        ));
    }
    s.add(Part::extrude("floor", floor_panel(), 0.0, 2.2, 1.0, floor));
    for i in -LANES..=LANES {
        let k = i as f32 / (LANES as f32 + 0.5);
        s.add(Part::extrude(
            &format!("lane_{i}"),
            lane_rail(k),
            2.2,
            1.2,
            0.5,
            rail.clone(),
        ));
    }
    s
}

/// Runs the SDXL panorama, cached in `scratch` by its fingerprint, and returns the raw image.
fn sdxl_cached(ctx: &Ctx, scratch: &Path) -> Result<Img> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        HILLS_PROMPT.as_bytes(),
        HILLS_NEGATIVE.as_bytes(),
        &HILLS_SEED.to_le_bytes(),
        &HILLS_GEN.0.to_le_bytes(),
        &HILLS_GEN.1.to_le_bytes(),
    ]);
    let raw_path = scratch.join("hills_raw.png");
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists() && std::fs::read_to_string(&raw_fp_path).is_ok_and(|s| s == gen_fp);
    if !cached {
        println!("  comfyui hills (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(HILLS_PROMPT));
        params.insert("negative".into(), json!(HILLS_NEGATIVE));
        params.insert("seed".into(), json!(HILLS_SEED));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.0));
        params.insert("width".into(), json!(HILLS_GEN.0));
        params.insert("height".into(), json!(HILLS_GEN.1));
        params.insert("prefix".into(), json!("fh6_amg_mbux_supersport_hills"));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    Ok(img::load(&raw_path)?.to_channels(3))
}

/// The panorama's darkness, 0 for the brightest sky and haze, 1 for the darkest ridge: luma,
/// softened by a quarter-size resample, normalised to its 2nd..98th percentile. Ridges are darker
/// than the haze between them, so each layer keeps its own edge.
fn darkness(raw: &Img) -> Img {
    let (w, h) = (raw.w, raw.h);
    let lum = Img::from_fn(w, h, 1, |x, y| {
        [
            img::luma(raw.get(x, y, 0), raw.get(x, y, 1), raw.get(x, y, 2)),
            0.0,
            0.0,
            0.0,
        ]
    });
    let soft = lum.resize(w / 4, h / 4, false).resize(w, h, false);
    let mut sorted = soft.data.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    Img::from_fn(w, h, 1, |x, y| {
        [(1.0 - (soft.get(x, y, 0) - lo) / span).clamp(0.0, 1.0), 0.0, 0.0, 0.0]
    })
}

/// Where the ridge band starts in the panorama (fraction of its height): just above the middle
/// ridges, so the sprite's top is haze and its ridges stand in it.
const HILLS_WINDOW_TOP: f32 = 0.22;
/// The window's width as a fraction of the panorama's width.
const HILLS_WINDOW_W: f32 = 0.42;

/// One side's hills at 1:1 (`HILLS_RECT`), from the window of `dark` that starts at fraction
/// `u0` of its width, as two sprites (white RGB, the picture in the alpha):
/// - the **mass**: the ridges' smooth silhouette (darkness), which the cluster draws as a dark
///   tint over the lit tunnel wall, as the real display's hills stand dark against its light;
/// - the **rim**: the light on each ridge's top edge (where darkness rises downwards) plus the
///   display's halftone dots inside the mass on a `HILLS_PITCH` grid, which the cluster adds in
///   the palette's light, lit by load.
///
/// Both fade in from the inner end (towards the vanishing point) and out at the bottom.
fn hills_sprites(dark: &Img, u0: f32, mirror: bool) -> (Img, Img) {
    let (sw, sh) = (HILLS_RECT.2.round() as usize, HILLS_RECT.3.round() as usize);
    let k = dark.w as f32 * HILLS_WINDOW_W / sw as f32;
    let x_off = u0 * dark.w as f32;
    let y_off = HILLS_WINDOW_TOP * dark.h as f32;
    let pitch = HILLS_PITCH;
    let src = |lx: f32, ly: f32| -> f32 {
        let sx = (x_off + lx * k).clamp(0.0, dark.w as f32 - 1.0);
        let sy = (y_off + ly * k).clamp(0.0, dark.h as f32 - 1.0);
        img::smoothstep(0.18, 0.75, dark.sample(sx, sy, 0, false))
    };
    // Faded on every side, so no edge of the sprite's rectangle ever shows on the wall.
    let fade = |lx: f32, ly: f32| -> f32 {
        let (u, v) = (lx / sw as f32, ly / sh as f32);
        img::smoothstep(0.0, 0.22, u)
            * (1.0 - img::smoothstep(0.86, 1.0, u))
            * img::smoothstep(0.0, 0.12, v)
            * (1.0 - img::smoothstep(0.80, 1.0, v))
    };
    let col = |x: usize| if mirror { sw - 1 - x } else { x } as f32 + 0.5;
    let mass = Img::from_fn(sw, sh, 4, |x, y| {
        let (lx, ly) = (col(x), y as f32 + 0.5);
        [
            1.0,
            1.0,
            1.0,
            (src(lx, ly) * fade(lx, ly) * img::smoothstep(0.02, 0.16, ly / sh as f32)).clamp(0.0, 1.0),
        ]
    });
    let rim = Img::from_fn(sw, sh, 4, |x, y| {
        let (lx, ly) = (col(x), y as f32 + 0.5);
        let d = src(lx, ly);
        let edge = ((d - src(lx, ly - 2.5)) * 3.0).clamp(0.0, 1.0);
        let cx = (lx / pitch).floor() * pitch + pitch * 0.5;
        let cy = (ly / pitch).floor() * pitch + pitch * 0.5;
        let dd = src(cx, cy);
        let r = pitch * 0.30 * dd.sqrt();
        let dist = ((lx - cx).powi(2) + (ly - cy).powi(2)).sqrt();
        // Dots only inside the ridges' mass, never over the haze between them.
        let dot = (r - dist + 0.5).clamp(0.0, 1.0) * 0.35 * dd * img::smoothstep(0.35, 0.7, dd);
        [1.0, 1.0, 1.0, (edge.max(dot) * fade(lx, ly)).clamp(0.0, 1.0)]
    });
    (mass, rim)
}

/// Builds the ComfyUI hills first, then the Blender tunnel relief, and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_mbux_supersport")?;
    let mut rows = Vec::new();

    // ComfyUI: the hills panorama, screened into halftone ridge sprites.
    let raw = sdxl_cached(ctx, &scratch)?;
    let dark = darkness(&raw);
    for (side, u0, mirror) in [("left", 0.04_f32, false), ("right", 0.54_f32, true)] {
        let (mass, rim) = hills_sprites(&dark, u0, mirror);
        for (kind, sprite, use_) in [
            (
                "hills",
                &mass,
                "the hills' dark silhouette over the lit wall, tinted near black by the palette",
            ),
            (
                "hills_rim",
                &rim,
                "the light on the ridge edges and the halftone dots, added in the palette's light and lit by load",
            ),
        ] {
            let name = format!("{kind}_{side}.png");
            let rel = format!("{DIR}/{name}");
            let bytes = img::save_png(sprite, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{name}` | white RGB, picture in alpha, 1:1 | {w}x{h} | {kb} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.0, {gw}x{gh}) seed={HILLS_SEED} prompt=\"{HILLS_PROMPT}\" → darkness (luma, 2..98th percentile), window x from {u0:.2} y from {HILLS_WINDOW_TOP} width {HILLS_WINDOW_W}, mirrored={mirror}, halftone pitch {HILLS_PITCH} px | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | {use_}; master `hills_raw.png` (Drive `amg_mbux_supersport/`) |",
                w = sprite.w,
                h = sprite.h,
                kb = bytes / 1024,
                gw = HILLS_GEN.0,
                gh = HILLS_GEN.1,
            ));
        }
    }
    if let Some(masters) = &ctx.paths.masters {
        let dst = masters.join("hills_raw.png");
        std::fs::copy(scratch.join("hills_raw.png"), &dst).map_err(|e| io_err(&dst, e))?;
    }

    // Blender: the tunnel relief at three key azimuths, masters at 2x, runtime at 1:1.
    let scene = tunnel_scene();
    let rendered = scene.render(&ctx.paths, &scratch.join("tunnel"))?;
    let env = Frame::envelope(&frame::COCKPIT);
    let (rw, rh) = (env.w.round() as usize, env.h.round() as usize);
    for (i, path) in rendered.beauty.iter().enumerate() {
        let master = img::load(path)?.to_channels(4);
        let runtime = master.resize(rw, rh, false);
        let name = format!("tunnel_{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&runtime, &ctx.abs(&rel), false, true)?;
        let az = if i == 0 {
            -135.0
        } else {
            scene.swing.get(i - 1).copied().unwrap_or(-135.0)
        };
        rows.push(format!(
            "| `{name}` | neutral grey, straight alpha, 1:1 cockpit envelope | {rw}x{rh} | {kb} KB | blender:hero (amg_mbux_supersport::tunnel_scene: anodised wall panels, {ribs} brushed ribs + 2 end ribs, polished rim, anodised floor, {lanes} polished lane rails, torque/power arc rails; vp={vp:?} r_mesh={R_MESH} r_frame={R_FRAME} r_arc={R_ARC} floor={FLOOR_DEG}° clip={CLIP_TOP}) key {az}° samples={SAMPLES} at {MASTER_SCALE}x, resized to 1:1 | MIT (asset-forge) | the tunnel hardware, tinted by the palette's tunnel colour, crossfaded by lateral G; master `beauty_{i}.png` at {MASTER_SCALE}x (Drive) |",
            kb = bytes / 1024,
            ribs = RIBS - 1,
            lanes = 2 * LANES + 1,
            vp = VP,
        ));
    }
    if let Some(ao) = &rendered.ao {
        let runtime = img::load(ao)?.resize(rw, rh, false);
        let rel = format!("{DIR}/tunnel_ao.png");
        let bytes = img::save_png(&runtime, &ctx.abs(&rel), false, false)?;
        rows.push(format!(
            "| `tunnel_ao.png` | ambient occlusion, grey + alpha, 1:1 | {rw}x{rh} | {} KB | blender:hero (same scene) AO pass | MIT (asset-forge) | contact shadow under the live dots and scales |",
            bytes / 1024
        ));
    }

    let mut md = String::from(
        "# AmgMbuxSupersport assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane cloud --masters amg_mbux_supersport build --set amg_mbux_supersport` (recipe `tools/asset-forge/src/recipes/amg_mbux_supersport.rs`). The cluster draws a procedural fallback for each when the file is missing. The prebuilt kit in `prebuild/` has its own manifest.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let count = rows.len();
    for r in rows {
        let _ = writeln!(md, "{r}");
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
    fn outlines_are_clockwise_on_screen_and_inside_the_envelope() {
        let env = Frame::envelope(&frame::COCKPIT);
        let mut all = vec![wall_panel(-1.0), wall_panel(1.0), floor_panel(), lane_rail(0.5)];
        all.push(arc_band(R_ARC, 3.0, ARC_ZERO_DEG, ARC_TOP_DEG, -1.0, 64));
        all.push(arc_band(R_FRAME + 4.0, 5.0, FLOOR_DEG, top_deg(R_FRAME + 9.0), 1.0, 96));
        for o in &all {
            assert!(o.area() > 0.0);
            let (x0, y0, x1, y1) = o.bounds();
            assert!(x0 >= env.x && x1 <= env.x + env.w, "{x0}..{x1}");
            assert!(y0 >= env.y && y1 <= env.y + env.h, "{y0}..{y1}");
        }
    }

    #[test]
    fn hills_rect_is_inside_the_frame_and_the_envelope() {
        let (x0, y0, w, h) = HILLS_RECT;
        assert!(x0 >= -720.0 && x0 + w <= -R_MESH);
        assert!(y0 >= CLIP_TOP && y0 + h <= FLOOR_FRONT);
    }
}
