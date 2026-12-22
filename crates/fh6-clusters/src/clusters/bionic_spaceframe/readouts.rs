//! What Bionic Spaceframe reads out besides the gear, the speed and the revs: the four tyres, the
//! lamps' causes, the right module's tiles and the printed plate. Values and text, no painter.
//!
//! The tyre temperatures, the slip fields, fuel, the lap fields and the performance index are
//! cited, not yet checked against the game (check C); each has a reading for "not sent".
use super::motion::{Lamp, PeakHold};
use crate::common::lap::{lap_text, RaceFields};
use crate::common::race::{abs_condition, tc_condition, ABS_BRAKE};
use crate::common::tyre_slip::THERMAL_EDGES_C;
use core::fmt::Write as _;
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, PowerUnit, Signals, SpeedUnit, StackStr};

/// Forza titles have sent the tyre temperatures in °F, as `BoschDdu` reads them (check C).
const TYRE_TEMP_IN_F: bool = true;
/// A tyre is hot from here (°C; tokens `colorRoles.thermal`), and cools through a little less.
const HOT_C: f32 = THERMAL_EDGES_C[1];
const HOT_HYST_C: f32 = 1.5;
/// Combined slip (1.0 is the grip limit) from which a tyre's ring lights, and past which it warns.
const SLIP_NEAR: f32 = 0.8;
const SLIP_PAST: f32 = 1.0;
/// The last digit moves only when the value has moved this far (the speed's own rule).
const DIGIT_HYST: f32 = 0.6;
/// FUEL lights under this share of a tank, once the fuel has moved this far from where it was
/// first seen: free roam sends a tank that never drains.
const FUEL_LOW: f32 = 0.1;
const FUEL_MOVED: f32 = 0.005;
/// SPIN and LOCK stay dark under this speed (m/s): a slip ratio means little at a standstill.
const SLIP_MIN_MS: f32 = 4.0;
/// The power figure moves in steps of at least this (hp or kW).
const POWER_HYST: f32 = 3.0;
const W_PER_HP: f32 = 745.7;
const PSI_PER_BAR: f32 = 14.503_774;
const M_PER_MILE: f32 = 1609.344;

/// What a tyre's ring says, in rising order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Ring {
    /// Working normally: no ring.
    #[default]
    Quiet,
    /// Hot.
    Hot,
    /// Near the grip limit.
    Near,
    /// Past it.
    Past,
}

/// A tyre temperature in °C.
fn tyre_c(raw: f32) -> f32 {
    let raw = finite_or(raw, 0.0);
    if TYRE_TEMP_IN_F {
        (raw - 32.0) / 1.8
    } else {
        raw
    }
}

/// One tyre's readout.
#[derive(Debug, Clone, Copy)]
struct Tyre {
    digits: Hysteresis,
    figure: i64,
    hot: bool,
    ring: PeakHold<Ring>,
}

impl Tyre {
    fn new() -> Self {
        Self {
            digits: Hysteresis::new(0.0, DIGIT_HYST),
            figure: 0,
            hot: false,
            ring: PeakHold::default(),
        }
    }

    /// One frame. `celsius` is `None` while the packet carries no temperatures.
    fn update(&mut self, celsius: Option<f32>, slip: f32, unit: SpeedUnit, dt: f32) {
        if let Some(c) = celsius {
            let shown = match unit {
                SpeedUnit::Mph => c * 1.8 + 32.0,
                SpeedUnit::Kmh => c,
            };
            self.figure = self.digits.update(shown.clamp(-99.0, 999.0));
        }
        let edge = if self.hot { HOT_C - HOT_HYST_C } else { HOT_C };
        self.hot = celsius.is_some_and(|c| c >= edge);
        let slip = finite_or(slip, 0.0).abs();
        let ring = if slip > SLIP_PAST {
            Ring::Past
        } else if slip > SLIP_NEAR {
            Ring::Near
        } else if self.hot {
            Ring::Hot
        } else {
            Ring::Quiet
        };
        self.ring.update(ring, dt);
    }
}

/// The four tyres: FL, FR, RL, RR.
#[derive(Debug, Clone, Copy)]
pub struct Tyres {
    /// False while the packet carries no temperature at all: no figure then.
    sent: bool,
    each: [Tyre; 4],
}

impl Tyres {
    pub fn new() -> Self {
        Self {
            sent: false,
            each: [Tyre::new(); 4],
        }
    }

    pub fn update(&mut self, t: &FH6TelemetryData, unit: SpeedUnit, dt: f32) {
        let temps = [t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr];
        let slips = [
            t.tire_combined_slip_fl,
            t.tire_combined_slip_fr,
            t.tire_combined_slip_rl,
            t.tire_combined_slip_rr,
        ];
        self.sent = temps.iter().any(|raw| finite_or(*raw, 0.0) > 0.0);
        for ((tyre, raw), slip) in self.each.iter_mut().zip(temps).zip(slips) {
            tyre.update(self.sent.then(|| tyre_c(raw)), slip, unit, dt);
        }
    }

    /// Tyre `w`'s temperature in the user's unit, when the packet carries one.
    pub fn figure(&self, w: usize) -> Option<i64> {
        self.each.get(w).filter(|_| self.sent).map(|tyre| tyre.figure)
    }

    /// What tyre `w`'s ring says now.
    pub fn ring(&self, w: usize) -> Ring {
        self.each.get(w).map_or(Ring::Quiet, |tyre| tyre.ring.shown())
    }

    /// A worse ring is held and will let go by itself.
    pub fn animating(&self) -> bool {
        self.each.iter().any(|tyre| tyre.ring.holding())
    }
}

/// The lamps, in the order they stand.
pub const SPIN: usize = 0;
pub const FUEL: usize = 1;
pub const LIM: usize = 2;
pub const LOCK: usize = 3;

/// SPIN, FUEL, LIM and LOCK. SPIN and LOCK are worked out from the slip ratios, since the game
/// sends no assist state: the dash prints `MODEL` under both.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lamps {
    lamps: [Lamp; 4],
    /// The fuel first seen, and whether it has moved since.
    fuel_first: Option<f32>,
    fuel_moves: bool,
}

impl Lamps {
    /// `lim` is the rev display's own state.
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, lim: bool, dt: f32) {
        let rolling = sig.speed_ms > SLIP_MIN_MS;
        let worst = |a: f32, b: f32| finite_or(a, 0.0).abs().max(finite_or(b, 0.0).abs());
        let front = worst(t.tire_slip_ratio_fl, t.tire_slip_ratio_fr);
        let rear = worst(t.tire_slip_ratio_rl, t.tire_slip_ratio_rr);
        // Only driven wheels spin up, and front wheels that slip under the brakes are locking.
        let pulling = if sig.brake > ABS_BRAKE { 0.0 } else { front };
        let driven = match t.drivetrain_type {
            0 => pulling,
            1 => rear,
            _ => pulling.max(rear),
        };
        self.lamps[SPIN].update(rolling && tc_condition(driven, sig.throttle), dt);
        self.lamps[LOCK].update(rolling && abs_condition(front, sig.brake), dt);
        self.lamps[LIM].set(lim);

        let fuel = finite_or(t.fuel, 0.0).clamp(0.0, 1.0);
        if fuel > 0.0 {
            let first = *self.fuel_first.get_or_insert(fuel);
            self.fuel_moves |= (first - fuel).abs() > FUEL_MOVED;
        }
        self.lamps[FUEL].update(self.fuel_moves && fuel < FUEL_LOW, dt);
    }

    /// Every lamp out at once: the dash was hidden. What is known of the tank stays.
    pub fn rest(&mut self) {
        self.lamps = [Lamp::default(); 4];
    }

    /// Lamp `i`'s light, 0 to 1.
    pub fn level(&self, i: usize) -> f32 {
        self.lamps.get(i).map_or(0.0, Lamp::level)
    }

    pub fn animating(&self) -> bool {
        self.lamps.iter().any(Lamp::animating)
    }
}

/// One tile: its label over its value.
#[derive(Debug, Clone, Copy)]
pub struct Tile {
    pub label: StackStr<12>,
    pub value: StackStr<16>,
}

/// The right module's three tiles: the lap, the last and the best one in an event; power, boost
/// and the trip in free roam. A lap time that does not exist yet leaves its place to power or
/// boost, so no tile ever shows dashes or a false zero.
#[derive(Debug, Clone, Copy)]
pub struct Tiles {
    pub rows: [Tile; 3],
    power: Hysteresis,
    /// In tenths of the unit shown.
    boost: Hysteresis,
    /// Driven since the dash was built (m).
    trip_m: f32,
}

impl Tiles {
    pub fn new() -> Self {
        let empty = Tile {
            label: StackStr::new(),
            value: StackStr::new(),
        };
        Self {
            rows: [empty; 3],
            power: Hysteresis::new(0.0, POWER_HYST),
            boost: Hysteresis::new(0.0, DIGIT_HYST),
            trip_m: 0.0,
        }
    }

    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, dt: f32) {
        if sig.race_on {
            self.trip_m += finite_or(sig.speed_ms, 0.0).max(0.0) * finite_or(dt, 0.0).clamp(0.0, 0.25);
        }
        let race = RaceFields::read(t);
        self.rows = if race.in_race() {
            let mut lap = tile("LAP");
            // Every text here is shorter than its buffer, so no write can fail.
            let _ = write!(lap.label, " {}", race.lap_shown().min(999));
            let _ = write!(lap.value, "{}", lap_text(race.current_lap, 1).as_str());
            [
                lap,
                lap_tile("LAST", race.last_lap).unwrap_or_else(|| self.power_tile(t, sig)),
                lap_tile("BEST", race.best_lap).unwrap_or_else(|| self.boost_tile(t, sig)),
            ]
        } else {
            [self.power_tile(t, sig), self.boost_tile(t, sig), self.trip_tile(sig)]
        };
    }

    fn power_tile(&mut self, t: &FH6TelemetryData, sig: &Signals) -> Tile {
        let watts = finite_or(t.power_watts, 0.0).max(0.0);
        let (value, unit) = match sig.power_unit {
            PowerUnit::Hp => (watts / W_PER_HP, "hp"),
            PowerUnit::Kw => (watts / 1000.0, "kW"),
        };
        let mut tile = tile("POWER");
        let _ = write!(tile.value, "{} {unit}", self.power.update(value).clamp(0, 9999));
        tile
    }

    fn boost_tile(&mut self, t: &FH6TelemetryData, sig: &Signals) -> Tile {
        // Off boost the packet goes negative (manifold vacuum); the tile counts from 0.
        let psi = finite_or(t.boost_psi, 0.0).clamp(0.0, 99.9);
        let (value, unit) = match sig.unit {
            SpeedUnit::Mph => (psi, "psi"),
            SpeedUnit::Kmh => (psi / PSI_PER_BAR, "bar"),
        };
        let tenths = self.boost.update(value * 10.0).max(0);
        let mut tile = tile("BOOST");
        let _ = write!(tile.value, "{}.{} {unit}", tenths / 10, tenths % 10);
        tile
    }

    fn trip_tile(&self, sig: &Signals) -> Tile {
        let (value, unit) = match sig.unit {
            SpeedUnit::Mph => (self.trip_m / M_PER_MILE, "mi"),
            SpeedUnit::Kmh => (self.trip_m / 1000.0, "km"),
        };
        let mut tile = tile("TRIP");
        // The third row is the narrowest: no tenths from 100 on.
        let _ = if value < 99.95 {
            write!(tile.value, "{value:.1} {unit}")
        } else {
            write!(tile.value, "{:.0} {unit}", value.min(9999.0))
        };
        tile
    }
}

fn tile(label: &str) -> Tile {
    let mut tile = Tile {
        label: StackStr::new(),
        value: StackStr::new(),
    };
    let _ = tile.label.write_str(label);
    tile
}

/// A lap time's tile, once there is one.
fn lap_tile(label: &str, secs: f32) -> Option<Tile> {
    (secs > 0.0).then(|| {
        let mut tile = tile(label);
        let _ = tile.value.write_str(lap_text(secs, 1).as_str());
        tile
    })
}

/// The line printed on the left pad: the performance index and the driven wheels. An index
/// outside 1 to 999 is left out.
pub fn plate_line(index: i32, drivetrain: i32) -> StackStr<24> {
    let driven = match drivetrain {
        0 => "FWD",
        1 => "RWD",
        2 => "AWD",
        _ => "",
    };
    let known = (1..=999).contains(&index);
    let mut line = StackStr::new();
    if known {
        let _ = write!(line, "PI {index}");
    }
    if known && !driven.is_empty() {
        let _ = line.write_str(" \u{b7} ");
    }
    let _ = line.write_str(driven);
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn signals(speed_ms: f32) -> Signals {
        Signals {
            race_on: true,
            speed_ms,
            ..Signals::default()
        }
    }

    #[test]
    fn a_tyre_reads_in_the_drivers_unit() {
        let t = FH6TelemetryData {
            tire_temp_fl: 214.0,
            tire_temp_fr: 185.0,
            ..Default::default()
        };
        let mut tyres = Tyres::new();
        tyres.update(&t, SpeedUnit::Kmh, DT);
        assert_eq!((tyres.figure(0), tyres.figure(1)), (Some(101), Some(85)));
        tyres.update(&t, SpeedUnit::Mph, DT);
        assert_eq!((tyres.figure(0), tyres.figure(1)), (Some(214), Some(185)));
        assert_eq!((tyres.ring(0), tyres.ring(1)), (Ring::Hot, Ring::Quiet));
        // Nothing sent: no figure and no ring, never 0 or −18.
        let mut tyres = Tyres::new();
        tyres.update(&FH6TelemetryData::default(), SpeedUnit::Kmh, DT);
        assert_eq!((tyres.figure(0), tyres.ring(0)), (None, Ring::Quiet));
    }

    #[test]
    fn slip_outranks_heat_and_stands_until_it_has_gone() {
        let packet = |slip: f32| FH6TelemetryData {
            tire_temp_rl: 230.0,
            tire_combined_slip_rl: slip,
            ..Default::default()
        };
        let mut tyres = Tyres::new();
        for (slip, want) in [
            (0.2, Ring::Hot),
            (0.9, Ring::Near),
            (1.3, Ring::Past),
            (0.9, Ring::Past),
        ] {
            tyres.update(&packet(slip), SpeedUnit::Mph, DT);
            assert_eq!(tyres.ring(2), want, "slip {slip}");
        }
        assert!(tyres.animating());
        for _ in 0..30 {
            tyres.update(&packet(0.2), SpeedUnit::Mph, DT);
        }
        assert_eq!(tyres.ring(2), Ring::Hot);
        assert!(!tyres.animating());
    }

    #[test]
    fn each_lamp_lights_for_its_own_cause() {
        let lit = |t: &FH6TelemetryData, sig: &Signals| {
            let mut l = Lamps::default();
            l.update(t, sig, false, DT);
            [SPIN, FUEL, LIM, LOCK].map(|i| l.level(i) > 0.0)
        };
        let spinning = FH6TelemetryData {
            drivetrain_type: 1,
            tire_slip_ratio_rl: 1.6,
            ..Default::default()
        };
        let locking = FH6TelemetryData {
            tire_slip_ratio_fr: -1.4,
            ..Default::default()
        };
        let on = Signals {
            throttle: 1.0,
            ..signals(20.0)
        };
        let off = Signals {
            brake: 0.8,
            ..signals(20.0)
        };
        assert_eq!(lit(&spinning, &on), [true, false, false, false]);
        assert_eq!(lit(&locking, &off), [false, false, false, true]);
        assert_eq!(
            lit(&spinning, &off),
            [false; 4],
            "rear slip under braking is no wheelspin"
        );
        let parked = Signals { speed_ms: 1.0, ..on };
        assert_eq!(lit(&spinning, &parked), [false; 4], "not at a standstill");
        let mut l = Lamps::default();
        l.update(&FH6TelemetryData::default(), &signals(20.0), true, DT);
        assert_eq!(l.level(LIM), 1.0);
    }

    #[test]
    fn only_a_driven_wheel_spins_up() {
        let spin_and_lock = |drivetrain_type: i32, front: f32, rear: f32, throttle: f32, brake: f32| {
            let t = FH6TelemetryData {
                drivetrain_type,
                tire_slip_ratio_fl: front,
                tire_slip_ratio_rr: rear,
                ..Default::default()
            };
            let sig = Signals {
                throttle,
                brake,
                ..signals(20.0)
            };
            let mut l = Lamps::default();
            l.update(&t, &sig, false, DT);
            [SPIN, LOCK].map(|i| l.level(i) > 0.0)
        };
        // Front, rear and all-wheel drive.
        for (drive, by_front, by_rear) in [(0, true, false), (1, false, true), (2, true, true)] {
            assert_eq!(
                spin_and_lock(drive, 1.6, 0.1, 1.0, 0.0),
                [by_front, false],
                "drive {drive}"
            );
            assert_eq!(
                spin_and_lock(drive, 0.1, 1.6, 1.0, 0.0),
                [by_rear, false],
                "drive {drive}"
            );
            // On both pedals, front wheels past their grip are locking.
            assert_eq!(
                spin_and_lock(drive, -1.4, 0.1, 0.5, 0.8),
                [false, true],
                "drive {drive}"
            );
        }
    }

    #[test]
    fn fuel_warns_only_when_the_tank_drains() {
        let at = |fuel: f32| FH6TelemetryData {
            fuel,
            ..Default::default()
        };
        let sig = signals(20.0);
        let mut l = Lamps::default();
        for _ in 0..10 {
            l.update(&at(0.05), &sig, false, DT);
        }
        assert_eq!(l.level(FUEL), 0.0, "a value that never moves is no gauge");
        let mut l = Lamps::default();
        l.update(&at(0.2), &sig, false, DT);
        l.update(&at(0.12), &sig, false, DT);
        assert_eq!(l.level(FUEL), 0.0);
        l.update(&at(0.09), &sig, false, DT);
        assert_eq!(l.level(FUEL), 1.0);
    }

    fn rows(tiles: &Tiles) -> [(&str, &str); 3] {
        [0, 1, 2].map(|i| (tiles.rows[i].label.as_str(), tiles.rows[i].value.as_str()))
    }

    #[test]
    fn free_roam_reads_power_boost_and_trip() {
        let t = FH6TelemetryData {
            power_watts: 412.4 * W_PER_HP,
            boost_psi: 13.1,
            ..Default::default()
        };
        let mut tiles = Tiles::new();
        let mph = signals(44.704);
        for _ in 0..360 {
            tiles.update(&t, &mph, 0.1);
        }
        // 36 s at 100 mph.
        assert_eq!(
            rows(&tiles),
            [("POWER", "412 hp"), ("BOOST", "13.1 psi"), ("TRIP", "1.0 mi")]
        );
        let kmh = Signals {
            unit: SpeedUnit::Kmh,
            power_unit: PowerUnit::Kw,
            ..mph
        };
        tiles.update(&t, &kmh, 0.1);
        assert_eq!(
            rows(&tiles),
            [("POWER", "308 kW"), ("BOOST", "0.9 bar"), ("TRIP", "1.6 km")]
        );
        // A pause adds nothing, and off boost reads 0.
        let paused = Signals { race_on: false, ..kmh };
        let vacuum = FH6TelemetryData {
            boost_psi: -9.0,
            ..Default::default()
        };
        for _ in 0..100 {
            tiles.update(&vacuum, &paused, 0.25);
        }
        assert_eq!(
            rows(&tiles),
            [("POWER", "0 kW"), ("BOOST", "0.0 bar"), ("TRIP", "1.6 km")]
        );
        // No tenths from 100 on: the third row is the narrowest.
        tiles.trip_m = 124.6 * M_PER_MILE;
        tiles.update(&vacuum, &Signals { speed_ms: 0.0, ..mph }, 0.0);
        assert_eq!(tiles.rows[2].value.as_str(), "125 mi");
    }

    #[test]
    fn a_lap_time_that_does_not_exist_leaves_its_tile_to_the_engine() {
        let mut t = FH6TelemetryData {
            current_lap: 72.44,
            race_position: 3,
            ..Default::default()
        };
        let mut tiles = Tiles::new();
        tiles.update(&t, &signals(30.0), DT);
        let [lap, last, best] = rows(&tiles);
        assert_eq!((lap.0, last.0, best.0), ("LAP 1", "POWER", "BOOST"));
        assert!(lap.1.starts_with("1:12."), "{}", lap.1);
        t.lap_number = 2;
        t.last_lap = 108.9;
        t.best_lap = 107.2;
        tiles.update(&t, &signals(30.0), DT);
        let [lap, last, best] = rows(&tiles);
        assert_eq!((lap.0, last.0, best.0), ("LAP 3", "LAST", "BEST"));
        assert!(last.1.starts_with("1:48.") && best.1.starts_with("1:47."));
    }

    #[test]
    fn the_plate_prints_only_what_it_knows() {
        for (index, driven, want) in [
            (900, 2, "PI 900 \u{b7} AWD"),
            (0, 1, "RWD"),
            (1200, 0, "FWD"),
            (512, 9, "PI 512"),
            (-5, 7, ""),
        ] {
            assert_eq!(plate_line(index, driven).as_str(), want);
        }
    }
}
