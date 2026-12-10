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
const THICK: f32 = 0.006;
const IOR: f32 = 1.52;
const TILT_DEG: f32 = 28.0;
/// The studio the pane mirrors: sky radiance at the top of the gradient, the driver's eye
/// distance (m), the wedge (fractional thickness change from bottom to top edge) and the coating
/// tint (the P43 phosphor band, 543 nm, green: RESEARCH.md section 10; the research gives no
/// coating spec, so the tint is only a slight lean to that band).
const SKY: f32 = 4.8;
const EYE: f32 = 1.5;
const WEDGE: f32 = 0.6;
const COAT: [f32; 3] = [0.92, 1.0, 0.94];
/// Cycles samples and seed.
const SAMPLES: u32 = 256;
const SEED: u64 = 18_401;
/// The static-parts ceiling of the family (relative luminance of the brightest pixel).
const STATIC_MAX: f32 = 0.20;
/// The clamp's cap, a little under the ceiling.
const STATIC_CAP: f32 = 0.19;

/// The Blender body: a black void, one glass pane, one strip light, an orthographic camera.
const PLATE: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
W, H = int(ARGS['w']), int(ARGS['h'])
resolution(sc, W, H)

# The world is the studio the pane mirrors: a low-contrast sky-to-road gradient in the direction
# the driver's rays leave the pane (up the screen is +Y), a bright horizon band, dark road.
world = bpy.data.worlds.new('studio')
sc.world = world
world.use_nodes = True
wnt = world.node_tree
wnt.nodes.clear()
wout = wnt.nodes.new('ShaderNodeOutputWorld')
wbg = wnt.nodes.new('ShaderNodeBackground')
wtc = wnt.nodes.new('ShaderNodeTexCoord')
wsep = wnt.nodes.new('ShaderNodeSeparateXYZ')
wramp = wnt.nodes.new('ShaderNodeValToRGB')
wnt.links.new(wtc.outputs['Generated'], wsep.inputs[0])
wnt.links.new(wsep.outputs['Y'], wramp.inputs[0])
# Generated.y runs 0..1 over the unit direction (0.5 = horizon height of the screen).
sky = float(ARGS['sky'])
el = wramp.color_ramp.elements
el[0].position = 0.30
el[0].color = (sky * 0.12, sky * 0.12, sky * 0.12, 1.0)
el[1].position = 0.95
el[1].color = (sky, sky, sky, 1.0)
mid = el.new(0.58)
mid.color = (sky * 0.40, sky * 0.40, sky * 0.40, 1.0)
wnt.links.new(wramp.outputs['Color'], wbg.inputs['Color'])
wbg.inputs['Strength'].default_value = 1.0
wnt.links.new(wbg.outputs[0], wout.inputs['Surface'])

pw, ph, th = float(ARGS['pane_w']), float(ARGS['pane_h']), float(ARGS['thick'])
bm = bmesh.new()
bmesh.ops.create_cube(bm, size=1.0)
for v in bm.verts:
    # A wedge: the top edge is thicker than the bottom, so the back surface's image slides.
    wedge = 1.0 + float(ARGS['wedge']) * (v.co.y)
    v.co.x *= pw
    v.co.y *= ph
    v.co.z *= th * wedge
bmesh.ops.bevel(bm, geom=[e for e in bm.edges], offset=th * 0.05, segments=1, affect='EDGES')
me = bpy.data.meshes.new('pane')
bm.to_mesh(me)
bm.free()
pane = bpy.data.objects.new('pane', me)
link(pane)
tilt = math.radians(float(ARGS['tilt_deg']))
pane.rotation_euler = (-tilt, 0.0, 0.0)
for p in me.polygons:
    p.use_smooth = False

# Coating: reflects the display's narrow P43 band (543 nm, green) a touch more than the rest.
mat = bpy.data.materials.new('combiner')
mat.use_nodes = True
nt = mat.node_tree
nt.nodes.clear()
out = nt.nodes.new('ShaderNodeOutputMaterial')
fr = nt.nodes.new('ShaderNodeFresnel')
fr.inputs['IOR'].default_value = float(ARGS['ior'])
gl = nt.nodes.new('ShaderNodeBsdfGlossy')
gl.inputs['Color'].default_value = tuple(ARGS['coat']) + (1.0,)
gl.inputs['Roughness'].default_value = 0.0
tr = nt.nodes.new('ShaderNodeBsdfTransparent')
mx = nt.nodes.new('ShaderNodeMixShader')
nt.links.new(fr.outputs[0], mx.inputs[0])
nt.links.new(tr.outputs[0], mx.inputs[1])
nt.links.new(gl.outputs[0], mx.inputs[2])
nt.links.new(mx.outputs[0], out.inputs['Surface'])
pane.data.materials.append(mat)

# The driver's eye, 0.75 m in front of the pane, so the rays fan out and the reflection varies.
cam = bpy.data.cameras.new('cam')
cam.type = 'PERSP'
cam.sensor_fit = 'HORIZONTAL'
dist = float(ARGS['eye'])
cam.angle = 2.0 * math.atan(pw * 0.53 / dist)
cam.clip_start = 0.01
cam.clip_end = 20.0
camo = bpy.data.objects.new('cam', cam)
camo.location = (0.0, dist * math.sin(tilt), dist * math.cos(tilt))
camo.rotation_euler = (-tilt, 0.0, 0.0)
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
        "sky": SKY,
        "eye": EYE,
        "wedge": WEDGE,
        "coat": COAT,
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
    let mut plate = img::load(&raw)?;
    let before = peak_luminance(&plate);
    clamp_static(&mut plate, STATIC_CAP);
    println!("  combiner plate peak before the static clamp {before:.3}");
    let peak = peak_luminance(&plate);
    println!("  combiner plate peak relative luminance {peak:.3} (static ceiling {STATIC_MAX})");
    let out = ctx.abs(&format!("{DIR}/combiner_plate.png"));
    img::save_png(&plate, &out, false, true)?;
    // Review images over true black: as shipped, and lifted six times to show the structure.
    if let Some(dir) = masters.as_deref().and_then(|m| m.parent()).map(|p| p.join("boards").join("combiner_p2")) {
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        for (name, gain) in [("over_black_1x.png", 1.0_f32), ("over_black_6x.png", 6.0)] {
            let comp = img::Img::from_fn(plate.w, plate.h, 3, |x, y| {
                let a = if plate.c >= 4 { plate.get(x, y, 3) } else { 1.0 };
                let c = |k: usize| img::srgb_encode((img::srgb_decode(plate.get(x, y, k)) * a * gain).min(1.0));
                [c(0), c(1), c(2), 1.0]
            });
            img::save_png(&comp, &dir.join(name), false, true)?;
        }
    }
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
        "| `combiner_plate.png` | RGBA, sRGB, premultiplied by the render | {}x{} | {kb} KB | blender:windshield_hud::PLATE (Cycles, {SAMPLES} samples, seed={SEED}): a {PANE_W} x {PANE_H} m clear pane, {:.0} mm thick, n {IOR}, tilted {TILT_DEG}° away from the viewer, a {WEDGE} wedge, coating tint {COAT:?}, perspective camera {EYE} m from the pane, world = sky-to-road gradient (sky radiance {SKY}); peak relative luminance {peak:.3}, under the {STATIC_MAX} static ceiling | MIT (asset-forge) | the combiner glass of the dash: Fresnel rise to the top and bottom edges, a soft off-axis sky/road reflection gradient, a wedge double image on the bevel, under the instrument layer |",
        SIZE.0,
        SIZE.1,
        THICK * 1000.0,
    );
    let _ = write!(
        md,
        "\n## 4K masters (`D:\\FH6\\dashes\\windshield_hud\\masters\\`)\n\n| File | What it is |\n|---|---|\n| `combiner_plate_master.png` | the Cycles render, 16-bit RGBA{master_note} |\n"
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (combiner_plate.png + ASSETS.md)");
    Ok(())
}

/// Scales the alpha of every pixel whose luminance (colour times alpha, over black) exceeds `cap`,
/// so the bevel highlight cannot break the static-parts ceiling.
fn clamp_static(p: &mut img::Img, cap: f32) {
    if p.c < 4 {
        return;
    }
    for y in 0..p.h {
        for x in 0..p.w {
            let a = p.get(x, y, 3);
            let l = |c: usize| img::srgb_decode(p.get(x, y, c)) * a;
            let lum = img::luma(l(0), l(1), l(2));
            if lum > cap {
                p.set(x, y, 3, a * cap / lum);
            }
        }
    }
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
