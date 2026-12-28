//! R4 picture in optical pixels from the centre of the horizon.
//! Paint only light. The return in the bezel and the glass are separate.

use super::rect;
use super::scene::raster::{cap, Beam, PITCH};
use super::scene::road::Window;
use super::scene::{Phosphor, SLATS};
use fh6_kit::{vec2, Color, Glow, Gradient, Painter, Rect, Shape, Spread};

/// The same face, with a shallower deflection in the hood.
#[derive(Clone, Copy)]
pub(super) struct Tube {
    pub hood: bool,
    pub phosphor: Phosphor,
    pub beam: Beam,
}

impl Tube {
    /// Take the whole scan from the same update so a limiter edge cannot
    /// show the previous gear or pulse the whole horizon.
    pub fn capture(hood: bool, dash: &super::SynthwaveOutrun) -> Self {
        Self {
            hood,
            phosphor: dash.opts.phosphor,
            beam: Beam::from_rev(&dash.staging),
        }
    }

    /// The lit image only. Emit the warning after the fixed ink. Neither
    /// the strobe nor reduced flash affects the other picture commands.
    pub fn picture(self, p: &mut Painter<'_>, dash: &super::SynthwaveOutrun) {
        use super::{boot_slats, standby_level};
        use fh6_kit::Strobe;

        let speed = dash.speed.value().clamp(0, 999);
        let digits = Self::cells(speed);
        let phase = Strobe::LIMITER.limiter_light(&dash.strobe, dash.strobe.t(), dash.limiter_style);
        // A parked tube loses picture drive, never its opaque black
        // background. Keep the live fields, print dimmer and warning
        // independent of the thirty-second standby clock.
        let drive = standby_level(dash.parked);
        self.landscape(p, &dash.trail, drive);
        p.scoped(|p| {
            p.set_opacity(drive);
            self.road(p, dash);
            self.sun(p, boot_slats(dash.boot));
            self.horizon(p, digits);
            self.upshift(p, dash, digits);
        });
        self.indications(p, dash, phase);
    }

    /// The tube's background can enter standby without changing the
    /// driver's readings or the two isolated limiter bands.
    fn indications(self, p: &mut Painter<'_>, dash: &super::SynthwaveOutrun, phase: f32) {
        use super::readings::Pass;
        p.layer(
            fh6_kit::LayerOptions {
                bloom: Some(super::BLOOM),
                ..Default::default()
            },
            |p| self.primary(p, dash),
        );
        self.counters(p, dash, Pass::Values);
        self.counters(p, dash, Pass::Labels);
        self.warning(p, phase);
    }

    /// A gear change sends a two-pixel streak along the existing horizon.
    /// Bound each piece to the same gap as the chrome speed. The bright
    /// strip on a held limiter never receives a second moving light.
    fn pulse_spans(self, digits: usize, elapsed: f32, mut emit: impl FnMut(f32, f32, f32)) {
        use super::{PULSE_LEN, PULSE_S, PULSE_SPEED};
        if self.beam.held || !(0. ..PULSE_S).contains(&elapsed) {
            return;
        }
        let front = PULSE_SPEED * elapsed;
        let tail = (front - PULSE_LEN).max(0.);
        let edge = Window::new(self.hood).edge;
        let drive = 1. - elapsed / PULSE_S;
        for (a, b) in [
            (-front.min(edge), -tail),
            (tail, front.min(self.break_at(digits))),
            (tail.max(self.resume()), front.min(edge)),
        ] {
            if b > a {
                emit(a, b, drive)
            }
        }
    }

    fn resume(self) -> f32 {
        if self.hood {
            636.
        } else {
            630.
        }
    }

    fn upshift(self, p: &mut Painter<'_>, dash: &super::SynthwaveOutrun, digits: usize) {
        if dash.reduced_flash || !dash.gear.was_upshift() {
            return;
        }
        let tint = self.phosphor.show(Color::rgb_u32(0xffdbbe));
        self.pulse_spans(digits, dash.gear.since_change(), |x, end, drive| {
            p.fill(&Shape::rect(rect(x, 1., end - x, 2.)), tint.fade(drive));
        });
    }

    pub fn radius(self) -> f32 {
        if self.hood {
            116.
        } else {
            168.
        }
    }

    /// Leave the split in the chrome speed clear. The last 24 px taper
    /// into black. Measure from the right, where the number is anchored.
    fn break_at(self, digits: usize) -> f32 {
        let (anchor, height) = if self.hood { (626., 88.) } else { (620., 104.) };
        anchor - (height * (0.83 * digits.clamp(1, 3) as f32 + 0.38)).ceil() - 15.
    }

    /// Split up one chord. Adjacent spans meet at the same x. Overlapping
    /// the dim end over its own background would double the ghost exposure.
    fn visit(self, visible: usize, mut emit: impl FnMut(Rect, Color)) {
        for k in 0..visible.min(SLATS) {
            let bar = self.beam.bar(k, self.hood);
            let [core, end] = self.beam.ink(k).map(|c| self.phosphor.show(c));
            let inside = bar.half_width - bar.tip;
            emit(rect(-inside, bar.top, 2. * inside, bar.bottom - bar.top), core);
            if bar.tip > 0. {
                for x in [-bar.half_width, inside] {
                    emit(rect(x, bar.top, bar.tip, bar.tip_bottom - bar.top), end);
                }
            }
        }
    }

    /// The grid can warm up at its own pace. Preserve the idle rise,
    /// but once revs build never hide a live slat behind that reveal.
    fn visible_slats(self, revealed: usize) -> usize {
        if self.beam.count > 1 {
            revealed.max(self.beam.count)
        } else {
            revealed
        }
    }

    pub fn sun(self, p: &mut Painter<'_>, revealed: usize) {
        let visible = self.visible_slats(revealed);
        let r = self.radius();
        p.scoped(|p| {
            p.clip(rect(-r, -r, 2. * r, r), 0.);
            p.fill(
                &Shape::circle(vec2(0., 0.), r),
                self.phosphor.show(Color::rgb_u32(0x06040a)),
            );
        });
        // Scatter comes before the writing beam. Keep the current of a
        // held disc independent of the signal that clocks the warning.
        self.visit(visible, |span, c| {
            p.glow(&Shape::rect(span), c, Glow::new(3.5, 0.25));
        });
        self.visit(visible, |span, c| {
            let low = c.intensity(0.85);
            let cycle = Gradient::linear(vec2(0., 0.), vec2(0., PITCH))
                .stop(0., c)
                .stop(0.5, c)
                .stop(0.5, low)
                .stop(1., low)
                .spread(Spread::Repeat);
            p.fill(&Shape::rect(span), cycle);
        });
    }

    pub fn horizon(self, p: &mut Painter<'_>, digits: usize) {
        let edge = Window::new(self.hood).edge;
        let stop = self.break_at(digits);
        let (ink, alpha) = if self.beam.shift && !self.beam.held {
            (0xffdbbe, 0.82)
        } else {
            (0xed97ad, 0.62)
        };
        let c = self.phosphor.show(Color::rgb_u32(ink)).fade(alpha);
        let fading = Gradient::linear(vec2(stop - 24., 0.), vec2(stop, 0.))
            .stop(0., c)
            .stop(1., c.fade(0.));
        p.fill(&Shape::rect(rect(-edge, 0., edge + stop, PITCH)), fading);
        let start = self.resume();
        p.fill(&Shape::rect(rect(start, 0., edge - start, PITCH)), c.fade(0.4));
        if let Some([x, y, w, h]) = self.beam.horizon(self.hood) {
            p.fill(
                &Shape::rect(rect(x, y, w, h)),
                self.phosphor.show(Color::rgb_u32(0xfffbed)),
            );
        }
    }

    /// Only the moving picture goes here. A return in the physical rim
    /// follows the same contacts after the hardware has been reviewed.
    pub fn road(self, p: &mut Painter<'_>, dash: &super::SynthwaveOutrun) {
        use super::scene::road::{chords, road_scans, trace, ROWS};
        use super::{boot_grid, finite_or};
        use crate::common::bezel::on_screen;
        use fh6_kit::Vec2;

        let w = Window::new(self.hood);
        let brake = finite_or(dash.sig.brake, 0.).clamp(0., 1.);
        let teal = Color::rgb_u32(0x1fc5bd);
        let c = self.phosphor.show(teal.lerp(Color::rgb_u32(0xe88032), brake));
        let lane = c.fade(on_screen(0.44 * 0.75));
        let scan = c.fade(on_screen(0.29 * 0.75));
        p.scoped(|p| {
            let opened = boot_grid(dash.boot);
            p.clip(rect(-w.edge, 0., 2. * w.edge * opened, w.bottom), 0.);
            let mut scratch = [Vec2::ZERO; ROWS + 2];
            for k in -16..=16 {
                trace(
                    w,
                    k,
                    dash.kappa.value(),
                    |pts| {
                        let strokes = chords(pts, &mut scratch);
                        if strokes.len() == 2 {
                            p.fill(&Shape::line(strokes[0], strokes[1], 2.), lane);
                        } else {
                            p.fill(
                                &Shape::Polyline {
                                    points: strokes,
                                    width: 2.,
                                    closed: false,
                                },
                                lane,
                            );
                        }
                    },
                    |_| {},
                );
            }
            // Distribute the scan in linear light after conversion from
            // the board. The two halves must sum to a single beam.
            let rows = road_scans(dash.distance, dash.road_contrast, w.bottom);
            for (i, power) in rows.into_iter().enumerate() {
                if power <= 0. {
                    continue;
                }
                let y = i as f32 * PITCH;
                let span = w.width_at(y + PITCH * 0.5);
                p.fill(&Shape::rect(rect(-span, y, span * 2., PITCH)), scan.fade(power));
            }
        });
    }

    /// Paint after the picture. The cap has no wall return, no glow
    /// and no copy in the road. Only its two bands follow the clock.
    pub fn warning(self, p: &mut Painter<'_>, level: f32) {
        let off = Color::rgb_u32(0x08050c);
        let light = if self.beam.held { level.clamp(0., 1.) } else { 0. };
        let ink = self.phosphor.show(off.lerp(Color::rgb_u32(0xfffbed), light));
        for [x, y, w, h] in cap(self.hood) {
            p.fill(&Shape::rect(rect(x, y, w, h)), ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(hood: bool, held: bool) -> Tube {
        Tube {
            hood,
            phosphor: Phosphor::P22,
            beam: Beam {
                count: SLATS,
                shift: true,
                held,
                reading_only: false,
                gain: if held { 0.60 } else { 1. },
            },
        }
    }

    #[test]
    fn the_streak_tracks_time_and_never_enters_the_speed_or_a_held_strip() {
        use super::super::{PULSE_LEN, PULSE_S, PULSE_SPEED};
        for hood in [true, false] {
            let edge = Window::new(hood).edge;
            let tube = sample(hood, false);
            for digits in 1..=3 {
                let mut seen = [false; 3];
                for i in 0..=175 {
                    let t = i as f32 * 0.001;
                    let mut length = 0.;
                    tube.pulse_spans(digits, t, |lo, hi, level| {
                        assert!(hi > lo && lo >= -edge && hi <= edge);
                        assert!(hi <= tube.break_at(digits) || lo >= tube.resume());
                        let zone = if hi <= 0. {
                            0
                        } else if lo < tube.resume() {
                            1
                        } else {
                            2
                        };
                        seen[zone] = true;
                        assert!((level - (1. - t / PULSE_S)).abs() < 1e-6 && level > 0.);
                        length += hi - lo;
                    });
                    assert!(length <= PULSE_LEN * 2. + 0.01);
                    if t < 0.03 {
                        assert!((length - 2. * PULSE_SPEED * t).abs() < 0.01)
                    }
                    sample(hood, true).pulse_spans(digits, t, |_, _, _| panic!("held"));
                }
                assert_eq!(seen, [true; 3]);
                for t in [f32::NAN, -0.1, PULSE_S, f32::INFINITY] {
                    tube.pulse_spans(digits, t, |_, _, _| panic!("outside pulse"));
                }
            }
        }
    }

    #[test]
    fn speed_break_preserves_the_horizon_on_both_large_tubes() {
        for hood in [false, true] {
            let tube = sample(hood, false);
            let breaks = [1, 2, 3].map(|digits| tube.break_at(digits));
            assert_eq!(breaks, if hood { [504., 431., 358.] } else { [479., 392., 306.] });
            assert!(breaks[2] - 24. > tube.radius());
            assert_eq!(tube.break_at(0), breaks[0]);
            assert_eq!(tube.break_at(99), breaks[2]);
            let cap_top = cap(hood)[0][1];
            assert!(cap_top >= Window::new(hood).top);
            assert_eq!(cap_top + 24. + PITCH, -tube.radius());
        }
    }

    #[test]
    fn scan_spans_do_not_overpaint_the_tip_or_any_other_scan() {
        for hood in [false, true] {
            for held in [false, true] {
                let tube = sample(hood, held);
                let mut bars = Vec::new();
                tube.visit(usize::MAX, |r, _| bars.push(r));
                assert_eq!(bars.len(), 3 * SLATS);
                for (n, spans) in bars.chunks_exact(3).enumerate() {
                    let (core, l, r) = (spans[0], spans[1], spans[2]);
                    assert_eq!(core.min.x, l.max.x);
                    assert_eq!(core.max.x, r.min.x);
                    assert_eq!(l.width(), r.width());
                    assert!(core.width() > 0.);
                    assert_eq!(r.height() - core.height(), if !hood && n < 7 { 4. } else { 0. });
                    if n > 0 {
                        assert!(r.max.y <= bars[(n - 1) * 3].min.y - PITCH);
                    }
                }
                for visible in 0..=SLATS {
                    let mut quiet = tube;
                    quiet.beam.reading_only = true;
                    let mut count = 0;
                    quiet.visit(visible, |r, _| {
                        assert_eq!(r.min.x, -r.max.x);
                        count += 1;
                    });
                    assert_eq!(count, visible);
                }
            }
        }
    }

    #[test]
    fn a_restarting_tube_shows_live_revs_and_resumes_the_rise_at_idle() {
        use super::super::scene::RevStaging;
        use crate::review::{IDLE_RPM, LIMITER_RPM, SHIFT_HELD};
        use fh6_kit::Signals;
        for hood in [false, true] {
            for quiet in [false, true] {
                let mut rev = RevStaging::default();
                let mut input = Signals {
                    race_on: true,
                    idle_rpm: IDLE_RPM,
                    limiter_rpm: LIMITER_RPM,
                    shift_rpm: fh6_kit::effective_shift_rpm(LIMITER_RPM, 0.97),
                    no_shift_cue: quiet,
                    ..Signals::default()
                };
                for rpm in [SHIFT_HELD.rpm, 6200., 2900., IDLE_RPM] {
                    input.rpm = rpm;
                    rev.update(&input, 0.75, 120.);
                    let tube = Tube {
                        beam: Beam::from_rev(&rev),
                        ..sample(hood, false)
                    };
                    let lit = tube.beam.count;
                    assert_eq!(lit == 1, rpm == IDLE_RPM);
                    assert_eq!(lit == SLATS, !quiet && rpm == SHIFT_HELD.rpm);
                    assert_eq!(tube.beam.reading_only, quiet);
                    for revealed in 0..=SLATS {
                        let visible = tube.visible_slats(revealed);
                        if rpm == IDLE_RPM {
                            assert_eq!(visible, revealed);
                        } else {
                            assert_eq!(visible, lit.max(revealed));
                        }
                    }
                    if quiet {
                        assert_eq!(tube.beam.bar(lit - 1, hood).tip, 0.);
                    }
                }
            }
        }
    }

    /// Feed the race transition directly. An ordinary host may hide the
    /// off packet, in which case the tube never restarts its warm-up.
    #[cfg(not(target_arch = "wasm32"))]
    fn check_sun_restart(
        kit: &mut fh6_kit::Kit,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        ctx: &crate::review::DriveContext<'_>,
        layout: &fh6_kit::Layout,
    ) {
        use super::super::{boot_slats, SynthwaveOutrun, BOOT_S};
        use crate::review::{Driver, LIMITER_HELD, SHIFT_HELD, STATES};
        let hood = ctx.view == fh6_kit::View::Hood;
        for (state, shift, held) in [
            (STATES[0], false, false),
            (SHIFT_HELD, true, false),
            (LIMITER_HELD, true, true),
        ] {
            let mut dash = SynthwaveOutrun::new(&mut kit.setup(device, queue, None));
            let mut driver = Driver::new();
            let mut data = state.telemetry();
            let mut scan = |dash: &SynthwaveOutrun| {
                let tube = Tube::capture(hood, dash);
                assert_eq!((tube.beam.shift, tube.beam.held), (shift, held));
                assert_eq!(tube.beam.count, if shift { SLATS } else { 1 });
                {
                    let mut p = kit.begin_frame(layout);
                    p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                    tube.sun(&mut p, boot_slats(dash.boot));
                }
                assert_eq!(kit.scene().dropped(), 0);
                (kit.scene().instance_count(), kit.scene().fingerprint())
            };
            driver.step(&mut dash, &data, ctx, 0.);
            let full = scan(&dash);
            driver.step(&mut dash, &data, ctx, 0.09);
            assert_eq!(scan(&dash), full);
            data.is_race_on = 0;
            driver.step(&mut dash, &data, ctx, 0.);
            data.is_race_on = 1;
            driver.step(&mut dash, &data, ctx, 0.);
            assert_eq!(dash.boot, 0.);
            let first = scan(&dash);
            if shift {
                assert_eq!(first, full, "restart hid the {} sun in {:?}", state.name, ctx.view);
            } else {
                assert!(first.0 < full.0);
            }
            for frame in 0..=49 {
                let dt = if frame == 0 { 0. } else { 1. / 60. };
                driver.step(&mut dash, &data, ctx, dt);
                let picture = scan(&dash);
                if shift || dash.boot >= BOOT_S {
                    assert_eq!(picture, full);
                } else if boot_slats(dash.boot) == 0 {
                    assert_eq!(picture, first);
                } else {
                    assert!(first.0 < picture.0 && picture.0 < full.0);
                }
            }
            assert_eq!(dash.boot, BOOT_S);
        }
    }

    /// Exercise telemetry through the real smoother, counters and picture.
    /// Holding the packet odometer fixed must not flatten a hill.
    #[cfg(not(target_arch = "wasm32"))]
    fn check_telemetry(kit: &mut fh6_kit::Kit, device: &wgpu::Device, queue: &wgpu::Queue) {
        use crate::review::{DriveContext, Driver, SEQUENCE_DT, STATES};
        use fh6_kit::{Cluster, LimiterStyle, View};

        let config = fh6_core::AppConfig::default();
        let tokens = kit.tokens().clone();
        let palette = fh6_kit::Palette::family(&tokens, "sciFi");
        let fonts = kit.font_choice(None);
        let logo = fh6_kit::Logo::default();
        for view in [View::Cockpit, View::Hood] {
            let layout = crate::placement::layout(
                fh6_core::ClusterTheme::SynthwaveOutrun,
                &config,
                &tokens,
                view,
                (3840, 2160),
            );
            let ctx = DriveContext {
                config: &config,
                palette: &palette,
                tokens: &tokens,
                fonts,
                logo: &logo,
                view,
                limiter_style: LimiterStyle::Strobe,
            };
            check_sun_restart(kit, device, queue, &ctx, &layout);
            let [flat, hill] = [0., 5.].map(|rise| {
                let mut dash = super::super::SynthwaveOutrun::new(&mut kit.setup(device, queue, None));
                let mut driver = Driver::new();
                for i in 0..38 {
                    let mut packet = STATES[1].telemetry();
                    packet.distance_traveled = 9800.;
                    packet.position_y = if (8..28).contains(&i) { rise } else { 0. };
                    driver.step(&mut dash, &packet, &ctx, SEQUENCE_DT);
                }
                assert_eq!(dash.counters.metres, 9800.);
                {
                    let mut painter = kit.begin_frame(&layout);
                    dash.draw(&mut painter, &layout);
                }
                (dash.ridge, kit.scene().fingerprint())
            });
            assert_ne!(flat.0, hill.0);
            assert_ne!(flat.1, hill.1);
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn the_complete_raster_keeps_the_limiter_clock_in_its_two_warning_bands() -> Result<(), Box<dyn std::error::Error>>
    {
        use fh6_core::AppConfig;
        use fh6_kit::{Kit, Tokens, View};
        use std::{
            future::Future,
            pin::pin,
            task::{Context, Poll, Waker},
        };

        fn ready<T>(future: impl Future<Output = T>) -> T {
            let mut future = pin!(future);
            let mut cx = Context::from_waker(Waker::noop());
            loop {
                if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
                    return v;
                }
                std::thread::yield_now();
            }
        }
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        let instance = wgpu::Instance::new(desc);
        let adapter = ready(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
        let (device, queue) = ready(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;
        let tokens =
            Tokens::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/design_tokens.json"))?;
        let layout = crate::placement::layout(
            fh6_core::theme::ClusterTheme::SynthwaveOutrun,
            &AppConfig::default(),
            &tokens,
            View::Hood,
            (3840, 2160),
        );
        let db = fh6_core::CarDatabase::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json"),
        )?;
        let reds = ["FERRARI", "PORSCHE"].map(|key| {
            let brand = db.brand_palette(key).expect("red factory palette");
            fh6_kit::Palette::factory(&tokens, brand, "sciFi")
        });
        let mut kit = Kit::new(&device, &queue, tokens)?;
        check_telemetry(&mut kit, &device, &queue);

        let mut record = |tube: Tube, drive: f32, body: bool| {
            {
                let mut p = kit.begin_frame(&layout);
                p.translate(vec2(1920., if tube.hood { 1724. } else { 1795. }));
                if body {
                    tube.sun(&mut p, SLATS);
                    tube.horizon(&mut p, 3);
                }
                tube.warning(&mut p, drive);
            }
            (kit.scene().instance_count(), kit.scene().fingerprint())
        };
        for hood in [false, true] {
            for phosphor in [Phosphor::P22, Phosphor::P31, Phosphor::P1, Phosphor::P3] {
                let mut shift = sample(hood, false);
                shift.phosphor = phosphor;
                let mut held = sample(hood, true);
                held.phosphor = phosphor;
                let dormant = record(shift, 1., false);
                assert_eq!(dormant.0, 2);
                assert_eq!(dormant, record(held, 0., false));
                assert_ne!(dormant.1, record(held, 1., false).1);
                let steady = record(shift, 0., true);
                assert!(steady.0 > SLATS * 3);
                assert_eq!(steady, record(shift, 1., true));
                let off = record(held, 0., true);
                let on = record(held, 1., true);
                assert_eq!(on.0, off.0);
                assert_ne!(on.1, off.1);
                assert_ne!(off.1, steady.1);
                assert_eq!(off, record(held, 0., true));
            }
        }
        // Record the two counter passes independently. A change to
        // Face light must leave the entire live command stream intact.
        let mut dash = {
            let mut setup = kit.setup(&device, &queue, None);
            super::super::SynthwaveOutrun::new(&mut setup)
        };
        use super::super::readings::Pass;
        use crate::common::face_light::FaceLight;
        use fh6_kit::{Gear, SpeedUnit};
        dash.sig.gear = Gear::Forward(5);
        dash.sig.race_on = true;
        dash.sig.car_ordinal = 120;
        dash.speed.update(133.);
        for hood in [false, true] {
            for unit in [SpeedUnit::Mph, SpeedUnit::Kmh] {
                dash.sig.unit = unit;
                // Check the current speed unit too, before fitting the R4
                // screen. It has to follow the same dimmer in both views.
                let geo = if hood {
                    &super::super::HOOD
                } else {
                    &super::super::COCKPIT
                };
                let [real, dim, dark] = [FaceLight::Real, FaceLight::Dim, FaceLight::Dark].map(|face| {
                    dash.face = face;
                    {
                        let mut p = kit.begin_frame(&layout);
                        dash.draw_speed(&mut p, geo);
                    }
                    kit.scene().fingerprint()
                });
                assert!(real != dim && dim != dark && real != dark);
                for secs in [0., 102.31, 5999.99] {
                    dash.counters.update(&dash.sig, 13840., secs, 212_500.);
                    let tube = sample(hood, false);
                    let mut read = |face, labels| {
                        dash.face = face;
                        {
                            let mut p = kit.begin_frame(&layout);
                            p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                            if labels {
                                tube.counters(&mut p, &dash, Pass::Labels);
                            } else {
                                tube.primary(&mut p, &dash);
                                tube.counters(&mut p, &dash, Pass::Values);
                            }
                        }
                        (kit.scene().instance_count(), kit.scene().fingerprint())
                    };
                    let real = read(FaceLight::Real, false);
                    let ink = read(FaceLight::Real, true);
                    assert!(real.0 > 18 && ink.0 >= 8);
                    for face in [FaceLight::Dim, FaceLight::Dark] {
                        assert_eq!(real, read(face, false));
                        let scaled = read(face, true);
                        assert_eq!(ink.0, scaled.0);
                        assert_ne!(ink.1, scaled.1);
                    }
                    assert_ne!(read(FaceLight::Dim, true).1, read(FaceLight::Dark, true).1);
                }
            }
        }
        // Only the moving picture is recorded here. Exercise both
        // openings, steering, braking and the periodicity of the road.
        for hood in [false, true] {
            let tube = sample(hood, false);
            dash.boot = super::super::BOOT_S;
            let mut road = |pos, bend, brake, contrast| {
                dash.distance = pos;
                dash.kappa = fh6_kit::Smoothed::new(bend, super::super::KAPPA_TAU);
                dash.sig.brake = brake;
                dash.road_contrast = contrast;
                {
                    let mut p = kit.begin_frame(&layout);
                    p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                    tube.road(&mut p, &dash);
                }
                assert_eq!(kit.scene().dropped(), 0);
                (kit.scene().instance_count(), kit.scene().fingerprint())
            };
            let rest = road(0., 0., 0., 1.);
            assert!(rest.0 > 33 && rest.0 < 100);
            assert_ne!(rest, road(2., 0., 0., 1.));
            assert_eq!(rest, road(4., 0., 0., 1.));
            assert_ne!(rest, road(0., 0., 1., 1.));
            assert_ne!(rest, road(0., 0.035, 0., 1.));
            assert_ne!(road(1., -0.035, 1., 1.), road(1., 0.035, 1., 1.));
            assert_eq!(road(1., -0.035, 0., 0.), road(3., -0.035, 0., 0.));
        }
        for hood in [false, true] {
            let tube = sample(hood, false);
            let mut profile = |trail: &super::super::scene::ElevationTrail| {
                {
                    let mut p = kit.begin_frame(&layout);
                    p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                    tube.landscape(&mut p, trail, 1.);
                }
                assert_eq!(kit.scene().dropped(), 0);
                assert!(kit.scene().instance_count() <= 30);
                kit.scene().fingerprint()
            };
            let mut trail = super::super::scene::ElevationTrail::default();
            let flat = profile(&trail);
            for k in 0..120 {
                trail.update(120, (k as f32 * 0.1).sin() * 15., k as f32 * 5.);
            }
            assert_ne!(flat, profile(&trail));
            trail.update(121, 20., 0.);
            assert_eq!(flat, profile(&trail));
        }
        // Exercise every light pattern through the combined picture.
        // Fitting the housing or switching the bezel must not move ink.
        use fh6_kit::{LimiterStyle, StrobeClock};
        dash.sig.gear = Gear::Forward(6);
        dash.speed.update(104.);
        dash.face = FaceLight::Real;
        dash.staging.slats.fill(true);
        dash.staging.shift = true;
        // A red car must not disguise the last step. Compare the commands
        // for the entire screen, including the road and warning cap. Feed
        // each factory palette directly so an accidental use of primary
        // is detected even when family colours normally mask that error.
        let own = dash.pal;
        for hood in [false, true] {
            let mut phases = |palette| {
                dash.pal = palette;
                dash.boot = super::super::BOOT_S;
                dash.limiter_style = LimiterStyle::Strobe;
                [(false, false), (true, false), (true, true)].map(|(shift, held)| {
                    dash.staging.slats[SLATS - 1] = shift;
                    dash.staging.shift = shift;
                    dash.staging.limiter = held;
                    dash.strobe = StrobeClock::default();
                    dash.strobe.update(held, 0.);
                    let tube = Tube::capture(hood, &dash);
                    assert_eq!(tube.beam.count, if shift { SLATS } else { SLATS - 1 });
                    {
                        let mut p = kit.begin_frame(&layout);
                        p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                        tube.picture(&mut p, &dash);
                    }
                    assert_eq!(kit.scene().dropped(), 0);
                    kit.scene().fingerprint()
                })
            };
            let expected = phases(own);
            assert_ne!(expected[0], expected[1]);
            assert_ne!(expected[1], expected[2]);
            for red in reds {
                assert_ne!(red.primary, own.primary);
                assert_eq!(expected, phases(red));
            }
        }
        dash.pal = own;
        let held = dash.staging;
        assert!(held.limiter && held.shift && held.lit_slats() == SLATS);
        for hood in [false, true] {
            dash.staging = held;
            // Park for long enough to reach minimum drive. The change
            // belongs to the picture only, even in the warning state.
            let mut scan = |parked, readouts| {
                dash.parked = parked;
                let tube = Tube::capture(hood, &dash);
                {
                    let mut p = kit.begin_frame(&layout);
                    p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                    if readouts {
                        tube.indications(&mut p, &dash, 1.)
                    } else {
                        tube.picture(&mut p, &dash)
                    }
                }
                assert_eq!(kit.scene().dropped(), 0);
                kit.scene().fingerprint()
            };
            assert_eq!(scan(0., true), scan(33., true));
            let awake = scan(0., false);
            assert_eq!(awake, scan(30., false));
            assert_ne!(awake, scan(31., false));
            assert_eq!(scan(32., false), scan(80., false));
            dash.parked = 0.;
            // Advance an actual gear transition. Suppressing the motion
            // cannot delay the new numeral or leave an old one behind.
            dash.staging.limiter = false;
            dash.gear.snap(Gear::Forward(5));
            dash.sig.gear = Gear::Forward(6);
            for _ in 0..3 {
                super::super::advance_gear(&mut dash.gear, &dash.sig, false, 1. / 60.);
            }
            assert!(dash.gear.was_upshift());
            let mut change = |reduced, held, readouts| {
                dash.reduced_flash = reduced;
                dash.staging.limiter = held;
                let tube = Tube::capture(hood, &dash);
                {
                    let mut p = kit.begin_frame(&layout);
                    p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                    if readouts {
                        tube.indications(&mut p, &dash, 1.)
                    } else {
                        tube.upshift(&mut p, &dash, 3)
                    }
                }
                (kit.scene().instance_count(), kit.scene().fingerprint())
            };
            assert!(change(false, false, false).0 >= 2);
            assert_eq!(change(true, false, false).0, 0);
            assert_eq!(change(false, true, false).0, 0);
            assert_eq!(change(true, false, true), change(false, false, true));
            dash.gear.snap(dash.sig.gear);
            let shift = dash.staging;
            assert!(shift.shift && !shift.limiter && shift.lit_slats() == SLATS);
            let mut capture = |staging, style, phase, housing, boot| {
                dash.staging = staging;
                dash.housing = housing;
                dash.boot = boot;
                dash.limiter_style = style;
                dash.strobe = StrobeClock::default();
                dash.strobe.update(staging.limiter, 0.);
                dash.strobe.update(staging.limiter, phase);
                let tube = Tube::capture(hood, &dash);
                {
                    let mut p = kit.begin_frame(&layout);
                    p.translate(vec2(1920., if hood { 1724. } else { 1795. }));
                    tube.picture(&mut p, &dash);
                }
                assert_eq!(kit.scene().dropped(), 0);
                (kit.scene().instance_count(), kit.scene().fingerprint())
            };
            let ready = super::super::BOOT_S;
            let plain = capture(shift, LimiterStyle::Strobe, 0., true, ready);
            assert!(plain.0 > 135);
            for style in LimiterStyle::ALL {
                assert_eq!(plain, capture(shift, style, 0.07, false, ready));
                assert_eq!(
                    capture(held, style, 0., true, ready),
                    capture(held, style, 0., false, ready)
                );
                let lit = capture(held, style, 0., true, ready);
                let later = capture(held, style, 0.07, true, ready);
                assert_ne!(plain.1, lit.1);
                if style == LimiterStyle::Steady {
                    assert_eq!(lit, later);
                } else {
                    assert_ne!(lit.1, later.1);
                }
            }
            // The decorative rise still plays at idle. Check the whole
            // picture at a fixed grid width for both high-rev states.
            for staged in [shift, held] {
                assert_eq!(
                    capture(staged, LimiterStyle::Steady, 0., true, 0.40),
                    capture(staged, LimiterStyle::Steady, 0., true, ready)
                );
            }
            let mut idle = super::super::scene::RevStaging::default();
            idle.slats[0] = true;
            let [starting, middle, complete] =
                [0., 0.60, ready].map(|t| capture(idle, LimiterStyle::Steady, 0., true, t));
            assert!(starting.0 < middle.0 && middle.0 < complete.0);
        }
        Ok(())
    }
}
