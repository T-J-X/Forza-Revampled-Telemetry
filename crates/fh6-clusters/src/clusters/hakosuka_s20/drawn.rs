//! What the drawing code records on wgpu's no-op backend: no card and no picture, but the place of every
//! shape and letter.
#![allow(clippy::expect_used, reason = "test harness: a setup step that fails should say so")]
use super::counter::Counters;
use super::drum::Drum;
use super::print::{Print, DARK, LEVEL, SMALL, SPEEDO, TACH};
use super::scale::{Face, Zone};
use super::wheels::{Wheels, SLOT};
use fh6_core::AppConfig;
use fh6_kit::{vec2, Color, Gear, Kit, Layout, Painter, Rect, SpeedUnit, Tokens, Vec2, View};
use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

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

/// The dash's drawing code with the two faces it asks for, and nothing to see it on.
struct Bench {
    kit: Kit,
    layout: Layout,
    print: Print,
    wheels: Wheels,
}

impl Bench {
    fn new() -> Self {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        let adapter = wgpu::Instance::new(desc);
        let adapter = block_on(adapter.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("adapter");
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("device");
        let tokens = Tokens::default();
        let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("kit");
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for face in ["fonts/barlow-condensed", "fonts/barlow-semi-condensed"] {
            kit.fonts_mut().load_dir(&assets.join(face)).expect(face);
        }
        let (print, wheels) = {
            let mut setup = kit.setup(&device, &queue, Some(&assets));
            let print = Print::new(&mut setup);
            (print, Wheels::new(&mut setup, &print))
        };
        let layout = Layout::from_config(&AppConfig::default(), &tokens, View::Cockpit, (3840, 2160));
        Self {
            kit,
            layout,
            print,
            wheels,
        }
    }

    /// What `draw` covers, round the anchor. Nothing in it may be lost, missing or without a number.
    fn covers(&mut self, draw: impl Fn(&mut Painter<'_>, &Print, &Wheels)) -> Rect {
        draw(&mut self.kit.begin_frame(&self.layout), &self.print, &self.wheels);
        let scene = self.kit.scene();
        assert!(scene.instance_count() > 0);
        assert_eq!(
            (scene.dropped(), scene.missing_glyph_count(), scene.non_finite_count()),
            (0, 0, 0)
        );
        let (b, k) = (scene.bounds(), self.layout.scale);
        let at = |p: Vec2| vec2((p.x - self.layout.anchor.x) / k, (p.y - self.layout.anchor.y) / k);
        Rect::from_points(at(b.min), at(b.max))
    }
}

/// `inner` lies within `half` px of `centre` on each side.
#[track_caller]
fn within(inner: Rect, centre: Vec2, half: Vec2) {
    let (a, b) = (inner.min - centre, inner.max - centre);
    assert!(
        a.x >= -half.x && a.y >= -half.y && b.x <= half.x && b.y <= half.y,
        "{a:?} to {b:?}, beyond {half:?}"
    );
}

#[test]
fn every_print_stays_on_its_own_sheet() {
    let mut bench = Bench::new();
    // The sheet of a large dial has a radius of 172 px, that of a small one 55 px and a plate below.
    let large = vec2(172.0, 172.0);
    for limiter in [6_000.0, 8_700.0, 12_400.0, 21_000.0, f32::NAN] {
        let face = Face::revs(limiter);
        for zone in [Zone::revs(&face, 0.97 * limiter, limiter), None] {
            let b = bench.covers(|p, print, _| print.tach(p, &face, zone.as_ref(), 1.0, LEVEL));
            within(b, TACH, large);
        }
    }
    for (unit, doubled) in [
        (SpeedUnit::Mph, false),
        (SpeedUnit::Mph, true),
        (SpeedUnit::Kmh, false),
        (SpeedUnit::Kmh, true),
    ] {
        let face = Face::speed(unit, doubled);
        let b = bench.covers(|p, print, _| print.speedo(p, &face, unit, DARK));
        within(b, SPEEDO, large);
    }
    let b = bench.covers(|p, print, _| {
        print.small(p, LEVEL);
        print.names(p, LEVEL);
    });
    // All four together: from the first to the last dial, and no further than their sheets.
    let half = vec2(SMALL[3].x + 60.0, 0.5 * (SMALL[3].y - SMALL[0].y) + 60.0);
    within(b, vec2(0.0, 0.5 * (SMALL[0].y + SMALL[3].y)), half);
}

#[test]
fn what_turns_ends_at_the_edge_of_its_window() {
    let mut bench = Bench::new();
    for gear in [Gear::Reverse, Gear::Neutral, Gear::Forward(1), Gear::Forward(10)] {
        let mut drum = Drum::new(Gear::Forward(5));
        for _ in 0..12 {
            drum.update(gear, 1.0 / 60.0);
            let b = bench.covers(|p, _, wheels| wheels.gear(p, &drum, Color::WHITE));
            within(b, SLOT, vec2(44.0, 104.0));
        }
    }
    for turn in 0..10 {
        let tenths = 0.1 * turn as f32;
        let counters = Counters {
            trip: [0.0, 9.0 + tenths, 9.0 + tenths, 9.0 + tenths],
            odo: [0.0, 4.0, 5.0, 3.0 + tenths, 9.0 + tenths],
        };
        let b = bench.covers(|p, _, wheels| wheels.counters(p, &counters));
        // From the top of the trip counter's window to the foot of the odometer's.
        within(b, SPEEDO + vec2(0.0, 4.1), vec2(50.0, 60.0));
    }
}
