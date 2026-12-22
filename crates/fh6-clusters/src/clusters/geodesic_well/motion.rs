//! What moves on the dash, worked out once a frame: where the well sits, how much of the rim is
//! lit, how the sheet passes under the ball, where the car has been, and whether the sheet is
//! torn.
//!
//! No painter, no clock of its own (every step takes the frame's `dt`) and no allocation. Each
//! mechanism has one value per frame, and whatever belongs to it reads that value. The rows of
//! the motion plan are in the dash's `SKILLS.md`.
use super::field::{cell_metres, Course, Floor, Well};
use crate::common::adas_road::curvature;
use crate::common::gball::felt_force;
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::cluster::MIN_LIMITER_RPM;
use fh6_kit::math::smoothstep;
use fh6_kit::{vec2, Easing, LimiterStyle, Signals, Spring, SpringSpec, Strobe, StrobeClock, Tokens, Vec2};

/// A frame at least this long (s) is a stall or a resume: everything takes its place at once.
const SNAP_DT: f32 = 0.09;
/// The raw force changing by more than this between two packets (g) is an impact, not a corner.
const IMPACT_G: f32 = 3.0;
/// After an impact the well keeps its place this long (s).
const IMPACT_HOLD_S: f32 = 0.2;
/// A lamp that goes out keeps a share of its light that falls with this time constant (s), as
/// the shared shift lights do.
const LAMP_TAU: f32 = 0.025;
/// Below this a fading lamp is out.
const LAMP_OUT: f32 = 1e-4;
/// The jewel keeps this share of its light in the dark half of the strobe, so a still frame of
/// the limiter does not look like an unlit jewel.
const JEWEL_DARK: f32 = 0.2;
/// The road ahead keeps this frame's turn for this many seconds of travel, then runs straight on.
const AHEAD_S: f32 = 1.5;
/// It never leaves the car's nose by more than this (radians, 80 degrees): nobody can say more
/// of a corner than that.
const MOST_TURN: f32 = 1.4;
/// Its length against the sheet's reach: enough to pass the horizon, or the side of the view.
const ROAD_REACH: f32 = 2.0;
/// Points of the trail, one every [`TRAIL_STEP`]: 1.1 s of travel.
const TRAIL_POINTS: usize = 22;
/// See [`TRAIL_POINTS`].
const TRAIL_STEP: f32 = 0.05;
/// The road ahead and the trail come in between these speeds (m/s).
const ROLLING: [f32; 2] = [1.0, 4.0];
/// Under this speed (m/s) the drift angle means nothing.
const DRIFT_SPEED: f32 = 5.0;
/// Nothing on wheels is faster than this (m/s); it bounds what a bad packet can do.
const TOP_SPEED: f32 = 200.0;
/// A tyre's combined slip that tears the sheet, and the slip at which the tear heals.
const TEAR_SLIP: [f32; 2] = [1.0, 0.9];
/// The slip past [`TEAR_SLIP`] that opens the tear to its full length.
const TEAR_SLIP_RANGE: f32 = 0.6;
/// The same two for the drift angle (degrees), read only while the packet has no tyre slip.
const TEAR_DRIFT: [f32; 2] = [6.0, 5.0];
/// See [`TEAR_SLIP_RANGE`].
const TEAR_DRIFT_RANGE: f32 = 29.0;
/// The shortest tear, as a share of the longest.
const TEAR_LEAST: f32 = 0.45;
/// A tear open less than this has healed, and the next one may open on the other side.
const TEAR_SHUT: f32 = 0.04;
/// The felt side force (g) that says which side slides.
const TEAR_SIDE_G: f32 = 0.15;
/// Start-up: the sheet is laid outward from the ball in this time (s).
const LAY_S: f32 = 0.6;
/// Start-up: the light runs round the rim and back in these times (s).
const SWEEP_S: [f32; 2] = [0.35, 0.30];

/// What a frame's step reads besides the packet and its signals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    /// The share of the shift rpm at which the build-up starts (tokens `revStages.stage2`).
    pub build: f32,
    /// A stage lets go this many rpm under its threshold (tokens `revStages.hysteresisRpm`).
    pub release: f32,
    /// How the driver wants the limiter's light. With any style but the strobe, start-up and gear
    /// changes have no flourish either.
    pub style: LimiterStyle,
    /// The comfort switch: the lattice stands still.
    pub still: bool,
}

/// The rim's four pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Stage {
    /// The arms follow the rpm.
    #[default]
    Cruise,
    /// The arms close on the gear.
    Build,
    /// The rim is closed and white hot, and steady.
    Shift,
    /// The cup has turned red, and the jewel strobes. The red outlasts this stage
    /// ([`Rev::red`]).
    Limiter,
}

/// The rpm the two ends of the rim stand for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// At the near point.
    pub idle: f32,
    /// At the far point, under the gear.
    pub limiter: f32,
}

impl Scale {
    fn read(sig: &Signals) -> Option<Self> {
        let limiter = sig.limiter_rpm;
        // An idle in the upper half is no idle: the scale then starts at 0.
        let idle = if sig.idle_rpm < 0.5 * limiter {
            sig.idle_rpm.max(0.0)
        } else {
            0.0
        };
        (limiter >= MIN_LIMITER_RPM).then_some(Self { idle, limiter })
    }

    /// Where `rpm` stands on the scale, 0 to 1.
    #[must_use]
    pub fn share(&self, rpm: f32) -> f32 {
        ((rpm - self.idle) / (self.limiter - self.idle)).clamp(0.0, 1.0)
    }
}

/// The rim as a tachometer, and the lamps of the shift and the limiter.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rev {
    /// The picture this frame shows.
    pub stage: Stage,
    /// The share of each arm that is lit, from the near point: the raw rpm, never smoothed.
    pub fill: f32,
    /// The scale, or `None` while the car's limiter is unknown (the rim then stays dark).
    pub scale: Option<Scale>,
    /// Where the printed red zone starts, as a share of the scale. It ends at the limiter.
    pub red_from: f32,
    /// How white hot the closed rim is: 1 from the shift on, then the afterglow.
    pub closed: f32,
    /// How far the cup has turned red: 1 while the limiter's look holds, then the afterglow. An
    /// engine that bounces off its limiter does not make the cup flash (RL13).
    pub red: f32,
    /// The jewel's light, the dash's only strobe: it alone follows the limiter itself.
    pub jewel: f32,
    clock: StrobeClock,
}

impl Rev {
    fn update(&mut self, sig: &Signals, rules: &Rules, dt: f32, snap: bool) {
        self.scale = Scale::read(sig);
        let known = self.scale.is_some();
        self.fill = self.scale.map_or(0.0, |s| s.share(sig.rpm));
        self.red_from = self.scale.map_or(1.0, |s| s.share(sig.shift_rpm));
        let was = if snap { Stage::Cruise } else { self.stage };
        let reached = |rpm: f32, held: bool| sig.rpm >= if held { rpm - rules.release } else { rpm };
        // With no gear left to shift to, only the limiter has a picture (RL17).
        let cue = known && !sig.no_shift_cue;
        self.stage = if known && sig.on_limiter {
            Stage::Limiter
        } else if cue && reached(sig.shift_rpm, was >= Stage::Shift) {
            Stage::Shift
        } else if cue && reached(rules.build * sig.shift_rpm, was >= Stage::Build) {
            Stage::Build
        } else {
            Stage::Cruise
        };
        let limiter = self.stage == Stage::Limiter;
        let held = known && sig.limiter_held;
        self.closed = lamp(self.closed, held || self.stage >= Stage::Shift, dt);
        self.red = lamp(self.red, held, dt);
        self.clock.update(limiter, dt);
        self.jewel = if limiter {
            Strobe::LIMITER
                .limiter_light(&self.clock, self.clock.t(), rules.style)
                .max(JEWEL_DARK)
        } else {
            lamp(self.jewel, false, dt)
        };
    }

    fn animating(&self) -> bool {
        self.clock.running() || self.red > 0.0 || self.jewel > 0.0 || (self.closed > 0.0 && self.stage < Stage::Shift)
    }
}

/// A lamp: full on its first frame, then an afterglow that ends on 0.
fn lamp(level: f32, on: bool, dt: f32) -> f32 {
    if on {
        return 1.0;
    }
    let left = level * (-dt / LAMP_TAU).exp();
    if left < LAMP_OUT {
        0.0
    } else {
        left
    }
}

/// The force the driver feels, on the tokens' G spring. It carries the well.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Load {
    x: Spring,
    z: Spring,
    target: Vec2,
    raw: Vec2,
    hold: f32,
}

impl Load {
    fn new(spec: SpringSpec) -> Self {
        Self {
            x: Spring::new(spec, 0.0),
            z: Spring::new(spec, 0.0),
            target: Vec2::ZERO,
            raw: Vec2::ZERO,
            hold: 0.0,
        }
    }

    fn update(&mut self, sig: &Signals, data: &FH6TelemetryData, dt: f32, snap: bool) {
        let raw = vec2(data.lateral_g(), data.longitudinal_g());
        // The shared helper has y down the screen; the plan has it forward.
        let felt = felt_force(sig.g_lat, sig.g_long);
        let felt = vec2(felt.x, -felt.y);
        if snap {
            self.hold = 0.0;
            self.target = felt;
            self.x.reset(felt.x);
            self.z.reset(felt.y);
        } else {
            self.hold = if (raw - self.raw).length() > IMPACT_G {
                IMPACT_HOLD_S
            } else {
                (self.hold - dt).max(0.0)
            };
            if self.hold <= 0.0 {
                self.target = felt;
            }
            self.x.update(self.target.x, dt);
            self.z.update(self.target.y, dt);
        }
        self.raw = raw;
    }

    fn value(&self) -> Vec2 {
        vec2(self.x.value(), self.z.value())
    }

    fn animating(&self) -> bool {
        !(self.x.settled(self.target.x, 1e-3) && self.z.settled(self.target.y, 1e-3))
    }
}

/// Where the car has been over the last 1.1 s, seen from the car, in metres (right, forward).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Trail {
    at: [Vec2; TRAIL_POINTS],
    head: usize,
    len: usize,
    since: f32,
}

impl Trail {
    const EMPTY: Self = Self {
        at: [Vec2::ZERO; TRAIL_POINTS],
        head: 0,
        len: 0,
        since: 0.0,
    };

    /// Drives the car on by one frame: every point moves back past it, and turns against its yaw.
    fn drive(&mut self, velocity: Vec2, yaw: f32, dt: f32) {
        let gone = turned(velocity * dt, 0.5 * yaw);
        for p in self.at.iter_mut().take(self.len) {
            *p = turned(*p, yaw) - gone;
        }
        self.since += dt;
        if self.len == 0 || self.since >= TRAIL_STEP {
            self.since = if self.len == 0 { 0.0 } else { self.since % TRAIL_STEP };
            self.at[self.head] = Vec2::ZERO;
            self.head = (self.head + 1) % TRAIL_POINTS;
            self.len = (self.len + 1).min(TRAIL_POINTS);
        }
    }
}

/// `p` turned to the left by `angle` in plan.
fn turned(p: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    vec2(p.x * cos - p.y * sin, p.x * sin + p.y * cos)
}

/// The sheet passing under the ball, the road ahead and the trail behind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Road {
    /// How far the lattice has passed, in squares (0 to 1): to the right and forward.
    pub phase: Vec2,
    /// The direction of travel against the car's nose (radians, positive to the right). 0 under
    /// walking pace.
    pub drift: f32,
    /// How much of the road ahead shows: none at a standstill or in reverse.
    pub ahead: f32,
    /// How much of the trail shows: none at a standstill.
    pub behind: f32,
    speed: f32,
    cell: f32,
    bend: Spring,
    bend_target: f32,
    trail: Trail,
    flowing: bool,
}

impl Road {
    fn new(spec: SpringSpec) -> Self {
        Self {
            phase: Vec2::ZERO,
            drift: 0.0,
            ahead: 0.0,
            behind: 0.0,
            speed: 0.0,
            cell: cell_metres(0.0),
            bend: Spring::new(spec, 0.0),
            bend_target: 0.0,
            trail: Trail::EMPTY,
            flowing: false,
        }
    }

    fn update(&mut self, sig: &Signals, data: &FH6TelemetryData, rules: &Rules, dt: f32, snap: bool) {
        let v = vec2(
            data.velocity_x.clamp(-TOP_SPEED, TOP_SPEED),
            data.velocity_z.clamp(-TOP_SPEED, TOP_SPEED),
        );
        self.speed = v.length();
        self.cell = cell_metres(self.speed);
        self.flowing = self.speed > 0.05 && !rules.still;
        if self.flowing {
            let step = v * (dt / self.cell);
            self.phase = vec2(
                (self.phase.x + step.x).rem_euclid(1.0),
                (self.phase.y + step.y).rem_euclid(1.0),
            );
        }
        self.drift = if self.speed > ROLLING[0] { v.x.atan2(v.y) } else { 0.0 };
        self.ahead = smoothstep(ROLLING[0], ROLLING[1], v.y);
        self.behind = smoothstep(ROLLING[0], ROLLING[1], self.speed);
        self.bend_target = curvature(sig.yaw_rate, sig.speed_ms);
        if snap {
            self.bend.reset(self.bend_target);
            self.trail = Trail::EMPTY;
        } else {
            self.bend.update(self.bend_target, dt);
        }
        // A yaw rate no car reaches would only spin the trail into noise.
        self.trail.drive(v, sig.yaw_rate.clamp(-10.0, 10.0) * dt, dt);
    }

    /// How many floor units one metre of road takes.
    #[must_use]
    pub fn units_per_metre(&self, floor: &Floor) -> f32 {
        floor.cell / self.cell
    }

    /// The road ahead for [`Well::roll`], from the ball to the sheet's horizon. It sets off the
    /// way the car moves, not the way its nose points.
    #[must_use]
    pub fn course(&self, floor: &Floor) -> Course {
        let scale = self.units_per_metre(floor);
        let bend = self.bend.value() / scale;
        let room = (MOST_TURN - self.drift.abs()).max(0.0);
        Course {
            heading: self.drift,
            bend,
            hold: (AHEAD_S * self.speed * scale).min(room / bend.abs().max(1e-9)),
            length: ROAD_REACH * floor.reach,
        }
    }

    /// The drift angle in degrees, or `None` while the car is too slow for one.
    #[must_use]
    pub fn drift_deg(&self) -> Option<f32> {
        (self.speed > DRIFT_SPEED).then(|| self.drift.to_degrees())
    }

    /// Where the car has been, newest first: each plan point from the ball (u) with its age as a
    /// share of the whole trail.
    pub fn trail(&self, floor: &Floor) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        let scale = self.units_per_metre(floor);
        let t = &self.trail;
        (0..t.len).map(move |i| {
            let slot = (t.head + 2 * TRAIL_POINTS - 1 - i) % TRAIL_POINTS;
            let age = (t.since + i as f32 * TRAIL_STEP) / (TRAIL_POINTS as f32 * TRAIL_STEP);
            (t.at[slot] * scale, age.min(1.0))
        })
    }

    fn animating(&self) -> bool {
        self.flowing || self.speed > ROLLING[0] || !self.bend.settled(self.bend_target, 1e-4)
    }
}

/// The tear in the sheet while a tyre slides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tear {
    /// The side that slides: 1 right, -1 left.
    pub side: f32,
    open: Spring,
    target: f32,
    sliding: bool,
    rip: SpringSpec,
    heal: SpringSpec,
}

impl Tear {
    fn new(rip: SpringSpec, heal: SpringSpec) -> Self {
        Self {
            side: 1.0,
            open: Spring::new(heal, 0.0),
            target: 0.0,
            sliding: false,
            rip,
            heal,
        }
    }

    fn update(&mut self, load: Vec2, road: &Road, data: &FH6TelemetryData, dt: f32, snap: bool) {
        let slip = data
            .tire_combined_slip_fl
            .abs()
            .max(data.tire_combined_slip_fr.abs())
            .max(data.tire_combined_slip_rl.abs())
            .max(data.tire_combined_slip_rr.abs());
        let past = |value: f32, [on, off]: [f32; 2]| value > if self.sliding && !snap { off } else { on };
        // How far past the grip limit, from the tyres; from the drift angle if they say nothing.
        let (sliding, excess) = if slip > 0.0 {
            (past(slip, TEAR_SLIP), (slip - TEAR_SLIP[0]) / TEAR_SLIP_RANGE)
        } else {
            let drift = road.drift_deg().unwrap_or(0.0).abs();
            (past(drift, TEAR_DRIFT), (drift - TEAR_DRIFT[0]) / TEAR_DRIFT_RANGE)
        };
        self.sliding = sliding;
        self.target = if sliding {
            TEAR_LEAST + (1.0 - TEAR_LEAST) * excess.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let side = if load.x.abs() > TEAR_SIDE_G {
            load.x.signum()
        } else {
            self.side
        };
        if snap {
            self.side = side;
            self.open.reset(self.target);
            return;
        }
        if side != self.side {
            // One rift at a time: the old side closes before the other one opens.
            if self.open.value() < TEAR_SHUT {
                self.side = side;
            } else {
                self.target = 0.0;
            }
        }
        self.open.spec = if self.target > self.open.value() {
            self.rip
        } else {
            self.heal
        };
        self.open.update(self.target, dt);
    }

    /// The tear's length, 0 (whole) to 1.
    #[must_use]
    pub fn open(&self) -> f32 {
        self.open.value().clamp(0.0, 1.0)
    }

    fn animating(&self) -> bool {
        !self.open.settled(self.target, 1e-3)
    }
}

/// Start-up, once: on the first race start the dash sees, the sheet is laid outward from the
/// ball while the light runs round the rim and back.
#[derive(Debug, Clone, PartialEq)]
pub struct Boot {
    seen_off: bool,
    done: bool,
    t: Option<f32>,
    ease: Easing,
}

impl Boot {
    fn new(ease: Easing) -> Self {
        Self {
            seen_off: false,
            done: false,
            t: None,
            ease,
        }
    }

    fn update(&mut self, race_on: bool, calm: bool, dt: f32) {
        self.t = self
            .t
            .map(|t| t + dt)
            .filter(|t| race_on && *t < LAY_S.max(SWEEP_S[0] + SWEEP_S[1]));
        if race_on && self.seen_off && !self.done {
            self.done = true;
            self.t = (!calm).then_some(0.0);
        }
        self.seen_off |= !race_on;
    }

    /// The share of the sheet that is laid, by its distance from the ball.
    #[must_use]
    pub fn laid(&self) -> f32 {
        self.t.map_or(1.0, |t| self.ease.eval((t / LAY_S).min(1.0)))
    }

    /// The share of each arm the start-up light covers. The rpm's own light shows over it.
    #[must_use]
    pub fn sweep(&self) -> f32 {
        let [up, down] = SWEEP_S;
        self.t.map_or(0.0, |t| {
            if t < up {
                smoothstep(0.0, up, t)
            } else {
                1.0 - smoothstep(up, up + down, t)
            }
        })
    }
}

/// Everything on the dash that moves.
#[derive(Debug, Clone, PartialEq)]
pub struct Motion {
    /// The rim's reading and its lamps.
    pub rev: Rev,
    /// The sheet's flow, the road ahead and the trail.
    pub road: Road,
    /// The tear.
    pub tear: Tear,
    /// Start-up.
    pub boot: Boot,
    load: Load,
    race_on: Option<bool>,
}

impl Motion {
    /// Everything at rest.
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        let s = &tokens.springs;
        Self {
            rev: Rev::default(),
            road: Road::new(s.fast),
            tear: Tear::new(s.snap, s.fast),
            boot: Boot::new(tokens.easing.emphasized_decelerate.clone()),
            load: Load::new(s.g_ball),
            race_on: None,
        }
    }

    /// Advances one frame. On the first frame, when the race starts or stops, and after a stall
    /// everything takes its place at once.
    pub fn update(&mut self, sig: &Signals, data: &FH6TelemetryData, rules: &Rules, dt: f32) {
        let snap = self.race_on != Some(sig.race_on) || dt >= SNAP_DT;
        self.race_on = Some(sig.race_on);
        self.boot.update(sig.race_on, rules.style.reduced_flash(), dt);
        self.rev.update(sig, rules, dt, snap);
        self.load.update(sig, data, dt, snap);
        self.road.update(sig, data, rules, dt, snap);
        self.tear.update(self.load.value(), &self.road, data, dt, snap);
    }

    /// The well this frame.
    #[must_use]
    pub fn well(&self, floor: &Floor) -> Well {
        Well::under(floor, self.load.value())
    }

    /// True while something still moves with no new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.boot.t.is_some()
            || self.rev.animating()
            || self.load.animating()
            || self.road.animating()
            || self.tear.animating()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{
        held_sequence_frame, sequence_frame, HELD_LIMITER_FRAMES, HELD_SEQUENCE_FRAMES, HELD_SHIFT_FRAMES, SEQUENCE_DT,
        SEQUENCE_FRAMES, STATES,
    };
    use fh6_core::AppConfig;
    use fh6_kit::{Palette, SignalSmoother};

    const DT: f32 = 1.0 / 60.0;
    const RULES: Rules = Rules {
        build: 0.85,
        release: 120.0,
        style: LimiterStyle::Strobe,
        still: false,
    };

    /// Drives a [`Motion`] with packets, as the host does.
    struct Rig {
        motion: Motion,
        smoother: SignalSmoother,
        config: AppConfig,
        tokens: Tokens,
        rules: Rules,
        sig: Signals,
    }

    impl Rig {
        fn new() -> Self {
            let tokens = Tokens::default();
            Self {
                motion: Motion::new(&tokens),
                smoother: SignalSmoother::new(),
                config: AppConfig::default(),
                tokens,
                rules: RULES,
                sig: Signals::default(),
            }
        }

        fn step(&mut self, data: &FH6TelemetryData, dt: f32) -> &Motion {
            self.sig = self.smoother.update(data, &self.config, &self.tokens, dt);
            self.motion.update(&self.sig, data, &self.rules, dt);
            &self.motion
        }

        fn hold(&mut self, data: &FH6TelemetryData, seconds: f32) -> &Motion {
            for _ in 0..(seconds / DT).round() as usize {
                self.step(data, DT);
            }
            &self.motion
        }
    }

    fn near(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    /// A car driving at `v` m/s (right, forward) with `yaw` rad/s, 3,000 of 9,000 rpm.
    fn car(v: Vec2, yaw: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: 9000.0,
            engine_idle_rpm: 900.0,
            current_engine_rpm: 3000.0,
            speed_ms: v.length(),
            velocity_x: v.x,
            velocity_z: v.y,
            angular_velocity_y: yaw,
            gear: 3,
            ..Default::default()
        }
    }

    fn at_rpm(rpm: f32, limiter: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            engine_max_rpm: limiter,
            engine_idle_rpm: 0.1 * limiter,
            current_engine_rpm: rpm,
            ..car(vec2(0.0, 40.0), 0.0)
        }
    }

    #[test]
    fn the_settings_match_the_tokens() {
        let (tokens, palette) = (Tokens::default(), Palette::family(&Tokens::default(), "adasHud"));
        assert_eq!(RULES.build, palette.stages[1]);
        assert_eq!(RULES.release, tokens.rev_stages.hysteresis_rpm);
    }

    #[test]
    fn the_review_pull_shows_every_stage_on_its_own_frame() {
        let mut rig = Rig::new();
        for i in 0..SEQUENCE_FRAMES {
            let data = sequence_frame(i);
            let rpm = data.current_engine_rpm;
            let m = rig.step(&data, SEQUENCE_DT);
            let (stage, rev) = (m.rev.stage, m.rev);
            let want = match i {
                0..=26 | 43..=59 => {
                    assert!(stage < Stage::Shift, "frame {i}: {stage:?} at {rpm}");
                    // The upshift is on frame 42, with the revs still on the limiter; on 43 they
                    // have dropped, and what is left is an afterglow.
                    let most = if i == 43 { 0.6 } else { 0.3 };
                    assert!(
                        rev.closed < most && rev.red < most && rev.jewel < most,
                        "frame {i}: {rev:?}"
                    );
                    continue;
                }
                27 => Stage::Shift,
                28..=42 => Stage::Limiter,
                _ => unreachable!(),
            };
            assert_eq!(stage, want, "frame {i} at {rpm}");
            assert_eq!(rev.closed, 1.0, "the rim closes on the frame, not after it");
            if stage == Stage::Limiter {
                let lit = (i - 28) % 6 < 3;
                assert_eq!(rev.jewel, if lit { 1.0 } else { JEWEL_DARK }, "frame {i}");
                assert_eq!(rev.red, 1.0, "the cup's red is steady");
            } else {
                assert_eq!((rev.jewel, rev.red), (0.0, 0.0), "no strobe and no red at the shift");
            }
        }
    }

    #[test]
    fn holding_the_shift_point_is_steady_and_only_the_limiter_strobes() {
        for limiter in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0] {
            let mut rig = Rig::new();
            let mut dark = 0;
            for i in 0..HELD_SEQUENCE_FRAMES {
                let rev = rig.step(&held_sequence_frame(i, limiter), SEQUENCE_DT).rev;
                if HELD_SHIFT_FRAMES.contains(&i) {
                    assert_eq!(rev.stage, Stage::Shift, "{limiter} rpm, frame {i}");
                    assert_eq!((rev.closed, rev.red, rev.jewel), (1.0, 0.0, 0.0));
                }
                if HELD_LIMITER_FRAMES.contains(&i) {
                    assert_eq!(rev.stage, Stage::Limiter, "{limiter} rpm, frame {i}");
                    assert_eq!((rev.closed, rev.red), (1.0, 1.0), "all but the jewel is steady");
                    dark += u32::from(rev.jewel < 1.0);
                }
            }
            assert!((10..=15).contains(&dark), "{limiter} rpm: {dark} of 27 frames dark");
        }
    }

    #[test]
    fn two_seconds_past_the_shift_point_never_look_like_the_limiter() {
        let mut rig = Rig::new();
        for i in 0..120 {
            let rev = rig.step(&at_rpm(8800.0, 9000.0), DT).rev;
            assert_eq!((rev.stage, rev.red, rev.jewel), (Stage::Shift, 0.0, 0.0), "frame {i}");
        }
    }

    #[test]
    fn an_engine_bouncing_off_its_limiter_flashes_only_the_jewel() {
        // RL13's note: a cut that drops 3, 5 or 8 % of the revs, eight times a second.
        for drop in [0.03, 0.05, 0.08] {
            for hz in [60.0, 120.0, 144.0] {
                let what = format!("{drop} at {hz} Hz");
                let mut rig = Rig::new();
                rig.step(&at_rpm(8000.0, 9000.0), 1.0 / hz);
                let mut left = 0;
                for i in 0..(2.0 * hz) as usize {
                    let cut = (i as f32 / hz * 8.0).fract() >= 0.4;
                    let rpm = 8990.0 * if cut { 1.0 - drop } else { 1.0 };
                    let rev = rig.step(&at_rpm(rpm, 9000.0), 1.0 / hz).rev;
                    assert_eq!((rev.closed, rev.red), (1.0, 1.0), "{what}, frame {i}");
                    left += u32::from(rev.stage < Stage::Limiter);
                }
                assert!(left > 30, "{what}: the limiter itself comes and goes");
                // The driver lifts a little: half a second later the red goes.
                let mut held = 0;
                while rig.step(&at_rpm(8200.0, 9000.0), 1.0 / hz).rev.red == 1.0 {
                    held += 1;
                    assert!(held < 200, "{what}: it never ends");
                }
                let held = held as f32 / hz;
                assert!((0.3..=0.52).contains(&held), "{what}: held {held} s");
            }
        }
    }

    #[test]
    fn a_gear_change_ends_the_limiters_look_at_once() {
        let mut rig = Rig::new();
        rig.hold(&at_rpm(8950.0, 9000.0), 0.5);
        let next = |rpm: f32| FH6TelemetryData {
            gear: 4,
            ..at_rpm(rpm, 9000.0)
        };
        let rev = rig.step(&next(7000.0), DT).rev;
        assert!(rev.stage < Stage::Shift && rev.closed < 0.6 && rev.red < 0.6, "{rev:?}");
        let rev = rig.hold(&next(7000.0), 0.3).rev;
        assert_eq!((rev.closed, rev.red, rev.jewel), (0.0, 0.0, 0.0));
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
        for pct in [0.80, 0.97, 1.0] {
            for limiter in [4500.0, 8700.0, 21_000.0] {
                let mut rig = Rig::new();
                rig.config.shift_point_pct = Some(pct);
                let mut last = Stage::Cruise;
                for i in 0..=400 {
                    let rpm = limiter * (0.5 + 0.5 * i as f32 / 400.0);
                    let rev = rig.step(&at_rpm(rpm, limiter), DT).rev;
                    assert!(rev.stage >= last, "{pct} at {rpm}: {last:?} to {:?}", rev.stage);
                    assert!(rev.stage < Stage::Shift || rev.closed == 1.0);
                    last = rev.stage;
                }
                assert_eq!(last, Stage::Limiter, "{pct} of {limiter}");
            }
        }
    }

    #[test]
    fn a_stage_lets_go_120_rpm_under_its_threshold() {
        let mut rig = Rig::new();
        rig.step(&at_rpm(5000.0, 9000.0), DT);
        let shift = rig.sig.shift_rpm;
        assert_eq!(rig.step(&at_rpm(shift - 1.0, 9000.0), DT).rev.stage, Stage::Build);
        assert_eq!(rig.step(&at_rpm(shift, 9000.0), DT).rev.stage, Stage::Shift);
        assert_eq!(rig.step(&at_rpm(shift - 119.0, 9000.0), DT).rev.stage, Stage::Shift);
        let rev = rig.step(&at_rpm(shift - 121.0, 9000.0), DT).rev;
        assert_eq!(rev.stage, Stage::Build);
        assert!(rev.closed < 0.6, "the light falls at once: {}", rev.closed);
        let after = rig.hold(&at_rpm(shift - 121.0, 9000.0), 0.3).rev;
        assert_eq!(after.closed, 0.0, "and ends on nothing");
        let build = RULES.build * shift;
        assert_eq!(rig.step(&at_rpm(build - 119.0, 9000.0), DT).rev.stage, Stage::Build);
        assert_eq!(rig.step(&at_rpm(build - 121.0, 9000.0), DT).rev.stage, Stage::Cruise);
    }

    #[test]
    fn with_no_gear_to_shift_to_only_the_limiter_shows() {
        let mut rig = Rig::new();
        rig.step(&at_rpm(8000.0, 9000.0), DT);
        let top = |rpm: f32, on_limiter: bool| Signals {
            rpm,
            on_limiter,
            no_shift_cue: true,
            ..rig.sig
        };
        let (data, mut m) = (at_rpm(8800.0, 9000.0), Motion::new(&rig.tokens));
        for rpm in [7600.0, 8200.0, 8750.0] {
            m.update(&top(rpm, false), &data, &RULES, DT);
            assert_eq!((m.rev.stage, m.rev.closed), (Stage::Cruise, 0.0), "at {rpm}");
            assert!(m.rev.fill > 0.8, "the rim still reads the rpm");
        }
        m.update(&top(8900.0, true), &data, &RULES, DT);
        assert_eq!((m.rev.stage, m.rev.closed, m.rev.jewel), (Stage::Limiter, 1.0, 1.0));
    }

    #[test]
    fn the_rim_reads_the_raw_rpm_and_stays_dark_without_a_scale() {
        let mut rig = Rig::new();
        rig.step(&at_rpm(900.0, 9000.0), DT);
        assert_eq!(rig.motion.rev.fill, 0.0, "idle is the near point");
        let rev = rig.step(&at_rpm(4950.0, 9000.0), DT).rev;
        assert!(near(rev.fill, 0.5, 1e-4), "half way in one frame: {}", rev.fill);
        assert!(rev.red_from > 0.9 && rev.red_from < 1.0);
        for (idle, max, rpm) in [(0.0, 0.0, 0.0), (900.0, 1.0, 4000.0), (f32::MAX, 900.0, 800.0)] {
            let mut rig = Rig::new();
            let data = FH6TelemetryData {
                engine_max_rpm: max,
                engine_idle_rpm: idle,
                current_engine_rpm: rpm,
                ..car(Vec2::ZERO, 0.0)
            };
            let rev = rig.step(&data, DT).rev;
            assert_eq!(
                (rev.fill, rev.stage, rev.scale),
                (0.0, Stage::Cruise, None),
                "max {max}"
            );
        }
        // An idle above the scale's middle is not believed.
        let odd = FH6TelemetryData {
            engine_idle_rpm: 8900.0,
            ..at_rpm(4500.0, 9000.0)
        };
        assert!(near(Rig::new().step(&odd, DT).rev.fill, 0.5, 1e-4));
    }

    #[test]
    fn the_calm_styles_breathe_or_hold_and_leave_out_the_flourishes() {
        for (style, least) in [(LimiterStyle::Breath, 0.6), (LimiterStyle::Steady, 1.0)] {
            let mut rig = Rig::new();
            rig.rules.style = style;
            rig.step(&FH6TelemetryData::default(), DT);
            let mut low = f32::MAX;
            for i in 0..60 {
                let m = rig.step(&at_rpm(8950.0, 9000.0), DT);
                low = low.min(m.rev.jewel);
                assert!(m.rev.jewel <= 1.0, "{style} frame {i}: {}", m.rev.jewel);
                assert_eq!((m.boot.laid(), m.boot.sweep()), (1.0, 0.0), "no start-up show");
            }
            assert!(near(low, least, 0.01), "{style}: down to {low}");
        }
    }

    #[test]
    fn the_well_slides_to_the_outside_of_a_corner_alike_at_60_120_and_144_hz() {
        let floor = Floor::COCKPIT;
        // 1 g to the right: the driver is pushed left.
        let corner = FH6TelemetryData {
            acceleration_x: 9.80665,
            ..car(vec2(0.0, 30.0), 0.33)
        };
        let run = |hz: f32, seconds: f32| {
            let mut rig = Rig::new();
            rig.step(&car(vec2(0.0, 30.0), 0.0), 1.0 / hz);
            for _ in 0..(hz * seconds).round() as usize {
                rig.step(&corner, 1.0 / hz);
            }
            rig.motion.well(&floor).centre
        };
        for seconds in [0.1, 0.25, 2.0] {
            let at60 = run(60.0, seconds);
            for hz in [120.0, 144.0] {
                let other = run(hz, seconds);
                assert!(
                    (other - at60).length() < 0.06 * floor.sigma,
                    "{hz} Hz after {seconds} s"
                );
            }
        }
        let end = run(60.0, 2.0);
        assert!(
            near(end.x, -0.5 * floor.sigma, 1.0) && near(end.y, floor.ball_z, 1.0),
            "{end:?}"
        );
    }

    #[test]
    fn braking_slides_the_well_ahead_of_the_ball() {
        let mut rig = Rig::new();
        let braking = FH6TelemetryData {
            acceleration_z: -9.80665,
            ..car(vec2(0.0, 40.0), 0.0)
        };
        let well = rig.hold(&braking, 1.5).well(&Floor::COCKPIT);
        assert!(near(well.centre.y, Floor::COCKPIT.ball_z + 165.0, 1.0), "{well:?}");
    }

    #[test]
    fn an_impact_holds_the_well_for_a_fifth_of_a_second() {
        let mut rig = Rig::new();
        let calm = car(vec2(0.0, 40.0), 0.0);
        rig.hold(&calm, 0.5);
        let crash = FH6TelemetryData {
            acceleration_z: -30.0 * 9.80665,
            ..calm
        };
        let at = |m: &Motion| m.well(&Floor::COCKPIT).centre.y - Floor::COCKPIT.ball_z;
        for i in 0..11 {
            assert!(at(rig.step(&crash, DT)).abs() < 1.0, "frame {i}");
        }
        rig.hold(&crash, 0.3);
        assert!(at(&rig.motion) > 200.0, "then it goes where the force is");
    }

    #[test]
    fn the_lattice_passes_at_the_cars_own_speed_and_direction() {
        let turns = |v: Vec2, still: bool| {
            let mut rig = Rig::new();
            rig.rules.still = still;
            let (mut last, mut sum) = (Vec2::ZERO, Vec2::ZERO);
            for _ in 0..60 {
                let phase = rig.step(&car(v, 0.0), DT).road.phase;
                // The shorter way round, so a wrap does not count as a jump back.
                let d = phase - last;
                sum += vec2(d.x - d.x.round(), d.y - d.y.round());
                last = phase;
            }
            sum
        };
        let forward = turns(vec2(0.0, 30.0), false);
        assert!(near(forward.y, 30.0 / 3.8, 0.02) && forward.x == 0.0, "{forward:?}");
        assert!(turns(vec2(0.0, -5.0), false).y < -3.0, "backward in reverse");
        let slide = turns(vec2(10.0, 20.0), false);
        assert!(near(slide.x / slide.y, 0.5, 0.01), "along the velocity, not the nose");
        assert_eq!(turns(Vec2::ZERO, false), Vec2::ZERO, "still when stopped");
        assert_eq!(turns(vec2(0.0, 30.0), true), Vec2::ZERO, "the comfort switch");
    }

    #[test]
    fn the_trail_is_where_the_car_has_been() {
        let floor = Floor::COCKPIT;
        let mut rig = Rig::new();
        rig.hold(&car(vec2(0.0, 20.0), 0.0), 2.0);
        let road = rig.motion.road;
        let scale = road.units_per_metre(&floor);
        let mut points = 0;
        let mut last = 1.0;
        for (p, age) in road.trail(&floor) {
            assert!(near(p.x, 0.0, 1e-3) && p.y < last, "straight behind, oldest last");
            assert!(
                near(-p.y, age * 1.1 * 20.0 * scale, 20.0 * scale * DT * 1.5),
                "{p:?} at {age}"
            );
            last = p.y;
            points += 1;
        }
        assert_eq!(points, TRAIL_POINTS);

        // A steady right-hander: every point lies on the circle the car drives, centre to the
        // right.
        let mut rig = Rig::new();
        rig.hold(&car(vec2(0.0, 20.0), 0.5), 2.0);
        let radius = 20.0 / 0.5 * scale;
        for (p, _) in rig.motion.road.trail(&floor) {
            let r = (p - vec2(radius, 0.0)).length();
            assert!(
                near(r / radius, 1.0, 1e-3),
                "{p:?} is {r} from the centre, not {radius}"
            );
            assert!(p.x >= -1e-3 && p.y <= 1e-3, "behind and to the right");
        }
    }

    /// The road ahead of a car at `v` m/s turning at `yaw` rad/s, on `well`.
    fn road_ahead(floor: &Floor, well: &Well, v: Vec2, yaw: f32) -> (Course, [Vec2; 97]) {
        let mut rig = Rig::new();
        rig.hold(&car(v, yaw), 2.0);
        let course = rig.motion.road.course(floor);
        let mut out = [Vec2::ZERO; 97];
        well.roll(floor.ball(), &course, &mut out);
        (course, out)
    }

    fn flat(floor: &Floor) -> Well {
        Well {
            depth: 0.0,
            ..Well::under(floor, Vec2::ZERO)
        }
    }

    #[test]
    fn the_road_ahead_keeps_the_turn_for_a_second_and_a_half_then_runs_straight() {
        let floor = Floor::COCKPIT;
        let (course, out) = road_ahead(&floor, &flat(&floor), vec2(0.0, 32.0), 0.4);
        // One square is 4 m at 32 m/s, so a metre is 9 units.
        assert!(near(course.hold, 1.5 * 32.0 * 9.0, 0.1), "{course:?}");
        assert!(
            near(course.bend * 9.0, 0.4 / 32.0, 1e-5),
            "to the right, as the car turns"
        );
        // It leaves on the circle the car drives, the mirror image of the trail behind it.
        let radius = 32.0 / 0.4 * 9.0;
        for p in &out[..9] {
            let r = (*p - floor.ball() - vec2(radius, 0.0)).length();
            assert!(near(r / radius, 1.0, 1e-3), "{r} against {radius}");
        }
        let d = out[96] - out[95];
        assert!(near(d.x.atan2(d.y), 0.4 * 1.5, 2e-3), "the turn of 1.5 s, and no more");
    }

    #[test]
    fn the_road_ahead_reaches_the_horizon_or_the_side_of_the_view_and_never_comes_back() {
        // Half of each view's width, in px.
        for (floor, half) in [(Floor::COCKPIT, 720.0), (Floor::HOOD, 880.0), (Floor::COMPACT, 600.0)] {
            for speed in [5.0, 15.0, 32.0, 60.0, 110.0] {
                for yaw in [0.0, 0.02, -0.2, 0.5, -1.2, 3.0] {
                    for drift in [0.0f32, 0.3, -0.6, 1.2] {
                        let v = vec2(drift.sin(), drift.cos()) * speed;
                        let what = format!("{speed} m/s, {yaw} rad/s, {drift} rad");
                        let (course, out) = road_ahead(&floor, &flat(&floor), v, yaw);
                        assert!(near(course.heading, drift, 1e-5), "it sets off the way the car moves");
                        let end = out[96];
                        let side = (end.x * floor.px_per_unit(end.y)).abs();
                        assert!(end.y >= floor.ball_z + floor.reach || side >= half, "{what}: {end:?}");
                        assert!(
                            out.windows(2).all(|p| p[1].y > p[0].y),
                            "{what}: always further from the eye"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn there_is_no_road_ahead_at_a_standstill_or_in_reverse() {
        let shown = |v: f32| {
            let road = Rig::new().hold(&car(vec2(0.0, v), 0.0), 0.5).road;
            (road.ahead, road.behind)
        };
        assert_eq!(shown(0.0), (0.0, 0.0));
        assert_eq!(shown(-6.0), (0.0, 1.0));
        assert_eq!(shown(20.0), (1.0, 1.0));
    }

    fn sliding(slip: f32, g_lat: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            tire_combined_slip_rr: slip,
            tire_combined_slip_fl: 0.3,
            acceleration_x: g_lat * 9.80665,
            ..car(vec2(0.0, 30.0), 0.0)
        }
    }

    #[test]
    fn a_sliding_tyre_tears_the_sheet_on_the_outside_until_it_grips() {
        let mut rig = Rig::new();
        // A left-hander: the driver is pushed right.
        rig.hold(&sliding(0.8, -0.9), 1.0);
        assert_eq!(rig.motion.tear.open(), 0.0);
        rig.hold(&sliding(1.3, -0.9), 0.5);
        let tear = rig.motion.tear;
        assert_eq!(tear.side, 1.0);
        assert!(near(tear.open(), 0.725, 0.01), "{}", tear.open());
        rig.hold(&sliding(0.95, -0.9), 0.5);
        assert!(rig.motion.tear.open() > 0.4, "no flutter around the limit");
        rig.hold(&sliding(0.8, -0.9), 0.6);
        assert!(rig.motion.tear.open() < 1e-3, "healed");
    }

    #[test]
    fn a_tear_closes_on_one_side_before_it_opens_on_the_other() {
        let mut rig = Rig::new();
        rig.hold(&sliding(1.6, -0.9), 0.6);
        let (mut last, mut flips) = (rig.motion.tear.side, 0);
        for _ in 0..90 {
            let tear = rig.step(&sliding(1.6, 0.9), DT).tear;
            if tear.side != last {
                flips += 1;
                assert!(tear.open() < 0.35, "it opens from nothing: {}", tear.open());
            }
            last = tear.side;
        }
        assert_eq!((last, flips), (-1.0, 1));
        assert!(rig.motion.tear.open() > 0.95);
    }

    #[test]
    fn the_drift_angle_tears_the_sheet_only_when_the_tyres_say_nothing() {
        let drift = |deg: f32, slip: f32| {
            let (sin, cos) = deg.to_radians().sin_cos();
            let mut rig = Rig::new();
            let data = FH6TelemetryData {
                tire_combined_slip_rl: slip,
                acceleration_x: -0.9 * 9.80665,
                ..car(vec2(sin, cos) * 36.0, 0.0)
            };
            rig.hold(&data, 1.0).tear.open()
        };
        assert_eq!(drift(4.0, 0.0), 0.0);
        assert!(
            near(drift(27.0, 0.0), 0.85, 0.01),
            "the board's drift: {}",
            drift(27.0, 0.0)
        );
        assert_eq!(drift(27.0, 0.5), 0.0, "the tyres grip, so nothing tears");
    }

    #[test]
    fn start_up_runs_once_on_a_race_start_the_dash_has_seen() {
        let (off, on) = (FH6TelemetryData::default(), car(Vec2::ZERO, 0.0));
        let mut rig = Rig::new();
        assert_eq!(rig.step(&on, DT).boot.laid(), 1.0, "created while racing: no show");
        rig.step(&off, DT);
        let (mut peak, mut last, mut frames) = (0.0f32, 0.0, 0);
        loop {
            let m = rig.step(&on, DT);
            if m.boot.t.is_none() {
                break;
            }
            assert!(m.boot.laid() >= last, "the sheet only grows");
            last = m.boot.laid();
            peak = peak.max(m.boot.sweep());
            assert_eq!(m.rev.stage, Stage::Cruise, "the show is never a shift cue");
            assert!(m.animating());
            frames += 1;
            assert!(frames < 60, "over within a second");
        }
        assert!(peak > 0.99 && frames > 30);
        rig.step(&off, DT);
        assert_eq!(rig.step(&on, DT).boot.laid(), 1.0, "only once");
    }

    #[test]
    fn a_stall_or_a_new_race_puts_everything_in_place_at_once() {
        let mut rig = Rig::new();
        rig.hold(&sliding(1.6, -0.9), 1.0);
        let parked = car(Vec2::ZERO, 0.0);
        rig.smoother = SignalSmoother::new();
        let m = rig.step(&parked, 0.5);
        assert_eq!(m.well(&Floor::COCKPIT).centre, Floor::COCKPIT.ball());
        assert_eq!((m.tear.open(), m.road.trail(&Floor::COCKPIT).count()), (0.0, 1));
    }

    #[test]
    fn a_parked_car_is_still() {
        let mut rig = Rig::new();
        rig.hold(&sliding(1.4, -0.9), 1.0);
        assert!(rig.motion.animating());
        rig.hold(&car(Vec2::ZERO, 0.0), 3.0);
        assert!(!rig.motion.animating());
        let before = rig.motion.clone();
        rig.hold(&car(Vec2::ZERO, 0.0), 1.0);
        assert_eq!(before.rev, rig.motion.rev);
        assert_eq!(before.road.phase, rig.motion.road.phase);
        let (a, b) = (before.well(&Floor::HOOD), rig.motion.well(&Floor::HOOD));
        assert!((a.centre - b.centre).length() < 1e-3 && near(a.depth, b.depth, 1e-3));
    }

    #[test]
    fn hostile_packets_keep_every_value_finite_and_in_range() {
        let floor = Floor::HOOD;
        for big in [1.0e7, -1.0e7] {
            let mut rig = Rig::new();
            let wild = FH6TelemetryData {
                is_race_on: 1,
                engine_max_rpm: big,
                engine_idle_rpm: -big,
                current_engine_rpm: big,
                speed_ms: big,
                velocity_x: big,
                velocity_z: -big,
                acceleration_x: big,
                acceleration_z: big,
                angular_velocity_y: big,
                tire_combined_slip_fl: big,
                gear: 255,
                ..Default::default()
            };
            let calm = STATES[1].telemetry();
            for i in 0..240 {
                let data = if i % 4 == 1 { &calm } else { &wild };
                let m = rig.step(data, DT);
                let well = m.well(&floor);
                let mut road = [Vec2::ZERO; 33];
                well.roll(floor.ball(), &m.road.course(&floor), &mut road);
                assert!(
                    well.centre.is_finite() && road.iter().all(|p| p.is_finite()),
                    "frame {i}"
                );
                assert!((0.0..=1.0).contains(&m.rev.fill) && (0.0..=1.0).contains(&m.tear.open()));
                assert!((0.0..=1.0).contains(&m.road.phase.x) && (0.0..=1.0).contains(&m.road.phase.y));
                assert!(
                    (well.centre - floor.ball()).length() < floor.sigma,
                    "the ball stays inside"
                );
                assert!(m.road.trail(&floor).all(|(p, _)| p.is_finite()));
            }
        }
    }
}
