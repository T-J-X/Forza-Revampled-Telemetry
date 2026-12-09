//! SolarisWarpCore bespoke assets (`assets/clusters/solaris_warp_core/`), set `solaris_warp_core`:
//! the brushed-titanium coil hardware of the twin plasma columns, rendered in Blender.
//!
//! The board (round 4) draws each column as 110 px wide hoops seen slightly from above, with the
//! plasma between the back and the front half of each hoop. So the hoop is two sprites (back,
//! front) the dash composites round its plasma, and the end winding is one sprite of three turns.
//!
//! `cargo run --release -p asset-forge -- --lane local --masters solaris_warp_core build --set solaris_warp_core`
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::f32::consts::{PI, TAU};
use std::fmt::Write as _;
use std::path::PathBuf;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/solaris_warp_core";
/// This dash's folder name inside the masters folder.
const MASTERS_SUB: &str = "solaris_warp_core";
/// Image px per 4K px of every render; the runtime files are box-filtered back to 1:1.
const MASTER_SCALE: f32 = 4.0;
/// Radius of the hoop's centre line (4K px): 110 px overall with the tube.
const RING_R: f32 = 49.0;
/// Radius of the titanium bar the hoop is turned from (4K px).
const TUBE_R: f32 = 5.5;
/// Tilt toward the camera (degrees): shows the hoop as the board's flat ellipse.
const TILT_DEG: f32 = 6.0;
/// Light power: the coils are static, so they stay under the 0.20 luminance cap.
const POWER: f32 = 0.40;
/// Pitch between the three turns of an end winding (4K px).
const TURN_PITCH: f32 = 10.0;
/// Segments round the ring and round the bar.
const SEG_U: usize = 192;
const SEG_V: usize = 32;

/// A torus arc from `from` to `to` (radians round the ring; 0..π is the half nearest the camera),
/// its ring lying flat and tilted [`TILT_DEG`] toward the camera, centred `dy` px down screen.
fn ring_arc(from: f32, to: f32, dy: f32) -> Mesh {
    let (sin_t, cos_t) = TILT_DEG.to_radians().sin_cos();
    let nu = (((to - from) / TAU) * SEG_U as f32).round().max(2.0) as usize;
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..=nu {
        let u = from + (to - from) * i as f32 / nu as f32;
        for j in 0..SEG_V {
            let v = TAU * j as f32 / SEG_V as f32;
            let radial = RING_R + TUBE_R * v.cos();
            let (x, y, z) = (radial * u.cos(), TUBE_R * v.sin(), radial * u.sin());
            m.verts
                .push([x, y * cos_t + z * sin_t + dy, z * cos_t - y * sin_t + RING_R + TUBE_R]);
        }
    }
    for i in 0..nu {
        for j in 0..SEG_V {
            let a = (i * SEG_V + j) as u32;
            let b = (i * SEG_V + (j + 1) % SEG_V) as u32;
            let c = ((i + 1) * SEG_V + (j + 1) % SEG_V) as u32;
            let d = ((i + 1) * SEG_V + j) as u32;
            m.faces.push(vec![a, b, c, d]);
            m.mats.push(0);
        }
    }
    m
}

/// A sprite scene of `h` px height holding the given arcs, centred on the column's axis.
fn sprite(name: &str, h: f32, arcs: &[(f32, f32, f32)]) -> Scene {
    let frame = Frame::rect(-64.0, -h * 0.5, 128.0, h).scaled(MASTER_SCALE);
    let mut s = Scene::new(name, frame);
    s.rig = s.rig.clone().power(POWER);
    s.samples = 192;
    s.passes = Passes::BEAUTY;
    for (i, &(from, to, dy)) in arcs.iter().enumerate() {
        s.add(Part::mesh(
            &format!("{name}_{i}"),
            [0.0, 0.0],
            0.0,
            ring_arc(from, to, dy),
            vec![mat::brushed(mat::metal::TITANIUM).named("brushed_titanium")],
        ));
    }
    s
}

/// The three sprites: stem, scene and what each is.
fn jobs() -> [(&'static str, Scene, &'static str); 3] {
    [
        (
            "hoop_back",
            sprite("solaris_hoop_back", 32.0, &[(PI, TAU, 0.0)]),
            "far half of a coil hoop, drawn behind the plasma",
        ),
        (
            "hoop_front",
            sprite("solaris_hoop_front", 32.0, &[(0.0, PI, 0.0)]),
            "near half of a coil hoop, drawn over the plasma",
        ),
        (
            "end_winding",
            sprite(
                "solaris_end_winding",
                52.0,
                &[(0.0, TAU, -TURN_PITCH), (0.0, TAU, 0.0), (0.0, TAU, TURN_PITCH)],
            ),
            "end cap of a column: three tight turns of the same bar",
        ),
    ]
}

/// Renders the coil sprites, writes the runtime files, their previews and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("solaris_warp_core")?;
    let mut masters: Vec<(PathBuf, String)> = Vec::new();
    let mut md = String::from(
        "# SolarisWarpCore assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane local --masters solaris_warp_core build --set solaris_warp_core` (recipe `tools/asset-forge/src/recipes/solaris_warp_core.rs`).\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );
    for (stem, scene, what) in &jobs() {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let small = img::box_down(&img::load(beauty)?, k as usize);
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let _ = writeln!(
                md,
                "| `{name}` | {}x{} | {bytes} | blender:hero (solaris_warp_core::{stem}, Cycles {} samples) | MIT (asset-forge) | {what} |",
                w / k,
                h / k,
                scene.samples,
            );
            masters.push((beauty.clone(), (*what).to_string()));
        }
    }
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;
    let _ = writeln!(md, "\n{previews} preview(s) written beside the masters.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", masters.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_half_is_nearer_the_camera_than_the_back_half() {
        let mean_z = |m: &Mesh| m.verts.iter().map(|v| v[2]).sum::<f32>() / m.verts.len() as f32;
        assert!(mean_z(&ring_arc(0.0, PI, 0.0)) > mean_z(&ring_arc(PI, TAU, 0.0)));
    }

    #[test]
    fn a_hoop_spans_the_boards_110_px_and_every_face_has_a_material() {
        let m = ring_arc(0.0, TAU, 0.0);
        let max_x = m.verts.iter().map(|v| v[0]).fold(f32::MIN, f32::max);
        assert!((max_x * 2.0 - 109.0).abs() < 1.0);
        assert_eq!(m.faces.len(), m.mats.len());
    }
}
