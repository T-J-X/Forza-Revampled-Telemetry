//! Unit tests of the layout and the dash's own state (no GPU): the physics has its own in
//! `physics.rs`, and the renders are checked by the golden harness and `dash_gates`.
use super::*;

/// The cockpit envelope (local px): x −720..720, y −320..240.
const ENVELOPE: Rect = Rect {
    min: Vec2 { x: -720.0, y: -320.0 },
    max: Vec2 { x: 720.0, y: 240.0 },
};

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
    assert!(
        inside(hardware::FRAME) || hardware::FRAME.min.y >= -330.0,
        "plate frame"
    );
    assert!(g.lamp_y - 14.0 >= ENVELOPE.min.y, "lamps");
    let gear = Rect::from_center_size(g.gear, vec2(g.gear_cap * 1.4, g.gear_cap * 1.2));
    let speed = Rect::from_center_size(g.speed, vec2(g.speed_cap * 2.4, g.speed_cap * 1.2));
    assert!(inside(gear) && inside(speed) && inside(g.logo));
    assert!(g.response.y + g.label_cap <= ENVELOPE.max.y);
}

#[test]
fn the_pieces_float_apart() {
    // Gear and speed stand clear of the scale's numerals round the dish.
    let g = COCKPIT;
    let reach = g.scale_r + g.scale_cap;
    assert!(g.gear.x.abs() - g.gear_cap * 0.7 > reach, "gear overlaps the scale");
    assert!(g.speed.x.abs() - g.speed_cap * 1.2 > reach, "speed overlaps the scale");
}

#[test]
fn hardware_frame_matches_the_recipe() {
    // tools/asset-forge/src/recipes/faraday_mandala.rs: FRAME = [-380, -330, 380, 250].
    let f = hardware::FRAME;
    assert_eq!([f.min.x, f.min.y, f.max.x, f.max.y], [-380.0, -330.0, 380.0, 250.0]);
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
