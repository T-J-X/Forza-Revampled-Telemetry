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
//!   tunnel colour and mixes the lights by lateral G. The three renders and the tunnel's shade
//!   ship as one picture ([`pack_tunnel`]), which the cluster draws in one fill.
//!
//! Every outline comes from the same numbers as the cluster's `Geom`
//! (`crates/fh6-clusters/src/clusters/amg_mbux_supersport/geom.rs`): the vanishing point, the mesh,
//! frame and arc radii, the floor ray and the top clip.
//!
//! `cargo run --release -p asset-forge -- --masters amg_mbux_supersport build --set amg_mbux_supersport`;
//! with `--only tunnel` it packs the tunnel's picture again from its finished masters.
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::Outline;
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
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

/// How the tunnel falls into shadow towards the vanishing point and stays lit at the frame (board
/// v4: night at the centre, royal blue, then the bright frame): the share of its light a part
/// keeps, by its distance from the vanishing point as a share of the frame's radius.
const SHADE: [(f32, f32); 5] = [(0.0, 0.15), (0.42, 0.2), (0.7, 0.5), (0.9, 0.9), (1.0, 1.0)];
/// The tunnel's runtime picture ([`pack_tunnel`]).
const TUNNEL: &str = "tunnel.png";
/// The folder of the tunnel's masters, inside the dash's masters folder.
const TUNNEL_MASTERS: &str = "hero_amg_mbux_supersport_tunnel";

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
/// `u0` of its width, as one sprite (white RGB, the picture in the alpha): the ridges' smooth
/// silhouette (darkness), which the cluster fills in the palette's light, lifted by load (the real
/// display's hills are filled shapes; a ridge-line sprite read as a line trace and was dropped).
///
/// It fades in from the inner end (towards the vanishing point) and out at the bottom.
fn hills_sprite(dark: &Img, u0: f32, mirror: bool) -> Img {
    let (sw, sh) = (HILLS_RECT.2.round() as usize, HILLS_RECT.3.round() as usize);
    let k = dark.w as f32 * HILLS_WINDOW_W / sw as f32;
    let x_off = u0 * dark.w as f32;
    let y_off = HILLS_WINDOW_TOP * dark.h as f32;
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
    Img::from_fn(sw, sh, 4, |x, y| {
        let (lx, ly) = (col(x), y as f32 + 0.5);
        [
            1.0,
            1.0,
            1.0,
            (src(lx, ly) * fade(lx, ly) * img::smoothstep(0.02, 0.16, ly / sh as f32)).clamp(0.0, 1.0),
        ]
    })
}

/// The share of its light the tunnel keeps at `t` of the frame's radius ([`SHADE`]).
fn shade_at(t: f32) -> f32 {
    let mut last = SHADE[0];
    for next in SHADE {
        if t <= next.0 {
            let span = next.0 - last.0;
            return if span > 1e-6 {
                last.1 + (next.1 - last.1) * (t - last.0) / span
            } else {
                next.1
            };
        }
        last = next;
    }
    last.1
}

/// Packs the relief's three renders (`keys`: the key at rest, swung left, swung right) into the one
/// picture the cluster draws: each a grey render in its own colour channel (red: swung left, green:
/// at rest, blue: swung right), which the kit mixes in one fill (`fh6_kit::Relight`), with the
/// tunnel's shade in it ([`SHADE`]). As two pictures and a shade over them the tunnel took three
/// fills of its whole size, 0.2 ms of every frame at 4K.
fn pack_tunnel(keys: [&Img; 3]) -> Img {
    let [rest, left, right] = keys;
    let env = Frame::envelope(&frame::COCKPIT);
    let (sx, sy) = (env.w / rest.w as f32, env.h / rest.h as f32);
    Img::from_fn(rest.w, rest.h, 4, |x, y| {
        let from_vp = (
            env.x + (x as f32 + 0.5) * sx - VP[0],
            env.y + (y as f32 + 0.5) * sy - VP[1],
        );
        let shade = shade_at(from_vp.0.hypot(from_vp.1) / R_FRAME);
        let grey = |k: &Img| img::srgb_encode(shade * img::luma(k.get(x, y, 0), k.get(x, y, 1), k.get(x, y, 2)));
        [grey(left), grey(rest), grey(right), rest.get(x, y, 3)]
    })
}

/// The ComfyUI hills panorama, screened into filled ridge silhouettes; returns the ledger rows.
fn build_hills(ctx: &mut Ctx, scratch: &Path) -> Result<Vec<String>> {
    let mut rows = Vec::new();
    let raw = sdxl_cached(ctx, scratch)?;
    let dark = darkness(&raw);
    for (side, u0, mirror) in [("left", 0.04_f32, false), ("right", 0.54_f32, true)] {
        let sprite = hills_sprite(&dark, u0, mirror);
        let name = format!("hills_{side}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&sprite, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | white RGB, picture in alpha, 1:1 | {w}x{h} | {kb} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.0, {gw}x{gh}) seed={HILLS_SEED} prompt=\"{HILLS_PROMPT}\" → darkness (luma, 2..98th percentile), window x from {u0:.2} y from {HILLS_WINDOW_TOP} width {HILLS_WINDOW_W}, mirrored={mirror} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the hills' filled silhouettes in the lit wall, in the palette's light and lifted by load; master `hills_raw.png` (Drive `amg_mbux_supersport/`) |",
            w = sprite.w,
            h = sprite.h,
            kb = bytes / 1024,
            gw = HILLS_GEN.0,
            gh = HILLS_GEN.1,
        ));
    }
    if let Some(masters) = &ctx.paths.masters {
        let dst = masters.join("hills_raw.png");
        std::fs::copy(scratch.join("hills_raw.png"), &dst).map_err(|e| io_err(&dst, e))?;
    }

    Ok(rows)
}

/// Packs and writes the tunnel's runtime picture from the three `beauty` masters; returns its
/// ledger row.
fn build_tunnel(ctx: &Ctx, beauty: &[PathBuf]) -> Result<String> {
    let env = Frame::envelope(&frame::COCKPIT);
    let (rw, rh) = (env.w.round() as usize, env.h.round() as usize);
    let keys = beauty
        .iter()
        .map(|path| Ok(img::load(path)?.to_channels(4).resize(rw, rh, false)))
        .collect::<Result<Vec<Img>>>()?;
    let [rest, left, right] = keys.as_slice() else {
        return Err(tool_err(
            "blender",
            format!("the tunnel has {} renders, not 3", keys.len()),
        ));
    };
    let bytes = img::save_png(
        &pack_tunnel([rest, left, right]),
        &ctx.abs(&format!("{DIR}/{TUNNEL}")),
        false,
        true,
    )?;
    // The AO pass stays with the masters only: the beauty plates already carry their
    // occlusion, and the cluster never loaded a runtime copy (closing review, F37/F38).
    Ok(format!(
        "| `{TUNNEL}` | three neutral grey renders in the colour channels (red: key swung left, green: at rest, blue: swung right), the tunnel's shade in them, straight alpha, 1:1 cockpit envelope | {rw}x{rh} | {kb} KB | blender:hero (amg_mbux_supersport::tunnel_scene: anodised wall panels, {ribs} brushed ribs + 2 end ribs, polished rim, anodised floor, {lanes} polished lane rails, torque/power arc rails; vp={vp:?} r_mesh={R_MESH} r_frame={R_FRAME} r_arc={R_ARC} floor={FLOOR_DEG}° clip={CLIP_TOP}) keys -160°, -135°, -110° samples={SAMPLES} at {MASTER_SCALE}x, resized to 1:1, luminance, times the shade {SHADE:?} | MIT (asset-forge) | the tunnel hardware, tinted by the palette's tunnel colour, its light mixed by lateral G in one fill; masters `beauty_0.png` (at rest), `beauty_1.png`, `beauty_2.png` at {MASTER_SCALE}x (Drive) |",
        kb = bytes / 1024,
        ribs = RIBS - 1,
        lanes = 2 * LANES + 1,
        vp = VP,
    ))
}

/// Writes the cluster's ledger: this build's rows, then the old rows of files it did not make.
fn write_ledger(ctx: &Ctx, rows: &[String]) -> Result<()> {
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    let name = |r: &str| r.split('`').nth(1).map(str::to_owned);
    let made: Vec<String> = rows.iter().filter_map(|r| name(r)).collect();
    let old = std::fs::read_to_string(&ledger).unwrap_or_default();
    let kept = old
        .lines()
        .filter(|l| l.starts_with("| `"))
        .filter(|l| name(l).is_some_and(|n| !made.contains(&n) && ctx.abs(&format!("{DIR}/{n}")).is_file()))
        .map(str::to_owned);
    let mut md = String::from(
        "# AmgMbuxSupersport assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_mbux_supersport build --set amg_mbux_supersport` (recipe `tools/asset-forge/src/recipes/amg_mbux_supersport.rs`; `--only tunnel` packs `tunnel.png` again from its finished masters). The cluster draws a procedural fallback for each when the file is missing. The prebuilt kit in `prebuild/` has its own manifest.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let mut count = 0;
    for r in kept.chain(rows.iter().cloned()) {
        let _ = writeln!(md, "{r}");
        count += 1;
    }
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ ({count} files + ASSETS.md)");
    Ok(())
}

/// Builds the ComfyUI hills first, then the Blender tunnel relief (masters at 2x, the runtime
/// picture at 1:1), and writes the cluster's ledger. With `--only tunnel` it packs the tunnel's
/// picture from the masters of an earlier render (`--masters`), without ComfyUI or Blender.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows = Vec::new();
    let beauty = if ctx.only.as_deref() == Some("tunnel") {
        let masters = ctx.paths.masters.as_ref().ok_or_else(|| {
            ForgeError::Usage("--only tunnel packs finished masters: name their folder with --masters".into())
        })?;
        (0..3)
            .map(|i| masters.join(TUNNEL_MASTERS).join(format!("beauty_{i}.png")))
            .collect()
    } else {
        let scratch = ctx.scratch("amg_mbux_supersport")?;
        rows = build_hills(ctx, &scratch)?;
        tunnel_scene().render(&ctx.paths, &scratch.join("tunnel"))?.beauty
    };
    rows.push(build_tunnel(ctx, &beauty)?);
    write_ledger(ctx, &rows)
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
    fn the_tunnels_three_keys_and_its_shade_ship_as_one_picture() {
        let grey = |v: f32| Img::from_fn(144, 56, 4, |_, y| [v, v, v, if y < 28 { 1.0 } else { 0.0 }]);
        let one = pack_tunnel([&grey(0.5), &grey(0.8), &grey(0.2)]);
        let close = |a: f32, b: f32| assert!((a - b).abs() < 0.004, "{a} is not {b}");
        // Ten local px per texel here: the frame stands 59 texels left of the vanishing point.
        for (ch, key) in [(0, 0.8), (1, 0.5), (2, 0.2)] {
            close(one.get(12, 27, ch), key);
            let (at, r) = (
                one.get(60, 27, ch),
                ((60.5_f32 - 72.0).powi(2) + (27.5_f32 - 30.0).powi(2)).sqrt(),
            );
            close(at, img::srgb_encode(shade_at(r / 59.0) * img::srgb_decode(key)));
            assert!(at < 0.5 * key, "the tunnel's end lies in the shade: {at}");
        }
        assert!(
            one.get(12, 27, 3) > 0.999 && one.get(12, 28, 3) < 0.001,
            "the relief keeps its outline"
        );
    }

    #[test]
    fn hills_rect_is_inside_the_frame_and_the_envelope() {
        let (x0, y0, w, h) = HILLS_RECT;
        assert!(x0 >= -720.0 && x0 + w <= -R_MESH);
        assert!(y0 >= CLIP_TOP && y0 + h <= FLOOR_FRONT);
    }
}
