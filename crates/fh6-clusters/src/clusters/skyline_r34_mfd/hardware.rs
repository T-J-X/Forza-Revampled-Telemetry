//! The dash's bodies: the hood, the aluminium panel with its two wells, the lamp bay, the display's
//! housing, the screws and the needles' caps.
//!
//! They are one 3D scene (`tools/asset-forge/src/recipes/skyline_r34_mfd/scene.rs`), whose plates are
//! still to be rendered. Until a plate is there, and wherever its file is missing, a part is drawn
//! here as a plain shape on the same outline: nothing here copies light on metal.
use super::dials::{R, SPEEDO, TACH};
use super::model::{self, cap_luma};
use super::Look;
use fh6_kit::{vec2, Cap, Color, Gradient, Painter, Rect, Shape, Stroke, Vec2};

/// The middle between the two dials, from which the panel's outlines are measured in R.
const MIDDLE: Vec2 = vec2(233.0, -40.0);

/// A needle's flat cap, and the screws in a face: how far out they sit and their radius, in R.
pub(super) const CAP: f32 = 0.13;
const SCREW: [f32; 2] = [0.29, 0.0375];

/// The display's housing and the front inside it (x, y, width, height).
pub(super) const COWL: Rect = Rect {
    min: vec2(-720.0, -180.0),
    max: vec2(-268.0, 86.0),
};
const FRONT: Rect = Rect {
    min: vec2(-712.0, -166.0),
    max: vec2(-276.0, 82.0),
};
/// The four keys on the ledge: the first one's corner, their size, and the step to the next.
const KEYS: Rect = Rect {
    min: vec2(-593.0, 57.0),
    max: vec2(-549.0, 79.0),
};
const KEY_STEP: f32 = 45.0;
/// Between the two pairs of keys sits a light sensor.
const PAIRS: f32 = 12.0;
/// The joystick, its radius, and the TV button.
const STICK: (Vec2, f32) = (vec2(-322.0, -4.0), 36.0);
pub(super) const TV: Vec2 = vec2(-356.0, -64.0);

/// The middle of key `i` (0 to 3).
#[must_use]
pub(super) fn key(i: usize) -> Vec2 {
    let pair = if i > 1 { PAIRS } else { 0.0 };
    KEYS.center() + vec2(i as f32 * KEY_STEP + pair, 0.0)
}

/// One piece of an outline, in shares of R from its centre, on from the last point.
enum Seg {
    Line([f32; 2]),
    Quad([[f32; 2]; 2]),
    Cubic([[f32; 2]; 3]),
    /// Along the circle round the centre.
    Round([f32; 2]),
}

/// The closed outline whose right half runs from `start` (on the middle line) along `segs`.
fn outline(centre: Vec2, start: [f32; 2], segs: &[Seg]) -> Vec<Vec2> {
    let mut right = vec![Vec2::new(start[0], start[1])];
    let v = |q: &[f32; 2]| Vec2::new(q[0], q[1]);
    for seg in segs {
        let from = right.last().copied().unwrap_or(Vec2::ZERO);
        match seg {
            Seg::Line(to) => right.push(v(to)),
            Seg::Quad([a, to]) => right.extend((1..=3).map(|k| {
                let t = k as f32 / 3.0;
                from.lerp(v(a), t).lerp(v(a).lerp(v(to), t), t)
            })),
            Seg::Cubic([a, b, to]) => right.extend((1..=6).map(|k| {
                let t = k as f32 / 6.0;
                let (p, q, r) = (from.lerp(v(a), t), v(a).lerp(v(b), t), v(b).lerp(v(to), t));
                p.lerp(q, t).lerp(q.lerp(r, t), t)
            })),
            Seg::Round(to) => {
                let (a0, a1) = (from.y.atan2(from.x), v(to).y.atan2(v(to).x));
                right.extend((1..=8).map(|k| Vec2::polar(Vec2::ZERO, from.length(), a0 + (a1 - a0) * k as f32 / 8.0)));
            }
        }
    }
    let left = right.iter().rev().map(|q| vec2(-q.x, q.y));
    let mut all: Vec<Vec2> = right.iter().copied().chain(left).map(|q| centre + q * R).collect();
    all.dedup_by(|a, b| (*a - *b).length() < 0.05);
    all
}

/// The cut in the rev counter's face behind which the gear stands, `inset` further in.
fn gear_cut(inset: f32) -> Vec<Vec2> {
    let (roof, half, tip, r) = (0.275 + inset, 0.27, [0.565 - 1.6 * inset, 0.655], 0.912 - inset);
    outline(
        TACH,
        [0.0, roof],
        &[
            Seg::Line([half - inset, roof]),
            Seg::Cubic([
                [half + 0.05 - inset, roof],
                [half + 0.06, roof + 0.05],
                [half + 0.085, roof + 0.09],
            ]),
            Seg::Line([tip[0] - 0.02, tip[1] - 0.045]),
            Seg::Cubic([
                [tip[0] + 0.012, tip[1]],
                [tip[0] - 0.004, tip[1] + 0.035],
                [tip[0] - 0.03, tip[1] + 0.06],
            ]),
            Seg::Quad([[0.5 - inset, tip[1] + 0.1], [0.44, (r * r - 0.44 * 0.44).sqrt()]]),
            Seg::Round([0.0, r]),
        ],
    )
}

/// The outlines of the bodies, traced once.
#[derive(Debug, Clone)]
pub(super) struct Bodies {
    /// The black shroud with its hood, the aluminium panel, and the lamp bay between the dials.
    case: Vec<Vec2>,
    panel: Vec<Vec2>,
    bay: Vec<Vec2>,
    /// The gear's cut, and the line of its amber frame just inside it.
    cut: Vec<Vec2>,
    pub frame: Vec<Vec2>,
    /// The frame of the speed window.
    window: Vec<Vec2>,
}

impl Bodies {
    pub(super) fn new() -> Self {
        use Seg::{Cubic, Line, Quad, Round};
        Self {
            case: outline(
                MIDDLE,
                [0.0, -1.345],
                &[
                    Cubic([[0.88, -1.345], [1.72, -1.215], [2.03, -0.95]]),
                    Cubic([[2.20, -0.74], [2.353, -0.42], [2.353, 0.10]]),
                    Cubic([[2.353, 0.60], [2.18, 0.955], [1.89, 1.10]]),
                    Quad([[1.82, 1.135], [1.70, 1.135]]),
                    Line([0.90, 1.135]),
                    Cubic([[0.62, 1.135], [0.46, 0.95], [0.0, 0.95]]),
                ],
            ),
            panel: outline(
                MIDDLE,
                [0.0, -0.855],
                &[
                    Line([0.46, -0.855]),
                    Cubic([[0.60, -0.86], [0.66, -0.985], [0.715, -1.09]]),
                    Quad([[0.745, -1.14], [0.80, -1.135]]),
                    Cubic([[1.35, -1.09], [1.70, -1.015], [1.95, -0.91]]),
                    Quad([[1.985, -0.895], [2.0, -0.86]]),
                    Cubic([[2.12, -0.62], [2.31, -0.30], [2.31, 0.10]]),
                    Cubic([[2.31, 0.55], [2.14, 0.90], [1.86, 1.05]]),
                    Quad([[1.80, 1.085], [1.70, 1.085]]),
                    Line([0.90, 1.085]),
                    Cubic([[0.62, 1.085], [0.46, 0.90], [0.0, 0.90]]),
                ],
            ),
            bay: outline(
                MIDDLE,
                [0.0, -1.146],
                &[
                    Cubic([[0.2875, -1.146], [0.575, -1.1375], [0.70, -1.12]]),
                    Cubic([[0.645, -0.975], [0.59, -0.872], [0.455, -0.867]]),
                    Line([0.0, -0.867]),
                ],
            ),
            cut: gear_cut(0.0),
            frame: gear_cut(0.014),
            window: outline(
                SPEEDO,
                [0.0, 0.475],
                &[
                    Line([0.385, 0.475]),
                    Cubic([[0.43, 0.475], [0.45, 0.50], [0.468, 0.53]]),
                    Line([0.572, 0.665]),
                    Cubic([[0.585, 0.695], [0.57, 0.72], [0.545, 0.745]]),
                    Quad([[0.49, 0.795], [0.42, (0.925_f32 * 0.925 - 0.42 * 0.42).sqrt()]]),
                    Round([0.0, 0.925]),
                ],
            ),
        }
    }

    /// The hood, the panel and the lamp bay.
    pub(super) fn draw_panel(&self, p: &mut Painter<'_>, tone: &Tone) {
        let fall = |top: f32, low: f32| Gradient::linear(vec2(0.0, MIDDLE.y + top * R), vec2(0.0, MIDDLE.y + low * R));
        p.fill(&Shape::Polygon { points: &self.case }, tone.black);
        p.fill(
            &Shape::Polygon { points: &self.panel },
            fall(-1.14, 1.09)
                .stop(0.0, tone.metal.intensity(0.2))
                .stop(0.38, tone.metal)
                .stop(1.0, tone.metal.intensity(0.25)),
        );
        p.fill(&Shape::Polygon { points: &self.bay }, tone.black);
    }

    /// A hole in the panel with its black wall, and the face at its foot.
    pub(super) fn draw_well(&self, p: &mut Painter<'_>, c: Vec2, look: &Look) {
        p.fill(&Shape::circle(c, R), Color::BLACK);
        p.fill(&Shape::circle(c, 0.97 * R), look.face);
    }

    /// The black glass behind the gear's cut.
    pub(super) fn draw_gear_glass(&self, p: &mut Painter<'_>, look: &Look) {
        p.fill(&Shape::Polygon { points: &self.cut }, look.glass);
    }

    /// The speed window: its pointed frame and the black glass `glass` in it.
    pub(super) fn draw_speed_window(&self, p: &mut Painter<'_>, glass: Rect, look: &Look, tone: &Tone) {
        p.fill(&Shape::Polygon { points: &self.window }, tone.moulding);
        p.fill(&Shape::round_rect(glass.expand(2.0), 4.0), Color::BLACK);
        p.fill(&Shape::round_rect(glass, 3.0), look.glass);
    }

    /// The two black screws beside a dial's middle.
    pub(super) fn draw_screws(&self, p: &mut Painter<'_>, c: Vec2, tone: &Tone) {
        for side in [-1.0, 1.0] {
            let at = c + vec2(side * SCREW[0] * R, 0.0);
            p.fill(&Shape::circle(at, SCREW[1] * R + 1.2), Color::BLACK);
            p.fill(&Shape::circle(at, SCREW[1] * R), tone.moulding);
        }
    }

    /// The flat black cap a needle turns on.
    pub(super) fn draw_cap(&self, p: &mut Painter<'_>, c: Vec2, tone: &Tone) {
        p.fill(&Shape::circle(c, CAP * R + 1.0), Color::BLACK);
        p.fill(&Shape::circle(c, CAP * R), tone.moulding);
    }

    /// The display's housing: the cowl, the front with the hole for `screen`, the ledge with its
    /// keys, the TV button and the joystick.
    pub(super) fn draw_display(&self, p: &mut Painter<'_>, screen: Rect, tone: &Tone) {
        p.fill(&Shape::round_rect(COWL, 44.0), tone.black);
        p.fill(&Shape::round_rect(FRONT, 36.0), tone.moulding);
        p.fill(&Shape::round_rect(screen.expand(10.0), 11.0), Color::BLACK);
        for i in 0..4 {
            let r = Rect::from_center_size(key(i), KEYS.max - KEYS.min);
            p.fill(&Shape::round_rect(r.expand(1.5), 3.0), Color::BLACK);
            p.fill(&Shape::round_rect(r, 2.0), tone.key);
        }
        p.fill(&Shape::circle(TV, 11.5), Color::BLACK);
        p.fill(&Shape::circle(TV, 9.8), tone.key);
        let (at, r) = STICK;
        p.fill(&Shape::circle(at, r + 2.0), Color::BLACK);
        p.stroke(&Shape::circle(at, 0.79 * r), tone.metal, Stroke::new(0.42 * r));
        for quarter in 0..4 {
            let a = (quarter as f32 * 90.0).to_radians();
            let slot = Shape::Line {
                a: Vec2::polar(at, 0.8 * r, a),
                b: Vec2::polar(at, 0.97 * r, a),
                width_a: 3.0,
                width_b: 3.0,
                cap: Cap::Butt,
            };
            p.fill(&slot, Color::BLACK);
        }
        p.fill(&Shape::circle(at, 0.32 * r), tone.key);
    }
}

/// The plain tones the bodies take while their plates are missing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tone {
    black: Color,
    moulding: Color,
    key: Color,
    metal: Color,
}

impl Tone {
    pub(super) fn new() -> Self {
        let c = |hex: &str| model::parse_hex(hex).unwrap_or(Color::BLACK);
        Self {
            black: c("#0B0B0D"),
            moulding: c("#17181B"),
            key: c("#24262A"),
            metal: cap_luma(c("#A3A4A6"), 0.16),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outlines_stay_on_the_boards_sizes() {
        let b = Bodies::new();
        let bounds = |points: &[Vec2]| {
            points
                .iter()
                .fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), q| {
                    (vec2(lo.x.min(q.x), lo.y.min(q.y)), vec2(hi.x.max(q.x), hi.y.max(q.y)))
                })
        };
        let near = |a: Vec2, b: Vec2| (a - b).length() < 1.0;
        let (lo, hi) = bounds(&b.case);
        assert!(
            near(lo, vec2(-254.1, -318.4)) && near(hi, vec2(720.1, 195.0)),
            "{lo:?} {hi:?}"
        );
        let (lo, hi) = bounds(&b.panel);
        assert!(
            near(lo, vec2(-245.2, -275.1)) && near(hi, vec2(711.2, 184.6)),
            "{lo:?} {hi:?}"
        );
        // The gear's cut keeps inside the face, and the amber line inside the cut.
        let far = |points: &[Vec2], c: Vec2| points.iter().map(|q| (*q - c).length()).fold(0.0, f32::max);
        assert!(far(&b.cut, TACH) < 0.92 * R);
        assert!(far(&b.frame, TACH) < far(&b.cut, TACH) - 2.0);
        assert!(far(&b.window, SPEEDO) < 0.93 * R);
        // No outline is long enough to slow the painter down.
        for points in [&b.case, &b.panel, &b.bay, &b.cut, &b.frame, &b.window] {
            assert!((8..=90).contains(&points.len()), "{} points", points.len());
        }
    }

    #[test]
    fn the_keys_stand_in_two_pairs() {
        assert_eq!(key(0), vec2(-571.0, 68.0));
        assert_eq!(key(1).x - key(0).x, KEY_STEP);
        assert_eq!(key(2).x - key(1).x, KEY_STEP + PAIRS);
    }
}
