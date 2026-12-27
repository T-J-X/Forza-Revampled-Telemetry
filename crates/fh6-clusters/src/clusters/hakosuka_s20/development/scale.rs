//! The printed faces of the rev counter and the speedometer (board r6): where a value stands, which
//! figures are printed and how far out, and where the coloured zones lie. No `Painter` here.
//!
//! The car's faces stay as they were printed: revs to 100 (x100 rpm) over 250 degrees, speed to 160 mph
//! or 240 km/h over 270. A car that goes beyond them gets the same marks with every figure doubled (revs
//! above 20,000 tripled). The face is picked at a standstill or with the next car, never under way.
//!
//! Angles are radians clockwise from 3 o'clock, as the kit takes them; sizes are 4K px.
use fh6_kit::math::finite_or;
use fh6_kit::{Signals, SpeedUnit};

/// Where the ticks and the coloured band of a large dial end, from the pivot.
pub(super) const TICKS_END: f32 = 110.0;
/// Where a long and a short tick begin, and how wide they are (0.786 and 0.855 of [`TICKS_END`]).
pub(super) const LONG: [f32; 2] = [86.5, 4.31];
pub(super) const SHORT: [f32; 2] = [94.0, 2.84];
/// Where the coloured band begins. The ticks run through it.
pub(super) const BAND_FROM: f32 = 97.0;
/// Height of a figure. Its nearest point stands 1.075 [`TICKS_END`] from the pivot, as on the car.
pub(super) const FIGURE: f32 = 26.7;

/// The yellow of the rev counter's zone (rpm on the car's own face; the same width of print on a
/// doubled one).
const YELLOW_RPM: f32 = 500.0;
/// Last mark of the car's rev counter (rpm).
const REVS_TOP: f32 = 10_000.0;
/// Under this speed the car stands, and its faces may change (m/s).
const STANDSTILL_MS: f32 = 0.5;

/// One printed face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Face {
    /// The value at the last mark (rpm, or the driver's unit of speed).
    pub top: f32,
    /// Where 0 stands, and how far the last mark lies from it (degrees, 0 at 12 o'clock).
    from: f32,
    sweep: f32,
    /// What the figure of the second long mark says; the first says 0.
    figure_step: u32,
    /// How far out the centre of each figure stands, from 0 on: worked out from the outlines of the
    /// car's figures (`boards\r6\src\print.js`).
    out: &'static [f32],
}

/// The rev counter's figures: the car's, doubled, tripled.
const REVS_OUT: [&[f32]; 3] = [
    &[
        129.06, 131.08, 134.42, 136.13, 134.95, 131.87, 134.90, 133.88, 134.27, 133.53, 139.18,
    ],
    &[
        129.06, 133.77, 134.12, 136.06, 135.01, 132.05, 136.30, 138.80, 137.23, 137.98, 142.27,
    ],
    &[
        129.06, 133.77, 134.33, 135.93, 136.61, 131.99, 136.25, 140.54, 142.87, 140.47, 142.07,
    ],
];
/// The speedometer's in mph: the car's, doubled.
const MPH_OUT: [&[f32]; 2] = [
    &[130.15, 133.92, 134.91, 135.70, 131.88, 137.63, 138.30, 137.99, 138.50],
    &[130.15, 133.62, 135.06, 137.91, 132.07, 140.65, 143.61, 141.23, 141.46],
];
/// The same in km/h.
const KMH_OUT: [&[f32]; 2] = [
    &[
        130.15, 135.15, 132.13, 135.11, 136.04, 136.09, 131.52, 135.71, 138.77, 138.16, 140.19, 142.37, 141.44,
    ],
    &[
        130.15, 134.86, 132.29, 139.08, 138.96, 137.32, 131.21, 137.53, 141.68, 142.72, 140.17, 135.84, 137.44,
    ],
];

impl Face {
    /// The rev counter's face for an engine with its limiter at `limiter_rpm` (0 or less: none known).
    pub fn revs(limiter_rpm: f32) -> Self {
        let limiter = finite_or(limiter_rpm, 0.0);
        let times = if limiter <= REVS_TOP {
            0
        } else if limiter <= 2.0 * REVS_TOP {
            1
        } else {
            2
        };
        Self {
            top: REVS_TOP * (times + 1) as f32,
            from: -125.0,
            sweep: 250.0,
            figure_step: 10 * (times as u32 + 1),
            out: REVS_OUT[times],
        }
    }

    /// The speedometer's face in `unit`, with its figures doubled or as on the car.
    pub fn speed(unit: SpeedUnit, doubled: bool) -> Self {
        let (top, out) = match unit {
            SpeedUnit::Mph => (160.0, MPH_OUT[usize::from(doubled)]),
            SpeedUnit::Kmh => (240.0, KMH_OUT[usize::from(doubled)]),
        };
        let times = if doubled { 2 } else { 1 };
        Self {
            top: top * times as f32,
            from: -135.0,
            sweep: 270.0,
            figure_step: 20 * times,
            out,
        }
    }

    /// The angle at `share` of the scale, 0 to 1.
    fn at(&self, share: f32) -> f32 {
        (self.from + self.sweep * share - 90.0).to_radians()
    }

    /// The angle of `value`. Past either end a pointer rests on the last mark.
    pub fn angle(&self, value: f32) -> f32 {
        self.at((finite_or(value, 0.0) / self.top).clamp(0.0, 1.0))
    }

    /// Every mark: its angle, and whether it is a long one. Each long mark has a figure.
    pub fn marks(&self) -> impl Iterator<Item = (f32, bool)> + '_ {
        let last = 2 * (self.out.len() - 1);
        (0..=last).map(move |i| (self.at(i as f32 / last as f32), i % 2 == 0))
    }

    /// Every figure: what it says, the angle and the distance of its centre.
    pub fn figures(&self) -> impl Iterator<Item = (u32, f32, f32)> + '_ {
        let last = (self.out.len() - 1) as f32;
        self.out
            .iter()
            .enumerate()
            .map(move |(i, r)| (i as u32 * self.figure_step, self.at(i as f32 / last), *r))
    }
}

/// The coloured band of a face: yellow from the first angle, red from the second to the last mark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Zone {
    pub yellow: f32,
    pub red: f32,
    /// Where the limiter cuts in. The lamp behind the print burns up to here; beyond it only its spill
    /// is left. On the speedometer, which has no lamp, it is the end.
    pub limit: f32,
    pub end: f32,
}

impl Zone {
    /// The rev counter's zone, from the live shift point: yellow before it, red from it to the last mark.
    /// `None` without a limiter or a shift point (an electric car): then no band is printed.
    pub fn revs(face: &Face, shift_rpm: f32, limiter_rpm: f32) -> Option<Self> {
        let (shift, limiter) = (finite_or(shift_rpm, 0.0), finite_or(limiter_rpm, 0.0));
        let yellow = YELLOW_RPM * face.top / REVS_TOP;
        (shift > yellow && limiter >= shift).then(|| Self {
            yellow: face.angle(shift - yellow),
            red: face.angle(shift),
            limit: face.angle(limiter),
            end: face.angle(face.top),
        })
    }

    /// The speedometer's zone, as printed on the car: yellow from 100 km/h, red from 195. A doubled face
    /// has it in the same place, at twice the speed.
    pub fn speed(face: &Face, unit: SpeedUnit) -> Self {
        let (yellow, red) = match unit {
            SpeedUnit::Mph => (62.0 / 160.0, 121.0 / 160.0),
            SpeedUnit::Kmh => (100.0 / 240.0, 195.0 / 240.0),
        };
        Self {
            yellow: face.at(yellow),
            red: face.at(red),
            limit: face.at(1.0),
            end: face.at(1.0),
        }
    }
}

/// The two faces this car has now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Faces {
    pub revs: Face,
    pub speed: Face,
    pub unit: SpeedUnit,
    car: i32,
    /// The fastest this car has been seen (m/s). Until the car's own top speed is stored, this is what
    /// tells that its speedometer needs the doubled figures.
    fastest: f32,
}

impl Faces {
    /// The faces of the car in `sig`.
    pub fn new(sig: &Signals) -> Self {
        let speed = finite_or(sig.speed_ms, 0.0).max(0.0);
        Self {
            revs: Face::revs(sig.limiter_rpm),
            speed: Face::speed(sig.unit, beyond(sig.unit, speed)),
            unit: sig.unit,
            car: sig.car_ordinal,
            fastest: speed,
        }
    }

    /// Takes this frame's car. Returns true when a face changed: with another car, at a standstill, or
    /// when the driver picked the other unit.
    pub fn update(&mut self, sig: &Signals) -> bool {
        let before = (self.revs, self.speed);
        let speed = finite_or(sig.speed_ms, 0.0).max(0.0);
        if sig.car_ordinal != self.car {
            *self = Self::new(sig);
        } else {
            self.fastest = self.fastest.max(speed);
            if speed < STANDSTILL_MS {
                self.revs = Face::revs(sig.limiter_rpm);
                self.speed = Face::speed(sig.unit, beyond(sig.unit, self.fastest));
            } else if sig.unit != self.unit {
                // The same doubling in the other unit, or the pointer would jump to another place.
                let doubled = self.speed.top > Face::speed(self.unit, false).top;
                self.speed = Face::speed(sig.unit, doubled);
            }
            self.unit = sig.unit;
        }
        before != (self.revs, self.speed)
    }

    /// `speed_ms` in the unit of the face.
    pub fn in_unit(&self, speed_ms: f32) -> f32 {
        in_unit(self.unit, speed_ms)
    }
}

fn in_unit(unit: SpeedUnit, speed_ms: f32) -> f32 {
    finite_or(speed_ms, 0.0)
        * match unit {
            SpeedUnit::Mph => 2.236_936_3,
            SpeedUnit::Kmh => 3.6,
        }
}

/// Whether `speed_ms` lies past the last mark of the car's own face.
fn beyond(unit: SpeedUnit, speed_ms: f32) -> bool {
    in_unit(unit, speed_ms) > Face::speed(unit, false).top
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An angle back in degrees clockwise from 12.
    fn clock(angle: f32) -> f32 {
        angle.to_degrees() + 90.0
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    fn all() -> Vec<Face> {
        let mut out: Vec<Face> = [8_700.0, 12_000.0, 25_000.0].map(Face::revs).to_vec();
        for unit in [SpeedUnit::Mph, SpeedUnit::Kmh] {
            out.extend([false, true].map(|doubled| Face::speed(unit, doubled)));
        }
        out
    }

    #[test]
    fn the_cars_own_faces_stand_as_printed() {
        let revs = Face::revs(8_700.0);
        for (rpm, deg) in [(0.0, -125.0), (5_000.0, 0.0), (5_200.0, 5.0), (10_000.0, 125.0)] {
            assert!(near(clock(revs.angle(rpm)), deg), "{rpm} rpm");
        }
        let kmh = Face::speed(SpeedUnit::Kmh, false);
        for (v, deg) in [(0.0, -135.0), (120.0, 0.0), (240.0, 135.0)] {
            assert!(near(clock(kmh.angle(v)), deg), "{v} km/h");
        }
        let mph = Face::speed(SpeedUnit::Mph, false);
        for (v, deg) in [(0.0, -135.0), (118.0, 64.125), (160.0, 135.0)] {
            assert!(near(clock(mph.angle(v)), deg), "{v} mph");
        }
    }

    #[test]
    fn every_long_mark_has_its_figure_and_the_last_one_says_the_top() {
        for face in all() {
            let long: Vec<f32> = face.marks().filter(|m| m.1).map(|m| m.0).collect();
            let figures: Vec<(u32, f32, f32)> = face.figures().collect();
            assert_eq!(long.len(), figures.len());
            for (mark, figure) in long.iter().zip(&figures) {
                assert!(near(*mark, figure.1));
                // Clear of the ticks inside, and on the sheet of radius 172 outside.
                assert!(figure.2 - 0.5 * FIGURE > TICKS_END, "{figure:?}");
                assert!(figure.2 + 0.5 * FIGURE < 172.0, "{figure:?}");
            }
            let last = figures.last().map_or(0, |f| f.0);
            let says = if face.top >= REVS_TOP { last * 100 } else { last };
            assert_eq!(says as f32, face.top);
            // The figure and the pointer agree.
            for (n, angle, _) in figures {
                let value = n as f32 * face.top / last as f32;
                assert!(near(face.angle(value), angle), "{n}");
            }
        }
    }

    /// As on the car, the ticks begin inside the coloured band and run through it.
    #[test]
    fn the_ticks_run_through_the_band() {
        const { assert!(LONG[0] < SHORT[0] && SHORT[0] < BAND_FROM && BAND_FROM < TICKS_END) };
        const { assert!(LONG[1] > SHORT[1]) };
    }

    #[test]
    fn a_pointer_rests_on_the_last_mark_and_bad_numbers_stay_on_the_face() {
        for face in all() {
            assert_eq!(face.angle(face.top * 1.3), face.angle(face.top));
            assert_eq!(face.angle(-50.0), face.angle(0.0));
            for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                assert_eq!(face.angle(bad), face.angle(0.0));
            }
        }
        assert_eq!(Face::revs(f32::NAN).top, 10_000.0);
    }

    #[test]
    fn an_engine_beyond_the_scale_gets_doubled_or_tripled_figures() {
        for (limiter, top) in [
            (0.0, 10_000.0),
            (6_200.0, 10_000.0),
            (10_000.0, 10_000.0),
            (10_001.0, 20_000.0),
            (12_400.0, 20_000.0),
            (20_000.0, 20_000.0),
            (21_000.0, 30_000.0),
        ] {
            let face = Face::revs(limiter);
            assert_eq!(face.top, top, "limiter {limiter}");
            // The limiter itself is always on the scale.
            assert!(limiter <= face.top);
        }
    }

    #[test]
    fn the_zone_follows_the_live_shift_point() {
        // The review car, a car that shifts at 6,000, and one at 12,000 on the doubled face.
        for (shift, limiter, yellow, red) in [
            (8_439.0, 8_700.0, 73.475, 85.975),
            (6_000.0, 6_186.0, 12.5, 25.0),
            (12_000.0, 12_371.0, 12.5, 25.0),
        ] {
            let face = Face::revs(limiter);
            let z = Zone::revs(&face, shift, limiter).unwrap();
            assert!(near(clock(z.yellow), yellow), "{shift}: {}", clock(z.yellow));
            assert!(near(clock(z.red), red), "{shift}: {}", clock(z.red));
            assert!(z.red < z.limit && z.limit < z.end);
            assert!(near(clock(z.end), 125.0));
        }
        // No limiter, no shift point, or numbers that make no sense: nothing is printed.
        let face = Face::revs(0.0);
        for (shift, limiter) in [(0.0, 0.0), (0.0, 8_000.0), (f32::NAN, 8_000.0), (9_000.0, 8_000.0)] {
            assert_eq!(Zone::revs(&face, shift, limiter), None, "{shift} of {limiter}");
        }
        let kmh = Face::speed(SpeedUnit::Kmh, false);
        let z = Zone::speed(&kmh, SpeedUnit::Kmh);
        assert!(near(z.yellow, kmh.angle(100.0)) && near(z.red, kmh.angle(195.0)));
        let twice = Face::speed(SpeedUnit::Kmh, true);
        assert_eq!(
            Zone::speed(&twice, SpeedUnit::Kmh),
            z,
            "the same print, doubled figures"
        );
    }

    fn signals(car: i32, mph: f32, limiter: f32) -> Signals {
        Signals {
            car_ordinal: car,
            speed_ms: mph / 2.236_936_3,
            limiter_rpm: limiter,
            unit: SpeedUnit::Mph,
            ..Signals::default()
        }
    }

    #[test]
    fn the_figures_change_at_a_standstill_or_with_the_next_car_never_under_way() {
        let mut faces = Faces::new(&signals(7, 90.0, 8_700.0));
        assert_eq!((faces.revs.top, faces.speed.top), (10_000.0, 160.0));
        for mph in [150.0, 171.0, 236.0, 40.0] {
            assert!(!faces.update(&signals(7, mph, 12_400.0)), "{mph} mph");
        }
        assert!(faces.update(&signals(7, 0.0, 12_400.0)));
        assert_eq!((faces.revs.top, faces.speed.top), (20_000.0, 320.0));
        assert!(!faces.update(&signals(7, 30.0, 12_400.0)), "and they stay");
        // The next car starts on the car's own faces, even while it rolls.
        assert!(faces.update(&signals(8, 60.0, 7_500.0)));
        assert_eq!((faces.revs.top, faces.speed.top), (10_000.0, 160.0));
    }

    #[test]
    fn another_unit_shows_at_once_with_the_same_doubling() {
        let mut faces = Faces::new(&signals(7, 200.0, 8_700.0));
        assert_eq!(faces.speed.top, 320.0);
        let metric = Signals {
            unit: SpeedUnit::Kmh,
            ..signals(7, 100.0, 8_700.0)
        };
        assert!(faces.update(&metric));
        assert_eq!((faces.speed.top, faces.unit), (480.0, SpeedUnit::Kmh));
        assert!((faces.in_unit(metric.speed_ms) - 160.934).abs() < 0.01);
    }
}
