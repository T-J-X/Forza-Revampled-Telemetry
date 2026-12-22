//! Test support: a real dash driven through its own `update` on wgpu's no-op backend, with no GPU,
//! fonts or assets, for unit tests that read a dash's private state (`tests/dash_gates.rs` checks
//! what every dash draws in the same way).
use crate::registry;
use crate::review::{held_sequence_frame, DriveContext, Driver, HELD_SEQUENCE_FRAMES, SEQUENCE_DT};
use fh6_core::{AppConfig, ClusterTheme, LimiterStyle};
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, Kit, Logo, Palette, Tokens, View};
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
