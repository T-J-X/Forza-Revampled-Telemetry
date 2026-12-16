//! The dash's maths and states without a GPU: the rev states on the shared signals (rev-limiter
//! RL2, RL4 to RL10, RL17), the options and the filter's legibility floor. The dyno, glyph and
//! zone tests live beside their modules.
use super::*;

const DT: f32 = 1.0 / 60.0;
const HYST: f32 = 120.0;
const START: f32 = 0.70;

fn step(l: &mut Lamps, rpm: f32, shift: f32, limiter: bool, t: f32) {
    l.update(rpm, shift, limiter, true, HYST, START, t, DT, false);
}

#[test]
fn four_rev_states_are_four_pictures() {
    let shift = 8439.0;
    let mut l = Lamps::new();
    step(&mut l, 900.0, shift, false, 0.0);
    let rest = (0..geom::LAMPS).map(|k| l.lamp(k).0).sum::<f32>();
    assert_eq!(rest, 0.0, "rest: every lamp dark");
    step(&mut l, 7000.0, shift, false, 0.1);
    let lit = (0..geom::LAMPS).filter(|&k| l.lamp(k).0 > 0.0).count();
    assert!(lit > 0 && lit < geom::LAMPS, "build-up: some lamps, {lit}");
    assert!(!l.lamp(5).1 || lit == geom::LAMPS);
    step(&mut l, 8500.0, shift, false, 0.2);
    assert!(
        (0..geom::LAMPS).all(|k| l.lamp(k) == (1.0, true)),
        "shift: all lamps steady red"
    );
    step(&mut l, 8690.0, shift, true, 0.3);
    assert!((0..geom::LAMPS).all(|k| l.lamp(k).1), "limiter: all lamps red");
}

#[test]
fn the_shift_state_is_steady_and_never_strobes() {
    // RL5, RL7: held between the shift and the limiter for 2 s, nothing strobes.
    let mut l = Lamps::new();
    for i in 0..120 {
        step(&mut l, 8500.0, 8439.0, false, i as f32 * DT);
        assert!((0..geom::LAMPS).all(|k| l.lamp(k).0 == 1.0), "frame {i}");
    }
}

#[test]
fn the_limiter_strobes_at_10_hz_lit_on_its_first_frame() {
    let mut l = Lamps::new();
    step(&mut l, 8500.0, 8439.0, false, 0.0);
    let mut lit = Vec::new();
    for i in 0..30 {
        step(&mut l, 8690.0, 8439.0, true, i as f32 * DT);
        lit.push(l.lamp(5).0 >= 1.0);
    }
    assert!(lit[0], "RL9: the strobe's first frame is lit");
    let changes = lit.windows(2).filter(|w| w[0] != w[1]).count();
    // 10 Hz at 60 fps: a change every 3 frames.
    assert!((8..=11).contains(&changes), "{changes} changes in 0.5 s");
    assert!(lit.iter().any(|on| !on), "the off phase exists");
    assert!(
        (0..geom::LAMPS).all(|k| l.lamp(k).0 >= STROBE_OFF),
        "the off phase keeps the rims"
    );
}

#[test]
fn the_shift_state_releases_120_rpm_under_the_shift_point() {
    // RL10.
    let mut l = Lamps::new();
    step(&mut l, 8500.0, 8439.0, false, 0.0);
    step(&mut l, 8400.0, 8439.0, false, DT);
    assert!(l.over_shift, "within the hysteresis it holds");
    step(&mut l, 8300.0, 8439.0, false, 2.0 * DT);
    assert!(!l.over_shift, "below shift − 120 it releases on the frame");
}

#[test]
fn no_shift_cue_shows_no_shift_state_but_the_limiter() {
    // RL17.
    let mut l = Lamps::new();
    l.update(8500.0, 8439.0, false, false, HYST, START, 0.0, DT, false);
    assert!(!l.over_shift);
    assert!((0..geom::LAMPS).any(|k| l.lamp(k).0 < 1.0));
    l.update(8690.0, 8439.0, true, false, HYST, START, DT, DT, false);
    assert!(l.limiter && l.lamp(5).0 >= 1.0);
}

#[test]
fn reduced_flash_breathes_instead_of_strobing() {
    // RL14.
    let mut l = Lamps::new();
    for i in 0..30 {
        l.update(8690.0, 8439.0, true, true, HYST, START, i as f32 * DT, DT, true);
        assert!(l.on);
        assert!(l.lamp(5).0 > 0.0);
    }
}

#[test]
fn the_limiter_implies_the_shift() {
    // RL6: at an OSD shift point of 1.00 the shared signals clamp the shift under the limiter
    // entry; even an unclamped one cannot put the limiter look before the shift look.
    let mut l = Lamps::new();
    step(&mut l, 8600.0, 8700.0, true, 0.0);
    assert!(l.over_shift && l.limiter);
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
