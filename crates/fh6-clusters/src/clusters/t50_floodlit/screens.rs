//! What the two screens beside the dial show: figures, bars, the G dot and the warning lamps. No
//! painter in here, so every rule below has a test that needs no GPU.
//!
//! - Digits wait for a real change before they move, and on the limiter speed and power rest on
//!   their peak ([`Held`]), so nothing the driver reads ever flickers. The G figure shows each value
//!   for a fifth of a second ([`Paced`]); the dot beside it moves at once.
//! - A lamp lights on the frame its cause appears and stays lit for a moment after it goes, so a
//!   wheel on the edge of its grip gives a steady lamp.
//! - What the game does not send stays dark. It is never shown as a zero.
use super::motion::Held;
use crate::common::gball::felt_force;
use crate::common::race::{abs_condition, TC_REAR_SLIP, TYRE_OVERHEAT_C};
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::{Hysteresis, PowerUnit, Signals, Smoothed, SpeedUnit, Vec2};

/// Cells in the fuel stack and in the tyre-heat stack.
pub(super) const CELLS: u8 = 9;
/// The G ring's edge, where the dot stops.
pub(super) const RING_G: f32 = 1.5;

/// Free roam sends a full tank that never drains: from here up the stack is a still picture.
const FUEL_STILL: f32 = 0.995;
/// Below this share of the tank the fuel stack warns.
const FUEL_LOW: f32 = 0.15;
/// Below this (120 °F) a tyre is cold.
const TYRE_COLD_C: f32 = 49.0;
/// A tyre keeps its colour until it is this far (°C) past the edge.
const TYRE_PLAY_C: f32 = 2.0;
/// The heat stack is empty here (°C) and full where a tyre overheats.
const STACK_FROM_C: f32 = 20.0;
/// Watts in a horsepower.
const W_PER_HP: f32 = 745.7;
/// The power bar ends on the next whole step (W) above the most this car has made...
const BAR_STEP_W: f32 = 100_000.0;
/// ...and never below this.
const BAR_LEAST_W: f32 = 300_000.0;
/// A pull begins at this much throttle.
const PULL_ON: f32 = 0.9;
/// A shorter lift than this (s) is a gear change: the pull goes on and keeps its peak.
const PULL_GAP_S: f32 = 1.5;
/// Time constant of the power bar (s).
const BAR_TAU: f32 = 0.10;
/// The bar rests once it is this close to its goal: 0.05 px of its 136.
const BAR_REST: f32 = 4e-4;
/// The G figure keeps a value this long (s). When the limiter cuts in, the force falls through six
/// values in a tenth of a second: nobody can read that, and the digit's pixels would flash.
const FIGURE_S: f32 = 0.2;
/// A lamp stays lit this long (s) after its cause has gone, so it can never flash 3 times a second.
const LAMP_HOLD_S: f32 = 0.4;

/// `v`, or 0 when it is not a number.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// True while the engine bounces off its limiter: speed and power rest on their peak. A lift ends
/// that at once, or the figures would lag behind the car.
fn at_the_cut(sig: &Signals) -> bool {
    sig.limiter_held && sig.throttle >= 0.5
}

/// A stack of [`CELLS`] cells. A cell changes only when the value is clearly past its edge.
#[derive(Debug, Clone)]
struct Stack(Hysteresis);

impl Stack {
    fn new() -> Self {
        Self(Hysteresis::new(0.0, 0.6))
    }

    /// How many cells `share` (0 to 1) lights.
    fn update(&mut self, share: f32) -> u8 {
        let cells = self.0.update(finite(share).clamp(0.0, 1.0) * f32::from(CELLS));
        u8::try_from(cells).unwrap_or(0).min(CELLS)
    }
}

/// A figure that waits for a real change and then keeps each value for [`FIGURE_S`].
#[derive(Debug, Clone)]
struct Paced {
    shown: Hysteresis,
    figure: i64,
    /// Until the next change (s).
    wait: f32,
}

impl Paced {
    /// A figure whose digits change once the value is `step` away from the one on show.
    fn new(step: f32) -> Self {
        Self {
            shown: Hysteresis::new(0.0, step),
            figure: 0,
            wait: 0.0,
        }
    }

    fn update(&mut self, value: f32, dt: f32, snap: bool) -> i64 {
        self.wait = if snap { 0.0 } else { (self.wait - dt).max(0.0) };
        if self.wait <= 0.0 {
            let figure = self.shown.update(value);
            if figure != self.figure {
                self.figure = figure;
                self.wait = FIGURE_S;
            }
        }
        self.figure
    }
}

/// How a tyre is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Heat {
    /// Below 120 °F: little grip yet.
    #[default]
    Cold,
    /// In its working range.
    Working,
    /// Overheating.
    Hot,
}

impl Heat {
    /// What a tyre at `c` degrees Celsius is now, having been `self`.
    fn next(self, c: f32) -> Self {
        let (cold, hot) = match self {
            Self::Cold => (TYRE_COLD_C + TYRE_PLAY_C, TYRE_OVERHEAT_C),
            Self::Working => (TYRE_COLD_C, TYRE_OVERHEAT_C),
            Self::Hot => (TYRE_COLD_C, TYRE_OVERHEAT_C - TYRE_PLAY_C),
        };
        if c < cold {
            Self::Cold
        } else if c >= hot {
            Self::Hot
        } else {
            Self::Working
        }
    }
}

/// The four tyres: front left, front right, rear left, rear right.
#[derive(Debug, Clone)]
pub(super) struct Tyres {
    /// False while the game sends no temperatures: the figures and the lens stay dark.
    pub(super) sent: bool,
    /// The temperatures in the driver's unit.
    pub(super) figures: [i64; 4],
    /// The state each tyre is coloured by.
    pub(super) heat: [Heat; 4],
    /// Lit cells of the heat stack: the hottest tyre.
    pub(super) cells: u8,
    all: Heat,
    shown: [Hysteresis; 4],
    stack: Stack,
}

impl Tyres {
    fn new() -> Self {
        Self {
            sent: false,
            figures: [0; 4],
            heat: [Heat::Cold; 4],
            cells: 0,
            all: Heat::Cold,
            shown: [Hysteresis::new(0.0, 1.0); 4],
            stack: Stack::new(),
        }
    }

    /// The lens at the top of the dial: lit while the set as a whole is still cold.
    pub(super) fn lens(&self) -> bool {
        self.sent && self.all == Heat::Cold
    }

    /// `raw` is what the packet holds: °F, as every Forza title sends it.
    fn update(&mut self, raw: [f32; 4], unit: SpeedUnit) {
        self.sent = raw.iter().any(|t| t.is_finite() && *t != 0.0);
        if !self.sent {
            *self = Self::new();
            return;
        }
        let (mut hottest, mut sum) = (f32::MIN, 0.0);
        for (i, f) in raw.into_iter().enumerate() {
            let f = finite(f);
            let c = (f - 32.0) * 5.0 / 9.0;
            hottest = hottest.max(c);
            sum += c;
            self.heat[i] = self.heat[i].next(c);
            let figure = if unit == SpeedUnit::Mph { f } else { c };
            self.figures[i] = self.shown[i].update(figure).clamp(-99, 999);
        }
        self.all = self.all.next(sum / 4.0);
        self.cells = self
            .stack
            .update((hottest - STACK_FROM_C) / (TYRE_OVERHEAT_C - STACK_FROM_C));
    }
}

/// What the fuel stack shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Tank {
    /// The game sends no fuel: dark.
    #[default]
    Unsent,
    /// A tank that never drains: a still picture, so it is drawn dim.
    Still,
    /// Being used.
    InUse,
    /// Nearly empty.
    Low,
}

/// The fuel stack.
#[derive(Debug, Clone)]
pub(super) struct Fuel {
    /// How to draw it.
    pub(super) tank: Tank,
    /// Lit cells: at least one while there is any fuel, so a low tank always shows its warning.
    pub(super) cells: u8,
    stack: Stack,
}

impl Fuel {
    fn new() -> Self {
        Self {
            tank: Tank::Unsent,
            cells: 0,
            stack: Stack::new(),
        }
    }

    fn update(&mut self, share: f32) {
        let share = finite(share).clamp(0.0, 1.0);
        self.tank = if share <= 0.0 {
            Tank::Unsent
        } else if share >= FUEL_STILL {
            Tank::Still
        } else if share < FUEL_LOW {
            Tank::Low
        } else {
            Tank::InUse
        };
        let lit = self.stack.update(share);
        self.cells = if self.tank == Tank::Unsent { 0 } else { lit.max(1) };
    }
}

/// The engine's power and the most it made in this pull.
#[derive(Debug, Clone)]
pub(super) struct Power {
    /// The most of this pull, in the driver's unit. Never below the figure for now.
    pub(super) most: i64,
    /// This car has made 1,000 or more, so its figures keep a size that has room for four digits.
    pub(super) four_digits: bool,
    now: Held,
    most_shown: Hysteresis,
    bar: Smoothed<f32>,
    goal: f32,
    /// The peak's tick moves as the bar does, so in a pull the bar always ends at it.
    mark: Smoothed<f32>,
    mark_goal: f32,
    peak_w: f32,
    best_w: f32,
    lifted: f32,
    car: i32,
}

impl Power {
    fn new(car: i32) -> Self {
        Self {
            most: 0,
            four_digits: false,
            now: Held::new(3.0),
            most_shown: Hysteresis::new(0.0, 3.0),
            bar: Smoothed::new(0.0, BAR_TAU),
            goal: 0.0,
            mark: Smoothed::new(0.0, BAR_TAU),
            mark_goal: 0.0,
            peak_w: 0.0,
            best_w: 0.0,
            lifted: PULL_GAP_S,
            car,
        }
    }

    /// The power now, in the driver's unit.
    pub(super) fn figure(&self) -> i64 {
        self.now.figure()
    }

    /// How much of the bar is lit, 0 to 1.
    pub(super) fn bar(&self) -> f32 {
        self.bar.value()
    }

    /// Where the peak's tick stands on the bar, 0 to 1.
    pub(super) fn tick(&self) -> f32 {
        self.mark.value()
    }

    fn update(&mut self, sig: &Signals, watts: f32, dt: f32, snap: bool) {
        let watts = finite(watts).max(0.0);
        let another = sig.car_ordinal != self.car;
        if another {
            *self = Self::new(sig.car_ordinal);
        }
        if sig.throttle >= PULL_ON {
            if self.lifted >= PULL_GAP_S {
                self.peak_w = 0.0;
            }
            self.lifted = 0.0;
        } else {
            self.lifted = (self.lifted + dt).min(PULL_GAP_S);
        }
        self.peak_w = self.peak_w.max(watts);
        self.best_w = self.best_w.max(watts);

        let unit = match sig.power_unit {
            PowerUnit::Hp => W_PER_HP,
            PowerUnit::Kw => 1000.0,
        };
        let now = self.now.update(watts / unit, at_the_cut(sig), 9999);
        self.most = self.most_shown.update(self.peak_w / unit).clamp(0, 9999).max(now);
        self.four_digits = self.best_w / unit >= 999.5;

        let end = ((self.best_w / BAR_STEP_W).ceil() * BAR_STEP_W).max(BAR_LEAST_W);
        self.mark_goal = (self.peak_w / end).clamp(0.0, 1.0);
        self.goal = (self.now.value() * unit / end).clamp(0.0, 1.0);
        for (shown, goal) in [(&mut self.bar, self.goal), (&mut self.mark, self.mark_goal)] {
            let at = shown.update(goal, dt);
            if snap || another || (at - goal).abs() <= BAR_REST {
                shown.reset(goal);
            }
        }
    }

    fn animating(&self) -> bool {
        self.bar.value() != self.goal || self.mark.value() != self.mark_goal
    }
}

/// A warning lamp.
#[derive(Debug, Clone, Copy, Default)]
struct Lamp {
    cause: bool,
    left: f32,
}

impl Lamp {
    fn update(&mut self, cause: bool, dt: f32, snap: bool) {
        self.cause = cause;
        self.left = if cause {
            LAMP_HOLD_S
        } else if snap {
            0.0
        } else {
            (self.left - dt).max(0.0)
        };
    }

    fn lit(self) -> bool {
        self.left > 0.0
    }

    /// True while it waits to go out.
    fn animating(self) -> bool {
        self.lit() && !self.cause
    }
}

/// Everything on the two screens.
#[derive(Debug, Clone)]
pub(super) struct Screens {
    /// The tyres' temperatures.
    pub(super) tyres: Tyres,
    /// The fuel.
    pub(super) fuel: Fuel,
    /// The engine's power.
    pub(super) power: Power,
    /// The G dot from the ring's centre, in g, y down: where the force pushes the driver.
    pub(super) g: Vec2,
    /// The size of that force, in tenths of a g.
    pub(super) g_tenths: i64,
    speed: Held,
    g_shown: Paced,
    brakes: Lamp,
    grip: Lamp,
    handbrake: Lamp,
}

impl Screens {
    pub(super) fn new() -> Self {
        Self {
            tyres: Tyres::new(),
            fuel: Fuel::new(),
            power: Power::new(0),
            g: Vec2::ZERO,
            g_tenths: 0,
            speed: Held::new(0.6),
            g_shown: Paced::new(0.8),
            brakes: Lamp::default(),
            grip: Lamp::default(),
            handbrake: Lamp::default(),
        }
    }

    /// The speed in the driver's unit, 0 to 999.
    pub(super) fn speed(&self) -> i64 {
        self.speed.figure()
    }

    /// A front tyre is past its grip under braking.
    pub(super) fn brakes_lamp(&self) -> bool {
        self.brakes.lit()
    }

    /// A tyre is past its grip.
    pub(super) fn grip_lamp(&self) -> bool {
        self.grip.lit()
    }

    /// The handbrake is on.
    pub(super) fn handbrake_lamp(&self) -> bool {
        self.handbrake.lit()
    }

    /// Takes in one frame. `snap` puts everything on its value at once: the first frame, and a
    /// dash that comes back from hidden.
    pub(super) fn update(&mut self, sig: &Signals, data: &FH6TelemetryData, dt: f32, snap: bool) {
        let dt = finite(dt).max(0.0);
        self.speed.update(sig.speed, at_the_cut(sig), 999);
        self.tyres.update(
            [
                data.tire_temp_fl,
                data.tire_temp_fr,
                data.tire_temp_rl,
                data.tire_temp_rr,
            ],
            sig.unit,
        );
        self.fuel.update(data.fuel);
        self.power.update(sig, data.power_watts, dt, snap);

        let felt = felt_force(sig.g_lat, sig.g_long);
        let size = felt.length();
        self.g = if size > RING_G { felt * (RING_G / size) } else { felt };
        self.g_tenths = self
            .g_shown
            .update(sig.g_lat.hypot(sig.g_long) * 10.0, dt, snap)
            .clamp(0, 99);

        let slip = [
            data.tire_combined_slip_fl,
            data.tire_combined_slip_fr,
            data.tire_combined_slip_rl,
            data.tire_combined_slip_rr,
        ]
        .map(|s| finite(s).abs());
        let front = slip[0].max(slip[1]);
        self.brakes.update(abs_condition(front, sig.brake), dt, snap);
        self.grip.update(slip.iter().any(|s| *s > TC_REAR_SLIP), dt, snap);
        self.handbrake.update(sig.handbrake > 0.5, dt, snap);
    }

    /// True while something here still moves without new data.
    pub(super) fn animating(&self) -> bool {
        self.power.animating() || [self.brakes, self.grip, self.handbrake].iter().any(|l| l.animating())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{self, SEQUENCE_DT};
    use fh6_core::config::AppConfig;
    use fh6_kit::{SignalSmoother, Tokens};

    fn sig() -> Signals {
        Signals {
            race_on: true,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8447.0,
            ..Signals::default()
        }
    }

    /// Four tyres at `f` degrees Fahrenheit.
    fn tyres(f: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            tire_temp_fl: f,
            tire_temp_fr: f,
            tire_temp_rl: f,
            tire_temp_rr: f,
            ..Default::default()
        }
    }

    fn watts(w: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            power_watts: w,
            ..Default::default()
        }
    }

    #[test]
    fn what_the_game_does_not_send_stays_dark() {
        let mut s = Screens::new();
        s.update(&sig(), &tyres(180.0), SEQUENCE_DT, true);
        assert!(s.tyres.sent && s.tyres.cells > 0);
        s.update(&sig(), &FH6TelemetryData::default(), SEQUENCE_DT, false);
        assert!(!s.tyres.sent && !s.tyres.lens());
        assert_eq!((s.tyres.figures, s.tyres.cells), ([0; 4], 0));
        assert_eq!((s.fuel.tank, s.fuel.cells), (Tank::Unsent, 0));
    }

    #[test]
    fn tyres_read_in_the_drivers_unit() {
        let mut s = Screens::new();
        s.update(&sig(), &tyres(212.0), SEQUENCE_DT, true);
        assert_eq!(s.tyres.figures, [212; 4]);
        let metric = Signals {
            unit: SpeedUnit::Kmh,
            ..sig()
        };
        s.update(&metric, &tyres(212.0), SEQUENCE_DT, false);
        assert_eq!(s.tyres.figures, [100; 4]);
    }

    #[test]
    fn a_tyre_on_the_edge_keeps_its_colour() {
        let mut s = Screens::new();
        let mut heat = |f: f32| {
            s.update(&sig(), &tyres(f), SEQUENCE_DT, false);
            assert_eq!(s.tyres.lens(), s.tyres.heat[0] == Heat::Cold, "{f}");
            s.tyres.heat[0]
        };
        assert_eq!(heat(86.0), Heat::Cold);
        assert_eq!(heat(122.0), Heat::Cold, "inside the play");
        assert_eq!(heat(125.0), Heat::Working);
        assert_eq!(heat(121.0), Heat::Working, "inside the play");
        assert_eq!(heat(119.0), Heat::Cold);
        assert_eq!(heat(183.0), Heat::Working);
        assert_eq!(heat(234.0), Heat::Hot);
        assert_eq!(heat(231.0), Heat::Hot, "inside the play");
        assert_eq!(heat(228.0), Heat::Working);
    }

    #[test]
    fn the_heat_stack_is_full_where_a_tyre_overheats() {
        let mut s = Screens::new();
        let mut cells = |f: f32| {
            s.update(&sig(), &tyres(f), SEQUENCE_DT, true);
            s.tyres.cells
        };
        assert_eq!(cells(60.0), 0);
        assert!((5..=7).contains(&cells(183.0)));
        assert_eq!(cells(234.0), CELLS);
        assert_eq!(cells(300.0), CELLS);
    }

    #[test]
    fn a_low_tank_always_shows_its_warning_and_a_full_one_that_never_drains_is_still() {
        let mut s = Screens::new();
        let mut fuel = |share: f32| {
            let data = FH6TelemetryData {
                fuel: share,
                ..Default::default()
            };
            s.update(&sig(), &data, SEQUENCE_DT, false);
            (s.fuel.tank, s.fuel.cells)
        };
        assert_eq!(fuel(1.0), (Tank::Still, CELLS));
        assert_eq!(fuel(0.98), (Tank::InUse, CELLS));
        assert_eq!(fuel(0.5).0, Tank::InUse);
        assert_eq!(fuel(0.14), (Tank::Low, 1));
        assert_eq!(fuel(0.01), (Tank::Low, 1));
        assert_eq!(fuel(0.0), (Tank::Unsent, 0));
    }

    #[test]
    fn a_value_that_trembles_moves_no_cell_and_no_digit() {
        let mut s = Screens::new();
        let mut seen = Vec::new();
        for i in 0..40 {
            let by = if i % 2 == 0 { 0.3 } else { -0.3 };
            let data = FH6TelemetryData {
                fuel: 0.5 + by / 100.0,
                power_watts: 200_000.0 + by * 3000.0,
                ..tyres(180.5 + by)
            };
            let sig = Signals {
                speed: 118.5 + by * 0.3,
                g_lat: 0.25 + by * 0.05,
                ..sig()
            };
            s.update(&sig, &data, SEQUENCE_DT, i == 0);
            seen.push((
                s.speed(),
                s.tyres.figures,
                s.tyres.cells,
                s.fuel.cells,
                s.power.figure(),
                s.power.most,
                s.g_tenths,
            ));
        }
        assert!(seen[1..].iter().all(|v| *v == seen[1]), "{seen:?}");
    }

    #[test]
    fn a_gear_change_keeps_the_peak_and_the_next_pull_starts_a_new_one() {
        let mut s = Screens::new();
        let mut drive = |throttle: f32, w: f32, seconds: f32| {
            let sig = Signals { throttle, ..sig() };
            for _ in 0..(seconds / SEQUENCE_DT).round() as u32 {
                s.update(&sig, &watts(w), SEQUENCE_DT, false);
            }
            (s.power.figure(), s.power.most)
        };
        assert_eq!(drive(1.0, 372_850.0, 0.5), (500, 500));
        assert_eq!(drive(0.1, 0.0, 0.4), (0, 500), "the lift of a gear change");
        assert_eq!(drive(1.0, 298_280.0, 0.5), (400, 500));
        assert_eq!(drive(0.3, 74_570.0, 3.0), (100, 500), "the peak stays to be read");
        assert_eq!(drive(1.0, 149_140.0, 0.1), (200, 200));
    }

    #[test]
    fn the_most_is_never_below_the_power_now() {
        let mut s = Screens::new();
        let full = Signals { throttle: 1.0, ..sig() };
        for i in 0..400 {
            s.update(&full, &watts(i as f32 * 983.0), SEQUENCE_DT, i == 0);
            assert!(s.power.most >= s.power.figure(), "frame {i}");
            let (bar, tick) = (s.power.bar(), s.power.tick());
            assert!((0.0..=1.0).contains(&bar) && (0.0..=1.0).contains(&tick));
            assert!(
                (tick - bar).abs() < 0.02,
                "frame {i}: the bar ends at {bar}, its mark is at {tick}"
            );
        }
    }

    #[test]
    fn the_bar_ends_on_a_whole_step_above_the_best_and_another_car_starts_again() {
        let mut s = Screens::new();
        let is = |s: &Screens, bar: f32, tick: f32| {
            (s.power.bar() - bar).abs() < 1e-5 && (s.power.tick() - tick).abs() < 1e-5
        };
        s.update(&sig(), &watts(150_000.0), SEQUENCE_DT, true);
        assert!(is(&s, 0.5, 0.5), "300 kW at least: {:?}", s.power);
        s.update(&sig(), &watts(320_000.0), SEQUENCE_DT, true);
        assert!(is(&s, 0.8, 0.8), "of 400 kW: {:?}", s.power);
        let other = Signals {
            car_ordinal: 9,
            ..sig()
        };
        s.update(&other, &watts(150_000.0), SEQUENCE_DT, false);
        assert!(is(&s, 0.5, 0.5), "{:?}", s.power);
    }

    #[test]
    fn a_car_that_has_made_a_thousand_keeps_room_for_it() {
        let mut s = Screens::new();
        s.update(&sig(), &watts(990.0 * W_PER_HP), SEQUENCE_DT, true);
        assert!(!s.power.four_digits);
        s.update(&sig(), &watts(1_010.0 * W_PER_HP), SEQUENCE_DT, false);
        assert!(s.power.four_digits && s.power.figure() == 1_010);
        s.update(&sig(), &watts(200.0 * W_PER_HP), SEQUENCE_DT, false);
        assert!(
            s.power.four_digits,
            "the figures do not change size when the power drops"
        );
        let other = Signals {
            car_ordinal: 9,
            ..sig()
        };
        s.update(&other, &watts(200.0 * W_PER_HP), SEQUENCE_DT, false);
        assert!(!s.power.four_digits);
    }

    #[test]
    fn braking_pushes_the_dot_forward_and_a_right_turn_pushes_it_left() {
        let mut s = Screens::new();
        let mut at = |g_lat: f32, g_long: f32| {
            let sig = Signals { g_lat, g_long, ..sig() };
            s.update(&sig, &FH6TelemetryData::default(), SEQUENCE_DT, true);
            (s.g, s.g_tenths)
        };
        let (g, tenths) = at(0.0, -1.0);
        assert_eq!((g.x, g.y, tenths), (0.0, -1.0, 10));
        let (g, _) = at(0.8, 0.0);
        assert!(g.x < 0.0 && g.y == 0.0);
        let (g, tenths) = at(-2.0, 1.5);
        assert!((g.length() - RING_G).abs() < 1e-4 && g.x > 0.0 && g.y > 0.0);
        assert_eq!(tenths, 25, "the figure still tells the truth");
    }

    #[test]
    fn a_lamp_lights_at_once_and_never_flashes() {
        let mut s = Screens::new();
        let slide = FH6TelemetryData {
            tire_combined_slip_fl: 1.2,
            ..Default::default()
        };
        let grip = FH6TelemetryData::default();
        let brake = Signals { brake: 0.8, ..sig() };
        s.update(&brake, &slide, SEQUENCE_DT, false);
        assert!(s.brakes_lamp() && s.grip_lamp() && !s.handbrake_lamp());
        // On and off the edge every other frame, then clear of it.
        for i in 0..30 {
            s.update(&brake, if i % 2 == 0 { &grip } else { &slide }, SEQUENCE_DT, false);
            assert!(s.brakes_lamp() && s.grip_lamp(), "frame {i}");
        }
        s.update(&brake, &grip, SEQUENCE_DT, false);
        let mut frames = 1;
        while s.animating() {
            s.update(&brake, &grip, SEQUENCE_DT, false);
            frames += 1;
            assert!(frames < 60);
        }
        assert!(!s.brakes_lamp() && !s.grip_lamp());
        assert!(frames as f32 * SEQUENCE_DT > 1.0 / 3.0, "{frames} frames");
        let parked = Signals {
            handbrake: 1.0,
            ..sig()
        };
        s.update(&parked, &grip, SEQUENCE_DT, false);
        assert!(s.handbrake_lamp() && !s.animating());
    }

    #[test]
    fn a_parked_dash_comes_to_rest() {
        let mut s = Screens::new();
        s.update(
            &Signals { throttle: 1.0, ..sig() },
            &watts(300_000.0),
            SEQUENCE_DT,
            true,
        );
        for _ in 0..120 {
            s.update(&sig(), &tyres(90.0), SEQUENCE_DT, false);
        }
        assert!(!s.animating());
        assert_eq!((s.power.bar(), s.power.figure()), (0.0, 0));
    }

    #[test]
    fn hostile_values_leave_every_number_in_range() {
        let mut s = Screens::new();
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0, 1e9] {
            let sig = Signals {
                speed: v,
                g_lat: v,
                g_long: v,
                brake: v,
                throttle: v,
                handbrake: v,
                on_limiter: v > 0.0,
                ..sig()
            };
            let data = FH6TelemetryData {
                fuel: v,
                power_watts: v,
                tire_combined_slip_fl: v,
                tire_combined_slip_rr: v,
                ..tyres(v)
            };
            for dt in [0.0, SEQUENCE_DT, v] {
                s.update(&sig, &data, dt, false);
                assert!((0..=999).contains(&s.speed()));
                assert!(s.tyres.figures.iter().all(|f| (-99..=999).contains(f)));
                assert!(s.tyres.cells <= CELLS && s.fuel.cells <= CELLS);
                assert!((0..=9999).contains(&s.power.figure()) && (0..=9999).contains(&s.power.most));
                assert!((0.0..=1.0).contains(&s.power.bar()) && (0.0..=1.0).contains(&s.power.tick()));
                assert!(s.g.x.is_finite() && s.g.y.is_finite() && s.g.length() <= RING_G + 1e-3);
                assert!((0..=99).contains(&s.g_tenths));
            }
        }
    }

    /// The force falls from 0.6 to 0.1 g as the limiter cuts in.
    #[test]
    fn the_g_figure_stays_up_long_enough_to_be_read() {
        let (cfg, tokens) = (AppConfig::default(), Tokens::default());
        let (mut smoother, mut s) = (SignalSmoother::new(), Screens::new());
        let (mut last, mut frames, mut changes) = (0, 0_u8, 0);
        for i in 0..review::SEQUENCE_FRAMES {
            let data = review::sequence_frame(i);
            let sig = smoother.update(&data, &cfg, &tokens, SEQUENCE_DT);
            s.update(&sig, &data, SEQUENCE_DT, i == 0);
            frames += 1;
            if s.g_tenths != last {
                let shown = f32::from(frames) * SEQUENCE_DT;
                assert!(changes == 0 || shown > FIGURE_S - 1e-3, "{last} for {shown} s");
                (last, frames) = (s.g_tenths, 0);
                changes += 1;
            }
        }
        assert!(changes > 2, "{changes}");
    }

    /// The review drive bounces off the limiter for 27 frames: no digit and no cell may flicker.
    #[test]
    fn nothing_on_the_screens_flickers_on_the_limiter() {
        let (cfg, tokens) = (AppConfig::default(), Tokens::default());
        let (mut smoother, mut s) = (SignalSmoother::new(), Screens::new());
        let mut held = Vec::new();
        for i in 0..review::HELD_SEQUENCE_FRAMES {
            let data = review::held_sequence_frame(i, review::LIMITER_RPM);
            let sig = smoother.update(&data, &cfg, &tokens, SEQUENCE_DT);
            s.update(&sig, &data, SEQUENCE_DT, i == 0);
            if review::HELD_LIMITER_FRAMES.contains(&i) && i > review::HELD_LIMITER_FRAMES.start + 2 {
                held.push((s.speed(), s.power.figure(), s.power.most));
            }
        }
        assert!(held.len() > 20 && held.iter().all(|v| *v == held[0]), "{held:?}");
    }
}
