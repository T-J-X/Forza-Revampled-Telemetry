//! The dial's scale: which figures it prints and where each stands, for any car. No painter in
//! here.
//!
//! Angles are degrees clockwise from 12 o'clock and radii are local px from the dial's centre, y
//! down. The figures stand upright, each pushed out along its own ray until its ink, stroke
//! included, touches one circle: that is how the real dial sets them, and why a 4 sits closer in
//! than a 1.
use fh6_kit::{vec2, Rect, Vec2};

/// Where 0 rpm stands: low on the right, so the scale's gap is at 3 o'clock as on the car.
pub(super) const START: f32 = 137.0;
/// How far the scale runs from there.
pub(super) const SWEEP: f32 = 271.0;
/// The longest scale (thousands of rpm).
const LONGEST: u32 = 30;
/// Room for the figures of the fullest scale, the car's own: 0 to 13.
const MOST_FIGURES: usize = 14;

/// The figures as text, so that drawing them allocates nothing.
const FIGURES: [&str; LONGEST as usize + 1] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30",
];

/// Michroma's advance widths of 0 to 9, in em.
const ADVANCE: [f32; 10] = [
    0.9512, 0.9512, 0.9512, 0.9512, 1.0, 0.9512, 0.9512, 0.9688, 0.9512, 0.9688,
];

/// The car's 4 is open at the top, Michroma's is closed: the open one's outline in the box of
/// Michroma's, x right and y down, both 0 to 1.
const OPEN_FOUR: [[f32; 2]; 14] = [
    [0.0, 0.0],
    [0.205, 0.0],
    [0.205, 0.49],
    [0.38, 0.49],
    [0.38, 0.19],
    [0.61, 0.19],
    [0.61, 0.49],
    [1.0, 0.49],
    [1.0, 0.735],
    [0.61, 0.735],
    [0.61, 1.0],
    [0.38, 1.0],
    [0.38, 0.735],
    [0.0, 0.735],
];
/// That box, in em: where it begins right of the pen, its width and its height over the baseline.
const FOUR_BOX: [f32; 3] = [0.063, 0.875, 0.75];

/// The outermost points of Michroma's 0 to 9, and of the open 4 (their convex hulls to 0.004 em),
/// in em from the pen, y up: the only points of a figure that can touch a circle round it.
const OUTLINE: [&[[f32; 2]]; 10] = [
    &[
        [0.063, 0.245],
        [0.094, 0.094],
        [0.174, 0.014],
        [0.315, -0.016],
        [0.636, -0.016],
        [0.777, 0.014],
        [0.857, 0.094],
        [0.889, 0.245],
        [0.889, 0.484],
        [0.869, 0.62],
        [0.821, 0.705],
        [0.739, 0.75],
        [0.614, 0.766],
        [0.337, 0.766],
        [0.212, 0.75],
        [0.13, 0.705],
        [0.082, 0.62],
        [0.063, 0.484],
    ],
    &[
        [0.18, 0.65],
        [0.189, 0.0],
        [0.845, 0.0],
        [0.845, 0.078],
        [0.583, 0.75],
        [0.482, 0.75],
    ],
    &[
        [0.081, 0.0],
        [0.863, 0.0],
        [0.893, 0.471],
        [0.893, 0.617],
        [0.865, 0.7],
        [0.791, 0.747],
        [0.656, 0.766],
        [0.324, 0.766],
        [0.186, 0.747],
        [0.11, 0.7],
        [0.081, 0.617],
    ],
    &[
        [0.064, 0.151],
        [0.089, 0.062],
        [0.161, 0.008],
        [0.295, -0.016],
        [0.656, -0.016],
        [0.791, 0.008],
        [0.862, 0.062],
        [0.887, 0.151],
        [0.887, 0.617],
        [0.858, 0.7],
        [0.782, 0.747],
        [0.644, 0.766],
        [0.308, 0.766],
        [0.169, 0.747],
        [0.093, 0.7],
        [0.064, 0.617],
    ],
    &[
        [0.063, 0.199],
        [0.396, 0.0],
        [0.597, 0.0],
        [0.938, 0.199],
        [0.938, 0.383],
        [0.597, 0.608],
        [0.242, 0.75],
        [0.063, 0.75],
    ],
    &[
        [0.086, 0.151],
        [0.111, 0.062],
        [0.183, 0.008],
        [0.317, -0.016],
        [0.658, -0.016],
        [0.792, 0.008],
        [0.864, 0.061],
        [0.889, 0.151],
        [0.889, 0.323],
        [0.855, 0.75],
        [0.099, 0.75],
    ],
    &[
        [0.076, 0.151],
        [0.101, 0.062],
        [0.172, 0.008],
        [0.307, -0.016],
        [0.667, -0.016],
        [0.802, 0.008],
        [0.873, 0.062],
        [0.898, 0.151],
        [0.898, 0.274],
        [0.881, 0.617],
        [0.856, 0.7],
        [0.786, 0.747],
        [0.653, 0.766],
        [0.319, 0.766],
        [0.18, 0.745],
        [0.104, 0.696],
        [0.076, 0.612],
    ],
    &[
        [0.063, 0.672],
        [0.219, 0.0],
        [0.344, 0.0],
        [0.906, 0.656],
        [0.906, 0.75],
        [0.063, 0.75],
    ],
    &[
        [0.064, 0.151],
        [0.089, 0.062],
        [0.161, 0.008],
        [0.295, -0.016],
        [0.656, -0.016],
        [0.791, 0.008],
        [0.862, 0.062],
        [0.887, 0.151],
        [0.887, 0.617],
        [0.858, 0.7],
        [0.782, 0.747],
        [0.644, 0.766],
        [0.308, 0.766],
        [0.169, 0.747],
        [0.093, 0.7],
        [0.064, 0.617],
    ],
    &[
        [0.077, 0.133],
        [0.102, 0.05],
        [0.173, 0.003],
        [0.308, -0.016],
        [0.644, -0.016],
        [0.782, 0.006],
        [0.858, 0.057],
        [0.887, 0.143],
        [0.887, 0.599],
        [0.862, 0.688],
        [0.791, 0.742],
        [0.656, 0.766],
        [0.295, 0.766],
        [0.161, 0.742],
        [0.089, 0.688],
        [0.064, 0.599],
    ],
];

/// The unit vector at `degrees` clockwise from 12 o'clock.
pub(super) fn ray(degrees: f32) -> Vec2 {
    let (s, c) = degrees.to_radians().sin_cos();
    vec2(s, -c)
}

/// How far the pen moves over `figures`, in em.
pub(super) fn advance(figures: &str) -> f32 {
    figures
        .bytes()
        .filter_map(|b| ADVANCE.get(usize::from(b.wrapping_sub(b'0'))))
        .sum()
}

/// The outline of an open 4 with its pen at `pen`, a stroke of `stroke` px laid round it.
pub(super) fn open_four(pen: Vec2, em: f32, stroke: f32) -> [Vec2; 14] {
    let [left, wide, high] = FOUR_BOX.map(|v| v * em);
    let from = pen + vec2(left - stroke * 0.5, -high - stroke * 0.5);
    OPEN_FOUR.map(|[u, v]| from + vec2(u * (wide + stroke), v * (high + stroke)))
}

/// The scale's end for a limiter: the next whole thousand at or above it, 1 to 30.
fn top_for(limiter_rpm: f32) -> u32 {
    let k = (limiter_rpm / 1000.0).ceil();
    if k.is_finite() {
        // Clamped to 1..=30 before the cast.
        k.clamp(1.0, LONGEST as f32) as u32
    } else {
        1
    }
}

/// Every outline point of the figure `q`, in em from the pen, y down.
fn outline(q: u32) -> impl Iterator<Item = Vec2> + Clone {
    let (tens, units) = ((q / 10 % 10) as usize, (q % 10) as usize);
    let (first, step) = if q >= 10 {
        (OUTLINE[tens], ADVANCE[tens])
    } else {
        (&[] as &[[f32; 2]], 0.0)
    };
    let second = OUTLINE[units].iter().map(move |p| vec2(p[0] + step, -p[1]));
    first.iter().map(|p| vec2(p[0], -p[1])).chain(second)
}

/// The box round the figure's ink, in em from the pen, y down.
fn ink_box(q: u32) -> Rect {
    let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for p in outline(q) {
        min = min.min(p);
        max = max.max(p);
    }
    Rect { min, max }
}

/// Where the pen starts (left end of the baseline) so that the ink of `q` is centred on the ray at
/// `degrees` and its outermost point lies on the circle `r`.
fn pen(q: u32, degrees: f32, em: f32, r: f32) -> Vec2 {
    let (dir, mid) = (ray(degrees), ink_box(q).center());
    let mut out = r;
    for p in outline(q) {
        let v = (p - mid) * em;
        let along = v.x * dir.x + v.y * dir.y;
        let across2 = v.x * v.x + v.y * v.y - along * along;
        out = out.min((r * r - across2).max(0.0).sqrt() - along);
    }
    dir * out - mid * em
}

/// The middle of a `size` px box on the ray at `degrees`, pushed out until its first corner lies on
/// the circle `r`: the place of a figure in a face whose outlines are not known here.
fn box_middle(size: Vec2, degrees: f32, r: f32) -> Vec2 {
    let dir = ray(degrees);
    let mut out = r;
    for (sx, sy) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
        let v = vec2(size.x * sx, size.y * sy);
        let along = v.x * dir.x + v.y * dir.y;
        let across2 = v.x * v.x + v.y * v.y - along * along;
        out = out.min((r * r - across2).max(0.0).sqrt() - along);
    }
    dir * out
}

/// The scale of one car. It is laid out once per top, not per frame.
#[derive(Debug, Clone)]
pub(super) struct Scale {
    compact: bool,
    top: u32,
    figures: [(u32, Vec2); MOST_FIGURES],
    count: usize,
}

impl Scale {
    /// A scale for `limiter_rpm`. The compact dial prints fewer and larger figures.
    pub(super) fn new(limiter_rpm: f32, compact: bool) -> Self {
        let mut scale = Self {
            compact,
            top: 0,
            figures: [(0, Vec2::ZERO); MOST_FIGURES],
            count: 0,
        };
        scale.fit(limiter_rpm);
        scale
    }

    /// Lays the scale out for `limiter_rpm`, if that needs another top.
    pub(super) fn fit(&mut self, limiter_rpm: f32) {
        let top = top_for(limiter_rpm);
        if top == self.top {
            return;
        }
        self.top = top;
        // Beside the compact dial's large gear cap only a single digit fits.
        let (step, last) = match (self.compact, top) {
            (true, 0..=5) => (1, top),
            (true, 6..=10) => (2, top.min(9)),
            (true, 11..=20) => (3, 9),
            (true, _) => (5, 9),
            (false, 0..=13) => (1, top),
            (false, 14..=22) => (2, top),
            (false, _) => (5, top),
        };
        let r = self.ink_r() - self.stroke() * 0.5;
        self.count = 0;
        let mut q = 0;
        while q <= last && self.count < MOST_FIGURES {
            self.figures[self.count] = (q, pen(q, self.angle(q as f32 * 1000.0), self.em(), r));
            self.count += 1;
            q += step;
        }
    }

    /// The scale's end, in thousands of rpm.
    pub(super) fn top(&self) -> u32 {
        self.top
    }

    /// Where `rpm` stands, held between the scale's ends.
    pub(super) fn angle(&self, rpm: f32) -> f32 {
        let part = rpm / (self.top.max(1) as f32 * 1000.0);
        START + SWEEP * if part.is_nan() { 0.0 } else { part.clamp(0.0, 1.0) }
    }

    /// The circle no figure's ink crosses: the scale's marks begin outside it.
    fn ink_r(&self) -> f32 {
        if self.compact {
            185.0
        } else {
            182.5
        }
    }

    /// The figures' em size.
    pub(super) fn em(&self) -> f32 {
        match (self.compact, self.top) {
            (true, _) => 60.0,
            (false, 0..=10) => 34.72,
            (false, _) => 28.47,
        }
    }

    /// The stroke laid round each figure's outline, which makes a thin face read at a glance.
    pub(super) fn stroke(&self) -> f32 {
        match (self.compact, self.top) {
            (true, _) => 7.2,
            (false, 0..=10) => 1.9,
            (false, _) => 3.1,
        }
    }

    /// Each printed figure with its pen position from the dial's centre.
    pub(super) fn figures(&self) -> impl Iterator<Item = (&'static str, Vec2)> + '_ {
        self.figures[..self.count]
            .iter()
            .filter_map(|(q, at)| FIGURES.get(*q as usize).map(|s| (*s, *at)))
    }

    /// Each printed figure with the box its ink fills in the dash's own face: its middle's angle
    /// and its size.
    pub(super) fn boxes(&self) -> impl Iterator<Item = (&'static str, f32, Vec2)> + '_ {
        let em = self.em();
        self.figures[..self.count].iter().filter_map(move |(q, _)| {
            let ink = ink_box(*q);
            let size = (ink.max - ink.min) * em;
            FIGURES
                .get(*q as usize)
                .map(|s| (*s, self.angle(*q as f32 * 1000.0), size))
        })
    }

    /// Where the middle of a figure of `size` px stands at `degrees`, in another face than the
    /// dash's own.
    pub(super) fn middle(&self, size: Vec2, degrees: f32) -> Vec2 {
        box_middle(size, degrees, self.ink_r())
    }

    /// The whole thousand at or under `rpm`, between the scale's ends.
    pub(super) fn thousand_under(&self, rpm: f32) -> u32 {
        let k = (rpm / 1000.0).floor();
        // Clamped to 0..=30 before the cast; what is not a number is 0.
        if k.is_finite() {
            k.clamp(0.0, self.top as f32) as u32
        } else {
            0
        }
    }

    /// The angles of the raised blocks: one at each thousand, through the red zone too, as on the
    /// car.
    pub(super) fn blocks(&self) -> impl Iterator<Item = f32> + '_ {
        (0..=self.top).map(|q| self.angle(q as f32 * 1000.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Limiters a car can bring: a diesel, common road cars, the T.50, race engines.
    const LIMITERS: [f32; 9] = [
        4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_100.0, 14_000.0, 18_000.0, 21_500.0,
    ];

    /// A figure's outline in place, in px from the dial's centre.
    fn ink(scale: &Scale, text: &str, pen: Vec2) -> Vec<Vec2> {
        let q: u32 = text.parse().unwrap();
        outline(q).map(|p| pen + p * scale.em()).collect()
    }

    /// `[left, top, right, bottom]` of that ink, stroke included.
    fn bounds(scale: &Scale, text: &str, pen: Vec2) -> [f32; 4] {
        let s = scale.stroke() * 0.5;
        ink(scale, text, pen)
            .iter()
            .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |[l, t, r, b], p| {
                [l.min(p.x - s), t.min(p.y - s), r.max(p.x + s), b.max(p.y + s)]
            })
    }

    #[test]
    fn the_scale_ends_on_the_next_whole_thousand() {
        for (limiter, top) in [
            (12_100.0, 13),
            (7_000.0, 7),
            (7_050.0, 8),
            (0.0, 1),
            (-500.0, 1),
            (f32::NAN, 1),
            (1.0e9, 30),
        ] {
            assert_eq!(Scale::new(limiter, false).top(), top, "{limiter}");
        }
    }

    #[test]
    fn the_scale_runs_271_degrees_and_holds_the_needle_at_its_ends() {
        let s = Scale::new(8700.0, false);
        assert_eq!(s.angle(0.0), 137.0);
        assert_eq!(s.angle(9000.0), 408.0);
        assert_eq!(s.angle(4500.0), 272.5);
        assert_eq!(s.angle(-10.0), 137.0);
        assert_eq!(s.angle(12_000.0), 408.0);
        assert_eq!(s.angle(f32::NAN), 137.0);
        assert_eq!(s.angle(f32::INFINITY), 408.0);
    }

    #[test]
    fn the_figures_stand_where_the_approved_board_has_them() {
        // The ink's middle on board v5 (boards/v5/check/zones.json), px from the dial's centre.
        let nine = [
            ("0", 112.7, 120.8),
            ("1", 37.0, 161.9),
            ("2", -48.7, 157.1),
            ("3", -120.8, 111.4),
            ("4", -161.4, 35.9),
            ("5", -156.8, -49.6),
            ("6", -110.7, -121.5),
            ("7", -35.0, -161.6),
            ("8", 51.0, -157.9),
            ("9", 122.1, -109.9),
        ];
        let thirteen = [("0", 114.3, 122.6), ("4", -109.5, 128.7), ("9", -96.8, -136.3)];
        for (limiter, board) in [(8700.0, &nine[..]), (12_100.0, &thirteen[..])] {
            let s = Scale::new(limiter, false);
            for (text, x, y) in board {
                let (_, pen) = s.figures().find(|(t, _)| t == text).unwrap();
                let at = pen + ink_box(text.parse().unwrap()).center() * s.em();
                assert!((at - vec2(*x, *y)).length() < 0.6, "{limiter} {text}: {at:?}");
            }
        }
    }

    #[test]
    fn every_figure_touches_the_ink_circle_and_none_crosses_it() {
        for compact in [false, true] {
            for top in 1..=30 {
                let s = Scale::new(top as f32 * 1000.0, compact);
                for (text, pen) in s.figures() {
                    let far = ink(&s, text, pen).iter().map(|p| p.length()).fold(0.0, f32::max);
                    let far = far + s.stroke() * 0.5;
                    assert!((far - s.ink_r()).abs() < 0.02, "top {top} {text}: {far}");
                }
            }
        }
    }

    /// A face the driver picked is known by its measured box alone, never larger than our own.
    #[test]
    fn a_face_of_the_drivers_keeps_the_same_room() {
        for (compact, ring) in [(false, 88.0), (true, 114.0)] {
            for top in 1..=30 {
                let s = Scale::new(top as f32 * 1000.0, compact);
                assert_eq!(s.boxes().count(), s.figures().count());
                for (text, degrees, own) in s.boxes() {
                    for size in [own, vec2(own.x * 0.6, own.y)] {
                        let mid = s.middle(size, degrees);
                        let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                            .map(|(x, y)| mid + vec2(size.x * x, size.y * y));
                        let most = corners.iter().map(|c| c.length()).fold(0.0, f32::max);
                        assert!((most - s.ink_r()).abs() < 0.01, "{text} of {top}: {most}");
                        let near = vec2(
                            mid.x.clamp(-0.5 * size.x, 0.5 * size.x) - mid.x,
                            mid.y.clamp(-0.5 * size.y, 0.5 * size.y) - mid.y,
                        );
                        assert!(near.length() > ring, "{text} of {top}: {}", near.length());
                    }
                }
            }
        }
    }

    #[test]
    fn the_figures_keep_clear_of_the_ring_round_the_gear_cap() {
        // The ring's outer edge on board v5: cap radius + 5, half its 6 px width.
        for (compact, ring) in [(false, 88.0), (true, 114.0)] {
            for top in 1..=30 {
                let s = Scale::new(top as f32 * 1000.0, compact);
                for (text, pen) in s.figures() {
                    // Its nearest point lies on an edge of the outline, so walk the edges.
                    let p = ink(&s, text, pen);
                    let near = (0..p.len())
                        .flat_map(|i| (0..=20).map(move |k| (i, k as f32 / 20.0)))
                        .map(|(i, t)| (p[i] + (p[(i + 1) % p.len()] - p[i]) * t).length())
                        .fold(f32::MAX, f32::min);
                    let near = near - s.stroke() * 0.5;
                    assert!(near > ring, "compact {compact}, top {top}, {text}: {near}");
                }
            }
        }
    }

    #[test]
    fn neighbours_keep_their_distance_on_every_scale() {
        for compact in [false, true] {
            for top in 1..=30 {
                let s = Scale::new(top as f32 * 1000.0, compact);
                let all: Vec<_> = s.figures().map(|(t, pen)| (t, bounds(&s, t, pen))).collect();
                assert!((2..=MOST_FIGURES).contains(&all.len()), "top {top}: {}", all.len());
                // The car prints every figure to 13, and its 11 and 12 stand 5 px apart.
                let least = if compact || top > 13 { 12.0 } else { 5.0 };
                for (i, (a, x)) in all.iter().enumerate() {
                    for (b, y) in &all[i + 1..] {
                        let gap = (y[0] - x[2]).max(x[0] - y[2]).max(y[1] - x[3]).max(x[1] - y[3]);
                        assert!(
                            gap > least,
                            "compact {compact}, top {top}: {a} and {b} are {gap} px apart"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_long_scale_still_prints_its_last_part() {
        for (limiter, last) in [
            (8700.0, "9"),
            (12_100.0, "13"),
            (18_000.0, "18"),
            (21_500.0, "22"),
            (28_000.0, "25"),
        ] {
            let s = Scale::new(limiter, false);
            assert_eq!(s.figures().last().map(|(t, _)| t), Some(last), "{limiter}");
        }
        assert!(Scale::new(12_100.0, true).figures().all(|(t, _)| t.len() == 1));
    }

    #[test]
    fn a_block_stands_at_every_thousand_on_any_car() {
        for limiter in LIMITERS {
            let s = Scale::new(limiter, false);
            let all: Vec<f32> = s.blocks().collect();
            assert_eq!(all.len(), s.top() as usize + 1, "{limiter}");
            assert_eq!((all[0], all[all.len() - 1]), (START, START + SWEEP), "{limiter}");
        }
    }

    #[test]
    fn the_open_4_is_placed_by_its_own_outline() {
        // From every side the hull in `OUTLINE` reaches as far as the drawn outline does.
        let drawn = open_four(Vec2::ZERO, 1.0, 0.0);
        for k in 0..72 {
            let dir = ray(k as f32 * 5.0);
            let most = |points: &mut dyn Iterator<Item = Vec2>| points.map(|p| p.dot(dir)).fold(f32::MIN, f32::max);
            let (a, b) = (most(&mut drawn.into_iter()), most(&mut outline(4)));
            assert!((a - b).abs() < 0.004, "{k}: {a} against {b}");
        }
        // A stroke grows the box by half its width on every side.
        let heavy = open_four(Vec2::ZERO, 1.0, 0.1);
        let edge = |of: &[Vec2], pick: fn(f32, f32) -> f32, from: f32| of.iter().map(|p| p.x).fold(from, pick);
        assert!((edge(&heavy, f32::min, 9.0) - (0.063 - 0.05)).abs() < 1e-5);
        assert!((edge(&heavy, f32::max, -9.0) - (0.938 + 0.05)).abs() < 1e-5);
        assert_eq!(advance("1"), ADVANCE[1]);
        assert_eq!(advance(""), 0.0);
    }

    #[test]
    fn the_thousand_under_a_speed_stays_on_the_scale() {
        let s = Scale::new(8700.0, false);
        for (rpm, k) in [(8450.0, 8), (8000.0, 8), (-5.0, 0), (1.0e9, 9), (f32::NAN, 0)] {
            assert_eq!(s.thousand_under(rpm), k, "{rpm}");
        }
    }

    #[test]
    fn another_car_lays_the_scale_out_again() {
        let mut s = Scale::new(8700.0, false);
        s.fit(12_100.0);
        assert_eq!(s.top(), 13);
        assert_eq!(s.figures().count(), 14);
        s.fit(8700.0);
        let fresh = Scale::new(8700.0, false);
        assert!(s.figures().eq(fresh.figures()));
    }
}
