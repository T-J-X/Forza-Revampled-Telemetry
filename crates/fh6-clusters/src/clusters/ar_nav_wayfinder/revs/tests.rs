use super::*;
use fh6_core::AppConfig;
use fh6_kit::{SignalSmoother, Tokens};

/// Limiters of the spec's RL15, from a truck to a race engine.
const LIMITERS: [f32; 9] = [
    4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 20_500.0, 22_000.0,
];
const STEPS: RevSteps = RevSteps {
    build: 0.75,
    release_rpm: 120.0,
};
const RATES: [f32; 3] = [60.0, 120.0, 144.0];

/// Signals at `rpm` with the shift at 97% of the limiter.
fn at(rpm: f32, limiter: f32) -> Signals {
    Signals {
        race_on: true,
        rpm,
        limiter_rpm: limiter,
        max_rpm: limiter,
        shift_rpm: 0.97 * limiter,
        on_limiter: rpm >= 0.985 * limiter,
        gear: Gear::Forward(4),
        ..Signals::default()
    }
}

fn shown(sig: &Signals) -> Revs {
    let mut r = Revs::default();
    r.update(sig, STEPS, 1.0 / 60.0, false);
    r
}

#[test]
fn the_four_stages_come_in_order_at_every_limiter() {
    for limiter in LIMITERS {
        let shift = 0.97 * limiter;
        for (rpm, stage) in [
            (0.1 * limiter, Stage::Rest),
            (0.75 * shift - 1.0, Stage::Rest),
            (0.75 * shift + 1.0, Stage::Build),
            (shift - 1.0, Stage::Build),
            (shift, Stage::Shift),
            (0.985 * limiter - 1.0, Stage::Shift),
            (0.985 * limiter + 1.0, Stage::Limiter),
        ] {
            assert_eq!(shown(&at(rpm, limiter)).stage(), stage, "{rpm} of {limiter} rpm");
        }
    }
}

#[test]
fn the_kerb_ends_at_the_limiter_and_the_mark_stands_at_the_shift_point() {
    for limiter in LIMITERS {
        let r = shown(&at(0.5 * limiter, limiter));
        assert!((r.fill() - 0.5).abs() < 1e-4, "{limiter}: {}", r.fill());
        assert!((r.mark().expect("a mark") - 0.97).abs() < 1e-4, "{limiter}");
        assert!((shown(&at(limiter, limiter)).fill() - 1.0).abs() < 1e-6);
    }
}

#[test]
fn the_shift_state_is_steady_and_goes_off_120_rpm_below() {
    for hz in RATES {
        let mut r = Revs::default();
        // Two seconds between the shift point and the limiter: never the limiter look.
        for _ in 0..(2.0 * hz) as u32 {
            r.update(&at(8_500.0, 8_700.0), STEPS, 1.0 / hz, false);
            assert_eq!((r.stage(), r.fill(), r.bead()), (Stage::Shift, 1.0, 0.0));
        }
        assert!(!r.animating(), "a steady state asks for no frames");
        r.update(&at(8_439.0 - 119.0, 8_700.0), STEPS, 1.0 / hz, false);
        assert!(r.shift(), "119 rpm below the shift point");
        r.update(&at(8_439.0 - 121.0, 8_700.0), STEPS, 1.0 / hz, false);
        assert!(!r.shift(), "121 rpm below the shift point");
    }
}

#[test]
fn the_beads_strobe_at_ten_hertz_from_their_first_frame() {
    for hz in RATES {
        let mut r = Revs::default();
        r.update(&at(8_300.0, 8_700.0), STEPS, 1.0 / hz, false);
        let (mut flashes, mut before) = (0, 0.0);
        for i in 0..hz as u32 {
            r.update(&at(8_700.0, 8_700.0), STEPS, 1.0 / hz, false);
            if i == 0 {
                assert_eq!(r.bead(), 1.0, "{hz} Hz: dark on the first frame");
            }
            assert!(r.bead() == 1.0 || r.bead() == DARK_HALF, "{hz} Hz: {}", r.bead());
            assert!(r.shift() && r.fill() == 1.0, "the kerbs stay steady");
            flashes += u32::from(r.bead() > before);
            before = r.bead();
        }
        assert_eq!(flashes, 10, "{hz} Hz");
    }
}

#[test]
fn reduced_flash_breathes_and_never_strobes() {
    let mut r = Revs::default();
    let (mut low, mut high, mut before) = (1.0_f32, 0.0_f32, None::<f32>);
    for _ in 0..120 {
        r.update(&at(8_700.0, 8_700.0), STEPS, 1.0 / 60.0, true);
        (low, high) = (low.min(r.bead()), high.max(r.bead()));
        if let Some(b) = before.replace(r.bead()) {
            assert!((r.bead() - b).abs() < 0.05, "a step from {b} to {}", r.bead());
        }
    }
    assert!((low - 0.6).abs() < 0.01 && (high - 1.0).abs() < 0.01, "{low} to {high}");
}

#[test]
fn with_no_gear_to_shift_to_only_the_limiter_shows() {
    for rpm in [3_000.0, 8_000.0, 8_500.0, 8_700.0] {
        let r = shown(&Signals {
            no_shift_cue: true,
            ..at(rpm, 8_700.0)
        });
        assert!((r.fill() - rpm / 8_700.0).abs() < 1e-4, "the kerbs still show the rpm");
        assert!(
            !r.shift() && r.mark().is_none() && r.heat() == 0.0,
            "{rpm}: a shift cue"
        );
        assert_eq!(r.bead() > 0.0, rpm >= 8_600.0, "{rpm}");
    }
}

#[test]
fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
    for pct in [0.80, 0.97, 1.0] {
        let tokens = Tokens::default();
        let cfg = AppConfig {
            shift_point_pct: Some(pct),
            ..AppConfig::default()
        };
        let mut smoother = SignalSmoother::new();
        let mut r = Revs::default();
        let mut seen_shift = false;
        for i in 0..600 {
            let mut data = crate::review::sequence_frame(0);
            data.current_engine_rpm = 5_000.0 + 3_700.0 * i as f32 / 600.0;
            let sig = smoother.update(&data, &cfg, &tokens, 1.0 / 60.0);
            r.update(&sig, STEPS, 1.0 / 60.0, false);
            seen_shift |= r.shift();
            assert!(
                r.stage() != Stage::Limiter || (r.shift() && seen_shift),
                "{pct}: the limiter came without the shift"
            );
        }
        assert_eq!(r.stage(), Stage::Limiter, "{pct}");
    }
}

#[test]
fn a_bounce_off_the_limiter_holds_still_and_an_upshift_lets_go_at_once() {
    for hz in RATES {
        let mut r = Revs::default();
        let top = |rpm: f32, gear: u8| Signals {
            no_shift_cue: true,
            gear: Gear::Forward(gear),
            ..at(rpm, 8_700.0)
        };
        r.update(&top(8_700.0, 4), STEPS, 1.0 / hz, false);
        for i in 0..hz as u32 {
            let rpm = if i % 2 == 0 { 8_560.0 } else { 8_700.0 };
            r.update(&top(rpm, 4), STEPS, 1.0 / hz, false);
            assert!((r.fill() - 1.0).abs() < 1e-4, "{hz} Hz: buzzes to {}", r.fill());
        }
        r.update(&top(8_560.0, 5), STEPS, 1.0 / hz, false);
        assert!(
            (r.fill() - 8_560.0 / 8_700.0).abs() < 1e-4,
            "a gear change is no bounce"
        );
    }
}

#[test]
fn the_review_sequence_never_reads_past_the_rpm() {
    let (tokens, cfg) = (Tokens::default(), AppConfig::default());
    let (mut smoother, mut r) = (SignalSmoother::new(), Revs::default());
    for i in 0..60 {
        let data = crate::review::sequence_frame(i);
        let sig = smoother.update(&data, &cfg, &tokens, crate::review::SEQUENCE_DT);
        r.update(&sig, STEPS, crate::review::SEQUENCE_DT, false);
        let rpm = sig.rpm / sig.limiter_rpm;
        let most = if r.shift() {
            1.0
        } else {
            rpm + BOUNCE_RPM / sig.limiter_rpm
        };
        assert!(
            r.fill() >= rpm.min(1.0) - 1e-4 && r.fill() <= most + 1e-4,
            "frame {i}: {} at {rpm}",
            r.fill()
        );
        assert_eq!(r.stage() == Stage::Limiter, sig.on_limiter, "frame {i}");
    }
}

#[test]
fn a_lamp_goes_out_in_a_tenth_of_a_second_and_then_rests() {
    for hz in RATES {
        let mut r = Revs::default();
        r.update(&at(8_700.0, 8_700.0), STEPS, 1.0 / hz, false);
        assert_eq!(r.lamps(), &[1.0; LAMPS], "full on the first frame");
        for i in 0..(0.25 * hz) as u32 {
            r.update(&at(4_350.0, 8_700.0), STEPS, 1.0 / hz, false);
            let t = (i + 1) as f32 / hz;
            if t > 0.1 {
                assert!(r.lamps()[LAMPS - 1] < 0.02 && r.bead() < 0.02, "{hz} Hz at {t:.3} s");
            }
        }
        assert_eq!(r.lamps()[4], 1.0);
        assert_eq!(r.lamps()[LAMPS - 1], 0.0, "it lands on 0");
        assert!(!r.animating());
    }
}

#[test]
fn hostile_signals_stay_in_range() {
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0, 1.0, 999.0, 1e30];
    let mut r = Revs::default();
    for rpm in odd {
        for limiter in odd {
            for shift_rpm in odd {
                for dt in [f32::NAN, -1.0, 0.0, 1.0 / 60.0, 1e30] {
                    let sig = Signals {
                        shift_rpm,
                        ..at(rpm, limiter)
                    };
                    r.update(&sig, STEPS, dt, false);
                    let all = r.lamps().iter().chain([&r.fill, &r.heat, &r.bead]);
                    for v in all.chain(r.mark.as_ref()) {
                        assert!((0.0..=1.0).contains(v), "{v} from {rpm} {limiter} {shift_rpm} {dt}");
                    }
                }
            }
        }
    }
}
