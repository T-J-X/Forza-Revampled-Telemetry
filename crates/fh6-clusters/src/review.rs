//! Review telemetry shared by the golden tests, `preview-export` and the cluster chats: the four
//! review states (tokens `states`), the 60-frame motion sequence, and a [`Driver`] that feeds a
//! cluster exactly as the overlay does (smoothed signals, real `dt`).
use fh6_core::theme::ClusterTheme;
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::{Cluster, FontChoice, FrameInput, Logo, Palette, SignalSmoother, Tokens, View};

/// One review state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviewState {
    /// File stem, e.g. `02_mid_cruise`.
    pub name: &'static str,
    /// Engine rpm.
    pub rpm: f32,
    /// Raw gear byte (0 = R, 11 = N).
    pub gear: u8,
    /// Speed in mph.
    pub mph: f32,
    /// Throttle 0..=1.
    pub throttle: f32,
    /// Brake 0..=1.
    pub brake: f32,
    /// Lateral G.
    pub g_lat: f32,
    /// Longitudinal G.
    pub g_long: f32,
    /// Body slip angle in degrees.
    pub slip_deg: f32,
}

/// Neutral in the telemetry gear byte.
pub const NEUTRAL: u8 = 11;
/// The limiter rpm of every review state (`EngineMaxRpm`).
pub const LIMITER_RPM: f32 = 8700.0;
/// Idle rpm.
pub const IDLE_RPM: f32 = 900.0;

/// The four states (tokens `states`; redline is captured on a strobe-on phase).
pub const STATES: [ReviewState; 4] = [
    ReviewState {
        name: "01_idle",
        rpm: 900.0,
        gear: NEUTRAL,
        mph: 0.0,
        throttle: 0.0,
        brake: 0.0,
        g_lat: 0.0,
        g_long: 0.0,
        slip_deg: 0.0,
    },
    ReviewState {
        name: "02_mid_cruise",
        rpm: 5200.0,
        gear: 4,
        mph: 118.0,
        throttle: 0.42,
        brake: 0.0,
        g_lat: 0.18,
        g_long: 0.08,
        slip_deg: 1.0,
    },
    ReviewState {
        name: "03_redline_strobe",
        rpm: 8680.0,
        gear: 5,
        mph: 152.0,
        throttle: 1.0,
        brake: 0.0,
        g_lat: 0.05,
        g_long: 0.42,
        slip_deg: 0.0,
    },
    ReviewState {
        name: "04_drift_braking",
        rpm: 7100.0,
        gear: 3,
        mph: 74.0,
        throttle: 0.30,
        brake: 0.62,
        g_lat: -0.96,
        g_long: -0.58,
        slip_deg: 27.0,
    },
];

/// Held rev-limiter review states (rev-limiter spec S7 and RL22): extra review renders, never
/// golden states. "At shift, under limiter": 8,500 of 8,700, past the default shift point
/// (0.97 x 8,700 = 8,439) and under the limiter's entry (0.985 x 8,700 = 8,569.5), so the steady
/// shift state shows. The [`STATES`] and their goldens are unchanged.
pub const SHIFT_HELD: ReviewState = ReviewState {
    name: "h1_shift_held",
    rpm: 8500.0,
    gear: 5,
    mph: 149.0,
    throttle: 1.0,
    brake: 0.0,
    g_lat: 0.05,
    g_long: 0.44,
    slip_deg: 0.0,
};

/// The held limiter state (spec S7): the 03 state's 8,680 of 8,700, settled for
/// [`HELD_SETTLE_FRAMES`] so it shows a long stay on the limiter (the hero gear pulse starts
/// after 0.5 s).
pub const LIMITER_HELD: ReviewState = ReviewState {
    name: "h2_limiter_held",
    rpm: 8680.0,
    gear: 5,
    mph: 152.0,
    throttle: 1.0,
    brake: 0.0,
    g_lat: 0.05,
    g_long: 0.42,
    slip_deg: 0.0,
};

/// The two held rev-limiter states, in order.
pub const HELD_STATES: [ReviewState; 2] = [SHIFT_HELD, LIMITER_HELD];

/// Frames a held state settles at 60 Hz: one second on the state. An even count of frames
/// past whole strobe periods lands the 10 Hz strobe on an on-phase (the 61st frame is 1.0 s in).
pub const HELD_SETTLE_FRAMES: u32 = 60;

/// A wet fifth state that a dash opts into with [`wet_states`] (AmgMbuxSuperscreen's v5 rain).
/// It is not a tokens state, so no other dash's goldens or review sets change.
pub const RAIN_CRUISE: ReviewState = ReviewState {
    name: "05_rain_cruise",
    rpm: 4600.0,
    gear: 4,
    mph: 96.0,
    throttle: 0.30,
    brake: 0.0,
    g_lat: 0.10,
    g_long: 0.05,
    slip_deg: 0.0,
};

/// The wet review states `theme` opts into (empty for every other dash). They are settled with
/// [`Driver::settle_wet`], whose packets cross puddles, because FH6 sends no weather.
#[must_use]
pub fn wet_states(theme: ClusterTheme) -> &'static [ReviewState] {
    match theme {
        ClusterTheme::AmgMbuxSuperscreen => &[RAIN_CRUISE],
        _ => &[],
    }
}

/// Frames a wet state needs to settle at 60 Hz: puddles long enough for a dash's rain to come on
/// and finish fading in.
pub const WET_SETTLE_FRAMES: u32 = 720;

const G: f32 = 9.80665;
const MPH_TO_MS: f32 = 1.0 / 2.236_936_3;

impl ReviewState {
    /// The telemetry packet for this state.
    #[must_use]
    pub fn telemetry(&self) -> FH6TelemetryData {
        let speed = self.mph * MPH_TO_MS;
        let slip = self.slip_deg.to_radians();
        FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: LIMITER_RPM,
            engine_idle_rpm: IDLE_RPM,
            current_engine_rpm: self.rpm,
            speed_ms: speed,
            velocity_x: speed * slip.sin(),
            velocity_z: speed * slip.cos(),
            acceleration_x: self.g_lat * G,
            acceleration_z: self.g_long * G,
            angular_velocity_y: if speed > 2.0 { self.g_lat * G / speed } else { 0.0 },
            power_watts: 310_000.0 * self.throttle * (self.rpm / LIMITER_RPM),
            boost_psi: 18.0 * self.throttle - 2.0,
            gear: self.gear,
            accel: (self.throttle * 255.0).round() as u8,
            brake: (self.brake * 255.0).round() as u8,
            car_ordinal: 0,
            ..Default::default()
        }
    }
}

impl ReviewState {
    /// This state's packet for a car whose `EngineMaxRpm` is `limiter_rpm` (spec S7: low- and
    /// high-rpm cars): the engine, idle and live rpm scale by `limiter_rpm / 8,700`, so every
    /// state keeps its place against the limiter (03 stays on it, [`SHIFT_HELD`] stays between
    /// the shift point and the limiter). At 8,700 it is exactly [`ReviewState::telemetry`]; a
    /// value that is not finite, or under 1,000 rpm, gives that too.
    #[must_use]
    pub fn telemetry_for(&self, limiter_rpm: f32) -> FH6TelemetryData {
        let data = self.telemetry();
        if !limiter_rpm.is_finite() || limiter_rpm < 1000.0 || limiter_rpm == LIMITER_RPM {
            return data;
        }
        let k = limiter_rpm / LIMITER_RPM;
        FH6TelemetryData {
            engine_max_rpm: limiter_rpm,
            engine_idle_rpm: IDLE_RPM * k,
            current_engine_rpm: self.rpm * k,
            ..data
        }
    }

    /// This state's packet `frame` frames into a wet drive: the packet clock runs (16 ms a frame),
    /// and all four wheels cross a puddle for 6 frames out of every 30.
    #[must_use]
    pub fn wet_telemetry(&self, frame: u32) -> FH6TelemetryData {
        let puddle = i32::from(frame % 30 < 6);
        FH6TelemetryData {
            timestamp_ms: frame.saturating_mul(16).saturating_add(16),
            wheel_in_puddle_fl: puddle,
            wheel_in_puddle_fr: puddle,
            wheel_in_puddle_rl: puddle,
            wheel_in_puddle_rr: puddle,
            ..self.telemetry()
        }
    }
}

/// Frames in the review motion sequence (60 Hz, one second).
pub const SEQUENCE_FRAMES: u32 = 60;
/// The sequence's frame time.
pub const SEQUENCE_DT: f32 = 1.0 / 60.0;

/// Frame `i` of the review motion sequence: idle (0–9), a full-throttle pull in 3rd to the
/// limiter (10–29), on the limiter so the strobe runs two cycles (30–41), the upshift to 4th with
/// the rpm drop (42–44), then pulling again in 4th (45–59).
#[must_use]
pub fn sequence_frame(i: u32) -> FH6TelemetryData {
    let i = i.min(SEQUENCE_FRAMES - 1) as f32;
    let smooth = |a: f32, b: f32, t: f32| {
        let t = t.clamp(0.0, 1.0);
        a + (b - a) * t * t * (3.0 - 2.0 * t)
    };
    let (rpm, gear, mph, throttle, g_long) = if i < 10.0 {
        (IDLE_RPM, NEUTRAL, 0.0, 0.0, 0.0)
    } else if i < 30.0 {
        let t = (i - 10.0) / 19.0;
        (smooth(2600.0, 8680.0, t), 3, smooth(38.0, 92.0, t), 1.0, 0.62)
    } else if i < 42.0 {
        // Bouncing off the limiter.
        let bounce = if (i as u32).is_multiple_of(2) { 8690.0 } else { 8640.0 };
        (bounce, 3, 92.5, 1.0, 0.05)
    } else if i < 45.0 {
        let t = (i - 42.0) / 2.0;
        (smooth(8600.0, 6420.0, t), 4, 93.0, 0.25, -0.05)
    } else {
        let t = (i - 45.0) / 14.0;
        (smooth(6420.0, 7350.0, t), 4, smooth(93.0, 103.0, t), 1.0, 0.48)
    };
    let speed = mph * MPH_TO_MS;
    FH6TelemetryData {
        is_race_on: 1,
        engine_max_rpm: LIMITER_RPM,
        engine_idle_rpm: IDLE_RPM,
        current_engine_rpm: rpm,
        speed_ms: speed,
        velocity_z: speed,
        acceleration_x: 0.12 * G,
        acceleration_z: g_long * G,
        angular_velocity_y: if speed > 2.0 { 0.12 * G / speed } else { 0.0 },
        power_watts: 310_000.0 * throttle * (rpm / LIMITER_RPM),
        boost_psi: 18.0 * throttle - 2.0,
        gear,
        accel: (throttle * 255.0).round() as u8,
        car_ordinal: 0,
        ..Default::default()
    }
}

/// Frames in the held rev-limiter sequence (60 Hz, 1.6 s).
pub const HELD_SEQUENCE_FRAMES: u32 = 96;
/// The held sequence's first frame "at shift, under limiter" (spec S7).
pub const HELD_SHIFT_FRAMES: std::ops::Range<u32> = 12..42;
/// The held sequence's limiter hold: 27 frames, more than the 21 the flash audit needs (RL13).
pub const HELD_LIMITER_FRAMES: std::ops::Range<u32> = 45..72;

/// Frame `i` of the held rev-limiter sequence (spec S7, RL22) for a car whose `EngineMaxRpm` is
/// `limiter_rpm` (8,700 is the review car; the rpm scale with it): a full-throttle pull in 4th
/// (0–11), held at the shift point under the limiter, wobbling 30 rpm either side of 8,500
/// ([`HELD_SHIFT_FRAMES`], 12–41), up to the limiter (42–44), bouncing off it
/// ([`HELD_LIMITER_FRAMES`], 45–71), the upshift to 5th (72–74), then pulling in 5th (75–95).
/// An extra review sequence: the 60-frame [`sequence_frame`] and the goldens are unchanged.
#[must_use]
pub fn held_sequence_frame(i: u32, limiter_rpm: f32) -> FH6TelemetryData {
    let limiter = if limiter_rpm.is_finite() && limiter_rpm >= 1000.0 {
        limiter_rpm
    } else {
        LIMITER_RPM
    };
    let k = limiter / LIMITER_RPM;
    let i = i.min(HELD_SEQUENCE_FRAMES - 1);
    let f = i as f32;
    let smooth = |a: f32, b: f32, t: f32| {
        let t = t.clamp(0.0, 1.0);
        a + (b - a) * t * t * (3.0 - 2.0 * t)
    };
    let (rpm, gear, mph, throttle, g_long) = if i < HELD_SHIFT_FRAMES.start {
        let t = f / (HELD_SHIFT_FRAMES.start - 1) as f32;
        (smooth(6500.0, 8500.0, t), 4, smooth(110.0, 128.0, t), 1.0, 0.5)
    } else if i < HELD_SHIFT_FRAMES.end {
        let wobble = if i.is_multiple_of(2) { 8470.0 } else { 8530.0 };
        (wobble, 4, 128.5, 0.9, 0.2)
    } else if i < HELD_LIMITER_FRAMES.start {
        let t = (f - HELD_SHIFT_FRAMES.end as f32) / 2.0;
        (smooth(8530.0, 8680.0, t), 4, 129.0, 1.0, 0.3)
    } else if i < HELD_LIMITER_FRAMES.end {
        let bounce = if i.is_multiple_of(2) { 8690.0 } else { 8640.0 };
        (bounce, 4, 129.5, 1.0, 0.05)
    } else if i < HELD_LIMITER_FRAMES.end + 3 {
        let t = (f - HELD_LIMITER_FRAMES.end as f32) / 2.0;
        (smooth(8600.0, 6900.0, t), 5, 130.0, 0.25, -0.05)
    } else {
        let t = (f - (HELD_LIMITER_FRAMES.end + 3) as f32) / 20.0;
        (smooth(6900.0, 7500.0, t), 5, smooth(130.0, 137.0, t), 1.0, 0.4)
    };
    let speed = mph * MPH_TO_MS;
    FH6TelemetryData {
        is_race_on: 1,
        timestamp_ms: i.saturating_mul(16).saturating_add(16),
        engine_max_rpm: limiter,
        engine_idle_rpm: IDLE_RPM * k,
        current_engine_rpm: rpm * k,
        speed_ms: speed,
        velocity_z: speed,
        acceleration_x: 0.05 * G,
        acceleration_z: g_long * G,
        angular_velocity_y: if speed > 2.0 { 0.05 * G / speed } else { 0.0 },
        power_watts: 310_000.0 * throttle * (rpm / LIMITER_RPM),
        boost_psi: 18.0 * throttle - 2.0,
        gear,
        accel: (throttle * 255.0).round() as u8,
        car_ordinal: 0,
        ..Default::default()
    }
}

/// What a [`Driver`] passes to every `update` besides the telemetry.
#[derive(Debug, Clone, Copy)]
pub struct DriveContext<'a> {
    /// Config (speed unit, names).
    pub config: &'a AppConfig,
    /// Palette.
    pub palette: &'a Palette,
    /// Tokens.
    pub tokens: &'a Tokens,
    /// Fonts.
    pub fonts: FontChoice,
    /// Logo zone content.
    pub logo: &'a Logo,
    /// View.
    pub view: View,
    /// Reduced-flash mode.
    pub reduced_flash: bool,
}

/// Feeds a cluster as the overlay does: smoothed signals and a running clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct Driver {
    smoother: SignalSmoother,
    t: f32,
}

impl Driver {
    /// A driver at t = 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Seconds fed so far.
    #[must_use]
    pub fn t(&self) -> f32 {
        self.t
    }

    /// One `update` with `data`, then advances the clock by `dt`.
    pub fn step(&mut self, cluster: &mut dyn Cluster, data: &FH6TelemetryData, ctx: &DriveContext<'_>, dt: f32) {
        let signals = self.smoother.update(data, ctx.config, ctx.tokens, dt);
        cluster.update(&FrameInput {
            telemetry: data,
            signals: &signals,
            dt,
            t: self.t,
            config: ctx.config,
            palette: ctx.palette,
            tokens: ctx.tokens,
            fonts: ctx.fonts,
            logo: ctx.logo,
            view: ctx.view,
            reduced_flash: ctx.reduced_flash,
        });
        self.t += dt;
    }

    /// Settles `cluster` on a wet review state ([`wet_states`]): `frames + 1` updates at `dt` with
    /// [`ReviewState::wet_telemetry`] packets.
    pub fn settle_wet(
        &mut self,
        cluster: &mut dyn Cluster,
        state: &ReviewState,
        ctx: &DriveContext<'_>,
        frames: u32,
        dt: f32,
    ) {
        for frame in 0..=frames {
            self.step(cluster, &state.wet_telemetry(frame), ctx, dt);
        }
    }

    /// Settles `cluster` on a review state: `frames + 1` updates at `dt` (springs settle, the
    /// strobe lands on its on-phase for the redline state at the default 30 frames).
    pub fn settle(
        &mut self,
        cluster: &mut dyn Cluster,
        state: &ReviewState,
        ctx: &DriveContext<'_>,
        frames: u32,
        dt: f32,
    ) {
        let data = state.telemetry();
        for _ in 0..=frames {
            self.step(cluster, &data, ctx, dt);
        }
    }

    /// [`Driver::settle`] for a car whose `EngineMaxRpm` is `limiter_rpm`
    /// ([`ReviewState::telemetry_for`]; spec S7). At 8,700 it is [`Driver::settle`].
    #[allow(clippy::too_many_arguments)]
    pub fn settle_for(
        &mut self,
        cluster: &mut dyn Cluster,
        state: &ReviewState,
        ctx: &DriveContext<'_>,
        frames: u32,
        dt: f32,
        limiter_rpm: f32,
    ) {
        let data = state.telemetry_for(limiter_rpm);
        for _ in 0..=frames {
            self.step(cluster, &data, ctx, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_covers_idle_limiter_and_upshift() {
        let idle = sequence_frame(0);
        assert_eq!(idle.gear, NEUTRAL);
        let limiter = sequence_frame(35);
        assert!(limiter.current_engine_rpm >= 8600.0 && limiter.gear == 3);
        let after = sequence_frame(44);
        assert_eq!(after.gear, 4);
        assert!(after.current_engine_rpm < 6500.0);
        assert_eq!(sequence_frame(500).gear, sequence_frame(59).gear);
    }

    #[test]
    fn only_the_rain_dash_opts_into_a_wet_state_and_its_packets_cross_puddles() {
        assert_eq!(wet_states(ClusterTheme::AmgMbuxSuperscreen), &[RAIN_CRUISE]);
        assert!(wet_states(ClusterTheme::LiquidGlass).is_empty());
        let (a, b) = (RAIN_CRUISE.wet_telemetry(0), RAIN_CRUISE.wet_telemetry(10));
        assert_eq!(a.wheels_in_puddle(), 4);
        assert_eq!(b.wheels_in_puddle(), 0);
        assert!(b.timestamp_ms > a.timestamp_ms, "the packet clock runs");
        assert_eq!(b.current_engine_rpm, RAIN_CRUISE.rpm);
    }

    fn signals_of(data: &FH6TelemetryData, smoother: &mut SignalSmoother) -> fh6_kit::Signals {
        smoother.update(data, &AppConfig::default(), &Tokens::default(), SEQUENCE_DT)
    }

    #[test]
    fn held_states_show_the_shift_under_the_limiter_and_the_limiter() {
        for limiter in [4500.0, 7000.0, 7050.0, LIMITER_RPM, 9500.0, 12000.0, 18000.0, 21000.0] {
            let mut s = SignalSmoother::new();
            let shift = signals_of(&SHIFT_HELD.telemetry_for(limiter), &mut s);
            assert!(
                shift.shift_fraction >= 1.0 && !shift.on_limiter,
                "{limiter}: at shift, under limiter"
            );
            let mut s = SignalSmoother::new();
            let lim = signals_of(&LIMITER_HELD.telemetry_for(limiter), &mut s);
            assert!(lim.on_limiter, "{limiter}: on the limiter");
            let mut s = SignalSmoother::new();
            assert!(
                signals_of(&STATES[2].telemetry_for(limiter), &mut s).on_limiter,
                "{limiter}: 03"
            );
        }
    }

    #[test]
    fn the_review_car_is_unchanged() {
        // The golden states' packets at 8,700 are exactly today's.
        for state in &STATES {
            assert_eq!(state.telemetry_for(LIMITER_RPM), state.telemetry());
            assert_eq!(state.telemetry_for(f32::NAN), state.telemetry());
        }
        assert_eq!(
            STATES.map(|s| s.name),
            ["01_idle", "02_mid_cruise", "03_redline_strobe", "04_drift_braking"]
        );
    }

    #[test]
    fn held_sequence_holds_each_segment() {
        for limiter in [4500.0, LIMITER_RPM, 18000.0] {
            let mut s = SignalSmoother::new();
            let mut held_shift = 0;
            let mut held_limiter = 0;
            for i in 0..HELD_SEQUENCE_FRAMES {
                let sig = signals_of(&held_sequence_frame(i, limiter), &mut s);
                if HELD_SHIFT_FRAMES.contains(&i) {
                    assert!(sig.shift_fraction >= 1.0 && !sig.on_limiter, "{limiter} frame {i}");
                    held_shift += 1;
                }
                if HELD_LIMITER_FRAMES.contains(&i) {
                    assert!(sig.on_limiter, "{limiter} frame {i}");
                    held_limiter += 1;
                }
            }
            assert!(held_shift >= 30 && held_limiter >= 21);
            let after = held_sequence_frame(HELD_SEQUENCE_FRAMES - 1, limiter);
            assert_eq!(after.gear, 5);
            assert!((after.engine_max_rpm - limiter).abs() < 1e-3);
        }
    }

    #[test]
    fn states_are_the_token_states() {
        assert_eq!(STATES.len(), 4);
        assert_eq!(STATES[2].name, "03_redline_strobe");
        assert!(STATES[2].rpm / LIMITER_RPM > 0.99);
    }
}
