//! The Gauge Stencil (Scrim v3, `docs/design/SCRIM_FIT.md` §2): the outline of a car's own
//! factory dials, as one to [`MAX_SHAPES`] simple shapes in 4K reference screen pixels.
//!
//! The dash blocker's carbon plate is cut to this outline, so only the factory dial glass is
//! covered and the wheel void below it belongs to the custom cluster. A car's shapes are
//! learned once by the calibration ([`crate::gauge_learn`]) and kept in its profile
//! (`OemGaugeShapes`); a car with none gets [`Stencil::default_plate`].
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
pub const DEFAULT_DIALS: (f32, f32, f32, f32) = (1705.0, 1405.0, 2150.0, 1585.0);
/// Corner radius of the default plate's outline before the margin.
pub const DEFAULT_RADIUS: f32 = 36.0;
/// Padding around a car's dials when the plate is drawn (the board's 24 px).
pub const DEFAULT_MARGIN: f32 = 24.0;
/// Largest margin the config accepts.
pub const MARGIN_MAX: f32 = 120.0;
/// The reference binnacle's hood lip over the dials, for the default plate's top edge: an arch
/// rising 25 px over the plate's width, so the plate tucks under the lip as on the Scrim v3
/// clean-pass board (measured on that board's GT-R composite, ±8 px; before the margin).
pub const DEFAULT_LIP: GaugeShape = GaugeShape::Arch {
    cx: 1930.0,
    cy: 2455.5,
    r: 1030.5,
    w: 16.0,
    a: 0.2052,
};
/// The default plate's body below the lip (before the margin): x 1672–2188 and y 1415–1620 once
/// the margin is added, as on the board.
pub const DEFAULT_BODY: (f32, f32, f32, f32) = (1696.0, 1439.0, 2164.0, 1596.0);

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

/// One to [`MAX_SHAPES`] [`GaugeShape`]s (none means "not learned": draw
/// [`Stencil::default_plate`]). In JSON it is a plain list; extra or invalid shapes are dropped on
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

    /// The plate an unlearned car gets: over the reference dial cavity, its top edge arched to
    /// tuck under the binnacle's lip ([`DEFAULT_BODY`] and [`DEFAULT_LIP`]).
    #[must_use]
    pub fn default_plate() -> Self {
        let (x0, y0, x1, y1) = DEFAULT_BODY;
        Self::from_shapes(&[GaugeShape::round_rect(x0, y0, x1, y1, 4.0), DEFAULT_LIP])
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
    fn a_binnacle_fill_holds_four_learned_dials_as_well() {
        let dial = |x: f32| GaugeShape::Circle {
            cx: x,
            cy: 1500.0,
            r: 80.0,
        };
        let mut s = Stencil::default_plate();
        for x in [1400.0, 1700.0, 2100.0, 2400.0] {
            assert!(s.push(dial(x)), "the dial at {x} fits beside the body and the lip");
        }
        assert_eq!(s.shapes().len(), 6);
        assert!(s.distance(2400.0, 1500.0) < 0.0, "the last dial is covered");
        let json = serde_json::to_string(&s).expect("serialize");
        assert_eq!(serde_json::from_str::<Stencil>(&json).expect("load"), s);
    }

    #[test]
    fn the_default_plate_covers_the_reference_dials_with_the_margin() {
        let p = Stencil::default_plate().grown(DEFAULT_MARGIN);
        let (x0, y0, x1, y1) = DEFAULT_DIALS;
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
    fn the_default_plate_tucks_under_the_lip_as_on_the_board() {
        // The board's plate: x 1672–2188, top 1385 at the middle and about 1410 at the corners,
        // bottom 1620 (±8 px).
        let p = Stencil::default_plate().grown(DEFAULT_MARGIN);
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
        let a = DEFAULT_LIP;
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
