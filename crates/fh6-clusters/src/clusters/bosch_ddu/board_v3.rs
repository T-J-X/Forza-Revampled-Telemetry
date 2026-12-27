//! #101, board v3. Only the test harness reads these signals and angles.
//! Keep the signed brow colours and core clock. The outline and ink need R0.

use super::{TopLeds, GEOM, RELEASE_S, RESUME_DT, SHIFT_HYSTERESIS_RPM, TOP_LEDS};
use fh6_core::shift_learn::PROFILE_LIMITER_MAX;
use fh6_kit::{Gear, LimiterStyle, Palette, Signals, MIN_LIMITER_RPM};

/// The dial still has room for the packet maximum. Only its extent is rounded.
/// A learned cut can be below the last printed number or above the packet maximum.
#[derive(Clone, Copy, Debug)]
struct Scale {
    end: f32,
    cut: f32,
    shift: Option<f32>,
}

impl Scale {
    fn new(s: &Signals) -> Option<Self> {
        let cut = s.limiter_rpm;
        let range = MIN_LIMITER_RPM..=PROFILE_LIMITER_MAX;
        if !range.contains(&cut) {
            return None;
        }
        let maximum = if range.contains(&s.max_rpm) {
            cut.max(s.max_rpm)
        } else {
            cut
        };
        let shift = (s.shift_rpm > 0.0 && s.shift_rpm <= cut).then_some(s.shift_rpm);
        Some(Self {
            end: (maximum / 1000.0).ceil() * 1000.0,
            cut,
            shift,
        })
    }

    fn angle(self, rpm: f32) -> f32 {
        GEOM.rev_start + GEOM.rev_sweep * (rpm / self.end).clamp(0.0, 1.0)
    }

    /// The single limiter tick and the optional start of its red band.
    fn marks(self) -> (f32, Option<f32>) {
        (self.angle(self.cut), self.shift.map(|rpm| self.angle(rpm)))
    }
}

/// Each slot has its own release threshold. Count the steps in raw rpm before
/// the visible 50 ms release, so a fading lamp cannot latch itself back on.
fn steps(rpm: f32, shift: f32, first: f32, previous: usize) -> usize {
    (0..TOP_LEDS)
        .take_while(|&i| {
            let fraction = first + (1.0 - first) * i as f32 / (TOP_LEDS - 1) as f32;
            let threshold = fraction * shift;
            rpm >= threshold || (i < previous && rpm > 0.0 && rpm >= threshold - SHIFT_HYSTERESIS_RPM)
        })
        .count()
}

struct Study {
    previous: Option<Signals>,
    step: usize,
    drop_left: f32,
    stale_hold: bool,
    leds: TopLeds,
}

impl Study {
    fn new() -> Self {
        Self {
            previous: None,
            step: 0,
            drop_left: 0.0,
            stale_hold: false,
            leds: TopLeds::new(),
        }
    }

    /// White on the same frame as the shift or limiter, primary on release.
    /// No independent band timer or fade.
    fn white_band(&self) -> bool {
        self.leds.over
    }

    fn update(&mut self, s: &Signals, pal: &Palette, dt: f32, style: LimiterStyle) {
        let Some(scale) = Scale::new(s).filter(|_| s.rpm.is_finite() && s.rpm >= 0.0) else {
            *self = Self::new();
            return;
        };
        let last = self.previous.replace(*s);
        let snap = !dt.is_finite()
            || dt >= RESUME_DT
            || last.is_none_or(|p| s.car_ordinal != p.car_ordinal || s.race_on != p.race_on);
        let changed = last.is_some_and(|p| p.gear != s.gear);
        let up = !snap
            && matches!(
                (last.map(|p| p.gear), s.gear),
                (Some(Gear::Forward(a)), Gear::Forward(b)) if b > a
            );
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        // Revs fall on f43 and f44, after the gear changes on f42. Suppress
        // the ordinary 50 ms fade over that drop. Repeated packets on faster
        // displays do not end the drop. A new pull ends it at once.
        self.drop_left = if up {
            RELEASE_S
        } else if snap || changed || last.is_some_and(|p| s.rpm > p.rpm) {
            0.0
        } else {
            (self.drop_left - dt).max(0.0)
        };
        let new_cut = last.is_some_and(|p| s.limiter_rpm != p.limiter_rpm);
        if snap || new_cut {
            self.leds = TopLeds::new();
        }
        // The kit still reports a live cut on f42, even with the new gear.
        // Discard only a carried tail. A gear or prompt change does not restart
        // the core clock while the engine is still on the limiter.
        let other = changed || new_cut || last.is_some_and(|p| s.car_ordinal != p.car_ordinal);
        self.stale_hold = s.limiter_held && !s.on_limiter && (other || self.stale_hold);
        let input = Signals {
            limiter_held: s.limiter_held && !self.stale_hold,
            ..*s
        };
        self.leds.limiter.update(&input, dt, style);

        let new_prompt = last.is_some_and(|p| s.shift_rpm != p.shift_rpm || s.no_shift_cue != p.no_shift_cue);
        let direct = snap || new_cut || changed || new_prompt || self.drop_left > 0.0;
        let previous = if direct { 0 } else { self.step };
        let cue = scale.shift.filter(|_| !s.no_shift_cue);
        self.step = cue.map_or(0, |shift| steps(s.rpm, shift, pal.stages[0], previous));
        self.leds.over = self.leds.limiter.held() || self.step == TOP_LEDS;
        let target = if self.leds.over {
            1.0
        } else {
            self.step as f32 / TOP_LEDS as f32
        };
        self.leds.level = if direct || cue.is_none() || self.leds.over {
            target
        } else {
            (self.leds.level - dt / RELEASE_S)
                .max(target)
                .min((TOP_LEDS - 1) as f32 / TOP_LEDS as f32)
        };
        if self.leds.level - target < 1e-4 {
            self.leds.level = target;
        }
        self.leds.releasing = self.leds.level > target;
    }
}

#[cfg(test)]
mod tests {
    use super::super::CORE_LEDS;
    use super::*;
    use crate::review::{sequence_frame, SEQUENCE_DT};
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{SignalSmoother, Tokens};

    fn at(rpm: f32) -> Signals {
        Signals {
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8439.0,
            gear: Gear::Forward(3),
            ..Signals::default()
        }
    }

    fn lit(study: &Study, pal: &Palette) -> usize {
        (0..TOP_LEDS).filter(|&i| study.leds.color_of(i, pal).is_some()).count()
    }

    #[test]
    fn steps_follow_the_first_stage_and_hold_only_the_slots_already_crossed() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        assert_eq!(pal.stages[0], 0.75);
        assert_eq!(SHIFT_HYSTERESIS_RPM, t.rev_stages.hysteresis_rpm);
        // 8439 * (0.75 + i / 36), rounded upward to the first whole rpm.
        let on = [6330, 6564, 6799, 7033, 7267, 7502, 7736, 7971, 8205, 8439];
        for (i, first) in on.into_iter().enumerate() {
            let mut d = Study::new();
            for (rpm, count) in [(first - 1, i), (first, i + 1)] {
                d.update(&at(rpm as f32), &pal, SEQUENCE_DT, LimiterStyle::Strobe);
                assert_eq!(lit(&d, &pal), count, "at {rpm}");
                assert_eq!(d.white_band(), count == TOP_LEDS);
                assert!(!d.leds.limiter.held());
            }
            let threshold = at(0.0).shift_rpm * (pal.stages[0] + 0.25 * i as f32 / 9.0);
            d.update(&at(threshold - 120.0), &pal, SEQUENCE_DT, LimiterStyle::Strobe);
            assert_eq!(d.step, i + 1);
            d.update(&at(threshold - 120.5), &pal, SEQUENCE_DT, LimiterStyle::Strobe);
            assert_eq!(d.step, i);
            assert!(!d.white_band());
            assert_eq!(lit(&d, &pal), i);
        }
    }

    #[test]
    fn the_real_upshift_keeps_the_live_cut_on_frame_42_and_follows_both_drops() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let mut driver = SignalSmoother::new();
        let mut d = Study::new();
        let cfg = AppConfig::default();
        for i in 0..=45 {
            let s = driver.update(&sequence_frame(i), &cfg, &t, SEQUENCE_DT);
            d.update(&s, &pal, SEQUENCE_DT, LimiterStyle::Strobe);
            match i {
                27 => assert!(d.white_band() && !d.leds.limiter.held()),
                41 => assert!(d.white_band() && d.leds.limiter.held()),
                42 => {
                    assert_eq!(s.gear, Gear::Forward(4));
                    assert_eq!(s.rpm, 8600.0);
                    assert!(s.on_limiter && s.limiter_held);
                    assert!(d.white_band() && d.leds.limiter.held());
                    assert_eq!(lit(&d, &pal), TOP_LEDS - CORE_LEDS.len());
                }
                43..=45 => {
                    assert_eq!(s.gear, Gear::Forward(4));
                    assert!(!s.on_limiter && !s.limiter_held);
                    assert!(!d.white_band() && !d.leds.limiter.held());
                    assert_eq!(lit(&d, &pal), [6, 1, 1][(i - 43) as usize], "f{i}");
                    assert_eq!(d.leds.limiter.light(), 0.0);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn repeated_packets_keep_both_drops_in_sync_with_the_review_pull() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let cfg = AppConfig::default();
        for hz in [60, 120, 144] {
            let dt = 1.0 / hz as f32;
            let mut driver = SignalSmoother::new();
            let mut d = Study::new();
            let mut seen = [false; 3];
            for frame in 0..hz {
                let i = frame * 60 / hz;
                let s = driver.update(&sequence_frame(i), &cfg, &t, dt);
                d.update(&s, &pal, dt, LimiterStyle::Strobe);
                if (42..=44).contains(&i) {
                    let slot = (i - 42) as usize;
                    seen[slot] = true;
                    assert_eq!(d.white_band(), i == 42);
                    assert_eq!(lit(&d, &pal), [8, 6, 1][slot], "{hz} Hz, frame {frame}");
                }
            }
            assert!(seen.into_iter().all(|found| found));
        }
    }

    #[test]
    fn an_ordinary_fall_keeps_the_linear_release_but_a_new_gear_or_car_does_not() {
        let pal = Palette::family(&Tokens::default(), "raceDash");
        for hz in [60, 120, 144] {
            let dt = 1.0 / hz as f32;
            let mut d = Study::new();
            d.update(&at(8500.0), &pal, dt, LimiterStyle::Steady);
            for frame in 1..=(hz as f32 * RELEASE_S).ceil() as usize {
                d.update(&at(0.0), &pal, dt, LimiterStyle::Steady);
                assert!(!d.white_band());
                let expected = (1.0 - frame as f32 * dt / RELEASE_S).max(0.0);
                assert!((d.leds.level - expected).abs() < 1e-5);
            }
            assert_eq!(lit(&d, &pal), 0);
            for next in [
                Signals {
                    gear: Gear::Forward(4),
                    ..at(6420.0)
                },
                Signals {
                    gear: Gear::Forward(2),
                    ..at(6420.0)
                },
                Signals {
                    car_ordinal: 7,
                    ..at(6420.0)
                },
                Signals {
                    race_on: true,
                    ..at(6420.0)
                },
            ] {
                let mut fresh = Study::new();
                fresh.update(&at(8500.0), &pal, dt, LimiterStyle::Steady);
                fresh.update(&next, &pal, dt, LimiterStyle::Steady);
                assert_eq!(lit(&fresh, &pal), 1);
                assert!(!fresh.white_band() && !fresh.leds.releasing);
            }
        }
    }

    #[test]
    fn the_cut_ends_the_red_and_gets_one_tick_on_the_real_sweep() {
        // Signed gauge R115 at 270 degrees. Board v3 also needs a visual check at R135.
        assert_eq!(GEOM.ring_r(), 115.0);
        for (cut, top) in [
            (4500, 5000),
            (7000, 7000),
            (7050, 8000),
            (8700, 9000),
            (9500, 10000),
            (12000, 12000),
            (18000, 18000),
            (20000, 20000),
            (21000, 21000),
            (24400, 25000),
            (30000, 30000),
        ] {
            let rpm = cut as f32;
            let s = Signals {
                limiter_rpm: rpm,
                max_rpm: rpm,
                shift_rpm: 0.97 * rpm,
                ..at(0.0)
            };
            let Some(scale) = Scale::new(&s) else { unreachable!() };
            assert_eq!(scale.end, top as f32);
            let (tick, Some(start)) = scale.marks() else {
                unreachable!()
            };
            let arc = |v: f32| 135.0 + 270.0 * v / top as f32;
            assert!((tick.to_degrees() - arc(rpm)).abs() < 0.0001);
            assert!((start.to_degrees() - arc(s.shift_rpm)).abs() < 0.0001);
            assert!(start < tick && tick <= GEOM.rev_start + GEOM.rev_sweep);
            let stride = if top > 10000 { 2000.0 } else { 1000.0 };
            let spacing = 2.0 * GEOM.num_r * ((scale.angle(stride) - GEOM.rev_start) * 0.5).sin();
            assert!(spacing > 2.0 * GEOM.num_cap, "{cut} centre pitch {spacing}");
            for i in 0..TOP_LEDS {
                let first = s.shift_rpm * (0.75 + 0.25 * i as f32 / 9.0);
                assert_eq!(steps(first - 0.5, s.shift_rpm, 0.75, 0), i);
                assert_eq!(steps(first, s.shift_rpm, 0.75, 0), i + 1);
            }
        }
        let custom = Signals {
            max_rpm: 10000.0,
            limiter_rpm: 8350.0,
            shift_rpm: 8000.0,
            ..at(0.0)
        };
        let Some(scale) = Scale::new(&custom) else {
            unreachable!()
        };
        let (tick, Some(start)) = scale.marks() else {
            unreachable!()
        };
        assert!((tick.to_degrees() - 360.45).abs() < 0.0001);
        assert!(((tick - start).to_degrees() - 9.45).abs() < 0.0001);
    }

    #[test]
    fn the_kit_holds_a_three_percent_eight_hz_bounce_and_a_lift_ends_it() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let cfg = AppConfig::default();
        for hz in [60, 120, 144] {
            let dt = 1.0 / hz as f32;
            let mut d = Study::new();
            let mut driver = SignalSmoother::new();
            let mut troughs = 0;
            for i in 0..hz {
                let angle = i as f32 * dt * 8.0 * core::f32::consts::TAU;
                let packet = FH6TelemetryData {
                    current_engine_rpm: 8700.0 * (1.0 - 0.015 * (1.0 - angle.cos())),
                    ..sequence_frame(29)
                };
                let s = driver.update(&packet, &cfg, &t, dt);
                d.update(&s, &pal, dt, LimiterStyle::Strobe);
                if !s.on_limiter {
                    troughs += 1;
                }
                assert!(s.limiter_held && d.leds.limiter.held() && d.white_band());
                assert_eq!(lit(&d, &pal), 8);
                if i == 0 {
                    assert_eq!(d.leds.limiter.light(), 1.0);
                }
            }
            assert!(troughs > 0);
            let lift = FH6TelemetryData {
                current_engine_rpm: 7000.0,
                ..sequence_frame(29)
            };
            let s = driver.update(&lift, &cfg, &t, dt);
            d.update(&s, &pal, dt, LimiterStyle::Strobe);
            assert!(!s.limiter_held && !d.white_band() && !d.leds.limiter.held());
        }
    }

    #[test]
    fn a_shift_alone_never_strobes_and_top_gear_keeps_a_fresh_cut() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
            let mut d = Study::new();
            for _ in 0..120 {
                d.update(&at(8500.0), &pal, SEQUENCE_DT, style);
                assert!(d.white_band() && !d.leds.limiter.held());
                assert_eq!(lit(&d, &pal), TOP_LEDS);
                assert_eq!(d.leds.limiter.light(), 0.0);
            }
            // A shift prompt in third followed by a real cut in top gear.
            let top = Signals {
                gear: Gear::Forward(4),
                top_gear: true,
                no_shift_cue: true,
                on_limiter: true,
                limiter_held: true,
                ..at(8600.0)
            };
            for _ in 0..2 {
                d.update(&top, &pal, SEQUENCE_DT, style);
                assert!(d.white_band() && d.leds.limiter.held() && d.leds.limiter.light() > 0.0);
                assert_eq!(lit(&d, &pal), 8);
                for i in 0..TOP_LEDS {
                    assert_eq!(d.leds.color_of(i, &pal).is_none(), CORE_LEDS.contains(&i));
                }
            }
            // Below the latch exit but over the shift point, no prompt in top gear.
            let clear = Signals {
                on_limiter: false,
                limiter_held: false,
                rpm: 8450.0,
                ..top
            };
            d.update(&clear, &pal, SEQUENCE_DT, style);
            assert_eq!(lit(&d, &pal), 0);
            assert!(!d.white_band());
        }
    }

    #[test]
    fn changes_to_the_prompt_and_gear_do_not_restart_a_live_ten_hz_clock() {
        let pal = Palette::family(&Tokens::default(), "raceDash");
        let cut = Signals {
            on_limiter: true,
            limiter_held: true,
            ..at(8680.0)
        };
        for next in [
            Signals {
                no_shift_cue: true,
                ..cut
            },
            Signals {
                shift_rpm: 8250.0,
                ..cut
            },
            Signals {
                gear: Gear::Forward(4),
                ..cut
            },
        ] {
            let mut d = Study::new();
            // At 60 Hz the fourth sample is 50 ms into the same live cut.
            for _ in 0..3 {
                d.update(&cut, &pal, SEQUENCE_DT, LimiterStyle::Strobe);
                assert_eq!(d.leds.limiter.light(), 1.0);
            }
            for _ in 0..3 {
                d.update(&next, &pal, SEQUENCE_DT, LimiterStyle::Strobe);
                assert!(d.white_band() && d.leds.limiter.held());
                assert_eq!(d.leds.limiter.light(), 0.0);
            }
            d.update(&next, &pal, SEQUENCE_DT, LimiterStyle::Strobe);
            assert_eq!(d.leds.limiter.light(), 1.0);
        }
    }

    #[test]
    fn invalid_data_cannot_carry_a_cue_or_invent_a_red_band() {
        let pal = Palette::family(&Tokens::default(), "raceDash");
        let mut d = Study::new();
        let cut = Signals {
            on_limiter: true,
            limiter_held: true,
            ..at(8680.0)
        };
        for bad in [0.0, -1.0, 999.0, 30001.0, f32::INFINITY, f32::NAN] {
            let missing = Signals {
                limiter_rpm: bad,
                ..cut
            };
            assert!(Scale::new(&missing).is_none());
            d.update(&cut, &pal, SEQUENCE_DT, LimiterStyle::Steady);
            d.update(&missing, &pal, SEQUENCE_DT, LimiterStyle::Steady);
            assert!(!d.white_band() && !d.leds.limiter.held() && lit(&d, &pal) == 0);
        }
        for bad in [0.0, -1.0, 8701.0, f32::INFINITY, f32::NAN] {
            let missing = Signals {
                shift_rpm: bad,
                ..at(8500.0)
            };
            assert!(Scale::new(&missing).is_some_and(|scale| scale.marks().1.is_none()));
            d.update(&missing, &pal, SEQUENCE_DT, LimiterStyle::Strobe);
            assert!(!d.white_band() && lit(&d, &pal) == 0);
        }
        for bad in [-1.0, f32::INFINITY, f32::NAN] {
            d.update(&Signals { rpm: bad, ..cut }, &pal, SEQUENCE_DT, LimiterStyle::Breath);
            assert!(!d.white_band() && lit(&d, &pal) == 0);
        }
    }

    #[test]
    fn the_brow_and_band_enter_together_with_the_drivers_shift_setting() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        for frac in [0.80, 0.97, 1.00] {
            let cfg = AppConfig {
                shift_point_pct: Some(frac),
                ..AppConfig::default()
            };
            let mut driver = SignalSmoother::new();
            let mut d = Study::new();
            let onset = driver.update(&sequence_frame(22), &cfg, &t, SEQUENCE_DT).shift_rpm;
            for rpm in [onset - 1.0, onset, 8680.0] {
                let packet = FH6TelemetryData {
                    current_engine_rpm: rpm,
                    ..sequence_frame(22)
                };
                let s = driver.update(&packet, &cfg, &t, SEQUENCE_DT);
                d.update(&s, &pal, SEQUENCE_DT, LimiterStyle::Strobe);
                assert_eq!(d.white_band(), rpm >= onset);
                assert_eq!(d.leds.limiter.held(), s.on_limiter);
                if s.on_limiter {
                    assert!(d.white_band());
                    assert_eq!(lit(&d, &pal), 8);
                } else {
                    assert_eq!(lit(&d, &pal), if rpm < onset { 9 } else { 10 });
                }
            }
        }
    }

    #[test]
    fn a_profile_cut_and_a_held_sample_survive_a_gap_without_carrying_a_stale_tail() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let mut d = Study::new();
        let hold = Signals {
            limiter_held: true,
            ..at(8200.0)
        };
        d.update(&at(6000.0), &pal, SEQUENCE_DT, LimiterStyle::Breath);
        d.update(&hold, &pal, RESUME_DT, LimiterStyle::Breath);
        assert!(d.white_band() && d.leds.limiter.held());
        let next = Signals {
            car_ordinal: 5,
            max_rpm: 8000.0,
            ..hold
        };
        for _ in 0..3 {
            d.update(&next, &pal, SEQUENCE_DT, LimiterStyle::Breath);
            assert!(!d.white_band() && !d.leds.limiter.held());
        }
        let Some(scale) = Scale::new(&next) else { unreachable!() };
        assert_eq!(scale.end, 9000.0);
        let next_cut = Signals {
            rpm: 8680.0,
            on_limiter: true,
            ..next
        };
        d.update(&next_cut, &pal, SEQUENCE_DT, LimiterStyle::Breath);
        assert!(d.white_band() && d.leds.limiter.held());
    }
}
