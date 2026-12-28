//! Entry and pause regressions, plus board v4 calculations that run only in tests.
//! The proposed start belongs to all three GT7 dashboards and the study changes a test palette only.

use super::*;
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::{effective_shift_rpm, Kit, View, LIMITER_IN_PCT};

fn step(dash: &mut Gt7HoodPro, kit: &Kit, tokens: &Tokens, sig: Signals, dt: f32) {
    let packet = FH6TelemetryData {
        steer: if sig.g_lat > 0.0 { 127 } else { -128 },
        boost_psi: if sig.g_lat > 0.0 { 14.0 } else { -7.0 },
        ..FH6TelemetryData::default()
    };
    dash.update(&FrameInput {
        telemetry: &packet,
        signals: &sig,
        dt,
        t: 0.0,
        config: &AppConfig::default(),
        palette: &Palette::family(tokens, "modernDigital"),
        tokens,
        fonts: kit.font_choice(None),
        logo: &Logo::default(),
        view: View::Hood,
        limiter_style: LimiterStyle::Strobe,
        reduced_flash: false,
    });
}

fn driving(gear: u8, rpm: f32, g_lat: f32) -> Signals {
    Signals {
        race_on: true,
        gear: Gear::Forward(gear),
        speed: 72.0,
        speed_ms: 20.0,
        g_lat,
        rpm,
        max_rpm: 8700.0,
        limiter_rpm: 8700.0,
        shift_rpm: 8439.0,
        shift_fraction: rpm / 8439.0,
        on_limiter: rpm >= 8700.0 * LIMITER_IN_PCT,
        ..Signals::default()
    }
}

#[test]
fn waiting_for_artwork_never_plays_a_hidden_shift_on_entry() {
    let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
    let pulling = Signals {
        slip_deg: 9.0,
        ..driving(3, 8450.0, -1.5)
    };
    let engaged = Signals {
        speed: 72.55,
        slip_deg: 6.0,
        ..driving(4, 6000.0, 1.5)
    };
    for hz in [60.0, 120.0, 144.0] {
        let dt = 1.0 / hz;
        for shift_while_waiting in [false, true] {
            let mut dash = Gt7HoodPro::new(&mut kit.setup(&device, &queue, None));
            // FrameInput::held keeps both clocks at zero while the art loads. Packets
            // can change under it, including on the very first frame shown.
            step(&mut dash, &kit, &tokens, pulling, 0.0);
            assert_eq!(dash.tile.digit, Some(4));
            step(
                &mut dash,
                &kit,
                &tokens,
                if shift_while_waiting { engaged } else { pulling },
                0.0,
            );
            assert_eq!(dash.trip_m, 0.0);
            step(&mut dash, &kit, &tokens, engaged, dt);
            assert_eq!(dash.gear.gear(), Gear::Forward(4));
            assert!(!dash.tile.shown() && !dash.tile.flash && dash.tile.fold.is_none());
            assert!(!dash.gear.was_upshift() && !dash.slide && !dash.animating());
            assert_eq!(dash.speed.value(), 73);
            assert_eq!(dash.steer.value(), 1.0);
            assert!(dash.boost.settled(14.0 * PSI_TO_BAR, 1e-5));
            assert!((dash.light.angle() - fh6_kit::deg(-110.0)).abs() < 1e-5);
            assert!((dash.trip_m - 20.0 * f64::from(dt)).abs() < 1e-6);

            // Once live, a repeated packet with no elapsed time is not another entry.
            step(&mut dash, &kit, &tokens, driving(4, 8450.0, 1.5), dt);
            step(&mut dash, &kit, &tokens, driving(4, 8450.0, 1.5), 0.0);
            step(&mut dash, &kit, &tokens, driving(5, 6000.0, 1.5), dt);
            assert!(dash.tile.flash && dash.tile.fold.is_some());
            let fold = dash.tile.fold;
            step(&mut dash, &kit, &tokens, driving(5, 6000.0, 1.5), 0.0);
            assert_eq!(dash.tile.fold, fold);
            assert!(!dash.tile.flash);
        }
    }
}

#[test]
fn third_to_fifth_after_a_gap_snaps_the_readings_without_replaying_a_shift() {
    let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
    for hz in [60.0, 120.0, 144.0] {
        let mut dash = Gt7HoodPro::new(&mut kit.setup(&device, &queue, None));
        let dt = 1.0 / hz;
        let pulling = Signals {
            slip_deg: 9.0,
            ..driving(3, 8450.0, -1.5)
        };
        step(&mut dash, &kit, &tokens, pulling, dt);
        assert!(dash.slide);
        assert_eq!(dash.tile.digit, Some(4));
        assert!(dash.tile.pop.settled(0.0, 1e-5));
        assert!(!dash.animating() && !dash.gear.was_upshift());
        assert_eq!(dash.steer.value(), -1.0);
        assert!(dash.boost.settled(-7.0 * PSI_TO_BAR, 1e-5));
        assert!((dash.light.angle() - fh6_kit::deg(-160.0)).abs() < 1e-5);
        // Verify more than a first-frame value. A stale velocity would shift the next frame.
        step(&mut dash, &kit, &tokens, pulling, dt);
        assert!((dash.light.angle() - fh6_kit::deg(-160.0)).abs() < 1e-5);
        assert!(!dash.animating());
        let distance = dash.trip_m;
        assert!(distance > 0.0);
        // A stale latch would keep the prompt on, 59 rpm inside its 120 rpm hysteresis.
        let resumed = Signals {
            speed: 72.55,
            slip_deg: 6.0,
            ..driving(5, 8380.0, 1.5)
        };
        step(&mut dash, &kit, &tokens, resumed, 0.09);
        assert_eq!(dash.speed.value(), 73);
        assert!(!dash.slide);
        assert_eq!(dash.gear.gear(), Gear::Forward(5));
        assert!(!dash.gear.was_upshift() && !dash.gear.animating());
        assert_eq!(dash.gear.flash(), 0.0);
        assert!(!dash.rev.over && !dash.tile.shown() && !dash.tile.flash);
        assert_eq!(dash.steer.value(), 1.0);
        assert!(dash.boost.settled(14.0 * PSI_TO_BAR, 1e-5));
        assert!((dash.light.angle() - fh6_kit::deg(-110.0)).abs() < 1e-5);
        assert!(!dash.animating());
        assert!(dash.trip_m >= distance);
        step(&mut dash, &kit, &tokens, resumed, dt);
        assert!((dash.light.angle() - fh6_kit::deg(-110.0)).abs() < 1e-5);
        assert!(!dash.animating() && !dash.tile.shown());

        // One ordinary upshift just below the threshold must still start the hand-over.
        step(&mut dash, &kit, &tokens, driving(5, 8450.0, 1.5), dt);
        assert_eq!(dash.tile.digit, Some(6));
        step(&mut dash, &kit, &tokens, driving(6, 6000.0, 1.5), 0.089);
        assert!(dash.tile.flash && dash.tile.fold.is_some());
        assert!(dash.trip_m > distance);
        // A pause during that fold must discard it, even without another gear change.
        step(&mut dash, &kit, &tokens, driving(6, 6000.0, -1.5), 0.25);
        assert!(!dash.tile.shown() && !dash.animating());
        assert_eq!(dash.steer.value(), -1.0);
        assert!(dash.boost.settled(-7.0 * PSI_TO_BAR, 1e-5));
    }
}

#[test]
fn race_edges_reset_the_tile_and_reenter_the_limiter_lit() {
    let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
    let mut dash = Gt7HoodPro::new(&mut kit.setup(&device, &queue, None));
    let dt = 1.0 / 60.0;
    step(&mut dash, &kit, &tokens, driving(3, 8450.0, 1.5), dt);
    let hidden = Signals {
        race_on: false,
        ..driving(4, 5000.0, -1.5)
    };
    step(&mut dash, &kit, &tokens, hidden, dt);
    assert!(!dash.tile.shown() && !dash.animating());
    step(&mut dash, &kit, &tokens, driving(5, 8450.0, 1.5), dt);
    assert_eq!(dash.tile.digit, Some(6));
    assert!(!dash.gear.was_upshift() && !dash.animating());
    let top = Signals {
        no_shift_cue: true,
        ..driving(10, 8700.0, 1.5)
    };
    // Ordinary frames advance the 10 Hz clock. A gap of exactly one full
    // period would leave it in the same dark phase if it failed to reset.
    step(&mut dash, &kit, &tokens, top, dt);
    assert_eq!(dash.rev.lamps.light(), 1.0);
    for _ in 0..3 {
        step(&mut dash, &kit, &tokens, top, dt);
    }
    assert_eq!(dash.rev.lamps.light(), 0.0);
    step(&mut dash, &kit, &tokens, top, 0.10);
    assert!(dash.limiter && !dash.tile.shown());
    assert_eq!(dash.rev.lamps.light(), 1.0);
}

#[test]
fn v4_start_and_reserved_lenses_follow_each_engine_range() {
    // A board input only. Until the shared GT7 decision is implemented, this dash must
    // keep reading the live palette just like the other signed GT7 dashboards.
    let tokens = Tokens::default();
    let mut trial = Palette::family(&tokens, "modernDigital");
    trial.stages[2] = 0.86;
    let stage = trial.stages[2];
    let ticks = 80;
    let dt = 1.0 / 60.0;
    let hyst = tokens.rev_stages.hysteresis_rpm;
    // Synthetic limits and idle speeds, independent of any cylinder or engine inference.
    for (case, limit, idle, start) in [
        ("low", 4500.0, 550.0, 3753.90),
        ("V12", 9500.0, 900.0, 7924.90),
        ("EV", 20_000.0, 0.0, 16_684.00),
        ("rotary", 12_000.0, 1100.0, 10_010.4),
    ] {
        let shift = effective_shift_rpm(limit, 0.97);
        let lo = stage * shift;
        assert!((lo - start).abs() < 0.01, "{case}");
        let at = |rpm: f32, suppressed| Signals {
            rpm,
            limiter_rpm: limit,
            max_rpm: limit,
            shift_rpm: shift,
            shift_fraction: rpm / shift,
            idle_rpm: idle,
            on_limiter: rpm >= LIMITER_IN_PCT * limit,
            no_shift_cue: suppressed,
            ..Signals::default()
        };
        let mut rev = RevBar::default();
        for (rpm, count) in [(idle, 0), (lo, 0), ((lo + shift) * 0.5, 38), (shift, 76)] {
            let progress = alert_progress(rpm, stage, shift, idle);
            assert!((progress * 76.0 - count as f32).abs() < 0.001, "{case} at {rpm}");
            rev.update(&at(rpm, false), &trial, hyst, ticks, dt, false);
            assert_eq!(rev.count(ticks), count, "{case} at {rpm}");
            assert_eq!(rev.lamps.light(), 0.0);
        }
        assert!(rev.over && !rev.lamps.held());
        rev.update(&at(shift, true), &trial, hyst, ticks, dt, false);
        assert!(!rev.alert && !rev.over && rev.count(ticks) == 0);
        rev.update(&at(limit, true), &trial, hyst, ticks, dt, false);
        assert!(rev.lamps.held() && rev.count(ticks) == 76);
        assert_eq!(rev.lamps.light(), 1.0);
    }
    // The 2% idle guard can raise or close the proposed range.
    assert_eq!(alert_progress(4010.0, stage, 4400.0, 4000.0), 0.0);
    assert_eq!(alert_progress(4400.0, stage, 4400.0, 4399.0), 0.0);
}

#[test]
fn v4_upright_apertures_fit_the_bow_and_the_four_lens_flash_box() {
    // Circular study through the two ends and the crest, pending v4 board approval.
    // Sagitta fixes the radius. Use the rationalised form to avoid cancellation at x=0.
    let half = (HOOD.rev_x[1] - HOOD.rev_x[0]) * 0.5;
    let sag = 26.0;
    let radius = (half * half + sag * sag) / (2.0 * sag);
    let drop = |x: f32| x * x / (radius + (radius * radius - x * x).sqrt());
    assert_eq!(drop(0.0), 0.0);
    assert!((drop(half) - sag).abs() < 0.001);
    let pitch = 2.0 * half / 80.0;
    let width = 6.0;
    let height = HOOD.tick_y[1] - HOOD.tick_y[0];
    assert_eq!((pitch, pitch - width), (9.5, 3.5));
    let lens = |i: usize| {
        let x = HOOD.rev_x[0] + (i as f32 + 0.5) * pitch;
        Rect::from_xywh(x - width * 0.5, HOOD.tick_y[0] + drop(x), width, height)
    };
    for i in 0..80 {
        let a = lens(i);
        let b = lens(79 - i);
        assert_eq!(a.min.y, b.min.y);
        assert_eq!(a.min.x, -b.max.x);
    }
    let flash = lens(80 - LIMITER_LENSES).union(&lens(79));
    let halo = 2.0 * gt7::EDGE_REACH * HOT_EDGE.0;
    assert_eq!(flash.width(), 34.5);
    assert!(flash.width() + halo <= 42.0 && flash.height() + halo <= 42.0);
}
