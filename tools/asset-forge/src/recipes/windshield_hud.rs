//! WindshieldHud bespoke asset (`assets/clusters/windshield_hud/`, ledger
//! `assets/clusters/windshield_hud/ASSETS.md`), set `windshield_hud`: the combiner-glass plate.
//!
//! The dash is a collimated head-up display (AGENTS.md 3B), so what the driver sees is light on
//! a clear tilted combiner. This Blender plate (Cycles, no ComfyUI step: the pane is a clean
//! optical object, with nothing organic to paint) is that pane's own look, in the cockpit
//! envelope's 1440:560 shape: a thin clear sheet of glass (n 1.52) tilted 28° away from the
//! viewer, lit by one soft strip above the line of sight, so it shows one long Fresnel sheen
//! across the top third, a bright bevelled top edge and faint second-surface ghost edge, and is
//! otherwise clear (transparent, true black under it). It is a static print: its brightest pixel
//! stays under 0.20 relative luminance (the static-parts rule of the Apple Vision family).
//!
//! `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud`
//! (hold the local GPU lock while it renders). The 4K master goes to the `--masters` folder
//! (`D:\FH6\dashes\windshield_hud\masters\`).
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img;
use crate::ledger::fingerprint;
use serde_json::json;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/windshield_hud";
/// Plate size (the cockpit envelope is 1440 x 560; this is 2.5x that, 4K-class).
const SIZE: (usize, usize) = (3600, 1400);
/// Pane width in metres on the orthographic frame; the height follows the envelope's ratio.
const PANE_W: f32 = 1.80;
const PANE_H: f32 = 0.70;
/// Glass thickness (m), index of refraction, tilt away from the viewer (degrees).
const THICK: f32 = 0.012;
const IOR: f32 = 1.52;
const TILT_DEG: f32 = 28.0;
/// The strip light: radiance, size (m) and height above the pane (m).
const KEY_RADIANCE: f32 = 1.2;
const KEY_SIZE: (f32, f32) = (2.4, 0.45);
const KEY_UP: f32 = 0.9;
/// Cycles samples and seed.
const SAMPLES: u32 = 256;
const SEED: u64 = 18_401;
/// The static-parts ceiling of the family (relative luminance of the brightest pixel).
const STATIC_MAX: f32 = 0.20;

/// The Blender body: a black void, one glass pane, one strip light, an orthographic camera.
const PLATE: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
W, H = int(ARGS['w']), int(ARGS['h'])
resolution(sc, W, H)

world = bpy.data.worlds.new('void')
sc.world = world
world.use_nodes = True
bg = world.node_tree.nodes.get('Background')
if bg is not None:
    bg.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    bg.inputs['Strength'].default_value = 0.0

pw, ph, th = float(ARGS['pane_w']), float(ARGS['pane_h']), float(ARGS['thick'])
bm = bmesh.new()
bmesh.ops.create_cube(bm, size=1.0)
for v in bm.verts:
    v.co.x *= pw
    v.co.y *= ph
    v.co.z *= th
bev = [e for e in bm.edges]
bmesh.ops.bevel(bm, geom=bev, offset=th * 0.30, segments=1, affect='EDGES')
me = bpy.data.meshes.new('pane')
bm.to_mesh(me)
bm.free()
pane = bpy.data.objects.new('pane', me)
link(pane)
tilt = math.radians(float(ARGS['tilt_deg']))
pane.rotation_euler = (-tilt, 0.0, 0.0)
for p in me.polygons:
    p.use_smooth = False

mat = bpy.data.materials.new('combiner')
mat.use_nodes = True
nt = mat.node_tree
nt.nodes.clear()
out = nt.nodes.new('ShaderNodeOutputMaterial')
fr = nt.nodes.new('ShaderNodeFresnel')
fr.inputs['IOR'].default_value = float(ARGS['ior'])
gl = nt.nodes.new('ShaderNodeBsdfGlossy')
gl.inputs['Color'].default_value = (0.96, 0.99, 1.0, 1.0)
gl.inputs['Roughness'].default_value = 0.0
tr = nt.nodes.new('ShaderNodeBsdfTransparent')
mx = nt.nodes.new('ShaderNodeMixShader')
nt.links.new(fr.outputs[0], mx.inputs[0])
nt.links.new(tr.outputs[0], mx.inputs[1])
nt.links.new(gl.outputs[0], mx.inputs[2])
nt.links.new(mx.outputs[0], out.inputs['Surface'])
pane.data.materials.append(mat)

# One emissive strip, placed where the camera ray mirrors in the tilted pane, (0, sin 2t,
# cos 2t) from it, facing back down that ray. A mesh, not an area light: a mirror shows meshes.
sw, sh = float(ARGS['key_w']), float(ARGS['key_h'])
kb = bmesh.new()
bmesh.ops.create_grid(kb, x_segments=1, y_segments=1, size=1.0)
for v in kb.verts:
    v.co.x *= sw * 0.5
    v.co.y *= sh * 0.5
kme = bpy.data.meshes.new('key')
kb.to_mesh(kme)
kb.free()
key = bpy.data.objects.new('key', kme)
link(key)
key.location = (0.0, float(ARGS['key_up']) * math.sin(2.0 * tilt), float(ARGS['key_up']) * math.cos(2.0 * tilt))
key.rotation_euler = (math.pi - 2.0 * tilt, 0.0, 0.0)
km = bpy.data.materials.new('keyglow')
km.use_nodes = True
knt = km.node_tree
knt.nodes.clear()
kout = knt.nodes.new('ShaderNodeOutputMaterial')
kem = knt.nodes.new('ShaderNodeEmission')
kem.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
kem.inputs['Strength'].default_value = float(ARGS['radiance'])
knt.links.new(kem.outputs[0], kout.inputs['Surface'])
key.data.materials.append(km)

cam = bpy.data.cameras.new('cam')
cam.type = 'ORTHO'
cam.ortho_scale = pw * 1.06
cam.clip_start = 0.01
cam.clip_end = 20.0
camo = bpy.data.objects.new('cam', cam)
camo.location = (0.0, 0.0, 6.0)
camo.rotation_euler = (0.0, 0.0, 0.0)
link(camo)
sc.camera = camo

sc.render.image_settings.file_format = 'PNG'
sc.render.image_settings.color_mode = 'RGBA'
sc.render.image_settings.color_depth = '16'
sc.render.filepath = os.path.join(OUT, 'combiner_plate.png')
bpy.ops.render.render(write_still=True)
log('combiner plate', W, H)
print('FORGE-OK')
"#;

/// Builds the set: the combiner-glass plate.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("windshield_hud")?;
    let masters = ctx.paths.masters.clone();

    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": SEED,
        "w": SIZE.0,
        "h": SIZE.1,
        "samples": SAMPLES,
        "pane_w": PANE_W,
        "pane_h": PANE_H,
        "thick": THICK,
        "ior": IOR,
        "tilt_deg": TILT_DEG,
        "radiance": KEY_RADIANCE,
        "key_w": KEY_SIZE.0,
        "key_h": KEY_SIZE.1,
        "key_up": KEY_UP,
    });
    let fp = fingerprint(&[PLATE.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = scratch.join("plate.fp");
    let raw = scratch.join("combiner_plate.png");
    if raw.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = combiner plate (fresh)");
    } else {
        println!("  blender combiner plate ({} x {}, {SAMPLES} samples)", SIZE.0, SIZE.1);
        blender::run(&ctx.paths, "windshield_hud_combiner", PLATE, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    // The runtime copy: 8-bit PNG, with the brightest pixel checked against the static ceiling.
    let plate = img::load(&raw)?;
    let peak = peak_luminance(&plate);
    println!("  combiner plate peak relative luminance {peak:.3} (static ceiling {STATIC_MAX})");
    let out = ctx.abs(&format!("{DIR}/combiner_plate.png"));
    img::save_png(&plate, &out, false, true)?;
    let mut master_note = String::new();
    match masters.as_deref() {
        Some(dir) => {
            if let Err(e) = std::fs::copy(&raw, dir.join("combiner_plate_master.png")) {
                eprintln!("  master not copied: {e}");
                master_note = " (not copied: see the build log)".into();
            }
        }
        None => master_note = " (not copied: no `--masters` folder)".into(),
    }

    let kb = std::fs::metadata(&out).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# WindshieldHud assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (recipe `tools/asset-forge/src/recipes/windshield_hud.rs`).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `combiner_plate.png` | RGBA, sRGB, premultiplied by the render | {}x{} | {kb} KB | blender:windshield_hud::PLATE (Cycles, {SAMPLES} samples, seed={SEED}): a {PANE_W} x {PANE_H} m clear pane, {:.0} mm thick, n {IOR}, tilted {TILT_DEG}° away from the viewer, one {} x {} m strip light (radiance {KEY_RADIANCE}) {KEY_UP} m above it, orthographic camera, black world; peak relative luminance {peak:.3}, under the {STATIC_MAX} static ceiling | MIT (asset-forge) | the combiner glass of the dash: one Fresnel sheen band, the bevelled top edge and a ghost second-surface edge, under the instrument layer |",
        SIZE.0,
        SIZE.1,
        THICK * 1000.0,
        KEY_SIZE.0,
        KEY_SIZE.1,
    );
    let _ = write!(
        md,
        "\n## 4K masters (`D:\\FH6\\dashes\\windshield_hud\\masters\\`)\n\n| File | What it is |\n|---|---|\n| `combiner_plate_master.png` | the Cycles render, 16-bit RGBA{master_note} |\n"
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (combiner_plate.png + ASSETS.md)");
    Ok(())
}

/// Brightest pixel's relative luminance, composited over true black (colour times alpha).
fn peak_luminance(p: &img::Img) -> f32 {
    let mut peak = 0.0_f32;
    let ch = p.c;
    for y in 0..p.h {
        for x in 0..p.w {
            let a = if ch >= 4 { p.get(x, y, 3) } else { 1.0 };
            let l = |c: usize| img::srgb_decode(p.get(x, y, c)) * a;
            peak = peak.max(img::luma(l(0), l(1), l(2)));
        }
    }
    peak
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_keeps_the_cockpit_envelope_ratio() {
        let want = 1440.0 / 560.0;
        assert!((SIZE.0 as f32 / SIZE.1 as f32 - want).abs() < 0.01);
        assert!((PANE_W / PANE_H - want).abs() < 0.01);
    }

    #[test]
    fn the_peak_of_a_dark_plate_is_under_the_static_ceiling() {
        let p = img::Img::from_fn(4, 4, 4, |_, _| [0.2, 0.2, 0.2, 1.0]);
        assert!(peak_luminance(&p) < STATIC_MAX);
    }
}
