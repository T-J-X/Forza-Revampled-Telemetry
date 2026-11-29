//! The hollow-hub dauphine needle (family: "dauphine needle: lit facet ink, shadow facet
//! `#8C929C`, swapped by `n·L`; 6 px lume insert in `primary` with a 2 px black keyline; shadow
//! 3 px away from the light, σ 2, 40%").
//!
//! `common::NeedleDial` draws a lance needle from the pivot, which a hub lens of R 96 hides for
//! almost half its length. This needle starts at the bearing ring with its full width, so the
//! blade the driver sees is the whole needle (no counterweight: past the bearing collar it read as
//! a stray blob). It is the reference for a shared hollow-hub needle (see `HANDOVER.md`).
use fh6_kit::{
    deg, vec2, BlendMode, Cap, Color, Glow, ImageId, ImagePaint, Painter, Palette, Rect, Shadow, Shape, Vec2,
};

/// Half width at the root, at the shoulder and the shoulder's distance from the root (px).
const ROOT_HALF: f32 = 5.5;
/// See [`ROOT_HALF`].
const SHOULDER_HALF: f32 = 7.5;
/// See [`ROOT_HALF`].
const SHOULDER_AT: f32 = 22.0;
/// Lume insert: start after the root and end before the tip (px), widths, keyline (px).
const LUME_FROM: f32 = 10.0;
/// See [`LUME_FROM`].
const LUME_TO_TIP: f32 = 28.0;
/// See [`LUME_FROM`].
const LUME_W: (f32, f32) = (4.0, 2.0);
/// See [`LUME_FROM`].
const KEYLINE: f32 = 1.5;
/// The share of the lume, from the root, in pale day lume; the rest (toward the tip) is `primary`,
/// so the blade differs from the white ticks in colour, not only in shape (critique round 3).
const LUME_PALE: f32 = 0.22;
/// The `go` tint of the pale day lume.
const LUME_GREEN: f32 = 0.18;
/// The lit tip: from and to (px back from the tip), width at both ends, and its glow (sigma,
/// intensity).
const LIT_TIP: (f32, f32, f32, f32) = (40.0, 3.0, 3.2, 1.4);
/// See [`LIT_TIP`].
const LIT_TIP_GLOW: (f32, f32) = (2.5, 0.6);
/// Facet levels (linear coverage of `ink` over black): shadow facet about `#8C929C` on screen,
/// lit facet near `ink`.
const FACET_DARK: f32 = 0.28;
/// See [`FACET_DARK`].
const FACET_LIT: f32 = 0.90;
/// Virtual light elevation (tokens `light.elevationDeg`) and the facet tilt of the ridge.
const LIGHT_ELEVATION_DEG: f32 = 40.0;
/// See [`LIGHT_ELEVATION_DEG`].
const FACET_TILT_DEG: f32 = 38.0;
/// Drop shadow: offset away from the light, sigma, opacity. Deeper than the family's 3 px / 40%:
/// the blade stands off the face, and its moving shadow is what makes it read as 3D.
const SHADOW: (f32, f32, f32) = (9.0, 5.0, 0.8);
/// The rendered sprite's extent along the needle from the root and across it (px; asset-forge
/// `porsche_analog::NEEDLE_EXTENT`, rendered with the same root, shoulder and length).
const SPRITE_EXTENT: (f32, f32, f32) = (-4.0, 120.0, 12.0);
/// The blade's floor under the rendered facets (linear coverage of `ink`), so the silhouette of
/// a facet turned away from every light never drops into the black face.
const SPRITE_FLOOR: f32 = 0.05;

/// The Blender needle (`needle_plus.png`, `needle_minus.png`): the same polished blade lit from
/// its `+perp` and its `-perp` side, cross-faded by the facets' n·L.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Sprites {
    pub(super) plus: ImageId,
    pub(super) minus: ImageId,
}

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

    /// Draws the shadow, the two facets and the lume insert at `angle`
    /// (radians, clockwise from 3 o'clock) around the pivot `c`, lit from `light`; the blade is
    /// the Blender render when `sprites` are loaded, else two flat facets.
    pub(super) fn draw(
        &self,
        p: &mut Painter<'_>,
        c: Vec2,
        angle: f32,
        light: f32,
        pal: &Palette,
        sprites: Option<Sprites>,
    ) {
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

        let shadow = Shadow::new(-l * SHADOW.0, SHADOW.1, roles.oled_black.with_alpha(SHADOW.2));
        p.shadow(&Shape::Polygon { points: &out }, shadow);

        match sprites {
            // The rendered blade: a dark floor for the silhouette, then the two lit renders
            // added in the needle's frame, weighted by the facets' n·L (they swap as the
            // needle crosses the light, as the vector facets do).
            Some(s) => {
                p.fill(
                    &Shape::Polygon { points: &out },
                    roles.oled_black.lerp(roles.ink, SPRITE_FLOOR),
                );
                let w = if plus + minus > 1e-4 {
                    plus / (plus + minus)
                } else {
                    0.5
                };
                let (x0, x1, half) = SPRITE_EXTENT;
                let rect = Rect::from_points(c + vec2(self.root + x0, -half), c + vec2(self.root + x1, half));
                p.scoped(|p| {
                    p.rotate_about(angle, c);
                    p.set_blend(BlendMode::Add);
                    p.fill(
                        &Shape::rect(rect),
                        ImagePaint::new(s.minus, rect).tint(Color::WHITE.fade(1.0 - w)),
                    );
                    p.fill(
                        &Shape::rect(rect),
                        ImagePaint::new(s.plus, rect).tint(Color::WHITE.fade(w)),
                    );
                });
            }
            // The two facets meet on the ridge (the axis).
            None => {
                let root_axis = c + dir * self.root;
                let plus_facet = [root_axis, out[0], out[1], out[2]];
                let minus_facet = [root_axis, out[4], out[3], out[2]];
                p.fill(&Shape::Polygon { points: &plus_facet }, metal(plus));
                p.fill(&Shape::Polygon { points: &minus_facet }, metal(minus));
            }
        }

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
            // Pale day lume (`ink` with a touch of `go`) at the root, `primary` over the rest of the
            // blade: the needle is the one coloured line on the face and its tip shows over the red
            // sector.
            let width_at = |s: f32| LUME_W.0 + (LUME_W.1 - LUME_W.0) * ((s - s0) / (s1 - s0));
            p.fill(
                &Shape::Line {
                    a,
                    b,
                    width_a: LUME_W.0,
                    width_b: LUME_W.1,
                    cap: Cap::Round,
                },
                roles.ink.lerp(roles.go, LUME_GREEN),
            );
            let t0 = s0 + (s1 - s0) * LUME_PALE;
            p.fill(
                &Shape::Line {
                    a: c + dir * t0,
                    b,
                    width_a: width_at(t0),
                    width_b: LUME_W.1,
                    cap: Cap::Round,
                },
                pal.primary_text,
            );
        }
        // The lit tip: a brighter primary line along the ridge, out across the inner tick ends, with
        // a tight glow, so the needle's angle reads at a glance in the full frame.
        let (from_tip, to_tip, w0, w1) = LIT_TIP;
        let tip_line = Shape::Line {
            a: c + dir * (self.tip - from_tip),
            b: c + dir * (self.tip - to_tip),
            width_a: w0,
            width_b: w1,
            cap: Cap::Round,
        };
        p.glow(&tip_line, pal.primary_text, Glow::new(LIT_TIP_GLOW.0, LIT_TIP_GLOW.1));
        p.fill(
            &tip_line,
            pal.primary_text.lerp(roles.ink.with_alpha(pal.primary_text.a), 0.2),
        );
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
    fn the_lume_and_keyline_stay_inside_the_blade() {
        let d = Dauphine::new(104.0, 220.0);
        // Blade half width where the lume ends (linear taper from the shoulder to the tip).
        let s1 = d.tip() - LUME_TO_TIP;
        let span = d.tip() - (d.root() + SHOULDER_AT);
        let half = SHOULDER_HALF * (d.tip() - s1) / span;
        assert!(LUME_W.1 * 0.5 + KEYLINE <= half + 0.5, "{half}");
        assert!(LUME_W.0 * 0.5 + KEYLINE <= ROOT_HALF + 0.5);
    }
}
