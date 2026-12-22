//! SynthwaveOutrun bespoke assets (`assets/clusters/synthwave_outrun/`), set `synthwave_outrun`:
//! the CRT hardware around the live scene (board R3, orch-reviewers' TV1, TV3 and TV6).
//!
//! - `crt_bezel_<light>.png`: the moulded black housing with its cavity lip (Blender).
//! - `crt_glass.png`: the curved faceplate's studio reflection on black, drawn additively over
//!   the scene (Blender).
//! - `crt_mask.png`: the slot mask and scanline tile, a multiplier (computed here).
//!
//! The dash draws the scene, the text and the phosphor bloom with the kit.
mod materials;

// Check the glass before R0. The existing asset set remains reproducible
// until the shared film rig and reflection passes are available.
#[cfg(test)]
mod tube;

use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img::{self, Img};
use serde_json::json;
use std::fmt::Write as _;

const DIR: &str = "assets/clusters/synthwave_outrun";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 3101;
/// Board R3: the housing's top-left and size, and the tube aperture's.
const BEZEL_AT: (f32, f32) = (1200.0, 1515.0);
const BEZEL_SIZE: (f32, f32) = (1440.0, 560.0);
const TUBE_AT: (f32, f32) = (1220.0, 1535.0);
const TUBE_SIZE: (f32, f32) = (1400.0, 520.0);
const MASK_TILE: usize = 12;

/// The housing and the faceplate reflection.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])

def principled(name, base, rough, metallic=0.0, bump=0.0, bump_scale=0.5):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metallic
    if bump > 0.0:
        tc = node(NT, 'ShaderNodeTexCoord')
        nz = node(NT, 'ShaderNodeTexNoise')
        nz.inputs['Scale'].default_value = bump_scale
        nz.inputs['Detail'].default_value = 2.0
        lk(NT, tc.outputs['Object'], nz.inputs['Vector'])
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = bump
        bp.inputs['Distance'].default_value = 1.2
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

if KIND == 'bezel':
    PLASTIC = principled('abs_stipple', (0.016, 0.017, 0.020), 0.55, bump=0.35, bump_scale=0.55)
    LIP = principled('lip', (0.012, 0.012, 0.015), 0.28)
    body = plate_mesh('body', outline('rrect', W, H, 28.0, segs=16), 34.0, 9.0, segs=8)
    body.data.materials.append(PLASTIC)
    cut(body, plate_mesh('hole', outline('rrect', W - 32.0, H - 32.0, 18.0, segs=16), 80.0, 0.0))
    bpy.data.objects['body'].location = (0.0, 0.0, 0.0)
    ring = plate_mesh('ring', outline('rrect', W - 32.0, H - 32.0, 18.0, segs=16), 12.0, 3.0, segs=6)
    ring.data.materials.append(LIP)
    cut(ring, plate_mesh('ring_hole', outline('rrect', W - 40.0, H - 40.0, 16.0, segs=16), 40.0, 0.0))
    studio_world(sc, strength=0.30, visible=False)
    key = None
    for (name, az) in ARGS['lights']:
        if key is not None:
            bpy.data.objects.remove(key, do_unlink=True)
        a = math.radians(az)
        d = 1400.0
        loc = (math.cos(a) * d * 0.866, -math.sin(a) * d * 0.866, d * 0.5)
        key = area_light('key', loc, (0.0, 0.0, 0.0), 500.0, 1.1e7)
        save(sc, os.path.join(OUT, 'crt_bezel_%s.png' % name), depth='8', mode='RGBA')
else:
    # The faceplate: a black glossy surface bulged like a tube, lit by one soft studio strip near the top edge, clear of the readouts.
    # Only their reflections show, so the render adds over the live scene.
    sc.render.film_transparent = False
    world = bpy.data.worlds.new('black')
    world.use_nodes = True
    world.node_tree.nodes['Background'].inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    sc.world = world
    GLASS = principled('faceplate', (0.0, 0.0, 0.0), 0.24)
    NX, NY, BULGE = 140, 56, 90.0
    bm = bmesh.new()
    rows = []
    for j in range(NY + 1):
        v = j / NY * 2.0 - 1.0
        row = []
        for i in range(NX + 1):
            u = i / NX * 2.0 - 1.0
            z = BULGE * (1.0 - u * u * 0.85) * (1.0 - v * v * 0.85)
            row.append(bm.verts.new((u * W * 0.5, v * H * 0.5, z)))
        rows.append(row)
    for j in range(NY):
        for i in range(NX):
            f = bm.faces.new((rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]))
            f.smooth = True
    ob = mesh_obj('tube', bm)
    ob.data.materials.append(GLASS)
    area_light('window', (-380.0, 540.0, 700.0), (-250.0, 220.0, 0.0), 620.0, 1.6e5, size_y=60.0)
    save(sc, os.path.join(OUT, 'crt_glass.png'), depth='8', mode='RGB')
done()
"#;

/// The slot mask and scanlines as one multiplier tile (board R3's two patterns).
fn mask_tile() -> Img {
    let mut t = Img::new(MASK_TILE, MASK_TILE, 3);
    for y in 0..MASK_TILE {
        for x in 0..MASK_TILE {
            let scan = if y % 4 >= 2 { 0.55 } else { 1.0 };
            let col = x % 6;
            let slot = if (col == 0 && y < 11) || (col == 2 && y >= 6) || (col == 4 && y < 5) {
                0.78
            } else {
                1.0
            };
            for ch in 0..3 {
                t.set(x, y, ch, scan * slot);
            }
        }
    }
    t
}

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    if let Some(job @ ("stock" | "powder" | "plastic" | "mask-proof")) = ctx.only.as_deref() {
        return materials::prepare(ctx, job);
    }
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("synthwave_outrun")?;
    let mut rows = Vec::new();

    let rel = format!("{DIR}/crt_mask.png");
    let bytes = img::save_png(&mask_tile(), &ctx.abs(&rel), false, true)?;
    rows.push(format!(
        "| `crt_mask.png` | multiplier tile, tileable | {MASK_TILE}x{MASK_TILE} | {bytes} B | computed: synthwave_outrun::mask_tile (board R3 slot and scan patterns) | MIT (asset-forge) | the tube's slot mask and scanlines |"
    ));

    let lights = [("l160", -160), ("l110", -110)];
    for (kind, size) in [("bezel", BEZEL_SIZE), ("glass", TUBE_SIZE)] {
        let out = scratch.join(kind);
        let margin = if kind == "bezel" { MARGIN } else { 0.0 };
        let params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": kind,
            "w": size.0, "h": size.1,
            "margin": margin, "scale": SCALE,
            "samples": SAMPLES,
            "lights": lights.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        println!("  blender {kind}");
        blender::run(&ctx.paths, &format!("synthwave_outrun_{kind}"), PART, &params)?;
        let files: Vec<(String, usize, &str)> = if kind == "bezel" {
            lights
                .iter()
                .map(|(n, _)| {
                    (
                        format!("crt_bezel_{n}.png"),
                        4,
                        "the housing; the two lights blend by lateral G",
                    )
                })
                .collect()
        } else {
            vec![(
                "crt_glass.png".to_owned(),
                3,
                "the faceplate's reflection, added over the scene",
            )]
        };
        for (file, channels, use_) in files {
            let im = img::load(&out.join(&file))?.to_channels(channels);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {w}x{h} | {kb} KB | blender:synthwave_outrun::PART kind={kind} size={sw}x{sh} margin={margin} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED} | MIT (asset-forge) | {use_} |",
                w = im.w,
                h = im.h,
                kb = bytes / 1024,
                sw = size.0,
                sh = size.1,
            ));
        }
    }

    let mut md = format!(
        "# SynthwaveOutrun assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters synthwave_outrun build --set synthwave_outrun` (recipe `tools/asset-forge/src/recipes/synthwave_outrun.rs`). Board positions: housing top-left ({}, {}), tube top-left ({}, {}). The dash draws a procedural fallback for each when the file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
        BEZEL_AT.0, BEZEL_AT.1, TUBE_AT.0, TUBE_AT.1
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}
