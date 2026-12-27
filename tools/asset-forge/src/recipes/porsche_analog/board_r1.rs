//! 992.1 board R1. A section through the hardware to measure in Cycles before R0.
//! No runtime output, switch-on sweep, lettering, shift hardware or crystal. Photo 07 supplies
//! the side banks. Their fit and the choice of type still need R0.
//!
//! Coordinates are native 4K pixels. The signed SKILLS.md takes precedence over the
//! December 8 section drawing where R2 revealed a second slope and shorter light pipes.

use std::path::Path;

use super::{mat, metal, Frame, Mat, Outline, Part, Passes, Scene};
use crate::hero::geom::{Mesh, Profile};
use crate::hero::rig::{Light, Rig};

/// Track inner edge, bar root, track end, foot, opening, outer radius, depth,
/// bar width, floor frame and mouth frame. The cluster checks these independently.
const TACH_R1: [f32; 10] = [189.0, 179.0, 202.0, 210.0, 221.0, 232.0, 135.0, 7.0, 462.0, 480.0];
const SIDE_R1: [f32; 10] = [122.0, 130.0, 145.0, 148.0, 161.0, 170.0, 99.0, 6.0, 342.0, 356.0];
const FAR_R1: [f32; 10] = [90.0, 96.0, 108.0, 110.0, 121.0, 128.0, 74.0, 5.0, 260.0, 272.0];
/// Glass, turned band start and end, satin start and end, groove pitch and depth.
const DIAL_R1: [f32; 7] = [130.0, 134.0, 174.0, 175.0, 188.0, 4.0, 0.6];
/// Cone radius, rise and collar height.
const CONE_R1: [f32; 3] = [19.0, 8.0, 2.7];
/// First major bar and total sweep, clockwise with zero at three o'clock.
const SCALE_R1: [f32; 2] = [155.7, 230.0];

// A closed floor keeps the turned face pointing towards the camera after Forge
// recalculates mesh normals. The well is 1 px thick at its thinnest point.
const BACK_Z: f32 = -10.0;
const TRACK_Z: f32 = 9.0;
const FOOT_Z: f32 = TRACK_Z + 6.0;
// The polished foot returns the exit of the light guide to an axial eye.
const EXIT_Z: f32 = TRACK_Z + 2.1;
const FOCUS: f32 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tube {
    Tach,
    Side,
    Far,
}

impl Tube {
    fn dims(self) -> [f32; 10] {
        match self {
            Self::Tach => TACH_R1,
            Self::Side => SIDE_R1,
            Self::Far => FAR_R1,
        }
    }

    fn floor(self) -> Part {
        let [track, _, tip, foot, ..] = self.dims();
        let [well, band, end, lo, hi, pitch, cut] = DIAL_R1;
        let p = Profile::new();
        let (p, mut mats) = if self == Self::Tach {
            let mut p = p
                .sharp(0.0, -9.0, 3)
                .sharp(well, -9.0, 4)
                .sharp(well + 1.0, -1.5, 4)
                .sharp(band, 0.0, 5);
            // Ten cut valleys. Keep both ends of each groove in the same black finish.
            for i in 0..10 {
                let r = band + i as f32 * pitch;
                p = p
                    .line(r + 0.8, 0.0, 5, false)
                    .line(r + 0.5 * pitch, -cut, 5, false)
                    .line(r + pitch - 0.8, 0.0, 5, false);
            }
            let p = p
                .sharp(end, 0.0, 1)
                .round(lo, 0.0, 1, 0.7)
                .round(hi, TRACK_Z, 1, 0.7)
                .sharp(track, TRACK_Z, 0);
            // The board masks the dark well before the two live bays. Leave the
            // three-pixel chamfer exposed to the two reflected strip lights.
            let well_mat = diffuse("r1_well", 0.0).rough(0.08);
            let lip = mat::piano_black().named("r1_chamfer");
            let band_mat = diffuse("r1_turned", 0.043);
            (p, vec![well_mat, lip, band_mat])
        } else {
            let p = p
                .sharp(0.0, 0.0, 3)
                .round(track - 11.0, 0.0, 1, 0.7)
                .round(track - 1.0, TRACK_Z, 1, 0.7)
                .sharp(track, TRACK_Z, 0);
            (
                p,
                vec![mat::spun(metal::GUNMETAL)
                    .set("across", true)
                    .dimmed(0.08)
                    .named("r1_face")],
            )
        };
        let p = p.sharp(tip, TRACK_Z, 0);
        let p = if self == Self::Tach {
            // Leave the 2 px black joint. Sample a parabola with its focus on the
            // outer face of the bar, not on the dial. Stop at the wall at r 210.
            let mut p = p;
            for j in 0..=24 {
                let d = 2.0 + 0.25 * j as f32;
                let z = EXIT_Z - FOCUS + d * d / (4.0 * FOCUS);
                // Each point owns the segment that starts there. The last
                // point begins the matte back return, clear of the mirror.
                let slot = if j == 24 { 0 } else { 2 };
                p = p.line(tip + d, z, slot, j == 0 || j == 24);
            }
            p
        } else {
            let joint = (foot - tip).min(4.0) * 0.5;
            p.sharp(tip + joint, TRACK_Z, 2)
                .round(foot - 0.8, FOOT_Z - 2.0, 2, 0.45)
                .sharp(foot, FOOT_Z, 0)
        };
        let p = p.sharp(foot, BACK_Z, 0).sharp(0.0, BACK_Z, 0);
        let mut all = vec![
            diffuse("r1_track", 0.0125),
            satin(),
            mat::piano_black()
                .rough(0.04)
                .set("coat_rough", 0.04)
                .set("spec", 1.0)
                .named("r1_foot"),
        ];
        all.append(&mut mats);
        Part::lathe("floor", [0.0; 2], 0.0, p.build(), all)
    }

    fn mouth(self) -> Part {
        let [_, _, _, foot, seat, outer, depth, ..] = self.dims();
        let centre = (seat + outer) * 0.5;
        let (p, materials) = if self == Self::Tach {
            // A dark lower bore cuts off the second, long image of the light
            // pipe. The satin return above it catches the same key as the slope.
            let p = Profile::new()
                .sharp(foot, FOOT_Z, 1)
                .line(seat - 4.8, depth - 5.3, 1, false)
                .sharp(seat - 4.5, depth - 2.9, 0)
                .sharp(seat, depth, 0);
            let lap = mat::matte([0.006, 0.006, 0.007])
                .rough(0.55)
                .set("spec", 0.03)
                .named("r1_inner_lap");
            (p, vec![satin(), lap])
        } else {
            (
                Profile::new().sharp(foot, FOOT_Z, 0).round(seat, depth, 0, 2.5),
                vec![satin()],
            )
        };
        let p = p
            .round(centre, depth + 1.6, 0, 4.0)
            .round(outer, depth, 0, 3.0)
            .sharp(outer, FOOT_Z, 0)
            .build();
        Part::lathe("mouth", [0.0; 2], 0.0, p, materials)
    }

    fn bar(self, i: u32, degrees: f32) -> Part {
        let [_, root, tip, _, _, _, _, width, ..] = self.dims();
        let d = (root + tip) * 0.5;
        let (s, c) = degrees.to_radians().sin_cos();
        // The flat outer end emits into the polished foot. The driver sees
        // a much dimmer face. Giving the entire pipe the exit intensity clips it.
        let mut pipe = Mesh::default();
        let mut count = 0;
        for ring in 0_i32..=7 {
            let (rise, run) = ((ring - 1).max(0) as f32 * 15.0).to_radians().sin_cos();
            let inset = 0.5 * (1.0 - run);
            let z = if ring == 0 { 0.0 } else { 2.2 + 0.5 * rise };
            let outline = Outline::rrect(d, 0.0, tip - root - 2.0 * inset, width - 2.0 * inset, 1.3 - inset, 6);
            let n = outline.points.len() as u32;
            let start = pipe.verts.len() as u32;
            for [x, y] in outline.points {
                pipe.verts.push([x * c - y * s, x * s + y * c, z]);
            }
            if ring == 0 {
                count = n;
                continue;
            }
            assert_eq!(n, count);
            for j in 0..n {
                let here = start + j;
                let next = start + (j + 1) % n;
                // The exporter reverses the screen y axis. Wind the sides to
                // meet the top cap, whose order is the reverse of the outline.
                pipe.faces.push(vec![here - n, here, next, next - n]);
                pipe.mats.push(u8::from(ring == 1 && j == n - 1));
            }
        }
        pipe.faces.push((0..count).collect());
        pipe.faces.push((7 * count..8 * count).rev().collect());
        pipe.mats.extend([0, 0]);
        let light = |level| mat::lume([0.93, 0.93, 0.91], level);
        Part::mesh(
            &format!("light_pipe_{i}"),
            [0.0; 2],
            TRACK_Z,
            pipe,
            vec![light(0.63).named("r1_cream"), light(1.95).named("r1_exit")],
        )
    }
}

fn diffuse(name: &str, albedo: f32) -> Mat {
    mat::matte([albedo; 3]).set("spec", 0.0).named(name)
}

fn satin() -> Mat {
    mat::piano_black().rough(0.32).set("coat_rough", 0.25).named("r1_satin")
}

fn hub() -> Part {
    let [r, rise, h] = CONE_R1;
    // A fillet on the short centre segment gets clamped. Sample the spherical cap
    // to its exact tangent on the cone, about 23.43 degrees for the R2 silhouette.
    let apex = 2.6;
    let dz = rise - apex;
    let flank = dz.atan2(r) + (apex / r.hypot(dz)).asin();
    let mut p = Profile::new();
    for i in 0..=8 {
        let (s, c) = (i as f32 * flank / 8.0).sin_cos();
        p = p.line(apex * s, h + dz + apex * c, 0, false);
    }
    let p = p
        .round(r, h, 0, 0.65)
        .sharp(r, h - 0.5, 1)
        .round(r + 2.0, h - 0.5, 1, 0.75)
        .sharp(r + 2.0, 0.0, 1)
        .build();
    Part::lathe(
        "cone",
        [0.0; 2],
        26.0 - rise - h,
        p,
        vec![
            mat::spun(metal::ALUMINIUM)
                .set("across", true)
                .rough(0.37)
                .set("aniso", 0.5)
                .named("r1_hub"),
            diffuse("r1_collar", 0.006),
        ],
    )
}

fn cabin(span: f32) -> Rig {
    let mut key = Light::soft("screen", -148.0, 30.0, 2.0 * span, 0.92 * span, 0.26);
    key.size[1] = 0.51 * span;
    let strip = |name, az, elevation, length, width, power| {
        Light::strip(name, az, elevation, 1.8 * span, length * span, width * span, power).tint([0.85, 0.92, 1.00])
    };
    Rig {
        lights: vec![
            key.tint([0.80, 0.88, 1.00]),
            strip("side_l", -157.5, 42.3, 0.59, 0.135, 0.031),
            strip("side_r", 7.5, 43.0, 1.36, 0.20, 0.078),
            Light::soft("liner", 45.0, 74.0, 2.0 * span, 1.6 * span, 1.12).tint([1.00, 0.97, 0.94]),
        ],
        hdri: 0.02,
        hdri_rot: -135.0,
        target: [0.0; 3],
        exposure: -1.5,
        env: None,
    }
}

/// One assembled optical coupon. The camera looks along the tube so its two profiles
/// meet exactly. The driver offset, sway, bays and live scale belong to the later board.
fn section() -> Scene {
    let tube = Tube::Tach;
    let span = tube.dims()[9];
    let mut scene = Scene::new("pa_r1_section", Frame::square(0.0, 0.0, span).scaled(2.0));
    scene.rig = cabin(span);
    scene.samples = 48;
    scene.passes = Passes::BEAUTY;
    scene.swing.clear();
    scene.add(tube.floor()).add(tube.mouth()).add(hub());
    let [start, sweep] = SCALE_R1;
    for i in 0..=8 {
        scene.add(tube.bar(i, start + i as f32 * sweep / 8.0));
    }
    scene
}

#[test]
fn all_three_sections_register_without_a_gap_or_a_material_overrun() {
    use crate::hero::part::Shape;
    for tube in [Tube::Tach, Tube::Side, Tube::Far] {
        let [track, root, tip, foot, seat, outer, depth, width, floor_frame, mouth_frame] = tube.dims();
        assert!(track < tip && root < tip && width < tip - root);
        assert!(tip < foot && foot < seat && seat < outer);
        assert!(floor_frame > 2.0 * foot && mouth_frame > 2.0 * outer);
        let floor = tube.floor();
        let mouth = tube.mouth();
        let (Shape::Lathe(a), Shape::Lathe(b)) = (&floor.shape, &mouth.shape) else {
            panic!("a section needs two lathes");
        };
        let (front, back) = a.points.split_at(a.points.len() - 2);
        let a_end = front.last().unwrap();
        assert_eq!(front[0].r, 0.0);
        assert!(front.iter().all(|v| v.z >= BACK_Z + 1.0));
        assert!(front.windows(2).all(|w| w[0].r <= w[1].r));
        assert_eq!((back[0].r, back[1].r), (foot, 0.0));
        assert!(back.iter().all(|v| v.z == BACK_Z && v.sharp && v.mat == 0));
        assert!(a_end.sharp && a_end.mat == 0);
        assert!(b.points.windows(2).all(|w| w[0].r <= w[1].r));
        let b_start = b.points.first().unwrap();
        assert_eq!((a_end.r, a_end.z), (b_start.r, b_start.z));
        assert_eq!((a_end.r, a_end.z), (foot, FOOT_Z));
        assert!(mouth.top() > depth);
        for (profile, part) in [(a, &floor), (b, &mouth)] {
            assert!(profile
                .points
                .iter()
                .all(|p| p.r.is_finite() && p.z.is_finite() && (p.mat as usize) < part.mats.len()));
            assert!(profile.points.windows(2).all(|p| (p[0].r, p[0].z) != (p[1].r, p[1].z)));
        }
    }
}

#[test]
fn the_carrera_section_has_ten_real_grooves_and_nine_bars_in_one_rest_key() {
    use crate::hero::part::Shape;
    let scene = section();
    assert_eq!(scene.passes, Passes::BEAUTY);
    assert_eq!(scene.rigs().len(), 1);
    assert_eq!(scene.rig.lights.len(), 4);
    assert_eq!(scene.parts.len(), 12);
    let Shape::Lathe(p) = &scene.parts[0].shape else {
        panic!("missing floor")
    };
    let valleys: Vec<_> = p
        .points
        .iter()
        .filter(|q| q.z == -0.6 && q.mat == 5)
        .map(|q| q.r)
        .collect();
    assert_eq!(valleys, (0..10).map(|i| 136.0 + 4.0 * i as f32).collect::<Vec<_>>());
    // The 24 polished facets end at the first point of the matte return.
    let end = p.points.len() - 2;
    let foot = &p.points[end - 25..end];
    assert!(foot[..24].iter().all(|v| v.mat == 2));
    assert_eq!(foot[24].mat, 0);
    for (i, point) in foot.iter().enumerate() {
        let distance = point.r - 202.0;
        assert_eq!(distance, 2.0 + i as f32 / 4.0);
        // The focal distance plus the remaining axial path is constant.
        let path = distance.hypot(point.z - EXIT_Z) - point.z;
        assert!((path - (2.0 * FOCUS - EXIT_Z)).abs() < 0.001);
    }
    let bars = &scene.parts[3..];
    assert!((scene.parts[2].top() - 26.0).abs() < 0.001);
    let cap = &scene.parts[2];
    assert_eq!(cap.mats[0].to_json()["across"], true);
    let Shape::Lathe(cone) = &cap.shape else {
        panic!("missing cone")
    };
    for point in &cone.points[..=8] {
        assert!((point.r.hypot(point.z + cap.z - 23.4) - 2.6).abs() < 0.001);
    }
    for (i, bar) in bars.iter().enumerate() {
        assert_eq!(bar.rot, 0.0);
        assert!((bar.top() - TRACK_Z - 2.7).abs() < 0.001);
        let Shape::Mesh(pipe) = &bar.shape else {
            panic!("missing pipe")
        };
        let (s, c) = (155.7 + i as f32 * 28.75).to_radians().sin_cos();
        let mut near = f32::INFINITY;
        let mut far = 0.0_f32;
        let mut edge = 0.0_f32;
        assert_eq!(pipe.faces.len(), pipe.mats.len());
        let exits: Vec<_> = pipe.faces.iter().zip(&pipe.mats).filter(|(_, m)| **m == 1).collect();
        assert_eq!(exits.len(), 1);
        for &index in exits[0].0 {
            let [x, y, z] = pipe.verts[index as usize];
            assert!((x * c + y * s - 202.0).abs() < 0.001 && z <= 2.2);
        }
        // Every edge has a mate of the opposite winding, including the caps.
        let mut edges = std::collections::HashSet::new();
        for face in &pipe.faces {
            for (&a, &b) in face.iter().zip(face.iter().cycle().skip(1)) {
                assert!(a != b && edges.insert((a, b)));
            }
        }
        assert!(edges.iter().all(|&(a, b)| edges.contains(&(b, a))));
        for &[x, y, _] in &pipe.verts {
            let radial = x * c + y * s;
            near = near.min(radial);
            far = far.max(radial);
            edge = edge.max((x * s - y * c).abs());
        }
        assert!((near - 179.0).abs() < 0.001 && (far - 202.0).abs() < 0.001);
        assert!((edge - 3.5).abs() < 0.001);
    }
}

/// Print JSON only. The caller supplies a fresh destination to hero-scene. This test
/// never starts Blender or writes into a cache, a masters folder or the runtime tree.
#[test]
#[ignore = "opt-in board R1 study for hero-scene"]
fn export_section() {
    println!("{}", section().to_json(Path::new(".")));
}
