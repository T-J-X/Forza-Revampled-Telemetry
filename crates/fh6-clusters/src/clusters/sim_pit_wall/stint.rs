//! The practice lap before this dash's review pictures.
//!
//! The dash draws what the car has taught it, so a review state that is held from its first frame
//! shows an empty sheet. [`PAST`] therefore asks the shared drive up to a state
//! ([`Cluster::history`](fh6_kit::Cluster::history)) for a longer one, and [`lap`] writes a lap
//! into its packets before the shared last seconds begin. The lap reaches every direction of the
//! g-g diagram and pulls at full throttle from 2,000 rpm to the shift. The overlay never asks.
use crate::review::LIMITER_RPM;
use fh6_core::FH6TelemetryData;
use fh6_kit::History;

/// The lap, then the shared run-up to the state.
pub(super) const PAST: History = History {
    seconds: LAP_S + RUN_UP_S,
    road: Some(lap),
};
/// How long the lap takes, and the shared run-up after it (s).
const LAP_S: f32 = 31.6;
const RUN_UP_S: f32 = 12.0;

/// A point of the lap: seconds since the one before, lateral and longitudinal G.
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
/// The speed the lap starts at (mph).
const START_MPH: f32 = 15.0;
/// When each gear goes in (s): up just before the engine reaches 98% of its limiter, so that only
/// the state itself gets onto the limiter, and down where the lower gear finds 87% at most.
const GEARS: [(f32, u8); 7] = [
    (0.0, 2),
    (4.55, 3),
    (6.8, 4),
    (10.3, 3),
    (15.54, 4),
    (17.12, 3),
    (25.95, 4),
];
/// Engine rpm for each mph in 1st to 4th, in a car that revs to [`LIMITER_RPM`].
const RPM_PER_MPH: [f32; 4] = [200.0, 128.0, 94.3, 71.0];
/// How long an upshift takes the throttle away (s), and the share of the G that it leaves.
const LIFT_S: f32 = 0.1;
const LIFT_G: f32 = 0.25;
/// The road is at its roughest from this speed (mph).
const ROUGH_MPH: f32 = 30.0;
/// Full throttle at the review states' limiter (W).
const LIMITER_W: f32 = 310_000.0;
const MPH_PER_MS: f32 = 2.236_936_3;
const G: f32 = 9.80665;

/// Where the car is on the lap: its lateral and longitudinal G, and its speed (mph).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moment {
    g: [f32; 2],
    mph: f32,
}

/// The lap after `t` seconds. The G runs on a smooth line through every key (Catmull-Rom), and the
/// speed is the sum of the longitudinal one, so no packet needs the one before it.
fn moment(t: f32) -> Moment {
    let key = |i: usize| LAP[i.min(LAP.len() - 1)];
    let [_, lat, long] = LAP[0];
    let mut now = Moment {
        g: [lat, long],
        mph: START_MPH,
    };
    let mut left = t;
    for to in 1..LAP.len() {
        let (before, from, here, after) = (key(to.saturating_sub(2)), key(to - 1), key(to), key(to + 1));
        let seconds = here[0];
        let u = (left / seconds).clamp(0.0, 1.0);
        let [u2, u3, u4] = [u.powi(2), u.powi(3), u.powi(4)];
        let along = |i: usize, [a, b, c, d]: [f32; 4]| {
            let (leaving, arriving) = ((here[i] - before[i]) / 2.0, (after[i] - from[i]) / 2.0);
            a * from[i] + b * leaving + c * here[i] + d * arriving
        };
        let line = [
            2.0 * u3 - 3.0 * u2 + 1.0,
            u3 - 2.0 * u2 + u,
            3.0 * u2 - 2.0 * u3,
            u3 - u2,
        ];
        let sum = [
            u4 / 2.0 - u3 + u,
            u4 / 4.0 - 2.0 * u3 / 3.0 + u2 / 2.0,
            u3 - u4 / 2.0,
            u4 / 4.0 - u3 / 3.0,
        ];
        now.g = [along(1, line), along(2, line)];
        now.mph += seconds * along(2, sum) * G * MPH_PER_MS;
        left -= seconds;
        if left <= 0.0 {
            break;
        }
    }
    now
}

/// The gear at `t` seconds, and whether its upshift still holds the throttle back.
fn gear(t: f32) -> (u8, bool) {
    let i = GEARS.iter().rposition(|&(from, _)| from <= t).unwrap_or(0);
    let (from, gear) = GEARS[i];
    let up = i > 0 && gear > GEARS[i - 1].1;
    (gear, up && t < from + LIFT_S)
}

/// What the bumps and the driver's hands add at `t` seconds to the lateral and the longitudinal G.
fn bumps(t: f32) -> [f32; 2] {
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

/// Puts the lap into a packet of its time, in the car that the packet names: a longer rev range
/// stretches the revs and nothing else.
fn lap(packet: &mut FH6TelemetryData, _to_go: f32) {
    let t = packet.timestamp_ms as f32 / 1000.0;
    if t > LAP_S {
        return;
    }
    let Moment {
        g: [lat, mut long],
        mph,
    } = moment(t);
    let (gear, lifting) = gear(t);
    let pulling = long > 0.3 && lat.abs() < 0.95;
    let throttle = match (lifting, pulling) {
        (true, _) => 0.0,
        (false, true) => 1.0,
        (false, false) if long > -0.1 => 0.35,
        (false, false) => 0.0,
    };
    if lifting {
        long *= LIFT_G;
    }
    let ratio = usize::from(gear).checked_sub(1).and_then(|i| RPM_PER_MPH.get(i));
    let share = mph * ratio.copied().unwrap_or(0.0) / LIMITER_RPM;
    let rough = (mph / ROUGH_MPH).min(1.0);
    let [side, ahead] = bumps(t).map(|g| g * rough);
    let speed = mph / MPH_PER_MS;

    packet.current_engine_rpm = (share * packet.engine_max_rpm).max(packet.engine_idle_rpm);
    packet.gear = gear;
    packet.speed_ms = speed;
    packet.velocity_x = 0.0;
    packet.velocity_z = speed;
    packet.acceleration_x = (lat + side) * G;
    packet.acceleration_z = (long + ahead) * G;
    packet.angular_velocity_y = lat * G / speed.max(2.0);
    packet.power_watts = full_power(share) * throttle;
    packet.boost_psi = 18.0 * throttle - 2.0;
    packet.accel = (throttle * 255.0).round() as u8;
    packet.brake = ((-long / 1.3).clamp(0.0, 1.0) * 255.0).round() as u8;
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::review::{DriveContext, Driver, ReviewState, HELD_STATES, SEQUENCE_DT, STATES};
    use fh6_core::AppConfig;
    use fh6_kit::text::FontId;
    use fh6_kit::{Cluster, FontChoice, FrameInput, Layout, LimiterStyle, Logo, Painter, Palette, Tokens, View};

    /// More than a lift or a gear change moves the G within a frame, and less than the g-g recorder
    /// takes for a knock.
    const STEP_G: f32 = 0.5;

    /// A dash that asks for this past and only keeps the packets it is fed.
    #[derive(Default)]
    struct Probe(Vec<FH6TelemetryData>);

    impl Cluster for Probe {
        fn update(&mut self, input: &FrameInput<'_>) {
            self.0.push(input.telemetry.clone());
        }

        fn draw(&self, _: &mut Painter<'_>, _: &Layout) {}

        fn history(&self) -> Option<History> {
            Some(PAST)
        }
    }

    /// Every packet of a review picture of `state`, in a car whose engine cuts out at `limiter_rpm`:
    /// the lap, the shared run-up and the state held for half a second.
    pub(crate) fn packets(state: &ReviewState, limiter_rpm: f32) -> Vec<FH6TelemetryData> {
        let (config, tokens, logo) = (AppConfig::default(), Tokens::default(), Logo::default());
        let ctx = DriveContext {
            config: &config,
            palette: &Palette::family(&tokens, super::super::ink::FAMILY),
            tokens: &tokens,
            fonts: FontChoice {
                display: FontId::FALLBACK,
                text: FontId::FALLBACK,
                wide: FontId::FALLBACK,
            },
            logo: &logo,
            view: View::Cockpit,
            limiter_style: LimiterStyle::Strobe,
        };
        let mut probe = Probe::default();
        Driver::new().settle_for(&mut probe, state, &ctx, 30, SEQUENCE_DT, limiter_rpm);
        probe.0
    }

    /// The lap's own packets.
    fn driven(limiter_rpm: f32) -> Vec<FH6TelemetryData> {
        let mut all = packets(&STATES[1], limiter_rpm);
        all.truncate((LAP_S / SEQUENCE_DT) as usize);
        all
    }

    #[test]
    fn the_line_goes_through_every_key_and_the_speed_is_its_sum() {
        const STEPS: u32 = 64;
        assert!((LAP.iter().map(|key| key[0]).sum::<f32>() - LAP_S).abs() < 1e-3);
        let (mut t, mut mph, mut then) = (0.0, START_MPH, moment(0.0));
        for key in &LAP {
            for _ in 0..STEPS {
                t += key[0] / STEPS as f32;
                let now = moment(t);
                mph += (then.g[1] + now.g[1]) / 2.0 * key[0] / STEPS as f32 * G * MPH_PER_MS;
                then = now;
            }
            assert!((then.g[0] - key[1]).abs() < 2e-3, "at {t} s");
            assert!((then.g[1] - key[2]).abs() < 2e-3, "at {t} s");
            assert!((then.mph - mph).abs() < 0.05, "at {t} s: {} mph, not {mph}", then.mph);
        }
        assert_eq!(moment(t + 10.0), moment(t + 20.0), "it ends on its last key");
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
    fn the_lap_stays_within_its_engine_and_shifts_where_a_driver_would() {
        for limiter in [LIMITER_RPM, 4500.0, 18_000.0] {
            let lap = driven(limiter);
            assert!(lap.len() > 1890, "{} packets", lap.len());
            for (i, p) in lap.iter().enumerate() {
                let share = p.current_engine_rpm / limiter;
                assert!(
                    share <= 0.9805 && p.current_engine_rpm >= p.engine_idle_rpm,
                    "{i}: {share}"
                );
                assert_eq!((p.engine_max_rpm, p.is_race_on), (limiter, 1));
            }
            let mut shifts = [0; 2];
            for pair in lap.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                let step = [b.lateral_g() - a.lateral_g(), b.longitudinal_g() - a.longitudinal_g()];
                assert!(step[0].hypot(step[1]) < STEP_G, "no car steps by {step:?} g in a frame");
                assert!((b.speed_ms - a.speed_ms).abs() < 0.25);
                let revs = |p: &FH6TelemetryData| p.current_engine_rpm / limiter;
                match b.gear.cmp(&a.gear) {
                    std::cmp::Ordering::Greater => {
                        assert!(revs(a) > 0.97 && b.accel == 0, "up at {}", revs(a));
                        shifts[0] += 1;
                    }
                    std::cmp::Ordering::Less => {
                        assert!((0.8..0.8735).contains(&revs(b)), "down to {}", revs(b));
                        shifts[1] += 1;
                    }
                    std::cmp::Ordering::Equal => {}
                }
                assert!(b.gear.abs_diff(a.gear) <= 1);
            }
            assert_eq!(shifts, [4, 2]);
        }
    }

    #[test]
    fn the_run_up_and_the_state_follow_the_lap_untouched() {
        for state in STATES.iter().chain(&HELD_STATES) {
            let all = packets(state, LIMITER_RPM);
            let [from, run_up] = [LAP_S, RUN_UP_S].map(|s| (s / SEQUENCE_DT).round() as usize);
            assert_eq!(all.len(), from + run_up + 31, "{}", state.name);
            // No knock where the shared drive takes over, in the G or on the clock.
            let (last, next) = (&all[from - 1], &all[from]);
            let step = [
                next.lateral_g() - last.lateral_g(),
                next.longitudinal_g() - last.longitudinal_g(),
            ];
            assert!(step[0].hypot(step[1]) < STEP_G, "{}: {step:?} g", state.name);
            assert!((16..=17).contains(&(next.timestamp_ms - last.timestamp_ms)));
            let own = state.telemetry();
            let end = &all[all.len() - 1];
            assert_eq!(
                (end.current_engine_rpm, end.speed_ms, end.gear, end.power_watts),
                (own.current_engine_rpm, own.speed_ms, own.gear, own.power_watts)
            );
        }
    }
}
