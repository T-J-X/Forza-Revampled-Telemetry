//! GeodesicWell's bespoke assets (`assets/clusters/geodesic_well/`, ledger
//! `assets/clusters/geodesic_well/ASSETS.md`). The well, the lattice, the rim and every figure are
//! drawn live by the kit; the one physical object is the puck, a polished steel ball bearing that
//! rolls in the well (board R2, R0 passed 2026-12-16: "a steel ball-bearing puck reflecting the
//! rim colour").
//!
//! Order (ComfyUI first, Blender last):
//! - **Studio plate (ComfyUI, SDXL + 4x-UltraSharp):** a 4096 × 2048 panorama of a dark studio
//!   with one long soft overhead panel and a faint horizon glow, seamless left to right: the
//!   world the steel mirrors (its sky band and its dark lower half).
//! - **Ball (Blender, Cycles):** a polished stainless sphere, ortho, seen 16° from above as the
//!   dash's camera sees the well's floor, lit by the plate on the world plus a key, an overhead
//!   softbox and a cool low strip. Three beauties at the kit's swing azimuths (rest −135°, −160°,
//!   −110°) for the lateral-G crossfade, and one rim pass: lights and world off, a white
//!   emissive ring where the well's rim sits, so the kit tints that reflection with the rim's
//!   stage colour.
//! - **Knee (here):** the beauties' linear luminance rolls off from [`KNEE`]`.0` towards
//!   [`KNEE`]`.1`, a knee and not a clamp, so the static glint stays under the OLED cap with
//!   its shape kept (Lead · Design, R0: "highlight under the knee (≤0.35)").
//!
//! `cargo run --release -p asset-forge -- build --set geodesic_well` (through
//! `gpu-lock run --lane local`). Every step is cached in the forge scratch by fingerprint. Set
//! `GEODESIC_WELL_PREVIEW=1` for a quick 512 px, 64-sample tuning run into the scratch only.
use crate::blender;
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::mat::metal;
use crate::hero::rig::SWING;
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::json;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/geodesic_well";
/// The dash's masters folder on the FH6 drive (AGENTS rule 14).
const MASTERS: &str = r"D:\FH6\dashes\geodesic_well\masters";

/// The studio plate.
const PLATE_PROMPT: &str = "360 degree equirectangular panorama of the inside of a vast dark \
    minimalist photo studio at night, one long soft white rectangular light panel high overhead, \
    a faint cool blue glow along the far horizon, matte black floor fading into darkness, black \
    walls, very low key, high dynamic range, photographic, wide panorama";
const PLATE_NEGATIVE: &str = "people, furniture, car, text, logo, watermark, window, sun, bright \
    daylight, colourful, frame, border, vignette, cartoon, illustration, blurry, jpeg artifacts, \
    distorted";
const PLATE_SEED: u64 = 145_201;
/// Plate size (2:1).
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// The plate's mean linear radiance on Blender's world: the steel's body reflects about F0 times
/// this, which keeps the body p95 inside the knee's quiet range.
const WORLD_MEAN: f32 = 0.06;

/// Ball master size (px, square) and Cycles samples.
const BALL_SIZE: usize = 4096;
const BALL_SAMPLES: u32 = 256;
/// Orthographic width in ball radii: the ball fills 2 / 2.2 of the frame.
const BALL_ORTHO: f32 = 2.2;
/// The camera looks down this many degrees (the dash's camera sees the well floor 9° to 19° from
/// above, hood to cockpit).
const BALL_TILT_DEG: f32 = 16.0;
/// Polished stainless: roughness (measured F0 from `hero::mat::metal::STEEL`).
const BALL_ROUGHNESS: f32 = 0.06;
/// Runtime sprite size (px): the ball is 40 to 52 px on screen, so this is about 2.5x.
const SPRITE: usize = 128;
const BLENDER_SEED: u64 = 145_301;

/// Emissive studio panels in the camera's frame: name, azimuth offset from the key (degrees,
/// clockwise on screen), elevation above the screen plane towards the viewer (degrees), size in
/// radii (w, h), distance in radii, radiance (linear RGB, emission strength).
struct Panel {
    name: &'static str,
    az_off: f32,
    el: f32,
    size: [f32; 2],
    dist: f32,
    radiance: [f32; 3],
}

const PANELS: [Panel; 3] = [
    Panel {
        name: "key",
        az_off: 0.0,
        el: 38.0,
        size: [0.9, 0.6],
        dist: 7.0,
        radiance: [2.2, 2.2, 2.2],
    },
    Panel {
        name: "sky",
        az_off: 45.0,
        el: 62.0,
        size: [6.0, 2.2],
        dist: 7.0,
        radiance: [0.24, 0.25, 0.27],
    },
    Panel {
        name: "strip",
        az_off: 180.0,
        el: 8.0,
        size: [5.0, 0.35],
        dist: 7.0,
        radiance: [0.38, 0.44, 0.52],
    },
];

/// The well's rim, in ball radii, for the rim pass: ring radius (the rim at ρ = s, 330 px, over a
/// 26 px ball), height above the ball's centre (the rim stands 0.39 D above the well's bottom),
/// tube radius (the rim's 9 px stroke).
const RIM: [f32; 3] = [12.7, 1.1, 0.17];

/// Knee on linear luminance: unchanged up to `.0`, then rolled off towards `.1`, never above it.
const KNEE: (f32, f32) = (0.13, 0.35);

/// The ball's Blender scene. Reads `ARGS` (see [`build`]): one render per entry of `variants`.
pub const BALL: &str = r#"
P = ARGS
sc = reset()
dev = gpu_cycles(sc, samples=P['samples'], denoise=True, bounces=12)
log('device', dev)
resolution(sc, P['size'], P['size'])
view(sc, 'Standard')
sc.render.filter_size = 1.5

# The ball: radius 1 at the origin, z up.
bm = bmesh.new()
bmesh.ops.create_uvsphere(bm, u_segments=256, v_segments=128, radius=1.0)
for f in bm.faces:
    f.smooth = True
ball = mesh_obj('ball', bm)
m, nt = new_mat('steel')
bsdf = node(nt, 'ShaderNodeBsdfPrincipled')
bsdf.inputs['Base Color'].default_value = (P['f0'][0], P['f0'][1], P['f0'][2], 1.0)
bsdf.inputs['Metallic'].default_value = 1.0
bsdf.inputs['Roughness'].default_value = P['roughness']
mo = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, bsdf.outputs[0], mo.inputs['Surface'])
ball.data.materials.append(m)

# The camera: ortho, looking down `tilt` degrees at the ball.
t = math.radians(P['tilt'])
d = 30.0
cd = bpy.data.cameras.new('cam')
cd.type = 'ORTHO'
cd.ortho_scale = P['ortho']
cd.clip_start = 0.01
cd.clip_end = 200.0
cam = bpy.data.objects.new('cam', cd)
cam.location = (0.0, -d * math.cos(t), d * math.sin(t))
cam.rotation_euler = (Vector((0.0, 0.0, 0.0)) - cam.location).to_track_quat('-Z', 'Y').to_euler()
link(cam)
sc.camera = cam
R = Vector((1.0, 0.0, 0.0))
U = Vector((0.0, math.sin(t), math.cos(t)))
V = Vector((0.0, -math.cos(t), math.sin(t)))

def screen_dir(az, el):
    # az clockwise from 3 o'clock on screen (y down), el above the screen plane to the viewer.
    a, e = math.radians(az), math.radians(el)
    return (R * (math.cos(a) * math.cos(e)) + U * (-math.sin(a) * math.cos(e)) + V * math.sin(e)).normalized()

def emitter(name, loc, size, radiance):
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=1, y_segments=1, size=0.5)
    ob = mesh_obj(name, bm)
    ob.scale = (size[0], size[1], 1.0)
    ob.location = loc
    ob.rotation_euler = (Vector((0.0, 0.0, 0.0)) - Vector(loc)).to_track_quat('Z', 'Y').to_euler()
    mm, mt = new_mat(name + '_em')
    em = node(mt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (radiance[0], radiance[1], radiance[2], 1.0)
    em.inputs['Strength'].default_value = 1.0
    out = node(mt, 'ShaderNodeOutputMaterial')
    lk(mt, em.outputs[0], out.inputs['Surface'])
    ob.data.materials.append(mm)
    ob.visible_camera = False
    ob.visible_shadow = False
    return ob

# The world: the ComfyUI plate (or black), camera-invisible.
w = bpy.data.worlds.new('gw_world')
sc.world = w
try:
    w.use_nodes = True
except Exception:
    pass
wt = w.node_tree
wt.nodes.clear()
wo = node(wt, 'ShaderNodeOutputWorld')
bg = node(wt, 'ShaderNodeBackground')
lk(wt, bg.outputs[0], wo.inputs['Surface'])
env = node(wt, 'ShaderNodeTexEnvironment')
env.image = bpy.data.images.load(P['plate'], check_existing=True)
tc = node(wt, 'ShaderNodeTexCoord')
mp = node(wt, 'ShaderNodeMapping')
lk(wt, tc.outputs['Generated'], mp.inputs['Vector'])
lk(wt, mp.outputs[0], env.inputs['Vector'])
lk(wt, env.outputs['Color'], bg.inputs['Color'])
try:
    w.cycles_visibility.camera = False
except Exception:
    pass

# The rim ring for the rim pass.
rim = P['rim']
bpy.ops.mesh.primitive_torus_add(major_radius=rim[0], minor_radius=rim[2], major_segments=512, minor_segments=24, location=(0.0, 0.0, rim[1]))
ring = bpy.context.active_object
ring.name = 'rim'
rm, rt = new_mat('rim_em')
rem = node(rt, 'ShaderNodeEmission')
rem.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
rem.inputs['Strength'].default_value = 1.0
rout = node(rt, 'ShaderNodeOutputMaterial')
lk(rt, rem.outputs[0], rout.inputs['Surface'])
ring.data.materials.append(rm)
ring.visible_camera = False
ring.visible_shadow = False

panels = []
for v in P['variants']:
    for ob in panels:
        bpy.data.objects.remove(ob, do_unlink=True)
    panels = []
    if v['lit']:
        for p in P['panels']:
            dr = screen_dir(v['az'] + p['az_off'], p['el'])
            panels.append(emitter(p['name'], tuple(dr * p['dist']), p['size'], p['radiance']))
        bg.inputs['Strength'].default_value = P['world_strength']
        mp.inputs['Rotation'].default_value = (0.0, 0.0, math.radians(P['world_rot'] + v['az'] - P['rest_az']))
        ring.hide_render = True
    else:
        bg.inputs['Strength'].default_value = 0.0
        ring.hide_render = False
    save(sc, os.path.join(OUT, 'ball_' + v['name'] + '.exr'), exr=True)
done()
"#;

/// One render of the ball.
struct Variant {
    name: &'static str,
    az: f32,
    lit: bool,
}

const VARIANTS: [Variant; 4] = [
    Variant {
        name: "rest",
        az: SWING[0],
        lit: true,
    },
    Variant {
        name: "swing_l",
        az: SWING[1],
        lit: true,
    },
    Variant {
        name: "swing_r",
        az: SWING[2],
        lit: true,
    },
    Variant {
        name: "rim",
        az: SWING[0],
        lit: false,
    },
];

/// Luminance statistics of a plate's covered pixels (straight linear colour, alpha above 0.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lum {
    /// Median.
    pub p50: f32,
    /// 95th percentile.
    pub p95: f32,
    /// 99th percentile.
    pub p99: f32,
    /// Maximum.
    pub max: f32,
}

impl std::fmt::Display for Lum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "p50 {:.3}, p95 {:.3}, p99 {:.3}, max {:.3}",
            self.p50, self.p95, self.p99, self.max
        )
    }
}

/// Builds the studio plate (ComfyUI), the ball (Blender), the knee and the sprites, copies the
/// masters to the FH6 drive and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let preview = std::env::var_os("GEODESIC_WELL_PREVIEW").is_some();
    let out_dir = ctx.abs(DIR);
    let scratch = ctx.scratch("geodesic_well")?;
    let render_dir = scratch.join(if preview { "ball_preview" } else { "ball" });
    let masters = masters_dir();
    let mut rows = Vec::new();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the studio plate (the world the steel mirrors).
    let plate_path = studio_plate(ctx, &scratch)?;
    let plate = img::load(&plate_path)?.to_channels(3);
    let plate_mean = plate.data.iter().map(|v| img::srgb_decode(*v)).sum::<f32>() / plate.data.len().max(1) as f32;
    let world_strength = WORLD_MEAN / plate_mean.max(1e-3);
    println!("  plate mean linear {plate_mean:.4} -> world strength {world_strength:.3}");
    if !preview {
        copy_master(
            masters.as_deref(),
            &plate_path,
            "studio_plate_master.png",
            &mut master_rows,
        );
    }

    // 2. Blender: the ball, three beauties and the rim pass.
    let (size, samples) = if preview { (512, 64) } else { (BALL_SIZE, BALL_SAMPLES) };
    let params = json!({
        "out": render_dir.to_string_lossy(),
        "seed": BLENDER_SEED,
        "size": size,
        "samples": samples,
        "ortho": BALL_ORTHO,
        "tilt": BALL_TILT_DEG,
        "f0": metal::STEEL,
        "roughness": BALL_ROUGHNESS,
        "plate": plate_path.to_string_lossy(),
        "world_strength": world_strength,
        "world_rot": 0.0,
        "rest_az": SWING[0],
        "rim": RIM,
        "panels": PANELS.iter().map(|p| json!({
            "name": p.name, "az_off": p.az_off, "el": p.el, "size": p.size,
            "dist": p.dist, "radiance": p.radiance,
        })).collect::<Vec<_>>(),
        "variants": VARIANTS.iter().map(|v| json!({"name": v.name, "az": v.az, "lit": v.lit})).collect::<Vec<_>>(),
    });
    let plate_bytes = crate::ctx::read(&plate_path)?;
    let fp = fingerprint(&[BALL.as_bytes(), params.to_string().as_bytes(), &plate_bytes]);
    let fp_path = render_dir.join("ball.fp");
    let all_there = VARIANTS
        .iter()
        .all(|v| render_dir.join(format!("ball_{}.exr", v.name)).is_file());
    if all_there && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender ball (fresh)");
    } else {
        println!(
            "  blender ball ({size} px, {samples} samples, {} renders)",
            VARIANTS.len()
        );
        blender::run(&ctx.paths, "geodesic_well_ball", BALL, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    // 3. Knee, masters and sprites.
    if !preview {
        std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    }
    let mut stats = Vec::new();
    for v in &VARIANTS {
        let exr = render_dir.join(format!("ball_{}.exr", v.name));
        let raw = img::load_exr(&exr)?.to_channels(4);
        let (master, sprite_name, what) = if v.lit {
            let before = luminance_stats(&raw);
            let kneed = knee(&raw);
            let after = luminance_stats(&kneed);
            println!("  {}: before knee {before}; after {after}", v.name);
            stats.push((v.name, v.az, before, after));
            (kneed, format!("ball_{}.png", v.name), "beauty")
        } else {
            (rim_mask(&raw), "ball_rim.png".to_string(), "rim")
        };
        let master_path = render_dir.join(format!("ball_{}_master.png", v.name));
        if what == "beauty" {
            img::save_png(&encode_srgb(&master), &master_path, true, true)?;
        } else {
            img::save_png(&master, &master_path, true, false)?;
        }
        let sprite = downsample(&master, SPRITE);
        let sprite_path = if preview {
            render_dir.join(&sprite_name)
        } else {
            out_dir.join(&sprite_name)
        };
        if what == "beauty" {
            img::save_png(&encode_srgb(&sprite), &sprite_path, false, true)?;
        } else {
            img::save_png(&sprite, &sprite_path, false, false)?;
        }
        if !preview {
            copy_master(
                masters.as_deref(),
                &master_path,
                &format!("ball_{}_master.png", v.name),
                &mut master_rows,
            );
            copy_master(
                masters.as_deref(),
                &exr,
                &format!("ball_{}.exr", v.name),
                &mut master_rows,
            );
            let kb = std::fs::metadata(&sprite_path).map_or(0, |m| m.len() / 1024);
            rows.push(sprite_row(&sprite_name, v, kb, &stats));
        }
    }
    if preview {
        println!("  preview written to {}", render_dir.display());
        return Ok(());
    }

    // The cluster's own ledger.
    let mut md = String::from(
        "# GeodesicWell assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set geodesic_well` (recipe `tools/asset-forge/src/recipes/geodesic_well.rs`), on the PC's card under `gpu-lock run --lane local`. The well, lattice, rim and figures are drawn live by the kit; these are the steel ball bearing that rolls in the well. The cluster draws a procedural steel ball when a file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let _ = writeln!(
        md,
        "\nThe studio plate (no runtime file) is the world of every beauty: comfyui:geodesic_well::studio_plate (SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, seam column repainted at denoise 0.55, 4x-UltraSharp, {}x{}) seed={PLATE_SEED} prompt=\"{PLATE_PROMPT}\"; CreativeML Open RAIL++-M output (SDXL).\n\nKnee: linear relative luminance unchanged up to {}, then `k + (c - k)(1 - exp(-(L - k)/(c - k)))` towards {} (never above); colour scaled by the luminance ratio.",
        PLATE_SIZE.0, PLATE_SIZE.1, KNEE.0, KNEE.1
    );
    md.push_str(&format!(
        "\n## 4K masters (FH6 drive, `{MASTERS}`)\n\n| File | What it is |\n|---|---|\n"
    ));
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ ({} sprites + ASSETS.md)", VARIANTS.len());
    Ok(())
}

fn sprite_row(name: &str, v: &Variant, kb: u64, stats: &[(&str, f32, Lum, Lum)]) -> String {
    let common = format!(
        "blender:geodesic_well::BALL (Cycles, {BALL_SIZE} px, {BALL_SAMPLES} samples, seed={BLENDER_SEED}; stainless F0 {:?}, roughness {BALL_ROUGHNESS}; ortho, {BALL_TILT_DEG}° from above)",
        metal::STEEL
    );
    if v.lit {
        let st = stats
            .iter()
            .find(|s| s.0 == v.name)
            .map(|s| format!("after the knee {}", s.3))
            .unwrap_or_default();
        format!(
            "| `{name}` | beauty, sRGB, straight alpha | {SPRITE}x{SPRITE} | {kb} KB | {common}, key at {}°, world = the studio plate at mean radiance {WORLD_MEAN}, key / overhead softbox / cool strip; knee {:?}; {st} | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | the puck at {}; the cluster crossfades the three by lateral G. Master `ball_{}_master.png` (16-bit) and `ball_{}.exr` |",
            v.az,
            KNEE,
            match v.name {
                "rest" => "rest",
                "swing_l" => "the left swing",
                _ => "the right swing",
            },
            v.name,
            v.name
        )
    } else {
        format!(
            "| `{name}` | mask, linear grey + alpha (white = the rim's reflection at radiance 1) | {SPRITE}x{SPRITE} | {kb} KB | {common}, lights and world off, a white emissive ring of radius {} radii at {} radii above the centre, tube {} | MIT (asset-forge) | the rim's reflection in the steel, tinted live with the rim's stage colour and brightness. Master `ball_rim_master.png` (16-bit) and `ball_rim.exr` |",
            RIM[0], RIM[1], RIM[2]
        )
    }
}

/// The masters folder on the FH6 drive, when it is mounted.
fn masters_dir() -> Option<PathBuf> {
    let root = std::env::var_os("FH6_MASTERS").map_or_else(|| PathBuf::from(MASTERS), PathBuf::from);
    if std::fs::create_dir_all(&root).is_err() || !root.is_dir() {
        println!(
            "  masters folder {} is not mounted; masters stay in the forge scratch",
            root.display()
        );
        return None;
    }
    Some(root)
}

/// Copies a master (when the drive is mounted) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>) {
    let what = if name == "studio_plate_master.png" {
        "the ComfyUI studio panorama, the world of every beauty"
    } else if name.ends_with(".exr") {
        "a Cycles render, 32-bit float EXR, scene-linear, straight alpha"
    } else if name.starts_with("ball_rim") {
        "the rim pass as a 16-bit linear mask"
    } else {
        "a beauty after the knee, 16-bit sRGB, straight alpha"
    };
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: FH6 drive not mounted)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

/// Relative luminance of linear RGB.
fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The knee curve on one luminance value.
fn knee_curve(l: f32) -> f32 {
    let (k, c) = KNEE;
    if l <= k {
        l
    } else {
        k + (c - k) * (1.0 - (-(l - k) / (c - k)).exp())
    }
}

/// Applies [`knee_curve`] to each pixel's luminance, scaling its colour by the ratio.
fn knee(raw: &Img) -> Img {
    Img::from_fn(raw.w, raw.h, 4, |x, y| {
        let (r, g, b, a) = (
            raw.get(x, y, 0).max(0.0),
            raw.get(x, y, 1).max(0.0),
            raw.get(x, y, 2).max(0.0),
            raw.get(x, y, 3).clamp(0.0, 1.0),
        );
        let l = luma(r, g, b);
        let s = if l > 1e-6 { knee_curve(l) / l } else { 1.0 };
        [r * s, g * s, b * s, a]
    })
}

/// The rim pass as a grey mask: luminance, with the ball's alpha.
fn rim_mask(raw: &Img) -> Img {
    Img::from_fn(raw.w, raw.h, 2, |x, y| {
        let l = luma(
            raw.get(x, y, 0).max(0.0),
            raw.get(x, y, 1).max(0.0),
            raw.get(x, y, 2).max(0.0),
        );
        [l.clamp(0.0, 1.0), raw.get(x, y, 3).clamp(0.0, 1.0), 0.0, 0.0]
    })
}

/// Luminance statistics over the covered pixels.
fn luminance_stats(im: &Img) -> Lum {
    let mut v: Vec<f32> = (0..im.h)
        .flat_map(|y| (0..im.w).map(move |x| (x, y)))
        .filter(|&(x, y)| im.get(x, y, 3) > 0.5)
        .map(|(x, y)| luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2)))
        .collect();
    if v.is_empty() {
        return Lum {
            p50: 0.0,
            p95: 0.0,
            p99: 0.0,
            max: 0.0,
        };
    }
    v.sort_by(f32::total_cmp);
    let at = |q: f32| v[((v.len() - 1) as f32 * q).round() as usize];
    Lum {
        p50: at(0.5),
        p95: at(0.95),
        p99: at(0.99),
        max: v[v.len() - 1],
    }
}

/// Straight linear colour to straight sRGB-encoded colour (alpha untouched).
fn encode_srgb(im: &Img) -> Img {
    let mut out = im.clone();
    let c = out.c;
    for (i, v) in out.data.iter_mut().enumerate() {
        if c < 2 || i % c != c - 1 {
            *v = img::srgb_encode(*v);
        }
    }
    out
}

/// Downsamples straight-alpha linear colour without dark fringes: premultiply, box-resample,
/// unpremultiply.
fn downsample(im: &Img, size: usize) -> Img {
    let c = im.c;
    let mut pre = im.clone();
    for px in pre.data.chunks_mut(c) {
        let a = px[c - 1];
        for v in &mut px[..c - 1] {
            *v *= a;
        }
    }
    let mut small = pre.resize(size, size, false);
    for px in small.data.chunks_mut(c) {
        let a = px[c - 1];
        if a > 1e-6 {
            for v in &mut px[..c - 1] {
                *v = (*v / a).min(1.0);
            }
        }
    }
    small
}

/// Generates the studio panorama: txt2img near 1 MP, roll by half the width, repaint the seam
/// column, 4x upscale, resize to [`PLATE_SIZE`], and cross-fade the outer seam.
fn studio_plate(ctx: &Ctx, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("studio_plate.png");
    let mut job = Job::new(PLATE_PROMPT, PLATE_NEGATIVE, PLATE_SEED);
    job.size = (1408, 704);
    job.steps = 32;
    job.prefix = "fh6_geodesic_well_plate".into();
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), b"x-seam v1"]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui studio plate (fresh)");
        return Ok(out);
    }
    println!("  comfyui studio plate (SDXL, {}x{})", PLATE_SIZE.0, PLATE_SIZE.1);
    let c = Comfy::connect(&ctx.paths)?;
    let models = Models::probe(&c);
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    let decode = |bytes: Vec<Vec<u8>>, what: &str| -> Result<Img> {
        let b = bytes
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", format!("{what}: no image")))?;
        let tmp = scratch.join(format!("{what}.png"));
        img::write_file(&tmp, &b)?;
        img::load(&tmp)
    };
    let base = decode(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, "plate_base")?.to_channels(3);
    let (w, h) = (base.w, base.h);
    let rolled = Img::from_fn(w, h, 3, |x, y| {
        let sx = (x + w / 2) % w;
        [base.get(sx, y, 0), base.get(sx, y, 1), base.get(sx, y, 2), 1.0]
    });
    let mask = Img::from_fn(w, h, 3, |x, _| {
        let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() / (w as f32 * 0.06);
        let v = 1.0 - img::smoothstep(0.6, 1.0, dx);
        [v, v, v, 1.0]
    });
    let up = c.upload_image("fh6_gw_plate_rolled.png", &img::encode_png(&rolled, false, true)?)?;
    let mk = c.upload_image("fh6_gw_plate_seam.png", &img::encode_png(&mask, false, false)?)?;
    let mut seam = job.clone();
    seam.init = Some((up, 0.55));
    seam.mask = Some(mk);
    seam.upscale = Some(crate::paths::UPSCALER.into());
    seam.prefix = "fh6_geodesic_well_plate_seam".into();
    let big = decode(
        c.run_retry(&sdxl::build(&seam), Duration::from_secs(900))?,
        "plate_seam",
    )?
    .to_channels(3);
    c.free();
    let plate = big.resize(PLATE_SIZE.0, PLATE_SIZE.1, false);
    let (pw, ph) = (plate.w, plate.h);
    let band = pw as f32 * 0.02;
    let guarded = Img::from_fn(pw, ph, 3, |x, y| {
        let d = (x as f32 + 0.5).min(pw as f32 - x as f32 - 0.5);
        let k = img::smoothstep(0.0, band, d);
        let sx = (x + pw / 2) % pw;
        let mut px = [0.0_f32; 4];
        for (ch, v) in px.iter_mut().enumerate().take(3) {
            *v = plate.get(x, y, ch) * k + plate.get(sx, y, ch) * (1.0 - k);
        }
        px
    });
    img::save_png(&guarded, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knee_keeps_the_body_and_never_passes_the_cap() {
        assert_eq!(knee_curve(0.05), 0.05);
        assert_eq!(knee_curve(KNEE.0), KNEE.0);
        let mut last = 0.0;
        for i in 0..200 {
            let l = i as f32 * 0.05;
            let y = knee_curve(l);
            assert!(y >= last, "monotonic at {l}");
            assert!(y <= KNEE.1, "never above the cap at {l}");
            last = y;
        }
        // Continuous slope 1 at the knee: just above it the curve still follows the input.
        let e = 1e-3;
        assert!((knee_curve(KNEE.0 + e) - (KNEE.0 + e)).abs() < 1e-5);
    }

    #[test]
    fn the_knee_keeps_hue() {
        let raw = Img::from_fn(1, 1, 4, |_, _| [2.0, 1.0, 0.5, 1.0]);
        let k = knee(&raw);
        let (r, g, b) = (k.get(0, 0, 0), k.get(0, 0, 1), k.get(0, 0, 2));
        assert!((r / g - 2.0).abs() < 1e-4 && (g / b - 2.0).abs() < 1e-4);
        assert!(luma(r, g, b) < KNEE.1);
    }

    #[test]
    fn downsampling_leaves_no_dark_fringe() {
        // A white disc on transparent black: every covered output pixel stays white.
        let im = Img::from_fn(64, 64, 4, |x, y| {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let a = if dx * dx + dy * dy < 900.0 { 1.0 } else { 0.0 };
            [a, a, a, a]
        });
        let s = downsample(&im, 16);
        for px in s.data.chunks(4) {
            if px[3] > 0.01 {
                assert!(px[0] > 0.99, "fringe {px:?}");
            }
        }
    }

    #[test]
    fn the_rim_ring_sits_where_the_well_rim_is() {
        // 330 px rim radius over a 26 px ball, the cockpit view's numbers.
        assert!((RIM[0] - 330.0 / 26.0).abs() < 0.1);
        const { assert!(RIM[1] > 0.0 && RIM[2] < 0.5) };
    }
}
