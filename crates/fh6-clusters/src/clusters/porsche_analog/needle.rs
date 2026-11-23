//! The hollow-hub dauphine needle (family: "dauphine needle: lit facet ink, shadow facet
//! `#8C929C`, swapped by `n·L`; 6 px lume insert in `primary` with a 2 px black keyline; shadow
//! 3 px away from the light, σ 2, 40%").
//!
//! `common::NeedleDial` draws a lance needle from the pivot, which a hub lens of R 96 hides for
//! almost half its length. This needle starts at the bearing ring with its full width, so the
//! blade the driver sees is the whole needle; a short counterweight shows on the far side of the
//! hub (a short dark paddle, never a second pointer). It is the reference for a shared hollow-hub needle (see `HANDOVER.md`).
use fh6_kit::color::srgb_to_linear;
use fh6_kit::{deg, BlendMode, Cap, Color, Painter, Palette, Shadow, Shape, Vec2};

/// Half width at the root, at the shoulder and the shoulder's distance from the root (px).
const ROOT_HALF: f32 = 7.0;
/// See [`ROOT_HALF`].
const SHOULDER_HALF: f32 = 8.5;
/// See [`ROOT_HALF`].
const SHOULDER_AT: f32 = 22.0;
/// Counterweight: a short round paddle (length and half width, px), dark enough that it never
/// reads as a second pointer, and kept inside R 130 (well inside the numerals).
const TAIL_LEN: f32 = 18.0;
/// See [`TAIL_LEN`].
const TAIL_HALF: f32 = 6.5;
/// The counterweight as seen on screen.
const TAIL_LEVEL: f32 = 0.13;
/// Lume insert: start after the root and end before the tip (px), widths, keyline (px).
const LUME_FROM: f32 = 16.0;
/// See [`LUME_FROM`].
const LUME_TO_TIP: f32 = 40.0;
/// See [`LUME_FROM`].
const LUME_W: (f32, f32) = (6.0, 4.0);
/// See [`LUME_FROM`].
const KEYLINE: f32 = 2.0;
/// Facet levels (linear coverage of `ink` over black): shadow facet about `#8C929C` on screen,
/// lit facet near `ink`.
const FACET_DARK: f32 = 0.28;
/// See [`FACET_DARK`].
const FACET_LIT: f32 = 0.90;
/// Virtual light elevation (tokens `light.elevationDeg`) and the facet tilt of the ridge.
const LIGHT_ELEVATION_DEG: f32 = 40.0;
/// See [`LIGHT_ELEVATION_DEG`].
const FACET_TILT_DEG: f32 = 38.0;
/// Drop shadow: offset away from the light, sigma, opacity (family).
const SHADOW: (f32, f32, f32) = (3.0, 2.0, 0.40);

/// A dauphine needle between two radii from the pivot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dauphine {
    root: f32,
    tip: f32,
}

/// Brightness (0..=1) of the facet on the `+perp` side and on the `-perp` side of a needle at
/// `angle` under the light at azimuth `light`; they swap as the needle crosses the light.
fn facet_levels(angle: f32, light: f32) -> (f32, f32) {
    let n = Vec2::from_angle(angle).perp();
    let l = Vec2::from_angle(light);
    let (sin_e, cos_e) = deg(LIGHT_ELEVATION_DEG).sin_cos();
    let (sin_t, cos_t) = deg(FACET_TILT_DEG).sin_cos();
    let up = cos_t * sin_e;
    let side = n.dot(l) * cos_e * sin_t;
    ((up + side).clamp(0.0, 1.0), (up - side).clamp(0.0, 1.0))
}

impl Dauphine {
    /// A needle from `root` to `tip` px from the pivot.
    pub(super) fn new(root: f32, tip: f32) -> Self {
        Self {
            root,
            tip: tip.max(root + SHOULDER_AT + 1.0),
        }
    }

    /// Distance of the root from the pivot.
    #[cfg(test)]
    pub(super) fn root(&self) -> f32 {
        self.root
    }

    /// Distance of the tip from the pivot.
    #[cfg(test)]
    pub(super) fn tip(&self) -> f32 {
        self.tip
    }

    /// The blade outline: root, shoulder and tip on both sides (stack only).
    fn outline(&self, c: Vec2, dir: Vec2) -> [Vec2; 5] {
        let n = dir.perp();
        let root = c + dir * self.root;
        let shoulder = c + dir * (self.root + SHOULDER_AT);
        let tip = c + dir * self.tip;
        [
            root + n * ROOT_HALF,
            shoulder + n * SHOULDER_HALF,
            tip,
            shoulder - n * SHOULDER_HALF,
            root - n * ROOT_HALF,
        ]
    }

    /// Draws the shadow, the counterweight, the two facets and the lume insert at `angle`
    /// (radians, clockwise from 3 o'clock) around the pivot `c`, lit from `light`.
    pub(super) fn draw(&self, p: &mut Painter<'_>, c: Vec2, angle: f32, light: f32, pal: &Palette) {
        let roles = pal.roles;
        let dir = Vec2::from_angle(angle);
        let l = Vec2::from_angle(light);
        let out = self.outline(c, dir);
        let metal = |level: f32| -> Color {
            roles
                .oled_black
                .lerp(roles.ink, FACET_DARK + (FACET_LIT - FACET_DARK) * level.clamp(0.0, 1.0))
        };
        let (plus, minus) = facet_levels(angle, light);

        // Counterweight on the far side of the hub (the hub lens covers its root).
        let tail = Shape::Line {
            a: c - dir * (self.root - 2.0),
            b: c - dir * (self.root + TAIL_LEN),
            width_a: TAIL_HALF * 2.0,
            width_b: TAIL_HALF * 2.0,
            cap: Cap::Round,
        };
        let shadow = Shadow::new(-l * SHADOW.0, SHADOW.1, roles.oled_black.with_alpha(SHADOW.2));
        p.shadow(&tail, shadow);
        p.shadow(&Shape::Polygon { points: &out }, shadow);
        p.fill(&tail, roles.oled_black.lerp(roles.ink, srgb_to_linear(TAIL_LEVEL)));

        // The two facets meet on the ridge (the axis).
        let root_axis = c + dir * self.root;
        let plus_facet = [root_axis, out[0], out[1], out[2]];
        let minus_facet = [root_axis, out[4], out[3], out[2]];
        p.fill(&Shape::Polygon { points: &plus_facet }, metal(plus));
        p.fill(&Shape::Polygon { points: &minus_facet }, metal(minus));

        // Lume insert in a black keyline (rank 3, not bloomed: no halo on OLED black).
        let s0 = self.root + LUME_FROM;
        let s1 = self.tip - LUME_TO_TIP;
        if s1 > s0 {
            let a = c + dir * s0;
            let b = c + dir * s1;
            p.fill(
                &Shape::Line {
                    a: a - dir * KEYLINE,
                    b: b + dir * KEYLINE,
                    width_a: LUME_W.0 + KEYLINE * 2.0,
                    width_b: LUME_W.1 + KEYLINE * 2.0,
                    cap: Cap::Round,
                },
                roles.oled_black,
            );
            p.fill(
                &Shape::Line {
                    a,
                    b,
                    width_a: LUME_W.0,
                    width_b: LUME_W.1,
                    cap: Cap::Round,
                },
                pal.primary_text,
            );
        }
    }

    /// A second light on the polished ridge: `color` at strength `k` (0..=1) along the axis.
    pub(super) fn draw_ridge(&self, p: &mut Painter<'_>, c: Vec2, angle: f32, color: Color, k: f32) {
        let dir = Vec2::from_angle(angle);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(
                &Shape::Line {
                    a: c + dir * (self.root + 2.0),
                    b: c + dir * (self.tip - 4.0),
                    width_a: 1.6,
                    width_b: 0.8,
                    cap: Cap::Round,
                },
                color.with_alpha(0.85 * k.clamp(0.0, 1.0)),
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facets_swap_as_the_needle_crosses_the_light() {
        let light = deg(-135.0);
        let (p1, m1) = facet_levels(light + deg(90.0), light);
        let (p2, m2) = facet_levels(light - deg(90.0), light);
        assert!(p1 < m1 && p2 > m2, "({p1}, {m1}) ({p2}, {m2})");
        let (p3, m3) = facet_levels(light, light);
        assert!((p3 - m3).abs() < 1e-4, "equal when pointing at the light");
    }

    #[test]
    fn the_counterweight_stays_inside_r130() {
        let d = Dauphine::new(104.0, 208.0);
        assert!(d.root() + TAIL_LEN + TAIL_HALF <= 130.0);
    }

    #[test]
    fn the_lume_and_keyline_stay_inside_the_blade() {
        let d = Dauphine::new(104.0, 208.0);
        // Blade half width where the lume ends (linear taper from the shoulder to the tip).
        let s1 = d.tip() - LUME_TO_TIP;
        let span = d.tip() - (d.root() + SHOULDER_AT);
        let half = SHOULDER_HALF * (d.tip() - s1) / span;
        assert!(LUME_W.1 * 0.5 + KEYLINE <= half + 0.5, "{half}");
        assert!(LUME_W.0 * 0.5 + KEYLINE <= ROOT_HALF + 0.5);
    }
}
