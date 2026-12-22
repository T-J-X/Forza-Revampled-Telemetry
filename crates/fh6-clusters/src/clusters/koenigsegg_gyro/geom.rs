//! Where everything on the glass stands: the geometry tables of board v5 final (`gen_full.mjs` and
//! `gen_compact.mjs`, `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\`) and the arithmetic of its
//! ring. Local px round the dash's pivot, y down; angles in degrees from 12 o'clock, clockwise, on
//! the right-hand side (the left mirrors them). Nothing here draws, and nothing keeps a state.

use fh6_kit::{vec2, Layout, Rect, Vec2};

/// The pivot in the cockpit view's local px (screen (1920, 1790), the anchor is (1920, 1835)).
pub(super) const PIVOT: Vec2 = Vec2 { x: 0.0, y: -45.0 };
/// The cockpit envelope round the pivot; its foot, where the housing is cut level, is [`FLOOR`].
pub(super) const ENVELOPE: [f32; 4] = [-720.0, -275.0, 1440.0, 560.0];
/// See [`ENVELOPE`].
pub(super) const FLOOR: f32 = ENVELOPE[1] + ENVELOPE[3];
/// The full layout's screen (5:3, as the car's 108 x 64.8 mm).
pub(super) const SCREEN: Vec2 = Vec2 { x: 640.0, y: 384.0 };
/// The compact layout's box and its corner radius (`COMPACT-BOX.md`).
pub(super) const BOX: Vec2 = Vec2 { x: 1200.0, y: 540.0 };
/// See [`BOX`].
pub(super) const BOX_R: f32 = 80.0;

/// The rev ring's upper halves: cells from the band's noses up to the gear's tile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Revs {
    /// Inner and outer radius.
    pub r: [f32; 2],
    /// A cell's step and the gap at each of its ends (degrees).
    pub step: f32,
    pub gap: f32,
    /// Where the ring ends beside the gear's tile.
    pub top: f32,
}

impl Revs {
    /// Where the cells begin: at the band.
    const BAND: f32 = 90.0;

    /// The cells from the band up, each `[upper, lower]` end.
    pub fn cells(self) -> impl Iterator<Item = [f32; 2]> {
        (0_u8..16)
            .map(move |i| {
                let from = Self::BAND - self.step * f32::from(i);
                [(from - self.step + self.gap).max(self.top), from - self.gap]
            })
            .take_while(|c| c[1] - c[0] >= 1.0)
    }

    /// The upper end of the light at `share` of the scale.
    pub fn head(self, share: f32) -> f32 {
        Self::BAND - share.clamp(0.0, 1.0) * (Self::BAND - self.top)
    }
}

/// One row of a lower quarter, POWER on the left and BOOST on the right, filling from its foot up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fan {
    /// Inner and outer radius.
    pub r: [f32; 2],
    /// A cell's step and the gap at each of its ends (degrees).
    pub step: f32,
    pub gap: f32,
    /// The first cell's upper end, and the foot.
    pub first: f32,
    pub foot: f32,
}

impl Fan {
    /// The cells from the band down, each `[upper, lower]` end.
    pub fn cells(self) -> impl Iterator<Item = [f32; 2]> {
        (0_u8..16)
            .map(move |i| self.first + self.step * f32::from(i))
            .take_while(move |x| *x < self.foot - 0.5)
            .map(move |x| [x + self.gap, (x + self.step).min(self.foot) - self.gap])
    }
}

/// The lit part of a cell when the light reaches up to the angle `head`: a cell lights from its lower
/// end, and the leading one is cut where the value stands.
pub(super) fn lit(cell: [f32; 2], head: f32) -> Option<[f32; 2]> {
    (cell[1] - head > 0.05).then(|| [cell[0].max(head), cell[1]])
}

/// The band across the middle: half height, tip and the length of its pointed ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Band {
    pub half: f32,
    pub tip: f32,
    pub nose: f32,
}

/// Points on each quarter of the band's outline.
const NOSE_STEPS: usize = 9;
/// Points on the band's outline.
pub(super) const BAND_POINTS: usize = 4 * (NOSE_STEPS + 1);

impl Band {
    /// The outline grown by `g` px: straight flanks and two pointed arches.
    pub fn outline(self, g: f32) -> [Vec2; BAND_POINTS] {
        let k = self.half / 23.7;
        let (h, x0, t) = (self.half + g, self.tip - self.nose, self.tip + 1.5 * g);
        let end = Curve([
            vec2(x0, -h),
            vec2(x0 + 30.0 * k, -h),
            vec2(t - 12.0 * k, -10.2 * k - 0.6 * g),
            vec2(t, 0.0),
        ]);
        let mut out = [Vec2::ZERO; BAND_POINTS];
        for i in 0..=NOSE_STEPS {
            let p = end.at(i as f32 / NOSE_STEPS as f32);
            let n = 2 * NOSE_STEPS + 1;
            out[i] = p;
            out[n - i] = vec2(p.x, -p.y);
            out[n + 1 + i] = vec2(-p.x, -p.y);
            out[2 * n + 1 - i] = vec2(-p.x, p.y);
        }
        out
    }
}

/// The shift arrow inside each end of the band, given for the right-hand one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Arrow {
    /// Where it points, its head's length and half height.
    pub tip: f32,
    pub head: f32,
    pub half: f32,
    /// The tail's length, its half height at the head and at the end, and the end's chamfer.
    pub tail: f32,
    pub neck: f32,
    pub back: f32,
    pub end: f32,
    pub chamfer: f32,
}

/// Points on one flank of an arrow's head.
const HEAD_STEPS: usize = 8;
/// Points on the head's outline.
pub(super) const HEAD_POINTS: usize = 2 * HEAD_STEPS + 1;

impl Arrow {
    /// The x of the head's foot and of the tail's end.
    pub fn foot(self) -> f32 {
        self.tip - self.head
    }

    /// See [`Arrow::foot`].
    pub fn far(self) -> f32 {
        self.foot() - self.tail
    }

    /// The head's outline on `side` (-1 left, 1 right): two hollow flanks from the tip.
    pub fn head_outline(self, side: f32) -> [Vec2; HEAD_POINTS] {
        let (k, v) = (self.head / 35.1, self.half / 17.6);
        let flank = Curve([
            vec2(self.tip, 0.0),
            vec2(self.tip - 7.0 * k, -7.4 * v),
            vec2(self.foot() + 14.0 * k, -15.6 * v),
            vec2(self.foot(), -self.half),
        ]);
        let mut out = [Vec2::ZERO; HEAD_POINTS];
        for i in 0..=HEAD_STEPS {
            let p = flank.at(i as f32 / HEAD_STEPS as f32);
            out[i] = vec2(side * p.x, p.y);
            out[(HEAD_POINTS - i) % HEAD_POINTS] = vec2(side * p.x, -p.y);
        }
        // The two flanks share the tip; the foot closes the outline.
        out[0] = vec2(side * self.tip, 0.0);
        out
    }

    /// The tail's outline on `side`. It runs 0.4 px under the head, so no gap shows.
    pub fn tail_outline(self, side: f32) -> [Vec2; 6] {
        let (near, far) = (self.foot() + 0.4, self.far());
        [
            vec2(side * near, -self.neck),
            vec2(side * (far + self.chamfer), -self.back),
            vec2(side * far, -self.end),
            vec2(side * far, self.end),
            vec2(side * (far + self.chamfer), self.back),
            vec2(side * near, self.neck),
        ]
    }
}

/// The shield on the frame's side that meets the band from outside: nose, length and half height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shield {
    pub nose: f32,
    pub len: f32,
    pub half: f32,
}

/// Points on one flank of the shield, and on its outline.
const FLANK_STEPS: [usize; 3] = [3, 3, 7];
/// See [`FLANK_STEPS`].
pub(super) const SHIELD_POINTS: usize = 2 * (FLANK_STEPS[0] + FLANK_STEPS[1] + FLANK_STEPS[2] + 1);

impl Shield {
    /// The outline on `side`, traced off ref_02 (47.3 long, 17.9 half high there): a blunt chamfered
    /// back, two rounded shoulders and a pointed nose.
    pub fn outline(self, side: f32) -> [Vec2; SHIELD_POINTS] {
        let at = |d: f32, y: f32| vec2(side * (self.nose + (47.3 - d) * self.len / 47.3), y * self.half / 17.9);
        let back = Curve([at(0.0, 0.0), at(0.2, -3.4), at(1.8, -6.4), at(4.0, -9.6)]);
        let shoulder = Curve([at(8.6, -15.4), at(10.2, -17.3), at(11.8, -18.0), at(14.5, -17.9)]);
        let flank = Curve([at(14.5, -17.9), at(24.0, -17.6), at(38.0, -11.0), at(47.3, 0.0)]);
        let mut out = [Vec2::ZERO; SHIELD_POINTS];
        let half = SHIELD_POINTS / 2;
        for (i, q) in out.iter_mut().enumerate() {
            // Out along the upper flank from the back to the nose, and home along the lower one.
            let (k, sign) = if i < half {
                (i, 1.0)
            } else {
                (SHIELD_POINTS - 1 - i, -1.0)
            };
            let [a, b, c] = FLANK_STEPS;
            let p = if k < a {
                back.at(k as f32 / (a - 1) as f32)
            } else if k < a + b {
                shoulder.at((k - a) as f32 / (b - 1) as f32)
            } else {
                flank.at((k - a - b + 1) as f32 / (c + 1) as f32)
            };
            *q = vec2(p.x, p.y * sign);
        }
        out
    }
}

/// A cubic Bézier curve by its four control points.
struct Curve([Vec2; 4]);

impl Curve {
    fn at(&self, t: f32) -> Vec2 {
        let [a, b, c, d] = self.0;
        let u = 1.0 - t;
        a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t)
    }
}

/// Fixed-width figures: the middle of the group, cap height and the step from cell to cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Figures {
    pub at: Vec2,
    pub cap: f32,
    pub step: f32,
}

impl Figures {
    /// The middle of cell `i` of `n`.
    pub fn cell(self, i: usize, n: usize) -> Vec2 {
        let from_middle = i as f32 - (n.max(1) - 1) as f32 * 0.5;
        self.at + vec2(from_middle * self.step, 0.0)
    }
}

/// The trapezoid behind a numeral that completes the ring: half widths at the ring and inside, the
/// inner edge's y. The outer edge is the ring's own arc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tile {
    pub outer: f32,
    pub inner: f32,
    pub y: f32,
}

/// Points on a tile's arc.
const ARC_STEPS: usize = 12;
/// Points on a tile's outline.
pub(super) const TILE_POINTS: usize = ARC_STEPS + 3;

impl Tile {
    /// The outline on a ring of radius `r`; the arc bulges to the side the tile stands on.
    pub fn outline(self, r: f32) -> [Vec2; TILE_POINTS] {
        let end = (self.outer / r).clamp(-1.0, 1.0).asin();
        let out_y = self.y.signum();
        let mut out = [Vec2::ZERO; TILE_POINTS];
        for (i, q) in out.iter_mut().enumerate().take(ARC_STEPS + 1) {
            let a = end * (2.0 * i as f32 / ARC_STEPS as f32 - 1.0);
            *q = vec2(r * a.sin(), out_y * r * a.cos());
        }
        out[ARC_STEPS + 1] = vec2(self.inner, self.y);
        out[ARC_STEPS + 2] = vec2(-self.inner, self.y);
        out
    }
}

/// The lime circle: radius, stroke, the height it is cut level at, and its gap at the band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Circle {
    pub r: f32,
    pub width: f32,
    pub clip: f32,
    pub gap: f32,
}

impl Circle {
    /// The four arcs `[from, to]` (degrees): each runs from the band to where the cut hides it.
    pub fn arcs(self) -> [[f32; 2]; 4] {
        let cut = (self.clip / self.r).clamp(0.0, 1.0).acos().to_degrees();
        [
            [cut, 90.0 - self.gap],
            [90.0 + self.gap, 180.0 - cut],
            [180.0 + cut, 270.0 - self.gap],
            [270.0 + self.gap, 360.0 - cut],
        ]
    }
}

/// One of the two layouts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    pub revs: Revs,
    /// The ring's own row, and the finer one inside it (full layout only).
    pub fans: [Option<Fan>; 2],
    /// Where the fans' light stands at a full share.
    pub fan_top: f32,
    pub circle: Circle,
    pub band: Band,
    pub arrow: Arrow,
    pub shield: Shield,
    /// The gear's tile and numeral.
    pub gear_tile: Tile,
    pub gear: Figures,
    /// The speed's tile and figures.
    pub speed_tile: Tile,
    pub speed: Figures,
    /// The rpm figures, with four digits and with five.
    pub rpm: Figures,
    pub rpm_five: f32,
    /// The logo's zone.
    pub logo: Rect,
    /// The corner gauges' cells: inner and outer radius.
    pub corner: [f32; 2],
}

/// Board v5 final, the full layout.
pub(super) const FULL: Geom = Geom {
    revs: Revs {
        r: [169.2, 188.3],
        step: 9.0,
        gap: 0.7,
        top: 13.4,
    },
    fans: [
        Some(Fan {
            r: [169.2, 188.3],
            step: 9.0,
            gap: 0.7,
            first: 90.0,
            foot: 153.0,
        }),
        Some(Fan {
            r: [156.0, 166.8],
            step: 4.5,
            gap: 0.7,
            first: 99.0,
            foot: 153.0,
        }),
    ],
    fan_top: 96.0,
    circle: Circle {
        r: 210.9,
        width: 3.5,
        clip: 176.6,
        gap: 4.7,
    },
    band: Band {
        half: 23.7,
        tip: 189.0,
        nose: 61.0,
    },
    arrow: Arrow {
        tip: 179.5,
        head: 35.1,
        half: 17.6,
        tail: 19.8,
        neck: 11.5,
        back: 9.5,
        end: 3.0,
        chamfer: 5.3,
    },
    shield: Shield {
        nose: 196.2,
        len: 46.0,
        half: 17.2,
    },
    gear_tile: Tile {
        outer: 40.0,
        inner: 28.6,
        y: -128.5,
    },
    gear: Figures {
        at: Vec2 { x: 0.0, y: -156.5 },
        cap: 52.0,
        step: 0.0,
    },
    speed_tile: Tile {
        outer: 83.1,
        inner: 57.0,
        y: 115.4,
    },
    speed: Figures {
        at: Vec2 { x: 0.0, y: 142.0 },
        cap: 43.0,
        step: 39.6,
    },
    rpm: Figures {
        at: Vec2 { x: -4.0, y: 0.0 },
        cap: 38.8,
        step: 34.4,
    },
    rpm_five: 31.0,
    logo: Rect {
        min: Vec2 { x: -112.0, y: 32.0 },
        max: Vec2 { x: 112.0, y: 72.0 },
    },
    corner: [233.8, 257.2],
};

/// Board v5 final, the compact layout for tight binnacles.
pub(super) const COMPACT: Geom = Geom {
    revs: Revs {
        r: [231.0, 258.0],
        step: 9.5,
        gap: 0.55,
        top: 33.0,
    },
    fans: [
        Some(Fan {
            r: [231.0, 258.0],
            step: 9.5,
            gap: 0.55,
            first: 89.0,
            foot: 136.5,
        }),
        None,
    ],
    fan_top: 98.5,
    circle: Circle {
        r: 289.0,
        width: 4.8,
        clip: 242.0,
        gap: 4.7,
    },
    band: Band {
        half: 32.5,
        tip: 259.0,
        nose: 82.0,
    },
    arrow: Arrow {
        tip: 246.0,
        head: 44.0,
        half: 22.0,
        tail: 27.0,
        neck: 14.5,
        back: 12.0,
        end: 4.0,
        chamfer: 7.0,
    },
    shield: Shield {
        nose: 269.0,
        len: 63.0,
        half: 23.6,
    },
    gear_tile: Tile {
        outer: 126.7,
        inner: 96.0,
        y: -62.0,
    },
    gear: Figures {
        at: Vec2 { x: 0.0, y: -159.0 },
        cap: 168.0,
        step: 0.0,
    },
    speed_tile: Tile {
        outer: 162.4,
        inner: 139.0,
        y: 94.0,
    },
    speed: Figures {
        at: Vec2 { x: 0.0, y: 146.0 },
        cap: 88.0,
        step: 81.0,
    },
    rpm: Figures {
        at: Vec2 { x: 0.0, y: 0.0 },
        cap: 50.0,
        step: 45.0,
    },
    rpm_five: 40.7,
    logo: Rect {
        min: Vec2 { x: -146.0, y: 41.7 },
        max: Vec2 { x: 146.0, y: 85.7 },
    },
    corner: [321.0, 352.0],
};

/// The corner gauges' cells: six of them from 9 degrees off the shield, 6.18 degrees apart and 5.1 wide.
pub(super) const CORNER_CELLS: usize = 6;

/// The `[from, to]` angles of corner cell `i` (0 beside the shield), upper right.
pub(super) fn corner_cell(i: usize) -> [f32; 2] {
    let a = 90.0 - (9.0 + 6.18 * i as f32);
    [a - 2.55, a + 2.55]
}

/// How much of corner cell `i`'s light is on when its gauge stands at `share`: one cell is lit, and
/// between two cells they share the light.
pub(super) fn corner_light(i: usize, share: f32) -> f32 {
    let at = share.clamp(0.0, 1.0) * (CORNER_CELLS - 1) as f32;
    (1.0 - (at - i as f32).abs()).clamp(0.0, 1.0)
}

/// The curved labels' radius, and where each letter stands (degrees clockwise from 12).
pub(super) const LABEL_R: f32 = 147.0;
/// See [`LABEL_R`]: `POWER`, measured letter by letter on ref_01.
pub(super) const POWER_AT: [f32; 5] = [-107.0, -112.9, -119.6, -126.2, -131.9];
/// See [`LABEL_R`]: its unit in brackets.
pub(super) const POWER_UNIT_AT: [f32; 4] = [-137.0, -140.0, -144.4, -148.3];
/// See [`LABEL_R`]: `BOOST`.
pub(super) const BOOST_AT: [f32; 5] = [142.6, 136.8, 130.9, 125.2, 120.0];
/// See [`LABEL_R`]: its unit in brackets.
pub(super) const BOOST_UNIT_AT: [f32; 5] = [115.0, 112.0, 108.6, 105.6, 103.3];

/// A point at radius `r` and `deg` degrees clockwise from 12.
pub(super) fn polar(r: f32, deg: f32) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    vec2(r * s, -r * c)
}

/// How the full layout sits in `layout`: 1 and the pivot when it is given the cockpit envelope, else
/// the largest scale up to 1 that fits it, centred (another view, a thumbnail).
pub(super) fn place(layout: &Layout) -> (f32, Vec2) {
    let [x, y, w, h] = ENVELOPE;
    let own = Rect::from_xywh(PIVOT.x + x, PIVOT.y + y, w, h);
    let to = layout.envelope;
    let k = (to.width() / w).min(to.height() / h).min(1.0);
    if !(k.is_finite() && k > 0.0) || k >= 0.999 {
        return (1.0, PIVOT);
    }
    (k, to.center() + (PIVOT - own.center()) * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(points: &[Vec2]) -> Rect {
        let mut r = Rect::from_points(points[0], points[0]);
        for p in points {
            r = Rect::from_points(
                vec2(r.min.x.min(p.x), r.min.y.min(p.y)),
                vec2(r.max.x.max(p.x), r.max.y.max(p.y)),
            );
        }
        r
    }

    #[test]
    fn the_ring_has_the_boards_cells() {
        // Full: nine a side, the last one cut by the gear's tile; seven and twelve in each fan.
        let revs: Vec<_> = FULL.revs.cells().collect();
        assert_eq!(revs.len(), 9);
        assert!((revs[0][1] - 89.3).abs() < 1e-4 && (revs[0][0] - 81.7).abs() < 1e-4);
        assert!((revs[8][1] - 17.3).abs() < 1e-3 && (revs[8][0] - 13.4).abs() < 1e-4);
        let [Some(outer), Some(fine)] = FULL.fans else {
            panic!("the full layout has both rows");
        };
        assert_eq!((outer.cells().count(), fine.cells().count()), (7, 12));
        // Compact: six a side, and five in each fan.
        assert_eq!(COMPACT.revs.cells().count(), 6);
        assert_eq!(COMPACT.fans[0].map(|f| f.cells().count()), Some(5));
        assert_eq!(COMPACT.fans[1], None);
        for g in [FULL, COMPACT] {
            for c in g.revs.cells().chain(g.fans.into_iter().flatten().flat_map(Fan::cells)) {
                assert!(c[1] > c[0] && c[0] >= g.revs.top - 1e-4 && c[1] <= 153.0, "{c:?}");
            }
        }
    }

    #[test]
    fn a_cell_lights_from_its_lower_end_and_the_leading_one_is_cut() {
        let r = FULL.revs;
        assert!((r.head(0.0) - 90.0).abs() < 1e-4 && (r.head(2.0) - r.top).abs() < 1e-4);
        assert!(r.cells().all(|c| lit(c, r.head(0.0)).is_none()));
        for c in r.cells() {
            let Some(l) = lit(c, r.head(1.0)) else {
                panic!("{c:?} stays dark at the top of the scale");
            };
            assert!((l[0] - c[0]).abs() < 1e-4 && l[1] == c[1], "{c:?}: {l:?}");
        }
        // At any share the lit cells are the lowest ones, and only one of them is cut.
        for i in 0..=1000 {
            let head = r.head(i as f32 / 1000.0);
            let cells: Vec<_> = r.cells().map(|c| lit(c, head).map(|l| l[0] > c[0] + 1e-4)).collect();
            let dark = cells.iter().position(Option::is_none).unwrap_or(cells.len());
            assert!(cells[dark..].iter().all(Option::is_none), "{i}: {cells:?}");
            assert!(
                cells.iter().filter(|c| **c == Some(true)).count() <= 1,
                "{i}: {cells:?}"
            );
        }
    }

    #[test]
    fn only_a_small_piece_strobes() {
        // RL13: at most 42 px a side on screen with a pixel of soft edge on each side. The full layout
        // stands at 1.0, the compact one at 0.90 at most.
        for (g, k) in [(FULL, 1.0), (COMPACT, 0.90)] {
            for side in [-1.0, 1.0] {
                let b = bounds(&g.arrow.head_outline(side));
                assert!(b.width().max(b.height()) * k + 2.0 <= 42.0, "{b:?}");
                assert!((b.width() - g.arrow.head).abs() < 1e-3 && (b.height() - 2.0 * g.arrow.half).abs() < 1e-3);
                // Head and tail meet, and the arrow stands inside the band.
                let t = bounds(&g.arrow.tail_outline(side));
                assert!(t.width() > g.arrow.tail && t.height() < b.height());
                assert!(g.arrow.tip < g.band.tip && g.arrow.half < g.band.half);
            }
        }
    }

    #[test]
    fn the_outlines_are_the_boards() {
        let b = FULL.band.outline(0.0);
        let r = bounds(&b);
        assert!((r.max.x - 189.0).abs() < 1e-3 && (r.max.y - 23.7).abs() < 1e-3, "{r:?}");
        assert!((r.min + r.max).length() < 1e-3, "the band is not centred: {r:?}");
        // Its points run round once: consecutive ones are close, but for the two straight flanks.
        for i in 0..b.len() {
            let d = (b[(i + 1) % b.len()] - b[i]).length();
            assert!(d < 16.0 || (d - 256.0).abs() < 1.0, "{i}: {d}");
        }
        let s = bounds(&FULL.shield.outline(1.0));
        assert!(
            (s.min.x - 196.2).abs() < 1e-3 && (s.max.x - 242.2).abs() < 1e-3,
            "{s:?}"
        );
        assert!((s.max.y - 17.2).abs() < 0.15 && (s.min.y + 17.2).abs() < 0.15, "{s:?}");
        // The shield's nose stands just outside the band's tip.
        for g in [FULL, COMPACT] {
            assert!(g.shield.nose > g.band.tip && g.shield.nose - g.band.tip < 12.0);
        }
        // The tiles end on the ring.
        for g in [FULL, COMPACT] {
            for t in [g.gear_tile, g.speed_tile] {
                let r = bounds(&t.outline(g.revs.r[1]));
                assert!((r.min.y.abs().max(r.max.y.abs()) - g.revs.r[1]).abs() < 1e-3, "{r:?}");
                assert!((r.max.x - t.outer.max(t.inner)).abs() < 1e-3, "{r:?}");
            }
        }
    }

    #[test]
    fn one_corner_cell_is_lit_at_a_time() {
        for i in 0..=500 {
            let share = i as f32 / 500.0;
            let sum: f32 = (0..CORNER_CELLS).map(|c| corner_light(c, share)).sum();
            assert!((sum - 1.0).abs() < 1e-4, "{share}: {sum}");
        }
        assert_eq!(corner_light(0, 0.0), 1.0);
        assert_eq!(corner_light(5, 1.0), 1.0);
        assert!((corner_cell(5)[1] - corner_cell(0)[0]).abs() > 20.0);
    }

    #[test]
    fn every_figure_holds_its_size_and_its_place() {
        // The closing checklist's floors for the full layout, and `COMPACT-BOX.md`'s for the other.
        assert!(FULL.gear.cap >= 40.0 && FULL.speed.cap >= 17.7 && FULL.rpm.cap >= 17.7);
        assert!(COMPACT.gear.cap >= 168.0 && COMPACT.speed.cap >= 84.0 && COMPACT.rpm.cap >= 42.0);
        for g in [FULL, COMPACT] {
            // Four and five rpm figures (Russo One's digits are 0.81 of the cap wide) stay between the arrows.
            for (n, step) in [(4, g.rpm.step), (5, g.rpm_five)] {
                let half = 0.5 * ((n - 1) as f32 * step + 0.84 * g.rpm.cap);
                assert!(g.rpm.at.x.abs() + half < g.arrow.far(), "{n} figures: {half}");
                assert!(step > 0.78 * g.rpm.cap, "{n} figures touch");
            }
            // The speed stays on its tile, the gear on its own.
            assert!(g.speed.step + 0.42 * g.speed.cap < g.speed_tile.outer);
            assert!(g.gear.at.y - 0.5 * g.gear.cap > -g.revs.r[1] - 1.0);
            assert!(g.gear.at.y + 0.5 * g.gear.cap < g.gear_tile.y);
        }
        assert_eq!(FULL.speed.cell(1, 3), FULL.speed.at);
        assert!((FULL.rpm.cell(0, 4).x + 4.0 + 1.5 * 34.4).abs() < 1e-4);
    }

    #[test]
    fn the_layout_keeps_its_place_in_the_cockpit_and_shrinks_elsewhere() {
        let target = (3840, 2160);
        let mut layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, target);
        layout.envelope = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        assert_eq!(place(&layout), (1.0, PIVOT));
        layout.envelope = Rect::from_xywh(-360.0, -140.0, 720.0, 280.0);
        let (k, at) = place(&layout);
        assert!((k - 0.5).abs() < 1e-4);
        // Its envelope lands on the one given.
        assert!((at.y + (ENVELOPE[1] + ENVELOPE[3]) * k - 140.0).abs() < 1e-3, "{at:?}");
        for bad in [f32::NAN, 0.0, f32::INFINITY] {
            layout.envelope = Rect::from_xywh(0.0, 0.0, bad, bad);
            let (k, at) = place(&layout);
            assert!(
                k.is_finite() && k > 0.0 && at.x.is_finite() && at.y.is_finite(),
                "{bad}"
            );
        }
    }
}
