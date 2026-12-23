//! A car that drives, for the tests.
use super::lens::{Lens, Spec, View};
use super::light::{Fall, Look};
use super::road::Road;
use super::shots::Film;
use super::trail::{Node, Trail};

/// No shift cue and no limiter.
pub const CRUISE: Look = Look {
    shift: 0.0,
    limiter: false,
    colour: [0.31, 0.27, 0.99],
};
/// The moment to shift.
pub const SHIFT: Look = Look { shift: 1.0, ..CRUISE };

/// The three layouts.
pub const VIEWS: [Spec; 3] = [Spec::COCKPIT, Spec::HOOD, Spec::COMPACT];

/// Metres, bend to the left (1/m), speed (m/s) and brake of one stretch.
pub type Leg = (f32, f32, f32, f32);

/// Two kilometres of a pass: straights, hairpins of 11 to 15 m, and faster bends.
pub const PASS: [Leg; 19] = [
    (260.0, 0.0, 30.0, 0.0),
    (60.0, 0.0, 22.0, 1.0),
    (38.0, 1.0 / 12.0, 11.0, 0.0),
    (150.0, 0.0, 24.0, 0.0),
    (70.0, -1.0 / 90.0, 25.0, 0.0),
    (30.0, 0.0, 18.0, 1.0),
    (45.0, -1.0 / 14.0, 12.0, 0.0),
    (190.0, 0.0, 26.0, 0.0),
    (80.0, 1.0 / 110.0, 28.0, 0.0),
    (35.0, 0.0, 20.0, 1.0),
    (40.0, 1.0 / 13.0, 12.0, 0.0),
    (160.0, 0.0, 25.0, 0.0),
    (36.0, -1.0 / 11.5, 11.0, 0.3),
    (210.0, 0.0, 27.0, 0.0),
    (90.0, 1.0 / 120.0, 30.0, 0.0),
    (40.0, 0.0, 20.0, 1.0),
    (44.0, 1.0 / 14.0, 12.0, 0.0),
    (140.0, 0.0, 24.0, 0.0),
    (61.0, -1.0 / 60.0, 24.0, 0.0),
];

/// A car, its road, and the lens that follows it.
pub struct Drive {
    /// The driven road.
    pub trail: Trail,
    /// What the film keeps of it.
    pub film: Film,
    /// The lens of the layout it was driven for.
    pub lens: Lens,
    /// World position (m).
    pub pos: [f32; 3],
    /// Where the car heads, from +x towards +z (rad).
    pub way: f32,
    /// Its body slip (rad), from here on.
    pub slip: f32,
    /// It goes up a gear after so many metres, again and again.
    pub shifts: f32,
    gone: f32,
}

impl Drive {
    /// A car that stands on a slope.
    pub fn new() -> Self {
        Self {
            trail: Trail::new(),
            film: Film::new(),
            lens: Lens::waiting(0.0),
            pos: [40.0, 3.0, -20.0],
            way: 0.7,
            slip: 0.0,
            shifts: f32::INFINITY,
            gone: 0.0,
        }
    }

    /// Drives the stretches one after another, 120 times a second.
    pub fn drive(mut self, legs: &[Leg], spec: &Spec) -> Self {
        let dt = 1.0 / 120.0;
        for &(metres, bend, speed, brake) in legs {
            let mut gone = 0.0;
            while gone < metres {
                let step = speed * dt;
                // A bend to the left turns from +x towards +z.
                self.way += bend * step;
                self.pos[0] += self.way.cos() * step;
                self.pos[2] += self.way.sin() * step;
                self.pos[1] += 0.03 * step;
                gone += step;
                self.gone += step;
                let upshift = self.gone >= self.shifts;
                if upshift {
                    self.gone = 0.0;
                }
                self.trail.update(
                    &Node {
                        pos: self.pos,
                        speed,
                        brake,
                        throttle: 1.0 - brake,
                        slip: self.slip,
                        upshift,
                        ..Node::default()
                    },
                    dt,
                );
                self.film.update(&self.trail);
                self.lens.update(&self.trail, spec, speed, dt);
            }
        }
        self
    }

    /// What the lens sees now.
    pub fn view(&self, spec: &Spec) -> View {
        self.lens.view(spec, self.pos)
    }

    /// The road in its picture.
    pub fn road(&self, spec: &Spec, look: &Look) -> Road {
        Road::lay(&self.trail, &self.film, &Fall::new(), &self.view(spec), look)
    }
}
