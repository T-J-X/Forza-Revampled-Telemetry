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
            // Fused on the limiter the bar grows at most the blend's k ln 2 past a pod.
            let half = g.pod_r + FUSE_SMOOTH * core::f32::consts::LN_2;
            inside(Rect::from_center_size(c, Vec2::splat(half * 2.0)), "pod, fused");
        }
        inside(
            Rect::from_xywh(
                -g.rail_half,
                g.rail_y - g.ticks[1] - 8.0,
                2.0 * g.rail_half,
                g.ticks[2] + 30.0,
            ),
            "rail",
        );
        for x in [-g.rail_half, g.rail_half] {
            let c = vec2(x, g.rail_y + g.loupe_dy);
            inside(
                Rect::from_center_size(c, Vec2::splat(g.loupe_r * 2.0)),
                "loupe at an end",
            );
        }
        inside(Rect::from_center_size(g.gear, Vec2::splat(g.gear_r * 2.0)), "gear lens");
        inside(g.speed_rect(), "speed bar");
        inside(g.g_rect(), "G zone");
        inside(g.logo_zone(), "logo zone");
        inside(Rect::from_center_size(g.rpm_at, vec2(240.0, 48.0)), "rpm readout");
    }
    // The hood's legibility backing, with the reach of its soft edges (closing panel: the foot
    // halos reached past the envelope and this test checked only the boxes).
    let env = t.layout.hood_envelope;
    let label_cap = (t.type_scale.unit * 1.2).max(MIN_CAP);
    let mut backing = vec![HOOD
        .halo_band()
        .expand(crate::common::glass_plate::legibility_band_reach(HALO_SIGMA))];
    for rect in HOOD.halo_spots(label_cap) {
        backing.push(crate::common::glass_plate::legibility_halo_extent(rect));
    }
    for i in 0..PODS {
        backing.push(Rect::from_center_size(
            HOOD.pod_center(i),
            Vec2::splat((HOOD.pod_r + POD_KEYLINE) * 2.0),
        ));
    }
    for r in backing {
        assert!(
            env.contains(r.min) && env.contains(r.max),
            "hood backing {r:?} in {env:?}"
        );
    }
    // The foot readouts stand clear of the speed bar and the G zone.
    let rpm = Rect::from_center_size(HOOD.rpm_at, vec2(240.0, 48.0));
    assert!(rpm.min.x > HOOD.g_rect().max.x, "rpm readout and G zone");
    assert!(
        HOOD.logo_zone().max.x < HOOD.speed_rect().min.x,
        "logo zone and speed bar"
    );
}

#[test]
fn the_pieces_never_touch() {
    for g in VIEWS {
        // The loupe passes over the gear lens with air between them.
        let loupe_bottom = g.rail_y + g.loupe_dy + g.loupe_r;
        assert!(g.gear.y - g.gear_r - loupe_bottom > 10.0, "loupe and gear lens");
        // The pods stand clear of the loupe's top.
        assert!(
            g.rail_y + g.loupe_dy - g.loupe_r - (g.pod_y + g.pod_r) > 10.0,
            "pods and loupe"
        );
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
        for (cap, width) in [
            (g.gear_cap, 0.58 * g.gear_cap),
            (g.gear_cap * 0.72, 1.1 * g.gear_cap * 0.72),
        ] {
            let corner = vec2(width * 0.5, cap * 0.5).length() * g.gear_m;
            assert!(
                corner <= clear,
                "{cap} px glyph corner {corner} beyond the clear {clear}"
            );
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
        let t_used = if rpm > 6600.0 {
            power * 60.0 / (TAU * rpm)
        } else {
            torque
        };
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

#[test]
fn the_speed_sits_on_its_bar_flat_top() {
    // The bar's bevel is no wider than its corner, so the outline's mitre lines lie on the flat
    // top and the bevel is one smooth band (no facets). The digits and the unit sit on the flat
    // top, off the bevel all round.
    const { assert!(SPEED_BEVEL <= SPEED_CORNER) };
    for g in VIEWS {
        let h = g.speed_size.y;
        let flat_half = h * 0.5 - h * SPEED_BEVEL;
        assert!(
            g.speed_cap * 0.5 <= flat_half,
            "digits {} past the flat {flat_half}",
            g.speed_cap * 0.5
        );
        // Three tabular cells (about 0.89 cap each), the gap and a 60 px unit.
        let text = 3.0 * 0.89 * g.speed_cap + 0.09 * g.speed_cap + 60.0;
        let flat_w = g.speed_size.x - 2.0 * h * SPEED_BEVEL;
        assert!(text <= flat_w, "{text} px on a flat of {flat_w}");
    }
}

#[test]
fn on_the_limiter_the_loupe_and_its_reading_hold_still() {
    // The review sequence's limiter bounces 8690 / 8640 every frame (review.rs).
    let max = 8700.0;
    let mut held = 8500.0;
    let mut seen = Vec::new();
    for k in 0..12 {
        let raw = if k % 2 == 0 { 8690.0 } else { 8640.0 };
        held = held_rpm(held, raw, max);
        seen.push(held);
    }
    assert!(seen[2..].windows(2).all(|w| w[0] == w[1]), "{seen:?}");
    assert!(seen.iter().all(|v| *v <= max));
    // Below the limiter zone the loupe reads the packet exactly.
    assert_eq!(held_rpm(5000.0, 5237.0, max), 5237.0);
    assert_eq!(vernier_line(5237.0), 4);
    assert!(held_rpm(1.0, f32::NAN, max).is_finite());
}

#[test]
fn the_carriage_follows_a_pull_exactly_and_whips_back_without_overshoot() {
    let t = Tokens::default();
    let mut carriage = Spring::new(t.springs.ribbon, 3000.0);
    let mut whipping = false;
    let dt = 1.0 / 60.0;
    // A pull: on the data every frame, no lead and no lag.
    for k in 0..30 {
        let rpm = 3000.0 + k as f32 * 180.0;
        step_carriage(&mut carriage, &mut whipping, rpm, dt);
        assert_eq!(carriage.value(), rpm);
        assert!(!whipping);
    }
    // An upshift: the rpm falls 2400 at once; the loupe whips back and never passes the data.
    let target = carriage.value() - 2400.0;
    let mut frames = 0;
    loop {
        step_carriage(&mut carriage, &mut whipping, target, dt);
        assert!(
            carriage.value() >= target - 1e-3,
            "past the data at {}",
            carriage.value()
        );
        frames += 1;
        if !whipping || frames > 120 {
            break;
        }
    }
    assert!(frames > 2, "a whip, not a snap");
    assert!(
        !whipping && carriage.value() == target,
        "settled on the data in {frames} frames"
    );
}

#[test]
fn the_vernier_plate_stays_on_the_rail_and_off_the_loupe() {
    for g in VIEWS {
        for max in [4500.0, 7000.0, 8700.0, 12_000.0, 20_000.0] {
            let s = g.division(max);
            for k in 0..=100 {
                let c = g.rail_x(max * k as f32 / 100.0, max);
                let x0 = vernier_start(c, s, g.rail_half, g.loupe_r);
                // The plate clears the lens's footprint.
                assert!(
                    x0 > c + g.loupe_r || x0 + 9.0 * s < c - g.loupe_r,
                    "plate under the loupe at {max} {c}"
                );
                // Where the rail is long enough, the whole plate lies on it.
                if 2.0 * ((g.loupe_r + VERNIER_CLEAR) / s).ceil() * s + 18.0 * s <= 2.0 * g.rail_half {
                    assert!(
                        x0 >= -g.rail_half - 1e-3 && x0 + 9.0 * s <= g.rail_half + 1e-3,
                        "{max} {c} {x0}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_loupe_field_shows_the_micro_print_at_rest() {
    // At ×2.5 the field holds at least two hundreds digits beside the index: the micro print
    // under the rail lies inside it, and its digits read at cap 17.7 px or more (ISO 15008 at 0.9 m).
    for g in VIEWS {
        let rho = field_radius(g.loupe_r, LOUPE_M);
        let dy = (g.rail_y + MICRO_DY) - (g.rail_y + g.loupe_dy);
        let reach = (rho * rho - (dy.abs() + MICRO_CAP * 0.5).powi(2)).max(0.0).sqrt();
        let s = g.division(8700.0);
        assert!(
            2.0 * reach >= s,
            "{} px of micro print against a division of {s}",
            2.0 * reach
        );
    }
}

// Through the loupe at rest the micro print reads at cap 17.7 px or more (ISO 15008 at 0.9 m).
const _: () = assert!(MICRO_CAP * LOUPE_M >= 17.7);

#[test]
fn the_parts_that_never_change_stay_under_the_static_cap() {
    // Labels, units, the rail numerals, the readout's units digit: at most 20% relative
    // luminance on black (tokens motion.idle.staticLumaMaxPct) and still 4.5:1 against black
    // (WCAG 1.4.3). The micro print sits lower still. The light is
    // dimmed, not the coverage, so what the OLED shows is the luminance as it is.
    let t = Tokens::default();
    let pal = Palette::family(&t, "liquidGlass");
    let ink = pal.roles.ink;
    for (luma, place) in [(STATIC_LUMA, "labels"), (MICRO_LUMA, "micro print")] {
        let dim = dim_to(ink, luma);
        assert_eq!(dim.a, ink.a, "{place}: the coverage is kept");
        let seen = dim.luminance() * dim.a.clamp(0.0, 1.0);
        assert!(seen <= luma + 1e-4 && seen <= 0.2, "{place}: luminance {seen}");
    }
    let labels = dim_to(ink, STATIC_LUMA);
    let contrast = (labels.luminance() * labels.a + 0.05) / 0.05;
    assert!(contrast >= 4.5, "labels: contrast {contrast}");
    // It only ever dims: an ink already under the cap is left as it is.
    let low = ink.intensity(0.05);
    assert_eq!(dim_to(low, STATIC_LUMA), low);
}

#[test]
fn through_the_review_sequence_the_reading_never_runs_past_the_data() {
    // The rpm path of `update` (smoothed signals, `held_rpm`, `step_carriage`) fed the review
    // sequence frame by frame as the overlay feeds it: on the data through the pull, never past
    // the limiter, still on the limiter (frames 32–41), and the whip after the upshift falls to
    // the data without passing it. The whole `update` needs a GPU kit; dash_gates drives that.
    use crate::review::{sequence_frame, LIMITER_RPM, SEQUENCE_DT, SEQUENCE_FRAMES};
    let t = Tokens::default();
    let config = fh6_core::AppConfig::default();
    let mut smoother = fh6_kit::SignalSmoother::new();
    let mut carriage = Spring::new(t.springs.ribbon, 0.0);
    let mut whipping = false;
    let mut held = 0.0;
    let mut whipped = false;
    let mut limiter = Vec::new();
    for i in 0..SEQUENCE_FRAMES {
        let sig = smoother.update(&sequence_frame(i), &config, &t, SEQUENCE_DT);
        held = if i == 0 {
            sig.rpm.clamp(0.0, sig.max_rpm)
        } else {
            held_rpm(held, sig.rpm, sig.max_rpm)
        };
        step_carriage(&mut carriage, &mut whipping, held, SEQUENCE_DT);
        let c = carriage.value();
        assert!(c <= LIMITER_RPM, "frame {i}: carriage {c} past the limiter");
        if whipping {
            whipped = true;
            assert!(c >= held, "frame {i}: the whip passed the data ({c} < {held})");
        } else {
            assert_eq!(c, held, "frame {i}: carriage off the data");
        }
        if sig.rpm < LIMITER_RPM - LIMITER_ZONE_RPM {
            assert_eq!(held, sig.rpm, "frame {i}: backlash below the limiter zone");
        }
        if (32..42).contains(&i) {
            limiter.push((c, vernier_line(c)));
        }
    }
    assert!(whipped, "the upshift's fall never whipped");
    assert!(limiter.windows(2).all(|w| w[0] == w[1]), "{limiter:?}");
}

#[test]
fn the_loupe_and_the_readout_read_one_value() {
    // At every whole rpm from idle to the limiter, held steady: the lit main-scale label plus the
    // vernier's coincident line (tens) is the readout's value (sign-off F3, TASK item 3; the
    // closing panel found x95 to x99 read 90 to 100 rpm high when this stepped 10 rpm).
    let max = 8700.0;
    let mut held = 800.0;
    let mut rpm = 800.0_f32;
    while rpm <= max {
        for _ in 0..3 {
            held = held_rpm(held, rpm, max);
        }
        let readout = (held / 10.0).round() * 10.0;
        let line = vernier_line(held);
        let loupe = reading_label(held) as f32 + 10.0 * line as f32;
        assert_eq!(loupe, readout, "at {rpm}: label {} line {line}", reading_label(held));
        rpm += 1.0;
    }
    // On the limiter's bounce the reading holds at the highest sample, inside the samples.
    let mut held = 8500.0;
    for k in 0..12 {
        held = held_rpm(held, if k % 2 == 0 { 8690.0 } else { 8640.0 }, max);
    }
    assert_eq!(held, 8690.0);
    assert_eq!(reading_label(held), 8600);
}

#[test]
fn the_loupe_ticks_stop_short_of_the_micro_print() {
    // A magnified major tick crossed its own label ("1|0" at idle, "7|0" in drift; the 3x
    // tiles of the final build). In both views, from rest to the swell's end, the longest tick
    // ends above the print's cap with air, and the three lengths keep their order.
    let n = n();
    for g in VIEWS {
        for m in [LOUPE_M, 2.8, n * n] {
            let fit = loupe_tick_fit(g, m);
            assert!(fit > 0.3 && fit <= 1.0, "fit {fit} at m {m}");
            let rail = -g.loupe_dy * m;
            let end = rail + g.ticks[2] * m * fit;
            let print_top = (MICRO_DY - g.loupe_dy) * m - MICRO_CAP * m * 0.5;
            assert!(
                end <= print_top - 0.2 * MICRO_CAP * m,
                "tick end {end} vs print top {print_top} at m {m}"
            );
            assert!(g.ticks[0] < g.ticks[1] && g.ticks[1] < g.ticks[2]);
        }
    }
}
