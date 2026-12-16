//! The zone table: every part's place, ported from board v3's generator
//! (`D:\FH6\dashes\pagani_horologerie\boards\v3\gen4.mjs`, R0 PASS 2026-12-15) and its
//! `*.layers.json`. Board px are the 1440 × 560 cockpit envelope at 4K with its origin at the top
//! left ((1200, 1515) on the 3840 × 2160 frame). [`b`] and [`br`] move a board point or rect into
//! the cluster's local px round the cockpit anchor (1920, 1835), where the envelope is
//! (−720, −320) .. (720, 240).
//!
//! | Zone | What | Board px | Rank |
//! |---|---|---|---|
//! | Plate | the Blender binnacle (plate v6): fluted crescent with the LIFTER lobe, two dials (satin-black chapter ring, polished silver dome centre), screen recess, plaque | 0, 0, 1440 × 560 | 5 |
//! | Tach | rev counter, left; chapter ring carries the rev indication | centre (261, 337), D 340 | 2 |
//! | Speedometer | right; its needle is the one speed readout (v2 item 1) | centre (1179, 337), D 340 | 3 |
//! | Screen | black, sparse readouts in two columns | 499, 31, 442 × 401 | 4 |
//! | Gear drum | the rolling gear in the screen's centre, its lip the shift and limiter cue | 645, 118, 150 × 240 | 1 |
//! | Portholes | crown wheel under a jewelled bridge, turned by its needle | 110 × 110 at (261, 449) and (1179, 449) | 5 |
//! | Logo zone | the oval plaque under the screen: the car's brand or the custom name | 645, 452, 150 × 44 | 5 |

use fh6_kit::{vec2, Rect, Vec2};

/// The board's origin in local px.
pub const ORIGIN: [f32; 2] = [-720.0, -320.0];
/// The board (the cockpit envelope).
pub const BOARD: [f32; 4] = [0.0, 0.0, 1440.0, 560.0];

/// The dial's diameter (board v3 `D`; the design input's 420 does not fit the envelope).
pub const D: f32 = 340.0;
/// The dial's radius.
pub const R: f32 = D / 2.0;
/// The dials' centres: `CX ± 1.35 D`, `DY` 1852 on the frame.
pub const TACH_C: [f32; 2] = [720.0 - 1.35 * D, 337.0];
/// The speedometer's centre.
pub const SPEED_C: [f32; 2] = [720.0 + 1.35 * D, 337.0];
/// The chapter ring's radius, where the rev fill and the red zone run (`R × 0.955`).
pub const RING_R: f32 = R * 0.955;
/// Tick radii: inner, and the outer ends of minor and major ticks.
pub const TICK_IN: f32 = R * 0.83;
/// Outer end of a minor tick.
pub const TICK_MINOR_OUT: f32 = R * 0.88;
/// Outer end of a major tick.
pub const TICK_MAJOR_OUT: f32 = R * 0.92;
/// The numerals' centre radius.
pub const NUMERAL_R: f32 = R * 0.68;
/// The needle sprite's side (pivot at its centre).
pub const NEEDLE_SIDE: f32 = 325.0;

/// The porthole sits `0.33 D` below its dial's centre.
pub const PORT_DROP: f32 = 0.33 * D;
/// The porthole sprites' side (wheel and bridge, pivot at the centre).
pub const PORT_SIDE: f32 = 110.0;

/// The screen: `1.3 D` × `1.18 D`, its top `0.40 D` above the dials' tops.
pub const SCREEN: [f32; 4] = [720.0 - 0.65 * D, 337.0 - R - 0.40 * D, 1.3 * D, 1.18 * D];
/// The gear drum: 150 × 240, centred in the screen and 6 px low.
pub const DRUM: [f32; 4] = [720.0 - 75.0, SCREEN[1] + (SCREEN[3] - 240.0) / 2.0 + 6.0, 150.0, 240.0];
/// The drum's lip (the window round the current gear): 156 × 168 round the drum's middle.
pub const DRUM_LIP: [f32; 4] = [DRUM[0] - 3.0, DRUM[1] + DRUM[3] / 2.0 - 84.0, DRUM[2] + 6.0, 168.0];
/// The screen rows' inset from the screen's sides (board v3.1 `SX + 34`).
pub const ROW_INSET: f32 = 34.0;
/// The clear space a row keeps from the drum lip: half its 18 px halo plus 5 px (R1 gate AHP11).
pub const LIP_CLEAR: f32 = 14.0;
/// The width a screen row may take, from its inset to the lip's clear space (the same both sides).
pub const ROW_ROOM: f32 = DRUM_LIP[0] - LIP_CLEAR - (SCREEN[0] + ROW_INSET);
// The room holds a 4-digit figure and its unit (about 4 × 11 px + 5 px + 32 px for "1240 lb-ft")
// before a row has to shrink.
const _: () = assert!(ROW_ROOM >= 4.0 * 11.0 + 5.0 + 32.0);
/// The current gear's cap height in the drum (Saira Condensed 700 at 168 px: cap ≈ 0.7 em).
pub const GEAR_CAP: f32 = 118.0;

/// The logo zone: the plaque oval under the screen (board v3's `PAGANI` at y 482). A square
/// crest fits its 44 px height (`AHP11`).
pub const LOGO: [f32; 4] = [645.0, 452.0, 150.0, 44.0];

/// A board point in local px.
#[must_use]
pub fn b(v: [f32; 2]) -> Vec2 {
    vec2(v[0] + ORIGIN[0], v[1] + ORIGIN[1])
}

/// A board rect `[x, y, w, h]` in local px.
#[must_use]
pub fn br(r: [f32; 4]) -> Rect {
    Rect::from_xywh(r[0] + ORIGIN[0], r[1] + ORIGIN[1], r[2], r[3])
}

/// The porthole centre under a dial centre (board px).
#[must_use]
pub fn port(c: [f32; 2]) -> [f32; 2] {
    [c[0], c[1] + PORT_DROP]
}

// Brief, Risk: the gear window ≥ 150 wide with the gear cap ≥ 110 in the board's drum (the brief's
// 220 / 150 were for the dropped date window; a recorded departure in RESEARCH.md). AHP11: a
// square crest fits the logo zone. Checked when the crate compiles.
const _: () = assert!(DRUM[2] >= 150.0 && GEAR_CAP >= 110.0 && LOGO[2] >= LOGO[3]);

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(outer: [f32; 4], inner: [f32; 4]) -> bool {
        inner[0] >= outer[0]
            && inner[1] >= outer[1]
            && inner[0] + inner[2] <= outer[0] + outer[2]
            && inner[1] + inner[3] <= outer[1] + outer[3]
    }

    #[test]
    fn the_board_v3_numbers_land_where_the_generator_puts_them() {
        // gen4.mjs: LX = 1920 − 1.35 D = 1461 on the frame, DY = 1852; plate at (1200, 1515).
        assert!((TACH_C[0] - 261.0).abs() < 1e-3);
        assert!((SPEED_C[0] - 1179.0).abs() < 1e-3);
        assert!((TACH_C[1] - (1852.0 - 1515.0)).abs() < 1e-3);
        // layers.json: crown wheel at (1406, 1909.2) frame px, 110 square.
        let p = port(TACH_C);
        assert!((p[0] - PORT_SIDE / 2.0 - (1406.0 - 1200.0)).abs() < 1e-3);
        assert!((p[1] - PORT_SIDE / 2.0 - (1909.2 - 1515.0)).abs() < 1e-2);
        // Needle sprite: (1298.5, 1689.5), 325 square.
        assert!((TACH_C[0] - NEEDLE_SIDE / 2.0 - (1298.5 - 1200.0)).abs() < 1e-3);
        assert!((TACH_C[1] - NEEDLE_SIDE / 2.0 - (1689.5 - 1515.0)).abs() < 1e-3);
    }

    #[test]
    fn every_zone_sits_inside_the_envelope_and_the_drum_inside_the_screen() {
        for z in [SCREEN, DRUM, DRUM_LIP, LOGO] {
            assert!(inside(BOARD, z), "{z:?}");
        }
        assert!(inside(SCREEN, DRUM));
        assert!(inside(SCREEN, DRUM_LIP));
        // Both columns have the same room.
        let right_room = SCREEN[0] + SCREEN[2] - ROW_INSET - (DRUM_LIP[0] + DRUM_LIP[2] + LIP_CLEAR);
        assert!((ROW_ROOM - right_room).abs() < 1e-3, "{ROW_ROOM} vs {right_room}");
        for c in [TACH_C, SPEED_C] {
            assert!(inside(BOARD, [c[0] - R, c[1] - R, D, D]));
            let p = port(c);
            assert!(inside(
                BOARD,
                [p[0] - PORT_SIDE / 2.0, p[1] - PORT_SIDE / 2.0, PORT_SIDE, PORT_SIDE]
            ));
        }
    }

    #[test]
    fn local_px_put_the_envelope_round_the_anchor() {
        let r = br(BOARD);
        assert_eq!((r.min.x, r.min.y, r.max.x, r.max.y), (-720.0, -320.0, 720.0, 240.0));
        assert_eq!(b([720.0, 320.0]), vec2(0.0, 0.0));
    }
}
