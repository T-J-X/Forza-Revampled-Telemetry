//! TASK 5. Raise the packet ceiling by 8% without moving the learned cut.
//! Exercise the flower's own shift, cue and crown outputs on both sides of the upshift.
use super::{Color, Corolla, LimiterStyle, Palette, RevInstrument, Revs, Tokens, VisionPetals, LIMITER_LEVEL};
use crate::review::{revs_car, revs_sequence_frame, REVS_CUT_RPM, REVS_SEQUENCE_FRAMES, REVS_SHIFT_RPM, SEQUENCE_DT};
use fh6_core::AppConfig;
use fh6_kit::{SignalSmoother, Strobe};

fn sequence(packet_max: f32, style: LimiterStyle) -> Vec<Revs> {
    let (car, config, tokens) = (revs_car(), AppConfig::default(), Tokens::default());
    let palette = Palette::family(&tokens, "liquidGlass");
    let lamp = palette.shift_lamp();
    let mut smoother = SignalSmoother::new();
    let mut instrument = RevInstrument::new();
    let mut frames = Vec::with_capacity(REVS_SEQUENCE_FRAMES as usize);
    for i in 0..REVS_SEQUENCE_FRAMES {
        let packet = revs_sequence_frame(i, packet_max);
        let sig = smoother.update_with_revs(&packet, &config, &tokens, &car, SEQUENCE_DT);
        assert_eq!(sig.max_rpm, packet_max);
        assert_eq!((sig.shift_rpm, sig.limiter_rpm), (REVS_SHIFT_RPM, REVS_CUT_RPM));
        let t = i as f32 * SEQUENCE_DT;
        instrument.update(&sig, &palette, tokens.rev_stages.hysteresis_rpm, t, SEQUENCE_DT, style);
        let shown = instrument.shown;

        // Both ramps enter one frame before the named holds. Frame 120 is still on the cut
        // in sixth. Frame 121 drops below the bounce band and ends the hold immediately.
        let onset = match i {
            89..=120 => Some(89),
            161..=191 => Some(161),
            _ => None,
        };
        let top = i >= 120;
        assert_eq!((sig.top_gear, sig.no_shift_cue), (top, top), "gear at {i}");
        assert_eq!(sig.on_limiter, onset.is_some(), "cut at {i}");
        assert_eq!(sig.limiter_held, onset.is_some(), "hold at {i}");
        if top {
            assert_eq!((shown.corolla, shown.cue), (Corolla::Rest, None), "top at {i}");
        } else if i >= 37 {
            let ring = if onset.is_some() {
                Corolla::Limiter(lamp.intensity(LIMITER_LEVEL))
            } else {
                Corolla::Shift(lamp)
            };
            assert_eq!((shown.corolla, shown.cue), (ring, Some(lamp)), "fourth at {i}");
            assert_eq!(VisionPetals::open_target_of(&sig, sig.rpm), 1.0);
        } else {
            assert!(matches!(shown.corolla, Corolla::Rest | Corolla::Build(..)));
            assert_eq!(shown.cue, None);
        }

        let crown = onset.map_or(0.0, |first| match style {
            // Three frames on, three off at 60 Hz. Changing gear on the cut keeps this clock.
            LimiterStyle::Strobe if (i - first) % 6 >= 3 => 0.0,
            LimiterStyle::Strobe | LimiterStyle::Steady => 1.0,
            LimiterStyle::Breath => Strobe::breath(t),
        });
        if crown == 0.0 {
            assert_eq!(shown.crown, None, "{style:?} dark at {i}");
        } else {
            let light = shown.crown.expect("the crown is lit");
            assert_eq!(light, Color::WHITE.fade(light.a));
            assert!((light.a - crown).abs() < 1e-4, "{style:?} level at {i}");
        }
        frames.push(shown);
    }
    frames
}

#[test]
fn the_learned_cut_drives_the_crown_below_the_packet_ceiling() {
    for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
        let control = sequence(REVS_CUT_RPM, style);
        let raised = sequence(1.08 * REVS_CUT_RPM, style);
        for (i, (a, b)) in control.iter().zip(&raised).enumerate() {
            assert_eq!(a, b, "{style:?} changed at frame {i}");
        }
    }
}

/// The stock upshift happens during a lit half-cycle and then drops below the bounce band.
/// Shift during a dark half instead. A shallower drop distinguishes a shift from a bounce.
#[test]
fn shifting_in_the_dark_half_keeps_phase_but_cancels_the_next_hold() {
    let (car, config, tokens) = (revs_car(), AppConfig::default(), Tokens::default());
    let palette = Palette::family(&tokens, "liquidGlass");
    for shifted in [false, true] {
        let mut smoother = SignalSmoother::new();
        let mut instrument = RevInstrument::new();
        for i in 0..=96 {
            let mut packet = revs_sequence_frame(i, 1.08 * REVS_CUT_RPM);
            if shifted && i >= 93 {
                packet.gear = crate::review::REVS_TOP_GEAR;
            }
            if i == 96 {
                // Above 90% of the learned 9,000 cut, below the latch exit on both runs.
                packet.current_engine_rpm = 8200.0;
            }
            let sig = smoother.update_with_revs(&packet, &config, &tokens, &car, SEQUENCE_DT);
            instrument.update(
                &sig,
                &palette,
                tokens.rev_stages.hysteresis_rpm,
                i as f32 * SEQUENCE_DT,
                SEQUENCE_DT,
                LimiterStyle::Strobe,
            );
            let shown = instrument.shown;
            if (93..=95).contains(&i) {
                assert!(sig.on_limiter && sig.limiter_held);
                assert_eq!(sig.top_gear, shifted);
                // Entry was at 89. A restarted clock would light 93 and 94.
                assert_eq!(shown.crown.is_some(), i == 95, "frame {i}, shifted {shifted}");
            }
            if i == 96 {
                assert!(!sig.on_limiter);
                assert_eq!(sig.limiter_held, !shifted);
                assert_eq!(matches!(shown.corolla, Corolla::Limiter(_)), !shifted);
                assert_eq!(shown.cue.is_some(), !shifted);
                assert_eq!(shown.crown, None);
            }
        }
    }
}
