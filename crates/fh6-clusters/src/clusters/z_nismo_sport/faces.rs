//! The three faces on the dash top, BOOST, POWER and G: what they print, where a reading stands on
//! them, and when a strong car gets the face with doubled figures. No painter here.
//!
//! The faces follow the driver's units: psi and x100 hp, or x100 kPa and x100 kW (the pressure
//! goes with the speed unit, because the menu has none of its own). A car that is stronger than its
//! face shows the same face with doubled figures ([`Range`]). The vacuum half of BOOST never
//! doubles: no engine draws more than one atmosphere.
use fh6_kit::math::finite_or;
use fh6_kit::{PowerUnit, SpeedUnit};

/// The faces' sweep (degrees), clockwise from lower left to 3 o'clock.
pub(super) const SWEEP_DEG: f32 = 225.0;
/// Where the sweep starts (degrees clockwise from 3 o'clock, the kit's convention): 135 before noon.
const START_DEG: f32 = 135.0;

/// Watts in a horsepower (mechanical).
const W_PER_HP: f32 = 745.7;
/// How many x100 kPa a psi is.
const BAR_PER_PSI: f32 = 0.068_947_57;
/// A reading counts for the choice of the face once it was held this long (s): the pull of an
/// engine does, a crash of 10 g does not.
const HELD_S: f32 = 0.25;

/// One face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Face {
    /// The name at the lower right of the hub.
    pub name: &'static str,
    /// The unit above the hub.
    pub unit: &'static str,
    /// The labels of the long marks from the first to the last; an empty one is a mark alone.
    pub labels: &'static [&'static str],
    /// Steps from one long mark to the next.
    pub parts: u8,
    /// True when the first step has no short marks (BOOST, as on the car).
    pub bare_first: bool,
    /// The white arcs, as shares of the sweep.
    pub arcs: &'static [(f32, f32)],
    /// The reading at the start of the sweep, 0 or under it.
    low: f32,
    /// The reading at its end.
    high: f32,
    /// Where 0 stands, as a share of the sweep.
    zero: f32,
}

/// One mark of a face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mark {
    /// Its place, as a share of the sweep.
    pub share: f32,
    /// A long mark, which may carry a label.
    pub long: bool,
}

const BOOST_PSI: Face = Face {
    name: "BOOST",
    unit: "psi",
    labels: &["-15", "-10", "", "0", "", "10", "", "20"],
    parts: 2,
    bare_first: true,
    arcs: &[(0.0, 1.0 / 7.0), (5.0 / 7.0, 1.0)],
    low: -15.0,
    high: 20.0,
    zero: 3.0 / 7.0,
};
const BOOST_BAR: Face = Face {
    name: "BOOST",
    unit: "x100kPa",
    labels: &["-1.0", "-0.5", "0", "0.5", "1.0", "1.5"],
    parts: 5,
    bare_first: true,
    arcs: &[(0.0, 0.2), (0.6, 1.0)],
    low: -1.0,
    high: 1.5,
    zero: 0.4,
};
const POWER_HP: Face = Face {
    name: "POWER",
    unit: "x100hp",
    labels: &["0", "1", "2", "3", "4", "5", "6"],
    parts: 4,
    bare_first: false,
    arcs: &[(0.5, 1.0)],
    low: 0.0,
    high: 6.0,
    zero: 0.0,
};
const POWER_KW: Face = Face {
    unit: "x100kW",
    labels: &["0", "1", "2", "3", "4"],
    high: 4.0,
    ..POWER_HP
};
const G: Face = Face {
    name: "G",
    unit: "x1g",
    labels: &["0", "0.5", "1.0", "1.5"],
    parts: 5,
    bare_first: false,
    arcs: &[(2.0 / 3.0, 1.0)],
    low: 0.0,
    high: 1.5,
    zero: 0.0,
};

/// The faces in twos: as the car has it, then with doubled figures.
static BOOST_FACES: [[Face; 2]; 2] = [
    [
        BOOST_PSI,
        Face {
            labels: &["-15", "-10", "", "0", "", "20", "", "40"],
            high: 40.0,
            ..BOOST_PSI
        },
    ],
    [
        BOOST_BAR,
        Face {
            labels: &["-1.0", "-0.5", "0", "1.0", "2.0", "3.0"],
            high: 3.0,
            ..BOOST_BAR
        },
    ],
];
/// See [`BOOST_FACES`].
static POWER_FACES: [[Face; 2]; 2] = [
    [
        POWER_HP,
        Face {
            labels: &["0", "2", "4", "6", "8", "10", "12"],
            high: 12.0,
            ..POWER_HP
        },
    ],
    [
        POWER_KW,
        Face {
            labels: &["0", "2", "4", "6", "8"],
            high: 8.0,
            ..POWER_KW
        },
    ],
];
/// See [`BOOST_FACES`].
static G_FACES: [Face; 2] = [
    G,
    Face {
        labels: &["0", "1.0", "2.0", "3.0"],
        high: 3.0,
        ..G
    },
];

impl Face {
    /// The boost face for the driver's speed unit; `doubled` for a strong car.
    #[must_use]
    pub fn boost(unit: SpeedUnit, doubled: bool) -> &'static Self {
        &BOOST_FACES[usize::from(unit == SpeedUnit::Kmh)][usize::from(doubled)]
    }

    /// The power face for the driver's power unit; `doubled` for a strong car.
    #[must_use]
    pub fn power(unit: PowerUnit, doubled: bool) -> &'static Self {
        &POWER_FACES[usize::from(unit == PowerUnit::Kw)][usize::from(doubled)]
    }

    /// The G face; `doubled` for a car that corners or brakes harder than 1.5 g.
    #[must_use]
    pub fn g(doubled: bool) -> &'static Self {
        &G_FACES[usize::from(doubled)]
    }

    /// Where `reading` stands: 0 to 1 of the sweep, at its ends for a reading past them.
    #[must_use]
    pub fn share(&self, reading: f32) -> f32 {
        let v = finite_or(reading, 0.0);
        let share = if v < 0.0 && self.low < 0.0 {
            self.zero * (1.0 - v / self.low)
        } else {
            self.zero + (1.0 - self.zero) * v / self.high
        };
        share.clamp(0.0, 1.0)
    }

    /// Every mark, from the first to the last.
    pub fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        let parts = usize::from(self.parts.max(1));
        let last = self.labels.len().saturating_sub(1) * parts;
        (0..=last)
            .filter(move |i| !(self.bare_first && (1..parts).contains(i)))
            .map(move |i| Mark {
                share: i as f32 / last.max(1) as f32,
                long: i.is_multiple_of(parts),
            })
    }
}

/// The angle of a place on the sweep: radians, clockwise from 3 o'clock.
#[must_use]
pub(super) fn angle(share: f32) -> f32 {
    (START_DEG + SWEEP_DEG * share).to_radians()
}

/// `psi` in the unit of the boost face.
#[must_use]
pub(super) fn boost(psi: f32, unit: SpeedUnit) -> f32 {
    match unit {
        SpeedUnit::Mph => psi,
        SpeedUnit::Kmh => psi * BAR_PER_PSI,
    }
}

/// `watts` in the unit of the power face, x100 hp or x100 kW.
#[must_use]
pub(super) fn power(watts: f32, unit: PowerUnit) -> f32 {
    watts
        / match unit {
            PowerUnit::Hp => 100.0 * W_PER_HP,
            PowerUnit::Kw => 100_000.0,
        }
}

/// What the G face shows: the larger of the two readings, without its direction.
#[must_use]
pub(super) fn g(lateral: f32, longitudinal: f32) -> f32 {
    finite_or(lateral, 0.0).abs().max(finite_or(longitudinal, 0.0).abs())
}

/// Whether one pod shows its doubled figures: when the car has gone past the end of the plain face.
/// The figures change only while the car stands or with the next car, never under way; until then
/// the needle rests on the last mark.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Range {
    car: Option<i32>,
    doubled: bool,
    /// The highest reading this car has held for [`HELD_S`], in the packet's unit.
    most: f32,
    /// The lowest of the readings above [`Range::most`] since they went over it.
    least: f32,
    /// How long they have been over it (s).
    over: f32,
}

impl Range {
    /// Advances by `dt` with this frame's `reading` of car `car`; `stored` is the most the app
    /// itself has seen of this car (0 when it keeps none), `end` the last mark of the plain face,
    /// all three in the packet's unit. Returns whether the figures are doubled.
    pub fn update(&mut self, reading: f32, stored: f32, end: f32, car: i32, stands: bool, dt: f32) -> bool {
        let next = self.car.replace(car) != Some(car);
        if next {
            (self.most, self.over) = (0.0, 0.0);
        }
        self.most = self.most.max(finite_or(stored, 0.0));
        let reading = finite_or(reading, 0.0);
        if reading > self.most {
            self.least = if self.over > 0.0 {
                self.least.min(reading)
            } else {
                reading
            };
            self.over += finite_or(dt, 0.0).max(0.0);
            if self.over >= HELD_S {
                (self.most, self.over) = (self.least, 0.0);
            }
        } else {
            self.over = 0.0;
        }
        if next || stands {
            self.doubled = self.most > end;
        }
        self.doubled
    }
}

/// The last mark of the plain boost face in psi, for [`Range::update`].
#[must_use]
pub(super) fn boost_end_psi(unit: SpeedUnit) -> f32 {
    match unit {
        SpeedUnit::Mph => BOOST_PSI.high,
        SpeedUnit::Kmh => BOOST_BAR.high / BAR_PER_PSI,
    }
}

/// The last mark of the plain power face in watts, for [`Range::update`].
#[must_use]
pub(super) fn power_end_w(unit: PowerUnit) -> f32 {
    match unit {
        PowerUnit::Hp => POWER_HP.high * 100.0 * W_PER_HP,
        PowerUnit::Kw => POWER_KW.high * 100_000.0,
    }
}

/// The last mark of the plain G face, for [`Range::update`].
pub(super) const G_END: f32 = G.high;

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    fn all() -> Vec<&'static Face> {
        let mut v = vec![Face::g(false), Face::g(true)];
        for doubled in [false, true] {
            v.extend([SpeedUnit::Mph, SpeedUnit::Kmh].map(|u| Face::boost(u, doubled)));
            v.extend([PowerUnit::Hp, PowerUnit::Kw].map(|u| Face::power(u, doubled)));
        }
        v
    }

    #[test]
    fn every_label_stands_where_its_reading_does() {
        for f in all() {
            let last = (f.labels.len() - 1) as f32;
            for (i, l) in f.labels.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                let v: f32 = l.parse().unwrap();
                let at = i as f32 / last;
                assert!(
                    (f.share(v) - at).abs() < 1e-6,
                    "{} {}: {l} at {}",
                    f.name,
                    f.unit,
                    f.share(v)
                );
            }
        }
    }

    #[test]
    fn a_doubled_face_keeps_its_zero_and_its_vacuum() {
        for (a, b) in [
            (Face::boost(SpeedUnit::Mph, false), Face::boost(SpeedUnit::Mph, true)),
            (Face::boost(SpeedUnit::Kmh, false), Face::boost(SpeedUnit::Kmh, true)),
            (Face::power(PowerUnit::Hp, false), Face::power(PowerUnit::Hp, true)),
            (Face::power(PowerUnit::Kw, false), Face::power(PowerUnit::Kw, true)),
            (Face::g(false), Face::g(true)),
        ] {
            assert_eq!(a.share(0.0), b.share(0.0), "{}: a needle at rest stays", a.name);
            assert_eq!(a.share(0.8 * a.low), b.share(0.8 * a.low), "{}", a.name);
            assert_eq!(b.high, 2.0 * a.high, "{}", a.name);
            assert!(a.marks().eq(b.marks()), "{}: the marks are the same", a.name);
        }
    }

    #[test]
    fn the_marks_are_those_of_the_board() {
        let n = |f: &Face| (f.marks().filter(|m| m.long).count(), f.marks().count());
        // One short mark less in BOOST psi, four less in BOOST x100 kPa: the bare first step.
        assert_eq!(n(Face::boost(SpeedUnit::Mph, false)), (8, 14));
        assert_eq!(n(Face::boost(SpeedUnit::Kmh, false)), (6, 22));
        assert_eq!(n(Face::power(PowerUnit::Hp, false)), (7, 25));
        assert_eq!(n(Face::power(PowerUnit::Kw, false)), (5, 17));
        assert_eq!(n(Face::g(false)), (4, 16));
        for f in all() {
            let m: Vec<Mark> = f.marks().collect();
            assert_eq!((m[0].share, m[m.len() - 1].share), (0.0, 1.0), "{}", f.name);
            assert!(m.windows(2).all(|w| w[1].share > w[0].share), "{}", f.name);
        }
    }

    #[test]
    fn readings_come_out_in_the_units_of_the_face() {
        // One atmosphere over ambient: 1.01 on the x100 kPa face.
        assert!((boost(14.7, SpeedUnit::Kmh) - 1.0135).abs() < 1e-3);
        assert_eq!(boost(14.7, SpeedUnit::Mph), 14.7);
        // The Z NISMO itself: 420 hp, 313 kW.
        assert!((power(313_194.0, PowerUnit::Hp) - 4.2).abs() < 1e-3);
        assert!((power(313_194.0, PowerUnit::Kw) - 3.132).abs() < 1e-3);
        assert_eq!(g(-1.2, 0.4), 1.2);
        assert_eq!(g(0.1, -0.9), 0.9);
        assert_eq!(g(f32::NAN, -0.9), 0.9);
        assert!((boost(boost_end_psi(SpeedUnit::Kmh), SpeedUnit::Kmh) - 1.5).abs() < 1e-5);
        for u in [PowerUnit::Hp, PowerUnit::Kw] {
            assert!((Face::power(u, false).share(power(power_end_w(u), u)) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_reading_past_an_end_rests_on_it() {
        for f in all() {
            assert_eq!(f.share(1.0e9), 1.0, "{}", f.name);
            assert_eq!(f.share(-1.0e9), 0.0, "{}", f.name);
            assert_eq!(f.share(f32::NAN), f.share(0.0), "{}", f.name);
            assert_eq!(f.share(f32::INFINITY), f.share(0.0), "{}", f.name);
        }
        // 7:30 on the clock face at the start, 3 o'clock at the end.
        assert!((angle(0.0).to_degrees() - 135.0).abs() < 1e-3);
        assert!((angle(1.0).to_degrees() - 360.0).abs() < 1e-3);
    }

    #[test]
    fn the_figures_double_only_at_a_standstill_or_with_the_next_car() {
        for hz in RATES {
            let (dt, end) = (1.0 / hz, power_end_w(PowerUnit::Hp));
            let mut r = Range::default();
            assert!(!r.update(300_000.0, 0.0, end, 1, false, dt));
            // A pull at 900 hp, under way: the needle rests on the stop, the figures stay.
            for _ in 0..(2.0 * hz) as usize {
                assert!(
                    !r.update(671_000.0, 0.0, end, 1, false, dt),
                    "{hz} Hz: changed under way"
                );
            }
            assert!(r.update(0.0, 0.0, end, 1, true, dt), "{hz} Hz: standing");
            // They stay doubled for this car, and the next one starts afresh.
            assert!(r.update(0.0, 0.0, end, 1, false, dt));
            assert!(!r.update(100_000.0, 0.0, end, 2, false, dt), "{hz} Hz: the next car");
            // What the app has stored of a car counts from its first frame, also under way.
            assert!(
                r.update(100_000.0, 700_000.0, end, 3, false, dt),
                "{hz} Hz: known as strong"
            );
        }
    }

    #[test]
    fn a_crash_doubles_nothing() {
        for hz in RATES {
            let (dt, mut r) = (1.0 / hz, Range::default());
            r.update(0.0, 0.0, G_END, 1, true, dt);
            for (force, s) in [(10.0, 0.2), (0.3, 0.1), (12.0, 0.2), (0.0, 0.5)] {
                for _ in 0..(s * hz) as usize {
                    assert!(!r.update(force, 0.0, G_END, 1, true, dt), "{hz} Hz: {force} g");
                }
            }
            // A race car's fast corner does, once it stands again.
            for _ in 0..hz as usize {
                assert!(!r.update(1.9, 0.0, G_END, 1, false, dt));
            }
            assert!(r.update(0.0, 0.0, G_END, 1, true, dt), "{hz} Hz");
        }
    }
}
