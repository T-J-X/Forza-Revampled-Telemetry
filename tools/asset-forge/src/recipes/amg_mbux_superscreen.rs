//! AMG MBUX Superscreen (`ClusterTheme::AmgMbuxSuperscreen`) bespoke assets,
//! `asset-forge build --set amg_mbux_superscreen`, written to `assets/clusters/amg_mbux_superscreen/`
//! with the cluster's own ledger (`ASSETS.md` there; the shared ledger is not touched).
//!
//! - **Blender, `gear_lens_l160.png` / `gear_lens_l110.png`:** the Ø280 gear lens as a real
//!   plano-convex sapphire lens (sagitta 42 px, a 6 px ground edge), Cycles, top-down and
//!   orthographic over a matte black backing, once per key-light azimuth (−160° and −110°, the
//!   virtual light's ±25° swing). What the camera sees through the dome is black, so each render
//!   is the lens's own light only (specular crescent, fresnel rim, the refracted ring of the key
//!   strip at the edge). The cluster adds it over the gear glyph and blends the two lights with
//!   lateral G, so the gear sits *under* real glass.
//! - **Blender, `ego_arrow.glb`:** the ego chevron of the trail map as a faceted, chamfered
//!   delta arrowhead (4.4 × 2.6 × 0.55 m, nose to glTF +Z, Y up, ground at 0), drawn by the kit's
//!   mesh pass in the map's orbit camera and tinted with the brand colour.
//! - **ComfyUI, `lightguide.png`:** a seamless macro of an edge-lit acrylic light guide's
//!   laser-etched extraction dots (SDXL base 1.0 + 4x-UltraSharp), reduced to luminance with the
//!   blacks crushed. The cluster runs it through the lit cells of the performance bar, so the bar
//!   reads as a Mercedes ambient light guide (light extracted dot by dot) instead of flat paint.
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_superscreen";
/// Lens render scale: image px per 4K local px.
const LENS_SCALE: f32 = 2.0;
/// The lens diameter and the render margin (local px; must match `LENS_D` in the cluster).
const LENS_D: f32 = 280.0;
const LENS_MARGIN: f32 = 8.0;
/// Key-light azimuths (degrees, screen convention: clockwise from 3 o'clock, y down).
const LIGHTS: [(&str, f32); 2] = [("l160", -160.0), ("l110", -110.0)];
/// Blender seed.
const BLENDER_SEED: u64 = 9101;
/// sRGB level of the lens render taken back to black (the dome's faint world reflection).
const LENS_BLACK_FLOOR: f32 = 0.03;

/// The light-guide plate.
const GUIDE_PROMPT: &str = "seamless macro photograph of an edge-lit clear acrylic light guide panel, fine regular grid of laser-etched micro dots glowing white, light extraction dot pattern, tiny bright points with soft bloom, pure black background, crisp, ultra detailed";
const GUIDE_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, people, face, car, user interface, lowres, blurry, jpeg artifacts, colour, rainbow, lens flare, large blobs";
const GUIDE_SEED: u64 = 9102;
/// Shipped plate size.
const GUIDE_SIZE: usize = 512;

/// The lens: a plano-convex dome over a black backing, rendered per key light. Params: `d`
/// (diameter, units of 100 local px), `sag`, `edge`, `margin`, `scale`, `lights`, `samples`.
pub const GEAR_LENS: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS.get('samples', 256)), denoise=True, bounces=16)
try:
    sc.cycles.transmission_bounces = 16
    sc.cycles.caustics_refractive = True
    sc.cycles.caustics_reflective = True
except Exception as e:
    log('caustics', e)
view(sc, 'AgX')
D, SAG, EDGE = float(ARGS['d']), float(ARGS['sag']), float(ARGS['edge'])
R = D * 0.5
RC = (R * R + SAG * SAG) / (2.0 * SAG)
RINGS, SEGS = 64, 192

# The dome: rings from the apex out to the rim, z on the sphere of radius RC, then a short
# ground cylindrical edge and a flat back face.
bm = bmesh.new()
apex = bm.verts.new((0.0, 0.0, EDGE + SAG))
rings = []
for k in range(1, RINGS + 1):
    rho = R * k / RINGS
    z = EDGE + math.sqrt(max(RC * RC - rho * rho, 0.0)) - (RC - SAG)
    rings.append([bm.verts.new((rho * math.cos(2 * math.pi * i / SEGS), rho * math.sin(2 * math.pi * i / SEGS), z)) for i in range(SEGS)])
for i in range(SEGS):
    j = (i + 1) % SEGS
    bm.faces.new((apex, rings[0][i], rings[0][j]))
for k in range(RINGS - 1):
    a, b = rings[k], rings[k + 1]
    for i in range(SEGS):
        j = (i + 1) % SEGS
        bm.faces.new((a[i], b[i], b[j], a[j]))
base = [bm.verts.new((R * math.cos(2 * math.pi * i / SEGS), R * math.sin(2 * math.pi * i / SEGS), 0.0)) for i in range(SEGS)]
top = rings[-1]
for i in range(SEGS):
    j = (i + 1) % SEGS
    bm.faces.new((top[i], base[i], base[j], top[j]))
bm.faces.new(list(reversed(base)))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
lens = mesh_obj('lens', bm)
for f in lens.data.polygons:
    f.use_smooth = True

m, nt = new_mat('sapphire')
bsdf = node(nt, 'ShaderNodeBsdfPrincipled')
bsdf.inputs['Base Color'].default_value = (0.92, 0.96, 1.0, 1.0)
bsdf.inputs['Roughness'].default_value = 0.015
bsdf.inputs['IOR'].default_value = 1.77
for name, value in (('Transmission Weight', 1.0), ('Transmission', 1.0)):
    try:
        bsdf.inputs[name].default_value = value
        break
    except Exception:
        pass
out = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, bsdf.outputs[0], out.inputs['Surface'])
lens.data.materials.append(m)

# The matte black backing the lens sits on (what the dome refracts is black).
bpy.ops.mesh.primitive_circle_add(vertices=192, radius=R * 1.001, fill_type='NGON', location=(0.0, 0.0, -0.002))
back = bpy.context.active_object
bm2, nt2 = new_mat('backing')
bb = node(nt2, 'ShaderNodeBsdfPrincipled')
bb.inputs['Base Color'].default_value = (0.0, 0.0, 0.0, 1.0)
bb.inputs['Roughness'].default_value = 1.0
for name in ('Specular IOR Level', 'Specular'):
    try:
        bb.inputs[name].default_value = 0.0
        break
    except Exception:
        pass
bo = node(nt2, 'ShaderNodeOutputMaterial')
lk(nt2, bb.outputs[0], bo.inputs['Surface'])
back.data.materials.append(bm2)

studio_world(sc, strength=float(ARGS.get('world', 0.12)), visible=False)
span = D + 2.0 * float(ARGS['margin'])
S = float(ARGS['scale'])
resolution(sc, round(span * S * 100.0), round(span * S * 100.0))
ortho_cam(sc, span, z=20.0, clip_end=60.0)
key = None
rim = None
for (name, az) in ARGS['lights']:
    for o in (key, rim):
        if o is not None:
            bpy.data.objects.remove(o, do_unlink=True)
    # Screen azimuth (y down) -> Blender (y up). The key strip sits 38 deg above the plane on the
    # light side; a cool, low rim light opposite it lights the fresnel edge.
    a = math.radians(az)
    dx, dy = math.cos(a), -math.sin(a)
    dist = 9.0
    el = math.radians(38.0)
    key = area_light('key', (dx * dist * math.cos(el), dy * dist * math.cos(el), dist * math.sin(el)), (0.0, 0.0, 0.0), 6.0, float(ARGS.get('key', 2600.0)), size_y=0.6)
    el2 = math.radians(12.0)
    rim = area_light('rim', (-dx * dist * math.cos(el2), -dy * dist * math.cos(el2), dist * math.sin(el2)), (0.0, 0.0, 0.0), 6.0, float(ARGS.get('rim', 900.0)), color=(0.62, 0.84, 1.0), size_y=0.4)
    save(sc, os.path.join(OUT, 'gear_lens_%s.png' % name), depth='16', mode='RGBA')
done()
"#;

/// The ego arrow: a faceted, chamfered delta arrowhead exported as binary glTF in the kit's
/// convention (Y up, nose to +Z, centred, ground at 0). Params: `length`, `width`, `height`.
pub const EGO_ARROW: &str = r#"
sc = reset()
L, W, H = float(ARGS['length']), float(ARGS['width']), float(ARGS['height'])
EDGE = H * 0.22
# Build frame: +X forward, +Y left, +Z up. Outline: nose, left wing tip, rear notch, right wing tip.
nose, wl, notch, wr = (L * 0.5, 0.0), (-L * 0.5, W * 0.5), (-L * 0.22, 0.0), (-L * 0.5, -W * 0.5)
ring = [nose, wl, notch, wr]
bm = bmesh.new()
top = [bm.verts.new((x, y, EDGE)) for (x, y) in ring]
bot = [bm.verts.new((x, y, 0.0)) for (x, y) in ring]
ridge_f = bm.verts.new((L * 0.16, 0.0, H))
ridge_r = bm.verts.new((-L * 0.26, 0.0, H * 0.78))
N, WL, K, WR = top
for tri in ((N, WL, ridge_f), (WL, ridge_r, ridge_f), (WL, K, ridge_r), (K, WR, ridge_r), (WR, ridge_f, ridge_r), (WR, N, ridge_f)):
    bm.faces.new(tri)
for i in range(4):
    j = (i + 1) % 4
    bm.faces.new((top[i], bot[i], bot[j], top[j]))
bm.faces.new(list(reversed(bot)))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
# A small chamfer on every edge, so the matcap catches a line of light along each crease.
bmesh.ops.bevel(bm, geom=list(bm.edges), offset=float(ARGS.get('chamfer', 0.05)), offset_type='OFFSET', segments=2, profile=0.5, affect='EDGES', clamp_overlap=True)
bmesh.ops.triangulate(bm, faces=bm.faces)
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
ob = mesh_obj('ego_arrow', bm)
for f in ob.data.polygons:
    f.use_smooth = False
m, nt = new_mat('ego')
b = node(nt, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.8, 0.8, 0.8, 1.0)
o = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, b.outputs[0], o.inputs['Surface'])
ob.data.materials.append(m)
bpy.ops.object.select_all(action='DESELECT')
ob.select_set(True)
bpy.context.view_layer.objects.active = ob
# Nose to glTF +Z: build frame +X forward -> Blender -Y (export_yup maps -Y to +Z).
ob.rotation_euler = (0.0, 0.0, math.radians(-90.0))
bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
me = ob.data
me.calc_loop_triangles()
tris = len(me.loop_triangles)
glb = os.path.join(OUT, 'ego_arrow.glb')
bpy.ops.export_scene.gltf(filepath=glb, export_format='GLB', use_selection=True, export_apply=True,
                          export_yup=True, export_normals=True, export_texcoords=False, export_materials='NONE',
                          export_animations=False, export_skins=False, export_morph=False)
dims = [round(v, 3) for v in ob.dimensions]
with open(os.path.join(OUT, 'ego_arrow.json'), 'w', encoding='utf-8') as fh:
    json.dump({'tris': tris, 'dims': dims}, fh)
log('ego_arrow tris', tris, 'dims', dims)
done()
"#;

/// Builds the lens renders, the ego arrow and the light-guide plate, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_mbux_superscreen")?;
    let mut rows = Vec::new();

    // Blender: the gear lens, once per key light.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "d": LENS_D / 100.0, "sag": 0.42, "edge": 0.06,
        "margin": LENS_MARGIN / 100.0, "scale": LENS_SCALE,
        "samples": 256, "key": 2600.0, "rim": 900.0, "world": 0.12,
        "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
    });
    println!("  blender gear_lens");
    blender::run(&ctx.paths, "amg_mbux_gear_lens", GEAR_LENS, &params)?;
    for (name, az) in LIGHTS {
        let file = format!("gear_lens_{name}.png");
        let raw = img::load(&scratch.join(&file))?.to_channels(4);
        let lens = lens_light(&raw);
        let bytes = img::save_png(&lens, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
        rows.push(format!(
            "| `{file}` | additive light, opaque black | {}x{} | {} KB | blender:amg_mbux_superscreen::GEAR_LENS plano-convex sapphire (IOR 1.77, roughness 0.015) Ø{LENS_D} px, sagitta 42 px, 6 px edge, over a matte black backing; key strip at {az}° 38° up (2600 W), cool rim strip opposite 12° up (900 W); orthographic top-down, Cycles 256 spp + denoise, AgX, scale {LENS_SCALE} px per local px; post: alpha premultiplied, blacks below {LENS_BLACK_FLOOR} crushed; seed {BLENDER_SEED} | MIT (asset-forge) | added over the gear glyph (the lens's own light: crescent, fresnel rim, refracted key ring); blended with the other light by lateral G |",
            lens.w,
            lens.h,
            bytes / 1024
        ));
    }

    // Blender: the ego arrow (glTF).
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "length": 4.4, "width": 2.6, "height": 0.55, "chamfer": 0.05,
    });
    println!("  blender ego_arrow");
    blender::run(&ctx.paths, "amg_mbux_ego_arrow", EGO_ARROW, &params)?;
    let glb = std::fs::read(scratch.join("ego_arrow.glb")).map_err(|e| io_err(&scratch, e))?;
    let meta = String::from_utf8_lossy(&std::fs::read(scratch.join("ego_arrow.json")).map_err(|e| io_err(&scratch, e))?).to_string();
    let bytes = img::write_file(&ctx.abs(&format!("{DIR}/ego_arrow.glb")), &glb)?;
    rows.push(format!(
        "| `ego_arrow.glb` | glTF 2.0 binary mesh | {} | {} KB | blender:amg_mbux_superscreen::EGO_ARROW faceted delta arrowhead 4.4 × 2.6 × 0.55 m (ridge 0.55 m, edge 22%), 0.05 m two-segment chamfer on every edge, flat shaded, Y up, nose +Z, ground 0; seed {BLENDER_SEED} | MIT (asset-forge) | the ego chevron of the trail map (kit mesh pass, matcap, brand-tinted); fallback `MeshData::car_proxy` |",
        meta.trim(),
        (bytes / 1024).max(1)
    ));

    // ComfyUI: the light-guide plate.
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        GUIDE_PROMPT.as_bytes(),
        GUIDE_NEGATIVE.as_bytes(),
        &GUIDE_SEED.to_le_bytes(),
    ]);
    let raw_path = scratch.join("lightguide_raw.png");
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui light guide plate (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(GUIDE_PROMPT));
        params.insert("negative".into(), json!(GUIDE_NEGATIVE));
        params.insert("seed".into(), json!(GUIDE_SEED));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!("fh6_amg_mbux_lightguide"));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    let raw = img::load(&raw_path)?.to_channels(3);
    let plate = guide_plate(&raw);
    let bytes = img::save_png(&plate, &ctx.abs(&format!("{DIR}/lightguide.png")), false, true)?;
    rows.push(format!(
        "| `lightguide.png` | luminance, tileable, additive | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={GUIDE_SEED} prompt=\"{GUIDE_PROMPT}\" → luminance, blacks below 6% crushed, seamless, {s} px, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the light extracted through every lit cell of the performance bar (tinted by the palette, scrolling with the revs) |",
        bytes / 1024,
        img::tile_seam_score(&plate),
        s = GUIDE_SIZE
    ));

    let mut md = String::from(
        "# AmgMbuxSuperscreen assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set amg_mbux_superscreen` (recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`). Every asset is optional at runtime: the cluster draws a procedural lens, the kit's `car_proxy` mesh and a plain bar fill when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (4 files + ASSETS.md)");
    Ok(())
}

/// The lens's own light over black: RGB premultiplied by the render's coverage, the dome's faint
/// world floor crushed to black, opaque (the cluster adds it).
fn lens_light(raw: &Img) -> Img {
    let mut rgb = Img::from_fn(raw.w, raw.h, 3, |x, y| {
        let a = raw.get(x, y, 3);
        [raw.get(x, y, 0) * a, raw.get(x, y, 1) * a, raw.get(x, y, 2) * a, 0.0]
    });
    img::crush_blacks(&mut rgb, LENS_BLACK_FLOOR);
    rgb
}

/// The light-guide modulation from the SDXL macro: luma, blacks crushed, seamless, resized.
fn guide_plate(raw: &Img) -> Img {
    let grey = Img::from_fn(raw.w, raw.h, 1, |x, y| {
        [img::luma(raw.get(x, y, 0), raw.get(x, y, 1), raw.get(x, y, 2)), 0.0, 0.0, 0.0]
    });
    let mut tile = img::make_seamless(&grey, 0.2);
    img::crush_blacks(&mut tile, 0.06);
    let small = tile.resize(GUIDE_SIZE, GUIDE_SIZE, true);
    Img::from_fn(GUIDE_SIZE, GUIDE_SIZE, 3, |x, y| {
        let v = small.get(x, y, 0);
        [v, v, v, 0.0]
    })
}
