//! The split-seconds hand's catch-up (spec "Catch-up", board v3 state 06).
//!
//! On a forward upshift the clamp shuts on the split-seconds wheel and the split hand stands. A
//! clamp holds a wheel, not a number: what stands is an angle, the one the revs had on the last
//! frame in the gear that was left, on the scale as the dial showed it then. The dial may turn to the
//! next gear's shift point under the held hand; the hand does not turn with it. The shift is judged
//! by the shift point of the gear that was left ([`Capture`]), so the shift into the top gear, which
//! has no point of its own, is judged too.
//!
//! The capture is confirmed when the rpm falls to `rpm_before · k_{g+1} ÷ k_g` within 15%, and at
//! least half the way there (the live ratio table, rpm per m/s per gear); unconfirmed, it lets go
//! with no shot. Confirmed, the hand stands for 1.2 s from the capture while the coach band shows how
//! far the shift was from the shift point, and a shot lands in the five-shot group. Then the jaws open
//! and on the next frame the hand flies to the main hand, wherever that has got to, on the critically
//! damped `snap` spring (no overshoot, no lag behind a climbing engine).
//!
//! No capture into or out of reverse or from neutral, with more than 3 g on the car, or out of a gear
//! with no shift cue (top gear, EVs: RL17). Neutral between two forward gears is the shift itself.

use super::geom::Scale;
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, Signals, Spring, SpringSpec};

/// How long the split hand holds after a capture (s).
pub const HOLD_S: f32 = 1.2;
/// How long a capture waits for the rpm drop that confirms it (s).
pub const CONFIRM_S: f32 = 0.5;
/// The rpm after the shift must match the ratio step within this fraction.
pub const CONFIRM_TOL: f32 = 0.15;
/// Without a learned ratio, a drop of at least this fraction confirms.
pub const BLIND_DROP: f32 = 0.10;
/// No capture with more G than this on the car.
pub const MAX_G: f32 = 3.0;
/// Shots kept in the group.
pub const SHOTS: usize = 5;
/// "Go": the shift within this many rpm of the shift point.
pub const GO_RPM: f32 = 100.0;
/// "Caution": within this many rpm; beyond it "warning".
pub const CAUTION_RPM: f32 = 300.0;
/// Below this speed the ratio table does not learn (m/s).
const LEARN_MIN_MS: f32 = 4.0;
/// How fast a ratio follows a new sample (time constant, s).
const LEARN_TAU: f32 = 0.16;
/// A hand this close to where it flies has arrived (degrees: a third of a px at the tip).
const ARRIVED_DEG: f32 = 0.02;

/// How close a shift came to the shift point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// Within ±100 rpm.
    Go,
    /// Within ±300 rpm.
    Caution,
    /// Further out.
    Warning,
}

/// The band of a shift `delta` rpm from the shift point.
#[must_use]
pub fn band(delta: f32) -> Band {
    let d = delta.abs();
    if d <= GO_RPM {
        Band::Go
    } else if d <= CAUTION_RPM {
        Band::Caution
    } else {
        Band::Warning
    }
}

/// The rpm the engine lands on after a shift from a gear of ratio `k_from` (rpm per m/s) to one
/// of `k_to` at the same road speed: `rpm_before · k_to ÷ k_from`. `None` without both ratios.
#[must_use]
pub fn rpm_after(rpm_before: f32, k_from: f32, k_to: f32) -> Option<f32> {
    if k_from > 1.0 && k_to > 1.0 && k_from.is_finite() && k_to.is_finite() && rpm_before.is_finite() {
        Some(rpm_before * k_to / k_from)
    } else {
        None
    }
}

/// The last five shots, as rpm from the shift point (oldest first when read).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShotRing {
    vals: [f32; SHOTS],
    len: usize,
    next: usize,
}

impl ShotRing {
    /// Adds a shot, dropping the oldest when full.
    pub fn push(&mut self, delta: f32) {
        self.vals[self.next] = delta;
        self.next = (self.next + 1) % SHOTS;
        self.len = (self.len + 1).min(SHOTS);
    }

    /// Shots held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// True with no shot yet.
    #[cfg(test)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Shot `i` from the oldest (0) to the newest (`len − 1`).
    #[must_use]
    pub fn get(&self, i: usize) -> Option<f32> {
        if i >= self.len {
            return None;
        }
        let start = (self.next + SHOTS - self.len) % SHOTS;
        Some(self.vals[(start + i) % SHOTS])
    }
}

/// A shift as the clamp caught it: the revs on the last frame in the gear that was left, that gear's
/// shift point, and the scale as the dial showed it on that frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capture {
    gear: u8,
    rpm: f32,
    point: f32,
    scale: Scale,
}

impl Capture {
    /// How far the shift was from the shift point of the gear that was left (rpm; early is
    /// negative).
    #[must_use]
    pub fn miss(&self) -> f32 {
        self.rpm - self.point
    }

    /// Where the split hand stands (dial degrees).
    #[must_use]
    pub fn deg(&self) -> f32 {
        self.scale.angle(self.rpm)
    }

    /// Where the revs `d` rpm from that shift point stood on the dial (dial degrees). The dial may
    /// have turned since; the held hand and what it is measured by have not.
    #[must_use]
    pub fn mark(&self, d: f32) -> f32 {
        self.scale.angle(self.point + d)
    }
}

/// Where the split hand is in its cycle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Riding on the main hand (the split hand's role fallback: superimposed).
    Riding,
    /// Caught; the gear is left and the next one not yet in (neutral), `t` since the capture.
    Between {
        /// Seconds since the capture.
        t: f32,
    },
    /// Caught, waiting for the rpm drop that confirms it (`t` since the capture).
    Pending {
        /// Seconds since the capture.
        t: f32,
        /// The rpm the ratio step predicts, if both ratios are known.
        expect: Option<f32>,
    },
    /// Confirmed and held (`t` since the capture).
    Held {
        /// Seconds since the capture.
        t: f32,
    },
    /// The jaws open; the hand still stands on this frame.
    Opening,
    /// Flying to the main hand.
    Catching,
}

/// What the last frame showed: a shift is caught by it, because the frame of the gear edge
/// already belongs to the next gear.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Before {
    gear: Gear,
    rpm: f32,
    point: f32,
    no_shift_cue: bool,
    scale: Scale,
}

/// The split hand's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CatchUp {
    /// Learned rpm per m/s for gears 1..=10 (0 = not yet seen).
    ratios: [f32; 10],
    /// How long the gear has been in (s).
    since_gear: f32,
    before: Before,
    phase: Phase,
    /// The last shift caught.
    capture: Capture,
    /// Where the split hand is shown (dial degrees), and how far it still has to fly from there to
    /// what it follows: the main hand, or the angle it is held at.
    shown: f32,
    away: Spring,
    shots: ShotRing,
    /// Column wheel steps: one shuts the clamp, the next opens it.
    steps: u32,
}

impl CatchUp {
    /// Riding on the main hand, with no ratios and no shots.
    #[must_use]
    pub fn new(snap: SpringSpec) -> Self {
        let scale = Scale::default();
        Self {
            ratios: [0.0; 10],
            since_gear: 0.0,
            before: Before {
                gear: Gear::Neutral,
                rpm: 0.0,
                point: scale.shift,
                no_shift_cue: true,
                scale,
            },
            phase: Phase::Riding,
            capture: Capture {
                gear: 0,
                rpm: scale.shift,
                point: scale.shift,
                scale,
            },
            shown: scale.angle(0.0),
            away: Spring::new(snap, 0.0),
            shots: ShotRing::default(),
            steps: 0,
        }
    }

    /// Takes the car as it is: the split hand rides on the main hand, which stands at `stood` rpm and
    /// shows `main_deg`. `new_car` also forgets the ratios and the shots, which belong to the car.
    pub fn snap(&mut self, s: &Signals, scale: Scale, stood: f32, main_deg: f32, new_car: bool) {
        if new_car {
            self.ratios = [0.0; 10];
            self.shots = ShotRing::default();
        }
        if self.holds() {
            self.steps = self.steps.wrapping_add(1);
        }
        self.phase = Phase::Riding;
        self.since_gear = 0.0;
        self.away.reset(0.0);
        self.shown = finite_or(main_deg, self.shown);
        self.remember(s, scale, stood);
    }

    /// Advances one frame. `scale` is the scale as drawn on this frame, `stood` the rpm the main hand
    /// stands at and `main_deg` the angle it shows.
    pub fn update(&mut self, s: &Signals, scale: Scale, stood: f32, main_deg: f32, dt: f32) {
        let dt = finite_or(dt, 0.0).clamp(0.0, 0.25);
        let main_deg = finite_or(main_deg, self.shown);
        let rpm = finite_or(s.rpm, 0.0).max(0.0);
        self.since_gear = if s.gear == self.before.gear {
            self.since_gear + dt
        } else {
            0.0
        };
        // The ratios and the counter are the driver's: the OSD's dyno runs with the race off and teaches
        // neither.
        if s.race_on {
            self.learn(s, rpm, dt);
        }
        let caught = self.catch(s);
        match self.phase {
            Phase::Riding => self.shown = main_deg,
            Phase::Between { t } => {
                let t = t + dt;
                self.stand(caught, dt);
                match s.gear {
                    Gear::Neutral if t <= CONFIRM_S => self.phase = Phase::Between { t },
                    Gear::Forward(g) if g > self.capture.gear => {
                        let expect = self.expected(s, g);
                        self.confirm(s, t, expect);
                    }
                    _ => self.release(),
                }
            }
            Phase::Pending { t, expect } => {
                self.stand(caught, dt);
                if matches!(s.gear, Gear::Forward(_)) {
                    self.confirm(s, t + dt, expect);
                } else {
                    self.release();
                }
            }
            Phase::Held { t } => {
                let t = t + dt;
                self.stand(caught, dt);
                if t >= HOLD_S || !matches!(s.gear, Gear::Forward(_)) {
                    self.release();
                } else {
                    self.phase = Phase::Held { t };
                }
            }
            Phase::Opening => {
                self.phase = Phase::Catching;
                self.away.reset(self.shown - main_deg);
                self.fly(main_deg, dt);
            }
            Phase::Catching => self.fly(main_deg, dt),
        }
        self.remember(s, scale, stood);
    }

    /// Shuts the clamp when this frame's gear is above the last one's, or neutral on the way there.
    /// True when it caught a shift.
    fn catch(&mut self, s: &Signals) -> bool {
        let Gear::Forward(from) = self.before.gear else {
            return false;
        };
        let to = match s.gear {
            Gear::Forward(to) if to > from => Some(to),
            Gear::Neutral => None,
            _ => return false,
        };
        let calm = s.g_lat.hypot(s.g_long) <= MAX_G;
        let running = self.before.rpm > finite_or(s.idle_rpm, 0.0).max(0.0);
        if self.before.no_shift_cue || !calm || !running {
            return false;
        }
        // From open jaws one step shuts them; from shut ones the wheel passes a whole pitch.
        self.steps = self.steps.wrapping_add(if self.holds() { 2 } else { 1 });
        self.capture = Capture {
            gear: from,
            rpm: self.before.rpm,
            point: self.before.point,
            scale: self.before.scale,
        };
        // A hand that rides on the main hand is where it is caught. One that is held or flying
        // still has to get there, with the jaws open.
        let away = if self.phase == Phase::Riding {
            0.0
        } else {
            self.shown - self.capture.deg()
        };
        self.away.reset(away);
        self.phase = match to {
            Some(to) => Phase::Pending {
                t: 0.0,
                expect: self.expected(s, to),
            },
            None => Phase::Between { t: 0.0 },
        };
        true
    }

    /// The rpm a shift from the caught gear into `to` lands on, with both ratios known. The dyno's
    /// gearbox is not the car's.
    fn expected(&self, s: &Signals, to: u8) -> Option<f32> {
        if !s.race_on {
            return None;
        }
        rpm_after(self.capture.rpm, self.ratio(self.capture.gear), self.ratio(to)).filter(|e| *e < self.capture.rpm)
    }

    /// Scores the shift once the revs have fallen as the ratio step says; lets go when they have not
    /// within [`CONFIRM_S`]. Only a shift in a race is counted.
    fn confirm(&mut self, s: &Signals, t: f32, expect: Option<f32>) {
        let from = self.capture.rpm;
        let rpm = finite_or(s.rpm, 0.0).max(0.0);
        let landed = match expect {
            Some(e) => (rpm - e).abs() <= CONFIRM_TOL * e && rpm <= 0.5 * (from + e),
            None => rpm <= (1.0 - BLIND_DROP) * from,
        };
        if landed {
            if s.race_on {
                self.shots.push(self.capture.miss());
            }
            self.phase = Phase::Held { t };
        } else if t > CONFIRM_S {
            self.release();
        } else {
            self.phase = Phase::Pending { t, expect };
        }
    }

    /// Holds the hand at the angle it was caught at. On the frame of a catch out of open jaws it is
    /// not there yet: it leaves on the next frame.
    fn stand(&mut self, caught: bool, dt: f32) {
        if self.away.value() != 0.0 {
            if !caught {
                self.away.update(0.0, dt);
            }
            if self.away.value().abs() < ARRIVED_DEG {
                self.away.reset(0.0);
            }
        }
        self.shown = self.capture.deg() + self.away.value();
    }

    /// Flies on to the main hand at `main_deg`, and rides on it once there.
    fn fly(&mut self, main_deg: f32, dt: f32) {
        self.away.update(0.0, dt);
        if self.away.value().abs() < ARRIVED_DEG {
            self.away.reset(0.0);
            self.phase = Phase::Riding;
        }
        self.shown = main_deg + self.away.value();
    }

    /// Opens the jaws: the hand stands for this frame and flies from the next.
    fn release(&mut self) {
        self.phase = Phase::Opening;
        self.steps = self.steps.wrapping_add(1);
    }

    /// Keeps this frame for the next one's gear edge.
    fn remember(&mut self, s: &Signals, scale: Scale, stood: f32) {
        self.before = Before {
            gear: s.gear,
            // Where the hand stood: a shift in the middle of a bounce is one off the limiter.
            rpm: finite_or(stood, 0.0).max(0.0),
            point: finite_or(s.shift_rpm, scale.shift),
            no_shift_cue: s.no_shift_cue,
            scale,
        };
    }

    /// Learns the current gear's rpm per m/s while the car drives in it. Not while a shift may still
    /// be settling: the revs of the last gear would pass for this one's.
    fn learn(&mut self, s: &Signals, rpm: f32, dt: f32) {
        let Gear::Forward(n) = s.gear else { return };
        let i = usize::from(n.clamp(1, 10)) - 1;
        if !(self.since_gear > CONFIRM_S
            && s.speed_ms.is_finite()
            && s.speed_ms > LEARN_MIN_MS
            && s.clutch < 0.2
            && rpm > s.idle_rpm + 300.0)
        {
            return;
        }
        let k = rpm / s.speed_ms;
        if !k.is_finite() || k <= 1.0 {
            return;
        }
        let old = self.ratios[i];
        self.ratios[i] = if old > 0.0 {
            old + (k - old) * (1.0 - (-dt / LEARN_TAU).exp())
        } else {
            k
        };
    }

    /// The learned ratio of gear `n` (rpm per m/s; 0 when not yet seen).
    #[must_use]
    pub fn ratio(&self, n: u8) -> f32 {
        self.ratios[usize::from(n.clamp(1, 10)) - 1]
    }

    /// The phase.
    #[cfg(test)]
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The angle the split hand shows (dial degrees).
    #[must_use]
    pub fn shown_deg(&self) -> f32 {
        self.shown
    }

    /// The shift the coach shows: confirmed, and held.
    #[must_use]
    pub fn coach(&self) -> Option<&Capture> {
        matches!(self.phase, Phase::Held { .. }).then_some(&self.capture)
    }

    /// True while a shift is held (confirmed or not).
    fn holds(&self) -> bool {
        matches!(
            self.phase,
            Phase::Between { .. } | Phase::Pending { .. } | Phase::Held { .. }
        )
    }

    /// True while the jaws are shut on the wheel: from the frame the hand stops to the frame before
    /// it leaves.
    #[must_use]
    pub fn clamped(&self) -> bool {
        self.holds() && self.away.value() == 0.0
    }

    /// The shots.
    #[must_use]
    pub fn shots(&self) -> &ShotRing {
        &self.shots
    }

    /// Column wheel steps so far: odd while a shift is held.
    #[must_use]
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// True while the split hand moves or holds without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.phase != Phase::Riding
    }
}

#[cfg(test)]
mod tests {
    use super::super::motion::{hand_rpm, ScaleTurn};
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];
    /// rpm per m/s of the test car's 2nd, 3rd and 4th.
    const K2: f32 = 200.0;
    const K3: f32 = 150.0;
    const K4: f32 = 115.0;

    fn snap() -> SpringSpec {
        SpringSpec {
            period: 0.102,
            zeta: 1.0,
        }
    }

    fn sig(rpm: f32, gear: u8, speed_ms: f32) -> Signals {
        Signals {
            rpm,
            gear: Gear::Forward(gear),
            speed_ms,
            idle_rpm: 900.0,
            shift_rpm: 7760.0,
            max_rpm: 8000.0,
            limiter_rpm: 8000.0,
            race_on: true,
            ..Signals::default()
        }
    }

    /// The split hand on a dial that turns to each gear's shift point, as the dash runs them.
    struct Rig {
        c: CatchUp,
        turn: ScaleTurn,
        main: f32,
        dt: f32,
    }

    impl Rig {
        fn new(hz: f32) -> Self {
            let mut rig = Self {
                c: CatchUp::new(snap()),
                turn: ScaleTurn::new(Scale::default()),
                main: 0.0,
                dt: 1.0 / hz,
            };
            rig.c.snap(&sig(900.0, 2, 0.0), Scale::default(), 900.0, -55.0, true);
            // The car has driven in each gear.
            rig.hold(&sig(6000.0, 2, 6000.0 / K2), 1.0);
            rig.hold(&sig(6000.0, 4, 6000.0 / K4), 1.0);
            rig.hold(&sig(6000.0, 3, 6000.0 / K3), 1.0);
            for (gear, k) in [(2, K2), (3, K3), (4, K4)] {
                assert!(
                    (rig.c.ratio(gear) - k).abs() < 0.5,
                    "gear {gear}: {}",
                    rig.c.ratio(gear)
                );
            }
            rig.c.shots = ShotRing::default();
            rig.c.steps = 0;
            rig
        }

        fn frame(&mut self, s: &Signals) {
            self.turn
                .update(Scale::new(s.idle_rpm, s.shift_rpm, s.limiter_rpm), self.dt);
            let scale = self.turn.scale();
            let stood = hand_rpm(s);
            self.main = scale.angle(stood);
            self.c.update(s, scale, stood, self.main, self.dt);
        }

        fn frames(&self, secs: f32) -> u32 {
            (secs / self.dt).round() as u32
        }

        /// Shows `s` for `secs`.
        fn hold(&mut self, s: &Signals, secs: f32) {
            for _ in 0..self.frames(secs) {
                self.frame(s);
            }
        }
    }

    #[test]
    fn rpm_after_is_the_ratio_step() {
        // 3rd at 7,800 rpm, k3 = 150, k4 = 115: lands on 5,980 rpm.
        let after = rpm_after(7800.0, 150.0, 115.0);
        assert!(after.is_some_and(|a| (a - 5980.0).abs() < 0.01));
        assert_eq!(rpm_after(7800.0, 0.0, 115.0), None);
        assert_eq!(rpm_after(f32::NAN, 150.0, 115.0), None);
    }

    #[test]
    fn bands_classify_the_shift() {
        assert_eq!(band(0.0), Band::Go);
        assert_eq!(band(-100.0), Band::Go);
        assert_eq!(band(100.1), Band::Caution);
        assert_eq!(band(-300.0), Band::Caution);
        assert_eq!(band(300.5), Band::Warning);
        assert_eq!(band(-2000.0), Band::Warning);
    }

    #[test]
    fn the_snap_spring_reaches_ninety_percent_in_63_ms_without_overshoot() {
        let mut s = Spring::new(snap(), 1.0);
        let dt = 1.0 / 1000.0;
        let mut t90 = None;
        let mut min = 1.0_f32;
        for i in 1..=400 {
            let v = s.update(0.0, dt);
            min = min.min(v);
            if t90.is_none() && v <= 0.1 {
                t90 = Some(i as f32 * dt);
            }
        }
        let t90 = t90.unwrap_or(1.0);
        assert!((t90 - 0.063).abs() <= 0.002, "90% at {t90} s");
        assert!(min >= -1e-4, "overshoot {min}");
    }

    #[test]
    fn the_shot_ring_keeps_the_last_five() {
        let mut r = ShotRing::default();
        assert!(r.is_empty());
        for k in 0..7 {
            r.push(k as f32);
        }
        assert_eq!(r.len(), SHOTS);
        let got: Vec<f32> = (0..r.len()).filter_map(|i| r.get(i)).collect();
        assert_eq!(got, vec![2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(r.get(5), None);
    }

    #[test]
    fn a_held_hand_keeps_its_angle_while_the_dial_turns_under_it() {
        // Out of a gear with its point at 7,800 into one with 7,600, shifted at 7,750: 50 early.
        let with = |mut s: Signals, point: f32| {
            s.shift_rpm = point;
            s
        };
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let speed = 7750.0 / K3;
            rig.hold(&with(sig(7750.0, 3, speed), 7800.0), 2.0);
            let want = Scale::new(900.0, 7800.0, 8000.0).angle(7750.0);
            assert!((rig.main - want).abs() < 1e-3, "the dial is at rest on 3rd's point");
            let after = with(sig(7750.0 * K4 / K3, 4, speed), 7600.0);
            rig.frame(&after);
            let caught = rig.c.shown_deg();
            assert!((caught - want).abs() < 1e-3, "{hz} Hz: caught at {caught}, not {want}");
            assert!(rig.c.clamped(), "the jaws are shut on the frame the hand stops");
            let held = rig.frames(HOLD_S) - 2;
            for i in 0..held {
                rig.frame(&after);
                assert_eq!(rig.c.shown_deg(), caught, "{hz} Hz, frame {i}: a held hand never moves");
                let shift = rig.c.coach().copied();
                assert_eq!(shift.map(|c| c.miss()), Some(-50.0), "50 early, whatever gear is in");
                assert_eq!(shift.map(|c| band(c.miss())), Some(Band::Go));
                assert!(
                    shift.is_some_and(|c| c.mark(0.0).abs() < 1e-3),
                    "measured from 12 o'clock"
                );
            }
            assert!((rig.turn.scale().shift - 7600.0).abs() < 5.0, "the dial has turned");
            assert_eq!(rig.c.shots().get(0), Some(-50.0));
            assert_eq!(rig.c.shots().len(), 1);
        }
    }

    #[test]
    fn it_holds_for_1_2_s_and_the_jaws_open_a_frame_before_the_hand_leaves() {
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let speed = 7700.0 / K3;
            rig.hold(&sig(7700.0, 3, speed), 1.0);
            let after = sig(7700.0 * K4 / K3, 4, speed);
            rig.frame(&after);
            let caught = rig.c.shown_deg();
            let mut frames = 1u32;
            while rig.c.clamped() {
                assert_eq!(rig.c.shown_deg(), caught);
                rig.frame(&after);
                frames += 1;
                assert!(frames < 1000, "it lets go");
            }
            let held = frames as f32 / hz;
            assert!((held - HOLD_S).abs() <= 1.5 / hz, "{hz} Hz: held {held} s");
            assert_eq!(rig.c.shown_deg(), caught, "the jaws are open and the hand still stands");
            rig.frame(&after);
            assert!(rig.c.shown_deg() < caught - 0.5, "and on the next frame it has left");
            assert_eq!(rig.c.steps(), 2, "one step shuts the clamp, the next opens it");
        }
    }

    #[test]
    fn it_flies_to_a_climbing_engine_without_overshoot_or_lag() {
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let speed = 7700.0 / K3;
            rig.hold(&sig(7700.0, 3, speed), 1.0);
            let after = 7700.0 * K4 / K3;
            rig.hold(&sig(after, 4, speed), HOLD_S);
            // It has let go; now the engine pulls 4,000 rpm a second.
            let (mut t, mut away) = (0.0f32, f32::MAX);
            while rig.c.phase() != Phase::Riding {
                t += rig.dt;
                rig.frame(&sig(after + 4000.0 * t, 4, speed));
                let d = rig.c.shown_deg() - rig.main;
                assert!(d >= -1e-3, "{hz} Hz: past the main hand by {d}");
                assert!(d <= away + 1e-3, "{hz} Hz: always closer: {d} after {away}");
                away = d;
                assert!(t < 0.25, "{hz} Hz: it has arrived after a quarter of a second");
            }
            assert_eq!(rig.c.shown_deg(), rig.main, "the two lie as one");
        }
    }

    #[test]
    fn the_shift_into_the_top_gear_is_judged_and_one_out_of_it_never() {
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let speed = 7700.0 / K3;
            rig.hold(&sig(7700.0, 3, speed), 1.0);
            let mut top = sig(7700.0 * K4 / K3, 4, speed);
            top.no_shift_cue = true;
            rig.hold(&top, 0.5);
            assert!(rig.c.coach().is_some(), "{hz} Hz: into the top gear");
            assert_eq!(rig.c.shots().get(0), Some(7700.0 - 7760.0));
            // An EV, or a car whose profile has no shift cue.
            let mut rig = Rig::new(hz);
            let mut s = sig(7700.0, 3, speed);
            s.no_shift_cue = true;
            rig.hold(&s, 1.0);
            let mut to = sig(7700.0 * K4 / K3, 4, speed);
            for cue in [true, false] {
                to.no_shift_cue = cue;
                rig.frame(&to);
                assert!(
                    !rig.c.clamped() && rig.c.shots().is_empty(),
                    "out of a gear with no cue"
                );
            }
        }
    }

    #[test]
    fn a_shift_during_the_hold_frees_the_hand_before_it_is_caught_again() {
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let speed = 7000.0 / K2;
            rig.hold(&sig(7000.0, 2, speed), 1.0);
            let after = 7000.0 * K3 / K2;
            rig.hold(&sig(after, 3, speed), 0.4);
            let first = rig.c.shown_deg();
            assert!(rig.c.clamped() && rig.c.steps() == 1);
            // 3rd to 4th while the hand still shows the shift out of 2nd.
            let last = sig(after * K4 / K3, 4, speed);
            rig.frame(&last);
            assert_eq!(rig.c.shown_deg(), first, "{hz} Hz: the jaws open first");
            assert!(!rig.c.clamped());
            let mut frames = 0;
            while !rig.c.clamped() {
                rig.frame(&last);
                frames += 1;
                assert!(frames < rig.frames(0.25), "{hz} Hz: it is caught again");
            }
            let want = Scale::default().angle(after);
            assert!((rig.c.shown_deg() - want).abs() < 1e-3);
            assert_eq!(rig.c.steps(), 3, "odd while the clamp is shut");
            assert_eq!(rig.c.shots().len(), 2);
        }
    }

    /// Pulled to 7,700 rpm in 3rd (point 7,760), a moment before the shift.
    fn at_the_shift(hz: f32) -> Rig {
        let mut rig = Rig::new(hz);
        rig.hold(&sig(7700.0, 3, 7700.0 / K3), 1.0);
        rig
    }

    #[test]
    fn a_shift_in_the_middle_of_a_bounce_catches_the_hand_where_it_rests() {
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let speed = 7900.0 / K3;
            rig.hold(&sig(8000.0, 3, speed), 0.2);
            // The cut drops the revs by 8%, and both hands stay on the limiter.
            rig.frame(&Signals {
                limiter_held: true,
                limiter_peak_rpm: 8000.0,
                throttle: 1.0,
                ..sig(7360.0, 3, speed)
            });
            let stood = rig.c.shown_deg();
            assert!((stood - rig.turn.scale().angle(8000.0)).abs() < 1e-3);
            rig.frame(&sig(7360.0, 4, speed));
            assert!(rig.c.clamped() && (rig.c.shown_deg() - stood).abs() < 1e-3);
            // It counts as a shift off the limiter: 240 late, not 400 early.
            rig.hold(&sig(speed * K4, 4, speed), 0.2);
            let shot = rig.c.shots().get(0);
            assert!(shot.is_some_and(|d| (d - 240.0).abs() < 1.0), "{hz} Hz: {shot:?}");
        }
    }

    #[test]
    fn neutral_between_two_gears_is_the_shift_itself() {
        let speed = 7700.0 / K3;
        let neutral = |rpm: f32| Signals {
            gear: Gear::Neutral,
            ..sig(rpm, 3, speed)
        };
        for hz in RATES {
            // Up: caught on the frame the gear is left, judged by the revs before it.
            let mut rig = at_the_shift(hz);
            let stood = rig.main;
            rig.frame(&neutral(7600.0));
            assert!(rig.c.clamped() && rig.c.shots().is_empty());
            rig.hold(&neutral(6900.0), 0.15);
            rig.hold(&sig(7700.0 * K4 / K3, 4, speed), 0.1);
            assert!((rig.c.shown_deg() - stood).abs() < 1e-3);
            assert_eq!(rig.c.shots().get(0), Some(7700.0 - 7760.0), "{hz} Hz");
            // Down, or into reverse: it lets go with no shot.
            for gear in [Gear::Forward(2), Gear::Reverse] {
                let mut rig = at_the_shift(hz);
                rig.hold(&neutral(7600.0), 0.1);
                rig.frame(&Signals {
                    gear,
                    ..sig(7900.0, 2, speed)
                });
                assert!(!rig.c.clamped(), "{hz} Hz: {gear:?}");
                rig.hold(&sig(7900.0, 2, speed), 0.3);
                assert!(
                    rig.c.phase() == Phase::Riding && rig.c.shots().is_empty(),
                    "{hz} Hz: {gear:?}"
                );
            }
            // Left in neutral, it lets go by itself.
            let mut rig = at_the_shift(hz);
            rig.hold(&neutral(5000.0), CONFIRM_S + 0.25);
            assert!(rig.c.phase() == Phase::Riding && rig.c.shots().is_empty(), "{hz} Hz");
            assert_eq!(rig.c.steps(), 2);
        }
    }

    #[test]
    fn a_capture_that_the_rpm_does_not_confirm_lets_go_without_a_shot() {
        for hz in RATES {
            // A gear byte that changes with no fall of the revs (a glitch), into a gear so close
            // that the revs already lie within the tolerance of what it predicts.
            let mut rig = at_the_shift(hz);
            for _ in 0..rig.frames(1.0) {
                rig.c.ratios[3] = 0.9 * K3;
                rig.frame(&sig(7700.0, 4, 7700.0 / K3));
            }
            assert!(rig.c.shots().is_empty(), "{hz} Hz");
            assert_eq!(rig.c.phase(), Phase::Riding);
            assert_eq!(rig.c.steps(), 2);
        }
    }

    #[test]
    fn the_revs_of_the_last_gear_never_teach_the_next_ones_ratio() {
        for hz in RATES {
            // The gear byte changes first; the revs follow over a fifth of a second.
            let mut rig = at_the_shift(hz);
            let (from, to) = (7700.0, 7700.0 * K4 / K3);
            for i in 0..rig.frames(0.2) {
                let t = i as f32 * rig.dt / 0.2;
                rig.frame(&sig(from + (to - from) * t, 4, from / K3));
            }
            assert!((rig.c.ratio(4) - K4).abs() < 0.5, "{hz} Hz: {}", rig.c.ratio(4));
            rig.hold(&sig(to, 4, from / K3), 0.1);
            assert_eq!(rig.c.shots().len(), 1, "{hz} Hz: and the shift is judged");
        }
    }

    #[test]
    fn no_capture_from_neutral_into_reverse_or_with_hard_g() {
        for hz in RATES {
            let mut rig = Rig::new(hz);
            let mut n = sig(3000.0, 1, 0.0);
            n.gear = Gear::Neutral;
            rig.hold(&n, 1.0);
            rig.frame(&sig(3000.0, 1, 2.0));
            assert!(!rig.c.clamped(), "pulling away from neutral is no upshift");
            rig.hold(&sig(3000.0, 1, 2.0), 0.2);
            let mut r = sig(3000.0, 1, 0.0);
            r.gear = Gear::Reverse;
            rig.frame(&r);
            assert!(!rig.c.clamped(), "nor is reverse");
            for (lat, long) in [(3.2, 0.0), (2.4, -2.4), (f32::NAN, 0.0)] {
                let mut rig = at_the_shift(hz);
                let mut s = sig(5900.0, 4, 7700.0 / K3);
                (s.g_lat, s.g_long) = (lat, long);
                rig.frame(&s);
                assert!(!rig.c.clamped(), "no capture with {lat}, {long} g on the car");
            }
        }
    }

    #[test]
    fn another_car_starts_with_no_ratios_and_no_shots() {
        let mut rig = at_the_shift(60.0);
        rig.hold(&sig(5900.0, 4, 7700.0 / K3), 0.3);
        assert!(rig.c.clamped() && !rig.c.shots().is_empty());
        let s = sig(900.0, 1, 0.0);
        rig.c.snap(&s, Scale::default(), 900.0, -55.0, false);
        assert_eq!((rig.c.phase(), rig.c.shown_deg()), (Phase::Riding, -55.0));
        assert_eq!(rig.c.shots().len(), 1, "a pause keeps them");
        assert_eq!(rig.c.steps() % 2, 0, "and the clamp is open");
        rig.c.snap(&s, Scale::default(), 900.0, -55.0, true);
        assert!(rig.c.shots().is_empty() && rig.c.ratio(3) == 0.0);
    }

    #[test]
    fn the_osds_dyno_counts_nothing_and_teaches_nothing() {
        for hz in [60.0f32, 144.0] {
            let mut rig = at_the_shift(hz);
            rig.hold(&sig(5900.0, 4, 7700.0 / K3), 0.3);
            let (shots, ratios) = (rig.c.shots().len(), rig.c.ratios);
            // The driver pauses: the dyno pulls through its own gears, long ones, with the race off.
            let dyno = |rpm: f32, gear: u8| Signals {
                race_on: false,
                ..sig(rpm, gear, rpm / (90.0 / f32::from(gear)))
            };
            let off = dyno(3000.0, 2);
            rig.c.snap(&off, Scale::default(), 3000.0, -40.0, false);
            let mut caught = 0;
            for gear in 2..6 {
                rig.hold(&dyno(6000.0, gear), 1.0);
                rig.hold(&dyno(7700.0, gear), 0.1);
                rig.frame(&dyno(5200.0, gear + 1));
                caught += u32::from(rig.c.clamped());
                rig.hold(&dyno(5200.0, gear + 1), 0.4);
                assert!(rig.c.clamped(), "{hz} Hz: the preview shows the hand held");
                rig.hold(&dyno(5200.0, gear + 1), 2.0);
            }
            assert_eq!(caught, 4, "{hz} Hz");
            assert_eq!((rig.c.shots().len(), rig.c.ratios), (shots, ratios), "{hz} Hz");
        }
    }

    #[test]
    fn hostile_signals_never_break_the_state() {
        let mut c = CatchUp::new(snap());
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1e9, 0.0, 1e9] {
            for gear in [3, 4, 5] {
                let mut s = sig(v, gear, v);
                (s.g_lat, s.shift_rpm, s.idle_rpm) = (v, v, v);
                c.update(&s, Scale::new(v, v, v), v, v, v);
                c.update(&sig(5000.0, gear, 40.0), Scale::default(), 5000.0, -20.0, 1.0 / 60.0);
                assert!(c.shown_deg().is_finite(), "{v}");
                assert!(c
                    .coach()
                    .is_none_or(|k| k.miss().is_finite() && k.mark(100.0).is_finite()));
            }
        }
    }
}
