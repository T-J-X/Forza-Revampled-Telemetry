//! The pane of smoked glass the hood view stands on (`boards\r1.3\hood_light_bonnet`, Lead ·
//! Design's yes of 2026-12-23).
//!
//! On the bonnet nothing dark lies behind the dash: over a white one the bare gear and speed read
//! 1.3:1. In the cockpit the host puts the dash on its own pane (`fh6_kit::scrim::Stand::Pane`);
//! this one carries the same ground edge, with the same short glint at the corner that faces the
//! key. Its reflection adds no light: towards that corner the glass lets a little more of the
//! bonnet through, so over a dark road at night only the edge shows.

use fh6_kit::scrim::{GLASS_CATCH, GLASS_CHAMFER};
use fh6_kit::{vec2, Color, Gradient, Painter, Rect, Shape, Stroke, Vec2};

/// The pane's corner radius (px).
pub const RADIUS: f32 = 40.0;
/// How much of the picture behind it the glass holds back, and how much where the reflection is
/// strongest.
const DARK: f32 = 0.94;
const REFLECTION: f32 = 0.88;
/// The reflection on the way from the lit corner (0) to the far one (1): how much of it is left.
/// It is gone before the gear.
const FADE: [(f32, f32); 5] = [(0.0, 1.0), (0.06, 0.72), (0.12, 0.36), (0.18, 0.1), (0.24, 0.0)];
/// The light at rest (rad). A flat pane mirrors the same sky in a bend, so the reflection stays
/// there, and the edge follows the light by this share of its swing: each edge then runs from light
/// to dark by two to one or more at any lateral G.
const REST: f32 = -0.75 * core::f32::consts::PI;
const FOLLOWS: f32 = 0.6;
/// The ground edge's light (linear) on the same way: the host's own pane has these.
const EDGE: [(f32, f32); 5] = [(0.0, 0.19), (0.25, 0.12), (0.5, 0.05), (0.75, 0.018), (1.0, 0.006)];
/// The glint on the corner that faces the key: how much of it is left, from its middle outwards.
const GLINT: [(f32, f32); 5] = [(0.0, 1.0), (0.2, 0.88), (0.45, 0.5), (0.7, 0.16), (1.0, 0.0)];

/// The way across `rect` from its corner towards `key` (rad) to the far one. Width and height count
/// alike, so on a wide pane too each edge runs from light to dark.
fn across(rect: Rect, key: f32) -> (Vec2, Vec2) {
    let (centre, half) = (rect.center(), rect.size() * 0.5);
    let (kx, ky) = (key.cos(), key.sin());
    let towards = vec2(kx / half.x.max(1e-3), ky / half.y.max(1e-3));
    let reach = (kx.abs() + ky.abs()) / towards.dot(towards).max(1e-12);
    (centre + towards * reach, centre - towards * reach)
}

/// The glass: how dark it is from the lit corner to the far one.
fn glass(rect: Rect) -> Gradient {
    let (from, to) = across(rect, REST);
    FADE.iter().fold(Gradient::linear(from, to), |g, (at, left)| {
        g.stop(*at, Color::BLACK.with_alpha(DARK + (REFLECTION - DARK) * left))
    })
}

/// Where the edge's light comes from while the virtual light stands at `light` (rad).
fn key(light: f32) -> f32 {
    REST + FOLLOWS * (light - REST)
}

/// The ground edge under a light from `key`.
fn edge(rect: Rect, key: f32) -> Gradient {
    let (from, to) = across(rect, key);
    EDGE.iter().fold(Gradient::linear(from, to), |g, (at, v)| {
        g.stop(*at, Color::linear(*v, *v, *v, 1.0))
    })
}

/// Draws the pane over `rect`, its edge lit by the virtual light at `light` (rad).
pub fn draw(p: &mut Painter<'_>, rect: Rect, light: f32) {
    let key = key(light);
    let pane = Shape::round_rect(rect, RADIUS);
    let ground = Stroke::inner(GLASS_CHAMFER.max(p.device_px()));
    p.fill(&pane, glass(rect));
    p.stroke(&pane, edge(rect, key), ground);
    // The short stretch of the upper left corner that faces the key straight on.
    let at = Vec2::polar(rect.min + Vec2::splat(RADIUS), RADIUS, key);
    let glint = GLINT.iter().fold(Gradient::radial(at, RADIUS), |g, (t, left)| {
        g.stop(*t, Color::linear(GLASS_CATCH, GLASS_CATCH, GLASS_CATCH, *left))
    });
    p.scoped(|p| {
        p.clip(Rect::from_center_size(at, Vec2::splat(2.0 * RADIUS)), 0.0);
        p.stroke(&pane, glint, ground);
    });
}

/// How much of the reflection is left at `at` on the pane over `rect`, 0..=1.
#[cfg(test)]
pub fn reflection(rect: Rect, at: Vec2) -> f32 {
    let (from, to) = across(rect, REST);
    let t = (at - from).dot(to - from) / (to - from).dot(to - from);
    (DARK - glass(rect).sample(t).a) / (DARK - REFLECTION)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANE: Rect = Rect {
        min: vec2(-544.0, -219.0),
        max: vec2(544.0, 177.0),
    };

    /// How far along the way `across` the pane `at` lies.
    fn along(key: f32, at: Vec2) -> f32 {
        let (from, to) = across(PANE, key);
        (at - from).dot(to - from) / (to - from).dot(to - from)
    }

    #[test]
    fn each_edge_runs_from_light_to_dark_and_no_light_passes_its_cap() {
        // At rest and at both ends of the light's swing.
        for degrees in [-160.0_f32, -135.0, -110.0] {
            let key = key(degrees.to_radians());
            let light = |at: Vec2| edge(PANE, key).sample(along(key, at)).r;
            let [a, b, c, d] = [
                PANE.min,
                vec2(PANE.max.x, PANE.min.y),
                PANE.max,
                vec2(PANE.min.x, PANE.max.y),
            ]
            .map(light);
            assert!(a <= 0.20 && GLASS_CATCH <= 0.35, "a still light at {a}");
            assert!((a - 0.19).abs() < 1e-3, "the lit corner is the brightest: {a}");
            for (bright, dark) in [(a, b), (a, d), (b, c), (d, c)] {
                assert!(bright >= 2.0 * dark, "{degrees} deg: an edge from {bright} to {dark}");
            }
        }
    }

    #[test]
    fn the_glass_is_black_past_its_reflection() {
        assert!((reflection(PANE, PANE.min) - 1.0).abs() < 0.01);
        for at in [
            PANE.center(),
            PANE.max,
            vec2(PANE.max.x, PANE.min.y),
            vec2(PANE.min.x, PANE.max.y),
        ] {
            let left = reflection(PANE, at);
            assert!(left.abs() < 0.01, "{left} of the reflection at {at:?}");
        }
        assert!((0.93..=0.95).contains(&DARK) && (0.85..DARK).contains(&REFLECTION));
    }
}
