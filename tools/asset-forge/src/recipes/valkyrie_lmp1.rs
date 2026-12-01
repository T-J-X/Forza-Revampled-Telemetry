//! ValkyrieLmp1's bespoke assets (`assets/clusters/valkyrie_lmp1/`, ledger
//! `assets/clusters/valkyrie_lmp1/ASSETS.md`):
//!
//! - **Forged carbon (computed, seamless 4096²):** the pre-build library's
//!   `forged_carbon_marble` (`prebuild::surf::Surf::ForgedMarble`, seed 90002): about 9,000
//!   chopped tow flakes laid along a slow periodic flow under flat resin, each with fine fibre
//!   striations. Both SDXL versions failed the library review (coal chunks, then liquid-metal
//!   folds), so the library computes it; the recipe computes the same tile (same model and seed,
//!   so the same pixels as the library master) and caches it. It is the surface of the Blender
//!   wheel face (colour, fibre sparkle and a fine bump under the clear coat).
//! - **Wheel face (Blender, Cycles, the hero library):** the Valkyrie's carbon steering-wheel face
//!   as the cluster's hardware: the angled-shoulder yoke in forged carbon, the OLED window's
//!   cover glass, the anodised partition of the eight centre shift lights and the two shoulder
//!   pods, ten unlit LED lens caps, and the two shoulder encoders (a diamond-knurled gold-anodised ring
//!   round a machined cap, in a piano-black well). Rendered orthographic, 1:1 at the 4K frame,
//!   over each view's envelope, at the rest key and the two G-swing keys; the cluster blends them
//!   with lateral G.
//!
//! `cargo run --release -p asset-forge -- --lane cloud build --set valkyrie_lmp1`. The cluster
//! draws its procedural wheel face when the files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::Outline;
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::{texture, Passes, Scene};
use crate::img;
use crate::prebuild::surf::{self, Surf};
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/valkyrie_lmp1";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// The forged-carbon surface, exactly as the pre-build kit defines it (same model and seed, so the
/// same pixels as the library master).
const FORGED: Surf = Surf::ForgedMarble;
/// See [`FORGED`].
const FORGED_SEED: u32 = 90_002;
/// See [`FORGED`].
const FORGED_FILE: &str = "forged_carbon_marble_computed.png";
/// The ComfyUI restyle of the computed tile: SDXL img2img with ControlNet canny on the tile, so
/// every chip stays where the computed layout put it and SDXL adds the filaments, the satin sheen
/// and the resin depth. The prompt names only the raw material (DESIGN_BAR KPR9).
const RESTYLE: texture::Recipe = texture::Recipe {
    name: "valkyrie_forged_carbon_restyled",
    prompt: "macro photograph of a flat polished forged carbon fibre composite panel, chopped carbon \
             fibre tow flakes in a marbled swirl, each flake made of fine parallel black filaments \
             with a silvery satin sheen, deep black glossy epoxy resin between the flakes, flat \
             top-down view, even diffuse light, seamless tileable texture, material scan",
    negative: "woven, twill, checker pattern, grid, rocks, stones, coal, liquid metal, chrome, folds, \
               waves, rough relief, cracks, beige, brown, white specks, grass, hair, feathers, \
               silver foil, aluminium, crumpled paper, white, bright, iridescent, rainbow, objects",
    seed: 90_101,
};
/// The restyle's img2img denoise: high enough for SDXL to make the material photographic, low
/// enough (with the canny guide) that the computed chips keep their cut edges (at 0.5 they melted
/// into folds that the closing review's cold reviewer read as crushed foil).
const RESTYLE_DENOISE: f32 = 0.35;
/// The sRGB levels the chips are shown to SDXL at (resin black to the brightest flake): charcoal,
/// as forged carbon photographs; the result is stretched again before Blender uses it.
const RESTYLE_LEVELS: [f32; 2] = [0.03, 0.34];
/// The luminance percentiles the texture is stretched between before Blender uses it, so the
/// chips span the material's whole colour, sparkle and roughness range (the computed tile's flakes
/// sit at 1 to 5% linear, which left the first render's face a flat grey).
const STRETCH: [f32; 2] = [0.01, 0.99];
/// The forged carbon's clear-coat weight (the library default is 1.0, a mirror coat).
const FORGED_COAT: f32 = 0.3;
/// The encoder rings' anodised tint over bare aluminium: gold, as the real wheel's rotaries,
/// paddles and Start/Stop (Aston Martin's press interior photo; RESEARCH.md, fifth pass).
const GOLD_ANODISE: [f32; 3] = [0.80, 0.55, 0.18];
/// Texture master size, and one tile on the wheel face (local px at cockpit scale). The flakes
/// are 150 to 300 master px long; real forged-carbon chips are 25 to 50 mm on a wheel face about
/// 320 mm wide (1400 px), so 110 to 220 px on screen. A 4096 px tile spans 2200 px, so the
/// flakes land at 80 to 160 px, the fine marbling of the real wheel's face in the press photo
/// (RESEARCH.md, fifth pass), and the 6 px striations at about 3 px, still above the pixel.
const TEX_SIZE: usize = 4096;
/// See [`TEX_SIZE`].
const TILE_PX: f32 = 2200.0;

/// The wheel face in local 4K px round the cockpit anchor (y down), as the cluster's `Geom`.
mod g {
    /// Yoke: top edge half width and y, the shoulder line, the outer half width, the lower
    /// corner y, the bottom half width and y.
    pub const YOKE: [f32; 7] = [560.0, -300.0, -196.0, 700.0, 120.0, 520.0, 238.0];
    /// Corner fillet of the yoke outline.
    pub const YOKE_FILLET: f32 = 26.0;
    /// The OLED window (x0, y0, x1, y1) and its corner radius.
    pub const WINDOW: [f32; 4] = [-470.0, -214.0, 470.0, 192.0];
    /// See [`WINDOW`].
    pub const WINDOW_R: f32 = 28.0;
    /// The centre partition (x0, y0, x1, y1).
    pub const PARTITION: [f32; 4] = [-408.0, -286.0, 408.0, -240.0];
    /// Pod lens size, pod row y, the eight centre pods' x and the shoulder pods' x.
    pub const POD: [f32; 2] = [76.0, 30.0];
    /// See [`POD`].
    pub const POD_Y: f32 = -263.0;
    /// See [`POD`].
    pub const SINGLE_X: f32 = 560.0;
    /// Encoders: centres, the knurled ring's inner and outer radius, the well's outer radius.
    pub const ENC: [[f32; 2]; 2] = [[-604.0, 4.0], [604.0, 4.0]];
    /// See [`ENC`].
    pub const KNURL: [f32; 2] = [59.0, 73.0];
    /// See [`ENC`].
    pub const WELL_R: f32 = 92.0;

    /// The eight centre pods' x.
    pub fn pods_x() -> [f32; 8] {
        core::array::from_fn(|i| -350.0 + 100.0 * i as f32)
    }
}

/// Scale of the hood layout relative to the cockpit one (the cluster's `HOOD_SCALE`).
const HOOD_SCALE: f32 = 0.7;

/// The yoke outline (absolute local px, y down), corners filleted, scaled by `s`.
fn yoke_outline(s: f32) -> Outline {
    let [ht, top, sh, h, low, hb, bot] = g::YOKE;
    let corners = [
        [-ht, top],
        [ht, top],
        [h, sh],
        [h, low],
        [hb, bot],
        [-hb, bot],
        [-h, low],
        [-h, sh],
    ];
    let n = corners.len();
    let mut points = Vec::new();
    for i in 0..n {
        let p = corners[i];
        let a = corners[(i + n - 1) % n];
        let b = corners[(i + 1) % n];
        let da = norm([a[0] - p[0], a[1] - p[1]]);
        let db = norm([b[0] - p[0], b[1] - p[1]]);
        let r = g::YOKE_FILLET;
        // A quadratic fillet from r along the incoming edge to r along the outgoing one.
        let p0 = [p[0] + da[0] * r, p[1] + da[1] * r];
        let p2 = [p[0] + db[0] * r, p[1] + db[1] * r];
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            let u = 1.0 - t;
            let q = [
                u * u * p0[0] + 2.0 * u * t * p[0] + t * t * p2[0],
                u * u * p0[1] + 2.0 * u * t * p[1] + t * t * p2[1],
            ];
            points.push([q[0] * s, q[1] * s]);
        }
    }
    // Outline is CCW in a y-down frame when listed clockwise on screen; reverse to match the
    // library's convention (`Outline::rrect` runs with increasing angle, y down).
    points.reverse();
    Outline { points }
}

fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l]
}

/// The wheel face scene for one view.
fn wheel_face(name: &str, fr: Frame, s: f32, forged: Option<&str>) -> Scene {
    let mut sc = Scene::new(name, fr);
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let carbon = match forged {
        // A thinner coat than the library default: a full mirror coat reflected the studio as an
        // even grey veil over the chips (build 1). The flakes carry the sparkle instead.
        Some(t) => mat::forged(t, TILE_PX * s)
            .set("coat", FORGED_COAT)
            .set("sparkle", 1.0)
            .set("light", 0.10),
        None => mat::carbon(10.0 * s).named("forged_carbon"),
    };
    // Yoke.
    sc.add(Part::extrude(
        "yoke",
        yoke_outline(s),
        -22.0 * s,
        22.0 * s,
        7.0 * s,
        carbon,
    ));
    // OLED cover glass, set into the face (the cluster keeps its inside black).
    let [x0, y0, x1, y1] = g::WINDOW;
    sc.add(Part::extrude(
        "window_bezel",
        Outline::rrect(
            0.0,
            (y0 + y1) * 0.5 * s,
            (x1 - x0 + 16.0) * s,
            (y1 - y0 + 16.0) * s,
            (g::WINDOW_R + 8.0) * s,
            10,
        ),
        -6.0 * s,
        6.0 * s,
        3.0 * s,
        mat::anodised([0.05, 0.05, 0.055]).named("bezel_black"),
    ));
    sc.add(Part::extrude(
        "window_glass",
        Outline::rrect(
            0.0,
            (y0 + y1) * 0.5 * s,
            (x1 - x0) * s,
            (y1 - y0) * s,
            g::WINDOW_R * s,
            10,
        ),
        -s,
        1.5 * s,
        1.0 * s,
        mat::piano_black().named("cover_glass"),
    ));
    // Shift-light partition and the shoulder pods' housings.
    let [px0, py0, px1, py1] = g::PARTITION;
    let anod = mat::anodised([0.08, 0.085, 0.09]).named("partition");
    sc.add(Part::extrude(
        "partition",
        Outline::rrect(
            0.0,
            (py0 + py1) * 0.5 * s,
            (px1 - px0) * s,
            (py1 - py0) * s,
            14.0 * s,
            8,
        ),
        0.0,
        7.0 * s,
        3.0 * s,
        anod.clone(),
    ));
    let [pw, ph] = g::POD;
    for sx in [-g::SINGLE_X, g::SINGLE_X] {
        sc.add(Part::extrude(
            &format!("pod_housing_{}", if sx < 0.0 { "l" } else { "r" }),
            Outline::rrect(sx * s, g::POD_Y * s, 92.0 * s, 46.0 * s, 14.0 * s, 8),
            0.0,
            7.0 * s,
            3.0 * s,
            anod.clone(),
        ));
    }
    // Unlit LED lens caps (the kit lights them).
    // Smoked lenses: near-black when unlit, as the real wheel's, so the coat's highlight shows
    // (the cold reviewer read the lighter grey-blue caps as flat slabs).
    let cap = mat::led_cap([0.0, 0.06, 0.11], 0.0).named("led_cap");
    let mut pods: Vec<f32> = g::pods_x().to_vec();
    pods.push(-g::SINGLE_X);
    pods.push(g::SINGLE_X);
    for (i, x) in pods.iter().enumerate() {
        sc.add(Part::extrude(
            &format!("led{i}"),
            Outline::rrect(x * s, g::POD_Y * s, pw * s, ph * s, 7.0 * s, 6),
            7.0 * s,
            2.5 * s,
            1.2 * s,
            cap.clone(),
        ));
    }
    // Encoders: a piano-black well, the knurled gold-anodised ring, a machined cap.
    for (i, c) in g::ENC.iter().enumerate() {
        let at = [c[0] * s, c[1] * s];
        sc.add(Part::face(
            &format!("enc{i}_well"),
            at,
            0.5 * s,
            g::WELL_R * s,
            mat::piano_black(),
        ));
        sc.add(Part::ring(
            &format!("enc{i}_knurl"),
            at,
            0.0,
            g::KNURL[0] * s,
            g::KNURL[1] * s,
            12.0 * s,
            mat::knurled(metal::ALUMINIUM, 5.0 * s, false)
                .named("knurl_anodised")
                .set("coat", 1.0)
                .set("coat_rough", 0.18)
                .set("coat_tint", serde_json::json!(GOLD_ANODISE)),
        ));
        sc.add(Part::face(
            &format!("enc{i}_cap"),
            at,
            4.0 * s,
            (g::KNURL[0] - 2.0) * s,
            mat::spun(metal::GUNMETAL).named("cap_spun"),
        ));
    }
    sc
}

/// The computed forged-carbon tile in `dir`, made once (16-bit sRGB PNG) and reused after.
fn forged_texture(dir: &std::path::Path) -> Result<std::path::PathBuf> {
    let path = dir.join(FORGED_FILE);
    if !path.is_file() {
        println!("  computing the forged carbon ({TEX_SIZE}², seed {FORGED_SEED})");
        let out = surf::surface(FORGED, TEX_SIZE, FORGED_SEED);
        img::save_png(&out.color, &path, true, true)?;
    }
    Ok(path)
}

/// `src` with its luminance stretched between the [`STRETCH`] percentiles to the full 0..1 range
/// (grey, sRGB-encoded values as stored), so the Blender material's colour, sparkle and roughness
/// ramps see the whole span.
fn stretched(src: &img::Img) -> img::Img {
    let lum = |x: usize, y: usize| img::luma(src.get(x, y, 0), src.get(x, y, 1), src.get(x, y, 2));
    let mut hist = [0u32; 1024];
    for y in 0..src.h {
        for x in 0..src.w {
            let b = (lum(x, y).clamp(0.0, 1.0) * 1023.0) as usize;
            hist[b] += 1;
        }
    }
    let total = (src.w * src.h) as f32;
    let at = |p: f32| {
        let mut acc = 0.0;
        for (i, n) in hist.iter().enumerate() {
            acc += *n as f32;
            if acc >= p * total {
                return i as f32 / 1023.0;
            }
        }
        1.0
    };
    let (lo, hi) = (at(STRETCH[0]), at(STRETCH[1]));
    let span = (hi - lo).max(1.0 / 1023.0);
    img::Img::from_fn(src.w, src.h, 3, |x, y| {
        let v = ((lum(x, y) - lo) / span).clamp(0.0, 1.0);
        [v, v, v, 1.0]
    })
}

/// The wheel face's forged carbon: the computed tile, stretched, restyled by ComfyUI (cached),
/// and stretched again. Returns the file Blender reads and whether the ComfyUI pass made it;
/// without ComfyUI the stretched computed tile stands in.
fn forged_for_blender(ctx: &Ctx, tex_dir: &std::path::Path) -> Result<(std::path::PathBuf, bool)> {
    let computed = img::load(&forged_texture(tex_dir)?)?;
    let src = stretched(&computed);
    // SDXL reads tone as material: a full-range grey source came back as silver foil, so the
    // restyle sees the chips at charcoal levels, as forged carbon photographs.
    let dark = img::Img::from_fn(src.w, src.h, 3, |x, y| {
        let v = RESTYLE_LEVELS[0] + (RESTYLE_LEVELS[1] - RESTYLE_LEVELS[0]) * src.get(x, y, 0);
        [v, v, v, 1.0]
    });
    let (tile, comfy) = match texture::restyle_texture(&ctx.paths, &dark, &RESTYLE, RESTYLE_DENOISE, TEX_SIZE, tex_dir)
    {
        Ok(p) => (stretched(&img::load(&p)?), true),
        Err(e) => {
            eprintln!("  forged carbon restyle skipped (the stretched computed tile instead): {e}");
            (src, false)
        }
    };
    let name = if comfy {
        "forged_carbon_restyled_levels.png"
    } else {
        "forged_carbon_computed_levels.png"
    };
    let path = tex_dir.join(name);
    img::save_png(&tile, &path, true, true)?;
    Ok((path, comfy))
}

/// Builds the texture (cached) and the two views' wheel faces, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows = Vec::new();
    // The pre-build's cache folder for this dash, so its texture is reused.
    let tex_dir = ctx
        .paths
        .scratch
        .join("prebuild")
        .join("valkyrie_lmp1")
        .join("textures");
    let forged = match forged_for_blender(ctx, &tex_dir) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("  forged carbon texture skipped (procedural twill instead): {e}");
            None
        }
    };
    if let Some((p, comfy)) = &forged {
        // The texture lives inside the Blender render; no runtime copy ships. Record the masters.
        rows.push(format!(
            "| `{FORGED_FILE}` (master only: Drive `valkyrie_lmp1/build1/{FORGED_FILE}`) | colour, seamless | {TEX_SIZE}x{TEX_SIZE} | master | computed: prebuild::surf {FORGED:?}, seed {FORGED_SEED} (chopped tow flakes along a periodic flow, flat under resin) | MIT (asset-forge) | the chip layout: the source of the ComfyUI restyle below |",
        ));
        if *comfy {
            rows.push(format!(
                "| `{}.png` (master only: Drive `valkyrie_lmp1/comfyui/`) | colour, seamless | {TEX_SIZE}x{TEX_SIZE} | master | comfyui:hero::texture::restyle_texture (SDXL base 1.0 + refiner, img2img denoise {RESTYLE_DENOISE} over the computed tile with ControlNet canny 0.55, seam pass, 4x-UltraSharp) seed={} prompt=\"{}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the forged carbon of the wheel face renders below, levels stretched to {:.0}..{:.0}% (`{}`), tiled at {TILE_PX} px |",
                RESTYLE.name,
                RESTYLE.seed,
                RESTYLE.prompt,
                STRETCH[0] * 100.0,
                STRETCH[1] * 100.0,
                p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            ));
        }
    }
    let tex = forged.as_ref().map(|(p, _)| p.to_string_lossy().to_string());
    let scratch = ctx.scratch("valkyrie_lmp1")?;
    for (view, anchor, s) in [("cockpit", &frame::COCKPIT, 1.0), ("hood", &frame::HOOD, HOOD_SCALE)] {
        let fr = Frame::envelope(anchor);
        let sc = wheel_face(&format!("valkyrie_{view}"), fr, s, tex.as_deref());
        println!("  blender wheel face ({view})");
        let out = sc.render(&ctx.paths, &scratch.join(view))?;
        let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
            .chain(sc.swing.iter().copied())
            .collect();
        for (i, path) in out.beauty.iter().enumerate() {
            let im = img::load(path)?.to_channels(4);
            let file = format!("wheel_{view}_k{i}.png");
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0 (Blender's default), master Drive `valkyrie_lmp1/hero_valkyrie_{view}/beauty_{i}.png`, ortho 1:1 over the {view} envelope) wheel face: forged-carbon yoke, cover glass, anodised partition, 10 LED caps, 2 knurled encoders; key azimuth {:.0}° | MIT (asset-forge) | the {view} wheel face; blended with the other keys by lateral G |",
                im.w,
                im.h,
                bytes / 1024,
                keys.get(i).copied().unwrap_or(0.0),
            ));
        }
    }
    let mut md = String::from(
        "# ValkyrieLmp1 assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane cloud build --set valkyrie_lmp1` (recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`). Each render covers its view's whole envelope at 1:1 (cockpit 1440x560 from (-720, -320); hood 1760x400 from (-880, -220), local 4K px). The cluster draws its procedural wheel face when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (wheel faces + ASSETS.md)");
    Ok(())
}
