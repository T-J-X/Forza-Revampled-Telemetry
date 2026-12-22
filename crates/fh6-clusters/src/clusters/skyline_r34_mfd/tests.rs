//! Unit tests without a GPU: the zone table against the envelope, the tachometer's scale for any
//! car, the F-TORQUE dial's real scale, the ATTESA model's rules, the history, the options and
//! the static cap on printed colours.
use super::model::{self, Attesa, AttesaInput, Drive, History, TachScale};
use super::*;
use fh6_core::AppConfig;
use fh6_kit::Rect;

/// The cockpit envelope round the anchor (1440 × 560 from (1200, 1515)).
fn envelope() -> Rect {
    Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0)
}

fn inside(r: Rect) -> bool {
    let e = envelope();
    r.min.x >= e.min.x && r.min.y >= e.min.y && r.max.x <= e.max.x && r.max.y <= e.max.y
}

#[test]
fn every_zone_stays_inside_the_cockpit_envelope() {
    let g = &GEOM;
    let lamps = Rect::from_center_size(vec2(0.0, g.lamp_y), vec2(g.lamp_span, 2.0 * (g.lamp_r + 7.0)));
    let tach = Rect::from_center_size(g.tach, Vec2::splat(2.0 * g.ring_r));
    let speed = Rect::from_center_size(g.speed, g.speed_size);
    let mini = Rect::from_center_size(g.mini, Vec2::splat(2.0 * g.mini_outer));
    let gpod = Rect::from_center_size(g.gpod, g.gpod_size);
    let tl = Rect::from_center_size(g.tile_l, g.tile_size);
    let tr = Rect::from_center_size(g.tile_r, g.tile_size);
    for (name, r) in [
        ("lamps", lamps),
        ("tach", tach),
        ("speed", speed),
        ("mini", mini),
        ("gpod", gpod),
        ("tile_l", tl),
        ("tile_r", tr),
    ] {
        assert!(inside(r), "{name} {r:?} leaves the envelope");
    }
    // The parts float apart: no two overlap.
    let parts = [lamps, tach, speed, mini, gpod, tl, tr];
    for (i, a) in parts.iter().enumerate() {
        for b in &parts[i + 1..] {
            let overlap = a.min.x < b.max.x && b.min.x < a.max.x && a.min.y < b.max.y && b.min.y < a.max.y;
            assert!(!overlap, "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn the_gear_window_sits_in_the_dead_zone_and_holds_a_cap_of_150() {
    let g = &GEOM;
    // Its rounded bottom corners (radius 14, the recipe's) stay on the face, below the scale's
    // ends (the scale leaves 55° free on either side of 6).
    let r = 14.0 * (1.0 - core::f32::consts::FRAC_1_SQRT_2);
    let corner = vec2(g.win_half_bottom - r, g.win_bottom - r);
    assert!(corner.length() < g.face_r, "the window's corner leaves the face");
    let from_six = (corner.x / corner.y).atan().to_degrees();
    let free = 180.0 - model::SWEEP_DEG / 2.0;
    assert!(from_six < free, "the window reaches into the scale ({from_six}°)");
    // Clear of the hub, and tall enough for the gear's cap with its padding.
    assert!(g.win_top > g.hub_r + 8.0);
    assert!(g.win_bottom - g.win_top - 2.0 * g.win_inset >= g.gear_cap);
    // The needle's tip ends inside the ticks.
    assert!(g.needle_tip < g.tick_out && g.needle_tip > g.tick_out - g.major.0);
}

#[test]
fn the_tach_scale_follows_the_car() {
    // The review car's 8,700 r/min limiter gets the R34's own 0 to 10 with red from 8.
    let s = TachScale::for_max(8700.0);
    assert_eq!(s.end, 10_000.0);
    assert_eq!(s.red, 8000.0);
    // A diesel, a race engine and nonsense.
    assert_eq!(TachScale::for_max(4500.0).end, 6000.0);
    assert_eq!(TachScale::for_max(12_000.0).end, 13_000.0);
    let bad = TachScale::for_max(f32::NAN);
    assert!(bad.end > 0.0 && bad.angle(f32::INFINITY).is_finite());
    // The red line is never past the end, and the numerals fit the table.
    for max in [3000.0, 6500.0, 8700.0, 9500.0, 11_000.0, 18_500.0] {
        let s = TachScale::for_max(max);
        assert!(s.red <= s.end && s.red < max + 1.0, "{max}");
        assert!(s.thousands() as usize <= 20);
    }
}

/// Degrees clockwise from 3 o'clock, counted on past 360 as `RESEARCH.md` 21 does.
fn scale_deg(s: &TachScale, rpm: f32) -> f32 {
    s.angle(rpm).to_degrees() + 360.0
}

#[test]
fn the_rev_scale_bends_as_on_the_v_spec() {
    // Read off the straight-on photo (RESEARCH.md 21): the first 500 r/min take 2.5 degrees, from
    // there to 3,000 every 500 take 7.5, and above that every 1,000 take 30.
    let car = TachScale::for_max(8700.0);
    let low = [145.0, 147.5, 155.0, 162.5, 170.0, 177.5, 185.0];
    let high = [215.0, 245.0, 275.0, 305.0, 335.0, 365.0, 395.0];
    let low = (0u8..).zip(low).map(|(k, deg)| (f32::from(k) * 500.0, deg));
    let high = (4u8..).zip(high).map(|(k, deg)| (f32::from(k) * 1000.0, deg));
    for (rpm, want) in low.chain(high) {
        let got = scale_deg(&car, rpm);
        assert!((got - want).abs() < 0.01, "{rpm} at {got}, on the car at {want}");
    }
}

#[test]
fn every_car_gets_the_same_sweep_and_the_same_bend() {
    // The limiter, the scale's end and its bend, and where 1,000 and the bend then stand (from
    // the board's own drawing, boards/v4.2/gen42.mjs).
    let cars = [
        (3900.0, 5.0, 2.0, 166.74, 199.35),
        (6000.0, 7.0, 2.0, 159.29, 180.71),
        (8700.0, 10.0, 3.0, 155.0, 185.0),
        (12_800.0, 14.0, 4.0, 152.04, 183.73),
    ];
    for (limiter, end, bend, first, at_bend) in cars {
        let s = TachScale::for_max(limiter);
        assert_eq!(s.end, end * 1000.0, "{limiter}");
        let deg = |thousands: f32| scale_deg(&s, thousands * 1000.0);
        for (thousands, want) in [(0.0, 145.0), (1.0, first), (bend, at_bend), (end, 395.0)] {
            let got = deg(thousands);
            assert!((got - want).abs() < 0.01, "{limiter}: {thousands} at {got}, not {want}");
        }
        // The first 500 a twelfth of a step, the first 1,000 a third, then halves up to the bend,
        // then whole steps.
        let step = deg(end) - deg(end - 1.0);
        assert!((deg(0.5) - deg(0.0) - step / 12.0).abs() < 0.01, "{limiter}");
        assert!((deg(1.0) - deg(0.0) - step / 3.0).abs() < 0.01, "{limiter}");
        assert!((deg(bend) - deg(bend - 1.0) - step / 2.0).abs() < 0.01, "{limiter}");
        assert!((deg(bend + 1.0) - deg(bend) - step).abs() < 0.01, "{limiter}");
    }
    // It never runs backwards or stands still, on any car, and stops at both ends.
    for limiter in [0.0, 2500.0, 3900.0, 6500.0, 8700.0, 12_500.0, 19_000.0, 1.0e9] {
        let s = TachScale::for_max(limiter);
        let steps = s.thousands() * 4;
        for k in 1..=steps {
            let (a, b) = ((k - 1) as f32 * 250.0, k as f32 * 250.0);
            assert!(s.angle(b) > s.angle(a), "{limiter}: {b} is not past {a}");
        }
        assert_eq!(s.angle(-500.0), s.angle(0.0));
        assert_eq!(s.angle(s.end * 2.0), s.angle(s.end));
        assert_eq!(s.angle(f32::NAN), s.angle(0.0));
    }
}

#[test]
fn the_ftorque_dial_reads_the_real_scale() {
    // The breakpoints read off the photo (RESEARCH.md 16.1).
    assert_eq!(model::ftorque_deg(0.0), 0.0);
    assert!((model::ftorque_deg(10.0) - 154.0).abs() < 1e-3);
    assert!((model::ftorque_deg(15.0) - 174.0).abs() < 1e-3, "15 at 12 o'clock");
    assert!((model::ftorque_deg(50.0) - 272.0).abs() < 1e-3);
    assert_eq!(model::ftorque_deg(80.0), 272.0);
    assert_eq!(model::ftorque_deg(f32::NAN), 0.0);
    // Monotonic, and steep below 100 N·m, shallow above.
    let mut last = -1.0;
    for i in 0..=500 {
        let d = model::ftorque_deg(i as f32 * 0.1);
        assert!(d >= last);
        last = d;
    }
    let low = model::ftorque_deg(10.0) - model::ftorque_deg(0.0);
    let high = model::ftorque_deg(50.0) - model::ftorque_deg(40.0);
    assert!(low > 8.0 * high, "{low} vs {high}");
}

fn drive(slip: f32, throttle: f32, brake: f32, g_long: f32, g_lat: f32) -> AttesaInput {
    AttesaInput {
        slip_deg: slip,
        speed_ms: 30.0,
        throttle,
        brake,
        g_long,
        g_lat,
    }
}

#[test]
fn the_attesa_model_keeps_the_real_systems_rules() {
    // A clean pull stays near the 10 % base (A1: 0:100 under acceleration, A2: the base).
    let pull = Attesa::target(&drive(0.0, 1.0, 0.0, 0.42, 0.05));
    assert!((0.09..=0.14).contains(&pull), "clean pull {pull}");
    // The rear stepping out sends torque forward, never past 50:50 (A1, A4).
    let slide = Attesa::target(&drive(25.0, 0.6, 0.0, 0.1, 0.3));
    assert!(slide > 0.4 && slide <= 0.5, "slide {slide}");
    assert_eq!(Attesa::target(&drive(90.0, 1.0, 0.0, 1.0, 0.0)), 0.5);
    // Hard cornering reduces it (A5), the brake cuts it.
    let corner = Attesa::target(&drive(0.0, 0.3, 0.0, 0.0, 1.2));
    assert!(corner < 0.05, "cornering {corner}");
    assert_eq!(Attesa::target(&drive(25.0, 0.0, 1.0, -1.0, 0.5)), 0.0);
    // Parked, body slip is noise: the base share.
    let parked = Attesa::target(&AttesaInput {
        slip_deg: 80.0,
        speed_ms: 0.5,
        ..AttesaInput::default()
    });
    assert!((parked - model::ATTESA_FLOOR).abs() < 1e-6);
    // Hostile input stays in range.
    let nan = Attesa::target(&drive(f32::NAN, f32::INFINITY, f32::NAN, f32::NEG_INFINITY, f32::NAN));
    assert!((0.0..=0.5).contains(&nan));
    // The lag settles on the target, like the clutch's pressure ramp.
    let mut a = Attesa::default();
    let i = drive(25.0, 0.6, 0.0, 0.1, 0.3);
    for _ in 0..120 {
        a.update(&i, 1.0 / 60.0);
    }
    assert!((a.share() - Attesa::target(&i)).abs() < 1e-3);
}

#[test]
fn front_torque_follows_the_drivetrain() {
    assert_eq!(model::front_torque_x10(Drive::Rear, 0.5, 400.0), 0.0);
    assert_eq!(model::front_torque_x10(Drive::Front, 0.1, 400.0), 40.0);
    assert!((model::front_torque_x10(Drive::All, 0.25, 400.0) - 10.0).abs() < 1e-4);
    assert_eq!(Drive::from_raw(2), Drive::All);
    assert_eq!(Drive::from_raw(-7), Drive::Rear);
    // Torque from verified power and rpm: 310 kW at 8,700 r/min is about 340 N·m.
    let t = model::engine_torque(310_000.0, 8700.0);
    assert!((t - 340.3).abs() < 0.5, "{t}");
    assert_eq!(model::engine_torque(310_000.0, 0.0), 0.0);
    assert_eq!(model::engine_torque(-5000.0, 6000.0), 0.0);
}

#[test]
fn boost_reads_in_the_late_mfds_unit() {
    // The review states: -2 psi idle, 16 psi on the limiter (RESEARCH.md 12).
    assert!((model::boost_x100kpa(-2.0) + 0.138).abs() < 1e-3);
    assert!((model::boost_x100kpa(16.0) - 1.103).abs() < 1e-3);
    assert_eq!(model::boost_fraction(model::BOOST_MIN), 0.0);
    assert_eq!(model::boost_fraction(model::BOOST_MAX), 1.0);
    assert!(
        (model::boost_fraction(0.0) - 0.294).abs() < 1e-3,
        "the zero line a quarter in"
    );
}

#[test]
fn the_history_holds_thirty_seconds_and_keeps_its_peaks() {
    let mut h = History::default();
    assert!(h.is_empty());
    h.update(0.2, 0.0);
    assert_eq!(h.len(), 1);
    // 40 s at 60 fps: the ring holds the last 600 samples (30 s at 20 Hz).
    for i in 0..2400 {
        let v = if i == 2390 { 0.9 } else { 0.3 };
        h.update(v, 1.0 / 60.0);
    }
    assert_eq!(h.len(), model::HISTORY_LEN);
    // A one-sample spike survives the graph's grouping.
    let newest = (0..3).filter_map(|b| h.bucket_max(b, 4)).fold(0.0, f32::max);
    assert!((newest - 0.9).abs() < 1e-6, "{newest}");
    assert!(h.bucket_max(model::HISTORY_LEN, 4).is_none());
    h.clear();
    assert!(h.is_empty());
}

#[test]
fn options_read_the_osd_keys_and_ignore_nonsense() {
    let mut cfg = AppConfig::default();
    assert_eq!(Options::from_config(&cfg), Options::default());
    cfg.extra.insert("SkylineR34MfdPreset".into(), "NismoBlack".into());
    cfg.extra.insert("SkylineR34MfdNeedle".into(), "#00FF00".into());
    cfg.extra.insert("SkylineR34MfdFace".into(), "not a colour".into());
    cfg.extra.insert("SkylineR34MfdRedBoost".into(), serde_json::json!(0.8));
    cfg.extra.insert("SkylineR34MfdRedTorque".into(), "250".into());
    cfg.extra.insert("SkylineR34MfdGraph".into(), "g".into());
    let o = Options::from_config(&cfg);
    assert_eq!(o.preset, Preset::NismoBlack);
    assert!(o.needle.is_some());
    assert!(o.face.is_none());
    assert!((o.red_boost - 0.8).abs() < 1e-6);
    assert_eq!(o.red_torque, 100.0);
    assert_eq!(o.graph, GraphSource::GLong);
}

#[test]
fn printed_parts_stay_under_the_static_cap_in_every_preset() {
    let tokens = fh6_kit::Tokens::default();
    let pal = Palette::family(&tokens, "classicAnalog");
    for preset in [
        Preset::StockNight,
        Preset::StockDay,
        Preset::NismoBlack,
        Preset::NismoWhite,
    ] {
        let o = Options {
            preset,
            ..Options::default()
        };
        let look = Look::new(&o, &pal);
        assert!(look.face.luminance() <= 0.181, "{preset:?} face");
        assert!(look.print_red.luminance() <= 0.061, "{preset:?} red print");
        if look.face.luminance() <= 0.1 {
            assert!(look.print.luminance() <= 0.171, "{preset:?} print on a dark face");
        }
        // The live gear and speed stay brighter than any printed part.
        assert!(look.lcd_ink.luminance() > look.print.luminance());
    }
    // A driver's white face is held under the cap too.
    let o = Options {
        face: model::parse_hex("#FFFFFF"),
        ..Options::default()
    };
    assert!(Look::new(&o, &pal).face.luminance() <= 0.181);
    let hw = Hardware::new();
    for c in [hw.hair, hw.caption, hw.mfd_ring, hw.mfd_hub, hw.peak_top, hw.g_ring] {
        assert!(c.luminance() <= 0.171);
    }
}

#[test]
fn numbers_format_without_allocating_and_without_minus_zero() {
    assert_eq!(model::fixed(0.375, 2).as_str(), "0.38");
    assert_eq!(model::fixed(-0.001, 2).as_str(), "0.00");
    assert_eq!(model::fixed(42.0, 1).as_str(), "42.0");
    assert_eq!(model::fixed(f32::NAN, 0).as_str(), "0");
    assert!(model::parse_hex("#E0213A").is_some());
    assert!(model::parse_hex("E0213A").is_some());
    assert!(model::parse_hex("#E0213").is_none());
    assert!(model::parse_hex("#ZZ213A").is_none());
}

#[test]
fn an_upshift_is_told_from_a_downshift() {
    assert!(gear_rank(Gear::from_raw(5)) > gear_rank(Gear::from_raw(4)));
    assert!(gear_rank(Gear::Neutral) > gear_rank(Gear::Reverse));
    assert!(gear_rank(Gear::from_raw(10)) > gear_rank(Gear::from_raw(9)));
}

/// The centre pair of the lamp row, the limiter's light, as drawn this frame.
fn centre_pair(dash: &SkylineR34Mfd, _: &Palette) -> Vec<Option<Color>> {
    vec![dash.lamp_color(LAMPS_SIDE - 1)]
}

#[test]
fn the_centre_pair_follows_the_drivers_limiter_style() {
    let theme = fh6_core::ClusterTheme::SkylineR34Mfd;
    crate::no_gpu::assert_follows_the_limiter_style(theme, SkylineR34Mfd::new, centre_pair);
    crate::no_gpu::assert_holds_through_a_bounce(theme, SkylineR34Mfd::new, centre_pair);
}

#[test]
fn the_lamp_row_is_full_and_steady_at_the_shift_point_and_flashes_only_on_the_limiter() {
    use crate::review::{HELD_LIMITER_FRAMES, HELD_SHIFT_FRAMES};
    let theme = fh6_core::ClusterTheme::SkylineR34Mfd;
    let style = fh6_core::LimiterStyle::Strobe;
    let mut dark_on_the_limiter = 0;
    crate::no_gpu::drive_held(theme, SkylineR34Mfd::new, style, |i, dash, _| {
        let pairs: Vec<bool> = (0..LAMPS_SIDE).map(|k| dash.lamp_color(k).is_some()).collect();
        if HELD_SHIFT_FRAMES.contains(&i) {
            assert!(pairs.iter().all(|&lit| lit), "shift frame {i}: {pairs:?}");
        }
        if HELD_LIMITER_FRAMES.contains(&i) {
            assert!(
                pairs[..LAMPS_SIDE - 1].iter().all(|&lit| lit),
                "limiter frame {i}: {pairs:?}"
            );
            dark_on_the_limiter += usize::from(!pairs[LAMPS_SIDE - 1]);
        }
    });
    assert!(dark_on_the_limiter > 0, "the strobe has dark frames on the limiter");
}

/// Drives the held review pull (a climb, the shift point, the limiter, an upshift, a climb) and
/// returns what `read` found after every frame.
fn over_the_held_pull<T>(read: impl Fn(&SkylineR34Mfd) -> T) -> Vec<T> {
    let mut seen = Vec::new();
    crate::no_gpu::drive_held(
        fh6_core::ClusterTheme::SkylineR34Mfd,
        SkylineR34Mfd::new,
        fh6_core::LimiterStyle::Strobe,
        |_, dash, _| seen.push(read(dash)),
    );
    seen
}

#[test]
fn the_needle_never_moves_past_the_engine() {
    let mut runs = vec![over_the_held_pull(|d| (d.needle.value(), d.sig.rpm))];
    let mut bounce = Vec::new();
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::SkylineR34Mfd,
        SkylineR34Mfd::new,
        fh6_core::LimiterStyle::Strobe,
        |_, d, _| bounce.push((d.needle.value(), d.sig.rpm)),
    );
    runs.push(bounce);
    for frames in runs {
        for (i, pair) in frames.windows(2).enumerate() {
            let ((before, _), (now, rpm)) = (pair[0], pair[1]);
            let (lo, hi) = (before.min(rpm) - 0.5, before.max(rpm) + 0.5);
            assert!(
                (lo..=hi).contains(&now),
                "frame {}: the needle went from {before} to {now}, the engine runs at {rpm}",
                i + 1
            );
        }
    }
}

#[test]
fn the_needle_rests_on_the_limiter_and_lets_go_on_the_upshift() {
    use crate::review::HELD_LIMITER_FRAMES;
    let seen = over_the_held_pull(|d| d.needle.value());
    let end = HELD_LIMITER_FRAMES.end as usize;
    let resting = &seen[HELD_LIMITER_FRAMES.start as usize + 3..end];
    let (lo, hi) = resting
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    assert!(hi - lo < 1.0, "the needle shakes over {} r/min on the limiter", hi - lo);
    // The revs are down at 6,900 on the third frame after the upshift; the needle follows at once.
    assert!(seen[end + 5] < 7100.0, "still at {} after the upshift", seen[end + 5]);
}

#[test]
fn torque_load_is_a_share_of_what_the_car_can_give() {
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let mut load = model::TorqueLoad::default();
    // Just got in, at a cruise: the pedal tells the load.
    assert!(near(load.update(168.0, 0.42), 42.0));
    assert!(near(load.update(20.0, 0.05), 5.0));
    assert!(near(load.update(-30.0, 0.0), 0.0));
    // A pull: from now on the car's own most counts, on any throttle.
    assert!(near(load.update(300.0, 1.0), 100.0));
    assert!(near(load.update(400.0, 0.95), 100.0));
    assert!(near(load.update(300.0, 1.0), 75.0));
    assert!(near(load.update(100.0, 0.4), 25.0));
    assert!(near(load.update(500.0, 0.8), 100.0));
    assert!(near(load.update(100.0, 0.4), 20.0));
    assert!(near(load.update(f32::NAN, f32::INFINITY), 0.0));
}

#[test]
fn the_torque_row_is_never_red_unless_the_driver_sets_a_mark() {
    let red = over_the_held_pull(|d| d.rows[2].mark.is_some() || d.rows[2].over);
    assert_eq!(red.iter().position(|r| *r), None, "red on that frame");
    let mut cfg = AppConfig::default();
    cfg.extra.insert("SkylineR34MfdRedTorque".into(), "90".into());
    assert_eq!(Options::from_config(&cfg).torque_mark(), Some(0.9));
}

#[test]
fn a_figure_changes_at_most_five_times_a_second() {
    let seen = over_the_held_pull(|d| [d.g_shown, d.rows[0].shown, d.rows[1].shown, d.rows[2].shown]);
    for (k, name) in ["G", "boost", "throttle", "torque"].iter().enumerate() {
        let changes: Vec<usize> = (1..seen.len()).filter(|&i| seen[i][k] != seen[i - 1][k]).collect();
        assert!(!changes.is_empty(), "the {name} figure never moves");
        assert!(
            changes.windows(2).all(|w| w[1] - w[0] >= 12),
            "the {name} figure changes on frames {changes:?}"
        );
    }
}
