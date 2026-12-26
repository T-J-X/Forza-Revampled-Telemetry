//! The zone table: every part's place, in local px round the cockpit anchor (1920, 1835) on the
//! 3840 × 2160 frame, x right, y down. The numbers are board v4.4's
//! (`D:\FH6\dashes\pagani_horologerie\boards\v4.4\`, on v4.0's R0 PASS of 2026-12-22; board px less
//! (720, 320))
//! and the plate's own (`tools/asset-forge/src/recipes/pagani_horologerie/shape.rs`), measured off
//! photographs of the car (`RESEARCH.md`).
//!
//! | Zone | What | Local px | Rank |
//! |---|---|---|---|
//! | Gear | the rolling gear between two bowed light lines, the shift and limiter cue | x ±75 (lines ±84), y −154 to 92 | 1 |
//! | Tach | rev counter, left; its printed ring carries the rev indication | centre (−459, 17), ring r 100 to 168 | 2 |
//! | Speed | the figure over the crossbar, and the speedometer's needle | right end (28, −189); centre (459, 17) | 3 |
//! | Screen | boost and fuel bars over the crossbar, two rows each side of the gear | x ±221, y −266 to 160 | 4 |
//! | Logo zone | the oval's place at the screen's foot: the car's brand or the custom name | −125, 106, 250 × 44 | 5 |
//! | Portholes | a crown wheel turned by its needle, seen through the dial | r 37 at 122 under each pivot | 5 |
//! | Plate | the Blender binnacle: light aluminium, two dials, screen, windows, buttons | −720, −320, 1440 × 560 | 5 |

use fh6_kit::{vec2, Rect, Vec2};

/// The cockpit envelope, which the plate fills 1:1.
pub const BOARD: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];

/// The rev counter's pivot.
pub const TACH_C: [f32; 2] = [-459.0, 17.0];
/// The speedometer's pivot.
pub const SPEED_C: [f32; 2] = [459.0, 17.0];
/// The printed ring's edges.
pub const PRINT: [f32; 2] = [100.0, 168.0];
/// The radius of the rev band, outside the ticks.
pub const RING_R: f32 = 162.35;
/// The ticks' inner end, which they share.
pub const TICK_IN: f32 = 140.4;
/// The outer end of a plain tick; a numbered one reaches further out.
pub const TICK_SHORT: f32 = 150.2;
/// The outer end of a numbered tick.
pub const TICK_LONG: f32 = 154.0;
/// The numerals' centre radius.
pub const NUMERAL_R: f32 = 118.6;
/// The numerals' cap heights: the rev counter's, and the speedometer's, whose figures run to three.
pub const NUMERAL_CAP: [f32; 2] = [29.0, 25.0];
/// The two pins on the print, at 9 and 3 o'clock: the radius they stand at, and their own.
pub const PIN: [f32; 2] = [116.4, 6.7];
/// The lit rim's radius, on the bevel outside the print.
pub const LIT_RIM_R: f32 = 171.0;
/// The silver centre's radius, and its step.
pub const CENTRE_R: f32 = 96.0;
/// The hub's radius.
pub const HUB_R: f32 = 29.0;
/// Where the hand's bars end in their neck, where its white baton starts, and its tip.
pub const HAND: [f32; 3] = [80.0, 101.0, 148.0];

/// Sprite sides, pivot at the centre: needle, hub, crown wheel, the porthole's bearing.
pub const NEEDLE_SIDE: f32 = 312.0;
/// The hub sprite's side.
pub const HUB_SIDE: f32 = 64.0;
/// The crown wheel sprite's side.
pub const WHEEL_SIDE: f32 = 70.0;
/// The bearing sprite's side.
pub const BEARING_SIDE: f32 = 28.0;

/// A porthole's drop below its dial's pivot, and its radius.
pub const PORT_DROP: f32 = 122.0;
/// The porthole's radius.
pub const PORT_R: f32 = 37.0;

/// Where a dial is cut out of the plate when the housing is off: just inside its collar's foot at 194.6,
/// where the ends of the body's lines would stay as a dashed ring (Asset check, 2026-12-23).
pub const COLLAR_R: f32 = 193.0;
/// The frame of the screen's render without the housing: its lip and a rolled edge of its own
/// (`shape.rs`, `SCREEN_ALONE`).
pub const SCREEN_ALONE: [f32; 4] = [-244.0, -289.0, 488.0, 472.0];

/// The screen's opening; its top is an arc that falls 20 px to the corners.
pub const SCREEN: [f32; 4] = [-221.0, -266.0, 442.0, 426.0];
/// The crossbar's top and bottom edges.
pub const CROSSBAR: [f32; 2] = [-182.0, -167.0];
/// The screen rows' and bars' inset from the screen's sides.
pub const INSET: f32 = 26.0;

/// The boost and fuel bars: width, height and top.
pub const BAR: [f32; 3] = [96.0, 6.0, -196.0];
/// The speed figure's right end and baseline.
pub const SPEED: [f32; 2] = [28.0, -189.0];
/// Its unit's left end: a third of the figure's height further on, as on the car (0.38 on D2, which has
/// room to spare; `RESEARCH.md`; orch-hypercar, 2026-12-22).
pub const SPEED_UNIT_X: f32 = 42.0;

/// The gear drum's window.
pub const DRUM: [f32; 4] = [-75.0, -154.0, 150.0, 246.0];
/// The bowed lines each side of the drum: how far out they stand at their middle, and their bow.
pub const LINE: [f32; 2] = [84.0, 9.0];
/// The clear space a row keeps from a line's middle: half the lit line (2.5 px) and more than the 10 px
/// of black that Lead · Design asks for beside it (2026-12-22).
pub const LINE_CLEAR: f32 = 14.0;
/// The current gear's cap height in the drum (Outfit 600 at 168 px).
pub const GEAR_CAP: f32 = 118.0;

/// The two rows' label baselines, and the drop from a label to its figure.
pub const ROWS: [f32; 2] = [-104.0, -2.0];
/// From a label's baseline to its figure's.
pub const ROW_DROP: f32 = 34.0;
/// The width a row may take, from its inset to a line's clear space.
pub const ROW_ROOM: f32 = -SCREEN[0] - INSET - LINE[0] - LINE_CLEAR;
// The room holds a 3-digit figure (0.59 em a digit at 34 px) and the longest unit at full size, and a
// 4-digit torque alone (its unit stands by the label).
const _: () = assert!(ROW_ROOM >= 3.0 * 20.1 + 3.0 + 33.0 && ROW_ROOM >= 4.0 * 20.1);

/// The logo zone, on the black under the gear: wide enough for a wordmark (Porsche's is 7.5 times
/// as wide as it is high) and as high as a crest needs.
pub const LOGO: [f32; 4] = [-125.0, 106.0, 250.0, 44.0];
const _: () = assert!(DRUM[2] >= 150.0 && GEAR_CAP >= 110.0 && LOGO[2] >= LOGO[3]);

/// A point.
#[must_use]
pub fn at(v: [f32; 2]) -> Vec2 {
    vec2(v[0], v[1])
}

/// A rect `[x, y, w, h]`.
#[must_use]
pub fn rect(r: [f32; 4]) -> Rect {
    Rect::from_xywh(r[0], r[1], r[2], r[3])
}

/// The porthole's centre under the pivot `c`.
#[must_use]
pub fn port(c: [f32; 2]) -> [f32; 2] {
    [c[0], c[1] + PORT_DROP]
}

/// The arc of a bowed gear line on `side` (−1 left, 1 right): its centre, its radius, and its half
/// angle.
#[must_use]
pub fn line_arc(side: f32) -> (Vec2, f32, f32) {
    let ([out, bow], half) = (LINE, DRUM[3] / 2.0);
    let r = (half * half + bow * bow) / (2.0 * bow);
    (
        vec2(side * (out - r), DRUM[1] + half),
        r,
        (half / r).clamp(-1.0, 1.0).asin(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(outer: [f32; 4], inner: [f32; 4]) -> bool {
        inner[0] >= outer[0]
            && inner[1] >= outer[1]
            && inner[0] + inner[2] <= outer[0] + outer[2]
            && inner[1] + inner[3] <= outer[1] + outer[3]
    }

    /// The board's generator (`gen53.mjs`), in its own board px.
    #[test]
    fn the_zones_are_the_boards() {
        let board = |x: f32, y: f32| [x - 720.0, y - 320.0];
        assert_eq!(TACH_C, board(261.0, 337.0));
        assert_eq!(SPEED_C, board(1179.0, 337.0));
        assert_eq!([SCREEN[0], DRUM[1]], board(499.0, 166.0));
        assert_eq!(DRUM[1] + DRUM[3], board(0.0, 412.0)[1]);
        assert_eq!([SCREEN[0] + INSET, BAR[2]], board(525.0, 124.0));
        assert_eq!(ROWS, [board(0.0, 216.0)[1], board(0.0, 318.0)[1]]);
        assert_eq!(LOGO[1] + LOGO[3] / 2.0, board(0.0, 448.0)[1]);
        assert_eq!(SPEED[1], board(0.0, 131.0)[1]);
    }

    #[test]
    fn every_zone_sits_inside_the_envelope_and_the_screens_parts_inside_the_screen() {
        for z in [SCREEN, DRUM, LOGO] {
            assert!(inside(BOARD, z), "{z:?}");
        }
        for z in [DRUM, LOGO] {
            assert!(inside(SCREEN, z), "{z:?}");
        }
        for c in [TACH_C, SPEED_C] {
            let r = PRINT[1];
            assert!(inside(BOARD, [c[0] - r, c[1] - r, 2.0 * r, 2.0 * r]));
            let p = port(c);
            assert!(inside(
                BOARD,
                [p[0] - PORT_R, p[1] - PORT_R, 2.0 * PORT_R, 2.0 * PORT_R]
            ));
        }
        // The gear's window starts under the crossbar, the speed figure ends above it.
        const { assert!(DRUM[1] > CROSSBAR[1] && SPEED[1] < CROSSBAR[0]) };
        // The wheel shows whole in its porthole, and its sprite clears the hub.
        const { assert!(PORT_DROP - WHEEL_SIDE / 2.0 > HUB_R) };
    }

    #[test]
    fn the_scale_fits_on_the_print() {
        const { assert!(TICK_IN < TICK_SHORT && TICK_SHORT < TICK_LONG) };
        // The rev band (11 px) stands between the ticks and the print's edge.
        const { assert!(RING_R - 5.5 > TICK_LONG && RING_R + 5.5 <= PRINT[1]) };
        // The hand's baton lies whole on the black print and ends inside the ticks.
        const { assert!(HAND[0] < HAND[1] && HAND[1] > PRINT[0] && HAND[2] < TICK_SHORT) };
        // A numeral upright at 12 o'clock stays off the silver centre and off the ticks.
        const { assert!(NUMERAL_R - NUMERAL_CAP[0] / 2.0 > PRINT[0]) };
        const { assert!(NUMERAL_R + NUMERAL_CAP[0] / 2.0 < TICK_IN) };
        const { assert!(PIN[0] - PIN[1] > PRINT[0] && PIN[0] + PIN[1] < TICK_IN) };
        const { assert!(CENTRE_R < PRINT[0]) };
    }

    #[test]
    fn the_bowed_lines_pass_their_three_points() {
        for side in [-1.0_f32, 1.0] {
            let (c, r, half) = line_arc(side);
            let mid = if side < 0.0 { core::f32::consts::PI } else { 0.0 };
            let on = |a: f32| c + vec2(a.cos(), a.sin()) * r;
            let m = on(mid);
            assert!((m.x - side * LINE[0]).abs() < 1e-2, "{m:?}");
            let (a, b) = (on(mid - half), on(mid + half));
            for p in [a, b] {
                assert!((p.x - side * (LINE[0] - LINE[1])).abs() < 1e-2, "{p:?}");
            }
            assert!((a.y - b.y).abs() > DRUM[3] - 1e-1);
        }
    }

    #[test]
    fn the_speed_figure_keeps_its_gap_and_its_bars() {
        // A third of the figure's 42 px.
        assert!((SPEED_UNIT_X - SPEED[0] - 14.0).abs() < 0.1);
        // Three digits (35.4 px each) clear the boost bar, and the unit (36 px) the fuel bar.
        let bar = SCREEN[0] + INSET + BAR[0];
        assert!(SPEED[0] - 3.0 * 35.4 > bar + 15.0 && SPEED_UNIT_X + 37.0 < -bar - 15.0);
    }
}
