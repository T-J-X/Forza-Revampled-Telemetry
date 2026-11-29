//! SkylineR34Mfd's bespoke assets (`assets/clusters/skyline_r34_mfd/`, ledger
//! `assets/clusters/skyline_r34_mfd/ASSETS.md`): the physical hardware of the R34 GT-R's stock
//! night meters and its Multi Function Display pod, rendered in Blender through the hero library
//! and drawn by the cluster at full strength under its live vectors (Penpot page
//! `07 · SkylineR34Mfd`, `crates/fh6-clusters/src/clusters/skyline_r34_mfd/README.md`).
//!
//! Order (ComfyUI first, Blender last):
//! - **Dial print (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of matte black
//!   screen-printed film, made neutral (luminance only) before Blender reads it: the grain of
//!   the tachometer's and the mini speedometer's faces.
//! - **Pod plastic (ComfyUI):** a seamless 4096 px macro of moulded charcoal plastic with the
//!   fine stipple of a late-1990s Japanese dashboard: the MFD pods and the window frames.
//! - **Hardware (Blender, Cycles):** the tach face (a light grey print the cluster tints to the
//!   face colour), the tach ring with the gear window's frame set into the oil-pressure slot, and
//!   the hub cap, each its own sprite so the needle sits between face and cap; the tach needle
//!   (eight azimuths, tinted by the cluster); the MFD tile pod and the small G pod (moulded
//!   housing, a deep step down to the screen); the speed window's frame; the miniature of the
//!   stock 0-180 km/h speedometer (face and bezel); and the shift lamps' smoked caps. Each is a
//!   sprite at 1 px per 4K px (rendered at 2 px and box-filtered), at the key's rest azimuth and
//!   its ±25° swing. The tach ring is rendered here: the library's `tach_ring_440` has the same
//!   materials but is 40 px too small for the 480 px dial the board settled on.
//!
//! `cargo run --release -p asset-forge -- --lane cloud --masters skyline_r34_mfd build --set
//! skyline_r34_mfd` (hold the lane's lock). The SDXL textures are cached by their fingerprints
//! and each Blender scene by its own, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{self, BezelSpec, Mesh};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::SWING;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Rendered, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/skyline_r34_mfd";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "skyline_r34_mfd";

/// Render scale of every scene (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of the plates and of the small sprites.
const PLATE_SAMPLES: u32 = 256;
const SPRITE_SAMPLES: u32 = 192;
/// The meters sit in the binnacle's shade: the hero rig at this power (as PorscheAnalog), so the
/// black print stays black and only chamfer glints reach white.
const CABIN: f32 = 0.45;

/// Tach: face radius, the ring's outer radius (a 14 px band, as the library's 440 ring) and the
/// sprite side. The dial grew from the brief's 440 to 480 on the board so the gear window in the
/// oil-pressure slot holds a cap of 150 px.
const FACE_R: f32 = 226.0;
const RING_R: f32 = 240.0;
const FACE_SPRITE: f32 = 496.0;
/// Hub cap (radius, height, collar).
const HUB: (f32, f32, f32) = (28.0, 12.0, 2.0);
/// Gear window in the oil-pressure slot, round the tach centre: top and bottom edge (y down),
/// half width at the top and at the bottom, corner radius (local px; the cluster's `Geom`).
pub const GEAR_WIN: (f32, f32, f32, f32, f32) = (44.0, 212.0, 92.0, 80.0, 14.0);
/// The tach needle: tail past the pivot, tip, half width, ridge.
const NEEDLE: (f32, f32, f32, f32) = (42.0, 204.0, 5.2, 2.8);
/// Needles render with the key every 45° from the rest azimuth (−135°).
const NEEDLE_SWING: [f32; 7] = [-90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0];
/// MFD tile pod and G pod (outer w × h, corner radius); their screens open `POD_INSET` px in.
pub const POD_TILE: (f32, f32, f32) = (440.0, 250.0, 22.0);
pub const POD_G: (f32, f32, f32) = (180.0, 150.0, 22.0);
pub const POD_INSET: f32 = 20.0;
/// Speed window frame (outer w × h, corner radius); the LCD opens `SPEED_INSET` px in.
pub const SPEED_WIN: (f32, f32, f32) = (340.0, 150.0, 18.0);
pub const SPEED_INSET: f32 = 8.0;
/// The miniature of the stock 0-180 km/h speedometer: face radius, bezel outer radius.
pub const MINI: (f32, f32) = (58.0, 66.0);
/// Mini dial hub cap (radius, height, collar).
const MINI_HUB: (f32, f32, f32) = (9.0, 5.0, 1.5);
/// Shift lamp cap: lens radius, height, collar; sprite side.
const LAMP: (f32, f32, f32) = (14.0, 6.0, 2.0);
const LAMP_SPRITE: f32 = 40.0;

/// Corner points per quarter of every rounded frame contour.
const CORNER_SEGS: usize = 8;

// The gear window sits in the face's dead zone under the hub; the needle clears the hub and ends
// inside the ticks (checked when the crate compiles).
const _: () = {
    assert!(GEAR_WIN.0 > HUB.0);
    assert!(RING_R + 8.0 <= FACE_SPRITE * 0.5);
    assert!(NEEDLE.1 < FACE_R - 10.0);
    assert!(NEEDLE.0 > HUB.0);
    assert!(POD_INSET * 2.0 < POD_G.1);
};

/// ComfyUI: the dial print. Names only the material (no instrument words, or SDXL draws gauges).
/// Rejected at 1:1 (KPR8): v1 ("extreme macro ... screen printed film", seed 120 101) came back as
/// a reptile-scale cell pattern; v2 ("a featureless sheet", seed 120 111) as draped fabric folds
/// with hard seam-repaint crosses. v3 takes the paint-macro wording that gave PorscheAnalog a
/// clean, even grain: the R34's face is a matte printed surface of the same scale.
const DIAL_PRINT: Recipe = Recipe {
    name: "skyline_r34_mfd_dial_print_v3",
    prompt: "extreme macro photograph of matte black powder coat paint, fine uniform orange peel \
             texture with tiny soft pigment flecks, a completely flat painted surface filling the \
             whole frame, top-down, even soft diffuse light, seamless tileable texture, physically \
             based material scan",
    negative: "dial, gauge, instrument, clock, watch, speedometer, circle, ring, numerals, \
               numbers, letters, ticks, needle, chrome, metal rim, bezel, scratches, dust, \
               fingerprints, fabric, folds, drapery, cells, scales, leather pores, carbon weave, \
               glossy reflections",
    seed: 120_121,
};
/// ComfyUI: the moulded pod plastic (the MFD housing and the window frames). Rejected at 1:1
/// (KPR8): v1 (seed 120 102) came back as dune ridges and marbled streaks; v2 (seed 120 112) as
/// sand patches with hard seam-repaint bars. v3 uses the same paint-macro wording, on a grey
/// textured moulding.
const POD_PLASTIC: Recipe = Recipe {
    name: "skyline_r34_mfd_pod_plastic_v3",
    prompt: "extreme macro photograph of dark charcoal textured paint on moulded plastic, fine \
             uniform sandblasted matte finish with tiny soft speckles, a completely flat surface \
             filling the whole frame, top-down, even soft diffuse light, seamless tileable \
             texture, physically based material scan",
    negative: "dial, gauge, instrument, screen, buttons, numerals, numbers, letters, text, logo, \
               waves, dunes, ridges, rocks, stones, pebbles, sand patches, cells, scales, cracks, \
               marble, veins, stripes, folds, fabric, leather, carbon weave, metal, scratches, \
               dust, glossy reflections",
    seed: 120_122,
};
/// Size of both textures (master and the file Blender reads).
const TEX_SIZE: usize = 4096;
/// One repeat of the print grain and of the plastic stipple (local px).
const PRINT_TILE: f32 = 512.0;
const PLASTIC_TILE: f32 = 384.0;
/// Spread of the neutral grain round mid grey (sRGB units) and the evening window.
const PRINT_SPREAD: f32 = 0.07;
const PLASTIC_SPREAD: f32 = 0.10;
const GRAIN_WINDOW: usize = 48;
/// Version of the neutralisation (part of the file names, so a change re-renders the scenes).
const NEUTRAL_V: &[u8] = b"skyline_r34_mfd neutral grain v1";
/// Albedo tints over the neutral grain (whose mean is 0.214 linear): black print about 0.006,
/// charcoal plastic about 0.02.
/// The faces render as light grey print (about 0.19 linear albedo) so the cluster can tint them
/// to any face colour, the Retro rule's face option; black is the default tint.
const FACE_TINT: [f32; 3] = [0.9, 0.9, 0.9];
const PLASTIC_TINT: [f32; 3] = [0.095, 0.095, 0.10];

/// Builds the textures and the hardware, writes the runtime files and the dash's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("skyline_r34_mfd")?;
    let tex_dir = scratch.join("textures");
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the dial print and the pod plastic, each made neutral.
    let print_raw = texture::make_texture(&ctx.paths, &DIAL_PRINT, TEX_SIZE, &tex_dir)?;
    let print = neutral(&print_raw, &tex_dir, "dial_print", PRINT_SPREAD)?;
    let plastic_raw = texture::make_texture(&ctx.paths, &POD_PLASTIC, TEX_SIZE, &tex_dir)?;
    let plastic = neutral(&plastic_raw, &tex_dir, "pod_plastic", PLASTIC_SPREAD)?;
    for (raw, flat, r, what, tile) in [
        (
            &print_raw,
            &print,
            &DIAL_PRINT,
            "the colour and relief of the tach and mini speedometer faces",
            PRINT_TILE,
        ),
        (
            &plastic_raw,
            &plastic,
            &POD_PLASTIC,
            "the moulded surface of the MFD pods and window frames",
            PLASTIC_TILE,
        ),
    ] {
        masters.push((raw.clone(), format!("{} (ComfyUI, seamless 4096 px)", r.name)));
        masters.push((
            flat.clone(),
            format!("{} made neutral (luminance only): the file Blender reads", r.name),
        ));
        rows.push(format!(
            "| (no runtime file: rendered into the sprites) | seamless texture | {s}x{s} | master | comfyui:skyline_r34_mfd::{n} (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | {what} (one repeat per {tile} px). Masters `{raw}`, `{flat}` |",
            s = TEX_SIZE,
            n = r.name,
            seed = r.seed,
            prompt = squash(r.prompt),
            raw = file_name(raw),
            flat = file_name(flat),
        ));
    }

    // 2. Blender: every part, three key azimuths each (the needle eight).
    let jobs: Vec<(Scene, &str, String)> = vec![
        (
            face("tach_face", FACE_R, &print),
            "tach_face",
            format!("tach face (R {FACE_R}): grained print rendered light grey, tinted to the face colour by the cluster; sprite {} px round the pivot", 2.0 * FACE_R + 8.0),
        ),
        (
            tach_bezel(),
            "tach_bezel",
            format!("tach ring (R {FACE_R} to {RING_R}): matte black plastic with a polished inner chamfer, and the gear window's moulded frame in the oil-pressure slot; sprite {FACE_SPRITE} px round the pivot, empty inside"),
        ),
        (
            hub("hub", HUB),
            "hub",
            format!("tach hub cap (R {}): satin black chrome dome over the needle's root", HUB.0),
        ),
        (
            needle(),
            "needle",
            "tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot".into(),
        ),
        (
            pod("pod_tile", POD_TILE, &plastic),
            "pod_tile",
            format!("MFD tile pod {}x{}: moulded charcoal housing, a deep step down to the screen opening {POD_INSET} px in", POD_TILE.0, POD_TILE.1),
        ),
        (
            pod("pod_g", POD_G, &plastic),
            "pod_g",
            format!("MFD G pod {}x{}: as the tile pod", POD_G.0, POD_G.1),
        ),
        (
            speed_frame(&plastic),
            "speed_frame",
            format!("speed window frame {}x{}: moulded frame round the LCD, opening {SPEED_INSET} px in", SPEED_WIN.0, SPEED_WIN.1),
        ),
        (
            face("mini_face", MINI.0, &print),
            "mini_face",
            format!("mini speedometer face (R {}): grained print rendered light grey, tinted by the cluster", MINI.0),
        ),
        (
            mini_bezel(),
            "mini_bezel",
            format!("mini speedometer bezel (R {} to {}): black plastic with a polished inner chamfer, and its hub cap; empty inside", MINI.0, MINI.1),
        ),
        (
            lamp_cap(),
            "lamp_cap",
            format!("shift lamp cap, smoked dome lens (R {}) in a black collar, off; the cluster lights it", LAMP.0),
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
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (skyline_r34_mfd::{stem}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `{stem}/{master}` |",
                az = key_azimuth(scene, i),
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {}°", key_azimuth(scene, i))));
        }
        note_data_masters(stem, &out, &mut masters);
    }

    // 3. Previews beside the masters (the masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // 4. The dash's own ledger.
    let mut md = String::from(
        "# SkylineR34Mfd assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane cloud --masters skyline_r34_mfd build --set skyline_r34_mfd` (recipe `tools/asset-forge/src/recipes/skyline_r34_mfd.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.\n\nNot used from the library: `prebuild/sprites/tach_ring_440_*` (same ring materials, but 440 px; the board's dial is 480 px, so the ring is rendered with the face).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/skyline_r34_mfd/`)\n\nCopied by `--masters skyline_r34_mfd`: the Blender outputs into one sub-folder per job (`hero_skyline_r34_mfd_<stem>`), the ComfyUI masters into `comfyui/`, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} rows + ASSETS.md)", rows.len());
    Ok(())
}

/// One point of a frame's cross-section: how far in from the outer edge, how high, which slot.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sec {
    inset: f32,
    z: f32,
    slot: u8,
}

const fn sec(inset: f32, z: f32, slot: u8) -> Sec {
    Sec { inset, z, slot }
}

/// A rounded frame swept round a rounded rectangle (`w` × `h`, corner radius `r`, centred on
/// `(cx, cy)`), narrowed towards its bottom edge by `taper` (0 = a rectangle; the bottom is
/// `1 − taper` as wide as the top), with the cross-section `profile` from the outer wall inwards.
/// Every contour has the same number of points, so neighbours join in quads, wound clockwise on
/// screen (counter-clockwise seen from +z once the library flips y). The opening inside the last
/// contour stays empty: the cluster draws the screen there.
fn frame_mesh(cx: f32, cy: f32, w: f32, h: f32, r: f32, taper: f32, profile: &[Sec]) -> Mesh {
    let n = 4 * (CORNER_SEGS + 1);
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(n * profile.len());
    for s in profile {
        let (iw, ih) = ((w - 2.0 * s.inset).max(2.0), (h - 2.0 * s.inset).max(2.0));
        let ir = (r - s.inset).max(1.0).min(iw * 0.5).min(ih * 0.5);
        let (hx, hy) = (iw * 0.5 - ir, ih * 0.5 - ir);
        for (sx, sy, a0) in [
            (1.0, 1.0, 0.0),
            (-1.0, 1.0, 90.0),
            (-1.0, -1.0, 180.0),
            (1.0, -1.0, 270.0_f32),
        ] {
            for i in 0..=CORNER_SEGS {
                let a = (a0 + 90.0 * i as f32 / CORNER_SEGS as f32).to_radians();
                let (x, y) = (sx * hx + ir * a.cos(), sy * hy + ir * a.sin());
                // y runs from −h/2 (top) to +h/2 (bottom); the bottom is narrower by `taper`.
                let k = 1.0 - taper * ((y + h * 0.5) / h).clamp(0.0, 1.0);
                verts.push([cx + x * k, cy + y, s.z]);
            }
        }
    }
    let mut faces = Vec::with_capacity(n * (profile.len() - 1));
    let mut mats = Vec::with_capacity(n * (profile.len() - 1));
    for (p, pair) in profile.windows(2).enumerate() {
        let (o, i) = ((p * n) as u32, ((p + 1) * n) as u32);
        for j in 0..n as u32 {
            let jn = (j + 1) % n as u32;
            faces.push(vec![o + j, o + jn, i + jn, i + j]);
            mats.push(pair[1].slot);
        }
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The moulded charcoal plastic of the pods and frames (slot 0), over the ComfyUI stipple.
fn plastic_mat(tex: &Path) -> Mat {
    mat::leather([0.02, 0.02, 0.021], 2.0)
        .named("r34_pod_plastic")
        .set("texture", tex.to_string_lossy().to_string())
        .set("tile_px", PLASTIC_TILE)
        .set("tint", serde_json::json!(PLASTIC_TINT))
        .set("sheen", 0.0)
        .rough(0.62)
}

/// The deep black of a pod's screen step (slot 1).
fn step_mat() -> Mat {
    mat::matte([0.004, 0.004, 0.005]).named("r34_step").rough(0.7)
}

/// The grained black print of a dial face.
fn face_mat(tex: &Path) -> Mat {
    mat::leather([0.02, 0.02, 0.021], 2.5)
        .named("r34_print")
        .set("texture", tex.to_string_lossy().to_string())
        .set("tile_px", PRINT_TILE)
        .set("tint", serde_json::json!(FACE_TINT))
        .set("sheen", 0.0)
        .rough(0.82)
}

/// A plate scene over `frame`, in the binnacle's shade.
fn plate(name: &str, frame: Frame) -> Scene {
    let mut s = Scene::new(name, frame.scaled(MASTER_SCALE));
    s.rig = s.rig.clone().power(CABIN);
    s.samples = PLATE_SAMPLES;
    s.swing = SWING[1..].to_vec();
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    s
}

/// A dial face of radius `r`: the grained print, rendered light grey for the cluster to tint.
fn face(stem: &str, r: f32, print: &Path) -> Scene {
    let mut s = plate(
        &format!("skyline_r34_mfd_{stem}"),
        Frame::square(0.0, 0.0, 2.0 * r + 8.0),
    );
    s.add(Part::face(stem, [0.0, 0.0], 0.0, r, face_mat(print)));
    s
}

/// A satin black-chrome hub cap (radius, height, collar).
fn hub(stem: &str, (r, h, collar): (f32, f32, f32)) -> Scene {
    let mut s = plate(
        &format!("skyline_r34_mfd_{stem}"),
        Frame::square(0.0, 0.0, 2.0 * r + 12.0),
    );
    s.samples = SPRITE_SAMPLES;
    let cap = mat::polished(metal::BLACK_CHROME).rough(0.32).named("r34_hub");
    s.add(Part::dome(stem, [0.0, 0.0], 0.0, r, h, collar, [cap.clone(), cap]));
    s
}

/// The tach ring and the gear window's frame in the oil-pressure slot (empty inside: the face
/// and the hub cap are their own sprites, so the needle can sit between them).
fn tach_bezel() -> Scene {
    let mut s = plate("skyline_r34_mfd_tach_bezel", Frame::square(0.0, 0.0, FACE_SPRITE));
    let ring = BezelSpec {
        r_in: FACE_R,
        r_out: RING_R,
        height: 10.0,
        drop: 3.5,
        chamfer_in: 3.8,
        chamfer_out: 2.2,
        fillet: 0.8,
        step: 0.0,
    };
    s.add(Part::bezel("tach_ring", [0.0, 0.0], 0.0, ring, ring_mats()));
    let (top, bottom, ht, hb, r) = GEAR_WIN;
    let taper = 1.0 - hb / ht;
    let profile = [
        sec(0.0, 0.0, 0),
        sec(0.0, 3.0, 0),
        sec(1.5, 5.5, 0),
        sec(4.0, 6.5, 0),
        sec(5.5, 5.0, 0),
        sec(6.5, 1.0, 1),
        sec(7.5, 0.4, 1),
    ];
    let frame = frame_mesh(0.0, (top + bottom) * 0.5, 2.0 * ht, bottom - top, r, taper, &profile);
    s.add(Part::mesh(
        "gear_window_frame",
        [0.0, 0.0],
        0.0,
        frame,
        vec![
            mat::matte([0.016, 0.016, 0.018]).named("r34_window_frame").rough(0.45),
            step_mat(),
        ],
    ));
    s
}

/// The tach needle, pointing up from its pivot: white paint the cluster tints.
fn needle() -> Scene {
    let (tail, tip, half_w, ridge) = NEEDLE;
    let mut s = Scene::new(
        "skyline_r34_mfd_needle",
        Frame::rect(-12.0, -tip - 6.0, 24.0, tip + tail + 16.0).scaled(MASTER_SCALE),
    );
    s.samples = SPRITE_SAMPLES;
    s.swing = NEEDLE_SWING.to_vec();
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: false,
        rmh: false,
        emission: false,
    };
    let widest = tail / (tail + tip);
    let blade = geom::blade(-tail, tip, half_w, widest, ridge, 0.0);
    let paint = mat::enamel([0.86, 0.86, 0.84]).named("r34_needle_paint");
    s.add(Part::mesh(
        "needle",
        [0.0, 0.0],
        0.0,
        blade,
        vec![
            paint.clone(),
            paint,
            mat::matte([0.02, 0.02, 0.02]).named("r34_needle_under"),
        ],
    ));
    s
}

/// An MFD pod: the moulded housing with its rounded top edge and a deep step down to the screen.
fn pod(stem: &str, (w, h, r): (f32, f32, f32), plastic: &Path) -> Scene {
    let mut s = plate(
        &format!("skyline_r34_mfd_{stem}"),
        Frame::rect(-w * 0.5 - 6.0, -h * 0.5 - 6.0, w + 12.0, h + 12.0),
    );
    let profile = [
        sec(0.0, 0.0, 0),
        sec(0.0, 9.0, 0),
        sec(1.5, 12.0, 0),
        sec(4.0, 13.5, 0),
        sec(13.0, 13.5, 0),
        sec(15.5, 12.0, 0),
        sec(16.0, 11.0, 1),
        sec(16.5, 3.0, 1),
        sec(18.0, 2.0, 1),
        sec(POD_INSET, 2.0, 1),
    ];
    s.add(Part::mesh(
        stem,
        [0.0, 0.0],
        0.0,
        frame_mesh(0.0, 0.0, w, h, r, 0.0, &profile),
        vec![plastic_mat(plastic), step_mat()],
    ));
    s
}

/// The speed window's frame: a thinner moulding round the LCD.
fn speed_frame(plastic: &Path) -> Scene {
    let (w, h, r) = SPEED_WIN;
    let mut s = plate(
        "skyline_r34_mfd_speed_frame",
        Frame::rect(-w * 0.5 - 6.0, -h * 0.5 - 6.0, w + 12.0, h + 12.0),
    );
    let profile = [
        sec(0.0, 0.0, 0),
        sec(0.0, 4.0, 0),
        sec(1.5, 6.5, 0),
        sec(4.5, 7.0, 0),
        sec(6.0, 5.5, 0),
        sec(6.8, 1.0, 1),
        sec(SPEED_INSET, 0.5, 1),
    ];
    s.add(Part::mesh(
        "speed_frame",
        [0.0, 0.0],
        0.0,
        frame_mesh(0.0, 0.0, w, h, r, 0.0, &profile),
        vec![plastic_mat(plastic), step_mat()],
    ));
    s
}

/// The mini speedometer's bezel: black plastic with a polished inner chamfer, and its hub cap
/// (the face is its own sprite, tinted by the cluster).
fn mini_bezel() -> Scene {
    let (face_r, outer) = MINI;
    let mut s = plate(
        "skyline_r34_mfd_mini_bezel",
        Frame::square(0.0, 0.0, 2.0 * outer + 12.0),
    );
    let spec = BezelSpec {
        r_in: face_r,
        r_out: outer,
        height: 7.0,
        drop: 2.5,
        chamfer_in: 2.4,
        chamfer_out: 1.6,
        fillet: 0.6,
        step: 0.0,
    };
    s.add(Part::bezel("mini_bezel", [0.0, 0.0], 0.0, spec, ring_mats()));
    let cap = mat::polished(metal::BLACK_CHROME).rough(0.32).named("r34_hub");
    s.add(Part::dome(
        "mini_hub",
        [0.0, 0.0],
        0.0,
        MINI_HUB.0,
        MINI_HUB.1,
        MINI_HUB.2,
        [cap.clone(), cap],
    ));
    s
}

/// The ring materials of the stock meters: polished inner chamfer, matte black plastic.
fn ring_mats() -> [Mat; 4] {
    [
        mat::polished(metal::CHROME).named("r34_chamfer"),
        mat::matte([0.012, 0.012, 0.013]).named("r34_plastic").rough(0.55),
        mat::matte([0.006, 0.006, 0.007]).named("r34_wall"),
        mat::matte([0.012, 0.012, 0.013]).named("r34_outer").rough(0.55),
    ]
}

/// A shift lamp's smoked dome lens in its black collar, unlit.
fn lamp_cap() -> Scene {
    let mut s = Scene::new(
        "skyline_r34_mfd_lamp_cap",
        Frame::square(0.0, 0.0, LAMP_SPRITE).scaled(MASTER_SCALE),
    );
    s.rig = s.rig.clone().power(CABIN);
    s.samples = SPRITE_SAMPLES;
    s.swing = SWING[1..].to_vec();
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;
    s.add(Part::ring(
        "lamp_collar",
        [0.0, 0.0],
        0.0,
        LAMP.0,
        LAMP.0 + 3.0,
        2.5,
        mat::matte([0.008, 0.008, 0.009]).named("r34_collar").rough(0.5),
    ));
    let lens = mat::led_cap([0.06, 0.012, 0.012], 0.0).named("r34_lamp_lens");
    s.add(Part::dome(
        "lamp_lens",
        [0.0, 0.0],
        0.0,
        LAMP.0,
        LAMP.1,
        LAMP.2,
        [lens.clone(), lens],
    ));
    s
}

/// The key azimuth (degrees) of beauty pass `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// Box-filters a master beauty (straight alpha, sRGB) to 1 px per 4K px and writes it as an
/// optimised 8-bit PNG. Returns the file's size.
fn runtime_png(master: &Path, out: &Path) -> Result<u64> {
    let src = img::load(master)?;
    let small = img::box_down(&src, MASTER_SCALE.round().max(1.0) as usize);
    img::save_png(&small, out, false, true)
}

/// A neutral copy of an SDXL texture (luminance only, mid-grey mean, `spread` deviation), named
/// by a fingerprint of the source and the settings.
fn neutral(src: &Path, dir: &Path, stem: &str, spread: f32) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[&bytes, NEUTRAL_V, &spread.to_le_bytes(), &GRAIN_WINDOW.to_le_bytes()]);
    let out = dir.join(format!("skyline_r34_mfd_{stem}_neutral_{}.png", &fp[..12]));
    if out.is_file() {
        return Ok(out);
    }
    let flat = img::neutral_luma(&img::load(src)?, GRAIN_WINDOW, spread);
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
}

/// Notes the data passes of a scene (normal, height, AO) as masters.
fn note_data_masters(stem: &str, r: &Rendered, masters: &mut Vec<(PathBuf, String)>) {
    for (p, what) in [
        (&r.normal, "tangent-space normal (16-bit)"),
        (&r.height, "height (16-bit)"),
        (&r.ao, "ambient occlusion (16-bit)"),
    ] {
        if let Some(p) = p {
            masters.push((p.clone(), format!("{stem}, {what}")));
        }
    }
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

/// A prompt on one line, with runs of spaces collapsed.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_contours_join_in_quads_and_the_opening_is_where_the_screen_goes() {
        let profile = [sec(0.0, 0.0, 0), sec(0.0, 9.0, 0), sec(POD_INSET, 2.0, 1)];
        let m = frame_mesh(0.0, 0.0, POD_TILE.0, POD_TILE.1, POD_TILE.2, 0.0, &profile);
        let n = 4 * (CORNER_SEGS + 1);
        assert_eq!(m.verts.len(), n * 3);
        assert_eq!(m.faces.len(), n * 2);
        assert!(m.faces.iter().all(|f| f.len() == 4));
        let inner = &m.verts[2 * n..];
        let max_x = inner.iter().map(|v| v[0]).fold(f32::MIN, f32::max);
        let max_y = inner.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        assert!((max_x - (POD_TILE.0 * 0.5 - POD_INSET)).abs() < 0.01);
        assert!((max_y - (POD_TILE.1 * 0.5 - POD_INSET)).abs() < 0.01);
    }

    #[test]
    fn the_outer_contour_winds_clockwise_on_screen() {
        let m = frame_mesh(0.0, 0.0, 100.0, 60.0, 10.0, 0.0, &[sec(0.0, 0.0, 0), sec(5.0, 1.0, 0)]);
        let n = 4 * (CORNER_SEGS + 1);
        let area: f32 = (0..n)
            .map(|i| {
                let (a, b) = (m.verts[i], m.verts[(i + 1) % n]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum();
        // Positive shoelace area with y down = clockwise on screen.
        assert!(area > 0.0, "{area}");
    }

    #[test]
    fn the_gear_window_tapers_and_fits_inside_the_face() {
        let (top, bottom, ht, hb, r) = GEAR_WIN;
        let m = frame_mesh(
            0.0,
            (top + bottom) * 0.5,
            2.0 * ht,
            bottom - top,
            r,
            1.0 - hb / ht,
            &[sec(0.0, 0.0, 0), sec(7.5, 0.4, 1)],
        );
        for v in &m.verts {
            assert!(v[0].hypot(v[1]) < FACE_R, "({}, {}) leaves the face", v[0], v[1]);
        }
        let bottom_w = m
            .verts
            .iter()
            .filter(|v| v[1] > bottom - 1.0)
            .map(|v| v[0].abs())
            .fold(0.0, f32::max);
        assert!(bottom_w < hb + 0.5 && bottom_w > hb - 15.0, "{bottom_w}");
    }

    #[test]
    fn every_scene_has_three_keys_and_the_needle_eight() {
        let p = Path::new("t.png");
        for s in [
            face("tach_face", FACE_R, p),
            tach_bezel(),
            hub("hub", HUB),
            pod("pod_tile", POD_TILE, p),
            pod("pod_g", POD_G, p),
            speed_frame(p),
            face("mini_face", MINI.0, p),
            mini_bezel(),
            lamp_cap(),
        ] {
            assert_eq!(s.swing.len(), 2, "{}", s.name);
            let (w, h) = s.frame.resolution();
            assert!(w % 2 == 0 && h % 2 == 0, "{} renders whole 4K px", s.name);
        }
        assert_eq!(needle().swing.len() + 1, 8);
    }
}
