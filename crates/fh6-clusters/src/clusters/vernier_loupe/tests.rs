//! Vernier Loupe's unit tests: the maths row of `CATALOG.md` ("Real geometry and maths"), the
//! zone table against the envelopes, the clear zones and the learned band. No GPU.
use super::*;
use fh6_kit::optics::{
    aplanatic_depth, contact_fold_radius, contact_image_radius, contact_magnification, moving_lens_image_velocity,
    Dispersion,
};

const VIEWS: [&Geom; 2] = [&COCKPIT, &HOOD];

/// A stand-in profile for a magnification the law cannot give (never reached by these tests).
const FLAT: Profile = Profile {
    thickness: 1.0,
    bevel: 1.0,
    base: 0.0,
    exponent: 2.0,
};

/// The sapphire index the catalog row uses (n_d, the green channel's within 0.003).
fn n() -> f32 {
    Dispersion::SAPPHIRE.primaries()[1]
}

#[test]
fn the_maths_row_holds_for_sapphire() {
    // CATALOG.md: for n = 1.7682, t / R = 1 gives m = 1.7682, the aplanatic point gives n².
    let nd = 1.7682_f32;
    let m1 = contact_magnification(nd, 1.0, 1.0).unwrap_or(0.0);
    assert!((m1 - 1.7682).abs() < 1e-4, "{m1}");
    let ma = contact_magnification(nd, aplanatic_depth(nd, 1.0), 1.0).unwrap_or(0.0);
    assert!((ma - 3.1265).abs() < 1e-3, "{ma}");
    // RESEARCH.md §4: t / R = 1.3811 gives the Cyclops's ×2.5.
    let m25 = contact_magnification(nd, 1.3811, 1.0).unwrap_or(0.0);
    assert!((m25 - 2.5).abs() < 2e-3, "{m25}");
}

#[test]
fn ten_divisions_over_nine_read_to_ten_rpm() {
    // Least count = main division ÷ N = 100 ÷ 10.
    for tens in 0..10_u32 {
        let rpm = 5200.0 + tens as f32 * 10.0;
        assert_eq!(vernier_line(rpm), tens, "{rpm}");
    }
    // The coincident line is where the vernier meets a main tick: index + i · 0.9 s = k · s.
    let s = 1.0;
    for tens in 0..10_u32 {
        let f = tens as f32 / 10.0;
        let i = vernier_line(1000.0 + f * 100.0) as f32;
        let meet = f * s + i * 0.9 * s;
        assert!((meet - meet.round()).abs() < 1e-4, "line {i} at {f}");
    }
}

#[test]
fn the_loupe_rests_at_the_cyclops_power_and_swells_to_the_aplanatic_point() {
    let n = n();
    let shift = 8439.0;
    assert!((loupe_magnification(5000.0, shift, n) - 2.5).abs() < 1e-6);
    assert!((loupe_magnification(shift - SWELL_RPM, shift, n) - 2.5).abs() < 1e-6);
    assert!((loupe_magnification(shift, shift, n) - n * n).abs() < 1e-4);
    let mut last = 0.0;
    for k in 0..=30 {
        let m = loupe_magnification(shift - SWELL_RPM + k as f32 * 10.0, shift, n);
        assert!(m >= last - 1e-6, "the swell never shrinks");
        last = m;
    }
    // Hostile input stays finite.
    assert!(loupe_magnification(f32::NAN, 0.0, n).is_finite());
}

#[test]
fn at_rest_the_loupe_field_is_even_and_at_the_shift_point_it_folds() {
    let n = n();
    for g in VIEWS {
        let r = g.loupe_r;
        let rest = Profile::magnifier(r, LOUPE_M, n).unwrap_or(FLAT);
        // Radial magnification dr/dx within 2.5% of the centre value out to 0.8 R.
        let x = |at: f32| contact_image_radius(&rest, r, at, n);
        let centre = 0.02 * r / (x(0.02 * r) - x(0.0)).max(1e-6);
        for k in 1..=8 {
            let at = 0.1 * k as f32 * r;
            let h = 0.01 * r;
            let radial = 2.0 * h / (x(at + h) - x(at - h)).max(1e-6);
            assert!((radial / centre - 1.0).abs() < 0.025, "{at} {radial} {centre}");
        }
        assert!(contact_fold_radius(&rest, r, n).is_none(), "no fold at ×2.5");
        let swollen = Profile::magnifier(r, n * n * 0.9999, n).unwrap_or(FLAT);
        let fold = contact_fold_radius(&swollen, r, n).unwrap_or(0.0) / r;
        assert!((0.89..=0.91).contains(&fold), "fold at {fold} R");
    }
}

#[test]
fn the_scale_runs_backwards_through_the_moving_loupe() {
    // optics.md §4: the image of a fixed scale point moves at (1 − m) v.
    assert!((moving_lens_image_velocity(2.5, 100.0) + 150.0).abs() < 1e-4);
    assert!((moving_lens_smear(2.5, -600.0, 1.0 / 60.0) - 15.0).abs() < 1e-3);
}

#[test]
fn every_zone_stays_inside_its_view_envelope() {
    let t = Tokens::default();
    for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
        let inside = |r: Rect, what: &str| {
            assert!(env.contains(r.min) && env.contains(r.max), "{what} {r:?} in {env:?}");
        };
        for i in 0..PODS {
            let c = g.pod_center(i);
            inside(Rect::from_center_size(c, Vec2::splat(g.pod_r * 2.0)), "pod");
        }
        inside(
            Rect::from_xywh(-g.rail_half, g.rail_y - g.ticks[1] - 8.0, 2.0 * g.rail_half, g.ticks[2] + 30.0),
            "rail",
        );
        for x in [-g.rail_half, g.rail_half] {
            let c = vec2(x, g.rail_y + g.loupe_dy);
            inside(Rect::from_center_size(c, Vec2::splat(g.loupe_r * 2.0)), "loupe at an end");
        }
        inside(Rect::from_center_size(g.gear, Vec2::splat(g.gear_r * 2.0)), "gear lens");
        inside(g.speed_rect(), "speed pill");
        inside(g.g_rect(), "G zone");
        inside(g.logo_zone(), "logo zone");
        inside(Rect::from_center_size(g.rpm_at, vec2(240.0, 48.0)), "rpm readout");
    }
}

#[test]
fn the_pieces_never_touch() {
    for g in VIEWS {
        // The loupe passes over the gear lens with air between them.
        let loupe_bottom = g.rail_y + g.loupe_dy + g.loupe_r;
        assert!(g.gear.y - g.gear_r - loupe_bottom > 10.0, "loupe and gear lens");
        // The pods stand clear of the loupe's top.
        assert!(g.rail_y + g.loupe_dy - g.loupe_r - (g.pod_y + g.pod_r) > 10.0, "pods and loupe");
        // The pods at rest stand at least 3 blend lengths apart (blend 0 at rest).
        let pitch = 2.0 * g.pod_half_span / (PODS - 1) as f32;
        assert!(pitch - 2.0 * g.pod_r > 40.0);
        // Side pieces clear the gear lens.
        let speed_right = g.speed.x + g.speed_size.x * 0.5;
        let g_left = g.g_zone.x - g.g_size.x * 0.5;
        assert!(g.gear.x - g.gear_r - speed_right > 40.0 && g_left - (g.gear.x + g.gear_r) > 40.0);
    }
}

/// The largest radius at which a round lens of this profile tilts less than 22°.
fn clear_radius(profile: &Profile, radius: f32) -> f32 {
    (0..(radius as i32))
        .rev()
        .map(|r| r as f32)
        .find(|r| profile.normal(radius - r, vec2(1.0, 0.0)).z >= deg(22.0).cos())
        .unwrap_or(0.0)
}

#[test]
fn the_gear_sits_inside_its_lens_clear_zone() {
    // A face tilted under 22° mirrors the black cone round the viewer, so no studio light
    // crosses the numeral. The glyph's box (Saira Condensed digits about 0.58 cap wide, a
    // two-character gear drawn at 0.72 cap and about 1.1 of that wide) is seen m times larger.
    let n = n();
    for g in VIEWS {
        let profile = Profile::magnifier(g.gear_r, g.gear_m, n).unwrap_or(FLAT);
        let clear = clear_radius(&profile, g.gear_r);
        for (cap, width) in [(g.gear_cap, 0.58 * g.gear_cap), (g.gear_cap * 0.72, 1.1 * g.gear_cap * 0.72)] {
            let corner = vec2(width * 0.5, cap * 0.5).length() * g.gear_m;
            assert!(corner <= clear, "{cap} px glyph corner {corner} beyond the clear {clear}");
        }
    }
}

#[test]
fn the_g_lens_magnifies_more_under_load() {
    let n = n();
    for g in VIEWS {
        let rest = Profile::magnifier(g.g_r, G_LENS_M.0, n).unwrap_or(FLAT);
        let load = Profile::magnifier(g.g_r, G_LENS_M.1, n).unwrap_or(FLAT);
        assert!(load.thickness > rest.thickness);
        let m = |p: &Profile| {
            let h = 0.02 * g.g_r;
            h / contact_image_radius(p, g.g_r, h, n).max(1e-6)
        };
        assert!((m(&rest) - G_LENS_M.0).abs() < 0.03, "{}", m(&rest));
        assert!((m(&load) - G_LENS_M.1).abs() < 0.06, "{}", m(&load));
    }
}

#[test]
fn the_band_learns_peak_torque_below_peak_power() {
    let mut band = Band::new();
    let mut sig = Signals {
        max_rpm: 8000.0,
        idle_rpm: 800.0,
        throttle: 1.0,
        car_ordinal: 7,
        ..Signals::default()
    };
    // A curve whose torque peaks at 4400 rpm; its power peaks where the curve says, found
    // here from the same samples.
    let (mut best_t, mut best_p) = ((0.0_f32, 0.0_f32), (0.0_f32, 0.0_f32));
    for k in 0..=720 {
        let rpm = 800.0 + k as f32 * 10.0;
        sig.rpm = rpm;
        let torque = 500.0 - ((rpm - 4400.0) / 2000.0).powi(2) * 220.0;
        let mut power = torque * rpm * TAU / 60.0;
        if rpm > 6600.0 {
            power *= 1.0 - (rpm - 6600.0) / 3000.0;
        }
        let t_used = if rpm > 6600.0 { power * 60.0 / (TAU * rpm) } else { torque };
        if t_used > best_t.1 {
            best_t = (rpm, t_used);
        }
        if power > best_p.1 {
            best_p = (rpm, power);
        }
        band.update(&sig, power, t_used);
    }
    let (t, p) = band.learned.unwrap_or((0.0, 0.0));
    // Within one bin (8000 / 48 = 167 rpm) of the true peaks.
    let bin = 8000.0 / BAND_BINS as f32;
    assert!((t - best_t.0).abs() <= bin, "torque peak {t} against {}", best_t.0);
    assert!((p - best_p.0).abs() <= bin, "power peak {p} against {}", best_p.0);
    assert!((best_t.0 - 4400.0).abs() < 20.0);
    // A part-throttle frame teaches nothing, and a new car forgets the band.
    sig.throttle = 0.3;
    band.update(&sig, 1.0e6, 0.0);
    assert!(band.learned.is_some());
    sig.car_ordinal = 8;
    band.update(&sig, 0.0, 0.0);
    assert!(band.learned.is_none());
}

#[test]
fn the_slip_steps_hold_on_a_threshold() {
    let mut s = SlipState { step: 0 };
    s.update(1.0, SLIP_STEPS);
    assert_eq!(s.step, 1);
    s.update(0.95, SLIP_STEPS);
    assert_eq!(s.step, 1, "within 10% below the step it holds");
    s.update(0.8, SLIP_STEPS);
    assert_eq!(s.step, 0);
    s.update(f32::NAN, SLIP_STEPS);
    assert_eq!(s.step, 0);
    s.update(2.0, SLIP_STEPS);
    assert_eq!(s.step, 2);
}

#[test]
fn the_rail_maps_zero_to_max_and_survives_odd_cars() {
    for g in VIEWS {
        assert!((g.rail_x(0.0, 8000.0) + g.rail_half).abs() < 1e-4);
        assert!((g.rail_x(8000.0, 8000.0) - g.rail_half).abs() < 1e-4);
        for max in [0.0, 1.0, 4500.0, 20_000.0, f32::NAN] {
            assert!(g.rail_x(5000.0, max).is_finite());
            assert!(g.division(max).is_finite());
        }
    }
}
