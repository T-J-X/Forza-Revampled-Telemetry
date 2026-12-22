//! Everything on this dash that moves, as plain numbers. No `Painter` here, so every mover is
//! tested at 60, 120 and 144 Hz without a GPU.
//!
//! | Mover | Driven by | Model |
//! |---|---|---|
//! | [`RevFront`] | `rpm`, `rpm_rate` | the tokens' `ribbon` spring with feed-forward. It rests on the peak of a limiter bounce however deep it is, lets go of it 0.09 s into a lift, runs without feed-forward for 0.15 s after a gear change, and never passes the data |
//! | [`SpeedFront`] | `speed` | the same spring without feed-forward (`Signals` has no speed rate) |
//! | [`RevCue`] | raw `rpm` against the shared `Signals` thresholds | none: rest, build-up, shift and limiter each start on their own frame (RL8, RL9). Off the limiter the strobe piece stops at once; its calm styles run on through a bounce |
//! | [`Island`] | the light inside it | opens with the light, closes behind it on a critically damped spring at 14 rad/s |
//! | [`BrakeLamps`] | `brake` | full on the first frame, off with a time constant of 25 ms |
//! | [`tyre_loads`] | `g_lat`, `g_long` | the weight each tyre carries (`Signals` has smoothed the G already) |
//! | [`CalmFigure`] | a value that never stands still, such as the G | a new number only after 0.2 s, so a digit can be read and none blinks |
//! | [`TopSpeed`] | `speed_ms` | the mark at the top speed reached since the dash came up |
use fh6_kit::math::finite_or;
use fh6_kit::{
    Gear, Hysteresis, LimiterStyle, Signals, SpeedUnit, Spring, SpringSpec, Strobe, StrobeClock, TripTotals,
};

/// A step this long means the dash was hidden (the host caps `dt` at 0.1 s): everything shows its
/// live value at once instead of sweeping to it. The same limit as the other dashes.
const RESUME_DT: f32 = 0.09;

/// True when this frame must show the live values at once: the dash's first frame, a race that
/// starts or ends, or a gap in the frames.
pub(super) fn resumes(first: bool, race_edge: bool, dt: f32) -> bool {
    first || race_edge || dt >= RESUME_DT
}

/// `value`, stopped at `from` or `target` when it lies outside the way between them.
fn between(from: f32, value: f32, target: f32) -> f32 {
    value.clamp(from.min(target), from.max(target))
}

/// The front of the light in the rev scale (rpm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevFront {
    spring: Spring,
    shown: f32,
    target: f32,
    /// The revs of the last frame, how long they have been falling, and how long the engine has
    /// been off its limiter.
    rpm: f32,
    falling: f32,
    off_limiter: f32,
    /// The highest revs of this stretch of a bounce and of the one before it, and the age of this
    /// one.
    peaks: [f32; 2],
    stretch: f32,
    /// Time left in which the revs count as bouncing, so their rate says nothing.
    bouncing: f32,
    gear: Gear,
    since_gear: f32,
}

impl RevFront {
    /// A bounce off the limiter is told from a lift by its time, not by its depth. At 8 Hz
    /// (rev-limiter spec, RL13) the revs fall for 0.063 s and are back on the limiter 0.094 s
    /// after they left it, 8 % deep. So revs that fall for longer than the first of these are a
    /// lift, and off the limiter for longer than the second the bounce is over.
    const LIFT_S: f32 = 0.09;
    const OFF_LIMITER_S: f32 = 0.12;
    /// Two cycles at 8 Hz: whatever the frame rate, the highest revs of two such stretches are the
    /// same from one bounce to the next.
    const STRETCH_S: f32 = 0.25;
    /// The rate still holds a bounce for this long.
    const RATE_SETTLE_S: f32 = 0.1;
    /// After a gear change the rate still holds the drop of the old gear.
    const GEAR_SETTLE_S: f32 = 0.15;

    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            shown: 0.0,
            target: 0.0,
            rpm: 0.0,
            falling: 0.0,
            off_limiter: Self::OFF_LIMITER_S,
            peaks: [0.0; 2],
            stretch: 0.0,
            bouncing: 0.0,
            gear: Gear::Neutral,
            since_gear: Self::GEAR_SETTLE_S,
        }
    }

    /// Shows the live rpm at once.
    pub fn snap(&mut self, sig: &Signals) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        *self = Self {
            spring: Spring::new(self.spring.spec, rpm),
            shown: rpm,
            target: rpm,
            rpm,
            peaks: [rpm; 2],
            gear: sig.gear,
            ..Self::new(self.spring.spec)
        };
    }

    /// Advances by `dt`; returns the rpm the front stands at.
    pub fn update(&mut self, sig: &Signals, dt: f32) -> f32 {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        self.since_gear += dt;
        if sig.gear != self.gear {
            self.gear = sig.gear;
            self.since_gear = 0.0;
            self.off_limiter = Self::OFF_LIMITER_S;
            self.release(rpm);
        } else {
            self.rest_on_peak(rpm, sig.on_limiter, dt);
        }
        let rate = if self.bouncing > 0.0 || self.since_gear < Self::GEAR_SETTLE_S {
            0.0
        } else {
            finite_or(sig.rpm_rate, 0.0)
        };
        let value = self.spring.update_tracking(self.target, rate, dt);
        self.shown = between(self.shown, value, self.target);
        self.shown
    }

    /// Sets the target: the peak of a bounce off the limiter, else the revs themselves.
    fn rest_on_peak(&mut self, rpm: f32, on_limiter: bool, dt: f32) {
        self.off_limiter = if on_limiter { 0.0 } else { self.off_limiter + dt };
        self.falling = if rpm > self.rpm {
            0.0
        } else if rpm < self.rpm || self.falling > 0.0 {
            // The same packet drawn twice does not end a fall.
            self.falling + dt
        } else {
            0.0
        };
        self.rpm = rpm;
        if self.off_limiter >= Self::OFF_LIMITER_S || self.falling >= Self::LIFT_S {
            self.release(rpm);
            return;
        }
        self.stretch += dt;
        if self.stretch >= Self::STRETCH_S {
            self.stretch = 0.0;
            self.peaks = [rpm, self.peaks[0]];
        }
        self.peaks[0] = self.peaks[0].max(rpm);
        self.target = self.peaks[0].max(self.peaks[1]);
        self.bouncing = if rpm < self.target {
            Self::RATE_SETTLE_S
        } else {
            (self.bouncing - dt).max(0.0)
        };
    }

    /// Follows the revs from here on.
    fn release(&mut self, rpm: f32) {
        self.rpm = rpm;
        self.target = rpm;
        self.peaks = [rpm; 2];
        self.stretch = 0.0;
        self.bouncing = 0.0;
    }

    /// Where the front is on its way to: the revs, or the peak of a bounce. The rpm figure shows
    /// this one, so that its digits rest with the light.
    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn value(&self) -> f32 {
        self.shown
    }

    /// True while the front still moves (within 1 rpm counts as there).
    pub fn moving(&self) -> bool {
        (self.shown - self.target).abs() > 1.0
    }
}

/// The front of the light in the speed scale (display units).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SpeedFront {
    spring: Spring,
    shown: f32,
    target: f32,
}

impl SpeedFront {
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            shown: 0.0,
            target: 0.0,
        }
    }

    /// Shows the live speed at once.
    pub fn snap(&mut self, sig: &Signals) {
        self.target = finite_or(sig.speed, 0.0).max(0.0);
        self.shown = self.target;
        self.spring.reset(self.target);
    }

    /// Advances by `dt`; returns the speed the front stands at.
    pub fn update(&mut self, sig: &Signals, dt: f32) -> f32 {
        self.target = finite_or(sig.speed, 0.0).max(0.0);
        let value = self.spring.update(self.target, dt);
        self.shown = between(self.shown, value, self.target);
        self.shown
    }

    pub fn value(&self) -> f32 {
        self.shown
    }

    /// True while the front still moves.
    pub fn moving(&self) -> bool {
        (self.shown - self.target).abs() > 0.05
    }
}

/// The four pictures of the rev indication, in order (rev-limiter spec, RL4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    Rest,
    Build,
    Shift,
    Limiter,
}

/// What the revs ask of the driver, from the raw rpm and the shared `Signals` thresholds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevCue {
    stage: Stage,
    /// False in the top gear and in a car without a shift cue.
    calls_shift: bool,
    /// How far the build-up has come: 0 where it starts, 1 at the shift point.
    share: f32,
    /// Runs while the engine is on its limiter.
    strobe: StrobeClock,
    /// Runs while the limiter look holds, for the styles that never flash.
    calm: StrobeClock,
}

impl RevCue {
    pub fn new() -> Self {
        Self {
            stage: Stage::Rest,
            calls_shift: false,
            share: 0.0,
            strobe: StrobeClock::default(),
            calm: StrobeClock::default(),
        }
    }

    /// Advances by `dt`. The build-up starts at `stage1` of the shift point; every stage releases
    /// `hysteresis` rpm under the point where it came on (RL10). The limiter's own look is the
    /// kit's [`Signals::limiter_held`], so an engine that bounces off its limiter never makes the
    /// bar flicker (RL13); the strobe alone follows [`Signals::on_limiter`].
    pub fn update(&mut self, sig: &Signals, stage1: f32, hysteresis: f32, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0);
        let shift = finite_or(sig.shift_rpm, 0.0);
        self.strobe.update(sig.on_limiter, dt);
        self.calm.update(sig.limiter_held, dt);

        let cue = !sig.no_shift_cue && shift >= 1.0;
        self.calls_shift = cue;
        let from = finite_or(stage1, 0.75).clamp(0.0, 0.99) * shift;
        self.share = if cue {
            ((rpm - from) / (shift - from)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // `held` lowers the point of a stage that is already on.
        let held = |stage: Stage| if self.stage >= stage { hysteresis } else { 0.0 };
        self.stage = if sig.limiter_held {
            Stage::Limiter
        } else if cue && rpm >= shift - held(Stage::Shift) {
            Stage::Shift
        } else if cue && rpm >= from - held(Stage::Build) {
            Stage::Build
        } else {
            Stage::Rest
        };
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// False when nothing but the limiter may show, and that only in its one piece (RL17).
    pub fn calls_shift(&self) -> bool {
        self.calls_shift
    }

    /// How far the light reaches: 0 at rest, 1 when it is full.
    pub fn light(&self) -> f32 {
        match self.stage {
            Stage::Build => self.share,
            Stage::Shift | Stage::Limiter if self.calls_shift => 1.0,
            _ => 0.0,
        }
    }

    /// The light of the strobe piece in the driver's `style`, or `None` while it does not speak.
    /// The 10 Hz strobe stops on the frame the engine leaves its limiter. The 2 Hz breath and the
    /// steady light run on through a bounce, or they would flash with it (RL13, RL14).
    pub fn strobe(&self, style: LimiterStyle) -> Option<f32> {
        let clock = match style {
            LimiterStyle::Strobe => &self.strobe,
            LimiterStyle::Breath | LimiterStyle::Steady => &self.calm,
        };
        clock
            .running()
            .then(|| Strobe::LIMITER.limiter_light(clock, clock.t(), style))
    }

    /// True while a picture of this cue changes on its own.
    pub fn moving(&self) -> bool {
        self.stage == Stage::Limiter
    }
}

/// The island's glass: how far it is open, 0 at rest and 1 at its full width.
///
/// Light has no weight, so it is where the revs are on every frame. The glass is a liquid: the
/// light opens it, and when the light falls back the glass closes behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Island {
    open: Spring,
    light: f32,
}

impl Island {
    /// Critically damped at 14 rad/s: it never closes too far, and it is within 5 % after
    /// 0.339 s (`RESEARCH.md` section 4).
    const CLOSING: SpringSpec = SpringSpec::critical(core::f32::consts::TAU / 14.0);

    pub fn new() -> Self {
        Self {
            open: Spring::new(Self::CLOSING, 0.0),
            light: 0.0,
        }
    }

    /// Closes at once on the light as it is.
    pub fn snap(&mut self, light: f32) {
        self.light = light;
        self.open.reset(light);
    }

    /// Advances by `dt` with the reach of the light inside.
    pub fn update(&mut self, light: f32, dt: f32) {
        self.light = light;
        if self.open.update(light, dt) < light {
            self.open.reset(light);
        }
    }

    pub fn open(&self) -> f32 {
        self.open.value()
    }

    /// True while the glass still closes.
    pub fn moving(&self) -> bool {
        self.open.value() - self.light > 5e-4
    }
}

/// The brake lamps of the car in the pane, 0..=1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct BrakeLamps {
    level: f32,
    target: f32,
}

impl BrakeLamps {
    /// The pedal travel that lights them, and how bright they then start.
    const FROM: f32 = 0.02;
    const FIRST: f32 = 0.55;
    /// Decay after the pedal (tokens `shiftLights`: at most 50 ms).
    const RELEASE_TAU: f32 = 0.025;

    fn wanted(brake: f32) -> f32 {
        let brake = finite_or(brake, 0.0).clamp(0.0, 1.0);
        if brake < Self::FROM {
            0.0
        } else {
            Self::FIRST + (1.0 - Self::FIRST) * brake
        }
    }

    /// Shows the live pedal at once.
    pub fn snap(&mut self, brake: f32) {
        self.target = Self::wanted(brake);
        self.level = self.target;
    }

    /// Advances by `dt`.
    pub fn update(&mut self, brake: f32, dt: f32) {
        self.target = Self::wanted(brake);
        self.level = if self.target >= self.level {
            self.target
        } else {
            let left = (self.level - self.target) * (-dt / Self::RELEASE_TAU).exp();
            if left < 1e-4 {
                self.target
            } else {
                self.target + left
            }
        };
    }

    pub fn level(&self) -> f32 {
        self.level
    }

    /// True while they still fade.
    pub fn moving(&self) -> bool {
        self.level != self.target
    }
}

/// The share of the car's weight on each tyre (front left, front right, rear left, rear right)
/// for `g_lat` (positive to the right) and `g_long` (positive when it accelerates).
///
/// A rigid car on level ground: each g moves weight `height / track` to the outside and
/// `height / wheelbase` to the rear. The centre of mass stands 0.46 m high on a track of 1.60 m
/// and a wheelbase of 2.62 m, a sports car's (`RESEARCH.md`, "Tyre load"). The packet names no
/// load, so this is a picture of the G and never a figure.
pub(super) fn tyre_loads(g_lat: f32, g_long: f32) -> [f32; 4] {
    const HEIGHT: f32 = 0.46;
    const TRACK: f32 = 1.60;
    const WHEELBASE: f32 = 2.62;
    let side = 0.5 * HEIGHT / TRACK * finite_or(g_lat, 0.0);
    let rear = 0.5 * HEIGHT / WHEELBASE * finite_or(g_long, 0.0);
    [
        0.25 + side - rear,
        0.25 - side - rear,
        0.25 + side + rear,
        0.25 - side + rear,
    ]
    .map(|load| load.clamp(0.0, 1.0))
}

/// A figure for a value that never stands still. It changes once the value has moved by `band`,
/// and it stands for at least [`CalmFigure::STAND_S`], so a driver can read it and no digit
/// changes faster than 5 times a second (2.5 flashes, under the 3 of WCAG 2.3.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CalmFigure {
    held: Hysteresis,
    shown: i64,
    stood: f32,
    /// A new number waits for the old one to have stood long enough.
    waiting: bool,
}

impl CalmFigure {
    const STAND_S: f32 = 0.2;

    pub fn new(band: f32) -> Self {
        Self {
            held: Hysteresis::new(0.0, band),
            shown: 0,
            stood: 0.0,
            waiting: false,
        }
    }

    /// Shows the live value at once.
    pub fn snap(&mut self, value: f32) {
        *self = Self::new(self.held.threshold);
        self.held = Hysteresis::new(finite_or(value, 0.0), self.held.threshold);
        self.shown = self.held.update(value);
    }

    /// Advances by `dt`.
    pub fn update(&mut self, value: f32, dt: f32) {
        self.stood += dt;
        let next = self.held.update(value);
        self.waiting = next != self.shown;
        if self.waiting && self.stood >= Self::STAND_S {
            self.shown = next;
            self.stood = 0.0;
            self.waiting = false;
        }
    }

    pub fn shown(&self) -> i64 {
        self.shown
    }

    /// True while a new number still waits.
    pub fn moving(&self) -> bool {
        self.waiting
    }
}

const METRES_PER_MILE: f64 = 1609.344;
const MPH_PER_MS: f32 = 2.236_936_3;
const KMH_PER_MS: f32 = 3.6;

/// The distance of the trip in tenths of a mile or kilometre.
pub(super) fn trip_tenths(trip: &TripTotals, unit: SpeedUnit) -> i64 {
    let distance = trip.distance_m
        / match unit {
            SpeedUnit::Mph => METRES_PER_MILE,
            SpeedUnit::Kmh => 1000.0,
        };
    (distance * 10.0).round().clamp(0.0, 99_999.0) as i64
}

/// The top speed since the dash came up. The trip computer keeps none, so another camera starts
/// it again.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct TopSpeed(f32);

impl TopSpeed {
    pub fn update(&mut self, sig: &Signals) {
        if sig.race_on {
            self.0 = self.0.max(finite_or(sig.speed_ms, 0.0));
        }
    }

    /// In display units.
    pub fn value(self, unit: SpeedUnit) -> f32 {
        self.0
            * match unit {
                SpeedUnit::Mph => MPH_PER_MS,
                SpeedUnit::Kmh => KMH_PER_MS,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::cluster::{effective_shift_rpm, LimiterHold, LimiterLatch, LIMITER_HOLD_S};

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];
    const LIMITERS: [f32; 9] = [
        4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 20_500.0, 22_000.0,
    ];
    const STAGE1: f32 = 0.75;
    const HYSTERESIS: f32 = 120.0;
    /// The tokens' `ribbon` spring.
    const RIBBON: SpringSpec = SpringSpec::new(0.070, 0.90);

    /// A car: turns rpm into the signals a dash gets, with the shared limiter latch, its hold and
    /// the smoothed rate, as `SignalSmoother` does.
    struct Car {
        latch: LimiterLatch,
        hold: LimiterHold,
        limiter: f32,
        shift: f32,
        gear: u8,
        last_gear: u8,
        rate: f32,
        last: Option<f32>,
    }

    impl Car {
        fn new(limiter: f32, shift_pct: f32) -> Self {
            Self {
                latch: LimiterLatch::default(),
                hold: LimiterHold::default(),
                limiter,
                shift: effective_shift_rpm(limiter, shift_pct),
                gear: 3,
                last_gear: 3,
                rate: 0.0,
                last: None,
            }
        }

        fn at(&mut self, rpm: f32, dt: f32) -> Signals {
            if let Some(last) = self.last {
                let raw = (rpm - last) / dt;
                self.rate += (raw - self.rate) * (1.0 - (-dt / 0.04).exp());
            }
            self.last = Some(rpm);
            let on_limiter = self.latch.update(rpm, self.limiter);
            let ends = self.gear != self.last_gear || rpm < STAGE1 * self.shift;
            self.last_gear = self.gear;
            Signals {
                race_on: true,
                rpm,
                rpm_rate: self.rate,
                max_rpm: self.limiter,
                limiter_rpm: self.limiter,
                shift_rpm: self.shift,
                on_limiter,
                limiter_held: self.hold.update(on_limiter, ends, dt),
                gear: Gear::Forward(self.gear),
                ..Signals::default()
            }
        }
    }

    /// A pull at 6,000 rpm/s to the limiter, a bounce of 50 rpm, an upshift that loses 2,250 rpm
    /// in 35 ms, and the next pull: rpm and gear at `t`.
    fn drive(t: f32) -> (f32, u8) {
        match t {
            t if t < 0.95 => (3_000.0 + 6_000.0 * t, 3),
            t if t < 1.45 => (if (t * 30.0) as i32 % 2 == 0 { 8_690.0 } else { 8_640.0 }, 3),
            t if t < 1.485 => (8_670.0 - 2_250.0 * (t - 1.45) / 0.035, 4),
            t => (6_420.0 + 2_500.0 * (t - 1.485), 4),
        }
    }

    #[test]
    fn the_rev_front_never_reads_past_the_data_and_keeps_up_with_a_pull() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut car = Car::new(8_700.0, 0.97);
            let mut front = RevFront::new(RIBBON);
            front.snap(&car.at(3_000.0, dt));
            let mut before = front.value();
            let mut peak: f32 = 0.0;
            for i in 1..(2.0 * hz) as usize {
                let t = i as f32 * dt;
                let (rpm, gear) = drive(t);
                car.gear = gear;
                let shown = front.update(&car.at(rpm, dt), dt);
                peak = if gear == 3 { peak.max(rpm) } else { rpm };
                assert!(
                    shown <= before.max(peak) + 0.01,
                    "{hz} Hz, {t:.3} s: {shown} over {peak}"
                );
                assert!(
                    shown >= before.min(rpm) - 0.01,
                    "{hz} Hz, {t:.3} s: {shown} under {rpm}"
                );
                if (0.3..0.94).contains(&t) {
                    assert!(rpm - shown < 10.0, "{hz} Hz, {t:.3} s: {} rpm behind", rpm - shown);
                }
                before = shown;
            }
        }
    }

    #[test]
    fn the_rev_front_rests_on_the_peak_of_a_bounce_and_an_upshift_lets_go() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut car = Car::new(8_700.0, 0.97);
            let mut front = RevFront::new(RIBBON);
            front.snap(&car.at(8_600.0, dt));
            let bounce = |i: usize| if i.is_multiple_of(2) { 8_690.0 } else { 8_640.0 };
            for i in 0..(0.25 * hz) as usize {
                front.update(&car.at(bounce(i), dt), dt);
            }
            let rest = front.value();
            assert!((rest - 8_690.0).abs() < 1.0, "{hz} Hz: rests at {rest}");
            for i in 0..(0.5 * hz) as usize {
                assert!((front.update(&car.at(bounce(i), dt), dt) - rest).abs() < 0.5, "{hz} Hz");
            }
            car.gear = 4;
            assert!(
                front.update(&car.at(6_400.0, dt), dt) < rest - 50.0,
                "{hz} Hz: still held"
            );
        }
    }

    /// The revs of an engine that bounces off `limiter` at 8 Hz, `depth` of it deep, as a cut
    /// (a square wave) or as a real fall and climb (a triangle).
    fn bounce(limiter: f32, depth: f32, cut: bool, t: f32) -> f32 {
        let phase = (8.0 * t).fract();
        let low = if cut {
            f32::from(u8::from(phase >= 0.5))
        } else {
            1.0 - (2.0 * phase - 1.0).abs()
        };
        limiter * (1.0 - depth * low)
    }

    #[test]
    fn a_bounce_of_any_depth_moves_neither_the_light_nor_the_bar_nor_the_calm_lamp() {
        for hz in RATES {
            for limiter in LIMITERS {
                for (depth, cut) in [0.03, 0.05, 0.08].into_iter().flat_map(|d| [(d, true), (d, false)]) {
                    let dt = 1.0 / hz;
                    let mut car = Car::new(limiter, 0.97);
                    let (mut front, mut cue) = (RevFront::new(RIBBON), RevCue::new());
                    front.snap(&car.at(limiter, dt));
                    let mut breath = None;
                    for i in 0..(2.0 * hz) as usize {
                        let case = format!("{hz} Hz, limiter {limiter}, {depth} deep, cut {cut}, frame {i}");
                        let sig = car.at(bounce(limiter, depth, cut, i as f32 * dt), dt);
                        front.update(&sig, dt);
                        cue.update(&sig, STAGE1, HYSTERESIS, dt);
                        // Between two samples the sampled peak differs by a little.
                        assert!(front.value() > 0.992 * limiter, "{case}: {}", front.value());
                        assert!(front.target() > 0.992 * limiter, "{case}: {}", front.target());
                        assert_eq!((cue.stage(), cue.light()), (Stage::Limiter, 1.0), "{case}");
                        assert_eq!(cue.strobe(LimiterStyle::Steady), Some(1.0), "{case}");
                        // 40 % deep at 2 Hz: at most 0.4 x pi x 2 a second.
                        let now = cue.strobe(LimiterStyle::Breath).unwrap_or_default();
                        let before = breath.replace(now).unwrap_or(now);
                        assert!((now - before).abs() <= 2.6 * dt, "{case}: {before} to {now}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_lift_lets_go_of_the_peak_within_a_tenth_of_a_second() {
        for hz in RATES {
            for limiter in LIMITERS {
                let dt = 1.0 / hz;
                let mut car = Car::new(limiter, 0.97);
                let mut front = RevFront::new(RIBBON);
                front.snap(&car.at(limiter, dt));
                let revs = |i: usize| limiter * (1.0 - 0.45 * i as f32 * dt);
                let held = (1..60)
                    .take_while(|&i| {
                        front.update(&car.at(revs(i), dt), dt);
                        front.target() > revs(i)
                    })
                    .count();
                assert!(held as f32 * dt < 0.1, "{hz} Hz, limiter {limiter}: {held} frames");
                assert!(front.moving(), "{hz} Hz, limiter {limiter}");
            }
        }
    }

    #[test]
    fn the_speed_front_settles_on_the_speed_without_passing_it() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut front = SpeedFront::new(RIBBON);
            let sig = Signals {
                speed: 118.0,
                ..Signals::default()
            };
            for i in 0..(0.15 * hz) as usize {
                assert!(front.update(&sig, dt) <= 118.0, "{hz} Hz, frame {i}");
            }
            assert!(!front.moving(), "{hz} Hz: {}", front.value());
        }
    }

    #[test]
    fn the_stages_come_in_order_and_release_120_rpm_lower() {
        for limiter in LIMITERS {
            for pct in [0.80, 0.97, 1.0] {
                let mut car = Car::new(limiter, pct);
                let mut cue = RevCue::new();
                let (build, shift) = (STAGE1 * car.shift, car.shift);
                let mut stage_at = |rpm: f32| {
                    cue.update(&car.at(rpm, 0.01), STAGE1, HYSTERESIS, 0.01);
                    cue.stage()
                };
                let at = format!("limiter {limiter}, shift {shift}");
                assert_eq!(stage_at(build - 1.0), Stage::Rest, "{at}");
                assert_eq!(stage_at(build + 1.0), Stage::Build, "{at}");
                assert_eq!(stage_at(build - 119.0), Stage::Build, "{at}");
                assert_eq!(stage_at(build - 121.0), Stage::Rest, "{at}");
                if pct < 0.98 {
                    assert_eq!(stage_at(shift - 1.0), Stage::Build, "{at}");
                    assert_eq!(stage_at(shift + 1.0), Stage::Shift, "{at}");
                    assert_eq!(stage_at(shift - 119.0), Stage::Shift, "{at}");
                    assert_eq!(stage_at(shift - 121.0), Stage::Build, "{at}");
                }
                // The limiter implies the shift: nothing comes after it (RL6).
                assert_eq!(stage_at(limiter), Stage::Limiter, "{at}");
            }
        }
    }

    #[test]
    fn two_seconds_at_the_shift_point_never_show_the_limiter() {
        let mut car = Car::new(8_700.0, 0.97);
        let mut cue = RevCue::new();
        for i in 0..240 {
            let rpm = 8_500.0 + 30.0 * (i as f32 * 0.7).sin();
            cue.update(&car.at(rpm, 1.0 / 120.0), STAGE1, HYSTERESIS, 1.0 / 120.0);
            assert_eq!(cue.stage(), Stage::Shift, "frame {i}");
            assert_eq!(
                cue.strobe(LimiterStyle::Strobe),
                None,
                "frame {i}: the shift is steady (RL5)"
            );
        }
    }

    #[test]
    fn a_bounce_of_three_percent_at_8_hz_keeps_the_limiter_look() {
        for hz in RATES {
            for limiter in LIMITERS {
                for pct in [0.80, 0.97, 1.0] {
                    let dt = 1.0 / hz;
                    let mut car = Car::new(limiter, pct);
                    let mut cue = RevCue::new();
                    for i in 0..(1.5 * hz) as usize {
                        let low = (i as f32 * dt * 16.0) as i32 % 2 == 1;
                        let rpm = limiter * if low { 0.97 } else { 1.0 };
                        cue.update(&car.at(rpm, dt), STAGE1, HYSTERESIS, dt);
                        assert_eq!(cue.stage(), Stage::Limiter, "{hz} Hz, limiter {limiter}, frame {i}");
                        assert_eq!(cue.light(), 1.0);
                    }
                }
            }
        }
    }

    #[test]
    fn the_limiter_look_ends_after_the_hold_an_upshift_or_a_lift() {
        let dt = 1.0 / 60.0;
        let on_limiter = || {
            let mut car = Car::new(8_700.0, 0.90);
            let mut cue = RevCue::new();
            cue.update(&car.at(8_690.0, dt), STAGE1, HYSTERESIS, dt);
            assert_eq!(cue.stage(), Stage::Limiter);
            (car, cue)
        };
        // Just under the limiter: the look holds, then the shift is back.
        let (mut car, mut cue) = on_limiter();
        let frames = (1..60).take_while(|_| {
            cue.update(&car.at(8_400.0, dt), STAGE1, HYSTERESIS, dt);
            assert_eq!(cue.strobe(LimiterStyle::Strobe), None, "only the limiter strobes");
            cue.stage() == Stage::Limiter
        });
        let held = frames.count() as f32 * dt;
        assert!((held - LIMITER_HOLD_S).abs() < 1.5 * dt, "held for {held} s");
        assert_eq!(cue.stage(), Stage::Shift);
        // An upshift ends it on its frame.
        let (mut car, mut cue) = on_limiter();
        car.gear = 4;
        cue.update(&car.at(7_500.0, dt), STAGE1, HYSTERESIS, dt);
        assert_eq!(cue.stage(), Stage::Build);
        // So do revs under the build-up: a rewind, a restart or a long lift.
        let (mut car, mut cue) = on_limiter();
        cue.update(&car.at(5_000.0, dt), STAGE1, HYSTERESIS, dt);
        assert_eq!(cue.stage(), Stage::Rest);
    }

    #[test]
    fn the_limiter_piece_follows_the_drivers_style_and_starts_lit() {
        let dt = 1.0 / 60.0;
        let mut car = Car::new(8_700.0, 0.97);
        let mut cue = RevCue::new();
        cue.update(&car.at(8_500.0, dt), STAGE1, HYSTERESIS, dt);
        for i in 0..36 {
            cue.update(&car.at(8_690.0, dt), STAGE1, HYSTERESIS, dt);
            let want = if (i / 3) % 2 == 0 { 1.0 } else { 0.0 };
            assert_eq!(cue.strobe(LimiterStyle::Strobe), Some(want), "limiter frame {i}");
            let breath = cue.strobe(LimiterStyle::Breath).unwrap_or_default();
            assert!((0.599..=1.001).contains(&breath), "limiter frame {i}: {breath}");
            assert_eq!(cue.strobe(LimiterStyle::Steady), Some(1.0), "limiter frame {i}");
        }
    }

    #[test]
    fn a_car_without_a_shift_cue_shows_only_its_limiter() {
        let dt = 1.0 / 60.0;
        let mut car = Car::new(16_000.0, 0.97);
        let mut cue = RevCue::new();
        for i in 0..=160 {
            let rpm = 100.0 * i as f32;
            let sig = Signals {
                no_shift_cue: true,
                ..car.at(rpm, dt)
            };
            cue.update(&sig, STAGE1, HYSTERESIS, dt);
            let want = if sig.on_limiter { Stage::Limiter } else { Stage::Rest };
            assert_eq!(cue.stage(), want, "{rpm} rpm");
            assert_eq!(cue.light(), 0.0, "{rpm} rpm: the island stays closed");
            assert!(!cue.calls_shift(), "{rpm} rpm");
        }
        assert_eq!(cue.stage(), Stage::Limiter);
        assert_eq!(cue.strobe(LimiterStyle::Strobe), Some(1.0), "its one piece speaks");
    }

    #[test]
    fn a_calm_figure_stands_for_a_fifth_of_a_second_and_ends_on_the_value() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut figure = CalmFigure::new(2.0);
            figure.snap(62.0);
            assert_eq!(figure.shown(), 62);
            // The G after a pull: it settles from 0.62 to 0.13.
            let (mut last, mut stood) = (figure.shown(), 0.0);
            for i in 1..=(1.0 * hz) as usize {
                let g = 13.0 + 49.0 * (-(i as f32) * dt / 0.06).exp();
                figure.update(g, dt);
                stood += dt;
                if figure.shown() != last {
                    assert!(stood > 0.199, "{hz} Hz: stood for {stood} s");
                    (last, stood) = (figure.shown(), 0.0);
                }
            }
            assert!((figure.shown() - 13).abs() <= 2, "{hz} Hz: {}", figure.shown());
            assert!(!figure.moving(), "{hz} Hz");
            figure.snap(f32::NAN);
            assert_eq!(figure.shown(), 0);
        }
    }

    #[test]
    fn the_glass_closes_within_five_percent_in_0_339_s() {
        // (1 + wt) e^-wt = 0.05 at wt = 4.7439: 0.33885 s at 14 rad/s.
        for (t, inside) in [(0.337, false), (0.341, true)] {
            for steps in [20, 40, 48] {
                let mut island = Island::new();
                island.snap(1.0);
                for _ in 0..steps {
                    island.update(0.0, t / steps as f32);
                }
                assert_eq!(
                    island.open() < 0.05,
                    inside,
                    "{t} s in {steps} steps: {}",
                    island.open()
                );
            }
        }
    }

    #[test]
    fn the_glass_always_holds_the_light_and_never_closes_past_it() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut car = Car::new(8_700.0, 0.97);
            let (mut cue, mut island) = (RevCue::new(), Island::new());
            for i in 0..(2.0 * hz) as usize {
                let (rpm, gear) = drive(i as f32 * dt);
                car.gear = gear;
                cue.update(&car.at(rpm, dt), STAGE1, HYSTERESIS, dt);
                island.update(cue.light(), dt);
                assert!(island.open() >= cue.light(), "{hz} Hz, frame {i}");
                assert!(island.open() <= 1.0, "{hz} Hz, frame {i}");
            }
        }
    }

    #[test]
    fn the_brake_lamps_light_at_once_and_go_out() {
        for hz in RATES {
            let mut lamps = BrakeLamps::default();
            lamps.update(0.62, 1.0 / hz);
            let first = lamps.level();
            assert!((first - 0.829).abs() < 1e-3, "{first}");
            let mut frames = 0;
            while lamps.moving() || frames == 0 {
                lamps.update(0.0, 1.0 / hz);
                frames += 1;
                assert!(frames < 60, "{hz} Hz: still {}", lamps.level());
            }
            assert_eq!(lamps.level(), 0.0);
        }
        let mut lamps = BrakeLamps::default();
        lamps.update(0.01, 0.01);
        assert_eq!(lamps.level(), 0.0, "a resting foot lights nothing");
    }

    #[test]
    fn the_loads_add_up_and_lean_to_the_outside_and_the_rear() {
        assert_eq!(tyre_loads(0.0, 0.0), [0.25; 4]);
        for (lat, long) in [(0.8, 0.0), (0.0, -1.0), (-0.96, -0.58), (0.05, 0.42)] {
            let sum: f32 = tyre_loads(lat, long).iter().sum();
            assert!((sum - 1.0).abs() < 1e-5, "{lat} g, {long} g: {sum}");
        }
        let [fl, fr, rl, rr] = tyre_loads(0.8, 0.0);
        assert!(fl > fr && rl > rr, "a right-hand bend loads the left tyres");
        let [fl, _, rl, _] = tyre_loads(0.0, -1.0);
        assert!(fl > rl, "braking loads the front");
        assert!(tyre_loads(f32::NAN, 40.0).iter().all(|l| (0.0..=1.0).contains(l)));
    }

    #[test]
    fn the_trip_is_the_same_road_in_both_units() {
        let trip = |distance_m: f64| TripTotals {
            distance_m,
            ..TripTotals::default()
        };
        for (metres, mph, kmh) in [
            (0.0, 0, 0),
            (3_000.0, 19, 30),
            (14_001.0, 87, 140),
            (1e12, 99_999, 99_999),
        ] {
            assert_eq!(trip_tenths(&trip(metres), SpeedUnit::Mph), mph, "{metres} m");
            assert_eq!(trip_tenths(&trip(metres), SpeedUnit::Kmh), kmh, "{metres} m");
        }
    }

    #[test]
    fn the_top_speed_only_rises_and_only_while_racing() {
        let mut top = TopSpeed::default();
        let mut drive = |speed_ms: f32, race_on: bool| {
            top.update(&Signals {
                race_on,
                speed_ms,
                ..Signals::default()
            });
            (top.value(SpeedUnit::Mph), top.value(SpeedUnit::Kmh))
        };
        let (mph, kmh) = drive(50.0, true);
        assert!((mph - 111.85).abs() < 0.01 && (kmh - 180.0).abs() < 0.01);
        for (speed, race_on) in [(20.0, true), (90.0, false), (f32::NAN, true), (-90.0, true)] {
            assert_eq!(drive(speed, race_on), (mph, kmh), "{speed} m/s, racing {race_on}");
        }
    }

    #[test]
    fn a_gap_shows_the_live_values_at_once() {
        assert!(resumes(true, false, 0.0) && resumes(false, true, 0.0) && resumes(false, false, 0.1));
        assert!(!resumes(false, false, 1.0 / 30.0) && !resumes(false, false, f32::NAN));
        let mut car = Car::new(8_700.0, 0.97);
        let sig = Signals {
            speed: 90.0,
            ..car.at(7_000.0, 0.01)
        };
        let (mut rev, mut speed) = (RevFront::new(RIBBON), SpeedFront::new(RIBBON));
        rev.snap(&sig);
        speed.snap(&sig);
        assert_eq!((rev.value(), speed.value()), (7_000.0, 90.0));
        assert!(!rev.moving() && !speed.moving());
    }
}
