//! Vernier Loupe's unit tests: the maths row of `CATALOG.md` ("Real geometry and maths"), the
//! zone table against the envelopes, the loupe's field and the learned band. No GPU.
use super::*;
use fh6_kit::optics::{aplanatic_depth, contact_fold_radius, contact_image_radius, contact_magnification, Dispersion};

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
    // The lit line meets a tape tick: line i sits at (VERNIER_ZERO + 0.9 i) divisions from the
    // index, and the tape's ticks at (k − f) divisions, f the tape's tenths past a tick.
    for tens in 0..10_u32 {
        let tape = 3000.0 + tens as f32 * 10.0;
        let f = (tape % TICK_RPM) / TICK_RPM;
        let i = vernier_line(tape) as f32;
        let at = VERNIER_ZERO + 0.9 * i + f;
        assert!((at - at.round()).abs() < 1e-4, "line {i} at {f}: {at}");
    }
    // Hostile input reads 0.
    assert_eq!(vernier_line(f32::NAN), 0);
    assert_eq!(reading_value(f32::INFINITY), 0);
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
        // The print fills less of the image than the fold.
        assert!(FIELD_SHARE < fold);
    }
}

#[test]
fn the_reading_is_never_clipped_from_rest_to_the_aplanatic_swell() {
    // The orch-reviewers' (c): the v1 loupe cut its reading at ×3.13. The whole four-digit
    // reading and the vernier stay inside the field (`FIELD_SHARE` of the image) at every
    // magnification the loupe takes, in both views, and the reading reads large.
    let n = n();
    for g in VIEWS {
        let k = g.print_k();
        // At rest the print is drawn at its full size; over the swell it shrinks only as far as
        // the traced field needs, so the reading still reads at most of its size at ×n².
        assert_eq!(print_scale(g, LOUPE_M, n), 1.0);
        let swell = print_scale(g, n * n * 0.9999, n);
        assert!(swell >= 0.45, "the reading shrinks to {swell} at the swell");
        for m in [LOUPE_M, 2.8, 3.0, n * n * 0.9999] {
            let field = field_radius(g.loupe_r, m, n);
            // The traced field is never wider than the paraxial one near the fold.
            assert!(field <= g.loupe_r * FIELD_SHARE / m * 1.03 + 1.0, "{field} at m {m}");
            for corner in print_corners() {
                let d = (corner * k * print_scale(g, m, n)).length();
                assert!(d <= field + 1e-3, "{corner:?} at {d} past the field {field} at m {m}");
            }
        }
        // Seen at rest the reading is at least cap 50 px, the dash's second largest figure.
        assert!(READ_CAP * k * LOUPE_M >= 50.0, "{}", READ_CAP * k * LOUPE_M);
        // The detail plane holds the whole loupe at four texels a pixel within the kit's cap.
        assert!(g.plane_rect().width() * DETAIL_DENSITY <= 2048.0);
    }
}

#[test]
fn every_zone_stays_inside_its_view_envelope() {
    let t = Tokens::default();
    let label_cap = (t.type_scale.unit * 1.2).max(MIN_CAP).max(G_LABEL_CAP);
    for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
        let inside = |r: Rect, what: &str| {
            assert!(env.contains(r.min) && env.contains(r.max), "{what} {r:?} in {env:?}");
        };
        let ring = g.ring_r() + g.ring_w * LIMITER_WIDEN * 0.5 + KEYLINE;
        inside(
            Rect::from_center_size(g.loupe, Vec2::splat(ring * 2.0)),
            "ring of light",
        );
        inside(g.plane_rect(), "detail plane");
        inside(g.speed_rect(), "speed slab");
        inside(g.prism_rect(), "gear prism");
        inside(g.g_rect(), "G zone");
        inside(g.g_label(label_cap), "G label");
        inside(g.logo_zone(), "logo zone");
        // The G-lens at its reach, with its warning ring.
        let reach = g.g_reach();
        let lens = g.g_r + SLIP_RING_GAP + 8.0;
        inside(
            Rect::from_center_size(g.g_zone, (reach + Vec2::splat(lens)) * 2.0),
            "G-lens at its reach",
        );
    }
    // The hood's black keyline round the logo's and the "G"'s glyphs (panel item 28).
    let env = t.layout.hood_envelope;
    for rect in [HOOD.logo_zone(), HOOD.g_label(label_cap)] {
        let k = Vec2::splat(GLYPH_KEYLINE);
        let r = Rect::from_points(rect.min - k, rect.max + k);
        assert!(
            env.contains(r.min) && env.contains(r.max),
            "hood backing {r:?} in {env:?}"
        );
    }
}

/// The shortest distance from `c` to a rect.
fn distance_to(c: Vec2, r: Rect) -> f32 {
    let q = vec2(c.x.clamp(r.min.x, r.max.x), c.y.clamp(r.min.y, r.max.y));
    (q - c).length()
}

#[test]
fn the_pieces_never_touch() {
    for g in VIEWS {
        let ring_out = g.ring_r() + g.ring_w * LIMITER_WIDEN * 0.5;
        // The ring stands off the loupe's rim.
        assert!(
            g.ring_r() - g.ring_w * LIMITER_WIDEN * 0.5 - g.loupe_r >= 5.0,
            "ring and loupe"
        );
        // The slab and the prism clear the ring of light.
        for (r, what) in [(g.speed_rect(), "slab"), (g.prism_rect(), "prism")] {
            assert!(distance_to(g.loupe, r) - ring_out >= 12.0, "{what} and ring");
        }
        // The G zone (with the lens at its reach and its ring) clears the slab; the logo clears
        // the prism.
        let lens_right = g.g_zone.x + g.g_reach().x + g.g_r + SLIP_RING_GAP + 8.0;
        assert!(g.speed_rect().min.x - lens_right >= 12.0, "G-lens and slab");
        assert!(g.logo_zone().min.x - g.prism_rect().max.x >= 40.0, "logo and prism");
    }
}

#[test]
fn the_gear_sits_on_the_prism_flat_top() {
    // The glyph's box (Saira Condensed digits about 0.58 cap wide; a two-character gear drawn at
    // 0.72 cap and about 1.1 of that wide) lies inside the prism's flat top, off its facets.
    for g in VIEWS {
        let prism = Piece::chamfer(g.prism_rect(), PRISM_CUT * g.gear_r);
        let facet = PRISM_FACET * g.gear_r;
        for (cap, width) in [
            (g.gear_cap, 0.58 * g.gear_cap),
            (g.gear_cap * 0.72, 1.1 * g.gear_cap * 0.72),
        ] {
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    let corner = g.gear + vec2(sx * width * 0.5, sy * cap * 0.5);
                    let d = prism.outline.distance(corner);
                    // Clear of the facet by more than its refraction shifts the glyph (the v2
                    // render showed the glyph's top and bottom rows as bars on the facets).
                    assert!(
                        d <= -facet - 10.0,
                        "{cap} px glyph corner {corner:?} at {d}, facet {facet}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_speed_sits_on_the_slab_flat_top() {
    // The figure, its unit and the mph tape sit on the flat top, off the bevel all round, and
    // the figure stands clear of the tape's index.
    for g in VIEWS {
        let h = SLAB_H * g.speed_r;
        let flat_half = h * 0.5 - h * SLAB_BEVEL;
        let digits_top = -0.12 * h - g.speed_cap * 0.5;
        let digits_bottom = -0.12 * h + g.speed_cap * 0.5;
        assert!(
            -digits_top <= flat_half,
            "digits {digits_top} past the flat {flat_half}"
        );
        let k = g.speed_r / COCKPIT.speed_r;
        let tape_y = h * 0.5 - MPH_TAPE_UP * h;
        let index_top = tape_y - 22.0 * k;
        let index_bottom = tape_y + 4.0 * k;
        assert!(index_bottom <= flat_half, "index {index_bottom} past {flat_half}");
        assert!(index_top - digits_bottom >= 6.0, "digits and index");
        assert!(
            tape_y - MAJOR_LEN * k - digits_bottom >= 6.0,
            "digits and the tape's majors"
        );
        // Three tabular cells (about 0.89 cap each), the gap and the unit (three bold condensed
        // capitals with the label tracking, at most 0.75 of its cap each).
        let unit_cap = (g.speed_cap * UNIT_SHARE).max(MIN_CAP);
        let text = 3.0 * 0.89 * g.speed_cap + 0.12 * g.speed_cap + 3.0 * 0.75 * unit_cap;
        let flat_w = SLAB_W * g.speed_r - 2.0 * h * SLAB_BEVEL;
        assert!(text <= flat_w, "{text} px on a flat of {flat_w}");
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
fn on_the_limiter_the_reading_holds_still() {
    // The review sequence's limiter bounces 8690 / 8640 every frame (review.rs).
    let max = 8700.0;
    let mut held = 8500.0;
    let mut seen = Vec::new();
    for k in 0..12 {
        let raw = if k % 2 == 0 { 8690.0 } else { 8640.0 };
        held = held_rpm(held, raw, max, true);
        seen.push(held);
    }
    assert!(seen.windows(2).all(|w| w[0] == w[1]), "{seen:?}");
    assert!(seen.iter().all(|v| *v <= max));
    assert_eq!(reading_value(held), 8690);
    // A bounce wider than any fixed band (the 30 Hz flash: a hold that let go on each fall
    // stepped every frame) still holds still, at a sample, while the latch holds.
    let mut held = 8500.0;
    let mut seen = Vec::new();
    for k in 0..12 {
        let raw = if k % 2 == 0 { 8700.0 } else { 8420.0 };
        held = held_rpm(held, raw, max, true);
        seen.push(held);
    }
    assert!(seen.iter().all(|v| *v == 8700.0), "{seen:?}");
    // Off the latch the loupe reads the packet exactly.
    assert_eq!(held_rpm(8700.0, 8420.0, max, false), 8420.0);
    assert_eq!(held_rpm(5000.0, 5237.0, max, false), 5237.0);
    assert_eq!(vernier_line(5237.0), 4);
    assert!(held_rpm(1.0, f32::NAN, max, true).is_finite());
}

#[test]
fn the_tape_follows_a_pull_exactly_and_whips_back_without_overshoot() {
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
    // An upshift: the rpm falls 2400 at once; the tape whips back and never passes the data.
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
fn the_parts_that_never_change_stay_under_the_static_cap() {
    // Labels, units, the scale ticks, the lattice: at most 20% relative luminance on black
    // (tokens motion.idle.staticLumaMaxPct), the labels still 4.5:1 against black (WCAG 1.4.3)
    // and the ticks at least 2.5:1 (orch-reviewers' spot check: scale ticks count as static
    // print). The light is dimmed, not the coverage, so what the OLED shows is the luminance as
    // it is.
    let t = Tokens::default();
    let pal = Palette::family(&t, "liquidGlass");
    let ink = pal.roles.ink;
    for (luma, place, floor) in [(STATIC_LUMA, "labels", 4.5), (SCALE_LUMA, "scale", 2.5)] {
        let dim = dim_to(ink, luma);
        assert_eq!(dim.a, ink.a, "{place}: the coverage is kept");
        let seen = dim.luminance() * dim.a.clamp(0.0, 1.0);
        assert!(seen <= luma + 1e-4 && seen <= 0.2, "{place}: luminance {seen}");
        let contrast = (seen + 0.05) / 0.05;
        assert!(contrast >= floor, "{place}: contrast {contrast}");
    }
    // The speed's index is a dim primary under the static cap.
    let index = dim_to(pal.primary, INDEX_LUMA);
    assert!(index.luminance() * index.a <= 0.2);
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
    let palette = Palette::family(&t, "liquidGlass");
    let mut lights = ShiftLights::new(2);
    let mut smoother = fh6_kit::SignalSmoother::new();
    let mut carriage = Spring::new(t.springs.ribbon, 0.0);
    let mut whipping = false;
    let mut held = 0.0;
    let mut whipped = false;
    let mut limiter = Vec::new();
    for i in 0..SEQUENCE_FRAMES {
        let sig = smoother.update(&sequence_frame(i), &config, &t, SEQUENCE_DT);
        let at = i as f32 * SEQUENCE_DT;
        let hr = t.rev_stages.hysteresis_rpm;
        lights.update_split(&sig, sig.on_limiter, hr, &palette, at, SEQUENCE_DT, false);
        let hold = sig.on_limiter || lights.over_shift();
        held = if i == 0 {
            sig.rpm.clamp(0.0, sig.max_rpm)
        } else {
            held_rpm(held, sig.rpm, sig.max_rpm, hold)
        };
        step_carriage(&mut carriage, &mut whipping, held, SEQUENCE_DT);
        let c = carriage.value();
        assert!(c <= LIMITER_RPM, "frame {i}: tape {c} past the limiter");
        if whipping {
            whipped = true;
            assert!(c >= held, "frame {i}: the whip passed the data ({c} < {held})");
        } else {
            assert_eq!(c, held, "frame {i}: tape off the data");
        }
        if !hold {
            assert_eq!(
                held, sig.rpm,
                "frame {i}: held off the shift lamp and the limiter latch"
            );
        }
        if (32..42).contains(&i) {
            limiter.push((reading_value(held), vernier_line(c)));
        }
    }
    assert!(whipped, "the upshift's fall never whipped");
    assert!(limiter.windows(2).all(|w| w[0] == w[1]), "{limiter:?}");
}

#[test]
fn the_reading_and_the_vernier_read_one_value() {
    // At every whole rpm from idle to the limiter, held steady: the reading is the rpm to the
    // nearest 10 and the vernier's lit line is its tens (sign-off F3, TASK item 3).
    let max = 8700.0;
    let mut held = 800.0;
    let mut rpm = 800.0_f32;
    while rpm <= max {
        for _ in 0..3 {
            held = held_rpm(held, rpm, max, false);
        }
        let reading = reading_value(held);
        assert_eq!(reading, ((held / 10.0).round() as i64) * 10, "at {rpm}");
        assert_eq!(vernier_line(held) as i64, reading / 10 % 10, "at {rpm}");
        rpm += 1.0;
    }
}

#[test]
fn the_ring_holds_the_shift_steady_and_strobes_only_on_the_limiter() {
    // The rev limiter in the ring (Lead · Design's ruling, 2026-12-09) fed the review sequence
    // as the overlay feeds it: under the shift rpm the ring is not in the shift state; from the
    // shift rpm until the limiter latch it shows the steady lamp every frame (no strobe, no
    // dark frame); it goes dark only on the limiter, and the strobe there starts lit.
    use crate::review::{sequence_frame, SEQUENCE_DT, SEQUENCE_FRAMES};
    let t = Tokens::default();
    let config = fh6_core::AppConfig::default();
    let palette = Palette::family(&t, "liquidGlass");
    let mut smoother = fh6_kit::SignalSmoother::new();
    let mut lights = ShiftLights::new(2);
    let (mut dark, mut was_limiter) = (0, false);
    for i in 0..SEQUENCE_FRAMES {
        let sig = smoother.update(&sequence_frame(i), &config, &t, SEQUENCE_DT);
        let at = i as f32 * SEQUENCE_DT;
        lights.update_split(
            &sig,
            sig.on_limiter,
            t.rev_stages.hysteresis_rpm,
            &palette,
            at,
            SEQUENCE_DT,
            false,
        );
        let lit = lights.color_of(0, &palette);
        if sig.on_limiter {
            assert!(lights.over_shift(), "frame {i}: the limiter implies the shift");
            if !was_limiter {
                assert_eq!(lit, Some(palette.shift_lamp()), "frame {i}: the strobe starts lit");
            }
            dark += usize::from(lit.is_none());
        } else if lights.over_shift() {
            assert_eq!(lit, Some(palette.shift_lamp()), "frame {i}: the shift is steady");
        } else {
            assert!(
                sig.rpm < sig.shift_rpm,
                "frame {i}: over the shift rpm with the ring unlit"
            );
        }
        was_limiter = sig.on_limiter;
    }
    assert!(dark > 0, "the limiter never strobed");
}

#[test]
fn at_every_osd_shift_point_the_limiter_implies_the_shift_and_never_comes_first() {
    // RL6: at the OSD's shift points 0.80, 0.97 and 1.00 the ring's shift state is on whenever
    // the limiter latch is, and it never comes on after the limiter, through the held review
    // sequence (pull, held under the limiter, the limiter, the upshift, the pull in 5th).
    use crate::review::{held_sequence_frame, HELD_SEQUENCE_FRAMES, LIMITER_RPM, SEQUENCE_DT};
    let t = Tokens::default();
    let palette = Palette::family(&t, "liquidGlass");
    for pct in [0.80, 0.97, 1.00] {
        let config = fh6_core::AppConfig {
            shift_point_pct: Some(pct),
            ..fh6_core::AppConfig::default()
        };
        let mut smoother = fh6_kit::SignalSmoother::new();
        let mut lights = ShiftLights::new(2);
        let (mut first_shift, mut first_limiter) = (None, None);
        for i in 0..HELD_SEQUENCE_FRAMES {
            let sig = smoother.update(&held_sequence_frame(i, LIMITER_RPM), &config, &t, SEQUENCE_DT);
            let at = i as f32 * SEQUENCE_DT;
            lights.update_split(
                &sig,
                sig.on_limiter,
                t.rev_stages.hysteresis_rpm,
                &palette,
                at,
                SEQUENCE_DT,
                false,
            );
            if sig.on_limiter {
                assert!(
                    lights.over_shift(),
                    "pct {pct}, frame {i}: the limiter without the shift"
                );
                first_limiter.get_or_insert(i);
            }
            if lights.over_shift() {
                first_shift.get_or_insert(i);
            }
        }
        let (shift, limiter) = (first_shift.unwrap_or(u32::MAX), first_limiter.unwrap_or(u32::MAX));
        assert!(limiter < u32::MAX, "pct {pct}: the sequence never reached the limiter");
        assert!(
            shift <= limiter,
            "pct {pct}: the shift at {shift} after the limiter at {limiter}"
        );
    }
}

#[test]
fn at_every_limiter_the_red_zone_runs_from_the_shift_to_the_limiter_and_the_print_holds() {
    // RL15 and RL16: for limiters from 4,500 to above 20,000 rpm the ring's red zone starts at
    // the shift rpm the shared signals give and ends at the limiter (never at a rounded end), the
    // ring fills to 1 exactly at the limiter, and the reading at the limiter keeps its place and
    // width inside the loupe's field, set large enough to read.
    let t = Tokens::default();
    let n = n();
    for limiter in [
        4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 20500.0, 24000.0,
    ] {
        let shift = fh6_kit::cluster::effective_shift_rpm(limiter, t.rev_stages.shift_pct);
        let (from, to) = red_zone(shift, limiter).unwrap_or((f32::NAN, f32::NAN));
        assert!((from * limiter - shift).abs() < 0.5, "{limiter}: red zone from {from}");
        assert!(from > 0.5 && from < 1.0, "{limiter}: red zone from {from}");
        assert_eq!(to, 1.0, "{limiter}: red zone to {to}");
        assert_eq!(ring_fraction(limiter, limiter), 1.0);
        assert!(ring_fraction(shift, limiter) < 1.0, "{limiter}");
        let value = reading_value(limiter);
        let cells = f32::from(reading_cells(value));
        // The reading's width never passes the four-cell width the field is sized for.
        assert!(
            cells * reading_cap(value) <= 4.0 * READ_CAP + 1e-3,
            "{limiter}: {cells} cells"
        );
        assert!(
            value.to_string().len() as f32 <= cells,
            "{limiter}: {value} in {cells} cells"
        );
        for g in VIEWS {
            let seen = reading_cap(value) * g.print_k() * LOUPE_M;
            assert!(seen >= 40.0, "{limiter}: the reading seen at cap {seen}");
        }
    }
    // The tape's 100 rpm spacing, seen at the swell (×n²), never closes under 8 px (it does not
    // depend on the limiter, so it is checked once per view).
    for g in VIEWS {
        let m = n * n * 0.9999;
        assert!(DIV * g.print_k() * print_scale(g, m, n) * m >= 8.0);
    }
    // No shift rpm, no red zone.
    assert_eq!(red_zone(0.0, 8700.0), None);
    assert_eq!(red_zone(f32::NAN, 8700.0), None);
}

#[test]
fn closing_the_osd_snaps_to_the_data_with_no_gear_morph_or_glint() {
    // DGM14: while the OSD is open the dash draws the dyno's frames (race off, its own gear and
    // rpm). A resume at any gap, even one frame, snaps: the gear shows the race gear at once with
    // no change, so no upshift glint and no morph from the dyno's gear.
    let dt = 1.0 / 60.0;
    assert!(
        snaps_to_data(false, true, 10.0, 10.0 + dt),
        "a one-frame resume must snap"
    );
    assert!(snaps_to_data(false, true, 10.0, 10.0 + 5.0));
    assert!(
        !snaps_to_data(true, true, 10.0, 10.0 + dt),
        "a running race does not snap"
    );
    assert!(
        snaps_to_data(true, true, 10.0, 10.0 + REAPPEAR_S + dt),
        "a hidden gap snaps"
    );
    assert!(!snaps_to_data(true, true, 10.0, f32::NAN));
    let t = Tokens::default();
    let mut gear = HeroGear::new(&t);
    gear.update_on_limiter(Gear::Forward(2), false, dt);
    gear.update_on_limiter(Gear::Forward(2), false, 1.0);
    // The dyno showed 2nd; the race is in 5th. The snap (as `update` does) then the frame's update.
    gear.snap(Gear::Forward(5));
    gear.update_on_limiter(Gear::Forward(5), false, dt);
    assert_eq!(gear.gear(), Gear::Forward(5));
    assert!(
        gear.since_change() > 0.0,
        "the snap is not a change: no glint, no morph"
    );
    assert!(!gear.was_upshift());
}

#[test]
fn through_the_held_shift_and_the_limiter_the_reading_stands_still() {
    // Panel item 18: the held review sequence wobbles 8,470 / 8,530 under the steady shift lamp
    // (frames 12–41) and bounces off the limiter (45–71). With the hold of `update` (the lamp or
    // the latch) the reading, the vernier and the tape stand still in each window after its
    // first frame, and nothing is shown that the data did not reach.
    use crate::review::{
        held_sequence_frame, HELD_LIMITER_FRAMES, HELD_SEQUENCE_FRAMES, HELD_SHIFT_FRAMES, LIMITER_RPM,
    };
    let t = Tokens::default();
    let config = fh6_core::AppConfig::default();
    let palette = Palette::family(&t, "liquidGlass");
    let dt = 1.0 / 60.0;
    let mut smoother = fh6_kit::SignalSmoother::new();
    let mut lights = ShiftLights::new(2);
    let mut carriage = Spring::new(t.springs.ribbon, 0.0);
    let mut whipping = false;
    let mut held = 0.0;
    let mut peak = 0.0_f32;
    let (mut shift, mut limiter) = (Vec::new(), Vec::new());
    for i in 0..HELD_SEQUENCE_FRAMES {
        let sig = smoother.update(&held_sequence_frame(i, LIMITER_RPM), &config, &t, dt);
        lights.update_split(
            &sig,
            sig.on_limiter,
            t.rev_stages.hysteresis_rpm,
            &palette,
            i as f32 * dt,
            dt,
            false,
        );
        let hold = sig.on_limiter || lights.over_shift();
        held = if i == 0 {
            sig.rpm.clamp(0.0, sig.max_rpm)
        } else {
            held_rpm(held, sig.rpm, sig.max_rpm, hold)
        };
        step_carriage(&mut carriage, &mut whipping, held, dt);
        peak = peak.max(sig.rpm);
        assert!(held <= peak, "frame {i}: the reading {held} ran past the data {peak}");
        let shown = (reading_value(held), vernier_line(held), carriage.value().to_bits());
        if (HELD_SHIFT_FRAMES.start + 1..HELD_SHIFT_FRAMES.end).contains(&i) {
            assert!(lights.over_shift(), "frame {i}: the held shift is under the lamp");
            shift.push(shown);
        }
        if (HELD_LIMITER_FRAMES.start + 1..HELD_LIMITER_FRAMES.end).contains(&i) {
            limiter.push(shown);
        }
    }
    assert!(shift.windows(2).all(|w| w[0] == w[1]), "held shift: {shift:?}");
    assert!(limiter.windows(2).all(|w| w[0] == w[1]), "limiter: {limiter:?}");
}

#[test]
fn the_lap_shortens_on_the_ring_and_never_reaches_past_its_start() {
    // Panel item 12: the comet keeps full ink and shrinks instead of greying, inside the arc.
    let sweep = deg(RING_ARC_DEG.1);
    let tail = deg(LAP_TAIL_DEG);
    let mut last = f32::MAX;
    for s in 0..=20 {
        let k = s as f32 / 20.0;
        let (head, len) = lap_span(k, sweep, tail);
        assert!(head - len >= -1e-6, "k {k}: the tail reaches before the ring's start");
        assert!(head <= sweep + 1e-6);
        if k > 0.5 {
            assert!(len <= last + 1e-6, "k {k}: the comet grew");
        }
        last = len;
    }
    assert_eq!(lap_span(1.0, sweep, tail).1, 0.0);
    assert!(lap_span(f32::NAN, sweep, tail).1.is_finite());
}

#[test]
fn the_gear_echo_is_a_discrete_cue_with_one_pulse() {
    // Panel items 13 and 14: the echo is full on the threshold frame and off on the frame of the
    // gear change (no ramp in, no linger on the new gear); and `draw_with` is the only pulse.
    let dt = 1.0 / 60.0;
    let mut cue = LimiterCue::new();
    cue.update(true, ECHO_RAMP_S, dt);
    assert_eq!(cue.level(), 1.0, "on in the threshold frame");
    cue.update(false, ECHO_RAMP_S, dt);
    assert_eq!(cue.level(), 0.0, "off in the frame of the change");
    let t = Tokens::default();
    let mut gear = HeroGear::new(&t);
    gear.snap(Gear::Forward(4));
    for _ in 0..90 {
        gear.update_on_limiter(Gear::Forward(4), true, dt);
    }
    let lamp = Palette::family(&t, "liquidGlass").shift_lamp();
    let once = gear.pulsed(lamp.fade(0.35));
    let twice = gear.pulsed(gear.pulsed(lamp).fade(0.35));
    assert!(gear.pulse() > 0.0, "the pulse runs after 0.5 s on the limiter");
    assert!(once.a > twice.a, "a second pulse would dim the echo again");
}

#[test]
fn reduced_flash_breathes_the_ring_by_light_not_alpha() {
    // Panel item 22 (OOP1): the ring's lamp keeps the lamp's coverage and carries the breath as
    // intensity, so the OLED pixel dims instead of turning see-through.
    let t = Tokens::default();
    let pal = Palette::family(&t, "liquidGlass");
    let full = pal.shift_lamp();
    let faded = full.fade(0.4);
    let breath = faded.a / full.a.max(1e-6);
    let lamp = full.intensity(breath);
    assert_eq!(lamp.a, full.a);
    assert!((lamp.r - faded.r).abs() < 1e-6 && (lamp.g - faded.g).abs() < 1e-6);
}

#[test]
fn with_no_shift_point_the_loupe_does_not_swell() {
    let n = n();
    for rpm in [0.0, 800.0, 7000.0, 9000.0] {
        assert_eq!(loupe_magnification(rpm, 0.0, n), LOUPE_M, "{rpm}");
        assert_eq!(loupe_magnification(rpm, f32::NAN, n), LOUPE_M, "{rpm}");
        assert_eq!(loupe_magnification(rpm, SWELL_RPM, n), LOUPE_M, "{rpm}");
    }
    assert!((loupe_magnification(7500.0, 7500.0, n) - n * n).abs() < 1e-4);
}

#[test]
fn the_detail_plane_stays_inside_the_kit_cap_at_every_user_scale() {
    for g in VIEWS {
        let w = g.plane_rect().width();
        assert_eq!(detail_density(w, 1.0), DETAIL_DENSITY);
        for scale in [0.6, 1.0, 1.25, 1.4, 2.0] {
            let d = detail_density(w, scale);
            assert!(w * scale * d < DETAIL_TEXELS, "{scale}: {d}");
            // Still sharper than one texel per screen pixel at the swell up to 1.4.
            if scale <= 1.4 {
                assert!(d >= n() * n(), "{scale}: {d}");
            }
        }
        assert_eq!(detail_density(w, f32::NAN), DETAIL_DENSITY);
    }
}
