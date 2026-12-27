//! Numbers for the power-line study in #103. No painter or live wiring before R0.
use super::{rev_progress, Gear, LimiterLamps, LimiterStyle, Palette, ShiftLights, Tokens};
use fh6_core::shift_learn::{CarRevs, RevOverrides};
use fh6_core::shift_sim::SimCar;
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::{SignalSmoother, Signals};

/// Fill is a fraction of the solid run from idle to shift. The dotted tail runs from
/// shift to cut. Its physical size and the position of the gate still belong to the board.
#[derive(Debug, Default, PartialEq)]
struct Reading {
    fill: f32,
    /// Steady shift cue. An inhibited car can reach its limiter without showing this.
    gate: bool,
    /// The limiter's steady sign stays up through a bounce, even when the dots go out.
    limiting: bool,
    dots: f32,
}

struct RevLine {
    shift: ShiftLights,
    lamps: LimiterLamps,
    previous: Option<(i32, Gear)>,
}

impl RevLine {
    fn new() -> Self {
        Self {
            shift: ShiftLights::new(2),
            lamps: LimiterLamps::default(),
            previous: None,
        }
    }

    fn read(&mut self, sig: &Signals, palette: &Palette, hysteresis: f32, style: LimiterStyle, dt: f32) -> Reading {
        // A gear change drops the inherited gate. A live cut keeps its clock, so a shift
        // cannot introduce an extra flash. A different car starts both afresh.
        match self.previous {
            Some((car, _)) if car != sig.car_ordinal => *self = Self::new(),
            Some((_, gear)) if gear != sig.gear => self.shift = ShiftLights::new(2),
            _ => {}
        }
        self.previous = Some((sig.car_ordinal, sig.gear));
        // Only the steady latch is used. The line's leading edge follows the revs immediately.
        self.shift
            .update_split(sig, sig.on_limiter, hysteresis, palette, 0.0, dt, LimiterStyle::Steady);
        self.lamps.update(sig, dt, style);
        let limiting = self.lamps.held();
        let gate = !sig.no_shift_cue && self.shift.over_shift();
        let fill = if limiting || gate {
            1.0
        } else if sig.no_shift_cue {
            0.0
        } else {
            rev_progress(sig.light_rpm(), sig.idle_rpm, sig.shift_rpm)
        };
        // F31. Keep one fifth in the strobe's dark half only while its clock runs.
        let dots = if sig.limiter_light_on(style) {
            self.lamps.light().max(0.2)
        } else {
            0.0
        };
        Reading {
            fill,
            gate,
            limiting,
            dots,
        }
    }
}

const DT: f32 = 1.0 / 60.0;

/// Send synthetic packets through the shared profile, gear, shift and limiter logic.
struct Drive {
    car: SimCar,
    profile: CarRevs,
    config: AppConfig,
    tokens: Tokens,
    palette: Palette,
    driver: SignalSmoother,
    line: RevLine,
}

impl Drive {
    fn new(car: SimCar) -> Self {
        let tokens = Tokens::default();
        Self {
            profile: CarRevs {
                car_ordinal: car.ordinal,
                overrides: RevOverrides {
                    gear_count: Some(car.gears),
                    limiter_rpm: Some(car.cut_rpm),
                    ..RevOverrides::default()
                },
                ..CarRevs::default()
            },
            car,
            config: AppConfig {
                shift_point_pct: Some(0.90),
                ..AppConfig::default()
            },
            palette: Palette::family(&tokens, "adasHud"),
            tokens,
            driver: SignalSmoother::new(),
            line: RevLine::new(),
        }
    }

    fn step(&mut self, gear: u8, rpm: f32, style: LimiterStyle) -> (Signals, Reading) {
        let packet = FH6TelemetryData {
            is_race_on: 1,
            car_ordinal: self.car.ordinal,
            gear,
            engine_idle_rpm: self.car.idle_rpm,
            engine_max_rpm: self.car.engine_max_rpm,
            current_engine_rpm: rpm,
            ..FH6TelemetryData::default()
        };
        let sig = self
            .driver
            .update_with_revs(&packet, &self.config, &self.tokens, &self.profile, DT);
        let reading = self
            .line
            .read(&sig, &self.palette, self.tokens.rev_stages.hysteresis_rpm, style, DT);
        (sig, reading)
    }
}

#[test]
fn solid_fill_and_gate_follow_the_profile_even_when_the_packet_scale_is_higher() {
    // F42. Synthetic rev ranges only, including the rotary and high-revving V12 cases.
    for (car, cut, shift) in [
        (SimCar::DIESEL_GOVERNED.retuned(1100.0), 4500.0, 4050.0),
        (SimCar::DISPLAY_GAP.retuned(-400.0), 7000.0, 6300.0),
        (SimCar::NA_SCREAMER, 9000.0, 8100.0),
        (SimCar::HYBRID_11K.retuned(1100.0), 12100.0, 10890.0),
    ] {
        let mut drive = Drive::new(car);
        let entry = cut * 0.985;
        for (rpm, fill, gate, limiting) in [
            (car.idle_rpm, 0.0, false, false),
            ((car.idle_rpm + shift) / 2.0, 0.5, false, false),
            (shift - 1.0, 1.0 - 1.0 / (shift - car.idle_rpm), false, false),
            (shift, 1.0, true, false),
            (shift - 120.0, 1.0, true, false),
            (shift - 121.0, 1.0 - 121.0 / (shift - car.idle_rpm), false, false),
            (entry - 1.0, 1.0, true, false),
            (entry, 1.0, true, true),
            (cut, 1.0, true, true),
            (car.idle_rpm, 0.0, false, false),
        ] {
            let (s, r) = drive.step(2, rpm, LimiterStyle::Steady);
            assert_eq!((s.limiter_rpm, s.shift_rpm), (cut, shift));
            assert_eq!((r.gate, r.limiting), (gate, limiting), "{cut} at {rpm}");
            assert!((r.fill - fill).abs() < 1e-6, "{cut} at {rpm}");
            assert_eq!(r.dots, if limiting { 1.0 } else { 0.0 });
        }
    }
}

#[test]
fn top_gear_and_profile_suppression_hide_the_approach_but_keep_the_limiter() {
    let diesel = SimCar::DIESEL_GOVERNED.retuned(1100.0);
    for (car, gear, suppress) in [(SimCar::EV_SINGLE, 1, false), (diesel, 10, false), (diesel, 2, true)] {
        let mut drive = Drive::new(car);
        drive.profile.overrides.no_shift_cue = suppress;
        for rpm in [car.idle_rpm, 0.8 * car.cut_rpm, 0.9 * car.cut_rpm, 0.98 * car.cut_rpm] {
            let (s, r) = drive.step(gear, rpm, LimiterStyle::Steady);
            assert_eq!(s.top_gear, gear == car.gears);
            assert!(s.no_shift_cue);
            if gear == 1 {
                assert_eq!((s.idle_rpm, s.shift_rpm, s.limiter_rpm), (0.0, 14400.0, 16000.0));
            }
            assert_eq!(r, Reading::default());
        }
        for ratio in [1.0, 0.94] {
            let (_, r) = drive.step(gear, ratio * car.cut_rpm, LimiterStyle::Steady);
            assert_eq!(
                r,
                Reading {
                    fill: 1.0,
                    gate: false,
                    limiting: true,
                    dots: 1.0
                }
            );
        }
        assert_eq!(
            drive.step(gear, 0.89 * car.cut_rpm, LimiterStyle::Steady).1,
            Reading::default()
        );
    }
}

#[test]
fn only_the_dots_follow_the_chosen_style_and_the_shared_bounce_clock() {
    for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
        let mut drive = Drive::new(SimCar::NA_SCREAMER);
        for _ in 0..60 {
            let (_, r) = drive.step(2, 8100.0, style);
            assert_eq!(
                r,
                Reading {
                    fill: 1.0,
                    gate: true,
                    limiting: false,
                    dots: 0.0
                }
            );
        }
        for frame in 0..60 {
            let (_, r) = drive.step(2, 9000.0, style);
            assert!(r.limiting && r.gate && r.fill == 1.0);
            let expected = match style {
                LimiterStyle::Strobe if frame % 6 >= 3 => 0.2,
                LimiterStyle::Breath => 0.8 + 0.2 * (std::f32::consts::TAU * frame as f32 / 30.0).cos(),
                _ => 1.0,
            };
            assert!((r.dots - expected).abs() < 1e-5, "{style:?} at frame {frame}");
        }
        // Release below 97.5%. For a shallow bounce the steady sign lasts half a second.
        assert!(drive.step(2, 8775.0, style).0.on_limiter);
        for frame in 1..=31 {
            let (s, r) = drive.step(2, 8774.0, style);
            assert!(!s.on_limiter && r.gate && r.fill == 1.0);
            if frame < 30 {
                assert!(r.limiting);
                assert_eq!(r.dots > 0.0, style != LimiterStyle::Strobe);
            } else if frame > 30 {
                assert!(!r.limiting && r.dots == 0.0);
            }
        }
    }
}

#[test]
fn an_upshift_never_drags_the_fill_backwards_or_carries_the_old_gate() {
    let mut drive = Drive::new(SimCar::NA_SCREAMER);
    let style = LimiterStyle::Strobe;
    for _ in 0..4 {
        drive.step(2, 9000.0, style);
    }
    // At 8600 rpm on this 9000 rpm car the new gear still calls for a shift, below the cut.
    let (_, r) = drive.step(3, 8600.0, style);
    assert_eq!(
        r,
        Reading {
            fill: 1.0,
            gate: true,
            limiting: false,
            dots: 0.0
        }
    );
    // F30. The reported rise was 6420 to 6691 rpm. A spring or stage release would lag it.
    let mut last = 0.0;
    for rpm in 6420..=6691 {
        let (_, r) = drive.step(3, rpm as f32, style);
        assert!(r.fill > last && r.fill < 1.0 && !r.gate && !r.limiting && r.dots == 0.0);
        last = r.fill;
    }
    assert!(drive.step(3, 8100.0, style).1.gate);
    assert!(!drive.step(4, 8099.0, style).1.gate);
    assert!(drive.step(6, 8100.0, style).1.gate);
    assert_eq!(drive.step(7, 8100.0, style).1, Reading::default());
}

#[test]
fn the_review_upshift_stays_on_the_limiter_at_frame_42_then_releases_on_43() {
    use crate::review::{sequence_frame, SEQUENCE_DT};

    let tokens = Tokens::default();
    let config = AppConfig::default();
    let palette = Palette::family(&tokens, "adasHud");
    let mut driver = SignalSmoother::new();
    let mut line = RevLine::new();
    let mut previous = 0.0;
    for frame in 0..=50 {
        let packet = sequence_frame(frame);
        let sig = driver.update(&packet, &config, &tokens, SEQUENCE_DT);
        let r = line.read(
            &sig,
            &palette,
            tokens.rev_stages.hysteresis_rpm,
            LimiterStyle::Strobe,
            SEQUENCE_DT,
        );
        assert_eq!((sig.idle_rpm, sig.shift_rpm, sig.limiter_rpm), (900.0, 8439.0, 8700.0));
        assert_eq!(r.gate, (27..=42).contains(&frame), "frame {frame}");
        let live = (28..=42).contains(&frame);
        assert_eq!((sig.on_limiter, r.limiting), (live, live), "frame {frame}");
        if live {
            let dots = if (frame - 28) % 6 < 3 { 1.0 } else { 0.2 };
            assert_eq!((r.fill, r.dots), (1.0, dots), "frame {frame}");
        } else {
            let fill = ((packet.current_engine_rpm - 900.0) / 7539.0).clamp(0.0, 1.0);
            assert_eq!((r.fill, r.dots), (fill, 0.0), "frame {frame}");
        }
        match frame {
            42 => assert_eq!((sig.gear, sig.rpm), (Gear::Forward(4), 8600.0)),
            43 => assert_eq!((sig.rpm, sig.limiter_held), (7510.0, false)),
            44 => assert_eq!(sig.rpm, 6420.0),
            45 => assert_eq!(r.fill, previous),
            46..=50 => assert!(r.fill > previous, "frame {frame}"),
            _ => {}
        }
        previous = r.fill;
    }
}

#[test]
fn shifting_into_top_during_a_live_cut_does_not_restart_the_strobe() {
    let mut drive = Drive::new(SimCar::NA_SCREAMER);
    for frame in 0..6 {
        let gear = if frame < 3 { 6 } else { 7 };
        let (sig, r) = drive.step(gear, 9000.0, LimiterStyle::Strobe);
        assert!(sig.on_limiter && r.limiting && r.fill == 1.0);
        assert_eq!(r.gate, frame < 3);
        assert_eq!(r.dots, if frame < 3 { 1.0 } else { 0.2 });
    }
    assert_eq!(drive.step(7, 8000.0, LimiterStyle::Strobe).1, Reading::default());
}
