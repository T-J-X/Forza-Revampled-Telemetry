//! What the film kept of every node of the road: how long it was lit and by what, smoothed along
//! the road. Nothing here depends on the view.
use super::film::{axle_split, half_width};
use super::trail::{sub, Trail, CAP, STEP};
use fh6_kit::math::finite_or;
use std::f32::consts::PI;

/// The road's light at one node.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shot {
    /// Exposure (stops): the pedals open the shutter, and a slow car stays longer over each metre.
    pub stops: f32,
    /// Half the road's width (m).
    pub half: f32,
    /// How the road bends there (1/m): above 0 to the left.
    pub bend: f32,
    /// Stop lamps, 0..=1.
    pub brake: f32,
    /// Their light on the road, which reaches further, 0..=1.
    pub glow: f32,
    /// Metres between the lamps of the two axles across the road, signed (`film::axle_split`).
    pub split: f32,
}

/// Half of the smoothing windows (Hann), from the node itself outwards, a node a step: 32 m for the
/// speed, 28 m for the stop lamps' light on the road, 12 m for the pedals and the slide, 16 m for
/// the bend and 8 m for the stop lamps themselves.
const SPEED: [f32; 8] = [
    0.125, 0.120_242, 0.106_694, 0.086_418, 0.0625, 0.038_582, 0.018_306, 0.004_758,
];
const GLOW: [f32; 7] = [
    0.142_857, 0.135_784, 0.115_964, 0.087_322, 0.055_535, 0.026_894, 0.007_074,
];
const BEND: [f32; 4] = [0.25, 0.213_388, 0.125, 0.036_612];
const PEDAL: [f32; 3] = [0.333_333, 0.25, 0.083_333];
const LAMP: [f32; 2] = [0.5, 0.25];

/// Speeds (m/s) between which the time spent on a metre changes its light by a stop.
const SLOW: f32 = 11.0;
const FAST: f32 = 50.0;
/// Stops at the middle speed with both pedals up, and what a full pedal adds.
const BASE: f32 = -0.22;
const OPEN: f32 = 0.75;

/// The film: one [`Shot`] for each node of a [`Trail`].
#[derive(Debug, Clone, PartialEq)]
pub struct Film {
    /// Ring of [`CAP`] shots by node number, allocated once.
    shots: Box<[Shot]>,
    head: Shot,
    /// Every node up to this number is finished.
    done: u32,
}

impl Default for Film {
    fn default() -> Self {
        Self::new()
    }
}

impl Film {
    /// Nodes from the car within which a shot still settles.
    pub const SETTLES: usize = SPEED.len();

    /// An empty film.
    #[must_use]
    pub fn new() -> Self {
        Self {
            shots: vec![Shot::default(); CAP].into_boxed_slice(),
            head: Shot::default(),
            done: 0,
        }
    }

    /// Takes the nodes the trail has gained since the last call, and forgets the ones it lost. Call
    /// it after every [`Trail::update`].
    pub fn update(&mut self, trail: &Trail) {
        let number = trail.number();
        let settled = number.saturating_sub(Self::SETTLES as u32 - 1);
        let oldest = number - (trail.len() as u32).min(number);
        for n in self.done.min(settled).max(oldest)..number {
            // Node numbers start at 1.
            self.shots[(n + 1) as usize % CAP] = develop(trail, (number - n - 1) as usize as isize);
        }
        self.done = settled;
        self.head = develop(trail, -1);
    }

    /// The shot of node `i` back from the newest of `trail`, which [`Film::update`] has seen.
    #[must_use]
    pub fn shot(&self, trail: &Trail, i: usize) -> Shot {
        let i = i.min(trail.len().saturating_sub(1)) as u32;
        self.shots[trail.number().saturating_sub(i) as usize % CAP]
    }

    /// The car's own place.
    #[must_use]
    pub fn head(&self) -> Shot {
        self.head
    }
}

/// Averages `of` over a window round node `i`.
fn over<const N: usize>(window: &[f32; N], i: isize, of: impl Fn(isize) -> f32) -> f32 {
    let mut sum = window[0] * of(i);
    for (j, w) in window.iter().enumerate().skip(1) {
        sum += w * (of(i - j as isize) + of(i + j as isize));
    }
    sum
}

/// The light over node `i` back from the newest; -1 is the car. What the car has not driven yet
/// counts as it drives now, and what the film no longer has as its oldest node.
fn develop(trail: &Trail, i: isize) -> Shot {
    let oldest = trail.len().saturating_sub(1);
    let at = |k: isize| {
        let node = usize::try_from(k).ok().and_then(|k| trail.node(k.min(oldest)));
        node.or(trail.head()).copied().unwrap_or_default()
    };
    let speed_at = |k| finite_or(at(k).speed, 0.0).clamp(0.0, 150.0);
    let pedal = |v: f32| finite_or(v, 0.0).clamp(0.0, 1.0);
    let speed = over(&SPEED, i, speed_at);
    let split = axle_split(
        over(&PEDAL, i, |k| finite_or(at(k).slip, 0.0).clamp(-PI, PI)),
        over(&PEDAL, i, speed_at),
    );
    let pushed = over(&PEDAL, i, |k| pedal(at(k).throttle).max(pedal(at(k).brake)));
    let slow = 0.5 - ((speed.max(1.0) / SLOW).ln() / (FAST / SLOW).ln()).clamp(0.0, 1.0);
    Shot {
        stops: BASE + OPEN * pushed + slow,
        half: half_width(speed, split),
        bend: over(&BEND, i, |k| turn(trail, k)),
        brake: over(&LAMP, i, |k| pedal(at(k).brake)),
        glow: over(&GLOW, i, |k| pedal(at(k).brake)),
        split,
    }
}

/// How the road turns at node `i` (1/m), or at the nearest node that has two neighbours.
fn turn(trail: &Trail, i: isize) -> f32 {
    let last = trail.len() as isize - 2;
    if last < 1 {
        return 0.0;
    }
    let i = i.clamp(1, last) as usize;
    let (Some(newer), Some(here), Some(older)) = (trail.node(i - 1), trail.node(i), trail.node(i + 1)) else {
        return 0.0;
    };
    let (a, b) = (sub(here.pos, older.pos), sub(newer.pos, here.pos));
    (a[0] * b[2] - a[2] * b[0]).atan2(a[0] * b[0] + a[2] * b[2]) / STEP
}

#[cfg(test)]
mod tests {
    use super::super::trail::Node;
    use super::*;

    fn close(a: f32, b: f32, by: f32) -> bool {
        (a - b).abs() <= by
    }

    /// Drives `nodes` nodes on from the trail's head, turning `bend` (1/m, left above 0), and
    /// feeds the film once a node.
    fn drive(t: &mut Trail, f: &mut Film, heading: &mut f32, nodes: usize, bend: f32, like: Node) {
        for _ in 0..nodes {
            let p = t.head().map_or([0.0; 3], |n| n.pos);
            // Forza: +x right, +z ahead. A left turn takes the heading from +z to -x.
            *heading += bend * STEP;
            let pos = [
                p[0] - heading.sin() * STEP * 1.0001,
                p[1],
                p[2] + heading.cos() * STEP * 1.0001,
            ];
            t.update(&Node { pos, ..like }, STEP / like.speed.max(1.0));
            f.update(t);
        }
    }

    fn at_speed(speed: f32) -> Node {
        Node {
            speed,
            ..Node::default()
        }
    }

    /// The film after 200 m driven like `like`.
    fn after(like: Node) -> Shot {
        let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.0);
        drive(&mut t, &mut f, &mut h, 100, 0.0, like);
        f.shot(&t, 40)
    }

    #[test]
    fn every_window_is_a_hann_window() {
        fn check(half: &[f32]) {
            let n = half.len() as f32;
            for (j, w) in half.iter().enumerate() {
                let hann = 0.5 + 0.5 * (PI * j as f32 / n).cos();
                assert!(close(w * n, hann, 1e-4), "{n} nodes, {j}: {w}");
            }
        }
        check(&SPEED);
        check(&GLOW);
        check(&BEND);
        check(&PEDAL);
        check(&LAMP);
    }

    #[test]
    fn the_road_is_a_stop_brighter_where_the_car_was_slow() {
        let slow = after(at_speed(11.0)).stops;
        assert!(
            close(slow - after(at_speed(50.0)).stops, 1.0, 1e-4),
            "one stop between slow and fast"
        );
        assert!(close(slow, after(at_speed(6.0)).stops, 1e-4), "no more below 11 m/s");
        assert!(
            close(after(at_speed(50.0)).stops, after(at_speed(90.0)).stops, 1e-4),
            "no less over 50 m/s"
        );
        assert!(
            close(after(at_speed(23.452)).stops, -0.22, 1e-3),
            "the middle speed is the base exposure"
        );
    }

    #[test]
    fn either_pedal_opens_the_shutter() {
        let coast = after(at_speed(30.0)).stops;
        for (throttle, brake, more) in [(1.0, 0.0, 0.75), (0.0, 1.0, 0.75), (0.4, 0.0, 0.3), (0.2, 0.8, 0.6)] {
            let n = Node {
                throttle,
                brake,
                ..at_speed(30.0)
            };
            assert!(
                close(after(n).stops - coast, more, 1e-4),
                "throttle {throttle}, brake {brake}"
            );
        }
    }

    #[test]
    fn the_road_is_as_wide_as_it_was_fast() {
        assert!(close(after(at_speed(5.0)).half, 2.2, 1e-4), "a pass at walking pace");
        assert!(close(after(at_speed(30.0)).half, 4.2, 1e-4));
        assert!(close(after(at_speed(60.0)).half, 6.5, 1e-4), "a motorway");
    }

    #[test]
    fn a_stop_lamp_starts_sharply_and_its_light_softly() {
        let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.0);
        let rolls = at_speed(30.0);
        let brakes = Node { brake: 1.0, ..rolls };
        drive(&mut t, &mut f, &mut h, 60, 0.0, rolls);
        drive(&mut t, &mut f, &mut h, 60, 0.0, brakes);
        let at = |metres: f32| f.shot(&t, (59.0 - metres / STEP) as usize);
        assert!(at(-4.0).brake < 0.01 && at(6.0).brake > 0.99, "the lamp in 7 m");
        assert!(at(-14.0).glow < 0.01 && at(14.0).glow > 0.99, "its light in 27 m");
        assert!(at(-4.0).glow > 0.1 && at(4.0).glow < 0.9);
        for m in (-20..20).step_by(2) {
            let (a, b) = (at(m as f32), at(m as f32 + STEP));
            assert!(b.brake >= a.brake && b.glow >= a.glow, "it only grows");
        }
    }

    #[test]
    fn a_bend_is_as_tight_as_it_was_driven() {
        for radius in [12.0_f32, 30.0, 120.0] {
            for side in [1.0_f32, -1.0] {
                let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.4);
                drive(&mut t, &mut f, &mut h, 80, side / radius, at_speed(15.0));
                let bend = f.shot(&t, 40).bend;
                assert!(
                    close(bend * radius * side, 1.0, 0.03),
                    "radius {radius}, side {side}: {bend}"
                );
                assert!(close(f.head().bend * radius * side, 1.0, 0.10), "at the car");
            }
        }
        assert!(close(after(at_speed(15.0)).bend, 0.0, 1e-5), "a straight");
    }

    #[test]
    fn a_slide_parts_the_axles_and_widens_the_road() {
        let n = Node {
            slip: 0.54,
            ..at_speed(20.0)
        };
        let s = after(n);
        assert!(close(s.split, axle_split(0.54, 20.0), 1e-4));
        assert!(close(s.half, half_width(20.0, s.split), 1e-4) && s.half > half_width(20.0, 0.0) + 1.0);
    }

    #[test]
    fn a_shot_behind_the_car_never_changes_again() {
        let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.0);
        let mut number = 0;
        let mut kept: Vec<(u32, Shot)> = Vec::new();
        for i in 0..400 {
            let like = Node {
                throttle: (i as f32 * 0.31).sin().abs(),
                brake: (i as f32 * 0.17).cos().max(0.0),
                slip: 0.4 * (i as f32 * 0.05).sin(),
                ..at_speed(12.0 + 9.0 * (i as f32 * 0.11).sin())
            };
            drive(&mut t, &mut f, &mut h, 1, 0.04 * (i as f32 * 0.09).sin(), like);
            for (n, shot) in &kept {
                assert_eq!(f.shot(&t, (t.number() - n) as usize), *shot, "node {n}");
            }
            if t.number() != number && t.len() > Film::SETTLES {
                number = t.number();
                kept.push((number - Film::SETTLES as u32, f.shot(&t, Film::SETTLES)));
                let from = kept.len().saturating_sub(40);
                kept.drain(..from);
            }
        }
        assert_eq!(kept.len(), 40);
    }

    #[test]
    fn the_same_road_gives_the_same_film_however_it_arrives() {
        let like = |i: usize| Node {
            pos: [0.3 * (i as f32 * 0.4).sin(), 0.0, i as f32 * 2.0],
            throttle: (i as f32 * 0.31).sin().abs(),
            ..at_speed(20.0 + (i % 7) as f32)
        };
        let (mut one, mut a) = (Trail::new(), Film::new());
        let (mut two, mut b) = (Trail::new(), Film::new());
        for i in 0..1_300 {
            one.update(&like(i), 0.1);
            a.update(&one);
            two.update(&like(i), 0.1);
            if i % 9 == 0 {
                b.update(&two); // up to nine nodes at once
            }
        }
        b.update(&two);
        assert_eq!(one.len(), CAP, "longer than the film");
        for i in 0..one.len() {
            assert_eq!(a.shot(&one, i), b.shot(&two, i), "node {i}");
        }
    }

    #[test]
    fn a_new_exposure_and_a_rewind_forget_the_old_road() {
        let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.0);
        let full = Node {
            throttle: 1.0,
            ..at_speed(50.0)
        };
        drive(&mut t, &mut f, &mut h, 200, 0.0, full);
        // A fast travel, then the same number of nodes and more at another speed.
        t.update(
            &Node {
                pos: [9_000.0, 0.0, 0.0],
                ..at_speed(11.0)
            },
            0.016,
        );
        f.update(&t);
        drive(&mut t, &mut f, &mut h, 260, 0.0, at_speed(11.0));
        for i in 0..t.len() {
            assert!(close(f.shot(&t, i).stops, 0.28, 1e-3), "node {i}: {:?}", f.shot(&t, i));
        }
        // Reversing takes nodes back, one after another, and the road driven after it is the new one.
        let number = t.number();
        for _ in 0..20 {
            let pos = t.node(1).map_or([0.0; 3], |n| n.pos);
            t.update(&Node { pos, ..at_speed(3.0) }, 0.5);
            f.update(&t);
        }
        assert!(t.number() + 18 <= number, "{} of {number} nodes left", t.number());
        drive(&mut t, &mut f, &mut h, 40, 0.0, full);
        assert!(close(f.shot(&t, 20).stops, 0.03, 1e-3), "{:?}", f.shot(&t, 20));
    }

    #[test]
    fn every_frame_is_as_if_developed_in_one_go() {
        let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.3);
        let mut back = 0;
        for i in 0..500 {
            let speed = 14.0 + 9.0 * (i as f32 * 0.23).sin();
            if i % 90 > 78 {
                // Backwards for a while, node by node and between nodes.
                let (a, b) = (t.head(), t.node(1));
                let pos = a.zip(b).map_or([0.0; 3], |(a, b)| {
                    std::array::from_fn(|k| a.pos[k] + (b.pos[k] - a.pos[k]) * 0.7)
                });
                t.update(&Node { pos, ..at_speed(4.0) }, 0.1);
                f.update(&t);
                back += 1;
            } else if i == 260 {
                t.update(
                    &Node {
                        pos: [5_000.0, 0.0, 0.0],
                        ..at_speed(speed)
                    },
                    0.1,
                );
                f.update(&t);
            } else {
                let like = Node {
                    brake: (i as f32 * 0.4).cos().max(0.0),
                    slip: 0.5 * (i as f32 * 0.2).sin(),
                    ..at_speed(speed)
                };
                drive(&mut t, &mut f, &mut h, 1, 0.05 * (i as f32 * 0.07).sin(), like);
            }
            let mut whole = Film::new();
            whole.update(&t);
            assert_eq!(f.head(), whole.head(), "step {i}");
            for k in 0..t.len() {
                assert_eq!(f.shot(&t, k), whole.shot(&t, k), "step {i}, node {k} of {}", t.len());
            }
        }
        assert!(back > 50);
    }

    #[test]
    fn hostile_values_leave_the_film_whole() {
        let (mut t, mut f, mut h) = (Trail::new(), Film::new(), 0.0);
        drive(&mut t, &mut f, &mut h, 40, 0.0, at_speed(20.0));
        for v in [f32::NAN, f32::INFINITY, -1e30, 1e30] {
            let bad = Node {
                pos: t.head().map_or([0.0; 3], |n| [n.pos[0], n.pos[1], n.pos[2] + 2.1]),
                speed: v,
                throttle: v,
                brake: v,
                slip: v,
                ..Node::default()
            };
            t.update(&bad, 0.1);
            f.update(&t);
        }
        drive(&mut t, &mut f, &mut h, 40, 0.0, at_speed(20.0));
        for i in 0..t.len() {
            let s = f.shot(&t, i);
            let all = [s.stops, s.half, s.bend, s.brake, s.glow, s.split];
            assert!(all.iter().all(|v| v.is_finite()), "node {i}: {s:?}");
            assert!((2.0..=15.0).contains(&s.half) && (0.0..=1.0).contains(&s.brake) && (0.0..=1.0).contains(&s.glow));
            assert!((-1.0..=1.5).contains(&s.stops), "node {i}: {s:?}");
        }
    }
}
