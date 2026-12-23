//! AmgMbuxClassic's display as Blender scenes: what its parts are made of ([`super::shape`] has their
//! form), the light they stand in, and the pictures the recipe takes of them.
//!
//! The light is the film's own ([`Rig::film`]), turned down, and five windows close to the display. A
//! wide lamp far away leaves a long straight edge one even grey; the light of a near window begins
//! somewhere on the metal, is brightest at one place and dies away.
use super::shape;
use super::{ENVELOPE, GLOW_BOX, GLOW_SCALE, MASTER_SCALE, NEEDLE_BOX, NEEDLE_SCALE, SPEEDO_AT, TACH_AT};
use crate::hero::frame::{self, Frame};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use serde_json::json;
use std::f32::consts::PI;

/// Where the driver's eye stands: over this point (local px) and this far away. Every flat face then
/// shows another piece of the room at each place, as it does in the car.
const EYE: [f32; 3] = [0.0, -40.0, 1300.0];
/// The film's own exposure (stops). The highlights are rolled off when the picture is finished.
const STOPS: f32 = -3.0;
/// How much there is of each of the film's lights, and of its studio.
const FILM: [(&str, f32); 9] = [
    ("key", 0.23),
    ("sky", 0.37),
    ("sky2", 0.37),
    ("rim", 0.92),
    ("kick", 0.92),
    ("cyc_n", 0.11),
    ("cyc_e", 0.11),
    ("cyc_s", 0.11),
    ("cyc_w", 0.11),
];
const STUDIO: f32 = 0.92;
/// Cycles samples of a plate, and of a shadow, which has no grain of its own to hide.
const SAMPLES: u32 = 384;
const SHADOW_SAMPLES: u32 = 192;

/// A window near the display: azimuth and elevation (degrees), distance and size (in widths of the
/// envelope), power and colour.
struct Window {
    name: &'static str,
    at: [f32; 2],
    dist: f32,
    size: [f32; 2],
    power: f32,
    tint: [f32; 3],
}

/// Warm daylight from the upper left, and the cooler light of the sky.
const WARM: [f32; 3] = [1.0, 0.98, 0.95];
const COOL: [f32; 3] = [0.86, 0.93, 1.0];
const CLEAR: [f32; 3] = [0.97, 0.98, 1.0];

const WINDOWS: [Window; 5] = [
    Window {
        name: "near",
        at: [-128.0, 46.0],
        dist: 1.05,
        size: [0.42, 0.42],
        power: 0.147,
        tint: WARM,
    },
    Window {
        name: "corner",
        at: [-165.0, 44.0],
        dist: 1.2,
        size: [0.22, 0.22],
        power: 0.156,
        tint: WARM,
    },
    Window {
        name: "low",
        at: [18.0, 44.0],
        dist: 1.2,
        size: [0.22, 0.22],
        power: 0.138,
        tint: COOL,
    },
    Window {
        name: "dip",
        at: [-150.0, 72.0],
        dist: 0.9,
        size: [0.20, 0.20],
        power: 0.11,
        tint: CLEAR,
    },
    Window {
        name: "shoulder",
        at: [-120.0, 66.0],
        dist: 1.2,
        size: [0.30, 0.10],
        power: 0.13,
        tint: CLEAR,
    },
];

/// What the cover glass mirrors: soft windows, each given by its mirror image as the driver sees it on
/// the glass (`[x, y, w, h]`, local px), with its light. They stand this far over the display.
const PANES: [(&str, [f32; 4], f32, [f32; 3]); 3] = [
    ("pane_gap", [0.0, -345.0, 420.0, 190.0], 20.0, [0.93, 0.97, 1.0]),
    ("pane_corner", [-665.0, -300.0, 260.0, 190.0], 14.0, [0.93, 0.97, 1.0]),
    ("pane_far", [690.0, 250.0, 260.0, 170.0], 6.0, [0.85, 0.93, 1.0]),
];
const PANE_HEIGHT: f32 = 4500.0;

/// The light on the metal.
fn light() -> Rig {
    let span = ENVELOPE[2];
    let mut rig = Rig::film(span).at(EYE[0], EYE[1], 0.0);
    rig.exposure = STOPS;
    rig.hdri *= STUDIO;
    for l in &mut rig.lights {
        l.power *= FILM.iter().find(|(name, _)| *name == l.name).map_or(1.0, |(_, k)| *k);
    }
    rig.lights.extend(WINDOWS.iter().map(|w| Light {
        size: w.size.map(|v| v * span),
        strip: w.size[0] != w.size[1],
        ..Light::soft(w.name, w.at[0], w.at[1], w.dist * span, 0.0, w.power).tint(w.tint)
    }));
    rig
}

/// The light on the cover glass: the [`PANES`] and nothing else.
fn panes() -> Rig {
    let [ex, ey, far] = EYE;
    let away = PANE_HEIGHT / far;
    let lights = PANES.map(|(name, [x, y, w, h], light, tint)| {
        // Seen from the eye the mirror image of a thing at this height lies this much nearer the middle.
        let (dx, dy) = ((x - ex) * (1.0 + away), (y - ey) * (1.0 + away));
        let size = [w, h].map(|v| v * (1.0 + away));
        let dist = (dx * dx + dy * dy + PANE_HEIGHT * PANE_HEIGHT).sqrt();
        Light {
            size,
            // A lamp's power is its light times its area over its distance (`Light::place`).
            power: light * PI * size[0] * size[1] / (10.0 * dist * dist),
            ..Light::soft(
                name,
                dy.atan2(dx).to_degrees(),
                (PANE_HEIGHT / dist).asin().to_degrees(),
                dist,
                0.0,
                1.0,
            )
            .tint(tint)
        }
    });
    Rig {
        lights: lights.to_vec(),
        hdri: 0.0,
        hdri_rot: 0.0,
        target: [ex, ey, 0.0],
        exposure: STOPS,
        env: None,
    }
}

/// Satin aluminium, its polished edge, the dark joints, the soft black wall and the ground edge of the
/// glass, in the order of the frame's slots.
fn frame_mats() -> Vec<Mat> {
    vec![
        mat::machined_alu()
            .color([0.84, 0.88, 0.95])
            .rough(0.30)
            .named("amc_metal"),
        mat::polished(metal::ALUMINIUM).rough(0.13).named("amc_polished"),
        mat::matte([0.004, 0.004, 0.005])
            .rough(0.8)
            .set("spec", 0.05)
            .named("amc_joint"),
        mat::matte([0.05, 0.05, 0.056])
            .rough(0.50)
            .set("spec", 0.4)
            .named("amc_wall"),
        mat::polished([0.12, 0.17, 0.19]).rough(0.14).named("amc_glass_edge"),
    ]
}

/// The well's turned wall, the ledge, the polished lip, the turned land, the polished chamfer and the
/// dark glass rod of the small gauge, in the order of a rim's slots. Neighbours differ in their finish.
fn rim_mats() -> Vec<Mat> {
    let turned = |rgb: [f32; 3], rough: f32, aniso: f32, grain: f32, name: &str| {
        mat::spun(rgb)
            .rough(rough)
            .set("aniso", json!(aniso))
            .set("grain", json!(grain))
            .set("across", true)
            .named(name)
    };
    vec![
        turned([0.20, 0.205, 0.22], 0.42, 0.6, 1.0, "amc_well"),
        mat::matte([0.006, 0.006, 0.007])
            .rough(0.7)
            .set("spec", 0.1)
            .named("amc_ledge"),
        mat::polished(metal::ALUMINIUM).rough(0.13).named("amc_lip"),
        turned([0.62, 0.63, 0.66], 0.27, 0.9, 0.8, "amc_land"),
        mat::polished(metal::ALUMINIUM).rough(0.15).named("amc_chamfer"),
        mat::piano_black()
            .color([0.004, 0.005, 0.006])
            .rough(0.05)
            .set("spec", 0.7)
            .named("amc_rod"),
    ]
}

/// The satin metal of a dial's face: dark, so that the print on it reads first. Its rays show where the
/// light comes from.
fn face_mat() -> Mat {
    mat::sunray([0.03, 0.039, 0.057])
        .rough(0.34)
        .set("aniso", 0.6)
        .set("grain", 1.6)
        .set("across", true)
        .named("amc_face")
}

/// Every still part of the display but the cover glass.
fn metal_parts() -> Vec<Part> {
    let mut parts = vec![Part::mesh("frame", [0.0; 2], 0.0, shape::frame(), frame_mats())];
    for (name, at) in [("speedo", SPEEDO_AT), ("tach", TACH_AT)] {
        let rim = |part: &str, mesh| Part::mesh(&format!("{name}_{part}"), at, 0.0, mesh, rim_mats());
        parts.push(rim("rim", shape::rim()));
        parts.push(rim("foot", shape::rim_foot()));
        parts.push(rim("marks", shape::marks()));
        let face = shape::disc(shape::FACE);
        parts.push(Part::mesh(
            &format!("{name}_face"),
            at,
            shape::FLOOR,
            face,
            vec![face_mat()],
        ));
    }
    parts
}

/// The cover glass, black: with a mirror, or without one.
fn glass_part(mirror: bool) -> Part {
    let black = mat::matte([0.0006, 0.0007, 0.0009]);
    let glass = if mirror {
        black.rough(0.07).set("spec", 0.15).named("amc_glass")
    } else {
        black.rough(1.0).set("spec", 0.0).named("amc_black")
    };
    Part::mesh("glass", [0.0; 2], 0.0, shape::glass(), vec![glass])
}

/// What turns is rendered in white light: the program gives it the needle's colour, which is the driver's
/// to choose.
const WHITE: [f32; 3] = [1.0; 3];

fn scene(name: &str, frame: Frame, rig: Rig) -> Scene {
    let mut s = Scene::new(&format!("amg_mbux_classic_{name}"), frame);
    s.rig = rig;
    s.swing.clear();
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.eye = Some(EYE);
    s
}

/// The whole display.
fn envelope() -> Frame {
    Frame::envelope(&frame::COCKPIT).scaled(MASTER_SCALE)
}

fn boxed([x, y, w, h]: [f32; 4]) -> Frame {
    Frame::rect(x, y, w, h)
}

/// The metal of the display, over a cover glass that shows nothing.
pub(super) fn metal() -> Scene {
    let mut s = scene("metal", envelope(), light());
    s.parts = metal_parts();
    s.add(glass_part(false));
    s
}

/// What the cover glass mirrors, on a clear ground. The metal cuts its edge but is not in it.
pub(super) fn mirror() -> Scene {
    let mut s = scene("mirror", envelope(), panes());
    s.parts = metal_parts().into_iter().map(Part::unseen).collect();
    s.add(glass_part(true));
    s
}

/// The shadow of the metal on what is drawn `z` px high: on the page under the cover glass, or on the
/// faces in their wells.
pub(super) fn shadow(z: f32, name: &str) -> Scene {
    let mut s = scene(name, envelope(), light());
    s.parts = metal_parts();
    s.samples = SHADOW_SAMPLES;
    s.shadow_pass(z)
}

/// A needle, pointing up, its pivot at the origin: a blade of clear acrylic that glows from within. It
/// turns on the screen, so it stands in the same light on all sides: a glint baked on one flank would go
/// round with it.
pub(super) fn needle() -> Scene {
    let mut round = Rig::film(ENVELOPE[2]);
    round.lights.retain(|l| l.name.starts_with("cyc_"));
    round.exposure = STOPS;
    let mut s = scene("needle", boxed(NEEDLE_BOX).scaled(NEEDLE_SCALE), round);
    s.eye = None;
    let body = mat::jewel([0.30; 3], 1.2, 4000.0).set("ior", 1.49).named("amc_acrylic");
    s.add(Part::mesh("blade", [0.0; 2], 6.0, shape::blade(), vec![body]));
    s
}

/// The light a needle that points up throws on its dial: on the face under it, on the well's wall and in
/// the polished lip over its tip. The needle itself is not in it.
pub(super) fn glow() -> Scene {
    let dark = Rig {
        lights: Vec::new(),
        hdri: 0.0,
        ..light()
    };
    let mut s = scene("glow", boxed(GLOW_BOX).scaled(GLOW_SCALE), dark);
    // Seen from over the dial's centre, for it is turned round that.
    s.eye = Some([0.0, 0.0, EYE[2]]);
    s.add(Part::mesh("rim", [0.0; 2], 0.0, shape::rim(), rim_mats()));
    let face = shape::disc(shape::FACE);
    s.add(Part::mesh("face", [0.0; 2], shape::FLOOR, face, vec![face_mat()]));
    let tip = mat::emissive(WHITE, 58.0).named("amc_tip");
    s.add(Part::mesh("tip", [0.0, -205.5], 7.0, shape::ball(3.0), vec![tip]).unseen());
    let line = mat::emissive(WHITE, 8.6).named("amc_line");
    s.add(Part::mesh("line", [0.0; 2], 3.0, shape::line(), vec![line]).unseen());
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_material_and_every_part_has_a_name_of_its_own() {
        let s = metal();
        let mut names: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), s.parts.len());
        // A scene keeps the first material of a name: two that differ must not share one.
        let mats: Vec<&Mat> = s.parts.iter().flat_map(|p| &p.mats).collect();
        for a in &mats {
            for b in &mats {
                assert!(a.name() != b.name() || a == b, "{}", a.name());
            }
        }
        assert_eq!(s.materials().len(), 5 + 6 + 2);
    }

    #[test]
    fn each_mesh_uses_only_the_slots_it_has() {
        use crate::hero::part::Shape;
        for p in metal().parts {
            let Shape::Mesh(m) = &p.shape else { continue };
            let most = m.mats.iter().copied().max().unwrap_or(0);
            assert!(usize::from(most) < p.mats.len(), "{}: slot {most}", p.name);
        }
    }

    #[test]
    fn the_light_is_the_films_turned_down_and_five_windows() {
        let rig = light();
        let film = Rig::film(ENVELOPE[2]);
        assert_eq!(rig.lights.len(), film.lights.len() + WINDOWS.len());
        for (name, k) in FILM {
            let power = |r: &Rig| r.lights.iter().find(|l| l.name == name).map(|l| l.power);
            let (here, there) = (power(&rig), power(&film));
            assert!(
                here.zip(there).is_some_and(|(a, b)| (a - b * k).abs() < 1e-6),
                "{name}: {here:?} of {there:?}"
            );
        }
        assert!(rig.lights.iter().all(|l| l.size[0] > 0.0 && l.size[1] > 0.0));
    }

    /// The driver sees each pane's mirror image where the table puts it.
    #[test]
    fn the_glass_mirrors_the_panes_where_they_are_meant_to_be() {
        let rig = panes();
        for ((name, [x, y, w, _], light, _), l) in PANES.iter().zip(&rig.lights) {
            let (a, e) = (l.az.to_radians(), l.el.to_radians());
            let at = [
                EYE[0] + l.dist * e.cos() * a.cos(),
                EYE[1] + l.dist * e.cos() * a.sin(),
                l.dist * e.sin(),
            ];
            assert!((at[2] - PANE_HEIGHT).abs() < 1.0, "{name}: {at:?}");
            // The eye, the image on the glass and the pane mirrored under the glass lie on one line.
            let t = EYE[2] / (EYE[2] + at[2]);
            let image = [0, 1].map(|i| EYE[i] + (at[i] - EYE[i]) * t);
            assert!((image[0] - x).hypot(image[1] - y) < 0.5, "{name}: {image:?}");
            assert!((l.size[0] * t - w).abs() < 0.1);
            let radiance = l.power * 10.0 * l.dist * l.dist / (PI * l.size[0] * l.size[1]);
            assert!((radiance - light).abs() < 1e-2, "{name}: {radiance}");
        }
    }

    /// The needle turns, so no side of it may be lit more than the others.
    #[test]
    fn the_needles_light_is_the_same_from_all_sides() {
        let s = needle();
        assert_eq!(s.rig.lights.len(), 4);
        let sum = |f: fn(f32) -> f32| -> f32 { s.rig.lights.iter().map(|l| l.power * f(l.az.to_radians())).sum() };
        assert!(sum(f32::cos).abs() < 1e-4 && sum(f32::sin).abs() < 1e-4);
        // It fits its box, and so does what it lights.
        for (s, [x, y, w, h]) in [(&s, NEEDLE_BOX), (&glow(), GLOW_BOX)] {
            let (wide, high) = s.frame.resolution();
            assert_eq!((wide % 2, high % 2), (0, 0), "{}", s.name);
            assert!(x < 0.0 && (x + w * 0.5).abs() < 1e-3 && y < 0.0 && y + h < 0.0);
        }
        let (x, top) = shape::blade()
            .verts
            .iter()
            .fold((0.0_f32, 0.0_f32), |(x, top), v| (x.max(v[0].abs()), top.min(v[1])));
        assert!(x < NEEDLE_BOX[2] * 0.5 - 2.0 && top > NEEDLE_BOX[1] + 2.0);
        // Only the needle glows, and nothing else lights its dial.
        let glow = glow();
        assert!(glow.rig.lights.is_empty() && glow.rig.hdri == 0.0);
    }

    #[test]
    fn a_shadow_and_the_mirror_hold_no_metal() {
        use crate::hero::part::Seen;
        let seen = |s: &Scene| -> Vec<String> {
            let shown = s.parts.iter().filter(|p| p.seen != Seen::No);
            shown.map(|p| p.name.clone()).collect()
        };
        assert_eq!(seen(&mirror()), ["glass"]);
        assert_eq!(seen(&shadow(shape::GLASS_TOP, "shadow_page")), ["shadow_plane"]);
        assert!(metal().parts.iter().all(|p| p.seen == Seen::Yes));
    }
}
