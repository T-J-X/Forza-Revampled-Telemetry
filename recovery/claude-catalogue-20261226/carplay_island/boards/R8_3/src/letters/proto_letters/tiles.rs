//! Large parts in small pieces. The kit pays for every pixel of the box round a shape, and a ring
//! leaves much of its box empty: half of it as a dial's scale, nearly all of it as the cut edge of
//! a crystal.
use fh6_kit::{deg, vec2, Cap, Painter, Rect, Shape, Vec2};

/// Half a ring from `inner` to `outer`, clockwise from `start` (degrees), in six pieces, each with a
/// box of its own size.
pub(super) fn half_ring(c: Vec2, (inner, outer): (f32, f32), start: f32) -> [Shape<'static>; 6] {
    [0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(|i| {
        Shape::arc(
            c,
            0.5 * (inner + outer),
            outer - inner,
            deg(start + 30.0 * i),
            deg(30.0),
            Cap::Butt,
        )
    })
}

/// `strip` with its edges on whole pixels of the target. Two strips that darken what is there and
/// share an edge between two pixels would leave a bright seam.
fn on_pixels(p: &Painter<'_>, strip: Rect) -> Rect {
    let to_target = p.current_transform();
    let whole = to_target.apply_rect(&strip);
    let Some(back) = to_target.inverse() else {
        return strip;
    };
    back.apply_rect(&Rect::from_points(
        vec2(whole.min.x.round(), whole.min.y.round()),
        vec2(whole.max.x.round(), whole.max.y.round()),
    ))
}

/// Draws what `draw` draws, inside `tile` only.
pub(super) fn in_tile(p: &mut Painter<'_>, tile: Rect, draw: impl FnOnce(&mut Painter<'_>)) {
    p.scoped(|p| {
        p.clip(on_pixels(p, tile), 0.0);
        draw(p);
    });
}

/// No tile of a ring comes closer to its centre than this share of its inner radius.
pub(super) const TILE_REACH: f32 = 0.82;

/// The ring from `inner` to `outer` round `c` in twelve tiles that cover it and never overlap.
pub(super) fn ring_tiles(c: Vec2, inner: f32, outer: f32) -> [Rect; 12] {
    /// The heights at which the rows end, in inner radii: the tiles of a thin ring are smallest there.
    const ROWS: [f32; 3] = [0.453, 0.721, 0.907];
    let half_chord = |r: f32, y: f32| (r * r - y * y).max(0.0).sqrt();
    let tile = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_points(c + vec2(x0, y0), c + vec2(x1, y1));
    let [low, middle, high] = ROWS.map(|h| h * inner);
    // Each row: where it lies, and its nearest and its farthest height from the centre.
    let rows = [
        (-high, -middle, middle, high),
        (-middle, -low, low, middle),
        (-low, low, 0.0, low),
        (low, middle, low, middle),
        (middle, high, middle, high),
    ];
    let left = rows.map(|(y0, y1, near, far)| tile(-half_chord(outer, near), y0, -half_chord(inner, far), y1));
    let right = rows.map(|(y0, y1, near, far)| tile(half_chord(inner, far), y0, half_chord(outer, near), y1));
    let cap = half_chord(outer, high);
    let [l0, l1, l2, l3, l4] = left;
    let [r0, r1, r2, r3, r4] = right;
    [
        tile(-cap, -outer, cap, -high),
        l0,
        r0,
        l1,
        r1,
        l2,
        r2,
        l3,
        r3,
        l4,
        r4,
        tile(-cap, high, cap, outer),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiles_of_a_ring_cover_it_once_and_leave_out_most_of_its_box() {
        for (inner, outer, share) in [(214.1, 222.6, 0.25), (122.0, 228.6, 0.74), (134.0, 213.7, 0.70)] {
            let c = vec2(-472.0, -30.0);
            let tiles = ring_tiles(c, inner, outer);
            let holds = |t: &Rect, p: Vec2| p.x >= t.min.x && p.x < t.max.x && p.y >= t.min.y && p.y < t.max.y;
            for i in 0..720 {
                let (sin, cos) = (i as f32 * 0.5 + 0.13).to_radians().sin_cos();
                for radius in [inner + 0.01, 0.5 * (inner + outer), outer - 0.01] {
                    let at = c + vec2(cos, sin) * radius;
                    assert_eq!(tiles.iter().filter(|t| holds(t, at)).count(), 1, "{radius} at {i}");
                }
            }
            for t in &tiles {
                let nearest = vec2(c.x.clamp(t.min.x, t.max.x), c.y.clamp(t.min.y, t.max.y)) - c;
                assert!(nearest.length() > TILE_REACH * inner, "{nearest:?} of {inner}");
            }
            let area: f32 = tiles.iter().map(|t| t.width() * t.height()).sum();
            assert!(area < share * (2.0 * outer).powi(2), "{area} of {inner} to {outer}");
        }
    }

    #[test]
    fn a_half_ring_has_no_gap_and_its_boxes_are_smaller_than_its_own() {
        let (c, band) = (vec2(-472.0, -30.0), (220.6, 244.0));
        for start in [-25.0, 0.0, 25.0] {
            let mut next = deg(start);
            let mut area = 0.0;
            for piece in half_ring(c, band, start) {
                let Shape::Arc { start, sweep, .. } = piece else {
                    panic!("{piece:?}");
                };
                assert!((start - next).abs() < 1e-5, "{start} after {next}");
                next = start + sweep;
                area += piece.bounds().width() * piece.bounds().height();
            }
            assert!((next - deg(start + 180.0)).abs() < 1e-5);
            assert!(area < 0.7 * 2.0 * band.1 * band.1, "{area}");
        }
    }
}
