//! Bionic Spaceframe geometry: the layout table (local 4K px round the cockpit anchor, y down),
//! shared with board v3 and the plate recipe, and the maths of the frame: Michell's torque wheel.
//!
//! A couple on a hub puts a plate in pure shear, so its principal stress lines cross every radius
//! at 45°: two families of log spirals r = r₀ e^(±θ). Eight spirals a family, π/4 apart, cross at
//! the radii r₀ e^(kπ/8) (`RESEARCH.md` section 4).
use core::f32::consts::PI;
use fh6_kit::{vec2, Rect, Vec2};

/// The spirals' base radius: the middle of the hub ring.
pub const R0: f32 = 176.0;
/// Angle between a hub node and the first crossing outside it (radians).
pub const STEP: f32 = PI / 8.0;

/// The beam's window lenses (the rev display).
pub const WINDOWS: usize = 10;
/// Middle of the beam at its ends.
const BEAM_Y: f32 = -278.0;
/// Window half-height and corner radius.
pub const WINDOW_HALF_H: f32 = 19.0;
const WINDOW_R: f32 = 7.0;
/// Points per rounded corner.
const CORNER_PTS: usize = 6;
/// The limiter strobe lens: centre, lens radius, glow radius.
pub const STROBE: Vec2 = vec2(0.0, -R0);
pub const STROBE_R: f32 = 12.0;
pub const STROBE_GLOW_R: f32 = 16.0;
/// The hub ring.
pub const HUB_R: f32 = 170.0;
pub const HUB_W: f32 = 26.0;
/// The gear and its double hexagon.
pub const GEAR: Vec2 = vec2(0.0, 0.0);
/// The gear's cap height and the most width it may take: one digit, R or N (they fill the corners
/// of their box) and two digits. Measured off the outlines, each keeps at least 7 px from the
/// inner hexagon.
pub const GEAR_DIGIT: (f32, f32) = (232.0, 166.0);
pub const GEAR_LETTER: (f32, f32) = (212.0, 162.0);
pub const GEAR_TWO: (f32, f32) = (168.0, 196.0);
pub const HEX_OUTER: f32 = 150.0;
pub const HEX_INNER: f32 = 142.0;
/// The hexagon modules: speed and tiles.
pub const SPD: Vec2 = vec2(-390.0, 0.0);
pub const TIL: Vec2 = vec2(390.0, 0.0);
/// The radius of a module's opening.
const MODULE_R: f32 = 125.0;
/// The speed and its unit (cap middles).
pub const SPEED: Vec2 = vec2(-390.0, -4.0);
pub const SPEED_CAP: f32 = 88.0;
pub const UNIT: Vec2 = vec2(-390.0, 64.0);
pub const UNIT_CAP: f32 = 16.0;
/// Tiles: the first row's label (cap middle), the row pitch, and the value and the rule from
/// their row's label.
pub const TILE_Y: f32 = -76.0;
pub const TILE_PITCH: f32 = 66.0;
pub const TILE_VALUE_DY: f32 = 28.0;
pub const TILE_LABEL_CAP: f32 = 15.0;
pub const TILE_VALUE_CAP: f32 = 27.0;
pub const TILE_RULE_DY: f32 = -14.0;
pub const TILE_RULE_HALF: f32 = 58.0;
/// Tyre nodes FL, FR, RL, RR: the crossings of ring 1 at ±22.5° and ±157.5°.
pub const TYRES: [Vec2; 4] = [
    vec2(-240.810, -99.747),
    vec2(240.810, -99.747),
    vec2(-240.810, 99.747),
    vec2(240.810, 99.747),
];
/// The turned socket's bore, the groove round it that lights, and the whole socket with its rim
/// (plate recipe).
pub const SOCKET_WELL_R: f32 = 31.0;
pub const TYRE_R: f32 = 33.2;
pub const SOCKET_R: f32 = 38.0;
/// Each of the two lit arcs reaches this far (degrees) over and under the socket's middle: their
/// light stays off the ground above and below the figure, where the eye reads its edge.
pub const TYRE_ARC: f32 = 50.0;
pub const TYRE_CAP: f32 = 22.0;
/// How wide a figure in the bore may be.
pub const TYRE_ROOM: f32 = 2.0 * (SOCKET_WELL_R - 6.0);
/// Lamps SPIN, FUEL, LIM, LOCK.
pub const LAMPS: [Vec2; 4] = [
    vec2(-285.0, 201.0),
    vec2(-78.0, 201.0),
    vec2(78.0, 201.0),
    vec2(285.0, 201.0),
];
pub const LAMP: Vec2 = vec2(84.0, 30.0);
pub const LAMP_CAP: f32 = 15.0;
/// `MODEL` under a derived lamp (cap middle below the lamp's centre).
pub const MODEL_DY: f32 = 31.0;
pub const MODEL_CAP: f32 = 14.0;
/// The column pads: the mounts, half the length and the radius of their stadium, the black plates
/// set in them, and the part of a plate that a logo or a name may fill.
pub const PADS: [Vec2; 2] = [vec2(-470.0, 196.0), vec2(470.0, 196.0)];
pub const PAD_HALF: f32 = 94.0;
pub const PAD_R: f32 = 30.0;
pub const PLATE_CAP: f32 = 17.0;
const PLATE: Vec2 = vec2(160.0, 46.0);
const LOGO: Vec2 = vec2(144.0, 36.0);
/// The beam's lens end arcs.
pub const END_X: f32 = 610.0;
pub const END_Y: [f32; 2] = [-306.0, -240.0];

/// The black plate in pad `i` (0 left, 1 right).
pub fn plate(i: usize) -> Rect {
    Rect::from_center_size(PADS[i.min(1)], PLATE)
}

/// Where a logo or a name stands on plate `i`.
pub fn plate_logo(i: usize) -> Rect {
    Rect::from_center_size(PADS[i.min(1)], LOGO)
}

/// How wide a line `cap` tall may be with its middle `y` below a module's centre: the opening is a
/// hexagon with a corner at either side, so it narrows away from the middle.
pub fn module_room(y: f32, cap: f32) -> f32 {
    2.0 * (MODULE_R - (y.abs() + 0.5 * cap) / 3.0_f32.sqrt())
}

/// How far the beam rises over its ends at `x`: its edges are two shallow arcs.
fn crown(x: f32) -> f32 {
    6.0 * (1.0 - (x / 600.0) * (x / 600.0))
}

/// The centre of beam window `i`.
pub fn window_center(i: usize) -> Vec2 {
    let x = -468.0 + i as f32 * 104.0;
    vec2(x, BEAM_Y - crown(x))
}

/// Half-widths of window `i` at its top and bottom: a Warren truss alternates them.
fn window_half(i: usize) -> (f32, f32) {
    if i.is_multiple_of(2) {
        (26.0, 56.0)
    } else {
        (56.0, 26.0)
    }
}

/// A rounded window outline.
pub type WindowPts = [Vec2; 4 * CORNER_PTS];

/// The outline of beam window `i`: the truss bay's trapezoid with rounded corners.
pub fn window_outline(i: usize) -> WindowPts {
    let c = window_center(i);
    let (top, bottom) = window_half(i);
    let h = WINDOW_HALF_H;
    // Clockwise from the top left on screen.
    let corners = [
        c + vec2(-top, -h),
        c + vec2(top, -h),
        c + vec2(bottom, h),
        c + vec2(-bottom, h),
    ];
    let mut out = [Vec2::ZERO; 4 * CORNER_PTS];
    for (k, &at) in corners.iter().enumerate() {
        let to_prev = (corners[(k + 3) % 4] - at).normalize_or_zero();
        let to_next = (corners[(k + 1) % 4] - at).normalize_or_zero();
        // The fillet touches both sides at `reach` from the corner.
        let half = to_prev.dot(to_next).clamp(-1.0, 1.0).acos() * 0.5;
        let reach = WINDOW_R / half.tan().max(1e-3);
        let mid = at + (to_prev + to_next).normalize_or_zero() * (WINDOW_R / half.sin().max(1e-3));
        let from = (at + to_prev * reach - mid).angle();
        let to = (at + to_next * reach - mid).angle();
        // The short way round: a convex corner turns by less than half a turn.
        let turn = (to - from + PI).rem_euclid(2.0 * PI) - PI;
        for j in 0..CORNER_PTS {
            let s = j as f32 / (CORNER_PTS - 1) as f32;
            out[k * CORNER_PTS + j] = Vec2::polar(mid, WINDOW_R, from + turn * s);
        }
    }
    out
}

/// The point at radius `r` and `degrees` counter-clockwise from the right (y down).
pub fn pol(r: f32, degrees: f32) -> Vec2 {
    let a = degrees.to_radians();
    vec2(r * a.cos(), -r * a.sin())
}

/// A hexagon with corners left and right, round `c` with circumradius `r`.
pub fn hexagon(c: Vec2, r: f32) -> [Vec2; 6] {
    let mut out = [Vec2::ZERO; 6];
    for (k, o) in out.iter_mut().enumerate() {
        *o = c + pol(r, 60.0 * k as f32);
    }
    out
}

/// The spiral r = r₀ e^t that leaves hub node `m` (at m · 45°) and turns `sg` · t, t in radians.
pub fn spiral_point(m: i32, sg: f32, t: f32) -> Vec2 {
    pol(R0 * t.exp(), m as f32 * 45.0 + sg * t.to_degrees())
}

/// Points on the spiral part of a load path, and on the whole of it.
const SPIRAL_N: usize = 20;
const PATH_N: usize = SPIRAL_N + 3;

/// A load path, hub to mount: one spiral member from the hub ring to a rear tyre socket, across
/// the socket, and the straight strut on to the rim of a column pad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadPath {
    pts: [Vec2; PATH_N],
    /// Arc length at each point.
    s: [f32; PATH_N],
}

impl LoadPath {
    fn new(m: i32, sg: f32, pad: Vec2) -> Self {
        let node = spiral_point(m, sg, STEP);
        // Where the spiral runs into the socket's rim: it nears the node all the way.
        let (mut open, mut shut) = (0.0, STEP);
        for _ in 0..24 {
            let t = 0.5 * (open + shut);
            if (spiral_point(m, sg, t) - node).length() > SOCKET_R {
                open = t;
            } else {
                shut = t;
            }
        }
        let mut pts = [node; PATH_N];
        for (k, p) in pts.iter_mut().enumerate().take(SPIRAL_N) {
            *p = spiral_point(m, sg, open * k as f32 / (SPIRAL_N - 1) as f32);
        }
        // The strut aims at the pad's middle and meets its straight upper edge.
        let strut = pad - node;
        pts[SPIRAL_N + 1] = node + strut.normalize_or_zero() * SOCKET_R;
        pts[SPIRAL_N + 2] = node + strut * (1.0 - PAD_R / strut.y.abs().max(PAD_R));
        let mut s = [0.0; PATH_N];
        for k in 1..PATH_N {
            s[k] = s[k - 1] + (pts[k] - pts[k - 1]).length();
        }
        Self { pts, s }
    }

    /// The two paths, left and right: mirror images.
    pub fn both() -> [Self; 2] {
        [Self::new(4, 1.0, PADS[0]), Self::new(0, -1.0, PADS[1])]
    }

    /// Hub to mount (px).
    pub fn length(&self) -> f32 {
        self.s[PATH_N - 1]
    }

    /// The two members that show: the spiral, and the strut beyond the socket.
    pub fn members(&self) -> [&[Vec2]; 2] {
        [&self.pts[..SPIRAL_N], &self.pts[SPIRAL_N + 1..]]
    }

    /// How far from the hub's centre the path is `s` px along it. It moves outwards all the way,
    /// so a radius names one place on it; past its ends it goes on as it was going.
    pub fn radius_at(&self, s: f32) -> f32 {
        let k = self.s[1..PATH_N - 1].partition_point(|at| *at < s);
        let (r0, r1) = (self.pts[k].length(), self.pts[k + 1].length());
        let t = (s - self.s[k]) / (self.s[k + 1] - self.s[k]).max(1e-3);
        (r0 + (r1 - r0) * t).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::SQRT_2;
    use std::collections::{HashMap, HashSet};

    /// The principal direction from the stresses in x and y (catalog row, y up).
    fn principal_deg(sxx: f64, syy: f64, txy: f64) -> f64 {
        0.5 * (2.0 * txy).atan2(sxx - syy).to_degrees()
    }

    /// Michell's torque wheel at `(x, y)`, y up: pure shear τ = 1 / r² in polar axes, turned to x
    /// and y.
    fn torque_wheel(x: f64, y: f64) -> (f64, f64, f64) {
        let tau = 1.0 / (x * x + y * y);
        let (s, c) = (2.0 * y.atan2(x)).sin_cos();
        (-tau * s, tau * s, tau * c)
    }

    fn crossing(r0: f64, k: i32) -> f64 {
        r0 * (f64::from(k) * std::f64::consts::PI / 8.0).exp()
    }

    #[test]
    fn stress_lines_of_the_torque_wheel_cross_every_radius_at_45_degrees() {
        for (x, y) in [
            (300.0, 0.0),
            (0.0, 300.0),
            (420.0, 210.0),
            (-250.0, 140.0),
            (100.0, -380.0),
        ] {
            let (sxx, syy, txy) = torque_wheel(x, y);
            let off = principal_deg(sxx, syy, txy) - f64::atan2(y, x).to_degrees() - 45.0;
            // A direction repeats every half turn.
            let off = off - 180.0 * (off / 180.0).round();
            assert!(off.abs() < 1e-6, "({x}, {y}): {off}° from 45° to the radius");
        }
    }

    #[test]
    fn the_two_spiral_families_meet_at_right_angles() {
        for k in 0..=16 {
            let t = STEP * k as f32 / 16.0;
            let tangent = |sg: f32| {
                let h = 1e-2;
                let (a, b) = (spiral_point(0, sg, t - h), spiral_point(0, sg, t + h));
                // Turn both into the frame of their own radius: the angle to the radius is what counts.
                let radial = spiral_point(0, sg, t).normalize_or_zero();
                let d = (b - a).normalize_or_zero();
                radial.cross(d).atan2(radial.dot(d)).to_degrees()
            };
            let between = (tangent(1.0) - tangent(-1.0)).abs();
            assert!((between - 90.0).abs() < 0.05, "t {t}: {between}°");
        }
    }

    #[test]
    fn eight_spirals_a_family_give_48_struts_that_all_end_on_nodes() {
        // RESEARCH.md section 4.2, base radius 150: three bays between the hub and the mounts.
        for (k, want) in [(1, 222.1), (2, 329.0), (3, 487.2)] {
            assert!((crossing(150.0, k) - want).abs() < 0.1, "ring {k}");
        }
        // A node is (ring, 22.5° steps round it): spiral m of a family turns one step a ring.
        let node = |m: i32, sg: i32, k: i32| (k, (2 * m + sg * k).rem_euclid(16));
        let mut struts = HashSet::new();
        let mut spirals_at = HashMap::<(i32, i32), u32>::new();
        for m in 0..8 {
            for sg in [1, -1] {
                for k in 0..3 {
                    struts.insert((node(m, sg, k), node(m, sg, k + 1)));
                }
                for k in 0..=3 {
                    *spirals_at.entry(node(m, sg, k)).or_default() += 1;
                }
            }
        }
        assert_eq!(struts.len(), 48);
        assert_eq!(spirals_at.len(), 32, "eight nodes on each of four rings");
        assert!(
            spirals_at.values().all(|n| *n == 2),
            "one spiral of each family at every node"
        );
    }

    #[test]
    fn the_tyre_nodes_are_the_first_crossings_beside_the_hub() {
        assert!((crossing(f64::from(R0), 1) - 260.65).abs() < 0.01);
        let ring = R0 * STEP.exp();
        for (i, a) in [157.5, 22.5, 202.5, -22.5].into_iter().enumerate() {
            assert!((TYRES[i] - pol(ring, a)).length() < 0.01, "tyre {i}");
        }
        // Two families from neighbouring hub nodes meet there.
        let (a, b) = (spiral_point(0, 1.0, STEP), spiral_point(1, -1.0, STEP));
        assert!((a - b).length() < 0.01 && (a - TYRES[1]).length() < 0.01);
    }

    #[test]
    fn a_spiral_is_root_two_times_as_long_as_its_radius_grows() {
        // RESEARCH.md: hub 150 to a mount at (420, 210).
        let mount = f64::hypot(420.0, 210.0);
        assert!((mount - 469.57).abs() < 0.01);
        assert!((f64::atan2(210.0, 420.0).to_degrees() - 26.565).abs() < 1e-3);
        let arc = std::f64::consts::SQRT_2 * (mount - 150.0);
        assert!((arc - 451.95).abs() < 0.01 && (arc / 4.0 - 112.99).abs() < 0.01);
        // The drawn spiral, up to where it meets the socket.
        let path = &LoadPath::both()[1];
        let end = SPIRAL_N - 1;
        let drawn = path.s[end];
        assert!((drawn - SQRT_2 * (path.pts[end].length() - R0)).abs() < 0.02, "{drawn}");
    }

    #[test]
    fn the_load_paths_run_from_the_hub_past_the_rear_sockets_to_the_pads() {
        let [l, r] = LoadPath::both();
        for (path, pad, node) in [(&l, PADS[0], TYRES[2]), (&r, PADS[1], TYRES[3])] {
            let [spiral, strut] = path.members();
            assert!((spiral[0].length() - R0).abs() < 1e-2);
            for p in [spiral[SPIRAL_N - 1], strut[0]] {
                assert!(((p - node).length() - SOCKET_R).abs() < 0.02, "the socket stays clear");
            }
            assert_eq!(strut.len(), 2);
            assert!((pad.y - strut[1].y - PAD_R).abs() < 0.01, "it ends on the pad's rim");
            assert!((strut[1].x - pad.x).abs() < PAD_HALF);
            let along = (strut[1] - node)
                .normalize_or_zero()
                .cross((pad - node).normalize_or_zero());
            assert!(along.abs() < 1e-4, "aimed at the pad's middle");
        }
        assert!((l.length() - r.length()).abs() < 1e-2, "mirror images");
        assert!((l.length() - 290.8).abs() < 0.5, "{}", l.length());
    }

    #[test]
    fn a_radius_names_one_place_on_a_load_path() {
        for path in LoadPath::both() {
            for (p, s) in path.pts.iter().zip(path.s) {
                assert!((path.radius_at(s) - p.length()).abs() < 0.01, "at {s}");
            }
            let mut last = 0.0;
            for k in -30..=60 {
                let r = path.radius_at(k as f32 * 10.0);
                assert!(r > last || (r == 0.0 && last == 0.0), "it moves outwards at {k}");
                last = r;
            }
        }
    }

    #[test]
    fn windows_are_rounded_bays_with_even_webs() {
        for i in 0..WINDOWS {
            let w = window_outline(i);
            let c = window_center(i);
            let (mut lo, mut hi) = (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN));
            for p in w {
                lo = lo.min(p);
                hi = hi.max(p);
            }
            assert!((hi.y - lo.y - 2.0 * WINDOW_HALF_H).abs() < 0.01, "window {i}");
            assert!((lo.x + hi.x - 2.0 * c.x).abs() < 0.01, "window {i} is even");
            // Convex and turning one way.
            for k in 0..w.len() {
                let (a, b, d) = (w[k], w[(k + 1) % w.len()], w[(k + 2) % w.len()]);
                assert!((b - a).cross(d - b) > -1e-2, "window {i} point {k}");
            }
        }
    }

    #[test]
    fn everything_lit_stays_inside_the_envelope() {
        let env = Rect::from_points(vec2(-720.0, -320.0), vec2(720.0, 240.0));
        let inside = |p: Vec2| assert!(env.contains(p), "{p:?}");
        for i in 0..WINDOWS {
            window_outline(i).into_iter().for_each(inside);
        }
        for c in TYRES {
            inside(c - Vec2::splat(SOCKET_R));
            inside(c + Vec2::splat(SOCKET_R));
        }
        for c in LAMPS {
            inside(c - LAMP * 0.5);
            inside(c + LAMP * 0.5);
            inside(c + vec2(0.0, MODEL_DY + MODEL_CAP * 0.5));
        }
        for (i, pad) in PADS.into_iter().enumerate() {
            inside(plate(i).min);
            inside(plate(i).max);
            assert!(plate(i).contains(plate_logo(i).min) && plate(i).contains(plate_logo(i).max));
            inside(pad - vec2(PAD_HALF + PAD_R, PAD_R));
            inside(pad + vec2(PAD_HALF + PAD_R, PAD_R));
        }
        hexagon(GEAR, HEX_OUTER).into_iter().for_each(inside);
    }
}
