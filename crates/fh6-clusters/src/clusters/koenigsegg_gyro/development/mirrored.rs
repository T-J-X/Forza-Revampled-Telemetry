//! What the metal mirrors while the light stands between two of its rendered pictures.
//!
//! [`Mix::lay`] shows both pictures at their shares. That is right where a light only grows or fades.
//! Along the frame's straight sides, though, the mirrored windows run on as the light swings, and in the
//! crown's edge and the airbag ring they turn. Mixed in place they would show twice, faintly where they
//! were and where they go. So [`Mix::along`] and [`Mix::round`] draw those parts once more, with each
//! picture moved to where the light stands now, and the two lights fall on one place.
use core::f32::consts::FRAC_PI_2;

use fh6_kit::math::smoothstep;
use fh6_kit::{vec2, Cap, Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// The light's swing from its rest key to the outer ones (degrees).
pub(super) const SWING_DEG: f32 = 25.0;
/// How far the room turns with the light between two pictures of the frame (the recipe's `SLIDE`,
/// degrees).
const SLIDE_DEG: f32 = 3.0;
/// The pendulum's first picture and the step to the next (the recipe's `TURNS`, degrees).
const TURN_DEG: [f32; 2] = [-70.0, 35.0];

/// Less light than this is not drawn.
const DARK: f32 = 0.002;
/// How far a piece reaches under the one that covers it, so that no seam shows when the frame turns (px).
const LAP: f32 = 1.0;

/// Two pictures of a set, and how far the light has gone from the first to the second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mix {
    pair: [usize; 2],
    share: f32,
}

/// A straight side of the frame's metal, along which the light runs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run {
    /// From left to right and from top to bottom, clear of the corners.
    x: [f32; 2],
    y: [f32; 2],
    /// How much lower the light stands in picture 1 and in picture 2 than at rest (px, read off the
    /// pictures).
    down: [f32; 2],
}

const TALL: [f32; 2] = [-195.0, 330.0];

/// From left to right: the outer edge, the flank and the glass's lip; on the other side the rounded edge
/// beside the lip, the flank in two steps, because its light runs slower on the inside, and the outer
/// edge. The light on the right lip is so soft that it may fade over in place.
const RUNS: [Run; 7] = [
    run(-378.8, -371.5, TALL, [81.0, -86.0]),
    run(-371.5, -342.0, TALL, [74.0, -74.0]),
    run(-330.0, -321.0, [TIP.max.y, 183.0], [-145.0, 145.0]),
    run(333.0, 340.5, [-178.0, 183.0], [-45.0, 41.0]),
    run(340.5, 350.0, TALL, [-57.0, 57.0]),
    run(350.0, 371.0, TALL, [-73.0, 73.0]),
    run(371.0, 378.8, TALL, [-86.0, 86.0]),
];

/// The left lip's mitred end. The light stands on it only in picture 1, and it gets there last: between
/// these two shares.
const TIP: Rect = Rect {
    min: vec2(-330.0, -180.0),
    max: vec2(-321.0, -171.0),
};
const TIP_LIT: [f32; 2] = [0.25, 0.75];

const fn run(left: f32, right: f32, y: [f32; 2], down: [f32; 2]) -> Run {
    Run {
        x: [left, right],
        y,
        down,
    }
}

/// A piece of a [`Run`] from top to bottom, and the share of each picture there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Zone {
    y: [f32; 2],
    shares: [f32; 2],
}

/// Metal round a middle of its own: turned about that, a picture still fits the shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Round {
    middle: Vec2,
    /// The inner and the outer radius, inside the outline's soft edge.
    r: [f32; 2],
    /// How far the piece reaches to either side of the top (degrees).
    half: f32,
    /// How far the light has turned in picture 2 (degrees, clockwise); in picture 1 as far the other way.
    turn: f32,
}

/// The polished edge along the crown, between its corners.
pub(super) const CROWN: Round = Round {
    middle: vec2(0.0, 1532.8),
    r: [1791.3, 1798.1],
    half: 8.8,
    turn: 1.55,
};

/// The windows in the airbag ring's polished steps, down to the line [`WINDOWS_END`].
pub(super) const WINDOWS: Round = Round {
    middle: super::hardware::RING_AT,
    r: [420.5, super::hardware::RING_R - 0.7],
    half: 30.0,
    turn: 2.4,
};
/// The lowest line on which both turned pictures of the ring still have their metal.
pub(super) const WINDOWS_END: f32 = 275.0;

impl Mix {
    /// Between the rest key (picture 0) and an outer one: 1 at a `swing` of -1, 2 at a swing of 1.
    pub(super) fn key(swing: f32) -> Self {
        let swing = super::finite(swing).clamp(-1.0, 1.0);
        Self {
            pair: [0, if swing < 0.0 { 1 } else { 2 }],
            share: swing.abs(),
        }
    }

    /// The frame's pictures while the light has `turned` from its rest key and the frame leans by
    /// `lean` (degrees). A part turned one way under a still light is the light turned the other way,
    /// so the room stays where it is.
    pub(super) fn leaning(turned: f32, lean: f32) -> Self {
        Self::key(turned / SWING_DEG - lean / SLIDE_DEG)
    }

    /// Between the two pictures on either side of the pendulum's turn.
    pub(super) fn turn(deg: f32) -> Self {
        let at = ((super::finite(deg) - TURN_DEG[0]) / TURN_DEG[1]).clamp(0.0, 4.0);
        let first = (at as usize).min(3);
        Self {
            pair: [first, first + 1],
            share: at - first as f32,
        }
    }

    /// Lays the two pictures over `rect`, each cut to its own `parts`, at `level` of their light. The
    /// first covers what lies below and the second only adds its light, so nothing shines through while
    /// one turns into the other.
    pub(super) fn lay<const N: usize>(
        self,
        p: &mut Painter<'_>,
        set: &[ImageId; N],
        rect: Rect,
        parts: [&[Shape<'_>]; 2],
        level: f32,
    ) {
        for (i, share, covers) in [(0, 1.0 - self.share, true), (1, self.share, false)] {
            let light = level * share;
            let Some(image) = set.get(self.pair[i]) else { continue };
            if !covers && light < DARK {
                continue;
            }
            let paint = ImagePaint::new(*image, rect).tint(tint(light, covers));
            for part in parts[i] {
                p.fill(part, paint);
            }
        }
    }

    /// The frame's straight sides once more, over [`Mix::lay`]: `frame` is where its pictures lie, and
    /// only the sides that stand no further out than `reach` are drawn.
    pub(super) fn along(self, p: &mut Painter<'_>, set: &[ImageId; 3], frame: Rect, reach: f32, level: f32) {
        if self.share <= 0.0 {
            return;
        }
        for run in RUNS.iter().filter(|run| run.x.iter().all(|x| x.abs() <= reach)) {
            let moves = run.moves(self);
            for zone in run.zones(self) {
                if zone.y[1] <= zone.y[0] {
                    continue;
                }
                let part = Shape::rect(Rect::from_points(vec2(run.x[0], zone.y[0]), vec2(run.x[1], zone.y[1])));
                self.each(set, zone.shares, level, |i, image, tint| {
                    let at = frame.translate(vec2(0.0, moves[i]));
                    p.fill(&part, ImagePaint::new(image, at).tint(tint));
                });
            }
        }
        if self.pair[1] == 1 {
            let paint = ImagePaint::new(set[1], frame).tint(tint(level * tip_lit(self.share), true));
            p.fill(&Shape::rect(TIP), paint);
        }
    }

    /// A `round` piece once more, over [`Mix::lay`]: `rect` is where its pictures lie.
    pub(super) fn round(self, p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, round: &Round, level: f32) {
        if self.share <= 0.0 {
            return;
        }
        let turns = round.turns(self);
        let [inner, outer] = round.r;
        let half = round.half.to_radians();
        self.each(set, [1.0 - self.share, self.share], level, |i, image, tint| {
            p.scoped(|p| {
                p.rotate_about(turns[i], round.middle);
                // Turned back, so that both pictures fill the same piece.
                let start = -FRAC_PI_2 - half - turns[i];
                let piece = Shape::arc(
                    round.middle,
                    (inner + outer) * 0.5,
                    outer - inner,
                    start,
                    half * 2.0,
                    Cap::Butt,
                );
                p.fill(&piece, ImagePaint::new(image, rect).tint(tint));
            });
        });
    }

    /// The pictures that have a share here, with their light: the first one covers what lies below, the
    /// next one adds to it.
    fn each(self, set: &[ImageId; 3], shares: [f32; 2], level: f32, mut draw: impl FnMut(usize, ImageId, Color)) {
        let mut covers = true;
        for (i, share) in shares.into_iter().enumerate() {
            let light = level * share;
            if let (Some(image), true) = (set.get(self.pair[i]), light >= DARK) {
                draw(i, *image, tint(light, covers));
                covers = false;
            }
        }
    }
}

/// How much of its light the lip's end has while the light is on its way to picture 1.
fn tip_lit(share: f32) -> f32 {
    smoothstep(TIP_LIT[0], TIP_LIT[1], share)
}

/// A picture at `light`, over what lies below it or added to it.
fn tint(light: f32, covers: bool) -> Color {
    Color {
        r: light,
        g: light,
        b: light,
        a: if covers { 1.0 } else { 0.0 },
    }
}

impl Run {
    /// How far down the two pictures of `mix` move, so that both show the light where it stands now.
    fn moves(&self, mix: Mix) -> [f32; 2] {
        let far = self.down[usize::from(mix.pair[1] == 2)];
        [far * mix.share, far * (mix.share - 1.0)]
    }

    /// The side in three pieces, in the order they are drawn. A moved picture ends early at one end of
    /// the side; there the other one, which has the same light, stands alone.
    fn zones(&self, mix: Mix) -> [Zone; 3] {
        let [first, second] = self.moves(mix);
        let [top, end] = self.y;
        let (from, to) = (top + first.max(second), end + first.min(second));
        let (alone, other) = if first > second {
            ([0.0, 1.0], [1.0, 0.0])
        } else {
            ([1.0, 0.0], [0.0, 1.0])
        };
        [
            Zone {
                y: [top, if from > top { from + LAP } else { top }],
                shares: alone,
            },
            Zone {
                y: [if to < end { to - LAP } else { end }, end],
                shares: other,
            },
            Zone {
                y: [from, to],
                shares: [1.0 - mix.share, mix.share],
            },
        ]
    }
}

impl Round {
    /// How far the two pictures of `mix` turn, so that both show the light where it stands now (radians,
    /// clockwise).
    fn turns(&self, mix: Mix) -> [f32; 2] {
        let far = if mix.pair[1] == 2 { self.turn } else { -self.turn }.to_radians();
        [far * mix.share, far * (mix.share - 1.0)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWINGS: [f32; 8] = [-1.0, -0.64, -0.3, -0.01, 0.01, 0.12, 0.5, 1.0];

    #[test]
    fn a_light_between_two_keys_mixes_them_and_no_third() {
        for (swing, pair, share) in [
            (0.0, [0, 2], 0.0),
            (-1.0, [0, 1], 1.0),
            (0.5, [0, 2], 0.5),
            (7.0, [0, 2], 1.0),
        ] {
            assert_eq!(Mix::key(swing), Mix { pair, share }, "{swing}");
        }
        assert_eq!(Mix::key(f32::NAN).share, 0.0);
    }

    /// The room turns by [`SLIDE_DEG`] between the frame's pictures. Drawn at the frame's lean it must
    /// stand still for the eye while the light does, and swing no further than the pictures do.
    #[test]
    fn the_room_stands_still_while_the_frame_leans() {
        let seen = |turned: f32, lean: f32| {
            let room = [0.0, -SLIDE_DEG, SLIDE_DEG];
            let mix = Mix::leaning(turned, lean);
            room[mix.pair[0]] * (1.0 - mix.share) + room[mix.pair[1]] * mix.share + lean
        };
        for lean in [-3.0_f32, -1.0, 0.0, 2.0, 3.0] {
            assert!(seen(0.0, lean).abs() < 1e-5, "{lean}");
        }
        // The pictures end a degree before the frame's stops.
        for lean in [-4.0_f32, 4.0] {
            assert!((seen(0.0, lean) - lean.signum()).abs() < 1e-5, "{lean}");
        }
        for (turned, lean, room) in [
            (25.0, 0.0, 3.0),
            (-25.0, 0.0, -3.0),
            (12.5, 1.0, 1.5),
            (-12.5, -1.0, -1.5),
        ] {
            assert!((seen(turned, lean) - room).abs() < 1e-5, "{turned}, {lean}");
        }
    }

    #[test]
    fn the_pendulum_always_lies_between_two_of_its_pictures() {
        for (deg, pair, share) in [
            (0.0, [2, 3], 0.0),
            (-70.0, [0, 1], 0.0),
            (-52.5, [0, 1], 0.5),
            (70.0, [3, 4], 1.0),
            (200.0, [3, 4], 1.0),
        ] {
            let mix = Mix::turn(deg);
            assert_eq!(mix.pair, pair, "{deg}");
            assert!((mix.share - share).abs() < 1e-5, "{deg}: {mix:?}");
        }
        // No jump where one pair hands over to the next.
        for i in 0..1400 {
            let at = |deg: f32| {
                let m = Mix::turn(deg);
                m.pair[0] as f32 + m.share
            };
            let deg = -70.0 + i as f32 * 0.1;
            assert!((at(deg + 0.1) - at(deg)).abs() < 0.004, "{deg}");
        }
    }

    #[test]
    fn a_light_that_runs_along_a_side_shows_in_one_place() {
        for run in &RUNS {
            for swing in SWINGS {
                let mix = Mix::key(swing);
                let moves = run.moves(mix);
                // The light of either picture, from its own place to where it is drawn.
                let far = run.down[mix.pair[1] - 1];
                let drawn = [moves[0], far + moves[1]];
                assert!((drawn[0] - drawn[1]).abs() < 1e-3, "{run:?} {swing}: {drawn:?}");
                assert!((drawn[0] - far * mix.share).abs() < 1e-3, "{run:?} {swing}: {drawn:?}");
            }
        }
    }

    /// The end is dark at rest and as bright as picture 1 has it at the end, with no jump between.
    #[test]
    fn the_light_reaches_the_lips_end_last() {
        assert_eq!(
            [tip_lit(0.0), tip_lit(0.2), tip_lit(0.8), tip_lit(1.0)],
            [0.0, 0.0, 1.0, 1.0]
        );
        for i in 0..100 {
            let step = tip_lit((i + 1) as f32 * 0.01) - tip_lit(i as f32 * 0.01);
            assert!((0.0..0.04).contains(&step), "{i}: {step}");
        }
        assert!(RUNS
            .iter()
            .any(|run| run.x == [TIP.min.x, TIP.max.x] && run.y[0] == TIP.max.y));
    }

    /// A moved picture must not carry a corner of the frame into its straight side.
    #[test]
    fn the_sides_pieces_meet_and_read_nothing_but_the_side() {
        for run in &RUNS {
            for swing in SWINGS {
                let mix = Mix::key(swing);
                let moves = run.moves(mix);
                let [above, below, middle] = run.zones(mix);
                assert_eq!([above.y[0], below.y[1]], run.y, "{run:?} {swing}");
                assert!(middle.y[1] - middle.y[0] > 200.0, "{run:?} {swing}: {middle:?}");
                assert!(
                    above.y[1] >= middle.y[0] && below.y[0] <= middle.y[1],
                    "{run:?} {swing}"
                );
                for zone in [above, below, middle] {
                    assert!((zone.shares[0] + zone.shares[1] - 1.0).abs() < 1e-6, "{zone:?}");
                    if zone.y[1] <= zone.y[0] {
                        continue;
                    }
                    for (share, down) in zone.shares.into_iter().zip(moves) {
                        let read = zone.y.map(|y| y - down);
                        let inside = read[0] >= run.y[0] - LAP - 1e-3 && read[1] <= run.y[1] + LAP + 1e-3;
                        assert!(share == 0.0 || inside, "{run:?} {swing}: {zone:?} reads {read:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_sides_lie_beside_each_other_and_clear_of_the_glass() {
        for pair in RUNS.windows(2) {
            assert!(pair[0].x[1] <= pair[1].x[0], "{pair:?}");
        }
        for run in &RUNS {
            assert!(run.x[0].min(-run.x[1]) >= -379.0, "{run:?}");
            assert!(run.x[1] <= -317.0 || run.x[0] >= 317.0, "{run:?}");
        }
    }

    #[test]
    fn a_turned_picture_still_has_its_metal_under_the_whole_piece() {
        for swing in SWINGS {
            for turn in WINDOWS.turns(Mix::key(swing)) {
                for i in 0..=60 {
                    for r in WINDOWS.r {
                        let deg = i as f32 - 30.0;
                        let y = |deg: f32| WINDOWS.middle.y - r * deg.to_radians().cos();
                        // The ring's pictures are 512 wide and end on the floor.
                        let read = deg - turn.to_degrees();
                        let x = r * read.to_radians().sin();
                        assert!(
                            y(deg) > WINDOWS_END || (y(read) <= 285.0 && x.abs() < 256.0),
                            "{swing}: {deg} at {r}"
                        );
                    }
                }
            }
            // The crown's edge keeps its one radius up to 10.4 degrees from the top.
            for turn in CROWN.turns(Mix::key(swing)) {
                assert!(CROWN.half + turn.to_degrees().abs() <= 10.4, "{swing}");
            }
        }
    }
}
