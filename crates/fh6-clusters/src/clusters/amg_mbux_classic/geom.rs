//! AmgMbuxClassic's layout and scales, from board v3.5
//! (`D:\FH6\dashes\amg_mbux_classic\boards\v3_5\gen5.mjs.txt`). No `Painter` in here, so the tests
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

/// The gauge in a ring's open bottom: its left end (empty, cold), its right end (full, hot), its
/// radii and how far the hooks at its ends reach in.
pub(super) const GAUGE_LEFT: f32 = 212.8;
pub(super) const GAUGE_RIGHT: f32 = 147.2;
pub(super) const GAUGE_IN: f32 = 205.6;
pub(super) const GAUGE_OUT: f32 = 212.6;
pub(super) const HOOK_IN: f32 = 201.6;
/// Fuel under this and a tyre over this warn.
pub(super) const FUEL_LOW: f32 = 0.15;
pub(super) const TYRE_HOT: f32 = 0.8;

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

/// The point at radius `r` along a board angle, from a dial's centre.
#[must_use]
pub(super) fn polar(r: f32, deg: f32) -> Vec2 {
    let a = deg.to_radians();
    vec2(r * a.sin(), -r * a.cos())
}

/// A dial's scale, from 0 to `end` over the sweep: a tick every `tick`, a numeral on every second
/// one (its value over `per`), and a hairline every `line`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    pub end: f32,
    pub tick: f32,
    pub line: f32,
    pub per: f32,
}

impl Scale {
    /// The speed scale of the car's own dial, 0 to 220 mph or 0 to 330 km/h, or the `long` one for
    /// a car that has gone past its end. Every one has 110 hairlines.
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
            line: end / 110.0,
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
        let end = (need / major).ceil() * major;
        let line = match end {
            e if e <= 5_000.0 => 50.0,
            e if e <= 12_000.0 => 100.0,
            e if e <= 24_000.0 => 200.0,
            e if e <= 60_000.0 => 500.0,
            _ => 1_000.0,
        };
        Self {
            end,
            tick: major * 0.5,
            line,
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
/// further in where a wide one (two figures) would touch the red zone, or where any would crowd the
/// limiter's block. `half` is half its width and height, and `limiter` the limiter's board angle.
/// Nothing else counts, so no numeral moves while the car is driven (RL16).
#[must_use]
pub(super) fn rev_numeral(deg: f32, wide: bool, half: Vec2, limiter: f32) -> Vec2 {
    /// How far out a numeral's corner may reach: beside the block, and any wide one.
    const BESIDE: f32 = ZONE_IN - 9.0;
    const WIDE: f32 = ZONE_IN - 2.0;
    let (sin, cos) = deg.to_radians().sin_cos();
    let (sin, cos) = (sin.abs(), cos.abs());
    let either_side = ((half.x * cos + half.y * sin) / NUMERAL_R).to_degrees();
    let block = limiter + BLOCK_GAP;
    let reach = if deg + either_side > block && deg - either_side < block + BLOCK_SWEEP {
        BESIDE
    } else if wide {
        WIDE
    } else {
        return polar(NUMERAL_R, deg);
    };
    // The radius at which the far corner of the numeral's box is `reach` from the centre.
    let along = half.x * sin + half.y * cos;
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
            assert!(
                (60..=125).contains(&s.lines().count()),
                "{limiter}: {}",
                s.lines().count()
            );
        }
    }

    /// Half the box of a rev numeral: Saira figures of 30.5, slanted (a figure is 0.65 em at most).
    fn half(n: u32) -> Vec2 {
        let figures = if n < 10 { 1.0 } else { 2.0 };
        vec2(figures * 0.65 * 30.5 + 4.5, 21.0) * 0.5
    }

    /// The board's numerals: on their circle, with the 9 beside the limiter's block at 142.
    #[test]
    fn the_numeral_beside_the_block_steps_in_as_on_the_board() {
        let s = Scale::revs(8_700.0);
        let limiter = s.zone(8_439.0, 8_700.0)[1];
        for (deg, n) in s.ticks().filter_map(|(d, n)| n.map(|n| (d, n))) {
            let r = rev_numeral(deg, false, half(n), limiter).length();
            let board = if n == 9 { 142.0 } else { NUMERAL_R };
            assert!(near(r, board, 0.3), "{n}: {r}");
        }
    }

    /// RL16: at every limiter the numerals clear the block, each other and, when wide, the zone.
    #[test]
    fn no_numeral_touches_the_zone_the_block_or_its_neighbour() {
        for limiter in LIMITERS {
            let s = Scale::revs(limiter);
            let to = s.zone(0.97 * limiter, limiter)[1];
            let boxes: Vec<(f32, Vec2, Vec2)> = s
                .ticks()
                .filter_map(|(deg, n)| n.map(|n| (deg, rev_numeral(deg, n >= 10, half(n), to), half(n))))
                .collect();
            for (deg, at, half) in &boxes {
                let corner = vec2(at.x.abs() + half.x, at.y.abs() + half.y).length();
                let most = if (to..=to + BLOCK_GAP + BLOCK_SWEEP).contains(deg) {
                    ZONE_IN - 9.0
                } else if half.x > 15.0 {
                    ZONE_IN - 2.0
                } else {
                    BLOCK_IN - 2.0
                };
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
