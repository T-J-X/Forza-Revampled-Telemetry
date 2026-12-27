//! The dash's behaviour without a GPU: the strip's rev-limiter phases on several shift and
//! limiter pairs (RL15 carried to code), the live scale, the mode setting and the fold's
//! triggers. The fold's maths is tested in `fold.rs`, the sprite weights in `hardware.rs`.
use super::*;

fn signals(rpm: f32, shift: f32, limiter: f32) -> Signals {
    Signals {
        race_on: true,
        rpm,
        shift_rpm: shift,
        limiter_rpm: limiter,
        max_rpm: limiter,
        on_limiter: rpm >= fh6_kit::LIMITER_IN_PCT * limiter,
        ..Signals::default()
    }
}

#[test]
fn the_strip_phases_follow_the_live_shift_and_limiter_on_several_cars() {
    // (shift, limiter): the review 720S, a low-revving diesel-like pair, a 9k V12, a high-rev
    // flat six with the shift close to the cut (but under the limiter latch's 0.985).
    for (shift, lim) in [(8439.0, 8700.0), (4200.0, 4600.0), (8900.0, 9500.0), (8800.0, 9000.0)] {
        assert_eq!(phase_of(&signals(0.9 * shift, shift, lim), true), Phase::Below);
        assert_eq!(phase_of(&signals(shift, shift, lim), true), Phase::Shift);
        assert_eq!(phase_of(&signals(lim, shift, lim), true), Phase::LimOn);
        assert_eq!(phase_of(&signals(lim, shift, lim), false), Phase::LimOff);
        // The red sector starts at the live shift rpm, never at a scale numeral.
        let top = scale_top(lim);
        assert!(top >= lim && top - lim < 1000.0 + 1e-3, "top {top} for {lim}");
    }
}

#[test]
fn no_shift_cue_shows_only_the_limiter() {
    let mut s = signals(8500.0, 8439.0, 8700.0);
    s.no_shift_cue = true;
    s.on_limiter = false;
    assert_eq!(phase_of(&s, true), Phase::Below);
    s.on_limiter = true;
    assert_eq!(phase_of(&s, true), Phase::LimOn);
}

#[test]
fn the_scale_top_rounds_the_limiter_up_and_falls_back_to_nine_thousand() {
    assert_eq!(scale_top(8700.0), 9000.0);
    assert_eq!(scale_top(9000.0), 9000.0);
    assert_eq!(scale_top(6500.0), 7000.0);
    assert_eq!(scale_top(0.0), 9000.0);
    assert_eq!(scale_top(f32::NAN), 9000.0);
    assert_eq!(scale_top(1500.0), 4000.0);
}

#[test]
fn the_mode_comes_from_config_extra_and_defaults_to_full() {
    let mut cfg = AppConfig::default();
    assert_eq!(Mode::from_config(&cfg), Mode::Full);
    cfg.extra.insert(MODE_KEY.into(), "Slim".into());
    assert_eq!(Mode::from_config(&cfg), Mode::Slim);
    cfg.extra.insert(MODE_KEY.into(), "full".into());
    assert_eq!(Mode::from_config(&cfg), Mode::Full);
    cfg.extra.insert(MODE_KEY.into(), 3.into());
    assert_eq!(Mode::from_config(&cfg), Mode::Full);
}

#[test]
fn the_welcome_unfold_plays_once_on_the_first_race_start_and_never_on_unpause() {
    let welcomed = AtomicBool::new(false);
    let dt = 1.0 / 60.0;
    let mut f = Folder::new();
    // Built in the menus: waits folded.
    f.update(false, Mode::Full, &welcomed, dt);
    assert!(f.fold.position() < 1e-6 && !f.fold.moving());
    // race_on 0 -> 1: unfolds.
    f.update(true, Mode::Full, &welcomed, dt);
    assert!(f.fold.opening());
    for _ in 0..120 {
        f.update(true, Mode::Full, &welcomed, dt);
    }
    assert!(!f.fold.moving() && (f.fold.position() - 1.0).abs() < 1e-6);
    // Pause and unpause: nothing moves.
    f.update(false, Mode::Full, &welcomed, dt);
    f.update(true, Mode::Full, &welcomed, dt);
    assert!(!f.fold.moving());
    // A second cluster in the same launch (a view change mid-race) shows the display open.
    let mut g = Folder::new();
    g.update(true, Mode::Full, &welcomed, dt);
    assert!(!g.fold.moving() && (g.fold.position() - 1.0).abs() < 1e-6);
}

#[test]
fn preview_shows_the_selected_face_without_spending_the_first_race_welcome() {
    let dt = 1.0 / 60.0;
    let welcomed = AtomicBool::new(false);
    let mut f = Folder::new();
    for _ in 0..45 {
        f.update(false, Mode::Full, &welcomed, dt);
        let preview = f.displayed(true);
        assert!(!preview.moving() && (preview.position() - 1.0).abs() < 1e-6);
        assert!(f.displayed(false).position() < 1e-6);
    }
    assert!(!welcomed.load(Ordering::Relaxed));
    f.update(true, Mode::Full, &welcomed, dt);
    assert!(f.displayed(false).opening());
    assert!(welcomed.load(Ordering::Relaxed));
}

#[test]
fn preview_respects_slim_mode_and_leaves_the_live_fold_alone() {
    let welcomed = AtomicBool::new(true);
    let mut f = Folder::new();
    f.update(true, Mode::Full, &welcomed, 0.016);
    f.update(false, Mode::Slim, &welcomed, 0.016);
    let live = f.fold;
    assert!(live.moving());
    assert!(f.displayed(true).position() < 1e-6);
    assert!(!f.displayed(true).moving());
    assert_eq!(f.displayed(false), live);
}

#[test]
fn the_driver_setting_folds_and_unfolds_and_reverses_mid_move() {
    let welcomed = AtomicBool::new(true);
    let dt = 1.0 / 60.0;
    let mut f = Folder::new();
    f.update(true, Mode::Full, &welcomed, dt);
    assert!(!f.fold.moving());
    f.update(true, Mode::Slim, &welcomed, dt);
    assert!(f.fold.moving());
    for _ in 0..12 {
        f.update(true, Mode::Slim, &welcomed, dt);
    }
    let mid = f.fold.position();
    assert!(mid > 0.0 && mid < 1.0);
    // Back to full mid-move: starts from where it is.
    f.update(true, Mode::Full, &welcomed, 0.0);
    assert!((f.fold.position() - mid).abs() < 1e-4);
    for _ in 0..120 {
        f.update(true, Mode::Full, &welcomed, dt);
    }
    assert!((f.fold.position() - 1.0).abs() < 1e-6 && !f.fold.moving());
    // A cluster built in slim mode stays folded.
    let mut g = Folder::new();
    g.update(true, Mode::Slim, &welcomed, dt);
    assert!(g.fold.position() < 1e-6 && !g.fold.moving());
}

#[test]
fn the_cockpit_envelope_scales_the_band_down_and_the_hood_draws_it_one_to_one() {
    let hood = Rect::from_xywh(-880.0, -200.0, 1760.0, 400.0);
    assert_eq!(fit(hood), (1.0, Vec2::ZERO));
    let cockpit = Rect::from_xywh(-720.0, -280.0, 1440.0, 560.0);
    let (k, off) = fit(cockpit);
    assert!((k - 1440.0 / 1760.0).abs() < 1e-5);
    assert!(off.x.abs() < 1e-3 && off.y.abs() < 1e-3);
}

#[test]
fn a_limiter_dip_holds_the_look_but_only_the_strobe_goes_dark() {
    let mut s = signals(8100.0, 8439.0, 8700.0);
    s.limiter_held = true;
    s.limiter_peak_rpm = 8680.0;
    assert_eq!(phase_of(&s, false), Phase::LimOff);
    assert_eq!(phase_of(&s, true), Phase::LimOn);
    assert!(!s.limiter_light_on(LimiterStyle::Strobe));
    assert!(s.limiter_light_on(LimiterStyle::Breath));
    assert!(s.limiter_light_on(LimiterStyle::Steady));
    s.limiter_held = false;
    assert_eq!(phase_of(&s, false), Phase::Below);
}

#[test]
fn the_live_shift_and_hold_cross_together_on_every_screen() {
    use super::readout::Stage;
    use fh6_kit::{effective_shift_rpm, LimiterHold, LimiterLatch, LIMITER_IN_PCT};

    for cut in [4500., 7000., 7050., 8700., 9500., 12000., 18000., 22500., 32000.] {
        for pct in [0.80, 0.97, 1.] {
            let shift = effective_shift_rpm(cut, pct);
            let enter = LIMITER_IN_PCT * cut;
            assert!(shift <= enter);
            let mut latch = LimiterLatch::default();
            let mut hold = LimiterHold::default();
            let mut sample = |rpm: f32, changed: bool| {
                let mut s = signals(rpm, shift, cut);
                s.on_limiter = latch.update(rpm, cut);
                s.limiter_held = hold.update(s.on_limiter, changed, 1. / 60.);
                s
            };
            let before = sample(shift - 1., false);
            assert_eq!(phase_of(&before, true), Phase::Below);
            let approach = Stage::from_signals(&before);
            assert_eq!(approach.fill[2], 0.);
            assert!(!approach.white_gear);

            // With the OSD at 100% both transitions land on the same
            // sample. No synthetic frame of earlier shift is inserted.
            if shift < enter {
                for frame in 0..=120 {
                    let rpm = if frame == 0 { shift } else { (shift + enter) * 0.5 };
                    let s = sample(rpm, false);
                    assert!(!s.on_limiter && !s.limiter_held);
                    assert_eq!(phase_of(&s, frame % 2 == 0), Phase::Shift);
                    let light = Stage::from_signals(&s);
                    assert_eq!(light.fill, [1.; 3]);
                    assert_eq!(light.gain, 1.);
                    assert!(light.white_gear);
                }
            }
            let first = sample(enter, false);
            assert!(first.on_limiter && first.limiter_held);
            assert_eq!(phase_of(&first, true), Phase::LimOn);
            assert_eq!(phase_of(&first, false), Phase::LimOff);
            let held = Stage::from_signals(&first);
            assert_eq!(held.fill, [1.; 3]);
            assert_eq!(held.gain, 0.6);
            assert!(held.white_gear);
            let mut dip = sample(cut * 0.92, false);
            dip.limiter_peak_rpm = enter;
            assert!(!dip.on_limiter && dip.limiter_held);
            assert_eq!(Stage::from_signals(&dip), held);
            let upshift = sample(cut * 0.62, true);
            assert_eq!(phase_of(&upshift, true), Phase::Below);
            let released = Stage::from_signals(&upshift);
            assert!(!released.white_gear);
            assert_eq!(released.gain, 1.);
            assert_eq!(released.fill[2], 0.);
        }
    }
}
