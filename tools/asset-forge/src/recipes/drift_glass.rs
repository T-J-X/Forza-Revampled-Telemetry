//! DriftGlass's bespoke assets (`assets/clusters/drift_glass/`, ledger
//! `assets/clusters/drift_glass/ASSETS.md`): the physical parts of "the judge's line" (the v3
//! board, `crates/fh6-clusters/src/clusters/drift_glass/BOARD.md`), rendered so the cluster
//! draws them at full strength under its live vectors (the lit LEDs, the digits, the drift-line
//! bands, the trace).
//!
//! Order (ComfyUI first, Blender last):
//! - **Tarmac (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px aerial view of a drift
//!   circuit's asphalt, blackened by tyre rubber in long marks. (A first macro of the aggregate
//!   was about 500 times too large for a window where the car is 99 px long, and was rejected at
//!   the 1:1 check.) The cluster scrolls it under the judge's window at the car's speed, so the
//!   ground moves past the car. The runtime file is the same picture pressed down to the dim
//!   range the window needs (mean linear luminance about 0.022) and stored as 8-bit grey.
//! - **The LED bar (Blender):** a pillowed black-glass bar on a polished black-chrome plinth with
//!   15 black-chrome bezels and smoked lens domes, three key azimuths.
//! - **The window frame (Blender):** the polished black-chrome rim round the judge's window,
//!   three key azimuths; and its **cover glass** (Blender, glass only, lit without the overhead
//!   sky so that only its rounded edge reflects and its flat face stays clear), drawn by the
//!   cluster after the window's content.
//! - **The car (Blender):** a generic coupé seen from straight above (nose up): a graphite
//!   body, a black-glass greenhouse under a body-colour roof panel (so the windscreen and the
//!   rear window show), two headlamp lenses at the nose and four tyres, three key azimuths. The
//!   cluster rotates it by the slip angle and draws its brake lights.
//!
//! The numbers below mirror the cluster's `Geom` (local px round the cockpit anchor
//! (1920, 1835)).
//!
//! `cargo run --release -p asset-forge -- --lane cloud --masters drift_glass build --set drift_glass`
//! (hold the GPU lock of the lane you run on). Each job is cached by its fingerprint, so a rebuild
//! with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/drift_glass";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "drift_glass";

/// Render scale of every scene (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples.
const SAMPLES: u32 = 192;
/// Every static part must stay dim (the static-parts cap): the rig runs at this power.
const RIG_POWER: f32 = 0.55;
/// The hero rig's overhead sky, turned down so flat black faces stay black (`gt7_hood_pro`'s
/// lesson), and the studio world with it.
const SKY_SHARE: f32 = 0.4;
const HDRI_SHARE: f32 = 0.5;
/// A long strip straight up the screen lights the top edge of every pillowed part: azimuth
/// offset from the key, elevation, distance, length and width (shares of the span), power.
const TOP_STRIP: (f32, f32, f32, f32, f32, f32) = (45.0, 55.0, 2.0, 1.4, 0.08, 0.25);

/// The LED bar: housing centre y, size and corner radius; LED count, pitch, lens and bezel radii.
const BAR_CY: f32 = -291.0;
const BAR_WH: [f32; 2] = [1000.0, 48.0];
const BAR_R: f32 = 7.0;
const LEDS: usize = 15;
const LED_PITCH: f32 = 62.0;
const LENS_R: f32 = 11.0;
const BEZEL_R: f32 = 14.0;
/// Housing height and bevel (px), lens dome height.
const BAR_H: f32 = 10.0;
const BAR_BEVEL: f32 = 8.0;
const LENS_H: f32 = 3.0;
/// The polished plinth under the bar shows this far round it; its height and chamfer.
const PLINTH: f32 = 4.0;
const PLINTH_H: f32 = 4.0;
const PLINTH_BEVEL: f32 = 3.5;
/// The bar's render frame (local px), inside the cockpit envelope's top edge (y -320).
const BAR_FRAME: [f32; 4] = [-512.0, -320.0, 1024.0, 58.0];

/// The judge's window: centre, size, corner radius, rim width; the frame's render frame.
const WIN_C: [f32; 2] = [0.0, 122.0];
const WIN_WH: [f32; 2] = [580.0, 210.0];
const WIN_R: f32 = 10.0;
const WIN_RIM: f32 = 5.0;
const WIN_FRAME: [f32; 4] = [-300.0, 7.0, 600.0, 230.0];
/// The cover glass: its thickness and the radius of its rounded edge (px).
const GLASS_H: f32 = 6.0;
const GLASS_BEVEL: f32 = 5.0;

/// The car: 22 px per metre, a 4.5 m by 1.9 m coupé; its sprite is a square centred on the car.
const PX_PER_M: f32 = 22.0;
const CAR_LW: [f32; 2] = [4.5 * PX_PER_M, 1.9 * PX_PER_M];
const CAR_SPRITE: f32 = 128.0;

// Every LED fits the housing, the car fits its sprite.
const _: () = {
    assert!((LEDS as f32 - 1.0) * LED_PITCH + 2.0 * BEZEL_R < BAR_WH[0]);
    // The bezels sit on the bar's flat centre, and the plinth fits the frame.
    assert!(2.0 * BEZEL_R <= BAR_WH[1] - 2.0 * BAR_BEVEL);
    assert!(BAR_WH[1] + 2.0 * PLINTH < BAR_FRAME[3] && BAR_WH[0] + 2.0 * PLINTH < BAR_FRAME[2]);
    assert!(CAR_LW[0] < CAR_SPRITE && CAR_LW[1] < CAR_SPRITE);
    assert!(WIN_FRAME[2] > WIN_WH[0] && WIN_FRAME[3] > WIN_WH[1]);
};

/// The ComfyUI tarmac. The prompt names only the material, so SDXL draws no objects or marks
/// of its own design (no lines, arrows or lettering).
const TARMAC: Recipe = Recipe {
    name: "drift_glass_tarmac",
    prompt: "aerial drone photograph looking straight down from high above at a wide expanse \
             of smooth dark grey asphalt, the surface blackened by many overlapping black \
             tyre rubber skid marks in long sweeping curved streaks, fine even texture, flat \
             top-down, filling the whole frame, even soft overcast light, no shadows, \
             seamless tileable texture",
    negative: "road markings, painted lines, white lines, yellow lines, arrows, kerbs, curbs, \
               cones, barriers, grass, buildings, people, car, vehicle, wheel, close-up, \
               macro, pebbles, stones, gravel, cobblestones, cracks, puddles, leaves, manhole, \
               logo, text, letters, numbers, frame, border, vignette, perspective, horizon, \
               colour",
    seed: 81_529,
};
/// Size of the texture (master and runtime).
const TARMAC_SIZE: usize = 4096;
/// The runtime tarmac's brightness: the mean linear luminance it is pressed to, and the cap.
const TARMAC_MEAN: f32 = 0.022;
const TARMAC_CAP: f32 = 0.07;

/// Builds the texture and the four scenes, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("drift_glass")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the tarmac.
    let tarmac = texture::make_texture(&ctx.paths, &TARMAC, TARMAC_SIZE, &scratch.join("textures"))?;
    masters.push((
        tarmac.clone(),
        "aerial drift-circuit asphalt with tyre-rubber marks (ComfyUI, seamless 4096 px)".into(),
    ));
    let runtime = dim_tarmac(&img::load(&tarmac)?);
    let bytes = img::save_png(&runtime, &out_dir.join("tarmac.png"), false, true)?;
    rows.push(format!(
        "| `tarmac.png` | seamless aerial asphalt with rubber marks, grey, pressed to mean linear luminance {TARMAC_MEAN} (cap {TARMAC_CAP}) | {s}x{s} | {kb} KB | comfyui:drift_glass::TARMAC (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the ground under the judge's window, scrolled at the car's speed ({PX_PER_M} px per metre). Master `{file}` |",
        s = TARMAC_SIZE,
        kb = bytes / 1024,
        seed = TARMAC.seed,
        prompt = squash(TARMAC.prompt),
        file = file_name(&tarmac),
    ));

    // 2. Blender: the bar, the window frame, its cover glass and the car.
    let jobs: [(Scene, &str, &str); 4] = [
        (
            led_bar(),
            "bar",
            "the shift-light bar: a pillowed black-glass bar on a polished black-chrome plinth, 15 black-chrome bezels and smoked lens domes; covers x -512..512, y -320..-262",
        ),
        (
            window_frame(),
            "frame",
            "the judge's window rim: polished black chrome, 5 px wide, radius 10; covers x -300..300, y 7..237",
        ),
        (
            cover_glass(),
            "glass",
            "the window's lightly smoked polycarbonate cover glass with a rounded edge, edge reflections only; covers x -300..300, y 7..237",
        ),
        (
            car(),
            "car",
            "the car seen from above, nose up: graphite coupé, black-glass greenhouse under a body-colour roof, headlamp lenses, four tyres; a 128 px square centred on the car",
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
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (drift_glass::{stem}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; hero rig with the sky at {SKY_SHARE}, the world at {HDRI_SHARE} and a top strip, at power {RIG_POWER}) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
                az = key_azimuth(scene, i),
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {}°", key_azimuth(scene, i))));
        }
    }

    // 3. Previews beside the masters (the masters themselves are copied by `--masters`).
    let previews = write_previews(&masters, &scratch.join("previews"))?;

    // 4. The cluster's own ledger.
    let mut md = String::from(
        "# DriftGlass assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane cloud --masters drift_glass build --set drift_glass` (recipe `tools/asset-forge/src/recipes/drift_glass.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/drift_glass/`)\n\nCopied by `--masters drift_glass`: the Blender outputs into one sub-folder per job (`hero_drift_glass_<stem>`), the ComfyUI master into `comfyui/`, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// Presses the tarmac master down to the window's dim range: linear luminance scaled so its
/// mean is [`TARMAC_MEAN`], capped at [`TARMAC_CAP`], stored as one sRGB grey channel.
fn dim_tarmac(src: &Img) -> Img {
    let lum = |x: usize, y: usize| {
        let c = |ch: usize| img::srgb_decode(src.get(x, y, ch.min(src.c - 1)));
        img::luma(c(0), c(1), c(2))
    };
    let mut sum = 0.0_f64;
    for y in 0..src.h {
        for x in 0..src.w {
            sum += f64::from(lum(x, y));
        }
    }
    let mean = (sum / (src.w * src.h).max(1) as f64) as f32;
    let k = TARMAC_MEAN / mean.max(1e-4);
    Img::from_fn(src.w, src.h, 1, |x, y| {
        let v = img::srgb_encode((lum(x, y) * k).min(TARMAC_CAP));
        [v, v, v, 1.0]
    })
}

/// Polished black chrome: bezels (dark, so only the chamfers glint).
fn black_chrome() -> Mat {
    mat::polished(metal::BLACK_CHROME).named("dg_black_chrome")
}

/// The bar and the car's glass: black glass under a mirror coat.
fn black_glass() -> Mat {
    mat::piano_black().named("dg_black_glass")
}

/// The car's paint: graphite under a clear coat, light enough to read on the dim tarmac.
fn graphite_paint() -> Mat {
    mat::anodised([0.2, 0.21, 0.23]).named("dg_graphite_paint")
}

/// A smoked lens over an unlit LED: a touch lighter than the black round it, with a mirror coat
/// for the key's glint.
fn smoked_lens() -> Mat {
    Mat::new("dielectric", "dg_smoked_lens")
        .color([0.016, 0.016, 0.018])
        .rough(0.05)
        .set("coat", 1.0)
        .set("coat_rough", 0.0)
}

/// The rig every scene uses: the hero rig with its overhead sky and world turned down and a top
/// strip that lights the upper edges, at [`RIG_POWER`].
fn dash_rig(rest: &Rig) -> Rig {
    let mut r = rest.clone();
    let span = r.lights.first().map_or(1000.0, |l| l.dist / 2.2);
    let key_az = r.lights.first().map_or(SWING[0], |l| l.az);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.hdri *= HDRI_SHARE;
    let (daz, el, dist, len, wid, power) = TOP_STRIP;
    r.lights.push(
        Light::strip(
            "top_strip",
            key_az + daz,
            el,
            span * dist,
            span * len,
            span * wid,
            power,
        )
        .tint([0.96, 0.98, 1.0]),
    );
    r.power(RIG_POWER)
}

/// A scene over `frame` (local px) with the dash's rig, samples and beauty passes.
fn scene(name: &str, frame: [f32; 4]) -> Scene {
    let [x, y, w, h] = frame;
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = dash_rig(&s.rig);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s
}

/// The centre x of LED `i` (0 = the left end).
fn led_x(i: usize) -> f32 {
    (i as f32 - (LEDS as f32 - 1.0) * 0.5) * LED_PITCH
}

/// The shift-light bar over [`BAR_FRAME`].
fn led_bar() -> Scene {
    let mut s = scene("drift_glass_bar", BAR_FRAME);
    s.add(Part::extrude(
        "bar_plinth",
        Outline::rrect(
            0.0,
            BAR_CY,
            BAR_WH[0] + 2.0 * PLINTH,
            BAR_WH[1] + 2.0 * PLINTH,
            BAR_R + PLINTH,
            8,
        ),
        0.0,
        PLINTH_H,
        PLINTH_BEVEL,
        black_chrome(),
    ));
    s.add(Part::extrude(
        "bar_glass",
        Outline::rrect(0.0, BAR_CY, BAR_WH[0], BAR_WH[1], BAR_R, 8),
        0.0,
        BAR_H,
        BAR_BEVEL,
        black_glass(),
    ));
    for i in 0..LEDS {
        let c = [led_x(i), BAR_CY];
        s.add(Part::ring(
            &format!("bezel_{i:02}"),
            c,
            BAR_H,
            LENS_R,
            BEZEL_R,
            2.5,
            black_chrome(),
        ));
        s.add(Part::dome(
            &format!("lens_{i:02}"),
            c,
            BAR_H,
            LENS_R,
            LENS_H,
            0.5,
            [smoked_lens(), black_chrome()],
        ));
    }
    s
}

/// A rounded-rectangle ring (outer `wh`, `rim` px wide) as one closed outline: the outer edge
/// one way, a hairline bridge, the inner edge back the other way.
fn rrect_ring(c: [f32; 2], wh: [f32; 2], r: f32, rim: f32, segs: usize) -> Outline {
    let outer = Outline::rrect(c[0], c[1], wh[0], wh[1], r, segs);
    let inner = Outline::rrect(
        c[0],
        c[1],
        wh[0] - 2.0 * rim,
        wh[1] - 2.0 * rim,
        (r - rim).max(1.0),
        segs,
    );
    let mut points = outer.points.clone();
    if let Some(first) = outer.points.first() {
        points.push(*first);
    }
    let mut back: Vec<[f32; 2]> = inner.points.clone();
    back.reverse();
    if let Some(start) = back.first().copied() {
        points.extend(back);
        points.push(start);
    }
    Outline { points }
}

/// The window's anodised rim over [`WIN_FRAME`].
fn window_frame() -> Scene {
    let mut s = scene("drift_glass_frame", WIN_FRAME);
    s.add(Part::extrude(
        "window_rim",
        rrect_ring(WIN_C, WIN_WH, WIN_R, WIN_RIM, 10),
        0.0,
        5.0,
        2.4,
        black_chrome(),
    ));
    s
}

/// The window's cover glass over [`WIN_FRAME`]: lightly smoked polycarbonate with a rounded
/// edge, rendered over nothing so only its reflections land in the image. The overhead sky and
/// the studio world are off for this scene: seen from straight above a flat face mirrors only
/// the zenith, and with the sky on the whole pane rendered as one grey veil with a hard wedge
/// at the softbox's edge (the first build). Without them the flat face stays clear and the
/// rounded edge carries the key and the strip.
fn cover_glass() -> Scene {
    let mut s = scene("drift_glass_glass", WIN_FRAME);
    for l in &mut s.rig.lights {
        if l.name.starts_with("sky") {
            l.power = 0.0;
        }
    }
    s.rig.hdri = 0.0;
    s.add(Part::extrude(
        "cover_glass",
        Outline::rrect(
            WIN_C[0],
            WIN_C[1],
            WIN_WH[0] - 2.0 * WIN_RIM,
            WIN_WH[1] - 2.0 * WIN_RIM,
            WIN_R - WIN_RIM,
            10,
        ),
        1.0,
        GLASS_H,
        GLASS_BEVEL,
        mat::glass([0.82, 0.83, 0.85])
            .set("ior", 1.585)
            .named("dg_polycarbonate"),
    ));
    s
}

/// A car seen from above inside `half` round `c` (nose up, -y): a narrower nose and hips over
/// the rear wheels.
fn car_outline(c: [f32; 2], half: [f32; 2], segs: usize) -> Outline {
    let e = 2.0 / 3.2;
    let bump = |t: f32, at: f32, w: f32| (-((t - at) / w).powi(2)).exp();
    let points = (0..segs)
        .map(|i| {
            let a = core::f32::consts::TAU * i as f32 / segs as f32;
            let (s, co) = a.sin_cos();
            let px = half[0] * co.signum() * co.abs().powf(e);
            let py = half[1] * s.signum() * s.abs().powf(e);
            let t = py / half[1].max(1.0); // -1 at the nose, 1 at the tail
            let k = 0.8 + 0.1 * (t + 1.0) * 0.5 + 0.06 * bump(t, -0.32, 0.08) + 0.12 * bump(t, 0.5, 0.22);
            [c[0] + px * k.min(1.0), c[1] + py]
        })
        .collect();
    Outline { points }
}

/// The car sprite: a [`CAR_SPRITE`] square centred on the car.
fn car() -> Scene {
    let half = CAR_SPRITE * 0.5;
    let mut s = scene("drift_glass_car", [-half, -half, CAR_SPRITE, CAR_SPRITE]);
    let (l, w) = (CAR_LW[0], CAR_LW[1]);
    // Tyres first, just proud of the body's sides.
    for (i, (sx, sy)) in [(-1.0f32, -0.3f32), (1.0, -0.3), (-1.0, 0.31), (1.0, 0.31)]
        .into_iter()
        .enumerate()
    {
        s.add(Part::extrude(
            &format!("tyre_{i}"),
            Outline::rrect(sx * (w * 0.5 - 2.0), sy * l, 7.0, 0.15 * l, 2.5, 6),
            0.0,
            5.0,
            2.0,
            mat::matte([0.02, 0.02, 0.02]).named("dg_tyre"),
        ));
    }
    s.add(Part::extrude(
        "body",
        car_outline([0.0, 0.0], [w * 0.5, l * 0.5], 128),
        0.0,
        8.0,
        4.0,
        graphite_paint(),
    ));
    // The greenhouse in black glass, and on it the roof panel in the body's paint: the glass that
    // shows round the roof is the windscreen (the longer band, at the front), the rear window
    // and the side glass.
    s.add(Part::extrude(
        "greenhouse",
        car_outline([0.0, l * 0.05], [w * 0.4, l * 0.25], 96),
        8.0,
        3.0,
        2.6,
        black_glass(),
    ));
    s.add(Part::extrude(
        "roof",
        Outline::rrect(0.0, l * 0.085, w * 0.6, l * 0.21, w * 0.14, 8),
        11.0,
        1.6,
        1.4,
        graphite_paint(),
    ));
    // Two headlamp lenses at the nose, so the car's front reads at a glance.
    for (i, sx) in [-1.0f32, 1.0].into_iter().enumerate() {
        s.add(Part::extrude(
            &format!("headlamp_{i}"),
            Outline::rrect(sx * w * 0.27, -l * 0.415, w * 0.2, l * 0.04, 1.6, 6),
            7.0,
            1.6,
            1.2,
            mat::enamel([0.62, 0.64, 0.68]).named("dg_headlamp"),
        ));
    }
    s
}

/// The key azimuth of beauty `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// Box-filters a master (straight alpha) to 1 px per 4K px, averaging in linear light weighted
/// by alpha, and saves it; returns the byte count.
fn runtime_png(master: &Path, out: &Path) -> Result<u64> {
    let src = img::load(master)?;
    let k = MASTER_SCALE.round().max(1.0) as usize;
    let (w, h) = (src.w / k, src.h / k);
    let small = Img::from_fn(w, h, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = (x * k + dx, y * k + dy);
                let a = if src.c > 3 { src.get(sx, sy, 3) } else { 1.0 };
                for (ch, v) in acc.iter_mut().enumerate().take(3) {
                    *v += img::srgb_decode(src.get(sx, sy, ch.min(src.c - 1))) * a;
                }
                acc[3] += a;
            }
        }
        let a = acc[3] / (k * k) as f32;
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [
            img::srgb_encode(acc[0] * inv),
            img::srgb_encode(acc[1] * inv),
            img::srgb_encode(acc[2] * inv),
            a,
        ]
    });
    img::save_png(&small, out, false, true)
}

/// Writes a 1024 px preview of every master (flattened over black) and copies it to the Drive
/// masters folder when that is set up; returns how many were written.
fn write_previews(masters: &[(PathBuf, String)], dir: &Path) -> Result<usize> {
    let drive = crate::lane::masters_dir(MASTERS_SUB).ok();
    let mut n = 0;
    for (path, _) in masters {
        let src = match img::load(path) {
            Ok(src) => src,
            Err(e) => {
                eprintln!("  preview of {} skipped: {e}", path.display());
                continue;
            }
        };
        let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
        let (w, h) = (
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
        );
        let small = src.resize(w, h, false);
        let flat = Img::from_fn(w, h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            let ch = |c: usize| small.get(x, y, c.min(small.c - 1)) * a;
            [ch(0), ch(1), ch(2), 1.0]
        });
        let stem = path
            .file_stem()
            .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
        let job = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| format!("{}_", s.to_string_lossy()));
        let name = format!("{job}{stem}_preview.png");
        img::save_png(&flat, &dir.join(&name), false, true)?;
        if let Some(d) = &drive {
            if let Err(e) = std::fs::copy(dir.join(&name), d.join(&name)) {
                eprintln!("  preview {name} not copied to Drive: {e}");
            }
        }
        n += 1;
    }
    Ok(n)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

/// Collapses runs of whitespace (prompts in the ledger).
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_has_fifteen_lenses_centred_on_the_column() {
        let s = led_bar();
        let lenses = s.parts.iter().filter(|p| p.name.starts_with("lens_")).count();
        assert_eq!(lenses, LEDS);
        assert!((led_x(0) + led_x(LEDS - 1)).abs() < 1e-3, "symmetric about X 1920");
        assert!((led_x(7)).abs() < 1e-3, "LED 8 sits on the column");
    }

    #[test]
    fn the_window_ring_closes_and_keeps_its_rim_width() {
        let o = rrect_ring(WIN_C, WIN_WH, WIN_R, WIN_RIM, 10);
        let (x0, x1) = o
            .points
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        assert!((x1 - x0 - WIN_WH[0]).abs() < 0.5, "outer width {}", x1 - x0);
        assert!(o.points.len() > 8);
    }

    #[test]
    fn the_car_has_a_narrower_nose_and_fits_its_sprite() {
        let half = [CAR_LW[1] * 0.5, CAR_LW[0] * 0.5];
        let o = car_outline([0.0, 0.0], half, 128);
        let width_at = |t: f32| {
            o.points
                .iter()
                .filter(|p| (p[1] / half[1] - t).abs() < 0.08)
                .map(|p| p[0].abs())
                .fold(0.0, f32::max)
        };
        assert!(width_at(-0.75) < width_at(0.5) * 0.95);
        for p in &o.points {
            assert!(p[0].abs() <= CAR_SPRITE * 0.5 && p[1].abs() <= CAR_SPRITE * 0.5);
        }
    }

    #[test]
    fn the_tarmac_is_pressed_to_its_dim_range() {
        let src = Img::from_fn(8, 8, 3, |x, y| {
            let v = (x + y) as f32 / 14.0;
            [v, v, v, 1.0]
        });
        let out = dim_tarmac(&src);
        assert_eq!(out.c, 1);
        let mut sum = 0.0;
        for y in 0..8 {
            for x in 0..8 {
                let l = img::srgb_decode(out.get(x, y, 0));
                assert!(l <= TARMAC_CAP + 1e-3);
                sum += l;
            }
        }
        assert!((sum / 64.0 - TARMAC_MEAN).abs() < 0.006, "mean {}", sum / 64.0);
    }

    #[test]
    fn every_scene_renders_every_swing_azimuth() {
        for s in [led_bar(), window_frame(), cover_glass(), car()] {
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
        }
    }
}
