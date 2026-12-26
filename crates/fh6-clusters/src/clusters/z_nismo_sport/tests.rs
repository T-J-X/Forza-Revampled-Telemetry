//! The whole dash, driven through its own `update` and drawn on a device that shows nothing.
use super::*;
use crate::no_gpu::assert_follows_the_limiter_style;
use crate::review::{sequence_frame, DriveContext, Driver, SEQUENCE_DT, SEQUENCE_FRAMES};
use fh6_core::{AppConfig, ClusterTheme, FH6TelemetryData, LimiterStyle};
use fh6_kit::{vec2, Color, Kit, Logo, Palette, Rect, Tokens, Vec2, View};
use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

const THEME: ClusterTheme = ClusterTheme::ZNismoSport;

/// The screen's black glass on board R5: what the dash draws stays on it.
fn glass() -> Rect {
    Rect::from_points(vec2(-470.0, -126.0), vec2(470.0, 218.0))
}

/// The no-op device answers at once.
fn now<F: Future>(f: F) -> F::Output {
    match pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the no-op device made the test wait"),
    }
}

/// One finished frame.
struct Frame {
    /// Around everything drawn, in local px.
    bounds: Rect,
    animating: bool,
    readouts: Readouts,
    revs: f32,
}

/// Drives the dash through `packets` with the pack's fonts, in mph or km/h.
fn drive(packets: impl IntoIterator<Item = FH6TelemetryData>, kmh: bool) -> Vec<Frame> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::NOOP;
    desc.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(desc);
    let adapter = now(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (device, queue) = now(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).unwrap();
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/noto-sans");
    kit.fonts_mut().load_dir(&fonts).unwrap();
    kit.bind_font_roles();
    let mut dash = ZNismoSport::new(&mut kit.setup(&device, &queue, None));
    let mut config = AppConfig::default();
    if kmh {
        config.speed_unit = fh6_core::SpeedUnit::Kmh;
    }
    let family = crate::registry::entry(THEME).unwrap().family;
    let palette = Palette::family(&tokens, family.key());
    let logo = Logo::default();
    let ctx = DriveContext {
        config: &config,
        palette: &palette,
        tokens: &tokens,
        fonts: kit.font_choice(None),
        logo: &logo,
        view: View::Cockpit,
        limiter_style: LimiterStyle::Strobe,
    };
    let layout = crate::placement::layout(THEME, &config, &tokens, View::Cockpit, (3840, 2160));
    let mut driver = Driver::new();
    packets
        .into_iter()
        .map(|packet| {
            driver.step(&mut dash, &packet, &ctx, SEQUENCE_DT);
            dash.draw(&mut kit.begin_frame(&layout), &layout);
            let scene = kit.scene();
            assert_eq!((scene.dropped(), scene.non_finite_count()), (0, 0));
            let local = |v: Vec2| (v - layout.anchor) * layout.scale.recip();
            Frame {
                bounds: Rect::from_points(local(scene.bounds().min), local(scene.bounds().max)),
                animating: dash.animating(),
                readouts: dash.readouts,
                revs: dash.needle.rpm(),
            }
        })
        .collect()
}

/// A car at 402 km/h in tenth gear on its limiter, with everything else at three figures too.
fn everything_at_its_widest() -> FH6TelemetryData {
    FH6TelemetryData {
        speed_ms: 111.7,
        gear: 10,
        current_engine_rpm: 8_700.0,
        accel: 255,
        brake: 255,
        tire_temp_fl: 260.0,
        tire_temp_fr: 260.0,
        tire_temp_rl: 260.0,
        tire_temp_rr: 260.0,
        ..sequence_frame(28)
    }
}

#[test]
fn the_core_follows_the_drivers_limiter_style() {
    assert_follows_the_limiter_style(THEME, ZNismoSport::new, |dash, _| -> Vec<Option<Color>> {
        vec![dash.row.core().map(ShiftRow::core_ink)]
    });
}

#[test]
fn every_part_stays_on_the_black_glass() {
    let glass = glass();
    for kmh in [false, true] {
        let review = (0..SEQUENCE_FRAMES).map(sequence_frame);
        for (i, frame) in drive(review.chain([everything_at_its_widest()]), kmh)
            .iter()
            .enumerate()
        {
            let b = frame.bounds;
            assert!(
                glass.contains(b.min) && glass.contains(b.max),
                "frame {i}, km/h {kmh}: {b:?} leaves {glass:?}"
            );
            // The names of the twin gauges, the row's glow and the unit behind the speed.
            assert!(
                b.width() > 780.0 && b.height() > 320.0,
                "frame {i}: a part is missing in {b:?}"
            );
        }
    }
}

#[test]
fn a_change_of_car_on_the_move_is_drawn_whole() {
    // The most revs a packet names, from one frame to the next, with no break in the race.
    let most = [
        9_000.0,
        15_000.0,
        4_000.0,
        0.0,
        20_000.0,
        -f32::MAX,
        7_500.0,
        f32::MAX,
        2_100.0,
    ];
    let packets = most.into_iter().flat_map(|max| {
        (0..12).map(move |_| FH6TelemetryData {
            engine_max_rpm: max,
            ..sequence_frame(20)
        })
    });
    let glass = glass();
    for (i, frame) in drive(packets, false).iter().enumerate() {
        let b = frame.bounds;
        assert!(glass.contains(b.min) && glass.contains(b.max), "frame {i}: {b:?}");
    }
}

#[test]
fn the_first_frame_shows_the_live_values_and_a_held_one_comes_to_rest() {
    let packet = sequence_frame(20);
    let frames = drive(vec![packet.clone(); 90], true);
    assert_eq!(frames[0].revs, packet.current_engine_rpm);
    assert_eq!(frames[0].readouts.speed(), (packet.speed_ms * 3.6).round() as i64);
    let last = frames.last().unwrap();
    assert!(!last.animating, "90 frames of one packet");
    assert_eq!(last.revs, packet.current_engine_rpm);
}
