//! The original speed defect left only the last digit under the dome. Record the real
//! draw calls against literal glyphs, without rendering the glass or changing the scene.
use super::*;
use crate::placement;
use fh6_core::{AppConfig, ClusterTheme, FH6TelemetryData};
use fh6_kit::{Kit, SignalSmoother, SpeedUnit};
use std::path::Path;

fn pieces(kit: &Kit, count: usize) -> Vec<u64> {
    let scene = kit.scene();
    assert_eq!(scene.missing_glyph_count(), 0);
    assert_eq!(scene.dropped(), 0);
    assert_eq!(scene.non_finite_count(), 0);
    let prints = scene.piece_prints();
    assert_eq!(prints.len(), count);
    prints
}

#[test]
fn every_speed_digit_is_drawn_and_centred_inside_the_dome() {
    let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("no-op kit");
    kit.fonts_mut()
        .load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"))
        .expect("font pack");
    let mut dash = VisionPetals::new(&mut kit.setup(&device, &queue, None));
    let speed = kit.fonts().find("Saira", 500, false).expect("speed face");
    let label = kit.fonts().find("Titillium Web", 600, false).expect("unit face");
    assert!(kit.fonts_mut().ensure_preloaded(speed));
    assert!(kit.fonts_mut().ensure_preloaded(label));
    let g = geom(View::Cockpit);
    let palette = Palette::family(&tokens, "liquidGlass");
    let digits = TextStyle::new(speed, g.speed_cap)
        .paint(palette.roles.ink.intensity(SPEED_LEVEL))
        .align(Align::Center, VAlign::CapMiddle)
        .tabular();
    let unit = TextStyle::new(label, dash.label_cap)
        .paint(static_ink(palette.roles.ink))
        .tracking(dash.tracking)
        .align(Align::Center, VAlign::CapMiddle);
    let mut driver = SignalSmoother::new();
    let dt = 1.0 / 60.0;
    for (speed_unit, per_mps, caption) in [(SpeedUnit::Mph, 2.2369363, "MPH"), (SpeedUnit::Kmh, 3.6, "KM/H")] {
        let config = AppConfig {
            speed_unit,
            ..AppConfig::default()
        };
        let layout = placement::layout(
            ClusterTheme::VisionPetals,
            &config,
            &tokens,
            View::Cockpit,
            (3840, 2160),
        );
        // Include the original regression inputs and both current cruise and limiter readings.
        for (value, text) in [(8, "8"), (88, "88"), (288, "288"), (118, "118"), (152, "152")] {
            let packet = FH6TelemetryData {
                is_race_on: 1,
                speed_ms: value as f32 / per_mps,
                ..FH6TelemetryData::default()
            };
            let sig = driver.update(&packet, &config, &tokens, dt);
            dash.update(&FrameInput {
                telemetry: &packet,
                signals: &sig,
                dt,
                t: 0.0,
                config: &config,
                palette: &palette,
                tokens: &tokens,
                fonts: kit.font_choice(None),
                logo: &Logo::default(),
                view: View::Cockpit,
                limiter_style: LimiterStyle::Steady,
                reduced_flash: true,
            });
            assert_eq!(dash.speed.value(), value);

            // Plain text bypasses number() and its cell count. These are the exact visible
            // glyphs, including their transforms and clips, that draw_speed must record.
            let field = kit.begin_frame(&layout).text(g.speed, text, &digits);
            let expected = pieces(&kit, text.len());
            let bounds = kit.scene().bounds();
            let centre = layout.transform().apply(g.speed);
            for x in [bounds.min.x, bounds.max.x] {
                for y in [bounds.min.y, bounds.max.y] {
                    assert!(
                        (vec2(x, y) - centre).length() < g.speed_r * layout.scale,
                        "{text} clips"
                    );
                }
            }
            let caption_at = g.speed + vec2(0.0, g.unit_dy);
            let label_box = kit.begin_frame(&layout).text(caption_at, caption, &unit);
            let expected_unit = pieces(&kit, caption.len());
            assert!(field.max.y < label_box.min.y);
            for x in [label_box.min.x, label_box.max.x] {
                assert!((vec2(x, label_box.max.y) - g.speed).length() < g.speed_r);
            }

            dash.draw_speed(&mut kit.begin_frame(&layout), g, &dash.palette);
            let drawn = pieces(&kit, 1 + text.len() + caption.len());
            // One dark seat, then the complete number and the unit.
            assert_eq!(&drawn[1..1 + text.len()], expected.as_slice(), "{text}");
            assert_eq!(&drawn[1 + text.len()..], expected_unit.as_slice(), "{caption}");
        }
    }
}
