//! The light on the cut edges of the sapphire: the pane, the island and the dials' crystals.
//!
//! The kit's glass mirrors a room without end, so each straight side of a piece shows one level
//! from corner to corner and reads as a drawn outline. A lamp at arm's length shows differently: a
//! straight edge mirrors it at one place, and the light falls off to both sides of it. So the pane
//! and the island mirror an even light all the way round ([`FULL`]), and this module says which
//! share of it stays at each place. The lamp hangs to the upper left; the room throws a weaker
//! light back from the lower right.
//!
//! The crystals mirror the studio's picture. A cut a few pixels wide shows where a soft box begins
//! and ends as steps and single dots, so an even light lies under that picture, and this module
//! lets both fade where a soft box ends ([`round`]).

use core::f32::consts::PI;
use fh6_kit::{deg, vec2, Color, Gradient, Rect, Vec2};

/// The level of the even light that the glass mirrors: the brightest an edge can get.
pub(super) const FULL: f32 = 0.34;
/// The levels of the four sides where they are brightest, for a lamp that faces them squarely.
const TOP: f32 = 0.37;
const LEFT: f32 = 0.26;
const RIGHT: f32 = 0.20;
const BOTTOM: f32 = 0.13;
/// The level where two sides meet, as a share of the dimmer one's peak. The light runs on round
/// the two corners that face the lamp and the light it throws back; towards the two others it dies
/// away, but never to 0, so that the line has no gap.
const LIT_CORNER: f32 = 0.90;
const DARK_CORNER: f32 = 0.20;
/// How far a peak stands from the middle of its side with the lamp straight beyond that end, as a
/// share of half the side.
const REACH: f32 = 0.80;

/// How much of its light a crystal's cut edge keeps, by the angle from the lamp (degrees,
/// clockwise): the key light, the one to its right and the weak return from below, with hardly any
/// where one ends and the next begins. The last place is the first again.
const ROUND: [(f32, f32); 8] = [
    (-53.0, 0.05),
    (0.0, 1.0),
    (28.0, 0.90),
    (66.0, 0.06),
    (114.0, 0.46),
    (159.0, 0.06),
    (205.0, 0.20),
    (307.0, 0.05),
];

/// One side of a piece: the strip of the screen that holds it, and the light along it from the end
/// nearest its peak to the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LitSide {
    pub strip: Rect,
    from: Vec2,
    to: Vec2,
    /// Where the peak stands between the two ends (0 to 1), its level and the ends' levels.
    at: f32,
    peak: f32,
    ends: [f32; 2],
}

impl LitSide {
    /// The level `t` of the way along the side: half a cosine wave on each side of the peak, so
    /// that the light has no kink.
    pub fn level(&self, t: f32) -> f32 {
        let (end, way) = if t <= self.at {
            (self.ends[0], t / self.at.max(1e-3))
        } else {
            (self.ends[1], (1.0 - t) / (1.0 - self.at).max(1e-3))
        };
        end + (self.peak - end) * 0.5 * (1.0 - (PI * way.clamp(0.0, 1.0)).cos())
    }

    /// The light along the side as a gradient, each level drawn by `ink`.
    pub fn gradient(&self, ink: impl Fn(f32) -> Color) -> Gradient {
        let (near, far) = (self.at, 1.0 - self.at);
        [0.0, 0.32 * near, 0.68 * near, near]
            .into_iter()
            .chain([0.28, 0.52, 0.76, 1.0].map(|k| near + k * far))
            .fold(Gradient::linear(self.from, self.to), |g, t| {
                g.stop(t, ink(self.level(t)))
            })
    }
}

/// The share of the even light that leaves `level`, as a colour to multiply it by.
pub(super) fn share(level: f32) -> Color {
    let k = (level / FULL).clamp(0.0, 1.0);
    Color::linear(k, k, k, 1.0)
}

/// What a crystal's cut edge keeps of its light, as a grey to multiply it by.
pub(super) fn round(centre: Vec2, azimuth: f32) -> Gradient {
    let first = ROUND[0].0;
    ROUND
        .iter()
        .fold(Gradient::conic(centre, azimuth + deg(first)), |g, (at, level)| {
            g.stop((at - first) / 360.0, Color::linear(*level, *level, *level, 1.0))
        })
}

/// Where the lamp stands: how far to the side and how far up, each from 0 to 1. The light swings 25
/// degrees at most about the upper left (`VirtualLight`), so it never leaves that quarter.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lamp {
    side: f32,
    up: f32,
}

impl Lamp {
    fn at(azimuth: f32) -> Self {
        let (up, side) = azimuth.sin_cos();
        Self {
            side: side.abs(),
            up: up.abs(),
        }
    }

    /// A side whose light comes from `facing` and whose peak slides with `along`.
    fn side(strip: Rect, line: [Vec2; 2], facing: f32, along: f32, ends: [f32; 2]) -> LitSide {
        LitSide {
            strip,
            from: line[0],
            to: line[1],
            at: 0.5 * (1.0 - REACH * along),
            peak: facing.min(FULL),
            ends,
        }
    }

    /// The peaks of the four sides: top, right, bottom, left.
    fn peaks(&self) -> [f32; 4] {
        [TOP * self.up, RIGHT * self.side, BOTTOM * self.up, LEFT * self.side].map(|l| l.min(FULL))
    }
}

/// The sides of a round-cornered piece: top, bottom, left and right, in the `strips` that
/// `round_the` cuts round its middle. The light runs level through each corner.
pub(super) fn round_rect(outline: Rect, radius: f32, strips: [Rect; 4], azimuth: f32) -> [LitSide; 4] {
    let lamp = Lamp::at(azimuth);
    let [top, right, bottom, left] = lamp.peaks();
    let upper_left = LIT_CORNER * top.min(left);
    let lower_right = LIT_CORNER * bottom.min(right);
    let upper_right = DARK_CORNER * top.min(right);
    let lower_left = DARK_CORNER * bottom.min(left);
    let (o, c) = (outline, 0.52 * radius);
    let (x0, x1, y0, y1) = (o.min.x + c, o.max.x - c, o.min.y + c, o.max.y - c);
    let [above, below, beside_left, beside_right] = strips;
    [
        Lamp::side(
            above,
            [vec2(x0, o.min.y), vec2(x1, o.min.y)],
            top,
            lamp.side,
            [upper_left, upper_right],
        ),
        Lamp::side(
            below,
            [vec2(x1, o.max.y), vec2(x0, o.max.y)],
            bottom,
            lamp.side,
            [lower_right, lower_left],
        ),
        Lamp::side(
            beside_left,
            [vec2(o.min.x, y0), vec2(o.min.x, y1)],
            left,
            lamp.up,
            [upper_left, lower_left],
        ),
        Lamp::side(
            beside_right,
            [vec2(o.max.x, y1), vec2(o.max.x, y0)],
            right,
            lamp.up,
            [lower_right, upper_right],
        ),
    ]
}

/// The two long sides of a lying capsule, each with half of both round ends.
pub(super) fn capsule(outline: Rect, azimuth: f32) -> [LitSide; 2] {
    let lamp = Lamp::at(azimuth);
    let [top, _, bottom, _] = lamp.peaks();
    let (o, r) = (outline.inset(-2.0), 0.5 * outline.height());
    let middle = outline.center().y;
    let ends = [DARK_CORNER * top.min(bottom); 2];
    let (x0, x1) = (outline.min.x + r, outline.max.x - r);
    [
        Lamp::side(
            Rect::from_points(o.min, vec2(o.max.x, middle)),
            [vec2(x0, middle), vec2(x1, middle)],
            top,
            lamp.side,
            ends,
        ),
        Lamp::side(
            Rect::from_points(vec2(o.min.x, middle), o.max),
            [vec2(x1, middle), vec2(x0, middle)],
            bottom,
            lamp.side,
            ends,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::deg;

    /// The swing of the light: upright, at rest and from the side.
    const SWING: [f32; 3] = [-110.0, -135.0, -160.0];
    const PANE: Rect = Rect {
        min: Vec2 { x: -213.0, y: -216.0 },
        max: Vec2 { x: 213.0, y: 180.0 },
    };

    fn pane(azimuth: f32) -> [LitSide; 4] {
        round_rect(PANE, 58.0, [PANE; 4], deg(azimuth))
    }

    fn sides(azimuth: f32) -> Vec<LitSide> {
        let island = Rect::from_points(vec2(-400.0, -310.0), vec2(400.0, -270.0));
        let mut all = pane(azimuth).to_vec();
        all.extend(capsule(island, deg(azimuth)));
        all
    }

    #[test]
    fn each_side_has_one_peak_and_dies_away_from_the_lamp() {
        for side in SWING.into_iter().flat_map(sides) {
            let levels: Vec<f32> = (0..=100).map(|i| side.level(i as f32 / 100.0)).collect();
            let top = levels.iter().copied().fold(0.0, f32::max);
            assert!((top - side.peak).abs() < 0.01 * top && top <= FULL, "{side:?}");
            assert!(levels[0] < top && levels[100] < 0.5 * top, "{side:?}");
            let turns = levels.windows(3).filter(|w| w[1] > w[0] && w[1] >= w[2]).count();
            assert_eq!(turns, 1, "{side:?}");
        }
    }

    #[test]
    fn the_light_runs_round_the_corners_without_a_gap() {
        for azimuth in SWING {
            let [top, bottom, left, right] = pane(azimuth);
            for (a, b) in [
                (top.ends[0], left.ends[0]),
                (top.ends[1], right.ends[1]),
                (bottom.ends[0], right.ends[0]),
                (bottom.ends[1], left.ends[1]),
            ] {
                assert!((a - b).abs() < 1e-6 && a > 0.008, "{azimuth}: {a} {b}");
            }
        }
    }

    #[test]
    fn the_peaks_slide_with_the_light() {
        let peak = |azimuth: f32| {
            let [top, _, left, _] = pane(azimuth);
            (top.at, top.peak, left.at, left.peak)
        };
        let (upright, rest, aside) = (peak(-110.0), peak(-135.0), peak(-160.0));
        // The lamp goes over the top: that side's peak runs to its middle and gets brighter, the
        // left side's runs up to its end and gets weaker.
        assert!(upright.0 > rest.0 + 0.05 && rest.0 > aside.0 + 0.05);
        assert!(upright.1 > rest.1 && rest.1 > aside.1);
        assert!(upright.2 < rest.2 && rest.2 < aside.2);
        assert!(upright.3 < rest.3 && rest.3 < aside.3);
    }

    #[test]
    fn the_gradient_keeps_the_peak_and_both_ends() {
        for side in SWING.into_iter().flat_map(sides) {
            let g = side.gradient(|level| Color::linear(level, level, level, 1.0));
            for (t, want) in [(0.0, side.ends[0]), (side.at, side.peak), (1.0, side.ends[1])] {
                assert!((g.sample(t).r - want).abs() < 1e-4, "{side:?} at {t}");
            }
            // In between it is a chain of straight pieces, close to the curve.
            for i in 0..=50 {
                let t = i as f32 / 50.0;
                assert!(
                    (g.sample(t).r - side.level(t)).abs() < 0.06 * side.peak,
                    "{side:?} at {t}"
                );
            }
        }
    }
}
