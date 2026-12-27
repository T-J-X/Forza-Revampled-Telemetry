//! How the floodlit dial moves. No painter in here, so every rule below has a test that needs no
//! GPU.
//!
//! - [`RevLatch`]: which rev stage the instrument shows, on the frame the data says so.
//! - [`Flood`]: the six lamps hidden in the lip, which turn from blue to amber one after another
//!   before the shift point and jump to gold at it; the inner wall, red on the limiter; the ring
//!   that closes round the gear cap; and the one lamp window at 12 o'clock, the only part that ever
//!   flashes.
//! - [`Needle`]: a light aluminium hand on a spring. It never reads past the data, rests on the
//!   peak of a bounce off the limiter, does not lead for a moment after a gear change, and stands
//!   still while the engine only wobbles.
//! - [`Held`]: a figure that rests on that same peak, so no digit flickers on the limiter.
//!
//! On the limiter only the lamp at 12 o'clock follows the cut itself ([`Signals::limiter_light_on`]).
//! Everything else follows the shared limiter look ([`Signals::limiter_held`]), which lasts through
//! the bounce of an engine that drops out of the limiter state eight times a second.
use fh6_kit::{Gear, Hysteresis, LimiterStyle, Signals, Spring, Strobe, StrobeClock, Tokens};

/// The build-up starts at this share of the shift rpm.
const BUILD_UP_FROM: f32 = 0.9;
/// The lamps in the lip, in the order of the plate's light pictures: 326, 62, 96, 178, 208 and
/// 292 degrees clockwise from 12.
pub(super) const LAMPS: usize = 6;
/// Where in the build-up (0 to 1) each lamp starts to turn amber: from the top down.
const TURNS_AT: [f32; LAMPS] = [0.0, 0.12, 0.34, 0.72, 0.60, 0.28];
/// How much of the build-up one lamp takes to turn.
const TURN: f32 = 0.28;
/// The lamps' common level at rest, at the shift point (the brightest steady state) and on the
/// limiter, where the flashing lamp is the brightest thing. Through the build-up they only change
/// colour, so that the shift is one clear step in light.
const LEVEL_REST: f32 = 0.62;
/// See [`LEVEL_REST`].
const LEVEL_SHIFT: f32 = 1.45;
/// See [`LEVEL_REST`].
const LEVEL_LIMITER: f32 = 0.80;
/// The shift lifts the wall under the lip by this share more than the rest.
const RIM: f32 = 0.12;
/// The rendered light follows the lamps at this share of their pace.
const EXPOSURE: f32 = 0.5;
/// A lamp that goes out loses 63% of its light in this time (s): the tokens' `shiftLights`.
const RELEASE_TAU: f32 = 0.025;
/// A fading lamp is out once it is this close to its goal, so the dash comes to rest.
const OUT: f32 = 1e-4;
/// The dark half of the strobe keeps this share of the light, so a still never looks like idle.
const DARK_HALF: f32 = 0.2;

/// A drop smaller than this (rpm) near the limiter is a bounce off it.
const BOUNCE_BAND: f32 = 200.0;
/// A bounce keeps its peak exactly still for this long (s) after the last peak...
const PEAK_HOLD_S: f32 = 0.1;
/// ...then the peak sinks this fast (rpm/s) toward the data.
const PEAK_SINK: f32 = 400.0;
/// The needle does not lead the data for this long (s) after a gear change.
const SHIFT_LEAD_OFF_S: f32 = 0.15;
/// The needle rests once it is this close to its goal (rpm): 0.04 px at its tip.
const AT_REST_RPM: f32 = 0.4;

/// `v`, or 0 when it is not a number.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The rev stage the instrument shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Stage {
    /// Under the build-up: blue light.
    #[default]
    Rest,
    /// The last tenth before the shift point: the lamps turn amber one by one, the ring closes.
    BuildUp,
    /// At the shift point: all gold, steady, the brightest state.
    Shift,
    /// On the limiter: the wall red and steady, the lamp at 12 o'clock flashing.
    Limiter,
}

/// The shift latch: on at the shift rpm, off once the rpm falls the hysteresis under it. The
/// limiter has its own latch and hold in [`Signals::limiter_held`].
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct RevLatch {
    shift: bool,
}

impl RevLatch {
    /// This frame's stage. The limiter shows in every gear; the build-up and the shift only where
    /// there is a gear to shift to ([`Signals::no_shift_cue`], RL17).
    pub(super) fn update(&mut self, sig: &Signals, hysteresis_rpm: f32) -> Stage {
        let cue = !sig.no_shift_cue && sig.shift_rpm > 1.0;
        let slack = if self.shift { hysteresis_rpm.max(0.0) } else { 0.0 };
        self.shift = cue && sig.rpm >= sig.shift_rpm - slack;
        if sig.limiter_held {
            Stage::Limiter
        } else if self.shift {
            Stage::Shift
        } else if cue && sig.rpm >= sig.shift_rpm * BUILD_UP_FROM {
            Stage::BuildUp
        } else {
            Stage::Rest
        }
    }
}

/// How far the build-up has come, 0 to 1 (1 from the shift point on).
pub(super) fn build_up(stage: Stage, rpm: f32, shift_rpm: f32) -> f32 {
    match stage {
        Stage::Rest => 0.0,
        Stage::BuildUp => {
            let from = shift_rpm * BUILD_UP_FROM;
            ((rpm - from) / (shift_rpm - from).max(1.0)).clamp(0.0, 1.0)
        }
        Stage::Shift | Stage::Limiter => 1.0,
    }
}

/// How amber lamp `i` is at `t` of the build-up: a soft turn from 0 to 1.
fn amber_at(i: usize, t: f32) -> f32 {
    let u = ((t - TURNS_AT[i]) / TURN).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A lamp's next level: up at once, down on [`RELEASE_TAU`], landing exactly on `goal`.
fn lamp(shown: f32, goal: f32, dt: f32) -> f32 {
    if goal >= shown {
        return goal;
    }
    let next = goal + (shown - goal) * (-dt / RELEASE_TAU).exp();
    if next - goal < OUT {
        goal
    } else {
        next
    }
}

/// All the light on the dial.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Flood {
    /// How amber each lamp is: 0 blue, 1 amber.
    pub(super) amber: [f32; LAMPS],
    /// The lamps' common level.
    pub(super) level: f32,
    /// How far the ring round the gear cap has closed, 0 to 1.
    pub(super) ring: f32,
    /// How red the inner wall is, 0 to 1.
    pub(super) red: f32,
    /// The lamp window at 12 o'clock: 0 dark, 1 white-hot.
    pub(super) beacon: f32,
    clock: StrobeClock,
    fading: bool,
}

impl Flood {
    /// Advances by `dt`. Light has no inertia, so every lamp takes a rising level at once; a
    /// falling one decays. `snap` takes this frame's state as it is.
    pub(super) fn update(&mut self, stage: Stage, sig: &Signals, dt: f32, style: LimiterStyle, snap: bool) {
        // With no decay time every lamp lands on its goal at once.
        let dt = if snap { f32::INFINITY } else { finite(dt).max(0.0) };
        let t = build_up(stage, sig.rpm, sig.shift_rpm);
        self.ring = t;
        let level = match stage {
            Stage::Rest | Stage::BuildUp => LEVEL_REST,
            Stage::Shift => LEVEL_SHIFT,
            Stage::Limiter => LEVEL_LIMITER,
        };
        let limiter = stage == Stage::Limiter;
        let red = if limiter { 1.0 } else { 0.0 };
        self.level = lamp(self.level, level, dt);
        self.red = lamp(self.red, red, dt);
        let mut fading = self.level != level || self.red != red;
        for (i, shown) in self.amber.iter_mut().enumerate() {
            let goal = amber_at(i, t);
            *shown = lamp(*shown, goal, dt);
            fading |= *shown != goal;
        }
        // The flashing lamp answers to the cut itself. One that breathes or stands lit holds with
        // the rest of the limiter look: the engine's bounce would make it flash.
        let runs = limiter && sig.limiter_light_on(style);
        self.clock.update(runs, if snap { 0.0 } else { dt });
        self.beacon = if limiter {
            Strobe::LIMITER
                .limiter_light(&self.clock, self.clock.t(), style)
                .max(DARK_HALF)
        } else {
            lamp(self.beacon, 0.0, dt)
        };
        self.fading = fading || (!limiter && self.beacon > 0.0);
    }

    /// How far the lamps shine past any other state, 0 to 1 at the shift point: there their light
    /// pales, from amber to gold.
    pub(super) fn glare(&self) -> f32 {
        ((self.level - LEVEL_LIMITER) / (LEVEL_SHIFT - LEVEL_LIMITER)).clamp(0.0, 1.0)
    }

    /// How much brighter the wall under the lip is than the lamps' level: only the shift lifts it.
    pub(super) fn rim(&self) -> f32 {
        1.0 + RIM * self.glare()
    }

    /// How far the rendered light is held back as the lamps get brighter than at rest, as a camera's
    /// exposure would: drawn in full, the shift's amber would lose its colour.
    pub(super) fn exposure(&self) -> f32 {
        1.0 / (1.0 + EXPOSURE * (self.level - LEVEL_REST))
    }

    /// True while all six lamps shine in one colour: always, but for the build-up to the shift.
    pub(super) fn one_colour(&self) -> bool {
        let [first, ..] = self.amber;
        self.amber.iter().all(|a| (a - first).abs() < 1e-3)
    }

    /// True while a lamp flashes or fades.
    pub(super) fn animating(&self) -> bool {
        self.fading || self.clock.running()
    }
}

/// The peak of a bounce off the limiter.
#[derive(Debug, Clone, Copy, Default)]
struct Peak {
    rpm: f32,
    since: f32,
    /// Time left in which the needle does not lead (s).
    calm: f32,
}

impl Peak {
    /// The rpm the needle goes for and how fast that moves (rpm/s).
    fn feed(&mut self, rpm: f32, rate: f32, limiter: f32, dt: f32) -> (f32, f32) {
        let near = limiter > BOUNCE_BAND && rpm >= limiter - BOUNCE_BAND;
        let drop = self.rpm - rpm;
        if near && drop > 0.0 && drop < BOUNCE_BAND {
            self.since += dt;
            if self.since > PEAK_HOLD_S {
                self.rpm = (self.rpm - PEAK_SINK * dt).max(rpm);
            }
            self.calm = PEAK_HOLD_S;
        } else {
            // A lift or an upshift ends the hold at once.
            self.calm = if near && drop < BOUNCE_BAND {
                (self.calm - dt).max(0.0)
            } else {
                0.0
            };
            self.rpm = rpm;
            self.since = 0.0;
        }
        (self.rpm, if self.calm > 0.0 { 0.0 } else { rate })
    }
}

/// Takes the wobble of an engine held at one speed out of the needle's goal: while the revs turn
/// round with every new value, the goal is the middle of the last two. A real turn is half a step
/// behind for one frame.
#[derive(Debug, Clone, Copy, Default)]
struct Steady {
    value: f32,
    /// The value before that one.
    before: f32,
    step: f32,
    turned: bool,
}

impl Steady {
    /// On `value` at once. `step` 0 means that the next change is never a turn.
    fn on(value: f32) -> Self {
        Self {
            value,
            before: value,
            ..Self::default()
        }
    }

    fn feed(&mut self, value: f32) -> f32 {
        let step = value - self.value;
        if step != 0.0 {
            self.turned = step * self.step < 0.0;
            (self.before, self.value, self.step) = (self.value, value, step);
        }
        if self.turned {
            0.5 * (self.before + self.value)
        } else {
            self.value
        }
    }
}

/// The rev needle, in rpm.
#[derive(Debug, Clone, Copy)]
pub(super) struct Needle {
    spring: Spring,
    shown: f32,
    goal: f32,
    peak: Peak,
    steady: Steady,
    gear: Gear,
    since_shift: f32,
}

impl Needle {
    /// A needle at rest on 0, on the tokens' `needle` spring.
    pub(super) fn new(tokens: &Tokens) -> Self {
        Self {
            spring: Spring::new(tokens.springs.needle, 0.0),
            shown: 0.0,
            goal: 0.0,
            peak: Peak::default(),
            steady: Steady::default(),
            gear: Gear::default(),
            since_shift: SHIFT_LEAD_OFF_S,
        }
    }

    /// Advances by `dt`. `snap` puts the needle on the data at once: the first frame, a change of
    /// the race flag, or a dash that was hidden.
    pub(super) fn update(&mut self, sig: &Signals, dt: f32, snap: bool) {
        let dt = finite(dt).max(0.0);
        let rpm = finite(sig.rpm).max(0.0);
        if snap {
            self.gear = sig.gear;
            self.since_shift = SHIFT_LEAD_OFF_S;
            self.peak = Peak::default();
        } else if self.gear != sig.gear {
            self.gear = sig.gear;
            self.since_shift = 0.0;
            // The rpm that follows is the new gear's, never a bounce or a wobble.
            self.peak = Peak::default();
            self.steady = Steady::on(self.steady.value);
        } else {
            self.since_shift = (self.since_shift + dt).min(SHIFT_LEAD_OFF_S);
        }
        let limiter = if sig.limiter_rpm > 1.0 {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        let (goal, rate) = self.peak.feed(rpm, finite(sig.rpm_rate), finite(limiter), dt);
        if snap {
            self.steady = Steady::on(goal);
        }
        let goal = self.steady.feed(goal);
        self.goal = goal;
        if snap {
            self.spring.reset(goal);
            self.shown = goal;
            return;
        }
        let way = goal - self.shown;
        // Against the limiter it lies on the peak at once: ringing round it would read as a
        // flicker.
        if self.peak.calm > 0.0 && way.abs() < BOUNCE_BAND {
            self.spring.reset(goal);
            self.shown = goal;
            return;
        }
        // The data has turned round: the needle stops where it is and follows, instead of
        // swinging on.
        if self.spring.velocity() * way < 0.0 {
            self.spring.reset(self.shown);
        }
        // It leads only toward the data, not while a gear change settles and not with a wobble.
        let lead = self.since_shift >= SHIFT_LEAD_OFF_S && !self.steady.turned && rate * way > 0.0;
        let next = self.spring.update_tracking(goal, if lead { rate } else { 0.0 }, dt);
        // Between its last place and the data, never past either.
        self.shown = next.clamp(self.shown.min(goal), self.shown.max(goal));
    }

    /// What the needle reads (rpm).
    pub(super) fn rpm(&self) -> f32 {
        self.shown
    }

    /// True while it moves.
    pub(super) fn animating(&self) -> bool {
        (self.shown - self.goal).abs() > AT_REST_RPM || !self.spring.settled(self.goal, AT_REST_RPM)
    }
}

/// A figure that rests on its highest value while the engine bounces off the limiter, as the
/// needle does, and otherwise changes only when the value has moved far enough.
#[derive(Debug, Clone)]
pub(super) struct Held {
    shown: Hysteresis,
    top: f32,
    figure: i64,
}

impl Held {
    /// A figure whose digits change once the value is `step` away from the one on show.
    pub(super) fn new(step: f32) -> Self {
        Self {
            shown: Hysteresis::new(0.0, step),
            top: 0.0,
            figure: 0,
        }
    }

    /// The figure for `value`, between 0 and `most`. With `rest` it only climbs.
    pub(super) fn update(&mut self, value: f32, rest: bool, most: i64) -> i64 {
        let value = finite(value).max(0.0);
        self.top = if rest { self.top.max(value) } else { value };
        self.figure = self.shown.update(self.top).clamp(0, most);
        self.figure
    }

    /// The figure on show.
    pub(super) fn figure(&self) -> i64 {
        self.figure
    }

    /// The value behind it, for the bar beside the figure: it rests when the figure does.
    pub(super) fn value(&self) -> f32 {
        self.top
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::t50_floodlit::T50Floodlit;
    use crate::review::{self, RevsPhase, REVS_BOUNCE_PHASES, SEQUENCE_DT};
    use fh6_core::config::AppConfig;
    use fh6_core::telemetry::FH6TelemetryData;
    use fh6_core::ClusterTheme;
    use fh6_kit::SignalSmoother;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    fn tokens() -> Tokens {
        Tokens::default()
    }

    /// A pull in 4th on the review car: shift at 8,447, limiter at 8,700.
    fn at(rpm: f32, gear: u8) -> Signals {
        Signals {
            race_on: true,
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8447.0,
            on_limiter: rpm >= 8570.0,
            limiter_held: rpm >= 8570.0,
            gear: Gear::Forward(gear),
            ..Signals::default()
        }
    }

    #[test]
    fn each_stage_lands_on_the_frame_the_data_crosses() {
        let mut latch = RevLatch::default();
        let mut stage = |rpm| latch.update(&at(rpm, 4), 120.0);
        assert_eq!(stage(7600.0), Stage::Rest);
        assert_eq!(stage(7603.0), Stage::BuildUp);
        assert_eq!(stage(8446.0), Stage::BuildUp);
        assert_eq!(stage(8447.0), Stage::Shift);
        assert_eq!(stage(8328.0), Stage::Shift, "inside the hysteresis");
        assert_eq!(stage(8570.0), Stage::Limiter);
        assert_eq!(stage(8500.0), Stage::Shift);
        assert_eq!(stage(8326.0), Stage::BuildUp);
        assert_eq!(stage(3000.0), Stage::Rest);
    }

    #[test]
    fn top_gear_shows_no_shift_but_still_the_limiter() {
        let mut latch = RevLatch::default();
        let top = |rpm| Signals {
            no_shift_cue: true,
            ..at(rpm, 6)
        };
        assert_eq!(latch.update(&top(8000.0), 120.0), Stage::Rest);
        assert_eq!(latch.update(&top(8500.0), 120.0), Stage::Rest);
        assert_eq!(latch.update(&top(8600.0), 120.0), Stage::Limiter);
        assert_eq!(latch.update(&top(8500.0), 120.0), Stage::Rest);
    }

    #[test]
    fn the_lamps_turn_amber_from_the_top_down_and_are_all_amber_at_the_shift() {
        let order = |t: f32| -> Vec<f32> { (0..LAMPS).map(|i| amber_at(i, t)).collect() };
        assert_eq!(order(0.0), vec![0.0; LAMPS]);
        assert_eq!(order(1.0), vec![1.0; LAMPS]);
        // Half way: the two at the top are amber, the two at the foot still blue.
        let half = order(0.5);
        assert!(half[0] > 0.999 && half[1] > 0.999, "{half:?}");
        assert!(half[3] == 0.0 && half[4] == 0.0, "{half:?}");
        for i in 0..LAMPS {
            for k in 0..100 {
                assert!(amber_at(i, (k + 1) as f32 / 100.0) >= amber_at(i, k as f32 / 100.0));
            }
        }
        // Six passes are drawn between the two only.
        let one = |t: f32| {
            let amber = std::array::from_fn(|i| amber_at(i, t));
            Flood {
                amber,
                ..Flood::default()
            }
            .one_colour()
        };
        assert!(one(0.0) && one(1.0) && !one(0.5) && !one(0.05) && !one(0.95));
    }

    #[test]
    fn light_comes_at_once_and_goes_within_a_tenth_of_a_second() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut f = Flood::default();
            f.update(Stage::Rest, &at(3000.0, 3), dt, LimiterStyle::Strobe, true);
            assert_eq!((f.level, f.red, f.beacon), (LEVEL_REST, 0.0, 0.0));
            assert!(!f.animating());
            f.update(Stage::Limiter, &at(8690.0, 3), dt, LimiterStyle::Strobe, false);
            assert_eq!((f.level, f.red, f.beacon, f.ring), (LEVEL_LIMITER, 1.0, 1.0, 1.0));
            assert_eq!(f.amber, [1.0; LAMPS]);
            // The upshift: two frames later (at 60 Hz) about a quarter of the light is left.
            let mut frames = 0;
            while f.animating() {
                f.update(Stage::Rest, &at(6400.0, 4), dt, LimiterStyle::Strobe, false);
                frames += 1;
                if (frames as f32 * dt - 1.0 / 30.0).abs() < 0.5 * dt {
                    assert!((f.red - 0.264).abs() < 0.08, "{hz} Hz: {}", f.red);
                }
                assert!(frames < 1000);
            }
            assert_eq!((f.level, f.red, f.beacon, f.ring), (LEVEL_REST, 0.0, 0.0, 0.0));
            assert_eq!(f.amber, [0.0; LAMPS]);
            assert!(frames as f32 * dt < 0.3, "{hz} Hz: {frames} frames");
        }
    }

    #[test]
    fn the_shift_is_the_brightest_steady_level_and_flashes_nothing() {
        let mut f = Flood::default();
        f.update(Stage::Shift, &at(8500.0, 4), SEQUENCE_DT, LimiterStyle::Strobe, true);
        let first = f;
        for _ in 0..60 {
            f.update(Stage::Shift, &at(8480.0, 4), SEQUENCE_DT, LimiterStyle::Strobe, false);
            assert_eq!(
                (f.level, f.amber, f.red, f.beacon),
                (first.level, first.amber, 0.0, 0.0)
            );
        }
        assert!(f.level > LEVEL_LIMITER && f.glare() == 1.0);
        assert!(!f.animating());
    }

    /// Lead - Design, 2026-12-22: the last frame before the shift must not look nearly like it.
    #[test]
    fn the_build_up_changes_colour_only_and_the_shift_is_one_step_in_light() {
        let mut f = Flood::default();
        let drawn = |f: &Flood| f.level * f.exposure() * f.rim();
        let mut last = 0.0;
        for i in 0..=100 {
            let rpm = 7650.0 + 8.49 * i as f32;
            f.update(Stage::BuildUp, &at(rpm, 4), SEQUENCE_DT, LimiterStyle::Strobe, false);
            assert_eq!((f.level, f.glare()), (LEVEL_REST, 0.0), "{rpm} rpm");
            last = drawn(&f);
        }
        assert!(f.amber.iter().all(|a| *a > 0.99) && f.ring > 0.99, "{f:?}");
        f.update(Stage::Shift, &at(8500.0, 4), SEQUENCE_DT, LimiterStyle::Strobe, false);
        assert!(drawn(&f) > 1.5 * last, "{} after {last}", drawn(&f));
        f.update(Stage::Limiter, &at(8690.0, 4), SEQUENCE_DT, LimiterStyle::Strobe, true);
        assert_eq!((f.glare(), f.rim()), (0.0, 1.0));
    }

    #[test]
    fn on_the_limiter_only_the_lamp_at_twelve_flashes_three_frames_on_three_off() {
        let mut f = Flood::default();
        let mut lit = Vec::new();
        for _ in 0..24 {
            f.update(Stage::Limiter, &at(8690.0, 4), SEQUENCE_DT, LimiterStyle::Strobe, false);
            assert_eq!((f.level, f.red, f.ring), (LEVEL_LIMITER, 1.0, 1.0));
            lit.push(f.beacon == 1.0);
            assert!(f.beacon >= DARK_HALF);
        }
        for (i, on) in lit.iter().enumerate() {
            assert_eq!(*on, (i / 3) % 2 == 0, "frame {i}: {lit:?}");
        }
    }

    #[test]
    fn the_driver_can_have_a_breath_or_a_steady_lamp_instead() {
        for (style, least) in [(LimiterStyle::Breath, 0.6), (LimiterStyle::Steady, 1.0)] {
            let mut f = Flood::default();
            let mut last: Option<f32> = None;
            for i in 0..120 {
                // The engine drops out of the limiter state for 3 frames in every 8.
                let sig = Signals {
                    on_limiter: i % 8 < 5,
                    ..at(8690.0, 4)
                };
                f.update(Stage::Limiter, &sig, SEQUENCE_DT, style, false);
                assert!((least..=1.0).contains(&f.beacon), "{style:?} {i}: {}", f.beacon);
                if let Some(before) = last {
                    assert!((f.beacon - before).abs() < 0.05, "{style:?} {i}");
                }
                last = Some(f.beacon);
            }
        }
    }

    /// The gate's own case (REV-LIMITER-SPEC, the note under RL13): the revs fall 3, 5 and 8 %
    /// under the limiter eight times a second.
    #[test]
    fn a_deep_bounce_moves_nothing_but_the_lamp_at_twelve() {
        let (cfg, t) = (AppConfig::default(), tokens());
        for hz in RATES {
            for drop in [0.03, 0.05, 0.08] {
                let mut s = SignalSmoother::new();
                let (mut latch, mut f, mut power) = (RevLatch::default(), Flood::default(), Held::new(3.0));
                let mut off = 0;
                for i in 0..(2.0 * hz) as u32 {
                    let low = (i as f32 / hz * 8.0).fract() >= 0.4;
                    let data = FH6TelemetryData {
                        is_race_on: 1,
                        gear: 4,
                        accel: 255,
                        engine_max_rpm: 8700.0,
                        current_engine_rpm: 8690.0 * if low { 1.0 - drop } else { 1.0 },
                        ..Default::default()
                    };
                    let sig = s.update(&data, &cfg, &t, 1.0 / hz);
                    off += u32::from(!sig.on_limiter);
                    let stage = latch.update(&sig, t.rev_stages.hysteresis_rpm);
                    f.update(stage, &sig, 1.0 / hz, LimiterStyle::Strobe, i == 0);
                    let figure = power.update(if low { 20.0 } else { 490.0 }, sig.limiter_held, 9999);
                    let at = format!("{hz} Hz, {drop}, frame {i}");
                    assert_eq!(stage, Stage::Limiter, "{at}");
                    assert_eq!((f.level, f.red, f.ring), (LEVEL_LIMITER, 1.0, 1.0), "{at}");
                    assert_eq!((f.amber, figure), ([1.0; LAMPS], 490), "{at}");
                    assert!(f.beacon >= DARK_HALF, "{at}");
                }
                assert!(off > 10, "the test must leave the limiter state, {off}");
            }
        }
    }

    /// Runs a needle over `rpm(t)` for a second; returns (worst error in 60 Hz frames of the
    /// data's own speed, frames in which it read past the data).
    fn chase(hz: f32, rpm: impl Fn(f32) -> f32) -> (f32, u32) {
        let dt = 1.0 / hz;
        let (mut n, mut worst, mut past) = (Needle::new(&tokens()), 0.0f32, 0);
        let (mut last, mut rate) = (rpm(0.0), 0.0f32);
        n.update(&at(last, 4), dt, true);
        for i in 1..hz as u32 {
            let now = rpm(i as f32 * dt);
            let raw = (now - last) / dt;
            // As `SignalSmoother` smooths the rate: 40 ms.
            rate += (raw - rate) * (1.0 - (-dt / 0.040f32).exp());
            let before = n.rpm();
            let sig = Signals {
                rpm_rate: rate,
                on_limiter: false,
                ..at(now, 4)
            };
            n.update(&sig, dt, false);
            let (lo, hi) = (before.min(now), before.max(now));
            if n.rpm() < lo - 1e-3 || n.rpm() > hi + 1e-3 {
                past += 1;
            }
            if raw.abs() > 600.0 {
                worst = worst.max((n.rpm() - now).abs() / (raw.abs() / 60.0));
            }
            last = now;
        }
        (worst, past)
    }

    #[test]
    fn the_needle_is_never_a_frame_behind_and_never_past_the_data() {
        for hz in RATES {
            let climb = chase(hz, |t| 2000.0 + 6000.0 * t.min(0.9));
            let blip = chase(hz, |t| {
                if t < 0.25 {
                    2000.0 + 20_000.0 * t
                } else {
                    (7000.0 - 12_000.0 * (t - 0.25)).max(2000.0)
                }
            });
            for (name, (worst, past)) in [("climb", climb), ("blip", blip)] {
                assert!(worst <= 1.0, "{hz} Hz {name}: {worst} frames behind");
                assert_eq!(past, 0, "{hz} Hz {name}");
            }
        }
    }

    #[test]
    fn a_bounce_off_the_limiter_holds_the_needle_and_an_upshift_lets_it_go() {
        let mut n = Needle::new(&tokens());
        n.update(&at(8690.0, 4), SEQUENCE_DT, true);
        for i in 0..27 {
            let rpm = if i % 2 == 0 { 8640.0 } else { 8690.0 };
            let sig = Signals {
                rpm_rate: if i % 2 == 0 { -1500.0 } else { 1500.0 },
                ..at(rpm, 4)
            };
            n.update(&sig, SEQUENCE_DT, false);
            assert_eq!(n.rpm(), 8690.0, "frame {i}");
        }
        let mut last = n.rpm();
        for (i, rpm) in [8000.0, 7200.0, 6420.0, 6420.0, 6420.0, 6420.0].into_iter().enumerate() {
            n.update(&at(rpm, 5), SEQUENCE_DT, false);
            assert!(n.rpm() < last || n.rpm() == 6420.0, "frame {i}: stuck at {last}");
            assert!(n.rpm() >= rpm, "frame {i}: {} under {rpm}", n.rpm());
            last = n.rpm();
        }
        assert!(last - 6420.0 < 60.0, "{last}");
    }

    #[test]
    fn a_lift_out_of_the_band_lets_go_at_once() {
        let mut n = Needle::new(&tokens());
        n.update(&at(8690.0, 4), SEQUENCE_DT, true);
        n.update(&at(8300.0, 4), SEQUENCE_DT, false);
        assert!(n.rpm() < 8690.0);
    }

    /// An engine held at 6,000 rpm: 30 above and 30 below it in turn, with every packet.
    #[test]
    fn a_wobble_does_not_shake_the_needle_and_a_pull_moves_it_at_once() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut n = Needle::new(&tokens());
            n.update(&at(5970.0, 4), dt, true);
            for i in 1..(0.5 * hz) as u32 {
                let up = (i as f32 * 60.0 * dt) as u32 % 2 == 1;
                let (rpm, rpm_rate) = if up { (6030.0, 900.0) } else { (5970.0, -900.0) };
                let before = n.rpm();
                n.update(&Signals { rpm_rate, ..at(rpm, 4) }, dt, false);
                let moved = (n.rpm() - before).abs();
                assert!(i as f32 * dt < 0.25 || moved < 1.0, "{hz} Hz, frame {i}: {moved} rpm");
            }
            assert!((n.rpm() - 6000.0).abs() < 2.0, "{hz} Hz: {}", n.rpm());
            n.update(&at(6200.0, 4), dt, false);
            assert!(n.rpm() > 6005.0, "{hz} Hz: {}", n.rpm());
        }
    }

    #[test]
    fn a_hidden_dash_comes_back_on_the_data() {
        let mut n = Needle::new(&tokens());
        n.update(&at(8690.0, 4), SEQUENCE_DT, true);
        n.update(&at(2100.0, 2), 0.4, true);
        assert_eq!(n.rpm(), 2100.0);
        assert!(!n.animating());
    }

    #[test]
    fn hostile_values_leave_every_number_finite() {
        let mut n = Needle::new(&tokens());
        let mut f = Flood::default();
        let mut latch = RevLatch::default();
        let mut held = Held::new(3.0);
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0, 1e9] {
            let sig = Signals {
                rpm_rate: v,
                limiter_rpm: v,
                shift_rpm: v,
                max_rpm: v,
                ..at(v, 3)
            };
            for dt in [0.0, SEQUENCE_DT, v] {
                n.update(&sig, dt, false);
                let stage = latch.update(&sig, v);
                f.update(stage, &sig, dt, LimiterStyle::Strobe, false);
                assert!((0..=9999).contains(&held.update(v, true, 9999)));
                assert!(n.rpm().is_finite());
                assert!([f.level, f.red, f.ring, f.beacon]
                    .iter()
                    .chain(&f.amber)
                    .all(|x| x.is_finite()));
            }
        }
    }

    #[test]
    fn a_figure_rests_on_its_peak_on_the_limiter() {
        let mut power = Held::new(3.0);
        assert_eq!(power.update(480.0, false, 9999), 480);
        let mut seen = Vec::new();
        for i in 0..27 {
            seen.push(power.update(if i % 2 == 0 { 496.0 } else { 442.0 }, true, 9999));
        }
        assert!(seen.iter().all(|v| *v == 496), "{seen:?}");
        assert_eq!(power.update(300.0, false, 9999), 300);
        assert_eq!(power.figure(), 300);
    }

    /// The whole review drive: the needle follows, the lamps flash only in the limiter hold.
    #[test]
    fn the_held_review_sequence_moves_as_the_rules_say() {
        let (cfg, t) = (AppConfig::default(), tokens());
        let mut s = SignalSmoother::new();
        let (mut n, mut f, mut latch) = (Needle::new(&t), Flood::default(), RevLatch::default());
        for i in 0..review::HELD_SEQUENCE_FRAMES {
            let data = review::held_sequence_frame(i, review::LIMITER_RPM);
            let sig = s.update(&data, &cfg, &t, SEQUENCE_DT);
            let before = n.rpm();
            n.update(&sig, SEQUENCE_DT, i == 0);
            let stage = latch.update(&sig, t.rev_stages.hysteresis_rpm);
            f.update(stage, &sig, SEQUENCE_DT, LimiterStyle::Strobe, i == 0);
            if review::HELD_SHIFT_FRAMES.contains(&i) {
                assert_eq!(stage, Stage::Shift, "frame {i}");
                assert!(f.beacon == 0.0 && f.red == 0.0, "frame {i}");
                if i > review::HELD_SHIFT_FRAMES.start + 12 {
                    let moved = (n.rpm() - before).abs();
                    assert!(moved < 1.0, "the needle trembles by {moved} rpm, frame {i}");
                }
            }
            if review::HELD_LIMITER_FRAMES.contains(&i) {
                assert_eq!(stage, Stage::Limiter, "frame {i}");
                if i > review::HELD_LIMITER_FRAMES.start + 1 {
                    assert_eq!(n.rpm(), before, "the needle moved on the limiter, frame {i}");
                }
            }
            if i >= review::HELD_LIMITER_FRAMES.end + 3 {
                assert_eq!(stage, Stage::Rest, "frame {i}");
            }
        }
        assert!((n.rpm() - 7500.0).abs() < 40.0, "{}", n.rpm());
    }

    #[test]
    fn an_engine_that_bounces_off_its_limiter_flashes_the_lamp_alone() {
        // RL13: by 3, 5 and 8 %, and in top gear, nothing but the lamp at twelve answers to the bounce.
        for style in [LimiterStyle::Strobe, LimiterStyle::Steady] {
            let mut lamp = [false; 2];
            let mut bounces = 0;
            crate::no_gpu::drive_bounce(ClusterTheme::T50Floodlit, T50Floodlit::new, style, |i, dash, _| {
                let on = |p: &&RevsPhase| p.name != "falling" && (p.start..p.end).contains(&i);
                let Some(phase) = REVS_BOUNCE_PHASES.iter().find(on) else {
                    return;
                };
                let flood = &dash.flood;
                assert_eq!(dash.stage, Stage::Limiter, "frame {i}");
                // The last of the shift's light has gone by then: it falls to a third every 25 ms.
                if i < phase.start + 12 {
                    return;
                }
                let red = [flood.red, flood.level, flood.ring];
                assert_eq!(red, [1.0, LEVEL_LIMITER, 1.0], "frame {i}");
                assert!(flood.amber.iter().all(|a| *a == 1.0), "frame {i}: {:?}", flood.amber);
                lamp[usize::from(flood.beacon == 1.0)] = true;
                bounces += 1;
            });
            assert_eq!(bounces, 4 * 18, "every bounce");
            assert_eq!(lamp, [style == LimiterStyle::Strobe, true], "{style:?}");
        }
    }
}
