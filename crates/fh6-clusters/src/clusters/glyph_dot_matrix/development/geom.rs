//! The zone table (board round 7, `D:\FH6\dashes\glyph_dot_matrix\boards\r7\`): every size and
//! position in local 4K px around the cockpit anchor (1920, 1835). The board's 4K coordinates
//! minus the anchor give these numbers. Cockpit only; the envelope is (-720, -320, 1440, 560).
use fh6_kit::{vec2, Rect, Vec2};

/// The gear's 5 × 7 epoxy module.
pub(super) const GEAR_MODULE: [f32; 4] = [-108.0, -235.0, 216.0, 288.0];
/// The gear module's lens window (inside the moulded rim).
pub(super) const GEAR_WINDOW: [f32; 4] = [-100.0, -227.0, 200.0, 272.0];
/// The top-left lens centre, the pitch and the lens diameter.
pub(super) const GEAR_0: Vec2 = Vec2::new(-60.0, -181.0);
pub(super) const GEAR_PITCH: f32 = 30.0;
pub(super) const GEAR_D: f32 = 24.0;

/// The 4-character HDSP-class speed package.
pub(super) const SPEED_PACKAGE: [f32; 4] = [116.0, -135.0, 376.0, 160.0];
/// The package's glass lid.
pub(super) const SPEED_LID: [f32; 4] = [121.0, -130.0, 366.0, 150.0];
/// Die pitch and die size (the 14 px pitch is a logged departure from RESEARCH §11.6's 16).
pub(super) const DIE_PITCH: f32 = 14.0;
pub(super) const DIE: f32 = 11.5;
/// Each character's left edge (the first stays blank), and the top die row's centre.
pub(super) const CHAR_X: [f32; 4] = [130.0, 222.0, 318.0, 410.0];
pub(super) const DIE_TOP: f32 = -97.0;
/// The unit label under the package (centre of its cap).
pub(super) const UNIT_AT: Vec2 = Vec2::new(304.0, 59.0);

/// The rev bar: 64 columns × 3 rows of 14 px lenses on an 18 px pitch, and the brake row.
pub(super) const BAR_COLS: usize = 64;
pub(super) const BAR_PITCH: f32 = 18.0;
pub(super) const BAR_D: f32 = 14.0;
pub(super) const BAR_X0: f32 = -574.0;
pub(super) const BAR_ROWS: [f32; 3] = [107.0, 125.0, 143.0];
/// The limiter strobe (rev-limiter RL13): the middle-row lenses of the bar's last columns, one
/// element 14 px tall inside the bar's own form.
pub(super) const LIMITER_COLS: usize = 2;
pub(super) const BRAKE_Y: f32 = 170.0;
/// The bar strip's housing (eight modules) and the brake strip.
pub(super) const BAR_STRIP: [f32; 4] = [-590.0, 87.0, 1180.0, 70.0];
#[cfg(test)]
pub(super) const BRAKE_STRIP: [f32; 4] = [-590.0, 159.0, 1180.0, 22.0];
/// The printed ×1000 scale's baseline, the BRK label and the scale caption.
pub(super) const SCALE_Y: f32 = 214.0;
pub(super) const BRK_AT: Vec2 = Vec2::new(-604.0, 170.0);
pub(super) const SCALE_CAPTION_AT: Vec2 = Vec2::new(-604.0, 214.0);

/// The dyno: 64 columns on an 8 px pitch, up to 22 rows, the bottom row's centre.
pub(super) const DYNO_X0: f32 = -670.0;
pub(super) const DYNO_PITCH: f32 = 8.0;
pub(super) const DYNO_BASE_Y: f32 = -11.0;
pub(super) const DYNO_ROWS: usize = 22;
pub(super) const DYNO_DOT_R: f32 = 3.0;
/// The legend under the dyno (its left edge and cap middle).
pub(super) const DYNO_LEGEND: Vec2 = Vec2::new(-670.0, 24.0);

/// The boost column: nine 10 px lenses on a 16.5 px pitch, bottom first.
pub(super) const BOOST_X: f32 = -696.0;
pub(super) const BOOST_BASE_Y: f32 = -3.0;
pub(super) const BOOST_PITCH: f32 = 16.5;
pub(super) const BOOST_D: f32 = 10.0;
pub(super) const BOOST_DOTS: usize = 9;
pub(super) const BOOST_LABEL: Vec2 = Vec2::new(-696.0, -160.0);
/// Boost (psi) that fills the column.
pub(super) const BOOST_FULL_PSI: f32 = 22.0;

/// The shy DRIVE word: three 5 × 7 cells of 6.4 px dots on an 8 px pitch.
pub(super) const DRIVE_LABEL: Vec2 = Vec2::new(512.0, -128.0);
pub(super) const DRIVE_0: Vec2 = Vec2::new(516.0, -107.0);
pub(super) const DRIVE_CELL: f32 = 48.0;
pub(super) const DRIVE_PITCH: f32 = 8.0;
pub(super) const DRIVE_DOT: f32 = 6.4;
/// The logo zone (the car's brand, or the custom name), where the board's PI badge was.
pub(super) const LOGO_ZONE: [f32; 4] = [512.0, -248.0, 192.0, 96.0];

/// A zone as a rect.
#[must_use]
pub(super) fn rect(z: [f32; 4]) -> Rect {
    Rect::from_xywh(z[0], z[1], z[2], z[3])
}

/// The gear lens at `row`, `col`.
#[must_use]
pub(super) fn gear_lens(row: usize, col: usize) -> Vec2 {
    GEAR_0 + vec2(GEAR_PITCH * col as f32, GEAR_PITCH * row as f32)
}

/// The speed die at `row`, `col` of character `ch` (0..4).
#[must_use]
pub(super) fn die(ch: usize, row: usize, col: usize) -> Vec2 {
    let x = CHAR_X.get(ch).copied().unwrap_or(CHAR_X[0]);
    vec2(
        x + DIE_PITCH * col as f32 + DIE_PITCH * 0.5,
        DIE_TOP + DIE_PITCH * row as f32,
    )
}

/// The x of bar column `k`'s centre.
#[must_use]
pub(super) fn bar_x(k: usize) -> f32 {
    BAR_X0 + BAR_PITCH * k as f32
}

/// The dyno dot of column `k`, `row` rows up.
#[must_use]
pub(super) fn dyno_dot(k: usize, row: f32) -> Vec2 {
    vec2(DYNO_X0 + DYNO_PITCH * k as f32, DYNO_BASE_Y - DYNO_PITCH * row)
}

/// The boost lens `i` up from the bottom.
#[must_use]
pub(super) fn boost_dot(i: usize) -> Vec2 {
    vec2(BOOST_X, BOOST_BASE_Y - BOOST_PITCH * i as f32)
}

/// The DRIVE dot at `row`, `col` of cell `ch`.
#[must_use]
pub(super) fn drive_dot(ch: usize, row: usize, col: usize) -> Vec2 {
    DRIVE_0
        + vec2(
            DRIVE_CELL * ch as f32 + DRIVE_PITCH * col as f32,
            DRIVE_PITCH * row as f32,
        )
}

/// Every drawn zone, for the envelope test.
#[cfg(test)]
pub(super) const ZONES: [[f32; 4]; 6] = [
    GEAR_MODULE,
    SPEED_PACKAGE,
    BAR_STRIP,
    BRAKE_STRIP,
    LOGO_ZONE,
    // The dyno with its crown, and the legend line.
    [-675.0, -213.0, 520.0, 252.0],
];

#[cfg(test)]
mod tests {
    use super::*;

    const ENVELOPE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];

    fn inside(z: [f32; 4]) -> bool {
        z[0] >= ENVELOPE[0]
            && z[1] >= ENVELOPE[1]
            && z[0] + z[2] <= ENVELOPE[0] + ENVELOPE[2]
            && z[1] + z[3] <= ENVELOPE[1] + ENVELOPE[3]
    }

    #[test]
    fn every_zone_is_inside_the_cockpit_envelope() {
        for z in ZONES {
            assert!(inside(z), "{z:?}");
        }
        const { assert!(BOOST_X - BOOST_D >= ENVELOPE[0]) };
        const { assert!(SCALE_Y + 12.0 <= ENVELOPE[1] + ENVELOPE[3]) };
    }

    #[test]
    fn the_gear_cell_is_150_by_210_on_the_anchor() {
        let w = GEAR_PITCH * 5.0;
        let h = GEAR_PITCH * 7.0;
        assert_eq!((w, h), (150.0, 210.0));
        // Centred on X 1920 (local 0).
        let mid = (gear_lens(0, 0).x + gear_lens(0, 4).x) * 0.5;
        assert!(mid.abs() < 1e-3, "{mid}");
        const { assert!(GEAR_D >= 24.0, "gear dots at least 24 px") };
    }

    #[test]
    fn the_speed_cells_and_the_bar_fit() {
        // Three lit characters at 14 px: 5 dice each, inside the package.
        let pkg = rect(SPEED_PACKAGE);
        assert!(die(1, 0, 0).x - DIE * 0.5 > pkg.min.x && die(3, 6, 4).x + DIE * 0.5 < pkg.max.x);
        assert!(die(3, 6, 4).y + DIE * 0.5 < pkg.max.y && die(0, 0, 0).y - DIE * 0.5 > pkg.min.y);
        // 64 columns × 18 px = 1,152 px, inside the strip and the envelope.
        let span = BAR_PITCH * BAR_COLS as f32;
        assert_eq!(span, 1152.0);
        let strip = rect(BAR_STRIP);
        assert!(bar_x(0) - BAR_D * 0.5 > strip.min.x && bar_x(BAR_COLS - 1) + BAR_D * 0.5 < strip.max.x);
    }

    #[test]
    fn zones_do_not_overlap() {
        let r = |z| rect(z);
        let pairs = [
            (GEAR_MODULE, SPEED_PACKAGE),
            (GEAR_MODULE, BAR_STRIP),
            (SPEED_PACKAGE, LOGO_ZONE),
        ];
        for (a, b) in pairs {
            let (a, b) = (r(a), r(b));
            let apart = a.max.x <= b.min.x || b.max.x <= a.min.x || a.max.y <= b.min.y || b.max.y <= a.min.y;
            assert!(apart, "{a:?} {b:?}");
        }
        // The dyno's right edge clears the gear module, and its crown stays inside the envelope.
        assert!(dyno_dot(BAR_COLS - 1, 0.0).x + DYNO_DOT_R < GEAR_MODULE[0]);
        assert!(dyno_dot(0, DYNO_ROWS as f32 + 2.0).y - DYNO_DOT_R > ENVELOPE[1]);
    }

    #[test]
    fn the_limiter_strobe_is_one_small_element_inside_the_bar() {
        // RL13: at most 42 px on its longest side; here two lenses at the bar's end (32 x 14).
        const { assert!(LIMITER_COLS >= 1 && LIMITER_COLS <= 4) };
        let w = BAR_PITCH * (LIMITER_COLS - 1) as f32 + BAR_D;
        assert!(BAR_D <= 42.0 && w <= 42.0, "{w}");
        assert!(bar_x(BAR_COLS - LIMITER_COLS) > rect(BAR_STRIP).min.x);
    }
}
