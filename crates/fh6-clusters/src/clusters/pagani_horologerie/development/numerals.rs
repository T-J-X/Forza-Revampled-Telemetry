//! The dials' printed figures: the Utopia's own slim stencil type, whose 0 and 8 are cut at the top and
//! the foot and whose 4 stands in two pieces (`RESEARCH.md`, traced off a speedometer photographed at
//! 5x and turned square). No font of the pack is this narrow or carries the cuts, so its strokes are
//! here, in units of the figure's height: x right, y down from its top left corner.
use core::fmt::Write as _;
use fh6_kit::{vec2, Color, Painter, Shape, StackStr, Vec2};

/// A point of a stroke's middle line.
type Point = [f32; 2];

/// A digit: its width, and its strokes.
struct Digit {
    width: f32,
    strokes: &'static [&'static [Point]],
}

/// The strokes' width. The car's is about 0.09; ours is heavier so it holds at a glance.
const STROKE: f32 = 0.115;
/// The space between two digits.
const GAP: f32 = 0.07;
/// A round digit's width, and the 1's.
const WIDE: f32 = 0.30;
const SLIM: f32 = 0.19;
/// The middle lines' left, right, top and foot.
const L: f32 = STROKE / 2.0;
const R: f32 = WIDE - L;
const T: f32 = L;
const B: f32 = 1.0 - L;
/// Where a cut stroke of the 0 and the 8 ends, beside the middle.
const CUT: f32 = 0.078;
/// The most points a stroke has.
const MOST_POINTS: usize = 17;
/// Under this cap height (screen px) the figures are left out: they would run into grey bars.
const MIN_CAP_PX: f32 = 6.0;

/// A stroke turned left to right in a round digit's box, and with `turn` upside down as well.
const fn flipped<const N: usize>(mut p: [Point; N], turn: bool) -> [Point; N] {
    let mut i = 0;
    while i < N {
        p[i][0] = WIDE - p[i][0];
        if turn {
            p[i][1] = 1.0 - p[i][1];
        }
        i += 1;
    }
    p
}

const ZERO: [Point; 6] = [[CUT, T], [0.062, 0.09], [L, 0.15], [L, 0.85], [0.062, 0.91], [CUT, B]];
const EIGHT: [Point; 11] = [
    [CUT, T],
    [0.062, 0.09],
    [L, 0.15],
    [L, 0.36],
    [0.07, 0.425],
    [0.083, 0.47],
    [0.07, 0.515],
    [L, 0.58],
    [L, 0.85],
    [0.062, 0.91],
    [CUT, B],
];
const SIX: [Point; 14] = [
    [R, 0.31],
    [R, 0.15],
    [0.222, 0.078],
    [0.15, T],
    [CUT, 0.078],
    [L, 0.15],
    [L, 0.85],
    [CUT, 0.922],
    [0.15, B],
    [0.222, 0.922],
    [R, 0.85],
    [R, 0.50],
    [0.235, 0.455],
    [0.175, 0.435],
];
const ZERO_R: [Point; 6] = flipped(ZERO, false);
const EIGHT_R: [Point; 11] = flipped(EIGHT, false);
const NINE: [Point; 14] = flipped(SIX, true);

static DIGITS: [Digit; 10] = [
    Digit {
        width: WIDE,
        strokes: &[&ZERO, &ZERO_R],
    },
    Digit {
        width: SLIM,
        strokes: &[&[[0.05, 0.12], [SLIM - L, 0.07], [SLIM - L, B]]],
    },
    Digit {
        width: WIDE,
        strokes: &[&[
            [L, 0.29],
            [L, 0.15],
            [CUT, 0.078],
            [0.15, T],
            [0.222, 0.078],
            [R, 0.15],
            [R, 0.31],
            [0.222, 0.42],
            [0.10, 0.66],
            [0.065, 0.77],
            [L, 0.86],
            [L, B],
            [R + 0.02, B],
        ]],
    },
    Digit {
        width: WIDE,
        strokes: &[&[
            [L, 0.26],
            [L, 0.15],
            [CUT, 0.078],
            [0.15, T],
            [0.222, 0.078],
            [R, 0.15],
            [R, 0.38],
            [0.222, 0.45],
            [0.16, 0.48],
            [0.222, 0.51],
            [R, 0.58],
            [R, 0.85],
            [0.222, 0.922],
            [0.15, B],
            [CUT, 0.922],
            [L, 0.85],
            [L, 0.74],
        ]],
    },
    Digit {
        width: 0.31,
        strokes: &[
            &[[0.205, T], [0.062, 0.70], [0.062, 0.755], [0.255, 0.755]],
            &[[0.215, 0.40], [0.215, B]],
        ],
    },
    Digit {
        width: WIDE,
        strokes: &[&[
            [R, T],
            [L + 0.01, T],
            [L + 0.006, 0.42],
            [0.09, 0.395],
            [0.16, 0.385],
            [0.222, 0.415],
            [R, 0.49],
            [R, 0.85],
            [0.222, 0.922],
            [0.15, B],
            [CUT, 0.922],
            [L, 0.85],
            [L, 0.74],
        ]],
    },
    Digit {
        width: WIDE,
        strokes: &[&SIX],
    },
    Digit {
        width: WIDE,
        strokes: &[&[[0.04, T], [R, T], [R, 0.13], [0.205, 0.42], [0.145, 0.72], [0.13, B]]],
    },
    Digit {
        width: WIDE,
        strokes: &[&EIGHT, &EIGHT_R],
    },
    Digit {
        width: WIDE,
        strokes: &[&NINE],
    },
];

/// The digits of `text`, in order.
fn digits(text: &str) -> impl Iterator<Item = &'static Digit> + '_ {
    text.bytes()
        .filter_map(|b| DIGITS.get(usize::from(b.wrapping_sub(b'0'))))
}

/// The width `text` takes, in units of its height.
fn width(text: &str) -> f32 {
    (digits(text).map(|d| d.width + GAP).sum::<f32>() - GAP).max(0.0)
}

/// Prints `value` upright and centred on `c`, `cap` px high.
pub fn print(p: &mut Painter<'_>, c: Vec2, value: u32, cap: f32, ink: Color) {
    if cap < MIN_CAP_PX * p.device_px() {
        return;
    }
    let mut text: StackStr<10> = StackStr::default();
    if write!(text, "{value}").is_err() {
        return;
    }
    let mut left = -width(text.as_str()) / 2.0;
    let mut points = [Vec2::ZERO; MOST_POINTS];
    for digit in digits(text.as_str()) {
        for stroke in digit.strokes {
            for (to, [x, y]) in points.iter_mut().zip(*stroke) {
                *to = c + vec2(left + x, y - 0.5) * cap;
            }
            let points = points.get(..stroke.len()).unwrap_or(&points);
            let width = STROKE * cap;
            p.fill(
                &Shape::Polyline {
                    points,
                    width,
                    closed: false,
                },
                ink,
            );
        }
        left += digit.width + GAP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_digit_stands_in_its_box() {
        for (n, d) in DIGITS.iter().enumerate() {
            let points: Vec<&Point> = d.strokes.iter().flat_map(|s| s.iter()).collect();
            assert!(d.strokes.iter().all(|s| (2..=MOST_POINTS).contains(&s.len())), "{n}");
            let (mut top, mut foot) = (1.0_f32, 0.0_f32);
            for [x, y] in points {
                assert!(*x >= L - 0.02 && *x <= d.width - L + 0.0201, "{n}: x {x}");
                (top, foot) = (top.min(*y), foot.max(*y));
            }
            assert!(
                (top - T).abs() < 0.013 && (foot - B).abs() < 1e-6,
                "{n}: {top} to {foot}"
            );
        }
    }

    /// The photograph's own widths against the figure's height, measured on the plane of the dial.
    #[test]
    fn the_figures_are_as_narrow_as_the_cars() {
        for (text, on_the_car) in [
            ("170", 0.89),
            ("200", 1.08),
            ("230", 1.05),
            ("140", 0.97),
            ("350", 0.99),
        ] {
            let w = width(text);
            assert!((w - on_the_car).abs() < 0.07, "{text}: {w} against {on_the_car}");
        }
        assert_eq!(width(""), 0.0);
    }

    #[test]
    fn the_zero_is_cut_at_the_top_and_the_foot() {
        let [left, right] = DIGITS[0].strokes else {
            panic!("two strokes")
        };
        for (a, b) in [(left[0], right[0]), (left[5], right[5])] {
            let open = b[0] - a[0] - STROKE;
            assert!((0.02..0.08).contains(&open), "{open}");
        }
    }
}
