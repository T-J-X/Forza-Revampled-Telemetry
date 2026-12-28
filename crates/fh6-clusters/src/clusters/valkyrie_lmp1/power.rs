//! TASK 5 study. The limiter can hold the power digits without changing the share arc.
//! Keep the ordinary readout running so the first released frame gets its own value.
use super::{PowerUnit, Signals, W_PER_HP};
use fh6_kit::Gear;

#[derive(Default)]
struct HeldPower {
    peak: Option<(i32, Gear, f32)>,
}

impl HeldPower {
    /// The peak belongs to this hold in this gear. The car's long-term peak drives a different instrument.
    fn digits(&mut self, s: &Signals, watts: f32, ordinary: i64) -> i64 {
        if !s.limiter_held {
            self.peak = None;
            return ordinary;
        }
        let raw = if watts.is_finite() { watts.max(0.0) } else { 0.0 };
        let peak = match self.peak {
            Some((car, gear, previous)) if (car, gear) == (s.car_ordinal, s.gear) => previous.max(raw),
            _ => raw,
        };
        self.peak = Some((s.car_ordinal, s.gear, peak));
        // Keep watts through a unit change. A real increase smaller than POWER_STEP still raises the peak.
        let value = match s.power_unit {
            PowerUnit::Hp => peak / W_PER_HP,
            PowerUnit::Kw => peak / 1000.0,
        };
        (value.round() as i64).clamp(0, 9999)
    }
}

fn held() -> Signals {
    Signals {
        car_ordinal: 2968,
        gear: Gear::Forward(4),
        power_unit: PowerUnit::Kw,
        limiter_held: true,
        on_limiter: true,
        ..Signals::default()
    }
}

#[test]
fn uses_the_peak_in_watts_only_inside_the_hold() {
    let mut readout = HeldPower::default();
    let mut s = held();
    s.limiter_held = false;
    s.on_limiter = false;
    assert_eq!(readout.digits(&s, 501_000.0, 499), 499);
    s = held();
    assert_eq!(readout.digits(&s, 306_000.0, 306), 306);
    assert_eq!(readout.digits(&s, 309_380.0, 306), 309);
    s.on_limiter = false;
    assert_eq!(readout.digits(&s, 285_200.0, 285), 309);
    s.power_unit = PowerUnit::Hp;
    assert_eq!(readout.digits(&s, 285_200.0, 382), 415);
    s.limiter_held = false;
    assert_eq!(readout.digits(&s, 285_200.0, 383), 383);
    s = held();
    assert_eq!(readout.digits(&s, 171_000.0, 171), 171);
}

#[test]
fn a_live_cut_cannot_carry_a_peak_across_a_gear_or_car_change() {
    let mut readout = HeldPower::default();
    let mut s = held();
    assert_eq!(readout.digits(&s, 380_000.0, 380), 380);
    s.gear = Gear::Forward(6);
    s.top_gear = true;
    s.no_shift_cue = true;
    assert_eq!(readout.digits(&s, 310_000.0, 310), 310);
    assert_eq!(readout.digits(&s, 294_500.0, 295), 310);
    s.car_ordinal = 3667;
    assert_eq!(readout.digits(&s, 112_000.0, 112), 112);
    assert_eq!(readout.digits(&s, 108_000.0, 108), 112);
}

#[test]
fn only_finite_positive_power_can_raise_the_four_digit_reading() {
    for bad in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut readout = HeldPower::default();
        let s = held();
        assert_eq!(readout.digits(&s, bad, 0), 0);
        assert_eq!(readout.digits(&s, 250_000.0, 250), 250);
        assert_eq!(readout.digits(&s, bad, 0), 250);
        assert_eq!(readout.digits(&s, f32::MAX, 9999), 9999);
    }
}

// Read the exact packet seen by the mounted dash, including the driver's extra lift in top gear.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn both_units_hold_through_every_bounce_and_release_on_both_lifts() {
    use super::{Cluster, ClusterTheme, FrameInput, Hysteresis, Layout, Painter, ValkyrieLmp1, POWER_STEP};

    struct Probe {
        dash: ValkyrieLmp1,
        watts: f32,
    }
    impl Cluster for Probe {
        fn update(&mut self, input: &FrameInput<'_>) {
            self.watts = input.telemetry.power_watts;
            self.dash.update(input);
        }

        fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
            self.dash.draw(p, layout);
        }
    }

    let mut hp = HeldPower::default();
    let mut kw = HeldPower::default();
    let mut ordinary_kw = Hysteresis::new(0.0, POWER_STEP);
    let mut frames = 0;
    crate::no_gpu::drive_bounce_to_its_end(
        ClusterTheme::ValkyrieLmp1,
        |setup| Probe {
            dash: ValkyrieLmp1::new(setup),
            watts: 0.0,
        },
        None,
        |i, probe, _| {
            let s = probe.dash.sig;
            assert_eq!(s.power_unit, PowerUnit::Hp);
            let metric = Signals {
                power_unit: PowerUnit::Kw,
                ..s
            };
            let normal = [probe.dash.power_value, ordinary_kw.update(probe.watts / 1000.0)];
            let candidate = [
                hp.digits(&s, probe.watts, normal[0]),
                kw.digits(&metric, probe.watts, normal[1]),
            ];
            // The first higher peak is real. A five-unit deadband could mask it indefinitely.
            let expected = match i {
                10 => Some([412, 307]),
                148 => Some([411, 306]),
                11..=14 | 149 => Some([414, 309]),
                15..=114 | 150..=192 => Some([415, 309]),
                _ => None,
            };
            assert_eq!(s.limiter_held, expected.is_some(), "hold at frame {i}");
            assert_eq!(candidate, expected.unwrap_or(normal), "digits at frame {i}");
            if matches!(i, 115 | 193) {
                assert_eq!(candidate, [0, 0], "first released frame {i}");
            }
            if (150..180).contains(&i) {
                assert!(s.no_shift_cue && s.top_gear);
            }
            frames += 1;
        },
    );
    assert_eq!(frames, 216);
}

/// When the limiter releases at part load, show the value the live digit has
/// tracked through the hold. A new raw conversion would throw away its deadband.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_first_unheld_frame_uses_the_running_digit_in_every_style() {
    use super::{ClusterTheme, ValkyrieLmp1};
    use crate::review::{revs_bounce_frame, revs_car, DriveContext, Driver, SEQUENCE_DT};
    use fh6_core::{AppConfig, LimiterStyle};
    use fh6_kit::{Kit, Logo, Palette, Tokens, View};

    let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
    let entry = crate::registry::entry(ClusterTheme::ValkyrieLmp1).expect("registered");
    let palette = Palette::family(&tokens, entry.family.key());
    let logo = Logo::default();

    for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
        for (unit, peak, ordinary) in [(PowerUnit::Hp, 415, 200), (PowerUnit::Kw, 309, 149)] {
            let config = AppConfig {
                limiter_style: style,
                power_unit: unit,
                ..AppConfig::default()
            };
            let mut dash = ValkyrieLmp1::new(&mut kit.setup(&device, &queue, None));
            let ctx = DriveContext {
                config: &config,
                palette: &palette,
                tokens: &tokens,
                fonts: kit.font_choice(None),
                logo: &logo,
                view: View::Cockpit,
                limiter_style: style,
            };
            let mut driver = Driver::with_revs(revs_car());
            let mut study = HeldPower::default();
            // Keep the review car's rpm trace. Only its power samples differ on the lift.
            for i in 0..=116 {
                let mut packet = revs_bounce_frame(i);
                packet.power_watts = match i {
                    102..=114 => 149_140.0,
                    115 => 150_631.0, // 202 hp / 151 kW, inside the five-unit deadband.
                    116 => 164_054.0, // 220 hp / 164 kW, outside it.
                    _ => packet.power_watts,
                };
                driver.step(&mut dash, &packet, &ctx, SEQUENCE_DT);
                assert_eq!(dash.sig.power_unit, unit);
                let shown = study.digits(&dash.sig, packet.power_watts, dash.power_value);
                if i < 102 {
                    continue;
                }
                assert_eq!(dash.sig.limiter_held, i < 115);
                if i < 116 {
                    assert_eq!(dash.power_value, ordinary);
                    assert_eq!(shown, if i < 115 { peak } else { ordinary });
                } else {
                    assert_eq!(shown, if unit == PowerUnit::Hp { 220 } else { 164 });
                    assert_eq!(shown, dash.power_value);
                }
            }
        }
    }
}
