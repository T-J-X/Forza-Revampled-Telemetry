//! RetroCyber's bespoke assets (`assets/clusters/retro_cyber/`, ledger
//! `assets/clusters/retro_cyber/ASSETS.md`), for the Toyota Supra A70 Panoramic Digital Meter,
//! rebuilt for the rework of issue #102 on the hero library (`tools/asset-forge/src/hero/`):
//!
//! - **Phosphor grain (computed, CPU, exact):** a tileable powder ([`powder_source`]) of
//!   [`GRAINS`] soft grains, as many darker than the ground as brighter, computed at
//!   [`TEXTURE_SIZE`] px and kept as the 16-bit master, then box-filtered and scaled so that the
//!   light varies by [`GRAIN_STRENGTH`] as drawn ([`grain_plate`]). A lit tube is almost even
//!   (0.026 in a photo of one); what shows on it is the control-grid mesh, which the cluster
//!   draws. SDXL only added noise: a free txt2img drew shards and a seam cross, and a restyle of
//!   this powder at denoise 0.38 with 4x-UltraSharp drew hatching inside the grains and a band
//!   of other texture along two edges, a lattice when tiled (both 2026-12-16).
//! - **Surround (Blender, Cycles, hero rig):** the A70's stepped moulding round the lens, one
//!   scene per view. A swept [`Part::mesh`] follows the shoulder, ledge, land and wall of
//!   [`EdgeSpec::opening`] around the A70 contour. A separate polished gunmetal lip seats at
//!   its inside edge. The outline is the lens's smooth union of a low strip and a raised part
//!   ([`lens_sdf`]), the same numbers as the cluster's `Geom`. Rendered top-down and orthographic
//!   at [`MASTER_SCALE`] px per 4K px under [`Rig::hero`], once per key azimuth of [`LIGHTS`],
//!   16-bit; the runtime file is box-filtered to 1 px per 4K px with the lens's inside cut out of
//!   the alpha, so the cluster draws the ring only.
//!
//! Inactive development source for #102. See the cluster's DEVELOPMENT.md and TASK.md
//! for the R2.6 board, specialist correction and plate review gates before promotion.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::edge::{self, EdgeSpec, Rim};
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline, Profile};
use crate::hero::mat::{self, metal};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/retro_cyber";
/// Blender master scale: image px per 4K local px.
const MASTER_SCALE: f32 = 2.0;
/// Key-light azimuths (degrees, screen convention: clockwise from 3 o'clock, y down): the rest
/// key first, then the swing. The cluster blends the two plates with lateral G.
const LIGHTS: [(&str, f32); 2] = [("l160", -160.0), ("l110", -110.0)];
/// Margin round the surround in the render (local px).
const MARGIN: f32 = 4.0;
/// Cycles samples for the surround (the skill's figure for a 4K beauty).
const SAMPLES: u32 = 384;
/// Shoulder, ledge, land and wall together, in local px (film-grade-hardware step 4).
const OPENING: f32 = 10.0;
/// Height of the lip seat and moulding crown (local px).
const MOULD_THICK: f32 = 10.0;
/// The polished lip: its width inside the moulding and its height above it (local px).
const LIP: (f32, f32) = (5.0, 2.5);
/// Linear tint of the anodised graphite.
const GRAPHITE: [f32; 3] = [0.030, 0.031, 0.034];
/// The hero rig's power for the surround: a static part stays at or under 0.20 relative
/// luminance at p95 on the OLED (DESIGN_BAR section 4), so the rig is turned down from its
/// catalogue calibration (at 1.0 the moulding measured p95 0.25 to 0.36).
const RIG_POWER: f32 = 0.45;
/// The glint knee starts at this relative luminance (the static p95 cap).
const KNEE_FROM: f32 = 0.20;
/// No static pixel of the surround reaches this relative luminance: Asset check's A10 allows
/// 0.35 in every key, and rounding to 8 bits can add 0.003.
const KNEE_CEILING: f32 = 0.34;
/// The lip's roughness: soft enough that its highlight rolls off instead of clipping to white.
const LIP_ROUGH: f32 = 0.2;

/// One view's lens outline, as in the cluster's `Geom`, in 4K local px round the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ViewShape {
    pub(crate) name: &'static str,
    /// The lens's bounds (x0, y0, x1, y1).
    pub(crate) lens: [f32; 4],
    /// Corner radius.
    pub(crate) r: f32,
    /// The low strip's top edge.
    pub(crate) strip_top: f32,
    /// The raised part's left and right edges.
    pub(crate) hump: (f32, f32),
    /// Moulding width outside the lens.
    pub(crate) ring: f32,
    /// The view's envelope (x0, y0, x1, y1): nothing may render outside it.
    pub(crate) envelope: [f32; 4],
}

pub(crate) const VIEWS: [ViewShape; 2] = [
    ViewShape {
        name: "cockpit",
        lens: [-698.0, -298.0, 698.0, 210.0],
        r: 36.0,
        strip_top: -172.0,
        hump: (-550.0, 340.0),
        ring: 21.0,
        envelope: [-720.0, -320.0, 720.0, 240.0],
    },
    ViewShape {
        name: "hood",
        lens: [-862.0, -202.0, 862.0, 150.0],
        r: 30.0,
        strip_top: -140.0,
        hump: (-722.0, 442.0),
        ring: 17.0,
        envelope: [-880.0, -220.0, 880.0, 180.0],
    },
];
/// Blend length of the outline's smooth union.
const LENS_BLEND: f32 = 24.0;
/// How far the raised part reaches down into the strip.
const HUMP_OVERLAP: f32 = 80.0;
/// Rays round each outline before refinement.
const OUTLINE_POINTS: usize = 1440;
/// Split at 0.09 px to leave room for the peak between probes under the 0.10 px limit.
const OUTLINE_TOLERANCE: f32 = 0.09;
/// Splits of one chord at most (a 1/4096 turn).
const OUTLINE_MAX_SPLITS: u32 = 12;

/// The powder's seed (splitmix64).
const PHOSPHOR_SEED: u64 = 61_906;
/// Grains per 1024 px of plate, and their radius range in plate px: at [`DRAWN_SCALE`] plate px
/// per drawn px a grain is about one drawn pixel across.
const GRAINS: usize = 400_000;
const GRAIN_R: (f32, f32) = (0.7, 1.2);
/// The light of the ground between the grains. A grain's own is spread evenly from 0 to twice
/// this, so the dark grains balance the bright ones.
const POWDER_GROUND: f32 = 0.5;
/// How much the plate's light varies as drawn (standard deviation over mean, linear light).
/// Asset check measured 0.026 inside the mesh cells of a lit tube ("Vacuum Fluorescent Digit",
/// Wikimedia Commons, CC BY-SA 4.0; 2026-12-22), and 0.211 in the plate before this one.
const GRAIN_STRENGTH: f32 = 0.03;
/// Plate px per drawn px at 4K: the cluster tiles the plate at 512 local px.
const DRAWN_SCALE: usize = 2;
/// The plate's mean in linear light, which leaves its brightest grain room under 1. The cluster
/// multiplies it out again (`PLATE_GAIN`), so a lit segment averages its phosphor's own colour.
const PLATE_MEAN: f32 = 0.85;
/// Master tile size: 4 master px per plate px.
const TEXTURE_SIZE: usize = 4096;
/// Shipped plate size.
const PLATE_SIZE: usize = 1024;

/// Signed distance to a rounded rectangle `[x0, y0, x1, y1]` with corner radius `r`.
fn rrect_sdf(p: (f32, f32), b: [f32; 4], r: f32) -> f32 {
    let (cx, cy) = ((b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5);
    let (hx, hy) = ((b[2] - b[0]) * 0.5 - r, (b[3] - b[1]) * 0.5 - r);
    let (qx, qy) = ((p.0 - cx).abs() - hx, (p.1 - cy).abs() - hy);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}

/// Polynomial smooth minimum (blend width `k`).
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// Signed distance to the lens's stepped outline (negative inside): a low strip across the whole
/// width joined to a raised part over the centre by a smooth union.
pub(crate) fn lens_sdf(v: &ViewShape, p: (f32, f32)) -> f32 {
    let [x0, y0, x1, y1] = v.lens;
    let strip = rrect_sdf(p, [x0, v.strip_top, x1, y1], v.r);
    let hump = rrect_sdf(p, [v.hump.0, y0, v.hump.1, v.strip_top + HUMP_OVERLAP], v.r);
    smin(strip, hump, LENS_BLEND)
}

/// The ray origin lies in both rounded rectangles. Once a ray leaves both, their distances
/// increase and so does the smooth minimum. Bisect for the unique crossing of each nonnegative
/// offset. Split the whole column if *any* station cuts a corner, so neighbouring bands share
/// every vertex along the join. A lone 46 px chord cut the hood by 1.26 px in v2.
fn contours(v: &ViewShape, offsets: &[f32]) -> Vec<Outline> {
    let o = ((v.hump.0 + v.hump.1) * 0.5, v.strip_top + 20.0);
    let far = (v.lens[2] - v.lens[0]).max(v.lens[3] - v.lens[1]) + 4.0 * v.ring;
    let ray = |a: f32| -> Vec<[f32; 2]> {
        let (dy, dx) = a.sin_cos();
        let at = |t: f32| (o.0 + dx * t, o.1 + dy * t);
        offsets
            .iter()
            .map(|&offset| {
                let (mut lo, mut hi) = (0.0, far);
                for _ in 0..24 {
                    let mid = (lo + hi) * 0.5;
                    if lens_sdf(v, at(mid)) > offset {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                let (x, y) = at((lo + hi) * 0.5);
                [x, y]
            })
            .collect()
    };
    let needs_split = |a: &[[f32; 2]], b: &[[f32; 2]]| {
        a.iter().zip(b).zip(offsets).any(|((p, q), &offset)| {
            // At the hood's step, checking only the midpoint misses a 0.153 px
            // excursion near the end of the chord from (496, -145) to (467, -145).
            [0.25, 0.5, 0.75].into_iter().any(|t| {
                let xy = (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t);
                (lens_sdf(v, xy) - offset).abs() > OUTLINE_TOLERANCE
            })
        })
    };
    let mut rings: Vec<_> = offsets
        .iter()
        .map(|_| Outline {
            points: Vec::with_capacity(OUTLINE_POINTS * 2),
        })
        .collect();
    // Counter-clockwise on screen with y down. Close on the exact first ray.
    let step = -std::f32::consts::TAU / OUTLINE_POINTS as f32;
    let mut left = ray(0.0);
    for i in 0..OUTLINE_POINTS {
        let (a0, a1) = (i as f32 * step, (i + 1) as f32 * step);
        let right = ray(if i + 1 == OUTLINE_POINTS { 0.0 } else { a1 });
        let mut stack = vec![(a0, left, a1, right.clone(), 0u32)];
        left = right;
        while let Some((x0, q0, x1, q1, depth)) = stack.pop() {
            if depth < OUTLINE_MAX_SPLITS && needs_split(&q0, &q1) {
                let xm = (x0 + x1) * 0.5;
                let qm = ray(xm);
                stack.push((xm, qm.clone(), x1, q1, depth + 1));
                stack.push((x0, q0, xm, qm, depth + 1));
            } else {
                for (ring, p) in rings.iter_mut().zip(q0) {
                    ring.points.push(p);
                }
            }
        }
    }
    rings
}

/// Use the hero opening as a cross-section, with lens distance in place of lathe radius.
/// The 5 px polished lip stays inboard. The remaining 6 px (hood 2) hold the grained face
/// and its outside roll, split equally. Subtract the crown to keep the same 10 px seat.
fn moulding_profile(v: &ViewShape) -> Profile {
    let deck = v.ring - LIP.0 - OPENING;
    let crown = deck * 0.025;
    let mut profile = Rim {
        r_in: LIP.0,
        r_out: v.ring,
        height: MOULD_THICK - crown,
        drop: 0.0,
        crown,
        inner: EdgeSpec::opening(OPENING),
        outer: EdgeSpec::rolled(deck * 0.5),
    }
    .profile();
    // Return up the inside to meet the underside of the gunmetal lip. The hero lathe
    // carries LAND down the last flank. Here the black wall starts at 88% of the opening.
    profile.points[0].z = MOULD_THICK;
    for p in &mut profile.points {
        if p.mat == edge::LAND && p.r < LIP.0 + 0.12 * OPENING - 1e-3 {
            p.mat = edge::WALL;
        }
    }
    profile
}

/// Sweep the stepped section along the actual A70 silhouette. Split only sharp normals,
/// at exactly coincident rows. The polished lip reuses the seat contour point for point.
fn moulding(v: &ViewShape) -> (Mesh, Outline) {
    let profile = moulding_profile(v);
    let offsets: Vec<_> = profile.points.iter().map(|p| p.r).collect();
    let mut rings = contours(v, &offsets);
    let n = rings[0].points.len() as u32;
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let row = |i: usize, mesh: &mut Mesh| {
        let base = mesh.verts.len() as u32;
        let z = profile.points[i].z;
        mesh.verts.extend(rings[i].points.iter().map(|&[x, y]| [x, y, z]));
        base
    };
    let mut inner = row(0, &mut mesh);
    for (i, pair) in profile.points.windows(2).enumerate() {
        if i > 0 && pair[0].sharp {
            inner = row(i, &mut mesh);
        }
        let outer = row(i + 1, &mut mesh);
        for k in 0..n {
            let next = (k + 1) % n;
            // Blender flips screen y. Walk the outer arc forward to face the camera.
            mesh.faces.push(vec![outer + k, outer + next, inner + next, inner + k]);
            mesh.mats.push(pair[0].mat);
        }
        inner = outer;
    }
    (mesh, rings.swap_remove(0))
}

/// The render frame of a view: the lens, its ring and a margin, in local px.
pub(crate) fn frame_rect(v: &ViewShape) -> [f32; 4] {
    let e = v.ring + MARGIN;
    [v.lens[0] - e, v.lens[1] - e, v.lens[2] + e, v.lens[3] + e]
}

/// The surround scene of one view: the anodised moulding and the polished lip.
fn surround_scene(v: &ViewShape) -> Scene {
    let [x0, y0, x1, y1] = frame_rect(v);
    let mut s = Scene::new(
        &format!("retro_cyber_surround_{}", v.name),
        Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE),
    );
    let [cx, cy] = s.frame.centre();
    s.rig = Rig::hero((x1 - x0).max(y1 - y0), LIGHTS[0].1)
        .at(cx, cy, 0.0)
        .power(RIG_POWER);
    s.swing = LIGHTS[1..].iter().map(|(_, a)| *a).collect();
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let (mesh, seat) = moulding(v);
    // Slots follow hero::edge in order. Limit the fine moulded grain to the outer face.
    s.add(Part::mesh(
        "moulding",
        [0.0; 2],
        0.0,
        mesh,
        vec![
            mat::anodised(GRAPHITE).rough(0.30).named("a70_shoulder"),
            mat::brushed([0.16, 0.165, 0.18]).rough(0.34).named("a70_ledge"),
            mat::anodised(GRAPHITE).rough(0.30).named("a70_land"),
            mat::matte([0.012, 0.012, 0.014]).named("a70_wall"),
            mat::leather(GRAPHITE, 1.0).named("a70_moulded"),
        ],
    ));
    s.add(Part::extrude(
        "lip",
        seat,
        MOULD_THICK,
        LIP.1,
        LIP.1 * 0.8,
        mat::polished(metal::GUNMETAL).rough(LIP_ROUGH),
    ));
    s
}

/// The runtime surround: the 16-bit master box-filtered to 1 px per 4K px (premultiplied while
/// it is averaged), with the lens's inside cut out of the alpha (a 1 px feather on the outline),
/// so the cluster draws the ring only.
fn runtime_surround(master: &Img, v: &ViewShape) -> Img {
    let [x0, y0, x1, y1] = frame_rect(v);
    let k = MASTER_SCALE.round().max(1.0) as usize;
    let (w, h) = (((x1 - x0).round()) as usize, ((y1 - y0).round()) as usize);
    let src = master.to_channels(4);
    Img::from_fn(w, h, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = ((x * k + dx).min(src.w - 1), (y * k + dy).min(src.h - 1));
                let a = src.get(sx, sy, 3);
                for (c, slot) in acc.iter_mut().enumerate().take(3) {
                    *slot += src.get(sx, sy, c) * a;
                }
                acc[3] += a;
            }
        }
        let n = (k * k) as f32;
        let a = acc[3] / n;
        let p = (x0 + x as f32 + 0.5, y0 + y as f32 + 0.5);
        let cut = (lens_sdf(v, p) + 0.5).clamp(0.0, 1.0);
        if a <= 1e-5 {
            return [0.0; 4];
        }
        let [r, g, b] = knee([acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3]]);
        [r, g, b, a * cut]
    })
}

/// The static cap on the lip's glints (Asset check A10, per key): an sRGB colour whose relative
/// luminance is over [`KNEE_FROM`] is scaled down along a soft shoulder that never reaches
/// [`KNEE_CEILING`]; its hue stays.
fn knee(c: [f32; 3]) -> [f32; 3] {
    let lin = c.map(img::srgb_decode);
    let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
    if y <= KNEE_FROM {
        return c;
    }
    let room = KNEE_CEILING - KNEE_FROM;
    let shown = KNEE_FROM + room * (1.0 - (-(y - KNEE_FROM) / room).exp());
    let k = shown / y;
    lin.map(|v| img::srgb_encode((v * k).clamp(0.0, 1.0)))
}

/// `light` (`n` x `n`, linear) averaged over [`DRAWN_SCALE`] px squares, as the kit's mip chain
/// averages a texture drawn at that scale.
fn as_drawn(light: &[f32], n: usize) -> Vec<f32> {
    let m = n / DRAWN_SCALE;
    let area = (DRAWN_SCALE * DRAWN_SCALE) as f32;
    (0..m * m)
        .map(|i| {
            let (x0, y0) = ((i % m) * DRAWN_SCALE, (i / m) * DRAWN_SCALE);
            let sum: f32 = (0..DRAWN_SCALE * DRAWN_SCALE)
                .map(|k| light[(y0 + k / DRAWN_SCALE) * n + x0 + k % DRAWN_SCALE])
                .sum();
            sum / area
        })
        .collect()
}

/// Mean and standard deviation.
fn spread(v: &[f32]) -> (f32, f32) {
    let n = v.len().max(1) as f64;
    let mean = v.iter().map(|x| f64::from(*x)).sum::<f64>() / n;
    let var = v.iter().map(|x| (f64::from(*x) - mean).powi(2)).sum::<f64>() / n;
    (mean as f32, var.sqrt() as f32)
}

/// The shipped plate: the powder `master` (linear levels) box-filtered to `n` px, centred on
/// [`PLATE_MEAN`] and scaled so that its light varies by [`GRAIN_STRENGTH`] as drawn, then sRGB
/// encoded as the kit reads it. Both ends are cut alike, so neither tail is favoured.
fn grain_plate(master: &Img, n: usize) -> Img {
    let small = master.resize(n, n, true);
    let light: Vec<f32> = (0..n * n).map(|i| small.get(i % n, i / n, 0)).collect();
    let (mean, sd) = spread(&as_drawn(&light, n));
    let k = GRAIN_STRENGTH / sd.max(1e-6);
    let reach = 1.0 / PLATE_MEAN - 1.0;
    Img::from_fn(n, n, 3, |x, y| {
        let v = PLATE_MEAN * (1.0 + ((light[y * n + x] - mean) * k).clamp(-reach, reach));
        let s = img::srgb_encode(v);
        [s, s, s, 0.0]
    })
}

/// A computed, tileable powder of `n` px at `k` px per plate px, as linear levels: [`GRAINS`]
/// soft round grains per 1024 plate px squared, of random size ([`GRAIN_R`] times `k`) and light
/// (0 to twice [`POWDER_GROUND`]), each laid over the ones before it on the ground, wrapped at
/// the edges, from a fixed seed (splitmix64).
fn powder_source(n: usize, k: f32, seed: u64) -> Img {
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut acc = vec![POWDER_GROUND; n * n];
    let nf = n as f32;
    let k = k.max(1e-3);
    let side = nf / (1024.0 * k);
    let grains = (GRAINS as f32 * side * side).round() as usize;
    for _ in 0..grains {
        let (cx, cy) = (next() * nf, next() * nf);
        let r = k * (GRAIN_R.0 + (GRAIN_R.1 - GRAIN_R.0) * next());
        let light = 2.0 * POWDER_GROUND * next();
        let reach = (r * 2.0).ceil() as isize;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (px, py) = (cx.floor() as isize + dx, cy.floor() as isize + dy);
                let (fx, fy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let w = (-(fx * fx + fy * fy) / (r * r)).exp();
                if w < 0.02 {
                    continue;
                }
                let (x, y) = (px.rem_euclid(n as isize) as usize, py.rem_euclid(n as isize) as usize);
                // A later grain lies over an earlier one: packed powder, not a sum of light.
                let v = &mut acc[y * n + x];
                *v += (light - *v) * w;
            }
        }
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = acc[y * n + x];
        [v, v, v, 0.0]
    })
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let name = path
        .file_name()
        .ok_or_else(|| tool_err("masters", format!("no file name in {}", path.display())))?;
    let to = dest.join(name);
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// Builds the computed grain first, then the Blender surround of each view, and writes the
/// cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("retro_cyber")?;
    let mut rows = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. Computed: the phosphor grain (CPU, exact; no GPU).
    let k = TEXTURE_SIZE as f32 / PLATE_SIZE as f32;
    println!("  computed retro_cyber_phosphor ({TEXTURE_SIZE} px master)");
    let master = powder_source(TEXTURE_SIZE, k, PHOSPHOR_SEED);
    let tex = scratch.join("retro_cyber_phosphor_master.png");
    // The master holds linear levels, so it carries no sRGB tag.
    img::save_png(&master, &tex, true, false)?;
    let plate = grain_plate(&master, PLATE_SIZE);
    let rel = format!("{DIR}/phosphor_grain.png");
    let bytes = img::save_png(&plate, &ctx.abs(&rel), false, true)?;
    rows.push(format!(
        "| `phosphor_grain.png` | grey modulation, tileable | {s}x{s} | {kb} KB | computed:retro_cyber::powder_source ({grains} grains per 1024 px, r {gr0}–{gr1} plate px, seed {seed}) at {master_px} px (linear levels), box-filtered to {s} px, mean {mean} and sd/mean {strength} as drawn in linear light, sRGB, tile seam score {score:.3} | MIT (asset-forge) | tinted fill of every lit bar and segment. Master `computed/{master}` |",
        s = PLATE_SIZE,
        kb = bytes / 1024,
        seed = PHOSPHOR_SEED,
        grains = GRAINS,
        gr0 = GRAIN_R.0,
        gr1 = GRAIN_R.1,
        master_px = TEXTURE_SIZE,
        mean = PLATE_MEAN,
        strength = GRAIN_STRENGTH,
        score = img::tile_seam_score(&plate),
        master = tex.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
    ));
    masters.push((
        tex.clone(),
        format!("phosphor grain (computed, seamless, 16-bit linear levels, {TEXTURE_SIZE} px)"),
    ));
    if let Some(m) = &ctx.paths.masters {
        copy_master(m, "computed", &tex)?;
    }

    // 2. Blender: the surround of each view, one plate per key azimuth.
    for v in &VIEWS {
        let [fx0, fy0, fx1, fy1] = frame_rect(v);
        let [ex0, ey0, ex1, ey1] = v.envelope;
        if fx0 < ex0 - MARGIN || fx1 > ex1 + MARGIN || fy0 < ey0 - MARGIN || fy1 > ey1 + MARGIN {
            return Err(tool_err(
                "retro_cyber",
                format!("the {} surround leaves its envelope", v.name),
            ));
        }
        let scene = surround_scene(v);
        let out = scratch.join(format!("surround_{}", v.name));
        println!("  blender surround_{} ({} azimuths)", v.name, LIGHTS.len());
        let rendered = scene.render(&ctx.paths, &out)?;
        if rendered.beauty.len() != LIGHTS.len() {
            return Err(tool_err(
                "blender",
                format!(
                    "{} surround renders for {}, expected {}",
                    rendered.beauty.len(),
                    v.name,
                    LIGHTS.len()
                ),
            ));
        }
        for ((light, az), master) in LIGHTS.iter().zip(&rendered.beauty) {
            let im = img::load(master)?;
            let small = runtime_surround(&im, v);
            let file = format!("surround_{}_{light}.png", v.name);
            let bytes = img::save_png(&small, &out_dir.join(&file), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha, lens cut out | {w}x{h} | {kb} KB | blender:hero (retro_cyber::surround_scene: mesh moulding within {ring} px surround, {MOULD_THICK} px seat, {OPENING} px stepped opening, anodised graphite shoulder and land, brushed ledge, matte wall, grained face; extrude lip {lw} px, mat::polished gunmetal; Rig::hero key {az}°, Cycles {SAMPLES} samples, ortho {MASTER_SCALE} px per 4K px over x {fx0}..{fx1}, y {fy0}..{fy1}, 16-bit master box-filtered to 1:1) seed=0 | MIT (asset-forge) | the A70 moulding round the lens; blended with the other azimuth by lateral G. Master `hero_retro_cyber_surround_{view}/{mname}` |",
                w = small.w,
                h = small.h,
                kb = bytes / 1024,
                ring = v.ring,
                lw = LIP.0,
                view = v.name,
                mname = master.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            ));
            masters.push((
                master.clone(),
                format!(
                    "{} surround, key {az}° (Blender, 16-bit, {MASTER_SCALE} px per 4K px)",
                    v.name
                ),
            ));
        }
    }

    // 3. The cluster's own ledger.
    let mut md = String::from(
        "# RetroCyber assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber` (recipe `tools/asset-forge/src/recipes/retro_cyber.rs`, hero library `tools/asset-forge/src/hero/`) on the PC's card. The cluster draws a procedural fallback for each when the file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let count = rows.len();
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\retro_cyber\\masters\\`, copied by `--masters retro_cyber`)\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let _ = writeln!(md, "| `{name}` | {what} |");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ ({count} files + ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    fn outline(v: &ViewShape, offset: f32) -> Outline {
        contours(v, &[offset]).remove(0)
    }

    #[test]
    fn the_opening_has_four_measured_bands_and_a_raised_land() {
        for v in &VIEWS {
            let p = moulding_profile(v);
            let mut widths = [0.0; 5];
            let mut floor = MOULD_THICK;
            let mut crest = 0.0_f32;
            for pair in p.points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                assert!(b.r >= a.r && (a.r != b.r || a.z != b.z));
                assert!(a.z >= 0.0 && a.z <= MOULD_THICK);
                if a.r < LIP.0 + OPENING {
                    widths[a.mat as usize] += b.r - a.r;
                    if a.mat == edge::LEDGE {
                        floor = floor.min(a.z);
                    } else if a.mat == edge::LAND {
                        crest = crest.max(a.z);
                    }
                }
            }
            // The 74-degree foot belongs to the ledge, and the metal begins partway
            // up the land. Check visible widths, not overlapping construction marks.
            for (width, target) in widths.into_iter().zip([5.0, 2.8, 1.0, 1.2, 0.0]) {
                assert!((width - target).abs() < 0.01, "{}: {width} vs {target}", v.name);
            }
            let face = MOULD_THICK - (v.ring - LIP.0 - OPENING) * 0.025;
            assert!((face - floor - 6.0).abs() < 0.001);
            assert!((crest - floor - 1.6).abs() < 0.001);
            assert!((crest - p.points[1].z - 3.0).abs() < 0.001);
        }
    }

    #[test]
    fn both_meshes_follow_every_station_and_meet_the_polished_lip() {
        for v in &VIEWS {
            let scene = surround_scene(v);
            let [body, lip] = scene.parts.as_slice() else {
                panic!("expected the moulding and lip")
            };
            let Shape::Mesh(mesh) = &body.shape else {
                panic!("moulding must be a mesh")
            };
            let Shape::Extrude { outline, thick, bevel } = &lip.shape else {
                panic!("expected the polished lip")
            };
            assert_eq!((lip.z, *thick, *bevel), (10.0, 2.5, 2.0));
            assert_eq!(lip.mats, [mat::polished(metal::GUNMETAL).rough(0.2)]);
            assert_eq!(
                body.mats.iter().map(mat::Mat::name).collect::<Vec<_>>(),
                ["a70_shoulder", "a70_ledge", "a70_land", "a70_wall", "a70_moulded"]
            );
            let n = outline.points.len();
            let p = moulding_profile(v);
            assert_eq!(mesh.faces.len(), n * (p.points.len() - 1));
            assert_eq!(mesh.mats.len(), mesh.faces.len());
            for (i, pair) in p.points.windows(2).enumerate() {
                let faces = &mesh.faces[i * n..(i + 1) * n];
                for (k, f) in faces.iter().enumerate() {
                    let next = &faces[(k + 1) % n];
                    assert_eq!((f[1], f[2]), (next[0], next[3]));
                    assert_eq!(mesh.mats[i * n + k], pair[0].mat);
                    let [x, y, z] = mesh.verts[f[3] as usize];
                    if i == 0 {
                        assert_eq!([x, y], outline.points[k]);
                        assert_eq!(z, lip.z);
                    } else {
                        let previous = &mesh.faces[(i - 1) * n + k];
                        assert_eq!(mesh.verts[previous[0] as usize], [x, y, z]);
                    }
                    let [u, w, h] = mesh.verts[f[0] as usize];
                    let [a, b, _] = mesh.verts[f[1] as usize];
                    assert_eq!((z, h), (pair[0].z, pair[1].z));
                    assert!((lens_sdf(v, (u, w)) - pair[1].r).abs() < 0.001);
                    for sample in 1..32 {
                        let t = sample as f32 / 32.0;
                        let xy = (u + (a - u) * t, w + (b - w) * t);
                        let err = (lens_sdf(v, xy) - pair[1].r).abs();
                        assert!(err <= 0.10, "{}: band {i} chord {k} at {t} is {err} px off", v.name);
                    }
                    if pair[1].r > pair[0].r {
                        let [c, d, _] = mesh.verts[f[2] as usize];
                        assert!((a - u) * (y - w) - (b - w) * (x - u) < 0.0, "inverted face {i}/{k}");
                        assert!((x - c) * (b - d) - (y - d) * (a - c) < 0.0, "inverted face {i}/{k}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_outline_is_the_lens_edge_and_the_ring_stays_inside_the_envelope() {
        for v in &VIEWS {
            let lens = outline(v, 0.0);
            assert!(lens.points.len() >= OUTLINE_POINTS);
            for p in &lens.points {
                assert!(
                    lens_sdf(v, (p[0], p[1])).abs() < 0.05,
                    "{}: {p:?} is off the lens edge",
                    v.name
                );
            }
            let ring = outline(v, v.ring);
            let [ex0, ey0, ex1, ey1] = v.envelope;
            for p in &ring.points {
                assert!(
                    p[0] >= ex0 && p[0] <= ex1 && p[1] >= ey0 && p[1] <= ey1,
                    "{}: {p:?} leaves the envelope",
                    v.name
                );
            }
            let [fx0, fy0, fx1, fy1] = frame_rect(v);
            assert!(fx0 >= ex0 - MARGIN && fx1 <= ex1 + MARGIN && fy0 >= ey0 - MARGIN && fy1 <= ey1 + MARGIN);
        }
    }

    #[test]
    fn no_outline_chord_cuts_the_contour() {
        // Asset check 2026-12-22: on the hood, one chord from (801.7, -157.0) to (847.2, -154.5)
        // cut the upper-right arc by 1.26 px.
        for v in &VIEWS {
            for offset in [0.0, LIP.0, v.ring] {
                let o = outline(v, offset);
                let n = o.points.len();
                for i in 0..n {
                    let (a, b) = (o.points[i], o.points[(i + 1) % n]);
                    for t in [0.25_f32, 0.5, 0.75] {
                        let q = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                        let off = (lens_sdf(v, q) - offset).abs();
                        assert!(
                            off <= 0.15,
                            "{} offset {offset}: chord {a:?}..{b:?} is {off} px off",
                            v.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_knee_caps_glints_and_keeps_the_dark_metal() {
        assert_eq!(knee([0.3, 0.3, 0.3]), [0.3, 0.3, 0.3]);
        let y = |c: [f32; 3]| {
            let l = c.map(img::srgb_decode);
            0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
        };
        for c in [[1.0, 1.0, 1.0], [0.9, 0.85, 0.8], [0.6, 0.6, 0.62]] {
            let k = knee(c);
            assert!(
                y(k) < KNEE_CEILING && y(k) >= KNEE_FROM.min(y(c)) - 1e-4,
                "{c:?} -> {k:?}"
            );
        }
        // Brighter in, brighter out.
        assert!(y(knee([1.0; 3])) > y(knee([0.7; 3])));
    }

    #[test]
    fn the_lens_is_stepped_a_raised_centre_over_a_low_strip() {
        for v in &VIEWS {
            let centre_top = ((v.hump.0 + v.hump.1) * 0.5, v.lens[1] + 4.0);
            let side_top = (v.lens[0] + 60.0, v.lens[1] + 4.0);
            let side_strip = (v.lens[0] + 60.0, v.strip_top + 8.0);
            assert!(lens_sdf(v, centre_top) < 0.0, "{}: the raised part", v.name);
            assert!(lens_sdf(v, side_top) > 0.0, "{}: no raised part over the side", v.name);
            assert!(lens_sdf(v, side_strip) < 0.0, "{}: the low strip", v.name);
        }
    }

    #[test]
    fn the_runtime_surround_cuts_the_lens_out_and_keeps_the_ring() {
        let v = &VIEWS[1];
        let [x0, y0, x1, y1] = frame_rect(v);
        let k = MASTER_SCALE as usize;
        let (w, h) = (((x1 - x0) as usize) * k, ((y1 - y0) as usize) * k);
        let master = Img::from_fn(w, h, 4, |_, _| [0.2, 0.2, 0.2, 1.0]);
        let out = runtime_surround(&master, v);
        assert_eq!((out.w, out.h), ((x1 - x0) as usize, (y1 - y0) as usize));
        let at = |lx: f32, ly: f32| out.get((lx - x0) as usize, (ly - y0) as usize, 3);
        assert!(at(0.0, 0.0) < 1e-6, "the lens's inside is cut out");
        assert!(at(v.lens[0] - v.ring * 0.5, 0.0) > 0.99, "the ring stays");
    }

    #[test]
    fn the_powder_is_fixed_by_its_seed_tiles_and_balances_dark_and_bright() {
        let a = powder_source(128, 1.0, 7);
        let b = powder_source(128, 1.0, 7);
        assert_eq!(a.data, b.data);
        assert!(img::tile_seam_score(&a) < 2.0);
        assert!(a.data.iter().all(|v| (0.0..=1.0).contains(v)));
        let dark = a.data.iter().filter(|v| **v < POWDER_GROUND - 0.1).count() as f32;
        let bright = a.data.iter().filter(|v| **v > POWDER_GROUND + 0.1).count() as f32;
        assert!(
            (0.8..1.25).contains(&(bright / dark.max(1.0))),
            "{dark} dark, {bright} bright"
        );
        // At 2 px per plate px the same density and grain size, scaled.
        let c = powder_source(256, 2.0, 7);
        let (ma, sa) = spread(&a.data);
        let (mc, sc) = spread(&c.data);
        assert!(
            (ma - mc).abs() < 0.03 && (sa - sc).abs() < 0.03,
            "{ma} {sa} vs {mc} {sc}"
        );
        assert!(img::tile_seam_score(&c) < 2.0);
    }

    #[test]
    fn the_plate_is_as_even_as_a_lit_tube_with_equal_tails() {
        // Asset check 2026-12-22: sd/mean about 0.03 as drawn, in linear light, bright and dark
        // alike (the photo: 0.026, 2.8 % over +2 sd and 2.2 % under -2 sd).
        let n = 256;
        let plate = grain_plate(&powder_source(n * 4, 4.0, PHOSPHOR_SEED), n);
        // As shipped: 8-bit sRGB, decoded by the sampler.
        let light: Vec<f32> = (0..n * n)
            .map(|i| img::srgb_decode((plate.get(i % n, i / n, 0) * 255.0).round() / 255.0))
            .collect();
        let drawn = as_drawn(&light, n);
        let (mean, sd) = spread(&drawn);
        assert!((mean - PLATE_MEAN).abs() < 0.005, "mean {mean}");
        let strength = sd / mean;
        assert!((0.027..=0.033).contains(&strength), "sd/mean {strength}");
        let share = |f: &dyn Fn(f32) -> bool| drawn.iter().filter(|v| f(**v)).count() as f32 / drawn.len() as f32;
        let (over, under) = (share(&|v| v > mean + 2.0 * sd), share(&|v| v < mean - 2.0 * sd));
        assert!(
            over > 0.01 && under > 0.01 && (0.6..1.7).contains(&(over / under)),
            "{over} over +2 sd, {under} under -2 sd"
        );
        // One drawn pixel to a grain: neighbours hardly follow each other.
        let m = n / DRAWN_SCALE;
        let cov: f32 = (0..m * m)
            .map(|i| (drawn[i] - mean) * (drawn[(i / m) * m + (i + 1) % m] - mean))
            .sum::<f32>()
            / (m * m) as f32;
        assert!(cov / (sd * sd) < 0.5, "neighbours correlate {}", cov / (sd * sd));
        assert!(img::tile_seam_score(&plate) < 2.0);
    }
}
