//! AmgMbuxClassic's layout and scales, from board v3.9
//! (`D:\FH6\dashes\amg_mbux_classic\boards\v3_9\`). No `Painter` in here, so the tests
//! need no GPU.
//!
//! Board degrees run clockwise from 12 o'clock; the kit's angles run clockwise from 3 o'clock
//! ([`kit_angle`]). Radii are in dial units, with 211 from a dial's centre to its ring's outer
//! edge, and a dial is drawn at [`K`] px per unit. Everything else is in local 4K px round the
//! cockpit anchor (1920, 1835).

use fh6_kit::{vec2, Rect, Vec2};

/// Local px per dial unit: a ring is 450 px across.
pub(super) const K: f32 = 225.0 / 211.0;
/// The dials' centres (board (1486, 1790) and (2354, 1790)).
pub(super) const SPEEDO: Vec2 = Vec2::new(-434.0, -45.0);
pub(super) const TACH: Vec2 = Vec2::new(434.0, -45.0);
/// The scales' first degree, and how far they sweep.
pub(super) const A0: f32 = -130.5;
pub(super) const SWEEP: f32 = 261.0;

/// Ticks run in from here: those under a numeral to `TICK_MAJOR`, the others to `TICK_MINOR`.
pub(super) const TICK_OUT: f32 = 198.0;
pub(super) const TICK_MAJOR: f32 = 182.0;
pub(super) const TICK_MINOR: f32 = 190.0;
/// The hairlines behind the scale, which fade towards the middle.
pub(super) const LINE_OUT: f32 = 192.0;
pub(super) const LINE_IN: f32 = 95.0;
/// The circle the numerals stand on ([`rev_numeral`] has the exceptions).
pub(super) const NUMERAL_R: f32 = 153.0;
/// The needle, and its white core.
pub(super) const NEEDLE_IN: f32 = 80.0;
pub(super) const NEEDLE_OUT: f32 = 206.0;
pub(super) const CORE_IN: f32 = 114.0;
/// The red zone, from the live shift point to the live limiter.
pub(super) const ZONE_IN: f32 = 167.0;
pub(super) const ZONE_OUT: f32 = 198.0;
/// The red zone never gets narrower than this (degrees), so a shift point on the limiter shows.
const ZONE_MIN: f32 = 1.5;
/// The limiter's own block, just past the limiter: its radii, the gap before it and its width
/// (degrees).
pub(super) const BLOCK_IN: f32 = 172.0;
pub(super) const BLOCK_OUT: f32 = 194.0;
pub(super) const BLOCK_GAP: f32 = 0.9;
pub(super) const BLOCK_SWEEP: f32 = 6.6;

/// The ring round a dial: its inner edge, where its narrow land meets its chamfer, its outer edge,
/// and how far either side of 12 o'clock it runs. The face lies inside it.
pub(super) const RING_IN: f32 = 206.2;
pub(super) const RING_LAND: f32 = 207.55;
pub(super) const RING_R: f32 = 211.0;
pub(super) const RING_END: f32 = 146.4;
pub(super) const FACE_R: f32 = 205.5;

/// The gauge in a ring's open bottom: its left end (empty, cold), its right end (full, hot), its
/// radii and how far the hooks at its ends reach in, as measured on the car.
pub(super) const GAUGE_LEFT: f32 = 212.8;
pub(super) const GAUGE_RIGHT: f32 = 147.2;
pub(super) const GAUGE_IN: f32 = 204.6;
pub(super) const GAUGE_OUT: f32 = 209.8;
pub(super) const HOOK_IN: f32 = 200.7;
/// Fuel under this and a tyre over this warn.
pub(super) const FUEL_LOW: f32 = 0.15;
pub(super) const TYRE_HOT: f32 = 0.8;

/// The two lines round the open centre page: the height of each, and how far its ends bend away.
pub(super) const PAGE_LINES: [[f32; 2]; 2] = [[-173.0, -30.0], [60.0, 32.0]];
/// How far a page line reaches to each side, and where it starts to bend.
pub(super) const PAGE_LINE_END: f32 = 252.0;
const PAGE_LINE_BEND: f32 = 150.0;
/// The landscape between the dials, and how its picture runs out across and down (`PAGE_ACROSS` and
/// `PAGE_DOWN` of its recipe).
pub(super) const PAGE_LAND: Rect = Rect {
    min: Vec2::new(-340.0, -265.0),
    max: Vec2::new(340.0, 90.0),
};
const LAND_ACROSS: [(f32, f32); 4] = [(0.0, 0.0), (0.22, 1.0), (0.78, 1.0), (1.0, 0.0)];
const LAND_DOWN: [(f32, f32); 6] = [
    (0.0, 0.0),
    (0.16, 0.4157),
    (0.32, 1.0),
    (0.62, 1.0),
    (0.82, 0.4784),
    (1.0, 0.0),
];
/// The points a page line is drawn through.
pub(super) const PAGE_LINE_POINTS: usize = 18;

/// The letters P R N D: the first one's centre and the pitch.
pub(super) const STRIP_AT: Vec2 = Vec2::new(-99.0, 124.0);
pub(super) const STRIP_PITCH: f32 = 66.0;
/// The logo zone. A 233 px wordmark fills it to its brand-safe padding.
pub(super) const LOGO: Rect = Rect {
    min: Vec2::new(-122.0, 169.0),
    max: Vec2::new(122.0, 213.0),
};

/// The kit angle (radians) of a board angle (degrees).
#[must_use]
pub(super) fn kit_angle(deg: f32) -> f32 {
    (deg - 90.0).to_radians()
}

/// A table's value at `t`: straight between its points, the same beyond them.
#[must_use]
pub(super) fn along(table: &[(f32, f32)], t: f32) -> f32 {
    let mut last = None;
    for &(x, v) in table {
        if t < x {
            return last.map_or(v, |(x0, v0): (f32, f32)| {
                v0 + (v - v0) * ((t - x0) / (x - x0).max(1e-3))
            });
        }
        last = Some((x, v));
    }
    last.map_or(0.0, |(_, v)| v)
}

/// How much of a pixel the landscape covers at a point of the page (0 to 1).
#[must_use]
pub(super) fn land_share(at: Vec2) -> f32 {
    let from = at - PAGE_LAND.min;
    along(&LAND_ACROSS, from.x / PAGE_LAND.width()) * along(&LAND_DOWN, from.y / PAGE_LAND.height())
}

/// The height of one of [`PAGE_LINES`] at `x`: straight in the middle, then bending ever faster.
#[must_use]
pub(super) fn page_line_y([y, bend]: [f32; 2], x: f32) -> f32 {
    let t = ((x.abs() - PAGE_LINE_BEND) / (PAGE_LINE_END - PAGE_LINE_BEND)).max(0.0);
    // The board's curve, to 0.4 px.
    y + bend * t * t * t.sqrt()
}

/// One of [`PAGE_LINES`], from left to right.
#[must_use]
pub(super) fn page_line(shape: [f32; 2]) -> [Vec2; PAGE_LINE_POINTS] {
    const HALF: usize = PAGE_LINE_POINTS / 2;
    std::array::from_fn(|i| {
        let (side, step) = if i < HALF {
            (-1.0, HALF - 1 - i)
        } else {
            (1.0, i - HALF)
        };
        let t = step as f32 / (HALF - 1) as f32;
        let x = PAGE_LINE_BEND + (PAGE_LINE_END - PAGE_LINE_BEND) * t;
        vec2(side * x, page_line_y(shape, x))
    })
}

/// The point at radius `r` along a board angle, from a dial's centre.
#[must_use]
pub(super) fn polar(r: f32, deg: f32) -> Vec2 {
    let a = deg.to_radians();
    vec2(r * a.sin(), -r * a.cos())
}

/// A dial's scale, from 0 to `end` over the sweep: a tick every `tick`, a numeral on every second
/// one (its value over `per`), and a hairline every `line`, ten to a numbered step as on the car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    pub end: f32,
    pub tick: f32,
    pub line: f32,
    pub per: f32,
}

impl Scale {
    /// The speed scale of the car's own dial, 0 to 220 mph or 0 to 330 km/h, or the `long` one for
    /// a car that has gone past its end.
    #[must_use]
    pub fn speed(mph: bool, long: bool) -> Self {
        let (end, tick) = match (mph, long) {
            (true, false) => (220.0, 10.0),
            (false, false) | (true, true) => (330.0, 15.0),
            (false, true) => (550.0, 25.0),
        };
        Self {
            end,
            tick,
            line: tick / 5.0,
            per: 1.0,
        }
    }

    /// The rev scale of a car whose limiter is `limiter` rpm: it ends on the first numeral that
    /// leaves room for the limiter's block (8,700 gives the board's 9,000).
    #[must_use]
    pub fn revs(limiter: f32) -> Self {
        /// The shortest scale, and the highest limiter that is taken at its word.
        const LEAST: f32 = 3_000.0;
        const MOST: f32 = 100_000.0;
        let limiter = if limiter.is_finite() {
            limiter.clamp(0.0, MOST)
        } else {
            0.0
        };
        let need = (limiter / (1.0 - (BLOCK_GAP + BLOCK_SWEEP) / SWEEP)).max(LEAST);
        // At most thirteen numerals, so their spacing never gets under 21 degrees.
        let major = match need {
            n if n <= 10_000.0 => 1_000.0,
            n if n <= 24_000.0 => 2_000.0,
            n if n <= 60_000.0 => 5_000.0,
            _ => 10_000.0,
        };
        Self {
            end: (need / major).ceil() * major,
            tick: major / 2.0,
            line: major / 10.0,
            per: 1_000.0,
        }
    }

    /// The board angle of `value`, held between the scale's two ends.
    #[must_use]
    pub fn degrees(&self, value: f32) -> f32 {
        if value.is_finite() {
            A0 + SWEEP * (value / self.end).clamp(0.0, 1.0)
        } else {
            A0
        }
    }

    /// The board angle of every tick, with its numeral if it has one.
    pub fn ticks(self) -> impl Iterator<Item = (f32, Option<u32>)> {
        let count = (self.end / self.tick).round() as u32;
        (0..=count).map(move |i| {
            let value = i as f32 * self.tick;
            let numeral = (i % 2 == 0).then(|| (value / self.per).round() as u32);
            (self.degrees(value), numeral)
        })
    }

    /// The board angle of every hairline.
    pub fn lines(self) -> impl Iterator<Item = f32> {
        let count = (self.end / self.line).round() as u32;
        (0..=count).map(move |i| self.degrees(i as f32 * self.line))
    }

    /// The red zone (board angles) between a live shift point and a live limiter.
    #[must_use]
    pub fn zone(&self, shift: f32, limiter: f32) -> [f32; 2] {
        let to = self.degrees(limiter).max(A0 + ZONE_MIN);
        let from = if shift > 0.0 { self.degrees(shift) } else { to };
        [from.min(to - ZONE_MIN), to]
    }
}

/// Where a numeral of the rev counter stands, from the dial's centre: on the numerals' circle, or
/// further in where a wide one (two figures) would touch the red zone, or one in the driver's own
/// wide font the limiter's block. `half` is half its width and height. Nothing else counts, so no
/// numeral moves while the car is driven (RL16).
#[must_use]
pub(super) fn rev_numeral(deg: f32, wide: bool, half: Vec2) -> Vec2 {
    // How far out its corner may reach.
    let reach = if wide { ZONE_IN - 2.0 } else { BLOCK_IN - 2.0 };
    let (sin, cos) = deg.to_radians().sin_cos();
    // The radius at which the far corner of the numeral's box is `reach` from the centre.
    let along = half.x * sin.abs() + half.y * cos.abs();
    let r = (along * along + reach * reach - half.x * half.x - half.y * half.y)
        .max(0.0)
        .sqrt()
        - along;
    polar(r.clamp(0.0, NUMERAL_R), deg)
}

/// One of a gauge's four segments (board angles; they fall from left to right): its left end, its
/// right end, and how far its light reaches from the left one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Segment {
    pub from: f32,
    pub to: f32,
    pub lit: f32,
}

/// The four segments of a gauge that is `fill` full, with a narrow gap at the quarters and a wider
/// one at the half.
#[must_use]
pub(super) fn segments(fill: f32) -> [Segment; 4] {
    /// Half the gap at each end of a segment (degrees), from left to right.
    const GAPS: [[f32; 2]; 4] = [[0.0, 0.3], [0.3, 0.55], [0.55, 0.3], [0.3, 0.0]];
    let span = GAUGE_LEFT - GAUGE_RIGHT;
    let fill = if fill.is_finite() { fill.clamp(0.0, 1.0) } else { 0.0 };
    std::array::from_fn(|i| {
        let from = GAUGE_LEFT - span * 0.25 * i as f32 - GAPS[i][0];
        let to = GAUGE_LEFT - span * 0.25 * (i as f32 + 1.0) + GAPS[i][1];
        Segment {
            from,
            to,
            lit: (GAUGE_LEFT - span * fill).clamp(to, from),
        }
    })
}

/// How warm the hottest tyre is: 0 at 40 °C, 1 at 120 °C. The game's unit is not checked against
/// the real game yet; it is read as °F here, like Bosch DDU's tyre panel. `None` when the game sends
/// no tyre temperature (free roam sends zeros).
#[must_use]
pub(super) fn tyre_fraction(raw_f: [f32; 4]) -> Option<f32> {
    let hottest = raw_f
        .into_iter()
        .filter(|v| v.is_finite() && *v > 0.0)
        .fold(f32::NAN, f32::max);
    hottest
        .is_finite()
        .then(|| (((hottest - 32.0) * (5.0 / 9.0) - 40.0) / 80.0).clamp(0.0, 1.0))
}

/// How full the tank is, or `None` when the game burns no fuel (0, or free roam's full tank that
/// never moves).
#[must_use]
pub(super) fn fuel_fraction(fuel: f32) -> Option<f32> {
    (fuel.is_finite() && fuel > 0.0 && fuel < 0.995).then_some(fuel)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limiters the rev-limiter law names (RL15), and two past 20,000.
    const LIMITERS: [f32; 9] = [
        4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 21_000.0, 60_000.0,
    ];

    fn near(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    /// The landscape is whole behind the trip and runs out towards its picture's ends: the strip,
    /// the logo and the lower line's outer ends stand on an open frame.
    #[test]
    fn the_landscape_covers_the_middle_and_runs_out() {
        assert_eq!(land_share(vec2(0.0, -58.0)), 1.0);
        assert!(near(land_share(vec2(0.0, -265.0 + 0.16 * 355.0)), 0.4157, 1e-3));
        assert!(near(land_share(vec2(0.0, -265.0 + 0.82 * 355.0)), 0.4784, 1e-3));
        assert!(near(land_share(vec2(-340.0 + 0.11 * 680.0, -58.0)), 0.5, 1e-3));
        for at in [
            STRIP_AT,
            vec2(0.0, 187.0),
            vec2(-400.0, 0.0),
            vec2(0.0, -300.0),
            vec2(PAGE_LINE_END, page_line_y(PAGE_LINES[1], PAGE_LINE_END)),
            vec2(f32::NAN, f32::NAN),
        ] {
            assert_eq!(land_share(at), 0.0, "{at:?}");
        }
    }

    #[test]
    fn a_scale_runs_from_its_first_degree_to_its_last() {
        let mph = Scale::speed(true, false);
        assert_eq!(mph.degrees(0.0), -130.5);
        assert!(near(mph.degrees(110.0), 0.0, 1e-4), "half way is straight up");
        assert!(near(mph.degrees(220.0), 130.5, 1e-4));
        assert!(near(mph.degrees(118.0), 9.491, 1e-3), "the board's cruise");
        assert_eq!(mph.degrees(-5.0), -130.5);
        assert!(near(mph.degrees(999.0), 130.5, 1e-4));
        assert_eq!(mph.degrees(f32::NAN), -130.5);
        let p = polar(100.0, 90.0);
        assert!(near(p.x, 100.0, 1e-4) && near(p.y, 0.0, 1e-4));
        assert!(near(kit_angle(90.0), 0.0, 1e-6));
    }

    #[test]
    fn every_speed_scale_ends_on_a_numeral_and_has_the_boards_hairlines() {
        for (mph, long, end) in [
            (true, false, 220),
            (false, false, 330),
            (true, true, 330),
            (false, true, 550),
        ] {
            let s = Scale::speed(mph, long);
            let last = s.ticks().last().expect("ticks");
            assert_eq!(last.1, Some(end), "{mph} {long}");
            assert!(near(last.0, 130.5, 1e-3));
            assert_eq!(s.ticks().filter(|t| t.1.is_some()).count(), 12);
            assert_eq!(s.lines().count(), 111);
        }
    }

    /// RL15 and RL16: at every limiter the zone and the block stand at the live values, on the
    /// scale, and the numerals keep their distance.
    #[test]
    fn the_zone_and_the_block_fit_on_the_scale_of_every_car() {
        for limiter in LIMITERS {
            let shift = 0.97 * limiter;
            let s = Scale::revs(limiter);
            let [from, to] = s.zone(shift, limiter);
            assert!(near((to - A0) / SWEEP * s.end, limiter, 1.0), "{limiter}: {to}");
            assert!(near((from - A0) / SWEEP * s.end, shift, 1.0), "{limiter}: {from}");
            let block = to + BLOCK_GAP + BLOCK_SWEEP;
            assert!(block <= A0 + SWEEP + 1e-3, "{limiter}: the block ends at {block}");
            assert!(limiter > 0.72 * s.end, "{limiter}: half the scale of {} is idle", s.end);
            let numerals: Vec<(f32, u32)> = s.ticks().filter_map(|(d, n)| n.map(|n| (d, n))).collect();
            assert!((6..=13).contains(&numerals.len()), "{limiter}: {}", numerals.len());
            let pitch = (numerals[1].0 - numerals[0].0).to_radians() * NUMERAL_R;
            assert!(pitch >= 55.0, "{limiter}: numerals {pitch} apart");
            // Ten hairlines to a numbered step, and every numeral on one of them.
            let lines: Vec<f32> = s.lines().collect();
            assert_eq!(lines.len(), (numerals.len() - 1) * 10 + 1, "{limiter}");
            for (line, (deg, n)) in lines.iter().step_by(10).zip(&numerals) {
                assert!(near(*line, *deg, 1e-3), "{limiter}: the {n} stands beside its line");
            }
        }
    }

    /// Half the box of a rev numeral: Saira figures of 30.5, slanted by 15 degrees (a figure is
    /// 0.65 em at most).
    fn half(n: u32) -> Vec2 {
        let figures = if n < 10 { 1.0 } else { 2.0 };
        vec2(figures * 0.65 * 30.5 + 5.7, 21.0) * 0.5
    }

    /// The board's numerals all stand on one circle, the 9 beside the limiter's block too.
    #[test]
    fn the_boards_numerals_stand_on_one_circle() {
        for (deg, n) in Scale::revs(8_700.0).ticks().filter_map(|(d, n)| n.map(|n| (d, n))) {
            let r = rev_numeral(deg, false, half(n)).length();
            assert!(near(r, NUMERAL_R, 1e-3), "{n}: {r}");
        }
    }

    /// RL16: at every limiter the numerals clear the block, each other and, when wide, the zone.
    #[test]
    fn no_numeral_touches_the_zone_the_block_or_its_neighbour() {
        for limiter in LIMITERS {
            let s = Scale::revs(limiter);
            let boxes: Vec<(f32, Vec2, Vec2)> = s
                .ticks()
                .filter_map(|(deg, n)| n.map(|n| (deg, rev_numeral(deg, n >= 10, half(n)), half(n))))
                .collect();
            for (deg, at, half) in &boxes {
                let corner = vec2(at.x.abs() + half.x, at.y.abs() + half.y).length();
                let most = if half.x > 15.0 { ZONE_IN - 2.0 } else { BLOCK_IN - 2.0 };
                assert!(
                    corner <= most + 1e-2,
                    "{limiter}: the numeral at {deg} reaches {corner}"
                );
                assert!(
                    at.length() > 130.0,
                    "{limiter}: the numeral at {deg} is {} out",
                    at.length()
                );
            }
            for pair in boxes.windows(2) {
                let gap = pair[0].1 - pair[1].1;
                let room = pair[0].2 + pair[1].2;
                assert!(
                    gap.x.abs() >= room.x + 3.0 || gap.y.abs() >= room.y + 3.0,
                    "{limiter}: the numerals at {} and {} touch",
                    pair[0].0,
                    pair[1].0
                );
            }
        }
    }

    #[test]
    fn the_rev_scale_ends_on_the_first_numeral_with_room() {
        for (limiter, end) in [
            (8_700.0, 9_000.0),
            (8_760.0, 10_000.0),
            (4_500.0, 5_000.0),
            (7_000.0, 8_000.0),
            (9_700.0, 10_000.0),
            (9_800.0, 12_000.0),
            (18_000.0, 20_000.0),
            (21_000.0, 22_000.0),
            (0.0, 3_000.0),
            (f32::NAN, 3_000.0),
            (f32::INFINITY, 3_000.0),
        ] {
            assert_eq!(Scale::revs(limiter).end, end, "{limiter}");
        }
        assert!(Scale::revs(1e9).end <= 110_000.0, "a corrupt limiter");
        // The board's car.
        let [from, to] = Scale::revs(8_700.0).zone(8_439.0, 8_700.0);
        assert!(near(from, 114.231, 1e-2) && near(to, 121.8, 1e-2), "{from} {to}");
    }

    #[test]
    fn a_zone_with_no_shift_point_or_no_width_still_shows() {
        let s = Scale::revs(8_700.0);
        for (shift, limiter) in [(0.0, 8_700.0), (8_700.0, 8_700.0), (9_900.0, 8_700.0), (0.0, 0.0)] {
            let [from, to] = s.zone(shift, limiter);
            assert!(near(to - from, ZONE_MIN, 1e-3), "{shift} {limiter}: {from}..{to}");
            assert!(from >= A0 - 1e-3);
        }
    }

    /// The page's lines are the same to both sides, and no dial hides their ends.
    #[test]
    fn the_pages_lines_end_before_the_dials() {
        for shape in PAGE_LINES {
            let line = page_line(shape);
            for (a, b) in line.iter().zip(line.iter().rev()) {
                assert!(near(a.x, -b.x, 1e-4) && near(a.y, b.y, 1e-4), "{a:?} {b:?}");
            }
            assert!(line.windows(2).all(|w| w[1].x > w[0].x));
            assert_eq!(line[0], vec2(-PAGE_LINE_END, shape[0] + shape[1]));
            assert_eq!(line[PAGE_LINE_POINTS / 2].y, shape[0]);
            for dial in [SPEEDO, TACH] {
                for at in line {
                    assert!((at - dial).length() > 211.0 * K, "{at:?} is on a dial");
                }
            }
        }
    }

    #[test]
    fn a_gauge_fills_from_its_left_end() {
        let lit = |fill: f32| -> f32 { segments(fill).iter().map(|s| s.from - s.lit).sum() };
        assert_eq!(lit(0.0), 0.0);
        assert_eq!(lit(f32::NAN), 0.0);
        let whole: f32 = segments(1.0).iter().map(|s| s.from - s.to).sum();
        assert!(near(lit(1.0), whole, 1e-4) && near(whole, 65.6 - 2.3, 1e-3), "{whole}");
        let half = segments(0.5);
        assert!(half[..2].iter().all(|s| s.lit == s.to) && half[2..].iter().all(|s| s.lit == s.from));
        let mut last = -1.0;
        for i in 0..=100 {
            let now = lit(i as f32 / 100.0);
            assert!(now >= last, "{i} %");
            last = now;
        }
        for pair in half.windows(2) {
            assert!(pair[0].to > pair[1].from, "the gaps between the segments");
        }
    }

    #[test]
    fn a_gauge_has_no_value_when_the_game_sends_none() {
        assert_eq!(tyre_fraction([0.0; 4]), None);
        assert_eq!(tyre_fraction([f32::NAN; 4]), None);
        assert_eq!(fuel_fraction(0.0), None);
        assert_eq!(fuel_fraction(1.0), None, "free roam's full tank");
        assert_eq!(fuel_fraction(0.4), Some(0.4));
        // 104 °F is 40 °C, and 248 °F is 120 °C.
        assert_eq!(tyre_fraction([104.0, 0.0, 0.0, 0.0]), Some(0.0));
        assert_eq!(tyre_fraction([150.0, 248.0, 90.0, 0.0]), Some(1.0));
    }

    #[test]
    fn the_layout_stays_inside_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        for c in [SPEEDO, TACH] {
            for v in [Vec2::splat(-GAUGE_OUT * K), Vec2::splat(GAUGE_OUT * K)] {
                assert!(env.contains(c + v), "{c:?}");
            }
        }
        assert!(env.contains(LOGO.min) && env.contains(LOGO.max));
        assert!(env.contains(STRIP_AT + vec2(3.0 * STRIP_PITCH, 20.0)));
    }
}
