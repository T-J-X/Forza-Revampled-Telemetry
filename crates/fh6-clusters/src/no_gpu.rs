//! Test support: a real dash driven through its own `update` on wgpu's no-op backend, with no GPU,
//! fonts or assets, for unit tests that read a dash's private state (`tests/dash_gates.rs` checks
//! what every dash draws in the same way).
#![allow(
    clippy::expect_used,
    reason = "test harness: a setup step that fails should stop the test with its message"
)]
use crate::common::shift::LimiterLamps;
use crate::registry;
use crate::review::{
    held_sequence_frame, revs_bounce_frame, revs_car, DriveContext, Driver, HELD_LIMITER_FRAMES, HELD_SEQUENCE_FRAMES,
    REVS_BOUNCE_FRAMES, REVS_BOUNCE_PHASES, REVS_CUT_RPM, SEQUENCE_DT,
};
use fh6_core::{AppConfig, ClusterTheme, FH6TelemetryData, LimiterStyle};
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, Color, Kit, Logo, Palette, Tokens, View};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// `EngineMaxRpm` of the review car.
const LIMITER_RPM: f32 = 8700.0;
/// The longest step the host hands a dash (`fh6_osd::dyno::MAX_STEP`), so also the first after a pause.
const GAP_DT: f32 = 0.1;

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
    probe: impl FnMut(u32, &C, &Palette),
) {
    drive_held_with_a_gap(theme, make, style, None, probe);
}

/// [`drive_held`] with the dash hidden before frame `gap` (a pause menu): that frame's step is as long as
/// the host makes the first one after a pause.
pub(crate) fn drive_held_with_a_gap<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    style: LimiterStyle,
    gap: Option<u32>,
    probe: impl FnMut(u32, &C, &Palette),
) {
    let packets = (0..HELD_SEQUENCE_FRAMES).map(|i| {
        let dt = if gap == Some(i) { GAP_DT } else { SEQUENCE_DT };
        (held_sequence_frame(i, LIMITER_RPM), dt)
    });
    drive(theme, make, style, None, Driver::new(), packets, probe);
}

/// [`drive_held`] over the bounce sequence ([`revs_bounce_frame`]): an engine that drops off its
/// limiter by 3, 5 and 8% eight times a second.
pub(crate) fn drive_bounce<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    style: LimiterStyle,
    probe: impl FnMut(u32, &C, &Palette),
) {
    let packets = (0..REVS_BOUNCE_FRAMES).map(|i| (revs_bounce_frame(i), SEQUENCE_DT));
    drive(theme, make, style, None, Driver::with_revs(revs_car()), packets, probe);
}

/// The bounce sequence with its end: the driver lifts off the limiter in the top gear too, in frames
/// `REVS_BOUNCE_FRAMES..`, as the `falling` phase does it in 4th. In `palette`, or the family's own.
pub(crate) fn drive_bounce_to_its_end<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    palette: Option<Palette>,
    probe: impl FnMut(u32, &C, &Palette),
) {
    let falling = &REVS_BOUNCE_PHASES[3];
    let top = revs_bounce_frame(REVS_BOUNCE_FRAMES - 1);
    let lift = (falling.start..falling.end).map(|i| FH6TelemetryData {
        timestamp_ms: top.timestamp_ms + (i + 1 - falling.start) * 16,
        gear: top.gear,
        ..revs_bounce_frame(i)
    });
    let packets = (0..REVS_BOUNCE_FRAMES)
        .map(revs_bounce_frame)
        .chain(lift)
        .map(|packet| (packet, SEQUENCE_DT));
    let driver = Driver::with_revs(revs_car());
    drive(theme, make, LimiterStyle::Strobe, palette, driver, packets, probe);
}

/// Builds the dash with `make`, feeds it `packets` through `driver` with the limiter in `style`, in
/// `palette` (`None`: the family's own), and calls `probe` after every update.
fn drive<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    style: LimiterStyle,
    palette: Option<Palette>,
    mut driver: Driver,
    packets: impl Iterator<Item = (FH6TelemetryData, f32)>,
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
    let palette = palette.unwrap_or_else(|| Palette::family(&tokens, entry.family.key()));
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
    for (i, (packet, dt)) in (0..).zip(packets) {
        driver.step(&mut dash, &packet, &ctx, dt);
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

/// The dash's limiter light runs through an engine's bounce off the limiter (3, 5 and 8%, and 5%
/// in the top gear; [`revs_bounce_frame`]), for a dash on the car-aware revs. In Steady no light of
/// `lights` changes at all; the breath runs on from the first limiter frame: no light goes dark or
/// jumps (rev-limiter spec, the note under RL13). In Strobe the light between two bounces is the
/// steady light of the shift point, never a build-up colour.
#[allow(
    dead_code,
    reason = "the shipped dashes have a limiter look of its own; dashes in the making call it"
)]
pub(crate) fn assert_holds_through_a_bounce<C: Cluster>(
    theme: ClusterTheme,
    make: impl Fn(&mut Setup<'_>) -> C,
    lights: impl Fn(&C, &Palette) -> Vec<Option<Color>>,
) {
    // 2 Hz at 40% depth moves the light by at most 5.3% of what it shows, from one frame to the
    // next; a breath that starts again jumps by up to 40%.
    for (style, step) in [(LimiterStyle::Steady, 0.001), (LimiterStyle::Breath, 0.06)] {
        let mut last: Option<(u32, Vec<f32>)> = None;
        drive_bounce(theme, &make, style, |i, dash, pal| {
            let bouncing = REVS_BOUNCE_PHASES
                .iter()
                .any(|p| p.name.contains("bounce") && (p.start..p.end).contains(&i));
            if !bouncing {
                return;
            }
            let now: Vec<f32> = lights(dash, pal)
                .iter()
                .map(|c| c.map_or(0.0, |c| c.luminance() * c.a))
                .collect();
            assert!(
                now.iter().all(|&v| v > 0.0),
                "{theme}: {style}, bounce frame {i} has a dark light: {now:?}"
            );
            if let Some((at, before)) = &last {
                let still = *at + 1 != i
                    || before
                        .iter()
                        .zip(&now)
                        .all(|(b, n)| (b - n).abs() <= step * b.max(*n) + 1e-4);
                assert!(
                    still,
                    "{theme}: {style}, bounce frame {i} jumps from {before:?} to {now:?}"
                );
            }
            last = Some((i, now));
        });
        assert!(last.is_some(), "{theme}: {style}: no bounce frame was seen");
    }
    let shown = |c: &Option<Color>| c.map_or(0.0, |c| c.luminance() * c.a);
    let bounces = REVS_BOUNCE_PHASES[0].start..REVS_BOUNCE_PHASES[2].end;
    let (mut shift, mut seen) = (Vec::new(), 0_u32);
    drive_bounce(theme, &make, LimiterStyle::Strobe, |i, dash, pal| {
        let rpm = revs_bounce_frame(i).current_engine_rpm;
        if rpm >= fh6_kit::LIMITER_OUT_PCT * REVS_CUT_RPM {
            return;
        }
        let now = lights(dash, pal);
        if i < bounces.start {
            // The last frame before the limiter: past the shift point, steady.
            shift = now;
        } else if bounces.contains(&i) {
            seen += 1;
            assert!(
                now.iter()
                    .zip(&shift)
                    // A light that is dark at the shift point is the limiter's own: it holds.
                    .filter(|(_, s)| shown(s) > 0.0)
                    .all(|(n, s)| (shown(n) - shown(s)).abs() <= 0.02 * shown(s)),
                "{theme}: between two bounces, frame {i} at {rpm:.0} rpm, {now:?} is not the shift light {shift:?}"
            );
        }
    });
    assert!(
        seen > 30 && shift.iter().any(|c| shown(c) > 0.0),
        "{theme}: the shift light was seen"
    );
}

/// The limiter look of a lamp strip ([`LimiterLamps`]), through an engine's bounces off the limiter
/// (3, 5 and 8%, and 5% in the top gear; [`revs_bounce_frame`]) in all three styles. `shift` is a lamp of the strip that is
/// lit at the shift point. Up to the limiter the core is dark; from the limiter's first frame the
/// strip is red and nothing changes it, and the core is the one light that moves: lit first and
/// then whole on or off in Strobe, never dark and never jumping in Breath, still in Steady. Once
/// the driver lifts, both are gone.
pub(crate) fn assert_strip_on_the_limiter<C: Cluster>(
    theme: ClusterTheme,
    make: impl Fn(&mut Setup<'_>) -> C,
    lamps: impl Fn(&C) -> LimiterLamps,
    shift: impl Fn(&C, &Palette) -> Option<Color>,
) {
    let bounces = REVS_BOUNCE_PHASES[0].start..REVS_BOUNCE_PHASES[2].end;
    let top_gear = &REVS_BOUNCE_PHASES[4];
    assert!(top_gear.name.starts_with("top_gear"), "{}", top_gear.name);
    for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
        let (mut last, mut seen, mut dark, mut lit_at_shift) = (None::<f32>, 0_u32, 0_u32, false);
        drive_bounce(theme, &make, style, |i, dash, pal| {
            let (now, light) = (lamps(dash), lamps(dash).light());
            if i + 1 == REVS_BOUNCE_PHASES[3].end {
                assert!(
                    !now.held() && light == 0.0,
                    "{theme}: {style}, frame {i}: red after the lift"
                );
            }
            if i >= bounces.end && i < top_gear.start && !now.held() {
                // Lifted, or on the way up in the top gear: the next limiter frame is a first one.
                last = None;
                return;
            }
            let Some(before) = last else {
                // Not on the limiter yet: the shift's own steady lamp, the core dark.
                if !now.held() {
                    assert_eq!(light, 0.0, "{theme}: {style}, frame {i}: a core before the limiter");
                    if i < bounces.end {
                        lit_at_shift = shift(dash, pal).is_some_and(|c| c.luminance() * c.a > 0.0);
                    }
                    return;
                }
                assert_eq!(
                    light, 1.0,
                    "{theme}: {style}, frame {i}: the first limiter frame is lit"
                );
                (last, seen) = (Some(light), seen + 1);
                return;
            };
            assert!(
                now.held() && now.red(pal).is_some(),
                "{theme}: {style}, frame {i}: the red lets go in a bounce"
            );
            match style {
                LimiterStyle::Strobe => assert!(light == 0.0 || light == 1.0, "{theme}: frame {i}: {light}"),
                // 2 Hz at 40% depth moves by at most 5.3% from one frame to the next.
                LimiterStyle::Breath => assert!(
                    (0.599..=1.0).contains(&light) && (light - before).abs() <= 0.06,
                    "{theme}: frame {i}: the breath goes from {before} to {light}"
                ),
                LimiterStyle::Steady => assert_eq!(light, 1.0, "{theme}: frame {i}: Steady moves"),
            }
            dark += u32::from(light == 0.0);
            (last, seen) = (Some(light), seen + 1);
        });
        assert!(
            seen > 100 && lit_at_shift,
            "{theme}: {style}: {seen} frames, lit at the shift {lit_at_shift}"
        );
        assert_eq!(
            dark > 0,
            style == LimiterStyle::Strobe,
            "{theme}: {style}: {dark} dark frames"
        );
    }
}

/// What every single lamp of a strip with the limiter look ([`LimiterLamps`]) shows, from the build-up
/// to a lift in the top gear ([`drive_bounce_to_its_end`]). `lamp` is the steady light the dash draws
/// under lamp `i` of `count`; `core` are the lamps whose white core flashes. At the shift point all are
/// lit, in one colour. On the limiter all are the strip's red but the core's, which are dark lenses,
/// and once it is over none stays red. In the top gear only the limiter lights a lamp: none before it
/// and none from the frame its look ends (RL17).
pub(crate) fn assert_every_lamp_on_the_limiter<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    count: usize,
    core: &[usize],
    lamps: impl Fn(&C) -> LimiterLamps,
    lamp: impl Fn(&C, &Palette, usize) -> Option<Color>,
) {
    let top_gear = REVS_BOUNCE_PHASES[3].end;
    let (mut before, mut red) = (Vec::new(), None);
    let (mut held, mut held_in_top, mut after) = (0_u32, 0_u32, 0_u32);
    drive_bounce_to_its_end(theme, make, None, |i, dash, pal| {
        let seen: Vec<Option<Color>> = (0..count).map(|k| lamp(dash, pal, k)).collect();
        if let Some(now) = lamps(dash).red(pal) {
            if held == 0 {
                assert!(
                    before.first().is_some_and(Option::is_some) && before.iter().all(|c| *c == before[0]),
                    "{theme}: the last frame before the limiter is not the shift: {before:?}"
                );
            }
            for (k, light) in seen.iter().enumerate() {
                let want = (!core.contains(&k)).then_some(now);
                assert_eq!(*light, want, "{theme}: frame {i}: lamp {k} on the limiter");
            }
            red = Some(now);
            held += 1;
            held_in_top += u32::from(i >= top_gear);
        } else if i >= top_gear {
            assert!(
                seen.iter().all(Option::is_none),
                "{theme}: frame {i}: a lamp off the limiter in the top gear: {seen:?}"
            );
            after += u32::from(held_in_top > 0);
        } else {
            assert!(
                red.is_none() || seen.iter().all(|c| *c != red),
                "{theme}: frame {i}: a lamp stays red after the lift"
            );
        }
        before = seen;
    });
    assert!(
        held > held_in_top && held_in_top > 0 && after > 0,
        "{theme}: {held} frames on the limiter, {held_in_top} in the top gear, {after} after it"
    );
}

/// A light that shows the revs (a ribbon's head, the outermost lit ring) stays at the peak of an
/// engine's bounce off its limiter ([`fh6_kit::Signals::light_rpm`]): over the 3, 5 and 8% bounces
/// and the top gear's its `share` of the scale stands still, and when the driver lifts it goes down
/// with the revs.
pub(crate) fn assert_rev_light_stays_through_a_bounce<C: Cluster>(
    theme: ClusterTheme,
    make: impl FnOnce(&mut Setup<'_>) -> C,
    share: impl Fn(&C) -> f32,
) {
    let mut seen = Vec::new();
    drive_bounce(theme, make, LimiterStyle::Strobe, |_, dash, _| seen.push(share(dash)));
    // The first 15 frames on each limiter are the climb to it.
    for held in [&seen[27..102], &seen[165..180]] {
        let low = held.iter().copied().fold(f32::MAX, f32::min);
        let high = held.iter().copied().fold(f32::MIN, f32::max);
        assert!(high - low <= 0.005, "{theme}: the light moves from {low} to {high}");
    }
    assert!(
        seen[137] < seen[101] - 0.2,
        "{theme}: the light stays up at {} after the lift",
        seen[137]
    );
}
