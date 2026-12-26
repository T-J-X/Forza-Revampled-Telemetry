//! The dash's own 5 × 7 dot bitmaps (no font, no licence): the gear, the speed digits and the
//! shy DRIVE word. Each row is five bits, the leftmost dot in bit 4. The forms of 1, 3 and 5 are
//! the ones the board's cold reads settled (spec.md, board round 6).

/// One 5 × 7 character: seven rows of five dots, bit 4 is the left column.
pub(super) type Glyph = [u8; 7];

/// Columns of a cell.
pub(super) const COLS: usize = 5;
/// Rows of a cell.
pub(super) const ROWS: usize = 7;

/// A blank cell.
pub(super) const BLANK: Glyph = [0; 7];

/// Digits 0 to 9.
const DIGITS: [Glyph; 10] = [
    [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
    // Flag foot and a full five-dot base, so "118" never reads as "18" (board r6).
    [0b00100, 0b01100, 0b10100, 0b00100, 0b00100, 0b00100, 0b11111],
    [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
    // The round-top 3 (board r6), not the HP flat top that read as 5 or 6.
    [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
    [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
    // Open lower left, so it cannot be taken for 6 (board r6).
    [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b00001, 0b11110],
    [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
    [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
    [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
    [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
];

/// Neutral: the diagonal steps one dot a row, so it never reads as 0 or 4.
const N: Glyph = [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001];
/// Reverse.
const R: Glyph = [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001];
/// Gear 10 in one cell, as period 5 × 7 parts set it: a one-column 1 and a three-column 0.
const TEN: Glyph = [0b10111, 0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b10111];
const A: Glyph = [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001];
const W: Glyph = [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010];
const D: Glyph = [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100];
const F: Glyph = [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000];

/// Digit `d` (0..=9); anything else is blank.
#[must_use]
pub(super) fn digit(d: u32) -> Glyph {
    DIGITS.get(d as usize).copied().unwrap_or(BLANK)
}

/// The gear cell's character.
#[must_use]
pub(super) fn gear(g: fh6_kit::Gear) -> Glyph {
    match g {
        fh6_kit::Gear::Reverse => R,
        fh6_kit::Gear::Neutral => N,
        fh6_kit::Gear::Forward(10..) => TEN,
        fh6_kit::Gear::Forward(n) => digit(u32::from(n)),
    }
}

/// The drivetrain word (Forza `DrivetrainType`: 0 front, 1 rear, 2 all), or `None` for any
/// other value.
#[must_use]
pub(super) fn drive_word(drivetrain: i32) -> Option<[Glyph; 3]> {
    match drivetrain {
        0 => Some([F, W, D]),
        1 => Some([R, W, D]),
        2 => Some([A, W, D]),
        _ => None,
    }
}

/// True when dot (`row`, `col`) of `g` is lit.
#[must_use]
pub(super) fn lit(g: &Glyph, row: usize, col: usize) -> bool {
    row < ROWS && col < COLS && g[row] & (1 << (COLS - 1 - col)) != 0
}

/// The speed's three right-hand characters (the package's first character stays blank), with
/// leading zeros blank and 0 shown as one digit.
#[must_use]
pub(super) fn speed_cells(speed: i64) -> [Glyph; 3] {
    let v = speed.clamp(0, 999) as u32;
    let hundreds = v / 100;
    let tens = (v / 10) % 10;
    let ones = v % 10;
    [
        if v >= 100 { digit(hundreds) } else { BLANK },
        if v >= 10 { digit(tens) } else { BLANK },
        digit(ones),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Gear;

    fn count(g: &Glyph) -> u32 {
        g.iter().map(|r| r.count_ones()).sum()
    }

    #[test]
    fn every_glyph_fits_five_columns() {
        for g in DIGITS.iter().chain([N, R, TEN, A, W, D, F].iter()) {
            assert!(g.iter().all(|r| *r < 32), "{g:?}");
            assert!(count(g) > 0);
        }
    }

    #[test]
    fn the_cold_read_forms_are_kept() {
        assert_eq!(digit(1)[6], 0b11111, "1 has its full base");
        assert_eq!(digit(3)[0], 0b01110, "3 has the round top");
        assert_eq!(digit(5)[4] & 0b10000, 0, "5 is open lower left");
    }

    #[test]
    fn gears_map_to_their_cells() {
        assert_eq!(gear(Gear::Reverse), R);
        assert_eq!(gear(Gear::Neutral), N);
        assert_eq!(gear(Gear::Forward(4)), digit(4));
        assert_eq!(gear(Gear::Forward(10)), TEN);
        assert_ne!(gear(Gear::Forward(10)), gear(Gear::Forward(1)));
    }

    #[test]
    fn speed_cells_blank_leading_zeros() {
        assert_eq!(speed_cells(0), [BLANK, BLANK, digit(0)]);
        assert_eq!(speed_cells(7), [BLANK, BLANK, digit(7)]);
        assert_eq!(speed_cells(118), [digit(1), digit(1), digit(8)]);
        assert_eq!(speed_cells(1500), [digit(9), digit(9), digit(9)]);
        assert_eq!(speed_cells(-3), [BLANK, BLANK, digit(0)]);
    }

    #[test]
    fn drive_words() {
        assert_eq!(drive_word(2), Some([A, W, D]));
        assert_eq!(drive_word(7), None);
        assert!(lit(&A, 3, 0) && !lit(&A, 0, 0) && !lit(&A, 9, 9));
    }
}
