//! Wide digits in Gran Turismo 7's manner for its three dashes: speed and gear in one face, drawn as
//! strokes of one width. No font we ship has them: a wide 4 that is open at the top, a 2 with a
//! slanted middle, a 1 without a foot.
//!
//! The proportions are measured on Polyphony's own stills (`gt7_cockpit_pro/research/references`,
//! `ref_01` and `ref_04`, at eight times their size): a digit is 1.28 times as wide as it is high, its
//! stroke 0.155 to 0.165 of the height, its outer corners 0.18, and two digits of the speed stand
//! 0.28 heights apart. The 1 is narrow and keeps to the right of its cell. The game leaves the rest
//! of that cell empty, so 118 reads 1 18 there; here only the last digit has a whole cell. The speed
//! on the stills shows the 1, 2, 4 and 8. The 0, 3, 5, 6 and 9 follow the game's lap clock (`ref_05`,
//! 2'48.633 and 0:09.500, a lighter cut): its 6 and 9 are open by 0.21 to 0.23 heights, which keeps
//! them from reading as an 8 at a glance.
//!
//! Every length below is in heights of the digit; `x` runs from the left edge of its cell, `y` from
//! its top.
use core::f32::consts::{PI, TAU};
use fh6_kit::{vec2, Cap, Color, Painter, Rect, Shape, Vec2};

/// Width of a digit.
pub const WIDTH: f32 = 1.28;
/// The air between two digits of a number.
const AIR: f32 = 0.28;
/// Stroke of the speed, and of the gear, which GT7 draws a little heavier.
pub const SPEED_STROKE: f32 = 0.155;
/// See [`SPEED_STROKE`].
pub const GEAR_STROKE: f32 = 0.165;
/// Width of the 1: its stem and the flag to the left of it.
const ONE_WIDTH: f32 = 0.37;
/// Air between the 1 and the 0 of the tenth gear.
const TEN_AIR: f32 = 0.24;
/// Radius of an outer corner.
const CORNER: f32 = 0.18;
/// How far a stroke that ends on an edge of the digit runs past it: the digit's box cuts it square.
const OVER: f32 = 0.3;
/// Points of a rounded corner.
const ARC: usize = 7;
/// Corners of the longest stroke, its two ends included, and the points they become at most.
const CORNERS: usize = 8;
const MAX: usize = CORNERS * ARC;

/// A corner of a stroke's centre line: where it lies and how round it is.
type Corner = (f32, f32, f32);

/// How to draw a figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WideStyle {
    /// Height in local units.
    pub cap: f32,
    /// Stroke in heights ([`SPEED_STROKE`], [`GEAR_STROKE`]).
    pub stroke: f32,
    /// How much every stroke is wider on each side (local units): the edge round a figure.
    pub grow: f32,
    /// Colour.
    pub color: Color,
}

/// The room any number of `cells` digits needs, in heights.
#[must_use]
pub fn number_width(cells: u8) -> f32 {
    f32::from(cells.max(1) - 1) * (WIDTH + AIR) + WIDTH
}

/// The width of `label` (a gear: `R`, `N`, `1` to `10`) in heights, `None` for any other text.
#[must_use]
pub fn label_width(label: &str) -> Option<f32> {
    match label {
        "10" => Some(ONE_WIDTH + TEN_AIR + WIDTH),
        "R" | "N" | "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => Some(WIDTH),
        _ => None,
    }
}

/// Draws a gear's label with its top left corner at `at`. A 1 stands in the middle of the width of
/// the other gears.
pub fn label(p: &mut Painter<'_>, at: Vec2, label: &str, style: &WideStyle) {
    if label == "10" {
        glyph(p, at + vec2((ONE_WIDTH - WIDTH) * style.cap, 0.0), '1', style);
        glyph(p, at + vec2((ONE_WIDTH + TEN_AIR) * style.cap, 0.0), '0', style);
    } else if let Some(c) = label.chars().next() {
        let shift = if c == '1' { (ONE_WIDTH - WIDTH) * 0.5 } else { 0.0 };
        glyph(p, at + vec2(shift * style.cap, 0.0), c, style);
    }
}

/// Draws the whole number `value` with at most `cells` digits, its top right corner at `at`. The
/// last digit has a whole cell, so counting moves nothing; a 1 before it takes only its own width.
pub fn number(p: &mut Painter<'_>, at: Vec2, value: i64, cells: u8, style: &WideStyle) {
    let mut left = value.unsigned_abs();
    let mut right = 0.0;
    for i in 0..cells.max(1) {
        let digit = (left % 10) as u8;
        glyph(
            p,
            at - vec2((right + WIDTH) * style.cap, 0.0),
            char::from(b'0' + digit),
            style,
        );
        right += AIR + if digit == 1 && i > 0 { ONE_WIDTH } else { WIDTH };
        left /= 10;
        if left == 0 {
            break;
        }
    }
}

/// Draws one character with its top left corner at `at`.
fn glyph(p: &mut Painter<'_>, at: Vec2, c: char, style: &WideStyle) {
    let WideStyle {
        cap,
        stroke: s,
        grow,
        color,
    } = *style;
    if !(cap.is_finite() && cap > 0.0) {
        return;
    }
    // The centre lines at the left, right, top and bottom of the digit, their corner, and the notch
    // at the waist of a 3 and an 8.
    let (l, r, t, b) = (s * 0.5, WIDTH - s * 0.5, s * 0.5, 1.0 - s * 0.5);
    let k = (CORNER - s * 0.5).max(0.0);
    let q = k * 0.55;
    let o = OVER;
    p.scoped(|p| {
        p.clip(Rect::from_points(at, at + vec2(WIDTH, 1.0) * cap).expand(grow), 0.0);
        let mut pen = Pen {
            p,
            at,
            cap,
            width: s * cap + 2.0 * grow,
            grow,
            color,
        };
        match c {
            '0' => pen.closed(&[(l, t, k), (r, t, k), (r, b, k), (l, b, k)]),
            '1' => {
                pen.open(
                    &[(WIDTH - ONE_WIDTH, t, 0.0), (r, t, k), (r, 1.0 + o, 0.0)],
                    true,
                    false,
                );
            }
            '2' => pen.open(
                &[
                    (l, 0.30, 0.0),
                    (l, t, k),
                    (r, t, k),
                    (r, 0.392, k),
                    (l, 0.608, k),
                    (l, b, 0.0),
                    (WIDTH + o, b, 0.0),
                ],
                true,
                false,
            ),
            '3' => {
                let upper = r - 0.03;
                pen.open(
                    &[
                        (l, 0.28, 0.0),
                        (l, t, k),
                        (upper, t, k),
                        (upper, 0.5, q),
                        (0.34, 0.5, 0.0),
                    ],
                    true,
                    true,
                );
                pen.open(
                    &[(r - 0.20, 0.5, 0.0), (r, 0.5, q), (r, b, k), (l, b, k), (l, 0.72, 0.0)],
                    false,
                    true,
                );
            }
            '4' => {
                pen.open(
                    &[(0.677, -0.12, 0.0), (l + 0.02, 0.545, q), (r, 0.545, 0.0)],
                    false,
                    false,
                );
                pen.open(&[(r, -o, 0.0), (r, 1.0 + o, 0.0)], false, false);
            }
            '5' => pen.open(
                &[
                    (WIDTH + o, t, 0.0),
                    (l, t, 0.0),
                    (l, 0.43, 0.0),
                    (r, 0.43, k),
                    (r, b, k),
                    (l, b, k),
                    (l, 0.72, 0.0),
                ],
                false,
                true,
            ),
            '6' => pen.open(
                &[
                    (r, 0.24, 0.0),
                    (r, t, k),
                    (l, t, k),
                    (l, b, k),
                    (r, b, k),
                    (r, 0.50, k),
                    (l, 0.50, 0.0),
                ],
                true,
                false,
            ),
            '7' => pen.open(
                &[(-o, t, 0.0), (r, t, k), (r, 0.24, 0.10), (0.46, 1.16, 0.0)],
                false,
                false,
            ),
            '8' => {
                pen.closed(&[
                    (l + 0.03, t, k),
                    (r - 0.03, t, k),
                    (r - 0.03, 0.5, q),
                    (l + 0.03, 0.5, q),
                ]);
                pen.closed(&[(l, 0.5, q), (r, 0.5, q), (r, b, k), (l, b, k)]);
            }
            '9' => pen.open(
                &[
                    (l, 0.76, 0.0),
                    (l, b, k),
                    (r, b, k),
                    (r, t, k),
                    (l, t, k),
                    (l, 0.50, k),
                    (r, 0.50, 0.0),
                ],
                true,
                false,
            ),
            'N' => {
                pen.open(&[(l, -o, 0.0), (l, 1.0 + o, 0.0)], false, false);
                pen.open(&[(r, -o, 0.0), (r, 1.0 + o, 0.0)], false, false);
                // From corner to corner, past both ends.
                let (x, y) = ((r - l) * o, o);
                pen.open(&[(l - x, -y, 0.0), (r + x, 1.0 + y, 0.0)], false, false);
            }
            'R' => {
                pen.open(
                    &[(l, 1.0 + o, 0.0), (l, t, k), (r, t, k), (r, 0.60, k), (l, 0.60, 0.0)],
                    false,
                    false,
                );
                pen.open(&[(0.66, 0.60, 0.0), (r + 0.09, 1.12, 0.0)], false, false);
            }
            _ => {}
        }
    });
}

/// Lays strokes of one width and colour on a digit's cell.
struct Pen<'a, 'p> {
    p: &'a mut Painter<'p>,
    at: Vec2,
    cap: f32,
    width: f32,
    grow: f32,
    color: Color,
}

impl Pen<'_, '_> {
    fn closed(&mut self, corners: &[Corner]) {
        self.lay(corners, true);
    }

    /// A stroke from the first corner to the last. `from` and `to` cut that end square where it
    /// lies; an end that is not cut runs into another stroke or past the digit's box.
    fn open(&mut self, corners: &[Corner], from: bool, to: bool) {
        // The round end of the line stops half a stroke short of the cut and a flat piece of the
        // same width covers it.
        let half = (self.width * 0.5 - self.grow) / self.cap;
        let n = corners.len();
        let mut line = [(0.0, 0.0, 0.0); CORNERS];
        if n < 2 || n > line.len() {
            return;
        }
        line[..n].copy_from_slice(corners);
        for (cut, end, next) in [(from, 0, 1), (to, n - 1, n - 2)] {
            if !cut {
                continue;
            }
            let (e, i) = (corners[end], corners[next]);
            let (dx, dy) = (i.0 - e.0, i.1 - e.1);
            let len = (dx * dx + dy * dy).sqrt().max(1e-6);
            let (ux, uy) = (dx / len, dy / len);
            let inner = (e.0 + ux * half, e.1 + uy * half);
            line[end] = (inner.0, inner.1, 0.0);
            let grown = self.grow / self.cap;
            let tip = self.place(e.0 - ux * grown, e.1 - uy * grown);
            let back = self.place(inner.0 + ux * half * 0.5, inner.1 + uy * half * 0.5);
            self.p.fill(
                &Shape::Line {
                    a: tip,
                    b: back,
                    width_a: self.width,
                    width_b: self.width,
                    cap: Cap::Butt,
                },
                self.color,
            );
        }
        self.lay(&line[..n], false);
    }

    fn place(&self, x: f32, y: f32) -> Vec2 {
        self.at + vec2(x, y) * self.cap
    }

    /// Fills the polyline through `corners`, each rounded by its radius.
    fn lay(&mut self, corners: &[Corner], closed: bool) {
        let mut points = [Vec2::ZERO; MAX];
        let mut n = 0;
        let mut push = |v: Vec2| {
            if n < MAX {
                points[n] = v;
                n += 1;
            }
        };
        let last = corners.len().saturating_sub(1);
        for (i, &(x, y, radius)) in corners.iter().enumerate() {
            let end = !closed && (i == 0 || i == last);
            if end || radius <= 0.0 {
                push(self.place(x, y));
                continue;
            }
            let before = corners[if i == 0 { last } else { i - 1 }];
            let after = corners[if i == last { 0 } else { i + 1 }];
            for v in arc((x, y), (before.0, before.1), (after.0, after.1), radius) {
                push(self.place(v.0, v.1));
            }
        }
        self.p.fill(
            &Shape::Polyline {
                points: &points[..n],
                width: self.width,
                closed,
            },
            self.color,
        );
    }
}

/// The points of the arc that rounds the corner at `c` between the straight lines from `a` and to
/// `b`. Its radius shrinks where a line is too short for it.
fn arc(c: (f32, f32), a: (f32, f32), b: (f32, f32), radius: f32) -> [(f32, f32); ARC] {
    let unit = |to: (f32, f32)| {
        let (dx, dy) = (to.0 - c.0, to.1 - c.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        ((dx / len, dy / len), len)
    };
    let ((ua, la), (ub, lb)) = (unit(a), unit(b));
    let half = (0.5 * (ua.0 * ub.0 + ua.1 * ub.1).clamp(-1.0, 1.0).acos()).clamp(0.05, PI * 0.5 - 0.01);
    let t = (radius / half.tan()).min(la * 0.5).min(lb * 0.5);
    let r = t * half.tan();
    // The centre lies on the corner's bisector.
    let mid = (ua.0 + ub.0, ua.1 + ub.1);
    let len = (mid.0 * mid.0 + mid.1 * mid.1).sqrt().max(1e-6);
    let reach = (t * t + r * r).sqrt();
    let o = (c.0 + mid.0 / len * reach, c.1 + mid.1 / len * reach);
    let from = (c.1 + ua.1 * t - o.1).atan2(c.0 + ua.0 * t - o.0);
    let to = (c.1 + ub.1 * t - o.1).atan2(c.0 + ub.0 * t - o.0);
    let turn = (to - from + PI).rem_euclid(TAU) - PI;
    core::array::from_fn(|k| {
        let angle = from + turn * k as f32 / (ARC - 1) as f32;
        (o.0 + r * angle.cos(), o.1 + r * angle.sin())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rounded_corner_starts_and_ends_on_its_two_lines() {
        // A right angle at the top left: from below, round, to the right.
        let v = arc((0.0, 0.0), (0.0, 1.0), (1.0, 0.0), 0.2);
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        assert!(near(v[0], (0.0, 0.2)) && near(v[ARC - 1], (0.2, 0.0)), "{v:?}");
        // Every point keeps the radius from the arc's centre, on the corner's side of it.
        for (x, y) in v {
            let d = ((x - 0.2).powi(2) + (y - 0.2).powi(2)).sqrt();
            assert!((d - 0.2).abs() < 1e-3 && x <= 0.2 + 1e-3 && y <= 0.2 + 1e-3);
        }
        // A line shorter than the radius asks for takes a smaller one.
        let short = arc((0.0, 0.0), (0.0, 0.2), (1.0, 0.0), 0.5);
        assert!(near(short[0], (0.0, 0.1)), "{short:?}");
    }

    #[test]
    fn every_gear_has_its_strokes_and_other_text_has_none() {
        for raw in 0..=11u8 {
            let label = fh6_kit::Gear::from_raw(raw).label();
            assert!(label_width(label).is_some(), "gear {label:?}");
        }
        assert_eq!(label_width("P"), None);
        assert!(label_width("10") > label_width("4"));
    }

    #[test]
    fn neighbours_in_a_number_never_touch() {
        const { assert!(AIR > SPEED_STROKE) };
        const { assert!(ONE_WIDTH < WIDTH && CORNER * 2.0 < 1.0) };
        assert!((number_width(3) - 4.4).abs() < 1e-3, "{}", number_width(3));
    }
}
