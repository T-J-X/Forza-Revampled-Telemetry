//! S1 dimensions for the v4 cockpit study. S2 gives a pair order on the replica,
//! without defining the car's shift point. The car-aware driver still owns the cue.

use super::{Palette, ShiftLights, Signals, Tokens, ValkyrieLmp1, CORE_PODS, LIMITER_CORE, PODS};
use fh6_core::ClusterTheme;
use fh6_kit::LimiterStyle;

const PITCH: f32 = 68.0;
const OUTER_GAP: f32 = 105.0;
const DIAMETER: f32 = 30.0;
const GLOW: f32 = 6.0;

/// X relative to the screen centre, left to right. The board still has to settle Y
/// and whether the lenses share one smoked window.
fn centres() -> [f32; PODS as usize] {
    let edge = 3.5 * PITCH + OUTER_GAP;
    std::array::from_fn(|i| match i {
        0 => -edge,
        9 => edge,
        _ => (i as f32 - 4.5) * PITCH,
    })
}

#[test]
fn the_two_singles_lead_five_pairs_with_no_light_over_the_next_lens() {
    let x = centres();
    let reach = DIAMETER + 2.0 * GLOW;
    let core = LIMITER_CORE.reach();
    assert!(reach <= 42.0 && core.x <= reach && core.y <= reach);
    assert_eq!(
        x,
        [-343.0, -238.0, -170.0, -102.0, -34.0, 34.0, 102.0, 170.0, 238.0, 343.0]
    );
    assert!(x.windows(2).all(|pair| pair[1] - pair[0] > reach));
    for (&left, &right) in x[..5].iter().zip(x.iter().rev()) {
        assert_eq!(left, -right);
        assert!(right + reach * 0.5 <= 940.0 * 0.5);
    }
    assert_eq!(CORE_PODS.map(|i| x[i]), [-34.0, 34.0]);
}

#[test]
fn the_actual_shift_driver_fills_pairs_outside_in_and_suppresses_the_top_gear_cue() {
    let mut counts = [false; 6];
    let mut saw_top = false;
    let mut saw_limit = false;
    crate::no_gpu::drive_bounce_to_its_end(ClusterTheme::ValkyrieLmp1, ValkyrieLmp1::new, None, |i, dash, pal| {
        let lamps = std::array::from_fn::<_, 10, _>(|n| dash.lamp(n));
        for (left, right) in lamps[..5].iter().zip(lamps.iter().rev()) {
            assert_eq!(left, right, "frame {i}");
        }
        if let Some(red) = dash.limiter_lamps.red(pal) {
            for (n, &lamp) in lamps.iter().enumerate() {
                assert_eq!(lamp, (!CORE_PODS.contains(&n)).then_some(red), "frame {i}, lamp {n}");
            }
            saw_limit |= dash.sig.no_shift_cue;
            return;
        }
        let lit = lamps[..5].iter().take_while(|c| c.is_some()).count();
        assert!(lamps[lit..5].iter().all(Option::is_none), "gap in fill on frame {i}");
        counts[lit] = true;
        if dash.sig.no_shift_cue {
            saw_top = true;
            assert_eq!(lit, 0, "shift cue in top gear on frame {i}");
        }
    });
    assert!(saw_top && saw_limit);
    assert!(counts.into_iter().all(|seen| seen), "pairs seen: {counts:?}");
}

#[test]
fn the_eight_red_lamps_hold_while_only_the_core_pair_can_change_in_a_bounce() {
    for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
        let mut previous = None;
        let mut changed = false;
        let mut held = 0;
        crate::no_gpu::drive_bounce(
            ClusterTheme::ValkyrieLmp1,
            ValkyrieLmp1::new,
            style,
            |frame, dash, pal| {
                if !dash.limiter_lamps.held() {
                    previous = None;
                    return;
                }
                let light = dash.limiter_lamps.light();
                let red = dash.limiter_lamps.red(pal);
                assert!(red.is_some());
                for n in 0..PODS as usize {
                    assert_eq!(
                        dash.lamp(n),
                        if CORE_PODS.contains(&n) { None } else { red },
                        "frame {frame}"
                    );
                }
                if let Some((before, old_red)) = previous {
                    assert_eq!(old_red, red);
                    changed |= before != light;
                }
                previous = Some((light, red));
                held += 1;
            },
        );
        assert!(held > 60);
        assert_eq!(changed, style != LimiterStyle::Steady);
    }
}

#[test]
fn a_fresh_rising_cue_lights_only_the_outer_singles_first() {
    let t = Tokens::default();
    let pal = Palette::family(&t, "raceDash");
    let mut lights = ShiftLights::new(PODS);
    let mut s = Signals {
        shift_rpm: 8500.0,
        ..Signals::default()
    };
    let dt = 1.0 / 60.0;
    for fraction in [0.74, 0.78] {
        s.rpm = fraction * s.shift_rpm;
        lights.update_split(
            &s,
            false,
            t.rev_stages.hysteresis_rpm,
            &pal,
            dt,
            dt,
            LimiterStyle::Steady,
        );
        for i in 0..PODS as usize {
            let first = fraction > 0.75 && (i == 0 || i == 9);
            assert_eq!(lights.color_of(i, &pal).is_some(), first, "fraction {fraction} pod {i}");
        }
    }
}
