//! HakosukaS20 bespoke assets (`assets/clusters/hakosuka_s20/`), set `hakosuka_s20`: the 1971
//! binnacle's hardware (board R4, passed by orch-reviewers on 2026-12-09), each part a transparent
//! PNG in two light swings.
//!
//! - `cowl_big_<light>.png`: a deep black instrument cowl with its thin chrome lip, outer
//!   diameter 452 (tachometer and speedometer, Blender).
//! - `cowl_small_<light>.png`: the same for the four small dials, outer diameter 166 (Blender).
//! - `gear_bay_<light>.png`: the satin bezel and sloped black throat of the gear drum window,
//!   128 x 224 (Blender).
//! - `odo_bezel_<light>.png`: the bezel of the odometer drum window, 164 x 52 (Blender).
//! - `hub_cap_<light>.png`: the needle hub, a chrome collar round a black domed cap, 48 (Blender).
//! - `jewel_off_<light>.png` and `jewel_on_<light>.png`: one jewelled lamp of the row of ten, a
//!   faceted glass lens in a chrome collar, 32; `on` has a warm-white filament behind the lens
//!   that the dash tints to the lamp colour (Blender).
//!
//! The dash draws the faces, the print, the needles, the drums and every live part with the kit;
//! each part has a procedural fallback when its file is missing.
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img;
use serde_json::json;
use std::fmt::Write as _;

const DIR: &str = "assets/clusters/hakosuka_s20";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 4801;

/// One part per call: `kind` is `cowl`, `bay`, `hub` or `jewel`.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])
LIT = bool(ARGS.get('lit', False))

def principled(name, base, rough, metallic=0.0, grain=0.0, transmission=0.0, ior=1.45):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metallic
    if transmission > 0.0:
        for key in ('Transmission Weight', 'Transmission'):
            if key in b.inputs:
                b.inputs[key].default_value = transmission
                break
        b.inputs['IOR'].default_value = ior
    if grain > 0.0:
        # a fine leather-like pebble: Voronoi distance as a bump
        tc = node(NT, 'ShaderNodeTexCoord')
        vo = node(NT, 'ShaderNodeTexVoronoi')
        vo.inputs['Scale'].default_value = 0.9
        lk(NT, tc.outputs['Object'], vo.inputs['Vector'])
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = grain
        bp.inputs['Distance'].default_value = 0.4
        lk(NT, vo.outputs['Distance'], bp.inputs['Height'])
        lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def emitter(name, color, strength):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    e = node(NT, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (color[0], color[1], color[2], 1.0)
    e.inputs['Strength'].default_value = strength
    lk(NT, e.outputs['Emission'], out.inputs['Surface'])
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

def funnel(name, top, bot, z_top, z_bot, mat):
    # The sloped throat of a cowl or a window: two loops of equal count bridged by quads.
    bm = bmesh.new()
    a = [bm.verts.new((x, y, z_top)) for (x, y) in top]
    b = [bm.verts.new((x, y, z_bot)) for (x, y) in bot]
    n = len(a)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((a[i], a[j], b[j], b[i]))
    bm.normal_update()
    for f in bm.faces:
        f.smooth = True
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

def rim(name, kind, w, h, r, width, thick, mat, segs=48):
    body = plate_mesh(name, outline(kind, w, h, r, segs=segs), thick, width * 0.45, segs=10)
    body.data.materials.append(mat)
    cut(body, plate_mesh(name + '_hole', outline(kind, w - 2.0 * width, h - 2.0 * width, max(r - width, 0.5), segs=segs), thick * 4.0, 0.0))
    return body

span_x, span_y = W + 2.0 * MARGIN, H + 2.0 * MARGIN
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, z=900.0, clip_end=2000.0)

CHROME = principled('chrome', (0.55, 0.55, 0.57), 0.20, metallic=1.0)
SATIN = principled('satin', (0.42, 0.42, 0.43), 0.34, metallic=1.0)
COWL = principled('cowl_black', (0.018, 0.018, 0.017), 0.58, grain=0.25)
GLOSS = principled('cap_black', (0.012, 0.012, 0.013), 0.22)

if KIND == 'cowl':
    LIP = float(ARGS['lip'])
    DEPTH = float(ARGS['depth'])
    FACE = float(ARGS['face'])
    rim('lip', 'ellipse', W, H, 0.0, LIP, LIP, CHROME)
    inner = W - 2.0 * LIP
    funnel('throat', outline('ellipse', inner, inner, segs=48), outline('ellipse', FACE, FACE, segs=48), 0.5, -DEPTH, COWL)
elif KIND == 'bay':
    R = float(ARGS['r'])
    BEZ = float(ARGS['bezel'])
    DEPTH = float(ARGS['depth'])
    rim('bezel', 'rrect', W, H, R, BEZ, 6.0, SATIN, segs=8)
    iw, ih = W - 2.0 * BEZ, H - 2.0 * BEZ
    funnel('throat', outline('rrect', iw, ih, 1.5, segs=8), outline('rrect', iw - 6.0, ih - 6.0, 1.0, segs=8), 0.5, -DEPTH, COWL)
elif KIND == 'hub':
    COL = float(ARGS['collar'])
    rim('collar', 'ellipse', W, H, 0.0, COL, 8.0, CHROME)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=(W - 2.0 * COL) * 0.5, location=(0.0, 0.0, 1.0))
    cap = bpy.context.active_object
    cap.scale = (1.0, 1.0, 0.32)
    bpy.ops.object.shade_smooth()
    cap.data.materials.append(GLOSS)
else:
    COL = float(ARGS['collar'])
    rim('collar', 'ellipse', W, H, 0.0, COL, 5.0, CHROME)
    lens_r = (W - 2.0 * COL) * 0.5 + 0.6
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=lens_r, location=(0.0, 0.0, 0.0))
    lens = bpy.context.active_object
    lens.scale = (1.0, 1.0, 0.55)
    lens.rotation_euler = (0.0, 0.0, math.radians(9.0))
    lens.data.materials.append(principled('jewel', (0.92, 0.88, 0.80), 0.04, transmission=1.0, ior=1.52))
    cup = plate_mesh('cup', outline('ellipse', 2.0 * lens_r, 2.0 * lens_r, segs=32), 1.0, 0.0)
    cup.location = (0.0, 0.0, -4.0)
    cup.data.materials.append(principled('reflector', (0.30, 0.30, 0.30), 0.35, metallic=1.0))
    if LIT:
        bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12, radius=lens_r * 0.42, location=(0.0, 0.0, -2.0))
        bulb = bpy.context.active_object
        bulb.data.materials.append(emitter('filament', (1.0, 0.93, 0.82), float(ARGS['glow'])))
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

/// One part of the set: file stem, kind, size and the kind's own numbers.
struct Part {
    stem: &'static str,
    kind: &'static str,
    w: f32,
    h: f32,
    extra: serde_json::Value,
    note: &'static str,
}

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("hakosuka_s20")?;
    let lights = [("l160", -160), ("l110", -110)];
    let parts = [
        Part {
            stem: "cowl_big",
            kind: "cowl",
            w: 452.0,
            h: 452.0,
            extra: json!({ "lip": 6.0, "depth": 70.0, "face": 420.0 }),
            note: "tachometer (1620,1815) and speedometer (2220,1815) cowls",
        },
        Part {
            stem: "cowl_small",
            kind: "cowl",
            w: 166.0,
            h: 166.0,
            extra: json!({ "lip": 4.0, "depth": 30.0, "face": 150.0 }),
            note: "small dial cowls (1307,1729) (1307,1901) (2533,1729) (2533,1901)",
        },
        Part {
            stem: "gear_bay",
            kind: "bay",
            w: 128.0,
            h: 224.0,
            extra: json!({ "r": 6.0, "bezel": 6.0, "depth": 40.0 }),
            note: "gear drum window bezel, centre (1920,1795)",
        },
        Part {
            stem: "odo_bezel",
            kind: "bay",
            w: 164.0,
            h: 52.0,
            extra: json!({ "r": 4.0, "bezel": 4.0, "depth": 16.0 }),
            note: "odometer drum window bezel, centre (2220,1901)",
        },
        Part {
            stem: "hub_cap",
            kind: "hub",
            w: 48.0,
            h: 48.0,
            extra: json!({ "collar": 4.0 }),
            note: "needle hub caps over both big dials (small dials scale it)",
        },
        Part {
            stem: "jewel_off",
            kind: "jewel",
            w: 32.0,
            h: 32.0,
            extra: json!({ "collar": 3.0, "lit": false }),
            note: "lamp row of ten, y 1545, x 1550 to 2290, unlit",
        },
        Part {
            stem: "jewel_on",
            kind: "jewel",
            w: 32.0,
            h: 32.0,
            extra: json!({ "collar": 3.0, "lit": true, "glow": 40.0 }),
            note: "lamp row of ten, lit; the dash tints it to the lamp colour",
        },
    ];
    let mut rows = Vec::new();
    for part in &parts {
        let stem = part.stem;
        let out = scratch.join(stem);
        let mut params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": part.kind, "stem": stem,
            "w": part.w, "h": part.h,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "lights": lights.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        if let (Some(dst), Some(src)) = (params.as_object_mut(), part.extra.as_object()) {
            for (k, v) in src {
                dst.insert(k.clone(), v.clone());
            }
        }
        println!("  blender {stem}");
        blender::run(&ctx.paths, &format!("hakosuka_s20_{stem}"), PART, &params)?;
        for (n, _) in lights {
            let file = format!("{stem}_{n}.png");
            let im = img::load(&out.join(&file))?.to_channels(4);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:hakosuka_s20::PART kind={kind} size={w}x{h} {extra} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED} | MIT (asset-forge) | {note}; the two lights blend by lateral G |",
                kind = part.kind,
                w = part.w,
                h = part.h,
                extra = part.extra,
                note = part.note,
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
            ));
        }
    }
    let mut md = String::from(
        "# HakosukaS20 assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters hakosuka_s20 build --set hakosuka_s20` (recipe `tools/asset-forge/src/recipes/hakosuka_s20.rs`). Each part is centred on its board R4 position (4K canvas). The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}
