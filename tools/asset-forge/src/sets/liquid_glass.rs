//! The Liquid Glass cluster's own assets (`assets/clusters/liquid_glass/`), extras to the kit's
//! real-time optics, never a replacement for them:
//! - **Blender:** `caustic_cockpit.png` and `caustic_hood.png`, the caustic the cluster's exact
//!   glass body (capsule, gear bubble and pendant drop, smooth-merged like `Shape::Merge`)
//!   throws on the plate under it from the virtual light at rest, traced by Cycles with shadow
//!   caustics (`recipes::liquid_glass::CAUSTIC`).
//! - **ComfyUI:** `env_sapphire.png`, a dark sapphire studio environment the glass lenses
//!   (SDXL base 1.0 + 4x-UltraSharp, `workflows/sdxl_plate.json`).
//!
//! The geometry here mirrors the `Geom` tables in `crates/fh6-clusters/src/clusters/
//! liquid_glass/mod.rs` (`GLASS_COCKPIT`, `GLASS_HOOD`, `CAUSTIC_FRAME_*`); the cluster's unit
//! test checks they match.
use crate::comfy::{self, Comfy};
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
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
        {"kind": "circle", "cx": 0.0, "cy": 176.0, "r": 30.0, "k": 34.0}
    ])
}

fn hood_parts() -> Value {
    json!([
        {"kind": "squircle", "cx": 0.0, "cy": -30.0, "w": 1560.0, "h": 240.0, "n": 5.0},
        {"kind": "circle", "cx": 0.0, "cy": -42.0, "r": 118.0, "k": 48.0},
        {"kind": "circle", "cx": 0.0, "cy": 112.0, "r": 24.0, "k": 28.0}
    ])
}

const VIEWS: [View; 2] = [
    View {
        name: "caustic_cockpit",
        px: (2560, 864),
        frame: [-640.0, -208.0, 640.0, 224.0],
        origin: [0.0, 0.0],
        parts: cockpit_parts,
    },
    View {
        name: "caustic_hood",
        px: (2400, 492),
        frame: [-800.0, -176.0, 800.0, 152.0],
        origin: [0.0, -20.0],
        parts: hood_parts,
    },
];

const ENV_PROMPT: &str = "dark sapphire blue glass studio, soft out of focus light reflections and long gentle cyan highlights drifting across deep black, subtle bokeh, smooth gradients, abstract, minimal, elegant, high dynamic range, ultra clean";
const ENV_NEGATIVE: &str = "text, letters, watermark, logo, signature, frame, border, people, face, car, user interface, grid, lowres, blurry artifacts, jpeg artifacts, noise, grain, oversaturated, bright white background";
const ENV_SEED: u64 = 70_101;

/// Builds the caustic plates and the environment plate.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    caustics(ctx)?;
    environment(ctx)
}

fn caustics(ctx: &mut Ctx) -> Result<()> {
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
        "gap": 30.0,
        "ior": 1.52,
        "samples": 384,
        "light": {"azimuth_deg": -135.0, "elevation_deg": 38.0, "size": 0.03, "energy": 2400.0},
        "views": views,
    });
    let fp = fingerprint(&[
        b"lg-caustic-v1",
        recipes::PRELUDE.as_bytes(),
        recipes::liquid_glass::CAUSTIC.as_bytes(),
        params.to_string().as_bytes(),
    ]);
    ctx.job("clusters/liquid_glass/caustic", &fp, |ctx| {
        let out = ctx.scratch("liquid_glass")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, "liquid_glass_caustic", recipes::liquid_glass::CAUSTIC, &p)?;
        for v in &VIEWS {
            let exr = img::load_exr(&out.join(format!("{}.exr", v.name)))?;
            let tone = caustic_tone(&exr);
            ctx.image(
                &format!("clusters/liquid_glass/{}", v.name),
                &format!("{DIR}/{}.png", v.name),
                &tone,
                Format::Png8,
                Spec::new(
                    "clusters",
                    "color",
                    format!(
                        "blender:recipes::liquid_glass::CAUSTIC (Cycles shadow caustics through the cluster's smooth-merged glass body, IOR 1.52, 26 px thick, 34 px bevel, 30 px above the receiver; light az -135° el 38°, 384 spp, denoised) frame={:?}",
                        v.frame
                    ),
                    CLUSTERS,
                )
                .alpha("additive")
                .qa("light above the unobstructed level only; everything else #000; drawn under the glass, lensed by the kit"),
            )?;
        }
        Ok(())
    })
}

/// Keeps only light focused above the unobstructed level (the receiver's median brightness),
/// tone-mapped to sRGB with a cool bias matching the rim.
fn caustic_tone(exr: &Img) -> Img {
    let mut lum: Vec<f32> = (0..exr.h)
        .flat_map(|y| (0..exr.w).map(move |x| (x, y)))
        .step_by(7)
        .map(|(x, y)| img::luma(exr.get(x, y, 0), exr.get(x, y, 1), exr.get(x, y, 2)))
        .collect();
    lum.sort_by(f32::total_cmp);
    let level = lum.get(lum.len() / 2).copied().unwrap_or(1.0).max(1e-6);
    let gain = [1.1f32, 1.25, 1.45];
    Img::from_fn(exr.w, exr.h, 3, |x, y| {
        let mut o = [0.0f32; 4];
        for (c, g) in gain.iter().enumerate() {
            let v = (exr.get(x, y, c) / level - 1.0).max(0.0);
            o[c] = img::srgb_encode(1.0 - (-g * v).exp());
        }
        o
    })
}

fn environment(ctx: &mut Ctx) -> Result<()> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let fp = fingerprint(&[
        b"lg-env-v1",
        workflow.as_bytes(),
        ENV_PROMPT.as_bytes(),
        ENV_NEGATIVE.as_bytes(),
        &ENV_SEED.to_le_bytes(),
    ]);
    ctx.job("clusters/liquid_glass/env", &fp, |ctx| {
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
        let raw = ctx.scratch("liquid_glass")?.join("env_raw.png");
        img::write_file(&raw, bytes)?;
        let mut master = img::load(&raw)?.to_channels(3);
        img::crush_blacks(&mut master, 0.03);
        let plate = master.resize(2048, 1024, false);
        ctx.image(
            "clusters/liquid_glass/env_sapphire",
            &format!("{DIR}/env_sapphire.png"),
            &plate,
            Format::Png8,
            Spec::new(
                "clusters",
                "color",
                format!(
                    "comfyui:workflows/sdxl_plate.json (SDXL base 1.0 1536x768 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.0) seed={ENV_SEED} prompt=\"{ENV_PROMPT}\""
                ),
                CLUSTERS,
            )
            .licence("CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)")
            .qa("blacks below 3% crushed to #000; drawn under the glass at low opacity and lensed by the kit"),
        )
    })
}
