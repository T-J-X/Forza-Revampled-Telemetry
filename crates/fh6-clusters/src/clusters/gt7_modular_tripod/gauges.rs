//! The dials' slower instruments, with no painter: the speedometer's learned scale, the
//! odometer, the fuel arc, and the tachometer's inset (boost, or engine power on a car with no
//! turbo).
use super::rev::Scale;
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, PowerUnit, Signals, Smoothed, SpeedUnit, Spring, Tokens};

/// Display units per m/s.
pub(super) fn per_ms(unit: SpeedUnit) -> f32 {
    match unit {
        SpeedUnit::Mph => 2.236_936_3,
        SpeedUnit::Kmh => 3.6,
    }
}

/// The step a speedometer's end is rounded up to (GT7: 20 mph or 40 km/h).
fn end_step(unit: SpeedUnit) -> f32 {
    match unit {
        SpeedUnit::Mph => 20.0,
        SpeedUnit::Kmh => 40.0,
    }
}

/// The step between the numerals of a scale that ends at `end`: the end's own step until more
/// than twelve would crowd the ring.
pub(super) fn speed_major(unit: SpeedUnit, end: f32) -> f32 {
    let step = end_step(unit);
    if end / step > super::rev::MAX_MAJORS + 0.5 {
        step * 2.0
    } else {
        step
    }
}

/// The scale's end for a top speed (display units): 5% over it, rounded up to the step.
pub(super) fn speed_end(top: f32, unit: SpeedUnit) -> f32 {
    let step = end_step(unit);
    let up = |step: f32| (1.05 * finite_or(top, 0.0) / step).ceil() * step;
    // A long scale counts in double steps, so it ends on one.
    let end = if up(step) > super::rev::MAX_MAJORS * step {
        up(2.0 * step)
    } else {
        up(step)
    };
    end.clamp(step * 5.0, step * 24.0)
}

/// Where a car's scale starts before its gearing is known, by class D C B A S1 S2 X (mph, km/h).
/// MODEL: only the first guess at a scale; the reading is right on any scale.
const CLASS_END: [[f32; 2]; 7] = [
    [160.0, 240.0],
    [160.0, 280.0],
    [180.0, 280.0],
    [200.0, 320.0],
    [220.0, 360.0],
    [240.0, 400.0],
    [280.0, 480.0],
];
/// A car the packet does not name.
const UNKNOWN_END: [f32; 2] = [200.0, 320.0];

fn class_end(t: &FH6TelemetryData, unit: SpeedUnit) -> f32 {
    let pair = if t.car_ordinal == 0 {
        UNKNOWN_END
    } else {
        let class = usize::try_from(t.car_class).unwrap_or(0);
        CLASS_END.get(class).copied().unwrap_or(CLASS_END[6])
    };
    match unit {
        SpeedUnit::Mph => pair[0],
        SpeedUnit::Kmh => pair[1],
    }
}

/// A gear's speed per rpm counts as its gearing once it has held within this share for this long.
const STEADY_SHARE: f32 = 0.012;
const STEADY_S: f32 = 0.5;
/// Below this speed (m/s) and this rpm the ratio is too coarse to learn from.
const LEARN_MS: f32 = 8.0;
const LEARN_RPM: f32 = 1200.0;

/// The speedometer's scale. GT7 sends each car's own top speed; FH6 does not, so the scale
/// starts from the car's class and grows when a gear's ratio, held steady, says the car goes
/// faster. It never shrinks for one car, and a change glides so the ring and its fill move
/// together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SpeedScale {
    ordinal: i32,
    unit: SpeedUnit,
    /// The fastest the car is known to go (m/s): from its gearing, or because it did.
    top_ms: f32,
    gear: Gear,
    ratio: f32,
    steady: f32,
    end: f32,
    shown: Spring,
}

impl SpeedScale {
    /// The scale of an unknown car in mph.
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            ordinal: 0,
            unit: SpeedUnit::Mph,
            top_ms: 0.0,
            gear: Gear::Neutral,
            ratio: 0.0,
            steady: 0.0,
            end: UNKNOWN_END[0],
            shown: Spring::new(tokens.springs.default, UNKNOWN_END[0]),
        }
    }

    /// Advances one frame.
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, dt: f32, fresh: bool) {
        let mut snap = fresh;
        if t.car_ordinal != self.ordinal {
            self.ordinal = t.car_ordinal;
            self.top_ms = 0.0;
            self.steady = 0.0;
            snap = true;
        }
        if sig.unit != self.unit {
            self.unit = sig.unit;
            snap = true;
        }
        self.learn(sig, dt);
        self.top_ms = self.top_ms.max(sig.speed_ms / 1.05);
        let known = speed_end(self.top_ms * per_ms(sig.unit), sig.unit);
        self.end = known.max(class_end(t, sig.unit));
        if snap {
            self.shown.reset(self.end);
        } else {
            self.shown.update(self.end, dt);
        }
    }

    /// A forward gear under power whose speed per rpm holds steady gives the speed it reaches at
    /// the limiter. Wheelspin reads low, so the largest value stands.
    fn learn(&mut self, sig: &Signals, dt: f32) {
        let turning = sig.speed_ms > LEARN_MS && sig.rpm > LEARN_RPM.max(1.3 * sig.idle_rpm);
        let driving = matches!(sig.gear, Gear::Forward(_)) && sig.throttle > 0.1 && sig.clutch < 0.05;
        if !(turning && driving) || sig.gear != self.gear {
            self.gear = sig.gear;
            self.steady = 0.0;
            self.ratio = 0.0;
            return;
        }
        let ratio = sig.speed_ms / sig.rpm;
        if (ratio - self.ratio).abs() > STEADY_SHARE * self.ratio {
            self.ratio = ratio;
            self.steady = 0.0;
            return;
        }
        self.steady += dt;
        if self.steady >= STEADY_S {
            self.top_ms = self.top_ms.max(self.ratio * sig.limiter_rpm);
        }
    }

    /// The scale to draw.
    pub fn scale(&self) -> Scale {
        Scale {
            end: self.shown.value().max(1.0),
            major: speed_major(self.unit, self.end),
        }
    }

    /// The end the scale stands on or is gliding to.
    pub fn end(&self) -> f32 {
        self.end
    }

    pub fn animating(&self) -> bool {
        !self.shown.settled(self.end, 0.05)
    }
}

/// The odometer's reading runs over after this many tenths (six figures and a decimal).
const ODO_TENTHS: f64 = 10_000_000.0;

/// The distance driven since the dash came up, from the verified speed: FH6 sends no odometer.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Odometer {
    metres: f64,
}

impl Odometer {
    pub fn update(&mut self, speed_ms: f32, dt: f32) {
        // No car covers more than this in a frame; a bad packet does not spin the counter.
        self.metres += f64::from((speed_ms.max(0.0) * dt).min(100.0));
    }

    /// Tenths of a mile or kilometre.
    pub fn tenths(&self, unit: SpeedUnit) -> i64 {
        let per_tenth = match unit {
            SpeedUnit::Mph => 160.934_4,
            SpeedUnit::Kmh => 100.0,
        };
        ((self.metres / per_tenth) % ODO_TENTHS) as i64
    }
}

/// The fuel arc's level. A packet that has never sent a level (0 from the start) shows the
/// scale with no fill, never an empty tank.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Fuel {
    level: f32,
    sent: bool,
}

impl Fuel {
    pub fn update(&mut self, fuel: f32) {
        self.level = fuel.clamp(0.0, 1.0);
        self.sent |= fuel > 0.0;
    }

    /// The share left, once the game has sent one.
    pub fn level(&self) -> Option<f32> {
        self.sent.then_some(self.level)
    }
}

/// kPa per psi.
const KPA_PER_PSI: f32 = 6.894_757;
/// Boost (hundreds of kPa) that marks the car as boosted: 0.1 bar over the atmosphere.
const BOOSTED: f32 = 0.1;
/// The boost gauge's ends, GT7's.
pub(super) const BOOST_MIN: f32 = -1.0;
pub(super) const BOOST_MAX: f32 = 2.0;
/// Smoothing of the inset's arc (s); its figures are printed, so nothing else is slowed.
const INSET_TAU: f32 = 0.10;
/// The inset changes from boost to power over this time constant (s), once per car.
const INSET_SWAP: f32 = 0.08;
/// Watts per horsepower and per kilowatt.
pub(super) const W_PER_HP: f32 = 745.699_9;
pub(super) const W_PER_KW: f32 = 1000.0;

/// Boost in GT7's unit, hundreds of kPa.
pub(super) fn boost_x100kpa(psi: f32) -> f32 {
    psi * KPA_PER_PSI / 100.0
}

/// Watts per display unit.
pub(super) fn watts_per(unit: PowerUnit) -> f32 {
    match unit {
        PowerUnit::Hp => W_PER_HP,
        PowerUnit::Kw => W_PER_KW,
    }
}

/// A full-throttle pull this long (s) at high revs with no boost says the engine breathes on its
/// own: throttle and revs over these shares.
const PULL_S: f32 = 1.0;
const PULL_THROTTLE: f32 = 0.9;
const PULL_REVS: f32 = 0.6;

/// The cars a full pull has shown to make no boost, so the gauge does not swap again when one
/// comes back. The list lives as long as the dash: a dash cannot write the car's profile.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Naturals {
    cars: [i32; 32],
    next: usize,
}

impl Naturals {
    fn has(&self, car: i32) -> bool {
        car != 0 && self.cars.contains(&car)
    }

    /// Notes whether `car` breathes on its own. A full list drops its oldest car.
    fn note(&mut self, car: i32, natural: bool) {
        match self.cars.iter().position(|c| *c == car) {
            _ if car == 0 => {}
            None if natural => {
                self.cars[self.next] = car;
                self.next = (self.next + 1) % self.cars.len();
            }
            Some(i) if !natural => self.cars[i] = 0,
            _ => {}
        }
    }
}

/// The gauge inside the tachometer. GT7 shows its boost gauge on boosted cars only; here the
/// gauge stands for every car until a full pull has shown that it makes no boost, and then the
/// same arc reads the engine's power, so it never sits empty. What a car showed is kept.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Inset {
    ordinal: i32,
    natural: bool,
    known: Naturals,
    pull: f32,
    /// 1 shows boost, 0 shows power.
    mix: Smoothed<f32>,
    boost: Smoothed<f32>,
    watts: Smoothed<f32>,
    /// The most power the car has shown (W), for the power scale.
    peak: f32,
}

impl Default for Inset {
    fn default() -> Self {
        Self {
            ordinal: 0,
            natural: false,
            known: Naturals::default(),
            pull: 0.0,
            mix: Smoothed::new(1.0, INSET_SWAP),
            boost: Smoothed::new(0.0, INSET_TAU),
            watts: Smoothed::new(0.0, INSET_TAU),
            peak: 0.0,
        }
    }
}

impl Inset {
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, dt: f32, fresh: bool) {
        let mut snap = fresh;
        if t.car_ordinal != self.ordinal {
            *self = Self {
                ordinal: t.car_ordinal,
                natural: self.known.has(t.car_ordinal),
                known: self.known,
                ..Self::default()
            };
            snap = true;
        }
        let was = self.natural;
        let boost = boost_x100kpa(t.boost_psi);
        let watts = t.power_watts.max(0.0);
        let pulling = sig.throttle >= PULL_THROTTLE
            && sig.limiter_rpm > 0.0
            && sig.rpm >= PULL_REVS * sig.limiter_rpm
            && matches!(sig.gear, Gear::Forward(_));
        if boost > BOOSTED {
            self.natural = false;
            self.pull = 0.0;
        } else if pulling {
            self.pull = (self.pull + dt).min(PULL_S);
            self.natural |= self.pull >= PULL_S;
        } else {
            self.pull = 0.0;
        }
        if self.natural != was {
            self.known.note(self.ordinal, self.natural);
        }
        self.peak = self.peak.max(watts);
        let mix = self.target();
        if snap {
            self.mix.reset(mix);
            self.boost.reset(boost);
            self.watts.reset(watts);
        } else {
            self.mix.update(mix, dt);
            self.boost.update(boost, dt);
            self.watts.update(watts, dt);
        }
    }

    fn target(&self) -> f32 {
        if self.natural {
            0.0
        } else {
            1.0
        }
    }

    /// How far the inset shows boost (1) rather than power (0).
    pub fn mix(&self) -> f32 {
        let (m, to) = (self.mix.value(), self.target());
        if (m - to).abs() < 0.01 {
            to
        } else {
            m.clamp(0.0, 1.0)
        }
    }

    /// Boost on the arc's −1..2 scale.
    pub fn boost(&self) -> f32 {
        self.boost.value().clamp(BOOST_MIN, BOOST_MAX)
    }

    /// The power scale's step in hundreds of `unit` (three steps fill the arc), and the reading
    /// as a share of the arc.
    pub fn power(&self, unit: PowerUnit) -> (i64, f32) {
        let hundreds = 100.0 * watts_per(unit);
        let step = (self.peak / (3.0 * hundreds)).ceil().clamp(1.0, 9.0);
        let share = self.watts.value() / (3.0 * step * hundreds);
        (step as i64, share.clamp(0.0, 1.0))
    }

    pub fn animating(&self) -> bool {
        self.mix() != self.target()
    }
}
