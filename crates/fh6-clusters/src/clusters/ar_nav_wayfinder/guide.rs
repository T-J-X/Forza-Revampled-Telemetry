//! What the dash says about the next corner: the gear it needs, the distance to its brake gate
//! and the time against the best pass. Everything comes from the road memory
//! ([`super::road_memory`]); on uncharted road there is only the bend the car is in now.

use super::road_memory::GateAhead;
use fh6_kit::math::finite_or;
use fh6_kit::perspective::MAX_KAPPA;
use fh6_kit::{Gear, Signals, SpeedUnit};

/// Standard gravity (m/s²).
const G: f32 = 9.806_65;
/// Shortest and quickest warning of a corner's gear: 150 m or 4 s.
const LEAD_M: f32 = 150.0;
const LEAD_S: f32 = 4.0;
/// Past its gate a corner's gear stays at most this long (m).
const PAST_M: f32 = 200.0;
/// From this the brakes are on, below [`BRAKE_OFF`] they are off.
const BRAKE_ON: f32 = 0.2;
const BRAKE_OFF: f32 = 0.05;
/// Throttle that ends a corner once the brakes are off.
const PICK_UP: f32 = 0.3;
/// The bend is not known below the first speed and fully known from the second (m/s).
const BEND_SPEED: [f32; 2] = [3.0, 8.0];
/// Feet in a metre.
const FEET: f32 = 3.280_84;
/// Changes of the delta's last digit per second, at most.
const DELTA_HZ: f32 = 5.0;

/// Distance to stop from `speed` (m/s) at 1 g (m).
#[must_use]
pub fn stop_m(speed: f32) -> f32 {
    speed * speed / (2.0 * G)
}

/// How far ahead a corner's gear is shown at `speed` (m/s): 150 m, 4 s or one stop, whichever is
/// longest.
#[must_use]
pub fn lead_m(speed: f32) -> f32 {
    LEAD_M.max(LEAD_S * speed).max(stop_m(speed))
}

/// Curvature of the bend the car is in (1/m, positive to the right), from the lateral
/// acceleration: `a / v²`, zero while the car hardly moves.
#[must_use]
pub fn bend(g_lat: f32, speed: f32) -> f32 {
    let v = finite_or(speed, 0.0).max(BEND_SPEED[0]);
    let known = ((v - BEND_SPEED[0]) / (BEND_SPEED[1] - BEND_SPEED[0])).min(1.0);
    known * (finite_or(g_lat, 0.0) * G / (v * v)).clamp(-MAX_KAPPA, MAX_KAPPA)
}

/// The gear of the next corner, shown while the car is in a higher one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// Lowest gear of the best pass.
    pub gear: u8,
    /// Downshifts still needed.
    pub downshifts: u8,
}

/// The corner whose gear is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Corner {
    gate: usize,
    gear: u8,
    /// Metres driven since its gate.
    past_m: f32,
    braked: bool,
}

/// Follows the next corner from its warning until the driver is back on the throttle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NextCorner {
    corner: Option<Corner>,
    /// Last forward gear: neutral passes by in every gear change.
    gear: Option<u8>,
}

impl NextCorner {
    /// Advances with the gates ahead (nearest first; none on uncharted road) and this frame's
    /// signals.
    pub fn update(&mut self, gates: &[GateAhead], charted: bool, sig: &Signals, dt: f32) {
        self.gear = match sig.gear {
            Gear::Forward(n) => Some(n),
            Gear::Neutral => self.gear,
            Gear::Reverse => None,
        };
        let speed = finite_or(sig.speed_ms, 0.0).max(0.0);
        if !charted {
            self.corner = None;
            return;
        }
        if let Some(c) = &mut self.corner {
            if !gates.iter().any(|g| g.id == c.gate) {
                c.past_m += speed * finite_or(dt, 0.0).max(0.0);
                c.braked |= sig.brake >= BRAKE_ON;
                let picked_up = c.braked && sig.brake < BRAKE_OFF && sig.throttle >= PICK_UP;
                if picked_up || c.past_m > PAST_M {
                    self.corner = None;
                }
            }
        }
        if self.corner.is_none() {
            self.corner = gates.first().filter(|g| g.distance <= lead_m(speed)).and_then(|g| {
                Some(Corner {
                    gate: g.id,
                    gear: g.gear?,
                    past_m: 0.0,
                    braked: false,
                })
            });
        }
    }

    /// The gear to shift down to, or `None` when there is none or the car is already in it.
    #[must_use]
    pub fn target(&self) -> Option<Target> {
        let (corner, gear) = (self.corner?, self.gear?);
        let downshifts = gear.checked_sub(corner.gear).filter(|&n| n > 0)?;
        Some(Target {
            gear: corner.gear,
            downshifts,
        })
    }
}

/// A distance as shown: in tens of metres, fives below 100 m; with mph in 50 ft and 25 ft below
/// 300 ft. It counts down without stepping back and forth.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Countdown {
    shown: Option<(i64, SpeedUnit)>,
}

impl Countdown {
    /// Takes the distance in metres (`None` when there is no gate) and returns the number to
    /// show, in metres or feet by the speed unit.
    pub fn update(&mut self, metres: Option<f32>, unit: SpeedUnit) -> Option<i64> {
        let value = metres.filter(|m| m.is_finite()).map(|m| match unit {
            SpeedUnit::Kmh => m.max(0.0),
            SpeedUnit::Mph => m.max(0.0) * FEET,
        });
        self.shown = value.map(|v| {
            let step = match (unit, v) {
                (SpeedUnit::Kmh, v) if v < 97.5 => 5.0,
                (SpeedUnit::Kmh, _) => 10.0,
                (SpeedUnit::Mph, v) if v < 287.5 => 25.0,
                (SpeedUnit::Mph, _) => 50.0,
            };
            match self.shown {
                Some((n, u)) if u == unit && (v - n as f32).abs() < 0.6 * step => (n, u),
                _ => (((v / step).round() * step) as i64, unit),
            }
        });
        self.shown.map(|(n, _)| n)
    }
}

/// The time against the best pass as shown: hundredths of a second, at most five changes a
/// second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Delta {
    shown: Option<i64>,
    age: f32,
}

impl Delta {
    /// Takes the delta in seconds (`None` on uncharted road) and returns the hundredths to show.
    pub fn update(&mut self, seconds: Option<f32>, dt: f32) -> Option<i64> {
        self.age += finite_or(dt, 0.0).max(0.0);
        let value = seconds
            .filter(|s| s.is_finite())
            .map(|s| s.clamp(-99.99, 99.99) * 100.0);
        self.shown = match (self.shown, value) {
            (_, None) => None,
            (Some(n), Some(v)) if self.age * DELTA_HZ < 1.0 || (v - n as f32).abs() < 0.6 => Some(n),
            (_, Some(v)) => {
                self.age = 0.0;
                Some(v.round() as i64)
            }
        };
        self.shown
    }
}

#[cfg(test)]
mod tests;
