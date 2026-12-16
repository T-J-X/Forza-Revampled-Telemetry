//! AmgMbuxClassic's layout table and scale maths, from board v3.3
//! (`D:\FH6\dashes\amg_mbux_classic\boards\v3_3\gen_v3_3.mjs.txt`), with no GPU so the unit tests
//! run anywhere.
//!
//! Board degrees run clockwise from 12 o'clock (the board's `P(cx, cy, r, d)`); the kit's angles
//! run clockwise from 3 o'clock, so `kit = board - 90°` ([`kit_angle`]). Positions are local 4K px
//! round the cockpit anchor (1920, 1835).

use fh6_kit::{vec2, Rect, Vec2};

/// The gauges' radius (board `R`).
pub(super) const R: f32 = 200.0;
/// Speedometer centre (board `LC` (1500, 1790)).
pub(super) const SPEEDO: Vec2 = Vec2::new(-420.0, -45.0);
/// Rev counter centre (board `RC` (2340, 1790)).
pub(super) const TACH: Vec2 = Vec2::new(420.0, -45.0);
/// The sweep: from `A0` over `SWEEP` degrees (board `A0` -135°, `A1` +135°).
pub(super) const A0: f32 = -135.0;
pub(super) const SWEEP: f32 = 270.0;

/// The scale band: centre radius and width (board `R - 32`, 16 px), and the lit band's lip.
pub(super) const BAND_R: f32 = R - 32.0;
pub(super) const BAND_W: f32 = 16.0;
pub(super) const LIP_R: f32 = R - 23.0;
/// Ticks: majors from `R - 14` in to `R - 52`, minors to `R - 22`; numerals on `R - 76`.
pub(super) const TICK_OUT: f32 = R - 14.0;
pub(super) const TICK_MAJOR_IN: f32 = R - 52.0;
pub(super) const TICK_MINOR_IN: f32 = R - 22.0;
pub(super) const NUMERAL_R: f32 = R - 76.0;
/// The rev device: the tach's red sector across the tick zone (board `R - 33`, 38 px on a 42 px
/// black keyline).
pub(super) const SECTOR_R: f32 = R - 33.0;
pub(super) const SECTOR_W: f32 = 38.0;
pub(super) const SECTOR_KEY_W: f32 = 42.0;
/// The light-blade needle runs from `NEEDLE_IN` to `NEEDLE_OUT` (board 78 to `R - 8`).
pub(super) const NEEDLE_IN: f32 = 78.0;
pub(super) const NEEDLE_OUT: f32 = R - 8.0;
/// The side arcs: radius, width, and their board-degree spans (left rises from the bottom,
/// right fills from the bottom too: fuel "drains from the top").
pub(super) const SIDE_R: f32 = R + 34.0;
pub(super) const SIDE_W: f32 = 10.0;
pub(super) const SIDE_LEFT: [f32; 2] = [-165.0, -100.0];
pub(super) const SIDE_RIGHT: [f32; 2] = [100.0, 165.0];
/// The centre page (board x 1730..2110, y 1640..1900, r 20).
pub(super) const PAGE: Rect = Rect {
    min: Vec2::new(-190.0, -195.0),
    max: Vec2::new(190.0, 65.0),
};
pub(super) const PAGE_R: f32 = 20.0;
/// The trail's own area inside the page (left of the figures) and the car's place in it.
pub(super) const TRAIL_AREA: Rect = Rect {
    min: Vec2::new(-170.0, -150.0),
    max: Vec2::new(70.0, 50.0),
};
pub(super) const TRAIL_HEAD: Vec2 = Vec2::new(18.0, -135.0);
/// The page's figures column (board x 2040).
pub(super) const FIGURES_X: f32 = 120.0;
/// PRNDS strip: first letter's centre and the pitch (board x 1810 + 75 i, y 1960).
pub(super) const PRNDS_AT: Vec2 = Vec2::new(-110.0, 125.0);
pub(super) const PRNDS_PITCH: f32 = 75.0;
/// The logo zone under the PRNDS strip (house rule: every dash shows the car's brand or the
/// driver's name).
pub(super) const LOGO: Rect = Rect {
    min: Vec2::new(-110.0, 168.0),
    max: Vec2::new(110.0, 212.0),
};
/// The gear pill under the gear at the shift point (board 80 x 20 at (RC.x - 40, RC.y + 96)).
pub(super) const PILL: Rect = Rect {
    min: Vec2::new(TACH.x - 40.0, TACH.y + 96.0),
    max: Vec2::new(TACH.x + 40.0, TACH.y + 116.0),
};

/// The plate frames of the Blender runtime files (`assets/clusters/amg_mbux_classic/ASSETS.md`).
pub(super) const DIAL_PLATE: f32 = 446.0;
pub(super) const ARC_LEFT_PLATE: Rect = Rect {
    min: Vec2::new(-663.0, -13.0),
    max: Vec2::new(-471.0, 193.0),
};
pub(super) const ARC_RIGHT_PLATE: Rect = Rect {
    min: Vec2::new(472.0, -13.0),
    max: Vec2::new(664.0, 193.0),
};
pub(super) const PAGE_PLATE: Rect = Rect {
    min: Vec2::new(-201.0, -206.0),
    max: Vec2::new(201.0, 76.0),
};
/// The blade sprite's frame round its pivot, pointing up (x -8..8, y -198..-70).
pub(super) const BLADE_FRAME: Rect = Rect {
    min: Vec2::new(-8.0, -198.0),
    max: Vec2::new(8.0, -70.0),
};

/// Rev scale end: the limiter plus this headroom, rounded up to the next 1,000 rpm (8,700 gives
/// the board's 9,000; 7,000 gives 8,000; 9,000 gives 10,000; a 4,500 diesel gives 5,000).
pub(super) const REV_HEADROOM: f32 = 250.0;
pub(super) const REV_END_MIN: f32 = 3_000.0;
pub(super) const REV_END_MAX: f32 = 20_000.0;
/// The build-up steps of the rev device, as fractions of the live shift rpm (rev-limiter spec,
/// board v3.3: 0.75, 0.85, 0.93), and their sector levels (rest, steps 1 to 3).
pub(super) const STEPS: [f32; 3] = [0.75, 0.85, 0.93];
pub(super) const LEVELS: [f32; 4] = [0.22, 0.38, 0.55, 0.75];
/// A step goes back down only this far (fraction of the shift rpm) under its edge, so revs that
/// sit on an edge never flicker between two levels.
pub(super) const STEP_HYSTERESIS: f32 = 0.01;
/// The S (sport band) letter of the PRNDS strip: on from the first step, off this far under it.
pub(super) const SPORT_OFF: f32 = 0.70;
/// The needles' afterglow time constant (s): 5% is left after 200 ms (`HISTORY.md`, RESEARCH §4).
pub(super) const AFTERGLOW_TAU: f32 = 0.0668;

/// The kit angle (radians, clockwise from 3 o'clock) of a board angle (degrees from 12 o'clock).
#[must_use]
pub(super) fn kit_angle(board_deg: f32) -> f32 {
    (board_deg - 90.0).to_radians()
}

/// The point at `r` from `c` along a board angle.
#[must_use]
pub(super) fn polar(c: Vec2, r: f32, board_deg: f32) -> Vec2 {
    let a = board_deg.to_radians();
    vec2(c.x + r * a.sin(), c.y - r * a.cos())
}

/// θ(v): the board angle of `v` on a scale that ends at `end` (clamped to the sweep).
#[must_use]
pub(super) fn theta(v: f32, end: f32) -> f32 {
    if end.is_nan() || end <= 0.0 || !v.is_finite() {
        return A0;
    }
    A0 + SWEEP * (v / end).clamp(0.0, 1.0)
}

/// The rev scale's end for a car whose limiter is `limiter` rpm: the limiter plus the headroom,
/// up to the next thousand (the next two thousand past 10,000, so the end is a numeral).
#[must_use]
pub(super) fn rev_end(limiter: f32) -> f32 {
    let l = if limiter.is_finite() { limiter.max(0.0) } else { 0.0 };
    let thousands = ((l + REV_HEADROOM) / 1000.0).ceil() * 1000.0;
    let end = if thousands > 10_000.0 {
        (thousands / 2000.0).ceil() * 2000.0
    } else {
        thousands
    };
    end.clamp(REV_END_MIN, REV_END_MAX)
}

/// The rev scale's tick steps (minor, major) for a scale ending at `end`: half-thousands and
/// thousands to 10,000, then thousands and two-thousands, so the numerals never crowd.
#[must_use]
pub(super) fn rev_steps(end: f32) -> (f32, f32) {
    if end > 10_000.0 {
        (1_000.0, 2_000.0)
    } else {
        (500.0, 1_000.0)
    }
}

/// The speed scale's end in the shown unit: the board's 0–280 mph, and 0–360 km/h (the AMG
/// GT's own metric dial) with the same 10 / 40 steps.
#[must_use]
pub(super) fn speed_end(mph: bool) -> f32 {
    if mph {
        280.0
    } else {
        360.0
    }
}

/// Speed scale steps (minor, major).
pub(super) const SPEED_STEPS: (f32, f32) = (10.0, 40.0);

/// The rev device's state: one instrument, four states (rest, build-up, shift, limiter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Stage {
    /// Below the first step.
    #[default]
    Rest,
    /// Build-up step 1, 2 or 3.
    Build(u8),
    /// At or past the shift rpm: steady and hot.
    Shift,
    /// On the limiter: the only state that strobes.
    Limiter,
}

impl Stage {
    /// The sector's level in this state (1 at the shift point; the limiter strobes on its own).
    #[must_use]
    pub(super) fn level(self) -> f32 {
        match self {
            Stage::Rest => LEVELS[0],
            Stage::Build(n) => LEVELS[usize::from(n.clamp(1, 3))],
            Stage::Shift | Stage::Limiter => 1.0,
        }
    }
}

/// The rev device's state for this frame, from the shared signals only (never a constant of the
/// dash's own): `rpm`, the live `shift_rpm`, the limiter latch, and `no_shift_cue` (RL17: no
/// shift state in the top gear or for a car without a cue; the limiter still shows). `prev` adds
/// the steps' hysteresis.
#[must_use]
pub(super) fn stage(prev: Stage, rpm: f32, shift_rpm: f32, on_limiter: bool, no_shift_cue: bool) -> Stage {
    if on_limiter {
        return Stage::Limiter;
    }
    if shift_rpm.is_nan() || shift_rpm <= 0.0 || !rpm.is_finite() {
        return Stage::Rest;
    }
    let f = rpm / shift_rpm;
    if f >= 1.0 {
        return if no_shift_cue { Stage::Build(3) } else { Stage::Shift };
    }
    let raw = STEPS.iter().filter(|&&e| f >= e).count() as u8;
    let held = match prev {
        Stage::Build(n) => n,
        Stage::Shift | Stage::Limiter => 3,
        Stage::Rest => 0,
    };
    // Going down: hold the previous step until the revs are clearly under its edge.
    let n = if raw < held {
        let mut n = held;
        while n > raw && f < STEPS[usize::from(n) - 1] - STEP_HYSTERESIS {
            n -= 1;
        }
        n
    } else {
        raw
    };
    if n == 0 {
        Stage::Rest
    } else {
        Stage::Build(n)
    }
}

/// The light weights of the three plate renders (keys −135°, −160°, −110°) for the virtual
/// light's azimuth `angle` (radians): the rest render at 1, a swing render on top in proportion.
#[must_use]
pub(super) fn plate_weights(angle: f32) -> [f32; 3] {
    const REST: f32 = -135.0;
    const SWING: f32 = 25.0;
    let d = (angle.to_degrees() - REST) / SWING;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// Number of blade renders (keys every 45° from −135° in the blade's own frame).
pub(super) const BLADE_KEYS: usize = 8;

/// Weights of the eight blade renders for the light at `relative` radians in the blade's frame:
/// the lower neighbour at full weight, the upper on top at the fraction between them.
#[must_use]
pub(super) fn blade_weights(relative: f32) -> [f32; BLADE_KEYS] {
    const REST: f32 = -135.0;
    const STEP: f32 = 45.0;
    let mut w = [0.0; BLADE_KEYS];
    let rel = if relative.is_finite() {
        relative
    } else {
        REST.to_radians()
    };
    let steps = ((rel.to_degrees() - REST) / STEP).rem_euclid(BLADE_KEYS as f32);
    let lo = (steps.floor() as usize) % BLADE_KEYS;
    let hi = (lo + 1) % BLADE_KEYS;
    let f = steps - steps.floor();
    w[lo] = 1.0;
    w[hi] = f;
    // Drawn in index order, so when the upper neighbour comes first it carries the base.
    if hi < lo {
        w[hi] = 1.0;
        w[lo] = 1.0 - f;
    }
    w
}

/// The afterglow's lag after `dt` seconds: it follows the needle with time constant
/// [`AFTERGLOW_TAU`].
#[must_use]
pub(super) fn afterglow(lag: f32, needle: f32, dt: f32) -> f32 {
    let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    needle + (lag - needle) * (-dt / AFTERGLOW_TAU).exp()
}

/// Hottest-tyre fraction for the left arc: 40 °C empty, 120 °C full (MODEL: FH6's tyre
/// temperature unit is not verified; read as °F like BoschDdu's tyre panel). `None` when the game
/// sends no tyre temperature (free roam sends zeros).
#[must_use]
pub(super) fn tyre_fraction(raw_f: [f32; 4]) -> Option<f32> {
    let hottest = raw_f
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .fold(f32::NAN, f32::max);
    if !hottest.is_finite() {
        return None;
    }
    let c = (hottest - 32.0) * (5.0 / 9.0);
    Some(((c - 40.0) / 80.0).clamp(0.0, 1.0))
}

/// The fuel fraction for the right arc, or `None` when the game is not using fuel (0, or a full
/// tank that never moves: FH6 sends 1.0 in free roam).
#[must_use]
pub(super) fn fuel_fraction(fuel: f32) -> Option<f32> {
    (fuel.is_finite() && fuel > 0.0 && fuel < 0.995).then_some(fuel)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn theta_maps_the_board_sweep() {
        assert!(near(theta(0.0, 280.0), -135.0, 1e-4));
        assert!(near(theta(280.0, 280.0), 135.0, 1e-4));
        assert!(near(theta(140.0, 280.0), 0.0, 1e-4), "half scale at 12 o'clock");
        // 100 mph on the board's 280 mph dial.
        assert!(near(theta(100.0, 280.0), -38.571, 1e-2));
        // Clamped at both ends, and safe on hostile input.
        assert!(near(theta(-5.0, 280.0), -135.0, 1e-4));
        assert!(near(theta(999.0, 280.0), 135.0, 1e-4));
        assert!(near(theta(f32::NAN, 280.0), -135.0, 1e-4));
        assert!(near(theta(50.0, 0.0), -135.0, 1e-4));
    }

    #[test]
    fn kit_angles_and_polar_points_agree_with_the_board() {
        // 12 o'clock on the board is -90° in the kit; a point there is straight up.
        assert!(near(kit_angle(0.0), (-90.0_f32).to_radians(), 1e-6));
        let p = polar(Vec2::ZERO, 100.0, 0.0);
        assert!(near(p.x, 0.0, 1e-4) && near(p.y, -100.0, 1e-4));
        let q = polar(Vec2::ZERO, 100.0, 90.0);
        assert!(near(q.x, 100.0, 1e-4) && near(q.y, 0.0, 1e-4));
    }

    #[test]
    fn the_rev_end_rounds_up_past_the_limiter() {
        assert_eq!(rev_end(8_700.0), 9_000.0, "the board's car");
        assert_eq!(rev_end(7_000.0), 8_000.0);
        assert_eq!(rev_end(9_000.0), 10_000.0);
        assert_eq!(rev_end(4_500.0), 5_000.0, "a diesel");
        assert_eq!(rev_end(18_000.0), 20_000.0, "a screaming V12");
        assert_eq!(rev_end(12_000.0), 14_000.0, "past 10,000 the end is an even thousand");
        assert_eq!(rev_end(9_700.0), 10_000.0);
        assert_eq!(rev_end(9_800.0), 12_000.0, "the headroom crosses 10,000");
        assert_eq!(rev_end(0.0), REV_END_MIN, "no limiter known");
        assert_eq!(rev_end(f32::INFINITY), REV_END_MIN);
        assert_eq!(rev_end(90_000.0), REV_END_MAX, "corrupt input");
        // The red sector of the board's car: 8,439 to 8,700 on a 9,000 dial.
        assert!(near(theta(8_439.0, 9_000.0), 118.17, 0.01));
        assert!(near(theta(8_700.0, 9_000.0), 126.0, 0.01));
    }

    #[test]
    fn rev_steps_keep_the_numerals_apart() {
        for limiter in [4_500.0, 7_000.0, 8_700.0, 12_000.0, 18_000.0] {
            let end = rev_end(limiter);
            let (minor, major) = rev_steps(end);
            let numerals = (end / major) as u32 + 1;
            assert!((5..=11).contains(&numerals), "{limiter}: {numerals} numerals");
            assert!(end / minor <= 21.0, "{limiter}: too many ticks");
            assert_eq!(end % major, 0.0, "{limiter}: the end is a numeral");
        }
    }

    #[test]
    fn speed_scales_end_on_a_numeral() {
        for mph in [true, false] {
            let end = speed_end(mph);
            assert_eq!(end % SPEED_STEPS.1, 0.0);
            assert!(end / SPEED_STEPS.0 <= 40.0);
        }
    }

    /// RL15: the steps read the live shift and limiter pair, never the board's 8,439 / 8,700.
    #[test]
    fn stages_follow_the_live_shift_rpm_across_cars() {
        for shift in [4_200.0, 6_500.0, 8_439.0, 11_500.0] {
            let s = |rpm: f32| stage(Stage::Rest, rpm, shift, false, false);
            assert_eq!(s(0.70 * shift), Stage::Rest, "{shift}");
            assert_eq!(s(0.76 * shift), Stage::Build(1), "{shift}");
            assert_eq!(s(0.86 * shift), Stage::Build(2), "{shift}");
            assert_eq!(s(0.94 * shift), Stage::Build(3), "{shift}");
            assert_eq!(s(shift), Stage::Shift, "{shift}");
            assert_eq!(
                stage(Stage::Shift, shift, shift, true, false),
                Stage::Limiter,
                "{shift}"
            );
        }
        // The board's states.
        let b = |rpm: f32| stage(Stage::Rest, rpm, 8_439.0, false, false);
        assert_eq!(b(5_200.0), Stage::Rest);
        assert_eq!(b(6_600.0), Stage::Build(1));
        assert_eq!(b(7_400.0), Stage::Build(2));
        assert_eq!(b(7_900.0), Stage::Build(3));
        assert_eq!(b(8_450.0), Stage::Shift);
    }

    #[test]
    fn stages_hold_on_an_edge_and_respect_no_shift_cue() {
        let shift = 8_000.0;
        let edge = STEPS[1] * shift;
        let up = stage(Stage::Build(1), edge + 1.0, shift, false, false);
        assert_eq!(up, Stage::Build(2));
        assert_eq!(
            stage(up, edge - 20.0, shift, false, false),
            Stage::Build(2),
            "held just under"
        );
        assert_eq!(
            stage(up, edge - 200.0, shift, false, false),
            Stage::Build(1),
            "clearly under"
        );
        // RL17: no shift state, but the limiter still shows.
        assert_eq!(stage(Stage::Rest, shift + 10.0, shift, false, true), Stage::Build(3));
        assert_eq!(stage(Stage::Rest, shift + 10.0, shift, true, true), Stage::Limiter);
        // Hostile input.
        assert_eq!(stage(Stage::Shift, f32::NAN, shift, false, false), Stage::Rest);
        assert_eq!(stage(Stage::Shift, 5_000.0, 0.0, false, false), Stage::Rest);
    }

    #[test]
    fn levels_climb_to_the_shift_point() {
        let order = [
            Stage::Rest,
            Stage::Build(1),
            Stage::Build(2),
            Stage::Build(3),
            Stage::Shift,
        ];
        for w in order.windows(2) {
            assert!(w[0].level() < w[1].level(), "{:?} -> {:?}", w[0], w[1]);
        }
    }

    #[test]
    fn the_afterglow_keeps_five_percent_at_200_ms() {
        let mut lag = 1.0;
        for _ in 0..12 {
            lag = afterglow(lag, 0.0, 1.0 / 60.0);
        }
        assert!(near(lag, 0.05, 0.003), "left {lag}");
        assert!(near(afterglow(0.4, 0.0, f32::NAN), 0.4, 1e-6));
    }

    #[test]
    fn plate_and_blade_weights_pick_the_nearest_renders() {
        assert_eq!(plate_weights((-135.0_f32).to_radians()), [1.0, 0.0, 0.0]);
        assert_eq!(plate_weights((-160.0_f32).to_radians()), [1.0, 1.0, 0.0]);
        assert_eq!(plate_weights(f32::NAN), [1.0, 0.0, 0.0]);
        let w = blade_weights((-135.0_f32).to_radians());
        assert_eq!(w[0], 1.0);
        assert!(w[1..].iter().all(|&v| v == 0.0));
        let half = blade_weights((-112.5_f32).to_radians());
        assert!(near(half[0], 1.0, 1e-5) && near(half[1], 0.5, 1e-4));
    }

    #[test]
    fn side_arc_data_is_none_when_the_game_sends_nothing() {
        assert_eq!(tyre_fraction([0.0; 4]), None);
        assert_eq!(fuel_fraction(0.0), None);
        assert_eq!(fuel_fraction(1.0), None, "free roam's full tank");
        assert_eq!(fuel_fraction(0.4), Some(0.4));
        // 104 °F is 40 °C: empty; 248 °F is 120 °C: full.
        assert!(near(tyre_fraction([104.0, 0.0, 0.0, 0.0]).unwrap_or(-1.0), 0.0, 1e-4));
        assert!(near(
            tyre_fraction([150.0, 248.0, 90.0, 0.0]).unwrap_or(-1.0),
            1.0,
            1e-4
        ));
    }

    #[test]
    fn the_layout_stays_inside_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let inside = |r: Rect| env.contains(r.min) && env.contains(r.max);
        for c in [SPEEDO, TACH] {
            let h = DIAL_PLATE * 0.5;
            assert!(inside(Rect::from_center_size(c, Vec2::splat(DIAL_PLATE))), "{c:?} {h}");
        }
        for r in [ARC_LEFT_PLATE, ARC_RIGHT_PLATE, PAGE_PLATE, LOGO, PILL] {
            assert!(inside(r), "{r:?}");
        }
        assert!(env.contains(PRNDS_AT + vec2(4.0 * PRNDS_PITCH, 20.0)));
        // The page sits between the two dials' lips.
        const _: () = assert!(PAGE.min.x > SPEEDO.x + R + 8.0 && PAGE.max.x < TACH.x - R - 8.0);
        const _: () = assert!(TRAIL_AREA.min.x >= PAGE.min.x && TRAIL_AREA.max.y <= PAGE.max.y);
    }
}
