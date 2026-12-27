//! Board v7, before R0. Study the wall target independently of the live spring and its colours.
//! Wall counts measure light along the tube. The five physical ribs are a separate decision.

use super::*;
use fh6_core::shift_learn::{CarRevs, RevOverrides};
use fh6_core::shift_sim::SimCar;
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::{Fonts, Kit, LimiterStyle, SignalSmoother, Tokens, View, MIN_LIMITER_RPM};
use std::path::Path;

/// Walls 0 through 10 end at the shift point. Wall 11 alone spans the rest of the pull.
/// Keep the zero of the signed tachometer. With no shift cue use a single scale to the cut.
fn lit_walls(rpm: f32, shift: f32, cut: f32, no_shift_cue: bool) -> f32 {
    if !rpm.is_finite() || !cut.is_finite() || cut < MIN_LIMITER_RPM {
        return 0.0;
    }
    let rpm = rpm.clamp(0.0, cut);
    if no_shift_cue || !(shift > 0.0 && shift < cut) {
        return RINGS as f32 * (rpm / cut);
    }
    let split = (RINGS - 1) as f32;
    if rpm <= shift {
        split * (rpm / shift)
    } else {
        split + (rpm - shift) / (cut - shift)
    }
}

#[test]
fn only_the_last_wall_runs_from_the_shift_point_to_the_cut() {
    assert_eq!(RINGS, 12);
    for (shift, cut) in [(4500, 5000), (8439, 8700), (18_000, 20_000), (985, 1000)] {
        let at = |rpm| lit_walls(rpm, shift as f32, cut as f32, false);
        assert_eq!(at(0.0), 0.0);
        assert_eq!(at(shift as f32 / 2.0), 5.5);
        assert_eq!(at(shift as f32), 11.0);
        assert_eq!(at((shift + cut) as f32 / 2.0), 11.5);
        assert_eq!(at(cut as f32), 12.0);
        assert_eq!(at(cut as f32 + 1.0), 12.0);
        let mut previous = 0.0;
        for rpm in 1..=cut {
            let lit = at(rpm as f32);
            assert!(lit > previous && lit <= 12.0, "{rpm} of {cut}");
            assert_eq!(lit > 11.0, rpm > shift);
            previous = lit;
        }
    }
}

#[test]
fn a_missing_threshold_never_invents_a_shift_or_a_cut() {
    for cut in [f32::NAN, f32::INFINITY, -1.0, 0.0, 999.0] {
        assert_eq!(lit_walls(2000.0, 900.0, cut, false), 0.0);
    }
    for rpm in [-1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(lit_walls(rpm, 4500.0, 5000.0, false), 0.0);
    }
    for shift in [f32::NAN, -1.0, 0.0, 5000.0, 5400.0] {
        assert_eq!(lit_walls(2500.0, shift, 5000.0, false), 6.0);
    }
    // A profile can suppress the cue in any gear.
    assert_eq!(lit_walls(2500.0, 4500.0, 5000.0, true), 6.0);
}

#[test]
fn the_real_readouts_and_the_proposed_wall_target_cover_the_car_range() {
    let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
    let config = AppConfig {
        shift_point_pct: Some(0.90),
        power_unit: PowerUnit::Kw,
        ..AppConfig::default()
    };
    let dt = 1.0 / 60.0;
    // Synthetic packet controls for F27. Use the existing torque curves, including a gap between
    // the packet maximum and the real cut. No cylinder count is inferred for the rotary or EV.
    for (car, cylinders, gear) in [
        (SimCar::DISPLAY_GAP.retuned(-2400.0), 4, 2),
        (SimCar::HYBRID_11K.retuned(9000.0), 12, 3),
        (SimCar::NA_SCREAMER, 0, 4),
        (SimCar::DIESEL_GOVERNED, 6, 10),
        (SimCar::EV_SINGLE, 0, 1),
    ] {
        let mut dash = AmgMbuxSuperscreen::new(&mut kit.setup(&device, &queue, None));
        let mut smoother = SignalSmoother::new();
        let revs = CarRevs {
            car_ordinal: car.ordinal,
            overrides: RevOverrides {
                gear_count: Some(car.gears),
                limiter_rpm: Some(car.cut_rpm),
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        let cut = car.cut_rpm;
        let shift = cut * 0.90;
        let top = gear == car.gears;
        let entry = cut * 0.985;
        let bounce = cut * 0.94;
        let pull = [
            car.idle_rpm,
            cut * 0.5,
            shift - 1.0,
            shift,
            entry,
            cut,
            bounce,
            cut * 0.6,
            0.0,
        ];
        let mut max_power = 0.0_f32;
        let mut max_torque = 0.0_f32;
        for (i, rpm) in pull.into_iter().enumerate() {
            // Last packet is a stop with 60 W of residual power. At zero EV idle, an unguarded
            // division by zero would leave the previous torque on screen.
            let (watts, torque) = if rpm == 0.0 && i > 0 {
                (60.0, 3600.0 / (std::f32::consts::TAU * car.idle_rpm.max(1.0)))
            } else {
                let nm = if rpm > 0.0 { car.torque(rpm) } else { 0.0 };
                (nm * rpm * std::f32::consts::TAU / 60.0, nm)
            };
            let packet = FH6TelemetryData {
                is_race_on: 1,
                car_ordinal: car.ordinal,
                num_cylinders: cylinders,
                gear,
                engine_idle_rpm: car.idle_rpm,
                engine_max_rpm: car.engine_max_rpm,
                current_engine_rpm: rpm,
                power_watts: watts,
                ..FH6TelemetryData::default()
            };
            let sig = smoother.update_with_revs(&packet, &config, &tokens, &revs, dt);
            assert_eq!((sig.shift_rpm, sig.limiter_rpm, sig.no_shift_cue), (shift, cut, top));
            dash.update(&FrameInput {
                telemetry: &packet,
                signals: &sig,
                dt,
                t: i as f32 * dt,
                config: &config,
                palette: &Palette::family(&tokens, PALETTE_KEY),
                tokens: &tokens,
                fonts: kit.font_choice(None),
                logo: &Logo::default(),
                view: View::Cockpit,
                limiter_style: LimiterStyle::Steady,
                reduced_flash: true,
            });
            assert_eq!(dash.gear.gear(), Gear::Forward(gear));
            assert_eq!(dash.drive.shift, !top && rpm >= shift);
            assert!((0.0..=1.0).contains(&dash.drive.fill));
            let walls = lit_walls(sig.light_rpm(), sig.shift_rpm, sig.limiter_rpm, sig.no_shift_cue);
            assert!((0.0..=12.0).contains(&walls));
            if rpm == shift {
                assert!((walls - if top { 10.8 } else { 11.0 }).abs() < 1e-5);
            }
            // The same peak is seen through the bounce, including in tenth and the single-speed EV.
            assert_eq!(dash.drive.held, rpm >= bounce);
            assert_eq!(walls == 12.0, rpm == cut || rpm == bounce);
            if rpm == entry {
                // Limiter entry is early. Keep the last fraction of wall 11 for the actual cut.
                assert!(sig.on_limiter && (11.0..12.0).contains(&walls));
            }
            let r = &dash.readouts;
            if rpm == cut {
                // The 100 rpm readout hold is independent of the wall target. A short final
                // step leaves 4925 on the 5000 rpm car and 3349 on the 3400 rpm car.
                let shown = if cut - entry.round() < RPM_HOLD { entry } else { cut };
                assert_eq!(r.rpm_shown, shown.round() as i64);
                assert!((r.rpm_shown as f32 - cut).abs() < RPM_HOLD);
            }
            let kw = watts / 1000.0;
            assert!((r.torque_shown as f32 - torque).abs() <= TORQUE_HOLD);
            assert!((r.power_shown as f32 - kw).abs() <= POWER_HOLD);
            max_power = max_power.max(kw);
            max_torque = max_torque.max(torque);
            for (full, peak, base) in [
                (r.torque_full, max_torque, TORQUE_FULL),
                (r.power_full, max_power, POWER_FULL),
            ] {
                assert!(full.is_finite() && full >= base && full * SCALE_GROW_AT >= peak - 0.01);
                assert!(full <= (peak / SCALE_GROW_AT + SCALE_STEP).max(base));
                assert_eq!((full - base) % SCALE_STEP, 0.0);
            }
        }
    }
}

#[test]
fn gear_ten_and_the_current_selector_clear_four_power_digits() {
    // F26. Measure the signed selector including its M. Board v7 removes the M.
    let g = Geom::COCKPIT;
    let mut fonts = Fonts::new().expect("embedded font");
    fonts
        .load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"))
        .expect("font pack");
    let gear = fonts.find(NUMERAL_FAMILY, GEAR_WEIGHT, false).expect("gear face");
    let digits = fonts.find(NUMERAL_FAMILY, NUMERAL_WEIGHT, false).expect("power face");
    fonts.ensure_preloaded(gear);
    fonts.ensure_preloaded(digits);
    // GearGlyph uses set figures for 10. Include the skew at both ends of the cap.
    let ten = TextStyle::new(gear, g.gear_cap).set_figures();
    let right = g.gear.x + 0.5 * fonts.set_room(10, &ten);
    let lean = NUMERAL_SLANT * 0.5;
    let left = right - fonts.set_width(10, &ten) - lean * g.gear_cap;
    let m_anchor = g.gear.x - g.gear_cap * (0.67 + lean) - g.m_gap;
    let m_left = m_anchor - fonts.measure("M", &TextStyle::new(gear, g.m_cap)).width - lean * g.m_cap;
    let value = TextStyle::new(digits, g.value_cap)
        .tabular()
        .tracking(fonts.tabular_tight(digits));
    let power_right = g.power_value.x + 2.0 * fonts.tabular_cell(&value) + lean * g.value_cap;
    let env = Tokens::default().layout.cockpit_envelope.inset(4.0);
    let m_right = m_anchor + lean * g.m_cap;
    assert!(power_right < m_left && m_left < m_right);
    assert!(m_right < left, "selector right edge {m_right}, gear left edge {left}");
    assert!(env.contains(vec2(m_left, g.gear.y + g.gear_cap * 0.5)));
    assert!(env.contains(vec2(right + lean * g.gear_cap, g.gear.y - g.gear_cap * 0.5)));
}
