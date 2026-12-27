//! Board v4.2. Run real profile adoption, per-gear revs and display state on one
//! no-op device. These tests cannot measure ink clearance or the rendered flash box.

use super::super::dials;
use super::*;
use crate::review::{sequence_frame, SEQUENCE_DT};
use fh6_core::{CarProfile, CarRevs, FH6TelemetryData, LearnedRevs, ShiftSource};
use fh6_kit::{FontChoice, Kit, SignalSmoother, View};

/// Keep the packet's 8,700 rpm face. A profile moves the cut and sets a different
/// shift in each gear, including one between engraved ticks.
fn profile() -> CarProfile {
    CarProfile {
        car_ordinal: 34,
        limiter_rpm: Some(8350.0),
        shift_rpm_by_gear: Some(vec![6900.0, 7420.0, 8000.0, 8050.0, 8100.0]),
        gear_count: Some(5),
        ..CarProfile::default()
    }
}

struct Rig {
    dash: SkylineR34Mfd,
    signals: SignalSmoother,
    tokens: Tokens,
    palette: Palette,
    fonts: FontChoice,
    time: f32,
}

impl Rig {
    fn new() -> Self {
        let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
        let tokens = Tokens::default();
        let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
        Self {
            dash: SkylineR34Mfd::new(&mut kit.setup(&device, &queue, None)),
            signals: SignalSmoother::new(),
            palette: Palette::family(&tokens, "classicAnalog"),
            tokens,
            fonts: kit.font_choice(None),
            time: 0.0,
        }
    }

    fn step(&mut self, car: &CarProfile, gear: u8, rpm: f32, style: LimiterStyle, dt: f32) -> &SkylineR34Mfd {
        let packet = FH6TelemetryData {
            car_ordinal: car.car_ordinal,
            gear,
            current_engine_rpm: rpm,
            ..sequence_frame(20)
        };
        let config = AppConfig {
            limiter_style: style,
            ..AppConfig::default()
        };
        let revs = CarRevs::resolve(Some(car), &LearnedRevs::default(), car.car_ordinal);
        let sig = self.signals.update_with_revs(&packet, &config, &self.tokens, &revs, dt);
        self.dash.update(&FrameInput {
            telemetry: &packet,
            signals: &sig,
            dt,
            t: self.time,
            config: &config,
            palette: &self.palette,
            tokens: &self.tokens,
            fonts: self.fonts,
            logo: &Logo::default(),
            view: View::Cockpit,
            limiter_style: style,
            reduced_flash: style.reduced_flash(),
        });
        self.time += dt;
        &self.dash
    }
}

#[test]
fn the_loaded_needle_and_print_register_at_one_three_and_the_live_shift() {
    let mut rig = Rig::new();
    let car = profile();
    // Measured V-Spec values from RESEARCH §21 in clockwise degrees from three o'clock.
    for (k, expected) in [(1, 155.0), (3, 185.0), (8, 335.0)] {
        let rpm = k as f32 * 1000.0;
        for _ in 0..60 {
            rig.step(&car, 3, rpm, LimiterStyle::Strobe, SEQUENCE_DT);
        }
        let d = &rig.dash;
        assert_eq!(d.sig.shift_source, ShiftSource::Profile);
        assert_eq!(d.sig.max_rpm, 8700.0);
        assert_eq!(d.scale.end, 10_000.0);
        assert_eq!(d.red_from(), Some(8000.0));
        assert!(d.needle.settled(rpm));
        let pointer = scale_deg(&d.scale, d.needle.value());
        assert!((pointer - expected).abs() <= 1.0);
        for paper in [false, true] {
            let (seat, _) = dials::rev_figure(&d.scale, k, dials::FIGURES[k as usize], paper);
            let offset = seat - TACH;
            let print = offset.y.atan2(offset.x).to_degrees().rem_euclid(360.0);
            assert!((print - expected).abs() < 0.01 && (print - pointer).abs() <= 1.0);
        }
        assert_eq!(d.rev.framed(), k == 8);
        assert_eq!(d.rev_led().is_some(), k == 8);
        assert!(d.mark().is_none());
    }
}

/// Enumerate actual scale positions in the closed profile interval. The off-grid
/// bounds in this study are more than one rpm away from their nearest ticks.
fn zone(d: &SkylineR34Mfd) -> Vec<u32> {
    let start = d.red_from().expect("known shift");
    let mut red = Vec::new();
    for k in 0..=d.scale.thousands() {
        let base = k as f32 * 1000.0;
        for rpm in std::iter::once(base).chain(d.scale.between(base).iter().map(|offset| base + offset)) {
            if (start..=d.sig.limiter_rpm).contains(&rpm) {
                red.push(rpm as u32);
            }
        }
    }
    red
}

#[test]
fn an_edited_profile_waits_for_the_change_of_gear_then_moves_the_tick_bounds() {
    let mut rig = Rig::new();
    let old = profile();
    let revised = CarProfile {
        limiter_rpm: Some(8500.0),
        shift_rpm_by_gear: Some(vec![6900.0, 7420.0, 7750.0, 8075.0, 8200.0]),
        ..profile()
    };
    let style = LimiterStyle::Strobe;
    rig.step(&old, 3, 8000.0, style, SEQUENCE_DT);
    let old_pull = rig.step(&revised, 3, 8100.0, style, SEQUENCE_DT);
    assert_eq!(old_pull.red_from(), Some(8000.0));
    assert_eq!(old_pull.sig.limiter_rpm, 8350.0);
    assert_eq!(zone(old_pull), [8000, 8200]);
    assert!(old_pull.rev.framed() && old_pull.mark().is_none());

    // The cut is at 350°, between 8,400 and 8,600. The new shift is between
    // 8,000 and 8,200. Neither is the packet maximum or a fixed numeral.
    let changed = rig.step(&revised, 4, 7900.0, style, SEQUENCE_DT);
    assert_eq!(changed.sig.gear, Gear::Forward(4));
    assert_eq!(changed.red_from(), Some(8075.0));
    assert_eq!(changed.sig.limiter_rpm, 8500.0);
    assert!((scale_deg(&changed.scale, changed.sig.limiter_rpm) - 350.0).abs() < 0.01);
    assert_eq!(zone(changed), [8200, 8400]);
    assert!(!changed.rev.shift && changed.rev_led().is_none());
    for (rpm, shift) in [(8074.0, false), (8075.0, true), (7955.0, true), (7954.0, false)] {
        let d = rig.step(&revised, 4, rpm, style, SEQUENCE_DT);
        assert_eq!(d.rev.framed(), shift, "{rpm}");
        assert_eq!(d.rev_led(), shift.then_some(d.look.warn));
        assert!(!d.rev.limiter && d.mark().is_none());
    }
}

#[test]
fn only_the_scale_mark_modulates_while_the_rev_lamp_and_bow_hold() {
    let mut rig = Rig::new();
    let car = profile();
    for hz in [60u32, 120, 144] {
        let dt = 1.0 / hz as f32;
        for style in LimiterStyle::ALL {
            let rest = rig.step(&car, 3, 3000.0, style, dt);
            assert_eq!(rest.red_ticks(), rest.look.red_print);
            assert!(rest.red_ticks().luminance() <= 0.05);
            assert!(rest.rev_led().is_none() && rest.mark().is_none() && !rest.rev.limiter);
            let build = rig.step(&car, 3, 7400.0, style, dt);
            assert!(build.rev.band > 0.0 && build.rev.band < 1.0);
            assert!(build.rev_led().is_none() && build.mark().is_none());
            let shift = rig.step(&car, 3, 8000.0, style, dt);
            let lamp = Some(shift.look.warn);
            assert_eq!(shift.rev_led(), lamp);
            assert!(shift.rev.framed() && shift.mark().is_none());

            // Half a second covers a breath, five strobe periods and at least
            // 30 consecutive frames. Compare the mark with the independent clock.
            let mut low = 1.0_f32;
            let mut high = 0.0_f32;
            for frame in 0..hz / 2 {
                let d = rig.step(&car, 3, 8350.0, style, dt);
                assert!(d.rev.limiter && !d.rev.framed());
                assert_eq!(d.rev_led(), lamp);
                assert_eq!(d.red_ticks(), d.look.red);
                assert_eq!(d.mark().is_some(), d.rev.mark > 0.0);
                let level = d.rev.mark;
                low = low.min(level);
                high = high.max(level);
                match style {
                    LimiterStyle::Strobe => {
                        let on = (frame * 20 / hz).is_multiple_of(2);
                        assert_eq!(level, if on { 1.0 } else { 0.0 }, "{hz} Hz, frame {frame}");
                    }
                    LimiterStyle::Breath => assert!((0.5999..=1.0001).contains(&level)),
                    LimiterStyle::Steady => assert_eq!(level, 1.0),
                }
            }
            if style == LimiterStyle::Breath {
                assert!(low < 0.61 && high > 0.99);
            }

            // In each trough only the strobe goes dark. Through the hold
            // the REV. lamp and bow are still steady, even below shift rpm.
            for depth in [0.03, 0.05, 0.08] {
                let trough = rig.step(&car, 3, 8350.0 * (1.0 - depth), style, dt);
                assert!(!trough.sig.on_limiter && trough.sig.limiter_held);
                assert!(trough.rev.limiter && !trough.rev.framed());
                assert_eq!(trough.rev_led(), lamp);
                assert_eq!(trough.mark().is_some(), style != LimiterStyle::Strobe);
                let cut = rig.step(&car, 3, 8350.0, style, dt);
                assert!(cut.rev.limiter && cut.mark().is_some());
                assert_eq!(cut.rev_led(), lamp);
            }
            let lift = rig.step(&car, 3, 7000.0, style, dt);
            assert!(!lift.rev.limiter && !lift.rev.shift);
            assert!(lift.rev_led().is_none() && lift.mark().is_none());
        }
    }
}

#[test]
fn top_gear_and_a_profile_veto_leave_the_real_cut_visible_without_a_shift() {
    let mut rig = Rig::new();
    let car = profile();
    let veto = CarProfile {
        no_shift_cue: Some(true),
        ..profile()
    };
    for style in LimiterStyle::ALL {
        for (offered, gear) in [(&car, 5), (&veto, 3)] {
            // The low packet lets the kit adopt the profile on this same car.
            rig.step(&car, 3, 4000.0, style, SEQUENCE_DT);
            let d = rig.step(&car, 3, 8100.0, style, SEQUENCE_DT);
            assert!(d.rev_led().is_some() && d.rev.framed());
            rig.step(offered, gear, 4000.0, style, SEQUENCE_DT);
            for rpm in [8190.0, 8350.0, 7700.0, 7000.0] {
                let d = rig.step(offered, gear, rpm, style, SEQUENCE_DT);
                assert_eq!(d.sig.top_gear, gear == 5);
                assert!(d.sig.no_shift_cue);
                assert!(!d.rev.shift && !d.rev.framed() && d.rev_led().is_none());
                assert_eq!(d.rev.band, 0.0);
                assert_eq!(d.red_ticks(), d.look.red_print);
                let held = rpm == 8350.0 || rpm == 7700.0;
                assert_eq!(d.rev.limiter, held);
                let mark = rpm == 8350.0 || (held && style != LimiterStyle::Strobe);
                assert_eq!(d.mark().is_some(), mark);
            }
        }
    }
}
