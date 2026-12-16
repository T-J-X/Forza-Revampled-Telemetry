use super::*;

fn sig(rpm: f32, shift: f32, limiter: f32) -> Signals {
    Signals {
        rpm,
        shift_rpm: shift,
        limiter_rpm: limiter,
        on_limiter: rpm >= 0.985 * limiter,
        ..Signals::default()
    }
}

const HYST: f32 = 120.0;
const DT: f32 = 1.0 / 60.0;

#[test]
fn the_frame_tilt_is_the_board_clamp() {
    assert_eq!(tilt_target(0), 0.0);
    assert!((tilt_target(20) - 2.0_f32.to_radians()).abs() < 1e-6);
    assert!((tilt_target(45) - 4.0_f32.to_radians()).abs() < 1e-6);
    assert!((tilt_target(127) - 4.0_f32.to_radians()).abs() < 1e-6);
    assert!((tilt_target(-127) + 4.0_f32.to_radians()).abs() < 1e-6);
}

#[test]
fn the_turned_frame_stays_inside_the_envelope() {
    let [ex, ey, ew, eh] = geom::ENVELOPE;
    // The body's corners and the narrower post's, as the board draws them (with 5 px of rim).
    let (bx, by0, by1) = (W * 0.56 + 5.0, -H * 0.5 - 0.09 * W - 5.0, H * 0.5 + 0.04 * W + 5.0);
    let (px, py) = (W * 0.125 + 5.0, H * 0.5 + 0.07 * W + 5.0);
    // The hub's chord ends, where its segment reaches lowest and widest.
    let (hx, hy) = (geom::HUB_HALF, geom::HUB_BOT);
    let body = [
        [-bx, by0],
        [bx, by0],
        [-bx, by1],
        [bx, by1],
        [-px, py],
        [px, py],
        [-hx, hy],
        [hx, hy],
    ];
    for deg in [-geom::TILT_MAX, geom::TILT_MAX] {
        let (s, co) = deg.to_radians().sin_cos();
        for [x, y] in body {
            let (rx, ry) = (C.x + x * co - y * s, C.y + x * s + y * co);
            assert!(rx > ex && rx < ex + ew && ry > ey && ry < ey + eh, "{rx} {ry}");
        }
    }
}

#[test]
fn the_fallback_hub_runs_from_its_arc_top_to_its_chord() {
    let hub = hub_outline();
    let top = hub.iter().map(|q| q.y - C.y).fold(f32::MAX, f32::min);
    let ends = [hub[0], hub[16]];
    assert!((top - geom::HUB_TOP).abs() < 0.5, "{top}");
    for q in ends {
        assert!((q.y - C.y - geom::HUB_BOT).abs() < 0.5, "{q:?}");
        assert!(((q.x - C.x).abs() - geom::HUB_HALF).abs() < 0.5, "{q:?}");
    }
}

#[test]
fn the_pendulum_hangs_at_45_degrees_at_one_g_and_rests_at_zero() {
    assert_eq!(pendulum_target(0.0), 0.0);
    assert!((pendulum_target(1.0).to_degrees().abs() - 45.0).abs() < 1e-3);
    assert!(pendulum_target(1.0) < 0.0, "a right turn swings the bob left");
    assert!(pendulum_target(50.0).to_degrees().abs() <= PHI_MAX + 1e-3);
}

#[test]
fn twelve_psi_is_083_bar() {
    assert!((12.0 / PSI_PER_BAR - 0.83).abs() < 0.005);
}

#[test]
fn shift_holds_steady_and_only_the_limiter_strobes() {
    let mut r = Revs::default();
    for _ in 0..120 {
        r.update(&sig(8_250.0, 8_200.0, 8_500.0), HYST, DT, false);
        assert!(r.shift && !r.limiter);
        assert_eq!(r.arrow_level(false), 1.0);
        assert_eq!(r.rim_level(), None);
    }
    let (mut on, mut off) = (false, false);
    r.update(&sig(8_500.0, 8_200.0, 8_500.0), HYST, DT, false);
    assert_eq!(r.arrow_level(false), 1.0, "the first limiter frame is lit");
    for _ in 0..30 {
        r.update(&sig(8_500.0, 8_200.0, 8_500.0), HYST, DT, false);
        on |= r.arrow_level(false) > 0.5;
        off |= r.arrow_level(false) < 0.5;
        assert!(r.rim_level().is_some());
    }
    assert!(on && off);
}

#[test]
fn the_shift_releases_with_hysteresis_and_clears_on_an_upshift() {
    let mut r = Revs::default();
    r.update(&sig(8_200.0, 8_200.0, 8_500.0), HYST, DT, false);
    r.update(&sig(8_100.0, 8_200.0, 8_500.0), HYST, DT, false);
    assert!(r.shift);
    r.update(&sig(8_000.0, 8_200.0, 8_500.0), HYST, DT, false);
    assert!(!r.shift && r.since.is_none());
}

#[test]
fn a_car_without_a_shift_cue_shows_none() {
    let mut r = Revs::default();
    let s = Signals {
        no_shift_cue: true,
        ..sig(8_300.0, 8_200.0, 8_500.0)
    };
    r.update(&s, HYST, DT, false);
    assert!(!r.shift);
    assert_eq!(r.arrows, 0.0);
}

#[test]
fn the_zone_follows_the_live_cars_shift_point_at_every_limiter() {
    for limiter in [
        4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 21_000.0,
    ] {
        let mut r = Revs::default();
        r.update(&sig(limiter * 0.5, limiter * 0.93, limiter), HYST, DT, false);
        assert_eq!(r.lit, 5, "{limiter}");
        assert_eq!(r.zone_from, 9, "{limiter}");
        r.update(&sig(limiter, limiter * 0.93, limiter), HYST, DT, false);
        assert_eq!(r.lit, SIDE_CELLS, "{limiter}");
    }
}

#[test]
fn an_unknown_limiter_lights_nothing() {
    let mut r = Revs::default();
    r.update(&sig(3_000.0, 0.0, 0.0), HYST, DT, false);
    assert_eq!((r.lit, r.shift, r.limiter), (0, false, false));
}

#[test]
fn padded_digits_keep_the_leading_zeros() {
    let mut b = [0u8; 5];
    assert_eq!(padded(0, 4, &mut b), "0000");
    assert_eq!(padded(8250, 4, &mut b), "8250");
    assert_eq!(padded(12_345, 4, &mut b), "12345");
    assert_eq!(padded(7, 3, &mut b), "007");
}

#[test]
fn the_rpm_digits_hold_on_the_limiter() {
    let mut out = Readout::default();
    out.update(&sig(8_300.0, 8_200.0, 8_500.0), 0.0, 0.0, DT);
    assert_eq!(out.rpm_shown, 8_300);
    for rpm in [8_500.0, 8_420.0, 8_499.0, 8_380.0] {
        let s = Signals {
            on_limiter: true,
            ..sig(rpm, 8_200.0, 8_500.0)
        };
        out.update(&s, 0.0, 0.0, DT);
        assert_eq!(out.rpm_shown, 8_300, "{rpm}");
    }
    out.update(&sig(7_000.0, 8_200.0, 8_500.0), 0.0, 0.0, DT);
    assert_eq!(out.rpm_shown, 7_000);
}
