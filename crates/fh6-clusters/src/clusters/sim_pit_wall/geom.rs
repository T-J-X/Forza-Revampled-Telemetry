//! Where everything stands: the numbers of the approved board (Penpot page `07 · SimPitWall`,
//! round r5c) in local 4K px round the cockpit anchor (1920, 1835), x to the right and y down.
//! The Blender plate (`tools/asset-forge/src/recipes/sim_pit_wall.rs`) is built on the same ones.
use fh6_kit::{vec2, Rect, Vec2};

/// The plate's picture: the whole cockpit envelope.
pub(super) const PLATE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];

/// A rectangle from the tables' `x, y, w, h`.
pub(super) fn rect([x, y, w, h]: [f32; 4]) -> Rect {
    Rect::from_xywh(x, y, w, h)
}

/// The middle of a mark `width` px across (a whole number) at `at`, moved so that both its edges
/// stand on whole pixels.
pub(super) fn snap(at: f32, width: f32) -> f32 {
    if width.rem_euclid(2.0) < 0.5 {
        at.round()
    } else {
        at.floor() + 0.5
    }
}

/// The rectangle `r` moved by `at`: a sprite's frame, or a part measured from its mover.
pub(super) fn rect_at(at: Vec2, [x, y, w, h]: [f32; 4]) -> Rect {
    Rect::from_xywh(at.x + x, at.y + y, w, h)
}

/// The scale and offset that keep the dash inside `envelope`: 1 and 0 for the cockpit envelope
/// it is drawn for, smaller for a tighter one.
pub(super) fn fit(envelope: Rect) -> (f32, Vec2) {
    let own = rect(PLATE);
    if envelope.contains(own.min) && envelope.contains(own.max) {
        return (1.0, Vec2::ZERO);
    }
    let k = (envelope.width() / own.width()).min(envelope.height() / own.height());
    if !k.is_finite() || k <= 0.0 {
        return (1.0, Vec2::ZERO);
    }
    let k = k.min(1.0);
    (k, envelope.center() - own.center() * k)
}

/// The rev recorder: the ruler, the power trace under it, and the light pipe under that.
pub(super) mod rev {
    /// The two ends of the rev scale (x).
    pub const ENDS: [f32; 2] = [-670.0, 670.0];
    /// Top and bottom of the trace's bed (y).
    pub const BED: [f32; 2] = [-264.0, -192.0];
    /// Top and bottom of the lit pipe (y), and where the marks that cross it end.
    pub const LENS: [f32; 2] = [-186.0, -166.0];
    pub const FOOT: f32 = -165.0;
    /// How far the pipe's light spills onto the channel's lips.
    pub const SPILL: f32 = 5.0;
    /// The power axis: no power, and the full scale (y).
    pub const POWER: [f32; 2] = [-194.0, -254.0];
    /// The learned curve's width.
    pub const CURVE: f32 = 8.0;
    /// The ticks of the power axis on the left cheek, at half and at all of the engine's best:
    /// left edge, length and width.
    pub const POWER_TICK: [f32; 3] = [-678.0, 8.0, 3.0];
    /// The ruler: where its ticks stand, their width and height (numeral, half, fine), and the
    /// numerals' baseline and cap height.
    pub const TICK_FOOT: f32 = -269.0;
    pub const TICKS: [[f32; 2]; 3] = [[3.0, 11.0], [2.0, 20.0], [1.0, 9.0]];
    pub const NUMERAL_Y: f32 = -280.0;
    pub const NUMERAL_CAP: f32 = 31.0;
    /// The end of the ruler's tape, which no numeral crosses.
    pub const TAPE_END: f32 = 681.0;
    /// The red mark at the shift point (width).
    pub const SHIFT_MARK: f32 = 2.0;
    /// The longest piece of the pipe that may strobe, so the flash stays under 1° at the wheel.
    pub const STROBE_MAX: f32 = 40.0;

    /// The arm, measured from its place on the scale: the width of its rods' shadow, the
    /// hairline (width, top) and the index on the ticks (apex, base, half width).
    pub const BAND: f32 = 18.0;
    pub const HAIRLINE: [f32; 2] = [2.5, -270.0];
    pub const INDEX: [f32; 3] = [-273.0, -261.5, 6.5];
    /// The power pen: how high and how low its carriage may stand (y), and its lit tip.
    pub const PEN: [f32; 2] = [-250.0, -206.0];
    pub const TIP_R: f32 = 4.0;

    /// The flag with the live revs: top, height, baseline and cap height.
    pub const FLAG_Y: f32 = -229.0;
    pub const FLAG_H: f32 = 34.0;
    pub const FLAG_BASE: f32 = -200.5;
    pub const FLAG_CAP: f32 = 22.0;
    /// Its width and its distance from the arm.
    pub const RPM_W: f32 = 88.0;
    pub const RPM_GAP: f32 = 22.0;
    /// Past the first x the flag hangs on the arm's left, until the arm is back under the
    /// second. On the left it keeps this far from the red shift mark.
    pub const RPM_LEFT: [f32; 2] = [560.0, 520.0];
    pub const RPM_OFF_MARK: f32 = 14.0;
    /// The mark where an upshift landed: its width and top.
    pub const LANDING: [f32; 2] = [3.0, -201.0];

    /// The rail's print: its baseline, cap height, and where its two words start.
    pub const PRINT_Y: f32 = -138.0;
    pub const PRINT_CAP: f32 = 19.0;
    pub const POWER_X: f32 = -674.0;
    pub const RPM_X: f32 = -384.0;
    /// The live words in the rail's window: baseline, the peak's start and cap height, and the
    /// ends of the window's text.
    pub const WINDOW_Y: f32 = -138.5;
    pub const PEAK_CAP: f32 = 18.0;
    /// The landing's words, which stand where the peak does: cap height and letter spacing. Between
    /// its two shares an arrow, drawn: its shaft's length and width, its head's length and height,
    /// how far it stands from the figures, and how far its middle is over the baseline.
    pub const LANDED_CAP: f32 = 18.5;
    pub const LANDED_SPACING: f32 = 1.2;
    pub const ARROW: [[f32; 2]; 2] = [[9.0, 3.0], [8.0, 12.0]];
    pub const ARROW_GAP: f32 = 4.0;
    pub const ARROW_UP: f32 = 9.0;
    pub const SHIFT_CAP: f32 = 19.0;
    pub const WINDOW: [f32; 2] = [134.0, 666.0];
    /// The SHIFT word's distance from its mark, and from the words before it.
    pub const SHIFT_GAP: f32 = 6.0;
    pub const WORD_GAP: f32 = 16.0;

    /// The arm's and its pen carriage's pictures, round the arm's x and the pen's place.
    pub const ARM: [f32; 4] = [-20.0, -274.0, 40.0, 90.0];
    pub const PEN_CARRIAGE: [f32; 4] = [-20.0, -15.0, 40.0, 30.0];
    /// The carriage's body, for its shadow and its fallback.
    pub const PEN_BODY: [f32; 4] = [-14.0, -9.0, 28.0, 18.0];

    /// The place of a share of the rev scale (x).
    pub fn x(share: f32) -> f32 {
        ENDS[0] + (ENDS[1] - ENDS[0]) * share
    }

    /// The place of a share of the power axis (y).
    pub fn y(share: f32) -> f32 {
        POWER[0] + (POWER[1] - POWER[0]) * share
    }
}

/// The g-g recorder: the plot, its two rulers, and the key of the trace's colours.
pub(super) mod gg {
    use fh6_kit::{vec2, Vec2};

    /// The plot's bed; its centre, which is the middle of a pixel, so that both axes are one pixel
    /// wide; and how far from it the scale ends (70 px for one g).
    pub const BED: [f32; 4] = [-634.0, -71.0, 284.0, 284.0];
    pub const CENTRE: [f32; 2] = [-491.5, 71.5];
    pub const REACH: f32 = 140.0;

    /// A dot of the trace: radius and line width.
    pub const DOT: [f32; 2] = [3.2, 1.2];
    pub const ENVELOPE: f32 = 1.5;
    pub const GAIN: f32 = 3.0;
    pub const TRAIL: f32 = 2.0;
    pub const TIP_R: f32 = 7.0;

    /// The words in the plot's corners: cap height, and each one's place.
    pub const WORD_CAP: f32 = 20.0;
    pub const ACC: [f32; 2] = [-356.0, -45.0];
    pub const BRK: [f32; 2] = [-356.0, 205.0];
    pub const LEFT: [f32; 2] = [-627.0, 98.0];
    pub const RIGHT: [f32; 2] = [-357.0, 98.0];
    pub const TOTAL_WORD: [f32; 2] = [-627.0, -43.0];
    pub const TOTAL: [f32; 2] = [-602.0, -43.0];
    pub const TOTAL_CAP: f32 = 24.0;

    /// The rulers: where the ticks stand (the top one's y, the side one's x), a tick's length and
    /// width (whole g, half, fine), the numerals' cap height, and their places.
    pub const TOP_FOOT: f32 = -85.0;
    pub const SIDE_FOOT: f32 = -649.0;
    pub const TICKS: [[f32; 2]; 3] = [[9.0, 3.0], [20.0, 1.0], [9.0, 1.0]];
    pub const NUMERAL_CAP: f32 = 28.0;
    pub const TOP_NUMERAL_Y: f32 = -95.0;
    pub const SIDE_NUMERAL_X: f32 = -661.0;
    pub const SIDE_NUMERAL_DROP: f32 = 14.0;
    /// The index marks on the rulers: apex, base, half width.
    pub const TOP_INDEX: [f32; 3] = [-88.0, -78.0, 5.5];
    pub const SIDE_INDEX: [f32; 3] = [-652.0, -641.0, 5.5];

    /// The pen's rod stands this far right of the tip.
    pub const ROD: f32 = 16.0;
    /// The slide's and the tip carriage's pictures, round the rod (its x; its x and the pen's y).
    pub const SLIDE: [f32; 4] = [-30.0, -90.0, 46.0, 324.0];
    pub const TIP: [f32; 4] = [-30.0, -16.0, 44.0, 32.0];
    /// The carriage's body, for its shadow and its fallback.
    pub const TIP_BODY: [f32; 4] = [-8.0, -11.0, 16.0, 22.0];

    /// The gain's flag: width, height, its distance from the tip on the right and on the left,
    /// its text's cap height and its baseline under the flag's top. The flag stays inside the bed
    /// and its stone rim.
    pub const TAG: [f32; 2] = [98.0, 30.0];
    pub const TAG_GAP: [f32; 2] = [30.0, 18.0];
    pub const TAG_CAP: f32 = 21.0;
    pub const TAG_BASE: f32 = 26.0;
    pub const TAG_LIMIT: f32 = -338.0;

    /// The key: its left edge, the title's and the unit's baselines, the first swatch, the pitch,
    /// a swatch's side, and the figures' left edge, baseline under the swatch's top and cap.
    pub const KEY_X: f32 = -310.0;
    pub const TITLE_Y: f32 = -99.0;
    pub const UNIT_Y: f32 = -51.0;
    pub const KEY_Y: f32 = -35.0;
    pub const KEY_PITCH: f32 = 28.0;
    pub const SWATCH: f32 = 14.0;
    pub const KEY_TEXT: [f32; 2] = [22.0, 14.0];
    pub const KEY_CAP: f32 = 21.0;

    /// The place of `g` (x to the right, y forwards) on a diagram that ends at `full` g. What is
    /// past the end stands on the edge.
    pub fn place(g: Vec2, full: f32) -> Vec2 {
        let k = REACH / full.max(0.1);
        let on = |v: f32| (v * k).clamp(-REACH, REACH);
        vec2(CENTRE[0] + on(g.x), CENTRE[1] - on(g.y))
    }
}

/// The channel report.
pub(super) mod report {
    /// The heads' baseline and cap height.
    pub const HEAD_Y: f32 = -102.0;
    pub const HEAD_CAP: f32 = 20.0;
    /// The columns: swatch, label, unit; and the right edges of the two figures.
    pub const SWATCH_X: f32 = 286.0;
    pub const LABEL_X: f32 = 306.0;
    pub const UNIT_X: f32 = 430.0;
    pub const LIVE_X: f32 = 566.0;
    pub const MAX_X: f32 = 664.0;
    /// The first row's baseline, the pitch, and the caps of label, unit, live and max.
    pub const ROW_Y: f32 = -51.0;
    pub const PITCH: f32 = 46.0;
    pub const CAPS: [f32; 4] = [23.0, 21.0, 29.0, 26.0];
    /// Labels stand this far over the figures' baseline.
    pub const LABEL_UP: f32 = 2.0;
    pub const SWATCH: f32 = 10.0;
    pub const SWATCH_UP: f32 = 18.0;
    /// The dotted rule under a row.
    pub const RULE: f32 = 11.0;
}

/// Gear, speed and name, in the middle.
pub(super) mod hero {
    /// The gear: the middle of its caps and their height.
    pub const GEAR_Y: f32 = -35.0;
    pub const GEAR_CAP: f32 = 180.0;
    /// The shift cursors beside the gear: their distance from the middle, width, top and height.
    pub const CURSOR: [f32; 4] = [104.0, 8.0, -125.0, 184.0];
    /// The index marks that point at the gear on the limiter: apex and base from the middle, half
    /// the height. They stand level with the middle of the cursors.
    pub const INDEX: [f32; 3] = [88.0, 128.0, 40.0];
    /// Baseline and cap height of the speed and its unit.
    pub const SPEED: [f32; 2] = [163.0, 92.0];
    pub const UNIT: [f32; 2] = [194.0, 20.0];
    /// The brand's logo, or the driver's name.
    pub const LOGO: [f32; 4] = [-110.0, 203.0, 220.0, 36.0];
    pub const LOGO_CAP: f32 = 24.0;
}

/// The hardware that stands still, for the drawing that replaces a missing plate.
pub(super) mod bench {
    pub const BEAM: [f32; 4] = [-698.0, -318.0, 1396.0, 54.0];
    pub const BEAM_TAPE: [f32; 4] = [-684.0, -312.0, 1368.0, 43.0];
    pub const CHEEKS: [[f32; 4]; 2] = [[-698.0, -270.0, 28.0, 111.0], [670.0, -270.0, 28.0, 111.0]];
    pub const PIPE: [f32; 4] = [-670.0, -187.0, 1340.0, 22.0];
    pub const RAIL: [f32; 4] = [-698.0, -161.0, 1396.0, 28.0];
    pub const WINDOW: [f32; 4] = [122.0, -158.5, 554.0, 23.0];
    pub const TRAY: [f32; 4] = [-698.0, -121.0, 368.0, 354.0];
    pub const SIDE_TAPE: [f32; 4] = [-692.0, -75.0, 43.0, 298.0];
    pub const TOP: [f32; 4] = [-698.0, -129.0, 368.0, 48.0];
    pub const TOP_TAPE: [f32; 4] = [-640.0, -124.0, 302.0, 39.0];
    pub const CLAMP: [f32; 4] = [270.0, -129.0, 428.0, 36.0];
    pub const CLAMP_TAPE: [f32; 4] = [280.0, -124.0, 390.0, 27.0];
}

/// The corners of a triangle that points up at `apex`, or to the left when `side` is true.
pub(super) fn index(along: f32, [apex, base, half]: [f32; 3], side: bool) -> [Vec2; 3] {
    let at = |across: f32, d: f32| {
        if side {
            vec2(across, along + d)
        } else {
            vec2(along + d, across)
        }
    };
    [at(apex, 0.0), at(base, -half), at(base, half)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything drawn at a fixed place.
    fn fixed() -> Vec<[f32; 4]> {
        let mut all = vec![
            gg::BED,
            hero::LOGO,
            bench::BEAM,
            bench::BEAM_TAPE,
            bench::PIPE,
            bench::RAIL,
            bench::WINDOW,
            bench::TRAY,
            bench::SIDE_TAPE,
            bench::TOP,
            bench::TOP_TAPE,
            bench::CLAMP,
            bench::CLAMP_TAPE,
        ];
        all.extend(bench::CHEEKS);
        let last = report::ROW_Y + 6.0 * report::PITCH;
        all.push([
            report::SWATCH_X,
            last - report::CAPS[2],
            report::MAX_X - report::SWATCH_X,
            report::CAPS[2],
        ]);
        all
    }

    #[test]
    fn everything_stands_inside_the_cockpit_envelope() {
        let envelope = rect(PLATE);
        for area in fixed() {
            let r = rect(area);
            assert!(envelope.contains(r.min) && envelope.contains(r.max), "{area:?}");
        }
    }

    #[test]
    fn the_dash_is_drawn_at_its_own_size_in_its_own_envelope_and_shrinks_into_a_smaller_one() {
        assert_eq!(fit(rect(PLATE)), (1.0, Vec2::ZERO));
        let small = Rect::from_xywh(-360.0, -160.0, 720.0, 280.0);
        let (k, off) = fit(small);
        assert!((k - 0.5).abs() < 1.0e-4);
        let own = rect(PLATE);
        for corner in [own.min, own.max] {
            let at = corner * k + off;
            assert!(small.expand(0.01).contains(at), "{at:?}");
        }
        assert_eq!(fit(Rect::from_points(Vec2::ZERO, Vec2::ZERO)), (1.0, Vec2::ZERO));
    }

    #[test]
    fn the_g_g_diagram_puts_left_to_the_left_and_braking_at_the_bottom() {
        let at = |x, y| gg::place(vec2(x, y), 2.0);
        assert_eq!(at(0.0, 0.0), vec2(gg::CENTRE[0], gg::CENTRE[1]));
        assert_eq!(at(1.0, 0.0), vec2(gg::CENTRE[0] + 70.0, gg::CENTRE[1]));
        assert_eq!(at(0.0, -1.0), vec2(gg::CENTRE[0], gg::CENTRE[1] + 70.0));
        // Past the end of the scale the pen stands on it, and nothing leaves the plot.
        let bed = rect(gg::BED);
        for far in [at(9.0, 9.0), at(-9.0, -9.0)] {
            assert!(bed.expand(0.01).contains(far), "{far:?}");
        }
        assert_eq!(at(9.0, 0.0), at(2.0, 0.0));
    }

    #[test]
    fn a_snapped_mark_stands_on_whole_pixels() {
        for at in [-677.5, -10.0, 0.0, 0.2, 0.5, 71.49, 402.75] {
            for width in [1.0_f32, 2.0, 3.0, 8.0] {
                let middle = snap(at, width);
                assert_eq!((middle - width * 0.5).fract(), 0.0, "{at} x {width}");
                assert!((middle - at).abs() <= 0.5, "{at} x {width}: {middle}");
            }
        }
        // Both axes of the g-g diagram are one pixel wide.
        assert_eq!(gg::CENTRE.map(|c| snap(c, 1.0)), gg::CENTRE);
    }

    #[test]
    fn the_live_parts_stay_clear_of_the_print_beside_them() {
        // The rpm flag on the arm's right ends before the cheek.
        const { assert!(rev::RPM_LEFT[0] + rev::RPM_GAP + rev::RPM_W <= rev::ENDS[1]) };
        // The power axis' ticks stand on the cheek, up to the plot.
        let [left, length, _] = rev::POWER_TICK;
        assert!(left >= bench::CHEEKS[0][0] && left + length <= rev::ENDS[0]);
        // The pen's carriage stays between the beam and the pipe.
        let half = rev::PEN_BODY[3] * 0.5;
        assert!(rev::PEN[0] - half >= rev::BED[0] - 5.0);
        assert!(rev::PEN[1] + half <= rev::LENS[0] - rev::SPILL);
    }

    #[test]
    fn an_index_points_at_its_ruler() {
        let [apex, a, b] = index(10.0, [-88.0, -78.0, 5.5], false);
        assert!(apex.y < a.y && a.y == b.y && apex.x == 10.0);
        let [apex, a, b] = index(10.0, [-652.0, -641.0, 5.5], true);
        assert!(apex.x < a.x && a.x == b.x && apex.y == 10.0);
    }
}
