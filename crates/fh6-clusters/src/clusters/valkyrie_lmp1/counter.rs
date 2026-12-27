//! P1 / R2 counter study for board v4. Test-only until the board review selects a dial.
//! Angles increase clockwise in screen space. Keep them unwrapped past three o'clock.

use super::{g, scale_top, Signals, NUMERAL_PITCH};
use fh6_kit::{Spring, SpringSpec, MIN_LIMITER_RPM};

const START: f32 = 135.0;
const SWEEP: f32 = 270.0;

#[derive(Debug, Clone, Copy)]
struct Scale {
    top: u32,
    limiter: f32,
}

impl Scale {
    fn from_signals(s: &Signals) -> Option<Self> {
        let limiter = s.limiter_rpm;
        if !limiter.is_finite() || limiter < MIN_LIMITER_RPM {
            return None;
        }
        // The packet may overstate the learned limiter. Keep the printed scale stable.
        let packet = if s.max_rpm.is_finite() { s.max_rpm } else { limiter };
        let ceiling = packet.max(limiter);
        // The running dial caps its numeral table at 20. RL15 includes cars above it.
        let top = scale_top(ceiling).max((ceiling / 1000.0).ceil() as u32);
        Some(Self { top, limiter })
    }

    fn degrees(self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm } else { 0.0 };
        START + SWEEP * (rpm / (self.top as f32 * 1000.0)).clamp(0.0, 1.0)
    }

    fn numeral_step(self) -> Option<u32> {
        let pitch = |step: u32| {
            let angle = SWEEP.to_radians() * step as f32 / self.top as f32;
            2.0 * g::NUMERAL_R * (angle * 0.5).sin()
        };
        [1, 2, 5].into_iter().find(|&step| pitch(step) >= NUMERAL_PITCH)
    }

    // Keep a printed endpoint even for a scale like 15 with a two-unit pitch.
    // Drop the penultimate label if its ink would collide with that endpoint.
    fn labels(self) -> Option<impl Iterator<Item = u32>> {
        let step = self.numeral_step()?;
        let top = self.top;
        Some(
            (0..top)
                .step_by(step as usize)
                .take_while(move |k| top - k >= step)
                .chain([top]),
        )
    }

    fn first_light(self, idle_rpm: f32) -> f32 {
        let idle = if idle_rpm.is_finite() { idle_rpm } else { 0.0 };
        self.degrees(idle.clamp(0.0, self.limiter))
    }

    fn pointer(self, s: &Signals) -> f32 {
        let rpm = if s.limiter_held || s.on_limiter {
            self.limiter
        } else if s.rpm.is_finite() {
            s.rpm.clamp(0.0, self.limiter)
        } else {
            0.0
        };
        self.degrees(rpm)
    }
}

/// Follow the learned shift point only. A change of car must never sweep the previous
/// car's warning across the new scale. The bar at current rpm has no spring.
#[derive(Debug, Default)]
struct RedZone {
    follow: Option<(i32, Spring)>,
}

impl RedZone {
    fn update(&mut self, s: &Signals, dt: f32) -> Option<(f32, f32)> {
        let Some(scale) = Scale::from_signals(s)
            .filter(|scale| s.shift_rpm.is_finite() && s.shift_rpm > 0.0 && s.shift_rpm < scale.limiter)
        else {
            self.follow = None;
            return None;
        };
        let spec = SpringSpec { period: 0.9, zeta: 1.0 };
        let (car, spring) = self
            .follow
            .get_or_insert_with(|| (s.car_ordinal, Spring::new(spec, s.shift_rpm)));
        if *car != s.car_ordinal {
            *car = s.car_ordinal;
            spring.reset(s.shift_rpm);
        }
        // Learning the real cut can put the previous shift point *past* it.
        // The old value would otherwise hide the whole warning until the spring catches up.
        let mut from = spring.update(s.shift_rpm, dt);
        if from >= scale.limiter || from <= 0.0 {
            spring.reset(s.shift_rpm);
            from = s.shift_rpm;
        }
        Some((scale.degrees(from), scale.degrees(scale.limiter)))
    }
}

fn fixture(max: f32) -> Signals {
    Signals {
        car_ordinal: 2968,
        max_rpm: max,
        limiter_rpm: max,
        idle_rpm: 800.0,
        shift_rpm: max * 0.97,
        ..Signals::default()
    }
}

#[test]
fn the_numerals_keep_the_apex_and_their_clearance() {
    for (rpm, top, step, last) in [
        (4500.0, 5, 1, 378.0),
        (8700.0, 9, 1, 396.0),
        (11100.0, 12, 1, 384.75),
        (20000.0, 20, 2, 405.0),
    ] {
        let s = fixture(rpm);
        let scale = Scale::from_signals(&s).unwrap();
        assert_eq!((scale.top, scale.numeral_step()), (top, Some(step)));
        assert_eq!(scale.degrees(0.0), 135.0);
        assert_eq!(scale.degrees(top as f32 * 500.0), 270.0);
        assert_eq!(scale.degrees(top as f32 * 1000.0), 405.0);
        assert!((scale.degrees(rpm) - last).abs() < 0.001);
        assert!(scale.first_light(s.idle_rpm) > START);
        assert_eq!(scale.first_light(0.0), START);
    }
    for top in 4..=23 {
        let scale = Scale::from_signals(&fixture(top as f32 * 1000.0)).unwrap();
        let mut labels = scale.labels().unwrap();
        assert_eq!(labels.next(), Some(0));
        let mut previous = 0;
        for label in labels {
            assert!(label > previous);
            let pitch = (scale.degrees(1000.0 * (label - previous) as f32) - START).to_radians();
            assert!(2.0 * g::NUMERAL_R * (pitch * 0.5).sin() >= NUMERAL_PITCH, "scale {top}");
            previous = label;
        }
        assert_eq!(previous, top);
    }
}

#[test]
fn the_pointer_follows_raw_revs_then_holds_at_the_real_cut() {
    let mut s = fixture(12000.0);
    s.limiter_rpm = 11100.0;
    let scale = Scale::from_signals(&s).unwrap();
    for rpm in 0..=11 {
        s.rpm = rpm as f32 * 1000.0;
        assert!((scale.pointer(&s) - (135.0 + rpm as f32 * 22.5)).abs() < 0.001);
    }
    s.rpm = 10300.0;
    for (on, held) in [(true, false), (true, true), (false, true)] {
        s.on_limiter = on;
        s.limiter_held = held;
        assert!((scale.pointer(&s) - 384.75).abs() < 0.001);
    }
    s.limiter_held = false;
    assert_eq!(scale.pointer(&s), scale.degrees(s.rpm));
    for rpm in [f32::NAN, f32::INFINITY, -1.0] {
        s.rpm = rpm;
        assert_eq!(scale.pointer(&s), START);
    }
}

#[test]
fn the_zone_tracks_a_learned_shift_but_resets_on_a_car_change_or_missing_signal() {
    for fps in [30, 60, 120] {
        let dt = 1.0 / fps as f32;
        let mut s = fixture(11100.0);
        s.shift_rpm = 8000.0;
        let mut zone = RedZone::default();
        let (mut previous, end) = zone.update(&s, dt).unwrap();
        assert!((previous - 315.0).abs() < 0.001 && (end - 384.75).abs() < 0.001);
        s.shift_rpm = 10300.0;
        let goal = Scale::from_signals(&s).unwrap().degrees(s.shift_rpm);
        for frame in 0..fps * 2 {
            let (a, b) = zone.update(&s, dt).unwrap();
            assert!(a >= previous - 0.001 && a <= goal + 0.001 && b == end);
            if frame == 0 {
                assert!(a > previous && a < goal);
            }
            previous = a;
        }
        assert!((previous - goal).abs() < 0.01);
        s = fixture(4500.0);
        s.car_ordinal = 1;
        s.shift_rpm = 4000.0;
        assert_eq!(zone.update(&s, dt), Some((351.0, 378.0)));
        s.shift_rpm = 0.0;
        assert!(zone.update(&s, dt).is_none());
        s.shift_rpm = 3500.0;
        assert_eq!(zone.update(&s, dt), Some((324.0, 378.0)));
        for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            s.limiter_rpm = invalid;
            assert!(zone.update(&s, dt).is_none());
        }
    }
}

#[test]
fn rl15_does_not_round_the_warning_to_a_digit_even_above_twenty_thousand() {
    for rpm in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 21000.0] {
        for overstatement in [1.0, 1.08] {
            let mut s = fixture(rpm);
            s.max_rpm *= overstatement;
            let scale = Scale::from_signals(&s).unwrap();
            let (from, to) = RedZone::default().update(&s, 1.0 / 60.0).unwrap();
            let read_off = |deg: f32| (deg - 135.0) / 270.0 * scale.top as f32 * 1000.0;
            assert!(to > from && to <= 405.0);
            assert!((read_off(from) - s.shift_rpm).abs() < 0.01);
            assert!((read_off(to) - s.limiter_rpm).abs() < 0.01);
            if overstatement > 1.0 {
                assert!(to < 405.0);
            }
        }
    }
}

#[test]
fn a_lower_learned_limit_cannot_collapse_the_red_zone() {
    let mut zone = RedZone::default();
    let mut s = fixture(12000.0);
    let dt = 1.0 / 60.0;
    let (old, _) = zone.update(&s, dt).unwrap();
    s.limiter_rpm = 11100.0;
    s.shift_rpm = 10767.0;
    let (from, to) = zone.update(&s, dt).unwrap();
    assert!(old > to && from < to, "old {old} from {from} to {to}");
    assert_eq!(from, Scale::from_signals(&s).unwrap().degrees(s.shift_rpm));
    s.limiter_rpm = 900.0;
    s.shift_rpm = 873.0;
    assert!(zone.update(&s, dt).is_none());
}

#[test]
fn missing_instruments_do_not_pin_the_band_at_the_cut() {
    let mut s = fixture(MIN_LIMITER_RPM);
    let mut zone = RedZone::default();
    let dt = 1.0 / 60.0;
    assert!(zone.update(&s, dt).is_some());
    for missing in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        s.max_rpm = missing;
        let scale = Scale::from_signals(&s).unwrap();
        assert_eq!(scale.top, 4);
        assert_eq!(scale.first_light(missing), START);
        s.shift_rpm = missing;
        assert!(zone.update(&s, dt).is_none());
        assert!(zone.follow.is_none());
        s.limiter_rpm = missing;
        assert!(Scale::from_signals(&s).is_none());
        s = fixture(MIN_LIMITER_RPM);
    }
}
