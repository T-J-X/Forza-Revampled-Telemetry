use super::screen::{padded, Colors, CALM};
use super::*;
use crate::review::{
    sequence_frame, DriveContext, Driver, ReviewState, HELD_STATES, SEQUENCE_DT, SEQUENCE_FRAMES, STATES,
};
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{vec2, Color, Kit, LimiterStyle, LogoZone, Rect, TextStyle, Vec2, View};
use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

const THEME: ClusterTheme = ClusterTheme::KoenigseggGyro;
const TARGET: (u32, u32) = (3840, 2160);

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

/// The dash on wgpu's no-op device with the shipped fonts and tokens, to record what it draws. The
/// dash gates do the same for the registry's layout; this bench also draws the compact one.
struct Bench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    kit: Kit,
    tokens: Tokens,
    target: Offscreen,
}

impl Bench {
    fn new() -> Self {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        let instance = wgpu::Instance::new(desc);
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tokens = Tokens::load(&root.join("data/design_tokens.json")).unwrap();
        let mut kit = Kit::new(&device, &queue, tokens.clone()).unwrap();
        kit.fonts_mut().load_dir(&root.join("assets/fonts")).unwrap();
        kit.bind_font_roles();
        let target = Offscreen::new(&device, TARGET.0, TARGET.1);
        Self {
            device,
            queue,
            kit,
            tokens,
            target,
        }
    }

    /// A dash that has seen `packet` for a second.
    fn settled(&mut self, packet: &FH6TelemetryData, config: &AppConfig) -> KoenigseggGyro {
        let mut dash = KoenigseggGyro::new(&mut self.kit.setup(&self.device, &self.queue, None));
        self.drive(&mut dash, &mut Driver::new(), packet, config, 61);
        dash
    }

    /// Shows `dash` the same `packet` for some `frames` more.
    fn drive(
        &self,
        dash: &mut KoenigseggGyro,
        driver: &mut Driver,
        packet: &FH6TelemetryData,
        config: &AppConfig,
        frames: usize,
    ) {
        let palette = Palette::family(&self.tokens, crate::registry::entry(THEME).unwrap().family.key());
        let logo = Logo {
            custom_name: "TJX".to_owned(),
            zone: LogoZone::Name,
            ..Logo::default()
        };
        let ctx = DriveContext {
            config,
            palette: &palette,
            tokens: &self.tokens,
            fonts: self.kit.font_choice(None),
            logo: &logo,
            view: View::Cockpit,
            limiter_style: LimiterStyle::Strobe,
        };
        for _ in 0..frames {
            driver.step(dash, packet, &ctx, SEQUENCE_DT);
        }
    }

    /// Records the frame `draw` makes at `anchor`, once every glyph in it is in the atlas, and returns
    /// where it drew and its fingerprint.
    fn record(&mut self, anchor: Vec2, draw: impl Fn(&mut Painter<'_>, &Layout)) -> (Rect, u64) {
        self.read(anchor, draw, |scene| (scene.bounds(), scene.fingerprint()))
    }

    /// What `of` reads off the frame `draw` makes at `anchor`, once every glyph in it is in the atlas.
    fn read<T>(
        &mut self,
        anchor: Vec2,
        draw: impl Fn(&mut Painter<'_>, &Layout),
        of: impl Fn(&fh6_kit::Scene) -> T,
    ) -> T {
        let layout = Layout::centered(anchor, 1.0, TARGET);
        for _ in 0..64 {
            draw(&mut self.kit.begin_frame(&layout), &layout);
            let scene = self.kit.scene();
            if scene.missing_glyph_count() == 0 {
                assert_eq!((scene.dropped(), scene.non_finite_count()), (0, 0));
                return of(scene);
            }
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            self.kit.render(
                &self.device,
                &self.queue,
                &mut encoder,
                self.target.view(),
                OFFSCREEN_FORMAT,
                TARGET,
                1.0,
            );
            self.queue.submit([encoder.finish()]);
            self.kit.frame_submitted();
        }
        panic!("glyphs still missing after 64 frames");
    }

    /// The two layouts of `dash`: the cockpit view's, and the compact one round the target's middle.
    fn both(&mut self, dash: &KoenigseggGyro) -> [(Rect, u64); 2] {
        [
            self.record(vec2(1920.0, 1835.0), |p, layout| dash.draw(p, layout)),
            self.record(vec2(1920.0, 1080.0), |p, layout| {
                dash.draw(
                    p,
                    &Layout {
                        compact: true,
                        ..*layout
                    },
                );
            }),
        ]
    }
}

fn states() -> impl Iterator<Item = &'static ReviewState> {
    STATES.iter().chain(&HELD_STATES)
}

/// The cars: a slow van, an ordinary one, the review car, a five-figure tachometer and an F1 car.
#[test]
fn both_layouts_draw_every_state_of_every_car_inside_their_box() {
    // A fill's soft edge stands 1.5 px outside its shape.
    const EDGE: f32 = 1.5;
    let mut bench = Bench::new();
    let boxes = [
        Rect::from_xywh(1200.0, 1515.0, 1440.0, 560.0),
        Rect::from_xywh(1320.0, 810.0, 1200.0, 540.0),
    ];
    for limiter in [4_500.0, 7_000.0, 8_700.0, 12_000.0, 20_500.0] {
        for state in states() {
            let dash = bench.settled(&state.telemetry_for(limiter), &AppConfig::default());
            for ((drawn, _), to) in bench.both(&dash).into_iter().zip(boxes) {
                let name = state.name;
                assert!(
                    drawn.min.x >= to.min.x - EDGE && drawn.min.y >= to.min.y - EDGE,
                    "{name} at {limiter}: {drawn:?} leaves {to:?}"
                );
                assert!(
                    drawn.max.x <= to.max.x + EDGE && drawn.max.y <= to.max.y + EDGE,
                    "{name} at {limiter}: {drawn:?} leaves {to:?}"
                );
            }
        }
    }
}

/// The driver can take the outside frame away. The display then stands where it stood, with all it shows,
/// and of the metal only its own rim is left. The switch works from one frame to the next, both ways.
#[test]
fn without_the_outside_frame_the_display_stays_as_it_is() {
    const ANCHOR: Vec2 = Vec2 { x: 1920.0, y: 1835.0 };
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut bench = Bench::new();
    let (on, mut off) = (AppConfig::default(), AppConfig::default());
    assert!(housing::shown(&on, THEME), "the frame is on by default");
    housing::set(&mut off, THEME, false);
    // Two dashes in the same car, with their renders; only one of them ever loses its frame.
    let mut pair = [(); 2].map(|()| {
        let dash = KoenigseggGyro::new(&mut bench.kit.setup(&bench.device, &bench.queue, Some(&assets)));
        (dash, Driver::new())
    });
    for (state, steer) in states().zip([0, 127, -127, 40].into_iter().cycle()) {
        let packet = FH6TelemetryData {
            steer,
            ..state.telemetry()
        };
        let what = format!("{}, steer {steer}", state.name);
        for (frames, config) in [(120, &off), (1, &on), (1, &off)] {
            for ((dash, driver), config) in pair.iter_mut().zip([config, &on]) {
                bench.drive(dash, driver, &packet, config, frames);
            }
            let [(switched, _), (framed, _)] = &pair;
            let rim = |p: &mut Painter<'_>| {
                p.translate(geom::FULL.pivot);
                framed.draw_rim(p, &geom::FULL);
            };
            let shows = |p: &mut Painter<'_>, layout: &Layout| switched.draw(p, layout);
            let wanted = |p: &mut Painter<'_>, layout: &Layout| {
                if housing::shown(config, THEME) {
                    framed.draw(p, layout);
                } else {
                    p.scoped(|p| {
                        rim(p);
                        framed.draw_screen(p, &geom::FULL);
                    });
                }
            };
            // Once round fills the atlas, so that the frames compared next were recorded with the same one.
            bench.record(ANCHOR, shows);
            bench.record(ANCHOR, wanted);
            assert_eq!(bench.record(ANCHOR, shows).1, bench.record(ANCHOR, wanted).1, "{what}");

            // The rim ends 15 px outside the glass, turned with the wheel round the middle of the screen.
            let (drawn, _) = bench.record(ANCHOR, |p, _| p.scoped(rim));
            let (s, c) = framed.motion.frame.angle().sin_cos();
            let [x, y] = [320.0 + hardware::RIM, 192.0 + hardware::RIM];
            let half = vec2(x * c + y * s.abs(), y * c + x * s.abs());
            for (at, edge) in [
                (drawn.min, vec2(1920.0, 1790.0) - half),
                (drawn.max, vec2(1920.0, 1790.0) + half),
            ] {
                let off = at - edge;
                assert!(off.x.abs() <= 2.5 && off.y.abs() <= 2.5, "{what}: {drawn:?}");
            }
        }
    }
}

/// A warm frame allocates nothing in the two forms the shared gate does not draw: the full layout without
/// its outside frame, and the compact one.
#[test]
fn warm_frames_of_the_other_two_forms_allocate_nothing() {
    let seen = allocation_counter::measure(|| drop(std::hint::black_box(vec![0_u8; 64])));
    assert!(seen.count_total > 0, "the counter is not this program's allocator");

    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut bench = Bench::new();
    let palette = Palette::family(&bench.tokens, crate::registry::entry(THEME).unwrap().family.key());
    let logo = Logo {
        custom_name: "TJX".to_owned(),
        zone: LogoZone::Name,
        ..Logo::default()
    };
    let mut off = AppConfig::default();
    housing::set(&mut off, THEME, false);
    for (config, compact, middle) in [(off, false, 1835.0), (AppConfig::default(), true, 1080.0)] {
        let anchor = vec2(1920.0, middle);
        let layout = Layout {
            compact,
            ..Layout::centered(anchor, 1.0, TARGET)
        };
        let mut dash = KoenigseggGyro::new(&mut bench.kit.setup(&bench.device, &bench.queue, Some(&assets)));
        let mut driver = Driver::new();
        // The first round warms the glyph atlas; the second reads slightly other values, so that a cache
        // keyed by value would miss.
        for round in [0.0, 1.0] {
            let frames = (0..SEQUENCE_FRAMES).map(sequence_frame);
            for (i, packet) in frames.chain(states().map(ReviewState::telemetry)).enumerate() {
                let packet = FH6TelemetryData {
                    current_engine_rpm: packet.current_engine_rpm + 7.0 * round,
                    speed_ms: packet.speed_ms * (1.0 + 0.003 * round),
                    steer: 40,
                    ..packet
                };
                let ctx = DriveContext {
                    config: &config,
                    palette: &palette,
                    tokens: &bench.tokens,
                    fonts: bench.kit.font_choice(None),
                    logo: &logo,
                    view: View::Cockpit,
                    limiter_style: LimiterStyle::Strobe,
                };
                let kit = &mut bench.kit;
                let info = allocation_counter::measure(|| {
                    driver.step(&mut dash, &packet, &ctx, SEQUENCE_DT);
                    std::hint::black_box(dash.animating());
                    dash.draw(&mut kit.begin_frame(&layout), &layout);
                });
                if round > 0.0 {
                    assert_eq!(info.count_total, 0, "compact {compact}, frame {i}");
                } else {
                    bench.record(anchor, |p, l| dash.draw(p, &Layout { compact, ..*l }));
                }
            }
        }
    }
}

/// Every reading this dash carries changes both layouts (the dash gates see only the full one).
#[test]
fn both_layouts_show_every_live_value() {
    type Change = fn(&mut FH6TelemetryData);
    let changes: [(&str, Change); 9] = [
        ("revs", |t| t.current_engine_rpm += 700.0),
        ("gear", |t| t.gear = 3),
        ("speed", |t| t.speed_ms += 4.0),
        ("throttle", |t| t.accel = 200),
        ("brake", |t| t.brake = 90),
        ("power", |t| t.power_watts *= 0.5),
        ("boost", |t| t.boost_psi *= 0.5),
        ("steer", |t| t.steer = 60),
        ("limiter", |t| t.current_engine_rpm = 8_690.0),
    ];
    let mut bench = Bench::new();
    let config = AppConfig::default();
    let mut cruise = STATES[1].telemetry();
    cruise.boost_psi = 12.0;
    let still = bench.settled(&cruise, &config);
    for (name, change) in changes {
        let mut packet = cruise.clone();
        change(&mut packet);
        let dash = bench.settled(&packet, &config);
        // Once round fills the atlas, so that the frames compared next were recorded with the same one.
        bench.both(&dash);
        let (now, then) = (bench.both(&dash), bench.both(&still));
        assert_eq!(bench.both(&still), then, "{name}: the same frame twice");
        for (layout, k) in [("full", 0), ("compact", 1)] {
            assert_ne!(now[k].1, then[k].1, "{name} does not show in the {layout} layout");
        }
    }
}

/// The lamps stand where the lateral G puts them on the first frame: nothing sweeps over the metal when
/// the dash comes on in a bend, or comes back after a gap.
#[test]
fn the_light_is_in_place_on_the_first_frame_and_after_a_gap() {
    let mut bench = Bench::new();
    let config = AppConfig::default();
    let (bend, straight) = (STATES[3].telemetry(), STATES[0].telemetry());
    let mut settled = bench.settled(&bend, &config);
    bench.drive(&mut settled, &mut Driver::new(), &bend, &config, 120);
    let placed = |dash: &KoenigseggGyro| (dash.light.angle() - settled.light.angle()).abs() < 1e-3;
    let mut dash = KoenigseggGyro::new(&mut bench.kit.setup(&bench.device, &bench.queue, None));
    bench.drive(&mut dash, &mut Driver::new(), &bend, &config, 1);
    assert!(placed(&dash), "on the first frame it stands at {}", dash.light.angle());
    bench.drive(&mut dash, &mut Driver::new(), &straight, &config, 120);
    assert!(!placed(&dash) && !dash.animating());
    // A new driver's first step takes no notice of the last one's time, so the race flag makes the gap.
    let mut driver = Driver::new();
    let mut paused = straight.clone();
    paused.is_race_on = 0;
    bench.drive(&mut dash, &mut driver, &paused, &config, 1);
    bench.drive(&mut dash, &mut Driver::new(), &bend, &config, 1);
    assert!(placed(&dash), "after a gap it stands at {}", dash.light.angle());
}

/// Level has no lag: on every frame of a sweep from lock to lock, while the frame is still on its way
/// too, the ring and all that stands in it is drawn just as with the wheel straight, by itself and in
/// the whole screen, whose own pieces lean.
#[test]
fn the_core_stays_level_while_the_wheel_sweeps_from_lock_to_lock() {
    let mut bench = Bench::new();
    let config = AppConfig::default();
    // Standing, so that no trip figure counts on.
    let mut packet = STATES[0].telemetry();
    let mut dash = KoenigseggGyro::new(&mut bench.kit.setup(&bench.device, &bench.queue, None));
    let mut driver = Driver::new();
    bench.drive(&mut dash, &mut driver, &packet, &config, 61);
    let layouts = [geom::FULL, geom::COMPACT];
    let core = |bench: &mut Bench, dash: &KoenigseggGyro| {
        layouts.map(|g| {
            let c = Colors::new(&dash.palette, dash.face, &g);
            bench.read(
                vec2(1920.0, 1080.0),
                |p, _| dash.draw_core(p, &g, &c),
                fh6_kit::Scene::piece_prints,
            )
        })
    };
    let screen = |bench: &mut Bench, dash: &KoenigseggGyro| {
        layouts.map(|g| {
            bench.read(
                vec2(1920.0, 1080.0),
                |p, _| dash.draw_screen(p, &g),
                fh6_kit::Scene::piece_prints,
            )
        })
    };
    // The longest run of pieces that two frames draw alike. The core's follow each other, so in the whole
    // screen it is never shorter than they are.
    let alike = |a: &[u64], b: &[u64]| {
        let count = |(most, run): (usize, usize), (a, b)| {
            let run = if a == b { run + 1 } else { 0 };
            (most.max(run), run)
        };
        a.iter().zip(b).fold((0, 0), count).0
    };
    // Once round fills the atlas.
    core(&mut bench, &dash);
    screen(&mut bench, &dash);
    let (level, straight) = (core(&mut bench, &dash), screen(&mut bench, &dash));
    let (mut least, mut most) = (0.0_f32, 0.0_f32);
    for steer in (-127..=127).step_by(8).chain((-127..=127).rev().step_by(16)) {
        packet.steer = steer;
        bench.drive(&mut dash, &mut driver, &packet, &config, 1);
        assert_eq!(core(&mut bench, &dash), level, "steer {steer}");
        let lean = dash.motion.frame.angle().to_degrees();
        for ((whole, then), part) in screen(&mut bench, &dash).iter().zip(&straight).zip(&level) {
            let same = alike(whole, then);
            assert_eq!(whole.len(), then.len());
            assert!(
                same >= part.len(),
                "at {lean} degrees {same} pieces stay level of {}",
                part.len()
            );
            assert!(
                lean.abs() < 0.1 || same < whole.len(),
                "at {lean} degrees nothing leans"
            );
        }
        (least, most) = (least.min(lean), most.max(lean));
    }
    assert!(least < -2.0 && most > 2.0, "the frame leaned {least} to {most}");
}

/// The driver's own display face keeps to the cells of the car's: a wider one is set smaller.
#[test]
fn a_wider_display_face_is_set_smaller() {
    let mut bench = Bench::new();
    let mut dash = bench.settled(&STATES[1].telemetry(), &AppConfig::default());
    let layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, TARGET);
    let p = bench.kit.begin_frame(&layout);
    assert_eq!(dash.figure_fit(&p), 1.0);
    dash.faces.digits = dash.faces.wide;
    let width = |font: FontId| p.measure("0", &TextStyle::new(font, 100.0)).width;
    let fit = dash.figure_fit(&p);
    assert!(fit < 1.0 && (width(dash.faces.wide) * fit - width(dash.faces.print)).abs() < 0.01);
}

/// Real is what board v5b passed with; Dark keeps every still part at 0.195; live light never moves.
#[test]
fn the_print_follows_the_face_light() {
    let pal = Palette::family(
        &Tokens::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/design_tokens.json")).unwrap(),
        PALETTE_KEY,
    );
    let near = |color: Color, want: f32| (color.luminance() - want).abs() < 0.002;
    for (face, print, logo) in [
        (FaceLight::Real, 0.45, 0.404),
        (FaceLight::Dim, 0.2962, 0.2807),
        (FaceLight::Dark, 0.195, 0.195),
    ] {
        for g in [geom::FULL, geom::COMPACT] {
            let c = Colors::new(&pal, face, &g);
            assert!(near(c.print, print) && near(c.lime, print), "{face:?}: {c:?}");
            assert!(near(c.logo, logo) && near(c.own, 0.195), "{face:?}: {c:?}");
            assert_eq!((c.ink, c.lamp), (pal.roles.ink, pal.shift_lamp()), "{face:?}");
            // The violets never look lit, and none is a still part over the cap.
            for violet in [c.ground, c.edge, c.cell, c.fan, c.band, c.tile, c.panel] {
                assert!(violet.luminance() <= 0.1005, "{face:?}: {violet:?}");
            }
        }
    }
    assert_eq!(
        Colors::new(&pal, FaceLight::Real, &geom::COMPACT).ground.luminance(),
        0.0
    );
}

#[test]
fn padded_digits_keep_the_leading_zeros() {
    let mut b = [0u8; 5];
    assert_eq!(padded(0, 4, &mut b), "0000");
    assert_eq!(padded(8250, 4, &mut b), "8250");
    assert_eq!(padded(12_345, 4, &mut b), "12345");
    assert_eq!(padded(7, 3, &mut b), "007");
    assert_eq!(padded(-3, 3, &mut b), "000");
    assert_eq!(padded(i64::MAX, 3, &mut b), "99999");
}

#[test]
fn only_the_arrows_heads_follow_the_limiter_style() {
    crate::no_gpu::assert_follows_the_limiter_style(THEME, KoenigseggGyro::new, |dash, _| {
        vec![Some(dash.head_light(dash.palette.shift_lamp()))]
    });
}

/// An engine that bounces off its limiter by 3, 5 and 8 %: the heads keep the driver's style, and the
/// ring stays at the peak.
#[test]
fn a_bounce_off_the_limiter_leaves_the_light_alone() {
    crate::no_gpu::assert_holds_through_a_bounce(THEME, KoenigseggGyro::new, |dash, _| {
        vec![Some(dash.head_light(dash.palette.shift_lamp()))]
    });
    crate::no_gpu::assert_rev_light_stays_through_a_bounce(THEME, KoenigseggGyro::new, |dash| dash.motion.revs.fill);
}

/// The shift is the brightest moment: while the limiter look holds no lit cell is above 0.50, and
/// that light is the same on all its frames, in every style.
#[test]
fn the_rings_lit_cells_calm_down_on_the_limiter() {
    for style in LimiterStyle::ALL {
        let (mut calm, mut full) = (0, 0);
        crate::no_gpu::drive_held(THEME, KoenigseggGyro::new, style, |i, dash, _| {
            let held = dash.sig.limiter_held;
            *(if held { &mut calm } else { &mut full }) += 1;
            for color in [dash.palette.roles.ink, dash.palette.shift_lamp()] {
                let light = dash.cell_light(color).luminance();
                let want = if held {
                    CALM.min(color.luminance())
                } else {
                    color.luminance()
                };
                assert!((light - want).abs() < 0.01, "{style}, frame {i}: {light}, not {want}");
            }
        });
        assert!(
            calm >= 27 && full >= 27,
            "{style}: {calm} frames on the limiter, {full} off it"
        );
    }
}

/// The maker's lettering is where the panel cuts it out of the shared picture of its logo: nothing of
/// the crest comes with it, no letter is cut, and the added line and dot run through none.
#[test]
fn the_makers_lettering_is_cut_from_its_logo() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/logos/koenigsegg_dial.png");
    let bytes = std::fs::read(path).expect("the maker's logo ships in assets/logos");
    let (w, h, rgba) = fh6_kit::images::decode_png(&bytes).expect("a PNG");
    assert_eq!((w, h), geom::MAKER_ART, "a new picture: measure its letters again");
    let inked = |x: u32, y: u32| rgba[((y * w + x) * 4 + 3) as usize] > 127;
    let (cut, want) = (geom::MAKER_CUT, geom::MAKER_BOX);
    let [left, right, top, foot] = [cut.min.x, cut.max.x, cut.min.y, cut.max.y].map(|v| v as u32);
    let ink = |along: &dyn Fn(u32) -> bool, from: u32, to: u32| {
        let lit: Vec<u32> = (from..to).filter(|&v| along(v)).collect();
        (lit[0] as f32, lit[lit.len() - 1] as f32 + 1.0)
    };
    let (x0, x1) = ink(&|x| (top..foot).any(|y| inked(x, y)), left, right);
    let (y0, y1) = ink(&|y| (left..right).any(|x| inked(x, y)), top, foot);
    for (got, want) in [(x0, want.min.x), (x1, want.max.x), (y0, want.min.y), (y1, want.max.y)] {
        assert!((got - want).abs() <= 1.0, "the letters end at {got}, not {want}");
    }
    assert!(
        !(0..h).any(|y| inked(left, y) || inked(right - 1, y)),
        "the cut runs through ink"
    );
    for [left, right, top, foot] in geom::MAKER_BARS {
        let y = ((top + foot) / 2.0) as u32;
        assert!(
            !(left as u32 + 3..right as u32 - 2).any(|x| inked(x, y)),
            "a bar at {left} crosses a letter"
        );
    }
}

/// Each car's mark stands on the panel in both layouts: its brand's own picture, and on the maker's cars
/// the lettering alone. A picture that is not the one the letters were measured on is drawn whole.
#[test]
fn the_panel_carries_each_cars_own_mark() {
    let mut bench = Bench::new();
    let mut dash = bench.settled(&STATES[1].telemetry(), &AppConfig::default());
    let mut art = |(w, h): (u32, u32)| {
        let white = vec![255; (w * h * 4) as usize];
        let images = bench.kit.images_mut();
        Some(images.upload_rgba8(&bench.device, &bench.queue, w, h, &white, "a logo"))
    };
    let (maker, badge) = (art(geom::MAKER_ART), art((1024, 1024)));
    for g in [geom::FULL, geom::COMPACT] {
        let c = Colors::new(&dash.palette, FaceLight::Real, &g);
        let mut panel = |image, brand: &str, name: &str, zone| {
            dash.show_logo(&Logo {
                image,
                brand_name: brand.to_owned(),
                custom_name: name.to_owned(),
                zone,
                ..Logo::default()
            });
            bench.record(vec2(1920.0, 1080.0), |p, _| dash.draw_panel(p, &g, &c))
        };
        let (bare, _) = panel(None, "", "", LogoZone::Brand);
        for zone in [LogoZone::Brand, LogoZone::Name, LogoZone::Both] {
            for (image, name) in [
                (maker, "TJX"),
                (maker, ""),
                (badge, "TJX"),
                (None, "A Long Driver Name"),
            ] {
                let (own_box, own) = panel(image, " koenigsegg", name, zone);
                let (other_box, other) = panel(image, "Porsche", name, zone);
                assert_eq!(
                    (own_box, other_box),
                    (bare, bare),
                    "{zone:?}, {name:?}: a mark leaves the panel"
                );
                // The driver's name alone looks the same on every car, and so does a whole picture.
                let lettering = image == maker && (zone != LogoZone::Name || name.is_empty());
                let wordmark = image.is_none() && zone != LogoZone::Name;
                assert_eq!(own != other, lettering || wordmark, "{zone:?}, {name:?}, {image:?}");
            }
        }
    }
}
