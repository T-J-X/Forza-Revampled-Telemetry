//! ChronoMultiverse's bespoke assets (`assets/clusters/chrono_multiverse/`, ledger
//! `assets/clusters/chrono_multiverse/ASSETS.md`): the electromagnet hardware under the
//! ferrofluid crown, rendered in Blender through the hero library. The crown itself (the
//! Rosensweig spikes) is the dash's own maths at run time and is never an asset.
//!
//! The sizes come from the orch-psychedelic Penpot board "02 · mid cruise (cockpit) r5"
//! (page `07 · ChronoMultiverse`, board 0b0f2908-51fb-80d7-8009-10e84bc04f5f), whose
//! electromagnet the board review passed at round 4 ("the band with two wound cores reads as an
//! electromagnet"). A dash thread that moves the layout changes the numbers here and rebuilds.
//!
//! - **The core (Blender, Cycles):** one wound electromagnet core seen from the front: a
//!   soft-iron rod, a phenolic bobbin with two cheeks, six separate windings of enamelled copper
//!   wire (two layers, ten turns a layer) and a soft-iron foot. The six windings are the dash's
//!   shift lights (twelve on the two cores): the cluster lights one by drawing its colour over
//!   the sprite's band. The same sprite stands under both ends of the pole-face band (x 1257 and
//!   2583 on the board). Rendered orthographic at 4 px per 4K px at the virtual light's rest
//!   azimuth and its ±25° swing, box-filtered to 1:1.
//! - **The gear pole piece (Blender):** the soft-iron disc the gear numeral stands on (board
//!   centre (1920, 1918)), seen 8.5° from above, so its lapped top reads as an ellipse over its
//!   wall. Same scale and swing.
//!
//! No ComfyUI texture: soft iron, phenolic and enamelled copper are machined or drawn materials
//! the hero library makes procedurally (`kit-and-prebuild-reuse-gate` KPR4: ComfyUI is for
//! organic surfaces).
//!
//! `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set
//! chrono_multiverse` (hold the local GPU lock). Each Blender scene is cached by its
//! fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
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

/// The crown look-dev frame (local px round (1920, 1640) on the board) and its scale. It is a
/// reference for the board and the build's shading, never a runtime file.
pub const CROWN_FRAME: [f32; 4] = [-690.0, -110.0, 1380.0, 190.0];
const CROWN_SCALE: f32 = 2.0;
/// The crown's lattice, as on board r5: band ends, pitch, spike height, rpm front (local x),
/// lean (tan of the tip's lean at 0.18 g), the back rank's share of the height and its offset
/// behind the front rank (px of depth).
const CROWN_X: [f32; 2] = [-680.0, 680.0];
const PITCH: f32 = 36.0;
const SPIKE_H: f32 = 80.4;
const FRONT_X: f32 = 105.78;
const LEAN: f32 = 0.18;
const BACK_SHARE: f32 = 0.7;
const BACK_DEPTH: f32 = 22.0;
/// The front cell's height share (the Rosensweig onset jump).
const ONSET: f32 = 0.43;

/// The flat pool line under the crown (local y; lower at the band's ends).
fn pool_y(x: f32) -> f32 {
    46.0 * (x / 680.0).powi(2)
}

/// The spike profile's shape term g(u), u = r / PITCH in 0..0.5 (board r5).
fn spike_g(u: f32) -> f32 {
    0.6 * (1.0 - 2.0 * u.abs()).max(0.0).powf(2.5) + 0.4 * (std::f32::consts::PI * u).cos().powi(4)
}

/// The rig runs under the hero rig's power, with the sky turned down, so the dark iron stays
/// well under the static-parts cap (20% relative luminance) while the copper still glints.
const RIG_POWER: f32 = 0.55;
const SKY_SHARE: f32 = 0.4;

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

/// Builds the core and the pole piece, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("chrono_multiverse")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    let jobs: [(Scene, &str, &str); 2] = [
        (
            core(),
            "core",
            "one wound electromagnet core seen from the front: soft-iron rod, phenolic bobbin, six windings of enamelled copper (two layers of ten turns), soft-iron foot; 88 x 280 px round the core centre",
        ),
        (
            pole_piece(),
            "pole",
            "the gear pole piece: a soft-iron disc of radius 150 px, 20 px high, seen 8.5° from above (lapped top ellipse over its wall, polished chamfer); 320 x 88 px round its centre",
        ),
    ];
    for (scene, stem, what) in &jobs {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = SCALE.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let bytes = runtime_png(beauty, &out_dir.join(&name), k as usize)?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (chrono_multiverse::{stem}, Cycles {samples} samples, ortho at {SCALE} px per 4K px, box-filtered to 1:1; hero rig at power {RIG_POWER} with the sky at {SKY_SHARE}) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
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

    // The crown look-dev: masters and previews only, no runtime file.
    let crown = crown_lookdev();
    let out = crown.render(&ctx.paths, &scratch.join("crown"))?;
    for (i, beauty) in out.beauty.iter().enumerate() {
        masters.push((
            beauty.clone(),
            format!(
                "crown look-dev (reference for the board and the build's shading, not shipped), key {}°",
                key_azimuth(&crown, i)
            ),
        ));
    }

    let previews = write_previews(&masters, &scratch.join("previews"))?;

    let mut md = String::from(
        "# ChronoMultiverse assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set chrono_multiverse` (recipe `tools/asset-forge/src/recipes/chrono_multiverse.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The ferrofluid crown is not an asset: the cluster computes it from the Rosensweig profile each frame.\n\nNo ComfyUI texture: soft iron, phenolic and enamelled copper are procedural hero materials (kit-and-prebuild-reuse-gate KPR4).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`--masters chrono_multiverse`)\n\nThe Blender outputs in one sub-folder per job, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The rig: the hero rig at reduced power with its overhead sky turned down.
fn dim_rig(span: f32) -> Rig {
    let mut r = Rig::hero(span, SWING[0]);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.power(RIG_POWER)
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
    s.rig = dim_rig(4.0 * w.max(h));
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;
    s.add(Part::mesh(
        "rod",
        [0.0, 0.0],
        0.0,
        cylinder(&CORE_AXIS, ROD_R, ROD_Y[0], ROD_Y[1], 0.0),
        vec![soft_iron("cmv_rod")],
    ));
    for (i, &yc) in CHEEK_Y.iter().enumerate() {
        let (a0, a1) = if i == 0 { (yc - CHEEK_T, yc) } else { (yc, yc + CHEEK_T) };
        s.add(Part::mesh(
            &format!("cheek_{i}"),
            [0.0, 0.0],
            0.0,
            cylinder(&CORE_AXIS, CHEEK_R, a0, a1, 0.8),
            vec![phenolic()],
        ));
    }
    s.add(Part::mesh(
        "foot",
        [0.0, 0.0],
        0.0,
        cylinder(&CORE_AXIS, FOOT_R, FOOT_Y[0], FOOT_Y[1], 1.6),
        vec![soft_iron("cmv_foot")],
    ));
    s.add(Part::mesh("windings", [0.0, 0.0], 0.0, windings(), vec![magnet_wire()]));
    s
}

/// The gear pole piece: lapped top, polished chamfer, ground wall.
fn pole_piece() -> Scene {
    let [x, y, w, h] = POLE_FRAME;
    let mut s = Scene::new("chrono_multiverse_pole", Frame::rect(x, y, w, h).scaled(SCALE));
    s.rig = dim_rig(4.0 * w.max(h));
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

/// One Rosensweig spike at lattice centre `xc`, `amp` of the full height, its axis `z` above
/// the dial plane, leaning along the felt G by `LEAN` per px of height.
fn spike(xc: f32, amp: f32, z: f32) -> Mesh {
    let h = SPIKE_H * amp;
    let base = pool_y(xc) + h / 3.0;
    let ax = Axis {
        c: [xc, base, z],
        n: [0.0, -1.0, 0.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 0.0, 1.0],
    };
    let steps = 24;
    let profile: Vec<[f32; 2]> = (0..=steps)
        .map(|i| {
            let u = 0.5 * (1.0 - i as f32 / steps as f32);
            [u * PITCH, h * (1.3333 * spike_g(u) - 0.3333) + h / 3.0]
        })
        .collect();
    let mut m = revolve(&profile, &ax, 48, false);
    for v in &mut m.verts {
        v[0] += LEAN * (base - v[1]).max(0.0);
    }
    m
}

/// The amplitude of a lattice cell at `xc` (1 behind the front, the onset share at the front
/// cell of the front rank, 0 past it).
fn cell_amp(xc: f32, front_rank: bool) -> f32 {
    if xc <= FRONT_X - PITCH * 0.5 {
        1.0
    } else if front_rank && xc <= FRONT_X + PITCH * 0.5 {
        ONSET
    } else {
        0.0
    }
}

/// The crown look-dev: both ranks of glossy black spikes standing out of the pool, as the
/// equation of board r5 places them, under the full hero rig (ferrofluid is all reflection).
fn crown_lookdev() -> Scene {
    let [x, y, w, h] = CROWN_FRAME;
    let mut s = Scene::new(
        "chrono_multiverse_crown_lookdev",
        Frame::rect(x, y, w, h).scaled(CROWN_SCALE),
    );
    s.rig = Rig::hero(4.0 * w.max(h), SWING[0]);
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;
    let ferro = || mat::piano_black().rough(0.04).named("cmv_ferrofluid");
    let front_z = 40.0;
    let mut spikes = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for (front, off, share, z) in [
        (false, PITCH * 0.5, BACK_SHARE, front_z - BACK_DEPTH),
        (true, 0.0, 1.0, front_z),
    ] {
        let mut xc = CROWN_X[0] + PITCH * 0.5 + off;
        while xc < CROWN_X[1] - PITCH * 0.5 {
            let amp = cell_amp(xc, front) * share;
            if amp > 0.0 {
                append(&mut spikes, spike(xc, amp, z));
            }
            xc += PITCH;
        }
    }
    s.add(Part::mesh("spikes", [0.0, 0.0], 0.0, spikes, vec![ferro()]));
    // The pool: a ribbon of the same liquid from the flat line down past the troughs.
    let n = 64;
    let mut pts: Vec<[f32; 2]> = (0..=n)
        .map(|i| {
            let px = CROWN_X[0] + (CROWN_X[1] - CROWN_X[0]) * i as f32 / n as f32;
            [px, pool_y(px)]
        })
        .collect();
    pts.extend((0..=n).rev().map(|i| {
        let px = CROWN_X[0] + (CROWN_X[1] - CROWN_X[0]) * i as f32 / n as f32;
        [px, pool_y(px) + SPIKE_H / 3.0 + 6.0]
    }));
    let mut pool = crate::hero::geom::Outline { points: pts };
    if pool.area() < 0.0 {
        pool.points.reverse();
    }
    s.add(Part::extrude("pool", pool, 8.0, 40.0, 10.0, ferro()));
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

/// Box-filters a master (straight alpha) by `k`, averaging in linear light weighted by alpha,
/// and saves it; returns the byte count.
fn runtime_png(master: &Path, out: &Path, k: usize) -> Result<u64> {
    let src = img::load(master)?;
    let k = k.max(1);
    let (w, h) = (src.w / k, src.h / k);
    let small = Img::from_fn(w, h, 4, |x, y| {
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
    fn the_crown_fits_its_frame_and_stops_at_the_front() {
        let s = crown_lookdev();
        let v = all_verts(&s);
        let [x, y, w, h] = CROWN_FRAME;
        assert!(v.iter().all(|p| p[0] > x && p[0] < x + w && p[1] > y && p[1] < y + h));
        assert!(v.iter().all(|p| p[2] >= 0.0));
        // The tallest tip stands a full spike above the pool line, leaning by LEAN.
        let top = v.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!((top - (pool_y(0.0) - SPIKE_H)).abs() < 8.0, "{top}");
        // Nothing stands past the front cell.
        assert_eq!(cell_amp(FRONT_X + PITCH, true), 0.0);
        assert!((cell_amp(FRONT_X, true) - ONSET).abs() < 1e-6);
        assert_eq!(cell_amp(FRONT_X, false), 0.0);
        // The profile meets the pool at the cell edge and peaks at the axis.
        assert!(spike_g(0.5).abs() < 1e-6 && (spike_g(0.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn both_scenes_render_every_swing_azimuth() {
        for s in [core(), pole_piece()] {
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
        }
    }
}
