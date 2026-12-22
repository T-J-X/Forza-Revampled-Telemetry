//! The Gauge Stencil (Scrim v3, `docs/design/SCRIM_FIT.md` §2): the outline of a car's own
//! factory dials, as one to [`MAX_SHAPES`] simple shapes in 4K reference screen pixels.
//!
//! The dash blocker's carbon plate is cut to this outline, so only the factory dial glass is
//! covered and the wheel void below it belongs to the custom cluster. A car's shapes are
//! learned once by the calibration ([`crate::gauge_learn`]) and kept in its profile
//! (`OemGaugeShapes`); a car with none gets [`Stencil::unfitted_cover`], black over its whole
//! binnacle, so the factory dials never show (TJX, 2026-12-16).
//!
//! The shapes are kept as fitted, without padding: [`Stencil::grown`] adds the margin when the
//! plate is drawn. Everything here is `Copy` and has a fixed size, so the render path never
//! allocates for it.
use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::ser::{SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Most shapes a stencil holds: the four dials a calibration can learn, the binnacle's body and
/// lip, and two spare.
pub const MAX_SHAPES: usize = 8;

/// The factory dial cavity on the reference cockpit at 4K: x 1705–2150, y 1405–1585
/// (Scrim v3 board, measured on the reference photo, ±8 px; re-measure on real-game captures).
pub const REFERENCE_DIALS: (f32, f32, f32, f32) = (1705.0, 1405.0, 2150.0, 1585.0);
/// Padding around a car's dials when the plate is drawn (the board's 24 px).
pub const DEFAULT_MARGIN: f32 = 24.0;
/// Largest margin the config accepts.
pub const MARGIN_MAX: f32 = 120.0;
/// Half the width of a plate's lip, and the radius of the body's corners under it. The lip's round
/// ends lie on the body's top corners, so the plate's sides run straight up into its corners.
pub const LIP_HALF_WIDTH: f32 = 16.0;
/// How far the lip rises over the body's top in the middle of the plate.
pub const LIP_RISE: f32 = 30.0;
/// The reference binnacle's hood lip over the dials, for its plate's top edge: an arch rising
/// [`LIP_RISE`] over the plate's width, so the plate tucks under the lip as on the Scrim v3
/// clean-pass board (measured on that board's GT-R composite, ±8 px; before the margin).
pub const REFERENCE_LIP: GaugeShape = GaugeShape::Arch {
    cx: 1930.0,
    cy: 2232.067,
    r: 807.067,
    w: LIP_HALF_WIDTH,
    a: 0.273_511,
};
/// The reference plate's body below the lip (before the margin): x 1672–2188 and y 1415–1620
/// once the margin is added, as on the board.
pub const REFERENCE_BODY: (f32, f32, f32, f32) = (1696.0, 1439.0, 2164.0, 1596.0);

/// What hides the binnacle of a car that has no fit yet: `(x0, y0, x1, y1, radius)` before the
/// margin. Three rounded rectangles, narrow and high over wide and low, because the binnacles
/// that sit lower on the screen are the wider ones; the last two run off its bottom edge. Drawn
/// opaque black with a soft edge they hide every dial of [`MEASURED_CARS`], parked and at speed.
pub const UNFITTED_COVER: [(f32, f32, f32, f32, f32); 3] = [
    (1520.0, 1344.0, 2332.0, 1880.0, 140.0),
    (1384.0, 1496.0, 2460.0, 2280.0, 140.0),
    (1052.0, 1596.0, 2804.0, 2376.0, 110.0),
];

/// The factory dials of five cars, measured on game frames (±4 px, before any margin), from the
/// highest and narrowest binnacle to the lowest and widest: what [`UNFITTED_COVER`] is sized to.
pub const MEASURED_CARS: [(&str, &[GaugeShape]); 5] = [
    (
        "Nissan GT-R R35",
        &[
            rect(1707.0, 1403.0, 1840.0, 1579.0, 66.0),
            circle(1928.0, 1489.0, 92.0),
            rect(2017.0, 1407.0, 2150.0, 1578.0, 30.0),
        ],
    ),
    (
        "Porsche 992 GT3 RS",
        &[
            rect(1553.0, 1476.0, 1775.0, 1708.0, 100.0),
            rect(1789.0, 1456.0, 2052.0, 1677.0, 105.0),
            rect(2064.0, 1482.0, 2297.0, 1703.0, 100.0),
        ],
    ),
    (
        "Subaru Legacy",
        &[
            circle(1512.0, 1768.0, 92.0),
            circle(1730.0, 1728.0, 176.0),
            circle(2064.0, 1724.0, 186.0),
            circle(2314.0, 1753.0, 100.0),
        ],
    ),
    (
        "Alpine A110",
        &[
            circle(1717.0, 1880.0, 176.0),
            circle(2092.0, 1880.0, 176.0),
            rect(1828.0, 1700.0, 1982.0, 2015.0, 24.0),
        ],
    ),
    (
        "Nissan Skyline 2000 Turbo RS",
        &[
            circle(1630.0, 1900.0, 255.0),
            circle(2206.0, 1902.0, 248.0),
            rect(1110.0, 1735.0, 1390.0, 2080.0, 16.0),
            rect(2465.0, 1675.0, 2745.0, 2080.0, 16.0),
        ],
    ),
];

/// Half the width of a learned car's plate, in heights of its tallest round dial
/// ([`Stencil::binnacle_fill`]): the widest measured set of dials needs 1.61.
pub const FILL_HALF: f32 = 1.65;
/// How far below that dial the plate reaches, in the same heights: a neighbour may sit lower.
pub const FILL_DOWN: f32 = 0.10;
/// Width over height of a dial that counts as round.
pub const ROUND_ASPECT: (f32, f32) = (0.8, 1.25);

const fn circle(cx: f32, cy: f32, r: f32) -> GaugeShape {
    GaugeShape::Circle { cx, cy, r }
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> GaugeShape {
    GaugeShape::RoundRect { x0, y0, x1, y1, r }
}

/// The 4K reference screen (3840 x 2160) mapped onto a `target` of any size: uniform by height
/// (`k` target px per reference px), with the reference centre line on the target's centre line
/// (`dx`). A shape at reference `(x, y)` is drawn at `(x * k + dx, y * k)`. The calibration stores
/// what it captures through the inverse, so both use the same mapping.
#[must_use]
pub fn ref_to_target(target: (u32, u32)) -> (f32, f32) {
    let (w, h) = (target.0.max(1) as f32, target.1.max(1) as f32);
    let k = h / 2160.0;
    (k, 0.5 * w - 1920.0 * k)
}

/// One shape of a stencil, in 4K reference screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "Kind", rename_all = "PascalCase")]
pub enum GaugeShape {
    /// A round dial.
    Circle {
        /// Centre x.
        #[serde(rename = "Cx")]
        cx: f32,
        /// Centre y.
        #[serde(rename = "Cy")]
        cy: f32,
        /// Radius.
        #[serde(rename = "R")]
        r: f32,
    },
    /// A screen, a pill or a binnacle of several dials: an axis-aligned rounded rectangle.
    RoundRect {
        /// Left.
        #[serde(rename = "X0")]
        x0: f32,
        /// Top.
        #[serde(rename = "Y0")]
        y0: f32,
        /// Right.
        #[serde(rename = "X1")]
        x1: f32,
        /// Bottom.
        #[serde(rename = "Y1")]
        y1: f32,
        /// Corner radius (at most half the shorter side).
        #[serde(rename = "R")]
        r: f32,
    },
    /// A hood lip: a band along the top of a circle, centred on 12 o'clock (a binnacle's arched
    /// top edge).
    Arch {
        /// Centre x of the circle.
        #[serde(rename = "Cx")]
        cx: f32,
        /// Centre y of the circle (below the arch).
        #[serde(rename = "Cy")]
        cy: f32,
        /// Radius of the band's centre line.
        #[serde(rename = "R")]
        r: f32,
        /// Half the band's width.
        #[serde(rename = "W")]
        w: f32,
        /// Half the arch's angle either side of 12 o'clock (radians, under a quarter turn).
        #[serde(rename = "A")]
        a: f32,
    },
}

impl GaugeShape {
    /// A rounded rectangle with its corners in order and the radius clamped to fit.
    #[must_use]
    pub fn round_rect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Self {
        let (x0, x1) = (x0.min(x1), x0.max(x1));
        let (y0, y1) = (y0.min(y1), y0.max(y1));
        let r = r.clamp(0.0, 0.5 * (x1 - x0).min(y1 - y0));
        Self::RoundRect { x0, y0, x1, y1, r }
    }

    /// True when every value is finite and the shape has an area.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match *self {
            Self::Circle { cx, cy, r } => cx.is_finite() && cy.is_finite() && r.is_finite() && r > 0.0,
            Self::RoundRect { x0, y0, x1, y1, r } => {
                [x0, y0, x1, y1, r].iter().all(|v| v.is_finite()) && x1 > x0 && y1 > y0 && r >= 0.0
            }
            Self::Arch { cx, cy, r, w, a } => {
                [cx, cy, r, w, a].iter().all(|v| v.is_finite())
                    && r > 0.0
                    && w > 0.0
                    && a > 0.0
                    && a < std::f32::consts::FRAC_PI_2
            }
        }
    }

    /// Bounds `(x0, y0, x1, y1)`.
    #[must_use]
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        match *self {
            Self::Circle { cx, cy, r } => (cx - r, cy - r, cx + r, cy + r),
            Self::RoundRect { x0, y0, x1, y1, .. } => (x0, y0, x1, y1),
            Self::Arch { cx, cy, r, w, a } => {
                let half = r * a.sin() + w;
                (cx - half, cy - r - w, cx + half, cy - r * a.cos() + w)
            }
        }
    }

    /// The shape grown by `m` on every side (a negative `m` shrinks it, never below a point).
    #[must_use]
    pub fn grown(&self, m: f32) -> Self {
        match *self {
            Self::Circle { cx, cy, r } => Self::Circle {
                cx,
                cy,
                r: (r + m).max(0.5),
            },
            Self::RoundRect { x0, y0, x1, y1, r } => {
                let (cx, cy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
                let hw = (0.5 * (x1 - x0) + m).max(0.5);
                let hh = (0.5 * (y1 - y0) + m).max(0.5);
                Self::round_rect(cx - hw, cy - hh, cx + hw, cy + hh, (r + m).max(0.0))
            }
            Self::Arch { cx, cy, r, w, a } => Self::Arch {
                cx,
                cy,
                r,
                w: (w + m).max(0.5),
                a,
            },
        }
    }

    /// The shape moved by `(dx, dy)` and scaled by `(sx, sy)` about `(ox, oy)`. A circle takes
    /// the mean of the two scales.
    #[must_use]
    pub fn transformed(&self, (ox, oy): (f32, f32), (sx, sy): (f32, f32), (dx, dy): (f32, f32)) -> Self {
        let tx = |x: f32| ox + (x - ox) * sx + dx;
        let ty = |y: f32| oy + (y - oy) * sy + dy;
        match *self {
            Self::Circle { cx, cy, r } => Self::Circle {
                cx: tx(cx),
                cy: ty(cy),
                r: r * 0.5 * (sx + sy),
            },
            Self::RoundRect { x0, y0, x1, y1, r } => Self::round_rect(tx(x0), ty(y0), tx(x1), ty(y1), r * sx.min(sy)),
            Self::Arch { cx, cy, r, w, a } => {
                let s = 0.5 * (sx + sy);
                Self::Arch {
                    cx: tx(cx),
                    cy: ty(cy),
                    r: r * s,
                    w: w * s,
                    a,
                }
            }
        }
    }

    /// A shape of the same kind that covers this one where it is, where a zoom by `k` about
    /// `(ox, oy)` puts it, and everywhere between: the cabin slides toward the screen's centre as
    /// the game widens its view with speed ([`crate::fit::speed_zoom`]).
    #[must_use]
    pub fn swept(&self, (ox, oy): (f32, f32), k: f32) -> Self {
        if !k.is_finite() || k <= 0.0 || (k - 1.0).abs() < 1e-6 {
            return *self;
        }
        match *self {
            Self::Circle { cx, cy, r } => {
                // The smallest circle round both ends.
                let (dx, dy) = ((ox - cx) * (1.0 - k), (oy - cy) * (1.0 - k));
                let (d, end) = ((dx * dx + dy * dy).sqrt(), r * k);
                if d <= (r - end).abs() {
                    return if end > r {
                        self.transformed((ox, oy), (k, k), (0.0, 0.0))
                    } else {
                        *self
                    };
                }
                let radius = 0.5 * (d + r + end);
                let t = (radius - r) / d;
                Self::Circle {
                    cx: cx + dx * t,
                    cy: cy + dy * t,
                    r: radius,
                }
            }
            Self::RoundRect { x0, y0, x1, y1, r } => {
                let end = |v: f32, o: f32| o + (v - o) * k;
                Self::round_rect(
                    x0.min(end(x0, ox)),
                    y0.min(end(y0, oy)),
                    x1.max(end(x1, ox)),
                    y1.max(end(y1, oy)),
                    r * k.min(1.0),
                )
            }
            Self::Arch { cx, cy, r, w, a } => {
                // The band halfway, widened by half the way its farthest point travels.
                let (dx, dy) = (cx - ox, cy - oy);
                let at = |t: f32| ((dx + r * t.sin()).powi(2) + (dy - r * t.cos()).powi(2)).sqrt();
                let far = if dx.atan2(-dy).abs() <= a {
                    (dx * dx + dy * dy).sqrt() + r
                } else {
                    at(-a).max(at(a))
                };
                let mid = 0.5 * (1.0 + k);
                Self::Arch {
                    cx: ox + dx * mid,
                    cy: oy + dy * mid,
                    r: r * mid,
                    w: w * k.max(1.0) + 0.5 * (1.0 - k).abs() * far,
                    a,
                }
            }
        }
    }

    /// Signed distance from `(x, y)` to the outline (negative inside).
    #[must_use]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        match *self {
            Self::Circle { cx, cy, r } => ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r,
            Self::RoundRect { x0, y0, x1, y1, r } => {
                let (cx, cy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
                let qx = (x - cx).abs() - (0.5 * (x1 - x0) - r);
                let qy = (y - cy).abs() - (0.5 * (y1 - y0) - r);
                let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
                outside + qx.max(qy).min(0.0) - r
            }
            Self::Arch { cx, cy, r, w, a } => {
                let (dx, dy) = (x - cx, y - cy);
                // The angle from 12 o'clock, clockwise (y grows down).
                let t = dx.atan2(-dy);
                if t.abs() <= a {
                    ((dx * dx + dy * dy).sqrt() - r).abs() - w
                } else {
                    let ex = cx + r * a.sin() * t.signum();
                    let ey = cy - r * a.cos();
                    ((x - ex).powi(2) + (y - ey).powi(2)).sqrt() - w
                }
            }
        }
    }
}

/// One to [`MAX_SHAPES`] [`GaugeShape`]s (none means "not learned": hide the binnacle with
/// [`Stencil::unfitted_cover`]). In JSON it is a plain list; extra or invalid shapes are dropped on
/// load with a warning.
#[derive(Clone, Copy, PartialEq)]
pub struct Stencil {
    shapes: [GaugeShape; MAX_SHAPES],
    len: u8,
}

impl Default for Stencil {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl fmt::Debug for Stencil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.shapes()).finish()
    }
}

impl Stencil {
    /// No shapes.
    pub const EMPTY: Self = Self {
        shapes: [GaugeShape::Circle {
            cx: 0.0,
            cy: 0.0,
            r: 0.0,
        }; MAX_SHAPES],
        len: 0,
    };

    /// The stencil from up to [`MAX_SHAPES`] valid shapes (the rest are dropped with a warning:
    /// a dropped shape is a factory dial left uncovered).
    #[must_use]
    pub fn from_shapes(shapes: &[GaugeShape]) -> Self {
        let mut s = Self::EMPTY;
        let dropped = shapes.iter().filter(|shape| !s.push(**shape)).count();
        warn_dropped(dropped);
        s
    }

    /// The reference car's plate (the GT-R of the Scrim v3 board): over its dial cavity, the top
    /// edge arched to tuck under the binnacle's lip ([`REFERENCE_BODY`] and [`REFERENCE_LIP`]).
    #[must_use]
    pub fn reference_plate() -> Self {
        let (x0, y0, x1, y1) = REFERENCE_BODY;
        Self::from_shapes(&[GaugeShape::round_rect(x0, y0, x1, y1, LIP_HALF_WIDTH), REFERENCE_LIP])
    }

    /// The plate for a car whose rev-linked dials these are: a body over its whole set of
    /// instruments under an arched lip, with the dials themselves. The calibration only finds what
    /// moves with the revs, so the speedometer and the small gauges beside it are placed by the
    /// proportions of the measured binnacles ([`MEASURED_CARS`]): centred on the screen and
    /// [`FILL_HALF`] times the tallest round dial to each side. `None` without a round dial, which
    /// says nothing about the rest: such a car keeps its cover.
    #[must_use]
    pub fn binnacle_fill(&self) -> Option<Self> {
        let round = |b: (f32, f32, f32, f32)| {
            let aspect = (b.2 - b.0) / (b.3 - b.1).max(1e-3);
            (ROUND_ASPECT.0..=ROUND_ASPECT.1).contains(&aspect)
        };
        let tallest = self
            .shapes()
            .iter()
            .map(GaugeShape::bounds)
            .filter(|b| round(*b))
            .max_by(|a, b| (a.3 - a.1).total_cmp(&(b.3 - b.1)))?;
        let (x0, y0, x1, y1) = self.bounds()?;
        let (cx, _) = crate::fit::SCREEN_CENTRE;
        let h = tallest.3 - tallest.1;
        let half = (FILL_HALF * h).max(cx - x0).max(x1 - cx);
        let bottom = y1.max(tallest.3 + FILL_DOWN * h);
        // The lip as on the reference plate: its round ends on the body's top corners, its top
        // LIP_RISE over the body's in the middle.
        let (w, sag) = (LIP_HALF_WIDTH, LIP_RISE);
        let chord = half - w;
        let r = (chord * chord + sag * sag) / (2.0 * sag);
        let mut fill = Self::from_shapes(&[
            rect(cx - half, y0, cx + half, bottom, w),
            GaugeShape::Arch {
                cx,
                cy: y0 + w - sag + r,
                r,
                w,
                a: (chord / r).clamp(-1.0, 1.0).asin(),
            },
        ]);
        for dial in self.shapes() {
            fill.push(*dial);
        }
        Some(fill)
    }

    /// What a car with no fit gets: [`UNFITTED_COVER`].
    #[must_use]
    pub fn unfitted_cover() -> Self {
        Self::from_shapes(&UNFITTED_COVER.map(|(x0, y0, x1, y1, r)| rect(x0, y0, x1, y1, r)))
    }

    /// Every shape swept over a zoom by `k` about `(ox, oy)` ([`GaugeShape::swept`]).
    #[must_use]
    pub fn swept(&self, centre: (f32, f32), k: f32) -> Self {
        let mut out = *self;
        for shape in &mut out.shapes[..usize::from(self.len)] {
            *shape = shape.swept(centre, k);
        }
        out
    }

    /// Adds a shape; false when the stencil is full or the shape is invalid.
    pub fn push(&mut self, shape: GaugeShape) -> bool {
        if usize::from(self.len) >= MAX_SHAPES || !shape.is_valid() {
            return false;
        }
        self.shapes[usize::from(self.len)] = shape;
        self.len += 1;
        true
    }

    /// The shapes.
    #[must_use]
    pub fn shapes(&self) -> &[GaugeShape] {
        &self.shapes[..usize::from(self.len)]
    }

    /// True when there are no shapes (the car has not been learned).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Bounds of the union `(x0, y0, x1, y1)`, or `None` when empty.
    #[must_use]
    pub fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        self.shapes()
            .iter()
            .map(GaugeShape::bounds)
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
    }

    /// The body of a car's plate: its largest rounded rectangle, `(x0, y0, x1, y1)`. `None` for a
    /// stencil of round dials and arches only.
    #[must_use]
    pub fn body(&self) -> Option<(f32, f32, f32, f32)> {
        let area = |b: &(f32, f32, f32, f32)| (b.2 - b.0) * (b.3 - b.1);
        self.shapes()
            .iter()
            .filter(|s| matches!(s, GaugeShape::RoundRect { .. }))
            .map(GaugeShape::bounds)
            .max_by(|a, b| area(a).total_cmp(&area(b)))
    }

    /// The plate with its [`Stencil::body`] reaching down to `foot` at least. Without a body, or
    /// with one that reaches that far, nothing changes.
    #[must_use]
    pub fn reaching(&self, foot: f32) -> Self {
        let Some(body) = self.body() else { return *self };
        self.map(|s| match *s {
            GaugeShape::RoundRect { x0, y0, x1, y1, r } if (x0, y0, x1, y1) == body && foot > y1 => {
                rect(x0, y0, x1, foot, r)
            }
            other => other,
        })
    }

    /// Every shape grown by `m`.
    #[must_use]
    pub fn grown(&self, m: f32) -> Self {
        self.map(|s| s.grown(m))
    }

    /// Every shape moved by `offset` and scaled by `scale` about the union's centre.
    #[must_use]
    pub fn nudged(&self, scale: (f32, f32), offset: (f32, f32)) -> Self {
        let Some((x0, y0, x1, y1)) = self.bounds() else {
            return *self;
        };
        let origin = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
        self.map(|s| s.transformed(origin, scale, offset))
    }

    /// Signed distance to the union (negative inside); infinite when empty.
    #[must_use]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        self.shapes()
            .iter()
            .map(|s| s.distance(x, y))
            .fold(f32::INFINITY, f32::min)
    }

    /// The union's area, counted on a 4 px grid (for coverage checks and reports).
    #[must_use]
    pub fn area(&self) -> f32 {
        let Some((x0, y0, x1, y1)) = self.bounds() else {
            return 0.0;
        };
        let step = 4.0;
        let mut n = 0u32;
        let mut y = y0 + step * 0.5;
        while y < y1 {
            let mut x = x0 + step * 0.5;
            while x < x1 {
                if self.distance(x, y) <= 0.0 {
                    n += 1;
                }
                x += step;
            }
            y += step;
        }
        n as f32 * step * step
    }

    fn map(&self, f: impl Fn(&GaugeShape) -> GaugeShape) -> Self {
        let mut out = Self::EMPTY;
        for s in self.shapes() {
            out.push(f(s));
        }
        out
    }
}

/// Says so when shapes did not fit or were broken.
fn warn_dropped(dropped: usize) {
    if dropped > 0 {
        tracing::warn!(
            dropped,
            max = MAX_SHAPES,
            "gauge shapes dropped: part of a factory dial may show"
        );
    }
}

impl Serialize for Stencil {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.shapes().len()))?;
        for s in self.shapes() {
            seq.serialize_element(s)?;
        }
        seq.end()
    }
}

impl<'de> Deserialize<'de> for Stencil {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Stencil;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of gauge shapes")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Stencil, A::Error> {
                let mut s = Stencil::EMPTY;
                let mut dropped = 0;
                while let Some(shape) = seq.next_element::<serde_json::Value>()? {
                    // An unknown or broken shape is skipped, not fatal: the rest still load.
                    if !serde_json::from_value::<GaugeShape>(shape).is_ok_and(|shape| s.push(shape)) {
                        dropped += 1;
                    }
                }
                warn_dropped(dropped);
                Ok(s)
            }
        }
        deserializer.deserialize_seq(V).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_reaches_down_with_its_body_only() {
        let body = rect(1300.0, 1540.0, 2530.0, 1950.0, 4.0);
        let lamp = rect(1400.0, 1500.0, 1500.0, 1530.0, 4.0);
        let dial = GaugeShape::Circle {
            cx: 1920.0,
            cy: 1540.0,
            r: 90.0,
        };
        let plate = Stencil::from_shapes(&[dial, body, lamp]);
        let held = plate.reaching(2100.0);
        assert_eq!(held.body(), Some((1300.0, 1540.0, 2530.0, 2100.0)));
        assert_eq!((held.shapes()[0], held.shapes()[2]), (dial, lamp), "the rest stays");
        // Never shorter, and nothing to grow without a body.
        for foot in [0.0, 1950.0, f32::NAN] {
            assert_eq!(plate.reaching(foot), plate, "{foot}");
        }
        let dials = Stencil::from_shapes(&[dial]);
        assert_eq!(dials.reaching(2100.0), dials);
    }

    #[test]
    fn a_binnacle_fill_holds_four_learned_dials_as_well() {
        let dial = |x: f32| GaugeShape::Circle {
            cx: x,
            cy: 1500.0,
            r: 80.0,
        };
        let mut s = Stencil::reference_plate();
        for x in [1400.0, 1700.0, 2100.0, 2400.0] {
            assert!(s.push(dial(x)), "the dial at {x} fits beside the body and the lip");
        }
        assert_eq!(s.shapes().len(), 6);
        assert!(s.distance(2400.0, 1500.0) < 0.0, "the last dial is covered");
        let json = serde_json::to_string(&s).expect("serialize");
        assert_eq!(serde_json::from_str::<Stencil>(&json).expect("load"), s);
    }

    #[test]
    fn the_reference_plate_covers_the_reference_dials_with_the_margin() {
        let p = Stencil::reference_plate().grown(DEFAULT_MARGIN);
        let (x0, y0, x1, y1) = REFERENCE_DIALS;
        for (x, y) in [
            (x0, y0 + 40.0),
            (x1, y1 - 40.0),
            ((x0 + x1) * 0.5, y0),
            ((x0 + x1) * 0.5, y1),
        ] {
            assert!(p.distance(x, y) < 0.0, "({x}, {y}) is covered");
        }
        // About 12% of the old dome's core (the board's plate: 114,000 px).
        let area = p.area();
        assert!((95_000.0..135_000.0).contains(&area), "plate area {area}");
        // It never reaches the wheel void below the binnacle.
        assert!(p.distance(1920.0, 1700.0) > 0.0);
    }

    #[test]
    fn a_learned_rev_counter_gives_a_plate_over_every_dial() {
        for (car, dials) in MEASURED_CARS {
            // The calibration may find any of the large round dials, or several.
            let height = |d: &GaugeShape| d.bounds().3 - d.bounds().1;
            let tallest = dials.iter().map(height).fold(0.0, f32::max);
            let round: Vec<GaugeShape> = dials
                .iter()
                .filter(|d| height(d) >= 0.9 * tallest)
                .filter(|d| Stencil::from_shapes(&[**d]).binnacle_fill().is_some())
                .copied()
                .collect();
            assert!(!round.is_empty(), "{car} has a round dial");
            let mut learned: Vec<Vec<GaugeShape>> = round.iter().map(|d| vec![*d]).collect();
            learned.push(round);
            for found in learned {
                let fill = Stencil::from_shapes(&found).binnacle_fill().unwrap();
                assert!(fill.shapes().iter().all(GaugeShape::is_valid), "{car}: {fill:?}");
                let plate = fill.grown(DEFAULT_MARGIN);
                for dial in dials {
                    let (x0, y0, x1, y1) = dial.bounds();
                    for i in 0..=40 {
                        for j in 0..=40 {
                            let x = x0 + (x1 - x0) * i as f32 / 40.0;
                            let y = y0 + (y1 - y0) * j as f32 / 40.0;
                            if dial.distance(x, y) <= 0.0 {
                                let d = plate.distance(x, y);
                                assert!(d <= -8.0, "{car}, learned {found:?}: ({x}, {y}) has {} px", -d);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_fill_needs_a_round_dial_and_keeps_the_boards_lip() {
        assert_eq!(Stencil::EMPTY.binnacle_fill(), None);
        // A bar of light says nothing about the instruments round it.
        let bar = Stencil::from_shapes(&[rect(1700.0, 1480.0, 2140.0, 1530.0, 6.0)]);
        assert_eq!(bar.binnacle_fill(), None);
        // The lip keeps the reference plate's shape: 30 px over the body, its ends on its corners.
        let fill = Stencil::from_shapes(&[circle(1928.0, 1489.0, 92.0)])
            .binnacle_fill()
            .unwrap();
        let [GaugeShape::RoundRect { x0, y0, x1, .. }, lip @ GaugeShape::Arch { .. }, _] = fill.shapes() else {
            panic!("a body, its lip and the dial: {fill:?}");
        };
        let (lx0, top, lx1, ends) = lip.bounds();
        assert!((y0 - top - 30.0).abs() < 0.5, "top {top}, body {y0}");
        assert!((lx0 - x0).abs() < 0.1 && (lx1 - x1).abs() < 0.1, "{lip:?}");
        assert!(ends > *y0, "{lip:?}");
        // A dial far to one side still sits under the plate.
        let side = Stencil::from_shapes(&[circle(1300.0, 1600.0, 90.0)]);
        let fill = side.binnacle_fill().unwrap();
        assert!(fill.bounds().unwrap().0 <= 1210.0);
    }

    #[test]
    fn json_is_a_list_and_bad_shapes_are_dropped() {
        let json = r#"[{"Kind":"Circle","Cx":1800,"Cy":1500,"R":90},
            {"Kind":"Triangle"},
            {"Kind":"RoundRect","X0":1900,"Y0":1420,"X1":2100,"Y1":1580,"R":20},
            {"Kind":"Circle","Cx":1,"Cy":1,"R":-3}]"#;
        let s: Stencil = serde_json::from_str(json).unwrap();
        assert_eq!(s.shapes().len(), 2);
        let back = serde_json::to_string(&s).unwrap();
        let again: Stencil = serde_json::from_str(&back).unwrap();
        assert_eq!(s, again);
    }

    #[test]
    fn a_swept_shape_covers_every_step_of_the_zoom() {
        let o = (1920.0, 1080.0);
        let shapes = [
            GaugeShape::Circle {
                cx: 1510.0,
                cy: 1725.0,
                r: 88.0,
            },
            GaugeShape::Circle {
                cx: 1920.0,
                cy: 1090.0,
                r: 300.0,
            },
            GaugeShape::round_rect(1110.0, 1840.0, 1385.0, 2156.0, 14.0),
            REFERENCE_LIP,
            GaugeShape::Arch {
                cx: 1900.0,
                cy: 700.0,
                r: 200.0,
                w: 12.0,
                a: 0.9,
            },
        ];
        for shape in shapes {
            for k in [0.91_f32, 0.9256, 0.98, 1.05] {
                let cover = shape.swept(o, k);
                assert!(cover.is_valid(), "{cover:?}");
                for step in 0..=8 {
                    let z = 1.0 + (k - 1.0) * step as f32 / 8.0;
                    let at = shape.transformed(o, (z, z), (0.0, 0.0));
                    let (x0, y0, x1, y1) = at.bounds();
                    for i in 0..=60 {
                        for j in 0..=60 {
                            let x = x0 + (x1 - x0) * i as f32 / 60.0;
                            let y = y0 + (y1 - y0) * j as f32 / 60.0;
                            if at.distance(x, y) <= 0.0 {
                                let d = cover.distance(x, y);
                                assert!(
                                    d <= 0.02,
                                    "{shape:?} at zoom {z}: ({x}, {y}) is {d} px outside {cover:?}"
                                );
                            }
                        }
                    }
                }
            }
            assert_eq!(shape.swept(o, 1.0), shape, "no zoom changes nothing");
            assert_eq!(shape.swept(o, f32::NAN), shape, "a bad zoom changes nothing");
        }
    }

    #[test]
    fn shapes_past_the_cap_are_dropped() {
        let c = GaugeShape::Circle {
            cx: 0.0,
            cy: 0.0,
            r: 1.0,
        };
        let full = Stencil::from_shapes(&[c; MAX_SHAPES]);
        assert_eq!(full.shapes().len(), MAX_SHAPES, "a full stencil keeps every shape");
        let over = Stencil::from_shapes(&[c; MAX_SHAPES + 2]);
        assert_eq!(over, full, "the list stops at the cap");
        let mut s = full;
        assert!(!s.push(c), "a push past the cap says so");
        let json = serde_json::to_string(&vec![c; MAX_SHAPES + 2]).unwrap();
        assert_eq!(
            serde_json::from_str::<Stencil>(&json).unwrap(),
            full,
            "and so does a load"
        );
    }

    #[test]
    fn nudge_moves_and_scales_about_the_centre() {
        let plain = Stencil::from_shapes(&[GaugeShape::round_rect(1700.0, 1400.0, 2150.0, 1590.0, 30.0)]);
        let s = plain.nudged((1.1, 1.0), (10.0, -5.0));
        let (x0, y0, x1, y1) = s.bounds().unwrap();
        assert!(((x1 - x0) - 450.0 * 1.1).abs() < 0.01);
        assert!((y0 - 1395.0).abs() < 0.01);
        assert!((0.5 * (x0 + x1) - 1935.0).abs() < 0.01);
        let _ = y1;
    }

    #[test]
    fn the_reference_plate_tucks_under_the_lip_as_on_the_board() {
        // The board's plate: x 1672–2188, top 1385 at the middle and about 1410 at the corners,
        // bottom 1620 (±8 px).
        let p = Stencil::reference_plate().grown(DEFAULT_MARGIN);
        let (x0, y0, x1, y1) = p.bounds().unwrap();
        assert!((x0 - 1672.0).abs() < 8.0 && (x1 - 2188.0).abs() < 8.0, "{x0} {x1}");
        assert!((y0 - 1385.0).abs() < 2.0, "top {y0}");
        assert!((y1 - 1620.0).abs() < 2.0, "bottom {y1}");
        // Arched: the top is lower near the sides than in the middle.
        let top_at = |x: f32| (1300..1500).map(|y| y as f32).find(|&y| p.distance(x, y) <= 0.0);
        let (mid, side) = (top_at(1930.0).unwrap(), top_at(1720.0).unwrap());
        assert!(side - mid > 12.0, "arch: middle {mid}, side {side}");
    }

    #[test]
    fn an_arch_has_a_signed_distance_and_round_trips() {
        let a = REFERENCE_LIP;
        assert!(a.is_valid());
        let (x0, y0, x1, y1) = a.bounds();
        assert!(
            a.distance(1930.0, 0.5 * (y0 + (y0 + 2.0 * 16.0))) < 0.0,
            "inside the band"
        );
        assert!(a.distance(1930.0, y0 - 10.0) > 9.0, "above the lip");
        assert!(a.distance(x1 + 5.0, y1) > 0.0 && a.distance(x0 - 5.0, y1) > 0.0);
        let json = serde_json::to_string(&Stencil::from_shapes(&[a])).unwrap();
        assert!(json.contains("\"Kind\":\"Arch\""), "{json}");
        let back: Stencil = serde_json::from_str(&json).unwrap();
        assert_eq!(back.shapes(), &[a]);
    }

    #[test]
    fn round_rect_distance_is_signed() {
        let r = GaugeShape::round_rect(0.0, 0.0, 100.0, 50.0, 10.0);
        assert!(r.distance(50.0, 25.0) < 0.0);
        assert!((r.distance(110.0, 25.0) - 10.0).abs() < 1e-4);
        // The corner is rounded: just inside the bounds' corner is outside the shape.
        assert!(r.distance(1.0, 1.0) > 0.0);
    }
}
