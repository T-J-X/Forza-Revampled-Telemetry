//! What the two columns stand in: a flat ring round the whole dash, the arc between the windings with
//! its twelve chambers of dark glass and the keystone, and under each column a block with the tyre lamps.
//!
//! All of it faces the driver, so it lies flat under the light of TJX's film, as the film's own housing
//! does. The columns have a scene of their own ([`super::column`]) with the same light turned to it.
//! Lengths are 4K px round the dash's anchor, x right and y down.
use super::MASTERS_SUB;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::edge::{EdgeSpec, Plate};
use crate::hero::film::Metals;
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline};
use crate::hero::lens::{channel, Form, Glass, LensSpec, OFF};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::{ship, Passes, Scene};
use crate::img;
use std::f32::consts::{PI, TAU};

/// Px of the picture to one px of the screen: what [`ship::film`] takes.
const SCALE: f32 = 2.0;
/// Middle of the ring, half its width and height over all.
const RING: [f32; 4] = [0.0, -28.0, 694.0, 310.0];
/// Width of the ring's metal, and how far its face stands up.
const RIM: [f32; 2] = [40.0, 16.0];
/// The polished bead round the opening: its width, how far it stands over the flange, and the dark groove
/// between the two. It is the display's own rim, so it stays when the driver switches the frame off.
const BEAD: [f32; 3] = [9.0, 4.0, 1.0];
/// Radius of the flange's edge at that groove.
const FLANGE_EDGE: f32 = 1.0;
/// Bolts round the ring, and the radius of a head.
const BOLTS: (usize, f32) = (14, 6.0);

/// The circle of the rev arc: how far its middle lies under the anchor, and its radius (`g::ARC_C`,
/// `g::ARC_R` of the dash).
const ARC: [f32; 2] = [1152.33, 1420.33];
/// The arc's body: how far it reaches to either side of the crown, half its height, foot and thickness.
const BODY: [f32; 4] = [262.0, 12.0, 4.0, 14.0];
/// Chambers of one side: how many, where along the arc they begin and end, and the rib between two.
const CHAMBERS: (usize, [f32; 2], f32) = (6, [25.0, 234.0], 4.0);
/// Height of a chamber and the radius of its corners.
const CHAMBER: [f32; 2] = [10.0, 2.4];
/// The keystone's block: half its width at the top and at the foot, how far it stands over and under the
/// arc's line, its foot and thickness.
const KEY: [f32; 6] = [22.0, 18.0, 17.0, 13.0, 4.0, 19.0];
/// The keystone's window: width, height, corner, and how far its middle stands over the arc's line.
const KEY_WINDOW: [f32; 4] = [30.0, 16.0, 3.0, 2.0];

/// Centre line of a column (`g::COL_X`), and of its tie rods to either side of that.
const COLUMN: [f32; 2] = [305.0, 43.0];
/// An upper winding as the arc sees it: how high its axis stands over the ground, its radius, and from where
/// to where it reaches.
const WINDING: (f32, f32, [f32; 2]) = (59.0, 64.0, [-272.4, -239.6]);
/// The tyre lamps' block: height of its middle on the screen, width, height, corner, foot, thickness.
const BLOCK: [f32; 6] = [173.0, 108.0, 32.0, 7.0, 2.0, 14.0];
/// A tyre lamp: width, height, corner; then the steps from one to the next, across and down.
const LAMP: [f32; 5] = [19.0, 8.0, 2.6, 25.0, 14.0];

/// The three groups of lamps, a channel of the light pass each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lamps {
    Chambers,
    Keystone,
    Tyres,
}

impl Lamps {
    fn light(self, on: bool) -> [f32; 3] {
        if on {
            channel(self as usize, 0)
        } else {
            OFF
        }
    }
}

/// The ring's outline, `inward` px inside its outer border.
fn ring(inward: f32) -> Outline {
    let [x, y, w, h] = RING;
    let (w, h) = (w - inward, h - inward);
    Outline::rrect(x, y, 2.0 * w, 2.0 * h, h, 72)
}

/// The point `s` px along a line `inward` px inside the ring's border, clockwise from the top.
fn along_ring(s: f32, inward: f32) -> [f32; 2] {
    let [x, y, w, h] = RING;
    let r = h - inward;
    let (flat, cap) = (w - h, PI * r);
    let mut s = s.rem_euclid(4.0 * flat + 2.0 * cap);
    if s < flat {
        return [x + s, y - r];
    }
    s -= flat;
    for side in [1.0, -1.0_f32] {
        if s < cap {
            let (sin, cos) = (s / r).sin_cos();
            return [x + side * (flat + r * sin), y - side * r * cos];
        }
        s -= cap;
        if side > 0.0 {
            if s < 2.0 * flat {
                return [x + flat - s, y + r];
            }
            s -= 2.0 * flat;
        }
    }
    [x - flat + s, y - r]
}

/// Where the bolts sit: evenly spaced, none at the crown.
fn bolts() -> Vec<[f32; 2]> {
    // The middle of the flat between the border and the groove.
    let inward = 0.5 * (EdgeSpec::railed().reach() + RIM[0] - BEAD[0] - BEAD[2] - FLANGE_EDGE);
    let [_, _, w, h] = RING;
    let round = 4.0 * (w - h) + TAU * (h - inward);
    let step = round / BOLTS.0 as f32;
    (0..BOLTS.0)
        .map(|k| along_ring((k as f32 + 0.5) * step, inward))
        .collect()
}

/// The point `s` px along the arc from the crown (positive to the right) and `up` px over its line.
fn on_arc(s: f32, up: f32) -> [f32; 2] {
    let (sin, cos) = (s / ARC[1]).sin_cos();
    [(ARC[1] + up) * sin, ARC[0] - (ARC[1] + up) * cos]
}

/// A window with round corners, turned by `deg` clockwise.
fn window(at: [f32; 2], [w, h]: [f32; 2], corner: f32, deg: f32) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let corners = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| {
        let (x, y) = (x * 0.5, y * 0.5);
        [at[0] + x * c - y * s, at[1] + x * s + y * c]
    });
    Outline::rounded(&corners, corner)
}

/// The twelve chambers from left to right: where along the arc the middle of each lies, and their length.
fn chambers() -> (Vec<f32>, f32) {
    let (n, [from, to], rib) = CHAMBERS;
    let pitch = (to - from + rib) / n as f32;
    let right = (0..n).map(|k| from + (pitch - rib) * 0.5 + pitch * k as f32);
    let mut all: Vec<f32> = right.clone().map(|s| -s).chain(right).collect();
    all.sort_by(f32::total_cmp);
    (all, pitch - rib)
}

/// A lens of dark glass in a window that is cut for it: the glass, and the black joint round it.
fn lens(
    name: &str,
    at: [f32; 2],
    [w, h, corner]: [f32; 3],
    deg: f32,
    top: f32,
    seat: EdgeSpec,
    light: [f32; 3],
) -> Vec<Part> {
    let spec = LensSpec::new(Form::Rect { w, h, corner }, Glass::Smoked)
        .dome(h * 0.12)
        .seat(seat);
    let mut out: Vec<Part> = spec
        .parts(name, at, top, light)
        .into_iter()
        .filter(|p| p.name == name)
        .map(|p| p.rotated(deg))
        .collect();
    out.push(Part::extrude(
        &format!("{name}_joint"),
        window(at, [w, h], corner, deg),
        top - 6.0,
        1.0,
        0.0,
        mat::matte([0.002, 0.002, 0.002]).named("joint"),
    ));
    out
}

/// A round rod up the screen at `x`, its middle `z` px over the ground.
fn upright(name: &str, x: f32, [from, to]: [f32; 2], z: f32, r: f32, mat: &Mat) -> Part {
    const SIDES: u32 = 20;
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for y in [from, to] {
        m.verts.extend((0..SIDES).map(|k| {
            let (s, c) = (TAU * k as f32 / SIDES as f32).sin_cos();
            [x + r * c, y, z + r * s]
        }));
    }
    for k in 0..SIDES {
        let next = (k + 1) % SIDES;
        m.faces.push(vec![k, k + SIDES, next + SIDES, next]);
        m.mats.push(0);
    }
    Part::mesh(name, [0.0, 0.0], 0.0, m, vec![mat.clone()])
}

/// Where the tie rods begin, under the bead, and where they end, inside the block.
fn rods_reach() -> [f32; 2] {
    [RING[1] - RING[3] + RIM[0] - 0.5 * BEAD[0], BLOCK[0]]
}

/// Dark titanium, cool as the film's own housing. The film's light stands low, so that a real metal comes
/// out dark with gleaming edges; black titanium under it is black, and bare titanium is brown beside the
/// film (sketches of 2026-12-22).
fn titanium() -> Metals {
    let mut m = Metals::aluminium();
    m.body = m.body.color([0.40, 0.42, 0.455]).rough(0.32).named("ti_body");
    m.rim = m.body.clone();
    m.edge = m.edge.color(super::column::EDGE).named("ti_edge");
    m
}

/// An empty scene over the part of the dash from `(x, y)`, `w` by `h` px.
fn stage(name: &str, [x, y, w, h]: [f32; 4]) -> Scene {
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(SCALE));
    s.rig = Rig::film(1240.0);
    s.rig.exposure += super::column::LIFT;
    s.eye = Some([0.0, -40.0, 1300.0]);
    s.swing.clear();
    s.samples = 160;
    s.passes = Passes::BEAUTY;
    s
}

/// The whole dash, with room round the ring.
const ALL: [f32; 4] = [-728.0, -344.0, 1456.0, 632.0];
/// The arc, the rods and the lamps, without the ring.
const INSIDE: [f32; 4] = [-384.0, -336.0, 768.0, 536.0];

/// The bead: half round and polished, as the rim of the film's dials. It gleams where it faces the key and
/// goes dark round the other side.
fn bead(m: &Metals) -> Result<Part> {
    let [wide, over, _] = BEAD;
    let round = EdgeSpec::rolled(0.48 * wide);
    let plate = Plate::new(ring(RIM[0] - wide), RIM[1] + over)
        .border(round)
        .opening(ring(RIM[0]), round)
        .crowned(0.0, 0.0);
    // Softer than the other edges, since a mirror this narrow shows two hairlines and a dark middle, and
    // darker, so that the bead alone keeps under the cap of a part that never moves (p95 0.20).
    let polished = m.edge.clone().color([0.57, 0.59, 0.63]).rough(0.30).named("bead");
    let mats = [
        polished.clone(),
        polished.clone(),
        polished.clone(),
        m.wall.clone(),
        polished,
    ];
    Part::machined("bead", 0.0, &plate, &mats)
}

/// The first ground: the bead in a flange of dark titanium, whose border has the three fine lines of light
/// of the film's housing, with its bolts.
fn titanium_ring() -> Result<Scene> {
    let m = titanium();
    let mut s = stage("solaris_ground_ring", ALL);
    let plate = Plate::new(ring(0.0), RIM[1])
        .border(EdgeSpec::railed())
        .opening(ring(RIM[0] - BEAD[0] - BEAD[2]), EdgeSpec::rolled(FLANGE_EDGE))
        .crowned(1.4, 11.0);
    for (k, at) in bolts().into_iter().enumerate() {
        let z = plate.face(at[0], at[1]);
        // Heads stand as they were tightened: no two alike.
        s.parts
            .extend(m.screw(&format!("bolt_{k}"), at, z, BOLTS.1, 37.0 * k as f32));
    }
    s.add(m.shell("ring", &plate)?);
    s.add(bead(&m)?);
    Ok(s)
}

/// The second ground, the frame switched off: the bead alone, at the same place.
fn bead_alone() -> Result<Scene> {
    let mut s = stage("solaris_ground_edge", ALL);
    s.add(bead(&titanium())?);
    Ok(s)
}

/// The arc with its chambers and the keystone, the rods, and the tyre lamps. `on` lights them all, each
/// group in a channel of its own.
fn machine(on: bool) -> Result<Scene> {
    let m = titanium();
    let mut s = stage("solaris_machine", INSIDE);
    let [wall, _, _, dark, _] = m.slots();
    let bright = mat::polished(super::column::EDGE).rough(0.15).named("key_edge");

    // The arc, let into the windings at both ends.
    let [reach, half, foot, thick] = BODY;
    let steps = (reach / 4.0) as i32;
    let line = |up: f32| (-steps..=steps).map(move |k| on_arc(reach * k as f32 / steps as f32, up));
    let outline = Outline::closed(line(half).chain(line(-half).rev()).collect());
    let seat = EdgeSpec::rolled(1.5);
    let mut arc = Plate::new(outline, thick)
        .border(EdgeSpec::rolled(3.0))
        .crowned(0.0, 0.0);
    let (places, long) = chambers();
    let [high, corner] = CHAMBER;
    for (k, &at) in places.iter().enumerate() {
        let deg = (at / ARC[1]).to_degrees();
        let mid = on_arc(at, 0.0);
        arc = arc.opening(window(mid, [long, high], corner, deg), seat);
        let light = Lamps::Chambers.light(on);
        let name = format!("chamber_{k}");
        s.parts
            .extend(lens(&name, mid, [long, high, corner], deg, foot + thick, seat, light));
    }
    s.add(Part::machined("arc", foot, &arc, &m.slots())?);

    // The keystone: a wedge that stands over the arc, with the one lamp that strobes.
    let [top, low, over, under, foot, thick] = KEY;
    let [w, h, corner, up] = KEY_WINDOW;
    let wedge = [(-top, over), (top, over), (low, -under), (-low, -under)].map(|(x, up)| on_arc(x, up));
    let mid = on_arc(0.0, up);
    let key = Plate::new(Outline::rounded(&wedge, 3.0), thick)
        .border(EdgeSpec::rolled(2.0))
        .opening(window(mid, [w, h], corner, 0.0), seat)
        .crowned(0.0, 0.0);
    let mats = [bright.clone(), wall.clone(), bright, dark, m.body.clone()];
    s.add(Part::machined("keystone", foot, &key, &mats)?);
    s.parts.extend(lens(
        "key",
        mid,
        [w, h, corner],
        0.0,
        foot + thick,
        seat,
        Lamps::Keystone.light(on),
    ));

    // The upper windings are not in this picture, but the arc's ends lie in their shade.
    let copper = mat::polished(metal::COPPER).rough(0.3).named("winding");
    let (z, r, reach) = WINDING;
    for side in [-1.0, 1.0_f32] {
        let name = format!("winding_{side}");
        s.add(upright(&name, side * COLUMN[0], reach, z, r, &copper).unseen());
    }

    let steel = mat::polished(metal::GUNMETAL).rough(0.18).named("rod");
    let [y, w, h, corner, foot, thick] = BLOCK;
    let [lamp_w, lamp_h, lamp_corner, across, down] = LAMP;
    for side in [-1.0, 1.0_f32] {
        let cx = side * COLUMN[0];
        // The rods hang from the ring, whose picture lies over their upper ends, run behind the coils
        // and carry the block.
        for rod in [-1.0, 1.0_f32] {
            let x = cx + rod * COLUMN[1];
            s.add(upright(&format!("rod_{side}_{rod}"), x, rods_reach(), 7.0, 1.6, &steel));
        }
        let mut block = Plate::new(Outline::rrect(cx, y, w, h, corner, 12), thick)
            .border(EdgeSpec::rolled(2.6))
            .crowned(0.0, 0.0);
        for k in 0..8 {
            let at = [cx + across * ((k % 4) as f32 - 1.5), y + down * ((k / 4) as f32 - 0.5)];
            block = block.opening(window(at, [lamp_w, lamp_h], lamp_corner, 0.0), seat);
            s.parts.extend(lens(
                &format!("tyre_{side}_{k}"),
                at,
                [lamp_w, lamp_h, lamp_corner],
                0.0,
                foot + thick,
                seat,
                Lamps::Tyres.light(on),
            ));
        }
        s.add(Part::machined(&format!("block_{side}"), foot, &block, &m.slots())?);
    }
    Ok(s)
}

/// The scenes of this file, by the name of the layer they give. Each is a job for `--only` as well, since
/// `asset-forge --sketch` draws one scene a run. In `machine_light` red is the chambers' light, green the
/// keystone's, blue the tyre lamps'.
pub const SCENES: [&str; 4] = ["ground_ring", "ground_edge", "machine", "machine_light"];

/// Renders `scenes` and writes their layers at the size on the screen beside the columns' own.
pub fn look(ctx: &Ctx, scenes: &[&str]) -> Result<()> {
    let dir = ctx.scratch(&format!("{MASTERS_SUB}_{}", super::column::LOOK))?;
    let out = dir.join("layers");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    for stem in scenes {
        let scene = match *stem {
            "ground_ring" => titanium_ring()?,
            "ground_edge" => bead_alone()?,
            "machine" => machine(false)?,
            _ => machine(true)?.light_pass(),
        };
        let done = scene.render(&ctx.paths, &dir.join(stem))?;
        let layer = out.join(format!("{stem}.png"));
        for (i, key) in done.beauty.iter().enumerate() {
            img::save_png(&ship::film(&img::load(key)?, i as u32), &layer, false, true)?;
        }
        if let Some(light) = &done.emission {
            let small = img::box_down(&img::load(light)?.to_channels(4), SCALE as usize);
            img::save_png(&small, &layer, true, true)?;
        }
        println!("  {stem}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    #[test]
    fn every_word_ends_24_px_inside_the_ring() {
        let inner = ring(RIM[0]);
        // Board r6: the logo zone and the squeeze readout stand mirrored round x = 512, clear of the
        // columns; torque and power as on r5.
        for (what, [x0, y0, x1, y1]) in [
            ("logo", [-622.0, -88.0, -402.0, -44.0]),
            ("squeeze", [400.0, -96.0, 480.0, -72.0]),
            ("its label", [400.0, -60.0, 625.0, -38.0]),
            ("torque", [-375.0, 197.0, -235.0, 217.0]),
            ("power", [235.0, 197.0, 375.0, 217.0]),
        ] {
            for (x, y) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                let room = inner.inner(x, y);
                assert!(room >= 24.0, "{what} at {x} {y}: {room}");
            }
        }
    }

    #[test]
    fn the_ring_stays_in_the_cockpit_envelope_and_its_bolts_on_its_metal() {
        let (x0, y0, x1, y1) = ring(0.0).bounds();
        assert!(x0 >= -768.0 && x1 <= 768.0 && y0 >= -368.0 && y1 <= 288.0);
        let (outer, inner) = (ring(0.0), ring(RIM[0] - BEAD[0] - BEAD[2]));
        let all = bolts();
        assert_eq!(all.len(), BOLTS.0);
        for [x, y] in &all {
            // A seat is 1.62 radii wide and stands on the flat between the border and the groove.
            let seat = 1.62 * BOLTS.1;
            assert!(outer.inner(*x, *y) - EdgeSpec::railed().reach() > seat - 0.1, "{x} {y}");
            assert!(-inner.inner(*x, *y) - FLANGE_EDGE > seat - 0.1, "{x} {y}");
            // Each has its mirror image.
            assert!(all.iter().any(|q| (q[0] + x).abs() < 0.1 && (q[1] - y).abs() < 0.1));
        }
    }

    #[test]
    fn no_rod_ends_in_nothing() {
        let [from, to] = rods_reach();
        let [y, w, h, ..] = BLOCK;
        assert!(to > y - h * 0.5 + 3.0 && to < y + h * 0.5 - 3.0);
        assert!(COLUMN[1] < w * 0.5 - 3.0);
        for x in [-COLUMN[1], COLUMN[1]].map(|rod| COLUMN[0] + rod) {
            // Under the bead, which is there with the frame and without it.
            assert!(ring(RIM[0] - BEAD[0]).inner(x, from) > 2.0 && ring(RIM[0]).inner(x, from) < -2.0);
        }
        assert!(INSIDE[1] < from && INSIDE[1] + INSIDE[3] > y + h * 0.5);
    }

    #[test]
    fn twelve_chambers_stand_clear_of_the_windings_and_of_the_keystone() {
        let (all, long) = chambers();
        assert_eq!(all.len(), 12);
        for (k, s) in all.iter().enumerate() {
            assert!(s.abs() - long * 0.5 >= KEY[0] + 2.0, "{s}");
            // A cheek of the winding is 64 px wide on either side of its axis.
            assert!(on_arc(s.abs() + long * 0.5, 0.0)[0] <= COLUMN[0] - 64.0 - 5.0, "{s}");
            if k > 0 {
                assert!(s - all[k - 1] - long >= CHAMBERS.2 - 0.01);
            }
        }
        assert!(all.iter().zip(all.iter().rev()).all(|(a, b)| (a + b).abs() < 1e-3));
        // The one piece that strobes stays under 42 px.
        const { assert!(KEY_WINDOW[0] <= 42.0 && KEY_WINDOW[1] <= 42.0) };
        // The crown and the ends are the board's.
        assert!((on_arc(0.0, 0.0)[1] + 268.0).abs() < 0.01);
        assert!((on_arc(260.0, 0.0)[1] + 244.0).abs() < 0.3);
    }

    #[test]
    fn every_scene_builds_and_a_lit_lamp_has_its_own_channel() -> Result<()> {
        for s in [titanium_ring()?, bead_alone()?, machine(false)?, machine(true)?] {
            let mut names: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
            let all = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), all, "{}", s.name);
            for p in &s.parts {
                if let Shape::Mesh(m) = &p.shape {
                    assert!(m.verts.iter().flatten().all(|v| v.is_finite()), "{}", p.name);
                    assert!(m.verts.len() < 2_000_000, "{}: {}", p.name, m.verts.len());
                }
            }
        }
        assert_eq!(Lamps::Chambers.light(true), [1.0, 0.0, 0.0]);
        assert_eq!(Lamps::Keystone.light(true), [0.0, 1.0, 0.0]);
        assert_eq!(Lamps::Tyres.light(true), [0.0, 0.0, 1.0]);
        assert_eq!(Lamps::Tyres.light(false), OFF);
        Ok(())
    }
}
