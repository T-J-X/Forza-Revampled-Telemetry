//! Gt3RsApogee's bespoke assets (`assets/clusters/gt3_rs_apogee/`, ledger
//! `assets/clusters/gt3_rs_apogee/ASSETS.md`): the physical hardware of the 992.1 GT3 RS style
//! "Apogee Track Face" (`crates/fh6-clusters/src/clusters/gt3_rs_apogee/README.md`, the Penpot
//! board section), rendered in Blender through the hero library and drawn by the cluster at full
//! strength under its live vectors. The kit draws every numeral, tick, needle-free scale and
//! figure on top, so nothing printed is rendered here.
//!
//! Order (ComfyUI first, Blender last):
//! - **Dial grain (ComfyUI, SDXL + 4x-UltraSharp):** the same seamless 4096 px macro of matte
//!   black powder-coat paint as PorscheAnalog, made neutral the same way. The recipe, seed and
//!   scratch folder are PorscheAnalog's, so the fingerprint cache hits and no SDXL run is spent
//!   when that dash's grain is already built (and the other way round).
//! - **Main dial pod (Blender, Cycles):** the dial is O500 centred in its sprite, on a machined
//!   titanium ring from R 250 to 262 with a diamond-cut inner chamfer and six fasteners evenly
//!   spaced on the ring's top, safety-wired in pairs by arcs of lockwire. The face inside R 250 is
//!   the grained paint, matte near black, with no printed scale.
//! - **Attitude ball cage (Blender):** the ball is a matte dark sphere of R 118 with a straight
//!   two-tone horizon (dark charcoal over darker graphite), sunk in a stepped, machined cage and
//!   roll ring from R 118 out to R 148 that carries four cap screws. The kit draws the 30 degree
//!   figures and the live pitch and roll over it.
//!
//! Both sprites are rendered orthographic at [`MASTER_SCALE`] px per 4K px at the virtual light's
//! rest azimuth and at its two swing azimuths, then box-filtered to 1 px per 4K px, exactly as
//! PorscheAnalog's tubes are.
//!
//! `cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee`
//! (hold the GPU lock of the lane you run on). The SDXL texture is cached by its fingerprint and
//! each Blender scene by its own, so a rebuild with nothing changed uses no GPU. With `--masters`
//! every Blender output and the 4096 px texture go to the Drive masters folder, and this recipe
//! also copies them, with a `*_preview.png` for each, to the dash's masters folder on the work
//! drive ([`dash_masters_dir`]).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{BezelSpec, Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture;
use crate::hero::{Passes, Scene};
use crate::img;
use crate::recipes::gt3_rs_apogee_ball as ball;
use crate::recipes::porsche_analog::{
    file_name, key_azimuth, neutral_grain, note_data_masters, runtime_png, squash, CABIN, DIAL_GRAIN, FACE_TINT,
    GRAIN_RELIEF, GRAIN_SIZE, GRAIN_TILE, MASTER_SCALE, TUBE_SAMPLES,
};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/gt3_rs_apogee";
/// This dash's folder name inside the Drive masters folder (and under the work drive's dashes).
const MASTERS_SUB: &str = "gt3_rs_apogee";
/// Where the cluster centres the pod and the ball (4K px), from the README's Penpot board
/// section. The sprites are centred on these points, so the cluster draws them at its anchors.
const POD_AT: [f32; 2] = [1920.0, 1812.0];
const BALL_AT: [f32; 2] = [1440.0, 1830.0];
/// The folder of the work drive that holds every dash's files (`<root>\<dash>\masters\`).
const WORK_ROOT: &str = r"D:\FH6\dashes";
/// Set this to put a dash's masters somewhere else than [`WORK_ROOT`]`\<dash>\masters`.
const WORK_MASTERS_ENV: &str = "FH6_DASH_MASTERS_DIR";

/// Empty margin round a sprite's hardware (px), for the soft edge and the fillets.
const MARGIN: f32 = 8.0;

/// The dial's radius (O500) and the titanium ring's outer radius.
const DIAL_R: f32 = 250.0;
const RING_OUT: f32 = 262.0;
/// The ring's height above the dial, the drop of its inner wall below the dial plane, and its
/// diamond-cut inner and plain outer chamfers (px).
const RING_H: f32 = 10.0;
const RING_DROP: f32 = 4.0;
const RING_CHAMFER_IN: f32 = 3.5;
const RING_CHAMFER_OUT: f32 = 1.5;
/// Fasteners on the ring: how many, the radius of their centres (the middle of the ring's flat
/// top), the circumradius of the hex head, its height and bevel, and the angle of the first one
/// (degrees clockwise from 3 o'clock, so none sits at 12, where the cluster's index notch is).
const FASTENERS: usize = 6;
const FASTENER_R: f32 = 257.0;
const FASTENER_HEAD: f32 = 3.3;
const FASTENER_H: f32 = 3.0;
const FASTENER_BEVEL: f32 = 0.5;
const FASTENER_FIRST_DEG: f32 = 0.0;
/// The lockwire between a pair of fasteners: half its width, its foot and top above the ring's
/// top (it runs through the heads' cross-drilled holes), and its segments per arc.
const WIRE_HALF_W: f32 = 1.6;
const WIRE_FOOT: f32 = 0.3;
const WIRE_TOP: f32 = 2.8;
const WIRE_SEGS: usize = 24;

/// The ball: its radius, how far its centre sits below the cage's dial plane (so the cage's inner
/// wall hides the sphere's rim), the sphere's mesh resolution (latitude rings from the pole to the
/// equator, and longitude segments, even so the horizon is a mesh edge) and the cage ring.
const BALL_R: f32 = 118.0;
const BALL_SINK: f32 = 24.0;
const BALL_RINGS: usize = 24;
const BALL_SEGS: usize = 96;
const CAGE_OUT: f32 = 148.0;
const CAGE_H: f32 = 12.0;
const CAGE_DROP: f32 = 30.0;
const CAGE_CHAMFER_IN: f32 = 4.0;
const CAGE_CHAMFER_OUT: f32 = 3.0;
const CAGE_STEP: f32 = 3.0;
/// Four cap screws on the cage's raised inner level, between the 30 degree figures (at 45 degrees
/// and every 90 degrees after it): their radius, circumradius and height.
const CAGE_SCREWS: usize = 4;
const CAGE_SCREW_R: f32 = 128.5;
const CAGE_SCREW_HEAD: f32 = 4.0;
const CAGE_SCREW_H: f32 = 2.2;
const CAGE_SCREW_FIRST_DEG: f32 = 45.0;

/// The pod's sprite side (px): the ring plus a margin each side.
const POD_SPRITE: f32 = 2.0 * (RING_OUT + MARGIN);
/// The ball's sprite side (px).
const BALL_SPRITE: f32 = 2.0 * (CAGE_OUT + MARGIN);

// The ring is wider than its chamfers, the fastener heads sit on its flat top, the sphere fits
// the cage's opening and the screws sit on the cage's raised level (checked when the crate
// compiles).
const _: () = {
    assert!(RING_OUT > DIAL_R + RING_CHAMFER_IN + RING_CHAMFER_OUT + 2.0 * FASTENER_HEAD);
    assert!(FASTENER_R - FASTENER_HEAD > DIAL_R + RING_CHAMFER_IN);
    assert!(FASTENER_R + FASTENER_HEAD < RING_OUT - RING_CHAMFER_OUT);
    assert!(CAGE_OUT > BALL_R + CAGE_CHAMFER_IN + CAGE_CHAMFER_OUT + CAGE_STEP);
    assert!(CAGE_DROP > BALL_SINK);
    assert!(BALL_SEGS.is_multiple_of(2));
    assert!(FASTENERS.is_multiple_of(2));
};

/// Builds the grain, the pod and the ball, writes the runtime files and the cluster's ledger, and
/// writes the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gt3_rs_apogee")?;
    // The grain is PorscheAnalog's, in PorscheAnalog's scratch folder, so its caches are shared.
    let grain_dir = ctx.scratch("porsche_analog")?.join("textures");
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the dial grain (the Blender dial material's colour and relief), made neutral so
    //    the paint's brightness comes from the material and not from how dark SDXL drew it.
    let sdxl = texture::make_texture(&ctx.paths, &DIAL_GRAIN, GRAIN_SIZE, &grain_dir)?;
    let grain = neutral_grain(&sdxl, &grain_dir)?;
    masters.push((sdxl.clone(), "dial grain (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        grain.clone(),
        "dial grain made neutral (luminance only, mid-grey mean, fixed spread): the file Blender reads".into(),
    ));
    rows.push(format!(
        "| (no runtime file: rendered into the pod sprite) | seamless dial texture, shared with PorscheAnalog | {s}x{s} | master | comfyui:porsche_analog::DIAL_GRAIN (SDXL base 1.0 + refiner when installed, 1024Â², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the colour and relief of the dial face in the pod scene (one repeat per {GRAIN_TILE} px). Master `{file}` |",
        s = GRAIN_SIZE,
        seed = DIAL_GRAIN.seed,
        prompt = squash(DIAL_GRAIN.prompt),
        file = file_name(&grain),
    ));

    // 2. Blender: the pod and the ball (three key azimuths each).
    let jobs: [(Scene, &str, String); 2] = [
        (
            pod_scene(&grain),
            "pod",
            format!(
                "main dial pod: O500 grained matte near-black dial, machined titanium ring R 250 to 262 with a diamond-cut inner chamfer, six safety-wired fasteners; {s} px square, centred on ({x}, {y})",
                s = POD_SPRITE,
                x = POD_AT[0],
                y = POD_AT[1],
            ),
        ),
        (
            ball_scene(),
            "ball",
            format!(
                "attitude ball: matte two-tone sphere R 118 (charcoal over graphite) in a stepped machined cage and roll ring out to R 148 with four cap screws; {s} px square, centred on ({x}, {y})",
                s = BALL_SPRITE,
                x = BALL_AT[0],
                y = BALL_AT[1],
            ),
        ),
    ];
    for (scene, stem, what) in &jobs {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let bytes = runtime_png(beauty, &out_dir.join(&name))?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}Â° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (gt3_rs_apogee::{stem}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
                az = key_azimuth(scene, i),
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {}Â°", key_azimuth(scene, i))));
        }
        note_data_masters(stem, &out, &mut masters);
    }

    // 2b. The ball's glTF and equirect albedo, and the runtime gold files.
    {
        let computed = dash_masters_dir().join("prebuild-worktree").join("computed");
        ball::write_all(
            &out_dir,
            &scratch.join("ball_assets"),
            &computed.join("gold_fresnel_lut_master.png"),
            &ctx.abs("assets/fonts/saira"),
            &mut rows,
            &mut masters,
        )?;
    }

    // 3. Previews beside the masters (the Drive copies are made by `--masters`).
    let previews_dir = scratch.join("previews");
    let previews = crate::lane::write_previews(&masters, &previews_dir, MASTERS_SUB)?;

    // 4. The cluster's own ledger.
    let mut md = String::from(
        "# Gt3RsApogee assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee` (recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/gt3_rs_apogee/`, and the work drive, `D:\\FH6\\dashes\\gt3_rs_apogee\\masters\\`)\n\nCopied by `--masters gt3_rs_apogee`: the Blender outputs into one sub-folder per job (`hero_gt3_rs_apogee_<stem>` on Drive, `<stem>` on the work drive), the ComfyUI master into `comfyui/` (Drive) or `textures/` (work drive), and a `*_preview.png` beside each for the tracker.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 1);

    // 5. With `--masters`, the same masters on the work drive.
    if ctx.paths.masters.is_some() {
        let dest = dash_masters_dir();
        let n = copy_masters(&masters, &previews_dir, &dest)?;
        println!("  masters: {n} file(s) copied to {}", dest.display());
    }
    Ok(())
}

/// The dash's masters folder on the work drive: [`WORK_MASTERS_ENV`] when set, else
/// `D:\FH6\dashes\gt3_rs_apogee\masters`.
fn dash_masters_dir() -> PathBuf {
    std::env::var_os(WORK_MASTERS_ENV)
        .filter(|v| !v.is_empty())
        .map_or_else(|| Path::new(WORK_ROOT).join(MASTERS_SUB).join("masters"), PathBuf::from)
}

/// Copies every master into `dest/<its folder name>/` (the Blender outputs into `pod/` and
/// `ball/`, the grain into `textures/`) and every `*_preview.png` of `previews` into `dest`.
/// Returns how many files were copied.
fn copy_masters(masters: &[(PathBuf, String)], previews: &Path, dest: &Path) -> Result<usize> {
    let mut n = 0;
    for (path, _) in masters {
        let sub = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(|| "masters".into(), |s| s.to_string_lossy().to_string());
        let dir = dest.join(sub);
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        let to = dir.join(file_name(path));
        std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        n += 1;
    }
    std::fs::create_dir_all(dest).map_err(|e| io_err(dest, e))?;
    if let Ok(entries) = std::fs::read_dir(previews) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() && file_name(&p).ends_with("_preview.png") {
                let to = dest.join(file_name(&p));
                std::fs::copy(&p, &to).map_err(|e| io_err(&to, e))?;
                n += 1;
            }
        }
    }
    Ok(n)
}

/// The titanium ring at the origin: diamond-cut polished inner chamfer, spun dark titanium top,
/// black walls and a darker polished outer chamfer.
#[allow(clippy::too_many_arguments)]
fn ring(r_in: f32, r_out: f32, height: f32, drop: f32, ci: f32, co: f32, step: f32, name: &str) -> Part {
    let spec = BezelSpec {
        r_in,
        r_out,
        height,
        drop,
        chamfer_in: ci,
        chamfer_out: co,
        fillet: 0.5,
        step,
    };
    Part::bezel(
        name,
        [0.0, 0.0],
        0.0,
        spec,
        [
            mat::polished(metal::TITANIUM).rough(0.16).named("gt3_chamfer"),
            mat::polished([0.30, 0.285, 0.265]).rough(0.42).named("gt3_ring_top"),
            mat::matte([0.008, 0.008, 0.009]).named("gt3_wall"),
            mat::polished([0.19, 0.18, 0.17]).named("gt3_outer_chamfer"),
        ],
    )
}

/// A regular hexagon of circumradius `r` centred on `(cx, cy)`, turned by `rot` radians, in the
/// order [`Outline`] wants (positive area).
fn hex(cx: f32, cy: f32, r: f32, rot: f32) -> Outline {
    let points = (0..6)
        .map(|k| {
            let a = rot + core::f32::consts::FRAC_PI_3 * k as f32;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect();
    Outline { points }
}

/// The fastener material: black oxide, so the heads read against the titanium ring by tone.
fn bolt_mat() -> Mat {
    mat::polished([0.025, 0.026, 0.03]).rough(0.34).named("gt3_bolt")
}

/// The angle (radians, clockwise from 3 o'clock) of fastener `i` of `n` from `first_deg`.
fn fastener_angle(i: usize, n: usize, first_deg: f32) -> f32 {
    (first_deg + 360.0 * i as f32 / n as f32).to_radians()
}

/// Hex head `i` of `n` on radius `r`: a bevelled extrusion standing on the ring's top at `base`.
#[allow(clippy::too_many_arguments)]
fn head(name: &str, i: usize, n: usize, first_deg: f32, r: f32, circum: f32, base: f32, h: f32, bevel: f32) -> Part {
    let a = fastener_angle(i, n, first_deg);
    Part::extrude(
        &format!("{name}_{i:02}"),
        hex(r * a.cos(), r * a.sin(), circum, a),
        base,
        h,
        bevel,
        bolt_mat(),
    )
}

/// The lockwire from fastener `i` to the next one round the ring: a square-section wire on the
/// ring's top following the arc at [`FASTENER_R`], its ends inside the two heads.
fn lockwire(i: usize) -> Part {
    let a0 = fastener_angle(i, FASTENERS, FASTENER_FIRST_DEG);
    let a1 = fastener_angle(i + 1, FASTENERS, FASTENER_FIRST_DEG);
    let base = RING_H;
    let (z0, z1) = (base + WIRE_FOOT, base + WIRE_TOP);
    let (r_in, r_out) = (FASTENER_R - WIRE_HALF_W, FASTENER_R + WIRE_HALF_W);
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(4 * (WIRE_SEGS + 1));
    for s in 0..=WIRE_SEGS {
        let a = a0 + (a1 - a0) * s as f32 / WIRE_SEGS as f32;
        let (sa, ca) = a.sin_cos();
        // Per station: inner foot, inner top, outer top, outer foot.
        verts.push([r_in * ca, r_in * sa, z0]);
        verts.push([r_in * ca, r_in * sa, z1]);
        verts.push([r_out * ca, r_out * sa, z1]);
        verts.push([r_out * ca, r_out * sa, z0]);
    }
    let mut faces: Vec<Vec<u32>> = Vec::with_capacity(3 * WIRE_SEGS);
    for s in 0..WIRE_SEGS {
        let (a, b) = (4 * s as u32, 4 * (s as u32 + 1));
        // Top (CCW seen from +z in Blender's y-up, which is negative area in these y-down px).
        faces.push(vec![a + 1, b + 1, b + 2, a + 2]);
        // Outer side, then inner side, each facing away from the wire.
        faces.push(vec![a + 3, a + 2, b + 2, b + 3]);
        faces.push(vec![a, b, b + 1, a + 1]);
    }
    let mats = vec![0u8; faces.len()];
    let mesh = Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    };
    Part::mesh(
        &format!("lockwire_{i:02}"),
        [0.0, 0.0],
        0.0,
        mesh,
        vec![mat::polished(metal::STEEL).rough(0.10).named("gt3_lockwire")],
    )
}

/// The main dial pod: the grained dial, the ring, six heads and three lockwires (between
/// fasteners 0 and 1, 2 and 3, 4 and 5).
fn pod_scene(grain: &Path) -> Scene {
    let mut s = Scene::new(
        "gt3_rs_apogee_pod",
        Frame::square(0.0, 0.0, POD_SPRITE).scaled(MASTER_SCALE),
    );
    // The dial sits in the binnacle's shade, like PorscheAnalog's.
    s.rig = s.rig.clone().power(CABIN);
    s.samples = TUBE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    let face = mat::leather([0.02, 0.02, 0.021], GRAIN_RELIEF)
        .named("gt3_dial")
        .set("texture", grain.to_string_lossy().to_string())
        .set("tile_px", GRAIN_TILE)
        .set("tint", serde_json::json!(FACE_TINT))
        .set("sheen", 0.0)
        .rough(0.8);
    s.add(Part::face("pod_dial", [0.0, 0.0], 0.0, DIAL_R, face));
    s.add(ring(
        DIAL_R,
        RING_OUT,
        RING_H,
        RING_DROP,
        RING_CHAMFER_IN,
        RING_CHAMFER_OUT,
        0.0,
        "pod_ring",
    ));
    for i in 0..FASTENERS {
        s.add(head(
            "fastener",
            i,
            FASTENERS,
            FASTENER_FIRST_DEG,
            FASTENER_R,
            FASTENER_HEAD,
            RING_H,
            FASTENER_H,
            FASTENER_BEVEL,
        ));
    }
    for pair in 0..FASTENERS / 2 {
        s.add(lockwire(2 * pair));
    }
    s
}

/// The ball's hemisphere (the part facing the viewer) as a mesh in y-down px: a pole at the
/// centre, `rings` latitude rings out to the equator at z = 0, `segs` longitude segments. The
/// upper half of the screen (material slot 0) and the lower half (slot 1) meet on a mesh edge, so
/// the horizon is a straight line across the middle. Faces wind CCW seen from outside in Blender's
/// y-up (the y of every vertex is flipped on the way to Blender).
fn ball_mesh(radius: f32, rings: usize, segs: usize) -> Mesh {
    let mut verts: Vec<[f32; 3]> = vec![[0.0, 0.0, radius]];
    for i in 1..=rings {
        let theta = core::f32::consts::FRAC_PI_2 * i as f32 / rings as f32;
        let (st, ct) = theta.sin_cos();
        for j in 0..segs {
            let phi = core::f32::consts::TAU * j as f32 / segs as f32;
            // Blender's y is up; these px have y down.
            verts.push([radius * st * phi.cos(), -radius * st * phi.sin(), radius * ct]);
        }
    }
    let idx = |i: usize, j: usize| (1 + (i - 1) * segs + j % segs) as u32;
    let upper = |j: usize| u8::from(j >= segs / 2);
    let mut faces: Vec<Vec<u32>> = Vec::with_capacity(segs * rings);
    let mut mats: Vec<u8> = Vec::with_capacity(segs * rings);
    for j in 0..segs {
        faces.push(vec![0, idx(1, j), idx(1, j + 1)]);
        mats.push(upper(j));
    }
    for i in 1..rings {
        for j in 0..segs {
            faces.push(vec![idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1)]);
            mats.push(upper(j));
        }
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The attitude ball and its cage: the sphere, the stepped cage and roll ring, four cap screws.
fn ball_scene() -> Scene {
    let mut s = Scene::new(
        "gt3_rs_apogee_ball",
        Frame::square(0.0, 0.0, BALL_SPRITE).scaled(MASTER_SCALE),
    );
    s.rig = s.rig.clone().power(CABIN);
    s.samples = TUBE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    // Slot 0 is the upper half of the screen (dark charcoal), slot 1 the lower (darker graphite).
    let upper = mat::matte([0.050, 0.052, 0.056]).rough(0.5).named("gt3_ball_upper");
    let lower = mat::matte([0.016, 0.016, 0.018]).rough(0.5).named("gt3_ball_lower");
    s.add(Part::mesh(
        "ball_sphere",
        [0.0, 0.0],
        -BALL_SINK,
        ball_mesh(BALL_R, BALL_RINGS, BALL_SEGS),
        vec![upper, lower],
    ));
    s.add(ring(
        BALL_R,
        CAGE_OUT,
        CAGE_H,
        CAGE_DROP,
        CAGE_CHAMFER_IN,
        CAGE_CHAMFER_OUT,
        CAGE_STEP,
        "cage_ring",
    ));
    for i in 0..CAGE_SCREWS {
        s.add(head(
            "cage_screw",
            i,
            CAGE_SCREWS,
            CAGE_SCREW_FIRST_DEG,
            CAGE_SCREW_R,
            CAGE_SCREW_HEAD,
            CAGE_H,
            CAGE_SCREW_H,
            FASTENER_BEVEL,
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    /// The outward normal test of a face: the face's normal (vertices with y flipped back to
    /// Blender's y-up) has a positive dot with its centroid.
    fn faces_outward(m: &Mesh) -> bool {
        m.faces.iter().all(|f| {
            let p = |i: u32| {
                let v = m.verts[i as usize];
                [v[0], -v[1], v[2]]
            };
            let (a, b, c) = (p(f[0]), p(f[1]), p(f[2]));
            let (u, v) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
            );
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let k = f.len() as f32;
            let cen = f.iter().fold([0.0; 3], |s, &i| {
                let q = p(i);
                [s[0] + q[0] / k, s[1] + q[1] / k, s[2] + q[2] / k]
            });
            n[0] * cen[0] + n[1] * cen[1] + n[2] * cen[2] > 0.0
        })
    }

    #[test]
    fn the_sprites_are_whole_even_pixels_with_a_margin_round_the_hardware() {
        for (size, outer) in [(POD_SPRITE, RING_OUT), (BALL_SPRITE, CAGE_OUT)] {
            assert!(outer + MARGIN <= size * 0.5 + 1e-3);
            let (w, h) = Frame::square(0.0, 0.0, size).scaled(MASTER_SCALE).resolution();
            assert_eq!(w, h);
            assert_eq!(w % 2, 0, "{size}");
        }
        // O500 dial on a ring R 250 to 262, ball R 118 in a cage out to R 148.
        assert!((DIAL_R * 2.0 - 500.0).abs() < 1e-3 && (RING_OUT - DIAL_R - 12.0).abs() < 1e-3);
        assert!((BALL_R - 118.0).abs() < 1e-3 && (CAGE_OUT - 148.0).abs() < 1e-3);
        assert_eq!((POD_AT, BALL_AT), ([1920.0, 1812.0], [1440.0, 1830.0]));
    }

    #[test]
    fn six_fasteners_sit_evenly_on_the_rings_flat_top_with_none_at_twelve() {
        let s = pod_scene(Path::new("grain.png"));
        let heads: Vec<&Part> = s.parts.iter().filter(|p| p.name.starts_with("fastener_")).collect();
        assert_eq!(heads.len(), 6);
        let mut angles: Vec<f32> = Vec::new();
        for p in &heads {
            let Shape::Extrude { outline, thick, .. } = &p.shape else {
                panic!("a fastener is an extrusion, not {:?}", p.shape);
            };
            assert!(outline.area() > 0.0 && outline.points.len() == 6);
            let flat_in = DIAL_R + RING_CHAMFER_IN;
            let flat_out = RING_OUT - RING_CHAMFER_OUT;
            for q in &outline.points {
                let r = q[0].hypot(q[1]);
                assert!(r > flat_in && r < flat_out, "head corner at R {r}");
            }
            assert!((p.z - RING_H).abs() < 1e-4 && *thick > 0.0);
            let (x0, y0, x1, y1) = outline.bounds();
            let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            assert!((cx.hypot(cy) - FASTENER_R).abs() < 0.2);
            angles.push(cy.atan2(cx).to_degrees().rem_euclid(360.0));
        }
        angles.sort_by(f32::total_cmp);
        for w in angles.windows(2) {
            assert!((w[1] - w[0] - 60.0).abs() < 0.2, "{angles:?}");
        }
        // Clockwise from 3 o'clock, 12 o'clock is 270 degrees.
        assert!(angles.iter().all(|a| (a - 270.0).abs() > 5.0), "{angles:?}");
    }

    #[test]
    fn the_lockwire_joins_pairs_along_the_ring_and_ends_inside_the_heads() {
        let s = pod_scene(Path::new("grain.png"));
        let wires: Vec<&Part> = s.parts.iter().filter(|p| p.name.starts_with("lockwire_")).collect();
        assert_eq!(wires.len(), 3, "one wire per pair");
        for (k, w) in wires.iter().enumerate() {
            let Shape::Mesh(m) = &w.shape else {
                panic!("a lockwire is a mesh");
            };
            assert!(m.verts.iter().all(|v| {
                let r = v[0].hypot(v[1]);
                (r - FASTENER_R).abs() <= WIRE_HALF_W + 1e-3 && v[2] > RING_H && v[2] <= RING_H + WIRE_TOP + 1e-3
            }));
            assert_eq!(m.faces.len(), m.mats.len());
            // Top faces wind with negative area in the y-down plane (CCW in Blender).
            for f in m.faces.iter().step_by(3) {
                let pts: Vec<[f32; 2]> = f
                    .iter()
                    .map(|&i| [m.verts[i as usize][0], m.verts[i as usize][1]])
                    .collect();
                let area: f32 = (0..pts.len())
                    .map(|i| pts[i][0] * pts[(i + 1) % pts.len()][1] - pts[(i + 1) % pts.len()][0] * pts[i][1])
                    .sum();
                assert!(area < 0.0, "wire top face area {area}");
            }
            // The first and last stations sit at the two fasteners of pair `k`.
            let at = |v: &[f32; 3]| v[1].atan2(v[0]).to_degrees().rem_euclid(360.0);
            let want0 = (FASTENER_FIRST_DEG + 120.0 * k as f32).rem_euclid(360.0);
            let want1 = (want0 + 60.0).rem_euclid(360.0);
            assert!(
                (at(&m.verts[0]) - want0).abs() < 0.2,
                "start {} vs {want0}",
                at(&m.verts[0])
            );
            let last = &m.verts[m.verts.len() - 1];
            assert!((at(last) - want1).abs() < 0.2, "end {} vs {want1}", at(last));
        }
    }

    #[test]
    fn the_ball_is_a_sphere_with_a_straight_two_tone_horizon() {
        let m = ball_mesh(BALL_R, BALL_RINGS, BALL_SEGS);
        for v in &m.verts {
            let r = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            assert!((r - BALL_R).abs() < 1e-2, "vertex off the sphere: {r}");
            assert!(v[2] >= -1e-3, "only the near hemisphere is built");
        }
        let top = m.verts.iter().map(|v| v[2]).fold(0.0, f32::max);
        assert!((top - BALL_R).abs() < 1e-3);
        assert_eq!(m.faces.len(), m.mats.len());
        let (a, b) = (
            m.mats.iter().filter(|&&k| k == 0).count(),
            m.mats.iter().filter(|&&k| k == 1).count(),
        );
        assert_eq!(a, b, "the two halves are the same size");
        assert!(m.smooth && faces_outward(&m));
        // Slot 0 lies wholly on the upper half of the screen (y down: y <= 0), slot 1 on the lower.
        for (f, &k) in m.faces.iter().zip(&m.mats) {
            let ys: Vec<f32> = f.iter().map(|&i| m.verts[i as usize][1]).collect();
            if k == 0 {
                assert!(ys.iter().all(|&y| y <= 1e-3), "upper face below the horizon");
            } else {
                assert!(ys.iter().all(|&y| y >= -1e-3), "lower face above the horizon");
            }
        }
    }

    #[test]
    fn the_scenes_hold_their_hardware_and_swing_with_the_light() {
        let pod = pod_scene(Path::new("grain.png"));
        // Dial, ring, six heads, three wires.
        assert_eq!(pod.parts.len(), 2 + FASTENERS + FASTENERS / 2);
        assert!(
            pod.parts.iter().all(|p| p.at == [0.0, 0.0]),
            "all hardware centred in its sprite"
        );
        assert!(pod.materials().iter().any(|m| m.name() == "gt3_dial"));
        assert_eq!(pod.swing.len() + 1, 3);
        let ball = ball_scene();
        assert_eq!(ball.parts.len(), 2 + CAGE_SCREWS);
        assert!(ball.materials().iter().any(|m| m.name() == "gt3_ball_upper"));
        assert!(ball.materials().iter().any(|m| m.name() == "gt3_ball_lower"));
        assert_eq!(ball.swing.len() + 1, 3);
        // The three azimuths are the rest key and its swing, as PorscheAnalog's tubes.
        assert_eq!(key_azimuth(&ball, 0), crate::hero::rig::SWING[0]);
        assert_eq!(key_azimuth(&ball, 2), crate::hero::rig::SWING[2]);
    }

    #[test]
    fn the_cage_screws_sit_on_the_raised_inner_level_between_the_figures() {
        let s = ball_scene();
        let flat_in = BALL_R + CAGE_CHAMFER_IN;
        let inner_top_out = flat_in + (CAGE_OUT - CAGE_CHAMFER_OUT - flat_in) * 0.55;
        let mut n = 0;
        for p in s.parts.iter().filter(|p| p.name.starts_with("cage_screw_")) {
            let Shape::Extrude { outline, .. } = &p.shape else {
                panic!("a cage screw is an extrusion");
            };
            for q in &outline.points {
                let r = q[0].hypot(q[1]);
                assert!(r > flat_in && r < inner_top_out, "screw corner at R {r}");
            }
            let (x0, y0, x1, y1) = outline.bounds();
            let a = ((y0 + y1) * 0.5).atan2((x0 + x1) * 0.5).to_degrees().rem_euclid(30.0);
            assert!((a - 15.0).abs() < 0.3, "screw {n} is on a 30 degree figure ({a})");
            n += 1;
        }
        assert_eq!(n, CAGE_SCREWS);
    }

    #[test]
    fn the_work_drive_masters_folder_is_the_dashs_masters_folder() {
        // Without the override, the dash's `masters` folder under the work root.
        if std::env::var_os(WORK_MASTERS_ENV).is_none() {
            let d = dash_masters_dir();
            assert!(d.ends_with(Path::new("gt3_rs_apogee").join("masters")));
            assert!(d.starts_with(WORK_ROOT));
        }
    }

    #[test]
    fn masters_are_copied_into_their_folders_with_their_previews() {
        let root = std::env::temp_dir().join(format!("gt3_masters_test_{}", std::process::id()));
        let (src, prev, dest) = (root.join("pod"), root.join("previews"), root.join("dest"));
        assert!(std::fs::create_dir_all(&src).is_ok() && std::fs::create_dir_all(&prev).is_ok());
        assert!(std::fs::write(src.join("beauty_0.png"), b"x").is_ok());
        assert!(std::fs::write(prev.join("pod_beauty_0_preview.png"), b"y").is_ok());
        assert!(std::fs::write(prev.join("other.txt"), b"z").is_ok());
        let masters = vec![(src.join("beauty_0.png"), "beauty".to_string())];
        assert_eq!(copy_masters(&masters, &prev, &dest).ok(), Some(2));
        assert!(dest.join("pod").join("beauty_0.png").is_file());
        assert!(dest.join("pod_beauty_0_preview.png").is_file());
        assert!(!dest.join("other.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
