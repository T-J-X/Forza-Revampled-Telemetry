//! The clay wind-tunnel model, seen from above: a height field for `Cast`.
//!
//! The car is 240 px long with its nose at `y = -120`, so 1 px is 19.05 mm for the 4.573 m of a
//! rear-engined sports coupe, whose proportions it has. Clay, film-black glass, shut lines and the
//! mill's tool marks follow Porsche AG's own photos of a clay model on the mill (Style Porsche,
//! 2024; the dash's `RESEARCH.md` names them).
use std::sync::OnceLock;

fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The larger of two heights, blended over `k`.
pub(super) fn smax(a: f64, b: f64, k: f64) -> f64 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

pub(super) fn smin(a: f64, b: f64, k: f64) -> f64 {
    -smax(-a, -b, k)
}

/// 1 between `b` and `c`, fading to 0 at `a` and `d`.
fn span(y: f64, [a, b, c, d]: [f64; 4]) -> f64 {
    smoothstep(a, b, y) * (1.0 - smoothstep(c, d, y))
}

fn gauss(d: f64, width: f64) -> f64 {
    (-(d / width).powi(2)).exp()
}

/// A curve through points that never overshoots them (Fritsch and Carlson's monotone cubic).
pub(super) struct Curve {
    points: Vec<[f64; 2]>,
    slopes: Vec<f64>,
}

impl Curve {
    pub(super) fn new(points: &[[f64; 2]]) -> Self {
        let rise: Vec<f64> = points
            .windows(2)
            .map(|p| (p[1][1] - p[0][1]) / (p[1][0] - p[0][0]))
            .collect();
        let mut slopes = Vec::with_capacity(points.len());
        slopes.extend(rise.first());
        slopes.extend(rise.windows(2).map(|r| {
            if r[0] * r[1] <= 0.0 {
                0.0
            } else {
                2.0 / (1.0 / r[0] + 1.0 / r[1])
            }
        }));
        slopes.extend(rise.last());
        Self {
            points: points.to_vec(),
            slopes,
        }
    }

    pub(super) fn at(&self, t: f64) -> f64 {
        let (p, m) = (&self.points, &self.slopes);
        let last = p.len() - 1;
        if t <= p[0][0] {
            return p[0][1];
        }
        if t >= p[last][0] {
            return p[last][1];
        }
        let i = (0..last).rev().find(|i| t > p[*i][0]).unwrap_or(0);
        let h = p[i + 1][0] - p[i][0];
        let s = (t - p[i][0]) / h;
        let (s2, s3) = (s * s, s * s * s);
        p[i][1] * (2.0 * s3 - 3.0 * s2 + 1.0)
            + h * m[i] * (s3 - 2.0 * s2 + s)
            + p[i + 1][1] * (3.0 * s2 - 2.0 * s3)
            + h * m[i + 1] * (s3 - s2)
    }
}

/// Half the car's width along its length, without the mirrors.
const WIDTH: [[f64; 2]; 18] = [
    [-117.5, 23.0],
    [-113.0, 31.5],
    [-106.0, 38.0],
    [-96.0, 42.4],
    [-84.0, 44.8],
    [-70.0, 45.8],
    [-54.0, 45.2],
    [-36.0, 43.6],
    [-14.0, 43.0],
    [8.0, 43.8],
    [28.0, 45.8],
    [46.0, 47.6],
    [62.0, 48.0],
    [78.0, 47.2],
    [92.0, 44.8],
    [103.0, 40.6],
    [111.0, 34.6],
    [116.5, 26.0],
];
/// Height of the lower body on the centre line.
const DECK: [[f64; 2]; 14] = [
    [-120.0, 24.0],
    [-112.0, 29.0],
    [-100.0, 33.0],
    [-80.0, 37.6],
    [-60.0, 41.2],
    [-42.0, 44.2],
    [-20.0, 46.4],
    [10.0, 47.4],
    [40.0, 47.6],
    [62.0, 47.0],
    [80.0, 45.0],
    [96.0, 42.0],
    [106.0, 40.0],
    [120.0, 36.0],
];
/// How far in from the outline the body rolls down to its side.
const ROLL: [[f64; 2]; 7] = [
    [-120.0, 22.0],
    [-100.0, 17.0],
    [-80.0, 12.0],
    [-40.0, 9.5],
    [40.0, 9.0],
    [80.0, 10.0],
    [120.0, 11.0],
];
/// Half the width of the glasshouse at the belt line.
const BELT: [[f64; 2]; 8] = [
    [-46.0, 34.5],
    [-30.0, 36.2],
    [-10.0, 36.6],
    [14.0, 36.2],
    [36.0, 34.2],
    [58.0, 30.0],
    [80.0, 24.0],
    [96.0, 19.0],
];
/// Height of the roof on the centre line.
const ROOF: [[f64; 2]; 9] = [
    [-46.0, 47.0],
    [-20.0, 60.0],
    [-8.0, 64.6],
    [8.0, 66.4],
    [24.0, 65.4],
    [44.0, 61.0],
    [64.0, 54.6],
    [84.0, 47.2],
    [100.0, 42.0],
];
/// Shut lines on the right half: front lid, bumper seam, the door's two ends, engine lid.
const LINES: [&[[f64; 2]]; 5] = [
    &[
        [0.0, -102.5],
        [12.0, -102.0],
        [21.0, -100.0],
        [26.0, -95.5],
        [28.6, -82.0],
        [30.6, -64.0],
        [32.6, -46.0],
    ],
    &[[26.0, -95.5], [33.0, -99.5], [39.5, -98.0]],
    &[[33.5, -27.0], [36.5, -24.0], [39.5, -17.0], [43.2, -13.0]],
    &[[34.5, 27.0], [38.5, 30.5], [42.0, 32.5], [46.0, 32.5]],
    &[[20.5, 74.0], [22.5, 84.0], [23.5, 95.0], [22.0, 101.0], [0.0, 102.4]],
];

/// Points of the outline from nose to tail, right half.
const OUTLINE: usize = 700;

struct Curves {
    width: Curve,
    deck: Curve,
    roll: Curve,
    belt: Curve,
    roof: Curve,
    outline: Vec<[f64; 2]>,
}

fn curves() -> &'static Curves {
    static CURVES: OnceLock<Curves> = OnceLock::new();
    CURVES.get_or_init(|| {
        let width = Curve::new(&WIDTH);
        let outline = (0..=OUTLINE)
            .map(|i| {
                let y = -120.0 * (std::f64::consts::PI * i as f64 / OUTLINE as f64).cos();
                [half_width_of(&width, y), y]
            })
            .collect();
        Curves {
            width,
            deck: Curve::new(&DECK),
            roll: Curve::new(&ROLL),
            belt: Curve::new(&BELT),
            roof: Curve::new(&ROOF),
            outline,
        }
    })
}

fn half_width_of(width: &Curve, y: f64) -> f64 {
    let end = |half: f64, past: f64, long: f64| half * (1.0 - (past / long).powi(2)).max(0.0).sqrt();
    if y.abs() >= 120.0 {
        0.0
    } else if y < -117.5 {
        end(23.0, -117.5 - y, 2.5)
    } else if y > 116.5 {
        end(26.0, y - 116.5, 3.5)
    } else {
        width.at(y)
    }
}

/// Half the car's width at `y`, 0 past its ends.
#[must_use]
pub fn half_width(y: f64) -> f64 {
    half_width_of(&curves().width, y)
}

/// Distance to the outline, positive inside the car.
#[must_use]
pub fn body(x: f64, y: f64) -> f64 {
    if y.abs() >= 120.0 || x.abs() >= half_width(y) {
        return -0.3;
    }
    let outline = &curves().outline;
    let near = (-y / 120.0).clamp(-1.0, 1.0).acos() / std::f64::consts::PI * OUTLINE as f64;
    let (from, to) = (
        (near - 110.0).floor().max(0.0) as usize,
        ((near + 110.0).ceil() as usize).min(OUTLINE),
    );
    outline[from..=to]
        .iter()
        .map(|p| (p[0] - x.abs()).powi(2) + (p[1] - y).powi(2))
        .fold(f64::MAX, f64::min)
        .sqrt()
}

/// How far a point lies inside the windscreen, the rear screen and the side glass: 0 at the foot of
/// each, 1 at its top.
fn glasshouse(x: f64, y: f64) -> [f64; 3] {
    let ax = x.abs();
    let (foot, end) = (-47.0 + 0.0125 * ax * ax, 88.0 - 0.010 * ax * ax);
    [(y - foot) / 33.0, (end - y) / 50.0, (curves().belt.at(y) - ax) / 13.0]
}

/// The body's height above the turntable, without shut lines and tool marks.
#[must_use]
pub fn height(x: f64, y: f64) -> f64 {
    let ax = x.abs();
    if half_width(y) <= 0.0 {
        return 0.0;
    }
    let (c, edge) = (curves(), body(x, y).max(0.0));
    let deck = c.deck.at(y);
    let mut z = deck - 2.6 * (ax / 44.0).powi(2);
    let wing = 33.5 + 2.5 * smoothstep(-110.0, -60.0, y);
    z += 6.6 * gauss(ax - wing, 9.2) * span(y, [-121.0, -96.0, -66.0, -30.0]);
    z -= 1.7 * gauss(ax - 20.0, 7.0) * span(y, [-108.0, -84.0, -60.0, -44.0]);
    z += 5.8 * gauss(ax - 38.5, 8.4) * span(y, [14.0, 52.0, 78.0, 112.0]);
    z -= 1.8 * gauss(ax - 41.5, 5.0) * span(y, [-40.0, -18.0, 8.0, 30.0]);
    let [front, rear, side] = glasshouse(x, y);
    let up = smin(smin(front, rear, 0.30), side, 0.26);
    if up > -0.3 {
        let foot = deck - 1.0;
        let rise = (c.roof.at(y) - 2.2 * (ax / 26.0).powi(2) - foot).max(0.0);
        let house = if up <= 0.0 {
            foot + 16.0 * up
        } else {
            foot + rise * (up.min(1.0) * std::f64::consts::FRAC_PI_2).sin().powf(0.92)
        };
        z = smax(z, house, 2.2);
    }
    // The tail lip under the wing.
    z += 2.6 * span(y, [94.0, 108.0, 111.0, 115.0]) * (1.0 - smoothstep(29.0, 38.0, ax));
    // Down to the ground at the outline.
    let q = (1.0 - edge / c.roll.at(y)).clamp(0.0, 1.0);
    z *= 0.28 + 0.72 * (1.0 - q.powf(2.5)).powf(1.0 / 2.5);
    if edge < 1.2 {
        z *= (edge / 1.2).clamp(0.0, 1.0).powf(0.35);
    }
    z
}

/// Distance to the nearest shut line.
fn shut_line(ax: f64, y: f64) -> f64 {
    LINES
        .iter()
        .flat_map(|l| l.windows(2))
        .map(|s| {
            let (dx, dy) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
            let t = (((ax - s[0][0]) * dx + (y - s[0][1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (ax - s[0][0] - dx * t).hypot(y - s[0][1] - dy * t)
        })
        .fold(99.0, f64::min)
}

/// Positive inside a headlamp's lens, px.
fn lamp(ax: f64, y: f64) -> f64 {
    let (s, c) = 0.32_f64.sin_cos();
    let (dx, dy) = (ax - 34.6, y + 86.5);
    (1.0 - ((dx * c + dy * s) / 6.4).hypot((-dx * s + dy * c) / 10.2)) * 7.2
}

fn value_noise(x: f64, y: f64) -> f64 {
    let hash = |a: f64, b: f64| {
        let s = ((a + b * 57.3) * 127.1).sin() * 43_758.545_3;
        s - s.floor()
    };
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let row = |j: f64| hash(i, j) * (1.0 - u) + hash(i + 1.0, j) * u;
    row(j) * (1.0 - v) + row(j + 1.0) * v
}

/// What the modeller's tools add to [`height`]: shut lines, the grille's slats, the lamps' rims and
/// the ball mill's passes.
#[must_use]
pub fn tool_marks(x: f64, y: f64) -> f64 {
    let ax = x.abs();
    let mut z = -0.85 * gauss(shut_line(ax, y), 0.5);
    if ax < 17.5 && y > 78.0 && y < 97.0 {
        let slat = ((y - 78.0) * std::f64::consts::TAU / 3.8).sin();
        z -= 1.5
            * (1.0 - smoothstep(16.6, 17.5, ax))
            * span(y, [78.0, 78.8, 96.2, 97.0])
            * smoothstep(-0.15, 0.35, slat);
    }
    z += 0.5 * gauss(lamp(ax, y) + 0.8, 0.7);
    // The mill's passes are nearly smoothed away: faint streaks along the car, as in R12.
    let wander = 5.0 * value_noise(x * 0.05 + 90.0, y * 0.018 + 40.0);
    let depth = value_noise(x * 0.09 + 40.0, y * 0.02 + 40.0).powi(2);
    let pass = |long: f64| (std::f64::consts::TAU * (x + wander) / long).sin();
    z + depth * (0.020 * pass(3.1) + 0.055 * pass(8.3))
}

/// Positive (px) where the car wears film-black glass: screens, side windows, lamps.
#[must_use]
pub fn glass(x: f64, y: f64) -> f64 {
    let ax = x.abs();
    let [front, rear, side] = glasshouse(x, y);
    let screen = smin(
        smin((front - 0.07) * 33.0, (0.93 - front) * 33.0, 3.0),
        (side - front - 0.20) * 11.0,
        5.0,
    );
    let past = smin(
        (front - side - 0.10) * 24.0,
        ((rear - side - 0.02) * 26.0).min(41.0 - y),
        6.0,
    );
    let pillar = (y - 7.0).abs() - 1.1;
    let window = smin(smin((side - 0.10) * 13.0, (0.80 - side) * 13.0, 2.0), past, 3.0).min(pillar);
    let back = smin(
        smin((rear - 0.34) * 50.0, (0.90 - rear) * 50.0, 3.0),
        smin((side - rear * 0.62 - 0.26) * 14.0, 20.5 - ax, 4.0),
        5.0,
    );
    screen.max(window).max(back).max(lamp(ax, y))
}

/// Half the span of the rear wing, its front and back edge, and its height.
pub const WING: [f64; 4] = [41.5, 103.0, 116.5, 59.0];

/// The wing's plank, positive inside.
#[must_use]
pub fn wing(x: f64, y: f64) -> f64 {
    let [half, front, back, _] = WING;
    let (qx, qy) = (
        x.abs() - half + 2.2,
        (y - 0.5 * (front + back)).abs() - 0.5 * (back - front) + 2.2,
    );
    2.2 - qx.max(0.0).hypot(qy.max(0.0)) - qx.max(qy).min(0.0)
}

/// Height of the wing's upper side.
#[must_use]
pub fn wing_height(x: f64, y: f64) -> f64 {
    let [half, front, back, z] = WING;
    let t = (y - front) / (back - front);
    let camber = 2.0 * (std::f64::consts::PI * (t * 0.9 + 0.1).clamp(0.0, 1.0)).sin() + 3.2 * t * t;
    z + camber + if x.abs() > half - 1.9 { 2.6 } else { 0.0 }
}

/// 1 at the middle of a mirror's shell, 0 at its edge.
fn shell(ax: f64, y: f64) -> f64 {
    1.0 - ((ax - 48.6) / 6.2).hypot((y + 28.0 + (ax - 48.0) * 0.35) / 3.5)
}

/// The mirrors on their arms, positive inside.
#[must_use]
pub fn mirror(x: f64, y: f64) -> f64 {
    let ax = x.abs();
    let arm = (1.25 - (y + 27.4 + (ax - 40.0) * 0.05).abs())
        .min(ax - 36.0)
        .min(46.0 - ax);
    (shell(ax, y) * 4.2).max(arm)
}

/// Height of the mirrors.
#[must_use]
pub fn mirror_height(x: f64, y: f64) -> f64 {
    let e = shell(x.abs(), y);
    if e > 0.0 {
        41.0 + 6.0 * (e * 1.6).min(1.0).sqrt()
    } else {
        40.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_car_has_a_sports_coupes_proportions() {
        // 4.573 m long, about 1.85 m wide and 1.30 m high, at 19.05 mm for each px.
        let scan = |f: &dyn Fn(f64) -> f64| (-1200..=1200).map(|i| f(f64::from(i) * 0.1)).fold(0.0, f64::max);
        let (wide, high) = (2.0 * scan(&half_width), scan(&|y| height(0.0, y)));
        assert!((wide * 19.05e-3 - 1.83).abs() < 0.03, "{wide} px wide");
        assert!((high * 19.05e-3 - 1.27).abs() < 0.04, "{high} px high");
    }

    #[test]
    fn it_is_the_same_on_both_sides_and_finite() {
        for i in 0..4000 {
            let (x, y) = (f64::from(i % 63) - 31.0 + 0.37, f64::from(i / 16) - 125.0);
            let z = height(x, y);
            assert!(z.is_finite() && (-0.001..70.0).contains(&z), "height {z} at {x}, {y}");
            assert!((z - height(-x, y)).abs() < 1.0e-12);
            assert!((glass(x, y) - glass(-x, y)).abs() < 1.0e-12);
            assert!(tool_marks(x, y).abs() < 3.0);
        }
    }

    #[test]
    fn glass_lies_on_the_car_and_leaves_clay_round_it() {
        let (mut glazed, mut all) = (0.0, 0.0);
        for i in -120..120 {
            for j in -50..50 {
                let (x, y) = (f64::from(j), f64::from(i));
                if body(x, y) > 0.0 {
                    all += 1.0;
                    if glass(x, y) > 0.0 {
                        glazed += 1.0;
                        assert!(body(x, y) > 0.5, "glass on the outline at {x}, {y}");
                    }
                }
            }
        }
        let share = glazed / all;
        assert!((0.12..0.35).contains(&share), "{share} of the car is glass");
    }
}
