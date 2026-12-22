//! Test support: a real dash driven through its own `update` on wgpu's no-op backend, with no GPU,
//! fonts or assets, for unit tests that read a dash's private state (`tests/dash_gates.rs` checks
//! what every dash draws in the same way).
#![allow(
    clippy::expect_used,
    reason = "test harness: a setup step that fails should stop the test with its message"
)]
use crate::registry;
use crate::review::{
    held_sequence_frame, DriveContext, Driver, HELD_LIMITER_FRAMES, HELD_SEQUENCE_FRAMES, SEQUENCE_DT,
};
use fh6_core::{AppConfig, ClusterTheme, LimiterStyle};
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, Color, Kit, Logo, Palette, Tokens, View};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// `EngineMaxRpm` of the review car.
const LIMITER_RPM: f32 = 8700.0;

fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

/// Builds the dash with `make`, drives it over the whole held rev-limiter sequence
/// ([`held_sequence_frame`]) with the limiter in `style`, and calls `probe` after every update
/// with the frame, the dash and its palette.
pub(crate) fn drive_held<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    style: LimiterStyle,
    mut probe: impl FnMut(u32, &C, &Palette),
) {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::NOOP;
    desc.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(desc);
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("no-op adapter");
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("no-op device");
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("kit");
    let mut dash = make(&mut kit.setup(&device, &queue, None));
    let config = AppConfig {
        limiter_style: style,
        ..AppConfig::default()
    };
    let entry = registry::entry(theme).expect("registered");
    let palette = Palette::family(&tokens, entry.family.key());
    let logo = Logo::default();
    let ctx = DriveContext {
        config: &config,
        palette: &palette,
        tokens: &tokens,
        fonts: kit.font_choice(None),
        logo: &logo,
        view: View::Cockpit,
        limiter_style: style,
    };
    let mut driver = Driver::new();
    for i in 0..HELD_SEQUENCE_FRAMES {
        driver.step(&mut dash, &held_sequence_frame(i, LIMITER_RPM), &ctx, SEQUENCE_DT);
        probe(i, &dash, &palette);
    }
}

/// The dash's limiter light over the held sequence's limiter hold, one entry per light and frame
/// (`None` for a dark light), driven through the dash's own `update` in `style`.
fn limiter_hold<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    style: LimiterStyle,
    lights: impl Fn(&C, &Palette) -> Vec<Option<Color>>,
) -> Vec<Vec<Option<Color>>> {
    let mut frames = Vec::new();
    drive_held(theme, make, style, |i, dash, pal| {
        if HELD_LIMITER_FRAMES.contains(&i) {
            frames.push(lights(dash, pal));
        }
    });
    assert_eq!(frames.len(), HELD_LIMITER_FRAMES.len(), "{theme}: the whole hold");
    frames
}

/// The dash follows the driver's limiter style. Over the 27-frame limiter hold: in Steady every
/// light of `lights` is lit, never changes and is as bright as the strobe's lit phase; the strobe
/// and the breath still change, and the breath never goes dark.
pub(crate) fn assert_follows_the_limiter_style<C: Cluster>(
    theme: ClusterTheme,
    make: impl Fn(&mut Setup<'_>) -> C,
    lights: impl Fn(&C, &Palette) -> Vec<Option<Color>>,
) {
    // The light on the panel: the straight colour times its coverage.
    let shown = |c: &Option<Color>| c.map_or(0.0, |c| c.luminance() * c.a);
    let steady = limiter_hold(theme, &make, LimiterStyle::Steady, &lights);
    assert!(!steady[0].is_empty(), "{theme}: the dash has a limiter light");
    for (i, frame) in steady.iter().enumerate() {
        assert!(
            frame.iter().all(|c| shown(c) > 0.0),
            "{theme}: limiter frame {i} is dark: {frame:?}"
        );
        assert_eq!(*frame, steady[0], "{theme}: limiter frame {i} is not steady");
    }
    for style in [LimiterStyle::Strobe, LimiterStyle::Breath] {
        let frames = limiter_hold(theme, &make, style, &lights);
        assert!(frames.iter().any(|f| *f != frames[0]), "{theme}: {style} still moves");
        for (k, full) in steady[0].iter().enumerate() {
            let peak = frames.iter().map(|f| shown(&f[k])).fold(0.0, f32::max);
            assert!(
                (peak - shown(full)).abs() <= 0.02 * peak.max(1e-3),
                "{theme}: light {k} is {} in Steady and {peak} at the peak of {style}",
                shown(full)
            );
        }
        if style == LimiterStyle::Breath {
            assert!(
                frames.iter().flatten().all(|c| shown(c) > 0.0),
                "{theme}: the breath is never dark"
            );
        }
    }
}
