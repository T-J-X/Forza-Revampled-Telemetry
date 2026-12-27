//! Optical checks for the proposed board. The signed layout supplies both sets of dimensions.
//! No change to the live glass until the one-rod board passes design review.

use super::{deg, vec2, Geom, Piece, Vec2, BEAD_SMOOTH, COCKPIT, HOOD};
use fh6_kit::optics::{contact_image_radius, Dispersion, Profile};
use fh6_kit::shape::blob_distance;

const ROD_RADIUS: f32 = 17.0;

#[test]
fn an_eight_pixel_emitter_leaves_clear_walls_in_the_sapphire_rod() {
    let section = Profile {
        thickness: ROD_RADIUS,
        bevel: ROD_RADIUS,
        base: 8.0,
        exponent: 2.0,
    };
    for eta in Dispersion::SAPPHIRE.primaries() {
        // Follow the entire cross section. A folded image must not light the outer wall again.
        let mut edge = None;
        for i in 0..=1700 {
            let r = i as f32 / 100.0;
            let x = contact_image_radius(&section, ROD_RADIUS, r, eta);
            assert!(x.is_finite() && x >= 0.0);
            if x >= 4.0 {
                edge.get_or_insert(r);
            } else {
                assert!(edge.is_none(), "second image at {r} px, index {eta}");
            }
        }
        let half = edge.expect("the 8 px emitter must end inside the glass");
        assert!(
            (2.0 * half - 23.0).abs() <= 0.5,
            "seen half-width {half} at index {eta}"
        );
        assert!(ROD_RADIUS - half >= 5.0);
    }
}

/// Grow the rod upwards into the former lamp row and keep the lower edge and the curvature.
fn wider_rod(g: Geom) -> Geom {
    let lift = ROD_RADIUS - g.rod_half_width;
    Geom {
        rod_half_width: ROD_RADIUS,
        rod_top_y: g.rod_top_y - lift,
        rod_end_y: g.rod_end_y - lift,
        ..g
    }
}

#[test]
fn the_front_edges_meet_at_shift_and_never_lead_the_reading() {
    for (original, clearance) in [(COCKPIT, 29.0), (HOOD, 14.0)] {
        let g = wider_rod(original);
        let bottom = g.rod_top_y + g.rod_half_width;
        assert_eq!(g.gear.y - g.gear_r - bottom, clearance);
        let radius = g.rod_radius();
        // At full bead size, the leading tangent is one angular radius ahead of the centre.
        let offset = (g.bead_r / radius).asin();
        for (idle, shift) in [(900, 8439), (0, 5820), (0, 9215), (0, 12125), (0, 19400)] {
            for rpm in idle..=shift {
                let share = (rpm - idle) as f32 / (shift - idle) as f32;
                let angle = (1.0 - share) * g.rod_half_angle() + offset;
                let x = radius * angle.sin();
                let y = g.rod_top_y + 2.0 * radius * (0.5 * angle).sin().powi(2);
                let right = vec2(x, y);
                let beads = [Piece::circle(vec2(-x, y), g.bead_r), Piece::circle(right, g.bead_r)];
                // The reading's radial line is tangent to the right bead. Check against the
                // existing scale independently of the centre calculation above.
                let reading = g.rod_point(1.0 - 0.5 * share);
                let radial = reading - g.rod_center();
                let tangent = radial.perp().normalize_or_zero();
                let error = (right - reading).dot(tangent) - g.bead_r;
                assert!(error.abs() < 0.005, "leading edge error {error} px at {rpm} rpm");
                let mid = vec2(0.0, y);
                let gap = blob_distance(&beads, 0.0, mid);
                if rpm == shift {
                    assert!(gap.abs() < 0.001);
                } else {
                    assert!(gap > 0.0, "early contact at {rpm} of {shift} rpm");
                }
                if rpm == shift - 1 {
                    // The existing blend across both beads would close even this positive gap.
                    assert!(blob_distance(&beads, BEAD_SMOOTH, mid) < 0.0);
                }
            }
        }
    }
}

#[test]
fn separate_braking_necks_leave_the_gear_lens_round_away_from_each_joint() {
    const BLEND: f32 = 10.0;
    for g in [COCKPIT, HOOD] {
        let left = g.side_rect(-1.0);
        let right = g.side_rect(1.0);
        let axis = |x| vec2(x, g.gear.y);
        let drops = [
            Piece::circle(g.gear, g.gear_r),
            Piece::pill(left),
            Piece::pill(right),
            Piece::capsule(axis(-g.gear_r), axis(left.max.x), 14.0),
            Piece::capsule(axis(g.gear_r), axis(right.min.x), 14.0),
        ];
        // The test must fail for three disconnected, perfectly round drops.
        for (rim, end) in [(-g.gear_r, left.max.x), (g.gear_r, right.min.x)] {
            let mid = axis((rim + end) * 0.5);
            assert!(blob_distance(&drops[..3], BLEND, mid) > 0.0);
            assert!(blob_distance(&drops, BLEND, mid) < 0.0);
        }
        // At full braking, bracket the surface on both halves at quarter-degree intervals.
        for quarter in 80..=640 {
            for sign in [-1.0, 1.0] {
                let angle = deg(sign * quarter as f32 * 0.25);
                let distance = |r| blob_distance(&drops, BLEND, Vec2::polar(g.gear, r, angle));
                assert!(distance(g.gear_r - 2.0) < 0.0 && distance(g.gear_r + 2.0) > 0.0);
            }
        }
    }
}
