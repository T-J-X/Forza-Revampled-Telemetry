//! GtrNismoMfd bespoke assets (`assets/clusters/gtr_nismo_mfd/`), set `gtr_nismo_mfd`: the cluster's
//! hardware (boards R3 to R5), each Blender part a transparent PNG in three light keys.
//!
//! - `tach_ring_<light>.png`: the chrome rim of the tachometer, outer diameter 460 (Blender).
//! - `pod_ring_<light>.png`: the chrome rim of the round gear pod, outer diameter 236 (Blender).
//! - `mfm_bezel_<light>.png`: the dim brushed bezel of the recessed MFM, 380 x 360 (Blender).
//! - `face_carbon.png`: the tach face's 2x2 twill carbon print as a grey, seamless modulation that
//!   the dash multiplies by the face colour (ComfyUI SDXL, raw-material prompt only).
//!
//! Every Blender part is rendered `HEADROOM_STOPS` under exposure into a 16-bit PNG, so no glint
//! clips, and gets the stops back in Rust; then its highlights roll off in linear luminance through
//! a knee (`ROLL_KNEE`) that approaches `ROLL_CAP` and never reaches it. The rims are static
//! hardware on an OLED: Lead · Design's R0 of board r5 (2026-12-16) allows baked glints a maximum of
//! 0.35 through a knee, never a clamp, with p95 at or under 0.20 and no pile at the cap. Board r5
//! measured R4's rims at 1.0, clipped.
//!
//! The dash draws the faces, the needle and every live part with the kit; each part has a
//! procedural fallback when its file is missing.
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

const DIR: &str = "assets/clusters/gtr_nismo_mfd";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 3301;
/// Light keys: screen azimuth in degrees (y down). The dash blends them by lateral G.
const LIGHTS: [(&str, i32); 3] = [("l160", -160), ("l135", -135), ("l110", -110)];
/// Exposure headroom of the Blender render: the light is linear up to 2^stops before it clips.
const HEADROOM_STOPS: f32 = 2.0;
/// Highlight roll-off in linear luminance: below the knee nothing changes; above it the
/// luminance approaches the ceiling smoothly (a rational curve, so bright tips keep their order)
/// and never reaches it.
const ROLL_KNEE: f32 = 0.20;
const ROLL_CAP: f32 = 0.35;
const FACE_PROMPT: &str = "extreme macro photograph of 2x2 twill woven carbon fibre composite sheet under thin glossy clear resin, uniform diagonal weave of fibre tows, flat top-down view, even diffuse light, monochrome grey, seamless surface texture, ultra detailed";
const FACE_NEGATIVE: &str = "text, letters, numbers, digits, gauge, dial, needle, ring, circle, logo, watermark, frame, border, vignette, gradient, shadow, scratches, objects, people, lowres, blurry, jpeg artifacts, color";
const FACE_SEED: u64 = 3302;
const FACE_SIZE: usize = 1024;
/// The modulation the dash multiplies by the face colour: tow valleys at 0.45, tow crowns at 1.0.
const FACE_RANGE: (f32, f32) = (0.45, 1.0);

/// One part per call: `kind` is `tach`, `pod` or `mfm`.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard', exposure=-float(ARGS['headroom']))
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])

def principled(name, base, rough, metallic=0.0, aniso=0.0):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metallic
    if aniso > 0.0:
        # fine brushing: stretched noise as a bump along X
        tc = node(NT, 'ShaderNodeTexCoord')
        mp = node(NT, 'ShaderNodeMapping')
        mp.inputs['Scale'].default_value = (0.04, 3.0, 1.0)
        nz = node(NT, 'ShaderNodeTexNoise')
        nz.inputs['Scale'].default_value = 6.0
        nz.inputs['Detail'].default_value = 4.0
        lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
        lk(NT, mp.outputs['Vector'], nz.inputs['Vector'])
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = aniso
        bp.inputs['Distance'].default_value = 0.6
        lk(NT, nz.outputs['Fac'], bp.inputs['Height'])
        lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def cut(target, cutter):
    mod = target.modifiers.new('cut', 'BOOLEAN')
    mod.operation = 'DIFFERENCE'
    mod.solver = 'EXACT'
    mod.object = cutter
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(target.evaluated_get(dg))
    target.modifiers.clear()
    target.data = me
    bpy.data.objects.remove(cutter, do_unlink=True)

span_x, span_y = W + 2.0 * MARGIN, H + 2.0 * MARGIN
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, z=900.0, clip_end=2000.0)

if KIND == 'mfm':
    MAT = principled('mfm_bezel', (0.20, 0.20, 0.21), 0.38, metallic=1.0, aniso=0.5)
    body = plate_mesh('body', outline('rrect', W, H, 24.0, segs=16), 18.0, 7.0, segs=8)
    body.data.materials.append(MAT)
    cut(body, plate_mesh('hole', outline('rrect', W - 24.0, H - 24.0, 14.0, segs=16), 60.0, 0.0))
else:
    RIM = float(ARGS['rim'])
    MAT = principled('chrome', (0.55, 0.55, 0.57), 0.22, metallic=1.0)
    body = plate_mesh('body', outline('ellipse', W, H, segs=48), 20.0, RIM * 0.45, segs=10)
    body.data.materials.append(MAT)
    cut(body, plate_mesh('hole', outline('ellipse', W - 2.0 * RIM, H - 2.0 * RIM, segs=48), 60.0, 0.0))
studio_world(sc, strength=0.9, visible=False)
key = None
for (name, az) in ARGS['lights']:
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    d = 1400.0
    loc = (math.cos(a) * d * 0.866, -math.sin(a) * d * 0.866, d * 0.5)
    key = area_light('key', loc, (0.0, 0.0, 0.0), 500.0, 1.1e7)
    save(sc, os.path.join(OUT, '%s_%s.png' % (ARGS['stem'], name)), depth='16', mode='RGBA')
done()
"#;

/// Restores `gain` (the render's exposure headroom) to an sRGB-encoded RGBA image and rolls its
/// highlights off in linear luminance: a pixel whose luminance `l` is above `knee` is scaled so its
/// luminance becomes `knee + span * x / (x + span)` with `x = l - knee` and `span = cap - knee`.
/// The curve keeps the hue, has slope 1 at the knee, keeps bright tips in order, and stays under
/// `cap`. Returns the largest luminance before (with the gain) and after.
fn roll_off(im: &mut Img, gain: f32, knee: f32, cap: f32) -> (f32, f32) {
    let span = cap - knee;
    let (mut before, mut after) = (0.0f32, 0.0f32);
    for y in 0..im.h {
        for x in 0..im.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)) * gain);
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            before = before.max(l);
            let target = if l <= knee {
                l
            } else {
                let over = l - knee;
                knee + span * over / (over + span)
            };
            let k = if l > 0.0 { target / l } else { 1.0 };
            for (ch, v) in lin.iter().enumerate() {
                im.set(x, y, ch, img::srgb_encode(v * k));
            }
            after = after.max(target);
        }
    }
    (before, after)
}

/// Runs the SDXL plate workflow for `prompt`, cached in `scratch` under `name` by its fingerprint
/// (workflow, prompts and seed), and returns the raw image.
fn sdxl_cached(ctx: &Ctx, scratch: &Path, name: &str, prompt: &str, negative: &str, seed: u64) -> Result<Img> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        prompt.as_bytes(),
        negative.as_bytes(),
        &seed.to_le_bytes(),
    ]);
    let raw_path = scratch.join(format!("{name}_raw.png"));
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui {name} (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(prompt));
        params.insert("negative".into(), json!(negative));
        params.insert("seed".into(), json!(seed));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!(format!("fh6_gtr_nismo_mfd_{name}")));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    Ok(img::load(&raw_path)?.to_channels(3))
}

/// The face print: the SDXL weave as grey, made seamless, high-passed so the face colour stays
/// even across the dial, and mapped to `range` (2nd to 98th percentile).
fn face_modulation(raw: &Img, n: usize, range: (f32, f32)) -> Img {
    let small = raw.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        [
            img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2)),
            0.0,
            0.0,
            0.0,
        ]
    });
    let tile = img::make_seamless(&grey, 0.2);
    let low = tile.resize(n / 32, n / 32, true).resize(n, n, true);
    let mut hp: Vec<f32> = (0..n * n).map(|i| tile.data[i] - low.data[i]).collect();
    let mut sorted = hp.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let spread = (hi - lo).max(1e-4);
    for v in &mut hp {
        *v = range.0 + (range.1 - range.0) * ((*v - lo) / spread).clamp(0.0, 1.0);
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = hp[y * n + x];
        [v, v, v, 0.0]
    })
}

/// Builds the set: the ComfyUI face print first, then the Blender parts, then the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gtr_nismo_mfd")?;
    let mut rows = Vec::new();

    // ComfyUI: the carbon face print.
    let raw = sdxl_cached(ctx, &scratch, "face_carbon", FACE_PROMPT, FACE_NEGATIVE, FACE_SEED)?;
    let face = face_modulation(&raw, FACE_SIZE, FACE_RANGE);
    let face_bytes = img::save_png(&face, &ctx.abs(&format!("{DIR}/face_carbon.png")), false, false)?;
    rows.push(format!(
        "| `face_carbon.png` | grey modulation, tileable | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={FACE_SEED} prompt=\"{FACE_PROMPT}\" → grey, seamless, high-pass, {}–{} multiplier, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the tach face's carbon print, multiplied by the face colour (OSD `GtrNismoMfdFace`) |",
        face_bytes / 1024,
        FACE_RANGE.0,
        FACE_RANGE.1,
        img::tile_seam_score(&face),
        s = FACE_SIZE
    ));

    // Blender: each part in every light key, highlights rolled off.
    // (stem, kind, width, height, rim width)
    let parts = [
        ("tach_ring", "tach", 460.0_f32, 460.0_f32, 26.0_f32),
        ("pod_ring", "pod", 236.0, 236.0, 20.0),
        ("mfm_bezel", "mfm", 380.0, 360.0, 0.0),
    ];
    for (stem, kind, w, h, rim) in parts {
        let out = scratch.join(stem);
        let params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": kind, "stem": stem,
            "w": w, "h": h, "rim": rim,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "headroom": HEADROOM_STOPS,
            "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        println!("  blender {stem}");
        blender::run(&ctx.paths, &format!("gtr_nismo_mfd_{stem}"), PART, &params)?;
        for (n, _) in LIGHTS {
            let file = format!("{stem}_{n}.png");
            let mut im = img::load(&out.join(&file))?.to_channels(4);
            let (max_raw, max_out) = roll_off(&mut im, HEADROOM_STOPS.exp2(), ROLL_KNEE, ROLL_CAP);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:gtr_nismo_mfd::PART kind={kind} size={w}x{h} rim={rim} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; rendered {HEADROOM_STOPS} stops under in 16 bit, gain restored, highlight knee {ROLL_KNEE} toward {ROLL_CAP} (max luminance {max_raw:.3} → {max_out:.3}) | MIT (asset-forge) | {stem}; the three keys blend by lateral G |",
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
            ));
        }
    }
    let mut md = String::from(
        "# GtrNismoMfd assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd` (recipe `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`). Each Blender part is centred on its board position (tach 1845,1810; pod 2180,1655; MFM 1212,1640 top-left). The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(v: f32) -> Img {
        Img::from_fn(1, 1, 4, |_, _| [v, v, v, 1.0])
    }

    #[test]
    fn roll_off_keeps_dark_pixels() {
        let mut im = grey(0.2);
        let before = im.get(0, 0, 0);
        roll_off(&mut im, 1.0, ROLL_KNEE, ROLL_CAP);
        assert!((im.get(0, 0, 0) - before).abs() < 1e-5);
    }

    #[test]
    fn roll_off_caps_white_under_the_ceiling() {
        let mut im = grey(1.0);
        let (before, after) = roll_off(&mut im, 1.0, ROLL_KNEE, ROLL_CAP);
        assert!((before - 1.0).abs() < 1e-4);
        assert!(after < ROLL_CAP && after > ROLL_KNEE);
        let l = img::luma(im.get(0, 0, 0), im.get(0, 0, 1), im.get(0, 0, 2));
        assert!((l - after).abs() < 2e-3);
    }

    #[test]
    fn roll_off_is_monotonic() {
        let mut last = 0.0;
        for i in 0..=20 {
            let mut im = grey(i as f32 / 20.0);
            let (_, after) = roll_off(&mut im, 4.0, ROLL_KNEE, ROLL_CAP);
            assert!(after < ROLL_CAP);
            assert!(after >= last);
            last = after;
        }
    }

    #[test]
    fn roll_off_restores_the_headroom_below_the_knee() {
        // a pixel rendered two stops under at linear 0.025 comes back at 0.1, under the knee
        let mut im = grey(img::srgb_encode(0.025));
        let (_, after) = roll_off(&mut im, 4.0, ROLL_KNEE, ROLL_CAP);
        assert!((after - 0.1).abs() < 1e-3);
    }
}
