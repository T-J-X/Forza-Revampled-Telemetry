//! Unit tests without a GPU: the zone table against the envelope, the two scales, the F-TORQUE dial's
//! real scale, the ATTESA model's rules, the history, the options, the cap on printed colours, and
//! what the rev limiter's parts show over the review's pulls.
mod v_spec;

use super::dials::{speed_glass, R, SPEEDO, TACH};
use super::hardware::COWL;
use super::mfd::{REV_LED, SCREEN};
use super::model::{self, Attesa, AttesaInput, Drive, History, SpeedScale, TachScale};
use super::*;
use fh6_core::AppConfig;
use fh6_kit::Rect;

#[test]
fn every_zone_stays_inside_the_cockpit_envelope() {
    // 1440 × 560 from (1200, 1515); the hood's side is rounded up to it by a tenth of a pixel.
    let envelope = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0).expand(0.1);
    let dial = |c: Vec2| Rect::from_center_size(c, Vec2::splat(2.0 * R));
    let led = Rect::from_center_size(REV_LED.0, Vec2::splat(2.0 * REV_LED.1 + 10.0));
    let inside =
        |a: Rect, b: Rect| a.min.x >= b.min.x && a.min.y >= b.min.y && a.max.x <= b.max.x && a.max.y <= b.max.y;
    let zones = [
        ("rev counter", dial(TACH)),
        ("speedometer", dial(SPEEDO)),
        ("display", COWL),
        ("logo", LOGO),
    ];
    for (name, zone) in zones {
        assert!(inside(zone, envelope), "{name} {zone:?} leaves the envelope");
    }
    assert!(
        inside(SCREEN, COWL) && inside(led, COWL),
        "the picture and the lamp sit in the housing"
    );
    // The dials and the display stand side by side, and the logo between the dials, above both holes.
    const { assert!(COWL.max.x < TACH.x - R && TACH.x + R < SPEEDO.x - R) };
    assert!(((TACH.x + SPEEDO.x) * 0.5 - LOGO.center().x).abs() < 0.1);
    let corner = vec2(LOGO.min.x, LOGO.max.y);
    assert!((corner - TACH).length() > R + 5.0, "the logo keeps clear of the hole");
}

#[test]
fn the_figures_in_the_windows_fit() {
    // Three figures of the speed (tabular, 0.62 of their height wide at most) and the gear's cap.
    let glass = speed_glass();
    assert!(glass.width() > 3.0 * 45.0 && glass.height() > 45.0 + 8.0);
    assert!(
        (glass.center().y - SPEEDO.y - 0.6725 * R).abs() < 0.1,
        "where the board has it"
    );
    let foot = SPEEDO.y + 0.925 * R;
    assert!(glass.max.y < foot);
}

#[test]
fn the_tach_scale_follows_the_car() {
    // The review car's 8,700 r/min limiter gets the R34's own 0 to 10.
    let s = TachScale::for_max(8700.0);
    assert_eq!(s.end, 10_000.0);
    // A diesel, a race engine and nonsense.
    assert_eq!(TachScale::for_max(4500.0).end, 6000.0);
    assert_eq!(TachScale::for_max(12_000.0).end, 13_000.0);
    let bad = TachScale::for_max(f32::NAN);
    assert!(bad.end > 0.0 && bad.angle(f32::INFINITY).is_finite());
    // The figures fit the table.
    for max in [3000.0, 6500.0, 8700.0, 9500.0, 11_000.0, 18_500.0] {
        let s = TachScale::for_max(max);
        assert!(s.thousands() as usize <= 20);
    }
}

#[test]
fn the_limiter_stands_on_the_scale_of_every_car_and_its_figures_stay_apart() {
    use super::dials::{rev_figure, FIGURES};
    // The review cars of the rev-limiter spec (RL15, RL16), and one far past the table.
    for limiter in [
        4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 12_500.0, 14_200.0, 18_000.0, 21_000.0, 26_500.0,
    ] {
        let s = TachScale::for_max(limiter);
        assert!(
            s.angle(limiter) < s.angle(s.end),
            "{limiter}: the mark is pushed to the end"
        );
        let last = s.thousands();
        assert_eq!(last as usize % s.every(), 0, "{limiter}: the scale ends on a figure");
        for paper in [false, true] {
            let figures: Vec<_> = (0..=last)
                .zip(FIGURES)
                .step_by(s.every())
                .map(|(k, label)| {
                    let (at, high) = rev_figure(&s, k, label, paper);
                    let wide: f32 = label.chars().map(|c| if c == '1' { 0.5 } else { 0.74 }).sum();
                    (label, at, high, wide * high)
                })
                .collect();
            assert_eq!(figures.last().map(|f| f.0), Some(FIGURES[last as usize]));
            for pair in figures.windows(2) {
                let ((a, at_a, high_a, wide_a), (b, at_b, high_b, wide_b)) = (pair[0], pair[1]);
                // The figures lean, so they are measured along their own slant.
                let off = at_b - at_a;
                let aside = (off.x + SLANT * off.y).abs() - 0.5 * (wide_a + wide_b);
                let above = off.y.abs() - 0.5 * (high_a + high_b);
                assert!(
                    aside.max(above) > 1.0,
                    "{limiter}, paper {paper}: {a} and {b} are {aside:.1} and {above:.1} px apart"
                );
            }
        }
    }
}

#[test]
fn the_speed_scale_is_the_cars() {
    // The mile face: 0 at 145 degrees, the first ten miles half a step, 200 at 395 (the board).
    let deg = |s: &SpeedScale, v: f32| s.angle(v).to_degrees() + 360.0;
    let mph = SpeedScale::MPH;
    let step = 250.0 / 19.5;
    for (v, want) in [
        (0.0, 145.0),
        (10.0, 145.0 + 0.5 * step),
        (20.0, 145.0 + 1.5 * step),
        (200.0, 395.0),
    ] {
        assert!((deg(&mph, v) - want).abs() < 0.01, "{v} mph at {}", deg(&mph, v));
    }
    // It stops at its ends, and nonsense reads as 0.
    assert_eq!(mph.angle(231.0), mph.angle(200.0));
    assert_eq!(mph.angle(-5.0), mph.angle(0.0));
    assert_eq!(mph.angle(f32::NAN), mph.angle(0.0));
    let count = |s: SpeedScale| (s.ticks().count(), s.ticks().filter(|t| t.1).count());
    assert_eq!(count(mph), (21, 11));
    assert_eq!(count(SpeedScale::KMH), (17, 9));
    assert_eq!(deg(&SpeedScale::KMH, 320.0), deg(&mph, 200.0));
}

/// Degrees clockwise from 3 o'clock, counted on past 360 as `RESEARCH.md` 21 does.
fn scale_deg(s: &TachScale, rpm: f32) -> f32 {
    s.angle(rpm).to_degrees() + 360.0
}

#[test]
fn the_rev_scale_bends_as_on_the_v_spec() {
    // Read off the straight-on photo (RESEARCH.md 21): the first 500 r/min take 2.5 degrees, from
    // there to 3,000 every 500 take 7.5, and above that every 1,000 take 30.
    let car = TachScale::for_max(8700.0);
    let low = [145.0, 147.5, 155.0, 162.5, 170.0, 177.5, 185.0];
    let high = [215.0, 245.0, 275.0, 305.0, 335.0, 365.0, 395.0];
    let low = (0u8..).zip(low).map(|(k, deg)| (f32::from(k) * 500.0, deg));
    let high = (4u8..).zip(high).map(|(k, deg)| (f32::from(k) * 1000.0, deg));
    for (rpm, want) in low.chain(high) {
        let got = scale_deg(&car, rpm);
        assert!((got - want).abs() < 0.01, "{rpm} at {got}, on the car at {want}");
    }
}

#[test]
fn every_car_gets_the_same_sweep_and_the_same_bend() {
    // The limiter, the scale's end and its bend, and where 1,000 and the bend then stand (from
    // the board's own drawing, boards/v4.2/gen42.mjs).
    let cars = [
        (3900.0, 5.0, 2.0, 166.74, 199.35),
        (6000.0, 7.0, 2.0, 159.29, 180.71),
        (8700.0, 10.0, 3.0, 155.0, 185.0),
        (12_800.0, 14.0, 4.0, 152.04, 183.73),
    ];
    for (limiter, end, bend, first, at_bend) in cars {
        let s = TachScale::for_max(limiter);
        assert_eq!(s.end, end * 1000.0, "{limiter}");
        let deg = |thousands: f32| scale_deg(&s, thousands * 1000.0);
        for (thousands, want) in [(0.0, 145.0), (1.0, first), (bend, at_bend), (end, 395.0)] {
            let got = deg(thousands);
            assert!((got - want).abs() < 0.01, "{limiter}: {thousands} at {got}, not {want}");
        }
        // The first 500 a twelfth of a step, the first 1,000 a third, then halves up to the bend,
        // then whole steps.
        let step = deg(end) - deg(end - 1.0);
        assert!((deg(0.5) - deg(0.0) - step / 12.0).abs() < 0.01, "{limiter}");
        assert!((deg(1.0) - deg(0.0) - step / 3.0).abs() < 0.01, "{limiter}");
        assert!((deg(bend) - deg(bend - 1.0) - step / 2.0).abs() < 0.01, "{limiter}");
        assert!((deg(bend + 1.0) - deg(bend) - step).abs() < 0.01, "{limiter}");
    }
    // It never runs backwards or stands still, on any car, and stops at both ends.
    for limiter in [0.0, 2500.0, 3900.0, 6500.0, 8700.0, 12_500.0, 19_000.0, 1.0e9] {
        let s = TachScale::for_max(limiter);
        let steps = s.thousands() * 4;
        for k in 1..=steps {
            let (a, b) = ((k - 1) as f32 * 250.0, k as f32 * 250.0);
            assert!(s.angle(b) > s.angle(a), "{limiter}: {b} is not past {a}");
        }
        assert_eq!(s.angle(-500.0), s.angle(0.0));
        assert_eq!(s.angle(s.end * 2.0), s.angle(s.end));
        assert_eq!(s.angle(f32::NAN), s.angle(0.0));
    }
}

#[test]
fn the_ftorque_dial_reads_the_real_scale() {
    // The breakpoints read off the photo (RESEARCH.md 16.1).
    assert_eq!(model::ftorque_deg(0.0), 0.0);
    assert!((model::ftorque_deg(10.0) - 154.0).abs() < 1e-3);
    assert!((model::ftorque_deg(15.0) - 174.0).abs() < 1e-3, "15 at 12 o'clock");
    assert!((model::ftorque_deg(50.0) - 272.0).abs() < 1e-3);
    assert_eq!(model::ftorque_deg(80.0), 272.0);
    assert_eq!(model::ftorque_deg(f32::NAN), 0.0);
    // Monotonic, and steep below 100 N·m, shallow above.
    let mut last = -1.0;
    for i in 0..=500 {
        let d = model::ftorque_deg(i as f32 * 0.1);
        assert!(d >= last);
        last = d;
    }
    let low = model::ftorque_deg(10.0) - model::ftorque_deg(0.0);
    let high = model::ftorque_deg(50.0) - model::ftorque_deg(40.0);
    assert!(low > 8.0 * high, "{low} vs {high}");
}

fn drive(slip: f32, throttle: f32, brake: f32, g_long: f32, g_lat: f32) -> AttesaInput {
    AttesaInput {
        slip_deg: slip,
        speed_ms: 30.0,
        throttle,
        brake,
        g_long,
        g_lat,
    }
}

#[test]
fn the_attesa_model_keeps_the_real_systems_rules() {
    // A clean pull stays near the 10 % base (A1: 0:100 under acceleration, A2: the base).
    let pull = Attesa::target(&drive(0.0, 1.0, 0.0, 0.42, 0.05));
    assert!((0.09..=0.14).contains(&pull), "clean pull {pull}");
    // The rear stepping out sends torque forward, never past 50:50 (A1, A4).
    let slide = Attesa::target(&drive(25.0, 0.6, 0.0, 0.1, 0.3));
    assert!(slide > 0.4 && slide <= 0.5, "slide {slide}");
    assert_eq!(Attesa::target(&drive(90.0, 1.0, 0.0, 1.0, 0.0)), 0.5);
    // Hard cornering reduces it (A5), the brake cuts it.
    let corner = Attesa::target(&drive(0.0, 0.3, 0.0, 0.0, 1.2));
    assert!(corner < 0.05, "cornering {corner}");
    assert_eq!(Attesa::target(&drive(25.0, 0.0, 1.0, -1.0, 0.5)), 0.0);
    // Parked, body slip is noise: the base share.
    let parked = Attesa::target(&AttesaInput {
        slip_deg: 80.0,
        speed_ms: 0.5,
        ..AttesaInput::default()
    });
    assert!((parked - model::ATTESA_FLOOR).abs() < 1e-6);
    // Hostile input stays in range.
    let nan = Attesa::target(&drive(f32::NAN, f32::INFINITY, f32::NAN, f32::NEG_INFINITY, f32::NAN));
    assert!((0.0..=0.5).contains(&nan));
    // The lag settles on the target, like the clutch's pressure ramp.
    let mut a = Attesa::default();
    let i = drive(25.0, 0.6, 0.0, 0.1, 0.3);
    for _ in 0..120 {
        a.update(&i, 1.0 / 60.0);
    }
    assert!((a.share() - Attesa::target(&i)).abs() < 1e-3);
}

#[test]
fn front_torque_follows_the_drivetrain() {
    assert_eq!(model::front_torque_x10(Drive::Rear, 0.5, 400.0), 0.0);
    assert_eq!(model::front_torque_x10(Drive::Front, 0.1, 400.0), 40.0);
    assert!((model::front_torque_x10(Drive::All, 0.25, 400.0) - 10.0).abs() < 1e-4);
    assert_eq!(Drive::from_raw(2), Drive::All);
    assert_eq!(Drive::from_raw(-7), Drive::Rear);
    // Torque from verified power and rpm: 310 kW at 8,700 r/min is about 340 N·m.
    let t = model::engine_torque(310_000.0, 8700.0);
    assert!((t - 340.3).abs() < 0.5, "{t}");
    assert_eq!(model::engine_torque(310_000.0, 0.0), 0.0);
    assert_eq!(model::engine_torque(-5000.0, 6000.0), 0.0);
}

#[test]
fn boost_reads_in_the_late_mfds_unit() {
    // The review states: -2 psi idle, 16 psi on the limiter (RESEARCH.md 12).
    assert!((model::boost_x100kpa(-2.0) + 0.138).abs() < 1e-3);
    assert!((model::boost_x100kpa(16.0) - 1.103).abs() < 1e-3);
    assert_eq!(model::boost_fraction(model::BOOST_MIN), 0.0);
    assert_eq!(model::boost_fraction(model::BOOST_MAX), 1.0);
    assert!(
        (model::boost_fraction(0.0) - 0.294).abs() < 1e-3,
        "the zero line a quarter in"
    );
}

#[test]
fn the_history_holds_thirty_seconds_and_keeps_its_peaks() {
    let mut h = History::default();
    assert!(h.is_empty());
    h.update(0.2, 0.0);
    assert_eq!(h.len(), 1);
    // 40 s at 60 fps: the ring holds the last 600 samples (30 s at 20 Hz).
    for i in 0..2400 {
        let v = if i == 2390 { 0.9 } else { 0.3 };
        h.update(v, 1.0 / 60.0);
    }
    assert_eq!(h.len(), model::HISTORY_LEN);
    // A one-sample spike survives the graph's grouping.
    let newest = (0..3).filter_map(|b| h.bucket_max(b, 4)).fold(0.0, f32::max);
    assert!((newest - 0.9).abs() < 1e-6, "{newest}");
    assert!(h.bucket_max(model::HISTORY_LEN, 4).is_none());
    h.clear();
    assert!(h.is_empty());
}

#[test]
fn options_read_the_osd_keys_and_ignore_nonsense() {
    let mut cfg = AppConfig::default();
    assert_eq!(Options::from_config(&cfg), Options::default());
    cfg.extra.insert("SkylineR34MfdPreset".into(), "NismoBlack".into());
    cfg.extra.insert("SkylineR34MfdNeedle".into(), "#00FF00".into());
    cfg.extra.insert("SkylineR34MfdFace".into(), "not a colour".into());
    cfg.extra.insert("SkylineR34MfdRedBoost".into(), serde_json::json!(0.8));
    cfg.extra.insert("SkylineR34MfdRedTorque".into(), "250".into());
    cfg.extra.insert("SkylineR34MfdPage".into(), "history".into());
    cfg.extra.insert("SkylineR34MfdGraph".into(), "g".into());
    let o = Options::from_config(&cfg);
    assert_eq!(o.preset, Preset::NismoBlack);
    assert!(o.needle.is_some());
    assert!(o.face.is_none());
    assert!((o.red_boost - 0.8).abs() < 1e-6);
    assert_eq!(o.red_torque, 100.0);
    assert_eq!((o.page, o.graph), (Page::History, GraphSource::GLong));
}

#[test]
fn print_and_faces_keep_their_levels_in_every_preset() {
    let tokens = fh6_kit::Tokens::default();
    let pal = Palette::family(&tokens, "classicAnalog");
    let look = |preset: Preset, face: Option<&str>| {
        let face = face.and_then(model::parse_hex);
        Look::new(
            &Options {
                preset,
                face,
                ..Options::default()
            },
            &pal,
        )
    };
    for preset in [
        Preset::StockNight,
        Preset::StockDay,
        Preset::NismoBlack,
        Preset::NismoWhite,
    ] {
        // Each preset on its own face, on a white one and on a black one the driver picks.
        for face in [None, Some("#FFFFFF"), Some("#000000")] {
            let look = look(preset, face);
            assert!(look.face.luminance() <= PAPER + 1e-3, "{preset:?} {face:?} face");
            assert!(look.print.luminance() <= PRINT + 1e-3, "{preset:?} {face:?} print");
            assert!(look.red_print.luminance() <= RED_PRINT + 1e-3);
            assert!(look.logo.luminance() <= STATIC + 1e-3);
            let (a, b) = (look.face.luminance() + 0.05, look.print.luminance() + 0.05);
            assert!(
                a.max(b) / a.min(b) >= 4.5,
                "{preset:?} {face:?}: print and face {a} {b}"
            );
            // What is live is brighter than what is printed.
            assert!(look.lcd.luminance() > look.print.luminance());
        }
    }
    assert!(look(Preset::NismoWhite, None).paper && !look(Preset::StockNight, None).paper);
    let hw = Hardware::new();
    for c in [
        hw.hair,
        hw.hair_dim,
        hw.legend,
        hw.mfd_ring,
        hw.mfd_hub,
        hw.peak_top,
        hw.led_off,
    ] {
        assert!(c.luminance() <= STATIC + 1e-3);
    }
}

#[test]
fn numbers_format_without_allocating_and_without_minus_zero() {
    assert_eq!(model::fixed(0.375, 2).as_str(), "0.38");
    assert_eq!(model::fixed(-0.001, 2).as_str(), "0.00");
    assert_eq!(model::fixed(42.0, 1).as_str(), "42.0");
    assert_eq!(model::fixed(f32::NAN, 0).as_str(), "0");
    assert!(model::parse_hex("#E0213A").is_some());
    assert!(model::parse_hex("E0213A").is_some());
    assert!(model::parse_hex("#E0213").is_none());
    assert!(model::parse_hex("#ZZ213A").is_none());
}

#[test]
fn an_upshift_is_told_from_a_downshift() {
    assert!(gear_rank(Gear::from_raw(5)) > gear_rank(Gear::from_raw(4)));
    assert!(gear_rank(Gear::Neutral) > gear_rank(Gear::Reverse));
    assert!(gear_rank(Gear::from_raw(10)) > gear_rank(Gear::from_raw(9)));
}

/// What flashes on the limiter, and the lamp that stands steady from the shift point on. In top gear
/// only the first may show.
fn limiter_lights(dash: &SkylineR34Mfd, _: &Palette) -> Vec<Option<Color>> {
    if dash.sig.no_shift_cue {
        vec![dash.mark()]
    } else {
        vec![dash.mark(), dash.rev_led()]
    }
}

#[test]
fn the_mark_follows_the_drivers_limiter_style() {
    let theme = fh6_core::ClusterTheme::SkylineR34Mfd;
    crate::no_gpu::assert_follows_the_limiter_style(theme, SkylineR34Mfd::new, limiter_lights);
    crate::no_gpu::assert_holds_through_a_bounce(theme, SkylineR34Mfd::new, limiter_lights);
}

#[test]
fn the_shift_is_steady_and_only_the_mark_flashes_on_the_limiter() {
    use crate::review::{HELD_LIMITER_FRAMES, HELD_SHIFT_FRAMES};
    let seen = over_the_held_pull(|d| (d.rev, d.mark().is_some()));
    for (i, (rev, mark)) in seen.iter().enumerate() {
        let i = i as u32;
        if HELD_SHIFT_FRAMES.contains(&i) {
            assert!(
                rev.shift && rev.framed() && !rev.limiter && !mark,
                "shift frame {i}: {rev:?}"
            );
            assert_eq!(rev.band, 1.0);
        }
        if HELD_LIMITER_FRAMES.contains(&i) {
            assert!(rev.shift && rev.limiter && !rev.framed(), "limiter frame {i}: {rev:?}");
            assert_eq!(rev.band, 1.0);
        }
        assert!(!mark || rev.limiter, "frame {i}: the mark is lit without the limiter");
    }
    let on = &seen[HELD_LIMITER_FRAMES.start as usize..HELD_LIMITER_FRAMES.end as usize];
    assert!(on[0].1, "lit on the limiter's first frame");
    assert!(on.iter().any(|(_, mark)| !mark), "and it flashes");
    // Once the upshift has the revs down, a frame later, everything lets go together.
    let (after, mark) = seen[HELD_LIMITER_FRAMES.end as usize + 1];
    assert!(!after.shift && !after.limiter && !mark && after.band < 1.0, "{after:?}");
}

/// The rev look of a car whose limiter is at 8,700 r/min and whose shift point the driver set to
/// `share` of it, after each frame of `revs`.
fn rev_looks(share: f32, revs: impl Iterator<Item = f32>) -> Vec<RevLook> {
    use fh6_kit::cluster::{LIMITER_IN_PCT, LIMITER_OUT_PCT};
    let limiter_rpm = 8700.0;
    let mut seen = Vec::new();
    let make = |setup: &mut Setup<'_>| {
        let mut dash = SkylineR34Mfd::new(setup);
        let mut on = false;
        for (i, rpm) in revs.enumerate() {
            on = rpm >= limiter_rpm * if on { LIMITER_OUT_PCT } else { LIMITER_IN_PCT };
            let sig = Signals {
                rpm,
                limiter_rpm,
                // The host never lets the shift point stand past the limiter's own threshold.
                shift_rpm: limiter_rpm * share.min(LIMITER_IN_PCT),
                on_limiter: on,
                limiter_held: on,
                ..Signals::default()
            };
            dash.update_rev(&sig, rpm, LimiterStyle::Strobe, 1.0 / 60.0, i as f32 / 60.0);
            seen.push(dash.rev);
        }
        dash
    };
    let theme = fh6_core::ClusterTheme::SkylineR34Mfd;
    crate::no_gpu::drive_held(theme, make, LimiterStyle::Strobe, |_, _, _| {});
    seen
}

#[test]
fn the_shift_comes_first_at_every_shift_point_and_never_turns_into_the_limiter() {
    for share in [0.80, 0.97, 1.0] {
        let climb = rev_looks(share, (0..=74).map(|i| 5000.0 + 50.0 * i as f32));
        let shift = climb.iter().position(|r| r.shift);
        let limiter = climb.iter().position(|r| r.limiter);
        assert!(shift.is_some() && limiter.is_some(), "{share}: {shift:?}, {limiter:?}");
        assert!(
            shift <= limiter,
            "{share}: the shift at {shift:?}, the limiter at {limiter:?}"
        );
        assert!(
            climb.iter().all(|r| r.shift || !r.limiter),
            "{share}: a limiter without a shift"
        );
        if share < 0.98 {
            // Two seconds half-way between the shift point and the limiter.
            let hold = rev_looks(share, std::iter::repeat_n(8700.0 * 0.5 * (share + 0.985), 120));
            for (i, r) in hold.iter().enumerate() {
                assert!(
                    r.shift && !r.limiter && r.mark == 0.0 && r.band == 1.0,
                    "{share}, frame {i}: {r:?}"
                );
            }
        }
    }
}

#[test]
fn the_bow_and_the_lamp_stay_through_a_bounce_and_top_gear_shows_no_shift() {
    use crate::review::REVS_BOUNCE_PHASES;
    let mut top = 0;
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::SkylineR34Mfd,
        SkylineR34Mfd::new,
        LimiterStyle::Strobe,
        |i, d, _| {
            let bounces = |p: &&crate::review::RevsPhase| p.name.contains("bounce") && (p.start..p.end).contains(&i);
            if d.sig.no_shift_cue {
                top += 1;
                assert!(
                    !d.rev.shift && !d.rev.framed() && d.rev.band == 0.0,
                    "top gear, frame {i}: {:?}",
                    d.rev
                );
                assert!(d.rev_led().is_none(), "top gear, frame {i}: the lamp is lit");
            }
            if REVS_BOUNCE_PHASES.iter().find(bounces).is_some() {
                assert!(d.rev.limiter, "bounce frame {i}: {:?}", d.rev);
                assert!(d.rev.shift != d.sig.no_shift_cue, "bounce frame {i}: {:?}", d.rev);
            }
        },
    );
    assert!(top > 10, "the sequence reaches the top gear");
}

#[test]
fn the_red_ticks_come_up_with_the_revs() {
    let seen = over_the_held_pull(|d| {
        (
            d.sig.rpm / d.sig.shift_rpm.max(1.0),
            d.rev.band,
            (d.red_from(), d.sig.shift_rpm),
        )
    });
    for (share, band, (from, shift)) in seen {
        assert_eq!(from, Some(shift), "red before the shift point");
        if share < 0.75 {
            assert_eq!(band, 0.0, "at {share}");
        }
        assert!((0.0..=1.0).contains(&band));
    }
}

/// Drives the held review pull (a climb, the shift point, the limiter, an upshift, a climb) and
/// returns what `read` found after every frame.
fn over_the_held_pull<T>(read: impl Fn(&SkylineR34Mfd) -> T) -> Vec<T> {
    let mut seen = Vec::new();
    crate::no_gpu::drive_held(
        fh6_core::ClusterTheme::SkylineR34Mfd,
        SkylineR34Mfd::new,
        fh6_core::LimiterStyle::Strobe,
        |_, dash, _| seen.push(read(dash)),
    );
    seen
}

#[test]
fn the_needle_never_moves_past_the_engine() {
    let mut runs = vec![over_the_held_pull(|d| (d.needle.value(), d.sig.rpm))];
    let mut bounce = Vec::new();
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::SkylineR34Mfd,
        SkylineR34Mfd::new,
        fh6_core::LimiterStyle::Strobe,
        |_, d, _| bounce.push((d.needle.value(), d.sig.rpm)),
    );
    runs.push(bounce);
    for frames in runs {
        for (i, pair) in frames.windows(2).enumerate() {
            let ((before, _), (now, rpm)) = (pair[0], pair[1]);
            let (lo, hi) = (before.min(rpm) - 0.5, before.max(rpm) + 0.5);
            assert!(
                (lo..=hi).contains(&now),
                "frame {}: the needle went from {before} to {now}, the engine runs at {rpm}",
                i + 1
            );
        }
    }
}

#[test]
fn the_needle_rests_on_the_limiter_and_lets_go_on_the_upshift() {
    use crate::review::HELD_LIMITER_FRAMES;
    let seen = over_the_held_pull(|d| d.needle.value());
    let end = HELD_LIMITER_FRAMES.end as usize;
    let resting = &seen[HELD_LIMITER_FRAMES.start as usize + 3..end];
    let (lo, hi) = resting
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    assert!(hi - lo < 1.0, "the needle shakes over {} r/min on the limiter", hi - lo);
    // The revs are down at 6,900 on the third frame after the upshift; the needle follows at once.
    assert!(seen[end + 5] < 7100.0, "still at {} after the upshift", seen[end + 5]);
}

#[test]
fn the_gear_stands_whole_on_its_own_frame() {
    let seen = over_the_held_pull(|d| (d.gear, d.sig.gear));
    assert!(seen.iter().all(|(shown, sent)| shown == sent));
    assert!(seen.windows(2).any(|w| w[0].0 != w[1].0), "the pull has a gear change");
}

#[test]
fn the_housing_follows_the_osds_switch() {
    let mut cfg = AppConfig::default();
    assert!(
        housing::shown(&cfg, ClusterTheme::SkylineR34Mfd),
        "on until the driver turns it off"
    );
    housing::set(&mut cfg, ClusterTheme::SkylineR34Mfd, false);
    assert!(!housing::shown(&cfg, ClusterTheme::SkylineR34Mfd));
}

#[test]
fn torque_load_is_a_share_of_what_the_car_can_give() {
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let mut load = model::TorqueLoad::default();
    // Just got in, at a cruise: the pedal tells the load.
    assert!(near(load.update(168.0, 0.42), 42.0));
    assert!(near(load.update(20.0, 0.05), 5.0));
    assert!(near(load.update(-30.0, 0.0), 0.0));
    // A pull: from now on the car's own most counts, on any throttle.
    assert!(near(load.update(300.0, 1.0), 100.0));
    assert!(near(load.update(400.0, 0.95), 100.0));
    assert!(near(load.update(300.0, 1.0), 75.0));
    assert!(near(load.update(100.0, 0.4), 25.0));
    assert!(near(load.update(500.0, 0.8), 100.0));
    assert!(near(load.update(100.0, 0.4), 20.0));
    assert!(near(load.update(f32::NAN, f32::INFINITY), 0.0));
}

#[test]
fn the_torque_row_is_never_red_unless_the_driver_sets_a_mark() {
    let red = over_the_held_pull(|d| d.rows[2].mark.is_some() || d.rows[2].over);
    assert_eq!(red.iter().position(|r| *r), None, "red on that frame");
    let mut cfg = AppConfig::default();
    cfg.extra.insert("SkylineR34MfdRedTorque".into(), "90".into());
    assert_eq!(Options::from_config(&cfg).torque_mark(), Some(0.9));
}

#[test]
fn a_figure_changes_at_most_five_times_a_second() {
    let seen = over_the_held_pull(|d| [d.g_shown, d.rows[0].shown, d.rows[1].shown, d.rows[2].shown]);
    for (k, name) in ["G", "boost", "throttle", "torque"].iter().enumerate() {
        let changes: Vec<usize> = (1..seen.len()).filter(|&i| seen[i][k] != seen[i - 1][k]).collect();
        assert!(!changes.is_empty(), "the {name} figure never moves");
        assert!(
            changes.windows(2).all(|w| w[1] - w[0] >= 12),
            "the {name} figure changes on frames {changes:?}"
        );
    }
}
