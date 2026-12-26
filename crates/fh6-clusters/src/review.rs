//! Review telemetry shared by the golden tests, `preview-export` and the cluster chats: the four
//! review states (tokens `states`), the 60-frame motion sequence, and a [`Driver`] that feeds a
//! cluster exactly as the overlay does (smoothed signals, real `dt`).
//!
//! The four states carry no race fields (free roam, where FH6 sends them at zero). A dash with a
//! race page ([`RACE_PAGE`]) is also reviewed on the same four states in a race
//! ([`RACE_STATES`], [`Driver::settle_race`]): on the grid, then three moments of lap 3 of a
//! 3.2 km circuit after a whole lap 2 that the dash can take as its reference.
//!
//! A dash that shows the past ([`Cluster::history`]) is driven up to each state first
//! ([`Driver::settle`]). The two motion sequences are fed as they are: they open on an empty past.
mod run_up;

use fh6_core::shift_learn::{LearnedRevs, RevOverrides};
use fh6_core::theme::ClusterTheme;
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::{
    CarRevs, Cluster, FontChoice, FrameInput, LimiterStyle, Logo, Palette, SignalSmoother, Tokens, TripTotals, View,
};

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
/// `DrivetrainType` of the review car (0 front, 1 rear, 2 all wheels): the previews name it a
/// Porsche 911 GT3, which is rear-driven, so a dash that names the driven wheels prints RWD.
const REVIEW_DRIVETRAIN: i32 = 1;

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
            drivetrain_type: REVIEW_DRIVETRAIN,
            ..Default::default()
        }
    }
}

/// The dashes reviewed on [`RACE_STATES`] as well (goldens `<Theme>_race_<state>.png`,
/// `preview-export`'s `race_<state>` renders): those that read the game's race fields.
pub const RACE_PAGE: &[ClusterTheme] = &[
    ClusterTheme::BoschDdu,
    ClusterTheme::BionicSpaceframe,
    ClusterTheme::T50Floodlit,
    ClusterTheme::CarplayIsland,
];

/// The review circuit's lap (m) and the reference lap's time (s), driven at an even pace.
pub const RACE_LAP_M: f32 = 3200.0;
pub const RACE_REF_S: f32 = 92.418;
/// The fuel at the start of lap 2 and the share of the tank a lap uses.
const RACE_FUEL_LAP2: f32 = 0.83;
const RACE_FUEL_PER_LAP: f32 = 0.07;
/// Packets per lap while the review drives one (about 3 a second, so the lap is logged at every
/// 8 m step by interpolation and a settle takes a fraction of a second of CPU).
const RACE_PACKETS_PER_LAP: u32 = 300;

/// A review state in a race: where it stands on the lap and what the race fields read there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaceState {
    /// On the grid before the start (lap 1, every timer at zero), or on lap 3.
    pub grid: bool,
    /// Share of lap 3 driven (0..1).
    pub lap_x: f32,
    /// Lap 3 against the reference at that point (s; negative is gaining).
    pub delta: f32,
    /// Tyre temperatures in the packet's assumed unit, °F (FL FR RL RR; check C confirms it).
    pub tyre_f: [f32; 4],
    /// Normalised slip ratio and combined slip (1.0 is the grip limit), FL FR RL RR.
    pub slip_ratio: [f32; 4],
    pub combined_slip: [f32; 4],
    /// Race position.
    pub position: u8,
}

/// [`STATES`] in a race, in the same order: the grid (cold tyres, a nearly full tank), cruise on
/// lap 3 gaining on the reference, the limiter just behind it, and the drift on hot rear tyres
/// past the grip limit, losing time.
pub const RACE_STATES: [RaceState; 4] = [
    RaceState {
        grid: true,
        lap_x: 0.0,
        delta: 0.0,
        tyre_f: [77.0, 77.0, 78.0, 78.0],
        slip_ratio: [0.0; 4],
        combined_slip: [0.0; 4],
        position: 6,
    },
    RaceState {
        grid: false,
        lap_x: 0.42,
        delta: -0.31,
        tyre_f: [183.0, 186.0, 192.0, 194.0],
        slip_ratio: [0.02, 0.02, 0.06, 0.06],
        combined_slip: [0.21, 0.24, 0.30, 0.32],
        position: 2,
    },
    RaceState {
        grid: false,
        lap_x: 0.55,
        delta: 0.12,
        tyre_f: [190.0, 192.0, 201.0, 203.0],
        slip_ratio: [0.03, 0.03, 0.38, 0.41],
        combined_slip: [0.12, 0.14, 0.52, 0.55],
        position: 2,
    },
    RaceState {
        grid: false,
        lap_x: 0.71,
        delta: 0.84,
        tyre_f: [203.0, 211.0, 229.0, 236.0],
        slip_ratio: [0.08, 0.11, 1.18, 1.26],
        combined_slip: [0.62, 0.81, 1.36, 1.44],
        position: 3,
    },
];

/// The race fields of `race` on lap `lap` (from 0, as Forza counts) at share `x` of it, the lap
/// timer at `timer` (s), laid over `base`.
fn race_fields(mut t: FH6TelemetryData, race: &RaceState, lap: u16, x: f32, timer: f32) -> FH6TelemetryData {
    [t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr] = race.tyre_f;
    [
        t.tire_slip_ratio_fl,
        t.tire_slip_ratio_fr,
        t.tire_slip_ratio_rl,
        t.tire_slip_ratio_rr,
    ] = race.slip_ratio;
    [
        t.tire_combined_slip_fl,
        t.tire_combined_slip_fr,
        t.tire_combined_slip_rl,
        t.tire_combined_slip_rr,
    ] = race.combined_slip;
    t.race_position = race.position;
    // Rear-driven, as the review car is, so rear wheelspin drives the TC column.
    t.drivetrain_type = REVIEW_DRIVETRAIN;
    if race.grid {
        t.fuel = RACE_FUEL_LAP2 + RACE_FUEL_PER_LAP * 2.0;
        return t;
    }
    let laps_done = f32::from(lap.saturating_sub(1)) + x;
    t.fuel = RACE_FUEL_LAP2 - RACE_FUEL_PER_LAP * laps_done;
    t.lap_number = lap;
    t.current_lap = timer;
    t.current_race_time = 95.0 + RACE_REF_S * laps_done + (timer - RACE_REF_S * x);
    t.distance_traveled = RACE_LAP_M * (f32::from(lap) + x);
    if lap >= 2 {
        t.best_lap = RACE_REF_S;
        t.last_lap = RACE_REF_S;
    } else {
        // Lap 1 was slower, and is lap 2's last and best so far.
        t.best_lap = 95.0;
        t.last_lap = 95.0;
    }
    t
}

impl ReviewState {
    /// The packet for this state in a race (see [`RACE_STATES`]), settled where the state stands
    /// on lap 3 (or on the grid).
    #[must_use]
    pub fn race_telemetry(&self, race: &RaceState) -> FH6TelemetryData {
        let timer = RACE_REF_S * race.lap_x + race.delta;
        race_fields(self.telemetry(), race, 2, race.lap_x, timer)
    }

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
        drivetrain_type: REVIEW_DRIVETRAIN,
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

/// A named stretch of the car-aware revs sequence ([`revs_sequence_frame`]), `start..end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevsPhase {
    /// Short name, used in the export's key.
    pub name: &'static str,
    /// Its first frame.
    pub start: u32,
    /// The frame after its last.
    pub end: u32,
}

/// Frames in the car-aware revs sequence (60 Hz, 3.2 s).
pub const REVS_SEQUENCE_FRAMES: u32 = 192;
/// The holds of the car-aware revs sequence, in order. Each is at least 24 frames, more than the
/// 21 the flash audit needs to see everything above 3 Hz (RL13).
pub const REVS_PHASES: [RevsPhase; 6] = [
    RevsPhase {
        name: "below_shift",
        start: 12,
        end: 36,
    },
    RevsPhase {
        name: "at_shift",
        start: 38,
        end: 62,
    },
    RevsPhase {
        name: "under_limiter",
        start: 64,
        end: 88,
    },
    RevsPhase {
        name: "limiter",
        start: 90,
        end: 120,
    },
    RevsPhase {
        name: "top_gear_past_shift",
        start: 136,
        end: 160,
    },
    RevsPhase {
        name: "top_gear_limiter",
        start: 162,
        end: 192,
    },
];
/// The review car's real limiter: its learned cut (rpm).
pub const REVS_CUT_RPM: f32 = 9000.0;
/// The review car's shift point: the driver's own, the same in every gear (rpm).
pub const REVS_SHIFT_RPM: f32 = 8500.0;
/// The review car's learned top gear.
pub const REVS_TOP_GEAR: u8 = 6;
/// The review car's ordinal, the car the revs rows of the menu name in the review pictures. The
/// logo zone does not follow it: it shows TJX's own logo (`preview-export`'s default).
pub const REVS_CAR_ORDINAL: i32 = 3667;

/// The car of the revs sequence. Its limiter and its six gears are learned; its shift point is
/// the driver's own, so it holds in the top gear too (a learned table has no point there, and the
/// automatic one sits just under the limiter). Simulated: its numbers are not measured in the game.
#[must_use]
pub fn revs_car() -> CarRevs {
    CarRevs {
        car_ordinal: REVS_CAR_ORDINAL,
        overrides: RevOverrides {
            shift_rpm: Some(REVS_SHIFT_RPM),
            ..RevOverrides::default()
        },
        learned: LearnedRevs {
            car_ordinal: REVS_CAR_ORDINAL,
            cut_rpm: REVS_CUT_RPM,
            max_gear_seen: REVS_TOP_GEAR,
            top_gear: REVS_TOP_GEAR,
            revision: 1,
            ..LearnedRevs::default()
        },
    }
}

/// Frame `i` of the car-aware revs sequence, for a car whose packet says `EngineMaxRpm` is
/// `engine_max_rpm` (its real limiter stays [`REVS_CUT_RPM`]). A full-throttle pull in 4th, then
/// the holds of [`REVS_PHASES`]: just below the shift point, just past it, close under
/// the limiter, on the limiter; an upshift into the top gear, and there the same two holds past
/// the shift point and on the limiter. Feed it with [`Driver::with_revs`] and [`revs_car`].
#[must_use]
pub fn revs_sequence_frame(i: u32, engine_max_rpm: f32) -> FH6TelemetryData {
    let i = i.min(REVS_SEQUENCE_FRAMES - 1);
    let even = i.is_multiple_of(2);
    let ramp = |from: f32, to: f32, start: u32, end: u32| {
        let t = ((i as f32 - start as f32) / (end as f32 - start as f32)).clamp(0.0, 1.0);
        from + (to - from) * t * t * (3.0 - 2.0 * t)
    };
    let hold = |rpm: f32| if even { rpm - 30.0 } else { rpm + 30.0 };
    let bounce = if even { 8990.0 } else { 8940.0 };
    let (rpm, gear, mph, throttle, g_long) = match i {
        0..=11 => (ramp(6500.0, 8350.0, 0, 11), 4, ramp(110.0, 126.0, 0, 11), 1.0, 0.5),
        12..=35 => (hold(8400.0), 4, 126.5, 0.9, 0.2),
        36..=37 => (ramp(8430.0, 8590.0, 35, 38), 4, 127.0, 1.0, 0.3),
        38..=61 => (hold(8590.0), 4, 128.0, 0.9, 0.2),
        62..=63 => (ramp(8620.0, 8790.0, 61, 64), 4, 128.5, 1.0, 0.3),
        64..=87 => (hold(8790.0), 4, 129.0, 0.9, 0.2),
        88..=89 => (ramp(8820.0, 8960.0, 87, 90), 4, 129.5, 1.0, 0.3),
        90..=119 => (bounce, 4, 130.0, 1.0, 0.05),
        120..=122 => (ramp(8900.0, 7000.0, 120, 122), REVS_TOP_GEAR, 130.5, 0.25, -0.05),
        123..=135 => (
            ramp(7000.0, 8760.0, 123, 135),
            REVS_TOP_GEAR,
            ramp(131.0, 150.0, 123, 135),
            1.0,
            0.4,
        ),
        136..=159 => (hold(8790.0), REVS_TOP_GEAR, 150.5, 0.9, 0.2),
        160..=161 => (ramp(8820.0, 8960.0, 159, 162), REVS_TOP_GEAR, 151.0, 1.0, 0.3),
        _ => (bounce, REVS_TOP_GEAR, 151.5, 1.0, 0.05),
    };
    revs_packet(i, engine_max_rpm, (rpm, gear, mph, throttle, g_long))
}

/// Frames of the bounce sequence ([`revs_bounce_frame`]) at [`SEQUENCE_DT`]: 3 s.
pub const REVS_BOUNCE_FRAMES: u32 = 180;
/// How often the engine of the bounce sequence drops off its limiter (Hz).
pub const REVS_BOUNCE_HZ: f32 = 8.0;
/// The holds of the bounce sequence.
pub const REVS_BOUNCE_PHASES: [RevsPhase; 5] = [
    RevsPhase {
        name: "bounce_3",
        start: 12,
        end: 42,
    },
    RevsPhase {
        name: "bounce_5",
        start: 42,
        end: 72,
    },
    RevsPhase {
        name: "bounce_8",
        start: 72,
        end: 102,
    },
    RevsPhase {
        name: "falling",
        start: 102,
        end: 138,
    },
    RevsPhase {
        name: "top_gear_bounce_5",
        start: 150,
        end: 180,
    },
];

/// Frame `i` of the bounce sequence, for the same car as [`revs_sequence_frame`]: what a held
/// limiter does not show. In 4th the engine bounces off its limiter eight times a second, by 3%
/// (under the limiter latch, over the shift point), 5% (just over the shift point) and 8% (under
/// the shift point's release); then the revs fall in the same gear, with no upshift; then the top
/// gear bounces by 5%. Nothing but the limiter's one strobing light may flash with the bounce
/// (rev-limiter spec, the note under RL13).
#[must_use]
pub fn revs_bounce_frame(i: u32) -> FH6TelemetryData {
    let i = i.min(REVS_BOUNCE_FRAMES - 1);
    let ramp = |from: f32, to: f32, start: u32, end: u32| {
        let t = ((i as f32 - start as f32) / (end as f32 - start as f32)).clamp(0.0, 1.0);
        from + (to - from) * t * t * (3.0 - 2.0 * t)
    };
    let bounce = |drop: f32| {
        let cut = (i as f32 * SEQUENCE_DT * REVS_BOUNCE_HZ).fract() >= 0.5;
        REVS_CUT_RPM * if cut { 1.0 - drop } else { 0.998 }
    };
    let drive = match i {
        0..=11 => (ramp(7000.0, 8960.0, 0, 11), 4, ramp(118.0, 130.0, 0, 11), 1.0, 0.5),
        12..=41 => (bounce(0.03), 4, 130.0, 1.0, 0.05),
        42..=71 => (bounce(0.05), 4, 130.0, 1.0, 0.05),
        72..=101 => (bounce(0.08), 4, 130.0, 1.0, 0.05),
        102..=137 => (
            ramp(8960.0, 6300.0, 101, 137),
            4,
            ramp(130.0, 124.0, 101, 137),
            0.0,
            -0.2,
        ),
        138..=149 => (
            ramp(6300.0, 8960.0, 138, 149),
            REVS_TOP_GEAR,
            ramp(140.0, 151.0, 138, 149),
            1.0,
            0.4,
        ),
        _ => (bounce(0.05), REVS_TOP_GEAR, 151.5, 1.0, 0.05),
    };
    revs_packet(i, REVS_CUT_RPM, drive)
}

/// Frames of the pull sequence ([`revs_pull_frame`]) at [`SEQUENCE_DT`]: 2.6 s.
pub const REVS_PULL_FRAMES: u32 = 156;
/// The stretches of the pull sequence.
pub const REVS_PULL_PHASES: [RevsPhase; 2] = [
    RevsPhase {
        name: "pull",
        start: 12,
        end: 132,
    },
    RevsPhase {
        name: "at_shift",
        start: 132,
        end: 156,
    },
];

/// Frame `i` of the pull sequence, for the same car as [`revs_sequence_frame`]: first gear at full
/// throttle, from 2,000 rpm past the shift point in two seconds, then held there. The main sequence
/// runs through its revs in a third of a second, too short to show a flash by the second that
/// WCAG 2.3.1 counts over; what moves with the revs (waves, ribbons, wheels) runs its longest here.
#[must_use]
pub fn revs_pull_frame(i: u32) -> FH6TelemetryData {
    let i = i.min(REVS_PULL_FRAMES - 1);
    let [pull, hold] = REVS_PULL_PHASES;
    let drive = if i < pull.start {
        (2000.0, 1, 10.0, 0.3, 0.1)
    } else if i < hold.start {
        let t = (i - pull.start) as f32 / (pull.end - pull.start) as f32;
        (2000.0 + 6590.0 * t, 1, 10.0 + 32.0 * t, 1.0, 0.7)
    } else {
        (if i.is_multiple_of(2) { 8560.0 } else { 8620.0 }, 1, 42.0, 0.9, 0.2)
    };
    revs_packet(i, REVS_CUT_RPM, drive)
}

/// The packet of frame `i` of a revs sequence, at `(rpm, gear, mph, throttle, longitudinal G)`.
fn revs_packet(i: u32, engine_max_rpm: f32, drive: (f32, u8, f32, f32, f32)) -> FH6TelemetryData {
    let (rpm, gear, mph, throttle, g_long) = drive;
    let speed = mph * MPH_TO_MS;
    FH6TelemetryData {
        is_race_on: 1,
        timestamp_ms: i.saturating_mul(16).saturating_add(16),
        engine_max_rpm,
        engine_idle_rpm: IDLE_RPM,
        current_engine_rpm: rpm,
        speed_ms: speed,
        velocity_z: speed,
        acceleration_x: 0.05 * G,
        acceleration_z: g_long * G,
        angular_velocity_y: 0.05 * G / speed,
        power_watts: 310_000.0 * throttle * (rpm / REVS_CUT_RPM),
        boost_psi: 18.0 * throttle - 2.0,
        gear,
        accel: (throttle * 255.0).round() as u8,
        car_ordinal: REVS_CAR_ORDINAL,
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
    /// The driver's limiter style (the frame's `limiter_style`, and its `reduced_flash` flag).
    pub limiter_style: LimiterStyle,
}

/// The one trip of every review: 8.7 miles in 7:52 of driving, 598 hp at most. The overlay's comes
/// from its receive thread ([`fh6_core::trip`]), which a review does not have.
pub const TRIP_SO_FAR: TripTotals = TripTotals {
    car_ordinal: 0,
    distance_m: 14_001.0,
    driving_s: 472.0,
    peak_power_w: 445_930.0,
};

/// What `Signals::trip` reads with `data` in a review: [`TRIP_SO_FAR`] while the car moves, and
/// an empty trip while it stands (the idle state is a car that was just loaded).
#[must_use]
pub fn trip_so_far(data: &FH6TelemetryData) -> TripTotals {
    if data.speed_ms > 0.0 {
        TripTotals {
            car_ordinal: data.car_ordinal,
            ..TRIP_SO_FAR
        }
    } else {
        TripTotals::default()
    }
}

/// Feeds a cluster as the overlay does: smoothed signals and a running clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct Driver {
    smoother: SignalSmoother,
    t: f32,
    revs: CarRevs,
    steer: i8,
}

impl Driver {
    /// A driver at t = 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A driver at t = 0 that feeds a car's revs (car-aware revs: its profile and learned
    /// table), as the overlay does for the car being driven. [`Driver::new`] feeds none (today's
    /// values).
    #[must_use]
    pub fn with_revs(revs: CarRevs) -> Self {
        Self {
            revs,
            ..Self::default()
        }
    }

    /// This driver with the wheel held at `steer` (the packet's own scale, -127 full left to 127
    /// full right) in every packet, for a dash whose parts turn with the wheel. The review states
    /// and sequences steer straight ahead, and at 0 they are fed as they are.
    #[must_use]
    pub fn steering(mut self, steer: i8) -> Self {
        self.steer = steer;
        self
    }

    /// Seconds fed so far.
    #[must_use]
    pub fn t(&self) -> f32 {
        self.t
    }

    /// One `update` with `data`, then advances the clock by `dt`.
    pub fn step(&mut self, cluster: &mut dyn Cluster, data: &FH6TelemetryData, ctx: &DriveContext<'_>, dt: f32) {
        let steered;
        let data = if self.steer == 0 {
            data
        } else {
            steered = FH6TelemetryData {
                steer: self.steer,
                ..data.clone()
            };
            &steered
        };
        let mut signals = self
            .smoother
            .update_with_revs(data, ctx.config, ctx.tokens, &self.revs, dt);
        signals.trip = trip_so_far(data);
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
            limiter_style: ctx.limiter_style,
            reduced_flash: ctx.limiter_style.reduced_flash(),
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
    /// strobe lands on its on-phase for the redline state at the default 30 frames). A dash that
    /// shows the past ([`Cluster::history`]) is driven up to the state before that.
    pub fn settle(
        &mut self,
        cluster: &mut dyn Cluster,
        state: &ReviewState,
        ctx: &DriveContext<'_>,
        frames: u32,
        dt: f32,
    ) {
        self.settle_for(cluster, state, ctx, frames, dt, LIMITER_RPM);
    }

    /// Settles `cluster` on a review state in a race (the `index` of [`STATES`] and
    /// [`RACE_STATES`]): from the grid, lap 2 is driven whole at the reference's even pace (the
    /// dash's reference lap), the line is crossed, lap 3 is driven to the state's point with its
    /// delta growing evenly, and then the state settles as in [`Driver::settle`]. The laps run in
    /// steps of real time, so a hold after the line has run out by the state.
    pub fn settle_race(
        &mut self,
        cluster: &mut dyn Cluster,
        index: usize,
        ctx: &DriveContext<'_>,
        frames: u32,
        dt: f32,
    ) {
        let i = index.min(STATES.len() - 1);
        let (state, race) = (&STATES[i], &RACE_STATES[i]);
        let cruise = STATES[1].telemetry();
        if !race.grid {
            let step = RACE_REF_S / RACE_PACKETS_PER_LAP as f32;
            for k in 0..RACE_PACKETS_PER_LAP {
                let x = k as f32 / RACE_PACKETS_PER_LAP as f32;
                let t = race_fields(cruise.clone(), &RACE_STATES[1], 1, x, RACE_REF_S * x);
                self.step(cluster, &t, ctx, step);
            }
            let n = (RACE_PACKETS_PER_LAP as f32 * race.lap_x).ceil().max(1.0) as u32;
            for k in 0..=n {
                let x = race.lap_x * k as f32 / n as f32;
                let timer = RACE_REF_S * x + race.delta * (k as f32 / n as f32);
                let t = race_fields(cruise.clone(), &RACE_STATES[1], 2, x, timer);
                self.step(cluster, &t, ctx, step);
            }
        }
        let data = state.race_telemetry(race);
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
        if let Some(history) = cluster.history() {
            let stay = (frames.saturating_add(1), dt);
            run_up::drive(state, limiter_rpm, &history, stay, |packet, dt| {
                self.step(cluster, packet, ctx, dt);
            });
            return;
        }
        let data = state.telemetry_for(limiter_rpm);
        for _ in 0..=frames {
            self.step(cluster, &data, ctx, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::text::FontId;
    use fh6_kit::{History, Painter};

    /// A dash that only notes the packets it is fed.
    struct Probe {
        history: Option<History>,
        fed: Vec<FH6TelemetryData>,
    }

    impl Cluster for Probe {
        fn update(&mut self, input: &FrameInput<'_>) {
            self.fed.push(input.telemetry.clone());
        }

        fn draw(&self, _: &mut Painter<'_>, _: &fh6_kit::Layout) {}

        fn history(&self) -> Option<History> {
            self.history
        }
    }

    /// The packets a dash with `history` is fed on its way to a still of `state`.
    fn fed(history: Option<History>, state: &ReviewState, limiter_rpm: f32) -> Vec<FH6TelemetryData> {
        fed_by(Driver::new(), history, state, limiter_rpm)
    }

    /// The same by a driver of the test's own.
    fn fed_by(
        mut driver: Driver,
        history: Option<History>,
        state: &ReviewState,
        limiter_rpm: f32,
    ) -> Vec<FH6TelemetryData> {
        let (config, tokens, logo) = (AppConfig::default(), Tokens::default(), Logo::default());
        let ctx = DriveContext {
            config: &config,
            palette: &Palette::family(&tokens, "liquidGlass"),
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
        let mut probe = Probe {
            history,
            fed: Vec::new(),
        };
        if limiter_rpm == LIMITER_RPM {
            driver.settle(&mut probe, state, &ctx, 30, SEQUENCE_DT);
        } else {
            driver.settle_for(&mut probe, state, &ctx, 30, SEQUENCE_DT, limiter_rpm);
        }
        assert!((driver.t() - probe.fed.len() as f32 * SEQUENCE_DT).abs() < 0.01);
        probe.fed
    }

    #[test]
    fn a_dash_of_the_present_gets_the_state_and_nothing_else() {
        for state in STATES.iter().chain(&HELD_STATES) {
            assert_eq!(fed(None, state, LIMITER_RPM), vec![state.telemetry(); 31]);
            assert_eq!(fed(None, state, 4500.0), vec![state.telemetry_for(4500.0); 31]);
        }
    }

    #[test]
    fn a_driver_that_steers_changes_the_wheel_and_nothing_else() {
        for steer in [-127, -30, 127] {
            let turned = fed_by(Driver::new().steering(steer), None, &STATES[1], LIMITER_RPM);
            let ahead = STATES[1].telemetry();
            assert_eq!(turned, vec![FH6TelemetryData { steer, ..ahead }; 31]);
        }
        let ahead = fed_by(Driver::new().steering(0), None, &STATES[1], LIMITER_RPM);
        assert_eq!(ahead, fed(None, &STATES[1], LIMITER_RPM));
    }

    #[test]
    fn a_dash_that_shows_the_past_is_driven_up_to_the_state() {
        let history = Some(History {
            seconds: 12.0,
            road: None,
        });
        for (state, limiter) in [
            (&STATES[1], LIMITER_RPM),
            (&STATES[2], 4500.0),
            (&STATES[3], LIMITER_RPM),
        ] {
            let packets = fed(history, state, limiter);
            assert_eq!(packets.len(), 720 + 31);
            assert!(packets.iter().any(|p| p.brake > 200) && packets.iter().any(|p| p.accel == 255));
            let last = &packets[750];
            let own = state.telemetry_for(limiter);
            assert_eq!(
                (last.current_engine_rpm, last.speed_ms, last.accel, last.brake),
                (own.current_engine_rpm, own.speed_ms, own.accel, own.brake)
            );
        }
    }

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
    fn the_revs_sequence_holds_each_state_it_names() {
        let (cfg, tokens, revs) = (AppConfig::default(), Tokens::default(), revs_car());
        // The packet's EngineMaxRpm is right, then 8% above the real limiter.
        for engine_max in [REVS_CUT_RPM, 1.08 * REVS_CUT_RPM] {
            let mut smoother = SignalSmoother::new();
            for i in 0..REVS_SEQUENCE_FRAMES {
                let data = revs_sequence_frame(i, engine_max);
                let s = smoother.update_with_revs(&data, &cfg, &tokens, &revs, SEQUENCE_DT);
                let Some(phase) = REVS_PHASES.iter().find(|p| (p.start..p.end).contains(&i)) else {
                    continue;
                };
                let past_shift = s.rpm >= s.shift_rpm;
                let want = match phase.name {
                    "below_shift" => (false, false, false),
                    "at_shift" | "under_limiter" => (true, false, false),
                    "limiter" => (true, true, false),
                    "top_gear_past_shift" => (true, false, true),
                    _ => (true, true, true),
                };
                assert_eq!(
                    (past_shift, s.on_limiter, s.no_shift_cue),
                    want,
                    "{engine_max} frame {i}"
                );
            }
        }
        assert!(REVS_PHASES
            .iter()
            .all(|p| p.end - p.start >= 21 && p.end <= REVS_SEQUENCE_FRAMES));
        assert!(REVS_PHASES.windows(2).all(|w| w[0].end <= w[1].start));
    }

    #[test]
    fn the_pull_sequence_climbs_past_the_shift_point_and_stays_off_the_limiter() {
        let (cfg, tokens, revs) = (AppConfig::default(), Tokens::default(), revs_car());
        let mut smoother = SignalSmoother::new();
        let frames: Vec<_> = (0..REVS_PULL_FRAMES)
            .map(|i| smoother.update_with_revs(&revs_pull_frame(i), &cfg, &tokens, &revs, SEQUENCE_DT))
            .collect();
        let [pull, hold] = REVS_PULL_PHASES;
        assert!(pull.end - pull.start >= 60 && pull.end == hold.start && hold.end == REVS_PULL_FRAMES);
        assert!(frames.iter().all(|s| s.gear == frames[0].gear && !s.on_limiter));
        assert!(frames[pull.start as usize..pull.end as usize]
            .windows(2)
            .all(|w| w[1].rpm > w[0].rpm));
        assert!(frames[pull.start as usize].rpm < 0.25 * REVS_CUT_RPM);
        assert!(frames[hold.start as usize..].iter().all(|s| s.rpm > s.shift_rpm));
    }

    #[test]
    fn the_bounce_sequence_leaves_the_limiter_and_holds_its_look() {
        let (cfg, tokens, revs) = (AppConfig::default(), Tokens::default(), revs_car());
        let mut smoother = SignalSmoother::new();
        let frames: Vec<_> = (0..REVS_BOUNCE_FRAMES)
            .map(|i| smoother.update_with_revs(&revs_bounce_frame(i), &cfg, &tokens, &revs, SEQUENCE_DT))
            .collect();
        let release = tokens.rev_stages.hysteresis_rpm;
        for phase in &REVS_BOUNCE_PHASES {
            let held = &frames[phase.start as usize..phase.end as usize];
            let lowest = held.iter().map(|s| s.rpm).fold(f32::MAX, f32::min);
            if phase.name == "falling" {
                // The same gear from the limiter down past every stage: the look ends inside it.
                assert!(held.iter().all(|s| !s.on_limiter || s.rpm > 8700.0));
                assert!(held[0].limiter_held && !held[held.len() - 1].limiter_held);
                assert_eq!(held[0].gear, held[held.len() - 1].gear);
                assert!(lowest < 6500.0);
                continue;
            }
            let switches = held.windows(2).filter(|w| w[0].on_limiter != w[1].on_limiter).count();
            assert!(
                switches >= 6,
                "{}: the limiter state switches {switches} times",
                phase.name
            );
            assert!(held.iter().all(|s| s.limiter_held), "{}: the look drops", phase.name);
            // 3% and 5% stay over the shift point, 8% falls under its release.
            let shift = held[0].shift_rpm;
            assert_eq!(lowest < shift - release, phase.name == "bounce_8", "{}", phase.name);
            assert_eq!(
                held[0].no_shift_cue,
                phase.name == "top_gear_bounce_5",
                "{}",
                phase.name
            );
        }
        assert!(REVS_BOUNCE_PHASES
            .iter()
            .all(|p| p.end - p.start >= 21 && p.end <= REVS_BOUNCE_FRAMES));
        assert!(REVS_BOUNCE_PHASES.windows(2).all(|w| w[0].end <= w[1].start));
    }

    #[test]
    fn the_review_car_is_rear_driven_on_every_page() {
        for (state, race) in STATES.iter().zip(&RACE_STATES) {
            assert_eq!(state.telemetry().drivetrain_type, REVIEW_DRIVETRAIN);
            assert_eq!(state.race_telemetry(race).drivetrain_type, REVIEW_DRIVETRAIN);
        }
        assert!((0..SEQUENCE_FRAMES).all(|i| sequence_frame(i).drivetrain_type == REVIEW_DRIVETRAIN));
    }

    #[test]
    fn race_states_stand_on_lap_three_after_a_whole_reference_lap() {
        assert_eq!(RACE_STATES.len(), STATES.len());
        let grid = STATES[0].race_telemetry(&RACE_STATES[0]);
        assert_eq!((grid.lap_number, grid.current_lap, grid.best_lap), (0, 0.0, 0.0));
        assert!(grid.race_position > 0 && grid.fuel < 1.0 && grid.fuel > 0.95);
        let cruise = STATES[1].race_telemetry(&RACE_STATES[1]);
        assert_eq!(cruise.lap_number, 2);
        assert_eq!(cruise.best_lap, RACE_REF_S);
        assert!((cruise.current_lap - (RACE_REF_S * 0.42 - 0.31)).abs() < 1e-4);
        assert!((cruise.distance_traveled - RACE_LAP_M * 2.42).abs() < 0.01);
        // The free-roam states carry no race fields.
        let free = STATES[1].telemetry();
        assert_eq!(
            (free.lap_number, free.current_lap, free.fuel, free.tire_temp_fl),
            (0, 0.0, 0.0, 0.0)
        );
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

    #[test]
    fn a_review_shows_one_fixed_trip_once_the_car_moves() {
        for state in &STATES {
            let trip = trip_so_far(&state.telemetry());
            if state.mph > 0.0 {
                assert_eq!(trip, TRIP_SO_FAR, "{}", state.name);
            } else {
                assert_eq!(trip, TripTotals::default(), "{}", state.name);
            }
        }
        // The figures belong together: 8.7 miles in 7:52 is 66 mph, and the power is 598 hp.
        let average = TRIP_SO_FAR.average_ms().expect("more than a second");
        assert!((average * 2.236_936 - 66.35).abs() < 0.05, "{average} m/s");
        assert!((TRIP_SO_FAR.distance_m / 1_609.344 - 8.7).abs() < 0.001);
        assert!((TRIP_SO_FAR.peak_power_w / 745.7 - 598.0).abs() < 0.01);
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
