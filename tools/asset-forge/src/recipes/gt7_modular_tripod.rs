//! Gt7ModularTripod's bespoke assets (`assets/clusters/gt7_modular_tripod/`, ledger
//! `assets/clusters/gt7_modular_tripod/ASSETS.md`): the physical hardware of Gran Turismo 7's
//! Normal View meter (two fill-band dials either side of a pod with the 100-lens tick strip,
//! and the MFD under it), built from the reviewed board (r3 + r4, Lead · Design R0 PASS on
//! 2026-12-16; `D:\FH6\dashes\gt7_modular_tripod\boards\`, generator `src\gt7mt_board_r4.mjs.txt`)
//! in `Gt7HoodPro`'s materials and band rig, so the three GT7 dashes read as one family.
//!
//! Order (texture first, Blender last):
//! - **Anti-glare micro-matrix (computed, CPU procedural):** a seamless 4096 px tile of
//!   rounded-square cells, 4 local px apart, each a little different (seeded hash), over a faint
//!   etch mottle. It is the relief of every smoked-glass face (the pod, the dial faces, the MFD
//!   window), the board's `#matrix` pattern made physical. The pre-built ComfyUI
//!   `antiglare_micro_matrix` (Gt7CockpitPro's kit, seed 220001) failed the reuse vet at 1:1:
//!   irregular blob cells with gaps and a 2 x 2 quadrant seam cross from the half-offset repaint
//!   (`KPR8`, `KPR9`). A display's micro-matrix is a manufactured, regular pattern, so it is
//!   computed, as the scrim's forged carbon was.
//! - **The hardware plates (Blender, Cycles), one per view:** every static part registered to
//!   its envelope (local px round the anchor): the pod as smoked anti-glare glass with its
//!   black-glass carrier rail and 100 smoked LED lens caps on the arc; the two dial faces in the
//!   same glass with a brushed-steel lip and a satin black track over the 276° sweep; the
//!   odometer, logo, `P` and drivetrain windows; the MFD window on a black-chrome base, its two
//!   page buttons and the two pedal slots; and six domed telltale lamps in black-chrome rings.
//!   The live parts (lit lenses and tip strobe, fill bands, red zone, limiter mark, numerals and
//!   ticks, whose scale follows the car, kerb rings, sub-gauges, digits, page content, pedal
//!   fills, telltale light) are the cluster's vectors over it. Rendered orthographic at 2 px per
//!   4K px at the virtual light's rest azimuth and its swing, box-filtered to 1:1, and every
//!   highlight eased under the static cap (0.20 linear).
//! - **The gear+1 box (Blender), two sprites:** the empty black-glass window GT7 keeps beside the
//!   gear at rest, and the red enamel tile shown from the shift point; the cluster places them
//!   after the gear (they move for gear 10).
//!
//! `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set
//! gt7_modular_tripod` (hold the local lane's GPU lock). Each scene is cached by its fingerprint.
use super::gt7_hood_pro::{
    arc_band, band_rig, black_chrome, black_glass, file_name, key_azimuth, runtime_png, slab, smoked_lens,
    MASTER_SCALE, SAMPLES,
};
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/gt7_modular_tripod";

/// The pod (board `pod()`): centre x, top of the arc, width, the arc's sag, the straight side
/// below the arc's ends, the total height and the bottom width (local px).
#[derive(Debug, Clone, Copy)]
struct Pod {
    cx: f32,
    top: f32,
    w: f32,
    sag: f32,
    side: f32,
    h: f32,
    wb: f32,
    /// The lens height (the board's `tH`).
    lens_h: f32,
}

/// The MFD (board `mfd()`): the page buttons' row and half spacing, the window
/// (x0, x1, y0, y1), the pedal bars' top, height and their gap from the window.
#[derive(Debug, Clone, Copy)]
struct Mfd {
    title_y: f32,
    bx: f32,
    win: [f32; 4],
    bar_y: f32,
    bar_h: f32,
    bar_gap: f32,
}

/// One view's layout, the board's `frame()` less the anchor.
#[derive(Debug, Clone, Copy)]
struct View {
    /// Scene and file stem.
    name: &'static str,
    /// The plate's frame: the view's envelope (`fh6_kit::tokens::LayoutTokens`).
    frame: [f32; 4],
    pod: Pod,
    /// The dials' radius and centres (speed left, tach right).
    dial_r: f32,
    dials: [[f32; 2]; 2],
    mfd: Mfd,
    /// The telltale rows: y, lamp radius, spacing.
    tt: [f32; 3],
}

/// Cockpit `[3]`: anchor (1920, 1835), envelope 1440 x 560.
const COCKPIT: View = View {
    name: "plate_cockpit",
    frame: [-720.0, -320.0, 1440.0, 560.0],
    pod: Pod {
        cx: 0.0,
        top: -289.0,
        w: 623.0,
        sag: 17.0,
        side: 44.0,
        h: 133.0,
        wb: 524.0,
        lens_h: 19.0,
    },
    dial_r: 188.0,
    dials: [[-490.0, -24.0], [490.0, -24.0]],
    mfd: Mfd {
        title_y: -105.0,
        bx: 215.0,
        win: [-184.0, 184.0, -87.0, 197.0],
        bar_y: -63.0,
        bar_h: 180.0,
        bar_gap: 44.0,
    },
    tt: [209.0, 19.0, 54.0],
};

/// Hood `[4]`: anchor (1920, 1760), envelope 1760 x 400.
const HOOD: View = View {
    name: "plate_hood",
    frame: [-880.0, -220.0, 1760.0, 400.0],
    pod: Pod {
        cx: 0.0,
        top: -212.0,
        w: 640.0,
        sag: 16.0,
        side: 40.0,
        h: 140.0,
        wb: 540.0,
        lens_h: 18.0,
    },
    dial_r: 176.0,
    dials: [[-568.0, -10.0], [568.0, -10.0]],
    mfd: Mfd {
        title_y: -41.0,
        bx: 205.0,
        win: [-196.0, 196.0, -30.0, 142.0],
        bar_y: -18.0,
        bar_h: 140.0,
        bar_gap: 36.0,
    },
    tt: [148.0, 16.0, 45.0],
};

/// The tick strip: lens count, inset from the pod's ends, lens width and corner radius, its
/// drop below the arc (the board's `tTop`), and the rail's margin round the lenses.
const LENSES: usize = 100;
const LENS_INSET: f32 = 16.0;
const LENS_W: f32 = 4.2;
const LENS_R: f32 = 1.4;
const LENS_DROP: f32 = 5.0;
const RAIL_PAD: f32 = 3.0;
/// The dials' sweep: GT7's 276° from 222° clockwise of 12 o'clock (the board's `ang`).
const SWEEP: [f32; 2] = [222.0, 498.0];
/// The board's dial scale unit (`k = R / 188`).
const DIAL_UNIT: f32 = 188.0;
/// The suggested-gear box (board `readout()`): width, height and corner radius; the sprite's
/// frame is centred on the box.
const BOX: [f32; 3] = [66.0, 56.0, 6.0];
const BOX_FRAME: [f32; 4] = [-40.0, -35.0, 80.0, 70.0];
/// The tile's enamel: the board's `WARN` (#E8090E) in linear light, so the rendered tile and the
/// vector fallback share a hue.
const WARN_RED: [f32; 3] = [0.807, 0.0027, 0.0044];

/// Heights (px above the plate's floor) and rounded edges.
const GLASS_H: f32 = 4.0;
const GLASS_BEVEL: f32 = 1.6;
const RAIL_H: f32 = 3.0;
const RAIL_BEVEL: f32 = 1.2;
const LENS_HT: f32 = 1.6;
const LENS_BEVEL: f32 = 0.8;
const FACE_H: f32 = 2.0;
const FACE_BEVEL: f32 = 0.8;

/// The dial lip's steel: Gt7CockpitPro's arch rim, measured under the static cap in all three
/// keys (its asset check 2, A10): half of plain steel's reflectance, a fine brush.
const LIP_STEEL: [f32; 3] = [0.336, 0.317, 0.292];
const LIP_ROUGH: f32 = 0.20;
const LIP_ANISO: f32 = 0.85;
/// The lip's width and height, and the satin track's inner and outer radius from the rim.
const LIP: [f32; 2] = [2.5, 3.0];
const TRACK: [f32; 2] = [8.5, 3.0];

/// The micro-matrix: tile size (texels), cells per tile side, the tile's size in local px (so a
/// cell is 4 local px, the board's pattern), the cell's lit share of its pitch, and the seed.
const MATRIX_SIZE: usize = 4096;
const MATRIX_CELLS: usize = 256;
const MATRIX_TILE_PX: f32 = 1024.0;
const MATRIX_FILL: f32 = 0.75;
const MATRIX_SEED: u32 = 400_401;
/// The smoked glass's albedo range under the relief: near black, RackFocus's obsidian range
/// (Asset check A4 passed at a face median of 0.0044). Plate v1 at 0.0025..0.006 under a rough
/// coat read as a grey card (median 0.019).
const GLASS_ALBEDO: [f32; 2] = [0.0008, 0.004];
/// The relief's bump: faint, so the matrix reads as a fine texture in the coat, never as grain
/// (plate v1 at 0.2 read as a woven mesh at 1:1).
const MATRIX_BUMP: f32 = 0.06;

/// The share of the band rig's uniform world and overhead sky the plates keep: every flat face
/// mirrors them, which put one even grey on RackFocus's slab (Asset check A4); the window and
/// strip lights that carry each part's shape as a moving band are unchanged.
const HDRI_KEEP: f32 = 0.15;
const SKY_KEEP: f32 = 0.25;
/// Linear luminance where the highlight shoulder starts, and its ceiling: no baked pixel of a
/// static plate reaches it, so every glint stays under the static cap (0.20).
const KNEE: f32 = 0.06;
const CEILING: f32 = 0.20;

// Every part fits its view's frame (checked when the crate compiles).
const _: () = {
    let views = [COCKPIT, HOOD];
    let mut i = 0;
    while i < views.len() {
        let v = views[i];
        let [fx, fy, fw, fh] = v.frame;
        assert!(v.pod.top - 2.0 > fy);
        assert!(v.pod.cx - v.pod.w * 0.5 > fx);
        assert!(v.dials[0][0] - v.dial_r - LIP[0] > fx && v.dials[1][0] + v.dial_r + LIP[0] < fx + fw);
        assert!(v.dials[0][1] + v.dial_r + LIP[0] < fy + fh);
        assert!(v.tt[0] + v.tt[1] + 2.0 < fy + fh);
        assert!(v.mfd.win[3] < fy + fh);
        // The MFD sits between the dials and under the pod.
        assert!(v.mfd.win[0] - v.mfd.bar_gap - 20.0 > v.dials[0][0] + v.dial_r * 0.5);
        assert!(v.mfd.title_y - 22.0 > v.pod.top + v.pod.h);
        i += 1;
    }
    assert!(MATRIX_SIZE.is_multiple_of(MATRIX_CELLS));
    assert!(HDRI_KEEP > 0.0 && HDRI_KEEP < 1.0 && SKY_KEEP > 0.0 && SKY_KEEP < 1.0);
    assert!(KNEE < CEILING);
};

/// Builds the micro-matrix, the two plates and the box sprites; writes the runtime files and
/// the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gt7_modular_tripod")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. The anti-glare micro-matrix (computed). The seed and cell count are in the name: the
    // render cache keys on the scene, not on file contents.
    let tex_dir = scratch.join("textures");
    std::fs::create_dir_all(&tex_dir).map_err(|e| io_err(&tex_dir, e))?;
    let matrix = tex_dir.join(format!(
        "gt7mt_antiglare_micro_matrix_s{MATRIX_SEED}_c{MATRIX_CELLS}.png"
    ));
    let tile = img::Img::from_fn(MATRIX_SIZE, MATRIX_SIZE, 3, |x, y| {
        let v = matrix_value(x, y);
        [v, v, v, 1.0]
    });
    img::save_png(&tile, &matrix, true, false)?;
    masters.push((
        matrix.clone(),
        format!("anti-glare micro-matrix (computed, seed {MATRIX_SEED}, {MATRIX_CELLS} cells per side, seamless {MATRIX_SIZE} px, 16-bit linear): the smoked glass faces' relief"),
    ));
    rows.push(format!(
        "| (no runtime file: rendered into `plate_*.png`) | seamless anti-glare micro-matrix | {s}x{s} | master | computed (gt7_modular_tripod::matrix_value: rounded-square cells at {fill} of the pitch, per-cell seeded variation, seed={MATRIX_SEED}, a periodic etch mottle; seamless by construction; replaces the pre-built ComfyUI `antiglare_micro_matrix`, which failed KPR8/KPR9) | MIT (project) | the relief of the pod, dial faces and MFD window: one repeat per {MATRIX_TILE_PX} px, so a cell is {cell} px; albedo {a0}..{a1} and a bump of {MATRIX_BUMP} under an anti-glare coat. Master `{file}` |",
        s = MATRIX_SIZE,
        fill = MATRIX_FILL,
        cell = MATRIX_TILE_PX / MATRIX_CELLS as f32,
        a0 = GLASS_ALBEDO[0],
        a1 = GLASS_ALBEDO[1],
        file = file_name(&matrix),
    ));

    // 2. Blender: the two plates (static, highlights capped) and the two box sprites.
    let relief = matrix.to_string_lossy().to_string();
    let jobs: [(Scene, &str, &str, bool); 4] = [
        (
            plate(&COCKPIT, &relief),
            COCKPIT.name,
            "the cockpit meter's static hardware: the pod in smoked anti-glare glass with a black-glass rail and 100 smoked LED lens caps on its arc, two smoked-glass dial faces with a brushed-steel lip and a satin track over the 276° sweep, the odometer, logo, P and drivetrain windows, the MFD window on a black-chrome base with two page buttons, two pedal slots and six domed telltale lamps; covers the 1440 x 560 envelope",
            true,
        ),
        (
            plate(&HOOD, &relief),
            HOOD.name,
            "the hood meter's static hardware, the same parts on the hood layout; covers the 1760 x 400 envelope",
            true,
        ),
        (
            gear_box(false),
            "box",
            "the empty gear+1 window: black glass on a black-chrome base, 66 x 56 px; centred in an 80 x 70 frame",
            true,
        ),
        (
            gear_box(true),
            "suggest",
            "the gear+1 tile from the shift point: red enamel (#E8090E) on a black-chrome base, 66 x 56 px; centred in an 80 x 70 frame (a live alert, not capped)",
            false,
        ),
    ];
    for (scene, stem, what, cap) in &jobs {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let path = out_dir.join(&name);
            let mut bytes = runtime_png(beauty, &path)?;
            if *cap {
                bytes = cap_highlights(&path)?;
            }
            let az = key_azimuth(scene, i);
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (gt7_modular_tripod::{fun}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1{capped}; Gt7HoodPro's band rig with the world at {HDRI_KEEP} and the sky at {SKY_KEEP}) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
                fun = if stem.starts_with("plate") { "plate" } else { "gear_box" },
                capped = if *cap { format!(", highlights eased under {CEILING} linear luminance") } else { String::new() },
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {az}°")));
        }
    }

    let mut md = String::from(
        "# Gt7ModularTripod assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set gt7_modular_tripod` (recipe `tools/asset-forge/src/recipes/gt7_modular_tripod.rs`, materials and rig shared with `recipes/gt7_hood_pro.rs`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\gt7_modular_tripod\\masters\\`, Drive as fallback)\n\nCopied by `--masters gt7_modular_tripod`, one sub-folder per job (`hero_gt7_modular_tripod_<stem>`).\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 1);
    Ok(())
}

/// A small integer hash (seeded), as a share 0..1.
fn hash01(a: u32, b: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(MATRIX_SEED.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// The micro-matrix at texel (`x`, `y`), wrapped to the tile (so the tile is seamless): 0 in the
/// gaps, a rounded-square cell domed to about 0.85..1.0, each cell a little different, over a
/// faint periodic etch mottle.
fn matrix_value(x: usize, y: usize) -> f32 {
    let (x, y) = (x % MATRIX_SIZE, y % MATRIX_SIZE);
    let pitch = (MATRIX_SIZE / MATRIX_CELLS) as f32;
    let (cx, cy) = (x / (MATRIX_SIZE / MATRIX_CELLS), y / (MATRIX_SIZE / MATRIX_CELLS));
    // Position inside the cell, -1..1 across the pitch.
    let u = ((x as f32 + 0.5) / pitch - cx as f32) * 2.0 - 1.0;
    let v = ((y as f32 + 0.5) / pitch - cy as f32) * 2.0 - 1.0;
    // A rounded square (superellipse n = 6) of half-size MATRIX_FILL, with a soft edge.
    let d = (u.abs().powi(6) + v.abs().powi(6)).powf(1.0 / 6.0) / MATRIX_FILL;
    let edge = 1.5 / pitch * 2.0 / MATRIX_FILL;
    let inside = ((1.0 - d) / edge + 0.5).clamp(0.0, 1.0);
    let dome = 1.0 - 0.15 * d.min(1.0).powi(2);
    let cell = 0.88 + 0.12 * hash01(cx as u32, cy as u32);
    // The etch: two whole cycles across the tile in x, three in y, so it wraps.
    let t = core::f32::consts::TAU / MATRIX_SIZE as f32;
    let etch = 0.04 * ((2.0 * t * x as f32).sin() * (3.0 * t * y as f32).cos());
    (inside * dome * cell + etch + 0.04).clamp(0.0, 1.0)
}

/// The smoked anti-glare glass of the pod, dial faces and MFD window: near-black glass with an
/// AR-coated surface (specular 0.25, F0 about 0.02) under a satin coat, its albedo and a fine bump
/// from the micro-matrix. Plate v1's rough coat (0.35) and base (0.3) spread the studio's lights
/// over every flat face as one grey veil; a satin coat keeps them as feathered bands (RackFocus's
/// stage 4 numbers) and the faces mirror the black world.
fn smoked_glass(relief: &str) -> Mat {
    Mat::new("dielectric", "gt7mt_smoked_antiglare_glass")
        .color([0.004, 0.004, 0.0045])
        .rough(0.14)
        .set("spec", 0.25)
        .set("coat", 1.0)
        .set("coat_rough", 0.12)
        .set("relief", relief)
        .set("relief_tile_px", MATRIX_TILE_PX)
        .set("relief_from", serde_json::json!([0.0, 1.0]))
        .set("relief_dark", GLASS_ALBEDO[0])
        .set("relief_light", GLASS_ALBEDO[1])
        .set("relief_bump", MATRIX_BUMP)
        .set("relief_dist_px", 0.5)
}

/// The dials' lip: Gt7CockpitPro's brushed steel rim (see [`LIP_STEEL`]).
fn lip_steel() -> Mat {
    mat::brushed(LIP_STEEL)
        .rough(LIP_ROUGH)
        .set("aniso", LIP_ANISO)
        .named("gt7mt_brushed_steel_lip")
}

/// The dials' satin track: black chrome with a soft brush.
fn satin_track() -> Mat {
    mat::brushed(mat::metal::BLACK_CHROME)
        .rough(0.35)
        .named("gt7mt_satin_track")
}

/// The band rig with its world and sky cut (see [`HDRI_KEEP`]).
fn rig(rest: &Rig) -> Rig {
    let mut r = band_rig(rest);
    r.hdri *= HDRI_KEEP;
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_KEEP;
        }
    }
    r
}

/// A circle of radius `r` round `c`.
fn circle(c: [f32; 2], r: f32, n: usize) -> Outline {
    let points = (0..n)
        .map(|i| {
            let a = core::f32::consts::TAU * i as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect();
    Outline { points }
}

impl Pod {
    /// The arc's radius and its centre's y.
    fn arc(&self) -> (f32, f32) {
        let r = (self.w * self.w * 0.25 + self.sag * self.sag) / (2.0 * self.sag);
        (r, self.top + r)
    }

    /// The arc's y at `x` (the board's `arcY`).
    fn arc_y(&self, x: f32) -> f32 {
        let (r, ccy) = self.arc();
        ccy - (r * r - (x - self.cx).powi(2)).max(0.0).sqrt()
    }

    /// The pod's outline: the arc, the straight sides, the chamfers to the narrower bottom.
    fn outline(&self) -> Outline {
        let (r, ccy) = self.arc();
        let half = (self.w * 0.5 / r).asin();
        let n = 96;
        let mut points: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let a = -half + 2.0 * half * i as f32 / n as f32;
                [self.cx + r * a.sin(), ccy - r * a.cos()]
            })
            .collect();
        let yc = self.top + self.sag;
        let bot = self.top + self.h;
        let (x0, x1) = (self.cx - self.w * 0.5, self.cx + self.w * 0.5);
        points.push([x1, yc + self.side]);
        points.push([self.cx + self.wb * 0.5, bot]);
        points.push([self.cx - self.wb * 0.5, bot]);
        points.push([x0, yc + self.side]);
        Outline { points }
    }

    /// Lens `i`'s centre and its turn from upright (radians), as the board places it.
    fn lens(&self, i: usize) -> ([f32; 2], f32) {
        let (r, _) = self.arc();
        let (xs0, xs1) = (self.cx - self.w * 0.5 + LENS_INSET, self.cx + self.w * 0.5 - LENS_INSET);
        let x = xs0 + (xs1 - xs0) * i as f32 / (LENSES - 1) as f32;
        let y = self.arc_y(x) + LENS_DROP + self.lens_h * 0.5;
        ([x, y], ((x - self.cx) / r).asin())
    }
}

/// A rounded rectangle `w` x `h` round `c`, turned by `rot` radians.
fn turned_rrect(c: [f32; 2], w: f32, h: f32, radius: f32, rot: f32) -> Outline {
    let base = Outline::rrect(0.0, 0.0, w, h, radius, 4);
    let (s, co) = rot.sin_cos();
    let points = base
        .points
        .iter()
        .map(|p| [c[0] + p[0] * co - p[1] * s, c[1] + p[0] * s + p[1] * co])
        .collect();
    Outline { points }
}

/// A recessed window on a dial face: a black-chrome base and a black-glass face 1.2 px inside it.
fn window(s: &mut Scene, name: &str, c: [f32; 2], wh: [f32; 2], r: f32) {
    s.add(slab(
        &format!("{name}_base"),
        c,
        wh,
        r,
        FACE_H,
        0.8,
        0.4,
        black_chrome(),
    ));
    s.add(slab(
        &format!("{name}_face"),
        c,
        [wh[0] - 2.4, wh[1] - 2.4],
        (r - 1.2).max(0.5),
        FACE_H,
        1.4,
        0.6,
        black_glass(),
    ));
}

/// A domed lamp in a black-chrome ring at height `z`.
fn lamp(s: &mut Scene, name: &str, c: [f32; 2], z: f32, r: f32) {
    s.add(Part::ring(
        &format!("{name}_ring"),
        c,
        z,
        r,
        r + 1.5,
        3.0,
        black_chrome(),
    ));
    s.add(Part::dome(
        &format!("{name}_lens"),
        c,
        z,
        r,
        (r * 0.2).max(2.0),
        1.0,
        [black_glass(), black_chrome()],
    ));
}

/// The meter's static hardware for `v` over its frame.
fn plate(v: &View, relief: &str) -> Scene {
    let [x, y, w, h] = v.frame;
    let mut s = Scene::new(
        &format!("gt7_modular_tripod_{}", v.name),
        Frame::rect(x, y, w, h).scaled(MASTER_SCALE),
    );
    s.rig = rig(&s.rig);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let glass = smoked_glass(relief);

    // The pod, its rail and the 100 lens caps on the arc.
    let p = v.pod;
    s.add(Part::extrude(
        "pod",
        p.outline(),
        0.0,
        GLASS_H,
        GLASS_BEVEL,
        glass.clone(),
    ));
    let (_, ccy) = p.arc();
    let (c0, a0) = p.lens(0);
    let (_, a1) = p.lens(LENSES - 1);
    let mid = ((c0[0] - p.cx).powi(2) + (c0[1] - ccy).powi(2)).sqrt();
    s.add(Part::extrude(
        "rail",
        arc_band(
            [p.cx, ccy],
            mid,
            p.lens_h + 2.0 * RAIL_PAD,
            270.0 + a0.to_degrees(),
            270.0 + a1.to_degrees(),
            160,
        ),
        GLASS_H,
        RAIL_H,
        RAIL_BEVEL,
        black_glass(),
    ));
    for i in 0..LENSES {
        let (c, rot) = p.lens(i);
        s.add(Part::extrude(
            &format!("lens_{i:03}"),
            turned_rrect(c, LENS_W, p.lens_h, LENS_R, rot),
            GLASS_H + RAIL_H,
            LENS_HT,
            LENS_BEVEL,
            smoked_lens(),
        ));
    }

    // The dials: smoked-glass faces, the steel lip and the satin track over the sweep. `arc_band`
    // measures clockwise from 3 o'clock; the board, from 12 o'clock.
    let (s0, s1) = (SWEEP[0] - 90.0, SWEEP[1] - 90.0);
    for (i, c) in v.dials.iter().enumerate() {
        let rr = v.dial_r;
        let k = rr / DIAL_UNIT;
        s.add(Part::extrude(
            &format!("dial_face_{i}"),
            circle(*c, rr + 1.0, 192),
            0.0,
            FACE_H,
            FACE_BEVEL,
            glass.clone(),
        ));
        s.add(Part::extrude(
            &format!("dial_lip_{i}"),
            arc_band(*c, rr + 2.0, LIP[0], s0, s1, 192),
            0.0,
            LIP[1],
            0.5,
            lip_steel(),
        ));
        s.add(Part::extrude(
            &format!("dial_track_{i}"),
            arc_band(*c, rr - (TRACK[0] + TRACK[1]) * 0.5, TRACK[0] - TRACK[1], s0, s1, 192),
            FACE_H,
            0.8,
            0.3,
            satin_track(),
        ));
        if i == 0 {
            // Speedometer: the odometer window, the logo tile and the handbrake lamp.
            window(
                &mut s,
                "odometer",
                [c[0], c[1] + 94.0 * k],
                [132.0 * k, 28.0 * k],
                6.0 * k,
            );
            window(
                &mut s,
                "logo",
                [c[0] - 66.0 * k, c[1] - 16.0 * k],
                [36.0 * k, 36.0 * k],
                7.0 * k,
            );
            lamp(&mut s, "hbk", [c[0] + 66.0 * k, c[1] - 16.0 * k], FACE_H, 15.0 * k);
        } else {
            // Tachometer: the drivetrain pill.
            window(
                &mut s,
                "drivetrain",
                [c[0] - 70.0 * k, c[1] - 16.0 * k],
                [46.0 * k, 22.0 * k],
                11.0 * k,
            );
        }
        // The telltale row under the dial.
        for j in 0..3 {
            let tc = [c[0] + (j as f32 - 1.0) * v.tt[2], v.tt[0]];
            lamp(&mut s, &format!("tell_{i}_{j}"), tc, 0.0, v.tt[1]);
        }
    }

    // The MFD: the window on its black-chrome base, the page buttons and the pedal slots.
    let m = v.mfd;
    let [wx0, wx1, wy0, wy1] = m.win;
    let wc = [(wx0 + wx1) * 0.5, (wy0 + wy1) * 0.5];
    let wwh = [wx1 - wx0, wy1 - wy0];
    s.add(slab(
        "mfd_base",
        wc,
        [wwh[0] + 4.0, wwh[1] + 4.0],
        18.0,
        0.0,
        1.5,
        0.8,
        black_chrome(),
    ));
    s.add(slab("mfd_window", wc, wwh, 16.0, 0.0, 3.0, 1.2, glass));
    for (i, dir) in [-1.0f32, 1.0].into_iter().enumerate() {
        lamp(
            &mut s,
            &format!("page_button_{i}"),
            [dir * m.bx, m.title_y - 7.0],
            0.0,
            14.0,
        );
    }
    for (i, x) in [wx0 - m.bar_gap, wx1 + m.bar_gap].into_iter().enumerate() {
        let c = [x, m.bar_y + m.bar_h * 0.5];
        s.add(slab(
            &format!("pedal_base_{i}"),
            c,
            [26.0, m.bar_h + 8.0],
            4.0,
            0.0,
            2.5,
            1.5,
            black_chrome(),
        ));
        s.add(slab(
            &format!("pedal_slot_{i}"),
            c,
            [18.0, m.bar_h],
            2.0,
            0.0,
            4.0,
            1.8,
            black_glass(),
        ));
    }
    s
}

/// The gear+1 box over [`BOX_FRAME`]: the empty black-glass window, or the red enamel tile.
fn gear_box(lit: bool) -> Scene {
    let [x, y, w, h] = BOX_FRAME;
    let name = if lit {
        "gt7_modular_tripod_suggest"
    } else {
        "gt7_modular_tripod_box"
    };
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = rig(&s.rig);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let [bw, bh, br] = BOX;
    s.add(slab(
        "box_base",
        [0.0, 0.0],
        [bw + 4.0, bh + 4.0],
        br + 2.0,
        0.0,
        2.0,
        1.2,
        black_chrome(),
    ));
    let face = if lit {
        mat::enamel(WARN_RED).named("gt7mt_red_enamel")
    } else {
        black_glass()
    };
    s.add(slab(
        "box_face",
        [0.0, 0.0],
        [bw, bh],
        br,
        0.0,
        if lit { 6.0 } else { 3.0 },
        if lit { 4.0 } else { 1.2 },
        face,
    ));
    s
}

/// Maps linear luminance `y` through a soft shoulder: unchanged up to [`KNEE`], then easing
/// towards [`CEILING`] without reaching it.
fn shoulder(y: f32) -> f32 {
    if y <= KNEE {
        return y;
    }
    let room = CEILING - KNEE;
    KNEE + room * (1.0 - (-(y - KNEE) / room).exp())
}

/// Applies [`shoulder`] to every pixel of a runtime file (straight alpha, sRGB), scaling the
/// colour so its hue holds, and writes it back. Returns the file's new size.
fn cap_highlights(path: &Path) -> Result<u64> {
    let mut im = img::load(path)?;
    for y in 0..im.h {
        for x in 0..im.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            if l <= KNEE {
                continue;
            }
            let k = shoulder(l) / l;
            for (ch, v) in lin.iter().enumerate() {
                im.set(x, y, ch, img::srgb_encode(v * k));
            }
        }
    }
    img::save_png(&im, path, false, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::rig::SWING;

    #[test]
    fn each_plate_has_the_board_strip_of_100_lenses_on_the_pod_arc() {
        for v in [COCKPIT, HOOD] {
            let s = plate(&v, "matrix.png");
            assert_eq!(s.parts.iter().filter(|p| p.name.starts_with("lens_")).count(), LENSES);
            let p = v.pod;
            // The board: pitch (w - 32) / 99, the first lens 16 px in from the pod's left end.
            let (c0, _) = p.lens(0);
            let (c1, _) = p.lens(1);
            assert!((c0[0] - (p.cx - p.w * 0.5 + 16.0)).abs() < 1e-3);
            assert!((c1[0] - c0[0] - (p.w - 32.0) / 99.0).abs() < 1e-3);
            // The middle lens sits 5 px under the crest, and the end lenses turn outwards.
            let (cm, rm) = p.lens(LENSES / 2);
            assert!((cm[1] - (p.top + LENS_DROP + p.lens_h * 0.5)).abs() < 0.3, "{cm:?}");
            assert!(rm.abs() < 0.01);
            let (_, r0) = p.lens(0);
            let (_, r1) = p.lens(LENSES - 1);
            assert!(r0 < -0.05 && r1 > 0.05 && (r0 + r1).abs() < 1e-4);
            // Gaps of about 40% of the pitch between the caps.
            let gap = (c1[0] - c0[0]) - LENS_W;
            assert!(gap > 1.2 && gap < 2.4, "gap {gap}");
        }
    }

    #[test]
    fn the_pod_outline_meets_the_board_crest_ends_and_bottom() {
        for v in [COCKPIT, HOOD] {
            let p = v.pod;
            let (x0, y0, x1, y1) = p.outline().bounds();
            assert!((x0 - (p.cx - p.w * 0.5)).abs() < 0.01 && (x1 - (p.cx + p.w * 0.5)).abs() < 0.01);
            assert!((y0 - p.top).abs() < 0.01 && (y1 - (p.top + p.h)).abs() < 0.01);
            assert!((p.arc_y(p.cx - p.w * 0.5) - (p.top + p.sag)).abs() < 0.01);
        }
    }

    #[test]
    fn every_part_of_a_plate_sits_inside_its_frame() {
        for v in [COCKPIT, HOOD] {
            let [fx, fy, fw, fh] = v.frame;
            let p = v.pod;
            let outline = p.outline();
            let (x0, y0, x1, y1) = outline.bounds();
            assert!(x0 > fx && y0 > fy && x1 < fx + fw && y1 < fy + fh, "{}", v.name);
            for c in v.dials {
                assert!(c[0] - v.dial_r - LIP[0] > fx && c[0] + v.dial_r + LIP[0] < fx + fw);
                assert!(c[1] - v.dial_r - LIP[0] > fy && c[1] + v.dial_r + LIP[0] < fy + fh);
            }
        }
    }

    #[test]
    fn the_micro_matrix_tiles_seamlessly_at_four_px_cells() {
        for (x, y) in [(0, 0), (5, 4091), (4095, 17), (2048, 2048)] {
            assert_eq!(matrix_value(x, y), matrix_value(x + MATRIX_SIZE, y + MATRIX_SIZE));
        }
        // Across the wrap the values continue as inside the tile: the last column and the
        // first are a gap's two halves, as two neighbouring columns inside are.
        let pitch = MATRIX_SIZE / MATRIX_CELLS;
        for y in [3, 200, 4000] {
            let wrap = (matrix_value(MATRIX_SIZE - 1, y) - matrix_value(0, y)).abs();
            let inside = (matrix_value(pitch - 1, y) - matrix_value(pitch, y)).abs();
            assert!((wrap - inside).abs() < 0.03, "{wrap} {inside}");
        }
        assert!((MATRIX_TILE_PX / MATRIX_CELLS as f32 - 4.0).abs() < 1e-6);
        // A cell's centre is lit and its gap dark.
        let c = pitch / 2;
        assert!(matrix_value(c, c) > 0.8 && matrix_value(0, c) < 0.15);
    }

    #[test]
    fn the_highlight_shoulder_keeps_every_baked_pixel_under_the_static_cap() {
        assert_eq!(shoulder(0.03), 0.03);
        assert!((shoulder(KNEE) - KNEE).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=1000 {
            let y = shoulder(i as f32 / 1000.0);
            assert!(y >= last && y < CEILING);
            last = y;
        }
        assert!(shoulder(1.0) > 0.18, "a full-white glint still reads as a highlight");
    }

    #[test]
    fn every_scene_renders_every_swing_azimuth() {
        for s in [
            plate(&COCKPIT, "m.png"),
            plate(&HOOD, "m.png"),
            gear_box(false),
            gear_box(true),
        ] {
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
        }
    }
}
