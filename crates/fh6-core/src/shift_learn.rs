//! Car-aware revs (rev-limiter spec section 5.5, S8 and S9): each car's own limiter and shift
//! points, learned in the UDP thread from full-throttle driving, kept in `data/shift_points.json`,
//! and resolved with the car's profile into the [`CarRevs`] the kit's signal smoother reads.
//!
//! # What the learner reads (AGENTS.md rule 1, the 97% rule)
//! Only fields whose offsets the golden packets cover, and only for what they plainly are:
//! `IsRaceOn`, `TimestampMS`, `EngineMaxRpm` and `EngineIdleRpm` (the build signature only),
//! `CurrentEngineRpm`, `CarOrdinal`, `DrivetrainType`, `Speed`, `Accel`, `Brake` and `Gear`.
//! It never reads `Power`, `Torque`, `Boost`, `Clutch`, the wheel speeds or `NumCylinders`, whose
//! meanings are not settled until the real-game check C (spec 5.6). There is no EV flag: an
//! electric car's "no shift cue" comes from its profile (`NoShiftCue`) or from its single gear
//! being learned as the top gear.
//!
//! # How it learns
//! - **The cut.** A cut event is a plateau at full throttle: `Accel` 255, `Brake` 0, the gear held
//!   for 150 ms, above 3 m/s, at 60% of `EngineMaxRpm` or more, rpm inside a 3% band (150 rpm at
//!   least, for a limiter's bounce) for 300 ms while the car gains under 0.5 m/s² over the last
//!   200 ms. Each gear keeps its highest event; two gears that agree within 1.5% confirm the cut (a
//!   top-speed plateau, where drag stops the car, happens in one gear only, so it never
//!   confirms a cut on its own).
//! - **Gear ratios.** rpm / speed per gear, by a majority vote that locks once 40 samples agree
//!   within 1% (wheelspin is the minority that loses).
//! - **Per-gear shift points**, behind a confidence gate. Acceleration (the change of `Speed`
//!   over `TimestampMS`) at full throttle is kept per gear in 64 rpm bins. Samples where rpm falls
//!   (the cut, or drag winning) are left out. Gear g+1 at rpm
//!   n / step runs at the same road speed as gear g at rpm n (step = ratio g / ratio g+1), so
//!   drag cancels: the best upshift is the highest rpm below the cut where gear g still pulls at
//!   least as hard as gear g+1 would. Every rpm the comparison passes over must hold enough
//!   samples in both gears, or the gear gets no point (and the chain falls back to the limiter).
//!   With no crossing below the cut the point is 0.99 x the cut (Forza's own 99%).
//! - **The top gear.** The highest gear seen, once the car has held a top-speed plateau in it
//!   (1.5 s flat at full throttle, below 90% of the limiter). A higher gear seen later clears it.
//!
//! All state is fixed arrays: [`ShiftLearner::update`] makes no heap allocation. It recomputes
//! its table at most twice a second of packet time and bumps [`LearnedRevs::revision`] only when
//! the table changes. OSD dyno frames never reach it: the dyno publishes straight into the
//! reader, past the receive threads.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::profiles::CarProfile;
use crate::telemetry::FH6TelemetryData;

/// Forward gears the tables hold (the packet's `Gear` 1..=10).
pub const MAX_GEARS: usize = 10;
/// The file the learned tables are kept in, next to `config.json`.
pub const SHIFT_POINTS_FILE_NAME: &str = "shift_points.json";
/// The optional seed file (TJX's captures), read when the main file has no entry for a build.
pub const SHIFT_POINTS_SEED_FILE_NAME: &str = "shift_points.seed.json";
/// The schema version [`ShiftPointsFile`] writes.
pub const SHIFT_POINTS_VERSION: &str = "1.0.0";
/// Builds kept per car: the oldest one goes when a fifth is learned.
pub const MAX_BUILDS_PER_CAR: usize = 4;
/// The fraction of a known limiter used as the shift point when nothing better is known
/// (limiter-only), and for a gear whose learned curves never cross below the cut.
pub const LIMITER_ONLY_PCT: f32 = 0.99;
/// Lowest per-car limiter a profile may set (rpm).
pub const PROFILE_LIMITER_MIN: f32 = 1000.0;
/// Highest per-car limiter a profile may set (rpm).
pub const PROFILE_LIMITER_MAX: f32 = 30_000.0;

/// Where a shift point (the kit's `Signals::shift_rpm`) comes from, in the chain's order
/// from strongest to weakest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ShiftSource {
    /// The car's profile: `ShiftRpmByGear`, `ShiftRpm` or `ShiftPointPct` in `car_profiles.json`.
    Profile,
    /// The global OSD shift point (`ShiftPointPct` in `config.json`) as a fraction of the
    /// car's limiter.
    Manual,
    /// This gear's learned point for this car and build.
    Learned,
    /// 0.99 x a known limiter (the learned cut or the profile's `LimiterRpm`), no per-gear point.
    LimiterOnly,
    /// Today's value: the tokens' shift fraction (0.97) x `EngineMaxRpm`.
    #[default]
    Fallback,
}

impl ShiftSource {
    /// A short name for a row or a log ("Profile", "Manual", "Learned", "Limiter", "Default").
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Profile => "Profile",
            Self::Manual => "Manual",
            Self::Learned => "Learned",
            Self::LimiterOnly => "Limiter",
            Self::Fallback => "Default",
        }
    }
}

/// A car's build as the packet shows it: a tune that changes the engine's limits or the
/// drivetrain learns apart from the stock car (spec 5.5 item 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BuildSignature {
    /// `EngineMaxRpm` rounded to 10.
    pub engine_max_rpm: i32,
    /// `EngineIdleRpm` rounded to 10.
    pub idle_rpm: i32,
    /// `DrivetrainType` (0 FWD, 1 RWD, 2 AWD).
    pub drivetrain: i32,
}

impl BuildSignature {
    /// The signature of the build in `data`.
    #[must_use]
    pub fn of(data: &FH6TelemetryData) -> Self {
        Self {
            engine_max_rpm: round_to_10(data.engine_max_rpm),
            idle_rpm: round_to_10(data.engine_idle_rpm),
            drivetrain: data.drivetrain_type,
        }
    }
}

fn round_to_10(v: f32) -> i32 {
    if v.is_finite() {
        // Packet floats are within MAX_ABS once decoded; the clamp keeps the cast exact anyway.
        ((v / 10.0).round() * 10.0).clamp(-1.0e9, 1.0e9) as i32
    } else {
        0
    }
}

/// What the learner knows about one car and build: Copy, about 70 bytes, carried in every
/// [`crate::TelemetryFrame`]. Zeros mean "not learned".
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LearnedRevs {
    /// The car (0 = none yet).
    pub car_ordinal: i32,
    /// The build.
    pub build: BuildSignature,
    /// The confirmed cut (rpm, to 10), or 0.
    pub cut_rpm: f32,
    /// Shift points by gear (`[g - 1]`, rpm, to 50); 0 where the gear has none.
    pub shift_rpm: [f32; MAX_GEARS],
    /// The highest forward gear seen on this build (0 = none).
    pub max_gear_seen: u8,
    /// The confirmed top gear (0 = unknown).
    pub top_gear: u8,
    /// Bumped each time the table above changes (a saver writes only on a new revision).
    pub revision: u32,
}

impl LearnedRevs {
    /// The learned cut, if confirmed.
    #[must_use]
    pub fn cut(&self) -> Option<f32> {
        (self.cut_rpm.is_finite() && self.cut_rpm >= PROFILE_LIMITER_MIN).then_some(self.cut_rpm)
    }

    /// The learned shift point of forward gear `gear` (1..=10), if any.
    #[must_use]
    pub fn shift_for(&self, gear: u8) -> Option<f32> {
        let i = usize::from(gear).checked_sub(1)?;
        self.shift_rpm.get(i).copied().filter(|s| s.is_finite() && *s > 0.0)
    }

    /// True when `gear` is the confirmed top gear (or above it).
    #[must_use]
    pub fn is_top_gear(&self, gear: u8) -> bool {
        self.top_gear > 0 && gear >= self.top_gear
    }

    /// True when there is something worth keeping: a cut, a top gear or a shift point.
    #[must_use]
    pub fn is_worth_saving(&self) -> bool {
        self.car_ordinal > 0 && (self.cut().is_some() || self.top_gear > 0 || self.shift_rpm.iter().any(|s| *s > 0.0))
    }

    /// The same table, ignoring the revision counter.
    fn same_table(&self, other: &Self) -> bool {
        Self { revision: 0, ..*self } == Self { revision: 0, ..*other }
    }
}

/// The rev overrides of one car's profile, range-checked, in a Copy form the smoother reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RevOverrides {
    /// `LimiterRpm`: the car's real cut (1,000..=30,000 rpm).
    pub limiter_rpm: Option<f32>,
    /// `ShiftRpm`: one shift point for every gear (rpm).
    pub shift_rpm: Option<f32>,
    /// `ShiftPointPct`: this car's shift point as a fraction of its limiter (0.80..=1.00).
    pub shift_point_pct: Option<f32>,
    /// `ShiftRpmByGear`: a point per gear (`[g - 1]`); 0 where the list has none.
    pub shift_rpm_by_gear: [f32; MAX_GEARS],
    /// `GearCount`: the car's forward gears; that gear is the top gear (no shift cue).
    pub gear_count: Option<u8>,
    /// `NoShiftCue`: never show a shift cue on this car (an EV, a single-speed car).
    pub no_shift_cue: bool,
}

impl RevOverrides {
    /// The overrides `profile` sets. A value out of range is dropped (it inherits).
    #[must_use]
    pub fn from_profile(profile: &CarProfile) -> Self {
        let rpm = |v: Option<f32>| v.filter(|v| v.is_finite() && *v > 0.0 && *v <= PROFILE_LIMITER_MAX);
        let mut by_gear = [0.0; MAX_GEARS];
        if let Some(list) = &profile.shift_rpm_by_gear {
            for (slot, v) in by_gear.iter_mut().zip(list) {
                *slot = rpm(Some(*v)).unwrap_or(0.0);
            }
        }
        Self {
            limiter_rpm: profile
                .limiter_rpm
                .filter(|v| v.is_finite() && (PROFILE_LIMITER_MIN..=PROFILE_LIMITER_MAX).contains(v)),
            shift_rpm: rpm(profile.shift_rpm),
            shift_point_pct: profile
                .shift_point_pct
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(crate::config::SHIFT_POINT_MIN, crate::config::SHIFT_POINT_MAX)),
            shift_rpm_by_gear: by_gear,
            gear_count: profile.gear_count.filter(|g| (1..=MAX_GEARS as u8).contains(g)),
            no_shift_cue: profile.no_shift_cue.unwrap_or(false),
        }
    }

    /// The point `ShiftRpmByGear` sets for forward gear `gear`, if any.
    #[must_use]
    pub fn shift_for(&self, gear: u8) -> Option<f32> {
        let i = usize::from(gear).checked_sub(1)?;
        self.shift_rpm_by_gear.get(i).copied().filter(|s| *s > 0.0)
    }
}

/// Everything car-specific the signal smoother needs to place the shift and limiter states:
/// the car's profile overrides and its learned table. `CarRevs::default()` is "nothing known",
/// which gives today's values exactly (every golden stays byte-identical).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CarRevs {
    /// The car these are for (0 = none).
    pub car_ordinal: i32,
    /// The profile's overrides.
    pub overrides: RevOverrides,
    /// The learned table (all zeros when it is for another car).
    pub learned: LearnedRevs,
}

impl CarRevs {
    /// The revs of `car_ordinal`: its profile's overrides (when `profile` is given) and
    /// `learned` when it is this car's table. No allocation.
    #[must_use]
    pub fn resolve(profile: Option<&CarProfile>, learned: &LearnedRevs, car_ordinal: i32) -> Self {
        Self {
            car_ordinal,
            overrides: profile.map(RevOverrides::from_profile).unwrap_or_default(),
            learned: if car_ordinal > 0 && learned.car_ordinal == car_ordinal {
                *learned
            } else {
                LearnedRevs::default()
            },
        }
    }

    /// The car's known limiter: the profile's `LimiterRpm`, else the learned cut. `None` means
    /// the chain uses `EngineMaxRpm`, as today.
    #[must_use]
    pub fn known_limiter(&self) -> Option<f32> {
        self.overrides.limiter_rpm.or_else(|| self.learned.cut())
    }

    /// True when forward gear `gear` is the car's top gear: the profile's `GearCount`, else the
    /// learned top gear.
    #[must_use]
    pub fn is_top_gear(&self, gear: u8) -> bool {
        if gear == 0 {
            return false;
        }
        match self.overrides.gear_count {
            Some(count) => gear >= count,
            None => self.learned.is_top_gear(gear),
        }
    }
}

// --- The learner -----------------------------------------------------------------------------

/// Rpm bins per gear for the acceleration curves.
const BINS: usize = 64;
/// The bins span 0 to this multiple of `EngineMaxRpm`.
const BIN_SPAN: f32 = 1.1;
/// Below this `EngineMaxRpm` the packet carries no engine (menus): nothing is learned.
const MIN_ENGINE_RPM: f32 = 1000.0;
/// The gear must be held this long before its samples count (shift transients excluded).
const GEAR_SETTLE_MS: u32 = 150;
/// Below this speed (m/s) nothing counts.
const MIN_SPEED: f32 = 3.0;
/// Longest gap between packets that still gives a rate (ms); a longer one restarts the rates.
const MAX_GAP_MS: u32 = 200;
/// The table is recomputed at most this often (ms of packet time).
const RECOMPUTE_MS: u32 = 500;
/// Ratio samples that must agree within [`RATIO_TOLERANCE`] to lock a gear's ratio.
const RATIO_LOCK: u16 = 40;
/// Agreement for a ratio sample.
const RATIO_TOLERANCE: f32 = 0.01;
/// Rpm band of a plateau, as a fraction of its peak.
const PLATEAU_SPAN: f32 = 0.03;
/// ... but never narrower than this (rpm): a limiter bounce can be deeper than 3% of a low cut.
const PLATEAU_MIN_SPAN_RPM: f32 = 150.0;
/// A plateau is judged by the mean acceleration over the last this many ms (long enough to
/// average a limiter bounce).
const ACCEL_WINDOW_MS: u32 = 200;
/// Packets the acceleration window can look back over (enough for 200 ms at 120 Hz).
const SPEED_RING: usize = 32;
/// A plateau this long is a cut event.
const PLATEAU_MS: u32 = 300;
/// The windowed acceleration on a plateau must be under this (m/s^2).
const PLATEAU_MAX_ACCEL: f32 = 0.5;
/// A plateau this long in the highest gear seen, well under the limiter, is a top-speed run.
const TOP_SPEED_MS: u32 = 1500;
/// A top-speed plateau sits under this fraction of the limiter.
const TOP_SPEED_MAX_PCT: f32 = 0.9;
/// Two cut events agree within this fraction.
const CUT_AGREE: f32 = 0.015;
/// A cut event sits at or above this fraction of `EngineMaxRpm` (a slow climb low in the rev range
/// is not a cut).
const CUT_MIN_PCT: f32 = 0.6;
/// Samples a bin needs before the comparison may use it.
const MIN_BIN_SAMPLES: u16 = 4;
/// A bin's count is halved when it reaches this, so old driving fades.
const BIN_CAP: u16 = 4096;
/// The comparison steps down from the cut in steps of this many rpm.
const SCAN_STEP_RPM: f32 = 10.0;
/// The comparison gives up below this fraction of the cut.
const SCAN_FLOOR_PCT: f32 = 0.5;
/// Shift points are quantised to this many rpm.
const SHIFT_QUANTUM: f32 = 50.0;

/// One gear's ratio vote and acceleration curve.
#[derive(Debug, Clone, Copy)]
struct GearCurve {
    ratio: f32,
    ratio_score: u16,
    ratio_locked: bool,
    accel_sum: [f32; BINS],
    rpm_sum: [f32; BINS],
    count: [u16; BINS],
}

impl GearCurve {
    const EMPTY: Self = Self {
        ratio: 0.0,
        ratio_score: 0,
        ratio_locked: false,
        accel_sum: [0.0; BINS],
        rpm_sum: [0.0; BINS],
        count: [0; BINS],
    };

    fn vote_ratio(&mut self, r: f32) {
        if self.ratio_locked {
            return;
        }
        if self.ratio_score > 0 && (r - self.ratio).abs() <= RATIO_TOLERANCE * self.ratio {
            // A running mean of the agreeing samples.
            let n = f32::from(self.ratio_score);
            self.ratio = (self.ratio * n + r) / (n + 1.0);
            self.ratio_score += 1;
            self.ratio_locked = self.ratio_score >= RATIO_LOCK;
        } else if self.ratio_score > 0 {
            self.ratio_score -= 1;
        } else {
            self.ratio = r;
            self.ratio_score = 1;
        }
    }

    fn add(&mut self, bin: usize, rpm: f32, accel: f32) {
        let (Some(a), Some(r), Some(c)) = (
            self.accel_sum.get_mut(bin),
            self.rpm_sum.get_mut(bin),
            self.count.get_mut(bin),
        ) else {
            return;
        };
        if *c >= BIN_CAP {
            *a *= 0.5;
            *r *= 0.5;
            *c /= 2;
        }
        *a += accel;
        *r += rpm;
        *c += 1;
    }

    /// The bin's mean (rpm, acceleration), if it holds enough samples.
    fn point(&self, bin: usize) -> Option<(f32, f32)> {
        let c = *self.count.get(bin)?;
        (c >= MIN_BIN_SAMPLES).then(|| {
            let n = f32::from(c);
            (self.rpm_sum[bin] / n, self.accel_sum[bin] / n)
        })
    }
}

/// The plateau being watched at full throttle.
#[derive(Debug, Clone, Copy, Default)]
struct Plateau {
    active: bool,
    start_ms: u32,
    lo: f32,
    hi: f32,
    top_reported: bool,
}

/// Learns each car's cut, top gear and shift points from full-throttle driving. Lives in the
/// UDP thread's receive state; see the module documentation.
#[derive(Debug, Clone)]
pub struct ShiftLearner {
    store: Option<ShiftPointsHandle>,
    out: LearnedRevs,
    bin_width: f32,
    gears: [GearCurve; MAX_GEARS],
    /// The highest cut event (plateau peak) seen in each gear this session, 0 for none.
    plateau_peak: [f32; MAX_GEARS],
    plateau: Plateau,
    last_ms: Option<u32>,
    last_speed: f32,
    last_rpm: f32,
    /// Recent (timestamp, speed) samples of this gear, for the windowed acceleration.
    speeds: [(u32, f32); SPEED_RING],
    speeds_len: usize,
    speeds_next: usize,
    gear: u8,
    gear_since_ms: u32,
    recompute_at_ms: Option<u32>,
    /// The store's forget generation last acted on ([`ShiftPointsHandle::request_forget`]).
    forget_seen: u32,
}

impl Default for ShiftLearner {
    fn default() -> Self {
        Self::new()
    }
}

impl ShiftLearner {
    /// A learner with no stored tables.
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: None,
            out: LearnedRevs::default(),
            bin_width: 1.0,
            gears: [GearCurve::EMPTY; MAX_GEARS],
            plateau_peak: [0.0; MAX_GEARS],
            plateau: Plateau::default(),
            last_ms: None,
            last_speed: 0.0,
            last_rpm: 0.0,
            speeds: [(0, 0.0); SPEED_RING],
            speeds_len: 0,
            speeds_next: 0,
            gear: 0,
            gear_since_ms: 0,
            recompute_at_ms: None,
            forget_seen: 0,
        }
    }

    /// A learner that starts each car and build from its stored table in `store` (read
    /// lock-free on a car or build change only).
    #[must_use]
    pub fn with_store(store: Option<ShiftPointsHandle>) -> Self {
        let forget_seen = store.as_ref().map_or(0, |s| s.forget_request().0);
        Self {
            store,
            forget_seen,
            ..Self::new()
        }
    }

    /// The table as of the last packet.
    #[must_use]
    pub fn learned(&self) -> LearnedRevs {
        self.out
    }

    /// Learns from one packet and returns the current table. No heap allocation.
    pub fn update(&mut self, data: &FH6TelemetryData) -> LearnedRevs {
        self.take_forget_request();
        let max_rpm = data.engine_max_rpm;
        if data.car_ordinal <= 0 || !max_rpm.is_finite() || max_rpm < MIN_ENGINE_RPM {
            // A menu or an unknown car: keep the table, restart the rates.
            self.last_ms = None;
            self.plateau = Plateau::default();
            self.speeds_len = 0;
            return self.out;
        }
        let build = BuildSignature::of(data);
        if data.car_ordinal != self.out.car_ordinal || build != self.out.build {
            self.start_car(data.car_ordinal, build, max_rpm);
        }
        let now = data.timestamp_ms;
        let dt_ms = match self.last_ms {
            Some(last) => now.wrapping_sub(last),
            None => 0,
        };
        let rpm = data.current_engine_rpm;
        let speed = data.speed_ms;
        let racing = data.is_race_on == 1;
        let valid = racing && rpm.is_finite() && speed.is_finite() && rpm >= 0.0;
        if !valid || dt_ms == 0 || dt_ms > MAX_GAP_MS {
            // Race off teaches nothing; a gap or a repeated packet only restarts the rates.
            self.plateau = Plateau::default();
            self.speeds_len = 0;
            self.last_ms = valid.then_some(now);
            self.last_speed = speed;
            self.last_rpm = rpm;
            if !racing {
                self.gear = 0;
            }
            return self.out;
        }
        let dt = dt_ms as f32 / 1000.0;
        // The rate between the two packets.
        let accel = (speed - self.last_speed) / dt;
        let gear = data.gear;
        let forward = (1..=MAX_GEARS as u8).contains(&gear);
        if gear != self.gear {
            self.gear = gear;
            self.gear_since_ms = now;
            self.plateau = Plateau::default();
            // A shift (or a jump) is no part of the new gear's acceleration.
            self.speeds_len = 0;
            if forward && gear > self.out.max_gear_seen {
                self.out.max_gear_seen = gear;
                if self.out.top_gear > 0 && gear > self.out.top_gear {
                    // A gear above the "top" one: that was not the top gear.
                    self.out.top_gear = 0;
                }
            }
        }
        if let Some(slot) = self.speeds.get_mut(self.speeds_next) {
            *slot = (now, speed);
        }
        self.speeds_next = (self.speeds_next + 1) % SPEED_RING;
        self.speeds_len = (self.speeds_len + 1).min(SPEED_RING);
        let settled = now.wrapping_sub(self.gear_since_ms) >= GEAR_SETTLE_MS;
        let moving = speed > MIN_SPEED && self.last_speed > MIN_SPEED;
        let gi = usize::from(gear).wrapping_sub(1);
        if forward && settled && moving && data.brake == 0 {
            if let Some(curve) = self.gears.get_mut(gi) {
                curve.vote_ratio(rpm / speed);
                // At full throttle, placed at the two packets' mean rpm. A falling rpm under full
                // throttle in gear is the cut (or drag winning): not the engine's pull.
                if data.accel == u8::MAX && rpm >= self.last_rpm {
                    let mid = 0.5 * (rpm + self.last_rpm);
                    let bin = (mid / self.bin_width) as usize;
                    if accel.is_finite() && bin < BINS {
                        curve.add(bin, mid, accel);
                    }
                }
            }
        }
        if forward && settled && moving && data.brake == 0 && data.accel == u8::MAX {
            self.watch_plateau(gear, rpm, now, max_rpm);
        } else {
            self.plateau = Plateau::default();
        }
        self.last_ms = Some(now);
        self.last_speed = speed;
        self.last_rpm = rpm;
        if self
            .recompute_at_ms
            .is_none_or(|at| now.wrapping_sub(at) >= RECOMPUTE_MS)
        {
            self.recompute_at_ms = Some(now);
            self.recompute();
        }
        self.out
    }

    /// An OSD "relearn this car" ([`ShiftPointsHandle::request_forget`]): when it names the
    /// current car, everything learned of it is dropped and it learns again from the next
    /// packet. One atomic load per packet; no allocation.
    fn take_forget_request(&mut self) {
        let Some((generation, ordinal)) = self.store.as_ref().map(ShiftPointsHandle::forget_request) else {
            return;
        };
        if generation == self.forget_seen {
            return;
        }
        self.forget_seen = generation;
        if ordinal > 0 && ordinal == self.out.car_ordinal {
            let (build, bin_width, revision) = (self.out.build, self.bin_width, self.out.revision.wrapping_add(1));
            self.reset();
            self.bin_width = bin_width;
            self.out = LearnedRevs {
                car_ordinal: ordinal,
                build,
                revision,
                ..LearnedRevs::default()
            };
        }
    }

    /// Clears everything learned, keeping the store and the forget generation.
    fn reset(&mut self) {
        let store = self.store.take();
        let forget_seen = self.forget_seen;
        *self = Self::new();
        self.store = store;
        self.forget_seen = forget_seen;
    }

    /// Starts a new car or build: everything learned is cleared, then its stored table (if any)
    /// is loaded.
    fn start_car(&mut self, ordinal: i32, build: BuildSignature, max_rpm: f32) {
        let revision = self.out.revision.wrapping_add(1);
        let seeded = self
            .store
            .as_ref()
            .and_then(|s| s.current_ref().learned(ordinal, build));
        self.reset();
        self.bin_width = (max_rpm * BIN_SPAN / BINS as f32).max(1.0);
        self.out = LearnedRevs {
            car_ordinal: ordinal,
            build,
            revision,
            ..seeded.unwrap_or_default()
        };
    }

    fn watch_plateau(&mut self, gear: u8, rpm: f32, now: u32, max_rpm: f32) {
        let accel = self.window_accel(now);
        let p = &mut self.plateau;
        let span = (PLATEAU_SPAN * rpm).max(PLATEAU_MIN_SPAN_RPM);
        if !p.active || rpm > p.lo + span || rpm < p.hi - span {
            *p = Plateau {
                active: true,
                start_ms: now,
                lo: rpm,
                hi: rpm,
                top_reported: false,
            };
            return;
        }
        p.lo = p.lo.min(rpm);
        p.hi = p.hi.max(rpm);
        let held_ms = now.wrapping_sub(p.start_ms);
        if accel.is_none_or(|a| a >= PLATEAU_MAX_ACCEL) {
            return;
        }
        let (peak, top_reported) = (p.hi, p.top_reported);
        if held_ms >= PLATEAU_MS && peak >= CUT_MIN_PCT * max_rpm {
            if let Some(slot) = self.plateau_peak.get_mut(usize::from(gear).wrapping_sub(1)) {
                *slot = slot.max(peak);
            }
        }
        let limiter = self.out.cut().unwrap_or(max_rpm);
        if held_ms >= TOP_SPEED_MS
            && !top_reported
            && gear == self.out.max_gear_seen
            && peak < TOP_SPEED_MAX_PCT * limiter
        {
            self.plateau.top_reported = true;
            self.out.top_gear = gear;
        }
    }

    /// The mean acceleration over the last [`ACCEL_WINDOW_MS`] of this gear (m/s^2): from the
    /// newest sample back to the youngest one at least that old. `None` until the gear has run
    /// that long.
    fn window_accel(&self, now: u32) -> Option<f32> {
        let newest = (self.speeds_next + SPEED_RING - 1) % SPEED_RING;
        let (t1, v1) = *self.speeds.get(newest)?;
        let mut best: Option<(u32, f32)> = None;
        for k in 1..self.speeds_len {
            let (t0, v0) = *self.speeds.get((newest + SPEED_RING - k) % SPEED_RING)?;
            let age = now.wrapping_sub(t0);
            if age >= ACCEL_WINDOW_MS {
                best = Some((t1.wrapping_sub(t0), v1 - v0));
                break;
            }
        }
        let (span_ms, dv) = best?;
        (span_ms > 0).then(|| dv / (span_ms as f32 / 1000.0))
    }

    /// The highest rpm on which the cut events of two different gears agree.
    fn confirmed_cut(&self) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (i, a) in self.plateau_peak.iter().enumerate() {
            for b in self.plateau_peak.iter().skip(i + 1) {
                if *a <= 0.0 || *b <= 0.0 {
                    continue;
                }
                if (a - b).abs() <= CUT_AGREE * a.max(*b) {
                    let mean = 0.5 * (a + b);
                    best = Some(best.map_or(mean, |m: f32| m.max(mean)));
                }
            }
        }
        best
    }

    /// The acceleration of gear `gi` (0-based) at `rpm`, from the two bin means around it.
    fn accel_at(&self, gi: usize, rpm: f32) -> Option<f32> {
        let curve = self.gears.get(gi)?;
        let x = rpm / self.bin_width;
        let mid = x.floor().max(0.0) as usize;
        // The bin holding `rpm` and its neighbour toward `rpm`'s side of the bin's mean.
        let (r0, a0) = curve.point(mid)?;
        // Past the last bin with data (near the cut), the neighbour on the other side extrapolates.
        let below = mid.checked_sub(1).and_then(|b| curve.point(b));
        let above = curve.point(mid + 1);
        let (r1, a1) = if rpm >= r0 { above.or(below)? } else { below.or(above)? };
        if (r1 - r0).abs() < 1.0 {
            return Some(0.5 * (a0 + a1));
        }
        let t = ((rpm - r0) / (r1 - r0)).clamp(-0.5, 1.5);
        Some(a0 + (a1 - a0) * t)
    }

    /// Gear `g`'s (1-based) best upshift rpm, behind the coverage gate.
    fn crossover(&self, g: usize, cut: f32) -> Option<f32> {
        let (lo, hi) = (self.gears.get(g - 1)?, self.gears.get(g)?);
        if !(lo.ratio_locked && hi.ratio_locked) || hi.ratio <= 0.0 {
            return None;
        }
        let step = lo.ratio / hi.ratio;
        if !(1.02..=4.0).contains(&step) {
            return None;
        }
        let top = LIMITER_ONLY_PCT * cut;
        // A gear that never reaches the cut (drag wins first) is compared from its highest rpm.
        let reach = (0..BINS).rev().find_map(|b| lo.point(b)).map_or(top, |(r, _)| r);
        let start = top.min(reach);
        let diff = |n: f32| -> Option<f32> { Some(self.accel_at(g - 1, n)? - self.accel_at(g, n / step)?) };
        let mut n = start;
        let mut d_above = diff(n)?;
        if d_above >= 0.0 {
            // Gear g still pulls harder at the cut: hold it to 99% of the cut.
            return Some(quantise_shift(top, cut));
        }
        let floor = SCAN_FLOOR_PCT * cut;
        while n > floor {
            let below = n - SCAN_STEP_RPM;
            let d = diff(below)?;
            if d >= 0.0 {
                // The crossing lies between `below` (g pulls harder) and `n` (g+1 does).
                let t = d / (d - d_above);
                return Some(quantise_shift(below + t * SCAN_STEP_RPM, cut));
            }
            d_above = d;
            n = below;
        }
        None
    }

    fn recompute(&mut self) {
        let before = self.out;
        if let Some(cut) = self.confirmed_cut() {
            let known = self.out.cut();
            if known.is_some_and(|k| (cut - k).abs() > CUT_AGREE * k) {
                // A retune that kept the signature: the stored points belong to the old engine.
                self.out.shift_rpm = [0.0; MAX_GEARS];
            }
            if known.is_none_or(|k| (cut - k).abs() >= 20.0) {
                self.out.cut_rpm = (cut / 10.0).round() * 10.0;
            }
        }
        if let Some(cut) = self.out.cut() {
            let top = usize::from(self.out.max_gear_seen).min(MAX_GEARS);
            for g in 1..top {
                if let Some(s) = self.crossover(g, cut) {
                    if let Some(slot) = self.out.shift_rpm.get_mut(g - 1) {
                        *slot = s;
                    }
                }
            }
        }
        if !self.out.same_table(&before) {
            self.out.revision = self.out.revision.wrapping_add(1);
        }
    }
}

fn quantise_shift(rpm: f32, cut: f32) -> f32 {
    ((rpm / SHIFT_QUANTUM).round() * SHIFT_QUANTUM).min(cut)
}

// --- The file ----------------------------------------------------------------------------------

/// Why a shift-points file could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ShiftPointsError {
    /// The file could not be read.
    #[error("reading {path}")]
    Read {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: io::Error,
    },
    /// The file is not valid shift-points JSON.
    #[error("parsing {path}")]
    Parse {
        /// The file.
        path: PathBuf,
        /// The JSON error.
        #[source]
        source: serde_json::Error,
    },
}

/// One learned build of one car, as `shift_points.json` keeps it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ShiftPointEntry {
    /// The build.
    pub build: BuildSignature,
    /// The confirmed cut (rpm), 0 when none.
    pub cut_rpm: f32,
    /// Shift points by gear (index 0 = 1st), 0 where a gear has none.
    pub shift_rpm: Vec<f32>,
    /// The highest gear seen.
    pub max_gear_seen: u8,
    /// The confirmed top gear, 0 when unknown.
    pub top_gear: u8,
    /// When this build was last learned (seconds since 1970), for dropping the oldest build.
    pub last_seen: u64,
}

impl ShiftPointEntry {
    fn of(learned: &LearnedRevs, now_secs: u64) -> Self {
        let used = learned.shift_rpm.iter().rposition(|s| *s > 0.0).map_or(0, |i| i + 1);
        Self {
            build: learned.build,
            cut_rpm: learned.cut_rpm,
            shift_rpm: learned.shift_rpm.iter().take(used).copied().collect(),
            max_gear_seen: learned.max_gear_seen,
            top_gear: learned.top_gear,
            last_seen: now_secs,
        }
    }

    /// The entry as a learner table for `ordinal` (values out of range read as not learned).
    #[must_use]
    pub fn to_learned(&self, ordinal: i32) -> LearnedRevs {
        let ok = |v: f32| v.is_finite() && (PROFILE_LIMITER_MIN..=PROFILE_LIMITER_MAX).contains(&v);
        let cut = if ok(self.cut_rpm) { self.cut_rpm } else { 0.0 };
        let mut shift = [0.0; MAX_GEARS];
        for (slot, v) in shift.iter_mut().zip(&self.shift_rpm) {
            *slot = if ok(*v) { *v } else { 0.0 };
        }
        let gear = |g: u8| if usize::from(g) <= MAX_GEARS { g } else { 0 };
        LearnedRevs {
            car_ordinal: ordinal,
            build: self.build,
            cut_rpm: cut,
            shift_rpm: shift,
            max_gear_seen: gear(self.max_gear_seen),
            top_gear: gear(self.top_gear),
            revision: 0,
        }
    }
}

/// The whole `shift_points.json`: learned builds by car ordinal (at most
/// [`MAX_BUILDS_PER_CAR`] each). UTF-8 without a BOM, written atomically.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ShiftPointsFile {
    /// Schema version ([`SHIFT_POINTS_VERSION`]).
    pub version: String,
    /// Builds by car ordinal (keys are written as text).
    pub cars: BTreeMap<i32, Vec<ShiftPointEntry>>,
}

impl Default for ShiftPointsFile {
    fn default() -> Self {
        Self {
            version: SHIFT_POINTS_VERSION.to_string(),
            cars: BTreeMap::new(),
        }
    }
}

impl ShiftPointsFile {
    /// Parses shift-points JSON (a leading BOM is ignored).
    ///
    /// # Errors
    /// The JSON error if the text is not a shift-points object.
    pub fn from_json_str(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(text))
    }

    /// Reads and parses a file.
    ///
    /// # Errors
    /// [`ShiftPointsError::Read`] or [`ShiftPointsError::Parse`].
    pub fn try_load(path: &Path) -> Result<Self, ShiftPointsError> {
        let text = fs::read_to_string(path).map_err(|source| ShiftPointsError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&text).map_err(|source| ShiftPointsError::Parse {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Loads `path`, then adds each build of the optional seed file that `path` lacks. A
    /// missing file is empty. `Err` only when `path` exists and does not parse: then the
    /// caller must not overwrite it.
    ///
    /// # Errors
    /// [`ShiftPointsError`] for a file that exists and cannot be read or parsed.
    pub fn load_with_seed(path: &Path, seed: Option<&Path>) -> Result<Self, ShiftPointsError> {
        let mut file = match Self::try_load(path) {
            Ok(f) => f,
            Err(ShiftPointsError::Read { source, .. }) if source.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(err) => return Err(err),
        };
        if let Some(seed) = seed {
            match Self::try_load(seed) {
                Ok(seed) => file.merge_missing(seed),
                Err(ShiftPointsError::Read { source, .. }) if source.kind() == io::ErrorKind::NotFound => {}
                Err(err) => tracing::warn!(error = %err, "shift-point seed not loaded"),
            }
        }
        Ok(file)
    }

    /// Adds every build of `other` this file lacks.
    pub fn merge_missing(&mut self, other: Self) {
        for (ordinal, builds) in other.cars {
            if ordinal <= 0 {
                continue;
            }
            let mine = self.cars.entry(ordinal).or_default();
            for b in builds {
                if !mine.iter().any(|m| m.build == b.build) && mine.len() < MAX_BUILDS_PER_CAR {
                    mine.push(b);
                }
            }
        }
    }

    /// Writes the file atomically, UTF-8 without a BOM.
    ///
    /// # Errors
    /// The I/O error if it cannot be written.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        crate::atomic_file::write_atomically(path, json.as_bytes())
    }

    /// The stored build of `ordinal`, if any.
    #[must_use]
    pub fn get(&self, ordinal: i32, build: BuildSignature) -> Option<&ShiftPointEntry> {
        self.cars.get(&ordinal)?.iter().find(|e| e.build == build)
    }

    /// The stored table of `ordinal` and `build` as the learner holds it. No allocation.
    #[must_use]
    pub fn learned(&self, ordinal: i32, build: BuildSignature) -> Option<LearnedRevs> {
        self.get(ordinal, build).map(|e| e.to_learned(ordinal))
    }

    /// Stores `learned` (its car and build); the oldest build goes past
    /// [`MAX_BUILDS_PER_CAR`]. Returns false (and changes nothing) for a table not worth saving.
    pub fn upsert(&mut self, learned: &LearnedRevs, now_secs: u64) -> bool {
        if !learned.is_worth_saving() {
            return false;
        }
        let entry = ShiftPointEntry::of(learned, now_secs);
        let builds = self.cars.entry(learned.car_ordinal).or_default();
        if let Some(slot) = builds.iter_mut().find(|e| e.build == entry.build) {
            *slot = entry;
        } else {
            builds.push(entry);
            while builds.len() > MAX_BUILDS_PER_CAR {
                let oldest = builds
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| e.last_seen)
                    .map_or(0, |(i, _)| i);
                builds.remove(oldest);
            }
        }
        true
    }

    /// Forgets everything learned for `ordinal` (an OSD "relearn this car"). Returns whether
    /// there was anything.
    pub fn forget(&mut self, ordinal: i32) -> bool {
        self.cars.remove(&ordinal).is_some()
    }
}

/// Shared, lock-free handle to the stored tables: the saver publishes, the learner reads. It
/// also carries the OSD's "relearn this car" ([`Self::request_forget`]) to the learner and the
/// saver.
#[derive(Clone, Debug, Default)]
pub struct ShiftPointsHandle {
    live: Arc<arc_swap::ArcSwap<ShiftPointsFile>>,
    forget: Arc<ForgetRequest>,
}

/// The latest "relearn this car": the car, and a generation bumped by each request.
#[derive(Debug, Default)]
struct ForgetRequest {
    generation: AtomicU32,
    ordinal: AtomicI32,
}

impl ShiftPointsHandle {
    /// A handle holding `file`.
    #[must_use]
    pub fn new(file: ShiftPointsFile) -> Self {
        Self {
            live: Arc::new(arc_swap::ArcSwap::from_pointee(file)),
            forget: Arc::default(),
        }
    }

    /// The tables as of now.
    #[must_use]
    pub fn current(&self) -> Arc<ShiftPointsFile> {
        self.live.load_full()
    }

    /// A short-lived view without touching the reference count (no allocation).
    fn current_ref(&self) -> arc_swap::Guard<Arc<ShiftPointsFile>> {
        self.live.load()
    }

    /// Replaces the tables.
    pub fn publish(&self, file: ShiftPointsFile) {
        self.live.store(Arc::new(file));
    }

    /// Asks for everything learned of `ordinal` to be forgotten (an OSD "relearn this car"):
    /// the learner drops what it holds of that car on its next packet, and the saver removes it
    /// from the file ([`ShiftPointsFile::forget`]). Lock-free; any thread.
    pub fn request_forget(&self, ordinal: i32) {
        self.forget.ordinal.store(ordinal, Ordering::Release);
        self.forget.generation.fetch_add(1, Ordering::AcqRel);
    }

    /// The latest forget request: its generation (0 = none yet) and its car.
    #[must_use]
    pub fn forget_request(&self) -> (u32, i32) {
        let generation = self.forget.generation.load(Ordering::Acquire);
        (generation, self.forget.ordinal.load(Ordering::Acquire))
    }
}

/// The shift-points file that belongs to a config file (same folder).
#[must_use]
pub fn shift_points_path_for(config_path: &Path) -> PathBuf {
    config_path.parent().map_or_else(
        || PathBuf::from(SHIFT_POINTS_FILE_NAME),
        |d| d.join(SHIFT_POINTS_FILE_NAME),
    )
}

/// The seed file that belongs to a config file (same folder).
#[must_use]
pub fn shift_points_seed_path_for(config_path: &Path) -> PathBuf {
    config_path.parent().map_or_else(
        || PathBuf::from(SHIFT_POINTS_SEED_FILE_NAME),
        |d| d.join(SHIFT_POINTS_SEED_FILE_NAME),
    )
}
