//! The lamps as light (board r6): the jewel, the BRAKE lens, the two lamps at the ends of the gear's slot,
//! and the line that takes their place on the limiter. What they throw on the metal round them is a layer of
//! the renders; the lamp behind the rev counter's band is in `print.rs`.
use super::lamps::Lamps;
use super::print::TACH;
use super::wheels::{CORNER, OPENING, SLOT};
use fh6_kit::{vec2, Affine, Color, Gradient, Painter, Radii, Rect, Shape, Stroke, Vec2};

/// Where the jewel and the BRAKE lens sit, and their radius (px).
pub(super) const JEWEL: (Vec2, f32) = (vec2(TACH.x + 51.0, TACH.y + 78.0), 14.0);
pub(super) const BRAKE: (Vec2, f32) = (vec2(TACH.x - 34.1, TACH.y + 139.15), 9.6);

/// The jewel's glass from its middle to its rim, and the middle's place in it.
const GLASS: [(f32, [u8; 3]); 3] = [
    (0.0, [0xFF, 0xFF, 0xFB]),
    (0.68, [0xFF, 0xF6, 0xDE]),
    (1.0, [0xF3, 0xC9, 0x8A]),
];
const OFF_CENTRE: Vec2 = vec2(-0.84, -1.4);
/// The BRAKE lens: its filament and its glass.
const FILAMENT: [f32; 3] = [1.0, 0.19, 0.10];
const RED_GLASS: [f32; 3] = [0.78, 0.020, 0.012];
/// The light of a slot lamp from the lamp outwards (px, at the slot's end), with its opacity, and how wide
/// and high it reaches.
const AMBER: [(f32, [f32; 3], f32); 5] = [
    (0.0, [1.0, 0.70, 0.20], 1.0),
    (0.36, [1.0, 0.53, 0.07], 1.0),
    (0.62, [0.86, 0.33, 0.022], 0.72),
    (0.84, [0.60, 0.18, 0.010], 0.22),
    (1.0, [0.40, 0.10, 0.005], 0.0),
];
const REACH: Vec2 = vec2(78.0, 47.0);
/// How far in from the edge of the opening the line runs (px), and its three strokes, the widest first:
/// width, colour, opacity.
const INSET: f32 = 3.5;
const LINE: [(f32, [f32; 3], f32); 3] = [
    (9.0, [0.55, 0.09, 0.006], 0.35),
    (5.6, [1.0, 0.255, 0.022], 1.0),
    (2.0, [1.0, 0.40, 0.07], 1.0),
];
/// The figure of the gear: white, and warmed by the lamps at the shift.
const FIGURE: [f32; 3] = [0.90, 0.895, 0.88];
const WARMED: [f32; 3] = [1.0, 0.875, 0.60];

fn color([r, g, b]: [f32; 3], alpha: f32) -> Color {
    Color::linear(r, g, b, alpha)
}

/// The line round the gear is the light of the two lamps in a clear guide: full at the ends of the slot,
/// half as strong midway. `t` runs from -1 at the upper end to 1 at the lower.
fn guided(t: f32) -> f32 {
    0.5 + 0.5 * t.abs().powf(1.6)
}

/// The colour of the gear's figure.
pub(super) fn gear(lamps: &Lamps) -> Color {
    color(if lamps.slot() { WARMED } else { FIGURE }, 1.0)
}

/// Every lamp but the band's, as it burns on this frame. The gear lies under them.
pub(super) fn draw(p: &mut Painter<'_>, lamps: &Lamps) {
    if lamps.brake() {
        let (at, r) = BRAKE;
        let light = Gradient::radial(at, r)
            .stop(0.45, color(FILAMENT, 1.0))
            .stop(0.72, color(RED_GLASS, 1.0));
        p.fill(&Shape::circle(at, r), light);
    }
    if lamps.jewel() > 0.0 {
        let (at, r) = JEWEL;
        let light = GLASS.iter().fold(
            Gradient::radial(at + OFF_CENTRE, 1.12 * r),
            |light, &(to, [r, g, b])| light.stop(to, Color::srgb8(r, g, b, 255)),
        );
        p.scoped(|p| {
            p.set_opacity(lamps.jewel());
            p.fill(&Shape::circle(at, r), light);
        });
    }
    if lamps.slot() || lamps.line() {
        p.scoped(|p| {
            p.clip(Rect::from_center_size(SLOT, OPENING), CORNER);
            if lamps.slot() {
                ends(p);
            } else {
                round(p);
            }
        });
    }
}

/// The light of the two lamps at the ends of the slot.
fn ends(p: &mut Painter<'_>) {
    let origin = vec2(0.0, 0.0);
    let light = AMBER
        .iter()
        .fold(Gradient::radial(origin, 1.0), |light, &(to, rgb, alpha)| {
            light.stop(to, color(rgb, alpha))
        });
    for side in [-1.0, 1.0] {
        p.scoped(|p| {
            p.translate(SLOT + vec2(0.0, 0.5 * side * OPENING.y + side));
            p.transform(&Affine::scale_xy(REACH.x, REACH.y));
            p.fill(&Shape::circle(origin, 1.0), light);
        });
    }
}

/// The line of light round the gear.
fn round(p: &mut Painter<'_>) {
    let half = OPENING * 0.5 - vec2(INSET, INSET);
    let shape = Shape::Rect {
        rect: Rect::from_center_size(SLOT, half * 2.0),
        radii: Radii::all(4.0),
    };
    for (wide, rgb, alpha) in LINE {
        let (top, foot) = (SLOT - vec2(0.0, half.y), SLOT + vec2(0.0, half.y));
        let light = [-1.0_f32, -0.75, -0.5, 0.0, 0.5, 0.75, 1.0]
            .iter()
            .fold(Gradient::linear(top, foot), |light, &t| {
                light.stop(0.5 + 0.5 * t, color(rgb.map(|v| v * guided(t)), alpha))
            });
        p.stroke(&shape, light, Stroke::new(wide));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance([r, g, b]: [f32; 3]) -> f32 {
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Contrast of light over the dark drum in the slot.
    fn over_the_drum(rgb: [f32; 3]) -> f32 {
        (luminance(rgb) + 0.05) / (0.0075 + 0.05)
    }

    #[test]
    fn shift_and_limiter_each_have_their_own_steady_sign_at_the_gear() {
        // The line is told at its weakest, midway up the sides, and the lamps by their body.
        let weakest = guided(0.0);
        assert!(over_the_drum(LINE[1].1.map(|v| v * weakest)) >= 3.0);
        assert!(over_the_drum(AMBER[1].1) > 1.5 * over_the_drum(LINE[1].1.map(|v| v * weakest)));
        assert!((guided(-1.0) - 1.0).abs() < 1e-6 && (guided(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_gear_never_goes_darker_on_the_limiter() {
        assert!(luminance(FIGURE) >= luminance(WARMED));
        assert!(over_the_drum(WARMED) >= 7.0);
    }

    #[test]
    fn the_strobing_jewel_is_smaller_than_42_px() {
        assert!(2.0 * JEWEL.1 <= 42.0);
    }
}
