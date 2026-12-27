//! What moves on the dash, and how: the stylus on the rpm rail and the line it writes, its lens
//! and the stop's, the pens at a gear change, the sideways step of the rows under lateral g and the
//! blur of running paper. Every mechanism has one value a frame, taken from this frame's signals;
//! nothing here draws.
use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Gear, LimiterStyle, Signals, Spring, SpringSpec, Strobe, StrobeClock};
use std::f32::consts::TAU;

/// A frame this long means the dash was hidden: everything starts from the live values (s).
const RESUME_S: f32 = 0.09;

/// Whether the limiter's picture shows. Only the stop's strobe reads `on_limiter` itself. The
/// rest of the picture holds through the bounce (RL13), until the kit releases its limiter hold.
fn limiter_picture(s: &Signals) -> bool {
    s.limiter_held
}

/// What the revs show. Four pictures in this order, from the raw rpm and the limiter's own latch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Stage {
    /// Under the first stage: a cold stylus.
    #[default]
    Rest,
    /// Build-up in stage 1, 2 or 3: the tip takes the stage's colour.
    Build(u8),
    /// At the shift point: the head is locked on the notch and its lens is lit, steady.
    Shift,
    /// On the limiter: the head has run on to the stop, still lit, and the lens in the stop strobes.
    Limiter,
}

impl Stage {
    /// The stage for these signals, coming from `self`. Without a shift cue (the top gear) only
    /// the limiter shows.
    fn next(self, s: &Signals, tokens: &RevStages, changed_gear: bool) -> Self {
        if limiter_picture(s) {
            return Stage::Limiter;
        }
        let shift = finite_or(s.shift_rpm, 0.0);
        if s.no_shift_cue || shift < 1.0 {
            return Stage::Rest;
        }
        let rpm = finite_or(s.rpm, 0.0);
        let held = self >= Stage::Shift && !changed_gear && rpm >= shift - tokens.hysteresis_rpm;
        if rpm >= shift || held {
            return Stage::Shift;
        }
        match rpm / shift {
            f if f >= tokens.stage3 => Stage::Build(3),
            f if f >= tokens.stage2 => Stage::Build(2),
            f if f >= tokens.stage1 => Stage::Build(1),
            _ => Stage::Rest,
        }
    }
}

/// Rpm under the limiter within which a small drop is its bounce, and what the pen's rpm does with
/// one: it rests on the peak for a while and then sinks slowly (`porsche_analog`'s needle).
const BOUNCE_RPM: f32 = 200.0;
const BOUNCE_REST_S: f32 = 0.1;
const BOUNCE_SINK: f32 = 400.0;
/// After a gear change the climb it ended no longer leads the head (s).
const LEAD_OFF_S: f32 = 0.15;

/// The stylus head on its rail, in rpm.
#[derive(Debug, Clone, Copy)]
struct Head {
    spring: Spring,
    shown: f32,
    goal: f32,
    peak: f32,
    rest_s: f32,
    since_gear_s: f32,
}

impl Head {
    fn new() -> Self {
        Self {
            // Token `springs.needle`.
            spring: Spring::new(SpringSpec::new(0.070, 0.75), 0.0),
            shown: 0.0,
            goal: 0.0,
            peak: 0.0,
            rest_s: 0.0,
            since_gear_s: LEAD_OFF_S,
        }
    }

    fn put(&mut self, rpm: f32) {
        self.spring.reset(rpm);
        (self.shown, self.goal) = (rpm, rpm);
    }

    /// Travels to `goal`: never past it, and never away from it.
    fn go(&mut self, goal: f32, rate: f32, dt: f32) {
        self.goal = goal;
        self.spring.update_tracking(goal, rate, dt);
        let (lo, hi) = (self.shown.min(goal), self.shown.max(goal));
        self.shown = self.spring.value().clamp(lo, hi);
    }

    /// The rpm with the limiter's bounce taken out.
    fn feel(&mut self, rpm: f32, limiter: f32, dt: f32) {
        let near = limiter > BOUNCE_RPM && rpm >= limiter - BOUNCE_RPM;
        let drop = self.peak - rpm;
        if near && drop > 0.0 && drop < BOUNCE_RPM {
            self.rest_s += dt;
            if self.rest_s > BOUNCE_REST_S {
                self.peak = (self.peak - BOUNCE_SINK * dt).max(rpm);
            }
        } else {
            self.peak = rpm;
            self.rest_s = 0.0;
        }
    }

    /// Follows the rpm, led by how fast it climbs, but not into a gear change or the stop.
    fn follow(&mut self, rate: f32, limiter: f32, dt: f32) {
        let calm = self.since_gear_s < LEAD_OFF_S || self.peak >= limiter - BOUNCE_RPM;
        self.go(self.peak, if calm { 0.0 } else { rate }, dt);
    }
}

/// Points of the line above the rail, and the time between two of them (s): 1.5 s in all.
pub const LINE_POINTS: usize = 46;
const LINE_STEP_S: f32 = 1.0 / 30.0;

/// The line the stylus writes: the rpm of the last 1.5 s, running up and away from the rail.
#[derive(Debug, Clone, Copy)]
struct Line {
    points: [(f32, Stage); LINE_POINTS],
    newest: usize,
    phase: f32,
}

impl Line {
    fn write(&mut self, rpm: f32, stage: Stage, dt: f32) {
        self.phase += dt;
        while self.phase >= LINE_STEP_S {
            self.phase -= LINE_STEP_S;
            self.newest = (self.newest + 1) % LINE_POINTS;
            self.points[self.newest] = (rpm, stage);
        }
    }

    fn straight(&self, rpm: f32) -> bool {
        self.points.iter().all(|p| (p.0 - rpm).abs() < 0.5)
    }
}

/// Light a lamp keeps after `dt` seconds without current: 25 ms to a third, and then it is out
/// (token `shiftLights.releaseMaxMs`).
fn afterglow(level: f32, dt: f32) -> f32 {
    let left = level * (-dt / 0.025).exp();
    if left < 1e-3 {
        0.0
    } else {
        left
    }
}

/// Light the stop's lens keeps in the strobe's dark half, so a still of it is not the shift
/// picture.
const STROBE_FLOOR: f32 = 0.2;

/// How long the pens stay up at a gear change, and how long they take to rise and to fall (s).
const LIFT_S: f32 = 0.055;
const RISE_S: f32 = 0.016;
const FALL_S: f32 = 0.035;

/// Sideways step of the eye per g of lateral acceleration and at most (m), and how fast it goes
/// there (token `parallax.omegaRadS`, critically damped).
const STEP: (f32, f32) = (0.10, 0.15);
const STEP_RAD_S: f32 = 12.0;

/// All the dash's movers.
#[derive(Debug, Clone, Copy)]
pub struct Motion {
    stage: Stage,
    head: Head,
    line: Line,
    lens: f32,
    stop: f32,
    clock: StrobeClock,
    lift_s: f32,
    step: Spring,
    step_to: f32,
    gear: Gear,
    race_on: bool,
    fresh: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self::new()
    }
}

impl Motion {
    /// Everything at rest until the first frame.
    #[must_use]
    pub fn new() -> Self {
        Self {
            stage: Stage::Rest,
            head: Head::new(),
            line: Line {
                points: [(0.0, Stage::Rest); LINE_POINTS],
                newest: 0,
                phase: 0.0,
            },
            lens: 0.0,
            stop: 0.0,
            clock: StrobeClock::default(),
            lift_s: f32::MAX,
            step: Spring::new(SpringSpec::critical(TAU / STEP_RAD_S), 0.0),
            step_to: 0.0,
            gear: Gear::Neutral,
            race_on: false,
            fresh: true,
        }
    }

    /// Advances by one frame. `calm` is the legacy reduced-flash setting.
    pub fn update(&mut self, s: &Signals, tokens: &RevStages, dt: f32, calm: bool) {
        let style = if calm {
            LimiterStyle::Breath
        } else {
            LimiterStyle::Strobe
        };
        self.update_styled(s, tokens, dt, style);
    }

    /// Advances using the driver's limiter style and the kit's held limiter state.
    pub fn update_styled(&mut self, s: &Signals, tokens: &RevStages, dt: f32, style: LimiterStyle) {
        let dt = finite_or(dt, 0.0).max(0.0);
        let snap = self.fresh || s.race_on != self.race_on || dt >= RESUME_S;
        let changed_gear = s.gear != self.gear;
        (self.fresh, self.race_on, self.gear) = (false, s.race_on, s.gear);
        let rpm = finite_or(s.rpm, 0.0).max(0.0);
        let limiter = finite_or(s.limiter_rpm, 0.0);

        let was = if snap { Stage::Rest } else { self.stage };
        self.stage = was.next(s, tokens, changed_gear);
        let cue = !s.no_shift_cue && finite_or(s.shift_rpm, 0.0) >= 1.0;
        self.head.since_gear_s = if changed_gear { 0.0 } else { self.head.since_gear_s + dt };
        if snap {
            self.head.peak = rpm;
        }
        self.head.feel(rpm, limiter, dt);
        match self.stage {
            Stage::Shift if was < Stage::Shift => self.head.put(s.shift_rpm),
            // Back from the stop, or already there.
            Stage::Shift => self.head.go(s.shift_rpm, 0.0, dt),
            Stage::Limiter if snap => self.head.put(limiter),
            Stage::Limiter => self.head.go(limiter, 0.0, dt),
            _ if snap => self.head.put(rpm),
            _ => self.head.follow(finite_or(s.rpm_rate, 0.0), limiter, dt),
        }
        if snap {
            self.line.points = [(self.head.peak, self.stage); LINE_POINTS];
            self.line.phase = 0.0;
        } else {
            self.line.write(self.head.peak, self.stage, dt);
        }

        self.lens = if cue && self.stage >= Stage::Shift {
            1.0
        } else {
            afterglow(self.lens, dt)
        };
        let light_on = s.limiter_light_on(style);
        let t = self.clock.update(light_on, dt);
        self.stop = if !light_on {
            afterglow(self.stop, dt)
        } else {
            match style {
                LimiterStyle::Strobe if Strobe::LIMITER.lit(&self.clock) => 1.0,
                LimiterStyle::Strobe => STROBE_FLOOR,
                LimiterStyle::Breath => Strobe::breath(t),
                LimiterStyle::Steady => 1.0,
            }
        };

        self.lift_s = if snap {
            f32::MAX
        } else if changed_gear {
            0.0
        } else {
            self.lift_s + dt
        };
        self.step_to = (-STEP.0 * finite_or(s.g_lat, 0.0)).clamp(-STEP.1, STEP.1);
        if snap {
            self.step.reset(self.step_to);
        } else {
            self.step.update(self.step_to, dt);
            if self.step.settled(self.step_to, 1e-4) {
                self.step.reset(self.step_to);
            }
        }
    }

    /// What the revs show this frame.
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Where the stylus head stands on the rail (rpm).
    #[must_use]
    pub fn head_rpm(&self) -> f32 {
        self.head.shown
    }

    /// Light in the head's lens, 0 to 1.
    #[must_use]
    pub fn lens(&self) -> f32 {
        self.lens
    }

    /// Light in the stop's lens, 0 to 1.
    #[must_use]
    pub fn stop(&self) -> f32 {
        self.stop
    }

    /// Point `i` of the stylus line: its age (0 now, 1 at the end of the line), its rpm and the
    /// stage it was written in.
    #[must_use]
    pub fn line(&self, i: usize) -> Option<(f32, f32, Stage)> {
        if i == 0 {
            return Some((0.0, self.head.peak, self.stage));
        }
        let back = i - 1;
        if back >= LINE_POINTS {
            return None;
        }
        let (rpm, stage) = self.line.points[(self.line.newest + LINE_POINTS - back) % LINE_POINTS];
        let age = (self.line.phase / LINE_STEP_S + back as f32) / (LINE_POINTS - 1) as f32;
        Some((age.min(1.0), rpm, stage))
    }

    /// How high the pens stand over the paper, 0 to 1. A magnet pulls them up at a gear change and
    /// lets them drop.
    #[must_use]
    pub fn lift(&self) -> f32 {
        let fall = (self.lift_s - LIFT_S) / FALL_S;
        if fall >= 1.0 {
            0.0
        } else if fall > 0.0 {
            1.0 - fall * fall
        } else {
            (self.lift_s / RISE_S).clamp(0.3, 1.0)
        }
    }

    /// Sideways step of the eye (m): positive to the right, so everything near moves left.
    #[must_use]
    pub fn step(&self) -> f32 {
        self.step.value()
    }

    /// True while anything here still moves with the telemetry at rest.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.stage == Stage::Limiter
            || self.head.shown != self.head.goal
            || !self.line.straight(self.head.peak)
            || (self.lens > 0.0 && self.lens < 1.0)
            || self.stop > 0.0
            || self.lift() > 0.0
            || self.step.value() != self.step_to
    }
}

/// How paper running at `speed` (m/s) looks: how much of its grain the eye can hold, and how far
/// the flanges' spokes have blurred into a disc.
#[must_use]
pub fn paper_blur(speed: f32) -> (f32, f32) {
    let ramp = |from: f32, to: f32| {
        let t = ((finite_or(speed, 0.0) - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    (1.0 - ramp(0.3, 3.0), ramp(0.3, 1.5))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];
    /// The limiters of rev-limiter spec RL15.
    const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 21000.0];

    /// 4th gear at `rpm` in a car with this limiter and a shift point at `pct` of it.
    fn at(rpm: f32, limiter: f32, pct: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: limiter * pct.min(0.985),
            on_limiter: rpm >= 0.985 * limiter,
            limiter_held: rpm >= 0.985 * limiter,
            gear: Gear::Forward(4),
            ..Signals::default()
        }
    }

    fn run(m: &mut Motion, s: &Signals, dt: f32, frames: u32) {
        for _ in 0..frames {
            m.update(s, &RevStages::default(), dt, false);
        }
    }

    /// The stage, the head's place, its light and the line.
    type Picture = (Stage, f32, f32, Vec<Option<(f32, f32, Stage)>>);

    /// Everything the rev part draws except the stop's light.
    fn picture(m: &Motion) -> Picture {
        let line = (0..=LINE_POINTS).map(|i| m.line(i).map(|p| (0.0, p.1, p.2)));
        (m.stage(), m.head_rpm(), m.lens(), line.collect())
    }

    #[test]
    fn the_four_pictures_come_in_order_for_every_car() {
        for limiter in LIMITERS {
            for pct in [0.80, 0.97, 1.0] {
                let mut m = Motion::new();
                let mut last = Stage::Rest;
                for i in 0..=4000 {
                    let s = at(limiter * i as f32 / 4000.0, limiter, pct);
                    m.update(&s, &RevStages::default(), 1.0 / 60.0, false);
                    assert!(m.stage() >= last, "{limiter} at {pct}: {:?} after {last:?}", m.stage());
                    let cue = s.rpm >= s.shift_rpm;
                    assert_eq!(m.stage() >= Stage::Shift, cue, "{limiter} at {pct}: {} rpm", s.rpm);
                    assert_eq!(m.stage() == Stage::Limiter, s.limiter_held);
                    if m.stage() == Stage::Shift {
                        assert_eq!(m.head_rpm(), s.shift_rpm, "locked on this car's own notch");
                    }
                    last = m.stage();
                }
                run(&mut m, &at(limiter, limiter, pct), 1.0 / 60.0, 20);
                assert_eq!(m.head_rpm(), limiter, "against the stop");
            }
        }
    }

    #[test]
    fn the_shift_is_steady_and_never_turns_into_the_limiter_by_itself() {
        for fps in RATES {
            let mut m = Motion::new();
            run(&mut m, &at(8000.0, 8700.0, 0.97), 1.0 / fps, 5);
            assert_eq!((m.stage(), m.lens()), (Stage::Build(3), 0.0));
            for i in 0..(2.0 * fps) as u32 {
                let wobble = if i % 2 == 0 { 30.0 } else { -30.0 };
                run(&mut m, &at(8500.0 + wobble, 8700.0, 0.97), 1.0 / fps, 1);
                assert_eq!((m.stage(), m.lens(), m.stop()), (Stage::Shift, 1.0, 0.0), "frame {i}");
                assert_eq!(m.head_rpm(), 8700.0 * 0.97);
            }
        }
    }

    #[test]
    fn the_shift_lets_go_120_rpm_down_or_on_an_upshift() {
        let mut m = Motion::new();
        run(&mut m, &at(8500.0, 8700.0, 0.97), 1.0 / 60.0, 5);
        run(&mut m, &at(8440.0 - 100.0, 8700.0, 0.97), 1.0 / 60.0, 1);
        assert_eq!(m.stage(), Stage::Shift);
        run(&mut m, &at(8440.0 - 125.0, 8700.0, 0.97), 1.0 / 60.0, 1);
        assert_eq!(m.stage(), Stage::Build(3));
        run(&mut m, &at(8690.0, 8700.0, 0.97), 1.0 / 60.0, 5);
        assert_eq!(m.stage(), Stage::Limiter);
        let up = Signals {
            gear: Gear::Forward(5),
            ..at(8400.0, 8700.0, 0.97)
        };
        run(&mut m, &up, 1.0 / 60.0, 1);
        assert_eq!(m.stage(), Stage::Build(3), "the old gear's shift look is gone");
        assert!(m.lens() < 0.6);
        run(&mut m, &up, 1.0 / 60.0, 20);
        assert_eq!((m.lens(), m.stop()), (0.0, 0.0), "both lamps go right out");
    }

    #[test]
    fn on_the_limiter_the_head_runs_on_to_the_stop_and_comes_back_to_the_notch() {
        for fps in RATES {
            let dt = 1.0 / fps;
            let mut m = Motion::new();
            run(&mut m, &at(8500.0, 8700.0, 0.97), dt, 60);
            let mut last = m.head_rpm();
            assert_eq!(last, 8439.0);
            for i in 0..(0.12 * fps) as u32 {
                // This engine is cut at 8,600: the head stands at the stop all the same.
                run(&mut m, &at(8600.0, 8700.0, 0.97), dt, 1);
                assert!(m.head_rpm() >= last && m.head_rpm() <= 8700.0, "frame {i} at {fps}");
                assert!(
                    m.lens() == 1.0 && m.stop() > 0.0,
                    "the glow and the strobe are there at once"
                );
                last = m.head_rpm();
            }
            assert_eq!(last, 8700.0, "at {fps}");
            for i in 0..(0.12 * fps) as u32 {
                run(&mut m, &at(8470.0, 8700.0, 0.97), dt, 1);
                assert_eq!((m.stage(), m.lens()), (Stage::Shift, 1.0));
                assert!(m.head_rpm() <= last && m.head_rpm() >= 8439.0, "frame {i} at {fps}");
                last = m.head_rpm();
            }
            assert_eq!(last, 8439.0, "at {fps}");
        }
    }

    #[test]
    fn on_the_limiter_only_the_stop_strobes() {
        let bounce = |i: u32| at(if i.is_multiple_of(2) { 8690.0 } else { 8640.0 }, 8700.0, 0.97);
        let mut m = Motion::new();
        run(&mut m, &at(8500.0, 8700.0, 0.97), 1.0 / 60.0, 60);
        let mut lit = Vec::new();
        for i in 0..30 {
            run(&mut m, &bounce(i), 1.0 / 60.0, 1);
            lit.push(m.stop() == 1.0);
            assert!(m.stop() == 1.0 || m.stop() == STROBE_FLOOR);
        }
        assert!(
            lit.chunks(6).all(|c| c == [true, true, true, false, false, false]),
            "{lit:?}"
        );
        run(&mut m, &bounce(0), 1.0 / 60.0, 100);
        let still = picture(&m);
        for i in 0..60 {
            run(&mut m, &bounce(i), 1.0 / 60.0, 1);
            assert_eq!(picture(&m), still, "frame {i}");
        }
        // Reduced flash: a breath instead, never darker than 60%.
        let mut lo = 1.0_f32;
        for i in 0..60 {
            m.update(&bounce(i), &RevStages::default(), 1.0 / 60.0, true);
            lo = lo.min(m.stop());
        }
        assert!((0.599..0.62).contains(&lo), "{lo}");
    }

    #[test]
    fn a_deep_limiter_bounce_holds_the_head_and_respects_each_light_style() {
        let dt = 1.0 / 60.0;
        let on = at(8690.0, 8700.0, 0.97);
        let bounce = Signals {
            limiter_held: true,
            ..at(8000.0, 8700.0, 0.97)
        };
        assert!(!bounce.on_limiter && bounce.limiter_held);
        for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
            let mut m = Motion::new();
            for _ in 0..100 {
                m.update_styled(&on, &RevStages::default(), dt, style);
            }
            let lit = m.stop();
            m.update_styled(&bounce, &RevStages::default(), dt, style);
            assert_eq!((m.stage(), m.head_rpm(), m.lens()), (Stage::Limiter, 8700.0, 1.0));
            match style {
                LimiterStyle::Strobe => assert!(m.stop() < lit),
                LimiterStyle::Breath => assert!((0.599..=1.0).contains(&m.stop())),
                LimiterStyle::Steady => assert_eq!(m.stop(), 1.0),
            }
            m.update_styled(&at(8000.0, 8700.0, 0.97), &RevStages::default(), dt, style);
            assert!(m.stage() < Stage::Limiter, "a released hold ends the limiter picture");
        }
    }

    #[test]
    fn without_a_shift_cue_the_head_runs_on_to_the_stop_and_only_the_limiter_shows() {
        let top = |rpm| Signals {
            no_shift_cue: true,
            ..at(rpm, 8700.0, 0.97)
        };
        let mut m = Motion::new();
        for i in 0..200 {
            run(&mut m, &top(6000.0 + 13.0 * i as f32), 1.0 / 60.0, 1);
            assert!(matches!(m.stage(), Stage::Rest | Stage::Limiter));
            assert_eq!(m.lens(), 0.0);
        }
        run(&mut m, &top(8690.0), 1.0 / 60.0, 1);
        run(&mut m, &top(8640.0), 1.0 / 60.0, 10);
        assert_eq!(m.stage(), Stage::Limiter);
        let mut seen = Vec::new();
        for i in 0..40 {
            run(&mut m, &top(if i % 2 == 0 { 8690.0 } else { 8640.0 }), 1.0 / 60.0, 1);
            seen.push(m.head_rpm());
        }
        assert!(seen.iter().all(|r| *r == 8700.0), "it stands at the stop: {seen:?}");
    }

    #[test]
    fn the_head_never_reads_past_the_data_and_is_a_frame_behind_at_most() {
        for fps in RATES {
            let dt = 1.0 / fps;
            let mut m = Motion::new();
            let mut rpm = 2600.0;
            run(&mut m, &at(rpm, 9000.0, 0.97), dt, 3);
            // A pull at 6,000 rpm/s to 8,000, then an upshift to 5,600 in two frames of 60 Hz.
            while rpm < 8000.0 {
                rpm += 6000.0 * dt;
                let s = Signals {
                    rpm_rate: 6000.0,
                    ..at(rpm, 9000.0, 0.97)
                };
                run(&mut m, &s, dt, 1);
                assert!(m.head_rpm() <= rpm, "{} past {rpm}", m.head_rpm());
                assert!(
                    rpm < 3400.0 || rpm - m.head_rpm() < 100.0,
                    "{} behind {rpm}",
                    m.head_rpm()
                );
            }
            let (mut last, mut frames) = (m.head_rpm(), 0);
            while m.head_rpm() > 5605.0 {
                rpm = (rpm - 72_000.0 * dt).max(5600.0);
                let s = Signals {
                    gear: Gear::Forward(5),
                    rpm_rate: -30_000.0,
                    ..at(rpm, 9000.0, 0.97)
                };
                run(&mut m, &s, dt, 1);
                assert!(m.head_rpm() >= rpm && m.head_rpm() <= last, "no dip and no way back");
                last = m.head_rpm();
                frames += 1;
            }
            assert!(frames as f32 * dt < 0.12, "{frames} frames at {fps}");
        }
    }

    #[test]
    fn the_line_carries_the_last_second_and_a_half() {
        let mut m = Motion::new();
        run(&mut m, &at(3000.0, 9000.0, 0.97), 1.0 / 60.0, 10);
        assert!(!m.animating(), "a steady engine draws a straight, still line");
        run(&mut m, &at(8000.0, 9000.0, 0.97), 1.0 / 60.0, 30);
        assert!(m.animating());
        let points: Vec<_> = (0..=LINE_POINTS).filter_map(|i| m.line(i)).collect();
        assert_eq!(points.len(), LINE_POINTS + 1);
        assert!(points.windows(2).all(|p| p[0].0 <= p[1].0), "oldest last");
        for (age, rpm, stage) in points {
            let ago = age * 1.5;
            let was = if ago < 0.47 {
                (8000.0, Stage::Build(2))
            } else {
                (3000.0, Stage::Rest)
            };
            assert!(
                (rpm, stage) == was || (ago - 0.5).abs() < 0.05,
                "{ago} s ago: {rpm}, {stage:?}"
            );
        }
        run(&mut m, &at(8000.0, 9000.0, 0.97), 1.0 / 60.0, 100);
        assert!(!m.animating());
    }

    #[test]
    fn the_pens_rise_once_for_a_gear_change_and_drop_again() {
        for fps in RATES {
            let dt = 1.0 / fps;
            let mut m = Motion::new();
            run(&mut m, &at(6000.0, 9000.0, 0.97), dt, 20);
            assert_eq!(m.lift(), 0.0, "the first frame is not a gear change");
            let next = Signals {
                gear: Gear::Forward(5),
                ..at(6000.0, 9000.0, 0.97)
            };
            let mut up = Vec::new();
            for _ in 0..(0.3 * fps) as u32 {
                run(&mut m, &next, dt, 1);
                up.push(m.lift());
            }
            let time = up.iter().filter(|h| **h > 0.0).count() as f32 * dt;
            assert!(up[0] > 0.0 && (0.075..0.11).contains(&time), "{time} s up at {fps}");
            assert!(up.contains(&1.0) && up.ends_with(&[0.0, 0.0]));
            assert!(!m.animating());
        }
    }

    #[test]
    fn the_rows_step_aside_under_g_and_come_to_rest_without_swinging() {
        for fps in RATES {
            let mut m = Motion::new();
            let mut s = at(4000.0, 9000.0, 0.97);
            run(&mut m, &s, 1.0 / fps, 2);
            s.g_lat = 1.0;
            let mut last = 0.0;
            for _ in 0..fps as u32 {
                run(&mut m, &s, 1.0 / fps, 1);
                assert!((-0.1..=last).contains(&m.step()), "{} after {last}", m.step());
                last = m.step();
            }
            assert_eq!(m.step(), -0.1, "a right-hander pushes the eye to the left");
            assert!(!m.animating());
            s.g_lat = -4.0;
            run(&mut m, &s, 1.0 / fps, 2 * fps as u32);
            assert_eq!(m.step(), 0.15);
        }
    }

    #[test]
    fn a_hidden_dash_comes_back_on_the_live_values() {
        let mut m = Motion::new();
        run(&mut m, &at(8690.0, 8700.0, 0.97), 1.0 / 60.0, 30);
        let back = Signals {
            gear: Gear::Forward(2),
            g_lat: 0.5,
            ..at(3100.0, 8700.0, 0.97)
        };
        m.update(&back, &RevStages::default(), 0.4, false);
        assert_eq!(
            (m.stage(), m.head_rpm(), m.lift(), m.step()),
            (Stage::Rest, 3100.0, 0.0, -0.05)
        );
        assert!((0..=LINE_POINTS).filter_map(|i| m.line(i)).all(|p| p.1 == 3100.0));
        assert_eq!((m.lens(), m.stop()), (0.0, 0.0));
    }

    #[test]
    fn hostile_signals_stay_finite() {
        let odd = [f32::NAN, f32::INFINITY, -1.0e30, 1.0e30, 0.0, 9000.0];
        let mut m = Motion::new();
        for i in 0..2000_usize {
            let v = |k: usize| odd[(i * 5 + k * 7 + i / 3) % odd.len()];
            let s = Signals {
                race_on: i % 50 != 0,
                rpm: v(0),
                rpm_rate: v(1),
                limiter_rpm: v(2),
                shift_rpm: v(3),
                g_lat: v(4),
                on_limiter: i % 7 == 0,
                limiter_held: i % 7 == 0 || i % 7 == 1,
                gear: Gear::Forward((i / 9 % 6) as u8),
                ..Signals::default()
            };
            m.update(
                &s,
                &RevStages::default(),
                [1.0 / 60.0, f32::NAN, -1.0, 0.01][i % 4],
                i % 2 == 0,
            );
            assert!(m.head_rpm().is_finite() && m.step().abs() <= 0.15);
            assert!((0.0..=1.0).contains(&m.lens()) && (0.0..=1.0).contains(&m.stop()));
            assert!((0.0..=1.0).contains(&m.lift()));
            assert!((0..=LINE_POINTS)
                .filter_map(|k| m.line(k))
                .all(|p| p.0.is_finite() && p.1.is_finite()));
            let (grain, spun) = paper_blur(v(5));
            assert!((0.0..=1.0).contains(&grain) && (0.0..=1.0).contains(&spun));
        }
    }
}
