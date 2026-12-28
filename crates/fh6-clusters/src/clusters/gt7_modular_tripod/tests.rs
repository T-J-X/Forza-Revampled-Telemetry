//! The dash's numbers without a GPU: the layout, the rev instrument against
//! `REV-LIMITER-SPEC.md`, the learned scale, the lamps and the pages. `dash_gates` draws it.
use super::compact;
use super::dials::label;
use super::display::lap_time;
use super::gauges::{boost_x100kpa, speed_end, speed_major, Fuel, Inset, Odometer, SpeedScale};
use super::geom::{dial_deg, fit, numeral_reach, Geom, Strip, COCKPIT, HOOD, LENSES, START_DEG, SWEEP_DEG};
use super::lamps::{driven_slip, Telltales, LAMPS, SPIN, THROTTLE_CUT};
use super::look::Look;
use super::pages::{torque_nm, LapTable, LockBias, Page, Pager, PowerMeter, SlipMeter, Trail};
use super::pod::fit_width;
use super::rev::{progress, rev_scale, rev_scale_in, Revs, Stage, MAX_MAJORS};
use super::Gt7ModularTripod;
use crate::common::face_light::{FaceLight, STILL_DARK};
use crate::placement;
use crate::review::{DriveContext, Driver, LIMITER_RPM, SEQUENCE_DT, STATES};
use fh6_core::{AppConfig, ClusterTheme, FH6TelemetryData};
use fh6_kit::math::repairs;
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{
    effective_shift_rpm, vec2, wgpu, Align, Cluster, Color, Gear, Kit, LimiterHold, LimiterLatch, LimiterStyle, Logo,
    Palette, PaletteSource, PowerUnit, Rect, Signals, SpeedUnit, Tokens, Vec2, View, LIMITER_IN_PCT, LIMITER_OUT_PCT,
};
use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

const DT: f32 = 1.0 / 60.0;
/// The limiters the rev spec asks for (RL15).
const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_500.0];

fn near(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}

/// The rev instrument fed as the host feeds it (`SignalSmoother`): the shared latch and hold and
/// the effective shift point.
struct Rig {
    revs: Revs,
    latch: LimiterLatch,
    hold: LimiterHold,
    style: LimiterStyle,
    fresh: bool,
    gear: Gear,
    last_gear: Gear,
    no_cue: bool,
}

impl Rig {
    fn new() -> Self {
        Self {
            revs: Revs::new(&Tokens::default()),
            latch: LimiterLatch::default(),
            hold: LimiterHold::default(),
            style: LimiterStyle::Strobe,
            fresh: true,
            gear: Gear::Forward(4),
            last_gear: Gear::Forward(4),
            no_cue: false,
        }
    }

    fn feed(&mut self, rpm: f32, max: f32, pct: f32) -> &Revs {
        let shift_rpm = effective_shift_rpm(max, pct);
        let on_limiter = self.latch.update(rpm, max);
        let ends = self.gear != self.last_gear || rpm < Tokens::default().rev_stages.stage1 * shift_rpm;
        self.last_gear = self.gear;
        let sig = Signals {
            rpm,
            max_rpm: max,
            limiter_rpm: max,
            on_limiter,
            limiter_held: self.hold.update(on_limiter, ends, DT),
            idle_rpm: 900.0,
            shift_rpm,
            gear: self.gear,
            no_shift_cue: self.no_cue,
            ..Signals::default()
        };
        self.revs.update(&sig, self.style, DT, self.fresh);
        self.fresh = false;
        &self.revs
    }

    fn at(&mut self, rpm: f32) -> &Revs {
        self.feed(rpm, LIMITER_RPM, 0.97)
    }
}

#[test]
fn the_dials_turn_gt7s_276_degrees() {
    // RESEARCH: 67 mph on a 200 mph ring stands 92.5° past the start.
    assert!(near(dial_deg(67.0, 200.0) - START_DEG, 92.46, 0.01));
    for (steps, pitch) in [(10.0, 27.6), (7.0, 39.43), (8.0, 34.5)] {
        assert!(near(SWEEP_DEG / steps, pitch, 0.01));
    }
    assert!(near(dial_deg(0.0, 200.0), 222.0, 1e-3) && near(dial_deg(900.0, 200.0), 498.0, 1e-3));
    assert!(near(dial_deg(5.0, 0.0), START_DEG, 1e-3), "no scale rests at the start");
}

#[test]
fn a_numeral_clears_its_tick_by_the_same_air_all_round() {
    let half = vec2(23.0, 9.5);
    // Along the ray, from the numeral's centre to its box: the height at 12, half the width at 3.
    assert!(near(numeral_reach(360.0, half, 8.0), 17.5, 1e-3));
    assert!(near(numeral_reach(90.0, half, 8.0), 31.0, 1e-3));
    for i in 0..=20 {
        let deg = START_DEG + SWEEP_DEG * i as f32 / 20.0;
        let r = numeral_reach(deg, half, 8.0) - 8.0;
        let (s, c) = deg.to_radians().sin_cos();
        let at = vec2(r * s, r * c);
        // The point 8 px inside the tick lies on the box's edge, never in it.
        assert!(near((at.x.abs() / half.x).max(at.y.abs() / half.y), 1.0, 1e-3), "{deg}");
    }
}

#[test]
fn both_views_keep_every_part_in_their_envelope() {
    assert_eq!(Geom::of(View::Cockpit), &COCKPIT);
    assert_eq!(Geom::of(View::Chase), &COCKPIT);
    assert_eq!(Geom::of(View::Hood), &HOOD);
    for g in [&COCKPIT, &HOOD] {
        assert_eq!(fit(g.frame, g.frame), (1.0, Vec2::ZERO));
        let held = |at: Vec2, r: f32| {
            let f = g.frame;
            at.x - r >= f.min.x && at.x + r <= f.max.x && at.y - r >= f.min.y && at.y + r <= f.max.y
        };
        for p in g.pod.outline() {
            assert!(held(p, 4.0), "pod {p:?}");
        }
        for i in [0, LENSES / 2, LENSES - 1] {
            assert!(held(g.pod.strip.lens(i).0, 10.0));
        }
        // The rings and their red zone; the lamps; the pedal bars.
        assert!(held(g.speedo, g.dial_r + 12.0) && held(g.tach(), g.dial_r + 12.0));
        for i in 0..LAMPS {
            assert!(
                held(super::hardware::lamp_at(g, i), g.lamps.r + 12.5),
                "a lamp and its light"
            );
        }
        for side in [-1.0, 1.0] {
            let b = g.mfd.bar(side);
            assert!(held(b.min, 9.0) && held(b.max, 9.0));
            // The bars stand clear of the dials.
            assert!(b.center().x.abs() + 20.0 < g.tach().x - g.dial_r);
        }
        // The gear box stays inside the pod with a two-figure gear.
        let b = g.gear_box(2.0 * 1.02 * g.gear_cap);
        assert!(b.max.x < g.pod.wb * 0.5 && b.max.y < g.pod.strip.top + g.pod.h);
    }
}

/// The width and height of what a strip's strobe changes, glow included: the box round its tip
/// lenses' corners. (The kit's bounds of an arc leave room for round ends, which the tip's run
/// has not got.)
fn strobe_box(strip: &Strip) -> Vec2 {
    let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    let half = strip.lens * 0.5;
    for i in LENSES - strip.tip..LENSES {
        let (at, lean) = strip.lens(i);
        for corner in [half, vec2(half.x, -half.y)] {
            let out = corner.rotate(lean);
            min = min.min(at + out).min(at - out);
            max = max.max(at + out).max(at - out);
        }
    }
    // The tip's glow fades out in three sigmas of 2 px, and is under the audit's delta of 12
    // grey levels from the first.
    max - min + Vec2::splat(2.0 * 2.0)
}

#[test]
fn rl13_the_strobe_changes_a_box_of_at_most_42_px() {
    for g in [&COCKPIT, &HOOD] {
        let size = strobe_box(&g.pod.strip);
        assert!(size.x <= 42.0 && size.y <= 42.0, "{size:?}");
        // The dark lens keeps the steady run apart from the strobe.
        assert_eq!((g.pod.strip.tip, g.pod.strip.gap()), (5, LENSES - 6));
    }
    // The compact layout shows at 0.9 of its size at most.
    let size = strobe_box(&compact::STRIP) * 0.9;
    assert!(size.x <= 42.0 && size.y <= 42.0, "{size:?}");
}

#[test]
fn a_lens_lights_on_its_rendered_cap() {
    // The plate recipe's own formula (its `lens`): a cap's centre lies half its height under the
    // arch at its own x, and the cap turns about that centre.
    for strip in [&COCKPIT.pod.strip, &HOOD.pod.strip, &compact::STRIP] {
        let half = strip.w * 0.5;
        let r = (half * half + strip.sag * strip.sag) / (2.0 * strip.sag);
        for i in 0..LENSES {
            let first = -half + strip.inset;
            let x = first - 2.0 * first * i as f32 / 99.0;
            let y = strip.top + r - (r * r - x * x).sqrt() + strip.drop + strip.lens.y * 0.5;
            let (at, lean) = strip.lens(i);
            assert!(near(at.x, x, 0.01) && near(at.y, y, 0.01), "lens {i}: {at:?}");
            assert!(near(lean.sin(), x / r, 1e-4), "lens {i}");
        }
    }
}

#[test]
fn the_alert_progress_is_gt7s() {
    let shift = effective_shift_rpm(8000.0, 0.97);
    let from = 0.93 * shift;
    assert!(near(shift, 7760.0, 0.5) && near(from, 7216.8, 0.5));
    for (rpm, share) in [(7000.0, 0.0), (7300.0, 0.153), (7500.0, 0.521), (7760.0, 1.0)] {
        assert!(near(progress(rpm, from, shift), share, 0.002), "{rpm}");
    }
}

// Design message 100 advances the strip only. Exercise it locally until the three GT7
// dashboards share the same setting. The current plates and defaults stay under test.
fn board_rig() -> Rig {
    let mut tokens = Tokens::default();
    tokens.rev_stages.stage3 = 0.86;
    Rig {
        revs: Revs::new(&tokens),
        ..Rig::new()
    }
}

#[test]
fn the_earlier_alert_does_not_call_for_the_next_gear_on_a_full_strip() {
    let mut g = board_rig();
    for (rpm, stage, lit, digit) in [
        (6673.0, Stage::Rest, 0, None),
        (6674.0, Stage::BuildUp, 1, None),
        (7000.0, Stage::BuildUp, 30, None),
        (7300.0, Stage::BuildUp, 58, None),
        (7500.0, Stage::BuildUp, 76, None),
        (7759.0, Stage::BuildUp, LENSES, None),
        (7760.0, Stage::Shift, LENSES, Some(5)),
        (7640.0, Stage::Shift, LENSES, Some(5)),
        (7639.0, Stage::BuildUp, 89, None),
        (6554.0, Stage::BuildUp, 1, None),
        (6553.0, Stage::Rest, 0, None),
    ] {
        let r = g.feed(rpm, 8000.0, 0.97);
        assert_eq!(
            (r.strip.stage(), r.strip.lit(), r.slot.digit()),
            (stage, lit, digit),
            "{rpm}"
        );
    }
    g.no_cue = true;
    for (rpm, stage) in [(7760.0, Stage::Rest), (7880.0, Stage::Limiter)] {
        let r = g.feed(rpm, 8000.0, 0.97);
        assert_eq!((r.strip.stage(), r.slot.digit()), (stage, None), "{rpm}");
    }
}

#[test]
fn the_earlier_alert_leaves_the_band_peak_shift_and_cut_on_their_frames() {
    let (mut live, mut board) = (Rig::new(), board_rig());
    for i in 0..crate::review::SEQUENCE_FRAMES {
        let packet = crate::review::sequence_frame(i);
        let rpm = packet.current_engine_rpm;
        live.gear = Gear::from_raw(packet.gear);
        board.gear = live.gear;
        let a = live.feed(rpm, packet.engine_max_rpm, 0.97);
        let b = board.feed(rpm, packet.engine_max_rpm, 0.97);
        assert_eq!(a.slot.digit(), b.slot.digit(), "suggestion at {i}");
        assert_eq!(a.strip.tip(), b.strip.tip(), "tip at {i}");
        assert_eq!(a.fill.rpm(), b.fill.rpm(), "band at {i}");
        assert!(near(b.fill.rpm(), rpm, 100.0), "band error at {i}");
        let (stage, count) = match i {
            24..=26 => (Stage::BuildUp, [32, 62, 86][(i - 24) as usize]),
            27 => (Stage::Shift, LENSES),
            28..=42 => (Stage::Limiter, LENSES),
            43 => (Stage::BuildUp, 21),
            57..=59 => (Stage::BuildUp, [3, 7, 8][(i - 57) as usize]),
            _ => (Stage::Rest, 0),
        };
        assert_eq!((b.strip.stage(), b.strip.lit()), (stage, count), "frame {i}");
        assert_eq!(b.slot.digit(), (27..=41).contains(&i).then_some(4), "frame {i}");
        if i == 42 {
            // Fourth lands before the limiter releases. Do not suggest fifth on the upshift.
            assert!(near(b.fill.rpm(), 8690.0, 1e-3));
        }
    }
}

#[test]
fn the_four_stages_land_on_their_frames_and_let_go_120_rpm_under() {
    let mut g = Rig::new();
    let shift = effective_shift_rpm(LIMITER_RPM, 0.97);
    let from = 0.93 * shift;
    let (lim_in, lim_out) = (LIMITER_IN_PCT * LIMITER_RPM, LIMITER_OUT_PCT * LIMITER_RPM);
    // Rest: dark, no alert on the ring, no gear named (RL18).
    let r = g.at(5200.0);
    assert!(r.strip.stage() == Stage::Rest && r.strip.lit() == 0 && !r.strip.alert());
    assert!(!g.at(from - 1.0).strip.alert());
    // Build-up: the strip and the ring turn on the crossing frame (RL2, RL9).
    let r = g.at(from + 0.5);
    assert!(r.strip.stage() == Stage::BuildUp && r.strip.alert() && r.strip.lit() == 1);
    assert_eq!(r.slot.digit(), None);
    let r = g.at((from + shift) * 0.5);
    assert_eq!(r.strip.lit(), LENSES / 2);
    // Shift: the whole strip, steady, and the box with it.
    let r = g.at(shift + 0.5);
    assert!(r.strip.stage() == Stage::Shift && r.strip.lit() == LENSES);
    assert_eq!((r.slot.digit(), r.slot.level()), (Some(5), 1.0));
    // Two seconds short of the limiter never show its look (RL5, RL7).
    for _ in 0..120 {
        let r = g.at(lim_in - 1.0);
        assert!(r.strip.stage() == Stage::Shift && r.strip.tip() == 0.0);
    }
    // Limiter: on its frame, the strobe lit first.
    let r = g.at(lim_in + 0.5);
    assert!(r.strip.stage() == Stage::Limiter && r.strip.tip() == 1.0);
    assert!(g.at(lim_out + 5.0).strip.stage() == Stage::Limiter);
    // Off the limiter the strobe goes at once, and the look half a second later (RL13's note).
    let r = g.at(lim_out - 5.0);
    assert!(r.strip.stage() == Stage::Limiter && r.strip.tip() == 0.0);
    let held = (0..60)
        .take_while(|_| g.at(lim_out - 5.0).strip.stage() == Stage::Limiter)
        .count();
    assert!((28..=30).contains(&held), "{held} frames");
    // Release: 50 under the shift point it stays, 130 under it lets go (RL10).
    assert!(g.at(shift - 50.0).strip.stage() == Stage::Shift);
    assert!(g.at(shift - 130.0).strip.stage() == Stage::BuildUp);
    assert!(g.at(from - 50.0).strip.alert());
    assert!(!g.at(from - 130.0).strip.alert());
}

#[test]
fn rl6_the_limiter_implies_the_shift_at_any_osd_point() {
    for pct in [0.80, 0.97, 1.00] {
        let shift = effective_shift_rpm(LIMITER_RPM, pct);
        let mut g = Rig::new();
        let mut stage_at = |i: u32| {
            let rpm = LIMITER_RPM * i as f32 / 900.0;
            (rpm, g.feed(rpm, LIMITER_RPM, pct).strip.stage())
        };
        for i in 0..=900 {
            let (rpm, stage) = stage_at(i);
            assert_eq!(stage >= Stage::Shift, rpm >= shift, "up, pct {pct} rpm {rpm}");
        }
        for i in (0..=900).rev() {
            let (rpm, stage) = stage_at(i);
            assert!(stage >= Stage::Shift || rpm < shift, "down, pct {pct} rpm {rpm}");
        }
    }
}

#[test]
fn the_strobe_is_10_hz_and_breathes_or_stands_as_the_driver_asks() {
    let light = |style| {
        let mut g = Rig::new();
        g.style = style;
        g.at(8000.0);
        (0..60).map(|_| g.at(LIMITER_RPM).strip.tip()).collect::<Vec<f32>>()
    };
    let strobe = light(LimiterStyle::Strobe);
    assert!(strobe[0] == 1.0 && strobe.iter().all(|v| *v == 0.0 || *v == 1.0));
    let turns = strobe.windows(2).filter(|w| w[0] != w[1]).count();
    assert!((18..=20).contains(&turns), "{turns} turns in a second");
    let breath = light(LimiterStyle::Breath);
    let step = breath.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    assert!(step > 0.0 && step < 0.15, "it breathes and never flashes: {step}");
    assert!(breath.iter().all(|v| (0.5..=1.0).contains(v)), "{breath:?}");
    assert!(light(LimiterStyle::Steady).iter().all(|v| *v == 1.0));
}

#[test]
fn rl13_an_engine_that_bounces_off_its_limiter_flashes_only_the_tip() {
    for drop in [0.03, 0.05, 0.08] {
        for style in LimiterStyle::ALL {
            let mut g = Rig::new();
            g.style = style;
            g.at(8000.0);
            let mut tips = Vec::new();
            for i in 0..120 {
                // Eight cuts a second, each longer than the pull back.
                let cut = (i as f32 * DT * 8.0).fract() >= 0.4;
                let r = g.at(8690.0 * if cut { 1.0 - drop } else { 1.0 });
                assert!(
                    r.strip.stage() == Stage::Limiter && r.strip.lit() == LENSES,
                    "{style} {drop} frame {i}: the strip leaves its limiter look"
                );
                assert!(
                    near(r.fill.rpm(), 8690.0, 1e-3),
                    "{style} {drop} frame {i}: the ring moves"
                );
                tips.push(r.strip.tip());
            }
            // Lit on its first frame; the breath starts in its middle, at 0.8.
            assert!(tips[0] >= 0.8, "{style}: {}", tips[0]);
            // Only the strobe goes dark with the cut.
            let dark = tips.contains(&0.0);
            assert_eq!(dark, style == LimiterStyle::Strobe, "{style} {drop}");
        }
    }
}

#[test]
fn the_limiter_light_follows_the_drivers_style() {
    crate::no_gpu::assert_follows_the_limiter_style(
        ClusterTheme::Gt7ModularTripod,
        Gt7ModularTripod::new,
        |dash, _| {
            let tip = dash.revs.strip.tip();
            vec![(tip > 0.0).then(|| Color::WHITE.with_alpha(tip))]
        },
    );
}

/// A printed part and its light in the three Face light choices.
type Print = (fn(&Look) -> Color, [f32; 3]);

#[test]
fn the_face_light_takes_down_the_print_and_no_live_light() {
    let tokens = Tokens::default();
    let palette = Palette::new(&tokens, [tokens.roles.ink; 4], PaletteSource::Family);
    let [real, dim, dark] = FaceLight::ALL.map(|face| Look::new(&tokens, &palette, face));
    // The board's levels, and the shared rule's two steps under them.
    let parts: [Print; 6] = [
        (Look::numeral, [0.70, 0.369, 0.195]),
        (Look::scale, [0.45, 0.296, 0.195]),
        (Look::major, [0.366, 0.267, 0.195]),
        (Look::minor, [0.109, 0.109, 0.109]),
        (Look::label, [0.181, 0.181, 0.181]),
        (Look::tag_text, [0.69, 0.367, 0.195]),
    ];
    for (part, want) in parts {
        for (look, want) in [real, dim, dark].iter().zip(want) {
            assert!(near(part(look).luminance(), want, 0.004), "{want}");
        }
    }
    assert_eq!(real.still(real.accent), real.accent);
    assert!(dark.still(dark.accent).luminance() <= STILL_DARK + 1e-3);
    // The rings, the figures, the bars, the alert and the box are the same in all three.
    let live = |l: &Look| [l.fill(), l.ink, l.figures, l.shift, l.warning, l.accent, l.best];
    assert!(live(&dim) == live(&real) && live(&dark) == live(&real));
    assert!(
        near(real.fill().luminance(), 0.75, 0.004),
        "the rings stand under the figures"
    );
    assert!(real.fill().luminance() < real.figures.luminance());
}

#[test]
fn rl17_no_gear_to_shift_to_shows_only_the_limiter() {
    let mut g = Rig::new();
    g.no_cue = true;
    let shift = effective_shift_rpm(LIMITER_RPM, 0.97);
    for rpm in [0.95 * shift, shift + 0.5, LIMITER_IN_PCT * LIMITER_RPM - 1.0] {
        let r = g.at(rpm);
        assert!(r.strip.stage() == Stage::Rest && r.slot.digit().is_none(), "{rpm}");
    }
    let r = g.at(LIMITER_RPM);
    assert!(r.strip.stage() == Stage::Limiter && r.slot.digit().is_none());
}

#[test]
fn rl15_the_scale_fits_any_limiter_and_marks_the_cars_own_rpm() {
    for max in LIMITERS {
        let s = rev_scale(max);
        assert!(s.end >= max && s.end < max + s.major, "{max}: {s:?}");
        assert!(s.end / s.major <= MAX_MAJORS && near((s.end / s.major).fract(), 0.0, 1e-4));
        // The red zone runs from the shift point to the limiter on the car's own numbers.
        let shift = effective_shift_rpm(max, 0.97);
        let (a, b) = (dial_deg(shift, s.end), dial_deg(max, s.end));
        assert!(b > a && near(b - START_DEG, SWEEP_DEG * max / s.end, 1e-2), "{max}");
        let mut g = Rig::new();
        assert!(g.feed(max * 0.5, max, 0.97).strip.stage() == Stage::Rest);
        assert!(g.feed(shift + 0.5, max, 0.97).strip.stage() == Stage::Shift, "{max}");
        assert!(g.feed(max, max, 0.97).strip.stage() == Stage::Limiter, "{max}");
    }
    assert_eq!(rev_scale(8700.0).end, 9000.0);
    assert_eq!(rev_scale(18_000.0).major, 2000.0);
    // No limiter in the packet: the ring and its numerals stay, and nothing lights.
    let mut g = Rig::new();
    let r = g.feed(4000.0, 0.0, 0.97);
    assert!(r.scale.end == 8000.0 && r.strip.stage() == Stage::Rest);
    assert_eq!(rev_scale(f32::NAN).end, 8000.0);
}

#[test]
fn an_engine_idling_in_the_alert_range_stays_dark_until_it_revs() {
    let mut revs = Revs::new(&Tokens::default());
    let mut sig = Signals {
        rpm: 3200.0,
        limiter_rpm: 3400.0,
        max_rpm: 3400.0,
        shift_rpm: 3298.0,
        idle_rpm: 3200.0,
        gear: Gear::Forward(1),
        ..Signals::default()
    };
    revs.update(&sig, LimiterStyle::Strobe, DT, true);
    assert_eq!(revs.strip.stage(), Stage::Rest);
    sig.rpm = 3270.0;
    revs.update(&sig, LimiterStyle::Strobe, DT, false);
    assert_eq!(revs.strip.stage(), Stage::BuildUp);
}

#[test]
fn taking_the_shift_drains_the_box_and_the_revs_have_to_fall_before_it_asks_again() {
    let mut g = Rig::new();
    let up = effective_shift_rpm(LIMITER_RPM, 0.97) + 5.0;
    g.at(6000.0);
    assert_eq!(g.at(up).slot.digit(), Some(5));
    g.gear = Gear::Forward(5);
    // The gear lands: its number leaves the box at once and the red drains in five frames.
    let r = g.at(up);
    assert!(r.slot.digit().is_none() && r.slot.level() < 1.0 && r.animating());
    let left: Vec<f32> = (0..5).map(|_| g.at(6500.0).slot.level()).collect();
    assert!(left[2] > 0.0 && left[3] == 0.0, "empty on the fifth frame: {left:?}");
    assert_eq!(g.at(up).slot.digit(), Some(6));
    // The tenth gear is the last a box can name.
    g.gear = Gear::Forward(10);
    g.at(6000.0);
    assert_eq!(g.at(up).slot.digit(), None);
    // Neutral and reverse name nothing.
    g.gear = Gear::Neutral;
    g.at(6000.0);
    assert_eq!(g.at(up).slot.digit(), None);
}

#[test]
fn the_ring_reads_raw_and_rests_on_the_limiters_peak() {
    let mut g = Rig::new();
    for rpm in [900.0, 5200.0, 5150.0, 7999.0] {
        assert_eq!(g.at(rpm).fill.rpm(), rpm);
    }
    // The review sequence's bounce, 8,690 and 8,640: the ring's end does not shiver.
    for i in 0..12 {
        let r = g.at(if i % 2 == 0 { 8690.0 } else { 8640.0 });
        assert!(near(r.fill.rpm(), 8690.0, 1e-3), "{i}");
    }
    // A lift shows once the peak is a tenth of a second old, and the ring catches up fast.
    let lift: Vec<f32> = (0..24).map(|_| g.at(7400.0).fill.rpm()).collect();
    assert!(
        near(lift[3], 8690.0, 1e-3) && lift[9] < 8300.0 && lift[15] == 7400.0,
        "{lift:?}"
    );
    // An upshift takes the ring down on its frame.
    g.at(8690.0);
    g.gear = Gear::Forward(5);
    assert_eq!(g.at(7000.0).fill.rpm(), 7000.0);
}

#[test]
fn the_review_states_show_the_four_looks() {
    let stages: Vec<Stage> = STATES
        .iter()
        .map(|s| {
            let mut g = Rig::new();
            g.at(s.rpm).strip.stage()
        })
        .collect();
    assert_eq!(stages, [Stage::Rest, Stage::Rest, Stage::Limiter, Stage::Rest]);
}

#[test]
fn a_speedometer_ends_five_per_cent_over_the_top_speed() {
    assert_eq!(speed_end(273.6, SpeedUnit::Kmh), 320.0);
    assert_eq!(speed_end(170.0, SpeedUnit::Mph), 180.0);
    assert_eq!(speed_end(f32::NAN, SpeedUnit::Mph), 100.0);
    assert_eq!(speed_end(900.0, SpeedUnit::Mph), 480.0);
    for unit in [SpeedUnit::Mph, SpeedUnit::Kmh] {
        for i in 0..60 {
            let end = speed_end(10.0 * i as f32, unit);
            let major = speed_major(unit, end);
            assert!(
                end / major <= MAX_MAJORS && (end / major).fract() == 0.0,
                "{end} by {major}"
            );
        }
    }
}

#[test]
fn the_scale_learns_a_cars_gearing_and_never_shrinks() {
    let t = FH6TelemetryData {
        car_ordinal: 7,
        car_class: 1,
        ..Default::default()
    };
    let mut sig = Signals {
        rpm: 6000.0,
        limiter_rpm: 8000.0,
        idle_rpm: 900.0,
        speed_ms: 60.0,
        throttle: 1.0,
        gear: Gear::Forward(6),
        ..Signals::default()
    };
    let mut s = SpeedScale::new(&Tokens::default());
    s.update(&t, &sig, DT, true);
    assert_eq!(s.scale().end, 160.0, "a class C car's first guess");
    for _ in 0..120 {
        s.update(&t, &sig, DT, false);
    }
    // 60 m/s at 6,000 rpm is 80 m/s (179 mph) at the limiter: 5% over it is 188, so 200.
    assert!(near(s.scale().end, 200.0, 0.1), "{}", s.scale().end);
    sig.gear = Gear::Forward(1);
    sig.speed_ms = 12.0;
    for _ in 0..120 {
        s.update(&t, &sig, DT, false);
    }
    assert!(near(s.scale().end, 200.0, 0.1));
    // Another car starts from its own class at once.
    let other = FH6TelemetryData {
        car_ordinal: 8,
        car_class: 6,
        ..t
    };
    s.update(&other, &sig, DT, false);
    assert_eq!(s.scale().end, 280.0);
    // A slipping clutch or a spinning wheel teaches nothing.
    let mut s = SpeedScale::new(&Tokens::default());
    for i in 0..240 {
        sig.gear = Gear::Forward(3);
        sig.speed_ms = 20.0 + i as f32 * 0.2;
        s.update(&t, &sig, DT, i == 0);
    }
    assert!(s.scale().end <= 160.0 + 0.1, "{}", s.scale().end);
}

#[test]
fn the_odometer_counts_the_driven_distance() {
    let mut o = Odometer::default();
    // A minute at 72 mph is 1.2 miles, 1.93 km.
    for _ in 0..6010 {
        o.update(32.18688, 0.01);
    }
    assert_eq!(o.tenths(SpeedUnit::Mph), 12);
    assert_eq!(o.tenths(SpeedUnit::Kmh), 19);
}

#[test]
fn fuel_shows_no_level_until_the_game_sends_one() {
    let mut f = Fuel::default();
    f.update(0.0);
    assert_eq!(f.level(), None);
    f.update(0.6);
    assert_eq!(f.level(), Some(0.6));
    f.update(0.0);
    assert_eq!(f.level(), Some(0.0), "a tank run dry reads empty");
}

#[test]
fn the_inset_is_boost_until_a_full_pull_says_the_car_makes_none() {
    assert!(near(boost_x100kpa(14.7), 1.0135, 1e-3));
    let mut t = FH6TelemetryData {
        car_ordinal: 3,
        power_watts: 300_000.0,
        ..Default::default()
    };
    let sig = Signals {
        rpm: 7000.0,
        limiter_rpm: 8000.0,
        throttle: 1.0,
        gear: Gear::Forward(3),
        ..Signals::default()
    };
    let mut inset = Inset::default();
    for _ in 0..50 {
        inset.update(&t, &sig, DT, false);
    }
    assert_eq!(inset.mix(), 1.0);
    for _ in 0..60 {
        inset.update(&t, &sig, DT, false);
    }
    assert_eq!(inset.mix(), 0.0);
    // 402 hp on a scale of three steps of 200.
    let (step, share) = inset.power(PowerUnit::Hp);
    assert!(step == 2 && near(share, 402.3 / 600.0, 0.01), "{step} {share}");
    // Another car starts on boost; the first car's finding is there when it comes back, on the
    // first frame.
    t.car_ordinal = 4;
    inset.update(&t, &sig, DT, false);
    assert_eq!(inset.mix(), 1.0);
    t.car_ordinal = 3;
    inset.update(&t, &sig, DT, false);
    assert_eq!(inset.mix(), 0.0);
    // One that turns out boosted (a swapped engine) returns to the boost gauge, and stays there.
    t.boost_psi = 14.7;
    for _ in 0..60 {
        inset.update(&t, &sig, DT, false);
    }
    assert!(inset.mix() == 1.0 && near(inset.boost(), 1.0135, 0.01));
    t.car_ordinal = 4;
    inset.update(&t, &sig, DT, false);
    t.car_ordinal = 3;
    t.boost_psi = 0.0;
    inset.update(&t, &sig, DT, false);
    assert_eq!(inset.mix(), 1.0);
}

#[test]
fn the_inset_keeps_what_thirty_cars_showed() {
    let mut t = FH6TelemetryData {
        power_watts: 300_000.0,
        ..Default::default()
    };
    let sig = Signals {
        rpm: 7000.0,
        limiter_rpm: 8000.0,
        throttle: 1.0,
        gear: Gear::Forward(3),
        ..Signals::default()
    };
    let mut inset = Inset::default();
    for car in 1..=40 {
        t.car_ordinal = car;
        for _ in 0..70 {
            inset.update(&t, &sig, DT, false);
        }
    }
    let mut first_look = |car: i32| {
        t.car_ordinal = car;
        inset.update(&t, &sig, DT, false);
        inset.mix()
    };
    // The list holds the last 32 cars; a car with no number is never remembered.
    assert!((9..=40).all(|car| first_look(car) == 0.0));
    assert!((1..=8).chain([0]).all(|car| first_look(car) == 1.0));
}

#[test]
fn torque_comes_from_the_power_and_the_revs() {
    assert!(near(torque_nm(300_000.0, 7000.0), 409.3, 0.1));
    assert_eq!(torque_nm(300_000.0, 0.0), 0.0);
    let t = FH6TelemetryData {
        power_watts: 1_014_000.0,
        ..Default::default()
    };
    let sig = Signals {
        rpm: 6400.0,
        power_unit: PowerUnit::Kw,
        ..Signals::default()
    };
    let mut m = PowerMeter::default();
    m.update(&t, &sig, DT, true);
    assert_eq!(m.figures(), [1014, 1513]);
    assert_eq!(m.share(), 1.0);
}

/// A packet and its signals with the car rolling straight at 40 m/s.
fn rolling() -> (FH6TelemetryData, Signals) {
    (
        FH6TelemetryData {
            is_race_on: 1,
            drivetrain_type: 1,
            fuel: 0.6,
            ..Default::default()
        },
        Signals {
            speed_ms: 40.0,
            gear: Gear::Forward(4),
            ..Signals::default()
        },
    )
}

#[test]
fn a_lamp_is_full_on_its_first_frame_and_never_flashes() {
    let (mut t, mut sig) = rolling();
    sig.brake = 0.8;
    let mut l = Telltales::default();
    l.update(&t, &sig, Some(0.6), DT, true);
    assert!((0..LAMPS).all(|i| l.lamp(i).level() == 0.0));
    let mut changes = 0;
    let mut was = 0.0;
    for i in 0..60 {
        // A tyre at the end of its grip that locks and frees 15 times a second.
        t.tire_slip_ratio_fl = if i % 4 < 2 { -1.2 } else { -0.4 };
        l.update(&t, &sig, Some(0.6), DT, false);
        let now = l.lamp(0).level();
        if i == 0 {
            assert_eq!(now, 1.0, "lit on its first frame");
        }
        changes += i32::from((now > 0.5) != (was > 0.5));
        was = now;
    }
    assert_eq!(changes, 1);
    // Off the brake it holds its minimum, then lets go to nothing.
    sig.brake = 0.0;
    let mut dark = 0;
    for _ in 0..60 {
        l.update(&t, &sig, Some(0.6), DT, false);
        dark += i32::from(l.lamp(0).level() == 0.0);
    }
    assert!((20..=40).contains(&dark), "{dark}");
    assert!(!l.animating());
}

#[test]
fn each_lamp_has_its_own_condition() {
    let (mut t, mut sig) = rolling();
    // The driven axle spins under power: rear drive lights on the rears alone.
    sig.throttle = 1.0;
    t.tire_slip_ratio_fl = 2.0;
    assert_eq!(driven_slip(&t), 0.0);
    t.tire_slip_ratio_rr = 1.4;
    assert!(near(driven_slip(&t), 1.4, 1e-6));
    sig.handbrake = 1.0;
    sig.slip_deg = -12.0;
    t.wheel_on_rumble_strip_fl = 1;
    let mut l = Telltales::default();
    l.update(&t, &sig, Some(0.05), DT, false);
    let lit: Vec<bool> = (0..LAMPS).map(|i| l.lamp(i).level() == 1.0).collect();
    assert_eq!(lit, [false, true, true, true, true, true]);
    assert_eq!((l.kerb(0), l.kerb(1)), (1.0, 0.0));
    // The throttle bar's red share waits for the slip field's check in the real game.
    assert!((l.cut(1) > 0.0) == THROTTLE_CUT && l.cut(0) == 0.0);
    assert!(l.lamp(SPIN).level() == 1.0 && !l.locked());
    // Fuel the game has not sent lights nothing.
    let mut l = Telltales::default();
    l.update(&t, &sig, None, DT, false);
    assert_eq!(l.lamp(LAMPS - 1).level(), 0.0);
}

#[test]
fn the_pod_turns_red_only_on_a_braking_cue_the_game_moves() {
    let (mut t, sig) = rolling();
    let mut l = Telltales::default();
    // A field that never changes is not a cue, whatever it holds.
    t.normalized_ai_brake_difference = 90;
    for _ in 0..60 {
        l.update(&t, &sig, None, DT, false);
    }
    assert_eq!(l.tint(), 0.0);
    t.normalized_ai_brake_difference = 0;
    l.update(&t, &sig, None, DT, false);
    t.normalized_ai_brake_difference = 60;
    let mut steps = Vec::new();
    for _ in 0..40 {
        l.update(&t, &sig, None, DT, false);
        steps.push(l.tint());
    }
    assert!(steps[39] > 0.99 && steps[0] < 0.4, "it eases in: {steps:?}");
}

#[test]
fn the_page_turns_to_the_brakes_at_most_once_in_five_seconds() {
    let tokens = Tokens::default();
    let mut p = Pager::new(&tokens);
    p.update(Page::Trail, false, 0.0, false, false, DT, true);
    assert!(p.page() == Page::Trail && !p.animating());
    // The front locks under heavy braking: the title turns on the frame, the page slides after.
    p.update(Page::Trail, false, 0.9, true, false, DT, false);
    assert_eq!(p.page(), Page::Brake);
    let (from, way, left) = p.turning().expect("it slides");
    assert!(from == Page::Trail && way == -1.0 && left > 0.5);
    let mut back = 0.0;
    while p.page() == Page::Brake {
        p.update(Page::Trail, false, 0.0, false, false, DT, false);
        back += DT;
        assert!(back < 4.0);
    }
    assert!(near(back, 2.0, 0.1), "{back}");
    // A second lock inside the five seconds does not turn it again.
    p.update(Page::Trail, false, 0.9, true, false, DT, false);
    assert_eq!(p.page(), Page::Trail);
    for _ in 0..240 {
        p.update(Page::Trail, false, 0.0, false, false, DT, false);
    }
    // On the limiter the page holds still.
    p.update(Page::Trail, false, 0.9, true, true, DT, false);
    assert_eq!(p.page(), Page::Trail);
    // LAP needs a race.
    let mut p = Pager::new(&tokens);
    p.update(Page::Lap, false, 0.0, false, false, DT, true);
    assert_eq!(p.page(), Page::Gg);
    p.update(Page::Lap, true, 0.0, false, false, DT, false);
    assert_eq!(p.page(), Page::Lap);
}

#[test]
fn the_driver_picks_the_page_by_its_title() {
    let mut cfg = AppConfig::default();
    assert_eq!(Page::from_config(&cfg), Page::Gg);
    for page in Page::ALL {
        cfg.extra
            .insert(super::pages::PAGE_KEY.into(), page.title().to_lowercase().into());
        assert_eq!(Page::from_config(&cfg), page);
    }
    cfg.extra.insert(super::pages::PAGE_KEY.into(), "radar".into());
    assert_eq!(Page::from_config(&cfg), Page::Gg);
}

#[test]
fn the_slip_figure_is_the_peak_of_the_last_two_seconds() {
    let (mut t, _) = rolling();
    let mut m = SlipMeter::default();
    t.tire_slip_ratio_rl = 1.8;
    m.update(&t, DT, true);
    t.tire_slip_ratio_rl = 0.4;
    for _ in 0..100 {
        m.update(&t, DT, false);
    }
    assert!(m.tenths() == 18 && near(m.now(), 0.4, 1e-6));
    for _ in 0..30 {
        m.update(&t, DT, false);
    }
    assert_eq!(m.tenths(), 4);
}

#[test]
fn the_lock_bias_is_the_fronts_share_and_stands_off_the_brake() {
    let (mut t, _) = rolling();
    let mut b = LockBias::default();
    b.update(&t, 1.0, DT);
    assert_eq!(b.front(), None, "nothing seen yet");
    t.tire_slip_ratio_fl = -0.6;
    t.tire_slip_ratio_rr = -0.4;
    b.update(&t, 0.8, DT);
    assert_eq!(b.front().map(|f| f.1), Some(60));
    t.tire_slip_ratio_fl = 0.0;
    b.update(&t, 0.0, DT);
    assert_eq!(b.front().map(|f| f.1), Some(60));
    assert!(!b.animating());
}

#[test]
fn the_trail_lies_behind_a_car_that_drives_up_the_page() {
    let mut trail = Trail::default();
    let mut t = FH6TelemetryData::default();
    // East at 40 m/s for ten seconds, braking over the last two.
    for i in 0..600 {
        t.position_x = 40.0 * i as f32 * DT;
        trail.update(&t, if i > 480 { 1.0 } else { 0.0 }, DT, i == 0);
    }
    let points: Vec<(Vec2, bool)> = trail.points().collect();
    assert!((38..=42).contains(&points.len()), "{}", points.len());
    let (last, braking) = points[points.len() - 1];
    assert!(near(last.x, 0.0, 0.5) && last.y > 125.0 && !braking, "{last:?}");
    assert!(points[2].1 && points[2].0.y > 0.0);
    // Heading east, north lies to the left.
    let north = trail.north();
    assert!(north.x < -0.99 && north.y.abs() < 0.1, "{north:?}");
    // A teleport starts a new trail.
    t.position_x = 9000.0;
    trail.update(&t, 0.0, DT, false);
    assert_eq!(trail.points().count(), 1);
}

#[test]
fn a_rewind_starts_a_new_trail_and_a_turn_or_reverse_gear_does_not() {
    /// Drives `secs` from `at` on a velocity (east, north, m/s) that changes with the time.
    fn drive(trail: &mut Trail, at: &mut Vec2, secs: f32, velocity: impl Fn(f32) -> Vec2) -> usize {
        for i in 0..(secs / DT) as usize {
            *at += velocity(i as f32 * DT) * DT;
            let t = FH6TelemetryData {
                position_x: at.x,
                position_z: at.y,
                ..Default::default()
            };
            trail.update(&t, 0.0, DT, false);
        }
        trail.points().count()
    }
    let (mut trail, mut at) = (Trail::default(), Vec2::ZERO);
    let long = drive(&mut trail, &mut at, 5.0, |_| vec2(40.0, 0.0));
    assert!(long > 18);
    // The game runs the car back down the road at speed.
    assert!(drive(&mut trail, &mut at, 0.1, |_| vec2(-40.0, 0.0)) <= 2);
    let (mut trail, mut at) = (Trail::default(), Vec2::ZERO);
    drive(&mut trail, &mut at, 5.0, |_| vec2(12.0, 0.0));
    // A U-turn in two seconds at 12 m/s keeps the trail.
    let turn = drive(&mut trail, &mut at, 2.0, |s| {
        let (n, e) = (s * core::f32::consts::FRAC_PI_2).sin_cos();
        vec2(e, n) * 12.0
    });
    assert!(turn > 26, "{turn}");
    // So does stopping and reversing out at 5 m/s.
    drive(&mut trail, &mut at, 1.0, |_| Vec2::ZERO);
    assert!(drive(&mut trail, &mut at, 2.0, |_| vec2(5.0, 0.0)) > turn);
}

#[test]
fn lap_times_read_as_gt7_prints_them() {
    for (secs, text) in [
        (92.4, "1'32.400"),
        (41.208, "0'41.208"),
        (3599.5, "59'59.500"),
        (0.0, "--'--.---"),
        (f32::NAN, "--'--.---"),
    ] {
        assert_eq!(lap_time(secs).as_str(), text);
    }
    let mut laps = LapTable::default();
    laps.update(&FH6TelemetryData::default());
    assert!(!laps.racing && laps.gap().is_none());
    laps.update(&FH6TelemetryData {
        lap_number: 2,
        race_position: 3,
        last_lap: 93.1,
        best_lap: 92.4,
        ..Default::default()
    });
    assert!(laps.racing && near(laps.gap().unwrap_or(0.0), 0.7, 1e-3));
}

// --- The compact layout ----------------------------------------------------------------------

/// The digits of the compact's numerals on their cap height (Titillium Web Bold).
const DIGIT: f32 = 0.8235;

#[test]
fn the_host_asks_for_the_compact_layout_with_the_binnacles_box() {
    let (config, tokens) = (AppConfig::default(), Tokens::default());
    for view in [View::Cockpit, View::Hood, View::Chase] {
        for target in [(3840, 2160), (5120, 1440), (1920, 1080)] {
            let mut layout = placement::layout(ClusterTheme::Gt7ModularTripod, &config, &tokens, view, target);
            assert!(!compact::asked(&layout), "{view:?} keeps its own layout");
            layout.envelope = compact::FRAME;
            assert_eq!(compact::asked(&layout), view == View::Cockpit);
        }
    }
}

/// True when the disc of radius `r` round `at` lies in the box, corners of radius 80 included.
fn in_the_box(at: Vec2, r: f32) -> bool {
    let half = compact::FRAME.max;
    let corner = 80.0;
    let (x, y) = (at.x.abs(), at.y.abs());
    if x <= half.x - corner || y <= half.y - corner {
        return x + r <= half.x && y + r <= half.y;
    }
    vec2(x - (half.x - corner), y - (half.y - corner)).length() + r <= corner
}

#[test]
fn the_compact_layout_stays_in_its_box() {
    for p in compact::outline() {
        assert!(in_the_box(p, 1.0), "roof {p:?}");
    }
    for i in [0, 1, LENSES / 2, LENSES - 1] {
        let (at, _) = compact::STRIP.lens(i);
        assert!(in_the_box(at, 18.5), "lens {i} {at:?}");
    }
    // The ring, its red zone, the limiter's mark and the lamp's light.
    let ring = compact::RING;
    let reach = ring.red[1].max(ring.mark[1]);
    for i in 0..=100 {
        let deg = START_DEG + SWEEP_DEG * i as f32 / 100.0;
        assert!(
            in_the_box(super::geom::on(compact::DIAL, reach, deg), 1.0),
            "ring at {deg}"
        );
    }
    let lamp = compact::DIAL + vec2(0.0, compact::LAMP_DROP);
    assert!(in_the_box(lamp, compact::LAMP_R + 12.5));
    assert!(in_the_box(compact::LOGO.max, 1.0) && in_the_box(compact::LOGO.min, 1.0));
    // The body clears the dials, and the gear, its box and the speed keep the box rules' floors.
    let inner = compact::DIAL.x - reach;
    assert!(compact::outline()
        .iter()
        .all(|p| p.y < -140.0 || p.x.abs() < inner + 8.0));
    const { assert!(compact::GEAR_CAP >= 168.0 && compact::READOUT_CAP >= 84.0) };
    const { assert!(compact::SPEED_CAP >= 42.0 && compact::REV_CAP >= 42.0 && compact::BOX.cap >= 42.0) };
}

/// The least air between two of `boxes`.
fn least_air(boxes: &[Rect]) -> f32 {
    let mut least = f32::MAX;
    for (i, a) in boxes.iter().enumerate() {
        for b in &boxes[..i] {
            least = least.min(compact::air(a, b));
        }
    }
    least
}

#[test]
fn the_compacts_numerals_stand_apart_on_every_scale() {
    let digit = DIGIT * compact::SPEED_CAP;
    // A unit's size: its advance at a cap height of 42 px.
    let units = [(vec2(117.8, 42.0), 20.0, 100.0), (vec2(142.6, 42.0), 40.0, 200.0)];
    for (unit, step, first) in units {
        for i in 0..20 {
            let end = first + step * i as f32;
            let major = compact::speed_step(end);
            let numerals: Vec<Rect> = compact::numerals(end, major, 1.0, digit, compact::SPEED_CAP).collect();
            assert!((2..=5).contains(&numerals.len()), "{end}: {}", numerals.len());
            assert!(least_air(&numerals) > 16.0, "{end}: {}", least_air(&numerals));
            let own = compact::unit_box(compact::unit_at(end, digit, unit), unit);
            for n in &numerals {
                assert!(compact::air(&own, n) > 3.0, "{end}: the unit touches {n:?}");
            }
        }
    }
    let digit = DIGIT * compact::REV_CAP;
    let own = compact::unit_box(compact::RPM_AT, vec2(106.4, 42.0));
    for max in LIMITERS.into_iter().chain([13_500.0, 15_000.0, 26_000.0, 45_000.0]) {
        let s = rev_scale_in(max, &compact::REV_STEPS);
        assert!(s.end >= max && (s.end / s.major).fract() == 0.0, "{max}: {s:?}");
        let numerals: Vec<Rect> = compact::numerals(s.end, s.major, 1000.0, digit, compact::REV_CAP).collect();
        assert!(least_air(&numerals) > 2.5, "{max}: {}", least_air(&numerals));
        assert!(numerals.iter().all(|n| compact::air(&own, n) > 5.0), "{max}");
    }
    // The board's place on the board's scale.
    assert_eq!(compact::unit_at(200.0, DIGIT * 42.0, units[0].0), vec2(-24.0, 36.0));
}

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

#[test]
fn the_compact_layout_draws_whole_without_its_render() {
    const TARGET: (u32, u32) = (3840, 2160);
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::NOOP;
    desc.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(desc);
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("no-op adapter");
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("no-op device");
    let tokens = Tokens::default();
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("kit");
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    kit.fonts_mut().load_dir(&fonts).expect("fonts");
    kit.bind_font_roles();
    let target = Offscreen::new(&device, TARGET.0, TARGET.1);
    let config = AppConfig::default();
    let palette = Palette::family(&tokens, "race");
    let logo = Logo {
        custom_name: "TJX".into(),
        ..Logo::default()
    };
    let mut layout = placement::layout(ClusterTheme::Gt7ModularTripod, &config, &tokens, View::Cockpit, TARGET);
    layout.envelope = compact::FRAME;
    let since = repairs();
    let review = STATES.iter().map(|s| s.telemetry());
    // Reverse, the tenth gear on its limiter, and a car that turns 18,000 rpm.
    let more =
        [(0, 1200.0, 8700.0), (10, 8690.0, 8700.0), (3, 17_600.0, 18_000.0)].map(|(gear, rpm, max)| FH6TelemetryData {
            gear,
            current_engine_rpm: rpm,
            engine_max_rpm: max,
            ..STATES[1].telemetry()
        });
    for (i, packet) in review.chain(more).enumerate() {
        let mut dash = Gt7ModularTripod::new(&mut kit.setup(&device, &queue, None));
        let ctx = DriveContext {
            config: &config,
            palette: &palette,
            tokens: &tokens,
            fonts: kit.font_choice(None),
            logo: &logo,
            view: View::Cockpit,
            limiter_style: LimiterStyle::Strobe,
        };
        let mut driver = Driver::new();
        for _ in 0..30 {
            driver.step(&mut dash, &packet, &ctx, SEQUENCE_DT);
        }
        // The frame is whole once every glyph it uses is in the atlas.
        for _ in 0..64 {
            let mut p = kit.begin_frame(&layout);
            dash.draw(&mut p, &layout);
            // The default faces keep the board's sizes: nothing had to shrink to fit.
            let mut gear = label(dash.faces.gear, compact::GEAR_CAP, Color::WHITE, Align::Center);
            fit_width(&p, "8", &mut gear, compact::GEAR_ROOM - compact::BESIDE);
            fit_width(&p, "1O", &mut gear, compact::GEAR_ROOM);
            let mut speed = dash.figure(&p, compact::READOUT_CAP, Color::WHITE, Align::Center);
            fit_width(&p, "888", &mut speed, compact::READOUT_ROOM);
            assert_eq!((gear.cap, speed.cap), (compact::GEAR_CAP, compact::READOUT_CAP));
            if kit.scene().missing_glyph_count() == 0 {
                break;
            }
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            kit.render(
                &device,
                &queue,
                &mut encoder,
                target.view(),
                OFFSCREEN_FORMAT,
                TARGET,
                1.0,
            );
            queue.submit([encoder.finish()]);
            kit.frame_submitted();
        }
        let scene = kit.scene();
        assert_eq!(scene.missing_glyph_count(), 0, "packet {i}");
        assert_eq!((scene.dropped(), scene.non_finite_count()), (0, 0), "packet {i}");
        assert!(scene.instance_count() > 100, "packet {i} draws its parts");
        // Everything lands in the box round the anchor, but for the last of a glow's fade.
        let own = scene.bounds();
        let soft = Vec2::splat(3.0);
        let (min, max) = (
            layout.anchor + compact::FRAME.min - soft,
            layout.anchor + compact::FRAME.max + soft,
        );
        assert!(
            own.min.x >= min.x && own.min.y >= min.y && own.max.x <= max.x && own.max.y <= max.y,
            "packet {i}: {own:?}"
        );
    }
    assert_eq!(repairs(), since, "the kit had to repair a value");
}
