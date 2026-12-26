//! The screen's figures and the four readings of its twin gauges, held so that no digit flickers.
//!
//! The hands show the game's values as they come: a screen has no inertia. Only the figures are
//! held. One that followed a pedal frame by frame could not be read, so it changes at most four
//! times a second, and shows 0 and 100 at once (`instrument-motion`, section 1).
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, Signals, SpeedUnit};

/// The least time between two changes of a figure that follows a fast input (s).
const FIGURE_S: f32 = 0.25;
/// The figures of speed and temperature change from this difference on (tokens `speedDisplay`).
const FIGURE_STEP: f32 = 0.6;
/// The most a speed or a temperature shows: three digits.
const MOST: f32 = 999.0;

/// True while the tyre temperatures are taken to arrive in °F: Forza titles have sent °F, and the
/// FH6 Data Out page states no unit (check C in the game).
const TYRE_TEMP_IN_F: bool = true;
/// The ends of the tyre scale (°C).
const TYRE_FROM_C: f32 = 20.0;
const TYRE_TO_C: f32 = 130.0;

/// Where the red end of a twin gauge starts, as a share of its sweep: 102 °C on the tyre scale, and
/// the grip limit on the slip scale.
pub(super) const RED_FROM: f32 = 88.0 / 118.0;

/// One reading of a twin gauge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Reading {
    /// Its name, over or under the gauge.
    pub name: &'static str,
    /// The unit behind its figure.
    pub unit: &'static str,
    /// Where its hand stands: 0 to 1 of the sweep.
    pub share: f32,
    /// Its figure.
    pub figure: i64,
}

/// A percentage that follows a fast input.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct HeldPercent {
    shown: i64,
    /// Time since it last changed (s), counted up to [`FIGURE_S`].
    since: f32,
    /// The input has moved on, and the figure waits for its time to follow.
    waits: bool,
}

impl HeldPercent {
    fn update(&mut self, share: f32, jump: bool, dt: f32) {
        self.since = (self.since + dt).min(FIGURE_S);
        let now = (100.0 * share).round() as i64;
        let end = now == 0 || (now >= 100 && self.shown < 100);
        if now != self.shown && (jump || end || self.since >= FIGURE_S) {
            (self.shown, self.since) = (now, 0.0);
        }
        self.waits = now != self.shown;
    }
}

/// Every figure of the screen but the gear, which is the game's own on its own frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Readouts {
    speed: Hysteresis,
    speed_shown: i64,
    unit: SpeedUnit,
    /// Accelerator and brake, 0 to 1.
    pedals: [f32; 2],
    pedal_figures: [HeldPercent; 2],
    /// The hotter tyre of the front and of the rear axle (°C); `None` while the game sends none.
    temps: Option<[f32; 2]>,
    temp_held: [Hysteresis; 2],
    temp_figures: [i64; 2],
    /// The larger combined slip of each axle, 1 at the grip limit.
    slip: [f32; 2],
    slip_figures: [HeldPercent; 2],
}

impl Default for Readouts {
    fn default() -> Self {
        Self {
            speed: Hysteresis::new(0.0, FIGURE_STEP),
            speed_shown: 0,
            unit: SpeedUnit::default(),
            pedals: [0.0; 2],
            pedal_figures: [HeldPercent::default(); 2],
            temps: None,
            temp_held: [Hysteresis::new(0.0, FIGURE_STEP); 2],
            temp_figures: [0; 2],
            slip: [0.0; 2],
            slip_figures: [HeldPercent::default(); 2],
        }
    }
}

impl Readouts {
    /// Advances by `dt` with this frame's signals and packet; `jump` puts every figure on the live
    /// value.
    pub fn update(&mut self, sig: &Signals, packet: &FH6TelemetryData, jump: bool, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        let speed = finite_or(sig.speed, 0.0).clamp(0.0, MOST);
        if jump || self.unit != sig.unit {
            self.speed = Hysteresis::new(speed, FIGURE_STEP);
            self.unit = sig.unit;
        }
        self.speed_shown = self.speed.update(speed);

        self.pedals = [sig.throttle, sig.brake].map(|v| finite_or(v, 0.0).clamp(0.0, 1.0));
        for (figure, share) in self.pedal_figures.iter_mut().zip(self.pedals) {
            figure.update(share, jump, dt);
        }

        let was_sent = self.temps.is_some();
        self.temps = hotter([
            [packet.tire_temp_fl, packet.tire_temp_fr],
            [packet.tire_temp_rl, packet.tire_temp_rr],
        ]);
        if let Some(temps) = self.temps {
            for ((held, figure), c) in self.temp_held.iter_mut().zip(&mut self.temp_figures).zip(temps) {
                if jump || !was_sent {
                    *held = Hysteresis::new(c, FIGURE_STEP);
                }
                *figure = held.update(c);
            }
        }

        let larger = |a: f32, b: f32| finite_or(a, 0.0).abs().max(finite_or(b, 0.0).abs()).min(MOST / 100.0);
        self.slip = [
            larger(packet.tire_combined_slip_fl, packet.tire_combined_slip_fr),
            larger(packet.tire_combined_slip_rl, packet.tire_combined_slip_rr),
        ];
        for (figure, share) in self.slip_figures.iter_mut().zip(self.slip) {
            figure.update(share, jump, dt);
        }
    }

    /// True while a figure waits to follow its input.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.pedal_figures.iter().chain(&self.slip_figures).any(|f| f.waits)
    }

    /// The speed in the driver's unit.
    #[must_use]
    pub fn speed(&self) -> i64 {
        self.speed_shown
    }

    /// The unit behind the speed.
    #[must_use]
    pub fn speed_unit(&self) -> &'static str {
        match self.unit {
            SpeedUnit::Mph => "MPH",
            SpeedUnit::Kmh => "km/h",
        }
    }

    /// The left gauge: accelerator over brake.
    #[must_use]
    pub fn pedals(&self) -> [Reading; 2] {
        let reading = |i: usize, name| Reading {
            name,
            unit: "%",
            share: self.pedals[i],
            figure: self.pedal_figures[i].shown,
        };
        [reading(0, "ACCEL"), reading(1, "BRAKE")]
    }

    /// The right gauge, front over rear: the tyres' temperature, or their slip while the game sends
    /// no temperature.
    #[must_use]
    pub fn tyres(&self) -> [Reading; 2] {
        if let Some(temps) = self.temps {
            let reading = |i: usize, name| Reading {
                name,
                unit: "\u{b0}C",
                share: ((temps[i] - TYRE_FROM_C) / (TYRE_TO_C - TYRE_FROM_C)).clamp(0.0, 1.0),
                figure: self.temp_figures[i],
            };
            [reading(0, "TYRE F"), reading(1, "TYRE R")]
        } else {
            let reading = |i: usize, name| Reading {
                name,
                unit: "%",
                share: (self.slip[i] * RED_FROM).clamp(0.0, 1.0),
                figure: self.slip_figures[i].shown,
            };
            [reading(0, "SLIP F"), reading(1, "SLIP R")]
        }
    }
}

/// The hotter tyre of each axle in °C, or `None` when no tyre has a temperature.
fn hotter(axles: [[f32; 2]; 2]) -> Option<[f32; 2]> {
    let raw = axles.map(|[l, r]| finite_or(l, 0.0).max(finite_or(r, 0.0)));
    raw.iter().any(|t| *t > 0.0).then(|| {
        raw.map(|t| {
            let c = if TYRE_TEMP_IN_F { (t - 32.0) * (5.0 / 9.0) } else { t };
            c.clamp(-99.0, MOST)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    fn pedal(v: f32) -> Signals {
        Signals {
            race_on: true,
            throttle: v,
            brake: 1.0 - v,
            ..Signals::default()
        }
    }

    #[test]
    fn a_hand_is_live_and_its_figure_changes_four_times_a_second() {
        for hz in RATES {
            let (mut r, packet) = (Readouts::default(), FH6TelemetryData::default());
            r.update(&pedal(0.5), &packet, true, 1.0 / hz);
            assert_eq!(r.pedals()[0].figure, 50);
            let (mut changes, mut last) = (0, 50);
            for i in 0..(2.0 * hz) as u32 {
                // A foot that never holds still: a new value on every frame.
                let v = 0.5 + 0.2 * (i as f32 * 0.7).sin();
                r.update(&pedal(v), &packet, false, 1.0 / hz);
                assert_eq!((r.pedals()[0].share, r.pedals()[1].share), (v, 1.0 - v));
                changes += u32::from(r.pedals()[0].figure != last);
                last = r.pedals()[0].figure;
            }
            assert!((6..=8).contains(&changes), "{hz} Hz: {changes} in 2 s");
        }
    }

    #[test]
    fn the_ends_of_a_pedal_show_on_their_frame() {
        let (mut r, packet) = (Readouts::default(), FH6TelemetryData::default());
        for (v, accel, brake) in [(0.4, 40, 60), (1.0, 100, 0), (0.0, 0, 100), (1.0, 100, 0)] {
            r.update(&pedal(v), &packet, v == 0.4, 1.0 / 60.0);
            assert_eq!([r.pedals()[0].figure, r.pedals()[1].figure], [accel, brake]);
        }
        // Off the end it waits like any other change.
        r.update(&pedal(0.93), &packet, false, 1.0 / 60.0);
        assert_eq!(r.pedals()[0].figure, 100);
    }

    #[test]
    fn the_speeds_last_digit_holds_still() {
        let (mut r, packet) = (Readouts::default(), FH6TelemetryData::default());
        let at = |speed: f32, unit| Signals {
            speed,
            unit,
            ..Signals::default()
        };
        r.update(&at(118.0, SpeedUnit::Kmh), &packet, true, 0.016);
        for v in [118.55, 117.5, 118.4, 117.45] {
            r.update(&at(v, SpeedUnit::Kmh), &packet, false, 0.016);
            assert_eq!((r.speed(), r.speed_unit()), (118, "km/h"), "{v}");
        }
        r.update(&at(118.7, SpeedUnit::Kmh), &packet, false, 0.016);
        assert_eq!(r.speed(), 119);
        r.update(&at(118.7, SpeedUnit::Mph), &packet, false, 0.016);
        assert_eq!((r.speed(), r.speed_unit()), (119, "MPH"));
    }

    #[test]
    fn the_tyres_show_the_hotter_one_of_an_axle_in_celsius() {
        let packet = FH6TelemetryData {
            tire_temp_fl: 150.0,
            tire_temp_fr: 165.2,
            tire_temp_rl: 215.7,
            tire_temp_rr: 0.0,
            ..FH6TelemetryData::default()
        };
        let mut r = Readouts::default();
        r.update(&Signals::default(), &packet, true, 0.016);
        let [front, rear] = r.tyres();
        assert_eq!((front.name, front.unit, front.figure), ("TYRE F", "\u{b0}C", 74));
        assert!((front.share - 54.0 / 110.0).abs() < 1e-4);
        assert_eq!((rear.name, rear.figure), ("TYRE R", 102));
        assert!(
            (rear.share - RED_FROM).abs() < 0.002,
            "the red end starts at 102 degrees"
        );
    }

    #[test]
    fn without_temperatures_the_gauge_shows_the_slip() {
        let slip = |fl: f32, rr: f32| FH6TelemetryData {
            tire_combined_slip_fl: fl,
            tire_combined_slip_rr: rr,
            ..FH6TelemetryData::default()
        };
        let mut r = Readouts::default();
        r.update(&Signals::default(), &slip(-0.5, 1.0), true, 0.016);
        let [front, rear] = r.tyres();
        assert_eq!((front.name, front.unit, front.figure), ("SLIP F", "%", 50));
        assert_eq!((rear.name, rear.figure), ("SLIP R", 100));
        assert!(
            (rear.share - RED_FROM).abs() < 1e-6,
            "the red end starts at the grip limit"
        );
        // Past the limit the figure still changes at most four times a second.
        for i in 0..14 {
            r.update(&Signals::default(), &slip(0.0, 1.2 + 0.1 * i as f32), false, 1.0 / 60.0);
            assert_eq!(r.tyres()[1].figure, 100, "frame {i}");
        }
        assert_eq!(r.tyres()[0].figure, 0);
    }

    #[test]
    fn broken_packets_keep_every_hand_on_its_scale() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0e30, 1.0e30] {
            let packet = FH6TelemetryData {
                tire_temp_fl: bad,
                tire_combined_slip_fl: bad,
                ..FH6TelemetryData::default()
            };
            let sig = Signals {
                speed: bad,
                throttle: bad,
                brake: bad,
                ..Signals::default()
            };
            let mut r = Readouts::default();
            for jump in [true, false] {
                r.update(&sig, &packet, jump, bad);
                for v in r.pedals().iter().chain(&r.tyres()) {
                    assert!((0.0..=1.0).contains(&v.share), "{bad}: {v:?}");
                    assert!((-99..=999).contains(&v.figure), "{bad}: {v:?}");
                }
                assert!((0..=999).contains(&r.speed()), "{bad}");
            }
        }
    }
}
