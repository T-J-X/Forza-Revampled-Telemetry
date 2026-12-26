//! The road the car has just driven: [`PLACES`] places, one every [`STEP_M`] metres back from the
//! car, each with how hard the brake was pressed there. The dash draws the road's edges through
//! them and colours the stretch that was braked on.
//!
//! The path is the car's own. [`WorldMapTrailBuffer`] keeps its world position every two metres and
//! starts afresh when the game rewinds. A packet whose position is exactly zero does not carry one
//! (the OSD's live view, a still review state): the path is then reckoned from the speed and the
//! bend. Where no path is known yet, the road runs straight back, as the approved board draws it.
//!
//! Ground points are metres with the car at the origin, +x right and +z the way it is going, as in
//! [`super::ahead`]: the road behind leaves the car straight back and meets the path ahead without
//! a kink.
use super::ahead::{Arc, MAX_SPEED};
use fh6_core::WorldMapTrailBuffer;
use fh6_kit::cluster::Gear;
use fh6_kit::math::{finite_or, lerp, smoothstep, vec3, Vec3};
use fh6_kit::{vec2, Signals, Vec2};
use std::f32::consts::TAU;

/// The distance between two places (metres).
pub(super) const STEP_M: f32 = 2.5;
/// How many places there are: the car's own, and 35 m back from it.
pub(super) const PLACES: usize = 15;
/// The way the car is going is read over at least this much of its path (metres).
const HEADING_OVER_M: f32 = 2.0;
/// The longest frame (seconds) the reckoning moves on by.
const LONGEST_FRAME_S: f32 = 0.25;

/// One place of the road behind.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Place {
    at: Vec3,
    /// The way the car went here (radians, positive to the right of the way it goes now).
    heading: f32,
    /// How hard the brake was pressed (0..=1).
    pub(super) brake: f32,
}

impl Place {
    /// The ground point `side` metres to the right of the path.
    pub(super) fn beside(&self, side: f32) -> Vec3 {
        let (sin, cos) = self.heading.sin_cos();
        vec3(self.at.x + side * cos, 0.0, self.at.z - side * sin)
    }
}

/// The road behind the car, this frame.
#[derive(Debug, Clone)]
pub(super) struct Behind {
    trail: WorldMapTrailBuffer,
    places: [Place; PLACES],
    /// Where the car is by its own speed and bend (x and z, metres) and the way it is going there,
    /// for a packet without a position.
    reckoned: Vec2,
    reckoned_heading: f32,
    race_on: bool,
    car: i32,
}

impl Behind {
    /// A road that runs straight back.
    pub(super) fn new() -> Self {
        let mut road = Self {
            trail: WorldMapTrailBuffer::new(),
            places: [Place::default(); PLACES],
            reckoned: Vec2::ZERO,
            reckoned_heading: 0.0,
            race_on: false,
            car: 0,
        };
        road.look_back(Vec2::ZERO, Arc::default(), 0.0);
        road
    }

    /// Advances with this frame's signals. `arc` is the path the car is on now
    /// ([`super::ahead::Ahead::arc`]).
    pub(super) fn update(&mut self, sig: &Signals, arc: Arc, dt: f32) {
        let same_drive = sig.race_on == self.race_on && sig.car_ordinal == self.car;
        (self.race_on, self.car) = (sig.race_on, sig.car_ordinal);
        // A car that backs up drives over its own path, which is then no longer behind it.
        if !same_drive || sig.gear == Gear::Reverse {
            self.trail.reset();
        }
        let here = self.position(sig, arc, dt);
        let brake = finite_or(sig.brake, 0.0).clamp(0.0, 1.0);
        self.trail.update_with_brake(here.x, here.y, brake);
        self.look_back(here, arc, brake);
    }

    /// The places from the car (first) back.
    pub(super) fn places(&self) -> &[Place; PLACES] {
        &self.places
    }

    /// The car's world position (x and z): the packet's, or the reckoned one.
    fn position(&mut self, sig: &Signals, arc: Arc, dt: f32) -> Vec2 {
        if sig.position != [0.0; 3] {
            return vec2(finite_or(sig.position[0], 0.0), finite_or(sig.position[2], 0.0));
        }
        let gone = finite_or(sig.speed_ms, 0.0).clamp(0.0, MAX_SPEED) * finite_or(dt, 0.0).clamp(0.0, LONGEST_FRAME_S);
        self.reckoned_heading = (self.reckoned_heading + arc.heading(gone)).rem_euclid(TAU);
        let (sin, cos) = self.reckoned_heading.sin_cos();
        self.reckoned += vec2(sin, cos) * gone;
        self.reckoned
    }

    /// Finds the places again from the trail and where the car is on it.
    fn look_back(&mut self, here: Vec2, arc: Arc, brake: f32) {
        // From the newest node to the oldest: where it lies from the car, in the world's own axes,
        // and the brake on the way to it.
        let nodes = (0..self.trail.count()).rev().filter_map(|i| {
            let p = self.trail.node(i)?;
            Some((vec2(p.x, p.z) - here, self.trail.brake(i)?))
        });
        // The line to a node bends half as much as the road does over it.
        let heading = nodes
            .clone()
            .map(|(d, _)| (d, d.length()))
            .find(|&(_, length)| length >= HEADING_OVER_M)
            .map_or(0.0, |(d, length)| (-d.x).atan2(-d.y) + 0.5 * arc.heading(length));
        let (sin, cos) = heading.sin_cos();

        let mut places = [Place::default(); PLACES];
        places[0].brake = brake;
        let back = |i: usize| i as f32 * STEP_M;
        // One leg of the trail after the other, and the places that lie on it.
        let (mut from, mut pressed, mut gone, mut way) = (Vec2::ZERO, brake, 0.0, vec2(0.0, -1.0));
        let mut next = 1;
        for (d, node_brake) in nodes {
            let node = vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos);
            let leg = (node - from).length();
            if leg > 1.0e-3 {
                way = (node - from) * (1.0 / leg);
                while next < PLACES && back(next) <= gone + leg {
                    let along = back(next) - gone;
                    places[next].at = on_the_ground(from + way * along);
                    places[next].brake = lerp(pressed, node_brake, along / leg);
                    next += 1;
                }
            }
            (from, pressed, gone) = (node, node_brake, gone + leg);
            if next == PLACES {
                break;
            }
        }
        // Nobody has seen the rest: straight on back.
        for (i, place) in places.iter_mut().enumerate().skip(next) {
            place.at = on_the_ground(from + way * (back(i) - gone));
        }
        for i in 1..PLACES {
            let (ahead, behind) = (places[i - 1].at, places[(i + 1).min(PLACES - 1)].at);
            places[i].heading = (ahead.x - behind.x).atan2(ahead.z - behind.z);
        }
        self.places = places;
    }
}

fn on_the_ground(p: Vec2) -> Vec3 {
    vec3(p.x, 0.0, p.y)
}

/// How a stretch of road that was braked on is coloured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Braked {
    /// The strength of the colour (0..=1): none for a brush of the pedal.
    pub(super) strength: f32,
    /// The way from the caution colour (0) to the warning colour (1).
    pub(super) hard: f32,
}

/// The colour of a stretch where the brake was pressed `brake` hard (0..=1): caution from a fifth
/// of the pedal, warning from three fifths. Both come in over a tenth of the pedal's way, so one
/// held at a step does not flicker.
pub(super) fn braked(brake: f32) -> Braked {
    Braked {
        strength: smoothstep(0.15, 0.25, brake),
        hard: smoothstep(0.55, 0.65, brake),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A car on a path of constant curvature, which starts anywhere in the world and heads anywhere.
    struct Drive {
        road: Behind,
        arc: Arc,
        start: (f32, f32),
        turned: f32,
        driven: f32,
        speed: f32,
        /// Whether the packet carries the position.
        located: bool,
    }

    impl Drive {
        fn new(bend: f32, speed: f32) -> Self {
            Self {
                road: Behind::new(),
                arc: Arc { bend },
                start: (-1200.0, 3400.0),
                turned: 2.1,
                driven: 0.0,
                speed,
                located: true,
            }
        }

        fn signals(&self, brake: f32) -> Signals {
            let p = self.arc.at(self.driven, 0.0);
            let (sin, cos) = self.turned.sin_cos();
            Signals {
                race_on: true,
                car_ordinal: 3667,
                gear: Gear::Forward(4),
                speed_ms: self.speed,
                brake,
                position: if self.located {
                    [
                        self.start.0 + p.x * cos + p.z * sin,
                        150.0,
                        self.start.1 - p.x * sin + p.z * cos,
                    ]
                } else {
                    [0.0; 3]
                },
                ..Signals::default()
            }
        }

        /// Drives `metres` on at `hz` frames a second.
        fn on(&mut self, metres: f32, brake: f32, hz: f32) {
            let frames = (metres / self.speed * hz).round() as usize;
            for _ in 0..frames {
                self.driven += self.speed / hz;
                self.road.update(&self.signals(brake), self.arc, 1.0 / hz);
            }
        }

        /// The largest distance (metres) between a place and where the car really was there.
        fn error(&self) -> f32 {
            (0..PLACES)
                .map(|i| {
                    let (got, want) = (self.road.places()[i].at, self.arc.at(-(i as f32) * STEP_M, 0.0));
                    (got.x - want.x).hypot(got.z - want.z)
                })
                .fold(0.0, f32::max)
        }
    }

    /// The road the board draws where no path is known: straight back, nothing braked on.
    fn straight(road: &Behind) -> bool {
        road.places().iter().enumerate().all(|(i, p)| {
            p.at.x.abs() < 1.0e-3
                && (p.at.z + i as f32 * STEP_M).abs() < 1.0e-3
                && p.heading.abs() < 1.0e-3
                && p.brake == 0.0
        })
    }

    #[test]
    fn without_a_path_the_road_runs_straight_back() {
        assert!(straight(&Behind::new()));
        let mut d = Drive::new(0.0, 40.0);
        d.road.update(&d.signals(0.0), d.arc, 1.0 / 60.0);
        assert!(straight(&d.road), "the first frame of a drive");
        // Its edges, six metres either side: board R4.3 A and B.
        let end = d.road.places()[PLACES - 1];
        assert_eq!((end.beside(-6.0).x, end.beside(6.0).x), (-6.0, 6.0));
        assert_eq!(end.beside(6.0).z, -35.0);
    }

    #[test]
    fn the_road_behind_is_the_one_the_car_drove() {
        // Whichever way the car heads in the world, at three frame rates: bends of 50 m and 400 m
        // radius, a straight, and with the position reckoned.
        for located in [true, false] {
            for bend in [0.02, -0.02, 0.0025, 0.0] {
                for hz in [60.0, 120.0, 144.0] {
                    let mut d = Drive::new(bend, 30.0);
                    d.located = located;
                    d.on(90.0, 0.0, hz);
                    let e = d.error();
                    assert!(e < 0.15, "{e} m off: located {located}, bend {bend}, {hz} Hz");
                }
            }
        }
    }

    #[test]
    fn its_edges_stay_six_metres_from_the_path() {
        let mut d = Drive::new(0.02, 30.0);
        d.on(90.0, 0.0, 60.0);
        for (i, p) in d.road.places().iter().enumerate() {
            for side in [-6.0, 6.0] {
                let (got, want) = (p.beside(side), d.arc.at(-(i as f32) * STEP_M, side));
                let e = (got.x - want.x).hypot(got.z - want.z);
                assert!(e < 0.35, "place {i}, side {side}: {e} m off");
            }
        }
    }

    #[test]
    fn a_node_that_joins_the_trail_moves_nothing() {
        // On an even bend every frame shows the same road, so whatever moves is an artefact.
        let mut d = Drive::new(0.02, 30.0);
        d.on(90.0, 0.0, 60.0);
        for frame in 0..120 {
            let before = *d.road.places();
            d.on(0.5, 0.0, 60.0);
            for (a, b) in before.iter().zip(d.road.places()) {
                let moved = (a.at.x - b.at.x).hypot(a.at.z - b.at.z);
                assert!(moved < 0.12, "frame {frame}: {moved} m");
            }
        }
    }

    #[test]
    fn the_brakes_stay_where_they_were_pressed() {
        for hz in [60.0, 120.0, 144.0] {
            let mut d = Drive::new(0.004, 40.0);
            d.on(80.0, 0.0, hz);
            d.on(10.0, 0.9, hz);
            let pressed = |d: &Drive| d.road.places().map(|p| p.brake);
            let b = pressed(&d);
            assert!(b[..4].iter().all(|&b| b > 0.85), "{hz} Hz, still on the brakes: {b:?}");
            assert!(b[6..].iter().all(|&b| b == 0.0), "{hz} Hz, before them: {b:?}");
            // Fifteen metres on, the braked ten lie from 15 m to 25 m back.
            d.on(15.0, 0.0, hz);
            let b = pressed(&d);
            assert!(b[..5].iter().all(|&b| b == 0.0), "{hz} Hz, after them: {b:?}");
            assert!(b[8] > 0.85, "{hz} Hz, on them: {b:?}");
            assert!(b[12..].iter().all(|&b| b == 0.0), "{hz} Hz, before them: {b:?}");
        }
    }

    #[test]
    fn a_new_race_another_car_and_reverse_start_a_new_road() {
        let driven = || {
            let mut d = Drive::new(0.02, 30.0);
            d.on(90.0, 0.8, 60.0);
            assert!(!straight(&d.road));
            d
        };
        let step = |change: fn(&mut Signals)| {
            let mut d = driven();
            let mut sig = d.signals(0.0);
            change(&mut sig);
            d.road.update(&sig, d.arc, 1.0 / 60.0);
            straight(&d.road)
        };
        assert!(step(|s| s.race_on = false), "the race is over");
        assert!(step(|s| s.car_ordinal = 1), "another car");
        assert!(step(|s| s.gear = Gear::Reverse), "in reverse");
        assert!(step(|s| s.position[0] += 500.0), "somewhere else");
        assert!(!step(|_| ()), "the same drive");
    }

    #[test]
    fn a_car_that_stands_keeps_its_road() {
        let mut d = Drive::new(0.02, 30.0);
        d.on(90.0, 0.0, 60.0);
        let before = *d.road.places();
        d.speed = 0.0;
        for _ in 0..60 {
            d.road.update(&d.signals(0.0), d.arc, 1.0 / 60.0);
        }
        for (a, b) in before.iter().zip(d.road.places()) {
            assert_eq!(a.at, b.at);
        }
    }

    #[test]
    fn the_colour_tells_how_hard() {
        let tone = |b| {
            let z = braked(b);
            (z.strength, z.hard)
        };
        assert_eq!(tone(0.0), (0.0, 0.0));
        assert_eq!(tone(0.10), (0.0, 0.0), "a brush of the pedal");
        assert_eq!(tone(0.40), (1.0, 0.0), "caution");
        assert_eq!(tone(1.0), (1.0, 1.0), "warning");
        // The steps lie at 20 % and 60 %, and a pedal held on one moves the colour, never flips it.
        assert!((braked(0.20).strength - 0.5).abs() < 1.0e-3 && (braked(0.60).hard - 0.5).abs() < 1.0e-3);
        let wobble = (braked(0.61).hard - braked(0.59).hard).abs();
        assert!(wobble < 0.31, "{wobble}");
    }

    #[test]
    fn broken_signals_never_bend_the_road_out_of_the_world() {
        for bad in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::MAX,
            -f32::MAX,
            1.0e7,
            -1.0e7,
        ] {
            for field in 0..5 {
                for located in [true, false] {
                    let mut d = Drive::new(0.02, 30.0);
                    d.located = located;
                    d.on(40.0, 0.5, 60.0);
                    for frame in 0..40 {
                        let mut sig = d.signals(0.5);
                        let mut dt = 1.0 / 60.0;
                        match field {
                            0 => sig.position[0] = bad,
                            1 => sig.position[2] = bad,
                            2 => sig.speed_ms = bad,
                            3 => sig.brake = bad,
                            _ => dt = bad,
                        }
                        d.road.update(&sig, d.arc, dt);
                        for p in d.road.places() {
                            let what = format!("{bad} in field {field}, frame {frame}: {p:?}");
                            assert!(p.at.x.abs() <= 36.0 && p.at.z.abs() <= 36.0, "{what}");
                            assert!(p.heading.is_finite() && (0.0..=1.0).contains(&p.brake), "{what}");
                        }
                    }
                }
            }
        }
    }
}
