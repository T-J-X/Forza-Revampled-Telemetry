//! Test-only coordinates for the Supersport v6 board. All marks use rpm in this
//! file, including a possible half-thousand at the last tick. No change to the
//! approved shift and limiter lights or the shipping RevScale.

use super::geom::{RevScale, COCKPIT, MIN_SANE_MAX, RED_SHARE, STRETCH};
use super::{gate_state, Signals, GATE_HYSTERESIS_RPM};

struct Scale {
    grid: RevScale,
    limiter: Option<f32>,
    end: f32,
    red: f32,
}

impl Scale {
    fn new(s: &Signals) -> Self {
        // Same range as the current 2..30 grid. An unusable cut has no cell.
        let limiter = (MIN_SANE_MAX..=30000.0)
            .contains(&s.limiter_rpm)
            .then_some(s.limiter_rpm);
        let grid = RevScale::new(limiter.unwrap_or(0.0));
        // Keep the familiar full thousand whenever it is within 500 rpm.
        // Thus 7500 still gives the GT 63's 8, but 7050 ends at 7.5.
        let whole = grid.end as f32 * 1000.0;
        let end = if whole - grid.limit > 500.0 {
            whole - 500.0
        } else {
            whole
        };
        let red = match limiter {
            Some(cut) if s.shift_rpm > 1.0 && s.shift_rpm <= cut => s.shift_rpm,
            _ => (RED_SHARE * end).min(grid.red_rpm()),
        };
        Self {
            grid,
            limiter,
            end,
            red,
        }
    }

    fn fraction(&self, rpm: f32) -> f32 {
        // Reuse the measured 1.4 stretch and normalise at our last tick.
        (self.grid.fraction(rpm) / self.grid.fraction(self.end)).min(1.0)
    }

    fn wall_fraction(&self, rpm: f32) -> f32 {
        if self.limiter.is_some() {
            self.fraction(rpm)
        } else {
            0.0
        }
    }

    fn labels(&self) -> impl Iterator<Item = f32> + Clone + '_ {
        // Keep the live grid's density and end clearance after moving its last label.
        let gap = match self.grid.end {
            0..=12 => 1500.0,
            13..=20 => 2800.0,
            _ => 3500.0,
        };
        self.grid
            .labels()
            .iter()
            .map(|&v| v as f32 * 1000.0)
            .filter(move |&rpm| rpm <= 1000.0 || self.end - rpm >= gap)
            .chain(std::iter::once(self.end))
    }

    /// Only a short low-rev scale can straddle the bend without a 2 label.
    /// Bisect the visible distance about the bend, then convert back to rpm.
    fn halfway(lo: f32, hi: f32) -> f32 {
        const BEND: f32 = 2000.0;
        if lo >= BEND || hi <= BEND {
            return lo.midpoint(hi);
        }
        let offset = ((lo - BEND) * STRETCH).midpoint(hi - BEND);
        BEND + if offset < 0.0 { offset / STRETCH } else { offset }
    }

    /// One short tick between each pair of numbers. The first and last
    /// intervals at the mesh and the red end have no full-height rib.
    fn half_ticks(&self) -> impl Iterator<Item = (f32, bool)> + '_ {
        let labels = self.labels();
        labels
            .clone()
            .zip(labels.skip(1))
            .map(move |(lo, hi)| (Self::halfway(lo, hi), lo > 0.0 && hi < self.end))
    }

    /// The same front drives the short tick, the rib and its floor reflection.
    /// This is their colour change, independent of the red gate's shift cue.
    fn passed(&self, mark: f32, wall_rpm: f32, was: bool) -> bool {
        self.limiter.is_some()
            && wall_rpm.is_finite()
            && (wall_rpm >= mark || (was && wall_rpm >= mark - GATE_HYSTERESIS_RPM))
    }

    /// Interpolate by position on the wall between the six GT 63 measurements.
    /// A different engine at the same depth gets the same cap height in 4K px.
    fn height(&self, rpm: f32) -> f32 {
        let reference = RevScale::new(8000.0);
        let s = self.fraction(rpm);
        let (mut left, mut cap) = (0.0, 13.0);
        for (mark, next) in [
            (1000.0, 16.0),
            (2000.0, 23.0),
            (4000.0, 28.0),
            (6000.0, 34.0),
            (8000.0, 43.0),
        ] {
            let right = reference.fraction(mark);
            if s <= right {
                return cap + (next - cap) * ((s - left) / (right - left));
            }
            (left, cap) = (right, next);
        }
        cap
    }
}

fn car(cut: f32, shift: f32) -> Signals {
    Signals {
        max_rpm: cut * 1.08,
        limiter_rpm: cut,
        shift_rpm: shift,
        ..Signals::default()
    }
}

#[test]
fn the_three_photo_scales_put_the_red_at_the_engine_and_keep_the_cell_on_the_cut() {
    for shift in [7000.0, 6400.0] {
        let scale = Scale::new(&car(7500.0, shift));
        assert_eq!((scale.red, scale.limiter, scale.end), (shift, Some(7500.0), 8000.0));
        let labels: Vec<_> = scale.labels().map(|r| (r, scale.height(r).round() as u32)).collect();
        assert_eq!(
            labels,
            [
                (0.0, 13),
                (1000.0, 16),
                (2000.0, 23),
                (4000.0, 28),
                (6000.0, 34),
                (8000.0, 43)
            ]
        );
        assert_eq!(
            scale.half_ticks().collect::<Vec<_>>(),
            [
                (500.0, false),
                (1500.0, true),
                (3000.0, true),
                (5000.0, true),
                (7000.0, false)
            ]
        );
        // P1 cockpit, at the GT 63's 4000 rpm. Both walls use one radius.
        for (rpm, expected) in [(4000.0, 394.09), (7000.0, 518.52), (7500.0, 539.26), (8000.0, 560.0)] {
            let r = COCKPIT.radius(scale.wall_fraction(rpm));
            assert!((r - expected).abs() < 0.01, "mark {rpm} at {r}");
        }
    }
}

#[test]
fn every_research_car_keeps_a_bounded_end_one_tick_per_interval_and_clear_labels() {
    // Literal board values in hundreds of rpm, including the fractional end.
    for (cut, labels) in [
        (2050, &[0, 10, 25][..]),
        (2500, &[0, 10, 30]),
        (4500, &[0, 10, 20, 50]),
        (5000, &[0, 10, 20, 50]),
        (7000, &[0, 10, 20, 40, 70]),
        (7050, &[0, 10, 20, 40, 60, 75]),
        (8000, &[0, 10, 20, 40, 60, 80]),
        (8700, &[0, 10, 20, 40, 60, 90]),
        (9500, &[0, 10, 20, 40, 60, 80, 100]),
        (12000, &[0, 10, 20, 40, 60, 80, 100, 120]),
        (13500, &[0, 10, 20, 60, 100, 140]),
        (18000, &[0, 10, 20, 60, 100, 140, 180]),
        (20000, &[0, 10, 20, 60, 100, 140, 200]),
        (21000, &[0, 20, 70, 120, 170, 210]),
        (22000, &[0, 20, 70, 120, 170, 220]),
    ] {
        let cut = cut as f32;
        let shift = cut * 0.97;
        let scale = Scale::new(&car(cut, shift));
        let marks = scale.labels().collect::<Vec<_>>();
        assert_eq!(
            marks,
            labels.iter().map(|&v| v as f32 * 100.0).collect::<Vec<_>>(),
            "cut {cut}"
        );
        assert_eq!(scale.red, shift);
        assert_eq!(scale.limiter, Some(cut));
        assert!((0.0..=500.0).contains(&(scale.end - cut)));
        assert_eq!(scale.half_ticks().count(), marks.len() - 1);
        for (w, (half, rib)) in marks.windows(2).zip(scale.half_ticks()) {
            let (a, b) = (scale.fraction(w[0]), scale.fraction(w[1]));
            assert!(COCKPIT.radius(b) - COCKPIT.radius(a) > 24.0, "cut {cut}, {w:?}");
            assert!((scale.fraction(half) - a.midpoint(b)).abs() < 0.00001);
            assert_eq!(rib, w[0] != 0.0 && w[1] != scale.end);
            assert!(scale.height(w[0]) < scale.height(half) && scale.height(half) < scale.height(w[1]));
            assert!(!scale.passed(half, half - 1.0, false));
            assert!(scale.passed(half, half, false));
            assert!(scale.passed(half, half - 120.0, true));
            assert!(!scale.passed(half, half - 121.0, true));
        }
    }
}

#[test]
fn a_cut_either_side_of_a_round_number_never_gains_a_spare_thousand() {
    let mut previous = 0.0;
    for rpm in 1500..=30000 {
        let cut = rpm as f32;
        let scale = Scale::new(&car(cut, 0.0));
        assert!((cut..=cut + 500.0).contains(&scale.end), "cut {cut}");
        assert!(scale.end >= previous);
        assert_eq!(scale.end % 500.0, 0.0);
        assert!(scale.red <= cut * 0.97);
        assert_eq!(scale.fraction(scale.end), 1.0);
        let positions = scale.labels().map(|rpm| scale.fraction(rpm));
        for ((a, b), (half, _)) in positions.clone().zip(positions.skip(1)).zip(scale.half_ticks()) {
            assert!((scale.fraction(half) - a.midpoint(b)).abs() < 0.00001, "cut {cut}");
        }
        previous = scale.end;
    }
    for (cut, end) in [(7000.0, 7000.0), (7000.5, 7500.0), (7499.5, 7500.0), (7500.0, 8000.0)] {
        assert_eq!(Scale::new(&car(cut, 0.0)).end, end);
    }
}

#[test]
fn missing_input_parks_the_walls_without_an_invented_limiter() {
    for bad in [0.0, -1.0, 1499.0, 30001.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        let scale = Scale::new(&car(bad, 7000.0));
        assert_eq!((scale.limiter, scale.end, scale.red), (None, 8000.0, 7000.0));
        assert!(!scale.passed(1500.0, 4000.0, true));
        assert_eq!(scale.wall_fraction(4000.0), 0.0);
    }
    for bad in [0.0, -1.0, 8000.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        let scale = Scale::new(&car(7050.0, bad));
        assert_eq!(scale.red, 6562.5);
        assert_eq!(scale.limiter, Some(7050.0));
    }
}

#[test]
fn the_existing_gate_releases_only_below_120_and_respects_the_no_shift_setting() {
    let mut s = car(7500.0, 7000.0);
    let red = Scale::new(&s).red;
    s.rpm = 7000.0;
    assert!(gate_state(false, &s, red));
    s.rpm = 6880.0;
    assert!(gate_state(true, &s, red));
    s.rpm = 6879.0;
    assert!(!gate_state(true, &s, red));
    s.rpm = 7500.0;
    s.no_shift_cue = true;
    assert!(!gate_state(true, &s, red));
    s.on_limiter = true;
    assert!(gate_state(false, &s, red));
}
