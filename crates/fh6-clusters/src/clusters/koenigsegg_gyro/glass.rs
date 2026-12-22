//! The cover glass over the screen, after TJX's film (Project Lead, 2026-12-22; board v5e): the frame's
//! shadow on its upper and left edge, and the light of one window that falls across it from the upper
//! right and fades out (photo 01). Only shadow and light, over a picture that stays sharp and live; in
//! the compact layout the car's own opening is the edge, and nothing lies on the screen.
use core::ops::Range;

use fh6_kit::{vec2, BlendMode, Color, Glow, Gradient, Painter, Rect, Shape, Vec2};

use super::geom::Geom;
use super::KoenigseggGyro;

/// Where the window's light begins and ends on the glass's upper edge (px round the pivot): beside the
/// light the frame's upper lip has at rest (x 60 to 150), so that the two read as one lamp that breaks at
/// the edge. Then how far its edges go sideways for each px down, and the line it ends on.
const WINDOW: Range<f32> = 128.0..246.0;
const LEAN: f32 = -0.6;
const END: f32 = 80.0;
/// How soft its edges are (sigma, px), and its light at the brightest: a seventh of what the house allows
/// a light that never moves.
const SOFT: f32 = 14.0;
const LIGHT: Color = Color {
    r: 0.024,
    g: 0.0235,
    b: 0.0233,
    a: 0.0,
};
/// How far it slides when the virtual light swings to its outer key (px): to the left, as the lip's light
/// does in the renders. And how near its outer corner may come to the glass's edge, or it would lie on
/// the metal.
const SLIDE: f32 = -14.0;
const EDGE: f32 = 36.0;
/// Its light at a depth under the glass's upper edge (px): it comes out of the frame's shadow and has run
/// out before the trip's figures.
const FADE: [(f32, f32); 8] = [
    (0.0, 0.0),
    (8.0, 0.5),
    (20.0, 0.88),
    (36.0, 1.0),
    (82.0, 0.72),
    (142.0, 0.34),
    (202.0, 0.1),
    (262.0, 0.0),
];
/// The frame's shadow: what it takes at the glass's upper edge and at its left one, and how wide it is (px).
const SHADE_TOP: [f32; 2] = [0.65, 18.0];
const SHADE_LEFT: [f32; 2] = [0.6, 16.0];
/// Its run from the edge inwards: soft, like the shadow of a rounded edge.
const RUN: [(f32, f32); 5] = [(0.0, 1.0), (0.25, 0.56), (0.5, 0.25), (0.75, 0.06), (1.0, 0.0)];

/// The window's outline on a glass that leans by `lean` (radians), with the virtual light swung by `swing`
/// (-1 to 1). A mirror that turns in its own plane does not move what stands in it, so the light keeps its
/// place for the eye, and only the glass turns under it.
fn window(glass: Rect, lean: f32, swing: f32) -> [Vec2; 4] {
    let (s, c) = lean.sin_cos();
    let up = glass.min.y;
    // The edge through `x` on the level glass's upper edge, turned back by the lean, where it crosses `y`.
    let at = |x: f32, y: f32| {
        let from = vec2(x * c + up * s, up * c - x * s);
        let down = vec2(LEAN * c + s, c - LEAN * s);
        vec2(from.x + (y - from.y) * down.x / down.y, y)
    };
    let slide = swing * SLIDE;
    let (near, far, top) = (WINDOW.start + slide, WINDOW.end + slide, up - SOFT);
    let corner = at(far, top);
    [
        at(near, top),
        vec2(corner.x.min(glass.max.x - EDGE), top),
        at(far, END),
        at(near, END),
    ]
}

/// The two strips the frame's shadow lies in, each with the line it runs along.
fn shades(glass: Rect) -> [(Rect, [f32; 2], Vec2); 2] {
    let Rect { min, max } = glass;
    [
        (
            Rect::from_points(min, vec2(max.x, min.y + SHADE_TOP[1])),
            SHADE_TOP,
            vec2(0.0, SHADE_TOP[1]),
        ),
        (
            Rect::from_points(min, vec2(min.x + SHADE_LEFT[1], max.y)),
            SHADE_LEFT,
            vec2(SHADE_LEFT[1], 0.0),
        ),
    ]
}

impl KoenigseggGyro {
    /// What lies on the glass, over the finished picture, on the frame's pivot.
    pub(super) fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom) {
        let lean = self.motion.frame.angle();
        p.scoped(|p| {
            p.rotate_about(lean, Vec2::ZERO);
            for (strip, [deep, _], along) in shades(g.glass) {
                let ramp = Gradient::linear(g.glass.min, g.glass.min + along);
                let ramp = RUN
                    .iter()
                    .fold(ramp, |ramp, &(at, k)| ramp.stop(at, Color::BLACK.fade(deep * k)));
                p.fill(&Shape::round_rect(strip, g.corner_r), ramp);
            }
            p.set_blend(BlendMode::Add);
            let up = vec2(0.0, g.glass.min.y);
            let deepest = FADE[FADE.len() - 1].0;
            let fade = FADE
                .iter()
                .fold(Gradient::linear(up, up + vec2(0.0, deepest)), |fade, &(depth, k)| {
                    fade.stop(depth / deepest, LIGHT.intensity(k))
                });
            let points = window(g.glass, lean, self.swing());
            let soft = Glow {
                sigma: SOFT,
                intensity: 1.0,
                fill_inside: true,
            };
            p.glow(&Shape::Polygon { points: &points }, fade, soft);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::koenigsegg_gyro::geom::FULL;

    /// The light at `q` on a glass that leans by `lean`, as the kit draws it: a Gaussian of the distance
    /// to the window's outline, times the fade.
    fn light(q: Vec2, lean: f32, swing: f32) -> f32 {
        let outline = window(FULL.glass, lean, swing);
        let mut near = f32::MAX;
        let mut inside = true;
        for i in 0..outline.len() {
            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
            let (e, w) = (b - a, q - a);
            let along = (w.dot(e) / e.dot(e)).clamp(0.0, 1.0);
            near = near.min((w - e * along).length());
            inside &= e.x * w.y - e.y * w.x >= 0.0;
        }
        let off = if inside { 0.0 } else { near / SOFT };
        let depth = q.y - FULL.glass.min.y;
        let k = FADE.windows(2).find_map(|pair| {
            let [(d0, k0), (d1, k1)] = [pair[0], pair[1]];
            (d0..=d1)
                .contains(&depth)
                .then(|| k0 + (k1 - k0) * (depth - d0) / (d1 - d0))
        });
        LIGHT.r * k.unwrap_or(0.0) * (-0.5 * off * off).exp()
    }

    /// Every place on and round the glass, at every lean of the frame and swing of the light.
    fn everywhere(mut see: impl FnMut(Vec2, f32, f32)) {
        for lean in [-4.0_f32, -2.0, 0.0, 2.0, 4.0] {
            for swing in [-1.0_f32, 0.0, 1.0] {
                for y in (-240..240).step_by(4) {
                    for x in (-400..400).step_by(4) {
                        see(vec2(x as f32, y as f32), lean.to_radians(), swing);
                    }
                }
            }
        }
    }

    #[test]
    fn the_light_stays_on_the_glass_and_off_the_figures() {
        let (mut metal, mut gear, mut revs, mut most) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        everywhere(|q, lean, swing| {
            let v = light(q, lean, swing);
            most = most.max(v);
            if q.x.abs() > FULL.glass.max.x || q.y.abs() > FULL.glass.max.y {
                metal = metal.max(v);
            }
            // The core stands level: turned back into the room.
            let (s, c) = lean.sin_cos();
            let room = vec2(q.x * c - q.y * s, q.x * s + q.y * c);
            if room.x.abs() < 28.0 && (-192.0..-124.0).contains(&room.y) {
                gear = gear.max(v);
            }
            if room.x.abs() < 123.0 && room.y.abs() < 23.0 {
                revs = revs.max(v);
            }
        });
        assert!((most - LIGHT.r).abs() < 0.001, "{most}");
        assert!(metal < 0.001, "{metal} on the metal");
        assert!(gear < 0.0005, "{gear} on the gear's numeral");
        assert!(revs < 0.008, "{revs} on the revs");
    }

    /// Lit from the same side, the light keeps its place in the room while the frame leans.
    #[test]
    fn the_light_stands_still_while_the_frame_leans() {
        let edge = |lean: f32| {
            let [a, _, _, b] = window(FULL.glass, lean, 0.0);
            let (s, c) = lean.sin_cos();
            let room = |q: Vec2| vec2(q.x * c - q.y * s, q.x * s + q.y * c);
            let (a, b) = (room(a), room(b));
            // Where the edge crosses the ring's middle height.
            a.x + (-100.0 - a.y) * (b.x - a.x) / (b.y - a.y)
        };
        for lean in [-4.0_f32, -1.5, 3.0, 4.0] {
            assert!((edge(lean.to_radians()) - edge(0.0)).abs() < 0.01, "{lean}");
        }
    }

    #[test]
    fn the_shadow_lies_on_the_upper_and_the_left_edge() {
        let glass = FULL.glass;
        for (strip, [deep, wide], along) in shades(glass) {
            assert_eq!(strip.min, glass.min);
            assert!(strip.max.x <= glass.max.x && strip.max.y <= glass.max.y);
            assert_eq!(along.x + along.y, wide);
            assert!((0.5..0.8).contains(&deep));
        }
        assert!(RUN.windows(2).all(|pair| pair[0].1 > pair[1].1), "it only runs out");
    }
}
