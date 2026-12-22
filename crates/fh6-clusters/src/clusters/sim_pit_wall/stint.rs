//! A practice lap for the review pictures of a dash that draws what it has learned.
//!
//! Such a dash shows an empty sheet in a review state that is held from the first frame. A
//! [`Stint`] is the drive before the picture: one lap in the car of a given packet, and the way
//! from there to that packet. The lap reaches every direction of the g-g diagram and pulls at
//! full throttle from 2,200 rpm to the shift.
use crate::review::{LIMITER_RPM, NEUTRAL, SEQUENCE_DT};
use fh6_core::FH6TelemetryData;

/// A point on the way: seconds since the one before, lateral and longitudinal G.
type Key = [f32; 3];

/// The lap: a pull through 3rd and 4th, a stop into a long right, a left, a chicane, and a last
/// right onto the straight.
const LAP: [Key; 35] = [
    [0.0, 0.0, 0.5],
    [4.2, 0.02, 0.52],
    [2.4, -0.03, 0.46],
    [2.2, 0.02, 0.4],
    [0.35, 0.02, -0.95],
    [0.9, 0.05, -1.2],
    [0.6, 0.42, -1.02],
    [0.45, 0.92, -0.52],
    [0.5, 1.13, -0.08],
    [1.1, 1.08, 0.1],
    [0.7, 0.78, 0.38],
    [0.8, 0.3, 0.52],
    [1.9, 0.03, 0.5],
    [0.35, -0.02, -0.85],
    [0.7, -0.08, -1.14],
    [0.5, -0.58, -0.88],
    [0.45, -1.05, -0.36],
    [0.6, -1.15, 0.02],
    [0.9, -1.06, 0.16],
    [0.6, -0.7, 0.42],
    [0.5, -0.2, 0.5],
    [0.45, 0.55, 0.3],
    [0.45, 0.98, -0.12],
    [0.5, 0.88, -0.3],
    [0.45, 0.1, -0.42],
    [0.45, -0.82, -0.22],
    [0.5, -0.98, 0.1],
    [0.6, -0.55, 0.42],
    [0.7, -0.08, 0.53],
    [2.6, 0.0, 0.44],
    [0.4, 0.45, 0.12],
    [0.6, 0.92, -0.05],
    [1.0, 1.0, 0.06],
    [0.6, 0.55, 0.22],
    [1.6, 0.02, 0.34],
];
/// Keys on the way from the lap's end to the packet.
const WAY: usize = 6;
/// The ways: to a standstill, to a cruise, to a pull, and to braking into a corner. The G of each
/// one's last key is the packet's own.
const TO_A_STOP: [Key; WAY] = [
    [0.3, 0.0, -0.6],
    [0.6, 0.02, -1.0],
    [4.2, -0.02, -0.95],
    [0.5, 0.0, -0.5],
    [0.25, 0.0, 0.0],
    [0.8, 0.0, 0.0],
];
const TO_A_CRUISE: [Key; WAY] = [
    [0.5, 0.35, 0.16],
    [0.7, 0.82, -0.1],
    [0.8, 0.93, 0.02],
    [0.7, 0.72, 0.16],
    [0.5, 0.36, 0.14],
    [0.4, 0.0, 0.0],
];
const TO_A_PULL: [Key; WAY] = [
    [0.6, -0.5, 0.12],
    [0.6, -0.8, 0.06],
    [0.7, -0.6, 0.26],
    [0.6, -0.22, 0.42],
    [0.8, 0.02, 0.46],
    [0.5, 0.0, 0.0],
];
const TO_THE_BRAKES: [Key; WAY] = [
    [0.4, 0.02, -0.8],
    [0.7, 0.0, -1.18],
    [0.6, -0.16, -1.12],
    [0.5, -0.55, -0.92],
    [0.4, -0.86, -0.7],
    [0.3, 0.0, 0.0],
];
/// The car is at the packet's speed after this share of the way, and rests there for the last
/// of it.
const AT_SPEED: f32 = 0.85;
/// The road is at its roughest from this speed (mph), and smooth again for the last of the way
/// (s), so that the packet holds its own G from its first frame.
const ROUGH_MPH: f32 = 30.0;
const SMOOTH_S: f32 = 0.5;

/// The speed the lap starts at (mph), in 2nd.
const START_MPH: f32 = 17.0;
/// Engine rpm for each mph in 1st to 5th, in a car that revs to [`LIMITER_RPM`].
const RPM_PER_MPH: [f32; 5] = [200.0, 128.0, 94.3, 71.0, 57.1];
/// Where the driver shifts up, and the most revs a downshift may find (shares of the limiter).
const UPSHIFT: f32 = 0.9975;
const DOWNSHIFT: f32 = 0.8735;
/// On the way to a packet the revs stay under the limiter, so that a state on the limiter gets
/// there on its own first frame, whose strobe is on.
const WAY_TOP: f32 = 0.965;
/// How long an upshift takes the throttle away (s), and the G it leaves.
const LIFT_S: f32 = 0.1;
const LIFT_G: f32 = 0.25;
/// Full throttle at the review states' limiter (W).
const LIMITER_W: f32 = 310_000.0;
const MPH_PER_MS: f32 = 2.236_936_3;
const G: f32 = 9.80665;

/// Seconds that `keys` take.
fn length(keys: &[Key]) -> f32 {
    keys.iter().map(|key| key[0]).sum()
}

/// The lateral and longitudinal G at `t` seconds along `keys`: a smooth line through every one
/// of them (Catmull-Rom).
fn along(keys: &[Key], t: f32) -> [f32; 2] {
    let key = |i: usize| keys[i.min(keys.len() - 1)];
    let (mut to, mut start) = (1, 0.0);
    while to + 1 < keys.len() && t > start + keys[to][0] {
        start += keys[to][0];
        to += 1;
    }
    let u = ((t - start) / key(to)[0]).clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    let (before, from, here, after) = (key(to.saturating_sub(2)), key(to - 1), key(to), key(to + 1));
    [1, 2].map(|i| {
        let (leaving, arriving) = ((here[i] - before[i]) / 2.0, (after[i] - from[i]) / 2.0);
        (2.0 * u3 - 3.0 * u2 + 1.0) * from[i]
            + (u3 - 2.0 * u2 + u) * leaving
            + (3.0 * u2 - 2.0 * u3) * here[i]
            + (u3 - u2) * arriving
    })
}

/// The bumps, and the driver's hands: what they add at `t` seconds to the lateral and the
/// longitudinal G.
fn road(t: f32) -> [f32; 2] {
    [
        0.045 * (12.3 * t).sin() + 0.03 * (21.7 * t + 1.0).sin(),
        0.035 * (9.1 * t + 2.0).sin() + 0.03 * (17.9 * t).sin(),
    ]
}

/// Full-throttle power at `share` of the limiter (W). It meets the review states' power at the
/// limiter, and peaks 6% above it at 87% of the revs.
fn full_power(share: f32) -> f32 {
    let over = (share - 0.55) / 0.45;
    LIMITER_W * share * (1.45 - 0.45 * over * over).max(0.3)
}

/// A practice lap and the way from it to a packet, one packet every [`SEQUENCE_DT`].
#[derive(Debug, Clone)]
pub(super) struct Stint {
    to: FH6TelemetryData,
    /// Where the engine cuts out (rpm).
    limiter: f32,
    way: [Key; WAY + 1],
    /// Packets sent, and packets in all.
    sent: u32,
    packets: u32,
    mph: f32,
    /// The speed at the end of the lap (mph).
    lap_mph: f32,
    gear: u8,
    /// True once the packet's own gear is in, on the way to it.
    arrived: bool,
    /// Time left of an upshift (s).
    lift: f32,
}

impl Stint {
    /// The drive that ends where `to` begins, in the car of `to`, whose engine cuts out at
    /// `limiter_rpm`.
    pub(super) fn to(to: &FH6TelemetryData, limiter_rpm: f32) -> Self {
        let last = if to.speed_ms < 1.0 {
            &TO_A_STOP
        } else if to.brake > 25 {
            &TO_THE_BRAKES
        } else if to.accel > 230 {
            &TO_A_PULL
        } else {
            &TO_A_CRUISE
        };
        let [_, lat, long] = LAP[LAP.len() - 1];
        let mut way = [[0.0, lat, long]; WAY + 1];
        way[1..].copy_from_slice(last);
        way[WAY] = [way[WAY][0], to.lateral_g(), to.longitudinal_g()];
        Self {
            packets: ((length(&LAP) + length(&way)) / SEQUENCE_DT) as u32 + 1,
            to: to.clone(),
            limiter: limiter_rpm,
            way,
            sent: 0,
            mph: START_MPH,
            lap_mph: START_MPH,
            gear: 2,
            arrived: false,
            lift: 0.0,
        }
    }

    /// The revs in the car's own gears, after this frame's gear change (shares of the limiter).
    fn drive(&mut self, pulling: bool, slowing: bool) -> f32 {
        let revs = |gear: u8, mph: f32| {
            let ratio = usize::from(gear).checked_sub(1).and_then(|i| RPM_PER_MPH.get(i));
            ratio.map(|ratio| mph * ratio / LIMITER_RPM)
        };
        if pulling && revs(self.gear, self.mph).is_some_and(|r| r > UPSHIFT) && revs(self.gear + 1, 0.0).is_some() {
            self.gear += 1;
            self.lift = LIFT_S;
        }
        if slowing && self.gear > 2 && revs(self.gear - 1, self.mph).is_some_and(|r| r < DOWNSHIFT) {
            self.gear -= 1;
        }
        revs(self.gear, self.mph).unwrap_or(0.0)
    }
}

impl Iterator for Stint {
    type Item = FH6TelemetryData;

    fn next(&mut self) -> Option<FH6TelemetryData> {
        let left = self.packets.checked_sub(self.sent).filter(|&left| left > 0)?;
        let t = self.sent as f32 * SEQUENCE_DT;
        self.sent += 1;
        let to_mph = self.to.speed_ms * MPH_PER_MS;
        let stopping = self.to.speed_ms < 1.0;
        let on_way = t - length(&LAP);
        let [lat, mut long] = if on_way <= 0.0 {
            along(&LAP, t)
        } else {
            along(&self.way, on_way)
        };

        let mut own = None;
        if on_way <= 0.0 {
            self.lap_mph = self.mph;
        } else {
            let share = (on_way / (AT_SPEED * length(&self.way))).min(1.0);
            self.mph = self.lap_mph + (to_mph - self.lap_mph) * share;
            if stopping {
                if self.mph < 5.0 {
                    self.gear = NEUTRAL;
                }
            } else {
                let revs = self.mph / to_mph * self.to.current_engine_rpm / self.limiter;
                self.arrived |= revs <= WAY_TOP;
                own = self.arrived.then(|| revs.min(WAY_TOP));
            }
        }
        let pulling = long > 0.3 && lat.abs() < 0.95;
        let revs = match own {
            Some(revs) => {
                self.gear = self.to.gear;
                self.lift = 0.0;
                revs
            }
            None => self.drive(pulling, long < 0.0),
        };
        let rpm = (revs * self.limiter).max(self.to.engine_idle_rpm);

        let mut throttle = if pulling {
            1.0
        } else if long > -0.1 && self.gear != NEUTRAL {
            0.35
        } else {
            0.0
        };
        if self.lift > 0.0 {
            throttle = 0.0;
            long *= LIFT_G;
            self.lift -= SEQUENCE_DT;
        }

        let brake = (-long / 1.3).clamp(0.0, 1.0);
        let rough = (self.mph / ROUGH_MPH)
            .min(left as f32 * SEQUENCE_DT / SMOOTH_S)
            .min(1.0);
        let bumps = road(t).map(|g| g * rough);

        let speed = self.mph / MPH_PER_MS;
        if on_way <= 0.0 {
            self.mph = (self.mph + long * G * SEQUENCE_DT * MPH_PER_MS).max(0.0);
        }
        Some(FH6TelemetryData {
            is_race_on: self.to.is_race_on,
            // The clock runs on into the packet.
            timestamp_ms: self.to.timestamp_ms.wrapping_sub(16 * left),
            engine_max_rpm: self.to.engine_max_rpm,
            engine_idle_rpm: self.to.engine_idle_rpm,
            current_engine_rpm: rpm,
            speed_ms: speed,
            velocity_z: speed,
            acceleration_x: (lat + bumps[0]) * G,
            acceleration_z: (long + bumps[1]) * G,
            angular_velocity_y: if speed > 2.0 { lat * G / speed } else { 0.0 },
            power_watts: full_power(rpm / self.limiter) * throttle,
            boost_psi: 18.0 * throttle - 2.0,
            gear: self.gear,
            accel: (throttle * 255.0).round() as u8,
            brake: (brake * 255.0).round() as u8,
            car_ordinal: self.to.car_ordinal,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{self, SHIFT_HELD, STATES};

    /// Every packet that the reviews start from, with its engine's limiter (rpm).
    fn starts() -> Vec<(FH6TelemetryData, f32)> {
        let states = STATES.iter().chain(&review::HELD_STATES);
        let mut starts: Vec<_> = states.map(|state| (state.telemetry(), LIMITER_RPM)).collect();
        starts.extend([4500.0, 18_000.0].map(|limiter| (SHIFT_HELD.telemetry_for(limiter), limiter)));
        starts.push((review::sequence_frame(0), LIMITER_RPM));
        starts.push((review::held_sequence_frame(0, LIMITER_RPM), LIMITER_RPM));
        // This car's packet says 8% more than its engine does.
        let cut = review::REVS_CUT_RPM;
        starts.push((review::revs_sequence_frame(0, 1.08 * cut), cut));
        starts
    }

    #[test]
    fn a_line_goes_through_every_key() {
        let mut t = 0.0;
        for key in &LAP {
            t += key[0];
            let [lat, long] = along(&LAP, t);
            assert!((lat - key[1]).abs() < 1e-3 && (long - key[2]).abs() < 1e-3, "at {t} s");
        }
        assert_eq!(along(&LAP, t + 10.0), [0.02, 0.34], "it ends on its last key");
    }

    #[test]
    fn the_power_is_the_review_states_at_the_limiter_and_peaks_before_it() {
        assert!((full_power(1.0) - LIMITER_W).abs() < 1.0);
        let state = STATES[2].telemetry();
        assert!((full_power(state.current_engine_rpm / LIMITER_RPM) / state.power_watts - 1.0).abs() < 0.01);
        let peak = (0..100).map(|i| full_power(i as f32 / 100.0)).fold(0.0, f32::max);
        assert!((328_000.0..332_000.0).contains(&peak), "{peak} W");
    }

    #[test]
    fn every_drive_ends_where_its_packet_begins() {
        for (to, limiter) in starts() {
            let drive: Vec<_> = Stint::to(&to, limiter).collect();
            let seconds = drive.len() as f32 * SEQUENCE_DT;
            assert!((34.0..40.0).contains(&seconds), "{seconds} s");
            let last = drive.last().expect("a drive has packets");
            let at = (to.gear, to.current_engine_rpm, to.speed_ms);
            assert_eq!(last.gear, to.gear, "{at:?}");
            assert_eq!(last.car_ordinal, to.car_ordinal);
            assert_eq!(last.timestamp_ms.wrapping_add(16), to.timestamp_ms);
            assert!(
                (last.speed_ms - to.speed_ms).abs() < 0.5,
                "{at:?}: {} m/s",
                last.speed_ms
            );
            let step = [
                last.lateral_g() - to.lateral_g(),
                last.longitudinal_g() - to.longitudinal_g(),
            ];
            assert!(step.iter().all(|g| g.abs() < 0.01), "{at:?}: {step:?} g off");
            let under = to.current_engine_rpm.min(WAY_TOP * limiter);
            assert!((last.current_engine_rpm / under - 1.0).abs() < 0.02, "{at:?}");
        }
    }

    #[test]
    fn the_car_stays_within_its_engine_and_the_drive_stays_a_drive() {
        for (to, limiter) in starts() {
            let drive: Vec<_> = Stint::to(&to, limiter).collect();
            assert!(drive.iter().all(|d| d.current_engine_rpm <= limiter));
            assert!(drive.iter().all(|d| d.current_engine_rpm >= to.engine_idle_rpm));
            let car = (to.engine_max_rpm, to.is_race_on);
            assert!(drive.iter().all(|d| (d.engine_max_rpm, d.is_race_on) == car));
            for pair in drive.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                let step = [b.lateral_g() - a.lateral_g(), b.longitudinal_g() - a.longitudinal_g()];
                assert!(step[0].hypot(step[1]) < 0.6, "no car steps by {step:?} g in a frame");
                assert!((b.speed_ms - a.speed_ms).abs() < 0.6);
            }
            // The last second is on the packet's gear, so that no shift is still going on.
            let settled = &drive[drive.len() - 60..];
            assert!(settled.iter().all(|d| d.gear == to.gear), "gear {}", to.gear);
        }
    }
}
