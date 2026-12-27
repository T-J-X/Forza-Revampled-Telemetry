//! What moves on Bionic Spaceframe: state and time, no painter. Everything here snaps when the
//! dash is built, when a race starts or stops, and after a gap, so nothing plays catch-up.
//!
//! | Part | Driven by | Law |
//! |---|---|---|
//! | Beam windows, gear hexagon, hub reflection, LIM | raw rpm through [`Rev`] | on at once; the fill falls in 25 ms; the lamp states end on their frame, and hold through a bounce off the limiter ([`Signals::limiter_held`]) |
//! | Strobe lens | the limiter itself | the driver's [`LimiterStyle`]: 10 Hz, a 2 Hz breath, or steady |
//! | Load-path glint | a change between forward gears | 4,000 px/s from its cause; none under the strobe or with reduced flash |
//! | Casting | lateral g | 4 px per g, 4 px at most, critically damped at 12 rad/s; the figures stay still |
//! | Light on the casting | lateral g (`VirtualLight`) | 25° at 1.5 g; once, at the first race start, up from the left in 0.6 s |
//! | SPIN, FUEL, LOCK | their condition | on at once; held 0.35 s after its cause, then out in 25 ms |
//! | Tyre rings | combined slip, tyre temperature | at once; a worse one is held 0.35 s |
use super::geom::WINDOWS;
use crate::common::ShiftLights;
use core::cmp::Ordering;
use core::f32::consts::TAU;
use fh6_kit::math::finite_or;
use fh6_kit::{deg, Gear, LimiterStyle, Palette, Signals, Spring, SpringSpec};

/// How far under the shift rpm the shift lamp lets go (tokens `revStages.hysteresisRpm`).
const SHIFT_HYST_RPM: f32 = 120.0;
/// Moves smaller than this in one frame do not show (a share of a fill, or px).
const STILL: f32 = 1e-3;

/// What the whole rev display shows: one state for every part of it (RL2, RL4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevState {
    /// Under the first stage, or nothing to shift to.
    Rest,
    /// Windows fill outside-in.
    BuildUp,
    /// At the shift point, or between two bounces off the limiter: all of it steady in the shift
    /// lamp.
    Shift,
    /// On the limiter: as at the shift point, and the hub's lens lights in the driver's style.
    Limiter,
}

/// The rev display.
#[derive(Debug, Clone, Copy)]
pub struct Rev {
    lights: ShiftLights,
    state: RevState,
    /// The limiter look holds: the engine is on the limiter, or bounced out of it just now.
    held: bool,
    moving: bool,
}

impl Rev {
    pub fn new() -> Self {
        Self {
            lights: ShiftLights::new(WINDOWS as u32),
            state: RevState::Rest,
            held: false,
            moving: false,
        }
    }

    pub fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, style: LimiterStyle) {
        let before = self.lights.level();
        self.lights
            .update_split(sig, sig.on_limiter, SHIFT_HYST_RPM, palette, t, dt, style);
        let fill = self.lights.level();
        self.held = sig.limiter_held;
        self.state = if self.lights.strobing() {
            RevState::Limiter
        } else if self.held {
            // The engine bounced out of the limiter: all but the strobe stands still (RL13).
            RevState::Shift
        } else if sig.no_shift_cue {
            // No gear to shift to: no build-up, and none on the way down from the limiter (RL17).
            RevState::Rest
        } else if self.lights.over_shift() {
            RevState::Shift
        } else if fill > 0.0 {
            RevState::BuildUp
        } else {
            RevState::Rest
        };
        self.moving = (fill - before).abs() > STILL;
    }

    pub fn state(&self) -> RevState {
        self.state
    }

    /// LIM is lit: on the limiter, and through its bounce.
    pub fn limiter(&self) -> bool {
        self.held
    }

    /// The gear's hexagon and the windows hold the shift lamp.
    pub fn lamp(&self) -> bool {
        matches!(self.state, RevState::Shift | RevState::Limiter)
    }

    /// Beam window `i` is lit.
    pub fn lit(&self, i: usize, palette: &Palette) -> bool {
        match self.state {
            RevState::Rest => false,
            RevState::BuildUp => self.lights.color_of(i, palette).is_some(),
            RevState::Shift | RevState::Limiter => true,
        }
    }

    /// The hub's strobe lens: 0 dark, 1 lit. Between them only in the breath, and always 1 on the
    /// limiter in the steady style.
    pub fn strobe(&self, palette: &Palette) -> f32 {
        if self.state != RevState::Limiter {
            return 0.0;
        }
        let full = palette.shift_lamp().a.max(1e-3);
        self.lights
            .color_of(WINDOWS / 2, palette)
            .map_or(0.0, |c| (c.a / full).clamp(0.0, 1.0))
    }

    pub fn animating(&self) -> bool {
        self.moving || self.held
    }
}

/// The glint's speed along the members (px/s; tokens `upshiftGlow`).
pub const GLINT_SPEED: f32 = 4000.0;
/// Its sharp front and long tail: distances at which it has fallen to 37 % (px).
const GLINT_FRONT: f32 = 16.0;
const GLINT_TAIL: f32 = 120.0;
/// Tails after which it has gone (under 1 %).
const TAILS: f32 = 2.2;
/// How long a shift made on the limiter keeps its glint for the frame the strobe stops (s).
const GLINT_WAIT_S: f32 = 0.25;

/// Which way a glint runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// The shift torque runs out of the hub into the car: an upshift.
    ToPads,
    /// And back: a downshift, and the start-up.
    ToHub,
}

/// A change through neutral still counts as one shift when the next gear is in this soon (s).
const THROUGH_NEUTRAL_S: f32 = 0.5;

/// Spots a change between two forward gears, never one into or out of neutral or reverse.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShiftWatch {
    /// The last forward gear and the seconds since it was left.
    last: Option<(u8, f32)>,
}

impl ShiftWatch {
    /// One frame; the shift that lands on it.
    pub fn update(&mut self, gear: Gear, dt: f32) -> Option<Flow> {
        match gear {
            Gear::Forward(now) => {
                let (from, _) = self.last.replace((now, 0.0))?;
                match now.cmp(&from) {
                    Ordering::Greater => Some(Flow::ToPads),
                    Ordering::Less => Some(Flow::ToHub),
                    Ordering::Equal => None,
                }
            }
            Gear::Neutral => {
                self.last = self
                    .last
                    .map(|(from, t)| (from, t + finite_or(dt, 0.0).max(0.0)))
                    .filter(|(_, t)| *t <= THROUGH_NEUTRAL_S);
                None
            }
            Gear::Reverse => {
                self.last = None;
                None
            }
        }
    }
}

/// The load-path glint: at most one in flight.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Glint {
    /// In flight: its way and the seconds since it left.
    run: Option<(Flow, f32)>,
    /// Kept back by the strobe: its way and the seconds it has waited.
    waiting: Option<(Flow, f32)>,
}

impl Glint {
    /// One frame. `cause` starts a glint on this very frame, unless the limiter's strobe runs
    /// (`strobing`): two lights must not flash at once, so it leaves on the frame the strobe
    /// stops. `len` is the length of the paths.
    pub fn update(&mut self, cause: Option<Flow>, strobing: bool, dt: f32, len: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        let older = |(flow, t): (Flow, f32)| (flow, t + dt);
        self.run = self
            .run
            .map(older)
            .filter(|(_, t)| t * GLINT_SPEED <= len + TAILS * GLINT_TAIL);
        self.waiting = match cause {
            Some(flow) => Some((flow, 0.0)),
            None => self.waiting.map(older).filter(|(_, t)| *t <= GLINT_WAIT_S),
        };
        if strobing {
            self.run = None;
        } else if let Some((flow, _)) = self.waiting.take() {
            self.run = Some((flow, 0.0));
        }
    }

    /// Its light (0..1) `s` px from the hub on a path `len` px long.
    pub fn light(&self, s: f32, len: f32) -> f32 {
        let Some((flow, t)) = self.run else {
            return 0.0;
        };
        let along = match flow {
            Flow::ToPads => s,
            Flow::ToHub => len - s,
        };
        let ahead = along - t * GLINT_SPEED;
        let reach = if ahead > 0.0 { GLINT_FRONT } else { GLINT_TAIL };
        (-(ahead / reach) * (ahead / reach)).exp()
    }

    /// The places along a path that trace its light, hub first: (px from the hub, light).
    pub fn trace(&self, len: f32) -> Option<[(f32, f32); 8]> {
        /// In reaches of the front (ahead of the crest) and of the tail (behind it).
        const AT: [f32; 8] = [-2.2, -1.4, -0.8, -0.35, 0.0, 0.6, 1.2, 2.2];
        let (flow, t) = self.run?;
        let mut out = AT.map(|at| {
            let along = t * GLINT_SPEED + at * if at > 0.0 { GLINT_FRONT } else { GLINT_TAIL };
            let s = match flow {
                Flow::ToPads => along,
                Flow::ToHub => len - along,
            };
            (s, self.light(s, len))
        });
        if flow == Flow::ToHub {
            out.reverse();
        }
        Some(out)
    }

    pub fn running(&self) -> bool {
        self.run.is_some()
    }
}

/// The casting's parallax (tokens `parallax`: bezel 4 px per g at 12 rad/s; the brief stops it at
/// 4 px).
const SWAY_PER_G: f32 = 4.0;
const SWAY_MAX: f32 = 4.0;
const SWAY_OMEGA: f32 = 12.0;

/// The casting and all that is fixed to it, sliding in front of the figures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sway {
    spring: Spring,
    moving: bool,
}

impl Sway {
    pub fn new() -> Self {
        Self {
            spring: Spring::new(SpringSpec::critical(TAU / SWAY_OMEGA), 0.0),
            moving: false,
        }
    }

    /// A right-hand corner throws the casting to the left.
    fn place(g_lat: f32) -> f32 {
        (-SWAY_PER_G * finite_or(g_lat, 0.0)).clamp(-SWAY_MAX, SWAY_MAX)
    }

    pub fn update(&mut self, g_lat: f32, dt: f32) {
        let before = self.spring.value();
        let now = self.spring.update(Self::place(g_lat), dt);
        self.moving = (now - before).abs() > STILL;
    }

    pub fn snap(&mut self, g_lat: f32) {
        self.spring.reset(Self::place(g_lat));
        self.moving = false;
    }

    /// To the right (px).
    pub fn px(&self) -> f32 {
        self.spring.value()
    }

    pub fn animating(&self) -> bool {
        self.moving
    }
}

/// How long a warning stands after its cause has gone (s): however the slip chatters, it comes and
/// goes at most 2.8 times a second (WCAG 2.3.1 allows three).
const HOLD_S: f32 = 0.35;

/// A value that rises at once and falls only once it has been lower for [`HOLD_S`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PeakHold<T> {
    shown: T,
    /// Seconds spent under it.
    under: f32,
}

impl<T: Copy + PartialOrd> PeakHold<T> {
    pub fn update(&mut self, now: T, dt: f32) -> T {
        self.under = if now < self.shown {
            self.under + finite_or(dt, 0.0).max(0.0)
        } else {
            0.0
        };
        if now >= self.shown || self.under >= HOLD_S {
            *self = Self { shown: now, under: 0.0 };
        }
        self.shown
    }

    pub fn shown(&self) -> T {
        self.shown
    }

    /// It will fall by itself.
    pub fn holding(&self) -> bool {
        self.under > 0.0
    }
}

/// A lamp's decay (s; tokens: a release within 50 ms) and the level at which it is out.
const LAMP_TAU: f32 = 0.025;
const LAMP_OUT: f32 = 1e-3;

/// A lamp's light.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lamp {
    cause: PeakHold<bool>,
    level: f32,
}

impl Lamp {
    pub fn update(&mut self, on: bool, dt: f32) {
        let falling = self.level * (-finite_or(dt, 0.0).max(0.0) / LAMP_TAU).exp();
        self.level = if self.cause.update(on, dt) {
            1.0
        } else if falling < LAMP_OUT {
            0.0
        } else {
            falling
        };
    }

    /// On or off with no hold and no decay: LIM, one of the rev display's parts, ends with the
    /// others.
    pub fn set(&mut self, on: bool) {
        *self = Self {
            cause: PeakHold::default(),
            level: if on { 1.0 } else { 0.0 },
        };
    }

    pub fn level(&self) -> f32 {
        self.level
    }

    pub fn animating(&self) -> bool {
        self.cause.holding() || (self.level > 0.0 && self.level < 1.0)
    }
}

/// The start-up's length (s) and where its light starts, from the light's own place (degrees).
const BOOT_S: f32 = 0.6;
const BOOT_FROM_DEG: f32 = -25.0;

/// The start-up: the light comes up the casting from the left, and a glint runs from the pads into
/// the hub. It plays once, at the first race start the dash has waited for. A dash built while
/// racing (every change of view builds one) is spent from its first frame, so no pause, rewind or
/// closed OSD plays it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Boot {
    /// `None` before the first frame, then whether it may still play.
    ready: Option<bool>,
    t: Option<f32>,
}

impl Boot {
    /// One frame; true on the frame it starts. With `reduced_flash` it is spent unseen.
    pub fn update(&mut self, race_on: bool, reduced_flash: bool, dt: f32) -> bool {
        let ready = *self.ready.get_or_insert(!race_on);
        self.t = self
            .t
            .map(|t| t + finite_or(dt, 0.0).max(0.0))
            .filter(|t| *t < BOOT_S && race_on);
        if !(ready && race_on) {
            return false;
        }
        self.ready = Some(false);
        if !reduced_flash {
            self.t = Some(0.0);
        }
        !reduced_flash
    }

    /// How far the light still is from its place (radians), slowing into it.
    pub fn swing(&self) -> f32 {
        self.t.map_or(0.0, |t| {
            let left = 1.0 - t / BOOT_S;
            deg(BOOT_FROM_DEG) * left * left * left
        })
    }

    pub fn running(&self) -> bool {
        self.t.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::super::geom::LoadPath;
    use super::*;
    use crate::review::{held_sequence_frame, sequence_frame, HELD_LIMITER_FRAMES, HELD_SHIFT_FRAMES, SEQUENCE_DT};
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{SignalSmoother, Tokens};

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    fn palette() -> Palette {
        Palette::family(&Tokens::default(), "raceDash")
    }

    /// Plays a 60 Hz packet sequence on a `hz` screen; `each` sees the packet's index, the
    /// signals and the rev display.
    fn play(
        packets: u32,
        packet: impl Fn(u32) -> FH6TelemetryData,
        hz: f32,
        style: LimiterStyle,
        mut each: impl FnMut(u32, &Signals, &Rev),
    ) {
        let (cfg, tokens, pal) = (AppConfig::default(), Tokens::default(), palette());
        let mut smoother = SignalSmoother::new();
        let mut rev = Rev::new();
        let dt = 1.0 / hz;
        let frames = (packets as f32 * SEQUENCE_DT * hz).round() as u32;
        for f in 0..frames {
            let i = ((f as f32 + 0.01) * dt / SEQUENCE_DT) as u32;
            let sig = smoother.update(&packet(i), &cfg, &tokens, dt);
            rev.update(&sig, &pal, f as f32 * dt, dt, style);
            each(i, &sig, &rev);
        }
    }

    #[test]
    fn every_stage_lands_on_its_own_frame_and_ends_on_it() {
        let pal = palette();
        for hz in RATES {
            play(60, sequence_frame, hz, LimiterStyle::Strobe, |i, sig, rev| {
                let want = if sig.on_limiter {
                    RevState::Limiter
                } else if sig.limiter_held || sig.rpm >= sig.shift_rpm {
                    RevState::Shift
                } else if i < 10 {
                    RevState::Rest
                } else {
                    // Between the shift point's release and the crossing, either look is right.
                    if sig.rpm < sig.shift_rpm - SHIFT_HYST_RPM {
                        assert!(
                            !rev.lamp(),
                            "{hz} Hz packet {i}: the lamp stays on under the shift point"
                        );
                    }
                    rev.state()
                };
                assert_eq!(rev.state(), want, "{hz} Hz packet {i} at {} rpm", sig.rpm);
                let lit = (0..WINDOWS).filter(|w| rev.lit(*w, &pal)).count();
                match want {
                    RevState::Rest => assert_eq!(lit, 0),
                    RevState::Shift | RevState::Limiter => assert_eq!(lit, WINDOWS),
                    RevState::BuildUp => assert!(lit >= 2 && lit.is_multiple_of(2)),
                }
            });
        }
    }

    #[test]
    fn a_held_shift_is_steady_and_only_the_limiter_strobes() {
        let pal = palette();
        for hz in RATES {
            let (mut on, mut off, mut first) = (0, 0, None);
            play(
                96,
                |i| held_sequence_frame(i, 8700.0),
                hz,
                LimiterStyle::Strobe,
                |i, _, rev| {
                    if HELD_SHIFT_FRAMES.contains(&i) {
                        assert_eq!(rev.state(), RevState::Shift, "{hz} Hz packet {i}");
                        assert_eq!(rev.strobe(&pal), 0.0);
                        assert!(!rev.animating(), "{hz} Hz packet {i}: a held shift is still");
                    }
                    if rev.state() == RevState::Limiter {
                        first.get_or_insert(rev.strobe(&pal));
                    }
                    if HELD_LIMITER_FRAMES.contains(&i) {
                        assert_eq!(rev.state(), RevState::Limiter, "{hz} Hz packet {i}");
                        if rev.strobe(&pal) > 0.5 {
                            on += 1;
                        } else {
                            off += 1;
                        }
                    }
                },
            );
            assert_eq!(first, Some(1.0), "{hz} Hz: the strobe starts lit");
            // 0.45 s of 10 Hz at half duty.
            let share = on as f32 / (on + off) as f32;
            assert!((0.35..=0.65).contains(&share), "{hz} Hz: lit {share}");
        }
    }

    #[test]
    fn two_seconds_past_the_shift_point_never_look_like_the_limiter() {
        // RL7: the limiter's look comes from the limiter, never from time.
        let held = |i: u32| held_sequence_frame(HELD_SHIFT_FRAMES.start + i % 30, 8700.0);
        play(120, held, 120.0, LimiterStyle::Strobe, |i, sig, rev| {
            assert!(!sig.on_limiter, "packet {i} at {} rpm", sig.rpm);
            assert_eq!(rev.state(), RevState::Shift, "packet {i}");
        });
    }

    #[test]
    fn reduced_flash_breathes_and_never_goes_dark() {
        let pal = palette();
        play(
            96,
            |i| held_sequence_frame(i, 8700.0),
            60.0,
            LimiterStyle::Breath,
            |_, _, rev| {
                if rev.state() == RevState::Limiter {
                    assert!(rev.strobe(&pal) >= 0.6 - 1e-3, "40 % deep at most");
                }
            },
        );
    }

    #[test]
    fn the_shift_point_never_comes_after_the_limiter() {
        // RL6 and RL15: every OSD shift point, on slow and fast engines.
        let (tokens, pal) = (Tokens::default(), palette());
        for limiter in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0] {
            for pct in [None, Some(0.80), Some(0.97), Some(1.0)] {
                let cfg = AppConfig {
                    shift_point_pct: pct,
                    ..AppConfig::default()
                };
                let mut smoother = SignalSmoother::new();
                let mut rev = Rev::new();
                let mut lamp = false;
                for k in 0..=400 {
                    let data = FH6TelemetryData {
                        is_race_on: 1,
                        engine_max_rpm: limiter,
                        current_engine_rpm: limiter * k as f32 / 400.0,
                        gear: 3,
                        ..Default::default()
                    };
                    let sig = smoother.update(&data, &cfg, &tokens, 1.0 / 120.0);
                    rev.update(&sig, &pal, 0.0, 1.0 / 120.0, LimiterStyle::Strobe);
                    assert!(
                        rev.lamp() || !lamp,
                        "{limiter} rpm, {pct:?}: the lamp went out on a pull"
                    );
                    assert!(rev.lamp() || !sig.on_limiter);
                    lamp = rev.lamp();
                }
                assert_eq!(rev.state(), RevState::Limiter, "{limiter} rpm, {pct:?}");
            }
        }
    }

    #[test]
    fn with_no_shift_cue_only_the_limiter_shows() {
        let (tokens, pal) = (Tokens::default(), palette());
        let cfg = AppConfig::default();
        let mut smoother = SignalSmoother::new();
        let mut rev = Rev::new();
        for i in 0..96 {
            let mut sig = smoother.update(&held_sequence_frame(i, 8700.0), &cfg, &tokens, SEQUENCE_DT);
            sig.no_shift_cue = true;
            rev.update(&sig, &pal, i as f32 * SEQUENCE_DT, SEQUENCE_DT, LimiterStyle::Strobe);
            let want = if sig.on_limiter {
                RevState::Limiter
            } else if sig.limiter_held {
                RevState::Shift
            } else {
                RevState::Rest
            };
            assert_eq!(rev.state(), want, "frame {i}");
        }
    }

    #[test]
    fn the_windows_go_dark_and_still_after_a_lift() {
        let pal = palette();
        let mut rev = Rev::new();
        let at = |rpm: f32| Signals {
            rpm,
            shift_rpm: 8439.0,
            ..Signals::default()
        };
        rev.update(&at(8000.0), &pal, 0.0, SEQUENCE_DT, LimiterStyle::Strobe);
        assert!(rev.lit(0, &pal));
        for f in 0..12 {
            rev.update(&at(900.0), &pal, 0.0, SEQUENCE_DT, LimiterStyle::Strobe);
            if f >= 6 {
                assert_eq!(rev.state(), RevState::Rest, "frame {f} after the lift");
                assert!((0..WINDOWS).all(|i| !rev.lit(i, &pal)) && !rev.animating());
            }
        }
    }

    /// Where the glint is brightest on a path `len` px long, if it shows at all.
    fn brightest(g: &Glint, len: f32) -> Option<f32> {
        (0..=100)
            .map(|k| len * (k as f32 / 100.0))
            .filter(|s| g.light(*s, len) > 0.02)
            .max_by(|a, b| g.light(*a, len).total_cmp(&g.light(*b, len)))
    }

    #[test]
    fn only_a_change_between_forward_gears_is_a_shift() {
        use Gear::{Forward, Neutral, Reverse};
        let run = |gears: &[(Gear, u32)]| {
            let mut w = ShiftWatch::default();
            let mut seen = Vec::new();
            for (gear, frames) in gears {
                for _ in 0..*frames {
                    seen.extend(w.update(*gear, SEQUENCE_DT));
                }
            }
            seen
        };
        assert_eq!(run(&[(Forward(3), 5), (Forward(4), 5)]), [Flow::ToPads]);
        assert_eq!(run(&[(Forward(6), 5), (Forward(5), 5), (Forward(5), 5)]), [Flow::ToHub]);
        assert!(run(&[(Neutral, 5), (Forward(1), 5), (Neutral, 60)]).is_empty());
        assert!(run(&[(Reverse, 5), (Forward(1), 5), (Reverse, 5), (Forward(2), 5)]).is_empty());
        // The box passes neutral on its way: one shift, on the frame the gear is in.
        assert_eq!(run(&[(Forward(2), 5), (Neutral, 9), (Forward(3), 5)]), [Flow::ToPads]);
        assert!(run(&[(Forward(2), 5), (Neutral, 40), (Forward(3), 5)]).is_empty());
    }

    #[test]
    fn a_glint_leaves_on_its_own_frame_and_runs_to_the_far_end() {
        let len = LoadPath::both()[0].length();
        for hz in RATES {
            for (flow, start, end) in [(Flow::ToPads, 0.0, len), (Flow::ToHub, len, 0.0)] {
                let mut g = Glint::default();
                g.update(Some(flow), false, 1.0 / hz, len);
                assert_eq!(brightest(&g, len), Some(start), "{hz} Hz {flow:?}: the first frame");
                let (mut frames, mut last) = (0, start);
                while g.running() {
                    if let Some(at) = brightest(&g, len) {
                        assert!((at - end).abs() <= (last - end).abs() + 1e-3, "it never turns back");
                        last = at;
                    }
                    g.update(None, false, 1.0 / hz, len);
                    frames += 1;
                    assert!(frames < 200, "it ends");
                }
                assert!((last - end).abs() < 1e-3, "{hz} Hz {flow:?}: it reaches the far end");
                let secs = frames as f32 / hz;
                assert!((len / GLINT_SPEED..0.25).contains(&secs), "{hz} Hz: {secs} s");
            }
        }
    }

    #[test]
    fn eight_places_trace_the_glint_from_the_hub_outwards() {
        let len = LoadPath::both()[0].length();
        for flow in [Flow::ToPads, Flow::ToHub] {
            let mut g = Glint::default();
            assert!(g.trace(len).is_none());
            g.update(Some(flow), false, SEQUENCE_DT, len);
            for _ in 0..3 {
                g.update(None, false, SEQUENCE_DT, len);
            }
            let trace = g.trace(len).expect("in flight");
            assert!(trace.windows(2).all(|w| w[0].0 < w[1].0), "hub first: {trace:?}");
            // Straight lines between them stay close to the light itself.
            for w in trace.windows(2) {
                for k in 0..=4 {
                    let t = k as f32 / 4.0;
                    let s = w[0].0 + (w[1].0 - w[0].0) * t;
                    let line = w[0].1 + (w[1].1 - w[0].1) * t;
                    assert!((line - g.light(s, len)).abs() < 0.09, "{flow:?} at {s}: {line}");
                }
            }
            assert!(trace[0].1 < 0.01 && trace[7].1 < 0.01, "dark at both ends");
        }
    }

    #[test]
    fn the_strobe_keeps_a_glint_back_until_it_stops() {
        let len = LoadPath::both()[0].length();
        // A shift made on the limiter: the revs fall three frames later.
        let mut g = Glint::default();
        g.update(Some(Flow::ToPads), true, SEQUENCE_DT, len);
        for _ in 0..3 {
            assert!(!g.running(), "none under the strobe");
            g.update(None, true, SEQUENCE_DT, len);
        }
        g.update(None, false, SEQUENCE_DT, len);
        assert_eq!(brightest(&g, len), Some(0.0), "it leaves the hub as the strobe stops");
        // One that waits too long is old news.
        let mut g = Glint::default();
        g.update(Some(Flow::ToPads), true, SEQUENCE_DT, len);
        for _ in 0..30 {
            g.update(None, true, SEQUENCE_DT, len);
        }
        g.update(None, false, SEQUENCE_DT, len);
        assert!(!g.running());
    }

    #[test]
    fn the_casting_leans_out_of_a_corner_without_overshoot() {
        for hz in RATES {
            let mut s = Sway::new();
            let mut last = 0.0;
            for _ in 0..(hz as u32) {
                s.update(0.5, 1.0 / hz);
                assert!(s.px() <= last + 1e-6 && s.px() >= -2.0 - 1e-4, "{hz} Hz: {}", s.px());
                last = s.px();
            }
            assert!(
                (s.px() + 2.0).abs() < 0.01,
                "0.5 g to the right moves it 2 px to the left"
            );
            assert!(!s.animating());
            s.snap(-9.0);
            assert_eq!(s.px(), SWAY_MAX, "4 px at most");
            s.update(f32::NAN, 1.0 / hz);
            assert!(s.px().is_finite());
        }
    }

    #[test]
    fn a_lamp_is_full_at_once_and_out_for_good() {
        for hz in RATES {
            let mut l = Lamp::default();
            l.update(true, 1.0 / hz);
            assert_eq!(l.level(), 1.0);
            assert!(!l.animating(), "steady while its cause lasts");
            let mut secs = 0.0;
            while l.level() > 0.0 {
                l.update(false, 1.0 / hz);
                secs += 1.0 / hz;
                assert!(l.level() == 0.0 || l.animating());
                assert!(secs < 1.0, "it goes out");
            }
            assert!(secs > HOLD_S && secs < HOLD_S + 0.25, "{hz} Hz: {secs} s");
            assert!(!l.animating());
        }
        let mut l = Lamp::default();
        l.set(true);
        assert_eq!(l.level(), 1.0);
        l.set(false);
        assert!(l.level() == 0.0 && !l.animating(), "LIM ends on its frame");
    }

    #[test]
    fn chattering_slip_never_flashes_three_times_a_second() {
        // The worst case: the cause comes back the moment the warning lets go.
        for hz in RATES {
            let mut hold = PeakHold::<u8>::default();
            let (mut last, mut rises) = (0, 0);
            for _ in 0..(10.0 * hz) as u32 {
                let shown = hold.update(u8::from(last == 0) * 2, 1.0 / hz);
                rises += u32::from(shown > last);
                last = shown;
            }
            assert!(rises <= 30, "{hz} Hz: {rises} in 10 s");
        }
        // A worse value shows at once; a better one waits.
        let mut hold = PeakHold::<u8>::default();
        assert_eq!(hold.update(1, SEQUENCE_DT), 1);
        assert_eq!(hold.update(2, SEQUENCE_DT), 2);
        assert_eq!(hold.update(1, SEQUENCE_DT), 2);
        assert!(hold.holding());
        for _ in 0..30 {
            hold.update(1, SEQUENCE_DT);
        }
        assert!(hold.shown() == 1 && !hold.holding());
    }

    #[test]
    fn the_start_up_plays_once_and_only_for_a_start_it_waited_for() {
        let step = |b: &mut Boot, race: bool| b.update(race, false, SEQUENCE_DT);
        // Built in the pits: it plays at the start, within a second, and never again.
        let mut b = Boot::default();
        assert!(!step(&mut b, false) && !step(&mut b, false) && b.swing() == 0.0);
        assert!(step(&mut b, true));
        assert!((b.swing() - deg(BOOT_FROM_DEG)).abs() < 1e-6);
        let (mut frames, mut last) = (0, b.swing());
        while b.running() {
            assert!(!step(&mut b, true));
            assert!(b.swing() >= last, "the light only comes up");
            last = b.swing();
            frames += 1;
            assert!(frames <= 60, "over within a second");
        }
        assert!(
            !step(&mut b, false) && !step(&mut b, true),
            "a pause does not play it again"
        );
        // Built while racing: a pause does not play it.
        let mut b = Boot::default();
        assert!(!step(&mut b, true) && !step(&mut b, false) && !step(&mut b, true));
        // Reduced flash leaves it out, for good.
        let mut b = Boot::default();
        assert!(!b.update(false, true, SEQUENCE_DT) && !b.update(true, true, SEQUENCE_DT));
        assert!(!b.running() && !step(&mut b, true));
    }
}
