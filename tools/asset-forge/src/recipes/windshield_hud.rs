//! WindshieldHud bespoke asset (`assets/clusters/windshield_hud/`, ledger
//! `assets/clusters/windshield_hud/ASSETS.md`), set `windshield_hud`: the combiner-glass blade.
//!
//! The dash is a collimated head-up display (AGENTS.md 3B), so what the driver sees is light on
//! a clear combiner. Pass 3 follows the target board P3T2 (Penpot `07 · WindshieldHud`,
//! `P3T2_combiner_p3_target_v2`; `D:\FH6\dashes\windshield_hud\boards\combiner_p3_target_v2\`):
//! the glass is the dash's own shape, not a generic plate. Its top edge follows the rev crown's
//! arc, its sides taper to the steering-column gap, and it has no mount. The face is clear
//! synthetic-free glass (n 1.52, Cycles transparent glass, so the game behind shows through
//! untouched); the read is carried by a polished, rounded rim that refracts with dispersion
//! (a cyan/amber fringe where a light crosses it), a thin-film band along the top edge (the
//! holographic-element glint), and the reflection of two strip lights behind the driver's eye,
//! one broad and soft, one thin, which move across the pane with lateral G over three keys
//! (`combiner_plate_l.png`, `combiner_plate.png`, `combiner_plate_r.png`). A wedge (the back
//! face is not parallel to the front) gives the second, ghost image of every edge and streak.
//!
//! The edge light at the shift and limiter, the crown ghost and the etched fiducials are live
//! kit layers of the dash, not part of this static plate (P3T2 spec lines 4 to 6).
//!
//! After the render, a post pass lowers each pixel's alpha to its own brightest premultiplied
//! channel, so a pixel that adds almost no light also hides almost none of the game behind it;
//! the look over black does not change. Every key is a static print: its brightest pixel stays
//! under 0.20 relative luminance over black (the static-parts rule of the Apple Vision family).
//!
//! `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud`
//! (hold the local GPU lock while it renders). The 4K masters go to the `--masters` folder
//! (`D:\FH6\dashes\windshield_hud\masters\`), the review images to `boards\combiner_p3\` beside it.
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
/// The frame's width in metres at the pane (the pane fills 85% of it, as on the board).
const FRAME_W: f32 = 2.118;
/// The blade: width at the top corners, the y of the top corners, the crown arc's rise at the
/// centre above them, the y of the bottom edge, the taper of each side and the bottom radius (m).
const BLADE_W: f32 = 1.80;
const TOP_Y: f32 = 0.300;
const ARC_RISE: f32 = 0.085;
const BOTTOM_Y: f32 = -0.370;
const TAPER: f32 = 0.124;
const CORNER_R: f32 = 0.030;
/// Glass: thickness at the bottom edge (m), wedge (fractional growth to the top), the rim's
/// rounded bevel (m), index of refraction and Abbe number. A real crown glass has an Abbe number
/// near 64; 18 makes the rim's dispersion fringe visible at glance size (a stylised value, P3T2).
const THICK: f32 = 0.010;
const WEDGE: f32 = 0.35;
const BEVEL: f32 = 0.0035;
const IOR: f32 = 1.52;
const ABBE: f32 = 18.0;
/// Thin film along the top edge (the holographic element): peak thickness (nm), film index and
/// the depth of the band below the arc (m).
const FILM_NM: f32 = 420.0;
const FILM_IOR: f32 = 1.38;
const FILM_BAND: f32 = 0.070;
/// The driver's eye distance from the pane (m) and how far behind the eye the strips hang (m).
const EYE: f32 = 1.5;
const STRIP_BACK: f32 = 1.0;
/// The streak's place on the pane per key, as a fraction of the frame width from the centre
/// (the board's keys sit at -0.233, 0 and +0.233), and its slant (dx/dy, top to the right).
const KEYS: [(&str, f32); 3] = [
    ("combiner_plate_l", -0.233),
    ("combiner_plate", 0.0),
    ("combiner_plate_r", 0.233),
];
const SLANT: f32 = 0.35;
/// Radiance of the broad strip, the thin strip, the sky band (the top Fresnel rise), the light
/// over the top rim and the side lights.
const STRIP_BROAD: f32 = 2.6;
const STRIP_THIN: f32 = 3.4;
const SKY_BAND: f32 = 1.6;
const TOP_LIGHT: f32 = 3.0;
const SIDE_LIGHT: f32 = 1.2;
/// Cycles samples and seed.
const SAMPLES: u32 = 384;
const SEED: u64 = 18_403;
/// The static-parts ceiling of the family (relative luminance of the brightest pixel).
const STATIC_MAX: f32 = 0.20;
/// The clamp's cap, a little under the ceiling.
const STATIC_CAP: f32 = 0.19;
/// The face target: linear light over black in the clear middle of the pane.
const FACE_MAX: f32 = 0.02;

/// The Blender body: a black void, the glass blade, the strip lights behind the eye, the lights
/// only the rim sees, a perspective camera at the driver's eye; one render per key.
const PLATE: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=16)
sc.render.film_transparent = True
sc.cycles.film_transparent_glass = True
view(sc, 'Standard')
W, H = int(ARGS['w']), int(ARGS['h'])
resolution(sc, W, H)

world = bpy.data.worlds.new('void')
sc.world = world
world.use_nodes = True
world.node_tree.nodes['Background'].inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
world.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.0

# The blade outline in the pane's plane (x right, y up), counter-clockwise from the bottom left.
bw, ty, rise, by = float(ARGS['blade_w']), float(ARGS['top_y']), float(ARGS['arc_rise']), float(ARGS['bottom_y'])
taper, cr = float(ARGS['taper']), float(ARGS['corner_r'])
hw = bw * 0.5
bx = hw - taper
pts = []
def arc_y(x):
    return ty + rise * (1.0 - (x / hw) ** 2)
# bottom edge, left to right, with rounded corners
for i in range(9):
    a = math.pi + (math.pi * 0.5) * i / 8.0
    pts.append((-bx + cr + cr * math.cos(a), by + cr + cr * math.sin(a)))
for i in range(9):
    a = 1.5 * math.pi + (math.pi * 0.5) * i / 8.0
    pts.append((bx - cr + cr * math.cos(a), by + cr + cr * math.sin(a)))
# right side up to the top corner, then the crown arc right to left
pts.append((hw, ty))
for i in range(1, 64):
    x = hw - bw * i / 64.0
    pts.append((x, arc_y(x)))
pts.append((-hw, ty))

th, wedge = float(ARGS['thick']), float(ARGS['wedge'])
def depth(y):
    # The wedge: the glass thickens toward the top, so the back surface's image slides.
    return th * (1.0 + wedge * (y - by) / (ty + rise - by))
bm = bmesh.new()
front = [bm.verts.new((x, y, 0.0)) for (x, y) in pts]
back = [bm.verts.new((x, y, -depth(y))) for (x, y) in pts]
ff = bm.faces.new(front)
fb = bm.faces.new(list(reversed(back)))
n = len(pts)
for i in range(n):
    j = (i + 1) % n
    bm.faces.new((front[j], front[i], back[i], back[j]))
bm.normal_update()
rim = [e for e in bm.edges if (ff in e.link_faces) or (fb in e.link_faces)]
bmesh.ops.bevel(bm, geom=rim, offset=float(ARGS['bevel']), segments=5, profile=0.5, affect='EDGES', clamp_overlap=True)
me = bpy.data.meshes.new('blade')
bm.to_mesh(me)
bm.free()
big = 0.1 * bw * (ty - by)
for p in me.polygons:
    p.use_smooth = p.area < big
blade = bpy.data.objects.new('blade', me)
link(blade)

# Clear glass with dispersion; a thin film only in a band along the top edge.
mat = bpy.data.materials.new('combiner')
mat.use_nodes = True
nt = mat.node_tree
nt.nodes.clear()
out = nt.nodes.new('ShaderNodeOutputMaterial')
pb = nt.nodes.new('ShaderNodeBsdfPrincipled')
pb.inputs['Base Color'].default_value = (1.0, 1.0, 1.0, 1.0)
pb.inputs['Roughness'].default_value = 0.0
pb.inputs['IOR'].default_value = float(ARGS['ior'])
pb.inputs['Transmission Weight'].default_value = 1.0
pb.inputs['Transmission Dispersion Scale'].default_value = 1.0
pb.inputs['Transmission Dispersion Abbe Number'].default_value = float(ARGS['abbe'])
pb.inputs['Thin Film IOR'].default_value = float(ARGS['film_ior'])
tc = nt.nodes.new('ShaderNodeTexCoord')
sep = nt.nodes.new('ShaderNodeSeparateXYZ')
nt.links.new(tc.outputs['Object'], sep.inputs[0])
# arc(x) = ty + rise * (1 - (x / hw)^2); band = clamp((y - arc(x) + band) / band)
xn = nt.nodes.new('ShaderNodeMath'); xn.operation = 'DIVIDE'; xn.inputs[1].default_value = hw
nt.links.new(sep.outputs['X'], xn.inputs[0])
sq = nt.nodes.new('ShaderNodeMath'); sq.operation = 'MULTIPLY'
nt.links.new(xn.outputs[0], sq.inputs[0]); nt.links.new(xn.outputs[0], sq.inputs[1])
arc = nt.nodes.new('ShaderNodeMath'); arc.operation = 'MULTIPLY_ADD'
arc.inputs[1].default_value = -rise; arc.inputs[2].default_value = ty + rise
nt.links.new(sq.outputs[0], arc.inputs[0])
dy = nt.nodes.new('ShaderNodeMath'); dy.operation = 'SUBTRACT'
nt.links.new(sep.outputs['Y'], dy.inputs[0]); nt.links.new(arc.outputs[0], dy.inputs[1])
mr = nt.nodes.new('ShaderNodeMapRange')
mr.inputs['From Min'].default_value = -float(ARGS['film_band'])
mr.inputs['From Max'].default_value = 0.0
mr.inputs['To Min'].default_value = 0.0
mr.inputs['To Max'].default_value = float(ARGS['film_nm'])
mr.clamp = True
nt.links.new(dy.outputs[0], mr.inputs['Value'])
nt.links.new(mr.outputs['Result'], pb.inputs['Thin Film Thickness'])
nt.links.new(pb.outputs[0], out.inputs['Surface'])
blade.data.materials.append(mat)

def emitter(name, size, loc, rot, strength, soft=False):
    pm = bpy.data.meshes.new(name)
    sx, sy = size
    pm.from_pydata([(-sx / 2, -sy / 2, 0), (sx / 2, -sy / 2, 0), (sx / 2, sy / 2, 0), (-sx / 2, sy / 2, 0)], [], [(0, 1, 2, 3)])
    ob = bpy.data.objects.new(name, pm)
    ob.location = loc
    ob.rotation_euler = rot
    em = bpy.data.materials.new(name)
    em.use_nodes = True
    en = em.node_tree
    en.nodes.clear()
    eo = en.nodes.new('ShaderNodeOutputMaterial')
    es = en.nodes.new('ShaderNodeEmission')
    es.inputs['Strength'].default_value = strength
    if soft:
        # Bright at the top, fading to nothing at the bottom (a sky over a horizon).
        etc = en.nodes.new('ShaderNodeTexCoord')
        esp = en.nodes.new('ShaderNodeSeparateXYZ')
        epw = en.nodes.new('ShaderNodeMath')
        epw.operation = 'POWER'
        epw.inputs[1].default_value = 2.0
        emu = en.nodes.new('ShaderNodeMath')
        emu.operation = 'MULTIPLY'
        emu.inputs[1].default_value = strength
        en.links.new(etc.outputs['Generated'], esp.inputs[0])
        en.links.new(esp.outputs['Y'], epw.inputs[0])
        en.links.new(epw.outputs[0], emu.inputs[0])
        en.links.new(emu.outputs[0], es.inputs['Strength'])
    en.links.new(es.outputs[0], eo.inputs['Surface'])
    pm.materials.append(em)
    ob.visible_camera = False
    link(ob)
    return ob

eye = float(ARGS['eye'])
zl = eye + float(ARGS['strip_back'])
slant = float(ARGS['slant'])
tilt = math.atan(slant)
# Strips behind the eye, facing the pane (-z normal faces +z after a 180 degree turn about y).
broad = emitter('strip_broad', (0.30, 6.0), (0.0, 0.0, zl), (0.0, math.pi, tilt), float(ARGS['strip_broad']))
thin = emitter('strip_thin', (0.035, 6.0), (0.0, 0.0, zl), (0.0, math.pi, tilt), float(ARGS['strip_thin']))
# The sky band only the top of the face mirrors (the Fresnel rise), behind the eye and high.
scale = (2.0 * eye + float(ARGS['strip_back'])) / eye
emitter('sky_band', (8.0, (rise + 0.07) * scale), (0.0, (ty - 0.07 + (rise + 0.07) * 0.5) * scale, zl), (0.0, 0.0, 0.0), float(ARGS['sky_band']), soft=True)
# The light over the blade that only the upturned top rim sees, and dim side lights for the sides.
emitter('top_light', (6.0, 4.0), (0.0, 2.6, 0.4), (math.pi * 0.5, 0.0, 0.0), float(ARGS['top_light']))
emitter('side_l', (4.0, 2.0), (-3.2, 0.0, 0.4), (0.0, math.pi * 0.5, 0.0), float(ARGS['side_light']))
emitter('side_r', (4.0, 2.0), (3.2, 0.0, 0.4), (0.0, -math.pi * 0.5, 0.0), float(ARGS['side_light']))

cam = bpy.data.cameras.new('cam')
cam.type = 'PERSP'
cam.sensor_fit = 'HORIZONTAL'
cam.angle = 2.0 * math.atan(float(ARGS['frame_w']) * 0.5 / eye)
cam.clip_start = 0.01
cam.clip_end = 30.0
camo = bpy.data.objects.new('cam', cam)
camo.location = (0.0, 0.0, eye)
link(camo)
sc.camera = camo

sc.render.image_settings.file_format = 'PNG'
sc.render.image_settings.color_mode = 'RGBA'
sc.render.image_settings.color_depth = '16'
k = (2.0 * eye + float(ARGS['strip_back'])) / eye
for name, frac in ARGS['keys']:
    xl = frac * float(ARGS['frame_w']) * k
    broad.location.x = xl
    thin.location.x = xl + 0.10 * k
    sc.render.filepath = os.path.join(OUT, name + '.png')
    bpy.ops.render.render(write_still=True)
    log('combiner key', name, 'strip x', round(xl, 3))
print('FORGE-OK')
"#;

/// Builds the set: the combiner-glass blade, three G-swing keys.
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
        "frame_w": FRAME_W,
        "blade_w": BLADE_W,
        "top_y": TOP_Y,
        "arc_rise": ARC_RISE,
        "bottom_y": BOTTOM_Y,
        "taper": TAPER,
        "corner_r": CORNER_R,
        "thick": THICK,
        "wedge": WEDGE,
        "bevel": BEVEL,
        "ior": IOR,
        "abbe": ABBE,
        "film_nm": FILM_NM,
        "film_ior": FILM_IOR,
        "film_band": FILM_BAND,
        "eye": EYE,
        "strip_back": STRIP_BACK,
        "keys": KEYS,
        "slant": SLANT,
        "strip_broad": STRIP_BROAD,
        "strip_thin": STRIP_THIN,
        "sky_band": SKY_BAND,
        "top_light": TOP_LIGHT,
        "side_light": SIDE_LIGHT,
    });
    let fp = fingerprint(&[PLATE.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = scratch.join("plate.fp");
    let fresh = KEYS.iter().all(|(n, _)| scratch.join(format!("{n}.png")).is_file())
        && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp);
    if fresh {
        println!("  = combiner keys (fresh)");
    } else {
        println!(
            "  blender combiner blade, {} keys ({} x {}, {SAMPLES} samples)",
            KEYS.len(),
            SIZE.0,
            SIZE.1
        );
        blender::run(&ctx.paths, "windshield_hud_combiner", PLATE, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    let review = masters
        .as_deref()
        .and_then(|m| m.parent())
        .map(|p| p.join("boards").join("combiner_p3"));
    if let Some(dir) = review.as_deref() {
        std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    }
    let mut rows = String::new();
    let mut master_note = String::new();
    for (name, frac) in KEYS {
        let raw = scratch.join(format!("{name}.png"));
        let mut plate = img::load(&raw)?;
        tighten_alpha(&mut plate);
        let before = peak_luminance(&plate);
        clamp_static(&mut plate, STATIC_CAP);
        let s = stats(&plate);
        println!(
            "  {name}: peak before clamp {before:.3}, after {:.3} (static ceiling {STATIC_MAX}); p95 {:.4}; face median {:.4} (target <= {FACE_MAX}); face alpha median {:.4}",
            s.peak, s.p95, s.face_median, s.face_alpha
        );
        let out = ctx.abs(&format!("{DIR}/{name}.png"));
        img::save_png(&plate, &out, false, true)?;
        if let Some(dir) = review.as_deref() {
            for (tag, gain) in [("over_black_1x", 1.0_f32), ("over_black_8x", 8.0)] {
                let comp = img::Img::from_fn(plate.w, plate.h, 3, |x, y| {
                    let a = if plate.c >= 4 { plate.get(x, y, 3) } else { 1.0 };
                    let c = |k: usize| img::srgb_encode((img::srgb_decode(plate.get(x, y, k)) * a * gain).min(1.0));
                    [c(0), c(1), c(2), 1.0]
                });
                img::save_png(&comp, &dir.join(format!("{name}_{tag}.png")), false, true)?;
            }
        }
        if let Some(dir) = masters.as_deref() {
            if let Err(e) = std::fs::copy(&raw, dir.join(format!("{name}_master.png"))) {
                eprintln!("  master not copied: {e}");
                master_note = " (not copied: see the build log)".into();
            }
        } else {
            master_note = " (not copied: no `--masters` folder)".into();
        }
        let kb = std::fs::metadata(&out).map_or(0, |m| m.len() / 1024);
        let _ = writeln!(
            rows,
            "| `{name}.png` | RGBA, sRGB, straight alpha (alpha tightened to the premultiplied peak) | {}x{} | {kb} KB | blender:windshield_hud::PLATE (Cycles, {SAMPLES} samples, seed={SEED}), streak at {frac:+.3} of the frame width; peak relative luminance {:.3}, p95 {:.4}, face median {:.4} | MIT (asset-forge) | the combiner blade of the dash, G-swing key ({}) |",
            SIZE.0,
            SIZE.1,
            s.peak,
            s.p95,
            s.face_median,
            match frac.partial_cmp(&0.0) {
                Some(std::cmp::Ordering::Less) => "lateral G left",
                Some(std::cmp::Ordering::Greater) => "lateral G right",
                _ => "centre",
            },
        );
    }

    let mut md = String::from(
        "# WindshieldHud assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (recipe `tools/asset-forge/src/recipes/windshield_hud.rs`), to the target board P3T2 (Penpot `07 · WindshieldHud`, `P3T2_combiner_p3_target_v2`).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    md.push_str(&rows);
    let _ = write!(
        md,
        "\nThe blade: {BLADE_W} m wide at the top corners, top edge on the rev crown's arc (rise {ARC_RISE} m), sides tapered {TAPER} m each to the column gap, no mount; clear glass n {IOR}, Abbe {ABBE} (stylised, so the rim's dispersion shows), {:.0} mm thick with a {WEDGE} wedge, rim bevel {:.1} mm in 5 segments; thin film {FILM_NM} nm (n {FILM_IOR}) in a {FILM_BAND} m band along the top edge; eye {EYE} m; two strip lights {STRIP_BACK} m behind the eye (radiance {STRIP_BROAD} broad, {STRIP_THIN} thin), a sky band ({SKY_BAND}) only the top of the face mirrors, a light over the top rim ({TOP_LIGHT}) and side lights ({SIDE_LIGHT}); world black, Cycles transparent glass. The edge light at the shift and limiter, the crown ghost and the etched fiducials are live layers of the dash, not in these files.\n\n## 4K masters (`D:\\FH6\\dashes\\windshield_hud\\masters\\`)\n\n| File | What it is |\n|---|---|\n| `combiner_plate_l_master.png`, `combiner_plate_master.png`, `combiner_plate_r_master.png` | the Cycles renders, 16-bit RGBA, before the alpha pass{master_note} |\n",
        THICK * 1000.0,
        BEVEL * 1000.0,
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (3 combiner keys + ASSETS.md)");
    Ok(())
}

/// Lowers each pixel's alpha to its own brightest premultiplied channel (linear light over
/// black), keeping the premultiplied colour: the look over black is unchanged, but a pixel that
/// adds almost no light no longer veils the game behind it.
fn tighten_alpha(p: &mut img::Img) {
    if p.c < 4 {
        return;
    }
    for y in 0..p.h {
        for x in 0..p.w {
            let a = p.get(x, y, 3);
            if a <= 0.0 {
                continue;
            }
            let pre = [0, 1, 2].map(|k| img::srgb_decode(p.get(x, y, k)) * a);
            let peak = pre.iter().copied().fold(0.0_f32, f32::max);
            let a2 = a.min(peak);
            if a2 <= 1.0e-6 {
                for k in 0..4 {
                    p.set(x, y, k, 0.0);
                }
                continue;
            }
            for (k, v) in pre.iter().enumerate() {
                p.set(x, y, k, img::srgb_encode((v / a2).min(1.0)));
            }
            p.set(x, y, 3, a2);
        }
    }
}

/// Scales the alpha of every pixel whose luminance (colour times alpha, over black) exceeds `cap`,
/// so no highlight can break the static-parts ceiling.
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

/// Relative luminance of a pixel composited over true black (colour times alpha).
fn over_black(p: &img::Img, x: usize, y: usize) -> f32 {
    let a = if p.c >= 4 { p.get(x, y, 3) } else { 1.0 };
    let l = |c: usize| img::srgb_decode(p.get(x, y, c)) * a;
    img::luma(l(0), l(1), l(2))
}

/// Brightest pixel's relative luminance over true black.
fn peak_luminance(p: &img::Img) -> f32 {
    let mut peak = 0.0_f32;
    for y in 0..p.h {
        for x in 0..p.w {
            peak = peak.max(over_black(p, x, y));
        }
    }
    peak
}

/// What the asset check measures: the peak and p95 over every covered pixel, and the median
/// light and alpha of the face (the clear middle of the pane, away from rims and the top band).
struct Stats {
    peak: f32,
    p95: f32,
    face_median: f32,
    face_alpha: f32,
}

fn stats(p: &img::Img) -> Stats {
    let mut all = Vec::new();
    let mut face = Vec::new();
    let mut face_a = Vec::new();
    let (x0, x1) = (p.w * 30 / 100, p.w * 70 / 100);
    let (y0, y1) = (p.h * 35 / 100, p.h * 80 / 100);
    for y in 0..p.h {
        for x in 0..p.w {
            let a = if p.c >= 4 { p.get(x, y, 3) } else { 1.0 };
            let l = over_black(p, x, y);
            if a > 0.0 {
                all.push(l);
            }
            if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
                face.push(l);
                face_a.push(a);
            }
        }
    }
    Stats {
        peak: all.iter().copied().fold(0.0, f32::max),
        p95: quantile(&mut all, 0.95),
        face_median: quantile(&mut face, 0.5),
        face_alpha: quantile(&mut face_a, 0.5),
    }
}

/// The `q` quantile of `v` (0 for an empty list).
fn quantile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q).round() as usize;
    v[i.min(v.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_keeps_the_cockpit_envelope_ratio() {
        const { assert!((SIZE.0 as f32 / SIZE.1 as f32 - 1440.0 / 560.0).abs() < 0.01) };
    }

    #[test]
    fn the_blade_fits_the_frame() {
        const FRAME_H: f32 = FRAME_W * SIZE.1 as f32 / SIZE.0 as f32;
        const {
            assert!(BLADE_W < FRAME_W);
            assert!(TOP_Y + ARC_RISE < FRAME_H / 2.0);
            assert!(BOTTOM_Y > -FRAME_H / 2.0);
            assert!(TAPER > 0.0 && TAPER < BLADE_W / 4.0);
        };
    }

    #[test]
    fn the_keys_move_the_streak_left_centre_right() {
        const { assert!(KEYS[0].1 < 0.0 && KEYS[1].1 == 0.0 && KEYS[2].1 > 0.0) };
        assert_eq!(KEYS[1].0, "combiner_plate");
    }

    #[test]
    fn tightening_alpha_keeps_the_look_over_black() {
        let mut p = img::Img::from_fn(2, 1, 4, |x, _| {
            if x == 0 {
                [0.9, 0.9, 0.9, 0.08]
            } else {
                [0.2, 0.4, 0.6, 1.0]
            }
        });
        let before = [over_black(&p, 0, 0), over_black(&p, 1, 0)];
        tighten_alpha(&mut p);
        assert!(p.get(0, 0, 3) < 0.08);
        assert!(p.get(1, 0, 3) < 1.0);
        for (x, b) in before.iter().enumerate() {
            assert!((over_black(&p, x, 0) - b).abs() < 2.0e-3);
        }
    }

    #[test]
    fn the_clamp_keeps_the_peak_under_the_static_ceiling() {
        let mut p = img::Img::from_fn(4, 4, 4, |_, _| [1.0, 1.0, 1.0, 1.0]);
        clamp_static(&mut p, STATIC_CAP);
        assert!(peak_luminance(&p) < STATIC_MAX);
    }

    #[test]
    fn the_quantile_of_a_ramp() {
        let mut v: Vec<f32> = (0..101).map(|i| i as f32 / 100.0).collect();
        assert!((quantile(&mut v, 0.95) - 0.95).abs() < 1.0e-6);
        assert_eq!(quantile(&mut [], 0.5), 0.0);
    }
}
