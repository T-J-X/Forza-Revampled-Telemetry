//! `PorscheAnalog` bespoke assets (`--set porsche_analog`), owned by that cluster's chat.
//!
//! - **Blender:** `sunray_face.png`, a Weissach sunray dial face rendered in Cycles: black
//!   anodised metal with a radial (sunray) brushing as an anisotropic BSDF, fine grain and
//!   micro-striations, lit by one key at the tokens' rest light (upper left, 40° elevation). The
//!   cluster adds it over the tach face and rotates it with the virtual light, so the sunray lobe
//!   swings with lateral G as real brushed metal does.
//! - **ComfyUI:** `sapphire_reflection.png`, an SDXL + 4x-UltraSharp plate of soft studio
//!   softbox reflections, the environment the domed sapphire hub lens reflects.
//!
//! Both are luminance maps over true black (added, never alpha-blended), normalised so the
//! brightest texel is 1.0; the cluster sets the on-screen level. Every look keeps its procedural
//! fallback in the cluster when a file is missing.
use crate::comfy::{self, Comfy};
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::{blender, recipes};
use serde_json::{json, Map};
use std::time::Duration;

/// Output folder (repo-relative).
const OUT: &str = "assets/clusters/porsche_analog";
/// Who uses these files.
const CLUSTERS: &str = "PorscheAnalog (tach face sunray, hub lens reflection)";
/// Blender seed and render size.
const FACE_SEED: u64 = 7301;
/// See [`FACE_SEED`].
const FACE_SIZE: usize = 2048;
/// ComfyUI seed, prompt and output size.
const PLATE_SEED: u64 = 7303;
/// See [`PLATE_SEED`].
const PLATE_PROMPT: &str = "abstract defocused reflection of two soft white rectangular studio softbox lights curving across a glossy black surface, blurred highlights only, bokeh, pure black background, minimal, monochrome, photographic";
/// See [`PLATE_SEED`].
const PLATE_NEGATIVE: &str = "object, lamp, furniture, table, product, bottle, sphere, room, floor, text, letters, watermark, logo, frame, border, people, face, car, user interface, lowres, jpeg artifacts, noise, oversaturated, colour cast";
/// See [`PLATE_SEED`].
const PLATE_SIZE: usize = 1024;
/// Contrast curve of the plate: the SDXL ground is a soft grey, the reflection wants highlights only.
const PLATE_GAMMA: f32 = 2.2;

/// The sunray face: an anisotropic black-anodised plane, radial brushing, one key light.
/// Params: `size`, `samples`, `seed`, `out`.
pub const SUNRAY_FACE: &str = r#"
size = int(ARGS.get('size', 2048))
sc = reset()
resolution(sc, size, size)
bpy.ops.mesh.primitive_plane_add(size=1.0)
plane = bpy.context.active_object
m, nt = new_mat('sunray_face')
out = node(nt, 'ShaderNodeOutputMaterial')
bsdf = node(nt, 'ShaderNodeBsdfPrincipled')
lk(nt, bsdf.outputs[0], out.inputs['Surface'])
bsdf.inputs['Base Color'].default_value = (0.035, 0.036, 0.040, 1.0)
bsdf.inputs['Metallic'].default_value = 1.0
bsdf.inputs['Roughness'].default_value = 0.14
for key in ('Anisotropic', 'Specular Anisotropic'):
    if key in bsdf.inputs:
        bsdf.inputs[key].default_value = 0.97
# Radial brushing: the tangent runs round the centre, so the grooves' highlight stands as a
# radial bar toward the light (the sunray flash).
tg = node(nt, 'ShaderNodeTangent')
tg.direction_type = 'RADIAL'
tg.axis = 'Z'
lk(nt, tg.outputs[0], bsdf.inputs['Tangent'])
# Micro-striations: roughness that varies with angle only (noise sampled on a circle) plus a
# fine isotropic grain in the bump.
tc = node(nt, 'ShaderNodeTexCoord')
sep = node(nt, 'ShaderNodeSeparateXYZ')
lk(nt, tc.outputs['Object'], sep.inputs[0])
at = node(nt, 'ShaderNodeMath', operation='ARCTAN2')
lk(nt, sep.outputs['Y'], at.inputs[0])
lk(nt, sep.outputs['X'], at.inputs[1])
cx = math_node(nt, 'COSINE', at.outputs[0])
sx = math_node(nt, 'SINE', at.outputs[0])
cxs = math_node(nt, 'MULTIPLY', cx, None, vb=1400.0)
sxs = math_node(nt, 'MULTIPLY', sx, None, vb=1400.0)
cmb = node(nt, 'ShaderNodeCombineXYZ')
lk(nt, cxs, cmb.inputs[0])
lk(nt, sxs, cmb.inputs[1])
nz = node(nt, 'ShaderNodeTexNoise')
nz.inputs['Scale'].default_value = 1.0
nz.inputs['Detail'].default_value = 3.0
lk(nt, cmb.outputs[0], nz.inputs['Vector'])
rough = math_node(nt, 'MULTIPLY_ADD', nz.outputs['Fac'], None, vb=0.30)
rough_n = rough.node
rough_n.inputs[2].default_value = 0.02
lk(nt, rough, bsdf.inputs['Roughness'])
grain = node(nt, 'ShaderNodeTexNoise')
grain.inputs['Scale'].default_value = 900.0
grain.inputs['Detail'].default_value = 1.0
bump = node(nt, 'ShaderNodeBump')
bump.inputs['Strength'].default_value = 0.08
bump.inputs['Distance'].default_value = 0.0004
lk(nt, grain.outputs['Fac'], bump.inputs['Height'])
lk(nt, bump.outputs['Normal'], bsdf.inputs['Normal'])
plane.data.materials.append(m)
ortho_cam(sc, 1.0)
gpu_cycles(sc, samples=int(ARGS.get('samples', 256)), denoise=True)
sc.render.film_transparent = True
view(sc, 'Standard')
studio_world(sc, strength=0.04, hdri='studio.exr', rotation=0.0, visible=False)
# The key at the tokens' rest light: azimuth upper left, 40 deg elevation, a small softbox so
# the sunray flash stays a narrow bar (about +-12 deg).
area_light('key', (-1.35, 1.35, 1.6), (0, 0, 0), 0.18, 120.0, size_y=0.35)
save(sc, os.path.join(OUT, 'sunray_face_lit.png'), depth='16', mode='RGBA')
done()
"#;

/// Normalises a luminance map over black: peak (99.9th percentile) to 1.0, a contrast curve
/// (`gamma` > 1 sinks a grey ground toward black so only the highlights reflect), a soft disc
/// mask, RGB grey.
fn normalise(src: &Img, disc: bool, gamma: f32) -> Img {
    let (w, h) = (src.w, src.h);
    let mut lum: Vec<f32> = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let a = if src.c >= 4 { src.get(x, y, 3) } else { 1.0 };
            lum.push(img::luma(src.get(x, y, 0), src.get(x, y, 1), src.get(x, y, 2)) * a);
        }
    }
    let mut sorted = lum.clone();
    sorted.sort_by(f32::total_cmp);
    let peak = sorted[((sorted.len() as f32 * 0.999) as usize).min(sorted.len() - 1)].max(1e-4);
    Img::from_fn(w, h, 3, |x, y| {
        let mut v = (lum[y * w + x] / peak).clamp(0.0, 1.0).powf(gamma);
        if disc {
            let u = (x as f32 + 0.5) / w as f32 - 0.5;
            let t = (y as f32 + 0.5) / h as f32 - 0.5;
            let r = (u * u + t * t).sqrt();
            v *= 1.0 - img::smoothstep(0.485, 0.5, r);
        }
        [v, v, v, 1.0]
    })
}

/// Builds both assets.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    face(ctx)?;
    plate(ctx)
}

fn face(ctx: &mut Ctx) -> Result<()> {
    let params = json!({ "size": FACE_SIZE, "samples": 256, "seed": FACE_SEED });
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        SUNRAY_FACE.as_bytes(),
        params.to_string().as_bytes(),
        b"post-v3",
    ]);
    ctx.job("porsche_analog/sunray_face", &fp, |ctx| {
        let out = ctx.scratch("porsche_analog")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, "porsche_analog_face", SUNRAY_FACE, &p)?;
        let lit = img::load(&out.join("sunray_face_lit.png"))?;
        let map = normalise(&lit, true, 1.0);
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!("blender:porsche_analog::SUNRAY_FACE (Cycles, anisotropic 0.97 radial brushing, roughness 0.02-0.32 striations at 1400 per turn, key at the rest light) seed={FACE_SEED}"),
            CLUSTERS,
        )
        .alpha("additive")
        .qa("luminance over black, 99.9th percentile normalised to 1.0, disc-masked; added at <= 12% on screen");
        ctx.image(
            "porsche_analog/sunray_face",
            &format!("{OUT}/sunray_face.png"),
            &map,
            Format::Png8,
            spec,
        )
    })
}

fn plate(ctx: &mut Ctx) -> Result<()> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let fp = fingerprint(&[
        b"porsche-plate-v3",
        workflow.as_bytes(),
        PLATE_PROMPT.as_bytes(),
        PLATE_NEGATIVE.as_bytes(),
        &PLATE_SEED.to_le_bytes(),
        &PLATE_SIZE.to_le_bytes(),
    ]);
    ctx.job("porsche_analog/sapphire_reflection", &fp, |ctx| {
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(PLATE_PROMPT));
        params.insert("negative".into(), json!(PLATE_NEGATIVE));
        params.insert("seed".into(), json!(PLATE_SEED));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!("fh6_porsche_sapphire"));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        let raw_path = ctx.scratch("porsche_analog")?.join("sapphire_reflection_4k.png");
        img::write_file(&raw_path, bytes)?;
        let mut master = img::load(&raw_path)?.to_channels(3);
        img::crush_blacks(&mut master, 0.03);
        let small = if master.w != PLATE_SIZE {
            master.resize(PLATE_SIZE, PLATE_SIZE, false)
        } else {
            master
        };
        let map = normalise(&small, true, PLATE_GAMMA);
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!(
                "comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={PLATE_SEED} prompt=\"{PLATE_PROMPT}\""
            ),
            CLUSTERS,
        )
        .alpha("additive")
        .licence("CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)")
        .qa("4096 px upscale resized to 1024, blacks below 3% crushed, luminance normalised, gamma 2.2, disc-masked; added at <= 10% inside the hub lens");
        ctx.image(
            "porsche_analog/sapphire_reflection",
            &format!("{OUT}/sapphire_reflection.png"),
            &map,
            Format::Png8,
            spec,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalise_maps_the_peak_to_one_and_masks_the_disc() {
        let src = Img::from_fn(64, 64, 3, |x, _| {
            let v = x as f32 / 63.0 * 0.4;
            [v, v, v, 1.0]
        });
        let n = normalise(&src, true, 1.0);
        // Inside the disc the brightest column reaches ~1, the corners are black.
        assert!(n.get(60, 32, 0) > 0.9);
        assert_eq!(n.get(0, 0, 0), 0.0);
        assert_eq!(n.get(63, 63, 0), 0.0);
    }
}
