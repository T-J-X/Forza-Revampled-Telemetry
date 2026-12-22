//! The shift row over the dial: the Z's own trapezoid of nine cells, four pairs that light from the
//! outside in and the red one between them. The logic and the shapes, without a painter.
//!
//! Three looks. **Build-up:** each pair lights on the frame its revs are reached, green, green,
//! amber, amber. **Shift:** the whole row is red and steady, on the frame the needle stands at
//! noon. **Limiter:** the row stays red at about half its light, and a white core in the red cell
//! strobes: the only thing on the dash that does. With no gear to shift to
//! ([`Signals::no_shift_cue`]) the first two are left out and the limiter still shows.
use fh6_kit::math::finite_or;
use fh6_kit::{vec2, Color, LimiterStyle, Rect, Signals, Strobe, StrobeClock, Vec2};

/// Cells in the row.
pub(super) const CELLS: usize = 9;
/// The red cell in the middle.
const RED: usize = 4;
/// Pairs that light one after the other.
const PAIRS: usize = 4;
/// Where each pair lights, as a share of the shift rpm, the outermost first. The car's own steps
/// are about 2,400, 1,800, 1,200 and 600 rpm under a shift at 7,000 (owner's manual p. 5-26).
const LIT_FROM: [f32; PAIRS] = [0.66, 0.74, 0.83, 0.91];
/// A lamp that goes out keeps 1/e of its light for this long (s; the tokens' `shiftLights`).
const RELEASE_TAU: f32 = 0.025;
/// Under this it is out: a falling exponential never ends by itself.
const OUT: f32 = 1e-3;

/// The row's opacity on the limiter, on the board ([`board`]): a quarter of its light at the shift.
const LIMITER_ALPHA: f32 = 0.55;

/// Half the row's width at its upper edge (local px): 0.93 of the dial's radius.
const HALF_WIDTH: f32 = 137.64;
/// Its upper edge (local px).
const TOP: f32 = -116.0;
/// How high a cell is.
pub(super) const HIGH: f32 = 11.0;
/// How far the outer edge leans in on every px down; an inner edge leans by its share of it.
const LEAN: f32 = 0.90;
/// Half the dark line between two cells.
const SEAM: f32 = 0.9;
/// The cells' edges, as shares of the width.
const EDGES: [f32; CELLS + 1] = [0.0, 0.0986, 0.1972, 0.2958, 0.3944, 0.6056, 0.7042, 0.8028, 0.9014, 1.0];
/// The row's three dim mirror images under it, the nearest first: how far below its upper edge each
/// starts, how high it is, and its opacity on the board ([`board`]).
pub(super) const MIRRORS: [(f32, f32, f32); 3] = [(13.5, 4.7, 0.20), (23.5, 4.1, 0.10), (33.0, 3.5, 0.05)];
/// The strobing core of the red cell (width and height, local px): with its glow it stays inside
/// the 42 px of RL13.
const CORE: Vec2 = vec2(30.0, 9.0);

/// What the row says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Look {
    /// The pairs show how far the shift is.
    #[default]
    BuildUp,
    /// Shift now.
    Shift,
    /// On the limiter, or on the bounce off it.
    Limiter,
}

/// `rgb` at an opacity of the board, over black. The board's picture mixes encoded values and the
/// kit mixes light, so its opacities are never used as they are: 0.55 there is 0.27 of the light.
#[must_use]
pub(super) fn board(rgb: u32, alpha: f32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes().map(|c| f32::from(c) / 255.0 * alpha);
    Color::srgb(r, g, b, 1.0)
}

/// How one cell shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Cell {
    /// Its colour with its light in it.
    pub ink: Color,
    /// How strong the light round it is, 0 to 1 of the glow on the board.
    pub glow: f32,
}

/// The row.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct ShiftRow {
    /// Which pairs are on, the outermost first.
    on: [bool; PAIRS],
    /// Their light, 0 to 1.
    light: [f32; PAIRS],
    look: Look,
    /// The shift state, which holds until the revs fall its hysteresis under the shift point.
    shift: bool,
    clock: StrobeClock,
    core: f32,
}

impl ShiftRow {
    /// Advances by `dt` with this frame's signals. A lamp and the shift state go out only
    /// `hysteresis` rpm under the revs they came on at (tokens `revStages.hysteresisRpm`); `style`
    /// is how the driver wants the limiter's light.
    pub fn update(&mut self, sig: &Signals, hysteresis: f32, style: LimiterStyle, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        let shift_rpm = finite_or(sig.shift_rpm, 0.0).max(0.0);
        let under = finite_or(hysteresis, 0.0).max(0.0);
        // No shift point known (a menu, an unknown car), or no gear to shift to: no cue at all.
        let cue = shift_rpm >= 1.0 && !sig.no_shift_cue;
        let holds = |from: f32, was: bool| rpm >= if was { from - under } else { from };
        self.shift = cue && (holds(shift_rpm, self.shift) || sig.shift_look_holds());
        self.look = if sig.on_limiter || sig.limiter_held {
            Look::Limiter
        } else if self.shift {
            Look::Shift
        } else {
            Look::BuildUp
        };
        let left = (-finite_or(dt, 0.0).max(0.0) / RELEASE_TAU).exp();
        for ((on, light), share) in self.on.iter_mut().zip(&mut self.light).zip(LIT_FROM) {
            *on = cue && holds(share * shift_rpm, *on);
            *light = if *on {
                1.0
            } else if *light * left > OUT {
                *light * left
            } else {
                0.0
            };
        }
        self.clock.update(sig.limiter_light_on(style), dt);
        self.core = Strobe::LIMITER.limiter_light(&self.clock, self.clock.t(), style);
    }

    /// What the row says this frame.
    #[must_use]
    pub fn look(&self) -> Look {
        self.look
    }

    /// Cell `i`, counted from the left.
    #[must_use]
    pub fn cell(&self, i: usize) -> Cell {
        let red = |alpha: f32| Cell {
            ink: board(inks(RED).0, alpha),
            glow: alpha,
        };
        match self.look {
            Look::Shift => red(1.0),
            Look::Limiter => red(LIMITER_ALPHA),
            Look::BuildUp => {
                let pair = i.min(CELLS - 1 - i.min(CELLS - 1));
                let (lit, dark) = inks(pair);
                let light = self.light.get(pair).copied().unwrap_or(0.0);
                Cell {
                    ink: Color::rgb_u32(dark).lerp(Color::rgb_u32(lit), light),
                    glow: light,
                }
            }
        }
    }

    /// The light of the core, 0 to 1: `None` while there is no limiter to show.
    #[must_use]
    pub fn core(&self) -> Option<f32> {
        self.clock.running().then_some(self.core)
    }

    /// The core's colour at its light: dark red to white.
    #[must_use]
    pub fn core_ink(light: f32) -> Color {
        Color::rgb_u32(0x1A_0307).lerp(Color::WHITE, light)
    }

    /// True while a light changes without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.clock.running() || self.light.iter().any(|l| *l > 0.0 && *l < 1.0)
    }
}

/// A cell's colour lit and dark, by its distance from the row's end. The car's own colours, so the
/// driver's palette never touches them.
fn inks(from_end: usize) -> (u32, u32) {
    match from_end {
        0 | 1 => (0x46_C765, 0x0F_3B20),
        2 | 3 => (0xE2_B768, 0x40_330F),
        _ => (0xFF_2F3A, 0x3A_0A12),
    }
}

/// The four corners of cell `i` between `from` and `to` px under the row's upper edge (local px):
/// upper left, upper right, lower right, lower left.
#[must_use]
pub(super) fn quad(i: usize, from: f32, to: f32) -> [Vec2; 4] {
    let i = i.min(CELLS - 1);
    let x = |edge: f32, y: f32| {
        let out = (2.0 * edge - 1.0) * HALF_WIDTH;
        out * (1.0 - LEAN * y / HALF_WIDTH)
    };
    let (l, r) = (EDGES[i], EDGES[i + 1]);
    [
        vec2(x(l, from) + SEAM, TOP + from),
        vec2(x(r, from) - SEAM, TOP + from),
        vec2(x(r, to) - SEAM, TOP + to),
        vec2(x(l, to) + SEAM, TOP + to),
    ]
}

/// The strobing core's place (local px).
#[must_use]
pub(super) fn core_rect() -> Rect {
    Rect::from_xywh(-0.5 * CORE.x, TOP + 0.5 * (HIGH - CORE.y), CORE.x, CORE.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{revs_bounce_frame, sequence_frame, SEQUENCE_DT};
    use fh6_core::config::AppConfig;
    use fh6_core::telemetry::FH6TelemetryData;
    use fh6_kit::{Gear, SignalSmoother, Tokens};

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];
    const UNDER: f32 = 120.0;

    /// Signals at `rpm` for a car that shifts at `shift` and cuts at `limiter`.
    fn at(rpm: f32, shift: f32, limiter: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            shift_rpm: shift,
            limiter_rpm: limiter,
            gear: Gear::Forward(3),
            throttle: 1.0,
            ..Signals::default()
        }
    }

    fn step(row: &mut ShiftRow, sig: &Signals, hz: f32) {
        row.update(sig, UNDER, LimiterStyle::Strobe, 1.0 / hz);
    }

    fn full(from_end: usize) -> Cell {
        Cell {
            ink: Color::rgb_u32(inks(from_end).0),
            glow: 1.0,
        }
    }

    fn out(from_end: usize) -> Cell {
        Cell {
            ink: Color::rgb_u32(inks(from_end).1),
            glow: 0.0,
        }
    }

    /// How many pairs burn at full light.
    fn lit(row: &ShiftRow) -> usize {
        (0..PAIRS).filter(|i| row.cell(*i) == full(*i)).count()
    }

    #[test]
    fn the_pairs_light_on_their_frame_for_a_slow_a_normal_and_a_fast_engine() {
        for (shift, limiter) in [
            (4_400.0, 4_600.0),
            (7_000.0, 7_500.0),
            (8_439.0, 8_700.0),
            (14_000.0, 15_000.0),
        ] {
            let mut row = ShiftRow::default();
            step(&mut row, &at(900.0, shift, limiter), 60.0);
            assert_eq!(lit(&row), 0);
            for (i, share) in LIT_FROM.iter().enumerate() {
                step(&mut row, &at(share * shift - 1.0, shift, limiter), 60.0);
                assert_eq!(lit(&row), i, "{shift}: too early");
                step(&mut row, &at(share * shift + 1.0, shift, limiter), 60.0);
                assert_eq!(lit(&row), i + 1, "{shift}: pair {i} on its frame");
                // Both sides are the same, and the middle waits for the shift.
                assert_eq!(row.cell(i), row.cell(CELLS - 1 - i));
                assert_eq!(row.cell(RED), out(RED));
            }
            step(&mut row, &at(shift - 1.0, shift, limiter), 60.0);
            assert_eq!(row.look(), Look::BuildUp);
        }
    }

    #[test]
    fn a_pair_goes_out_120_rpm_under_and_ends_dark_at_every_frame_rate() {
        for hz in RATES {
            let (mut row, from) = (ShiftRow::default(), LIT_FROM[0] * 7_000.0);
            step(&mut row, &at(from, 7_000.0, 7_500.0), hz);
            step(&mut row, &at(from - 119.0, 7_000.0, 7_500.0), hz);
            assert_eq!(lit(&row), 1, "{hz} Hz: revs that shake never flicker it");
            assert!(!row.animating());
            let mut last = 1.0;
            for _ in 0..(0.05 * hz) as usize {
                step(&mut row, &at(from - 121.0, 7_000.0, 7_500.0), hz);
                assert!(row.cell(0).glow < last && row.animating(), "{hz} Hz");
                last = row.cell(0).glow;
            }
            assert!(
                (last - (-2.0f32).exp()).abs() < 0.01,
                "{hz} Hz: {last} left after 50 ms"
            );
            for _ in 0..(0.15 * hz) as usize {
                step(&mut row, &at(from - 121.0, 7_000.0, 7_500.0), hz);
            }
            assert_eq!(row.cell(0), out(0), "{hz} Hz");
            assert!(!row.animating(), "{hz} Hz: it comes to rest");
        }
    }

    #[test]
    fn the_whole_row_is_red_and_steady_from_the_shift_to_120_under_it() {
        let mut row = ShiftRow::default();
        step(&mut row, &at(6_999.0, 7_000.0, 7_500.0), 60.0);
        assert_eq!(row.look(), Look::BuildUp);
        for rpm in [7_000.0, 7_030.0, 6_970.0, 6_881.0, 7_300.0] {
            step(&mut row, &at(rpm, 7_000.0, 7_500.0), 60.0);
            assert_eq!(row.look(), Look::Shift, "{rpm}");
            assert!((0..CELLS).all(|i| row.cell(i) == full(RED)));
            assert!(
                row.core().is_none() && !row.animating(),
                "{rpm}: nothing strobes at the shift"
            );
        }
        step(&mut row, &at(6_879.0, 7_000.0, 7_500.0), 60.0);
        assert_eq!(row.look(), Look::BuildUp);
    }

    /// The row through a review sequence.
    fn through(frames: u32, frame: impl Fn(u32) -> FH6TelemetryData, style: LimiterStyle) -> Vec<(Signals, ShiftRow)> {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let (mut smoother, mut row) = (SignalSmoother::new(), ShiftRow::default());
        (0..frames)
            .map(|i| {
                let sig = smoother.update(&frame(i), &config, &tokens, SEQUENCE_DT);
                row.update(&sig, tokens.rev_stages.hysteresis_rpm, style, SEQUENCE_DT);
                (sig, row)
            })
            .collect()
    }

    #[test]
    fn only_the_core_strobes_and_it_starts_lit() {
        let run = through(60, sequence_frame, LimiterStyle::Strobe);
        assert_eq!(run[27].1.look(), Look::Shift);
        assert!(run[27].1.core().is_none());
        let core: Vec<f32> = run[28..42].iter().map(|r| r.1.core().unwrap()).collect();
        let want = [1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0];
        assert_eq!(core, want, "three frames on, three off");
        for (i, r) in run[28..42].iter().enumerate() {
            assert_eq!(r.1.look(), Look::Limiter, "frame {}", i + 28);
            assert!(
                (0..CELLS).all(|c| r.1.cell(c) == run[28].1.cell(c)),
                "the cells hold still"
            );
        }
        // On the upshift's frame the engine still turns 8,600 of 8,700. On the next it has left the
        // limiter, and strobe and look are both gone.
        assert!(run[42].0.on_limiter && !run[43].0.on_limiter);
        assert!(run[43].1.core().is_none());
        assert_ne!(run[43].1.look(), Look::Limiter);
        assert_eq!(run[59].1.look(), Look::BuildUp);
    }

    #[test]
    fn a_bouncing_engine_flickers_nothing_but_the_core() {
        for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
            let run = through(102, revs_bounce_frame, style);
            let first = run.iter().position(|r| r.0.on_limiter).unwrap();
            for (i, r) in run.iter().enumerate().skip(first) {
                assert_eq!(r.1.look(), Look::Limiter, "{style:?}, frame {i}");
                match style {
                    LimiterStyle::Strobe => assert_eq!(r.1.core().is_some(), r.0.on_limiter),
                    LimiterStyle::Breath => assert!(r.1.core().is_some_and(|c| (0.59..=1.0).contains(&c))),
                    LimiterStyle::Steady => assert_eq!(r.1.core(), Some(1.0)),
                }
            }
        }
    }

    #[test]
    fn with_no_gear_to_shift_to_only_the_limiter_shows() {
        let mut row = ShiftRow::default();
        for rpm in [5_000.0, 6_500.0, 7_100.0, 7_350.0] {
            let sig = Signals {
                no_shift_cue: true,
                ..at(rpm, 7_000.0, 7_500.0)
            };
            step(&mut row, &sig, 60.0);
            assert_eq!((row.look(), lit(&row)), (Look::BuildUp, 0), "{rpm}");
        }
        let sig = Signals {
            no_shift_cue: true,
            on_limiter: true,
            limiter_held: true,
            ..at(7_480.0, 7_000.0, 7_500.0)
        };
        step(&mut row, &sig, 60.0);
        assert_eq!((row.look(), row.core()), (Look::Limiter, Some(1.0)));
    }

    #[test]
    fn broken_packets_light_nothing() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0] {
            let mut row = ShiftRow::default();
            row.update(&at(bad, bad, bad), bad, LimiterStyle::Strobe, bad);
            assert_eq!((row.look(), lit(&row)), (Look::BuildUp, 0), "{bad}");
            assert!(row.core().is_none());
        }
    }

    #[test]
    fn the_strobe_stands_out_of_a_row_that_stays_lit() {
        let sig = Signals {
            on_limiter: true,
            limiter_held: true,
            ..at(7_480.0, 7_000.0, 7_500.0)
        };
        let mut row = ShiftRow::default();
        step(&mut row, &sig, 60.0);
        let cell = row.cell(RED).ink.luminance();
        // The board's 0.55 is about a quarter of the light, not half of it.
        assert!((0.2..0.3).contains(&(cell / full(RED).ink.luminance())), "{cell}");
        // The core's two halves are lighter and darker than the red round it.
        assert_eq!(ShiftRow::core_ink(1.0), Color::WHITE);
        assert!(ShiftRow::core_ink(0.0).luminance() < 0.1 * cell);
    }

    #[test]
    fn the_mirrors_fade_downwards_clear_of_each_other() {
        let mut above = (HIGH, 1.0);
        for (from, high, alpha) in MIRRORS {
            assert!(from > above.0 + 2.0 && alpha <= 0.5 * above.1, "{from}");
            above = (from + high, alpha);
        }
    }

    #[test]
    fn the_row_is_the_boards() {
        // From the board: 1.86 D wide with D = 148, from y 1719 on (the anchor is at 1835).
        let (first, last) = (quad(0, 0.0, HIGH), quad(CELLS - 1, 0.0, HIGH));
        assert!((last[1].x - first[0].x - (1.86 * 148.0 - 2.0 * SEAM)).abs() < 0.01);
        assert_eq!((first[0].y, first[2].y), (1_719.0 - 1_835.0, 1_730.0 - 1_835.0));
        for i in 0..CELLS {
            let (a, b) = (quad(i, 0.0, HIGH), quad(CELLS - 1 - i, 0.0, HIGH));
            assert!(
                (a[0].x + b[1].x).abs() < 1e-3 && (a[3].x + b[2].x).abs() < 1e-3,
                "{i} mirrors"
            );
            if i > 0 {
                let before = quad(i - 1, 0.0, HIGH);
                assert!(
                    (a[0].x - before[1].x - 2.0 * SEAM).abs() < 0.01,
                    "the line between cells"
                );
            }
        }
        // The core sits in the red cell, and with 4 px of glow on every side it stays under 42.
        let (red, core) = (quad(RED, 0.0, HIGH), core_rect());
        assert!(core.min.x > red[3].x && core.max.x < red[2].x);
        assert!(core.min.y >= red[0].y && core.max.y <= red[2].y);
        assert!(core.width() + 8.0 <= 42.0);
    }
}
