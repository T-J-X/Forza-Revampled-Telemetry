//! How the rev needle moves, without a painter: the tokens' `needle` spring with the three rules of a
//! rev hand (`instrument-motion`, section 3). It rests on the peak while the engine shakes on its
//! limiter, it takes no feed-forward for 0.15 s after a gear change, and what it shows stays between
//! its last place and the data.
//!
//! [`Wake`] tells every needle of the dash when to jump to the live value instead of running there.
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, Signals, Spring, SpringSpec};

/// After a gap this long (s) the dash was hidden, and nothing sweeps to catch up. The host caps a
/// frame at 0.1 s.
const RESUME_DT: f32 = 0.09;

/// For this long after a gear change (s) the rev needle takes no feed-forward: the rate of the revs
/// is smoothed and still carries the old slope, which would push the needle past the data.
const SHIFT_QUIET_S: f32 = 0.15;
/// A drop of less than this share of the limiter is the engine shaking on it, and the needle rests
/// on the peak. A deeper bounce is followed: 3 % moves the tip 21 px, and a needle may rest through
/// that only from 42 px on (rev-limiter spec, "Note on needles" under RL13).
const REST_SHARE: f32 = 0.012;
/// A peak that is not reached again is held this long (s), then it sinks.
const REST_S: f32 = 0.1;
/// How fast it sinks (rpm/s).
const REST_SINK: f32 = 400.0;
/// The needle rests only under power: at less throttle than this the driver has lifted.
const POWER_FROM: f32 = 0.5;
/// This close to the data (rpm) and still, the needle is there: less than a fiftieth of a degree.
const LANDED_RPM: f32 = 0.5;

/// Tells when the needles jump: on the first frame, when the race starts or stops, and after a gap
/// of [`RESUME_DT`]. The dash asks it once a frame, for all of them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Wake {
    race_on: Option<bool>,
}

impl Wake {
    /// True when this frame's needles jump to the live value.
    pub fn jumps(&mut self, race_on: bool, dt: f32) -> bool {
        let same = self.race_on.replace(race_on) == Some(race_on);
        !same || finite_or(dt, 0.0) >= RESUME_DT
    }
}

/// The revs the needle goes to: the engine's, or the peak it rests on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Rest {
    peak: f32,
    /// Time since the engine was last at the peak (s).
    since: f32,
}

impl Rest {
    /// `rpm`, or the peak while `rests` holds and the drop from it stays under `band`.
    fn feed(&mut self, rpm: f32, band: f32, rests: bool, dt: f32) -> f32 {
        let drop = self.peak - rpm;
        if rests && drop > 0.0 && drop < band {
            self.since += dt;
            if self.since > REST_S {
                self.peak = (self.peak - REST_SINK * dt).max(rpm);
            }
        } else {
            *self = Self { peak: rpm, since: 0.0 };
        }
        self.peak
    }
}

/// The rev counter's needle, in rpm: the dash's own scale turns it into an angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevNeedle {
    spring: Spring,
    rest: Rest,
    shown: f32,
    /// The engine's own revs.
    live: f32,
    gear: Gear,
    /// Time since the last gear change (s), counted up to [`SHIFT_QUIET_S`].
    since_shift: f32,
}

impl RevNeedle {
    /// A needle on `spec` (the tokens' `needle` spring), at 0.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            rest: Rest::default(),
            shown: 0.0,
            live: 0.0,
            gear: Gear::default(),
            since_shift: SHIFT_QUIET_S,
        }
    }

    /// Advances by `dt` with this frame's signals; `jump` puts it on the live revs ([`Wake`]).
    pub fn update(&mut self, sig: &Signals, jump: bool, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        self.live = finite_or(sig.rpm, 0.0).max(0.0);
        let shifted = sig.gear != self.gear;
        self.gear = sig.gear;
        if jump {
            self.rest = Rest {
                peak: self.live,
                since: 0.0,
            };
            self.since_shift = SHIFT_QUIET_S;
            self.land(self.live);
            return;
        }
        self.since_shift = if shifted {
            0.0
        } else {
            (self.since_shift + dt).min(SHIFT_QUIET_S)
        };
        // An upshift, a lift and the end of the limiter look each let go on their own frame.
        let rests = sig.limiter_held && !shifted && sig.throttle > POWER_FROM;
        let band = REST_SHARE * finite_or(sig.limiter_rpm, 0.0).max(0.0);
        let target = self.rest.feed(self.live, band, rests, dt);
        let rate = if self.since_shift < SHIFT_QUIET_S {
            0.0
        } else {
            finite_or(sig.rpm_rate, 0.0)
        };
        self.spring.update_tracking(target, rate, dt);
        let sprung = finite_or(self.spring.value(), target);
        let (lo, hi) = (self.shown.min(target), self.shown.max(target));
        if self.spring.settled(target, LANDED_RPM) {
            self.land(target);
        } else if (lo..=hi).contains(&sprung) {
            self.shown = sprung;
        } else {
            // The spring has left the span between the needle and the data: it goes on from the
            // needle's place, so that the needle never waits for it to come back.
            self.land(sprung.clamp(lo, hi));
        }
    }

    /// Puts needle and spring on `rpm`, at rest.
    fn land(&mut self, rpm: f32) {
        self.spring.reset(rpm);
        self.shown = rpm;
    }

    /// The revs the needle shows.
    #[must_use]
    pub fn rpm(&self) -> f32 {
        self.shown
    }

    /// True while the needle is on its way to the engine's revs, also from a peak it rests on.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.shown != self.live
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{revs_bounce_frame, sequence_frame, SEQUENCE_DT, SEQUENCE_FRAMES};
    use fh6_core::config::AppConfig;
    use fh6_kit::{SignalSmoother, Tokens};

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    fn needle() -> RevNeedle {
        RevNeedle::new(Tokens::default().springs.needle)
    }

    /// Signals of an engine at `rpm` that changes at `rate`, in third gear at full throttle, with
    /// the limiter at 8,700.
    fn pull(rpm: f32, rate: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            rpm_rate: rate,
            limiter_rpm: 8_700.0,
            shift_rpm: 8_439.0,
            gear: Gear::Forward(3),
            throttle: 1.0,
            ..Signals::default()
        }
    }

    /// The needle through the frames of a review sequence: (frame, signals, what it shows).
    fn through(frames: u32, frame: impl Fn(u32) -> fh6_core::telemetry::FH6TelemetryData) -> Vec<(u32, Signals, f32)> {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let (mut smoother, mut wake, mut n) = (SignalSmoother::new(), Wake::default(), needle());
        (0..frames)
            .map(|i| {
                let sig = smoother.update(&frame(i), &config, &tokens, SEQUENCE_DT);
                n.update(&sig, wake.jumps(sig.race_on, SEQUENCE_DT), SEQUENCE_DT);
                (i, sig, n.rpm())
            })
            .collect()
    }

    #[test]
    fn the_rev_needle_never_reads_past_the_data_in_the_review_sequence() {
        let run = through(SEQUENCE_FRAMES, sequence_frame);
        let mut last = run[0].2;
        for &(i, sig, shown) in &run {
            let resting = (30..42).contains(&i);
            let peak = if resting { 8_690.0 } else { sig.rpm };
            let (lo, hi) = (last.min(sig.rpm), last.max(peak));
            assert!(
                (lo - 0.01..=hi + 0.01).contains(&shown),
                "frame {i}: {shown} for {} rpm, {last} before",
                sig.rpm
            );
            last = shown;
        }
        // The jump into third arrives at once and the needle is up with the pull: within the way
        // the engine makes in one frame and a half.
        for w in run.windows(3).filter(|w| (12..30).contains(&w[2].0)) {
            let way = (w[2].1.rpm - w[0].1.rpm).max(40.0);
            assert!(
                w[2].1.rpm - w[2].2 <= way,
                "frame {}: {} for {}",
                w[2].0,
                w[2].2,
                w[2].1.rpm
            );
        }
        // On its way up again by frame 48, without a dip under the new revs.
        assert!(run[48].2 > run[46].2 && (run[46].2 - run[46].1.rpm).abs() < 60.0);
    }

    #[test]
    fn it_rests_while_the_engine_shakes_on_its_limiter() {
        let run = through(SEQUENCE_FRAMES, sequence_frame);
        let held: Vec<f32> = run.iter().filter(|r| (31..42).contains(&r.0)).map(|r| r.2).collect();
        let (lo, hi) = held.iter().fold((f32::MAX, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!(hi - lo < 1.0 && (hi - 8_690.0).abs() < 1.0, "{held:?}");
        // The upshift lets go on its frame.
        assert!(run[42].2 < held[held.len() - 1] - 10.0, "{}", run[42].2);
    }

    #[test]
    fn it_follows_a_deep_bounce() {
        let run = through(102, revs_bounce_frame);
        for (from, to, drop) in [(14, 42, 0.03), (44, 72, 0.05), (74, 102, 0.08)] {
            let part: Vec<f32> = run.iter().filter(|r| (from..to).contains(&r.0)).map(|r| r.2).collect();
            let (lo, hi) = part.iter().fold((f32::MAX, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
            assert!(hi - lo > 0.6 * drop * 9_000.0, "{drop}: {lo} to {hi}");
        }
    }

    #[test]
    fn a_held_peak_sinks_and_a_lift_lets_go_at_once() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let on = |rpm: f32, throttle: f32| Signals {
                limiter_held: true,
                on_limiter: true,
                throttle,
                ..pull(rpm, 0.0)
            };
            let mut n = needle();
            n.update(&on(8_690.0, 1.0), true, dt);
            for _ in 0..(0.09 * hz) as usize {
                n.update(&on(8_630.0, 1.0), false, dt);
            }
            assert_eq!(n.rpm(), 8_690.0, "{hz} Hz: held");
            assert!(n.animating(), "{hz} Hz: it still has a way to go");
            let mut lifted = n;
            for _ in 0..(0.5 * hz) as usize {
                n.update(&on(8_630.0, 1.0), false, dt);
            }
            assert_eq!(n.rpm(), 8_630.0, "{hz} Hz: sunk");
            assert!(!n.animating(), "{hz} Hz");
            lifted.update(&on(8_630.0, 0.2), false, dt);
            assert!(lifted.rpm() < 8_690.0, "{hz} Hz: the lift let go");
        }
    }

    #[test]
    fn a_steady_climb_is_less_than_a_frame_late_at_every_frame_rate() {
        for hz in RATES {
            let (dt, mut n) = (1.0 / hz, needle());
            n.update(&pull(2_000.0, 0.0), true, dt);
            for i in 1..=(0.8 * hz) as u32 {
                let rpm = 2_000.0 + 6_000.0 * i as f32 * dt;
                n.update(&pull(rpm, 6_000.0), false, dt);
                assert!(n.rpm() <= rpm + 0.01, "{hz} Hz: past the data");
                if i as f32 * dt > 0.15 {
                    assert!(rpm - n.rpm() < 6_000.0 / 60.0, "{hz} Hz: {} late", rpm - n.rpm());
                }
            }
        }
    }

    #[test]
    fn a_gear_change_takes_no_push_from_the_old_slope() {
        for hz in RATES {
            let (dt, mut n) = (1.0 / hz, needle());
            n.update(&pull(8_600.0, 0.0), true, dt);
            // The upshift: the revs are at once 2,200 lower, the smoothed rate still falls.
            for i in 0..(0.14 * hz) as usize {
                let sig = Signals {
                    gear: Gear::Forward(4),
                    ..pull(6_400.0, -60_000.0)
                };
                n.update(&sig, false, dt);
                assert!(n.rpm() >= 6_400.0, "{hz} Hz, frame {i}: {}", n.rpm());
            }
            assert!(n.rpm() < 6_420.0, "{hz} Hz: arrived, {}", n.rpm());
        }
    }

    #[test]
    fn the_needles_jump_on_the_first_frame_at_a_race_start_and_after_a_gap() {
        let mut wake = Wake::default();
        assert!(wake.jumps(false, 0.016), "the first frame");
        assert!(!wake.jumps(false, 0.016));
        assert!(wake.jumps(true, 0.016), "the race starts");
        assert!(!wake.jumps(true, 0.016));
        assert!(wake.jumps(true, 0.1), "after a gap");
        assert!(!wake.jumps(true, f32::NAN));
        let mut n = needle();
        n.update(&pull(5_000.0, 9_000.0), true, 0.1);
        assert_eq!(n.rpm(), 5_000.0);
        assert!(!n.animating());
    }

    #[test]
    fn broken_packets_leave_the_needle_on_its_scale() {
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0, 1.0e30];
        let mut n = needle();
        for a in bad {
            for b in bad {
                let sig = Signals {
                    limiter_held: true,
                    limiter_rpm: b,
                    throttle: a,
                    ..pull(a, b)
                };
                for dt in bad {
                    n.update(&sig, false, dt);
                    assert!(n.rpm().is_finite() && n.rpm() >= 0.0, "{a} {b} {dt}");
                }
            }
        }
    }
}
