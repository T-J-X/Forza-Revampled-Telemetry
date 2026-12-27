//! Where everything on the glass stands: the geometry tables of board v5 final (`gen_full.mjs` and
//! `gen_compact.mjs`, `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\`) and the arithmetic of its
//! ring. Local px round the dash's pivot, y down; angles in degrees from 12 o'clock, clockwise, on
//! the right-hand side (the left mirrors them). Nothing here draws, and nothing keeps a state.

use fh6_kit::math::smoothstep;
use fh6_kit::{vec2, Layout, Rect, Vec2};

/// The two sides of everything that comes in pairs: left and right.
pub(super) const SIDES: [f32; 2] = [-1.0, 1.0];

/// Which of the two layouts a table describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Size {
    /// The car's own screen in its frame, for the open cockpit view.
    Full,
    /// The face alone, 1.37 times larger, for a car's own instrument opening.
    Compact,
}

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

    /// True for a cell that holds the angle `shift` or follows it; the ring's own top is no cell's.
    pub fn past(self, cell: [f32; 2], shift: f32) -> bool {
        cell[0] < shift - 0.01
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

/// The share of its light that the lit `part` of a cell shows: it comes up over the first degree and a
/// half. At full light its first pixel or two would stand on the cell's end as a white line.
pub(super) fn rise(cell: [f32; 2], part: [f32; 2]) -> f32 {
    const WHOLE: f32 = 1.5;
    smoothstep(0.0, WHOLE.min(cell[1] - cell[0]), part[1] - part[0])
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

/// How far an arrow's tail runs under its head (px): over one pixel on the screen at the least scale of
/// either layout. With less, both soft edges are thin at the join and the band shows through as a line.
const UNDER: f32 = 3.0;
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

    /// The tail's outline on `side`. It runs under the head by [`UNDER`].
    pub fn tail_outline(self, side: f32) -> [Vec2; 6] {
        let (near, far) = (self.foot() + UNDER, self.far());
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

/// The lime circle: radius, stroke, the height it is cut level at, and its gap at the band (degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Circle {
    pub r: f32,
    pub width: f32,
    pub clip: f32,
    pub gap: f32,
}

impl Circle {
    /// Where the arcs start: half a degree before the cut line meets their inner edge.
    fn start(self) -> f32 {
        let inner = self.r - 0.5 * self.width;
        (self.clip / inner).clamp(0.0, 1.0).acos().to_degrees() - 0.5
    }

    /// The four arcs `[from, to]` (degrees), from the band to just past the cut line.
    pub fn arcs(self) -> [[f32; 2]; 4] {
        let start = self.start();
        [
            [start, 90.0 - self.gap],
            [90.0 + self.gap, 180.0 - start],
            [180.0 + start, 270.0 - self.gap],
            [270.0 + self.gap, 360.0 - start],
        ]
    }

    /// The strips of ground that cut the arcs' ends off level, as the edge of the car's glass does.
    pub fn cuts(self) -> [Rect; 4] {
        let (inner, outer) = (self.r - 0.5 * self.width, self.r + 0.5 * self.width);
        let (s, c) = self.start().to_radians().sin_cos();
        // Two px more on the three sides that lie on the ground.
        let near = inner * s - 2.0;
        let far = (outer * outer - self.clip * self.clip).max(0.0).sqrt() + 2.0;
        let top = outer * c + 2.0;
        [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .map(|(x, y): (f32, f32)| Rect::from_points(vec2(x * near, y * self.clip), vec2(x * far, y * top)))
    }
}

/// The maker, and where its lettering stands in the shared art of its logo, which has the crest beside
/// it (`assets/logos/koenigsegg_dial.png`): the picture's size, the part to draw, and the letters' box.
pub(super) const MAKER: &str = "Koenigsegg";
pub(super) const MAKER_ART: (u32, u32) = (1024, 304);
pub(super) const MAKER_CUT: Rect = Rect {
    min: vec2(224.0, 96.0),
    max: vec2(1012.0, 230.0),
};
pub(super) const MAKER_BOX: Rect = Rect {
    min: vec2(240.9, 109.3),
    max: vec2(995.0, 215.5),
};
/// What the car's screen adds to the letters (photos 01 and 02), in the same px: the line under them, which
/// breaks at each g, and the dot that takes the i up to the K. Each: left and right end, top and foot.
pub(super) const MAKER_BARS: [[f32; 4]; 3] = [
    [239.7, 588.2, 197.9, 215.5],
    [674.2, 826.5, 197.9, 215.5],
    [569.2, 599.7, 109.3, 119.2],
];
/// The letters' lean: px to the right for each px up.
pub(super) const MAKER_LEAN: f32 = 0.11;

/// The panel behind the logo: a strip across the core whose ends lie on a circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Panel {
    pub r: f32,
    pub top: f32,
    pub foot: f32,
}

/// Points on each end of the panel, less one.
const END_STEPS: usize = 6;
/// Points on the panel's outline.
pub(super) const PANEL_POINTS: usize = 2 * (END_STEPS + 1);

impl Panel {
    /// The outline, clockwise from its upper right corner.
    pub fn outline(self) -> [Vec2; PANEL_POINTS] {
        let at = |y: f32| (y / self.r).clamp(-1.0, 1.0).asin();
        let (from, to) = (at(self.top), at(self.foot));
        let mut out = [Vec2::ZERO; PANEL_POINTS];
        for i in 0..=END_STEPS {
            let (s, c) = (from + (to - from) * i as f32 / END_STEPS as f32).sin_cos();
            out[i] = vec2(self.r * c, self.r * s);
            out[PANEL_POINTS - 1 - i] = vec2(-self.r * c, self.r * s);
        }
        out
    }
}

/// The bar from a shield to the edge of the glass, between two lime rails.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Horizon {
    /// Where it runs from and to.
    pub from: f32,
    pub to: f32,
    /// Its half height, and where its rails stand and how thick they are.
    pub half: f32,
    pub rail: f32,
    pub width: f32,
}

impl Horizon {
    /// The bar on `side`, then its two rails.
    pub fn bars(self, side: f32) -> [Rect; 3] {
        let strip =
            |y: f32, half: f32| Rect::from_points(vec2(side * self.from, y - half), vec2(side * self.to, y + half));
        let half = 0.5 * self.width;
        [strip(0.0, self.half), strip(-self.rail, half), strip(self.rail, half)]
    }
}

/// The upshift tell-tale: two chevrons one above the other, in the middle or on both sides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Chevrons {
    /// The middle of the pair; off the axis it has a mirror image.
    pub at: Vec2,
    /// A chevron's half width and height, the step between the two, their stroke and their halo.
    pub half: f32,
    pub height: f32,
    pub pitch: f32,
    pub width: f32,
    pub glow: f32,
}

impl Chevrons {
    /// Where the pairs stand.
    pub fn places(self) -> impl Iterator<Item = Vec2> {
        let mirror = (self.at.x != 0.0).then(|| vec2(-self.at.x, self.at.y));
        core::iter::once(self.at).chain(mirror)
    }

    /// The two chevrons of the pair at `at`, the upper one first.
    pub fn pair(self, at: Vec2) -> [[Vec2; 3]; 2] {
        [-0.5, 0.5].map(|k: f32| {
            let c = at + vec2(0.0, k * self.pitch);
            let foot = 0.5 * self.height;
            [
                c + vec2(-self.half, foot),
                c + vec2(0.0, -foot),
                c + vec2(self.half, foot),
            ]
        })
    }
}

/// A corner gauge's pictogram in its lime ring, given for the right-hand side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Icon {
    pub at: Vec2,
    /// The ring's radius and stroke.
    pub r: f32,
    pub width: f32,
    /// How large the pictogram is drawn, and where its parts stand in the ring at 1.0: the pedal, the
    /// x of the floor line under it, the brake disc.
    pub zoom: f32,
    pub pedal: Vec2,
    pub floor: f32,
    pub disc: Vec2,
}

/// One of the two layouts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    pub size: Size,
    /// Where the pivot stands in the view's local px at the layout's own scale.
    pub pivot: Vec2,
    /// The layout's outer bounds, the glass and the radius of its corners, all round the pivot.
    pub bounds: Rect,
    pub glass: Rect,
    pub corner_r: f32,
    /// The light of the glass and of the two tiles, as shares of the band's violet (0 is true black).
    pub ground: f32,
    pub tile: f32,
    pub revs: Revs,
    /// The ring's own row, and the finer one inside it (full layout only).
    pub fans: [Option<Fan>; 2],
    /// Where the fans' light stands at a full share.
    pub fan_top: f32,
    pub circle: Circle,
    /// The band, and the dark gap round it, which the limiter's rim lights up.
    pub band: Band,
    pub gap: f32,
    pub arrow: Arrow,
    pub shield: Shield,
    pub horizon: Horizon,
    /// The gear's tile and numeral.
    pub gear_tile: Tile,
    pub gear: Figures,
    pub chevrons: Chevrons,
    /// The speed's tile and figures, and its unit.
    pub speed_tile: Tile,
    pub speed: Figures,
    pub unit: Figures,
    /// The rpm figures, with four digits and with five.
    pub rpm: [Figures; 2],
    /// The logo's panel and zone. The kit pads the zone and lifts what stands in it by a fiftieth, and
    /// the art has a margin of its own: a wide word mark is 206 px long (268 in the compact layout), a
    /// badge 37 px tall (34), both in the middle of the panel.
    pub panel: Panel,
    pub logo: Rect,
    /// How long the maker's lettering is on its own cars: 198 px on the Jesko's screen (photo 03).
    pub maker: f32,
    /// The corner gauges' cells: inner and outer radius.
    pub corner: [f32; 2],
    /// The pictograms of the upper gauges, and of the lower ones where there is room for them.
    pub upper: Icon,
    pub lower: Option<Icon>,
}

/// Board v5 final, the full layout: the car's screen (5:3, as its 108 x 64.8 mm) in the cockpit envelope.
pub(super) const FULL: Geom = Geom {
    size: Size::Full,
    // Screen (1920, 1790); the cockpit's anchor is (1920, 1835).
    pivot: vec2(0.0, -45.0),
    bounds: Rect {
        min: vec2(-720.0, -275.0),
        max: vec2(720.0, 285.0),
    },
    glass: Rect {
        min: vec2(-320.0, -192.0),
        max: vec2(320.0, 192.0),
    },
    corner_r: 3.0,
    ground: 0.033,
    tile: 0.674,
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
    gap: 3.0,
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
    horizon: Horizon {
        from: 240.0,
        to: 320.0,
        half: 6.6,
        rail: 11.3,
        width: 3.4,
    },
    gear_tile: Tile {
        outer: 40.0,
        inner: 28.6,
        y: -128.5,
    },
    gear: Figures {
        at: vec2(0.0, -156.5),
        cap: 52.0,
        step: 0.0,
    },
    chevrons: Chevrons {
        at: vec2(0.0, -75.0),
        half: 25.0,
        height: 24.0,
        pitch: 22.0,
        width: 7.0,
        glow: 4.0,
    },
    speed_tile: Tile {
        outer: 83.1,
        inner: 57.0,
        y: 115.4,
    },
    speed: Figures {
        at: vec2(0.0, 142.0),
        cap: 43.0,
        step: 39.6,
    },
    unit: Figures {
        at: vec2(0.0, 175.5),
        cap: 12.0,
        step: 0.0,
    },
    // Five stand closer and further left: the last one would touch the `rpm` beside it.
    rpm: [
        Figures {
            at: vec2(-4.0, 0.0),
            cap: 38.8,
            step: 34.4,
        },
        Figures {
            at: vec2(-13.0, 0.0),
            cap: 35.0,
            step: 31.9,
        },
    ],
    panel: Panel {
        r: 137.3,
        top: 26.4,
        foot: 79.0,
    },
    logo: Rect {
        min: vec2(-115.5, 26.7),
        max: vec2(115.5, 79.3),
    },
    maker: 198.0,
    corner: [233.8, 257.2],
    upper: ICON,
    lower: Some(Icon {
        at: vec2(275.4, 128.0),
        ..ICON
    }),
};

/// The full layout's upper pictograms; the lower ones differ in their place only.
const ICON: Icon = Icon {
    at: vec2(275.4, -126.0),
    r: 27.7,
    width: 2.9,
    zoom: 1.0,
    pedal: vec2(-4.0, -2.0),
    floor: -4.0,
    disc: vec2(-4.0, -3.0),
};

/// Board v5 final, the compact layout for tight binnacles (`COMPACT-BOX.md`): the box is the glass.
pub(super) const COMPACT: Geom = Geom {
    size: Size::Compact,
    pivot: Vec2::ZERO,
    bounds: Rect {
        min: vec2(-600.0, -270.0),
        max: vec2(600.0, 270.0),
    },
    glass: Rect {
        min: vec2(-600.0, -270.0),
        max: vec2(600.0, 270.0),
    },
    corner_r: 80.0,
    ground: 0.0,
    tile: 0.506,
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
    gap: 4.0,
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
    // It ends outside the box, so that a turned one still reaches its edge.
    horizon: Horizon {
        from: 328.0,
        to: 630.0,
        half: 9.0,
        rail: 15.5,
        width: 4.6,
    },
    gear_tile: Tile {
        outer: 126.7,
        inner: 96.0,
        y: -62.0,
    },
    gear: Figures {
        at: vec2(0.0, -159.0),
        cap: 168.0,
        step: 0.0,
    },
    chevrons: Chevrons {
        at: vec2(158.0, -96.0),
        half: 25.0,
        height: 24.0,
        pitch: 23.0,
        width: 8.0,
        glow: 0.0,
    },
    speed_tile: Tile {
        outer: 162.4,
        inner: 139.0,
        y: 94.0,
    },
    speed: Figures {
        at: vec2(0.0, 146.0),
        cap: 88.0,
        step: 81.0,
    },
    unit: Figures {
        at: vec2(0.0, 223.0),
        cap: 42.0,
        step: 0.0,
    },
    rpm: [
        Figures {
            at: Vec2::ZERO,
            cap: 50.0,
            step: 45.0,
        },
        Figures {
            at: Vec2::ZERO,
            cap: 50.0,
            step: 45.0,
        },
    ],
    panel: Panel {
        r: 214.0,
        top: 39.5,
        foot: 88.0,
    },
    logo: Rect {
        min: vec2(-147.9, 40.3),
        max: vec2(147.9, 89.0),
    },
    maker: 258.0,
    corner: [321.0, 352.0],
    upper: Icon {
        at: vec2(377.0, -173.0),
        r: 43.0,
        width: 4.2,
        zoom: 1.62,
        pedal: vec2(1.0, 0.5),
        floor: 0.0,
        disc: vec2(-1.6, 1.6),
    },
    lower: None,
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

/// The ends of the full layout's four corner scales: place on the right-hand side, figure, and whether
/// it is printed in lime. The first two belong to the upper gauges.
pub(super) const ENDS: [(Vec2, &str, bool); 4] = [
    (vec2(236.0, -169.0), "100", true),
    (vec2(271.0, -40.0), "0", false),
    (vec2(272.0, 47.0), "2", true),
    (vec2(212.0, 173.0), "0", false),
];
/// Their cap height.
pub(super) const ENDS_CAP: f32 = 21.5;
/// The full layout's right-hand trip figures (the left ones mirror them), and its `rpm`.
pub(super) const TRIP: Figures = Figures {
    at: vec2(49.0, 97.0),
    cap: 24.0,
    step: 22.6,
};
/// See [`TRIP`].
pub(super) const RPM_WORD: Figures = Figures {
    at: vec2(88.0, 13.6),
    cap: 12.0,
    step: 0.0,
};
/// The compact layout's `BOOST` (`POWER` mirrors it).
pub(super) const NAME: Figures = Figures {
    at: vec2(410.0, 150.0),
    cap: 42.0,
    step: 0.0,
};
/// How wide two gear digits are set, and how far left, in caps, so that they stand in the tile.
pub(super) const TWO_DIGITS: (f32, f32) = (0.74, -2.0 / 168.0);

/// The cap height of the full layout's small print.
pub(super) const SMALL_CAP: f32 = 12.0;
/// The curved labels' radius, and where each letter stands (degrees clockwise from 12).
pub(super) const LABEL_R: f32 = 147.0;
/// See [`LABEL_R`]: `POWER`, measured letter by letter on ref_01.
pub(super) const POWER_AT: [f32; 5] = [-107.0, -112.9, -119.6, -126.2, -131.9];
/// See [`LABEL_R`]: its unit in brackets, `(kW)` as measured.
pub(super) const KW_AT: [f32; 4] = [-137.0, -140.0, -144.4, -148.3];
/// See [`LABEL_R`]: `(hp)`, spaced as closely as `(kW)` is.
pub(super) const HP_AT: [f32; 4] = [-137.0, -139.9, -143.7, -146.6];
/// See [`LABEL_R`]: `BOOST`.
pub(super) const BOOST_AT: [f32; 5] = [142.6, 136.8, 130.9, 125.2, 120.0];
/// See [`LABEL_R`]: its unit in brackets.
pub(super) const BAR_AT: [f32; 5] = [115.0, 112.0, 108.6, 105.6, 103.3];

/// A point at radius `r` and `deg` degrees clockwise from 12.
pub(super) fn polar(r: f32, deg: f32) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    vec2(r * s, -r * c)
}

impl Geom {
    /// Where the pivot stands in `layout`, and the scale: the layout's own place at 1.0 when the envelope
    /// holds it there, else the largest scale up to 1 that fits it, centred (a binnacle, a thumbnail).
    pub fn place(&self, layout: &Layout) -> (f32, Vec2) {
        let own = Rect::from_points(self.pivot + self.bounds.min, self.pivot + self.bounds.max);
        let to = layout.envelope;
        let k = (to.width() / own.width()).min(to.height() / own.height());
        let inside = |a: Vec2, b: Vec2| a.x <= b.x + 0.5 && a.y <= b.y + 0.5;
        if !(k.is_finite() && k > 0.0) || (inside(to.min, own.min) && inside(own.max, to.max)) {
            return (1.0, self.pivot);
        }
        let k = k.min(1.0);
        (k, to.center() + (self.pivot - own.center()) * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::logo;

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
    fn a_cells_light_comes_up_with_its_lit_part() {
        for g in [FULL, COMPACT] {
            for c in g.revs.cells().chain(g.fans.into_iter().flatten().flat_map(Fan::cells)) {
                assert!((rise(c, c) - 1.0).abs() < 1e-4, "{c:?} lit whole");
                // The first pixel, 0.32 degrees of the ring, stays close to the dark cell under it.
                assert!(rise(c, [c[1] - 0.32, c[1]]) < 0.24, "{c:?}");
                let light = |i: i32| rise(c, [c[1] - i as f32 * 0.01, c[1]]);
                assert!((0..150).all(|i| light(i + 1) >= light(i) && light(i + 1) - light(i) < 0.02));
            }
        }
    }

    #[test]
    fn only_the_cells_from_the_shift_point_on_take_its_colour() {
        for r in [FULL.revs, COMPACT.revs] {
            let last = r.cells().count() - 1;
            // No shift cue: the zone is the whole scale, and no cell is past it (RL17).
            assert!(r.cells().all(|c| !r.past(c, r.head(1.0))));
            // The board's car, 8,200 of 8,500 rpm: the cells the shift point stands in or under.
            let shift = r.head(8_200.0 / 8_500.0);
            let lime: Vec<_> = r.cells().map(|c| r.past(c, shift)).collect();
            assert!(lime[last] && !lime[0], "{lime:?}");
            assert!(lime.iter().skip_while(|c| !**c).all(|c| *c), "{lime:?}");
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
                // Over a whole pixel at the host's least scale (`binnacle.rs`), and hidden there.
                assert!((t.width() - g.arrow.tail) * 0.42 > 1.0 && UNDER < 0.2 * g.arrow.head);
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

    /// The glass turns about the ring's own middle, so its upper edge keeps one distance to the gear's
    /// tile, which stands still.
    #[test]
    fn the_glass_turns_over_the_gears_tile_at_one_distance() {
        for deg in [-4.0_f32, 0.0, 4.0] {
            let (s, c) = deg.to_radians().sin_cos();
            let top = FULL.gear_tile.outline(FULL.revs.r[1]).into_iter();
            // The tile as the leaning glass sees it: turned back.
            let highest = top.map(|q| q.y * c - q.x * s).fold(f32::INFINITY, f32::min);
            let gap = highest - FULL.glass.min.y;
            assert!((gap - 3.7).abs() < 0.05, "{deg}: {gap}");
        }
    }

    #[test]
    fn the_lime_circle_is_cut_level() {
        for g in [FULL, COMPACT] {
            let (c, half) = (g.circle, 0.5 * g.circle.width);
            for ([from, to], cut) in c.arcs().into_iter().zip(c.cuts()) {
                assert!(to > from && to - from < 90.0);
                // What stands past the line at the arc's cut end lies under the strip, and what stands
                // short of it does not.
                let end = if (from - 90.0).rem_euclid(180.0) < 10.0 {
                    to
                } else {
                    from
                };
                for k in 0..=40 {
                    let deg = end + (k as f32 / 40.0) * 4.0 * if end == from { 1.0 } else { -1.0 };
                    for r in [c.r - half, c.r, c.r + half] {
                        let q = polar(r, deg);
                        let under = q.x >= cut.min.x && q.x <= cut.max.x && q.y >= cut.min.y && q.y <= cut.max.y;
                        if (q.y.abs() - c.clip).abs() > 1e-3 {
                            assert_eq!(under, q.y.abs() > c.clip, "{deg}: {q:?} {cut:?}");
                        }
                    }
                }
                // The strip touches nothing of the core.
                let near = vec2(
                    cut.min.x.abs().min(cut.max.x.abs()),
                    cut.min.y.abs().min(cut.max.y.abs()),
                );
                assert!(near.length() > g.revs.r[1] + 10.0);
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
        let floors = [
            (FULL.gear, 40.0),
            (FULL.speed, 17.7),
            (FULL.rpm[0], 17.7),
            (FULL.rpm[1], 17.7),
            (TRIP, 17.7),
            (COMPACT.gear, 168.0),
            (COMPACT.speed, 84.0),
            (COMPACT.rpm[0], 42.0),
            (COMPACT.rpm[1], 42.0),
            (COMPACT.unit, 42.0),
            (NAME, 42.0),
        ];
        for (figures, floor) in floors {
            assert!(figures.cap >= floor, "{figures:?} is under {floor}");
        }
        for g in [FULL, COMPACT] {
            // Four and five rpm figures stay between the arrows, and two of Russo One's widest digit, the
            // 4 with 0.886 of the cap, do not touch.
            const WIDEST: f32 = 0.886;
            for (n, f) in [4, 5].into_iter().zip(g.rpm) {
                let half = 0.5 * ((n - 1) as f32 * f.step + WIDEST * f.cap);
                assert!(f.at.x.abs() + half < g.arrow.far(), "{n} figures: {half}");
                assert!(f.step > WIDEST * f.cap, "{n} figures touch");
                // `rpm` is 2.02 em wide, at 0.7 of an em to the cap.
                let word = RPM_WORD.at.x - 0.5 * 2.02 * RPM_WORD.cap / 0.7;
                assert!(
                    g.size == Size::Compact || f.at.x + half + 4.0 < word,
                    "{n} figures: {half}"
                );
            }
            // The speed stays on its tile, the gear on its own.
            assert!(g.speed.step + 0.42 * g.speed.cap < g.speed_tile.outer);
            assert!(g.gear.at.y - 0.5 * g.gear.cap > -g.revs.r[1] - 1.0);
            assert!(g.gear.at.y + 0.5 * g.gear.cap < g.gear_tile.y);
        }
        assert_eq!(FULL.speed.cell(1, 3), FULL.speed.at);
        assert!((FULL.rpm[0].cell(0, 4).x + 4.0 + 1.5 * 34.4).abs() < 1e-4);
    }

    #[test]
    fn a_layout_keeps_its_place_in_the_cockpit_and_shrinks_elsewhere() {
        let target = (3840, 2160);
        let mut layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, target);
        layout.envelope = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let g = FULL;
        assert_eq!(g.place(&layout), (1.0, vec2(0.0, -45.0)));
        // A larger opening leaves it where the host put it, a smaller one shrinks it.
        layout.envelope = Rect::from_xywh(-900.0, -400.0, 1800.0, 800.0);
        assert_eq!(g.place(&layout), (1.0, g.pivot));
        layout.envelope = Rect::from_xywh(-360.0, -140.0, 720.0, 280.0);
        let (k, at) = g.place(&layout);
        assert!(k < 0.61 && (at + g.bounds.min * k).y >= -140.01 && (at + g.bounds.max * k).y <= 140.01);
        assert!((at + g.bounds.min * k).x >= -360.01 && (at + g.bounds.max * k).x <= 360.01);
        for bad in [f32::NAN, 0.0, f32::INFINITY] {
            layout.envelope = Rect::from_xywh(0.0, 0.0, bad, bad);
            let (k, at) = g.place(&layout);
            assert!(
                k.is_finite() && k > 0.0 && at.x.is_finite() && at.y.is_finite(),
                "{bad}"
            );
        }
    }

    #[test]
    fn every_part_stands_on_the_glass_of_its_layout() {
        for g in [FULL, COMPACT] {
            let on_glass = |p: Vec2| p.x.abs() <= g.glass.max.x && p.y >= g.glass.min.y && p.y <= g.glass.max.y;
            for side in SIDES {
                assert!(g.shield.outline(side).into_iter().all(on_glass));
                for icon in [Some(g.upper), g.lower].into_iter().flatten() {
                    let reach = icon.r + 0.5 * icon.width;
                    let at = vec2(side * icon.at.x, icon.at.y);
                    assert!(
                        on_glass(at - Vec2::splat(reach)) && on_glass(at + Vec2::splat(reach)),
                        "{icon:?}"
                    );
                }
                // The bar begins under the shield and reaches the edge of the glass, or runs past it.
                let [bar, rails @ ..] = g.horizon.bars(side);
                assert!(bar.width() >= g.glass.max.x - g.horizon.from - 1e-3 && bar.height() > 0.0);
                assert!(g.horizon.from < g.shield.nose + g.shield.len);
                assert!(rails[0].max.y < bar.min.y && rails[1].min.y > bar.max.y);
            }
            // The panel stands under the band and over the speed's tile, the logo in it.
            let panel = bounds(&g.panel.outline());
            assert!(panel.min.y > g.band.half && panel.max.y < g.speed_tile.y && panel.max.x < g.revs.r[0]);
            // Any logo keeps 5 px from the panel's edge: a square badge is the tallest, a long word mark the
            // widest, and one in between comes nearest to the round ends. So does the maker's lettering.
            let holds = |r: Rect| {
                r.min.y >= g.panel.top + 5.0
                    && r.max.y <= g.panel.foot - 5.0
                    && vec2(r.max.x, r.max.y).length() <= g.panel.r - 5.0
            };
            for size in [(1024, 1024), (1024, 256), (1024, 188), (1024, 95)] {
                assert!(holds(logo::fit(g.logo, size)), "{size:?}");
            }
            let letters = MAKER_BOX.size() * (g.maker / MAKER_BOX.width());
            let letters = Rect::from_center_size(logo::fit(g.logo, MAKER_ART).center(), letters);
            assert!(holds(letters), "{letters:?}");
        }
        // Full: the chevrons stand between the gear's tile and the band; compact: beside the numeral.
        for (g, places) in [(FULL, 1), (COMPACT, 2)] {
            assert_eq!(g.chevrons.places().count(), places);
            for at in g.chevrons.places() {
                let b = bounds(g.chevrons.pair(at).as_flattened());
                let edge = 0.5 * g.chevrons.width;
                assert!(b.max.y + edge < -g.band.half - g.gap, "{b:?}");
                assert!(
                    b.min.y - edge > if places == 1 { g.gear_tile.y } else { g.gear.at.y },
                    "{b:?}"
                );
            }
        }
    }
}
