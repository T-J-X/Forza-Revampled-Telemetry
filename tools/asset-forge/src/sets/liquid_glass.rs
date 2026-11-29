//! The Liquid Glass cluster's own assets (`assets/clusters/liquid_glass/`), extras to the kit's
//! real-time optics, never a replacement for them:
//! - **Blender:** `reflect_cockpit.png` and `reflect_hood.png`, the cluster's exact glass body
//!   (capsule, gear bubble and pendant drop, smooth-merged like `Shape::Merge`) photographed by
//!   Cycles in a dark studio: the fixed softboxes' reflections in its flat top and rounded rim,
//!   and their refraction and dispersion through the bevel (`recipes::liquid_glass::REFLECTION`).
//!   The kit draws it additively over the glass; its own light, which moves with G, adds the
//!   moving highlight.
//! - **ComfyUI:** `env_sapphire.png`, a dark sapphire studio environment the glass lenses
//!   (SDXL base 1.0 + 4x-UltraSharp, `workflows/sdxl_plate.json`).
//!
//! The geometry here mirrors the `Geom` tables in `crates/fh6-clusters/src/clusters/
//! liquid_glass/mod.rs` (`COCKPIT`, `HOOD`: capsule, bubble, drop, origin and `plate_frame`).
use crate::comfy::{self, Comfy};
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::procedural as pr;
use crate::{blender, recipes};
use serde_json::{json, Map, Value};
use std::time::Duration;

const CLUSTERS: &str = "LiquidGlass";
const DIR: &str = "assets/clusters/liquid_glass";

/// One view: name, render size, frame `[x0, y0, x1, y1]` (4K px, y down), ray origin and parts.
struct View {
    name: &'static str,
    px: (usize, usize),
    frame: [f32; 4],
    origin: [f32; 2],
    parts: fn() -> Value,
}

fn cockpit_parts() -> Value {
    json!([
        {"kind": "squircle", "cx": 0.0, "cy": -10.0, "w": 1240.0, "h": 320.0, "n": 5.0},
        {"kind": "circle", "cx": 0.0, "cy": -34.0, "r": 158.0, "k": 60.0},
        {"kind": "circle", "cx": 0.0, "cy": 178.0, "r": 34.0, "k": 44.0}
    ])
}

fn hood_parts() -> Value {
    json!([
        {"kind": "squircle", "cx": 0.0, "cy": -30.0, "w": 1560.0, "h": 240.0, "n": 5.0},
        {"kind": "circle", "cx": 0.0, "cy": -42.0, "r": 118.0, "k": 48.0},
        {"kind": "circle", "cx": 0.0, "cy": 112.0, "r": 27.0, "k": 36.0}
    ])
}

const VIEWS: [View; 2] = [
    View {
        name: "reflect_cockpit",
        px: (2560, 880),
        frame: [-640.0, -208.0, 640.0, 232.0],
        origin: [0.0, 0.0],
        parts: cockpit_parts,
    },
    View {
        name: "reflect_hood",
        px: (2400, 492),
        frame: [-800.0, -176.0, 800.0, 152.0],
        origin: [0.0, -20.0],
        parts: hood_parts,
    },
];

const ENV_PROMPT: &str = "dark sapphire blue glass studio, soft out of focus light reflections and long gentle cyan highlights drifting across deep black, subtle bokeh, smooth gradients, abstract, minimal, elegant, high dynamic range, ultra clean";
const ENV_NEGATIVE: &str = "text, letters, watermark, logo, signature, frame, border, people, face, car, user interface, grid, lowres, blurry artifacts, jpeg artifacts, noise, grain, oversaturated, bright white background";
const ENV_SEED: u64 = 70_101;
/// Blur of the environment light map (px of the 2048 px plate, about 30 px at 4K).
const ENV_BLUR_PX: f32 = 48.0;

/// Builds the reflection plates and the environment plate.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    reflections(ctx)?;
    environment(ctx)
}

fn reflections(ctx: &mut Ctx) -> Result<()> {
    let views: Vec<Value> = VIEWS
        .iter()
        .map(|v| {
            json!({
                "name": v.name,
                "px_w": v.px.0,
                "px_h": v.px.1,
                "frame": v.frame,
                "origin": v.origin,
                "parts": (v.parts)(),
            })
        })
        .collect();
    let params = json!({
        "seed": 7,
        "scale": 0.001,
        "thick": 26.0,
        "bevel": 34.0,
        "ior": 1.52,
        "dispersion": 0.06,
        "samples": 256,
        // Key azimuth in Blender's frame (y up): the screen's upper left, the kit light at rest.
        "ring": {"offset": 220.0, "height": 180.0, "radius": 40.0, "strength": 6.0, "key_deg": 135.0, "key_power": 4.0, "floor": 0.0},
        "crown": {"y0": 0.0, "y1": 0.22, "half_w": 0.78, "height": 420.0, "strength": 0.9},
        "views": views,
    });
    // The Cycles render is keyed by what feeds Blender; the job also covers the tone map, so a
    // tone change re-uses the cached EXRs instead of re-rendering.
    let gen_fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        recipes::liquid_glass::REFLECTION.as_bytes(),
        params.to_string().as_bytes(),
    ]);
    let fp = fingerprint(&[b"lg-reflect-tone-v1", gen_fp.as_bytes()]);
    ctx.job("clusters/liquid_glass/reflect", &fp, |ctx| {
        let out = ctx.scratch("liquid_glass")?;
        let fp_path = out.join("reflect.fp");
        let cached = std::fs::read_to_string(&fp_path).is_ok_and(|s| s == gen_fp)
            && VIEWS.iter().all(|v| out.join(format!("{}.exr", v.name)).is_file());
        if !cached {
            let mut p = params.clone();
            p["out"] = json!(out.to_string_lossy());
            blender::run(&ctx.paths, "liquid_glass_reflect", recipes::liquid_glass::REFLECTION, &p)?;
            img::write_file(&fp_path, gen_fp.as_bytes())?;
        }
        for v in &VIEWS {
            let exr = img::load_exr(&out.join(format!("{}.exr", v.name)))?;
            let tone = reflect_tone(&exr);
            ctx.image(
                &format!("clusters/liquid_glass/{}", v.name),
                &format!("{DIR}/{}.png", v.name),
                &tone,
                Format::Png8,
                Spec::new(
                    "clusters",
                    "color",
                    format!(
                        "blender:recipes::liquid_glass::REFLECTION (Cycles, the cluster's smooth-merged glass body, IOR 1.52, dispersion 0.06, 26 px thick, 34 px bevel; a ring softbox 220 px out and 180 px up keyed to az -135° (cos⁴, no floor), a crown strip overhead; black world; 256 spp, denoised) frame={:?}",
                        v.frame
                    ),
                    CLUSTERS,
                )
                .alpha("additive")
                .qa("#000 except the glass's reflections and refractions; drawn additively over the kit's glass"),
            )?;
        }
        Ok(())
    })
}

/// Exposes the studio reflections so the brightest 0.2% of lit pixels (the crown) reach about 60% and
/// tone-maps them (`1 - e^-x`) to sRGB, keeping Cycles' colour (the dispersion fringes). The
/// black world stays #000.
fn reflect_tone(exr: &Img) -> Img {
    let lum = |x: usize, y: usize| img::luma(exr.get(x, y, 0), exr.get(x, y, 1), exr.get(x, y, 2));
    let mut lit: Vec<f32> = (0..exr.h)
        .flat_map(|y| (0..exr.w).map(move |x| (x, y)))
        .step_by(3)
        .map(|(x, y)| lum(x, y))
        .filter(|l| *l > 1e-4)
        .collect();
    lit.sort_by(f32::total_cmp);
    let peak = lit.get(lit.len() * 998 / 1000).copied().unwrap_or(1.0).max(1e-6);
    // 1 - e^-k = 0.6 at the peak (the crown), so the keyed rim has headroom.
    let k = 0.92 / peak;
    Img::from_fn(exr.w, exr.h, 3, |x, y| {
        let mut o = [0.0f32; 4];
        for (c, v) in o.iter_mut().take(3).enumerate() {
            *v = img::srgb_encode(1.0 - (-k * exr.get(x, y, c).max(0.0)).exp());
        }
        o
    })
}

fn environment(ctx: &mut Ctx) -> Result<()> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    // The SDXL render is keyed by what feeds ComfyUI; a post-process change re-uses it.
    let gen_fp = fingerprint(&[
        b"lg-env-v1",
        workflow.as_bytes(),
        ENV_PROMPT.as_bytes(),
        ENV_NEGATIVE.as_bytes(),
        &ENV_SEED.to_le_bytes(),
    ]);
    let fp = fingerprint(&[b"lg-env-post-v4", gen_fp.as_bytes()]);
    ctx.job("clusters/liquid_glass/env", &fp, |ctx| {
        let out = ctx.scratch("liquid_glass")?;
        let raw = out.join("env_raw.png");
        let fp_path = out.join("env.fp");
        let cached = raw.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == gen_fp);
        if !cached {
            let c = Comfy::connect(&ctx.paths)?;
            let mut params = Map::new();
            params.insert("prompt".into(), json!(ENV_PROMPT));
            params.insert("negative".into(), json!(ENV_NEGATIVE));
            params.insert("seed".into(), json!(ENV_SEED));
            params.insert("steps".into(), json!(32));
            params.insert("cfg".into(), json!(6.0));
            params.insert("width".into(), json!(1536));
            params.insert("height".into(), json!(768));
            params.insert("prefix".into(), json!("fh6_liquid_glass_env"));
            let wf = comfy::patch(&workflow, &params)?;
            let images = c.run(&wf, Duration::from_secs(900))?;
            let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
            img::write_file(&raw, bytes)?;
            img::write_file(&fp_path, gen_fp.as_bytes())?;
        }
        let mut master = img::load(&raw)?.to_channels(3);
        img::crush_blacks(&mut master, 0.03);
        let plate = master.resize(2048, 1024, false);
        // Light only, no hue: the cluster tints it with the palette (sapphire by default, so a
        // custom palette recolours it), and it is soft so the rim bends light, not streaks.
        let grey = Img::from_fn(plate.w, plate.h, 1, |x, y| {
            [img::luma(plate.get(x, y, 0), plate.get(x, y, 1), plate.get(x, y, 2)), 0.0, 0.0, 0.0]
        });
        let soft = pr::blur(&grey, ENV_BLUR_PX, false);
        // No hotspots: soft-clip at the upper quartile (1 - e^-x, the quartile maps to 0.5), so
        // the brightest patch is at most about 1.5x the typical light.
        let mut sorted: Vec<f32> = soft.data.iter().step_by(5).copied().collect();
        sorted.sort_by(f32::total_cmp);
        let q3 = sorted.get(sorted.len() * 3 / 4).copied().unwrap_or(1.0).max(1e-4);
        let plate = Img::from_fn(soft.w, soft.h, 3, |x, y| {
            // The cabin's light comes from the windscreen, upper left: weight the map by azimuth
            // about the plate centre (aspect-corrected), 25% opposite the key.
            let (dx, dy) = (x as f32 / soft.w as f32 - 0.5, (y as f32 / soft.h as f32 - 0.5) * 0.5);
            let a = dy.atan2(dx) - (-135.0f32).to_radians();
            let key = 0.25 + 0.75 * a.cos().max(0.0).powf(1.5);
            let v = key * (1.0 - (-core::f32::consts::LN_2 * soft.get(x, y, 0) / q3).exp());
            [v, v, v, 0.0]
        });
        ctx.image(
            "clusters/liquid_glass/env_sapphire",
            &format!("{DIR}/env_sapphire.png"),
            &plate,
            Format::Png8,
            Spec::new(
                "clusters",
                "grey",
                format!(
                    "comfyui:workflows/sdxl_plate.json (SDXL base 1.0 1536x768 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.0) seed={ENV_SEED} prompt=\"{ENV_PROMPT}\"; blacks below 3% crushed, 2048x1024, luminance only, Gaussian blur {ENV_BLUR_PX} px, soft-clipped at its upper quartile (no hotspots), weighted toward the upper left (25% opposite)"
                ),
                CLUSTERS,
            )
            .licence("CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)")
            .qa("soft grey light map; the cluster tints it with the palette primary and keeps it to the bevel band, where the kit lenses it"),
        )
    })
}
