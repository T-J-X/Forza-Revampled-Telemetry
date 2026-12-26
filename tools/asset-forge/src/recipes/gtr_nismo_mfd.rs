//! GtrNismoMfd bespoke assets (`assets/clusters/gtr_nismo_mfd/`), set `gtr_nismo_mfd`: the cluster's
//! hardware (board R3, orch-reviewers' R2 review), each part a transparent PNG in two light swings.
//!
//! - `tach_ring_<light>.png`: the chrome rim of the tachometer, outer diameter 460 (Blender).
//! - `pod_ring_<light>.png`: the chrome rim of the round gear pod, outer diameter 236 (Blender).
//! - `mfm_bezel_<light>.png`: the dim brushed bezel of the recessed MFM, 380 x 360 (Blender).
//!
//! The dash draws the faces, the needle and every live part with the kit; each part has a
//! procedural fallback when its file is missing.
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img;
use serde_json::json;
use std::fmt::Write as _;

const DIR: &str = "assets/clusters/gtr_nismo_mfd";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 3301;

/// One part per call: `kind` is `tach`, `pod` or `mfm`.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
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
    save(sc, os.path.join(OUT, '%s_%s.png' % (ARGS['stem'], name)), depth='8', mode='RGBA')
done()
"#;

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gtr_nismo_mfd")?;
    let lights = [("l160", -160), ("l110", -110)];
    // (stem, kind, width, height, rim width)
    let parts = [
        ("tach_ring", "tach", 460.0_f32, 460.0_f32, 26.0_f32),
        ("pod_ring", "pod", 236.0, 236.0, 20.0),
        ("mfm_bezel", "mfm", 380.0, 360.0, 0.0),
    ];
    let mut rows = Vec::new();
    for (stem, kind, w, h, rim) in parts {
        let out = scratch.join(stem);
        let params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": kind, "stem": stem,
            "w": w, "h": h, "rim": rim,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "lights": lights.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        println!("  blender {stem}");
        blender::run(&ctx.paths, &format!("gtr_nismo_mfd_{stem}"), PART, &params)?;
        for (n, _) in lights {
            let file = format!("{stem}_{n}.png");
            let im = img::load(&out.join(&file))?.to_channels(4);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:gtr_nismo_mfd::PART kind={kind} size={w}x{h} rim={rim} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED} | MIT (asset-forge) | {stem}; the two lights blend by lateral G |",
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
            ));
        }
    }
    let mut md = String::from(
        "# GtrNismoMfd assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd` (recipe `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`). Each part is centred on its board position (tach 1845,1810; pod 2180,1655; MFM 1212,1640 top-left). The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}
