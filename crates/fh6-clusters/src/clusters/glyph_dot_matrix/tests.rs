//! The dash's maths and states without a GPU: the rev states on the shared signals (rev-limiter
//! RL2, RL4 to RL10, RL13, RL14, RL17), the options and the filter's legibility floor. The dyno,
//! glyph and zone tests live beside their modules.
use super::*;

const DT: f32 = 1.0 / 60.0;
const HYST: f32 = 120.0;

fn step(r: &mut Revs, rpm: f32, shift: f32, limiter: bool, t: f32) {
    r.update(rpm, shift, limiter, true, HYST, t, DT, false);
}

/// What the bar's rev states show: the red zone steady, and the limiter element's white-hot.
fn picture(r: &Revs) -> (bool, bool) {
    (r.over_shift, r.strobe() > 0.0)
}

#[test]
fn four_rev_states_are_four_pictures() {
    // RL2, RL4: rest and build-up show the fill only (the bar's lit columns, not this state);
    // shift lights the red zone and the rim steady; the limiter adds the white-hot element.
    let shift = 8439.0;
    let mut r = Revs::new();
    step(&mut r, 900.0, shift, false, 0.0);
    assert_eq!(picture(&r), (false, false), "rest");
    step(&mut r, 7000.0, shift, false, 0.1);
    assert_eq!(picture(&r), (false, false), "build-up: the fill alone");
    step(&mut r, 8500.0, shift, false, 0.2);
    assert_eq!(picture(&r), (true, false), "shift: red zone steady, no strobe");
    step(&mut r, 8690.0, shift, true, 0.3);
    assert_eq!(picture(&r), (true, true), "limiter: red zone and the white-hot element");
}

#[test]
fn the_shift_state_is_steady_and_never_strobes() {
    // RL5, RL7: held between the shift and the limiter for 2 s, nothing strobes.
    let mut r = Revs::new();
    for i in 0..120 {
        step(&mut r, 8500.0, 8439.0, false, i as f32 * DT);
        assert_eq!(picture(&r), (true, false), "frame {i}");
        assert!(!r.animating(), "frame {i}: a steady state needs no frames");
    }
}

#[test]
fn the_limiter_strobes_at_10_hz_lit_on_its_first_frame() {
    let mut r = Revs::new();
    step(&mut r, 8500.0, 8439.0, false, 0.0);
    let mut lit = Vec::new();
    for i in 0..30 {
        step(&mut r, 8690.0, 8439.0, true, i as f32 * DT);
        lit.push(r.strobe() >= 1.0);
        assert!(
            r.over_shift,
            "frame {i}: the red zone and the rim stay steady under the strobe"
        );
    }
    assert!(lit[0], "RL9: the strobe's first frame is lit");
    let changes = lit.windows(2).filter(|w| w[0] != w[1]).count();
    // 10 Hz at 60 fps: a change every 3 frames.
    assert!((8..=11).contains(&changes), "{changes} changes in 0.5 s");
    assert!(lit.iter().any(|on| !on), "the off phase exists");
    // Lead · Design R0 (RL4): the off phase is never the shift picture: it shows the ember.
    let mut r = Revs::new();
    let mut embers = 0;
    for i in 0..30 {
        step(&mut r, 8690.0, 8439.0, true, i as f32 * DT);
        assert_ne!(
            r.ember(),
            r.strobe() > 0.0,
            "frame {i}: ember or white-hot, never neither"
        );
        embers += usize::from(r.ember());
    }
    assert!(embers > 0);
    step(&mut r, 8500.0, 8439.0, false, 0.6);
    assert!(!r.ember(), "shift shows no ember");
}

#[test]
fn the_shift_state_releases_120_rpm_under_the_shift_point() {
    // RL10.
    let mut r = Revs::new();
    step(&mut r, 8500.0, 8439.0, false, 0.0);
    step(&mut r, 8400.0, 8439.0, false, DT);
    assert!(r.over_shift, "within the hysteresis it holds");
    step(&mut r, 8300.0, 8439.0, false, 2.0 * DT);
    assert!(!r.over_shift, "below shift − 120 it releases on the frame");
}

#[test]
fn no_shift_cue_shows_no_shift_state_but_the_limiter() {
    // RL17.
    let mut r = Revs::new();
    r.update(8500.0, 8439.0, false, false, HYST, 0.0, DT, false);
    assert_eq!(picture(&r), (false, false));
    r.update(8690.0, 8439.0, true, false, HYST, DT, DT, false);
    assert_eq!(
        picture(&r),
        (false, true),
        "the limiter strobes, the red zone and rim stay dark"
    );
}

#[test]
fn reduced_flash_breathes_instead_of_strobing() {
    // RL14.
    let mut r = Revs::new();
    for i in 0..30 {
        r.update(8690.0, 8439.0, true, true, HYST, i as f32 * DT, DT, true);
        assert!(r.on);
        assert!(r.strobe() > 0.0 && r.strobe() <= 1.0, "frame {i}: {}", r.strobe());
    }
}

#[test]
fn the_limiter_implies_the_shift() {
    // RL6: at an OSD shift point of 1.00 the shared signals clamp the shift under the limiter
    // entry; even an unclamped one cannot put the limiter look before the shift look.
    let mut r = Revs::new();
    step(&mut r, 8600.0, 8700.0, true, 0.0);
    assert!(r.over_shift && r.limiter);
}

#[test]
fn the_white_hot_is_not_a_saturated_red() {
    // RL13: the strobing element is near white in every LED choice.
    let pal = Palette::family(&fh6_kit::Tokens::default(), "modern-digital");
    for led in [Led::Yellow, Led::HeRed, Led::Red, Led::Green, Led::Custom] {
        let w = Color::WHITE.lerp(led.color(&pal), WHITE_HOT_TINT);
        let lo = w.r.min(w.g).min(w.b);
        let hi = w.r.max(w.g).max(w.b);
        assert!(lo > 0.8 * hi, "{led:?}: {w:?}");
    }
}

#[test]
fn options_parse_with_period_defaults() {
    let mut cfg = AppConfig::default();
    let o = Options::from_config(&cfg);
    assert_eq!(o, Options::default());
    assert_eq!((o.led, o.shift_led, o.filter), (Led::Yellow, Led::HeRed, Filter::Grey));
    assert!(o.louvre && !o.ghost && !o.round_dice);
    for (k, v) in [
        ("GlyphDotMatrixLed", "Green"),
        ("GlyphDotMatrixShiftLed", "custom"),
        ("GlyphDotMatrixFilter", "purple"),
        ("GlyphDotMatrixFace", "plum_ceramic"),
        ("GlyphDotMatrixDie", "round"),
        ("GlyphDotMatrixLouvre", "off"),
        ("GlyphDotMatrixGhost", "on"),
    ] {
        cfg.extra.insert(k.into(), v.into());
    }
    let o = Options::from_config(&cfg);
    assert_eq!(o.led, Led::Green);
    assert_eq!(o.shift_led, Led::HeRed, "the shift LED has no custom choice");
    assert_eq!(o.filter, Filter::Purple);
    assert!(o.round_dice && !o.louvre && o.ghost);
    assert!(o.face_tint().r > o.face_tint().g);
}

#[test]
fn every_led_and_filter_keeps_the_dots_legible() {
    let pal = Palette::family(&fh6_kit::Tokens::default(), "modern-digital");
    for led in [Led::Yellow, Led::HeRed, Led::Red, Led::Green, Led::Custom] {
        for f in [Filter::Grey, Filter::Red, Filter::Purple, Filter::Amber, Filter::None] {
            let c = f.pass(led.color(&pal));
            let base = led.color(&pal).luminance();
            assert!(c.luminance() >= 0.69 * base, "{led:?} through {f:?}");
            // 4.5:1 on black for the bar head and the dice, 7:1 for the gear lenses' cores.
            assert!((c.luminance() + 0.05) / 0.05 >= 3.0, "{led:?} {f:?}: {}", c.luminance());
        }
    }
}

#[test]
fn static_ink_sits_under_the_cap() {
    let pal = Palette::family(&fh6_kit::Tokens::default(), "modern-digital");
    let l = static_ink(&pal).luminance();
    assert!((l - STATIC_LUM).abs() < 1e-3 && l <= 0.20, "{l}");
    assert!(lum_to(Color::TRANSPARENT, 0.5).luminance() == 0.0);
}

#[test]
fn the_ember_is_a_luminance_step_not_only_a_hue() {
    // Lead · Design R0 condition (RL19): the ember reads in the luminance-only and CVD views.
    let pal = Palette::family(&fh6_kit::Tokens::default(), "modern-digital");
    for shift in [Led::HeRed, Led::Yellow, Led::Green] {
        let base = shift.color(&pal);
        let white_hot = Color::WHITE.lerp(Led::Yellow.color(&pal), WHITE_HOT_TINT);
        let (body, k) = ember_lens(base, white_hot);
        let ratio = body.intensity(k).luminance() / base.luminance();
        assert!(
            (0.4..=0.6).contains(&ratio),
            "{shift:?}: ember at {ratio} of the lit lens"
        );
    }
}

#[test]
fn the_bar_head_holds_through_a_wobble_at_a_column_edge() {
    // The held sequence wobbles 30 rpm either side of the shift point (RL22); the bar's head
    // must not flicker (V9, RL13: only the limiter element flashes).
    let (idle, limiter) = (800.0, 8700.0);
    let col = |rpm: f32| (rpm - idle) / (limiter - idle) * geom::BAR_COLS as f32;
    // A centre on a column edge, the worst case.
    let edge = idle + 61.5 / geom::BAR_COLS as f32 * (limiter - idle);
    // Pull up to the wobble's top, as the sequence does, then wobble.
    let mut h = Hysteresis::new(0.0, BAR_HYSTERESIS);
    let mut rpm = idle;
    while rpm < edge + 30.0 {
        h.update(col(rpm));
        rpm += 40.0;
    }
    let first = h.update(col(edge + 30.0));
    for i in 0..120 {
        let rpm = edge + if i % 2 == 0 { 30.0 } else { -30.0 };
        assert_eq!(h.update(col(rpm)), first, "frame {i}");
    }
}
