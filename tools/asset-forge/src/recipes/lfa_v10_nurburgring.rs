//! LfaV10Nurburgring's bespoke assets (`assets/clusters/lfa_v10_nurburgring/`, ledger
//! `assets/clusters/lfa_v10_nurburgring/ASSETS.md`): the hardware of the Lexus LFA's meter, after
//! board v3.2 (`D:\FH6\dashes\lfa_v10_nurburgring\boards\v3_2\`, R0 PASS on 2026-12-16).
//!
//! The real meter is a TFT behind a motor-driven satin-titanium ring. The ring has 12 through-slots
//! at 30°; the screen's light shows through them, and the dash lights them as its rev stages
//! (REV-LIMITER-SPEC change row: "Light the ring's 12 through-slots"). So the slots must be real
//! holes in the sprite: the cluster draws the slot light under the ring, and the ring's alpha lets
//! it through.
//!
//! Order (ComfyUI first, Blender last):
//! - **Paper grain (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of a matte white
//!   printed dial face, made neutral (luminance only, a fixed mean and a small spread). The
//!   cluster's white SPORT face is one constant level (Lead · Design's terms: ≤ 0.75, no rpm
//!   lift). The grain modulates that level by a few percent at a 1024 px tile, so the face reads
//!   as a printed surface and not as a flat fill. Its runtime copy is the neutral grain
//!   box-filtered to 1024 px.
//! - **Ring (Blender, Cycles):** the 480 px ring (r 216 to 240, 7 px tall) as one explicit mesh
//!   ([`slotted_ring`]):
//!   - a spun-titanium top;
//!   - polished inner and outer chamfers;
//!   - dark walls;
//!   - 12 radial through-slots, 6 px wide from r 223 to 235, the first at 12 o'clock.
//!
//!   It is rendered orthographic at 2 px per 4K px at the hero rig's rest key and its two swing
//!   keys, then box-filtered to 1:1 (496 px square, the prebuild ring's frame).
//!
//!   The cluster levels the ring to its static cap (≤ 0.20 relative luminance, RL18) when it draws
//!   it; the sprite keeps the metal's full range so the levelling has detail to work with.
//! - **The red bath and the limiter lamp** have no asset. They are light on the TFT, drawn by the
//!   kit procedurally: the bath is a radial gradient over the face annulus, and the lamp is one
//!   arc on the outer band track.
//!
//! `cargo run --release -p asset-forge -- --masters lfa_v10_nurburgring build --set lfa_v10_nurburgring`
//! (hold the local GPU lock). The SDXL texture is cached by its fingerprint and the Blender scene
//! by its own, so a rebuild with nothing changed uses no GPU. Not rendered until Lead · Design
//! passes board v3.2.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::SWING;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Rendered, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/lfa_v10_nurburgring";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "lfa_v10_nurburgring";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of the ring.
const RING_SAMPLES: u32 = 256;

/// The ring's inner radius (px): the face edge sits under its lip (board v3.2 `RF` 216).
pub const RING_IN: f32 = 216.0;
/// The ring's outer radius (px): Ø480, as the brief and the prebuild ring.
pub const RING_OUT: f32 = 240.0;
/// The ring's height above the screen (px).
pub const RING_H: f32 = 7.0;
/// The inner and outer chamfers (px, 45°).
pub const CHAMFER: f32 = 1.5;
/// Number of through-slots, the first at 12 o'clock, then every 30° clockwise.
pub const SLOTS: usize = 12;
/// A slot's inner and outer ends (px from the centre), as board v3.2 draws them (`RI + 5`, `RO - 5`).
pub const SLOT_R0: f32 = 223.0;
/// See [`SLOT_R0`].
pub const SLOT_R1: f32 = 235.0;
/// A slot's half width (px): 6 px wide with parallel sides.
pub const SLOT_HALF: f32 = 3.0;
/// Angular steps of the ring's top between two slots (one step is 1°).
const STEPS: usize = 28;
/// Empty margin round the ring in its sprite (px).
const MARGIN: f32 = 8.0;

/// Material slots of the ring mesh.
const TOP: u8 = 0;
const CHAMFERS: u8 = 1;
const WALLS: u8 = 2;

/// The ring's spun top: titanium, a little rougher than the prebuild swatch so the satin finish
/// reads as satin at 1:1 and not as a mirror.
const TOP_ROUGH: f32 = 0.32;

/// The paper grain (ComfyUI).
const PAPER_GRAIN: Recipe = Recipe {
    name: "lfa_v10_nurburgring_paper_grain",
    prompt: "extreme macro photograph of a matte white printed instrument dial face, very fine uniform \
             satin paper micro grain with faint soft fibres, a completely flat evenly lit surface \
             filling the frame, top-down, seamless texture",
    negative: "glossy, reflections, scratches, dust, stains, numbers, letters, ticks, gradient, \
               colour cast, pattern, weave, wood",
    seed: 61_090_216,
};
/// Size of the SDXL master (px).
const GRAIN_SIZE: usize = 4096;
/// Size of the runtime tile (px): the master box-filtered by 4.
const GRAIN_RUNTIME: usize = 1024;
/// One standard deviation of the neutral grain round its mid-grey mean (sRGB-encoded units): the
/// cluster maps it to a few percent of the face's level, so it reads as paper and never as a
/// pattern or a flicker under the orbit.
const GRAIN_SPREAD: f32 = 0.04;
/// The window (radius, texture px) over which the grain's mean and spread are evened out.
const GRAIN_WINDOW: usize = 48;
/// Version of the grain normalisation, part of the neutral grain's file name.
const GRAIN_NORMALISE: &[u8] = b"lfa_v10_nurburgring neutral paper grain v1";

/// Builds the paper grain and the ring, writes the runtime files and the cluster's ledger, and
/// writes the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("lfa_v10_nurburgring")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the paper grain, made neutral, and its runtime tile.
    let sdxl = texture::make_texture(&ctx.paths, &PAPER_GRAIN, GRAIN_SIZE, &scratch.join("textures"))?;
    let grain = neutral_grain(&sdxl, &scratch.join("textures"))?;
    masters.push((sdxl.clone(), "paper grain (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        grain.clone(),
        "paper grain made neutral (luminance only, mid-grey mean, fixed spread)".into(),
    ));
    let tile = img::box_down(&img::load(&grain)?, GRAIN_SIZE / GRAIN_RUNTIME);
    let tile_name = "paper_grain.png";
    let tile_bytes = img::save_png(&tile, &out_dir.join(tile_name), false, true)?;
    rows.push(format!(
        "| `{tile_name}` | seamless neutral paper grain (luminance only, mean mid grey, spread {GRAIN_SPREAD}) | {GRAIN_RUNTIME}x{GRAIN_RUNTIME} | {kb} KB | comfyui:lfa_v10_nurburgring::PAPER_GRAIN (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\"; img::neutral_luma window {GRAIN_WINDOW}; box-filtered by 4 | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | modulates the white SPORT face's constant level by a few percent (Face light Real and Dim). Master `{file}` |",
        kb = tile_bytes / 1024,
        seed = PAPER_GRAIN.seed,
        prompt = squash(PAPER_GRAIN.prompt),
        file = file_name(&grain),
    ));

    // 2. Blender: the slotted ring at the rest key and the two swing keys.
    let scene = ring_scene();
    let out = scene.render(&ctx.paths, &scratch.join("ring"))?;
    let (w, h) = scene.frame.resolution();
    let k = MASTER_SCALE.round().max(1.0) as u32;
    for (i, beauty) in out.beauty.iter().enumerate() {
        let name = format!("ring_{i}.png");
        let bytes = runtime_png(beauty, &out_dir.join(&name))?;
        rows.push(format!(
            "| `{name}` | the satin-titanium ring with 12 through-slots (alpha 0 in the slots); key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (lfa_v10_nurburgring::ring, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn over the face and the slot light, levelled to the static cap; the cluster cross-fades the keys with the virtual light. Master `ring/{master}` |",
            az = key_azimuth(&scene, i),
            rw = w / k,
            rh = h / k,
            kb = bytes / 1024,
            samples = scene.samples,
            master = file_name(beauty),
        ));
        masters.push((beauty.clone(), format!("ring, key {}°", key_azimuth(&scene, i))));
    }
    note_data_masters("ring", &out, &mut masters);

    // 3. Previews beside the masters (the masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // 4. The cluster's own ledger.
    let mut md = String::from(
        "# LfaV10Nurburgring assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters lfa_v10_nurburgring build --set lfa_v10_nurburgring` (recipe `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs`, hero library `tools/asset-forge/src/hero/`). The red bath and the limiter lamp are drawn procedurally by the cluster; it draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/lfa_v10_nurburgring/`)\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The ring's scene: the slotted ring at the origin, beauty at the rest key and the swing keys.
fn ring_scene() -> Scene {
    let side = 2.0 * (RING_OUT + MARGIN);
    let mut s = Scene::new(
        "lfa_v10_nurburgring_ring",
        Frame::square(0.0, 0.0, side).scaled(MASTER_SCALE),
    );
    s.samples = RING_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: false,
        rmh: false,
        emission: false,
    };
    s.add(Part::mesh("ring", [0.0, 0.0], 0.0, slotted_ring(), ring_mats()));
    s
}

/// The ring's materials, by slot: spun titanium top, polished chamfers, dark walls.
fn ring_mats() -> Vec<Mat> {
    vec![
        mat::spun(metal::TITANIUM).rough(TOP_ROUGH).named("lfa_ring_top"),
        mat::polished(metal::TITANIUM).named("lfa_ring_chamfer"),
        mat::matte([0.012, 0.012, 0.013]).named("lfa_ring_wall"),
    ]
}

/// The clockwise angle (degrees from 12 o'clock) of slot `k`.
#[must_use]
pub fn slot_angle(k: usize) -> f32 {
    (k % SLOTS) as f32 * 360.0 / SLOTS as f32
}

/// A point at radius `r` along the direction `deg` (clockwise from 12 o'clock), offset `side` px
/// at right angles to it (positive = clockwise), in screen px (y down).
fn at(r: f32, deg: f32, side: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    // Along: (s, -c). Clockwise normal: (c, s).
    [r * s + side * c, -r * c + side * s]
}

/// One column of the ring's top: either a plain direction, or one side of a slot (a line parallel
/// to the slot's centre line, so the slot has parallel sides).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Column {
    Polar(f32),
    SlotSide { k: usize, side: f32 },
}

impl Column {
    fn point(self, r: f32) -> [f32; 2] {
        match self {
            Column::Polar(deg) => at(r, deg, 0.0),
            Column::SlotSide { k, side } => {
                // Stay on the circle of radius r: the along distance shrinks a little with the offset.
                let along = (r * r - side * side).max(0.0).sqrt();
                at(along, slot_angle(k), side)
            }
        }
    }
}

/// The columns all the way round, clockwise from slot 0's left side.
fn columns() -> Vec<Column> {
    let step = 360.0 / SLOTS as f32;
    let mut cols = Vec::with_capacity(SLOTS * (STEPS + 1));
    for k in 0..SLOTS {
        cols.push(Column::SlotSide { k, side: -SLOT_HALF });
        cols.push(Column::SlotSide { k, side: SLOT_HALF });
        // Plain columns strictly between this slot's right side and the next slot's left side.
        let a0 = slot_angle(k);
        for j in 1..STEPS {
            cols.push(Column::Polar(a0 + step * j as f32 / STEPS as f32));
        }
    }
    cols
}

/// The ring as one mesh (local px round its centre, y down the screen, z up): a spun top with
/// 12 radial through-slots, inner and outer 45° chamfers, the inner and outer walls down to the
/// screen, and each slot's four walls. Slot 0 is at 12 o'clock. There is no floor, so the slots
/// are open: in the render they are transparent.
#[must_use]
pub fn slotted_ring() -> Mesh {
    // Radii of the top's rows, inside out: chamfer top edges and the slots' ends.
    let rows = [RING_IN + CHAMFER, SLOT_R0, SLOT_R1, RING_OUT - CHAMFER];
    let cols = columns();
    let n = cols.len();
    let mut m = Mesh {
        verts: Vec::new(),
        faces: Vec::new(),
        mats: Vec::new(),
        smooth: false,
    };
    // Vertex rings: index [ring][column].
    // 0: inner wall foot (r_in, z 0); 1: inner chamfer foot (r_in, z h - c);
    // 2..=5: the top rows at z h; 6: outer chamfer foot (r_out, z h - c); 7: outer wall foot (r_out, z 0).
    let mut ring_ix: Vec<Vec<u32>> = Vec::new();
    let add_ring = |m: &mut Mesh, r: f32, z: f32| -> Vec<u32> { cols.iter().map(|c| push(m, c.point(r), z)).collect() };
    ring_ix.push(add_ring(&mut m, RING_IN, 0.0));
    ring_ix.push(add_ring(&mut m, RING_IN, RING_H - CHAMFER));
    for r in rows {
        ring_ix.push(add_ring(&mut m, r, RING_H));
    }
    ring_ix.push(add_ring(&mut m, RING_OUT, RING_H - CHAMFER));
    ring_ix.push(add_ring(&mut m, RING_OUT, 0.0));

    let is_slot_gap = |i: usize| matches!(cols[i], Column::SlotSide { side, .. } if side < 0.0);
    for i in 0..n {
        let j = (i + 1) % n;
        // Bands inside out: inner wall, inner chamfer, three top bands, outer chamfer, outer wall.
        for (band, mat) in [
            (0usize, WALLS),
            (1, CHAMFERS),
            (2, TOP),
            (3, TOP),
            (4, TOP),
            (5, CHAMFERS),
            (6, WALLS),
        ] {
            // The middle top band (rows SLOT_R0..SLOT_R1) is open across a slot.
            if band == 3 && is_slot_gap(i) {
                continue;
            }
            let (a, b) = (&ring_ix[band], &ring_ix[band + 1]);
            m.faces.push(vec![a[i], a[j], b[j], b[i]]);
            m.mats.push(mat);
        }
    }
    // Each slot's four walls, from the top (z h) down to the screen (z 0).
    for k in 0..SLOTS {
        let l = Column::SlotSide { k, side: -SLOT_HALF };
        let r = Column::SlotSide { k, side: SLOT_HALF };
        let corners = [l.point(SLOT_R0), r.point(SLOT_R0), r.point(SLOT_R1), l.point(SLOT_R1)];
        for e in 0..4 {
            let (p, q) = (corners[e], corners[(e + 1) % 4]);
            let a = push(&mut m, p, RING_H);
            let b = push(&mut m, q, RING_H);
            let c = push(&mut m, q, 0.0);
            let d = push(&mut m, p, 0.0);
            m.faces.push(vec![a, b, c, d]);
            m.mats.push(WALLS);
        }
    }
    m
}

/// Adds a vertex and returns its index.
fn push(m: &mut Mesh, p: [f32; 2], z: f32) -> u32 {
    m.verts.push([p[0], p[1], z]);
    (m.verts.len() - 1) as u32
}

/// The key azimuth (degrees) of beauty pass `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// Box-filters a master beauty to 1 px per 4K px and writes it as an optimised 8-bit sRGB PNG.
fn runtime_png(master: &Path, out: &Path) -> Result<u64> {
    let src = img::load(master)?;
    let small = img::box_down(&src, MASTER_SCALE.round().max(1.0) as usize);
    img::save_png(&small, out, false, true)
}

/// A neutral copy of the SDXL grain in `dir` ([`img::neutral_luma`]), named by a fingerprint of
/// the source and of these settings.
fn neutral_grain(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[
        &bytes,
        GRAIN_NORMALISE,
        &GRAIN_SPREAD.to_le_bytes(),
        &GRAIN_WINDOW.to_le_bytes(),
    ]);
    let out = dir.join(format!("lfa_v10_nurburgring_paper_grain_neutral_{}.png", &fp[..12]));
    if out.is_file() {
        return Ok(out);
    }
    let flat = img::neutral_luma(&img::load(src)?, GRAIN_WINDOW, GRAIN_SPREAD);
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

    /// Area of a polygon's projection on the screen (px²), by the shoelace formula.
    fn projected_area(m: &Mesh, f: &[u32]) -> f32 {
        let mut a = 0.0;
        for i in 0..f.len() {
            let p = m.verts[f[i] as usize];
            let q = m.verts[f[(i + 1) % f.len()] as usize];
            a += p[0] * q[1] - q[0] * p[1];
        }
        (a * 0.5).abs()
    }

    /// Whether the screen point `pt` lies inside the projection of a convex quad.
    fn inside(m: &Mesh, f: &[u32], pt: [f32; 2]) -> bool {
        let mut sign = 0.0_f32;
        for i in 0..f.len() {
            let p = m.verts[f[i] as usize];
            let q = m.verts[f[(i + 1) % f.len()] as usize];
            let cross = (q[0] - p[0]) * (pt[1] - p[1]) - (q[1] - p[1]) * (pt[0] - p[0]);
            if cross.abs() < 1e-6 {
                continue;
            }
            if sign == 0.0 {
                sign = cross.signum();
            } else if cross.signum() != sign {
                return false;
            }
        }
        true
    }

    #[test]
    fn the_ring_is_open_at_each_slot_and_closed_between_them() {
        let m = slotted_ring();
        let tops: Vec<&Vec<u32>> = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, &mat)| mat == TOP)
            .map(|(f, _)| f)
            .collect();
        let mid = 0.5 * (SLOT_R0 + SLOT_R1);
        for k in 0..SLOTS {
            // The slot's centre is a hole in the top.
            let c = at(mid, slot_angle(k), 0.0);
            assert!(!tops.iter().any(|f| inside(&m, f, c)), "slot {k} is covered");
            // Half way to the next slot the top is solid.
            let between = at(mid, slot_angle(k) + 15.0, 0.0);
            assert!(
                tops.iter().any(|f| inside(&m, f, between)),
                "the top is open after slot {k}"
            );
            // Just inside and outside the slot's ends the top is solid (the slots do not cut the rims).
            for r in [SLOT_R0 - 2.0, SLOT_R1 + 2.0] {
                assert!(
                    tops.iter().any(|f| inside(&m, f, at(r, slot_angle(k), 0.0))),
                    "slot {k} cuts the rim at r {r}"
                );
            }
        }
    }

    #[test]
    fn slot_zero_is_at_twelve_and_the_slots_run_clockwise() {
        let p = at(229.0, slot_angle(0), 0.0);
        assert!(p[0].abs() < 1e-3 && p[1] < -228.0, "slot 0 at {p:?}");
        let q = at(229.0, slot_angle(3), 0.0);
        assert!(q[0] > 228.0 && q[1].abs() < 1e-2, "slot 3 (three o'clock) at {q:?}");
    }

    #[test]
    fn the_top_covers_the_annulus_less_the_twelve_slots() {
        let m = slotted_ring();
        let top: f32 = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, &mat)| mat == TOP)
            .map(|(f, _)| projected_area(&m, f))
            .sum();
        let r0 = RING_IN + CHAMFER;
        let r1 = RING_OUT - CHAMFER;
        let annulus = std::f32::consts::PI * (r1 * r1 - r0 * r0);
        let slots = SLOTS as f32 * (2.0 * SLOT_HALF) * (SLOT_R1 - SLOT_R0);
        // Straight chords lose a little area against the true circles (1° steps): under 0.5 %.
        let want = annulus - slots;
        assert!((top - want).abs() / want < 0.005, "top {top} px² against {want} px²");
    }

    #[test]
    fn every_vertex_is_inside_the_ring_and_every_slot_has_four_walls() {
        let m = slotted_ring();
        for v in &m.verts {
            let r = v[0].hypot(v[1]);
            assert!((RING_IN - 1e-2..=RING_OUT + 1e-2).contains(&r), "vertex at r {r}");
            assert!(v[2] >= 0.0 && v[2] <= RING_H + 1e-4);
        }
        assert_eq!(m.faces.len(), m.mats.len());
        // Every polygon is a quad with four distinct vertices.
        assert!(m
            .faces
            .iter()
            .all(|f| f.len() == 4 && f[0] != f[1] && f[1] != f[2] && f[2] != f[3]));
        // Slot walls: four per slot, all reaching the screen.
        let mut deep_walls = 0;
        for (f, &mat) in m.faces.iter().zip(&m.mats) {
            if mat != WALLS {
                continue;
            }
            let rs: Vec<f32> = f
                .iter()
                .map(|&i| m.verts[i as usize][0].hypot(m.verts[i as usize][1]))
                .collect();
            if rs.iter().all(|&r| r > RING_IN + 1.0 && r < RING_OUT - 1.0) {
                deep_walls += 1;
            }
        }
        assert_eq!(deep_walls, 4 * SLOTS);
    }

    #[test]
    fn the_sprite_is_the_prebuild_rings_frame_in_whole_pixels() {
        let scene = ring_scene();
        let (w, h) = scene.frame.resolution();
        assert_eq!((w, h), (992, 992), "a 496 px square at 2 px per 4K px");
        assert_eq!(scene.parts.len(), 1);
    }

    #[test]
    fn the_paper_grain_runtime_tile_is_a_whole_fraction_of_the_master() {
        assert_eq!(GRAIN_SIZE % GRAIN_RUNTIME, 0);
        const { assert!(GRAIN_SPREAD > 0.0 && GRAIN_SPREAD < 0.08) };
    }
}
