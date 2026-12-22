//! What the third plane shows: laps, tyres, the G-ball, the pedals and the four lamps. No
//! `Painter` here. The laps, the tyre steps and the G-ball are the shared models of `common`.
//!
//! Three inputs are decoded but not yet confirmed against the real game (AGENTS.md rule 1, check
//! C), and each assumption is one constant: the tyre temperatures arrive in °F
//! ([`TYRES_IN_F`]), the combined slip and the slip ratio are normalised so that 1.0 is the grip
//! limit (cited, FH6 Data Out), and the fuel runs from 0 to 1 (cited).
use crate::common::gball::GBall;
use crate::common::lap::LapTracker;
use crate::common::race::{abs_condition, tc_condition};
use crate::common::tyre_slip::{Corner, SlipOutline, TyreSlipQuad, TyreStep, OUTLINE_EDGES};
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, PowerUnit, Signals, Tokens};

/// The tyre temperatures arrive in °F (Forza titles have sent °F; FH6's page states no unit).
const TYRES_IN_F: bool = true;
/// The fuel lamp lights under this level.
const FUEL_LOW: f32 = 0.10;
const WATTS_PER_HP: f32 = 745.7;
/// A power reading moves only past this share of itself, or 3 units.
const POWER_STEP: f32 = 0.01;
/// A lamp's condition must hold this long, and a lit lamp stays lit at least this long: under two
/// changes a second, so a lamp never flashes.
const LAMP_NEEDS_S: f32 = 0.1;
const LAMP_HOLDS_S: f32 = 0.6;
const LAMP_TAU: f32 = 0.025;

/// The lamps, top to bottom. SPIN and LOCK are modelled from the wheels' slip: the game sends no
/// state of its traction control or ABS, so neither name is used.
pub(super) const LAMPS: [&str; 4] = ["SPIN", "LOCK", "FUEL", "TYRE"];

/// One warning lamp.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Lamp {
    on: bool,
    /// Seconds the condition has differed from what the lamp shows, and since it lit.
    differs: f32,
    lit_for: f32,
    light: f32,
}

impl Lamp {
    fn update(&mut self, condition: bool, dt: f32) {
        self.lit_for += dt;
        self.differs = if condition == self.on { 0.0 } else { self.differs + dt };
        if self.differs >= LAMP_NEEDS_S && (!self.on || self.lit_for >= LAMP_HOLDS_S) {
            self.on = condition;
            self.differs = 0.0;
            if condition {
                self.lit_for = 0.0;
            }
        }
        self.light = match self.on {
            true => 1.0,
            false if self.light < 1e-3 => 0.0,
            false => self.light * (-dt / LAMP_TAU).exp(),
        };
    }
}

/// The first tile: the lap in an event; the engine's power in free roam, where the game sends no
/// lap at all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum First {
    Lap {
        /// The running lap's time, or for 5 s the one just finished (s).
        secs: f32,
        held: bool,
        /// Against the best lap at the same distance (hundredths of a second).
        gap: Option<i64>,
        /// The lap, from 1, and the place in the race (0 when none is sent).
        lap: u32,
        place: u8,
    },
    Power {
        now: i64,
        /// The most this car has shown.
        peak: i64,
        unit: PowerUnit,
    },
}

/// The third plane's state.
#[derive(Debug)]
pub(super) struct Tiles {
    laps: LapTracker,
    pub(super) g: GBall,
    tyres: TyreSlipQuad,
    tyres_sent: bool,
    lamps: [Lamp; 4],
    /// Power in the shown unit: the engine's now, this car's peak, and the car it belongs to.
    power: Hysteresis,
    now: i64,
    peak: i64,
    unit: PowerUnit,
    car: i32,
    pedals: [Hysteresis; 2],
    percent: [i64; 2],
    /// Throttle and brake, 0 to 1, as sent.
    pub(super) travel: [f32; 2],
}

impl Tiles {
    pub(super) fn new(tokens: &Tokens) -> Self {
        Self {
            laps: LapTracker::new(),
            g: GBall::new(tokens),
            tyres: TyreSlipQuad::new(tokens),
            tyres_sent: false,
            lamps: [Lamp::default(); 4],
            power: Hysteresis::new(0.0, 3.0),
            now: 0,
            peak: 0,
            unit: PowerUnit::Hp,
            car: 0,
            pedals: [Hysteresis::new(0.0, 0.6); 2],
            percent: [0; 2],
            travel: [0.0; 2],
        }
    }

    pub(super) fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        self.laps.update(t, dt);
        self.g.update(sig, dt);

        let temps = [t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr];
        self.tyres_sent = temps.iter().any(|&f| finite_or(f, 0.0) > 0.0);
        // The shared quad's edges are raw slip ratios; scale the normalised slip so that the grip
        // limit is its first edge.
        let slip = [
            t.tire_combined_slip_fl,
            t.tire_combined_slip_fr,
            t.tire_combined_slip_rl,
            t.tire_combined_slip_rr,
        ]
        .map(|s| finite_or(s, 0.0) * OUTLINE_EDGES[0]);
        self.tyres.update(slip, self.tyres_sent.then(|| temps.map(celsius)), dt);

        let ratio = [
            t.tire_slip_ratio_fl,
            t.tire_slip_ratio_fr,
            t.tire_slip_ratio_rl,
            t.tire_slip_ratio_rr,
        ]
        .map(|r| finite_or(r, 0.0).abs());
        let (front, rear) = (ratio[0].max(ratio[1]), ratio[2].max(ratio[3]));
        let driven = match t.drivetrain_type {
            0 => front,
            1 => rear,
            _ => front.max(rear),
        };
        let fuel = finite_or(t.fuel, 0.0);
        let hot = |c: &Corner| self.tyres.step(*c) == TyreStep::Critical;
        let conditions = [
            tc_condition(driven, sig.throttle),
            abs_condition(front.max(rear), sig.brake),
            fuel > 0.0 && fuel < FUEL_LOW,
            self.tyres_sent && Corner::ALL.iter().any(hot),
        ];
        for (lamp, condition) in self.lamps.iter_mut().zip(conditions) {
            lamp.update(condition && sig.race_on, dt);
        }

        let watts = finite_or(t.power_watts, 0.0).max(0.0);
        let shown = match sig.power_unit {
            PowerUnit::Hp => watts / WATTS_PER_HP,
            PowerUnit::Kw => watts / 1000.0,
        };
        if t.car_ordinal != self.car || sig.power_unit != self.unit {
            (self.car, self.unit, self.peak) = (t.car_ordinal, sig.power_unit, 0);
        }
        self.power.threshold = (POWER_STEP * shown).max(3.0);
        self.now = if shown < 1.0 { 0 } else { self.power.update(shown) }.clamp(0, 9999);
        self.peak = self.peak.max(self.now);

        self.travel = [sig.throttle, sig.brake].map(|v| finite_or(v, 0.0).clamp(0.0, 1.0));
        for i in 0..2 {
            self.percent[i] = match self.travel[i] {
                // The ends always read 0 and 100.
                v if v <= 0.0 => 0,
                v if v >= 1.0 => 100,
                v => self.pedals[i].update(v * 100.0),
            };
        }
    }

    pub(super) fn first(&self) -> First {
        let f = self.laps.fields();
        if !f.in_race() {
            return First::Power {
                now: self.now,
                peak: self.peak,
                unit: self.unit,
            };
        }
        let (secs, held, gap) = match self.laps.held() {
            Some((secs, gap)) => (secs, true, gap.map(|g| (g * 100.0).round() as i64)),
            None => (f.current_lap, false, self.laps.delta_centi()),
        };
        First::Lap {
            secs,
            held,
            gap,
            lap: f.lap_shown(),
            place: f.position,
        }
    }

    /// A tyre's step, its temperature (°C, when the game sends one) and its slip.
    pub(super) fn tyre(&self, corner: Corner) -> (TyreStep, Option<i64>, SlipOutline) {
        (
            self.tyres.step(corner),
            self.tyres.shown_temp(corner),
            self.tyres.outline(corner),
        )
    }

    /// Lamp `i`'s light, 0 to 1.
    pub(super) fn lamp(&self, i: usize) -> f32 {
        self.lamps[i].light
    }

    /// Throttle (0) or brake (1) in percent.
    pub(super) fn percent(&self, pedal: usize) -> i64 {
        self.percent[pedal]
    }

    pub(super) fn animating(&self) -> bool {
        self.g.animating()
            || self.tyres.animating()
            || self
                .lamps
                .iter()
                .any(|l| (l.light > 0.0 && l.light < 1.0) || l.differs > 0.0)
    }
}

fn celsius(raw: f32) -> f32 {
    if TYRES_IN_F {
        (raw - 32.0) / 1.8
    } else {
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn driving() -> (FH6TelemetryData, Signals) {
        let t = FH6TelemetryData {
            is_race_on: 1,
            car_ordinal: 7,
            drivetrain_type: 1,
            power_watts: 300_000.0,
            fuel: 0.6,
            tire_temp_fl: 190.0,
            tire_temp_fr: 190.0,
            tire_temp_rl: 190.0,
            tire_temp_rr: 190.0,
            ..FH6TelemetryData::default()
        };
        let sig = Signals {
            race_on: true,
            throttle: 0.9,
            ..Signals::default()
        };
        (t, sig)
    }

    fn run(tiles: &mut Tiles, t: &FH6TelemetryData, sig: &Signals, secs: f32) {
        for _ in 0..(secs / DT).round() as u32 {
            tiles.update(t, sig, DT);
        }
    }

    fn fresh() -> Tiles {
        Tiles::new(&Tokens::default())
    }

    fn lit(tiles: &Tiles) -> Vec<&'static str> {
        (0..4).filter(|&i| tiles.lamp(i) == 1.0).map(|i| LAMPS[i]).collect()
    }

    #[test]
    fn free_roam_shows_power_and_an_event_the_lap() {
        let (mut t, sig) = driving();
        let mut tiles = fresh();
        run(&mut tiles, &t, &sig, 0.1);
        let power = |now, peak| First::Power {
            now,
            peak,
            unit: PowerUnit::Hp,
        };
        assert_eq!(tiles.first(), power(402, 402));
        t.power_watts = -20_000.0;
        run(&mut tiles, &t, &sig, 0.1);
        assert_eq!(
            tiles.first(),
            power(0, 402),
            "engine braking is no power; the peak stands"
        );
        // Another car, or the other unit, starts its own peak.
        t.car_ordinal = 8;
        t.power_watts = 1_400_000.0;
        run(&mut tiles, &t, &sig, 0.1);
        assert_eq!(tiles.first(), power(1877, 1877), "four digits");
        (t.lap_number, t.current_lap, t.race_position) = (2, 83.46, 3);
        run(&mut tiles, &t, &sig, DT);
        assert!(matches!(
            tiles.first(),
            First::Lap { lap: 3, place: 3, held: false, gap: None, secs } if (secs - 83.46).abs() < 1e-3
        ));
    }

    #[test]
    fn power_holds_its_last_digit_still() {
        let (mut t, sig) = driving();
        let mut tiles = fresh();
        run(&mut tiles, &t, &sig, 0.1);
        for i in 0..40 {
            t.power_watts = 300_000.0 + if i % 2 == 0 { 900.0 } else { -900.0 };
            tiles.update(&t, &sig, DT);
            assert!(matches!(tiles.first(), First::Power { now: 402, .. }));
        }
    }

    #[test]
    fn spin_and_lock_come_from_the_wheels_that_can() {
        let (mut t, mut sig) = driving();
        // The front wheels of a rear-drive car do not spin under power.
        t.tire_slip_ratio_fl = 1.4;
        let mut tiles = fresh();
        run(&mut tiles, &t, &sig, 0.5);
        assert!(lit(&tiles).is_empty());
        t.tire_slip_ratio_rr = 1.4;
        run(&mut tiles, &t, &sig, 0.05);
        assert!(lit(&tiles).is_empty(), "a tenth of a second first");
        run(&mut tiles, &t, &sig, 0.1);
        assert_eq!(lit(&tiles), ["SPIN"]);
        // On the brake any wheel can lock, whatever the sign of the ratio.
        (t.tire_slip_ratio_rr, t.tire_slip_ratio_fl) = (0.0, -1.2);
        (sig.throttle, sig.brake) = (0.0, 0.8);
        run(&mut tiles, &t, &sig, 1.0);
        assert_eq!(lit(&tiles), ["LOCK"]);
        run(&mut tiles, &t, &Signals { race_on: false, ..sig }, 1.0);
        assert!(lit(&tiles).is_empty() && !tiles.animating());
    }

    #[test]
    fn a_lamp_never_flashes() {
        let (mut t, sig) = driving();
        let mut tiles = fresh();
        let mut on = Vec::new();
        for i in 0..240 {
            // Traction comes and goes every 120 ms.
            t.tire_slip_ratio_rr = if i / 7 % 2 == 0 { 1.5 } else { 0.2 };
            tiles.update(&t, &sig, DT);
            on.push(tiles.lamp(0) > 0.5);
        }
        let changes = on.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(on.contains(&true) && changes <= 12, "{changes} changes in 4 s");
    }

    #[test]
    fn fuel_and_hot_tyres_light_their_lamps() {
        let (mut t, sig) = driving();
        t.fuel = 0.08;
        t.tire_temp_rl = 240.0;
        let mut tiles = fresh();
        run(&mut tiles, &t, &sig, 0.5);
        assert_eq!(lit(&tiles), ["FUEL", "TYRE"]);
        assert_eq!(tiles.tyre(Corner::RearLeft).0, TyreStep::Critical);
        assert_eq!(tiles.tyre(Corner::FrontLeft).1, Some(88));
        // A game that sends neither lights neither.
        t.fuel = 0.0;
        (t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr) = (0.0, 0.0, 0.0, 0.0);
        run(&mut tiles, &t, &sig, 1.0);
        assert!(lit(&tiles).is_empty());
        assert_eq!(tiles.tyre(Corner::FrontLeft).1, None);
    }

    #[test]
    fn a_tyre_past_its_grip_is_marked() {
        let (mut t, sig) = driving();
        (t.tire_combined_slip_fr, t.tire_combined_slip_rr) = (0.9, 1.1);
        let mut tiles = fresh();
        run(&mut tiles, &t, &sig, 0.2);
        assert_eq!(tiles.tyre(Corner::FrontRight).2, SlipOutline::None);
        assert_eq!(tiles.tyre(Corner::RearRight).2, SlipOutline::Caution);
    }

    #[test]
    fn hostile_numbers_leave_it_finite() {
        let (t, sig) = driving();
        for bad in [f32::NAN, f32::INFINITY, -1e30, 1e30] {
            let t = FH6TelemetryData {
                power_watts: bad,
                fuel: bad,
                tire_temp_fl: bad,
                tire_slip_ratio_rl: bad,
                tire_combined_slip_fr: bad,
                current_lap: bad,
                distance_traveled: bad,
                ..t.clone()
            };
            let sig = Signals {
                throttle: bad,
                brake: bad,
                g_lat: bad,
                g_long: bad,
                ..sig.clone()
            };
            let mut tiles = fresh();
            tiles.update(&t, &sig, bad);
            tiles.update(&t, &sig, DT);
            assert!(tiles.g.ball().x.is_finite());
            assert!((0..2).all(|i| (0..=100).contains(&tiles.percent(i))));
            assert!((0..4).all(|i| tiles.lamp(i).is_finite()));
        }
    }
}
