//! The split-seconds hand's catch-up (spec "Catch-up", board v3 state 06).
//!
//! On a forward upshift the split hand freezes at the rpm of the frame before the gear edge. The
//! capture is confirmed when the rpm falls to `rpm_before · k_{g+1} ÷ k_g` within 15% (the live
//! ratio table, rpm per m/s per gear); unconfirmed, it lets go with no shot. Confirmed, the hand
//! holds 1.2 s from the capture while the coach band shows how far the shift was from the shift
//! point, a shot lands in the five-shot group, and then the hand snaps down onto the main hand on
//! the critically damped `snap` spring (no overshoot). No capture into or out of R and N, with
//! more than 3 g on the car, or when the car has no shift cue (top gear, EVs: RL17).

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
/// How fast a ratio follows a new sample (fraction per frame).
const LEARN_GAIN: f32 = 0.1;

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

/// Where the split hand is in its cycle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Riding on the main hand (the split hand's role fallback: superimposed).
    Riding,
    /// Frozen at a capture, waiting for the rpm drop that confirms it (`t` since the capture).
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
    /// Snapping down onto the main hand.
    Catching,
}

/// The split hand's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CatchUp {
    /// Learned rpm per m/s for gears 1..=10 (0 = not yet seen).
    ratios: [f32; 10],
    prev_rpm: f32,
    prev_gear: Gear,
    phase: Phase,
    /// The captured rpm.
    split_rpm: f32,
    /// The shift point when the capture happened.
    shift_rpm: f32,
    /// The split hand as shown (rpm), on the `snap` spring while catching up.
    shown: Spring,
    shots: ShotRing,
    /// Column wheel steps: one at each capture and one at each catch-up.
    steps: u32,
}

impl CatchUp {
    /// Riding on the main hand, with no ratios and no shots.
    #[must_use]
    pub fn new(snap: SpringSpec) -> Self {
        Self {
            ratios: [0.0; 10],
            prev_rpm: 0.0,
            prev_gear: Gear::Neutral,
            phase: Phase::Riding,
            split_rpm: 0.0,
            shift_rpm: 0.0,
            shown: Spring::new(snap, 0.0),
            shots: ShotRing::default(),
            steps: 0,
        }
    }

    /// Advances one frame. `main_rpm` is the rpm the main hand shows.
    pub fn update(&mut self, s: &Signals, main_rpm: f32, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        let rpm = if s.rpm.is_finite() { s.rpm.max(0.0) } else { 0.0 };
        let main_rpm = if main_rpm.is_finite() { main_rpm } else { rpm };
        self.learn(s, rpm);
        let edge = match (self.prev_gear, s.gear) {
            (Gear::Forward(a), Gear::Forward(b)) if b > a => Some((a, b)),
            _ => None,
        };
        let g = (s.g_lat * s.g_lat + s.g_long * s.g_long).sqrt();
        let left_drive = !matches!(s.gear, Gear::Forward(_));
        if let Some((a, b)) = edge {
            if !s.no_shift_cue && g.is_finite() && g <= MAX_G && self.prev_rpm > s.idle_rpm.max(0.0) {
                let expect = rpm_after(self.prev_rpm, self.ratio(a), self.ratio(b));
                self.split_rpm = self.prev_rpm;
                self.shift_rpm = s.shift_rpm;
                self.phase = Phase::Pending { t: 0.0, expect };
                self.steps = self.steps.wrapping_add(1);
            }
        }
        match self.phase {
            Phase::Riding => self.shown.reset(main_rpm),
            Phase::Pending { t, expect } => {
                let t = t + dt;
                let confirmed = match expect {
                    Some(e) => (rpm - e).abs() <= CONFIRM_TOL * e,
                    None => rpm <= (1.0 - BLIND_DROP) * self.split_rpm,
                };
                self.shown.reset(self.split_rpm);
                if left_drive || s.no_shift_cue {
                    self.release();
                } else if confirmed {
                    self.shots.push(self.split_rpm - self.shift_rpm);
                    self.phase = Phase::Held { t };
                } else if t > CONFIRM_S {
                    self.release();
                } else {
                    self.phase = Phase::Pending { t, expect };
                }
            }
            Phase::Held { t } => {
                let t = t + dt;
                self.shown.reset(self.split_rpm);
                if t >= HOLD_S || left_drive {
                    self.release();
                } else {
                    self.phase = Phase::Held { t };
                }
            }
            Phase::Catching => {
                // Snap down: critically damped, so no overshoot below the main hand.
                let v = self.shown.update(main_rpm, dt);
                if (v - main_rpm).abs() < 1.0 {
                    self.phase = Phase::Riding;
                    self.shown.reset(main_rpm);
                }
            }
        }
        self.prev_rpm = rpm;
        self.prev_gear = s.gear;
    }

    /// Lets the split hand go: it catches up from where it stands.
    fn release(&mut self) {
        self.phase = Phase::Catching;
        self.steps = self.steps.wrapping_add(1);
    }

    /// Learns the current gear's rpm per m/s while the car drives in it.
    fn learn(&mut self, s: &Signals, rpm: f32) {
        let Gear::Forward(n) = s.gear else { return };
        let i = usize::from(n.clamp(1, 10)) - 1;
        if !(s.speed_ms.is_finite() && s.speed_ms > LEARN_MIN_MS && s.clutch < 0.2 && rpm > s.idle_rpm + 300.0) {
            return;
        }
        let k = rpm / s.speed_ms;
        if !k.is_finite() || k <= 1.0 {
            return;
        }
        let old = self.ratios[i];
        self.ratios[i] = if old > 0.0 { old + (k - old) * LEARN_GAIN } else { k };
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

    /// The rpm the split hand shows.
    #[must_use]
    pub fn shown_rpm(&self) -> f32 {
        self.shown.value()
    }

    /// The captured rpm's distance from the shift point, while the coach shows (confirmed and
    /// held).
    #[must_use]
    pub fn coach(&self) -> Option<f32> {
        match self.phase {
            Phase::Held { .. } => Some(self.split_rpm - self.shift_rpm),
            _ => None,
        }
    }

    /// True while the clamp holds the split hand (captured, confirmed or not).
    #[must_use]
    pub fn clamped(&self) -> bool {
        matches!(self.phase, Phase::Pending { .. } | Phase::Held { .. })
    }

    /// The shots.
    #[must_use]
    pub fn shots(&self) -> &ShotRing {
        &self.shots
    }

    /// Column wheel steps so far.
    #[must_use]
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// True while the split hand moves or holds without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        !matches!(self.phase, Phase::Riding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            ..Signals::default()
        }
    }

    /// Drives `c` in `gear` at `rpm`, learning its ratio.
    fn cruise(c: &mut CatchUp, rpm: f32, gear: u8, speed_ms: f32, frames: u32) {
        for _ in 0..frames {
            let s = sig(rpm, gear, speed_ms);
            c.update(&s, rpm, 1.0 / 60.0);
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
    fn an_upshift_freezes_confirms_holds_and_snaps_down() {
        let mut c = CatchUp::new(snap());
        // Learn 3rd (150 rpm per m/s) and 4th (115).
        cruise(&mut c, 6000.0, 4, 6000.0 / 115.0, 30);
        cruise(&mut c, 6000.0, 3, 40.0, 30);
        assert!((c.ratio(3) - 150.0).abs() < 0.5);
        // Pull to 7,700 in 3rd, then shift: the frame of the edge already shows the drop.
        cruise(&mut c, 7700.0, 3, 7700.0 / 150.0, 2);
        let after = 7700.0 * 115.0 / 150.0;
        c.update(&sig(after, 4, 7700.0 / 150.0), after, 1.0 / 60.0);
        assert!(matches!(c.phase(), Phase::Held { .. }), "{:?}", c.phase());
        assert!(
            (c.shown_rpm() - 7700.0).abs() < 1e-3,
            "frozen at the frame before the edge"
        );
        assert!(c.clamped());
        let shot = c.shots().get(0).unwrap_or(f32::NAN);
        assert!((shot - (7700.0 - 7760.0)).abs() < 1e-3);
        assert_eq!(c.coach().map(band), Some(Band::Go));
        // Holds 1.2 s from the capture.
        cruise(&mut c, after, 4, 7700.0 / 150.0, 70);
        assert!(matches!(c.phase(), Phase::Held { .. }));
        cruise(&mut c, after, 4, 7700.0 / 150.0, 3);
        assert!(!c.clamped());
        // Snaps down without going under the main hand, then rides it.
        let mut least = f32::MAX;
        for _ in 0..30 {
            c.update(&sig(after, 4, 7700.0 / 150.0), after, 1.0 / 60.0);
            least = least.min(c.shown_rpm());
        }
        assert!(least >= after - 1.0, "no overshoot: {least}");
        assert_eq!(c.phase(), Phase::Riding);
        assert_eq!(c.steps(), 2, "one column step at the capture, one at the catch-up");
    }

    #[test]
    fn a_capture_that_the_rpm_does_not_confirm_lets_go_without_a_shot() {
        let mut c = CatchUp::new(snap());
        cruise(&mut c, 6000.0, 4, 6000.0 / 115.0, 30);
        cruise(&mut c, 6000.0, 3, 40.0, 30);
        cruise(&mut c, 7000.0, 3, 7000.0 / 150.0, 2);
        // A gear byte that changes with no rpm drop (a glitch).
        cruise(&mut c, 7000.0, 4, 7000.0 / 150.0, 40);
        assert!(c.shots().is_empty());
        assert!(!c.clamped());
    }

    #[test]
    fn no_capture_through_neutral_reverse_hard_g_or_without_a_shift_cue() {
        let mut c = CatchUp::new(snap());
        cruise(&mut c, 5000.0, 1, 10.0, 5);
        // Out of neutral into 1st and 1st into reverse: not forward edges.
        let mut s = sig(3000.0, 1, 10.0);
        s.gear = Gear::Neutral;
        c.update(&s, 3000.0, 1.0 / 60.0);
        c.update(&sig(3000.0, 2, 10.0), 3000.0, 1.0 / 60.0);
        assert!(!c.clamped(), "N → 2 is not an upshift edge");
        // Hard G.
        cruise(&mut c, 7000.0, 2, 30.0, 3);
        let mut s = sig(5000.0, 3, 30.0);
        s.g_lat = 3.2;
        c.update(&s, 5000.0, 1.0 / 60.0);
        assert!(!c.clamped(), "no capture over 3 g");
        // No shift cue (top gear, EV).
        cruise(&mut c, 7000.0, 3, 30.0, 3);
        let mut s = sig(5000.0, 4, 30.0);
        s.no_shift_cue = true;
        c.update(&s, 5000.0, 1.0 / 60.0);
        assert!(!c.clamped(), "no capture without a shift cue");
    }

    #[test]
    fn hostile_signals_never_break_the_state() {
        let mut c = CatchUp::new(snap());
        for v in [f32::NAN, f32::INFINITY, -1e9, 0.0, 1e9] {
            let mut s = sig(v, 3, v);
            s.g_lat = v;
            c.update(&s, v, v);
            c.update(&sig(v, 4, v), v, 1.0 / 60.0);
            assert!(c.shown_rpm().is_finite() || matches!(c.phase(), Phase::Riding));
        }
    }
}
