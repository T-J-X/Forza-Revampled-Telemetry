//! ChronoMultiverse's bespoke assets (`assets/clusters/chrono_multiverse/`, ledger
//! `assets/clusters/chrono_multiverse/ASSETS.md`): the electromagnet hardware that holds the
//! ferrofluid crown, rendered in Blender through the hero library. The crown itself (the
//! Rosensweig spikes) is the dash's own maths at run time and is never a runtime asset.
//!
//! The sizes come from Penpot board r6.1 (page `07 · ChronoMultiverse`), which passed R0 for the
//! cockpit and the hood on 2026-12-22. A dash thread that moves the layout changes the numbers here
//! and rebuilds.
//!
//! - **The room (ComfyUI, SDXL):** a dark laboratory at night, all round the crown ([`room`]). The
//!   black liquid is a mirror, so this picture is what fills its blacks. It lights the look-dev, and
//!   the cluster reads the same map (`room.png`).
//! - **The rail (Blender, Cycles):** the curved steel rail of each view with its dark seam in the
//!   front face, seen 9.5° from above ([`crown::rail_plate`]). The cluster lights the seam and draws
//!   the liquid on it.
//! - **The core:** one wound electromagnet core seen from the front: a soft-iron rod, a phenolic
//!   bobbin with two cheeks, six separate windings of enamelled copper wire (two layers, ten turns a
//!   layer) and a soft-iron foot. It stands under both ends of the rail; the hood leaves out its two
//!   lower windings.
//! - **The gear pole piece:** the soft-iron disc the gear numeral stands on, seen 8.5° from above,
//!   so its lapped top reads as an ellipse over its wall.
//! - **The crown's look-dev** ([`crown`]): the liquid on its rail in the board's states, as masters
//!   and as the reference for the cluster's shader. Never a runtime file.
//!
//! Every plate is rendered orthographic at 4 px per 4K px at the virtual light's rest azimuth and
//! its ±25° swing, box-filtered to 1:1 and graded under the static cap ([`CAP_P95`], [`CAP_PEAK`]) in
//! each light key, so the cluster draws it with no gain of its own.
//!
//! Steel, soft iron, phenolic and enamelled copper stay procedural: they are machined or drawn, and
//! the hero library makes them (`kit-and-prebuild-reuse-gate` KPR4: ComfyUI is for organic surfaces
//! and environments).
//!
//! `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set
//! chrono_multiverse` (hold the local GPU lock); `--only room` makes just the room, `--only crown`
//! the look-dev and `--only plates` the still parts. The room and each Blender scene are cached by
//! their fingerprints, so a rebuild with nothing changed uses no GPU.
mod crown;
mod liquid;
mod room;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/chrono_multiverse";
/// This dash's folder name for the masters.
const MASTERS_SUB: &str = "chrono_multiverse";

/// Render scale (image px per 4K px); the runtime file is box-filtered to 1:1.
const SCALE: f32 = 4.0;
/// Cycles samples.
const SAMPLES: u32 = 192;
/// Segments round every revolved part.
const SEGS: usize = 96;
/// Segments round the wire's own section.
const WIRE_SEGS: usize = 10;

/// The core's frame (local px round the core's centre): x, y, w, h.
pub const CORE_FRAME: [f32; 4] = [-44.0, -140.0, 88.0, 280.0];
/// Height of the revolve axis above the dial plane, so every part stands on it.
const CORE_AXIS_Z: f32 = 44.0;
/// Soft-iron rod: radius, top (runs out of the frame into the pole face) and bottom.
const ROD_R: f32 = 22.0;
const ROD_Y: [f32; 2] = [-140.0, 124.0];
/// Bobbin cheeks: radius, thickness, and the inner faces' y.
const CHEEK_R: f32 = 37.0;
const CHEEK_T: f32 = 4.0;
const CHEEK_Y: [f32; 2] = [-114.0, 114.0];
/// Soft-iron foot: radius and its y span.
const FOOT_R: f32 = 36.0;
const FOOT_Y: [f32; 2] = [124.0, 134.0];
/// Windings: how many, the wire's diameter, turns per layer and the two layers' radii.
pub const WINDINGS: usize = 6;
const WIRE_D: f32 = 3.2;
const TURNS: usize = 10;
const LAYER_R: [f32; 2] = [ROD_R + WIRE_D * 0.5 + 0.4, ROD_R + WIRE_D * 1.5 + 0.4];

/// The pole piece's frame (local px round its centre) and its radius, height, chamfer run
/// and view elevation (degrees above the disc's plane).
pub const POLE_FRAME: [f32; 4] = [-160.0, -44.0, 320.0, 88.0];
pub const POLE_R: f32 = 150.0;
const POLE_H: f32 = 20.0;
const POLE_CHAMFER: f32 = 5.0;
const POLE_ELEV_DEG: f32 = 8.5;
/// Height of the pole piece's centre above the dial plane (keeps every vertex above it).
const POLE_Z: f32 = 170.0;

/// The rig runs far under the hero rig's power, with the sky turned down: these parts never move,
/// so they stay under the static cap while the copper still glints. Each scene has its own share,
/// set so that its brightest light key lands on [`AIM_P95`] with a grade close to 1.
const CORE_POWER: f32 = 0.19;
const POLE_POWER: f32 = 0.33;
const SKY_SHARE: f32 = 0.4;

/// The static cap (relative luminance, over the opaque pixels of one light key): the 95th
/// percentile and the brightest pixel. The build stops at a plate that breaks it.
const CAP_P95: f32 = 0.20;
const CAP_PEAK: f32 = 0.35;
/// Where the grade aims, just inside both.
const AIM_P95: f32 = 0.19;
const AIM_PEAK: f32 = 0.33;

/// The cores on the board: the x of their centres (4K screen px, cockpit).
const CORE_X: [f64; 2] = [1252.0, 2588.0];

// The windings fit between the cheeks, and the cheeks and foot inside the frame.
const _: () = {
    assert!(winding_pitch() > 0.0);
    assert!(CHEEK_R < -CORE_FRAME[0] && FOOT_R < -CORE_FRAME[0]);
    assert!(LAYER_R[1] + WIRE_D * 0.5 < CHEEK_R);
    assert!(FOOT_Y[1] < CORE_FRAME[1] + CORE_FRAME[3]);
    assert!(POLE_R < -POLE_FRAME[0]);
};

/// The height of one winding band (px).
const fn winding_band() -> f32 {
    WIRE_D * (TURNS as f32 + 0.5)
}

/// The gap between two winding bands (px).
const fn winding_pitch() -> f32 {
    let span = CHEEK_Y[1] - CHEEK_Y[0] - 4.0;
    (span - WINDINGS as f32 * winding_band()) / (WINDINGS as f32 - 1.0)
}

/// One runtime plate: its name, what it shows and its scene per light key.
struct Plate {
    stem: &'static str,
    what: &'static str,
    /// The scenes, each with the key azimuths of its beauties.
    scenes: Vec<(Scene, Vec<f32>)>,
}

/// The runtime plates.
fn plates() -> Vec<Plate> {
    // The hero rig turns its own lamps; the crown's studio is turned by hand.
    let swung = |scene: Scene| vec![(scene, SWING.to_vec())];
    let turned = |hood: bool| {
        SWING
            .iter()
            .map(|az| {
                let turn = f64::from(az - SWING[0]);
                (crown::rail_plate(hood, turn, SCALE, SAMPLES), vec![*az])
            })
            .collect()
    };
    vec![
        Plate {
            stem: "core",
            what: "one wound electromagnet core seen from the front: soft-iron rod, phenolic bobbin, six windings of enamelled copper (two layers of ten turns), soft-iron foot; 88 x 280 px round the core centre",
            scenes: swung(core()),
        },
        Plate {
            stem: "pole",
            what: "the gear pole piece: a soft-iron disc of radius 150 px, 20 px high, seen 8.5° from above (lapped top ellipse over its wall, polished chamfer); 320 x 88 px round its centre",
            scenes: swung(pole_piece()),
        },
        Plate {
            stem: "rail",
            what: "the cockpit's rail: black-oxided steel on an arc of 1368 px chord and 50 px rise, bare broken edges, a dark seam in the front face, seen 9.5° from above; the 4K rectangle (1212, 1626, 1416, 104)",
            scenes: turned(false),
        },
        Plate {
            stem: "rail_hood",
            what: "the hood's rail: the same section on an arc of 1580 px chord and 24 px rise; the 4K rectangle (1104, 1632, 1632, 76)",
            scenes: turned(true),
        },
    ]
}

/// Whether `name` may name a file of a look or a room: lower case letters, digits and `_`.
fn plain_name(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    !name.is_empty() && name.chars().all(plain)
}

/// Makes the room the liquid mirrors and returns its light. The standard room's map is a runtime
/// file; a room that is only being tried stays in the scratch folder.
fn build_room(
    ctx: &Ctx,
    scratch: &Path,
    rows: &mut Vec<String>,
    masters: &mut Vec<(PathBuf, String)>,
) -> Result<Option<Img>> {
    let (list, trial) = room::rooms()?;
    let mut first = None;
    for r in &list {
        let dir = scratch.join("room");
        let plate = room::plate(ctx, r, &dir)?;
        let light = room::light(&img::load(&plate)?);
        let file = if trial {
            dir.join(format!("{}_light.png", r.name))
        } else {
            ctx.abs(&format!("{DIR}/room.png"))
        };
        let bytes = img::save_png(&room::encoded(&light), &file, false, true)?;
        println!("  room {}: {}, {}", r.name, room::summary(&light), file.display());
        if !trial {
            rows.push(format!(
                "| `room.png` | the room the black liquid mirrors: a dark laboratory at night, all round the crown (longitude across, the viewer in the middle; sRGB luminance, black at the join, the floor and the zenith) | {}x{} | {} KB | comfyui:sdxl (chrono_multiverse::room, seed {}, 32 steps, base + refiner, 4x-UltraSharp; one pass, no seam repaint) | SDXL output: CreativeML Open RAIL++-M; upscaler CC BY-NC-SA 4.0 | the mirror light of the crown, the pole ring and the slip drops. Master `room/{}` |",
                light.w,
                light.h,
                bytes / 1024,
                r.seed,
                file_name(&plate),
            ));
            masters.push((plate, "the room the liquid mirrors, 4096 x 2048".to_owned()));
        }
        if first.is_none() {
            first = Some(light);
        }
    }
    Ok(first)
}

/// Builds the room, the plates and the crown's look-dev; writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let only = ctx.only.clone();
    let wants = |what: &str| only.as_deref().is_none_or(|o| what.contains(o));
    let scratch = ctx.scratch("chrono_multiverse")?;
    let mut masters: Vec<(PathBuf, String)> = Vec::new();
    let mut rows: Vec<String> = Vec::new();

    // ComfyUI first: the crown is rendered in the room's light.
    let looks = if wants("crown") { crown::looks()? } else { Vec::new() };
    let light = if wants("room") || looks.iter().any(|l| l.room > 0.0) {
        build_room(ctx, &scratch, &mut rows, &mut masters)?
    } else {
        None
    };
    if wants("crown") {
        for look in looks {
            let scene = crown::scene(&look, light.as_ref());
            let out = scene.render(&ctx.paths, &scratch.join(format!("crown_{}", look.name)))?;
            let what = format!(
                "crown look-dev, {} (reference for the cluster's shader, not shipped)",
                look.name
            );
            for beauty in out.beauty {
                let im = img::load(&beauty)?;
                let shown = out.dir.join("shown.png");
                img::save_png(&crown::shown(&im, &look), &shown, true, true)?;
                println!(
                    "  crown {}: {:.1}% brighter than 0.10, {}",
                    look.name,
                    crown::bright_share(&im) * 100.0,
                    shown.display()
                );
                masters.push((beauty, what.clone()));
                masters.push((shown, format!("{what}, as the cluster shows it")));
            }
        }
    }
    if wants("plates") {
        let out_dir = ctx.abs(DIR);
        std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
        for plate in plates() {
            render_plate(ctx, &plate, &scratch, &out_dir, &mut rows, &mut masters)?;
        }
    }
    // A look test keeps its pictures in the scratch folder and leaves the ledger alone.
    if only.is_none() {
        write_ledger(ctx, &rows, &masters, &scratch)?;
    }
    Ok(())
}

/// Renders one plate's light keys, grades them together and writes its runtime files.
fn render_plate(
    ctx: &Ctx,
    plate: &Plate,
    scratch: &Path,
    out_dir: &Path,
    rows: &mut Vec<String>,
    masters: &mut Vec<(PathBuf, String)>,
) -> Result<()> {
    let stem = plate.stem;
    let k = SCALE.round().max(1.0) as usize;
    let mut keys: Vec<(PathBuf, f32, Img)> = Vec::new();
    for (scene, azimuths) in &plate.scenes {
        let dir = scratch.join(format!("{stem}_{:.0}", azimuths.first().copied().unwrap_or(0.0)));
        let out = scene.render(&ctx.paths, &dir)?;
        for (beauty, az) in out.beauty.into_iter().zip(azimuths) {
            let small = reduce(&img::load(&beauty)?, k);
            keys.push((beauty, *az, small));
        }
    }
    let before: Vec<Brightness> = keys.iter().map(|(_, _, im)| brightness(im)).collect();
    let gain = gain(&before);
    for (i, ((beauty, az, small), was)) in keys.into_iter().zip(before).enumerate() {
        let graded = encode(&small, gain);
        let now = brightness(&decode(&graded));
        println!(
            "  {stem} key {az:.0}: p95 {:.3} peak {:.3} rendered, p95 {:.3} peak {:.3} written",
            was.p95, was.peak, now.p95, now.peak
        );
        if now.p95 > CAP_P95 || now.peak > CAP_PEAK {
            return Err(tool_err(
                "grade",
                format!("{stem} key {az:.0} is over the static cap ({now:?}; at most {CAP_P95} and {CAP_PEAK})"),
            ));
        }
        let name = format!("{stem}_{i}.png");
        let bytes = img::save_png(&graded, &out_dir.join(&name), false, true)?;
        rows.push(format!(
            "| `{name}` | {}; key at {az:.0}° (sRGB, straight alpha) | {}x{} | {} KB | blender:hero (chrono_multiverse::{stem}, Cycles {SAMPLES} samples, ortho at {SCALE} px per 4K px, box-filtered to 1:1, graded by {gain:.3} with a shoulder at {AIM_PEAK}) | MIT (asset-forge) | drawn with no gain; the cluster cross-fades the azimuths with the virtual light. p95 {:.3}, peak {:.3}. Master `{}/{}` |",
            plate.what,
            graded.w,
            graded.h,
            bytes / 1024,
            now.p95,
            now.peak,
            beauty.parent().map_or_else(String::new, file_name),
            file_name(&beauty),
        ));
        masters.push((beauty, format!("{stem}, key {az:.0}°")));
    }
    Ok(())
}

/// Writes the previews and the dash's own `ASSETS.md`.
fn write_ledger(ctx: &Ctx, rows: &[String], masters: &[(PathBuf, String)], scratch: &Path) -> Result<()> {
    let previews = write_previews(masters, &scratch.join("previews"))?;
    let mut md = String::from(
        "# ChronoMultiverse assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set chrono_multiverse` (recipe `tools/asset-forge/src/recipes/chrono_multiverse.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The ferrofluid crown is not an asset: the cluster computes it from the height function in `recipes/chrono_multiverse/liquid.rs` each frame, and it mirrors the room of `room.png`.\n\nSteel, soft iron, phenolic and enamelled copper are procedural hero materials (kit-and-prebuild-reuse-gate KPR4).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`--masters chrono_multiverse`)\n\nThe ComfyUI and Blender outputs in one sub-folder per job, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in masters {
        let dir = path.parent().map_or_else(String::new, file_name);
        let _ = writeln!(md, "| `{dir}/{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The rig: the hero rig at `power`, its overhead sky turned down.
fn dim_rig(span: f32, power: f32) -> Rig {
    let mut r = Rig::hero(span, SWING[0]);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.power(power)
}

/// Soft iron: a dark ground steel, faintly brushed by the lathe.
fn soft_iron(name: &str) -> Mat {
    mat::machined_alu().color([0.07, 0.07, 0.075]).named(name)
}

/// Enamelled copper magnet wire: copper under a clear varnish, a little deeper than bare copper.
fn magnet_wire() -> Mat {
    mat::polished([0.78, 0.40, 0.23]).rough(0.18).named("cmv_wire")
}

/// Phenolic (paper-based) bobbin board: near black, satin.
fn phenolic() -> Mat {
    mat::matte([0.022, 0.019, 0.017]).rough(0.55).named("cmv_phenolic")
}

/// A frame for revolving: a centre, the axis and two unit vectors across it.
#[derive(Debug, Clone, Copy)]
struct Axis {
    c: [f32; 3],
    n: [f32; 3],
    u: [f32; 3],
    v: [f32; 3],
}

impl Axis {
    /// A point at `a` along the axis, `r` from it, at angle `t`.
    fn at(&self, a: f32, r: f32, t: f32) -> [f32; 3] {
        let (s, c) = t.sin_cos();
        [0, 1, 2].map(|i| self.c[i] + a * self.n[i] + r * (c * self.u[i] + s * self.v[i]))
    }
}

/// The core's axis: along the screen's y, `CORE_AXIS_Z` above the dial plane.
const CORE_AXIS: Axis = Axis {
    c: [0.0, 0.0, CORE_AXIS_Z],
    n: [0.0, 1.0, 0.0],
    u: [1.0, 0.0, 0.0],
    v: [0.0, 0.0, 1.0],
};

/// The pole piece's axis: its top face looks up the screen and `POLE_ELEV_DEG` toward the
/// viewer.
fn pole_axis() -> Axis {
    let e = POLE_ELEV_DEG.to_radians();
    Axis {
        c: [0.0, 0.0, POLE_Z],
        n: [0.0, -e.cos(), e.sin()],
        u: [1.0, 0.0, 0.0],
        v: [0.0, e.sin(), e.cos()],
    }
}

/// Revolves a profile of (radius, position along the axis) points round `ax`. A point on the
/// axis (radius 0) becomes one vertex with a fan of triangles. `closed` joins the last point
/// to the first (a torus section).
fn revolve(profile: &[[f32; 2]], ax: &Axis, segs: usize, closed: bool) -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let segs = segs.max(3);
    // First vertex index of each profile point's ring; a point on the axis has one vertex.
    let mut rings: Vec<(u32, bool)> = Vec::with_capacity(profile.len());
    for &[r, a] in profile {
        let start = m.verts.len() as u32;
        if r.abs() < 1e-4 {
            m.verts.push(ax.at(a, 0.0, 0.0));
            rings.push((start, true));
        } else {
            for j in 0..segs {
                m.verts.push(ax.at(a, r, TAU * j as f32 / segs as f32));
            }
            rings.push((start, false));
        }
    }
    let pairs = if closed {
        profile.len()
    } else {
        profile.len().saturating_sub(1)
    };
    for i in 0..pairs {
        let (a0, p0) = rings[i];
        let (a1, p1) = rings[(i + 1) % profile.len()];
        for j in 0..segs as u32 {
            let k = (j + 1) % segs as u32;
            let face = match (p0, p1) {
                (true, true) => continue,
                (true, false) => vec![a0, a1 + k, a1 + j],
                (false, true) => vec![a0 + j, a0 + k, a1],
                (false, false) => vec![a0 + j, a0 + k, a1 + k, a1 + j],
            };
            m.faces.push(face);
            m.mats.push(0);
        }
    }
    m
}

/// Appends `src` to `dst`.
fn append(dst: &mut Mesh, src: Mesh) {
    let base = dst.verts.len() as u32;
    dst.verts.extend(src.verts);
    dst.faces
        .extend(src.faces.into_iter().map(|f| f.into_iter().map(|i| i + base).collect()));
    dst.mats.extend(src.mats);
}

/// A closed cylinder of radius `r` from `a0` to `a1` along `ax`, its rims rounded by `round` px.
fn cylinder(ax: &Axis, r: f32, a0: f32, a1: f32, round: f32) -> Mesh {
    let q = round.min(r * 0.5).min((a1 - a0) * 0.5).max(0.0);
    let mut p = vec![[0.0, a0]];
    for s in 0..=4 {
        let t = std::f32::consts::FRAC_PI_2 * s as f32 / 4.0;
        p.push([r - q + q * t.sin(), a0 + q - q * t.cos()]);
    }
    for s in 0..=4 {
        let t = std::f32::consts::FRAC_PI_2 * s as f32 / 4.0;
        p.push([r - q + q * t.cos(), a1 - q + q * t.sin()]);
    }
    p.push([0.0, a1]);
    revolve(&p, ax, SEGS, false)
}

/// One turn of wire: a torus of radius `r` round the axis at `a`.
fn turn(ax: &Axis, r: f32, a: f32) -> Mesh {
    let m = WIRE_D * 0.5;
    let p: Vec<[f32; 2]> = (0..WIRE_SEGS)
        .map(|i| {
            let t = TAU * i as f32 / WIRE_SEGS as f32;
            [r + m * t.cos(), a + m * t.sin()]
        })
        .collect();
    revolve(&p, ax, SEGS / 2, true)
}

/// The y of the top of winding `w` (0 = top band).
fn winding_top(w: usize) -> f32 {
    CHEEK_Y[0] + 2.0 + w as f32 * (winding_band() + winding_pitch())
}

/// The windings: `WINDINGS` bands of two layers, the outer layer offset by half a turn.
fn windings() -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for w in 0..WINDINGS {
        let top = winding_top(w);
        for (layer, &r) in LAYER_R.iter().enumerate() {
            let off = if layer == 0 { 0.5 } else { 1.0 };
            for t in 0..TURNS {
                append(&mut m, turn(&CORE_AXIS, r, top + WIRE_D * (t as f32 + off)));
            }
        }
    }
    m
}

/// The wound core, seen from the front.
fn core() -> Scene {
    let [x, y, w, h] = CORE_FRAME;
    let mut s = Scene::new("chrono_multiverse_core", Frame::rect(x, y, w, h).scaled(SCALE));
    s.rig = dim_rig(4.0 * w.max(h), CORE_POWER);
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;
    for p in core_parts([0.0, 0.0], 0.0) {
        s.add(p);
    }
    s
}

/// The core's parts, its centre at `at` and raised by `z`.
fn core_parts(at: [f32; 2], z: f32) -> Vec<Part> {
    let rod = cylinder(&CORE_AXIS, ROD_R, ROD_Y[0], ROD_Y[1], 0.0);
    let foot = cylinder(&CORE_AXIS, FOOT_R, FOOT_Y[0], FOOT_Y[1], 1.6);
    let mut parts = vec![Part::mesh("rod", at, z, rod, vec![soft_iron("cmv_rod")])];
    for (i, &yc) in CHEEK_Y.iter().enumerate() {
        let (a0, a1) = if i == 0 { (yc - CHEEK_T, yc) } else { (yc, yc + CHEEK_T) };
        let cheek = cylinder(&CORE_AXIS, CHEEK_R, a0, a1, 0.8);
        parts.push(Part::mesh(&format!("cheek_{i}"), at, z, cheek, vec![phenolic()]));
    }
    parts.push(Part::mesh("foot", at, z, foot, vec![soft_iron("cmv_foot")]));
    parts.push(Part::mesh("windings", at, z, windings(), vec![magnet_wire()]));
    parts
}

/// Both cores where the board stands them: 3 px up under the front face of the cockpit's `rail`,
/// their axes under its middle.
fn board_cores(rail: &liquid::Rail) -> Vec<Part> {
    CORE_X
        .iter()
        .flat_map(|&x| {
            let [_, py, _] = rail.place(rail.s(x), liquid::HALF_DEPTH, -liquid::FACE);
            let [_, _, middle] = rail.place(rail.s(x), 0.0, 0.0);
            let top = py as f32 - 3.0;
            let across = (x - rail.anchor[0]) as f32;
            core_parts([across, top - CORE_FRAME[1]], middle as f32 - CORE_AXIS_Z)
        })
        .collect()
}

/// The gear pole piece: lapped top, polished chamfer, ground wall.
fn pole_piece() -> Scene {
    let [x, y, w, h] = POLE_FRAME;
    let mut s = Scene::new("chrono_multiverse_pole", Frame::rect(x, y, w, h).scaled(SCALE));
    s.rig = dim_rig(4.0 * w.max(h), POLE_POWER);
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;
    let ax = pole_axis();
    let (top, bot) = (POLE_H * 0.5, -POLE_H * 0.5);
    let inner = POLE_R - POLE_CHAMFER;
    s.add(Part::mesh(
        "pole_top",
        [0.0, 0.0],
        0.0,
        revolve(&[[0.0, top], [inner, top]], &ax, SEGS * 2, false),
        vec![mat::spun([0.06, 0.06, 0.065]).rough(0.28).named("cmv_pole_top")],
    ));
    s.add(Part::mesh(
        "pole_chamfer",
        [0.0, 0.0],
        0.0,
        revolve(&[[inner, top], [POLE_R, top - POLE_CHAMFER]], &ax, SEGS * 2, false),
        vec![mat::polished(metal::STEEL)
            .color([0.35, 0.34, 0.33])
            .named("cmv_pole_chamfer")],
    ));
    s.add(Part::mesh(
        "pole_wall",
        [0.0, 0.0],
        0.0,
        revolve(
            &[[POLE_R, top - POLE_CHAMFER], [POLE_R, bot], [0.0, bot]],
            &ax,
            SEGS * 2,
            false,
        ),
        vec![soft_iron("cmv_pole_wall")],
    ));
    s
}

/// How bright a plate is: the 95th percentile and the peak of the relative luminance over its
/// opaque pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Brightness {
    p95: f32,
    peak: f32,
}

/// Relative luminance of a linear colour (`img::luma` takes an sRGB-encoded one).
fn luminance([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Measures a linear plate (straight alpha).
fn brightness(im: &Img) -> Brightness {
    let mut l: Vec<f32> = (0..im.w * im.h)
        .filter_map(|i| {
            let (x, y) = (i % im.w, i / im.w);
            (im.get(x, y, 3) >= 0.5).then(|| luminance([0, 1, 2].map(|k| im.get(x, y, k))))
        })
        .collect();
    l.sort_by(f32::total_cmp);
    let at = |q: f32| {
        l.get((l.len().saturating_sub(1) as f32 * q).round() as usize)
            .copied()
            .unwrap_or(0.0)
    };
    Brightness {
        p95: at(0.95),
        peak: at(1.0),
    }
}

/// The one gain for all light keys of a plate: it puts the brightest key's 95th percentile at
/// [`AIM_P95`] and never brightens.
fn gain(keys: &[Brightness]) -> f32 {
    let p95 = keys.iter().map(|b| b.p95).fold(0.0, f32::max);
    if p95 > AIM_P95 {
        AIM_P95 / p95
    } else {
        1.0
    }
}

/// The grade's shoulder: unchanged up to [`AIM_P95`], then easing toward [`AIM_PEAK`], so a glint
/// keeps its shape under the cap.
fn shoulder(l: f32) -> f32 {
    let room = AIM_PEAK - AIM_P95;
    if l <= AIM_P95 {
        l
    } else {
        AIM_P95 + room * (1.0 - (-(l - AIM_P95) / room).exp())
    }
}

/// Grades a linear plate and encodes it as sRGB.
fn encode(im: &Img, gain: f32) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let c = [0, 1, 2].map(|k| im.get(x, y, k) * gain);
        let l = luminance(c);
        let k = if l > 1e-6 { shoulder(l) / l } else { 1.0 };
        let [r, g, b] = c.map(|v| img::srgb_encode(v * k));
        [r, g, b, im.get(x, y, 3)]
    })
}

/// The linear plate an 8-bit file of `im` holds.
fn decode(im: &Img) -> Img {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let c = [0, 1, 2].map(|k| img::srgb_decode(byte(im.get(x, y, k))));
        [c[0], c[1], c[2], im.get(x, y, 3)]
    })
}

/// Box-filters an sRGB master (straight alpha) by `k` in linear light weighted by alpha; the
/// result holds linear colour.
fn reduce(src: &Img, k: usize) -> Img {
    let k = k.max(1);
    Img::from_fn(src.w / k, src.h / k, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = (x * k + dx, y * k + dy);
                let a = src.get(sx, sy, 3);
                for (ch, v) in acc.iter_mut().enumerate().take(3) {
                    *v += img::srgb_decode(src.get(sx, sy, ch)) * a;
                }
                acc[3] += a;
            }
        }
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [acc[0] * inv, acc[1] * inv, acc[2] * inv, acc[3] / (k * k) as f32]
    })
}

/// Writes a 1024 px preview of every master (flattened over black) and copies it to the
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
        let scale = (1024.0 / src.w.max(src.h).max(1) as f32).min(1.0);
        let (w, h) = (
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
        );
        let small = src.resize(w, h, false);
        let flat = Img::from_fn(w, h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            [
                small.get(x, y, 0) * a,
                small.get(x, y, 1) * a,
                small.get(x, y, 2) * a,
                1.0,
            ]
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
                eprintln!("  preview {name} not copied to the masters folder: {e}");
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

#[cfg(test)]
mod tests {
    use super::*;

    fn all_verts(s: &Scene) -> Vec<[f32; 3]> {
        s.parts
            .iter()
            .flat_map(|p| match &p.shape {
                crate::hero::part::Shape::Mesh(m) => m.verts.clone(),
                _ => Vec::new(),
            })
            .collect()
    }

    #[test]
    fn every_vertex_stands_above_the_dial_plane_and_inside_the_frame_across() {
        for (s, frame) in [(core(), CORE_FRAME), (pole_piece(), POLE_FRAME)] {
            let v = all_verts(&s);
            assert!(!v.is_empty());
            assert!(v.iter().all(|p| p[2] >= 0.0), "{} dips below the plane", s.name);
            assert!(
                v.iter().all(|p| p[0] > frame[0] && p[0] < frame[0] + frame[2]),
                "{} spills out of its frame across",
                s.name
            );
        }
    }

    #[test]
    fn the_pole_piece_projects_to_the_board_ellipse() {
        let v = all_verts(&pole_piece());
        let (y0, y1) = v
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        // Bottom edge: the full radius and half the wall. Top edge: the chamfer insets the
        // top rim by `POLE_CHAMFER`.
        let e = POLE_ELEV_DEG.to_radians();
        let low = POLE_R * e.sin() + POLE_H * 0.5 * e.cos();
        let high = (POLE_R - POLE_CHAMFER) * e.sin() + POLE_H * 0.5 * e.cos();
        assert!((y0 + high).abs() < 0.5 && (y1 - low).abs() < 0.5, "{y0}..{y1}");
        assert!(y0 > POLE_FRAME[1] && y1 < POLE_FRAME[1] + POLE_FRAME[3]);
    }

    #[test]
    fn six_windings_fit_between_the_cheeks_with_a_gap_each() {
        assert!(winding_pitch() >= 3.0, "gap {}", winding_pitch());
        let last = winding_top(WINDINGS - 1) + winding_band();
        assert!(winding_top(0) > CHEEK_Y[0] && last < CHEEK_Y[1], "{last}");
    }

    #[test]
    fn a_revolve_with_axis_points_closes_with_fans() {
        let m = cylinder(&CORE_AXIS, 10.0, 0.0, 20.0, 2.0);
        // Two axis vertices, ten rings.
        assert_eq!(m.verts.len(), 2 + 10 * SEGS);
        assert!(m.faces.iter().all(|f| f.len() == 3 || f.len() == 4));
        let t = turn(&CORE_AXIS, 20.0, 0.0);
        assert_eq!(t.faces.len(), WIRE_SEGS * (SEGS / 2));
    }

    #[test]
    fn the_grade_keeps_every_plate_under_the_static_cap() {
        // A ramp to full white with one hot pixel, half of it transparent.
        let im = Img::from_fn(200, 2, 4, |x, y| {
            let v = if x == 0 { 6.0 } else { x as f32 / 199.0 };
            [v, v, v, if y == 0 { 1.0 } else { 0.2 }]
        });
        let was = brightness(&im);
        assert!((was.p95 - 0.95).abs() < 0.02 && was.peak > 5.9, "{was:?}");
        let g = gain(&[was, Brightness { p95: 0.4, peak: 0.6 }]);
        let now = brightness(&decode(&encode(&im, g)));
        assert!(now.p95 <= CAP_P95 && now.p95 > 0.18, "{now:?}");
        assert!(now.peak <= CAP_PEAK && now.peak > AIM_P95, "{now:?}");
        // A plate already inside the cap is left as it was rendered.
        assert_eq!(gain(&[Brightness { p95: 0.1, peak: 0.2 }]), 1.0);
        assert_eq!(shoulder(0.15), 0.15);
        assert!(shoulder(0.4) > shoulder(0.3) && shoulder(100.0) <= AIM_PEAK);
    }

    #[test]
    fn the_static_cap_reads_linear_light() {
        // A flat grey of linear 0.25: its luminance is 0.25, not the square of an sRGB decode.
        let grey = Img::from_fn(4, 4, 4, |_, _| [0.25, 0.25, 0.25, 1.0]);
        let b = brightness(&grey);
        assert!((b.p95 - 0.25).abs() < 1e-6 && (b.peak - 0.25).abs() < 1e-6, "{b:?}");
        assert!(gain(&[b]) < 0.77);
    }

    #[test]
    fn a_reduced_plate_keeps_its_light() {
        // Two opaque and two clear pixels: the colour is that of the opaque ones, in linear light.
        let half = img::srgb_encode(0.25);
        let im = Img::from_fn(2, 2, 4, |x, _| {
            if x == 0 {
                [half, half, half, 1.0]
            } else {
                [1.0, 1.0, 1.0, 0.0]
            }
        });
        let small = reduce(&im, 2);
        assert_eq!((small.w, small.h), (1, 1));
        assert!((small.get(0, 0, 0) - 0.25).abs() < 1e-4 && (small.get(0, 0, 3) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_cores_hang_under_the_rail_as_on_the_board() {
        let parts = board_cores(&liquid::COCKPIT);
        assert_eq!(parts.len(), 2 * core_parts([0.0, 0.0], 0.0).len());
        let rod = &parts[0];
        // Board r6.1 draws the left core's plate from (1208, 1717).
        assert!((rod.at[0] + 1920.0 - 44.0 - 1208.0).abs() < 0.1, "{:?}", rod.at);
        assert!((rod.at[1] + 1835.0 - 140.0 - 1717.0).abs() < 1.5, "{:?}", rod.at);
        assert!(rod.z > 0.0);
    }

    #[test]
    fn every_plate_has_the_three_light_keys() {
        for p in plates() {
            let keys: Vec<f32> = p.scenes.iter().flat_map(|(_, az)| az.clone()).collect();
            assert_eq!(keys, SWING.to_vec(), "{}", p.stem);
        }
    }

    #[test]
    fn both_scenes_render_every_swing_azimuth() {
        for s in [core(), pole_piece()] {
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
        }
    }
}
