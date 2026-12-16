//! A small engine and gearbox model that sends packets the way the game would, for the
//! car-aware revs tests ([`crate::shift_learn`], rev-limiter spec 5.5 item 8), the `mock-udp`
//! scenarios and the dash gates. Nothing in the overlay runs it.
//!
//! The model: torque from a piecewise-linear curve, no wheelspin (rpm = speed x the gear's rpm
//! per m/s), aerodynamic drag and rolling resistance, and a fuel cut that drops the drive at the
//! cut and restores it 100 rpm below (the limiter bounce). The six cars of the spec are
//! [`SimCar::ALL`]; [`SimCar::analytic_shift`] gives each gear's exact best upshift for the
//! model, which the learner's points are tested against.
//!
//! These cars are synthetic. Their numbers are shaped after the spec's per-car findings
//! (5.2) to cover the range (a 3,400 rpm diesel to a 16,000 rpm motor), not measured from FH6.
use std::f32::consts::PI;

use crate::telemetry::FH6TelemetryData;

/// Torque curve points per car.
pub const CURVE_POINTS: usize = 8;
/// Gears per car at most.
pub const SIM_GEARS: usize = 10;

/// Drivetrain efficiency from crank to wheel.
const EFFICIENCY: f32 = 0.9;
/// The drive comes back this far under the cut.
const BOUNCE_RPM: f32 = 100.0;
/// Engine braking on the cut, as a fraction of peak torque.
const CUT_DRAG: f32 = 0.15;

/// One synthetic car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimCar {
    /// Short name (the spec's test-car names).
    pub name: &'static str,
    /// The ordinal the packets carry.
    pub ordinal: i32,
    /// What the packet sends as `EngineMaxRpm`.
    pub engine_max_rpm: f32,
    /// `EngineIdleRpm`.
    pub idle_rpm: f32,
    /// Where the engine really cuts (may be under `engine_max_rpm`).
    pub cut_rpm: f32,
    /// Peak engine torque (N m).
    pub peak_torque_nm: f32,
    /// (rpm / cut, torque / peak) points, rising in rpm.
    pub curve: [(f32, f32); CURVE_POINTS],
    /// Gear ratios (first `gears` used).
    pub ratios: [f32; SIM_GEARS],
    /// Forward gears.
    pub gears: u8,
    /// Final drive.
    pub final_drive: f32,
    /// Wheel radius (m).
    pub wheel_radius_m: f32,
    /// Mass (kg).
    pub mass_kg: f32,
    /// Drag force per (m/s)^2 (N).
    pub drag: f32,
    /// Rolling resistance (N).
    pub rolling_n: f32,
    /// `DrivetrainType`.
    pub drivetrain: i32,
}

impl SimCar {
    /// A naturally aspirated screamer, power still rising at the cut (after the 992 GT3 RS:
    /// 9,000 rpm).
    pub const NA_SCREAMER: Self = Self {
        name: "na_screamer",
        ordinal: 3781,
        engine_max_rpm: 9000.0,
        idle_rpm: 1000.0,
        cut_rpm: 9000.0,
        peak_torque_nm: 465.0,
        curve: [
            (0.0, 0.5),
            (0.2, 0.62),
            (0.4, 0.8),
            (0.6, 0.92),
            (0.75, 1.0),
            (0.85, 0.99),
            (0.95, 0.95),
            (1.0, 0.93),
        ],
        ratios: [3.75, 2.38, 1.72, 1.34, 1.11, 0.96, 0.84, 0.0, 0.0, 0.0],
        gears: 7,
        final_drive: 3.97,
        wheel_radius_m: 0.34,
        mass_kg: 1450.0,
        drag: 0.62,
        rolling_n: 180.0,
        drivetrain: 1,
    };

    /// A turbo with a flat torque plateau and power peaking well under the cut (after the
    /// M4 CS: 7,200 rpm).
    pub const TURBO_PLATEAU: Self = Self {
        name: "turbo_plateau",
        ordinal: 4122,
        engine_max_rpm: 7200.0,
        idle_rpm: 800.0,
        cut_rpm: 7200.0,
        peak_torque_nm: 650.0,
        curve: [
            (0.0, 0.45),
            (0.15, 0.6),
            (0.38, 1.0),
            (0.7, 1.0),
            (0.8, 0.9),
            (0.87, 0.82),
            (0.94, 0.7),
            (1.0, 0.6),
        ],
        ratios: [5.0, 3.2, 2.14, 1.72, 1.31, 1.0, 0.82, 0.64, 0.0, 0.0],
        gears: 8,
        final_drive: 3.15,
        wheel_radius_m: 0.35,
        mass_kg: 1700.0,
        drag: 0.55,
        rolling_n: 200.0,
        drivetrain: 2,
    };

    /// A governed diesel (after the F-450: 475 hp at 2,800, cut about 3,400).
    pub const DIESEL_GOVERNED: Self = Self {
        name: "diesel_governed",
        ordinal: 3476,
        engine_max_rpm: 3500.0,
        idle_rpm: 700.0,
        cut_rpm: 3400.0,
        peak_torque_nm: 1400.0,
        curve: [
            (0.0, 0.5),
            (0.25, 0.75),
            (0.45, 1.0),
            (0.65, 1.0),
            (0.8, 0.88),
            (0.88, 0.7),
            (0.95, 0.42),
            (1.0, 0.2),
        ],
        ratios: [4.7, 2.99, 2.15, 1.77, 1.52, 1.28, 1.0, 0.85, 0.69, 0.64],
        gears: 10,
        final_drive: 3.73,
        wheel_radius_m: 0.43,
        mass_kg: 4500.0,
        drag: 1.4,
        rolling_n: 600.0,
        drivetrain: 2,
    };

    /// A hybrid that revs to 11,000 with power peaking at 9,000 (after the AMG ONE).
    pub const HYBRID_11K: Self = Self {
        name: "hybrid_11k",
        ordinal: 3650,
        engine_max_rpm: 11000.0,
        idle_rpm: 1200.0,
        cut_rpm: 11000.0,
        peak_torque_nm: 560.0,
        curve: [
            (0.0, 0.6),
            (0.3, 0.8),
            (0.5, 0.95),
            (0.65, 1.0),
            (0.75, 0.98),
            (0.82, 0.92),
            (0.92, 0.72),
            (1.0, 0.58),
        ],
        ratios: [3.2, 2.35, 1.85, 1.5, 1.24, 1.05, 0.9, 0.0, 0.0, 0.0],
        gears: 7,
        final_drive: 4.2,
        wheel_radius_m: 0.35,
        mass_kg: 1700.0,
        drag: 0.6,
        rolling_n: 200.0,
        drivetrain: 2,
    };

    /// A single-speed electric car (after the Nevera). What FH6 sends for an EV is not known
    /// until check C; here `EngineMaxRpm` is the motor's limit and top speed is drag-limited.
    pub const EV_SINGLE: Self = Self {
        name: "ev_single",
        ordinal: 3625,
        engine_max_rpm: 16000.0,
        idle_rpm: 0.0,
        cut_rpm: 16000.0,
        peak_torque_nm: 1100.0,
        curve: [
            (0.0, 1.0),
            (0.2, 1.0),
            (0.35, 1.0),
            (0.5, 0.78),
            (0.65, 0.6),
            (0.8, 0.49),
            (0.9, 0.43),
            (1.0, 0.39),
        ],
        ratios: [8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        gears: 1,
        final_drive: 1.0,
        wheel_radius_m: 0.36,
        mass_kg: 2300.0,
        drag: 2.6,
        rolling_n: 250.0,
        drivetrain: 2,
    };

    /// A car whose real cut (7,400) sits under the `EngineMaxRpm` it sends (8,000), as the
    /// spec fears FH6 may do (5.3 item 2).
    pub const DISPLAY_GAP: Self = Self {
        name: "display_gap",
        ordinal: 1001,
        engine_max_rpm: 8000.0,
        idle_rpm: 900.0,
        cut_rpm: 7400.0,
        peak_torque_nm: 420.0,
        curve: [
            (0.0, 0.5),
            (0.2, 0.65),
            (0.4, 0.85),
            (0.6, 1.0),
            (0.75, 0.98),
            (0.85, 0.88),
            (0.95, 0.75),
            (1.0, 0.7),
        ],
        ratios: [3.6, 2.2, 1.55, 1.2, 0.98, 0.8, 0.0, 0.0, 0.0, 0.0],
        gears: 6,
        final_drive: 3.9,
        wheel_radius_m: 0.33,
        mass_kg: 1400.0,
        drag: 0.5,
        rolling_n: 170.0,
        drivetrain: 1,
    };

    /// The six cars of spec 5.5 item 8.
    pub const ALL: [Self; 6] = [
        Self::NA_SCREAMER,
        Self::TURBO_PLATEAU,
        Self::DIESEL_GOVERNED,
        Self::HYBRID_11K,
        Self::EV_SINGLE,
        Self::DISPLAY_GAP,
    ];

    /// The car by its name in [`SimCar::ALL`].
    #[must_use]
    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name == name)
    }

    /// The same car retuned: the cut and `EngineMaxRpm` moved by `rpm` (a new build).
    #[must_use]
    pub fn retuned(self, rpm: f32) -> Self {
        Self {
            engine_max_rpm: self.engine_max_rpm + rpm,
            cut_rpm: self.cut_rpm + rpm,
            ..self
        }
    }

    /// Engine rpm per m/s in forward gear `gear` (1-based); 0 for a gear the car lacks.
    #[must_use]
    pub fn rpm_per_ms(&self, gear: u8) -> f32 {
        let Some(ratio) = usize::from(gear)
            .checked_sub(1)
            .filter(|_| gear <= self.gears)
            .and_then(|i| self.ratios.get(i))
        else {
            return 0.0;
        };
        ratio * self.final_drive * 60.0 / (2.0 * PI * self.wheel_radius_m)
    }

    /// Engine torque on power at `rpm` (N m).
    #[must_use]
    pub fn torque(&self, rpm: f32) -> f32 {
        let x = rpm / self.cut_rpm.max(1.0);
        let pts = &self.curve;
        let first = pts[0];
        if x <= first.0 {
            return first.1 * self.peak_torque_nm;
        }
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if x <= b.0 {
                let t = (x - a.0) / (b.0 - a.0).max(1e-6);
                return (a.1 + (b.1 - a.1) * t) * self.peak_torque_nm;
            }
        }
        pts[CURVE_POINTS - 1].1 * self.peak_torque_nm
    }

    /// Acceleration on full power in `gear` at `speed` (m/s^2), ignoring the cut.
    #[must_use]
    pub fn accel(&self, gear: u8, speed: f32) -> f32 {
        let k = self.rpm_per_ms(gear);
        let rpm = (speed * k).max(self.idle_rpm);
        let wheel = self.torque(rpm) * k * 2.0 * PI / 60.0 * EFFICIENCY;
        (wheel - self.resistance(speed)) / self.mass_kg
    }

    fn resistance(&self, speed: f32) -> f32 {
        self.drag * speed * speed + if speed > 0.1 { self.rolling_n } else { 0.0 }
    }

    /// The model's best upshift from `gear` (rpm in `gear`): the highest rpm at or under 99% of
    /// the cut where `gear` pulls at least as hard as the next gear at the same speed. `None`
    /// for the top gear.
    #[must_use]
    pub fn analytic_shift(&self, gear: u8) -> Option<f32> {
        if gear == 0 || gear >= self.gears {
            return None;
        }
        let k = self.rpm_per_ms(gear);
        let top = 0.99 * self.cut_rpm;
        let d = |n: f32| self.accel(gear, n / k) - self.accel(gear + 1, n / k);
        if d(top) >= 0.0 {
            return Some(top);
        }
        let mut n = top;
        while n > 0.3 * self.cut_rpm {
            n -= 1.0;
            if d(n) >= 0.0 {
                return Some(n);
            }
        }
        None
    }
}

/// What a [`SimDrive`] does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimScript {
    /// Every gear from 35% of the cut to the cut at full throttle, holding the limiter 0.6 s
    /// (a top-speed plateau 3 s), `repeats` times: the coverage the per-gear points need.
    Sweeps {
        /// Passes through the gears.
        repeats: u8,
    },
    /// One pull from rest: full throttle, up a gear after 0.9 s on the limiter (or 1 s of no
    /// gain), then a top-speed run in the top gear.
    Pull,
    /// Cruising at part throttle, nothing to learn.
    Cruise,
}

/// Drives a [`SimCar`] and emits a packet per step.
#[derive(Debug, Clone)]
pub struct SimDrive {
    car: SimCar,
    script: SimScript,
    race_on: bool,
    t_ms: f32,
    speed: f32,
    gear: u8,
    cutting: bool,
    throttle: u8,
    repeat: u8,
    phase_ms: f32,
    gear_ms: f32,
    lift_ms: f32,
    done: bool,
}

impl SimDrive {
    /// A drive of `car` along `script`, racing.
    #[must_use]
    pub fn new(car: SimCar, script: SimScript) -> Self {
        let mut d = Self {
            car,
            script,
            race_on: true,
            t_ms: 0.0,
            speed: 0.0,
            gear: 1,
            cutting: false,
            throttle: 255,
            repeat: 0,
            phase_ms: 0.0,
            gear_ms: 0.0,
            lift_ms: 0.0,
            done: false,
        };
        d.start_gear(1);
        d
    }

    /// The same drive with `IsRaceOn` 0 on every packet.
    #[must_use]
    pub fn race_off(mut self) -> Self {
        self.race_on = false;
        self
    }

    /// The car.
    #[must_use]
    pub fn car(&self) -> &SimCar {
        &self.car
    }

    /// True once the script has ended.
    #[must_use]
    pub fn done(&self) -> bool {
        self.done
    }

    fn start_gear(&mut self, gear: u8) {
        self.gear = gear;
        self.phase_ms = 0.0;
        self.gear_ms = 0.0;
        self.cutting = false;
        match self.script {
            SimScript::Sweeps { .. } => {
                let k = self.car.rpm_per_ms(gear).max(1.0);
                self.speed = (0.35 * self.car.cut_rpm / k).max(4.0);
            }
            SimScript::Pull => {
                if gear == 1 {
                    self.speed = 3.5;
                }
                self.lift_ms = if gear > 1 { 150.0 } else { 0.0 };
            }
            SimScript::Cruise => {
                self.gear = self.car.gears.min(3);
                self.speed = 22.0;
            }
        }
    }

    /// The next packet, `dt` seconds after the last; `None` once the script is done.
    pub fn step(&mut self, dt: f32) -> Option<FH6TelemetryData> {
        if self.done {
            return None;
        }
        let dt = dt.clamp(0.001, 0.1);
        let car = self.car;
        let k = car.rpm_per_ms(self.gear);
        let rpm = (self.speed * k).max(car.idle_rpm);
        // The fuel cut and its bounce.
        if rpm >= car.cut_rpm {
            self.cutting = true;
        } else if rpm < car.cut_rpm - BOUNCE_RPM {
            self.cutting = false;
        }
        let lifting = self.lift_ms > 0.0;
        self.throttle = match self.script {
            SimScript::Cruise => 90,
            _ if lifting => 0,
            _ => 255,
        };
        let drive = if self.cutting || lifting {
            -CUT_DRAG * car.peak_torque_nm
        } else {
            car.torque(rpm) * f32::from(self.throttle) / 255.0
        };
        let wheel = drive * k * 2.0 * PI / 60.0 * EFFICIENCY;
        let accel = (wheel - car.resistance(self.speed)) / car.mass_kg;
        let accel = match self.script {
            SimScript::Cruise => 0.0,
            _ => accel,
        };
        self.speed = (self.speed + accel * dt).max(0.0);
        self.t_ms += dt * 1000.0;
        self.lift_ms = (self.lift_ms - dt * 1000.0).max(0.0);
        let rpm = (self.speed * k).max(car.idle_rpm);
        let packet = FH6TelemetryData {
            is_race_on: i32::from(self.race_on),
            timestamp_ms: self.t_ms as u32,
            engine_max_rpm: car.engine_max_rpm,
            engine_idle_rpm: car.idle_rpm,
            current_engine_rpm: rpm,
            acceleration_z: accel,
            velocity_z: self.speed,
            car_ordinal: car.ordinal,
            drivetrain_type: car.drivetrain,
            speed_ms: self.speed,
            power_watts: (drive * rpm * 2.0 * PI / 60.0).max(0.0),
            accel: self.throttle,
            gear: self.gear,
            ..FH6TelemetryData::default()
        };
        self.advance(rpm, accel, dt);
        Some(packet)
    }

    fn advance(&mut self, rpm: f32, accel: f32, dt: f32) {
        let on_cut = rpm >= self.car.cut_rpm - 2.0 * BOUNCE_RPM;
        let flat = accel.abs() < 0.05;
        if on_cut || flat {
            self.phase_ms += dt * 1000.0;
        } else {
            self.phase_ms = 0.0;
        }
        self.gear_ms += dt * 1000.0;
        let top = self.gear >= self.car.gears;
        match self.script {
            SimScript::Sweeps { repeats } => {
                let ended =
                    (on_cut && self.phase_ms >= 600.0) || (flat && self.phase_ms >= 3000.0) || self.gear_ms >= 60_000.0;
                if ended {
                    if top {
                        self.repeat += 1;
                        if self.repeat >= repeats {
                            self.done = true;
                        } else {
                            self.start_gear(1);
                        }
                    } else {
                        self.start_gear(self.gear + 1);
                    }
                }
            }
            SimScript::Pull => {
                if !top && ((on_cut && self.phase_ms >= 900.0) || (flat && self.phase_ms >= 1000.0)) {
                    self.start_gear(self.gear + 1);
                } else if (top && !on_cut && flat && self.phase_ms >= 3000.0) || self.t_ms > 120_000.0 {
                    self.done = true;
                }
            }
            SimScript::Cruise => {
                if self.t_ms > 5_000.0 {
                    self.done = true;
                }
            }
        }
    }
}
