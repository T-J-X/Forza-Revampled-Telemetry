//! Where everything sits (local 4K px round the anchor, y down) and what the two scales read.
//!
//! One [`Geom`] per layout, measured off board R8.2: [`COCKPIT`] fills the cockpit envelope,
//! [`COMPACT`] the 1200 x 540 box of a car's instrument opening. The compact one is drawn anew and
//! never the big one shrunk: larger labels, two ticks per numeral step and no numerals.
use fh6_kit::cluster::MIN_LIMITER_RPM;
use fh6_kit::math::finite_or;
use fh6_kit::{vec2, Rect, SpeedUnit, Vec2};

/// Both scales start here and run this far (degrees, clockwise from 3 o'clock).
pub(super) const SCALE_START: f32 = 139.5;
pub(super) const SCALE_SWEEP: f32 = 261.0;
/// The fuel arc at the foot of the speed dial fills from its left end (degrees).
pub(super) const FUEL_START: f32 = 49.0;
pub(super) const FUEL_SWEEP: f32 = 82.0;
/// Half the angle of the top-speed mark (degrees).
pub(super) const TOP_MARK_HALF: f32 = 0.8;

/// One kind of tick: its outer end, how far it runs inwards, its width, and whether it takes the
/// fainter grey ahead of the light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tick {
    pub r: f32,
    pub length: f32,
    pub width: f32,
    pub faint: bool,
}

impl Tick {
    const fn new(r: f32, length: f32, width: f32) -> Self {
        Self {
            r,
            length,
            width,
            faint: false,
        }
    }

    const fn faint(r: f32, length: f32, width: f32) -> Self {
        Self {
            faint: true,
            ..Self::new(r, length, width)
        }
    }
}

/// The ticks of a layout: `per_step` of them from one numeral to the next, on both dials. Every
/// `long_every`th is a `long` one, and the first stands at 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ticks {
    pub long: Tick,
    pub short: Tick,
    /// The fine ones round the inner edge of the scale.
    pub fine: Option<Tick>,
    pub per_step: u32,
    pub long_every: u32,
}

/// A band round a dial's centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Band {
    pub r: f32,
    pub width: f32,
}

/// A run of text: cap height and the height of its middle over the centre of its part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Line {
    pub cap: f32,
    pub y: f32,
}

/// The readout at the foot of a dial: the cap height of the value, that of its label and its unit,
/// and the baseline all three stand on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Foot {
    pub value: f32,
    pub label: f32,
    pub baseline: f32,
}

/// What both dials share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dial {
    /// Half the side of the rendered pictures, and the radius of the body in them.
    pub picture: f32,
    pub body: f32,
    /// The lit floor of the scale, inner and outer radius.
    pub floor: (f32, f32),
    /// The black disc under the figures.
    pub core: f32,
    /// The edge of the crystal, where it sits in the lip.
    pub crystal: f32,
    /// How much of the rendered light on the crystal shows.
    pub gleam: f32,
    pub ticks: Ticks,
    /// The numerals: their radius and cap heights on the speed and the rev dial.
    pub numerals: Option<(f32, [f32; 2])>,
    /// The ring round the figure that follows the value, and the one that closes at the shift.
    pub accent: Band,
    pub shift: Band,
    /// On the limiter the ring stands in blocks, as deep as this (RL20). They start 10 px or more from
    /// every gear the car can drive in.
    pub limiter: Band,
    /// The fuel arc: its track, and the width of the fill.
    pub fuel: (Band, f32),
    /// The mark at the top speed of the session: inner and outer radius.
    pub top_mark: Option<(f32, f32)>,
}

impl Dial {
    /// The part of the floor on which nothing stands and no light moves, inner and outer radius:
    /// the edges of the lips end this far into it.
    pub fn level_floor(&self) -> (f32, f32) {
        (self.floor.0 + 5.6, self.floor.1 - 5.6)
    }
}

/// The island: the glass capsule and the light in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Capsule {
    pub y: f32,
    pub height: f32,
    /// Half its width at rest and fully open.
    pub half: (f32, f32),
    /// The light stops this far from each end and is this high.
    pub inset: f32,
    pub light: f32,
    /// The piece in the middle that strobes on the limiter, and the gap on each side of it.
    pub strobe: Vec2,
    pub gap: f32,
}

/// The car seen from above. Everything about it scales with `length`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CarView {
    pub center: Vec2,
    pub length: f32,
    /// How much a fully loaded tyre widens its pool, and the light of a pool without load.
    pub pool_grow: f32,
    pub pool_rest: f32,
}

impl CarView {
    /// The rendered car is 4.62 m long in a picture of 2.308 x 4.90 m.
    const CAR_M: f32 = 4.62;
    const PICTURE_M: Vec2 = Vec2 { x: 2.308, y: 4.90 };
    /// The tyres from the middle and behind the nose, in metres.
    const TYRE_X_M: f32 = 0.86;
    const AXLES_M: [f32; 2] = [0.98, 3.60];

    fn px_per_m(&self) -> f32 {
        self.length / Self::CAR_M
    }

    /// Where the rendered pictures go.
    pub fn picture(&self) -> Rect {
        Rect::from_center_size(self.center, Self::PICTURE_M * self.px_per_m())
    }

    /// The middle of tyre `i` (front left, front right, rear left, rear right).
    pub fn tyre(&self, i: usize) -> Vec2 {
        let k = self.px_per_m();
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let axle = Self::AXLES_M[usize::from(i > 1)];
        self.center + vec2(side * Self::TYRE_X_M * k, axle * k - 0.5 * self.length)
    }
}

/// The clear pane between the dials and the figures in it (the full layout only).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pane {
    pub rect: Rect,
    pub radius: f32,
    /// The tyre temperatures: their distance from the middle, the figure and the unit under it,
    /// each measured from the tyre's own height.
    pub temp_x: f32,
    pub temp: Line,
    pub temp_unit: Line,
    /// The G figure.
    pub g: Line,
}

/// One layout. The dials mirror each other: the speed on the left, the revs on the right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    dial_x: f32,
    dial_y: f32,
    pub dial: Dial,
    /// The speed and its unit, the gear and the word under it, and the readout at the foot of each
    /// dial.
    pub speed: Line,
    /// The speed is set in the heavier face, for a dash drawn at less than half its size.
    pub heavy_speed: bool,
    pub unit: Line,
    pub gear: Line,
    /// A gear of two figures: small enough to stand clear of the ring, on the same line.
    pub gear_two: Line,
    pub drive: Option<Line>,
    pub foot: Option<Foot>,
    pub island: Capsule,
    pub pane: Option<Pane>,
    pub car: CarView,
    pub logo: Rect,
}

impl Geom {
    pub fn speed_center(&self) -> Vec2 {
        vec2(-self.dial_x, self.dial_y)
    }

    pub fn rev_center(&self) -> Vec2 {
        vec2(self.dial_x, self.dial_y)
    }
}

/// A rectangle from its middle and its size (`Rect::from_center_size` is not `const`).
const fn around(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        min: Vec2 {
            x: x - 0.5 * width,
            y: y - 0.5 * height,
        },
        max: Vec2 {
            x: x + 0.5 * width,
            y: y + 0.5 * height,
        },
    }
}

/// The full layout (board R8.2, cockpit).
pub(super) const COCKPIT: Geom = Geom {
    dial_x: 472.0,
    dial_y: -30.0,
    dial: Dial {
        picture: 250.0,
        body: 244.0,
        floor: (132.4, 203.6),
        core: 124.0,
        crystal: 220.6,
        gleam: 1.0,
        ticks: Ticks {
            long: Tick::new(202.5, 14.0, 3.6),
            short: Tick::faint(202.5, 7.0, 1.9),
            fine: Some(Tick::faint(139.8, 5.6, 1.6)),
            per_step: 10,
            long_every: 5,
        },
        numerals: Some((165.0, [18.5, 23.0])),
        accent: Band { r: 117.5, width: 5.0 },
        shift: Band { r: 115.5, width: 9.0 },
        limiter: Band { r: 112.5, width: 15.0 },
        fuel: (Band { r: 210.3, width: 7.0 }, 5.0),
        top_mark: Some((186.0, 206.5)),
    },
    speed: Line { cap: 80.0, y: 0.0 },
    heavy_speed: false,
    unit: Line { cap: 22.0, y: 66.0 },
    gear: Line { cap: 124.0, y: -22.0 },
    gear_two: Line { cap: 106.0, y: -13.0 },
    drive: Some(Line { cap: 22.0, y: 66.0 }),
    foot: Some(Foot {
        value: 29.0,
        label: 22.0,
        baseline: 175.5,
    }),
    island: Capsule {
        y: -290.0,
        height: 40.0,
        half: (92.0, 400.0),
        inset: 16.0,
        light: 12.0,
        strobe: vec2(36.0, 14.0),
        gap: 8.0,
    },
    pane: Some(Pane {
        rect: around(0.0, -18.0, 426.0, 396.0),
        radius: 58.0,
        temp_x: 138.0,
        temp: Line { cap: 27.0, y: -13.0 },
        temp_unit: Line { cap: 22.0, y: 21.0 },
        g: Line { cap: 24.0, y: 140.0 },
    }),
    car: CarView {
        center: vec2(0.0, -46.0),
        length: 292.0,
        pool_grow: 30.0,
        pool_rest: 0.22,
    },
    logo: around(0.0, 222.0, 220.0, 36.0),
};

/// The compact layout (board R8.2, compact), for a car's own instrument opening.
pub(super) const COMPACT: Geom = Geom {
    dial_x: 352.0,
    dial_y: 38.0,
    dial: Dial {
        picture: 250.0,
        body: 229.2,
        floor: (143.5, 188.7),
        core: 136.0,
        crystal: 205.7,
        // Drawn at half its size and less, where a gleam behind the gear costs it contrast.
        gleam: 0.55,
        ticks: Ticks {
            long: Tick::new(186.0, 26.0, 7.0),
            short: Tick::new(186.0, 13.0, 4.5),
            fine: None,
            per_step: 2,
            long_every: 2,
        },
        numerals: None,
        accent: Band { r: 129.0, width: 8.0 },
        shift: Band { r: 126.5, width: 13.0 },
        limiter: Band { r: 124.5, width: 17.0 },
        fuel: (Band { r: 194.8, width: 8.2 }, 6.2),
        top_mark: None,
    },
    speed: Line { cap: 84.0, y: -18.0 },
    heavy_speed: true,
    unit: Line { cap: 42.0, y: 62.0 },
    gear: Line { cap: 172.0, y: 0.0 },
    gear_two: Line { cap: 138.0, y: 0.0 },
    drive: None,
    foot: None,
    island: Capsule {
        y: -238.0,
        height: 54.0,
        half: (88.0, 414.0),
        inset: 21.0,
        light: 17.0,
        strobe: vec2(42.0, 19.0),
        gap: 10.0,
    },
    pane: None,
    car: CarView {
        center: vec2(0.0, 26.0),
        length: 304.0,
        pool_grow: 26.0,
        pool_rest: 0.25,
    },
    logo: around(0.0, 230.0, 240.0, 24.0),
};

/// What a dial reads: from 0 to `top`, a numeral every `step`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    pub top: f32,
    pub step: f32,
    /// How many of the scale's units one unit of a numeral stands for.
    per_numeral: f32,
    /// How many fine ticks run round its inner edge.
    pub fine: u32,
}

impl Scale {
    /// The rev scale of a car: a numeral every 1,000 rpm (every 2,000 above a 12,000 limiter, so
    /// that they keep their distance), up to the first numeral at or over the limiter.
    pub fn revs(limiter_rpm: f32) -> Self {
        let limiter = finite_or(limiter_rpm, 0.0);
        // No limiter in the packet yet (a menu): an 8,000 rpm scale without a zone.
        let limiter = if limiter < MIN_LIMITER_RPM { 8_000.0 } else { limiter };
        let step = if limiter <= 12_000.0 {
            1_000.0
        } else if limiter <= 28_000.0 {
            2_000.0
        } else {
            5_000.0
        };
        let steps = (limiter / step).ceil().clamp(1.0, 20.0);
        Self {
            top: steps * step,
            step,
            per_numeral: 1_000.0,
            fine: steps as u32 * 10,
        }
    }

    /// The speed scale. It ends at 220 mph, as the real display's; the figure goes on.
    pub fn speed(unit: SpeedUnit) -> Self {
        let (top, step, fine) = match unit {
            SpeedUnit::Mph => (220.0, 20.0, 110),
            SpeedUnit::Kmh => (360.0, 40.0, 90),
        };
        Self {
            top,
            step,
            per_numeral: 1.0,
            fine,
        }
    }

    /// How many steps it has; its numerals run from 0 to this one.
    pub fn steps(&self) -> u32 {
        (self.top / self.step).round() as u32
    }

    /// The numeral at step `i`.
    pub fn numeral(&self, i: u32) -> i64 {
        (i as f32 * self.step / self.per_numeral).round() as i64
    }

    /// The angle of `value` (degrees), held on the scale.
    pub fn angle(&self, value: f32) -> f32 {
        SCALE_START + SCALE_SWEEP * (finite_or(value, 0.0) / self.top).clamp(0.0, 1.0)
    }

    /// The angle of step `i` (degrees).
    pub fn step_angle(&self, i: u32) -> f32 {
        SCALE_START + SCALE_SWEEP * i as f32 / self.steps().max(1) as f32
    }
}

/// The "4" of Inter Tight Bold as one outline and its counter, in font units (y up).
///
/// The font builds it from two contours that overlap, and the kit's glyph atlas (64 px per em)
/// nicks the edges where they cross. That shows at the size of the gear, so the gear draws its 4
/// from these points.
const FOUR: [(f32, f32); 11] = [
    (64.8, 261.6),
    (64.8, 509.2),
    (686.4, 1490.0),
    (1080.8, 1490.0),
    (1080.8, 514.0),
    (1265.6, 514.0),
    (1265.6, 261.6),
    (1080.8, 261.6),
    (1080.8, 0.0),
    (779.2, 0.0),
    (779.2, 261.6),
];
const FOUR_COUNTER: [(f32, f32); 5] = [
    (381.2, 514.0),
    (381.2, 526.0),
    (773.2, 1146.0),
    (785.2, 1146.0),
    (785.2, 514.0),
];
/// The height of that face's capitals, and the width its "4" takes in a line (font units).
const FOUR_CAP: f32 = 1490.0;
const FOUR_ADVANCE: f32 = 1321.0;

/// The outline and the counter of the "4" at cap height `cap`, placed round the origin as centred
/// text is.
pub(super) fn four(cap: f32) -> ([Vec2; 11], [Vec2; 5]) {
    let at = |(x, y): (f32, f32)| vec2(x - 0.5 * FOUR_ADVANCE, 0.5 * FOUR_CAP - y) * (cap / FOUR_CAP);
    (FOUR.map(at), FOUR_COUNTER.map(at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::cluster::effective_shift_rpm;

    #[test]
    fn the_outlined_four_is_a_cap_high_and_holds_its_counter() {
        let (outline, counter) = four(160.0);
        let span = |points: &[Vec2]| {
            let (first, rest) = points.split_first().expect("an outline has points");
            rest.iter()
                .fold((*first, *first), |(lo, hi), p| (lo.min(*p), hi.max(*p)))
        };
        let (lo, hi) = span(&outline);
        assert!((lo.y + 80.0).abs() < 1e-3 && (hi.y - 80.0).abs() < 1e-3);
        assert!(hi.x - lo.x < 160.0 * FOUR_ADVANCE / FOUR_CAP, "inside its own width");
        let (inner_lo, inner_hi) = span(&counter);
        assert!(inner_lo.x > lo.x && inner_lo.y > lo.y && inner_hi.x < hi.x && inner_hi.y < hi.y);
    }

    /// How far a layout's own parts reach.
    fn reach(g: &Geom) -> Rect {
        let dial = |c: Vec2| Rect::from_center_size(c, vec2(2.0, 2.0) * g.dial.body);
        let island = around(0.0, g.island.y, 2.0 * g.island.half.1, g.island.height);
        let mut all = dial(g.speed_center()).union(&dial(g.rev_center()));
        for part in [island, g.logo, g.car.picture()] {
            all = all.union(&part);
        }
        g.pane.map_or(all, |pane| all.union(&pane.rect))
    }

    #[test]
    fn the_full_layout_stays_in_the_cockpit_envelope() {
        // 1440 x 560 round (1920, 1795): 40 px over the anchor.
        let r = reach(&COCKPIT);
        assert!(r.min.x >= -720.0 && r.max.x <= 720.0, "{r:?}");
        assert!(r.min.y >= -320.0 && r.max.y <= 240.0, "{r:?}");
    }

    #[test]
    fn the_compact_layout_stays_in_its_box_and_keeps_its_smallest_sizes() {
        // 1200 x 540, corners 80 (D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md).
        let g = &COMPACT;
        let r = reach(g);
        assert!(r.min.x >= -600.0 && r.max.x <= 600.0, "{r:?}");
        assert!(r.min.y >= -270.0 && r.max.y <= 270.0, "{r:?}");
        // The round dials keep clear of the box's round corners.
        let corner = vec2(520.0, 190.0);
        for c in [g.speed_center(), g.rev_center()] {
            let far = vec2(c.x.abs(), c.y) - corner;
            assert!(far.length() + g.dial.body < 80.0 + corner.length(), "{c:?}");
            for i in 0..90 {
                let p = Vec2::polar(vec2(c.x.abs(), c.y), g.dial.body, (i as f32).to_radians());
                let out = p - corner;
                assert!(
                    out.x <= 0.0 || out.y <= 0.0 || out.length() <= 80.0,
                    "{p:?} at {i} degrees"
                );
            }
        }
        assert!(g.gear.cap >= 168.0 && g.speed.cap >= 84.0 && g.unit.cap >= 42.0);
        assert!(g.dial.ticks.short.width >= 2.5 && g.dial.accent.width >= 2.5);
        assert!(g.island.strobe.x <= 46.0 && g.island.strobe.y <= 46.0);
    }

    #[test]
    fn the_scales_are_divided_as_the_real_display_s() {
        // A tick every 2 mph and every 100 rpm, a long one every 10 mph and every 500 rpm, and as
        // many fine ones round the inner edge.
        let ticks = COCKPIT.dial.ticks;
        let count = |s: &Scale| s.steps() * ticks.per_step;
        let (mph, revs) = (Scale::speed(SpeedUnit::Mph), Scale::revs(8_700.0));
        assert_eq!((count(&mph), count(&revs)), (110, 90));
        assert_eq!((mph.fine, revs.fine), (110, 90));
        for ticks in [COCKPIT.dial.ticks, COMPACT.dial.ticks] {
            assert_eq!(ticks.per_step % ticks.long_every, 0, "a long one at every numeral");
            // A short one lies under every long one.
            assert_eq!(ticks.long.r, ticks.short.r);
            assert!(ticks.long.length > ticks.short.length && ticks.long.width > ticks.short.width);
        }
    }

    #[test]
    fn the_speed_and_the_gear_stand_on_one_baseline_and_so_do_the_words_under_them() {
        let g = &COCKPIT;
        let baseline = |l: Line| l.y + 0.5 * l.cap;
        assert_eq!(baseline(g.speed), baseline(g.gear));
        assert_eq!(Some(g.unit), g.drive);
        // Both words clear the figures, the ring round them and the light behind the foot.
        assert!(g.unit.y - 0.5 * g.unit.cap - baseline(g.speed) >= 12.0);
        let foot = g.foot.expect("the full layout has a foot");
        let (top, r) = (foot.baseline - foot.value, |y: f32| y.hypot(70.0));
        assert!(
            r(top) > g.dial.floor.0 && r(foot.baseline) < g.dial.floor.1,
            "inside the scale"
        );
    }

    #[test]
    fn the_strobe_piece_stays_small_and_the_light_inside_the_glass() {
        for g in [COCKPIT, COMPACT] {
            let i = g.island;
            assert!(i.strobe.x.max(i.strobe.y) <= 42.0 && i.strobe.y >= i.light, "{i:?}");
            assert!(i.strobe.y < 0.5 * i.height, "the light stands on the flat of the glass");
            assert!(i.inset >= 0.35 * i.height, "and clear of its round ends");
        }
    }

    #[test]
    fn every_gear_stands_clear_of_the_limiters_blocks() {
        // The corners of Inter Tight Bold's figures that lie farthest from their middle, in cap
        // heights: those of 2, 5 and 7, and of 10.
        let one = [vec2(0.360, 0.499), vec2(0.319, -0.499), vec2(0.352, -0.500)];
        let two = [vec2(-0.683, -0.344), vec2(0.624, 0.293)];
        for g in [COCKPIT, COMPACT] {
            let ring = g.dial.limiter;
            let far = |line: Line, corners: &[Vec2]| {
                let reach = corners.iter().map(|c| (*c * line.cap + vec2(0.0, line.y)).length());
                reach.fold(0.0, f32::max)
            };
            let reach = far(g.gear, &one).max(far(g.gear_two, &two));
            assert!(ring.r - 0.5 * ring.width - reach >= 9.9, "{reach} of {ring:?}");
            // The blocks end where the closed ring does, and both figures share a baseline.
            let shift = g.dial.shift;
            assert_eq!(ring.r + 0.5 * ring.width, shift.r + 0.5 * shift.width);
            assert!(ring.width > shift.width);
        }
        let baseline = |l: Line| l.y + 0.5 * l.cap;
        assert_eq!(baseline(COCKPIT.gear), baseline(COCKPIT.gear_two));
    }

    #[test]
    fn the_dials_the_pane_and_the_island_keep_their_distance() {
        let g = &COCKPIT;
        let pane = g.pane.map(|p| p.rect).unwrap_or(g.logo);
        assert!(g.rev_center().x - g.dial.body - pane.max.x >= 12.0);
        assert!(pane.min.y - (g.island.y + 0.5 * g.island.height) >= 12.0);
        assert!(g.logo.min.y - pane.max.y >= 12.0);
        // The open island passes over the shoulders of the dials without touching their glass.
        let end = vec2(g.island.half.1 - 0.5 * g.island.height, g.island.y);
        let gap = (g.rev_center() - end).length() - 0.5 * g.island.height - g.dial.body;
        assert!(gap >= 0.0, "{gap}");
    }

    #[test]
    fn the_fuel_arc_lies_between_the_scale_and_the_crystals_seat() {
        for d in [&COCKPIT.dial, &COMPACT.dial] {
            let (track, fill) = d.fuel;
            assert!(fill <= track.width);
            assert!(track.r + 0.5 * track.width <= d.crystal - 5.0);
            assert!(track.r - 0.5 * track.width > d.floor.1, "clear of the scale's light");
        }
    }

    #[test]
    fn the_tyres_stand_under_the_car() {
        let car = COCKPIT.car;
        let [fl, fr, rl, rr] = [0, 1, 2, 3].map(|i| car.tyre(i));
        assert!((fl.x + fr.x).abs() < 1e-3 && (rl.x + rr.x).abs() < 1e-3);
        assert!(fl.y == fr.y && rl.y == rr.y && fl.y < rl.y, "the nose is up");
        assert!([fl, fr, rl, rr].iter().all(|t| car.picture().contains(*t)));
    }

    #[test]
    fn the_rev_scale_holds_every_car() {
        for (limiter, top, steps) in [
            (4_500.0, 5_000.0, 5),
            (7_000.0, 7_000.0, 7),
            (7_050.0, 8_000.0, 8),
            (8_700.0, 9_000.0, 9),
            (9_500.0, 10_000.0, 10),
            (12_000.0, 12_000.0, 12),
            (18_000.0, 18_000.0, 9),
            (20_500.0, 22_000.0, 11),
            (30_000.0, 30_000.0, 6),
        ] {
            let scale = Scale::revs(limiter);
            assert_eq!((scale.top, scale.steps()), (top, steps), "limiter {limiter}");
            assert_eq!(scale.numeral(steps) as f32 * 1_000.0, top);
            // The zone runs from the live shift point to the live limiter (RL15).
            for pct in [0.80, 0.97, 1.0] {
                let shift = effective_shift_rpm(limiter, pct);
                let (from, to) = (scale.angle(shift), scale.angle(limiter));
                assert!((from - SCALE_START - SCALE_SWEEP * shift / top).abs() < 0.01);
                assert!((to - SCALE_START - SCALE_SWEEP * limiter / top).abs() < 0.01);
                assert!(from <= to && to <= SCALE_START + SCALE_SWEEP + 0.01);
            }
        }
        assert_eq!(Scale::revs(0.0).top, 8_000.0);
        assert_eq!(Scale::revs(f32::NAN).top, 8_000.0);
        assert!(
            Scale::revs(1.0e9).steps() <= 20,
            "a broken packet draws no thousand numerals"
        );
    }

    #[test]
    fn the_numerals_never_touch() {
        // The widest numeral is two digits of cap 23 (32 px) or three of cap 18.5 (41 px).
        let (r, caps) = COCKPIT.dial.numerals.unwrap_or((0.0, [0.0; 2]));
        let pitch = |s: &Scale| (s.step_angle(1) - s.step_angle(0)).to_radians() * r;
        for limiter in [4_500.0, 7_050.0, 8_700.0, 12_000.0, 18_000.0, 28_000.0] {
            let s = Scale::revs(limiter);
            assert!(pitch(&s) > 1.4 * caps[1] + 8.0, "limiter {limiter}: {}", pitch(&s));
        }
        for unit in [SpeedUnit::Mph, SpeedUnit::Kmh] {
            assert!(pitch(&Scale::speed(unit)) > 2.2 * caps[0] + 8.0);
        }
    }

    #[test]
    fn a_value_off_the_scale_stays_at_its_end() {
        let s = Scale::speed(SpeedUnit::Mph);
        assert_eq!(s.angle(-5.0), SCALE_START);
        assert_eq!(s.angle(300.0), SCALE_START + SCALE_SWEEP);
        assert_eq!(s.angle(f32::NAN), SCALE_START);
        assert_eq!(s.numeral(11), 220);
    }
}
