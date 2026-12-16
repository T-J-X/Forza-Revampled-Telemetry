//! StarSailOrigami bespoke assets (`assets/clusters/star_sail_origami/`, ledger
//! `assets/clusters/star_sail_origami/ASSETS.md`), set `star_sail_origami`.
//!
//! **Film crinkle v6: a cloth simulation.** This is the LIBRARY GAP of the dash's `RESEARCH.md`
//! section 8: crinkled aluminised polyimide film, as on IKAROS, ACS3 and NanoSail-D (`ref_07`).
//! History:
//! - The SDXL tiles (`film_crinkle_v1`, `_v2`) failed at 1:1.
//! - v3c (Voronoi slope shade) was sent back by Lead · Design at stage 4 as cracked plaster.
//! - v4 and v5 (hand-drawn fold tents) were sent back by Tools · Asset check as cellophane shards.
//!
//! After the second BACK, the Project Lead changed the method (2026-12-16): the film is made
//! physically, and the folds come from the simulation.
//! - **Sim ([`CLOTH_BPY`]):** headless Blender, CPU physics only, with no render and no GPU device
//!   (`-b -t 4`; Lead · Efficiency's terms of 2026-12-16 allow this outside `gpu.lock`). A
//!   [`GRID`]-cut sheet carries a small random lift. Its border is pinned and drawn in (squeezed to
//!   [`SQUEEZE`]), so the sheet buckles, while two pinned tension patches are pulled apart. Then it
//!   relaxes a little. Subdivision x2 smooths the result. The vertex grid is cached in the masters
//!   folder ([`CLOTH_CACHE`]) with its parameters, and the sim runs again only when they change.
//! - **Bake:** the sheet's centre ([`CROP`] of its half-width) is rasterized to a [`MASTER`] px
//!   height: the triangles of the grid, keeping the topmost surface where the film folds over.
//!   Then `img::make_seamless` makes it wrap.
//! - **Fine crinkle:** ridged periodic noise between the folds, about ±3 % of the diffuse, plus
//!   sparse 1 to 2 px glints.
//! - **Shading:** two maps, lit by the dash's rest light (azimuth -135 deg, elevation 40 deg).
//!   - `film_crinkle_shade.png` is a gentle diffuse, Multiplied over each facet, with a linear mean
//!     of [`SHADE_MEAN`] and sd [`SHADE_SD`] (±14 %).
//!   - `film_crinkle_spec.png` is a narrow lobe on the folds that face the key. The dash Adds it
//!     with a per-facet gain that keeps the facet at 0.35 or under.
//!   - Both maps are 8-bit sRGB, since the kit decodes every PNG as sRGB.
//!
//! `cargo run --release -p asset-forge -- --masters star_sail_origami build --set
//! star_sail_origami`. The 4096 px masters and the sim cache go to the dash's masters folder, in
//! `film_crinkle_v6\`.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img;
use crate::procedural;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/star_sail_origami";
/// Build size (2x) and runtime size (px).
const MASTER: usize = 4096;
const RUNTIME: usize = 2048;
/// Versioned master subfolder, and the sim cache inside it.
const VERSION: &str = "film_crinkle_v6";
const CLOTH_CACHE: &str = "cloth";
/// Seed of the sheet's lift and of the fine crinkle.
const SEED: u64 = 700_206;
/// The sim: grid cuts, frames, border squeeze (x, y), pull of the tension patches (BU, on a 2 BU
/// sheet), the tension points, and the starting lift.
const GRID: u32 = 180;
const FRAMES: u32 = 70;
const SQUEEZE: [f32; 2] = [0.80, 0.84];
const PULL: f32 = 0.16;
const TENSION: [[f32; 2]; 2] = [[-0.38, 0.30], [0.42, -0.28]];
const LIFT: f32 = 0.012;
const WAVES: u32 = 12;
/// Blender's worker threads (Lead · Efficiency: builds keep their cores).
const THREADS: &str = "4";
/// The baked square: this share of the sheet's half-width round its centre.
const CROP: f32 = 0.52;
/// The seamless blend band (share of the tile).
const SEAM_BAND: f32 = 0.12;
/// The diffuse tile's linear mean (the dash fills a facet at `tone / SHADE_MEAN`) and its sd.
const SHADE_MEAN: f32 = 0.55;
const SHADE_SD: f32 = 0.075;
/// Fold height (tile units) to slope.
const SLOPE: f32 = 0.50;
/// The fine crinkle's slope per unit of its normalised noise, per tile width (its diffuse share is
/// about ±3 %).
const FINE_SLOPE: f32 = 0.06 / 2048.0;
/// The fine crinkle's octaves: lattice cells per tile and weight.
const FINE_OCTAVES: [(i64, f32); 3] = [(43, 1.0), (93, 0.6), (205, 0.35)];
/// The specular lobe's exponent on `n . h` (narrow: only folds turned toward the key).
const SPEC_EXP: i32 = 80;
/// The dash's rest light in screen axes (x right, y down, z toward the viewer): azimuth -135 deg,
/// elevation 40 deg (`miura::light_dir`).
const REST_LIGHT: [f32; 3] = [-0.541_675, -0.541_675, 0.642_788];

/// The cloth sim (bpy, after `recipes::PRELUDE`). It writes `cloth_verts.bin`: the subdivided
/// grid's evaluated positions as little-endian f32 triples, row by row (rows along +y, columns
/// along +x), and `cloth_meta.json` with the grid's side.
const CLOTH_BPY: &str = r##"
# A pinned sheet: its border is drawn in (compression, so it buckles) while two tension patches
# are pulled apart along a diagonal; the cloth sim makes the folds, then it relaxes a little.
G = int(ARGS.get('grid', 180))
END = int(ARGS.get('frames', 70))
sc = reset()
sc.frame_start, sc.frame_end = 1, END
sc.gravity = (0.0, 0.0, 0.0)
bpy.ops.mesh.primitive_grid_add(x_subdivisions=G, y_subdivisions=G, size=2.0)
ob = bpy.context.active_object
me = ob.data
rnd = random.Random(SEED)
# symmetry breakers: a little low-frequency lift plus per-vertex jitter
waves = [(rnd.uniform(2, 14), rnd.uniform(0, 6.283), rnd.uniform(0, 6.283), rnd.uniform(0, 6.283)) for _ in range(int(ARGS.get('waves', 6)))]
for v in me.vertices:
    x, y = v.co.x, v.co.y
    z = sum(float(ARGS.get('lift', 0.004)) / f * math.sin(f * (x * math.cos(a) + y * math.sin(a)) + p) for f, a, p, _ in waves)
    v.co.z = z + rnd.uniform(-0.0015, 0.0015)
TENS = ARGS.get('tension', [[-0.38, 0.30], [0.42, -0.28]])
PULL = float(ARGS.get('pull', 0.14))
SQX, SQY = float(ARGS.get('squeeze_x', 0.86)), float(ARGS.get('squeeze_y', 0.90))
PATCH = float(ARGS.get('patch', 0.05))
pin = ob.vertex_groups.new(name='pin')
edge = 2.0 / G * 1.5
ids_border, ids_patch = [], {}
for v in me.vertices:
    x, y = v.co.x, v.co.y
    if abs(x) > 1.0 - edge or abs(y) > 1.0 - edge:
        ids_border.append(v.index)
    for k, (tx, ty) in enumerate(TENS):
        if (x - tx) ** 2 + (y - ty) ** 2 < PATCH * PATCH:
            ids_patch[v.index] = k
pin.add(ids_border, 1.0, 'REPLACE')
pin.add(list(ids_patch.keys()), 1.0, 'REPLACE')
ob.shape_key_add(name='Basis')
key = ob.shape_key_add(name='Pull')
c = [sum(t[0] for t in TENS) / len(TENS), sum(t[1] for t in TENS) / len(TENS)]
for i in ids_border:
    co = me.vertices[i].co
    key.data[i].co = Vector((co.x * SQX, co.y * SQY, co.z))
for i, k in ids_patch.items():
    co = me.vertices[i].co
    tx, ty = TENS[k]
    dx, dy = tx - c[0], ty - c[1]
    n = math.hypot(dx, dy) or 1.0
    key.data[i].co = Vector((co.x + PULL * dx / n, co.y + PULL * dy / n, co.z))
key.value = 0.0
key.keyframe_insert('value', frame=1)
key.value = 1.0
key.keyframe_insert('value', frame=int(END * 0.5))
key.value = float(ARGS.get('relax', 0.9))
key.keyframe_insert('value', frame=int(END * 0.8))
cl = ob.modifiers.new('Cloth', 'CLOTH')
s = cl.settings
s.quality = int(ARGS.get('quality', 8))
s.mass = 0.15
s.tension_stiffness = float(ARGS.get('tension_k', 40))
s.compression_stiffness = float(ARGS.get('compression_k', 40))
s.shear_stiffness = 10
s.bending_stiffness = float(ARGS.get('bending', 0.05))
s.air_damping = 1.0
s.vertex_group_mass = 'pin'
s.pin_stiffness = 1.0
s.effector_weights.gravity = 0.0
cl.collision_settings.use_collision = False
cl.collision_settings.use_self_collision = bool(ARGS.get('self_collision', False))
cl.collision_settings.self_distance_min = 0.002
cl.point_cache.frame_start, cl.point_cache.frame_end = 1, END
import time
t0 = time.time()
for f in range(1, END + 1):
    sc.frame_set(f)
log('sim', END, 'frames in', round(time.time() - t0, 1), 's')
SUB = int(ARGS.get('subdiv', 2))
sub = ob.modifiers.new('Subsurf', 'SUBSURF')
sub.levels = SUB
sub.render_levels = SUB
import struct
def grab():
    dg = bpy.context.evaluated_depsgraph_get()
    ev = ob.evaluated_get(dg)
    m = ev.to_mesh()
    pts = [v.co.copy() for v in m.vertices]
    ev.to_mesh_clear()
    return pts
pos = grab()
# the same subdivided grid flat (no cloth, no shape key) gives each vertex its row and column
cl.show_viewport = False
ob.data.shape_keys.key_blocks['Pull'].mute = True
flat = grab()
n = int(round(math.sqrt(len(flat))))
step = 2.0 / (n - 1)
by_y = sorted(range(len(flat)), key=lambda i: flat[i].y)
order = []
for r in range(n):
    order += sorted(by_y[r * n:(r + 1) * n], key=lambda i: flat[i].x)
buf = bytearray()
for i in order:
    p = pos[i]
    buf += struct.pack('<3f', p.x, p.y, p.z)
open(os.path.join(OUT, 'cloth_verts.bin'), 'wb').write(bytes(buf))
json.dump({'grid': n, 'count': len(flat)}, open(os.path.join(OUT, 'cloth_meta.json'), 'w'))
zs = [p.z for p in pos]
log('grid', n, 'z range', round(min(zs), 4), round(max(zs), 4))
print('FORGE-OK')
"##;

/// Builds the set: the film's diffuse and specular maps.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let vdir = ctx.paths.masters.as_deref().map(|d| d.join(VERSION));
    let cache = vdir
        .clone()
        .unwrap_or_else(|| ctx.paths.scratch.join("star_sail_origami"))
        .join(CLOTH_CACHE);
    let (side, verts) = cloth(&ctx.paths.blender, &cache)?;
    println!("  film crinkle v6: cloth sheet {side}x{side}, baked at {MASTER} px");
    let height = img::make_seamless(&bake(&verts, side, MASTER), SEAM_BAND);
    let fine = fine_crinkle(MASTER, SEED);
    let (diffuse, spec) = shade(&height, &fine);
    let shade_rt = srgb(&diffuse.resize(RUNTIME, RUNTIME, true));
    let spec_rt = srgb(&spec.resize(RUNTIME, RUNTIME, true));
    let shade_out = ctx.abs(&format!("{DIR}/film_crinkle_shade.png"));
    let spec_out = ctx.abs(&format!("{DIR}/film_crinkle_spec.png"));
    img::save_png(&shade_rt, &shade_out, false, true)?;
    img::save_png(&spec_rt, &spec_out, false, true)?;

    let mut master_note = String::new();
    match vdir {
        Some(vdir) => {
            std::fs::create_dir_all(&vdir).map_err(|e| io_err(&vdir, e))?;
            let (lo, hi) = min_max(&height);
            let mut grey = height.clone();
            for v in &mut grey.data {
                *v = (*v - lo) / (hi - lo).max(1e-9);
            }
            let masters: [(&img::Img, &str, bool); 3] = [
                (&grey, "film_crinkle_height_master.png", true),
                (&srgb(&diffuse), "film_crinkle_shade_master.png", false),
                (&srgb(&spec), "film_crinkle_spec_master.png", false),
            ];
            for (image, name, sixteen) in masters {
                if let Err(e) = img::save_png(image, &vdir.join(name), sixteen, !sixteen) {
                    eprintln!("  {name} not written: {e}");
                    master_note = " (some not written: see the build log)".into();
                }
            }
        }
        None => master_note = " (not written: no `--masters` folder)".into(),
    }

    let kb = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# StarSailOrigami assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset of the dash is also the pre-build kit swatch `brushed_film_hairline`.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let generator = format!(
        "blender-cloth:star_sail_origami v6 (sheet {GRID} cuts, border squeezed to {}x{}, 2 tension patches pulled {PULL} BU, {FRAMES} frames, subdivision x2; centre {CROP} baked at {MASTER} px, made seamless, box-downsampled; ridged fine crinkle; seed={SEED})",
        SQUEEZE[0], SQUEEZE[1]
    );
    let _ = writeln!(
        md,
        "| `film_crinkle_shade.png` | diffuse, 8-bit sRGB grey, linear mean {SHADE_MEAN}, sd {SHADE_SD}, seamless | {RUNTIME}x{RUNTIME} | {} KB | {generator}, n.l from the rest light | MIT (asset-forge, computed) | Multiplied over each Miura facet filled at tone / {SHADE_MEAN} |",
        kb(&shade_out)
    );
    let _ = writeln!(
        md,
        "| `film_crinkle_spec.png` | specular, 8-bit sRGB grey, (n.h)^{SPEC_EXP} from the rest light, seamless | {RUNTIME}x{RUNTIME} | {} KB | {generator} | MIT (asset-forge, computed) | Added over each facet with a gain that keeps it at 0.35 or under (the fold glints) |",
        kb(&spec_out)
    );
    let _ = write!(
        md,
        "\n## 4K masters (`D:\\FH6\\dashes\\star_sail_origami\\masters\\{VERSION}\\`)\n\n| File | What it is |\n|---|---|\n| `film_crinkle_height_master.png` | the {MASTER} px height, 16-bit grey, normalised{master_note} |\n| `film_crinkle_shade_master.png` | the {MASTER} px diffuse, sRGB |\n| `film_crinkle_spec_master.png` | the {MASTER} px specular, sRGB |\n| `{CLOTH_CACHE}\\cloth_verts.bin`, `cloth_params.json` | the sim's vertex grid and the parameters it was run with |\n\nRetired: `film_crinkle_v1`, `_v2` (SDXL, failed at 1:1), `v3`/`v3b`/`v3c` (Voronoi; plaster at stage 4), `v4`/`v5` (hand-drawn fold tents; shards at Asset check).\n"
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (film_crinkle_shade.png, film_crinkle_spec.png, ASSETS.md)");
    Ok(())
}

/// The sim's parameters, as the bpy reads them.
fn cloth_params(out: &Path) -> serde_json::Value {
    serde_json::json!({
        "out": out.to_string_lossy().replace('\\', "/"),
        "seed": SEED,
        "grid": GRID,
        "frames": FRAMES,
        "squeeze_x": SQUEEZE[0],
        "squeeze_y": SQUEEZE[1],
        "pull": PULL,
        "tension": TENSION,
        "lift": LIFT,
        "waves": WAVES,
        "subdiv": 2,
    })
}

/// The simulated sheet: its grid side and positions. Read from `cache` when it holds a run with the
/// same parameters, else simulated there with `blender` (CPU only).
fn cloth(blender: &Path, cache: &Path) -> Result<(usize, Vec<[f32; 3]>)> {
    std::fs::create_dir_all(cache).map_err(|e| io_err(cache, e))?;
    let params = cloth_params(cache);
    let stamp = cache.join("cloth_params.json");
    let fresh = std::fs::read_to_string(&stamp)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|old| old == params);
    let bin = cache.join("cloth_verts.bin");
    if !(fresh && bin.is_file()) {
        println!("  simulating the film (Blender cloth, CPU, -t {THREADS}; about 3 min)");
        simulate(blender, cache, &params)?;
        let text = serde_json::to_string_pretty(&params).unwrap_or_default();
        std::fs::write(&stamp, text).map_err(|e| io_err(&stamp, e))?;
    } else {
        println!("  cloth sim cached in {}", cache.display());
    }
    let bytes = std::fs::read(&bin).map_err(|e| io_err(&bin, e))?;
    let verts: Vec<[f32; 3]> = bytes
        .chunks_exact(12)
        .map(|c| {
            let f = |i: usize| f32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
            [f(0), f(4), f(8)]
        })
        .collect();
    let side = (verts.len() as f64).sqrt().round() as usize;
    if side < 2 || side * side != verts.len() {
        return Err(tool_err("blender", format!("cloth grid of {} vertices is not square", verts.len())));
    }
    Ok((side, verts))
}

/// Runs [`CLOTH_BPY`] in headless Blender on the CPU: no render, no GPU device, [`THREADS`] threads,
/// and no ComfyUI VRAM free (that is for GPU jobs under `gpu.lock`).
fn simulate(blender: &Path, dir: &Path, params: &serde_json::Value) -> Result<()> {
    if !blender.is_file() {
        return Err(tool_err("blender", format!("not found at {}", blender.display())));
    }
    let script: PathBuf = dir.join("cloth.py");
    let args = dir.join("cloth.json");
    let source = format!("{}\n{}\n", crate::recipes::PRELUDE, CLOTH_BPY);
    std::fs::write(&script, source).map_err(|e| io_err(&script, e))?;
    let text = serde_json::to_string_pretty(params).unwrap_or_default();
    std::fs::write(&args, text).map_err(|e| io_err(&args, e))?;
    let out = std::process::Command::new(blender)
        .args(["-b", "-t", THREADS, "--factory-startup", "--python-exit-code", "3", "-P"])
        .arg(&script)
        .arg("--")
        .arg(&args)
        .output()
        .map_err(|e| tool_err("blender", e.to_string()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines().filter(|l| l.contains("[forge]")) {
        println!("  {line}");
    }
    if !out.status.success() || !stdout.contains("FORGE-OK") {
        let log = dir.join("cloth.log");
        let _ = std::fs::write(&log, format!("{stdout}\n--- stderr ---\n{}", String::from_utf8_lossy(&out.stderr)));
        return Err(tool_err("blender", format!("cloth sim failed ({}); log {}", out.status, log.display())));
    }
    Ok(())
}

/// The sheet's centre square (half-width [`CROP`] in BU) as a `size` px height in tile units,
/// mean 0. Each grid quad is two triangles, rasterized with barycentric heights; where the film
/// folds over itself the topmost surface wins. A pixel no triangle covers takes the mean.
fn bake(verts: &[[f32; 3]], side: usize, size: usize) -> img::Img {
    let n = size as f32;
    let to_px = |p: [f32; 3]| [(p[0] + CROP) / (2.0 * CROP) * n, (CROP - p[1]) / (2.0 * CROP) * n, p[2] / (2.0 * CROP)];
    let mut h = vec![f32::NEG_INFINITY; size * size];
    let mut tri = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let x1 = (a[0].max(b[0]).max(c[0]).ceil().min(n)) as usize;
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let y1 = (a[1].max(b[1]).max(c[1]).ceil().min(n)) as usize;
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let w0 = ((b[1] - c[1]) * (px - c[0]) + (c[0] - b[0]) * (py - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (px - c[0]) + (a[0] - c[0]) * (py - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-6 || w1 < -1e-6 || w2 < -1e-6 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let cell = &mut h[y * size + x];
                *cell = cell.max(z);
            }
        }
    };
    for j in 0..side - 1 {
        for i in 0..side - 1 {
            let p = |jj: usize, ii: usize| to_px(verts[jj * side + ii]);
            let (a, b, c, d) = (p(j, i), p(j, i + 1), p(j + 1, i), p(j + 1, i + 1));
            tri(a, b, c);
            tri(d, c, b);
        }
    }
    let covered: Vec<f32> = h.iter().copied().filter(|v| v.is_finite()).collect();
    let mean = if covered.is_empty() { 0.0 } else { covered.iter().sum::<f32>() / covered.len() as f32 };
    let mut out = img::Img::new(size, size, 1);
    for (o, v) in out.data.iter_mut().zip(&h) {
        *o = if v.is_finite() { v - mean } else { 0.0 };
    }
    out
}

/// The lowest and highest value of a one-channel image.
fn min_max(h: &img::Img) -> (f32, f32) {
    h.data
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, u), v| (l.min(*v), u.max(*v)))
}

/// The fine crinkle of a `size` px tile: ridged periodic noise (`-|n|`, so its creases are sharp
/// valleys) over [`FINE_OCTAVES`], normalised to unit sd.
fn fine_crinkle(size: usize, seed: u64) -> img::Img {
    let n = size as f32;
    let mut f = img::Img::from_fn(size, size, 1, |x, y| {
        let (u, v) = ((x as f32 + 0.5) / n, (y as f32 + 0.5) / n);
        let mut acc = 0.0;
        for (i, (cells, w)) in FINE_OCTAVES.iter().enumerate() {
            let c = *cells as f32;
            acc -= w * procedural::pnoise(u * c, v * c, *cells, seed + i as u64).abs();
        }
        [acc, 0.0, 0.0, 0.0]
    });
    let len = f.data.len().max(1) as f32;
    let mean = f.data.iter().sum::<f32>() / len;
    let sd = (f.data.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / len).sqrt().max(1e-6);
    for v in &mut f.data {
        *v = (*v - mean) / sd;
    }
    f
}
/// The diffuse and specular maps of the fold `height` (tile units) and the `fine` crinkle (unit sd),
/// lit from the rest light with the view straight on. Diffuse: `n . l` over the flat film's,
/// centred on [`SHADE_MEAN`] with sd [`SHADE_SD`]. Specular: `(n . h)^SPEC_EXP`, 0..1.
fn shade(height: &img::Img, fine: &img::Img) -> (img::Img, img::Img) {
    let (mut lambert, spec) = lit(height, fine);
    let (mean, sd) = mean_sd(&lambert.data);
    let gain = SHADE_SD / sd.max(1e-6);
    for v in &mut lambert.data {
        *v = (SHADE_MEAN + gain * (*v - mean)).clamp(0.0, 1.0);
    }
    (lambert, spec)
}

/// The mean and sd of `data`.
fn mean_sd(data: &[f32]) -> (f32, f32) {
    let n = data.len().max(1) as f32;
    let mean = data.iter().sum::<f32>() / n;
    (mean, (data.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n).sqrt())
}

/// The raw maps of [`shade`]: `n . l` over the flat film's, and `(n . h)^SPEC_EXP`.
fn lit(height: &img::Img, fine: &img::Img) -> (img::Img, img::Img) {
    let size = height.w;
    let k = size as f32 * 0.5 * SLOPE;
    let kf = size as f32 * 0.5 * FINE_SLOPE;
    let l = REST_LIGHT;
    let hv = {
        let v = [l[0], l[1], l[2] + 1.0];
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / len, v[1] / len, v[2] / len]
    };
    let mut lambert = img::Img::new(size, size, 1);
    let mut spec = img::Img::new(size, size, 1);
    for y in 0..size {
        for x in 0..size {
            let (xi, yi) = (x as isize, y as isize);
            let gx = (height.get_wrap(xi + 1, yi, 0) - height.get_wrap(xi - 1, yi, 0)) * k
                + (fine.get_wrap(xi + 1, yi, 0) - fine.get_wrap(xi - 1, yi, 0)) * kf;
            let gy = (height.get_wrap(xi, yi + 1, 0) - height.get_wrap(xi, yi - 1, 0)) * k
                + (fine.get_wrap(xi, yi + 1, 0) - fine.get_wrap(xi, yi - 1, 0)) * kf;
            let len = (gx * gx + gy * gy + 1.0).sqrt();
            let nv = [-gx / len, -gy / len, 1.0 / len];
            let ndl = (nv[0] * l[0] + nv[1] * l[1] + nv[2] * l[2]).max(0.0);
            let ndh = (nv[0] * hv[0] + nv[1] * hv[1] + nv[2] * hv[2]).max(0.0);
            lambert.data[y * size + x] = ndl / l[2];
            spec.data[y * size + x] = ndh.powi(SPEC_EXP);
        }
    }
    (lambert, spec)
}

/// `img`'s linear values encoded as sRGB, as the kit decodes every PNG (`save_png`'s `srgb` only
/// tags the file).
fn srgb(image: &img::Img) -> img::Img {
    let mut out = image.clone();
    for v in &mut out.data {
        *v = img::srgb_encode(*v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small wrinkled sheet on a regular grid over the crop: `side` x `side` vertices.
    fn sheet(side: usize) -> Vec<[f32; 3]> {
        let mut v = Vec::with_capacity(side * side);
        for j in 0..side {
            for i in 0..side {
                let x = -1.0 + 2.0 * i as f32 / (side - 1) as f32;
                let y = -1.0 + 2.0 * j as f32 / (side - 1) as f32;
                v.push([x * 0.9, y * 0.9, 0.01 * (9.0 * x + 4.0 * y).sin() + 0.004 * (23.0 * y).cos()]);
            }
        }
        v
    }

    #[test]
    fn the_bake_covers_the_tile_and_keeps_the_heights() {
        let h = bake(&sheet(121), 121, 256);
        let (lo, hi) = min_max(&h);
        // Every pixel covered (the 0.9-scaled sheet still spans the crop), mean 0, range of the
        // input heights in tile units (0.014 BU / 1.04).
        let (mean, _) = mean_sd(&h.data);
        assert!(mean.abs() < 1e-4, "mean {mean}");
        assert!(hi - lo > 0.015 && hi - lo < 0.03, "range {}", hi - lo);
        // Smooth: no step between neighbours bigger than the slope allows.
        let step = (1..256).map(|x| (h.get(x, 128, 0) - h.get(x - 1, 128, 0)).abs()).fold(0.0_f32, f32::max);
        assert!(step < 0.002, "step {step}");
    }

    #[test]
    fn the_seamless_height_wraps() {
        let h = img::make_seamless(&bake(&sheet(121), 121, 256), SEAM_BAND);
        let wrap = (0..256).map(|y| (h.get(255, y, 0) - h.get(0, y, 0)).abs()).fold(0.0_f32, f32::max);
        let inside = (0..256).map(|y| (h.get(128, y, 0) - h.get(127, y, 0)).abs()).fold(0.0_f32, f32::max);
        assert!(wrap <= 2.0 * inside + 1e-5, "wrap {wrap} vs inside {inside}");
    }

    #[test]
    fn the_diffuse_is_gentle_and_the_spec_is_narrow() {
        let h = bake(&sheet(121), 121, 512);
        let (d, s) = shade(&h, &fine_crinkle(512, SEED));
        let (mean, sd) = mean_sd(&d.data);
        assert!((mean - SHADE_MEAN).abs() < 0.01, "mean {mean}");
        assert!((sd - SHADE_SD).abs() < 0.01, "sd {sd}");
        // No black lines: the darkest diffuse stays well above zero.
        let darkest = d.data.iter().copied().fold(1.0_f32, f32::min);
        assert!(darkest > 0.05, "darkest {darkest}");
        assert!(s.data.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_fine_crinkle_is_seamless_and_gentle() {
        const N: usize = 1024;
        let f = fine_crinkle(N, SEED);
        let wrap = (0..N).map(|y| (f.get(N - 1, y, 0) - f.get(0, y, 0)).abs()).sum::<f32>() / N as f32;
        let inside = (0..N).map(|y| (f.get(N / 2, y, 0) - f.get(N / 2 - 1, y, 0)).abs()).sum::<f32>() / N as f32;
        assert!(wrap < 1.5 * inside, "wrap {wrap} vs inside {inside}");
        // Alone, the fine crinkle moves the diffuse by a few percent of the mean, at the slope the
        // folds are shaded with.
        let (alone, _) = lit(&img::Img::new(N, N, 1), &f);
        let (_, sd) = mean_sd(&alone.data);
        assert!((0.005..0.05).contains(&sd), "fine sd {sd}");
    }

    #[test]
    fn the_cloth_params_name_the_sim() {
        let p = cloth_params(Path::new("x"));
        assert_eq!(p["grid"], GRID);
        assert_eq!(p["frames"], FRAMES);
        assert!(CLOTH_BPY.contains("CLOTH") && CLOTH_BPY.contains("FORGE-OK"));
        assert!(!CLOTH_BPY.contains("render.render") && !CLOTH_BPY.contains("gpu_cycles"));
    }
}
