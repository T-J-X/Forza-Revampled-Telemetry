//! What moves on the meter, without any drawing: the needle, the Rev Peak afterimage it leaves
//! after an upshift or a lift, and the motor that slides the ring (`RESEARCH.md` 4.2 and 4.4).
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, Signals, Spring, SpringSpec};

/// A drop smaller than this near the limiter is a bounce off it (rpm).
const BOUNCE_RPM: f32 = 200.0;
/// The peak of a bounce stands still this long (s) after its last touch, then sinks.
const HOLD_S: f32 = 0.1;
/// How fast a held peak sinks (rpm/s).
const SINK_RPM_S: f32 = 400.0;
/// No feed-forward this long after a gear change (s): the rate still belongs to the old gear.
const LEAD_OFF_S: f32 = 0.15;

/// The needle: the rpm on the tokens' spring with feed-forward. What it shows always lies between
/// its last place and the rpm, so it never reads past the car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Needle {
    spring: Spring,
    shown: f32,
    peak: f32,
    since_peak: f32,
    gear: Gear,
    since_gear: f32,
}

impl Needle {
    /// A needle at rest on 0.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            shown: 0.0,
            peak: 0.0,
            since_peak: 0.0,
            gear: Gear::Neutral,
            since_gear: LEAD_OFF_S,
        }
    }

    /// The rpm the needle points at.
    #[must_use]
    pub fn rpm(&self) -> f32 {
        self.shown
    }

    /// Takes the car's rpm as it is (the first frame, or back from being hidden).
    pub fn snap(&mut self, sig: &Signals) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        self.spring.reset(rpm);
        self.shown = rpm;
        self.peak = rpm;
        self.since_peak = 0.0;
        self.gear = sig.gear;
        self.since_gear = LEAD_OFF_S;
    }

    /// Advances with this frame's signals.
    pub fn update(&mut self, sig: &Signals, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        let dt = finite_or(dt, 0.0).max(0.0);
        self.since_gear += dt;
        if sig.gear != self.gear {
            self.gear = sig.gear;
            self.since_gear = 0.0;
            self.peak = rpm;
        }
        let (target, holding) = self.target(rpm, sig.limiter_rpm, dt);
        if holding && (self.spring.value() - target).abs() < BOUNCE_RPM {
            self.spring.reset(target);
        } else {
            let lead = if holding || self.since_gear < LEAD_OFF_S {
                0.0
            } else {
                sig.rpm_rate
            };
            self.spring.update_tracking(target, lead, dt);
        }
        let (lo, hi) = (self.shown.min(target), self.shown.max(target));
        self.shown = self.spring.value().clamp(lo, hi);
    }

    /// The rpm to follow, and whether it is the held peak of a bounce off the limiter.
    fn target(&mut self, rpm: f32, limiter: f32, dt: f32) -> (f32, bool) {
        let limiter = finite_or(limiter, 0.0);
        let near = limiter > BOUNCE_RPM && rpm >= limiter - BOUNCE_RPM;
        let drop = self.peak - rpm;
        if near && drop > 0.0 && drop < BOUNCE_RPM {
            self.since_peak += dt;
            if self.since_peak > HOLD_S {
                self.peak = (self.peak - SINK_RPM_S * dt).max(rpm);
            }
            (self.peak, true)
        } else {
            self.peak = rpm;
            self.since_peak = 0.0;
            (rpm, false)
        }
    }

    /// True while the needle still moves without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        !self.spring.settled(self.peak, 1.0) || (self.shown - self.peak).abs() > 1.0
    }
}

/// The afterimage stands this long at the peak (s)...
const PEAK_HOLD_S: f32 = 0.5;
/// ...and fades over this long.
const PEAK_FADE_S: f32 = 0.15;
/// The rpm must fall this far under its peak before a lift leaves an afterimage, and climb this
/// far again before the next one.
const PEAK_DROP_RPM: f32 = 300.0;

/// Rev Peak: after an upshift or a lift, an afterimage of the needle stays at the highest rpm
/// reached for about half a second (owner's manual, page 71).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevPeak {
    /// The highest rpm of this pull, or the lowest since the last afterimage while not armed.
    mark: f32,
    armed: bool,
    gear: Gear,
    at: f32,
    age: f32,
}

impl Default for RevPeak {
    fn default() -> Self {
        Self {
            mark: 0.0,
            armed: false,
            gear: Gear::Neutral,
            at: 0.0,
            age: f32::MAX,
        }
    }
}

impl RevPeak {
    /// Forgets the pull and any afterimage (the first frame, or back from being hidden).
    pub fn snap(&mut self, sig: &Signals) {
        *self = Self {
            mark: finite_or(sig.rpm, 0.0).max(0.0),
            gear: sig.gear,
            ..Self::default()
        };
    }

    /// Advances with this frame's signals.
    pub fn update(&mut self, sig: &Signals, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        self.age = (self.age + finite_or(dt, 0.0).max(0.0)).min(1.0e6);
        let upshift = matches!((self.gear, sig.gear), (Gear::Forward(a), Gear::Forward(b)) if b > a);
        self.gear = sig.gear;
        if self.armed {
            self.mark = self.mark.max(rpm);
            if upshift || rpm < self.mark - PEAK_DROP_RPM {
                self.at = self.mark;
                self.age = 0.0;
                self.armed = false;
                self.mark = rpm;
            }
        } else {
            self.mark = self.mark.min(rpm);
            if rpm > self.mark + PEAK_DROP_RPM {
                self.armed = true;
                self.mark = rpm;
            }
        }
    }

    /// The afterimage's rpm and opacity, while one shows.
    #[must_use]
    pub fn ghost(&self) -> Option<(f32, f32)> {
        let fade = 1.0 - (self.age - PEAK_HOLD_S).max(0.0) / PEAK_FADE_S;
        (fade > 0.0).then_some((self.at, fade))
    }
}

/// How long the ring takes from one end to the other (s).
const SLIDE_S: f32 = 0.9;
/// The motor's ramp at each end, as a share of the move.
const RAMP: f32 = 0.15;

/// The motor that slides the ring aside for the menu: constant speed between two short ramps. A
/// new goal starts from where the ring stands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Slide {
    from: f32,
    to: f32,
    /// Share of the move done, 0 to 1.
    done: f32,
}

impl Slide {
    /// Stands still at `to` (0 centred, 1 fully aside).
    pub fn snap(&mut self, to: f32) {
        *self = Self {
            from: to,
            to,
            done: 1.0,
        };
    }

    /// Moves towards `to`.
    pub fn update(&mut self, to: f32, dt: f32) {
        if (to - self.to).abs() > f32::EPSILON {
            *self = Self {
                from: self.at(),
                to,
                done: 0.0,
            };
        }
        let way = (self.to - self.from).abs().max(RAMP);
        self.done = (self.done + finite_or(dt, 0.0).max(0.0) / (SLIDE_S * way)).min(1.0);
    }

    /// Where the ring stands, 0 to 1.
    #[must_use]
    pub fn at(&self) -> f32 {
        let (u, top) = (self.done, 1.0 / (1.0 - RAMP));
        let p = if u < RAMP {
            0.5 * top * u * u / RAMP
        } else if u <= 1.0 - RAMP {
            top * (u - 0.5 * RAMP)
        } else {
            1.0 - 0.5 * top * (1.0 - u) * (1.0 - u) / RAMP
        };
        self.from + (self.to - self.from) * p
    }

    /// True while the motor runs.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.done < 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{held_sequence_frame, sequence_frame, HELD_SEQUENCE_FRAMES, SEQUENCE_DT, SEQUENCE_FRAMES};
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{SignalSmoother, Tokens};

    fn play(frames: impl Iterator<Item = FH6TelemetryData>, mut each: impl FnMut(usize, &Signals, &Needle, &RevPeak)) {
        let (mut s, tokens) = (SignalSmoother::new(), Tokens::default());
        let (mut needle, mut peak) = (Needle::new(tokens.springs.needle), RevPeak::default());
        for (i, f) in frames.enumerate() {
            let sig = s.update(&f, &AppConfig::default(), &tokens, SEQUENCE_DT);
            if i == 0 {
                needle.snap(&sig);
                peak.snap(&sig);
            }
            needle.update(&sig, SEQUENCE_DT);
            peak.update(&sig, SEQUENCE_DT);
            each(i, &sig, &needle, &peak);
        }
    }

    #[test]
    fn the_needle_never_reads_past_the_car() {
        for limiter in [4500.0, 8700.0, 18_000.0] {
            let mut last: Option<(f32, f32)> = None;
            let frames = (0..HELD_SEQUENCE_FRAMES).map(|i| held_sequence_frame(i, limiter));
            play(frames, |i, sig, n, _| {
                if let Some((shown, rpm)) = last {
                    let hi = shown.max(sig.rpm).max(rpm) + 0.5;
                    let lo = shown.min(sig.rpm) - 0.5;
                    assert!(
                        (lo..=hi).contains(&n.rpm()),
                        "{limiter} frame {i}: {} outside {lo}..{hi}",
                        n.rpm()
                    );
                }
                last = Some((n.rpm(), sig.rpm));
            });
        }
    }

    #[test]
    fn the_needle_keeps_up_with_a_pull() {
        let mut worst = 0.0_f32;
        play((0..SEQUENCE_FRAMES).map(sequence_frame), |i, sig, n, _| {
            if (14..30).contains(&i) {
                worst = worst.max(sig.rpm - n.rpm());
            }
        });
        assert!(worst < 420.0, "{worst} rpm behind on a 0.3 s pull");
    }

    #[test]
    fn a_bounce_off_the_limiter_holds_the_needle_still_and_an_upshift_lets_go() {
        let mut shown = Vec::new();
        play((0..SEQUENCE_FRAMES).map(sequence_frame), |_, _, n, _| {
            shown.push(n.rpm())
        });
        let hold = &shown[34..42];
        let (lo, hi) = hold.iter().fold((f32::MAX, 0.0_f32), |a, v| (a.0.min(*v), a.1.max(*v)));
        assert!(hi - lo < 1.0, "the needle buzzes on the limiter: {hold:?}");
        assert!(shown[43] < hi - 200.0, "the upshift is held back: {}", shown[43]);
    }

    fn at(rpm: f32, gear: u8) -> Signals {
        Signals {
            race_on: true,
            rpm,
            gear: Gear::Forward(gear),
            limiter_rpm: 8700.0,
            ..Signals::default()
        }
    }

    #[test]
    fn an_upshift_leaves_one_afterimage_for_half_a_second() {
        let mut p = RevPeak::default();
        p.snap(&at(3000.0, 3));
        for i in 0..60 {
            p.update(&at(3000.0 + 95.0 * i as f32, 3), SEQUENCE_DT);
            assert!(p.ghost().is_none(), "no afterimage on the way up");
        }
        let mut frames = 0;
        let mut fell = 8605.0;
        for i in 0..90 {
            fell = (fell - 400.0_f32).max(6200.0);
            p.update(&at(fell, 4), SEQUENCE_DT);
            if let Some((rpm, a)) = p.ghost() {
                assert!((rpm - 8605.0).abs() < 1.0, "frame {i}: at {rpm}");
                assert!((0.0..=1.0).contains(&a));
                frames += 1;
            }
        }
        assert!((36..=42).contains(&frames), "{frames} frames for 0.65 s");
    }

    #[test]
    fn a_bounce_or_a_long_lift_leaves_no_second_afterimage() {
        let mut p = RevPeak::default();
        p.snap(&at(8000.0, 3));
        p.update(&at(8400.0, 3), SEQUENCE_DT);
        for i in 0..30 {
            p.update(&at(if i % 2 == 0 { 8690.0 } else { 8640.0 }, 3), SEQUENCE_DT);
            assert!(p.ghost().is_none(), "a bounce is no lift");
        }
        let mut starts = 0;
        for i in 0..120 {
            p.update(&at(8690.0 - 50.0 * i as f32, 3), SEQUENCE_DT);
            starts += u32::from(p.age == 0.0);
        }
        assert_eq!(starts, 1, "one lift, one afterimage");
    }

    #[test]
    fn the_ring_slides_like_a_motor_and_turns_back_from_where_it_stands() {
        let mut s = Slide::default();
        s.snap(0.0);
        let mut steps = Vec::new();
        let mut last = 0.0;
        while s.at() < 0.999 && steps.len() < 200 {
            s.update(1.0, 1.0 / 120.0);
            steps.push(s.at() - last);
            last = s.at();
        }
        assert!((100..=112).contains(&steps.len()), "{} steps for 0.9 s", steps.len());
        assert!(steps.iter().all(|d| *d >= -1e-6));
        let mid = &steps[30..70];
        assert!(
            mid.iter().all(|d| (d - mid[0]).abs() < 1e-4),
            "constant speed in the middle"
        );
        // Turned back half-way: no jump.
        s.snap(0.0);
        for _ in 0..50 {
            s.update(1.0, 1.0 / 120.0);
        }
        let before = s.at();
        s.update(0.0, 1.0 / 120.0);
        assert!((s.at() - before).abs() < 0.01, "{before} to {}", s.at());
        for _ in 0..200 {
            s.update(0.0, 1.0 / 120.0);
        }
        assert!(s.at().abs() < 1e-5 && !s.animating());
    }

    #[test]
    fn hostile_signals_leave_the_needle_finite() {
        let mut n = Needle::new(Tokens::default().springs.needle);
        let mut p = RevPeak::default();
        for v in [f32::NAN, f32::INFINITY, -1.0e9, 1.0e9, 0.0] {
            let s = Signals {
                rpm: v,
                rpm_rate: v,
                limiter_rpm: v,
                ..Signals::default()
            };
            n.update(&s, v);
            p.update(&s, v);
            assert!(n.rpm().is_finite());
            assert!(p.ghost().is_none_or(|g| g.0.is_finite() && g.1.is_finite()));
        }
    }
}
