//! What moves on the dash, worked out once a frame: where the well sits, how much of the rim is
//! lit, how the sheet passes under the ball, and whether the sheet is torn.
//!
//! No painter, no clock of its own (every step takes the frame's `dt`) and no allocation. Each
//! mechanism has one value per frame, and whatever belongs to it reads that value. The rows of
//! the motion plan are in the dash's `SKILLS.md`.
use super::field::{cell_metres, Floor, Well};
use crate::common::gball::felt_force;
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::cluster::MIN_LIMITER_RPM;
use fh6_kit::math::smoothstep;
use fh6_kit::{vec2, Easing, LimiterStyle, Signals, Spring, SpringSpec, Strobe, StrobeClock, Tokens, Vec2};

/// A frame at least this long (s) is a stall or a resume: everything takes its place at once.
const SNAP_DT: f32 = 0.09;
/// The raw force changing by more than this between two packets (g) is an impact, not a corner.
const IMPACT_G: f32 = 3.0;
/// The well follows the force without ever passing it, and has gone 95% of the way in 0.15 s: a kerb
/// may not shake the rim (Lead · Design on board R2.6, 2026-12-22).
const LOAD_SPRING: SpringSpec = SpringSpec::critical(0.2);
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
/// The build-up starts with this share of its light, so it shows on its first frame.
const GATHER_LEAST: f32 = 0.35;
/// The clips of the scale stand between these two shares of an arm: clear of the near point, where
/// both arms meet, and of the lens.
const MARKS_FROM: f32 = 0.03;
/// See [`MARKS_FROM`].
const MARKS_TO: f32 = 0.975;
/// More clips than any real scale has on one arm; it bounds what a bad packet can do.
const MARKS_MOST: u16 = 16;
/// A line of the lattice keeps its light until this many of its kind pass a second, and has none
/// left at the second figure. A bright line that streams past flashes every pixel it crosses, and
/// more than three flashes a second are too many (WCAG 2.3.1).
const STREAM: [f32; 2] = [1.5, 2.5];
/// Under this speed (m/s) the sheet stands still: a parked car's jitter is not travel.
const STANDSTILL: f32 = 0.05;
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
/// The shortest time a tear stays open (s): slip that flickers round the limit may not make it
/// flash.
const TEAR_HOLD_S: f32 = 0.35;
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

    /// The rpm from one clip of the scale to the next.
    #[must_use]
    pub fn step(&self) -> f32 {
        match self.limiter {
            limiter if limiter > 12_000.0 => 2000.0,
            limiter if limiter < 6000.0 => 500.0,
            _ => 1000.0,
        }
    }

    /// Where the clips stand, as shares of the scale. None stands on the first 3 % of an arm or on
    /// the last 2.5 %, beside the lens.
    pub fn marks(&self) -> impl Iterator<Item = f32> {
        let (scale, step) = (*self, self.step());
        let at = |share: f32| (scale.idle + share * (scale.limiter - scale.idle)) / step;
        let (first, last) = (at(MARKS_FROM).ceil(), at(MARKS_TO).floor());
        (0..MARKS_MOST)
            .map(move |i| first + f32::from(i))
            .take_while(move |n| *n <= last)
            .map(move |n| scale.share(n * step))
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
    /// How far the light has gathered behind the arms' heads while they close on the gear: 0 but
    /// in the build-up, which starts at [`GATHER_LEAST`] and has 1 at the shift point.
    pub gather: f32,
    /// How white hot the closed rim is: 1 from the shift on, then the afterglow.
    pub closed: f32,
    /// How far the cup has turned red: 1 while the limiter's look holds, then the afterglow. An
    /// engine that bounces off its limiter does not make the cup flash (RL13).
    pub red: f32,
    /// The jewel's light, the dash's only strobe: it alone follows the limiter itself. As a breath
    /// or a steady light it holds with [`Rev::red`].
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
        self.gather = if self.stage == Stage::Build {
            let from = rules.build * sig.shift_rpm;
            let way = (sig.rpm - from) / (sig.shift_rpm - from).max(1.0);
            GATHER_LEAST + (1.0 - GATHER_LEAST) * way.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let limiter = self.stage == Stage::Limiter;
        let held = known && sig.limiter_held;
        self.closed = lamp(self.closed, held || self.stage >= Stage::Shift, dt);
        self.red = lamp(self.red, held, dt);
        // A light that does not strobe holds with the red: an engine that bounces off its limiter
        // must not make it flash.
        let lens = if rules.style.reduced_flash() { held } else { limiter };
        self.clock.update(lens, dt);
        self.jewel = if lens {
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

/// The force the driver feels, eased ([`LOAD_SPRING`]). It carries the whole well: its place, its
/// depth and its lean.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Load {
    x: Spring,
    z: Spring,
    target: Vec2,
    raw: Vec2,
    hold: f32,
}

impl Load {
    fn new() -> Self {
        Self {
            x: Spring::new(LOAD_SPRING, 0.0),
            z: Spring::new(LOAD_SPRING, 0.0),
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

/// The sheet passing under the ball.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Flow {
    /// How far the lattice has passed, in squares (0 to 1): to the right and forward.
    pub phase: Vec2,
    /// How much of their light the lattice's lines keep, 0 to 1: `x` for the rails, which pass
    /// sideways, `y` for the lines across the view, which pass forward. What they give up shines
    /// as a steady glow of the sheet.
    pub keep: Vec2,
    /// The angle between the way the car moves and the way its nose points (degrees, positive to
    /// the right). `None` while it is too slow for one, or moving backward.
    pub drift: Option<f32>,
    moving: bool,
}

impl Flow {
    fn update(&mut self, data: &FH6TelemetryData, still: bool, dt: f32) {
        let v = vec2(
            data.velocity_x.clamp(-TOP_SPEED, TOP_SPEED),
            data.velocity_z.clamp(-TOP_SPEED, TOP_SPEED),
        );
        let speed = v.length();
        self.moving = speed > STANDSTILL && !still;
        // Lines a second.
        let rate = if self.moving {
            v * (1.0 / cell_metres(speed))
        } else {
            Vec2::ZERO
        };
        self.phase = vec2(
            (self.phase.x + rate.x * dt).rem_euclid(1.0),
            (self.phase.y + rate.y * dt).rem_euclid(1.0),
        );
        let kept = |rate: f32| 1.0 - smoothstep(STREAM[0], STREAM[1], rate.abs());
        self.keep = vec2(kept(rate.x), kept(rate.y));
        self.drift = (speed > DRIFT_SPEED && v.y > 0.0).then(|| v.x.atan2(v.y).to_degrees());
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
    /// Seconds since a tyre last began to slide.
    since: f32,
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
            since: TEAR_HOLD_S,
            rip,
            heal,
        }
    }

    fn update(&mut self, load: Vec2, drift: Option<f32>, data: &FH6TelemetryData, dt: f32, snap: bool) {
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
            let drift = drift.unwrap_or(0.0).abs();
            (past(drift, TEAR_DRIFT), (drift - TEAR_DRIFT[0]) / TEAR_DRIFT_RANGE)
        };
        self.since = if snap {
            TEAR_HOLD_S
        } else if sliding && !self.sliding {
            0.0
        } else {
            (self.since + dt).min(TEAR_HOLD_S)
        };
        self.sliding = sliding;
        self.target = if sliding {
            TEAR_LEAST + (1.0 - TEAR_LEAST) * excess.clamp(0.0, 1.0)
        } else if self.since < TEAR_HOLD_S {
            TEAR_LEAST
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
        self.since < TEAR_HOLD_S || !self.open.settled(self.target, 1e-3)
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
    /// The sheet's flow.
    pub flow: Flow,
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
            flow: Flow::default(),
            tear: Tear::new(s.snap, s.fast),
            boot: Boot::new(tokens.easing.emphasized_decelerate.clone()),
            load: Load::new(),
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
        self.flow.update(data, rules.still, dt);
        self.tear.update(self.load.value(), self.flow.drift, data, dt, snap);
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
            || self.flow.moving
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

    /// A car driving at `v` m/s (right, forward) in 3rd at 3,000 of 9,000 rpm.
    fn car(v: Vec2) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: 9000.0,
            engine_idle_rpm: 900.0,
            current_engine_rpm: 3000.0,
            speed_ms: v.length(),
            velocity_x: v.x,
            velocity_z: v.y,
            gear: 3,
            ..Default::default()
        }
    }

    fn at_rpm(rpm: f32, limiter: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            engine_max_rpm: limiter,
            engine_idle_rpm: 0.1 * limiter,
            current_engine_rpm: rpm,
            ..car(vec2(0.0, 40.0))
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
    fn the_light_gathers_from_the_build_up_to_the_shift() {
        // Of 9,000 rpm the shift is at 8,730 and the build-up starts at 7,420.
        let mut rig = Rig::new();
        let mut at = |rpm: f32| rig.step(&at_rpm(rpm, 9000.0), DT).rev.gather;
        assert_eq!(at(7400.0), 0.0, "cruise");
        let mut last = at(7430.0);
        assert!(near(last, GATHER_LEAST, 0.01), "it shows on its first frame: {last}");
        for rpm in [7600.0, 8000.0, 8400.0, 8720.0] {
            let now = at(rpm);
            assert!(now > last && now <= 1.0, "{now} at {rpm} rpm");
            last = now;
        }
        assert!(last > 0.99, "all of it at the shift point: {last}");
        assert_eq!(at(8800.0), 0.0, "the shift has a picture of its own");
        assert!(near(at(8000.0), 0.64, 0.01));
        assert_eq!(at(7350.0), GATHER_LEAST, "falling revs hold the stage for 120 rpm");
        assert_eq!(at(7250.0), 0.0);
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
    fn a_bouncing_engine_never_flashes_the_jewel_with_reduced_flash() {
        for (style, least) in [(LimiterStyle::Breath, 0.59), (LimiterStyle::Steady, 1.0)] {
            for drop in [0.03, 0.05, 0.08] {
                let mut rig = Rig::new();
                rig.rules.style = style;
                for i in 0..120 {
                    let cut = (i as f32 * DT * 8.0).fract() >= 0.4;
                    let rpm = 8990.0 * if cut { 1.0 - drop } else { 1.0 };
                    let jewel = rig.step(&at_rpm(rpm, 9000.0), DT).rev.jewel;
                    assert!(jewel >= least, "{style}, {drop}, frame {i}: {jewel}");
                }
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
                ..car(Vec2::ZERO)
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
            ..car(vec2(0.0, 30.0))
        };
        let run = |hz: f32, seconds: f32| {
            let mut rig = Rig::new();
            rig.step(&car(vec2(0.0, 30.0)), 1.0 / hz);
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
        let want = Well::under(&floor, vec2(-1.0, 0.0)).centre;
        assert!((end - want).length() < 1.0 && end.x < -0.25 * floor.sigma, "{end:?}");
    }

    #[test]
    fn the_well_eases_to_a_load_and_a_kerb_does_not_shake_it() {
        // How far the lean lifts the rim's side on screen (px).
        let lift = |m: &Motion| {
            let floor = Floor::COCKPIT;
            let rim = m.well(&floor).rim();
            let side = std::f32::consts::FRAC_PI_2;
            0.5 * (rim.at(side).y - rim.at(-side).y) * floor.px_per_unit(floor.rest_z)
        };
        // The force itself steps to 1 g: 95% of the way in 0.15 s, and never past it.
        let sig = Signals {
            g_lat: 1.0,
            ..Signals::default()
        };
        let corner = |g: f32| FH6TelemetryData {
            acceleration_x: g * 9.80665,
            ..car(vec2(0.0, 30.0))
        };
        let mut load = Load::new();
        load.update(&Signals::default(), &corner(0.0), DT, true);
        let mut last = 0.0;
        for i in 1..=60 {
            load.update(&sig, &corner(1.0), DT, false);
            let went = -load.value().x;
            assert!(went >= last && went <= 1.0 + 1e-6, "frame {i}: {went} after {last}");
            assert!((i >= 9) == (went > 0.94), "frame {i}: {went}");
            last = went;
        }
        // A kerb under a car that corners at 1 g: another 1 g, ten times a second.
        let mut rig = Rig::new();
        rig.hold(&corner(1.0), 1.0);
        let calm = lift(&rig.motion);
        assert!(calm > 15.0, "the corner itself shows: {calm} px");
        for i in 0..60 {
            let shake = (std::f32::consts::TAU * 10.0 * i as f32 * DT).sin();
            let now = lift(rig.step(&corner(1.0 + shake), DT));
            // Less than a wire is wide.
            assert!((now - calm).abs() < 2.0, "frame {i}: {now} px from {calm}");
        }
    }

    #[test]
    fn braking_slides_the_well_ahead_of_the_ball() {
        let mut rig = Rig::new();
        let braking = FH6TelemetryData {
            acceleration_z: -9.80665,
            ..car(vec2(0.0, 40.0))
        };
        let well = rig.hold(&braking, 1.5).well(&Floor::COCKPIT);
        let want = Well::under(&Floor::COCKPIT, vec2(0.0, 1.0));
        assert!((well.centre - want.centre).length() < 1.0, "{well:?}");
        assert!(well.centre.y > Floor::COCKPIT.rest_z + 100.0, "away from the driver");
        assert!(well.lowest().y > well.centre.y, "and it leans that way");
    }

    #[test]
    fn an_impact_holds_the_well_for_a_fifth_of_a_second() {
        let mut rig = Rig::new();
        let calm = car(vec2(0.0, 40.0));
        rig.hold(&calm, 0.5);
        let crash = FH6TelemetryData {
            acceleration_z: -30.0 * 9.80665,
            ..calm
        };
        let at = |m: &Motion| m.well(&Floor::COCKPIT).centre.y - Floor::COCKPIT.rest_z;
        for i in 0..11 {
            assert!(at(rig.step(&crash, DT)).abs() < 1.0, "frame {i}");
        }
        rig.hold(&crash, 0.3);
        assert!(at(&rig.motion) > 120.0, "then it goes where the force is");
    }

    #[test]
    fn the_lattice_passes_at_the_cars_own_speed_and_direction() {
        let turns = |v: Vec2, still: bool| {
            let mut rig = Rig::new();
            rig.rules.still = still;
            let (mut last, mut sum) = (Vec2::ZERO, Vec2::ZERO);
            for _ in 0..60 {
                let phase = rig.step(&car(v), DT).flow.phase;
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
    fn nothing_that_streams_past_is_bright() {
        let flow = |v: Vec2, still: bool| {
            let mut rig = Rig::new();
            rig.rules.still = still;
            rig.step(&car(v), DT).flow
        };
        let mut last = Vec2::ONE;
        for i in 0..=900 {
            let speed = i as f32 * 0.1;
            for deg in [0.0f32, 4.0, 27.0, -60.0, 90.0, 180.0] {
                let v = vec2(deg.to_radians().sin(), deg.to_radians().cos()) * speed;
                let (keep, rate) = (flow(v, false).keep, v * (1.0 / cell_metres(speed)));
                for (keep, rate) in [(keep.x, rate.x.abs()), (keep.y, rate.y.abs())] {
                    assert!((0.0..=1.0).contains(&keep));
                    assert!(rate < 2.5 || keep == 0.0, "{rate} lit lines a second at {speed} m/s");
                    assert!(rate > 1.5 || keep == 1.0, "slow lines keep their light");
                }
                assert_eq!(flow(v, true).keep, Vec2::ONE, "with the flow off nothing streams");
            }
            let ahead = flow(vec2(0.0, speed), false).keep;
            assert_eq!(ahead.x, 1.0, "straight ahead the rails stand still");
            assert!(ahead.y <= last.y && last.y - ahead.y < 0.25, "it fades, at {speed} m/s");
            last = ahead;
        }
        assert_eq!(last.y, 0.0);
    }

    #[test]
    fn the_drift_angle_needs_a_car_that_moves_forward() {
        let drift = |v: Vec2| Rig::new().step(&car(v), DT).flow.drift;
        let right = drift(vec2(10.0, 20.0)).expect("a drift angle");
        assert!(near(right, 26.565, 1e-2), "to the right: {right}");
        assert_eq!(drift(vec2(1.0, 4.0)), None, "too slow");
        assert_eq!(drift(vec2(0.5, -9.0)), None, "reversing is no drift");
        let back = Rig::new().hold(&car(vec2(0.5, -9.0)), 1.0).tear.open();
        assert_eq!(back, 0.0, "and it tears nothing");
    }

    fn sliding(slip: f32, g_lat: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            tire_combined_slip_rr: slip,
            tire_combined_slip_fl: 0.3,
            acceleration_x: g_lat * 9.80665,
            ..car(vec2(0.0, 30.0))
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
    fn slip_that_flickers_round_the_limit_never_makes_the_tear_flash() {
        // One frame of slip: open for a third of a second, then healed.
        let mut rig = Rig::new();
        rig.hold(&sliding(0.5, -0.9), 0.1);
        rig.step(&sliding(1.05, -0.9), DT);
        rig.hold(&sliding(0.5, -0.9), 0.3);
        assert!(rig.motion.tear.open() > 0.4, "{}", rig.motion.tear.open());
        rig.hold(&sliding(0.5, -0.9), 0.7);
        assert_eq!((rig.motion.tear.open() * 100.0).round(), 0.0);
        // Slip on and off at every pace from 1 to 30 times a second, for 4 s each: the tear may
        // not close as often as three times a second, where flashing begins to count.
        for half in 1..=30 {
            let mut rig = Rig::new();
            rig.hold(&sliding(0.5, -0.9), 0.1);
            let (mut wide, mut closed) = (false, 0);
            for frame in 0..240 {
                let slip = if (frame / half) % 2 == 0 { 1.2 } else { 0.5 };
                let open = rig.step(&sliding(slip, -0.9), DT).tear.open();
                if wide && open < 0.1 {
                    closed += 1;
                }
                wide = if wide { open >= 0.1 } else { open > 0.35 };
            }
            assert!(closed < 12, "{closed} times in 4 s with {half} frames on, {half} off");
        }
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
                ..car(vec2(sin, cos) * 36.0)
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
        let (off, on) = (FH6TelemetryData::default(), car(Vec2::ZERO));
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
        let parked = car(Vec2::ZERO);
        rig.smoother = SignalSmoother::new();
        let m = rig.step(&parked, 0.5);
        assert_eq!(m.well(&Floor::COCKPIT).lowest(), Floor::COCKPIT.rest());
        assert_eq!(m.tear.open(), 0.0);
    }

    #[test]
    fn a_parked_car_is_still() {
        let mut rig = Rig::new();
        rig.hold(&sliding(1.4, -0.9), 1.0);
        assert!(rig.motion.animating());
        rig.hold(&car(Vec2::ZERO), 3.0);
        assert!(!rig.motion.animating());
        let before = rig.motion.clone();
        rig.hold(&car(Vec2::ZERO), 1.0);
        assert_eq!(before.rev, rig.motion.rev);
        assert_eq!(before.flow, rig.motion.flow);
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
                assert!(well.centre.is_finite() && well.depth.is_finite(), "frame {i}");
                assert!((0.0..=1.0).contains(&m.rev.fill) && (0.0..=1.0).contains(&m.tear.open()));
                for share in [m.flow.phase, m.flow.keep] {
                    assert!((0.0..=1.0).contains(&share.x) && (0.0..=1.0).contains(&share.y));
                }
                assert!(
                    (well.lowest() - well.centre).length() < floor.sigma,
                    "the ball stays inside"
                );
                assert!(m.flow.drift.is_none_or(f32::is_finite));
            }
        }
    }

    #[test]
    fn a_clip_stands_at_every_round_figure_between_the_near_point_and_the_lens() {
        for (idle, limiter, want) in [
            (900.0, 8000.0, &[2000.0, 3000.0, 4000.0, 5000.0, 6000.0, 7000.0][..]),
            (
                700.0,
                4500.0,
                &[1000.0, 1500.0, 2000.0, 2500.0, 3000.0, 3500.0, 4000.0][..],
            ),
            (
                4000.0,
                20000.0,
                &[6000.0, 8000.0, 10000.0, 12000.0, 14000.0, 16000.0, 18000.0][..],
            ),
        ] {
            let scale = Scale { idle, limiter };
            let got: Vec<f32> = scale.marks().map(|share| idle + share * (limiter - idle)).collect();
            assert_eq!(got.len(), want.len(), "{limiter}: {got:?}");
            for (got, want) in got.iter().zip(want) {
                assert!((got - want).abs() < 1.0, "{limiter}: {got}, not {want}");
            }
        }
    }

    #[test]
    fn a_senseless_scale_has_few_marks_and_all_of_them_on_the_ring() {
        for (idle, limiter) in [
            (0.0, 1e9),
            (0.0, MIN_LIMITER_RPM),
            (0.49 * MIN_LIMITER_RPM, MIN_LIMITER_RPM),
        ] {
            let scale = Scale { idle, limiter };
            assert!(scale.marks().count() <= usize::from(MARKS_MOST), "{limiter}");
            assert!(scale.marks().all(|share| (0.0..=1.0).contains(&share)), "{limiter}");
        }
    }
}
