//! The rev scale and what the rev strip says, from the shared rev signals only.
//!
//! - [`Scale`]: the ruler. It runs from 0 to the engine's own rev limit, never to a rounded end,
//!   and picks its marks so that they stay legible from a 3,400 rpm diesel to a 24,000 rpm motor.
//! - [`Revs`]: the stage the revs are in, and the limiter's strobe.
//!
//! The strip fills with the rpm, and the arm stands where it ends. A bright end that shakes is a
//! flash, so it goes up with the engine on the same frame but does not answer a small, short dip
//! ([`Crest`]), and on the limiter it rests on the highest point the engine reached there
//! ([`Signals::light_rpm`]). Only the limiter strobes. What else the limiter changes (the pipe and the
//! fill turn grey, index marks take the place of the shift cursors beside the gear) keeps that look
//! for as long as the shared signals hold it
//! ([`Signals::limiter_held`]), so that bouncing revs cannot make the whole strip flicker; an
//! upshift ends it at once (rev-limiter spec, note under RL13).
use super::gg::Newest;
use fh6_kit::{Gear, LimiterStyle, Signals, Strobe, StrobeClock, MIN_LIMITER_RPM};

/// The width the ruler is laid out for (px), which decides how fine its marks may be.
const RULER_PX: f32 = 1340.0;
/// The closest two ruler marks may stand (px).
const MARK_GAP_PX: f32 = 8.5;
/// Past this many rpm the numerals count in two thousands.
const WIDE_ENGINE_RPM: f32 = 12_000.0;
/// No engine or motor in the game revs this far: a packet that says so is broken (rpm).
const MAX_LIMITER_RPM: f32 = 30_000.0;
/// After an upshift the old gear's shift and limiter looks stay off until the revs have fallen
/// out of them, or for this long at most (s).
const UPSHIFT_QUIET_S: f32 = 0.3;
/// The arm does not answer a dip of the revs that is over within this time (s) and no deeper than
/// this share of the ruler (13 px of 1,340).
const DIP_S: f32 = 0.1;
const DIP_DEPTH: f32 = 0.01;
/// Readings kept for it: enough for [`DIP_S`] at 300 frames a second.
const READINGS: usize = 32;

/// `v`, or 0 when it is not finite.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The revs on one frame, and the time since the frame before it (s).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Reading {
    rpm: f32,
    after: f32,
}

/// The highest revs of the last [`DIP_S`].
///
/// An engine held at one speed shakes by a few rpm from packet to packet. An arm that shook with
/// it would flicker over its whole height, so it stands on the crest of the shake.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Crest(Newest<Reading, READINGS>);

impl Crest {
    /// Takes this frame's revs and returns the crest: `rpm` itself while the engine climbs, and
    /// once it has rested for [`DIP_S`].
    fn over(&mut self, rpm: f32, dt: f32) -> f32 {
        self.0.push(Reading { rpm, after: dt });
        let (mut top, mut age) = (rpm, 0.0);
        for reading in self.0.newest_first() {
            if age > DIP_S {
                break;
            }
            top = top.max(reading.rpm);
            age += reading.after;
        }
        top
    }
}

/// How large a ruler mark is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    /// A numeral, in thousands of rpm.
    Numeral(u8),
    /// Halfway between two numerals.
    Half,
    Fine,
}

/// The rev ruler of one engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    top: f32,
    /// rpm between two marks, and marks between two numerals.
    step: f32,
    per_numeral: u32,
}

impl Scale {
    /// The ruler of an engine that revs to `top_rpm`, or `None` before a car has sent one.
    pub fn new(top_rpm: f32) -> Option<Self> {
        let top = finite(top_rpm);
        if !(MIN_LIMITER_RPM..=MAX_LIMITER_RPM).contains(&top) {
            return None;
        }
        let numeral = if top > WIDE_ENGINE_RPM { 2000.0 } else { 1000.0 };
        let fits = |step: f32| RULER_PX * step / top >= MARK_GAP_PX;
        let step = if fits(100.0) { 100.0 } else { numeral / 8.0 };
        Some(Self {
            top,
            step,
            per_numeral: (numeral / step).round() as u32,
        })
    }

    /// The place of `rpm` on the ruler, 0 to 1.
    pub fn at(&self, rpm: f32) -> f32 {
        (finite(rpm) / self.top).clamp(0.0, 1.0)
    }

    /// The ruler's marks from 0 up: the rpm and how large each one is.
    pub fn marks(&self) -> impl Iterator<Item = (f32, Mark)> {
        let Self { top, step, per_numeral } = *self;
        // A hair over the top, so an exact 8,000 rpm limit keeps its 8.
        let last = ((top + 0.5) / step).floor() as u32;
        (0..=last).map(move |i| {
            let rpm = i as f32 * step;
            let mark = if i.is_multiple_of(per_numeral) {
                Mark::Numeral((rpm / 1000.0).round() as u8)
            } else if (i * 2).is_multiple_of(per_numeral) {
                Mark::Half
            } else {
                Mark::Fine
            };
            (rpm, mark)
        })
    }
}

/// What the revs ask of the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) enum Stage {
    /// Under the first stage, or no gear to shift to.
    #[default]
    Rest,
    Go,
    Caution,
    /// Close to the shift: the red base and the SHIFT mark show.
    Ready,
    /// Shift now: steady, the brightest.
    Shift,
    /// On the limiter: the only state that strobes.
    Limiter,
}

/// What stands beside the gear. It is steady in every state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Beside {
    /// The gear stands alone.
    Nothing,
    /// The two cursors of the shift point.
    Cursors,
    /// The two index marks that point at the gear on the limiter: another shape, so the two states
    /// stay apart at a glance and without colour (rev-limiter spec, RL20).
    Marks,
}

/// How the revs are shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StageRule {
    /// Where the first three rev stages start (shares of the shift rpm).
    pub starts: [f32; 3],
    /// How far under its start a stage lets go (rpm).
    pub release_rpm: f32,
    /// What the driver wants of the limiter.
    pub limiter: LimiterStyle,
}

/// Where the strip's stages start (rpm).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Stages {
    pub go: f32,
    pub caution: f32,
    pub ready: f32,
    pub shift: f32,
    pub limiter: f32,
}

impl Stages {
    fn new(sig: &Signals, starts: [f32; 3]) -> Self {
        let shift = finite(sig.shift_rpm).max(0.0);
        let [go, caution, ready] = starts.map(|s| finite(s).clamp(0.0, 1.0) * shift);
        Self {
            go,
            caution,
            ready,
            shift,
            limiter: finite(sig.limiter_rpm).max(shift),
        }
    }

    /// The stage that `rpm` is in, the limiter aside.
    fn of(&self, rpm: f32) -> Stage {
        match rpm {
            r if r >= self.shift => Stage::Shift,
            r if r >= self.ready => Stage::Ready,
            r if r >= self.caution => Stage::Caution,
            r if r >= self.go => Stage::Go,
            _ => Stage::Rest,
        }
    }
}

/// The rev strip's state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Revs {
    scale: Option<Scale>,
    stages: Stages,
    stage: Stage,
    fill: f32,
    crest: Crest,
    /// The light's end is still on its way down to the revs.
    falling: bool,
    /// The clock and the style of the limiter's light.
    strobe: StrobeClock,
    style: LimiterStyle,
    gear: Option<u8>,
    /// Time left of the quiet after an upshift (s).
    quiet: f32,
    /// The limiter look holds.
    held: bool,
    cue: bool,
    near: bool,
}

impl Revs {
    /// The ruler, once a car has sent its rev limit.
    pub fn scale(&self) -> Option<Scale> {
        self.scale
    }

    /// Where the stages start.
    pub fn stages(&self) -> Stages {
        self.stages
    }

    /// The stage the strip shows.
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// True on the limiter and while the shared signals hold its look between two bounces off it:
    /// the pipe and the fill are grey, and index marks stand beside the gear. The strobe itself
    /// stops with the limiter ([`Revs::limiter_light`]).
    pub fn limiter_look(&self) -> bool {
        self.held
    }

    /// What stands beside the gear.
    pub fn beside_gear(&self) -> Beside {
        if self.held {
            Beside::Marks
        } else if self.stage == Stage::Shift {
            Beside::Cursors
        } else {
            Beside::Nothing
        }
    }

    /// False when the car has no gear to shift to: the strip then shows no build-up colours and
    /// no SHIFT mark. The red zone and the limiter still show.
    pub fn has_cue(&self) -> bool {
        self.cue
    }

    /// True close to the shift point and past it: the red zone and the SHIFT mark show.
    pub fn near(&self) -> bool {
        self.near
    }

    /// The rpm the strip is lit up to, and where the arm stands.
    pub fn fill(&self) -> f32 {
        self.fill
    }

    /// How brightly the limiter's segment shows on this frame, in the driver's style: 0 or 1 at
    /// 10 Hz (it starts lit), the slow breath, or steady at its full light. Dark off the limiter;
    /// the breath and the steady light go on between two bounces.
    pub fn limiter_light(&self) -> f32 {
        Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), self.style)
    }

    /// Advances one frame. `snap` takes the state as it is, with nothing held over from the last
    /// frame.
    pub fn update(&mut self, sig: &Signals, rule: StageRule, dt: f32, snap: bool) {
        let rpm = finite(sig.rpm).max(0.0);
        let dt = finite(dt).max(0.0);
        let release = if snap { 0.0 } else { finite(rule.release_rpm).max(0.0) };
        self.scale = Scale::new(finite(sig.max_rpm).max(finite(sig.limiter_rpm)));
        self.stages = Stages::new(sig, rule.starts);
        self.cue = !sig.no_shift_cue;
        let known = self.scale.is_some() && self.stages.limiter >= MIN_LIMITER_RPM;

        let gear = match sig.gear {
            Gear::Forward(n) => Some(n),
            Gear::Reverse | Gear::Neutral => None,
        };
        let upshift = matches!((self.gear, gear), (Some(from), Some(to)) if to > from);
        self.gear = gear;
        self.quiet = if snap || self.stages.of(rpm) < Stage::Shift {
            0.0
        } else if upshift {
            UPSHIFT_QUIET_S
        } else {
            (self.quiet - dt).max(0.0)
        };
        if snap || upshift {
            self.crest = Crest::default();
        }
        let crest = self.crest.over(rpm, dt);

        self.stage = if !known {
            Stage::Rest
        } else if sig.on_limiter && self.quiet <= 0.0 {
            Stage::Limiter
        } else if !self.cue {
            Stage::Rest
        } else {
            // Up at once; down only once the revs are clear of the stage. Off the limiter the
            // stage comes from the revs again.
            let (up, down) = (self.stages.of(rpm), self.stages.of(rpm + release));
            let was = self.stage.min(Stage::Shift);
            let stage = was.clamp(up, down.max(up));
            if self.quiet > 0.0 {
                stage.min(Stage::Ready)
            } else {
                stage
            }
        };
        // The shared hold lasts while the old gear's revs are still on the limiter; here the look
        // goes with the gear.
        let speaks = known && self.quiet <= 0.0;
        self.held = speaks && sig.limiter_held;
        self.fill = if self.held {
            finite(sig.light_rpm()).max(rpm)
        } else {
            let depth = DIP_DEPTH * self.scale.map_or(0.0, |scale| scale.top);
            crest.min(rpm + depth)
        };
        self.falling = self.fill > rpm;
        let release = if self.near { release } else { 0.0 };
        self.near = known && (self.held || rpm + release >= self.stages.ready);
        self.style = rule.limiter;
        self.strobe.update(speaks && sig.limiter_light_on(rule.limiter), dt);
    }

    /// True while the strip changes with no new packet.
    pub fn animating(&self) -> bool {
        self.limiter_look() || self.falling
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review;
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{SignalSmoother, Tokens};

    const DT: f32 = 1.0 / 60.0;
    const RULE: StageRule = StageRule {
        starts: [0.75, 0.85, 0.93],
        release_rpm: 120.0,
        limiter: LimiterStyle::Strobe,
    };
    /// The limiters of the rev-limiter spec's tests, and the two ends the dash gates drive.
    const LIMITERS: [f32; 10] = [
        3400.0, 4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0, 24_000.0,
    ];

    fn signals(rpm: f32, limiter: f32, gear: u8) -> Signals {
        let on_limiter = rpm >= limiter * 0.985;
        Signals {
            race_on: true,
            rpm,
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: limiter * 0.97,
            on_limiter,
            limiter_held: on_limiter,
            limiter_peak_rpm: if on_limiter { rpm } else { 0.0 },
            gear: Gear::Forward(gear),
            ..Signals::default()
        }
    }

    fn feed(revs: &mut Revs, sig: &Signals) {
        revs.update(sig, RULE, DT, false);
    }

    /// The revs behind the shared signals, as the host drives them: an engine that cuts at 8,000.
    struct Bench {
        smoother: SignalSmoother,
        config: AppConfig,
        tokens: Tokens,
        dt: f32,
        rule: StageRule,
        revs: Revs,
    }

    impl Bench {
        fn new(hz: f32) -> Self {
            Self {
                smoother: SignalSmoother::new(),
                config: AppConfig::default(),
                tokens: Tokens::default(),
                dt: 1.0 / hz,
                rule: RULE,
                revs: Revs::default(),
            }
        }

        fn step(&mut self, rpm: f32, gear: u8) -> &Revs {
            let data = FH6TelemetryData {
                is_race_on: 1,
                engine_max_rpm: 8000.0,
                current_engine_rpm: rpm,
                gear,
                ..FH6TelemetryData::default()
            };
            let sig = self.smoother.update(&data, &self.config, &self.tokens, self.dt);
            self.revs.update(&sig, self.rule, self.dt, false);
            &self.revs
        }
    }

    #[test]
    fn the_ruler_ends_at_the_engines_own_limit() {
        for limiter in LIMITERS {
            let scale = Scale::new(limiter).expect("a limiter makes a ruler");
            assert_eq!(scale.top, limiter);
            assert_eq!(scale.at(limiter), 1.0);
            assert_eq!(scale.at(limiter * 2.0), 1.0);
            assert_eq!(scale.at(0.5 * limiter), 0.5);
            let marks: Vec<(f32, Mark)> = scale.marks().collect();
            assert_eq!(marks[0], (0.0, Mark::Numeral(0)));
            let last = marks.last().expect("marks").0;
            assert!(last <= limiter && limiter - last < scale.step, "{limiter}: {last}");
        }
        // A broken packet gets no ruler, and never a million marks.
        for broken in [0.0, 999.0, 30_001.0, 1.0e7, f32::INFINITY, f32::NAN] {
            assert_eq!(Scale::new(broken), None, "{broken}");
        }
    }

    #[test]
    fn marks_and_numerals_keep_their_distance() {
        for limiter in LIMITERS {
            let scale = Scale::new(limiter).expect("a ruler");
            let px = RULER_PX / limiter;
            assert!(
                scale.step * px >= MARK_GAP_PX,
                "{limiter}: marks {} px",
                scale.step * px
            );
            let numerals: Vec<f32> = scale
                .marks()
                .filter(|(_, m)| matches!(m, Mark::Numeral(_)))
                .map(|(rpm, _)| rpm)
                .collect();
            assert!((4..=13).contains(&numerals.len()), "{limiter}: {}", numerals.len());
            let gap = (numerals[1] - numerals[0]) * px;
            assert!(gap >= 100.0, "{limiter}: numerals {gap} px apart");
            let halves = scale.marks().filter(|(_, m)| *m == Mark::Half).count();
            assert!(halves + 1 >= numerals.len() - 1, "{limiter}: {halves} halves");
        }
    }

    #[test]
    fn the_red_zone_runs_from_the_shift_to_the_limiter() {
        for limiter in LIMITERS {
            let mut revs = Revs::default();
            feed(&mut revs, &signals(2000.0, limiter, 3));
            let s = revs.stages();
            assert_eq!(s.shift, limiter * 0.97);
            assert_eq!(s.limiter, limiter);
            assert!(s.go < s.caution && s.caution < s.ready && s.ready < s.shift && s.shift < s.limiter);
        }
    }

    #[test]
    fn a_learned_cut_moves_the_marks_and_not_the_ruler() {
        let mut revs = Revs::default();
        let mut sig = signals(5000.0, 8000.0, 3);
        feed(&mut revs, &sig);
        let ruler = revs.scale();
        // The shared learner finds that the engine cuts 600 rpm under what the packet says.
        sig.limiter_rpm = 7400.0;
        sig.shift_rpm = 7169.0;
        feed(&mut revs, &sig);
        assert_eq!(revs.scale(), ruler);
        assert_eq!(revs.stages().limiter, 7400.0);
        // The other way round, the ruler makes room for the limiter.
        sig.limiter_rpm = 8300.0;
        feed(&mut revs, &sig);
        assert_eq!(revs.scale().map(|s| s.top), Some(8300.0));
    }

    #[test]
    fn a_shake_of_the_revs_does_not_move_the_arm() {
        for limiter in LIMITERS {
            for hz in [60.0_f32, 144.0, 240.0] {
                let mut revs = Revs::default();
                let (held, shake) = (0.6 * limiter, 0.0035 * limiter);
                for frame in 0..hz as u32 {
                    // Sixty packets a second, up and down in turn.
                    let packet = (frame as f32 / hz * 60.0) as u32;
                    let rpm = held + if packet.is_multiple_of(2) { shake } else { -shake };
                    revs.update(&signals(rpm, limiter, 3), RULE, 1.0 / hz, false);
                    assert_eq!(revs.fill(), held + shake, "{limiter} rpm, {hz} Hz, frame {frame}");
                }
            }
        }
    }

    #[test]
    fn the_arm_climbs_with_the_engine_and_rests_on_it_again_after_a_fall() {
        let limiter = 8000.0;
        let mut revs = Revs::default();
        for rpm in (2000..7000).step_by(70).map(|rpm| rpm as f32) {
            feed(&mut revs, &signals(rpm, limiter, 3));
            assert_eq!(revs.fill(), rpm, "late on the way up");
        }
        for rpm in (3000..7000).rev().step_by(45).map(|rpm| rpm as f32) {
            feed(&mut revs, &signals(rpm, limiter, 3));
            let behind = revs.fill() - rpm;
            assert!(
                (0.0..=0.01 * limiter + 0.01).contains(&behind),
                "{behind} rpm behind at {rpm}"
            );
            assert!(revs.animating() || behind == 0.0);
        }
        for _ in 0..8 {
            feed(&mut revs, &signals(3000.0, limiter, 3));
        }
        assert_eq!(revs.fill(), 3000.0);
        assert!(!revs.animating());
    }

    #[test]
    fn an_upshift_takes_the_arm_to_the_new_gear_at_once() {
        let mut revs = Revs::default();
        feed(&mut revs, &signals(7000.0, 8000.0, 3));
        feed(&mut revs, &signals(6980.0, 8000.0, 4));
        assert_eq!(revs.fill(), 6980.0);
    }

    #[test]
    fn stages_come_on_at_their_start_and_let_go_below_it() {
        let limiter = 8000.0;
        let shift = 7760.0;
        let mut revs = Revs::default();
        for (rpm, want) in [
            (3000.0, Stage::Rest),
            (0.75 * shift, Stage::Go),
            (0.85 * shift + 1.0, Stage::Caution),
            (0.93 * shift + 1.0, Stage::Ready),
            (shift, Stage::Shift),
            (shift - 119.0, Stage::Shift),
            (shift - 121.0, Stage::Ready),
            (shift, Stage::Shift),
            (0.985 * limiter, Stage::Limiter),
        ] {
            feed(&mut revs, &signals(rpm, limiter, 3));
            assert_eq!(revs.stage(), want, "{rpm} rpm");
        }
    }

    #[test]
    fn only_the_limiter_strobes_and_it_starts_lit() {
        let mut revs = Revs::default();
        for _ in 0..60 {
            feed(&mut revs, &signals(7800.0, 8000.0, 3));
            assert_eq!(revs.stage(), Stage::Shift);
            assert_eq!(revs.limiter_light(), 0.0);
        }
        for i in 0..24 {
            // The bounce of the cut, inside the shared latch.
            let mut sig = signals(if i % 2 == 0 { 7990.0 } else { 7850.0 }, 8000.0, 3);
            (sig.on_limiter, sig.limiter_held) = (true, true);
            sig.limiter_peak_rpm = 7990.0;
            feed(&mut revs, &sig);
            let want = if (i / 3) % 2 == 0 { 1.0 } else { 0.0 };
            assert_eq!(revs.limiter_light(), want, "frame {i}: three on, three off");
            assert_eq!(revs.fill(), 7990.0, "the strip stands still on the limiter");
        }
    }

    #[test]
    fn the_shift_never_comes_after_the_limiter_on_the_way_up() {
        // At 1.00 the engine is on its limiter before it reaches the shift point.
        for (share, shifts) in [(0.80, true), (0.97, true), (1.0, false)] {
            let mut bench = Bench::new(60.0);
            bench.config.shift_point_pct = Some(share);
            let (mut last, mut seen) = (Stage::Rest, false);
            for i in 0..=400 {
                let rpm = 4000.0 + 10.0 * i as f32;
                let revs = bench.step(rpm, 3);
                assert!(revs.stage() >= last, "{share}: {last:?} to {:?} at {rpm}", revs.stage());
                last = revs.stage();
                seen |= last == Stage::Shift;
                // The limiter implies the shift: its red zone shows too.
                assert!(last < Stage::Shift || revs.near(), "{share}: {last:?} at {rpm}");
            }
            assert_eq!((last, seen), (Stage::Limiter, shifts), "{share}");
        }
    }

    #[test]
    fn waiting_past_the_shift_point_never_looks_like_the_limiter() {
        for (share, rpm) in [(0.80, 6500.0), (0.80, 7850.0), (0.97, 7850.0)] {
            let mut bench = Bench::new(60.0);
            bench.config.shift_point_pct = Some(share);
            for i in 0..150 {
                let revs = bench.step(rpm, 3);
                assert_eq!(revs.stage(), Stage::Shift, "{share}, {rpm} rpm, frame {i}");
                assert_eq!(revs.beside_gear(), Beside::Cursors, "{share}, {rpm} rpm, frame {i}");
                assert_eq!(revs.limiter_light(), 0.0, "{share}, {rpm} rpm, frame {i}");
            }
        }
    }

    #[test]
    fn revs_that_bounce_off_the_limiter_do_not_flicker_the_strip() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut bench = Bench::new(hz);
            let (mut on, mut off, mut looks, mut ends) = (0, 0, 0, [f32::MAX, 0.0]);
            for i in 0..(2.0 * hz) as u32 {
                // 4% at 8 Hz, deeper than the shared latch: it leaves the limiter on every bounce.
                let t = i as f32 / hz;
                let rpm = 8000.0 * (0.98 + 0.02 * (std::f32::consts::TAU * 8.0 * t).cos());
                let was = bench.revs.limiter_look();
                let revs = bench.step(rpm, 4);
                let limiting = revs.stage() == Stage::Limiter;
                on += u32::from(limiting);
                off += u32::from(!limiting);
                looks += u32::from(revs.limiter_look() != was);
                ends = [revs.fill().min(ends[0]), revs.fill().max(ends[1])];
            }
            assert!(on > 20 && off > 20, "{hz} Hz: {on} frames on the limiter, {off} off it");
            assert_eq!(looks, 1, "{hz} Hz: the look changed {looks} times");
            // One rpm is a sixth of a pixel on the ruler.
            assert!(ends[1] - ends[0] <= 1.0, "{hz} Hz: the strip ends between {ends:?}");
        }
    }

    #[test]
    fn the_calm_limiter_lights_go_on_between_two_bounces() {
        for (limiter, step) in [(LimiterStyle::Steady, 0.0), (LimiterStyle::Breath, 0.06)] {
            let mut bench = Bench::new(60.0);
            bench.rule.limiter = limiter;
            bench.step(7700.0, 4);
            assert_eq!(bench.revs.limiter_light(), 0.0, "{limiter}");
            let mut last = bench.step(8000.0, 4).limiter_light();
            let mut off = 0;
            for i in 1..120_u32 {
                // 4% down and up again, eight times a second.
                let rpm = if i % 8 < 4 { 8000.0 } else { 7680.0 };
                let revs = bench.step(rpm, 4);
                off += u32::from(revs.stage() != Stage::Limiter);
                let light = revs.limiter_light();
                assert!(light >= 0.6 - 1.0e-4, "{limiter}, frame {i}: {light}");
                assert!(
                    (light - last).abs() <= step + 1.0e-4,
                    "{limiter}, frame {i}: {last} to {light}"
                );
                last = light;
            }
            assert!(off > 20, "{limiter}: the engine never left the limiter");
        }
    }

    #[test]
    fn an_upshift_ends_the_limiter_look_at_once() {
        let mut bench = Bench::new(60.0);
        bench.step(8000.0, 3);
        let revs = bench.step(7700.0, 3);
        assert!(revs.limiter_look() && revs.stage() != Stage::Limiter);
        assert!(!bench.step(7690.0, 4).limiter_look());
        // Also when the revs have not fallen yet.
        bench.step(6000.0, 4);
        assert!(bench.step(8000.0, 4).limiter_look());
        assert!(!bench.step(7990.0, 5).limiter_look());
    }

    #[test]
    fn the_strobe_keeps_its_rate_on_a_fast_screen() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut revs = Revs::default();
            let sig = signals(8000.0, 8000.0, 4);
            let mut edges = 0;
            let mut last = true;
            for i in 0..(2.0 * hz) as u32 {
                revs.update(&sig, RULE, 1.0 / hz, false);
                let lit = revs.limiter_light() > 0.5;
                assert!(i > 0 || lit, "{hz} Hz starts dark");
                edges += u32::from(lit != last);
                last = lit;
            }
            assert!((39..=40).contains(&edges), "{hz} Hz: {edges} changes in 2 s");
        }
    }

    #[test]
    fn an_upshift_ends_the_shift_and_the_strobe_on_its_own_frame() {
        let mut revs = Revs::default();
        for _ in 0..10 {
            feed(&mut revs, &signals(8000.0, 8000.0, 3));
        }
        assert_eq!(revs.stage(), Stage::Limiter);
        // The packet names the new gear before the revs have fallen.
        for rpm in [7990.0, 7900.0, 7780.0] {
            feed(&mut revs, &signals(rpm, 8000.0, 4));
            assert_eq!(revs.stage(), Stage::Ready, "{rpm} rpm in the new gear");
            assert_eq!(revs.limiter_light(), 0.0);
        }
        feed(&mut revs, &signals(6200.0, 8000.0, 4));
        assert_eq!(revs.stage(), Stage::Go);
        // Back up to the top of the new gear, everything works again at once.
        feed(&mut revs, &signals(7800.0, 8000.0, 4));
        assert_eq!(revs.stage(), Stage::Shift);
        feed(&mut revs, &signals(7900.0, 8000.0, 4));
        assert_eq!(revs.stage(), Stage::Limiter);
    }

    #[test]
    fn wheels_that_spin_in_the_new_gear_get_their_limiter_back() {
        let mut revs = Revs::default();
        feed(&mut revs, &signals(8000.0, 8000.0, 1));
        let mut quiet = 0;
        for _ in 0..30 {
            feed(&mut revs, &signals(8000.0, 8000.0, 2));
            quiet += u32::from(revs.stage() != Stage::Limiter);
        }
        assert!((17..=20).contains(&quiet), "{quiet} frames without it");
    }

    #[test]
    fn a_downshift_into_the_limiter_strobes_at_once() {
        let mut revs = Revs::default();
        feed(&mut revs, &signals(5000.0, 8000.0, 4));
        feed(&mut revs, &signals(8000.0, 8000.0, 3));
        assert_eq!(revs.stage(), Stage::Limiter);
    }

    #[test]
    fn with_no_gear_to_shift_to_only_the_limiter_speaks() {
        let mut revs = Revs::default();
        for rpm in [6000.0, 7000.0, 7500.0, 7780.0] {
            let mut sig = signals(rpm, 8000.0, 7);
            sig.top_gear = true;
            sig.no_shift_cue = true;
            feed(&mut revs, &sig);
            assert_eq!(revs.stage(), Stage::Rest, "{rpm} rpm");
            assert!(!revs.has_cue());
        }
        assert_eq!(revs.beside_gear(), Beside::Nothing);
        let mut sig = signals(8000.0, 8000.0, 7);
        sig.no_shift_cue = true;
        feed(&mut revs, &sig);
        assert_eq!(revs.stage(), Stage::Limiter);
        assert_eq!(revs.beside_gear(), Beside::Marks);
    }

    #[test]
    fn the_limiter_puts_another_shape_beside_the_gear_than_the_shift() {
        let mut revs = Revs::default();
        for (rpm, want) in [
            (3000.0, Beside::Nothing),
            (7700.0, Beside::Nothing),
            (7760.0, Beside::Cursors),
            (7990.0, Beside::Marks),
        ] {
            feed(&mut revs, &signals(rpm, 8000.0, 3));
            assert_eq!(revs.beside_gear(), want, "{rpm} rpm");
        }
        // Between two bounces the marks stay.
        let mut sig = signals(7700.0, 8000.0, 3);
        sig.limiter_held = true;
        feed(&mut revs, &sig);
        assert_eq!(revs.beside_gear(), Beside::Marks);
        // An upshift takes them off on its own frame.
        feed(&mut revs, &signals(7900.0, 8000.0, 4));
        assert_eq!(revs.beside_gear(), Beside::Nothing);
    }

    #[test]
    fn nothing_shows_before_a_car_has_sent_its_limiter() {
        let mut revs = Revs::default();
        for rpm in [0.0, 900.0, 5000.0, f32::NAN, f32::INFINITY] {
            let mut sig = signals(rpm, 0.0, 1);
            sig.max_rpm = 1.0;
            // The shared latch is off without a limiter.
            (sig.on_limiter, sig.limiter_held) = (false, false);
            feed(&mut revs, &sig);
            assert_eq!(revs.scale(), None);
            assert_eq!(revs.stage(), Stage::Rest);
            assert!(!revs.animating());
        }
    }

    #[test]
    fn a_snapped_frame_takes_the_state_as_it_is() {
        let mut revs = Revs::default();
        feed(&mut revs, &signals(7800.0, 8000.0, 3));
        // 60 rpm under the shift is held by the release, but not across a gap.
        revs.update(&signals(7700.0, 8000.0, 3), RULE, DT, true);
        assert_eq!(revs.stage(), Stage::Ready);
        // Coming back in a higher gear on the limiter is no upshift.
        revs.update(&signals(8000.0, 8000.0, 5), RULE, DT, true);
        assert_eq!(revs.stage(), Stage::Limiter);
    }

    #[test]
    fn the_held_review_sequence_shows_every_state_in_turn() {
        for limiter in [3400.0, 8700.0, 18_000.0] {
            let (config, tokens) = (AppConfig::default(), Tokens::default());
            let mut smoother = SignalSmoother::new();
            let mut revs = Revs::default();
            for i in 0..review::HELD_SEQUENCE_FRAMES {
                let data = review::held_sequence_frame(i, limiter);
                let sig = smoother.update(&data, &config, &tokens, review::SEQUENCE_DT);
                feed(&mut revs, &sig);
                if review::HELD_SHIFT_FRAMES.contains(&i) {
                    assert_eq!(revs.stage(), Stage::Shift, "{limiter} rpm car, frame {i}");
                }
                if review::HELD_LIMITER_FRAMES.contains(&i) {
                    assert_eq!(revs.stage(), Stage::Limiter, "{limiter} rpm car, frame {i}");
                }
            }
        }
    }
}
