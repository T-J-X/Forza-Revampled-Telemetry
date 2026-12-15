//! T50Floodlit's bespoke assets (`assets/clusters/t50_floodlit/`, ledger
//! `assets/clusters/t50_floodlit/ASSETS.md`), set `t50_floodlit`, drawn from board v3
//! (`crates/fh6-clusters/src/clusters/t50_floodlit/RESEARCH.md`, "Board v3 and its departures";
//! renders and generator in `D:\FH6\dashes\t50_floodlit\boards\v3\`).
//!
//! - **Pod plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at 1:1
//!   over the whole envelope: the leather pod tube round the dial with its knurled lip (open over
//!   the scale's gap at 3 o'clock, as the car's), the chunky machined bezel, the dark spun face
//!   and the oil tell-tale's lens (no lamps on the crown: the car has none); and the two low
//!   panes either side, each a leather hood with its vent slots, a carbon twill frame and the
//!   black recess of its screen, the inner edge curving round the pod. Rendered at the rest key and
//!   the two G-swing keys; the cluster blends them with lateral G.
//! - **Sprites (same studio, square ortho frames, pivot at the centre):** the tapered milled
//!   aluminium needle with its red tip, and the spun Ø200 gear cap the needle passes under (drawn
//!   above the needle; the kit prints the gear on it).
//!
//! Not here: the two hidden rim lamps' flood, their crescents on the bezel and the needle's two
//! projected shadows (the dash's own light maths, which also ramps the lamps to the shift colour), the marks and numerals, the panes' content, and the hood view (no hood board yet). The
//! leather is the hero library's procedural pebble grain; no ComfyUI texture is needed for a
//! surface this dark at this scale.
//!
//! `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (local
//! card, under the local GPU lock). The cluster draws its procedural hardware when the files are
//! missing.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, BezelSpec, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/t50_floodlit";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// Board v3's layout in local 4K px round the cockpit anchor (1920, 1835), y down: a 440 px dial
/// whose centre is at y 1785, the pod tube `0.6 D` round it, the 420x268 panes either side.
mod g {
    /// Dial diameter and radius.
    pub const D: f32 = 440.0;
    /// See [`D`].
    pub const R: f32 = D * 0.5;
    /// Dial centre.
    pub const C: [f32; 2] = [0.0, -50.0];
    /// Pod tube radius.
    pub const POD: f32 = 0.6 * D;
    /// Pane width, height, centre y and the panes' centre offset in x.
    pub const PANE: [f32; 4] = [420.0, 268.0, 91.2, 0.6 * D + 210.0 + 14.0];
    /// The radius the panes' inner edge follows round the pod.
    pub const RC: f32 = 0.6 * D + 16.0;
    /// The scale: 0 at `START` degrees clockwise from 12, then `SWEEP` degrees to 13 (ref_01).
    pub const START: f32 = 137.0;
    /// See [`START`].
    pub const SWEEP: f32 = 271.0;
    /// The machined bezel's width outside the face.
    pub const BEZEL: f32 = 22.0;
    /// The knurled lip: radii and the gap (degrees clockwise from 12) where it is open, which is
    /// the scale's own gap.
    pub const KNURL: [f32; 4] = [R + BEZEL + 2.0, R + BEZEL + 12.0, START + SWEEP - 360.0, START];
    /// Gear-cap radius (spec: a Ø200 cap).
    pub const HUB: f32 = 100.0;
}

/// A point at `r` px and `deg` degrees clockwise from 12 o'clock round `(cx, cy)` (the board's `P`).
fn polar(cx: f32, cy: f32, r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [cx + r * a.sin(), cy - r * a.cos()]
}

/// `points` as an outline in the library's winding (positive area, as `Outline::rrect`).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// `o` rotated `deg` degrees clockwise on screen round `about`.
fn rotated(o: Outline, deg: f32, about: [f32; 2]) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let points = o
        .points
        .iter()
        .map(|p| {
            let (x, y) = (p[0] - about[0], p[1] - about[1]);
            [about[0] + x * c - y * s, about[1] + x * s + y * c]
        })
        .collect();
    outline(points)
}

/// One pane (`side` -1 left, 1 right) grown by `pad` px: a rectangle whose inner edge follows the
/// circle of radius `RC` round the pod, clamped 36 px into the pane.
fn pane(side: f32, pad: f32) -> Outline {
    let [pw, ph, pcy, pdx] = g::PANE;
    let cx = side * pdx;
    let (x0, y0, y1) = (cx - pw * 0.5, pcy - ph * 0.5, pcy + ph * 0.5);
    let outer = if side < 0.0 { x0 - pad } else { x0 + pw + pad };
    let edge = |y: f32| {
        let dx = (g::RC * g::RC - (y - g::C[1]).powi(2)).max(0.0).sqrt();
        if side < 0.0 {
            (g::C[0] - dx).min(x0 + pw + 36.0) + pad
        } else {
            (g::C[0] + dx).max(x0 - 36.0) - pad
        }
    };
    let mut pts = vec![[outer, y0 - pad]];
    for k in 0..=24 {
        let y = y0 - pad + (y1 - y0 + 2.0 * pad) * k as f32 / 24.0;
        // Shrink the inner edge with the pad too: a grown pane moves away from the pod.
        pts.push([edge(y) - side * 2.0 * pad, y]);
    }
    pts.push([outer, y1 + pad]);
    outline(pts)
}

/// The materials.
mod m {
    use super::{mat, metal, Mat};

    /// The pod's and hoods' black leather.
    pub fn leather() -> Mat {
        mat::leather([0.006, 0.0065, 0.0075], 3.0).named("leather_black")
    }
    /// The chunky machined bezel: dark turned aluminium, lit only where a lamp or the studio
    /// falls on it.
    pub fn bezel() -> Mat {
        mat::brushed([0.09, 0.095, 0.10]).rough(0.28).named("bezel_machined")
    }
    /// The bezel's polished inner chamfer, the edge the lamps graze.
    pub fn chamfer() -> Mat {
        mat::polished(metal::GUNMETAL).named("bezel_chamfer")
    }
    /// The knurl ribs.
    pub fn knurl() -> Mat {
        mat::brushed([0.10, 0.105, 0.11]).rough(0.4).named("knurl_rib")
    }
    /// Recess black.
    pub fn recess() -> Mat {
        // Shading-free black: a glossy coat mirrors the studio softbox and reads mid-grey.
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// Walls in shadow.
    pub fn wall() -> Mat {
        mat::matte([0.010, 0.010, 0.011]).named("wall")
    }
}

/// The cockpit pod plate.
fn plate_scene() -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new("t50_plate_cockpit", fr);
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    let top = 14.0;
    // The panes: leather hood, vent slots, carbon frame, screen recess.
    let [pw, _, pcy, pdx] = g::PANE;
    for side in [-1.0_f32, 1.0] {
        let tag = if side < 0.0 { "l" } else { "r" };
        sc.add(Part::extrude(
            &format!("pane_{tag}_hood"),
            pane(side, 10.0),
            -4.0,
            top + 4.0,
            5.0,
            m::leather(),
        ));
        sc.add(Part::extrude(
            &format!("pane_{tag}_frame"),
            pane(side, 3.0),
            top,
            1.6,
            0.8,
            mat::carbon(10.0).named("pane_frame_carbon"),
        ));
        sc.add(Part::extrude(
            &format!("pane_{tag}_screen"),
            pane(side, 0.0),
            top + 1.6,
            0.3,
            0.0,
            m::recess(),
        ));
        let (x0, y0) = (side * pdx - pw * 0.5, pcy - g::PANE[1] * 0.5);
        for k in 0..22 {
            let vx = x0 + 20.0 + 16.0 * k as f32;
            if vx > x0 + pw - 24.0 {
                break;
            }
            // Keep the slots on the hood clear of the pod side.
            if (vx - g::C[0]).abs() < g::RC + 30.0 {
                continue;
            }
            sc.add(Part::extrude(
                &format!("pane_{tag}_vent{k}"),
                Outline::rrect(vx + 4.5, y0 - 5.0, 9.0, 4.0, 2.0, 2),
                top,
                0.3,
                0.0,
                m::recess(),
            ));
        }
    }
    // The pod tube: leather from the lip to its outer wall, rising above the panes.
    let [cx, cy] = g::C;
    sc.add(Part::ring(
        "pod",
        [cx, cy],
        -4.0,
        g::R + 10.0,
        g::POD,
        top + 12.0,
        m::leather(),
    ));
    // The knurled lip, open over the gap: one radial rib every 2°.
    let [k0, k1, gap0, gap1] = g::KNURL;
    for k in 0..180 {
        let a = 2.0 * k as f32;
        if a > gap0 && a < gap1 {
            continue;
        }
        let c = polar(cx, cy, 0.5 * (k0 + k1), a);
        let rib = Outline::rrect(c[0], c[1], 1.4, k1 - k0, 0.6, 2);
        sc.add(Part::extrude(
            &format!("knurl{k}"),
            rotated(rib, a, c),
            top + 7.6,
            0.8,
            0.3,
            m::knurl(),
        ));
    }
    // The chunky machined bezel round the face.
    let spec = BezelSpec {
        r_in: g::R,
        r_out: g::R + g::BEZEL,
        height: 9.0,
        drop: 4.0,
        chamfer_in: 3.0,
        chamfer_out: 2.0,
        fillet: 0.8,
        step: 0.0,
    };
    sc.add(Part::bezel(
        "bezel",
        [cx, cy],
        top + 3.0,
        spec,
        [m::bezel(), m::chamfer(), m::wall(), m::bezel()],
    ));
    // The face: a dark navy spun disc (the lamps bring the grain out at run time).
    sc.add(Part::face(
        "face",
        [cx, cy],
        top,
        g::R,
        mat::spun([0.010, 0.020, 0.045]).rough(0.24).named("face_spun"),
    ));
    // The oil tell-tale's lens above the cap.
    let oil = [cx, cy - 150.0];
    sc.add(Part::ring("oil_setting", oil, top, 7.0, 9.0, 1.2, m::chamfer()));
    sc.add(Part::dome(
        "oil_lens",
        oil,
        top,
        7.0,
        2.4,
        0.5,
        [mat::led_cap([0.14, 0.03, 0.01], 0.0).named("oil_lens"), m::chamfer()],
    ));
    sc
}

/// One sprite: a square ortho frame of `size` px round the pivot at the origin.
struct Sprite {
    file: &'static str,
    size: f32,
    what: &'static str,
    parts: Vec<Part>,
}

/// The sprites: the needle (turned at run time) and the gear cap above it.
fn sprites() -> Vec<Sprite> {
    let r = g::R;
    let needle = vec![
        Part::mesh(
            "needle",
            [0.0, 0.0],
            2.0,
            geom::blade(-12.0, 0.91 * r, 2.4, 0.12, 1.2, 0.0),
            vec![
                mat::machined_alu().named("needle_milled"),
                mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
                m::wall(),
            ],
        ),
        Part::mesh(
            "needle_tip",
            [0.0, 0.0],
            2.6,
            geom::blade(0.91 * r, 0.95 * r, 1.1, 0.1, 0.6, 0.0),
            vec![
                mat::enamel([0.75, 0.04, 0.025]).named("tip_red"),
                mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
                m::wall(),
            ],
        ),
    ];
    let cap = vec![Part::dome(
        "gear_cap",
        [0.0, 0.0],
        6.0,
        g::HUB,
        10.0,
        3.5,
        [
            mat::spun(metal::ALUMINIUM).rough(0.3).named("cap_spun"),
            mat::polished(metal::ALUMINIUM).named("cap_chamfer"),
        ],
    )];
    vec![
        Sprite {
            file: "needle",
            size: 2.0 * (0.95 * r + 6.0),
            what: "the tapered milled aluminium needle with its red tip",
            parts: needle,
        },
        Sprite {
            file: "gear_cap",
            size: 2.0 * (g::HUB + 6.0),
            what: "the spun aluminium Ø200 gear cap over the hub (drawn above the needle)",
            parts: cap,
        },
    ]
}

/// Copies the rest key and the swing keys of `out` into the repo as `<file>_k<i>.png`, with a
/// ledger row each.
fn keep(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    file: &str,
    what: &str,
    rows: &mut Vec<String>,
) -> Result<()> {
    let keys: Vec<f32> = core::iter::once(crate::hero::rig::SWING[0])
        .chain(sc.swing.iter().copied())
        .collect();
    for (i, path) in out.beauty.iter().enumerate() {
        let im = img::load(path)?.to_channels(4);
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\t50_floodlit\\masters\\hero_{}\\beauty_{i}.png`, ortho 1:1) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            keys.get(i).copied().unwrap_or(0.0),
        ));
    }
    Ok(())
}

/// Builds the pod plate and the sprites, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("t50_floodlit")?;
    let mut rows = Vec::new();
    let plate = plate_scene();
    println!("  blender pod plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep(
        ctx,
        &plate,
        &out,
        "plate_cockpit",
        "the cockpit pod plate: leather pod with a knurled lip open over the scale gap, chunky machined bezel, dark spun face, oil lens, two panes (leather hood, vents, carbon frame, screen recess)",
        &mut rows,
    )?;
    for sp in sprites() {
        let mut sc = Scene::new(&format!("t50_{}", sp.file), Frame::square(0.0, 0.0, sp.size));
        sc.samples = SAMPLES;
        sc.passes = Passes {
            beauty: true,
            swing: true,
            data: false,
            ao: false,
            rmh: false,
            emission: false,
        };
        for p in sp.parts {
            sc.add(p);
        }
        println!("  blender sprite {}", sp.file);
        let out = sc.render(&ctx.paths, &scratch.join(sp.file))?;
        keep(ctx, &sc, &out, sp.file, sp.what, &mut rows)?;
    }
    let mut md = String::from(
        "# T50Floodlit assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit` (recipe `tools/asset-forge/src/recipes/t50_floodlit.rs`, from board v3). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, sprites, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fits_the_envelope() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        for side in [-1.0_f32, 1.0] {
            let o = pane(side, 10.0);
            assert!(o.area() > 0.0);
            let (x0, y0, x1, y1) = o.bounds();
            assert!(
                x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
                "{x0} {y0} {x1} {y1}"
            );
        }
        assert!(g::C[1] - g::POD > ey && g::C[1] + g::POD < ey + eh);
    }

    #[test]
    fn the_pane_edge_clears_the_pod() {
        for side in [-1.0_f32, 1.0] {
            for p in pane(side, 0.0).points {
                let d = ((p[0] - g::C[0]).powi(2) + (p[1] - g::C[1]).powi(2)).sqrt();
                assert!(d >= g::POD - 1.0, "{p:?} at {d}");
            }
        }
    }

    #[test]
    fn the_scene_and_sprites_are_complete() {
        assert!(plate_scene().parts.len() > 120);
        // The knurl stays open over the scale's gap.
        let [_, _, gap0, gap1] = g::KNURL;
        assert!((gap1 - gap0 - (360.0 - g::SWEEP)).abs() < 1e-3);
        assert_eq!(sprites().len(), 2);
    }
}
