//! Lightpainter's bespoke assets (`assets/clusters/lightpainter/`, ledger
//! `assets/clusters/lightpainter/ASSETS.md`), set `lightpainter`. Board R2
//! (`D:\FH6\dashes\lightpainter\boards\R2\NOTES.md`): a 2 km long exposure of the car's own
//! lamps, seen from a tripod fixed in the world.
//!
//! Order (ComfyUI first, then the computed maps):
//! - **Dark-frame grain (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of a long
//!   exposure's sensor grain, made neutral (luminance only, mid-grey mean, fixed spread). The
//!   cluster multiplies the streak's light by `1 + GRAIN_DEPTH * 2 * (g - 0.5)`, so the grain
//!   moves the light by at most ±2% and only where there is light: the black field stays OLED
//!   black (no veil).
//! - **Diffraction star (computed):** the Fraunhofer pattern of a nine-sided aperture, |FFT|²,
//!   which has 18 rays (an odd polygon doubles its edges' spikes). The pen head and the
//!   brake-onset marks draw it; its size follows the exposure in stops.
//! - **Streak cross-section (computed):** 16-bit linear lookup tables, one band per lamp (red
//!   tail, white head, the neutral reversing lamp): across the ribbon from the centre to its
//!   edge (256 columns) by exposure in stops (64 rows, −2 to +6). Each channel clips at 1 on its
//!   own, so a red lamp burns red, orange, yellow, then white as the stops rise
//!   (`RESEARCH.md` §4: green clips at +3.64, blue at +4.64).
//!
//! - **Viewfinder hardware (Blender, Cycles):** the unlit, static parts of the viewfinder as
//!   machined black titanium: the four corner brackets, the exposure rail and its third-stop
//!   tick posts, in both views (the R2 board's geometry), at the three G-swing key azimuths.
//!   Measured before it is written: a plate over the static cap (relative luminance p95
//!   [`STATIC_CAP`]) is scaled down to it, so no static part ever reaches git above 0.18.
//!
//! `cargo run --release -p asset-forge -- --masters lightpainter build --set lightpainter`
//! (hold `gpu.lock` through `gpu-lock run`). The SDXL texture is cached by its fingerprint, so a
//! rebuild with nothing changed uses no GPU; the computed maps need no GPU at all.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Anchor, Frame};
use crate::hero::geom::Outline;
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/lightpainter";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "lightpainter";

/// The SDXL master's size (seamless).
const TEXTURE_SIZE: usize = 4096;
/// The runtime grain tile's size (one repeat per 1024 4K px).
const GRAIN_SIZE: usize = 1024;
/// One standard deviation of the neutral grain, around 0.5.
const GRAIN_SPREAD: f32 = 0.16;
/// The neutralising window (texels of the 4096 master).
const GRAIN_WINDOW: usize = 96;
/// The most the grain moves the streak's light (fraction, either way): the brief's ≤ 2%.
pub const GRAIN_DEPTH: f32 = 0.02;

/// The dark-frame grain prompt: raw material only, no scene.
const DARK_FRAME: Recipe = Recipe {
    name: "lightpainter_dark_frame_grain",
    prompt: "extreme macro of a long exposure camera dark frame, fine luminance sensor grain, \
        faint thermal noise, subtle warm fog patches, even random texture, seamless, \
        photographic film grain, uniform, flat",
    negative: "stars, galaxy, nebula, lights, streaks, objects, shapes, lines, pattern, gradient, \
        colour, chroma noise, banding, hot pixels",
    seed: 541_206,
};

/// The star master's grid (power of two for the FFT) and the runtime sprite's size.
const STAR_GRID: usize = 512;
const STAR_SIZE: usize = 256;
/// The aperture: blade count, and its inscribed radius as a fraction of the FFT grid (an
/// eighth: thin rays and a small core at the sprite's size).
const STAR_BLADES: usize = 9;
const STAR_APERTURE_FRAC: f64 = 1.0 / 8.0;
/// Display response of the star (|FFT|² is far too peaked to read): intensity^γ.
const STAR_GAMMA: f64 = 0.3;
/// Broadband light: the spectrum is averaged over this many wavelengths, spread evenly over
/// ±[`STAR_BAND`] of the centre one. One wavelength gives Airy rings that read as a target;
/// white light washes them out and leaves the rays (they scale with the wavelength too, but
/// stay on the same bearings).
const STAR_WAVES: usize = 16;
const STAR_BAND: f64 = 0.3;

/// Cross-section table: columns across the ribbon (centre to edge), rows of exposure.
pub const XS_COLS: usize = 256;
pub const XS_ROWS: usize = 64;
/// Exposure range of the rows, in stops over the lamp's own clipping point.
pub const XS_STOPS: (f32, f32) = (-2.0, 6.0);
/// The lamps of the bands, in linear RGB: red tail lamp (UN R7 red), white head lamp, neutral
/// reversing lamp (`RESEARCH.md` §4 and §6).
pub const LAMPS: [(&str, [f32; 3]); 3] = [
    ("red", [1.0, 0.08, 0.04]),
    ("white", [1.0, 0.94, 0.86]),
    ("neutral", [0.92, 0.95, 1.0]),
];
/// Where each of the car's two lamps sits across the ribbon (fraction of the half width) and
/// how wide its trace is: the R2 board's lamp pair.
pub const LAMP_AT: f32 = 0.42;
pub const LAMP_SIGMA: f32 = 0.17;
/// The body's level between the lamps (fraction of a lamp's peak) and its edge.
pub const BODY_LEVEL: f32 = 0.55;
pub const BODY_EDGE: f32 = 0.80;

/// The static cap for the viewfinder hardware (relative luminance, p95 of covered pixels after
/// alpha): DESIGN_BAR §4 asks for 0.20; 0.18 leaves room for the composite.
pub const STATIC_CAP: f32 = 0.18;
/// Master render scale (image px per 4K px); the runtime files are box-filtered to 1:1.
const HW_SCALE: usize = 2;
/// Cycles samples for the hardware plates.
const HW_SAMPLES: u32 = 256;
/// Light power of the hero rig on this hardware (black titanium must read by its chamfers only).
const HW_LIGHT: f32 = 0.55;

/// One view's viewfinder geometry in board px (0,0 at the envelope's top-left), as board R2
/// draws it and as the cluster's zone table uses it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewfinder {
    /// Short name (file names).
    pub name: &'static str,
    /// The kit's anchor and envelope.
    pub anchor: Anchor,
    /// Corner bracket: inset from the envelope edge, arm length and bar thickness (px).
    pub corner: [f32; 3],
    /// Exposure rail: x of −3 stops, x of 0 stops, y of the rail's top edge (px).
    pub rail: [f32; 3],
}

/// The cockpit viewfinder (board R2: rail −3 at 70, 0 at 1046, y 46).
pub const COCKPIT_VF: Viewfinder = Viewfinder {
    name: "cockpit",
    anchor: frame::COCKPIT,
    corner: [10.0, 46.0, 5.0],
    rail: [70.0, 1046.0, 46.0],
};
/// The hood viewfinder (board R2: rail −3 at 64, 0 at 1330, y 36).
pub const HOOD_VF: Viewfinder = Viewfinder {
    name: "hood",
    anchor: frame::HOOD,
    corner: [10.0, 46.0, 5.0],
    rail: [64.0, 1330.0, 36.0],
};
/// Rail bar thickness, tick post width, minor and major tick heights (px).
pub const RAIL_T: f32 = 3.0;
pub const TICK_W: f32 = 2.5;
pub const TICK_MINOR: f32 = 8.0;
pub const TICK_MAJOR: f32 = 16.0;

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("lightpainter")?;
    let tex_dir = scratch.join("textures");
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the dark-frame grain, made neutral, then the runtime tile.
    let sdxl = texture::make_texture(&ctx.paths, &DARK_FRAME, TEXTURE_SIZE, &tex_dir)?;
    let neutral = img::neutral_luma(&img::load(&sdxl)?, GRAIN_WINDOW, GRAIN_SPREAD);
    let neutral_path = tex_dir.join("lightpainter_dark_frame_grain_neutral.png");
    img::save_png(&neutral, &neutral_path, true, false)?;
    masters.push((sdxl.clone(), "dark-frame grain (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        neutral_path.clone(),
        "the grain made neutral (16-bit luminance, mean 0.5)".into(),
    ));
    let tile = img::make_seamless(&neutral.resize(GRAIN_SIZE, GRAIN_SIZE, true), 0.02).to_channels(1);
    let bytes = img::save_png(&tile, &out_dir.join("grain_1024.png"), false, false)?;
    let (lo, hi) = range(&tile);
    rows.push(format!(
        "| `grain_1024.png` | seamless dark-frame grain, luminance (linear, mean 0.5) | {GRAIN_SIZE}x{GRAIN_SIZE} | {kb} KB | comfyui:lightpainter::DARK_FRAME (SDXL base 1.0 + refiner when installed, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\", then neutral (window {GRAIN_WINDOW}, spread {GRAIN_SPREAD}) and box-resized to {GRAIN_SIZE}; range {lo:.3}..{hi:.3}, seam score {seam:.4} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | multiplies the streak's light by 1 + {GRAIN_DEPTH} × 2 × (g − 0.5): at most ±2%, only where there is light. Master `{file}` |",
        kb = bytes / 1024,
        seed = DARK_FRAME.seed,
        prompt = squash(DARK_FRAME.prompt),
        seam = img::tile_seam_score(&tile),
        file = file_name(&sdxl),
    ));

    // 2. Computed: the 18-point diffraction star.
    let star_master = star(STAR_GRID);
    let star_master_path = scratch.join("star18_512.png");
    img::save_png(&star_master, &star_master_path, true, false)?;
    masters.push((
        star_master_path.clone(),
        "18-point diffraction star, 512 px master (16-bit)".into(),
    ));
    let star_small = img::box_down(&star_master, STAR_GRID / STAR_SIZE);
    let bytes = img::save_png(&star_small, &out_dir.join("star18_256.png"), false, false)?;
    rows.push(format!(
        "| `star18_256.png` | 18-point diffraction star, luminance = alpha (linear, peak 1) | {STAR_SIZE}x{STAR_SIZE} | {kb} KB | calc:lightpainter::star (|FFT|² of a {STAR_BLADES}-sided aperture, r = grid/8 on a {STAR_GRID}² grid, averaged over {STAR_WAVES} wavelengths ±{STAR_BAND}, shown at intensity^{STAR_GAMMA}, faded to 0 at the sprite's edge; box-filtered from the 512 px master) seed=0 | MIT (asset-forge) | the pen head (size from the exposure in stops) and the brake-onset marks. Master `star18_512.png` |",
        kb = bytes / 1024,
    ));

    // 3. Computed: the streak's cross-section, one band per lamp.
    let xs = cross_section();
    let bytes = img::save_png(&xs, &out_dir.join("streak_xsection.png"), true, false)?;
    let xs_master = scratch.join("streak_xsection.png");
    img::save_png(&xs, &xs_master, true, false)?;
    masters.push((xs_master, "streak cross-section table (16-bit linear)".into()));
    rows.push(format!(
        "| `streak_xsection.png` | streak cross-section, 16-bit linear RGB; bands red, white, neutral (rows 0-63, 64-127, 128-191) | {XS_COLS}x{rows} | {kb} KB | calc:lightpainter::cross_section (lamp pair at ±{LAMP_AT} of the half width, σ {LAMP_SIGMA}; body {BODY_LEVEL} to {BODY_EDGE}; exposure {s0} to +{s1} stops by row; each channel clipped at 1 on its own) seed=0 | MIT (asset-forge) | the colour of the lamp pair and body across the ribbon at the node's exposure (throttle, braking at +2.32 stops). |",
        rows = XS_ROWS * LAMPS.len(),
        kb = bytes / 1024,
        s0 = XS_STOPS.0,
        s1 = XS_STOPS.1,
    ));

    // 4. Blender: the viewfinder hardware, both views, three key azimuths each.
    for vf in [COCKPIT_VF, HOOD_VF] {
        let scene = viewfinder_scene(&vf);
        let r = scene.render(&ctx.paths, &scratch.join(format!("viewfinder_{}", vf.name)))?;
        for (i, master) in r.beauty.iter().enumerate() {
            let name = format!("viewfinder_{}_{i}.png", vf.name);
            let small = img::box_down(&img::load(master)?, HW_SCALE);
            let (capped, p95, k) = cap_static(&small, STATIC_CAP);
            let bytes = img::save_png(&capped, &out_dir.join(&name), false, true)?;
            let az = SWING.get(i).copied().unwrap_or(SWING[0]);
            rows.push(format!(
                "| `{name}` | {view} viewfinder hardware: 4 corner brackets, exposure rail, 10 tick posts; brushed black titanium; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (lightpainter::viewfinder_scene, Cycles {HW_SAMPLES} samples, ortho at {HW_SCALE} px per 4K px over the {view} envelope, box-filtered to 1:1; hero rig at {HW_LIGHT}) seed=0; luminance p95 {p95:.3} before the cap, colour × {k:.3} | MIT (asset-forge) | the static viewfinder under every live part, cross-faded by the lateral-G light. Master `{master}` |",
                view = vf.name,
                w = capped.w,
                h = capped.h,
                kb = bytes / 1024,
                master = file_name(master),
            ));
            masters.push((master.clone(), format!("{} viewfinder hardware, key {az}°", vf.name)));
        }
    }

    // 5. Masters and previews.
    let masters_dir = ctx
        .paths
        .masters
        .clone()
        .or_else(|| crate::lane::masters_dir(MASTERS_SUB).ok());
    if let Some(m) = &masters_dir {
        for (path, _) in &masters {
            copy_master(m, path)?;
        }
    }

    // 6. The cluster's own ledger.
    let mut md = String::from(
        "# Lightpainter assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters lightpainter build --set lightpainter` (recipe `tools/asset-forge/src/recipes/lightpainter.rs`). The cluster draws its procedural streak, a procedural star and no grain when the files are missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\lightpainter\\masters\\`, Google Drive as the fallback)\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The envelope rectangle `(x, y, w, h)` in local px round the anchor.
fn envelope(vf: &Viewfinder) -> [f32; 4] {
    vf.anchor.envelope
}

/// Board px to local px.
fn local(vf: &Viewfinder, x: f32, y: f32) -> [f32; 2] {
    let [ex, ey, _, _] = envelope(vf);
    [ex + x, ey + y]
}

/// An outline from points, turned to the orientation `Outline::rrect` uses (positive area in
/// raw x right, y down coordinates).
fn outline(mut points: Vec<[f32; 2]>) -> Outline {
    let area: f32 = (0..points.len())
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    if area < 0.0 {
        points.reverse();
    }
    Outline { points }
}

/// The four L-shaped corner brackets (local px outlines).
pub fn corner_outlines(vf: &Viewfinder) -> Vec<Outline> {
    let [_, _, w, h] = envelope(vf);
    let [ins, arm, t] = vf.corner;
    [
        (ins, ins, 1.0, 1.0),
        (w - ins, ins, -1.0, 1.0),
        (ins, h - ins, 1.0, -1.0),
        (w - ins, h - ins, -1.0, -1.0),
    ]
    .iter()
    .map(|&(cx, cy, sx, sy)| {
        let p = |dx: f32, dy: f32| local(vf, cx + sx * dx, cy + sy * dy);
        outline(vec![
            p(0.0, 0.0),
            p(arm, 0.0),
            p(arm, t),
            p(t, t),
            p(t, arm),
            p(0.0, arm),
        ])
    })
    .collect()
}

/// The x of `stops` on the rail (board px).
pub fn rail_x(vf: &Viewfinder, stops: f32) -> f32 {
    let [x0, x1, _] = vf.rail;
    x0 + (stops + 3.0) * (x1 - x0) / 3.0
}

/// The rail bar and its ten tick posts (−3 to 0 in thirds), local px outlines.
pub fn rail_outlines(vf: &Viewfinder) -> Vec<Outline> {
    let [x0, x1, y] = vf.rail;
    let rect = |ax: f32, ay: f32, bx: f32, by: f32| {
        outline(vec![
            local(vf, ax, ay),
            local(vf, bx, ay),
            local(vf, bx, by),
            local(vf, ax, by),
        ])
    };
    let mut v = vec![rect(x0 - 1.0, y, x1 + 1.0, y + RAIL_T)];
    for k in 0..10 {
        let x = rail_x(vf, -3.0 + k as f32 / 3.0);
        let h = if k % 3 == 0 { TICK_MAJOR } else { TICK_MINOR };
        v.push(rect(x - TICK_W * 0.5, y - h, x + TICK_W * 0.5, y));
    }
    v
}

/// The viewfinder hardware scene of one view.
pub fn viewfinder_scene(vf: &Viewfinder) -> Scene {
    let [ex, ey, ew, eh] = envelope(vf);
    let fr = Frame::rect(ex, ey, ew, eh).scaled(HW_SCALE as f32);
    let mut sc = Scene::new(&format!("lightpainter_viewfinder_{}", vf.name), fr);
    let [cx, cy] = fr.centre();
    sc.rig = Rig::hero(ew.max(eh), SWING[0]).at(cx, cy, 0.0).power(HW_LIGHT);
    sc.samples = HW_SAMPLES;
    sc.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    let titanium = mat::brushed([0.050, 0.050, 0.056]).named("lightpainter_black_titanium");
    for (i, o) in corner_outlines(vf).into_iter().enumerate() {
        sc.add(Part::extrude(
            &format!("corner_{i}"),
            o,
            0.0,
            4.0,
            1.4,
            titanium.clone(),
        ));
    }
    for (i, o) in rail_outlines(vf).into_iter().enumerate() {
        let name = if i == 0 {
            "rail".to_string()
        } else {
            format!("tick_{}", i - 1)
        };
        sc.add(Part::extrude(&name, o, 0.0, 2.5, 0.9, titanium.clone()));
    }
    sc
}

/// Relative luminance p95 of the covered pixels of a straight-alpha sRGB plate, after alpha.
pub fn static_p95(im: &Img) -> f32 {
    let mut v: Vec<f32> = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let a = if im.c >= 4 { im.get(x, y, 3) } else { 1.0 };
            if a > 0.02 {
                v.push(img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2)) * a);
            }
        }
    }
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    v[((v.len() - 1) as f32 * 0.95).round() as usize]
}

/// The plate with its colour scaled so the static p95 is at most `cap` (alpha kept). Returns the
/// plate, the p95 before, and the colour factor (1 when it was already under the cap).
pub fn cap_static(im: &Img, cap: f32) -> (Img, f32, f32) {
    let p95 = static_p95(im);
    if p95 <= cap || p95 <= 0.0 {
        return (im.clone(), p95, 1.0);
    }
    // Luminance is linear: scale linear colour by cap / p95 (a little under, for rounding).
    let k = cap / p95 * 0.98;
    let out = Img::from_fn(im.w, im.h, im.c, |x, y| {
        let mut px = [0.0, 0.0, 0.0, 1.0];
        for (ch, item) in px.iter_mut().enumerate().take(im.c.min(4)) {
            let v = im.get(x, y, ch);
            *item = if ch < 3 {
                img::srgb_encode(img::srgb_decode(v) * k)
            } else {
                v
            };
        }
        px
    });
    (out, p95, k)
}

/// The smallest and largest value of a one-channel image.
fn range(im: &Img) -> (f32, f32) {
    im.data
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)))
}

/// In-place radix-2 FFT of `re`/`im` (length a power of two).
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = nr;
            }
        }
        len <<= 1;
    }
}

/// Whether (x, y) lies inside a regular polygon of `n` sides with inscribed radius `r` (one
/// edge at the bottom).
fn in_polygon(x: f64, y: f64, n: usize, r: f64) -> bool {
    (0..n).all(|k| {
        let a = PI / 2.0 + 2.0 * PI * k as f64 / n as f64;
        x * a.cos() + y * a.sin() <= r
    })
}

/// The diffraction star of a nine-sided aperture on an `n`² grid: |FFT|², centred, averaged
/// over [`STAR_WAVES`] wavelengths, shown at intensity^[`STAR_GAMMA`], normalised to a peak
/// of 1 and faded to 0 before the edge. Luminance and alpha carry the same value (linear).
pub fn star(n: usize) -> Img {
    let mut re = vec![0.0_f64; n * n];
    let mut im = vec![0.0_f64; n * n];
    let c = n as f64 / 2.0;
    let aperture = n as f64 * STAR_APERTURE_FRAC;
    // 4x4 supersampled aperture, so its edges are not stair-stepped (which would add spikes).
    for y in 0..n {
        for x in 0..n {
            let mut cov = 0.0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let px = x as f64 + (sx as f64 + 0.5) / 4.0 - c;
                    let py = y as f64 + (sy as f64 + 0.5) / 4.0 - c;
                    if in_polygon(px, py, STAR_BLADES, aperture) {
                        cov += 1.0 / 16.0;
                    }
                }
            }
            re[y * n + x] = cov;
        }
    }
    let mut row_re = vec![0.0; n];
    let mut row_im = vec![0.0; n];
    for y in 0..n {
        row_re.copy_from_slice(&re[y * n..(y + 1) * n]);
        row_im.copy_from_slice(&im[y * n..(y + 1) * n]);
        fft(&mut row_re, &mut row_im);
        re[y * n..(y + 1) * n].copy_from_slice(&row_re);
        im[y * n..(y + 1) * n].copy_from_slice(&row_im);
    }
    for x in 0..n {
        for y in 0..n {
            row_re[y] = re[y * n + x];
            row_im[y] = im[y * n + x];
        }
        fft(&mut row_re, &mut row_im);
        for y in 0..n {
            re[y * n + x] = row_re[y];
            im[y * n + x] = row_im[y];
        }
    }
    // fftshift: the zero frequency to the centre.
    let half = n / 2;
    let mut power = vec![0.0_f64; n * n];
    for y in 0..n {
        for x in 0..n {
            let (sx, sy) = ((x + half) % n, (y + half) % n);
            let (a, b) = (re[sy * n + sx], im[sy * n + sx]);
            power[y * n + x] = a * a + b * b;
        }
    }
    // Bilinear read of the centred spectrum, 0 outside it.
    let at = |fx: f64, fy: f64| -> f64 {
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let px = |x: f64, y: f64| -> f64 {
            if x < 0.0 || y < 0.0 || x >= n as f64 || y >= n as f64 {
                0.0
            } else {
                power[y as usize * n + x as usize]
            }
        };
        px(x0, y0) * (1.0 - tx) * (1.0 - ty)
            + px(x0 + 1.0, y0) * tx * (1.0 - ty)
            + px(x0, y0 + 1.0) * (1.0 - tx) * ty
            + px(x0 + 1.0, y0 + 1.0) * tx * ty
    };
    let mut white = vec![0.0_f64; n * n];
    for w in 0..STAR_WAVES {
        let s = 1.0 - STAR_BAND + 2.0 * STAR_BAND * w as f64 / (STAR_WAVES - 1) as f64;
        for y in 0..n {
            for x in 0..n {
                let fx = c + (x as f64 - c) * s;
                let fy = c + (y as f64 - c) * s;
                white[y * n + x] += at(fx, fy) / STAR_WAVES as f64;
            }
        }
    }
    let peak = white.iter().cloned().fold(0.0_f64, f64::max).max(1e-12);
    Img::from_fn(n, n, 1, |x, y| {
        let v = (white[y * n + x] / peak).powf(STAR_GAMMA);
        let r = ((x as f64 - c + 0.5).hypot(y as f64 - c + 0.5)) / c;
        let fade = (1.0 - img::smoothstep(0.62, 0.96, r as f32)) as f64;
        let v = (v * fade).clamp(0.0, 1.0) as f32;
        [v, v, v, v]
    })
}

/// The exposure (fraction of a lamp's clipping level, before the stops) across the ribbon at
/// `u` (0 at the centre, 1 at the edge): the lamp pair over a lit body.
pub fn profile(u: f32) -> f32 {
    let lamp = (-((u.abs() - LAMP_AT) / LAMP_SIGMA).powi(2)).exp();
    let body = BODY_LEVEL * (-(u / BODY_EDGE).powi(4)).exp();
    lamp.max(body)
}

/// The pixel of `lamp` at `stops` over its clipping point and offset `u`: each channel clipped
/// on its own.
pub fn exposed(lamp: [f32; 3], stops: f32, u: f32) -> [f32; 3] {
    let e = 2f32.powf(stops) * profile(u);
    [(e * lamp[0]).min(1.0), (e * lamp[1]).min(1.0), (e * lamp[2]).min(1.0)]
}

/// The stops of row `row` of a band.
pub fn row_stops(row: usize) -> f32 {
    XS_STOPS.0 + (XS_STOPS.1 - XS_STOPS.0) * row as f32 / (XS_ROWS - 1) as f32
}

/// The cross-section table: one band of [`XS_ROWS`] rows per lamp of [`LAMPS`].
pub fn cross_section() -> Img {
    Img::from_fn(XS_COLS, XS_ROWS * LAMPS.len(), 3, |x, y| {
        let (band, row) = (y / XS_ROWS, y % XS_ROWS);
        let u = x as f32 / (XS_COLS - 1) as f32;
        let p = exposed(LAMPS[band].1, row_stops(row), u);
        [p[0], p[1], p[2], 1.0]
    })
}

/// Copies `path` into `<masters>/`.
fn copy_master(masters: &Path, path: &Path) -> Result<()> {
    std::fs::create_dir_all(masters).map_err(|e| io_err(masters, e))?;
    let to = masters.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nine_sided_aperture_gives_eighteen_rays() {
        // The angular profile over a band outside the core: its 18th harmonic (18 rays round
        // the circle) towers over every other one up to 35.
        let s = star(256);
        let c = 128.0_f32;
        let n = 720;
        let mut profile = vec![0.0_f64; n];
        for (i, p) in profile.iter_mut().enumerate() {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            for r in (24..90).step_by(2) {
                let r = r as f32;
                *p += s.sample(c + r * a.cos(), c + r * a.sin(), 0, false) as f64;
            }
        }
        let harmonic = |k: usize| {
            let (mut re, mut im) = (0.0_f64, 0.0_f64);
            for (i, p) in profile.iter().enumerate() {
                let t = std::f64::consts::TAU * (k * i) as f64 / n as f64;
                re += p * t.cos();
                im -= p * t.sin();
            }
            re.hypot(im)
        };
        let rays = harmonic(18);
        let other = (1..36).filter(|&k| k != 18).map(harmonic).fold(0.0_f64, f64::max);
        assert!(rays > 5.0 * other, "18th harmonic {rays} against {other}");
    }

    #[test]
    fn the_star_peaks_at_the_centre_and_fades_to_nothing_at_the_edge() {
        let s = star(256);
        assert!(s.get(128, 128, 0) > 0.95);
        assert!(s.get(0, 0, 0) < 1e-3 && s.get(255, 128, 0) < 1e-3);
    }

    #[test]
    fn a_red_lamp_burns_red_orange_yellow_then_white() {
        let lamp = LAMPS[0].1;
        let at = |stops: f32| exposed(lamp, stops, LAMP_AT);
        // RESEARCH.md §4: green clips at +3.64 stops, blue at +4.64.
        assert!(at(0.0)[0] >= 0.999 && at(0.0)[1] < 0.1);
        assert!((at(1.0)[1] - 0.16).abs() < 0.01);
        assert!((at(2.0)[1] - 0.32).abs() < 0.01);
        assert!((at(3.0)[1] - 0.64).abs() < 0.01);
        assert!(at(3.6)[1] < 1.0 && at(3.7)[1] >= 0.999);
        assert!(at(4.6)[2] < 1.0 && at(4.7)[2] >= 0.999);
    }

    #[test]
    fn the_lamp_pair_is_brighter_than_the_body_and_the_edge_is_dark() {
        assert!(profile(LAMP_AT) > 0.99);
        assert!(profile(0.0) > 0.5 && profile(0.0) < profile(LAMP_AT));
        assert!(profile(1.0) < 0.25);
    }

    #[test]
    fn the_table_has_one_band_per_lamp_and_rows_span_the_stops() {
        let t = cross_section();
        assert_eq!((t.w, t.h), (XS_COLS, XS_ROWS * LAMPS.len()));
        assert!((row_stops(0) - XS_STOPS.0).abs() < 1e-6);
        assert!((row_stops(XS_ROWS - 1) - XS_STOPS.1).abs() < 1e-6);
    }

    #[test]
    fn the_grain_moves_the_light_by_at_most_two_percent() {
        const { assert!(GRAIN_DEPTH <= 0.02) };
        // Neutral values lie in 0.5 ± 2.5 spreads; the runtime factor is 1 + depth × 2 × (g − 0.5).
        let worst = GRAIN_DEPTH * 2.0 * (2.5 * GRAIN_SPREAD).min(0.5);
        assert!(worst <= 0.02);
    }

    #[test]
    fn the_corner_brackets_sit_inside_the_envelope_in_each_corner() {
        for vf in [COCKPIT_VF, HOOD_VF] {
            let [ex, ey, ew, eh] = vf.anchor.envelope;
            let cs = corner_outlines(&vf);
            assert_eq!(cs.len(), 4);
            for o in &cs {
                assert!(o.area() > 0.0);
                for p in &o.points {
                    assert!(p[0] >= ex && p[0] <= ex + ew && p[1] >= ey && p[1] <= ey + eh);
                }
            }
        }
    }

    #[test]
    fn the_rail_has_ten_ticks_with_majors_on_whole_stops() {
        let r = rail_outlines(&COCKPIT_VF);
        assert_eq!(r.len(), 11);
        assert!((rail_x(&COCKPIT_VF, -3.0) - 70.0).abs() < 1e-3);
        assert!((rail_x(&COCKPIT_VF, 0.0) - 1046.0).abs() < 1e-3);
        let height = |o: &Outline| {
            let (lo, hi) = o
                .points
                .iter()
                .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
            hi - lo
        };
        for (k, o) in r[1..].iter().enumerate() {
            let want = if k % 3 == 0 { TICK_MAJOR } else { TICK_MINOR };
            assert!((height(o) - want).abs() < 1e-3, "tick {k}");
        }
    }

    #[test]
    fn a_plate_over_the_static_cap_is_scaled_under_it() {
        let bright = Img::from_fn(8, 8, 4, |_, _| [0.8, 0.8, 0.8, 1.0]);
        let (c, before, k) = cap_static(&bright, STATIC_CAP);
        assert!(before > STATIC_CAP && k < 1.0);
        assert!(static_p95(&c) <= STATIC_CAP + 1e-3);
        let dim = Img::from_fn(8, 8, 4, |_, _| [0.2, 0.2, 0.2, 1.0]);
        assert_eq!(cap_static(&dim, STATIC_CAP).2, 1.0);
    }

    #[test]
    fn the_scene_renders_beauty_at_the_three_swing_keys() {
        let sc = viewfinder_scene(&COCKPIT_VF);
        assert_eq!(sc.rigs().len(), SWING.len());
        assert_eq!(sc.parts.len(), 4 + 11);
        assert_eq!(sc.frame.resolution(), (2880, 1120));
    }

    #[test]
    fn the_prompt_names_only_the_material() {
        // Whole words: "texture" is fine, "text" is not.
        let words: Vec<&str> = DARK_FRAME.prompt.split(|ch: char| !ch.is_ascii_alphabetic()).collect();
        for word in ["car", "road", "dash", "gauge", "text", "letters"] {
            assert!(!words.contains(&word), "{word}");
        }
    }
}
