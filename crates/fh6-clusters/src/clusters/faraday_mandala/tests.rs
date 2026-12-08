//! Unit tests of the layout and the dash's own state (no GPU): the physics has its own in
//! `physics.rs`, and the renders are checked by the golden harness and `dash_gates`.
use super::*;

/// The cockpit envelope (local px): x −720..720, y −320..240.
const ENVELOPE: Rect = Rect {
    min: Vec2 { x: -720.0, y: -320.0 },
    max: Vec2 { x: 720.0, y: 240.0 },
};

#[test]
fn the_onset_has_a_two_percent_guard() {
    // Rises only above 7% throttle, falls flat only at or below 5%: feathering between does not
    // flicker the surface (RESEARCH.md §7, the 2% design guard).
    assert!(!stands(false, 0.0));
    assert!(!stands(false, 0.06));
    assert!(!stands(false, ONSET_ON));
    assert!(stands(false, 0.08));
    assert!(stands(true, 0.06));
    assert!(stands(true, 0.051));
    assert!(!stands(true, ONSET_OFF));
    assert!(!stands(true, f32::NAN));
    let mut was = false;
    for t in [0.08, 0.06, 0.055, 0.06, 0.052] {
        was = stands(was, t);
        assert!(was, "feathering at {t} must hold the waves");
    }
}

fn inside(r: Rect) -> bool {
    r.min.x >= ENVELOPE.min.x && r.min.y >= ENVELOPE.min.y && r.max.x <= ENVELOPE.max.x && r.max.y <= ENVELOPE.max.y
}

#[test]
fn every_piece_stays_inside_the_cockpit_envelope() {
    let g = COCKPIT;
    let outer = g.scale_r + g.scale_cap;
    // The scale's numerals sit on the arc's 270°, not below the dish: its lowest point is at the
    // arc's ends (7:30 and 4:30).
    let low = g.dish.y + outer * (g.arc_start.sin()).max((g.arc_start + g.arc_sweep).sin());
    assert!(low <= ENVELOPE.max.y, "scale reaches y {low}");
    assert!(g.dish.y + g.band_r + g.band_w * 0.5 <= ENVELOPE.max.y, "band");
    // The lamp caps (radius 14) sit inside the envelope's top.
    assert!(g.lamp_y - 14.0 >= ENVELOPE.min.y, "lamps");
    let gear = Rect::from_center_size(g.gear, vec2(gear_width("10"), g.gear_cap * 1.2));
    let speed = Rect::from_center_size(g.speed, vec2(speed_width(), g.speed_cap * 1.2));
    assert!(inside(gear) && inside(speed) && inside(g.logo));
    assert!(g.response.y + g.label_cap <= ENVELOPE.max.y);
}

#[test]
fn the_plate_frame_is_inside_the_envelope() {
    // The recipe's FRAME (tools/asset-forge/src/recipes/faraday_mandala.rs) is the same rect; its
    // own test keeps every part inside it.
    assert!(inside(hardware::FRAME));
}

/// Advance widths (font units of 1000, cap height 688) of Saira Condensed Bold's digits, read from
/// `assets/fonts/saira-condensed/SairaCondensed-Bold.ttf` (`hmtx`), the gear's face.
fn gear_width(text: &str) -> f32 {
    let units: f32 = text
        .chars()
        .map(|c| match c {
            '0' => 477.0,
            '1' => 310.0,
            '8' => 487.0,
            'N' => 523.0,
            'R' => 494.0,
            _ => 487.0,
        })
        .sum();
    units / 688.0 * COCKPIT.gear_cap
}

/// Three tabular cells of Exo 2 (cell 615 units, cap 690, from `assets/fonts/exo-2/Exo2[wght].ttf`)
/// at the speed's cap: the widest the speed can be.
fn speed_width() -> f32 {
    3.0 * 615.0 / 690.0 * COCKPIT.speed_cap
}

#[test]
fn the_pieces_float_apart() {
    // Gear (its widest, "10") and speed (three cells) stand clear of the scale's numerals round
    // the dish, whose outer reach is the scale radius plus a numeral's cap.
    let g = COCKPIT;
    let reach = g.scale_r + g.scale_cap;
    for gear in ["10", "N", "R", "8"] {
        let edge = g.gear.x + gear_width(gear) * 0.5;
        assert!(edge < -reach, "gear {gear} reaches x {edge}");
    }
    let edge = g.speed.x - speed_width() * 0.5;
    assert!(edge > reach, "speed reaches x {edge}");
}

#[test]
fn the_hood_layout_keeps_the_plate_inside_the_hood_envelope() {
    // `draw` translates then scales, so a local point lands at HOOD_SCALE · p + HOOD_OFFSET; the
    // hood envelope is y −220..180 (tokens).
    let f = hardware::FRAME;
    let top = f.min.y * HOOD_SCALE + HOOD_OFFSET.y;
    let bottom = f.max.y * HOOD_SCALE + HOOD_OFFSET.y;
    assert!(top >= -220.0, "top {top}");
    assert!(bottom <= 180.0, "bottom {bottom}");
}

#[test]
fn a_gear_change_flips_through_flat_then_regrows_without_a_cut() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(3), dt, true, false);
    assert_eq!(c.sign(), 1.0);
    assert!(c.still_radius(203.0).is_none());
    c.update(Gear::Forward(4), dt, false, false);
    // The flip starts; the pattern is still whole (no regrowth yet), so nothing is cut.
    assert!(c.sign() > 0.7 && c.still_radius(203.0).is_none());
    let mut last = c.sign();
    let mut regrew_at = None;
    for frame in 0..60 {
        c.update(Gear::Forward(4), dt, false, false);
        let s = c.sign();
        assert!((s - last).abs() < 0.7, "the sign jumps at frame {frame}");
        last = s;
        if regrew_at.is_none() && c.still_radius(203.0).is_some() {
            regrew_at = Some(frame);
            // The regrowth starts at the flip's flat midpoint.
            assert!(s.abs() < 0.45, "regrowth starts at sign {s}");
        }
    }
    assert!(regrew_at.is_some());
    assert_eq!(c.sign(), -1.0);
    assert!(!c.running());
}

#[test]
fn a_resume_replays_no_gear_change() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(5), dt, true, false);
    // Hidden, then shown again in another gear after a 0.1 s frame: a resume.
    c.update(Gear::Forward(3), 0.1, 0.1 >= RESUME_DT, false);
    assert!(!c.running());
    assert_eq!(c.waved_share(203.0), 1.0);
}

#[test]
fn a_second_change_during_the_flip_does_not_jump_the_sign() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(3), dt, true, false);
    c.update(Gear::Forward(4), dt, false, false);
    c.update(Gear::Forward(4), dt, false, false);
    let before = c.sign();
    c.update(Gear::Forward(5), dt, false, false);
    assert!((c.sign() - before).abs() < 0.7);
}

#[test]
fn zero_dt_frames_do_not_restart_the_flip() {
    let mut c = GearChange::new();
    c.update(Gear::Forward(3), 1.0 / 60.0, true, false);
    c.update(Gear::Forward(4), 1.0 / 60.0, false, false);
    let s = c.sign();
    for _ in 0..10 {
        c.update(Gear::Forward(4), 0.0, false, false);
    }
    assert_eq!(c.sign(), s);
}

#[test]
fn under_reduced_flash_the_flip_fades_and_keeps_its_sign() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(3), dt, true, true);
    c.update(Gear::Forward(4), dt, false, true);
    for _ in 0..60 {
        c.update(Gear::Forward(4), dt, false, true);
        assert!(c.sign() >= 0.0);
    }
    assert_eq!(c.sign(), 1.0);
}

#[test]
fn lift_brings_a_dim_stage_to_the_floor_and_keeps_its_coverage() {
    let ink = Color::linear(1.0, 1.0, 1.0, 1.0);
    let red = Color::linear(1.0, 0.05, 0.02, 1.0);
    let lifted = lift(red, ink, LAMP_MIN_LUMA);
    assert!((lifted.luminance() - LAMP_MIN_LUMA).abs() < 1e-3);
    assert!(lifted.r >= lifted.g, "still red");
    let faded = lift(red.fade(0.5), ink, LAMP_MIN_LUMA);
    assert!((faded.a - 0.5).abs() < 1e-6);
    let green = Color::linear(0.1, 0.9, 0.2, 1.0);
    assert_eq!(lift(green, ink, LAMP_MIN_LUMA), green);
}

#[test]
fn light_weights_follow_the_virtual_light() {
    let rest = hardware::light_weights(deg(-135.0));
    assert_eq!(rest, [1.0, 0.0, 0.0]);
    let left = hardware::light_weights(deg(-160.0));
    assert!((left[1] - 1.0).abs() < 1e-5 && left[2] == 0.0);
    let right = hardware::light_weights(deg(-110.0));
    assert!((right[2] - 1.0).abs() < 1e-5 && right[1] == 0.0);
    assert_eq!(hardware::light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    // Under a third of the swing the rest render shows alone; past two thirds the swing render
    // has taken over, so two highlights never show at a partial weight there.
    assert_eq!(hardware::light_weights(deg(-135.0 - 25.0 * 0.3))[1], 0.0);
    assert_eq!(hardware::light_weights(deg(-135.0 + 25.0 * 0.7))[2], 1.0);
}

#[test]
fn the_rev_arc_runs_from_zero_to_max() {
    let mut s = Signals {
        max_rpm: 8700.0,
        ..Signals::default()
    };
    assert_eq!(FaradayMandala::arc_fraction(&s, 0.0), 0.0);
    assert!((FaradayMandala::arc_fraction(&s, 4350.0) - 0.5).abs() < 1e-6);
    assert_eq!(FaradayMandala::arc_fraction(&s, 12_000.0), 1.0);
    s.max_rpm = 0.0;
    assert_eq!(FaradayMandala::arc_fraction(&s, 3000.0), 0.0);
    // 7:30 to 4:30 clockwise.
    assert!((COCKPIT.arc_start.to_degrees() - 135.0).abs() < 1e-4);
    assert!((COCKPIT.arc_sweep.to_degrees() - 270.0).abs() < 1e-4);
}

#[test]
fn the_static_ink_stays_under_the_cap() {
    let c = static_ink(Color::linear(1.0, 1.0, 1.0, 1.0));
    assert!(c.luminance() <= STATIC_LUMA + 1e-4);
    let dim = Color::linear(0.01, 0.01, 0.01, 1.0);
    assert_eq!(static_ink(dim), dim);
}

#[test]
fn the_ring_lights_the_five_degree_facets() {
    let ring = RingLight::new(deg(RING_ANGLE_DEG), deg(RING_WIDTH_DEG), [1.0; 3]);
    assert!((ring.facet_tilt().to_degrees() - 5.0).abs() < 1e-4);
    // Every tilt stays under 22°, below which the studio mirrors black (optics.md §7), so the only
    // light on the dish is the ring and the key light's glints.
    const { assert!(MAX_TILT_DEG < 22.0) };
}
