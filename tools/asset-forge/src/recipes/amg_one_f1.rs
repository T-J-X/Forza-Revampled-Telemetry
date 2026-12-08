//! AmgOneF1's bespoke assets (`assets/clusters/amg_one_f1/`, ledger
//! `assets/clusters/amg_one_f1/ASSETS.md`): the top bar of the Mercedes-AMG ONE's yoke, the one
//! place the real car carries its shift lights (press photos 22C0211_054 and _047, the dash's
//! `RESEARCH.md`).
//!
//! 1. **ComfyUI:** [`ALCANTARA`], a seamless 4096 px macro of the grips' dark grey suede
//!    microfibre (raw material only, so SDXL paints no glyphs into it).
//! 2. **Blender:** [`bar_scene`], the carbon top bar with its twelve domed LED lenses in black
//!    cups, flanked by the alcantara shoulders of the yoke, in the hero library's materials
//!    (`mat::carbon` at the prebuilt `carbon_twill_rim` swatch's finish, with a finer 3K tow; the shoulders in
//!    the textured leather builder with the suede sheen, since `mat::alcantara` takes no image).
//!    Rendered orthographic at [`MASTER_SCALE`] px per 4K px at the three key azimuths of
//!    `rig::SWING` and box-filtered to 1 px per 4K px: `wheel_bar_0.png` (−135°),
//!    `wheel_bar_1.png` (−160°), `wheel_bar_2.png` (−110°), straight alpha, frame [`FRAME`]
//!    (the runtime's `BAR_FRAME` in `crates/fh6-clusters/src/clusters/amg_one_f1/mod.rs`).
//!
//! `cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1`
//! (on the PC's card, holding the local lane's GPU lock). The texture and the Blender scene are each cached
//! by a fingerprint, so a rebuild with nothing changed uses no GPU. With `--masters` the Blender
//! outputs and the texture go to the dash's masters folder on the FH6 drive.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::rig::SWING;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_one_f1";

/// The plate's frame in local 4K px round the cockpit anchor `[x0, y0, x1, y1]`: the bar and its
/// shoulders, cut at the cockpit envelope's floor (y 240), where the yoke's grips run on down.
pub const FRAME: [f32; 4] = [-660.0, 126.0, 660.0, 240.0];
/// Render scale (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples.
const SAMPLES: u32 = 384;
/// The hero rig's power for this plate: the bar is static, so its lit carbon must stay under
/// the OLED static cap once drawn (`visual-review static`).
const BAR_LIGHT: f32 = 0.55;

/// The carbon bar: centre, size, corner radius, thickness and bevel (px).
pub const BAR: [f32; 5] = [0.0, 208.0, 820.0, 60.0, 20.0];
const BAR_THICK: f32 = 14.0;
const BAR_BEVEL: f32 = 2.5;
/// The twelve lenses: count, first centre x, pitch, centre y (px).
pub const LEDS: usize = 12;
pub const LED_X0: f32 = -275.0;
pub const LED_PITCH: f32 = 50.0;
pub const LED_Y: f32 = 208.0;
/// Lens radius, dome height and the black cup's outer radius (px).
pub const LED_R: f32 = 17.0;
const LED_DOME: f32 = 2.5;
/// The lens's base height (px): its frosted dome rises just above the bar's face (top at
/// `LENS_Z + LED_DOME`), nearly flush, as on the real yoke.
const LENS_Z: f32 = BAR_THICK - 0.5;
const CUP_R: f32 = 21.0;
/// Shoulder thickness and bevel (px); the shoulders sit a little behind the bar.
const SHOULDER_THICK: f32 = 22.0;
const SHOULDER_BEVEL: f32 = 9.0;
const SHOULDER_Z: f32 = -6.0;
/// One repeat of the alcantara texture across this many px.
const ALCANTARA_TILE: f32 = 220.0;
/// The suede's tint (multiplied into the SDXL tile): the real grips' dark charcoal.
const ALCANTARA_TINT: [f32; 3] = [0.30, 0.30, 0.31];
/// Carbon tow width (px): a 3K weave at the bar's real scale, about 2.9 px per mm.
const TOW: f32 = 4.0;
const TEXTURE_SIZE: usize = 4096;

/// The grips' suede: raw material only (no "gauge", "dial" or the like, or SDXL paints ghost
/// numerals into it; `kit-and-prebuild-reuse-gate` KPR9).
pub const ALCANTARA: Recipe = Recipe {
    name: "amg_one_alcantara_grip",
    prompt: "macro photograph of dark charcoal grey alcantara suede microfibre upholstery, soft short \
             nap, faint directional sheen, fine fibre texture, flat top-down, seamless tileable texture, \
             even diffuse studio light, material scan",
    negative: "stitching, seams, holes, leather pores, perforation, pattern, text, numbers",
    seed: 52_017,
};

/// The centre of lens `i` (local px).
#[must_use]
pub fn led_centre(i: usize) -> [f32; 2] {
    [LED_X0 + LED_PITCH * i as f32, LED_Y]
}

/// Builds the alcantara texture and the bar plates, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_one_f1")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the grips' alcantara.
    let suede = texture::make_texture(&ctx.paths, &ALCANTARA, TEXTURE_SIZE, &scratch.join("textures"))?;
    if let Some(m) = &ctx.paths.masters {
        copy_into(&m.join("comfyui"), &suede)?;
    }
    masters.push((suede.clone(), "alcantara grip macro (ComfyUI, seamless 4096 px)".into()));
    rows.push(format!(
        "| (no runtime file: rendered into the bar's shoulders) | seamless alcantara texture | {s}x{s} | master | comfyui:amg_one_f1::ALCANTARA (SDXL base 1.0 + refiner when installed, 1024², half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the yoke shoulders' suede colour and relief (one repeat per {ALCANTARA_TILE} px). Master `comfyui/{file}` |",
        s = TEXTURE_SIZE,
        seed = ALCANTARA.seed,
        prompt = squash(ALCANTARA.prompt),
        file = file_name(&suede),
    ));

    // 2. Blender: the bar at the three key azimuths.
    let scene = bar_scene(&suede);
    let rendered = scene.render(&ctx.paths, &scratch.join("wheel_bar"))?;
    if let Some(m) = &ctx.paths.masters {
        let copied = crate::lane::sink_dir(m, "hero_amg_one_f1_wheel_bar", &rendered.dir)?;
        println!("  masters: {copied} file(s) of the bar copied to {}", m.display());
    }
    if rendered.beauty.len() != SWING.len() {
        return Err(tool_err(
            "amg_one_f1",
            format!("{} bar renders, expected {}", rendered.beauty.len(), SWING.len()),
        ));
    }
    let k = MASTER_SCALE.round().max(1.0) as usize;
    for (i, master) in rendered.beauty.iter().enumerate() {
        let name = format!("wheel_bar_{i}.png");
        let small = img::box_down(&img::load(master)?, k);
        let p95 = luminance_p95(&small);
        let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
        let az = SWING.get(i).copied().unwrap_or(SWING[0]);
        rows.push(format!(
            "| `{name}` | the yoke's carbon top bar, 12 domed LED lenses in black cups, alcantara shoulders; key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (amg_one_f1::bar_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {x0}..{x1}, y {y0}..{y1}, box-filtered to 1:1; hero rig at {BAR_LIGHT} power; mat::carbon tow {TOW} px (3K at the bar's scale), finish as the prebuilt carbon_twill_rim) seed=0; covered-pixel luminance p95 {p95:.3} | MIT (asset-forge) | drawn at 0.4 of its light (the cluster's `PLATE_LIGHT`) under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/{master}` |",
            w = small.w,
            h = small.h,
            kb = bytes / 1024,
            x0 = FRAME[0],
            x1 = FRAME[2],
            y0 = FRAME[1],
            y1 = FRAME[3],
            master = file_name(master),
        ));
        masters.push((master.clone(), format!("wheel bar, key {az}°")));
    }

    // 3. The cluster's own ledger.
    let mut md = String::from(
        "# AmgOneF1 assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1` (recipe `tools/asset-forge/src/recipes/amg_one_f1.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws its procedural bar when the files are missing. The bar renders cover the runtime's `BAR_FRAME`, x −660..660, y 126..240 in local 4K px, at 1 px per px; `wheel_bar_1` is the key at the smaller azimuth, as the runtime blends it.\n\nShared files used: the prebuilt `carbon_twill_rim` swatch's material (`assets/clusters/amg_one_f1/prebuild/manifest.json`) is re-made procedurally in the same render (colour 0.018, roughness 0.32) with a finer tow (4 px for a 3K weave at the bar's real scale, where the swatch's 12 px read coarse at 1:1), so the bar and the swatch are one carbon.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (the FH6 drive, `D:\\FH6\\dashes\\amg_one_f1\\masters\\`)\n\nCopied by `--masters amg_one_f1`: the Blender outputs into `hero_amg_one_f1_wheel_bar/`, the ComfyUI texture into `comfyui/`.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rendered.beauty.len());
    Ok(())
}

/// The bar scene over [`FRAME`], the shoulders in the suede `texture`.
fn bar_scene(texture: &Path) -> Scene {
    let [x0, y0, x1, y1] = FRAME;
    let mut s = Scene::new(
        "amg_one_f1_wheel_bar",
        Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE),
    );
    s.rig = s.rig.clone().power(BAR_LIGHT);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let suede = mat::leather([0.05, 0.05, 0.052], 1.2)
        .named("amg_one_alcantara")
        .rough(0.92)
        .set("sheen", 1.0)
        .set("texture", texture.to_string_lossy().into_owned())
        .set("tile_px", ALCANTARA_TILE)
        .set("tint", serde_json::json!(ALCANTARA_TINT));
    for side in [-1.0_f32, 1.0] {
        let name = if side < 0.0 { "shoulder_l" } else { "shoulder_r" };
        s.add(Part::extrude(
            name,
            shoulder_outline(side),
            SHOULDER_Z,
            SHOULDER_THICK,
            SHOULDER_BEVEL,
            suede.clone(),
        ));
    }
    let [bx, by, bw, bh, br] = BAR;
    s.add(Part::extrude(
        "bar",
        Outline::rrect(bx, by, bw, bh, br, 10),
        0.0,
        BAR_THICK,
        BAR_BEVEL,
        mat::carbon(TOW),
    ));
    let cup = mat::matte([0.006, 0.006, 0.007]).named("amg_one_cup");
    // Frosted, nearly flush lenses, pale grey when off (22C0211_054 at 4x).
    let lens = mat::led_cap([0.42, 0.43, 0.45], 0.0).rough(0.35).named("amg_one_lens");
    for i in 0..LEDS {
        let at = led_centre(i);
        s.add(Part::ring(
            &format!("cup_{i:02}"),
            at,
            BAR_THICK - 1.0,
            LED_R,
            CUP_R,
            1.5,
            cup.clone(),
        ));
        s.add(Part::dome(
            &format!("lens_{i:02}"),
            at,
            LENS_Z,
            LED_R,
            LED_DOME,
            1.0,
            [lens.clone(), cup.clone()],
        ));
    }
    s
}

/// One shoulder of the yoke (`side` −1 left, +1 right): from under the bar's end it rises in a
/// curve to the grip's top edge and runs out past the frame's side and floor.
fn shoulder_outline(side: f32) -> Outline {
    let cubic = |p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], t: f32| {
        let u = 1.0 - t;
        [
            u * u * u * p0[0] + 3.0 * u * u * t * p1[0] + 3.0 * u * t * t * p2[0] + t * t * t * p3[0],
            u * u * u * p0[1] + 3.0 * u * u * t * p1[1] + 3.0 * u * t * t * p2[1] + t * t * t * p3[1],
        ]
    };
    let mut pts: Vec<[f32; 2]> = Vec::new();
    for k in 0..=12 {
        let t = k as f32 / 12.0;
        pts.push(cubic([396.0, 182.0], [450.0, 180.0], [470.0, 150.0], [520.0, 146.0], t));
    }
    // The top runs out to the grip's rounded end, which turns down and back inside the plate's
    // frame (x 660, y 240), so the shoulder ends in a curve, never in the frame's straight cut.
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        pts.push(cubic([520.0, 146.0], [590.0, 141.0], [640.0, 146.0], [648.0, 182.0], t));
    }
    for k in 1..=8 {
        let t = k as f32 / 8.0;
        pts.push(cubic([648.0, 182.0], [652.0, 215.0], [640.0, 236.0], [606.0, 237.0], t));
    }
    pts.push([396.0, 237.0]);
    let pts: Vec<[f32; 2]> = pts.into_iter().map(|[x, y]| [x * side, y]).collect();
    let mut o = Outline { points: pts };
    // The hero library's outlines run counter-clockwise; mirroring flips the turn.
    let reference = Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area().signum();
    if o.area().signum() != reference {
        o.points.reverse();
    }
    o
}

/// The 95th percentile of the covered pixels' relative luminance (linear), as a guard on the
/// static cap.
fn luminance_p95(im: &img::Img) -> f32 {
    let mut v: Vec<f32> = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let a = if im.c > 3 { im.get(x, y, 3) } else { 1.0 };
            if a > 0.5 {
                // `img::luma` decodes the sRGB values itself.
                let ch = |c: usize| im.get(x, y, c.min(im.c - 1));
                v.push(img::luma(ch(0), ch(1), ch(2)));
            }
        }
    }
    if v.is_empty() {
        return 0.0;
    }
    let at = ((v.len() - 1) as f32 * 0.95) as usize;
    *v.select_nth_unstable_by(at, f32::total_cmp).1
}

/// Copies `path` into `dir`.
fn copy_into(dir: &Path, path: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let dest = dir.join(file_name(path));
    std::fs::copy(path, &dest).map_err(|e| io_err(&dest, e))?;
    Ok(())
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_stays_inside_the_cockpit_envelope() {
        let [x0, y0, x1, y1] = FRAME;
        assert!(x0 >= -720.0 && x1 <= 720.0 && y0 >= -320.0 && y1 <= 240.0);
        let [bx, by, bw, bh, _] = BAR;
        assert!(bx - bw / 2.0 >= x0 && bx + bw / 2.0 <= x1 && by - bh / 2.0 >= y0 && by + bh / 2.0 <= y1);
    }

    #[test]
    fn the_frame_and_the_lens_row_are_the_clusters() {
        // crates/fh6-clusters/src/clusters/amg_one_f1/mod.rs asserts the same numbers for its
        // `BAR_FRAME` and lens row, so a change on either side fails a test.
        assert_eq!(FRAME, [-660.0, 126.0, 660.0, 240.0]);
        assert_eq!((LED_X0, LED_PITCH, LED_Y, LED_R), (-275.0, 50.0, 208.0, 17.0));
    }

    #[test]
    fn the_twelve_lenses_sit_centred_on_the_bar() {
        let first = led_centre(0)[0];
        let last = led_centre(LEDS - 1)[0];
        assert!((first + last).abs() < 1e-3, "symmetric about x 0");
        assert!(first - CUP_R > BAR[0] - BAR[2] / 2.0 + BAR[4]);
        const _: () = assert!(LED_PITCH > 2.0 * CUP_R, "cups do not touch");
    }

    #[test]
    fn the_lenses_stand_just_proud_of_the_bar() {
        let top = LENS_Z + LED_DOME;
        const _: () = assert!(LENS_Z + LED_DOME > BAR_THICK, "a lens below the face is hidden");
        assert!(top - BAR_THICK <= 3.0, "nearly flush: {top}");
    }

    #[test]
    fn the_shoulders_end_inside_the_frame() {
        let [x0, y0, x1, y1] = FRAME;
        for side in [-1.0, 1.0] {
            for [x, y] in shoulder_outline(side).points {
                assert!(x > x0 && x < x1 && y > y0 && y < y1, "({x}, {y})");
            }
        }
    }

    #[test]
    fn the_shoulders_turn_like_the_libraries_outlines() {
        let reference = Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area().signum();
        for side in [-1.0, 1.0] {
            assert_eq!(shoulder_outline(side).area().signum(), reference);
        }
    }

    #[test]
    fn the_texture_prompt_names_only_the_material() {
        let p = ALCANTARA.prompt.to_lowercase();
        for word in ["gauge", "dial", "speedometer", "tachometer", "cluster", "number"] {
            assert!(!p.contains(word), "{word}");
        }
    }
}
