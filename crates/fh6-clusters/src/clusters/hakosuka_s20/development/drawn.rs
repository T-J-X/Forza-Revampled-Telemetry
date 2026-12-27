//! What the drawing code records on wgpu's no-op backend: no card and no picture, but the place of every
//! shape and letter. One test, left out of the usual run, draws the board's states on the card to lay them
//! over the board.
#![allow(clippy::expect_used, reason = "test harness: a setup step that fails should say so")]
use super::counter::Counters;
use super::drum::Drum;
use super::lamps::Lamps;
use super::lights;
use super::print::{Print, DARK, LEVEL, SMALL, SPEEDO, TACH};
use super::scale::{Face, Zone};
use super::wheels::{Wheels, SLOT};
use fh6_core::AppConfig;
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{vec2, Color, Gear, Kit, Layout, LimiterStyle, Painter, Rect, Signals, SpeedUnit, Tokens, Vec2, View};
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
        Self::on(&device, &queue)
    }

    fn on(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let tokens = Tokens::default();
        let mut kit = Kit::new(device, queue, tokens.clone()).expect("kit");
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for face in ["fonts/barlow-condensed", "fonts/barlow-semi-condensed"] {
            kit.fonts_mut().load_dir(&assets.join(face)).expect(face);
        }
        let (print, wheels) = {
            let mut setup = kit.setup(device, queue, Some(&assets));
            let print = Print::new(&mut setup);
            (print, Wheels::new(&mut setup, &print))
        };
        let layout = crate::placement::layout(
            fh6_core::theme::ClusterTheme::HakosukaS20,
            &AppConfig::default(),
            &tokens,
            View::Cockpit,
            (3840, 2160),
        );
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

/// The lamps of an engine that turns `rpm`, shifts at 8,439 and is cut at 8,700.
fn lamps(rpm: f32, handbrake: f32) -> Lamps {
    let limit = rpm >= 8_600.0;
    let sig = Signals {
        rpm,
        shift_rpm: 8_439.0,
        limiter_rpm: 8_700.0,
        on_limiter: limit,
        limiter_held: limit,
        handbrake,
        ..Signals::default()
    };
    let mut lamps = Lamps::default();
    lamps.update(&sig, LimiterStyle::Strobe, 120.0, 0.0, 1.0 / 60.0);
    lamps
}

#[test]
fn every_lamp_burns_in_its_own_place() {
    let mut bench = Bench::new();
    let slot = vec2(44.0, 104.0);
    let b = bench.covers(|p, _, _| lights::draw(p, &lamps(8_500.0, 0.0)));
    within(b, SLOT, slot);
    let b = bench.covers(|p, _, _| lights::draw(p, &lamps(5_000.0, 1.0)));
    within(b, lights::BRAKE.0, vec2(12.0, 12.0));
    // On the limiter the line stays in the slot and the jewel in its lens: together they reach from the
    // jewel to the slot's right edge.
    let b = bench.covers(|p, _, _| lights::draw(p, &lamps(8_680.0, 0.0)));
    let jewel = lights::JEWEL.0;
    assert!((b.min.x - (jewel.x - lights::JEWEL.1)).abs() < 3.0, "{b:?}");
    assert!((b.max.x - (SLOT.x + 43.0)).abs() < 3.0, "{b:?}");
}

/// The live parts alone, on black at 4K, in the board's states:
/// `HAKOSUKA_LOOK=<folder> cargo test -p fh6-clusters --lib the_live_parts_on_black -- --ignored`, on the
/// card's light lane.
#[test]
#[ignore = "draws on the graphics card"]
fn the_live_parts_on_black() {
    let Some(folder) = std::env::var_os("HAKOSUKA_LOOK") else {
        return;
    };
    let card = fh6_gpu::GpuContext::headless().expect("a graphics card");
    let mut bench = Bench::on(&card.device, &card.queue);
    let size = bench.layout.target;
    let target = Offscreen::new(&card.device, size.0, size.1);
    let (revs, speed) = (Face::revs(8_700.0), Face::speed(SpeedUnit::Mph, false));
    let zone = Zone::revs(&revs, 8_439.0, 8_700.0);
    for (name, rpm, handbrake, gear, trip, odo) in [
        (
            "cruise",
            5_200.0,
            0.0,
            4,
            [0.0, 1.0, 9.0, 4.0],
            [0.0, 4.0, 5.0, 2.0, 4.0],
        ),
        (
            "shift",
            8_500.0,
            0.0,
            5,
            [0.0, 3.0, 3.0, 9.2],
            [0.0, 4.0, 5.0, 3.0, 9.0],
        ),
        (
            "limiter",
            8_680.0,
            0.0,
            5,
            [0.0, 3.0, 4.0, 0.0],
            [0.0, 4.0, 5.0, 3.0, 9.0],
        ),
        (
            "drift",
            7_100.0,
            1.0,
            3,
            [0.0, 4.0, 1.0, 8.2],
            [0.0, 4.0, 5.0, 4.0, 6.0],
        ),
        (
            "tenth",
            7_100.0,
            0.0,
            10,
            [0.0, 4.0, 1.0, 8.2],
            [0.0, 4.0, 5.0, 4.0, 6.0],
        ),
    ] {
        let (lamps, drum) = (lamps(rpm, handbrake), Drum::new(Gear::Forward(gear)));
        let mut picture = None;
        for _ in 0..16 {
            {
                let (print, wheels) = (bench.print, bench.wheels);
                let p = &mut bench.kit.begin_frame(&bench.layout);
                print.tach(p, &revs, zone.as_ref(), lamps.zone(), LEVEL);
                print.speedo(p, &speed, SpeedUnit::Mph, LEVEL);
                print.small(p, LEVEL);
                print.names(p, LEVEL);
                wheels.counters(p, &Counters { trip, odo });
                wheels.gear(p, &drum, lights::gear(&lamps));
                lights::draw(p, &lamps);
            }
            let missing = bench.kit.scene().missing_glyph_count();
            let mut encoder = card
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            bench.kit.render(
                &card.device,
                &card.queue,
                &mut encoder,
                target.view(),
                OFFSCREEN_FORMAT,
                size,
                1.0,
            );
            target.copy_out(&mut encoder);
            card.queue.submit(Some(encoder.finish()));
            bench.kit.frame_submitted();
            picture = Some(target.read(&card.device).expect("readback"));
            if missing == 0 {
                break;
            }
        }
        let picture = picture.expect("a picture").over([0, 0, 0]);
        let file = Path::new(&folder).join(format!("live_{name}.png"));
        picture.save_png(&file).expect("saved");
    }
}
