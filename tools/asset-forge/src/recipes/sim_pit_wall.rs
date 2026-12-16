//! SimPitWall's bespoke assets (`assets/clusters/sim_pit_wall/`, ledger
//! `assets/clusters/sim_pit_wall/ASSETS.md`): the physical hardware of the pit-wall analysis
//! screen, built from the reviewed board (`D:\FH6\dashes\sim_pit_wall\boards\`, round 4, Lead ·
//! Design R0 PASS on 2026-12-16; generator `src\r4\simpitwall_board_r4.mjs.txt`).
//!
//! Order (texture first, Blender last; AGENTS.md rule 14):
//! - **Anti-glare grain (computed):** the dash's pre-build kit item `antiglare_matte_grain`
//!   (`prebuild::surf::Surf::Antiglare`, seed 160001: Worley soft bumps over a low swell), its
//!   height made neutral (a fixed mean and spread) before Blender reads it. It varies the panes'
//!   roughness and gives them a faint bump, so the plot glass reads as etched anti-glare and not
//!   as a flat CG fill (Asset check A11). It replaces an SDXL macro: two ComfyUI seeds (650401,
//!   650402, 2026-12-16) both came back with the seam repaint's 2x2 cross, a dot grid or crack
//!   streaks, which showed at 8x over the panes as a straight line every repeat, the failure
//!   `prebuild/surf.rs` was written for (batch 2 review, 2026-11-28). The computed grain tiles
//!   exactly and has no AI artefact.
//! - **Plate (Blender, Cycles):** every static part in one plate registered to the cockpit
//!   envelope (local px round the anchor (1920, 1835)): the two plot panes of etched black glass
//!   (the rev trace's power plot and the g-g square), each in a 2 px anodised frame edge that
//!   stands proud of the glass, and the channel table's 2 px anodised header rule. These are the
//!   board's `frameEdge` and `anodH` stand-ins. Everything live (the rev strip and its stages, the
//!   learned curve, the scatter, the envelope, the dot, the digits, the labels) is the cluster's
//!   vectors over it, so the rev trace stays one staged sequence from the live shift point
//!   (REV-LIMITER-SPEC RL1, RL15). No softbox stands over the panes ([`plate_rig`]), so the
//!   etched glass mirrors nothing and stays OLED black; the frame edges read by their lit
//!   shoulders. Rendered orthographic at 2 px per 4K px at the three key azimuths of [`SWING`],
//!   then box-filtered to 1:1: `plate_0.png` (−135°), `plate_1.png` (−160°), `plate_2.png`
//!   (−110°), straight alpha, frame x −720..720, y −320..240.
//!
//! `cargo run --release -p asset-forge -- --masters sim_pit_wall build --set sim_pit_wall`
//! (hold the local lane's GPU lock). The neutral grain is cached by its fingerprint and the
//! Blender scene by its own, so a rebuild with nothing changed uses no GPU. The build measures every
//! runtime plate before it writes it: a pane brighter than OLED black or a frame edge over the
//! static cap never reaches the files git keeps.
//!
//! The hero library's dielectric builder takes no image texture, so this recipe adds one material
//! builder to the hero bpy ([`BPY_MATERIALS`]: the etched glass) and renders the hero scene itself
//! ([`render`]), with the same fingerprint cache as `Scene::render` (the pattern of
//! `recipes/bosch_ddu.rs`).
use super::gt7_hood_pro::{file_name, key_azimuth, MASTER_SCALE};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Outline;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use crate::prebuild::surf::{self, Surf};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/sim_pit_wall";

/// Cycles samples of the plate.
const SAMPLES: u32 = 256;

/// The plate's frame (local px round the cockpit anchor, y down): `x, y, w, h`, the board's
/// cockpit envelope 1440 x 560 from (1200, 1515).
const PLATE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];

/// The rev trace's plot pane (board `rev`: x 1250..2590, y 1556..1646): `x, y, w, h`.
const REV_PANE: [f32; 4] = [-670.0, -279.0, 1340.0, 90.0];
/// The g-g plot pane (board `gg`: x0 1250, y0 1736, 296 square): `x, y, w, h`.
const GG_PANE: [f32; 4] = [-670.0, -99.0, 296.0, 296.0];
/// The channel table's header rule (board `tb`: x 2210..2590, 2 px at y 1766): `x, y, w, h`.
const TABLE_RULE: [f32; 4] = [290.0, -69.0, 380.0, 2.0];

/// The frame edge's width (board: a 2 px stroke centred 1 px outside the pane, so it covers the
/// 2 px just outside it), its height over the glass's top, and its round-over (under half the
/// width, so the top keeps a flat).
const EDGE_W: f32 = 2.0;
const EDGE_H: f32 = 1.6;
const EDGE_BEVEL: f32 = 0.8;
/// The glass: its thickness (its top at z 0) and its corner radius.
const GLASS_T: f32 = 1.0;
const GLASS_R: f32 = 1.0;

// Every part sits inside the plate, the edges keep a flat top (checked when the crate compiles).
const _: () = {
    assert!(REV_PANE[0] - EDGE_W > PLATE[0] && REV_PANE[0] + REV_PANE[2] + EDGE_W < PLATE[0] + PLATE[2]);
    assert!(REV_PANE[1] - EDGE_W > PLATE[1]);
    assert!(GG_PANE[1] + GG_PANE[3] + EDGE_W < PLATE[1] + PLATE[3]);
    assert!(TABLE_RULE[0] + TABLE_RULE[2] < PLATE[0] + PLATE[2]);
    assert!(EDGE_BEVEL * 2.0 < EDGE_W);
};

/// The frame edges' finish: dark gunmetal anodising (the board's #3A3E44 to #1C1E22 under the
/// key), as the hero cookbook's `anodised` (dyed oxide, satin coat, bead grain).
const EDGE_TINT: [f32; 3] = [0.055, 0.058, 0.066];

/// The etched glass: near-black absorbing body, its roughness (anti-glare etch), what one
/// standard deviation of the neutral grain does to the roughness, its IOR, and the faint bump
/// (strength, distance in px).
const GLASS_COLOR: [f32; 3] = [0.0004, 0.0004, 0.0005];
const GLASS_ROUGH: f32 = 0.10;
const GLASS_ROUGH_SD: f32 = 0.015;
const GLASS_IOR: f32 = 1.52;
const GLASS_BUMP: (f32, f32) = (0.02, 0.5);
/// One repeat of the grain on the glass (local px): its 22 px Worley cells (of 4096) come out
/// about two px across, as a real anti-glare etch seen at arm's length, and its low swell
/// about 24 px.
const GLASS_TILE: f32 = 384.0;

/// The rig's power over the plate: the static plate stays dark (the dash draws the lit parts on
/// top of it).
const PLATE_LIGHT: f32 = 0.25;
/// The "wall" softbox that stands in for the hero rig's overhead sky, beside the frame and clear
/// of the panes at every swing azimuth (as `bosch_ddu`): elevation, distance and size as shares
/// of the frame's span, and power before [`PLATE_LIGHT`].
const WALL_EL: f32 = 62.0;
const WALL_DIST: f32 = 2.0;
const WALL_SIZE: f32 = 0.4;
const WALL_POWER: f32 = 1.0;

/// The brightness limits the build checks each runtime plate against (relative luminance over
/// black): the panes' 99th percentile (OLED black is sRGB 12, 0.004), and the frame edges' 95th
/// percentile and maximum (the static cap 0.20; Lead · Design's 0.35 ceiling for a glint).
const LIMIT_PANE_P99: f32 = 0.004;
const LIMIT_EDGE_P95: f32 = 0.2;
const LIMIT_EDGE_MAX: f32 = 0.35;
/// How far inside a pane's edge the pane measurement starts (px): clear of the frame edge's
/// anti-aliasing.
const PANE_INSET: usize = 3;

/// The grain: the kit item's surface model and seed (`prebuild/kits.rs`, `antiglare_matte_grain`).
const GRAIN: Surf = Surf::Antiglare;
const GRAIN_SEED: u32 = 160_001;
/// Size of the grain (master and the one Blender reads).
const TEXTURE_SIZE: usize = 4096;
/// One standard deviation of the neutral grain round its mid-grey mean.
const TEXTURE_SPREAD: f32 = 0.08;
/// The window (radius, texture px) over which the grain's mean and spread are evened out: a few
/// cells wide, so the low swell keeps its share.
const TEXTURE_WINDOW: usize = 96;
/// Version of the grain and its normalisation; it is part of the neutral file's name, so a change
/// here re-renders the scene that reads it.
const TEXTURE_NORMALISE: &[u8] = b"sim_pit_wall antiglare grain v1 (height, local spread)";

/// bpy added to the hero script before it builds the scene: the etched glass, which the hero
/// cookbook has no builder for. It uses the hero script's helpers (`principled`, `coords`, `M`,
/// `vec3`, `node`, `lk`, `noise`, `bump`, `setin`, `log`) and registers in `BUILDERS`.
pub const BPY_MATERIALS: &str = r#"
def mat_spw_etched(d):
    # Etched anti-glare cover glass over a near-black body: a dielectric whose roughness the
    # neutral anti-glare grain (mean 0.5, one deviation = 'spread') varies, with a faint bump, mapped
    # flat in object space (local px), one repeat per 'tile_px'.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    setin(bs, 'Base Color', d.get('color', (0.0004, 0.0004, 0.0005)))
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'IOR', float(d.get('ior', 1.52)))
    rough = float(d.get('rough', 0.34))
    tex = d.get('texture')
    if tex and os.path.isfile(tex):
        im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
        im.image = bpy.data.images.load(tex, check_existing=True)
        im.image.colorspace_settings.name = 'Non-Color'
        tile = float(d.get('tile_px', 512.0))
        lk(nt, vec3(nt, M(nt, 'DIVIDE', x, tile), M(nt, 'DIVIDE', y, tile), 0.0), im.inputs['Vector'])
        bw = node(nt, 'ShaderNodeRGBToBW')
        lk(nt, im.outputs['Color'], bw.inputs[0])
        h = bw.outputs[0]
        zs = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', h, 0.5), max(float(d.get('spread', 0.08)), 1e-3))
    else:
        log('spw_etched: texture missing, procedural etch instead', tex)
        h = noise(nt, vec3(nt, x, y, z), 1.0 / 0.8, 6.0)
        zs = M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', h, 0.5), 6.0)
    rr = M(nt, 'MULTIPLY_ADD', zs, float(d.get('rough_sd', 0.05)), rough)
    lk(nt, M(nt, 'MINIMUM', M(nt, 'MAXIMUM', rr, 0.05), 1.0), bs.inputs['Roughness'])
    bump(nt, bs, h, float(d.get('bump', 0.06)), float(d.get('bump_px', 0.5)))
    return m

BUILDERS['spw_etched'] = mat_spw_etched
"#;

/// Where [`BPY_MATERIALS`] goes in the hero script: just before it builds the materials.
const HERO_ANCHOR: &str = "sc = reset()\nfor d in P['materials']:";

/// Builds the grain and the plate, writes the runtime files and the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("sim_pit_wall")?;
    let tex_dir = scratch.join("textures");
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. The anti-glare grain: the kit's computed surface, its height made neutral so the glass's
    //    look comes from the material.
    let neutral = grain_texture(&tex_dir)?;
    masters.push((
        neutral.clone(),
        "anti-glare grain (computed, seamless 4096 px), height made neutral (mid-grey mean, fixed spread): the file Blender reads".into(),
    ));
    if let Some(m) = &ctx.paths.masters {
        copy_master(m, "computed", &neutral)?;
    }
    rows.push(format!(
        "| (no runtime file: rendered into the plate) | seamless anti-glare grain texture | {s}x{s} | master | computed: prebuild::surf {GRAIN:?} seed={GRAIN_SEED} ({model}), its height made neutral (mean 0.5, deviation {TEXTURE_SPREAD} over a {TEXTURE_WINDOW} px window) | MIT (asset-forge) | the plot panes' roughness variation and faint bump (one repeat per {GLASS_TILE} px). Master `{file}` |",
        s = TEXTURE_SIZE,
        model = surf::surface(GRAIN, 8, GRAIN_SEED).model,
        file = file_name(&neutral),
    ));

    // 2. Blender: the plate at the three key azimuths.
    let scene = plate_scene(&neutral);
    let beauty = render(&scene, &ctx.paths, &scratch.join("plate"))?;
    if beauty.len() != SWING.len() {
        return Err(tool_err(
            "sim_pit_wall",
            format!("{} plate renders, expected {}", beauty.len(), SWING.len()),
        ));
    }
    let k = MASTER_SCALE.round().max(1.0) as usize;
    for (i, master) in beauty.iter().enumerate() {
        let name = format!("plate_{i}.png");
        let small = box_filter(&img::load(master)?, k);
        // Measured before it is written (see the limits).
        let b = brightness(&small);
        if b.pane_p99 > LIMIT_PANE_P99 || b.edge_p95 > LIMIT_EDGE_P95 || b.edge_max > LIMIT_EDGE_MAX {
            return Err(tool_err(
                "sim_pit_wall",
                format!(
                    "{name}: over the static limits (pane p99 {:.4} > {LIMIT_PANE_P99}, edge p95 {:.3} > {LIMIT_EDGE_P95} or edge max {:.3} > {LIMIT_EDGE_MAX}); lower PLATE_LIGHT or raise GLASS_ROUGH",
                    b.pane_p99, b.edge_p95, b.edge_max
                ),
            ));
        }
        let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
        let az = key_azimuth(&scene, i);
        rows.push(format!(
            "| `{name}` | the pit-wall screen's static hardware: the rev plot pane ({rw} x {rh} px) and the g-g pane ({gw} x {gh} px) in etched black anti-glare glass, each in a {EDGE_W} px dark anodised frame edge {EDGE_H} px proud of the glass, and the channel table's {EDGE_W} px anodised header rule; key at {az}° (sRGB, straight alpha) | {pw}x{ph} | {kb} KB | blender:hero (sim_pit_wall::plate_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over the 1440 x 560 envelope, box-filtered to 1:1; the plate's rig (no softbox over the panes, no HDRI) at {PLATE_LIGHT} power) seed=0; pane p99 {pp:.4}, edge p95 {ep:.3}, edge max {em:.3} | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/{master}` |",
            rw = REV_PANE[2],
            rh = REV_PANE[3],
            gw = GG_PANE[2],
            gh = GG_PANE[3],
            pw = small.w,
            ph = small.h,
            kb = bytes / 1024,
            pp = b.pane_p99,
            ep = b.edge_p95,
            em = b.edge_max,
            master = file_name(master),
        ));
        masters.push((master.clone(), format!("plate, key {az}°")));
    }

    // 3. The cluster's own ledger.
    let mut md = String::from(
        "# SimPitWall assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters sim_pit_wall build --set sim_pit_wall` (recipe `tools/asset-forge/src/recipes/sim_pit_wall.rs`, hero library `tools/asset-forge/src/hero/`). The pre-built kit is in `prebuild/` (`asset-forge prebuild sim_pit_wall`). The cluster draws a procedural fallback for every file that is missing. The plates cover the cockpit envelope, x −720..720, y −320..240 in local 4K px, at 1 px per px; `plate_1` is the key at the smaller azimuth, as the runtime blends it.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\sim_pit_wall\\masters\\`, Drive as fallback)\n\nCopied by `--masters sim_pit_wall`: the Blender outputs into `hero_sim_pit_wall_plate/`, the neutral grain into `computed/`.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 1);
    Ok(())
}

/// A rounded rectangle `[x, y, w, h]` extruded `thick` px from `z`.
fn rect_part(name: &str, r: [f32; 4], corner: f32, z: f32, thick: f32, bevel: f32, m: Mat) -> Part {
    let [x, y, w, h] = r;
    Part::extrude(
        name,
        Outline::rrect(x + w * 0.5, y + h * 0.5, w, h, corner, 4),
        z,
        thick,
        bevel,
        m,
    )
}

/// The four strips of a pane's frame edge, each [`EDGE_W`] wide just outside the pane: top and
/// bottom run the full outer width, left and right fill between them.
fn frame_edges(pane: [f32; 4]) -> [[f32; 4]; 4] {
    let [x, y, w, h] = pane;
    let e = EDGE_W;
    [
        [x - e, y - e, w + 2.0 * e, e],
        [x - e, y + h, w + 2.0 * e, e],
        [x - e, y, e, h],
        [x + w, y, e, h],
    ]
}

/// The plate's rig: the hero rig's key, rim and kick, with the "wall" softbox (see [`WALL_EL`])
/// in place of its overhead sky, without its second overhead source and without the studio HDRI,
/// whose zenith the etched panes would mirror as a grey veil. Aimed at the frame's centre.
fn plate_rig() -> Rig {
    let [x, y, w, h] = PLATE;
    let span = w.max(h);
    let mut rig = Rig::hero(span, SWING[0]).at(x + w * 0.5, y + h * 0.5, 0.0);
    rig.lights.retain(|l| l.name != "sky2");
    for l in &mut rig.lights {
        if l.name == "sky" {
            *l = Light::soft("wall", l.az, WALL_EL, span * WALL_DIST, span * WALL_SIZE, WALL_POWER);
        }
    }
    rig.hdri = 0.0;
    rig.power(PLATE_LIGHT)
}

/// The etched glass material, reading the neutral grain `texture`.
fn etched_glass(texture: &Path) -> Mat {
    Mat::new("spw_etched", "spw_etched_glass")
        .color(GLASS_COLOR)
        .rough(GLASS_ROUGH)
        .set("ior", GLASS_IOR)
        .set("texture", texture.to_string_lossy().to_string())
        .set("tile_px", GLASS_TILE)
        .set("spread", TEXTURE_SPREAD)
        .set("rough_sd", GLASS_ROUGH_SD)
        .set("bump", GLASS_BUMP.0)
        .set("bump_px", GLASS_BUMP.1)
}

/// The plate scene over [`PLATE`], with the panes' glass textured by the neutral grain `texture`.
fn plate_scene(texture: &Path) -> Scene {
    let [x, y, w, h] = PLATE;
    let mut s = Scene::new("sim_pit_wall_plate", Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = plate_rig();
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let edge = mat::anodised(EDGE_TINT).named("spw_anodised_edge");
    for (pane_name, pane) in [("rev", REV_PANE), ("gg", GG_PANE)] {
        s.add(rect_part(
            &format!("{pane_name}_glass"),
            pane,
            GLASS_R,
            -GLASS_T,
            GLASS_T,
            0.2,
            etched_glass(texture),
        ));
        for (k, strip) in frame_edges(pane).into_iter().enumerate() {
            s.add(rect_part(
                &format!("{pane_name}_edge_{k}"),
                strip,
                0.0,
                -GLASS_T,
                GLASS_T + EDGE_H,
                EDGE_BEVEL,
                edge.clone(),
            ));
        }
    }
    s.add(rect_part(
        "table_rule",
        TABLE_RULE,
        0.0,
        -GLASS_T,
        GLASS_T + EDGE_H,
        EDGE_BEVEL,
        edge,
    ));
    s
}

/// The hero script with [`BPY_MATERIALS`] added before it builds the scene.
fn script() -> Result<String> {
    let hero = crate::hero::bpy::HERO;
    if hero.matches(HERO_ANCHOR).count() != 1 {
        return Err(tool_err(
            "sim_pit_wall",
            "the hero bpy changed: the point where the recipe adds its materials is gone",
        ));
    }
    Ok(hero.replacen(HERO_ANCHOR, &format!("{BPY_MATERIALS}\n{HERO_ANCHOR}"), 1))
}

/// Renders the scene's beauty passes into `out` with the hero script plus [`BPY_MATERIALS`], as
/// `Scene::render` does: skipped when the same scene was already rendered there (fingerprint of
/// the script and the parameters, which name the texture by its own fingerprint), retried once
/// after a failure. With `--masters` a cached render is copied to the masters folder too (a fresh
/// one is copied by `blender::run`). Returns the beauty files, rest key first.
fn render(scene: &Scene, paths: &Paths, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let source = script()?;
    let params = scene.to_json(out);
    let text = serde_json::to_string(&params).map_err(|e| tool_err("sim_pit_wall", e.to_string()))?;
    let fp = crate::ledger::fingerprint(&[source.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let n = if scene.passes.swing { 1 + scene.swing.len() } else { 1 };
    let beauty: Vec<PathBuf> = (0..n).map(|i| out.join(format!("beauty_{i}.png"))).collect();
    let fresh = std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) && beauty.iter().all(|p| p.is_file());
    let name = format!("hero_{}", scene.name);
    if fresh {
        println!("  {name}: cached");
        if let Some(m) = &paths.masters {
            let copied = crate::lane::sink_dir(m, &name, out)?;
            println!("  masters: {copied} file(s) from {name} copied to {}", m.display());
        }
    } else {
        println!("  blender {name}");
        if let Err(first) = crate::blender::run(paths, &name, &source, &params) {
            eprintln!("  {name}: retrying once after: {first}");
            std::thread::sleep(std::time::Duration::from_secs(20));
            crate::blender::run(paths, &name, &source, &params)?;
        }
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    Ok(beauty)
}

/// Box-filters a master (straight alpha, sRGB-encoded) by `k`: colour averaged in linear light
/// weighted by coverage, so edges keep their colour.
fn box_filter(src: &Img, k: usize) -> Img {
    let k = k.max(1);
    let (w, h) = (src.w / k, src.h / k);
    let alpha = src.c > 3;
    Img::from_fn(w, h, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = (x * k + dx, y * k + dy);
                let a = if alpha { src.get(sx, sy, 3) } else { 1.0 };
                for (ch, v) in acc.iter_mut().enumerate().take(3) {
                    *v += img::srgb_decode(src.get(sx, sy, ch.min(src.c - 1))) * a;
                }
                acc[3] += a;
            }
        }
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [
            img::srgb_encode(acc[0] * inv),
            img::srgb_encode(acc[1] * inv),
            img::srgb_encode(acc[2] * inv),
            acc[3] / (k * k) as f32,
        ]
    })
}

/// What the build measures on a runtime plate (relative luminance over black).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Brightness {
    /// The panes' 99th percentile, [`PANE_INSET`] px inside their edges.
    pane_p99: f32,
    /// The 95th percentile of every covered pixel outside the panes (the frame edges).
    edge_p95: f32,
    /// The brightest covered pixel outside the panes.
    edge_max: f32,
}

/// Measures `im`, a 1:1 plate over [`PLATE`] (straight alpha, sRGB).
fn brightness(im: &Img) -> Brightness {
    let in_pane = |px: usize, py: usize, inset: usize| {
        [REV_PANE, GG_PANE].iter().any(|p| {
            let x0 = (p[0] - PLATE[0]).round() as usize + inset;
            let y0 = (p[1] - PLATE[1]).round() as usize + inset;
            let x1 = (p[0] + p[2] - PLATE[0]).round() as usize;
            let y1 = (p[1] + p[3] - PLATE[1]).round() as usize;
            px >= x0 && py >= y0 && px + inset < x1 && py + inset < y1
        })
    };
    let mut pane = Vec::new();
    let mut edge = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let a = if im.c > 3 { im.get(x, y, 3) } else { 1.0 };
            let l = img::luma(
                im.get(x, y, 0),
                im.get(x, y, 1.min(im.c - 1)),
                im.get(x, y, 2.min(im.c - 1)),
            ) * a;
            if in_pane(x, y, PANE_INSET) {
                pane.push(l);
            } else if a > 0.5 && !in_pane(x, y, 0) {
                edge.push(l);
            }
        }
    }
    let edge_max = edge.iter().copied().fold(0.0_f32, f32::max);
    Brightness {
        pane_p99: percentile(&mut pane, 0.99),
        edge_p95: percentile(&mut edge, 0.95),
        edge_max,
    }
}

/// The `q` quantile of `v` (0 when empty).
fn percentile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)).round() as usize;
    v[i.min(v.len() - 1)]
}

/// The neutral anti-glare grain in `dir`: the kit's computed surface ([`GRAIN`], [`GRAIN_SEED`])
/// at [`TEXTURE_SIZE`], its height (its colour when it has none) with the mean at mid grey and
/// one standard deviation at [`TEXTURE_SPREAD`] (clamped at 2.5 deviations), both evened out
/// over [`TEXTURE_WINDOW`]. It is named by a fingerprint of these settings, so the Blender scene
/// re-renders when one changes, and computed only when the file is not there yet.
fn grain_texture(dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let fp = crate::ledger::fingerprint(&[
        TEXTURE_NORMALISE,
        format!("{GRAIN:?}").as_bytes(),
        &GRAIN_SEED.to_le_bytes(),
        &TEXTURE_SIZE.to_le_bytes(),
        &TEXTURE_SPREAD.to_le_bytes(),
        &TEXTURE_WINDOW.to_le_bytes(),
    ]);
    let out = dir.join(format!(
        "sim_pit_wall_antiglare_grain_neutral_{}.png",
        &fp[..12.min(fp.len())]
    ));
    if out.is_file() {
        return Ok(out);
    }
    let s = surf::surface(GRAIN, TEXTURE_SIZE, GRAIN_SEED);
    let flat = neutralise(s.height.as_ref().unwrap_or(&s.color), TEXTURE_WINDOW);
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
}

/// The luminance of `src` with its local mean moved to 0.5 and its local deviation to
/// [`TEXTURE_SPREAD`] over a `window` px radius (wrapping, as the texture tiles).
fn neutralise(src: &Img, window: usize) -> Img {
    let (w, h) = (src.w, src.h);
    let lum: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let ch = |c: usize| src.get(x, y, c.min(src.c.max(1) - 1));
            img::luma(ch(0), ch(1), ch(2))
        })
        .collect();
    let mean = box_blur_wrap(&lum, w, h, window);
    let dev: Vec<f32> = lum.iter().zip(&mean).map(|(l, m)| (l - m) * (l - m)).collect();
    let var = box_blur_wrap(&dev, w, h, window);
    Img::from_fn(w, h, 3, |x, y| {
        let i = y * w + x;
        let sd = var[i].max(0.0).sqrt().max(1e-4);
        let z = ((lum[i] - mean[i]) / sd).clamp(-2.5, 2.5);
        let v = 0.5 + z * TEXTURE_SPREAD;
        [v, v, v, 1.0]
    })
}

/// A box blur of radius `r` texels over a `w`×`h` field that wraps at its edges (running sums,
/// one pass across and one down).
fn box_blur_wrap(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let n = (2 * r + 1) as f64;
    let pass = |src: &[f32], lines: usize, len: usize, at: &dyn Fn(usize, usize) -> usize| -> Vec<f32> {
        let mut out = vec![0.0_f32; src.len()];
        if len == 0 {
            return out;
        }
        let wrap = |k: isize| k.rem_euclid(len as isize) as usize;
        for line in 0..lines {
            let mut acc: f64 = (-(r as isize)..=r as isize)
                .map(|k| f64::from(src[at(line, wrap(k))]))
                .sum();
            for i in 0..len {
                out[at(line, i)] = (acc / n) as f32;
                acc += f64::from(src[at(line, wrap(i as isize + r as isize + 1))]);
                acc -= f64::from(src[at(line, wrap(i as isize - r as isize))]);
            }
        }
        out
    };
    let across = pass(src, h, w, &|line, i| line * w + i);
    pass(&across, w, h, &|line, i| i * w + line)
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The board's cockpit anchor (frame px).
    const ANCHOR: [f32; 2] = [1920.0, 1835.0];

    #[test]
    fn the_panes_and_the_rule_sit_where_the_r4_board_draws_them() {
        // Board r4 (frame px): rev x 1250..2590, y 1556..1646; g-g 296 square at (1250, 1736);
        // table rule x 2210..2590 at y 1766, 2 px.
        let local = |x: f32, y: f32| [x - ANCHOR[0], y - ANCHOR[1]];
        assert_eq!([REV_PANE[0], REV_PANE[1]], local(1250.0, 1556.0));
        assert_eq!(
            [REV_PANE[0] + REV_PANE[2], REV_PANE[1] + REV_PANE[3]],
            local(2590.0, 1646.0)
        );
        assert_eq!([GG_PANE[0], GG_PANE[1]], local(1250.0, 1736.0));
        assert_eq!(GG_PANE[2], 296.0);
        assert_eq!(GG_PANE[3], 296.0);
        assert_eq!([TABLE_RULE[0], TABLE_RULE[1]], local(2210.0, 1766.0));
        assert_eq!(TABLE_RULE[0] + TABLE_RULE[2], 2590.0 - ANCHOR[0]);
        assert_eq!([PLATE[0], PLATE[1]], local(1200.0, 1515.0));
    }

    #[test]
    fn each_frame_edge_covers_the_two_px_just_outside_its_pane() {
        for pane in [REV_PANE, GG_PANE] {
            let [x, y, w, h] = pane;
            let e = frame_edges(pane);
            // Top and bottom span the outer width; left and right fill between them.
            assert_eq!(e[0], [x - 2.0, y - 2.0, w + 4.0, 2.0]);
            assert_eq!(e[1], [x - 2.0, y + h, w + 4.0, 2.0]);
            assert_eq!(e[2], [x - 2.0, y, 2.0, h]);
            assert_eq!(e[3], [x + w, y, 2.0, h]);
        }
    }

    #[test]
    fn the_scene_has_both_panes_their_edges_and_the_rule_and_renders_every_swing_azimuth() {
        let s = plate_scene(Path::new("etch.png"));
        let count = |prefix: &str| s.parts.iter().filter(|p| p.name.starts_with(prefix)).count();
        assert_eq!(count("rev_glass"), 1);
        assert_eq!(count("gg_glass"), 1);
        assert_eq!(count("rev_edge_"), 4);
        assert_eq!(count("gg_edge_"), 4);
        assert_eq!(count("table_rule"), 1);
        assert_eq!(s.rigs().len(), SWING.len());
        assert!(s.passes.beauty && s.passes.swing && !s.passes.emission);
        // The edges stand proud of the glass.
        let top = |name: &str| s.parts.iter().find(|p| p.name == name).map(Part::top);
        assert!(top("rev_edge_0") > top("rev_glass"));
    }

    #[test]
    fn nothing_lights_the_panes_from_overhead() {
        let r = plate_rig();
        assert_eq!(r.hdri, 0.0);
        assert!(r.lights.iter().all(|l| l.name != "sky" && l.name != "sky2"));
        assert!(r.lights.iter().any(|l| l.name == "wall"));
        // The wall softbox sits well off the zenith the panes mirror.
        const { assert!(WALL_EL < 70.0) };
    }

    #[test]
    fn the_etched_glass_is_near_black_and_reads_the_grain() {
        let m = etched_glass(Path::new("etch.png"));
        assert_eq!(m.v.get("texture").and_then(|v| v.as_str()), Some("etch.png"));
        assert!(GLASS_COLOR.iter().all(|&c| c < 0.001));
        const { assert!(GLASS_ROUGH - 2.5 * GLASS_ROUGH_SD > 0.05 && GLASS_BUMP.0 <= 0.1) };
    }

    #[test]
    fn the_hero_script_takes_the_etched_glass_builder_once() {
        let s = script().unwrap_or_default();
        assert_eq!(s.matches("BUILDERS['spw_etched']").count(), 1);
        assert_eq!(s.matches(HERO_ANCHOR).count(), 1);
    }

    #[test]
    fn the_grain_tiles_with_no_seam_and_is_the_kit_item() {
        // The pane shows the grain's edges side by side every repeat: across the wrap the step
        // between neighbours is no bigger than inside the tile (an SDXL seam repaint fails this).
        let s = surf::surface(GRAIN, 512, GRAIN_SEED);
        let g = neutralise(s.height.as_ref().unwrap_or(&s.color), 12);
        let (w, h) = (g.w, g.h);
        let step =
            |x0: usize, x1: usize| (0..h).map(|y| (g.get(x0, y, 0) - g.get(x1, y, 0)).abs()).sum::<f32>() / h as f32;
        let inside = (1..w).map(|x| step(x - 1, x)).sum::<f32>() / (w - 1) as f32;
        let across = step(w - 1, 0);
        assert!(across < inside * 1.5, "seam step {across} vs inside {inside}");
        // The same model and seed as the pre-build kit's antiglare_matte_grain.
        assert_eq!(GRAIN, Surf::Antiglare);
        assert_eq!(GRAIN_SEED, 160_001);
    }

    #[test]
    fn the_neutral_grain_has_a_mid_grey_mean_and_the_fixed_spread() {
        let src = Img::from_fn(64, 64, 3, |x, y| {
            let v = 0.2 + 0.1 * ((x * 7 + y * 13) % 5) as f32 / 4.0 + 0.3 * (x as f32 / 63.0);
            [v, v, v, 1.0]
        });
        let out = neutralise(&src, 6);
        let vals: Vec<f32> = (0..64 * 64).map(|i| out.get(i % 64, i / 64, 0)).collect();
        let mean = vals.iter().sum::<f32>() / vals.len() as f32;
        let sd = (vals.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / vals.len() as f32).sqrt();
        assert!((mean - 0.5).abs() < 0.01, "mean {mean}");
        assert!((sd - TEXTURE_SPREAD).abs() < 0.03, "sd {sd}");
    }

    #[test]
    fn the_gates_catch_a_grey_veil_on_a_pane_and_a_hot_edge() {
        let (w, h) = (PLATE[2] as usize, PLATE[3] as usize);
        let px = |p: [f32; 4]| {
            (
                (p[0] - PLATE[0]) as usize,
                (p[1] - PLATE[1]) as usize,
                (p[0] + p[2] - PLATE[0]) as usize,
                (p[1] + p[3] - PLATE[1]) as usize,
            )
        };
        let (rx0, ry0, rx1, ry1) = px(REV_PANE);
        let (gx0, gy0, gx1, gy1) = px(GG_PANE);
        let plate = |pane: f32, edge: f32| {
            Img::from_fn(w, h, 4, |x, y| {
                let inside =
                    (x >= rx0 && x < rx1 && y >= ry0 && y < ry1) || (x >= gx0 && x < gx1 && y >= gy0 && y < gy1);
                let ring = (x + 2 >= rx0 && x < rx1 + 2 && y + 2 >= ry0 && y < ry1 + 2) && !inside;
                let v = if inside { pane } else { edge };
                [v, v, v, if inside || ring { 1.0 } else { 0.0 }]
            })
        };
        // OLED black panes (sRGB 0.02) and dark edges (sRGB 0.25, about 0.05 linear) pass.
        let ok = brightness(&plate(0.02, 0.25));
        assert!(ok.pane_p99 <= LIMIT_PANE_P99 && ok.edge_p95 <= LIMIT_EDGE_P95 && ok.edge_max <= LIMIT_EDGE_MAX);
        // A grey veil on the panes (sRGB 0.2) fails.
        assert!(brightness(&plate(0.2, 0.25)).pane_p99 > LIMIT_PANE_P99);
        // A white-hot edge fails.
        assert!(brightness(&plate(0.02, 1.0)).edge_max > LIMIT_EDGE_MAX);
    }

    #[test]
    fn the_box_filter_keeps_an_opaque_colour_and_halves_half_coverage() {
        let src = Img::from_fn(4, 2, 4, |x, _| {
            if x < 2 {
                [0.5, 0.5, 0.5, 1.0]
            } else {
                [0.5, 0.5, 0.5, if x == 2 { 1.0 } else { 0.0 }]
            }
        });
        let out = box_filter(&src, 2);
        assert!((out.get(0, 0, 0) - 0.5).abs() < 0.01 && (out.get(0, 0, 3) - 1.0).abs() < 1e-6);
        assert!((out.get(1, 0, 0) - 0.5).abs() < 0.01 && (out.get(1, 0, 3) - 0.5).abs() < 1e-6);
    }
}
