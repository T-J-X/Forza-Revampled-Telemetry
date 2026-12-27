//! Car-aware shift inputs for board R1, kept out of the running dial until R0.
//! The Carrera manual describes colour order. The unlit GT3 fields in photo 07
//! do not establish how those steps should be distributed across the two banks.

use super::readout::LimiterHold;
use crate::common::shift::LimiterLamps;
use fh6_kit::{Gear, LimiterStyle, Signals, MIN_LIMITER_RPM};

const FRACTIONS: [f32; 6] = [0.75, 0.80, 0.85, 0.90, 0.95, 1.00];
const RED_STEP: usize = 5;
const SHIFT: usize = FRACTIONS.len();

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ink {
    Off,
    White,
    Yellow,
    Red,
}

#[derive(Clone, Copy, Debug)]
struct Cue {
    step: usize,
    plus: bool,
    held: bool,
    core: f32,
    needle: (f32, f32),
}

impl Cue {
    fn ink(self) -> Ink {
        match self.step {
            0 => Ink::Off,
            1 | 2 => Ink::White,
            3 | 4 => Ink::Yellow,
            _ => Ink::Red,
        }
    }
}

/// The warning covers only real, printed 100 rpm marks. The pointer at the exact
/// limiter and the mark itself are continuous, even between two printed ticks.
#[derive(Debug, Clone, Copy)]
struct Warning {
    shift: f32,
    limiter: f32,
}

impl Warning {
    fn new(s: &Signals) -> Option<Self> {
        let (shift, limiter) = (s.shift_rpm, s.limiter_rpm);
        (limiter.is_finite() && limiter >= MIN_LIMITER_RPM && shift > 0.0 && shift <= limiter)
            .then_some(Self { shift, limiter })
    }

    fn red(self, mark_rpm: u32) -> bool {
        (self.shift..=self.limiter).contains(&(mark_rpm as f32))
    }
}

#[derive(Debug, Default)]
struct Display {
    car: Option<i32>,
    gear: Gear,
    step: usize,
    after_upshift: bool,
    light: LimiterLamps,
    needle: LimiterHold,
}

impl Display {
    fn advance(&mut self, s: &Signals, release_rpm: f32, dt: f32, style: LimiterStyle) -> Cue {
        if self.car != Some(s.car_ordinal) {
            *self = Self {
                car: Some(s.car_ordinal),
                gear: s.gear,
                ..Self::default()
            };
        }
        let changed = self.gear != s.gear;
        let up = matches!((self.gear, s.gear), (Gear::Forward(a), Gear::Forward(b)) if b > a);
        if changed {
            self.needle.release();
            self.after_upshift = up;
            self.gear = s.gear;
        }
        if !s.rpm.is_finite() || !s.limiter_rpm.is_finite() || s.limiter_rpm < MIN_LIMITER_RPM {
            *self = Self::default();
            return Cue {
                step: 0,
                plus: false,
                held: false,
                core: 0.0,
                needle: (if s.rpm.is_finite() { s.rpm.max(0.0) } else { 0.0 }, 0.0),
            };
        }
        let needle = self.needle.feed(s.rpm, s.rpm_rate, s.limiter_rpm, dt);
        let warning = Warning::new(s).filter(|_| !s.no_shift_cue);
        if let Some(warn) = warning {
            let release = release_rpm.max(0.0);
            let threshold = |i: usize| FRACTIONS[i] * warn.shift;
            if s.rpm < threshold(RED_STEP - 1) - release {
                self.after_upshift = false;
            }
            // Apply hysteresis to raw rpm, never to the needle peak.
            while self.step < SHIFT && s.rpm >= threshold(self.step) {
                self.step += 1;
            }
            while self.step > 0 && s.rpm < threshold(self.step - 1) - release {
                self.step -= 1;
            }
        } else {
            // In top gear and on single-speed cars, keep the limiter alone (RL17).
            self.step = 0;
            self.after_upshift = false;
        }
        // For the study, limit the conflict with a live cut to the gear-change
        // packet itself. A new cut must still be visible on a close-ratio box.
        if !up && s.on_limiter {
            self.after_upshift = false;
        }
        // R1 study, F24. A packet can report the old cut on the first frame in a
        // higher gear. Keep the lower steps visible without flashing the new gear.
        if self.after_upshift {
            self.light = LimiterLamps::default();
            return Cue {
                step: self.step.min(RED_STEP - 1),
                plus: false,
                held: false,
                core: 0.0,
                needle,
            };
        }
        self.light.update(s, dt, style);
        let held = self.light.held();
        let step = if held && warning.is_some() { SHIFT } else { self.step };
        Cue {
            step,
            plus: step == SHIFT,
            held,
            core: self.light.light(),
            needle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{sequence_frame, SEQUENCE_DT};
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{SignalSmoother, Tokens};

    fn at(rpm: f32) -> Signals {
        Signals {
            rpm,
            max_rpm: 9396.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8439.0,
            gear: Gear::Forward(3),
            ..Signals::default()
        }
    }

    #[test]
    fn rl15_uses_the_real_limit_including_a_cut_between_marks() {
        for (cut, first, last) in [
            (4500, 4400, 4500),
            (7000, 6800, 7000),
            (7050, 6900, 7000),
            (8700, 8500, 8700),
            (9500, 9300, 9500),
            (12000, 11700, 12000),
            (18000, 17500, 18000),
            (21000, 20400, 21000),
        ] {
            let mut s = at(0.0);
            s.limiter_rpm = cut as f32;
            s.shift_rpm = s.limiter_rpm * 0.97;
            for excess in [1.0, 1.08] {
                s.max_rpm = s.limiter_rpm * excess;
                let mark = Warning::new(&s).unwrap();
                assert_eq!(mark.limiter, cut as f32);
                for tick in (0..=23000).step_by(100) {
                    assert_eq!(mark.red(tick), (first..=last).contains(&tick), "cut {cut}, tick {tick}");
                }
            }
        }
        let mut s = at(0.0);
        s.shift_rpm = 7010.0;
        s.limiter_rpm = 7050.0;
        let w = Warning::new(&s).unwrap();
        assert!(!w.red(7000) && !w.red(7100));
    }

    #[test]
    fn the_review_pull_has_a_steady_shift_then_a_limiter_and_no_crest_over_the_new_gear() {
        // The expected run is specified independently of the driver and step algorithm.
        let expected = [
            0, 1, 2, 3, 4, 4, 5, 6, 6, 6, // 20..29
            6, 6, 6, 6, 6, 6, 6, 6, 6, 6, // 30..39
            6, 6, 4, 4, 1, 1, 1, 1, 1, 1, // 40..49
            1, 2, 2, 2, 2, 2, 3, // 50..56
        ];
        let mut driver = SignalSmoother::new();
        let mut display = Display::default();
        let t = Tokens::default();
        let cfg = AppConfig::default();
        for i in 0..=56 {
            let s = driver.update(&sequence_frame(i), &cfg, &t, SEQUENCE_DT);
            let out = display.advance(&s, t.rev_stages.hysteresis_rpm, SEQUENCE_DT, LimiterStyle::Strobe);
            if i < 20 {
                continue;
            }
            let step = expected[(i - 20) as usize];
            assert_eq!(out.step, step, "frame {i}, {} rpm", s.rpm);
            assert_eq!(out.plus, (27..=41).contains(&i), "frame {i}");
            assert_eq!(out.held, (28..=41).contains(&i), "frame {i}");
            let lit = (28..=41).contains(&i) && (i - 28) % 6 < 3;
            assert_eq!(out.core > 0.0, lit, "frame {i}");
            if i == 42 {
                assert_eq!(s.gear, Gear::Forward(4));
                assert!(s.on_limiter);
                assert_eq!(out.ink(), Ink::Yellow);
            }
        }
    }

    #[test]
    fn each_stage_has_an_immediate_attack_and_a_120_rpm_release() {
        for (i, fraction) in FRACTIONS.into_iter().enumerate() {
            let mut display = Display::default();
            let mut frame = |rpm| display.advance(&at(rpm), 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
            let rpm = fraction * 8439.0;
            assert_eq!(frame(rpm - 1.0).step, i);
            let edge = frame(rpm);
            assert_eq!(edge.step, i + 1);
            assert_eq!(edge.ink(), [Ink::White, Ink::Yellow, Ink::Red][i / 2]);
            assert_eq!(edge.core, 0.0);
            assert_eq!(frame(rpm - 120.0).step, i + 1);
            assert_eq!(frame(rpm - 121.0).step, i);
        }
    }

    #[test]
    fn the_needle_bounces_against_the_learned_cut_without_starting_a_strobe() {
        let mut display = Display::default();
        for rpm in [8690.0, 8630.0] {
            let out = display.advance(&at(rpm), 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
            assert_eq!(out.needle, (8690.0, 0.0));
            assert_eq!(out.core, 0.0);
        }
        let mut low = at(4250.0);
        low.limiter_rpm = 4500.0;
        low.shift_rpm = 4365.0;
        low.max_rpm = 4860.0;
        low.car_ordinal = 8;
        for rpm in [4340.0, 4310.0] {
            low.rpm = rpm;
            let out = display.advance(&low, 120.0, SEQUENCE_DT, LimiterStyle::Steady);
            assert_eq!(out.needle.0, 4340.0);
            assert!(!out.plus && out.core == 0.0);
        }
    }

    #[test]
    fn top_gear_silences_the_shift_but_keeps_every_limiter_style() {
        for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
            let mut display = Display::default();
            let mut s = at(8500.0);
            s.gear = Gear::Forward(10);
            s.no_shift_cue = true;
            let before = display.advance(&s, 120.0, SEQUENCE_DT, style);
            assert_eq!(before.ink(), Ink::Off);
            s.rpm = 8690.0;
            s.on_limiter = true;
            s.limiter_held = true;
            for i in 0..120 {
                let out = display.advance(&s, 120.0, SEQUENCE_DT, style);
                assert!(out.held && !out.plus && out.ink() == Ink::Off);
                match style {
                    LimiterStyle::Strobe => assert_eq!(out.core > 0.0, i % 6 < 3, "frame {i}"),
                    LimiterStyle::Steady => assert_eq!(out.core, 1.0),
                    LimiterStyle::Breath => {
                        assert!((0.59..=1.0).contains(&out.core));
                        match i % 30 {
                            0 => assert!(out.core > 0.99),
                            15 => assert!(out.core < 0.61),
                            _ => {}
                        }
                    }
                }
            }
            s.on_limiter = false;
            let held = display.advance(&s, 120.0, SEQUENCE_DT, style);
            assert_eq!(held.core == 0.0, style == LimiterStyle::Strobe);
            assert!(held.held && held.ink() == Ink::Off);
        }
    }

    #[test]
    fn a_car_change_clears_the_pinned_needle_and_the_old_step() {
        for (from, to, step) in [(8690.0, 8630.0, SHIFT), (8439.0, 8400.0, RED_STEP)] {
            let mut display = Display::default();
            display.advance(&at(from), 120.0, SEQUENCE_DT, LimiterStyle::Steady);
            let mut next = at(to);
            next.car_ordinal += 1;
            let out = display.advance(&next, 120.0, SEQUENCE_DT, LimiterStyle::Steady);
            assert_eq!((out.needle.0, out.step), (to, step));
            assert!(!out.held);
        }
    }

    #[test]
    fn a_tall_next_gear_does_not_mask_a_real_new_cut() {
        for top in [false, true] {
            let mut display = Display::default();
            let mut s = at(8510.0);
            display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
            s.gear = Gear::Forward(4);
            s.no_shift_cue = top;
            if top {
                s.shift_rpm = 0.0;
            }
            let next = display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
            assert!(!next.held && !next.plus && next.core == 0.0);
            s.rpm = 8690.0;
            s.on_limiter = true;
            let cut = display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
            assert!(cut.held && cut.core > 0.0);
            assert_eq!(cut.plus, !top);
            assert_eq!(cut.step, if top { 0 } else { SHIFT });
        }
    }

    #[test]
    fn a_held_dark_core_is_distinct_from_an_ordinary_shift() {
        let mut display = Display::default();
        let mut s = at(8500.0);
        let shift = display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
        assert!(shift.plus && !shift.held && shift.core == 0.0);
        s.rpm = 8690.0;
        s.on_limiter = true;
        for _ in 0..3 {
            display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
        }
        for active in [true, false] {
            s.on_limiter = active;
            s.limiter_held = true;
            let dark = display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
            assert!(dark.plus && dark.held && dark.core == 0.0);
        }
        s.rpm = f32::INFINITY;
        let missing = display.advance(&s, 120.0, SEQUENCE_DT, LimiterStyle::Strobe);
        assert_eq!(missing.needle, (0.0, 0.0));
        assert!(!missing.held && !missing.plus && missing.core == 0.0);
    }

    #[test]
    fn the_limiter_never_precedes_the_shift_at_any_of_the_three_user_settings() {
        let t = Tokens::default();
        for pct in [0.80, 0.97, 1.00] {
            let cfg = AppConfig {
                shift_point_pct: Some(pct),
                ..AppConfig::default()
            };
            for cut in [4500, 7000, 7050, 8700, 9500, 12000, 18000, 21000] {
                let mut driver = SignalSmoother::new();
                let mut display = Display::default();
                let mut shift = None;
                let mut limit = None;
                for rpm in (cut * 7 / 10..=cut).step_by(10) {
                    let mut packet = sequence_frame(22);
                    packet.engine_max_rpm = cut as f32;
                    packet.current_engine_rpm = rpm as f32;
                    let s = driver.update(&packet, &cfg, &t, SEQUENCE_DT);
                    let out = display.advance(&s, t.rev_stages.hysteresis_rpm, SEQUENCE_DT, LimiterStyle::Steady);
                    if out.plus {
                        assert!(s.rpm >= s.shift_rpm);
                        shift.get_or_insert(rpm);
                    }
                    if out.held {
                        assert!(s.on_limiter && out.plus && out.core == 1.0);
                        limit.get_or_insert(rpm);
                    }
                }
                assert!(shift.is_some() && limit.is_some() && shift <= limit, "{pct} at {cut}");
            }
        }
    }

    #[test]
    fn two_seconds_between_shift_and_cut_never_start_a_flash() {
        let packet = FH6TelemetryData {
            current_engine_rpm: 8500.0,
            ..sequence_frame(22)
        };
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let mut driver = SignalSmoother::new();
        let mut display = Display::default();
        for _ in 0..120 {
            let s = driver.update(&packet, &cfg, &t, SEQUENCE_DT);
            let out = display.advance(&s, t.rev_stages.hysteresis_rpm, SEQUENCE_DT, LimiterStyle::Strobe);
            assert!(out.plus && out.step == SHIFT && !out.held && out.core == 0.0);
        }
    }
}
