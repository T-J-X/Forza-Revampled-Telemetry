//! The self-drawing dyno: 64 rpm bins from idle to the limiter keep the highest power and torque
//! seen at full throttle, so the car's wide-open-throttle curve draws itself in the first pulls
//! (RESEARCH.md §4 and §6). Fixed arrays, no allocation; plain maths, tested without a GPU.

/// Bins across the rpm range.
pub(super) const BINS: usize = 64;
/// Throttle at or above which a sample counts as a full-throttle pull.
pub(super) const FULL_THROTTLE: f32 = 0.95;
/// Below this rpm no torque is derived (τ = P·60 / 2πn blows up near 0).
pub(super) const MIN_TORQUE_RPM: f32 = 300.0;
/// The range is too narrow to learn below this many rpm between idle and the limiter.
pub(super) const MIN_SPAN_RPM: f32 = 500.0;
/// A sample above this multiple of the learned 95th percentile is a spike (a crash), not power.
const SPIKE_CAP: f32 = 1.5;
/// Filled bins needed before the spike cap applies.
const SPIKE_MIN_BINS: usize = 8;
/// A sample at or below this share of a bin's value does not replace it (an airborne flare).
const FLARE_SHARE: f32 = 0.25;
/// A jump of more bins than this between two frames is a reset or a teleport, not a pull: only
/// the new bin is written.
const MAX_FILL_BINS: usize = 24;

/// Torque in N·m from power in W at `rpm`: τ = P × 60 ÷ (2π × rpm). `None` below
/// [`MIN_TORQUE_RPM`] or for a non-finite result.
#[must_use]
pub(super) fn torque_from_power(power_w: f32, rpm: f32) -> Option<f32> {
    if rpm.is_nan() || rpm < MIN_TORQUE_RPM || !power_w.is_finite() {
        return None;
    }
    let t = power_w * 60.0 / (std::f32::consts::TAU * rpm);
    t.is_finite().then_some(t)
}

/// The learned curves of one car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dyno {
    power: [f32; BINS],
    torque: [f32; BINS],
    lo: f32,
    hi: f32,
    ordinal: i32,
    /// The previous full-throttle sample (rpm, power), for filling the bins between frames.
    prev: Option<(f32, f32)>,
    peak_power: f32,
    peak_bin: Option<usize>,
    peak_torque: f32,
    filled: usize,
}

impl Default for Dyno {
    fn default() -> Self {
        Self::new()
    }
}

impl Dyno {
    /// Empty, with no range.
    #[must_use]
    pub fn new() -> Self {
        Self {
            power: [0.0; BINS],
            torque: [0.0; BINS],
            lo: 0.0,
            hi: 0.0,
            ordinal: i32::MIN,
            prev: None,
            peak_power: 0.0,
            peak_bin: None,
            peak_torque: 0.0,
            filled: 0,
        }
    }

    /// Clears both curves and keeps the range.
    pub fn reset(&mut self) {
        self.power = [0.0; BINS];
        self.torque = [0.0; BINS];
        self.prev = None;
        self.peak_power = 0.0;
        self.peak_bin = None;
        self.peak_torque = 0.0;
        self.filled = 0;
    }

    /// Sets the car and its rpm range; a new car or a changed range clears the curves.
    pub fn set_car(&mut self, ordinal: i32, idle_rpm: f32, limiter_rpm: f32) {
        let lo = if idle_rpm.is_finite() { idle_rpm.max(0.0) } else { 0.0 };
        let hi = if limiter_rpm.is_finite() {
            limiter_rpm.max(0.0)
        } else {
            0.0
        };
        let moved = (lo - self.lo).abs() > 1.0 || (hi - self.hi).abs() > 1.0;
        if ordinal != self.ordinal || moved {
            self.reset();
        }
        self.ordinal = ordinal;
        self.lo = lo;
        self.hi = hi;
    }

    /// True when the range is wide enough to learn and draw.
    #[must_use]
    pub fn enabled(&self) -> bool {
        self.hi - self.lo >= MIN_SPAN_RPM
    }

    /// rpm per bin.
    #[must_use]
    pub fn bin_width(&self) -> f32 {
        (self.hi - self.lo) / BINS as f32
    }

    /// The bin of `rpm`, clamped to the table; `None` when disabled.
    #[must_use]
    pub fn bin_of(&self, rpm: f32) -> Option<usize> {
        if !self.enabled() || !rpm.is_finite() {
            return None;
        }
        let b = ((rpm - self.lo) / self.bin_width()).floor();
        Some(b.clamp(0.0, (BINS - 1) as f32) as usize)
    }

    /// Feeds one frame. Learns only at full throttle in a forward gear with positive power.
    pub fn sample(&mut self, rpm: f32, power_w: f32, throttle: f32, forward: bool) {
        let pulling = forward && throttle >= FULL_THROTTLE && power_w > 0.0 && power_w.is_finite();
        let Some(bin) = self.bin_of(rpm).filter(|_| pulling) else {
            self.prev = None;
            return;
        };
        if self.filled >= SPIKE_MIN_BINS && power_w > SPIKE_CAP * self.p95() {
            self.prev = None;
            return;
        }
        let (r0, p0) = self.prev.unwrap_or((rpm, power_w));
        let from = self.bin_of(r0).unwrap_or(bin);
        let (a, b) = if from <= bin { (from, bin) } else { (bin, from) };
        if b - a > MAX_FILL_BINS {
            self.learn(bin, rpm, power_w);
        } else {
            for k in a..=b {
                // The bin's centre, inside the span of the two samples.
                let centre = self.lo + (k as f32 + 0.5) * self.bin_width();
                let (rmin, rmax) = if r0 <= rpm { (r0, rpm) } else { (rpm, r0) };
                let r = centre.clamp(rmin, rmax);
                let t = if (rpm - r0).abs() > 1e-3 {
                    (r - r0) / (rpm - r0)
                } else {
                    1.0
                };
                self.learn(k, r, p0 + (power_w - p0) * t);
            }
        }
        self.prev = Some((rpm, power_w));
    }

    /// Writes `power` at `rpm` into bin `k` when it beats the bin (and is no airborne flare).
    fn learn(&mut self, k: usize, rpm: f32, power: f32) {
        let Some(slot) = self.power.get_mut(k) else {
            return;
        };
        if *slot > 0.0 && power <= FLARE_SHARE * *slot {
            return;
        }
        if power > *slot {
            if *slot <= 0.0 {
                self.filled += 1;
            }
            *slot = power;
            if power > self.peak_power {
                self.peak_power = power;
                self.peak_bin = Some(k);
            }
        }
        if let (Some(t), Some(ts)) = (torque_from_power(power, rpm), self.torque.get_mut(k)) {
            if t > *ts {
                *ts = t;
                self.peak_torque = self.peak_torque.max(t);
            }
        }
    }

    /// The 95th percentile of the filled power bins (0 when none).
    fn p95(&self) -> f32 {
        let mut v = [0.0f32; BINS];
        let mut n = 0;
        for &p in &self.power {
            if p > 0.0 {
                v[n] = p;
                n += 1;
            }
        }
        if n == 0 {
            return 0.0;
        }
        let s = &mut v[..n];
        s.sort_unstable_by(f32::total_cmp);
        let i = ((n as f32 - 1.0) * 0.95).round() as usize;
        s[i.min(n - 1)]
    }

    /// Learned power of bin `k` over the learned peak, 0..=1.
    #[must_use]
    pub fn power_norm(&self, k: usize) -> f32 {
        if self.peak_power <= 0.0 {
            return 0.0;
        }
        self.power.get(k).map_or(0.0, |p| (p / self.peak_power).clamp(0.0, 1.0))
    }

    /// Learned torque of bin `k` over the learned torque peak, 0..=1.
    #[must_use]
    pub fn torque_norm(&self, k: usize) -> f32 {
        if self.peak_torque <= 0.0 {
            return 0.0;
        }
        self.torque
            .get(k)
            .map_or(0.0, |t| (t / self.peak_torque).clamp(0.0, 1.0))
    }

    /// `power` over the learned peak (the operating point's height), 0..=1.
    #[must_use]
    pub fn norm(&self, power_w: f32) -> f32 {
        if self.peak_power <= 0.0 || !power_w.is_finite() {
            return 0.0;
        }
        (power_w / self.peak_power).clamp(0.0, 1.0)
    }

    /// The bin of the learned power peak.
    #[must_use]
    pub fn peak_bin(&self) -> Option<usize> {
        self.peak_bin
    }

    /// The rpm at the learned power peak's bin centre.
    #[must_use]
    pub fn peak_rpm(&self) -> Option<f32> {
        self.peak_bin.map(|k| self.lo + (k as f32 + 0.5) * self.bin_width())
    }

    /// Bins holding learned power.
    #[cfg(test)]
    #[must_use]
    pub fn filled(&self) -> usize {
        self.filled
    }

    /// True when bin `k` holds learned power.
    #[must_use]
    pub fn has(&self, k: usize) -> bool {
        self.power.get(k).is_some_and(|p| *p > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(lo: f32, hi: f32) -> Dyno {
        let mut d = Dyno::new();
        d.set_car(3667, lo, hi);
        d
    }

    #[test]
    fn torque_follows_power() {
        let t = torque_from_power(300_000.0, 6000.0).unwrap_or(0.0);
        assert!((t - 477.46).abs() < 0.01, "{t}");
        assert_eq!(torque_from_power(300_000.0, 299.0), None);
        assert_eq!(torque_from_power(f32::NAN, 6000.0), None);
    }

    #[test]
    fn bin_widths() {
        assert!((car(800.0, 8000.0).bin_width() - 112.5).abs() < 1e-3);
        assert!((car(1000.0, 12000.0).bin_width() - 171.875).abs() < 1e-3);
        assert!(!car(4000.0, 4300.0).enabled());
        assert_eq!(car(4000.0, 4300.0).bin_of(4100.0), None);
    }

    #[test]
    fn a_fast_sweep_leaves_no_empty_bin() {
        let mut d = car(800.0, 8000.0);
        let mut rpm = 800.0;
        while rpm <= 8000.0 {
            d.sample(rpm, rpm * 30.0, 1.0, true);
            rpm += 15_000.0 / 60.0;
        }
        d.sample(8000.0, 8000.0 * 30.0, 1.0, true);
        assert_eq!(d.filled(), BINS);
        assert!((0..BINS).all(|k| d.has(k)));
    }

    #[test]
    fn part_throttle_and_reverse_learn_nothing() {
        let mut d = car(800.0, 8000.0);
        d.sample(5000.0, 200_000.0, 0.9, true);
        d.sample(5000.0, 200_000.0, 1.0, false);
        d.sample(5000.0, -10.0, 1.0, true);
        assert_eq!(d.filled(), 0);
    }

    #[test]
    fn a_new_car_clears_both_curves() {
        let mut d = car(800.0, 8000.0);
        d.sample(5000.0, 200_000.0, 1.0, true);
        assert_eq!(d.filled(), 1);
        assert!(d.torque_norm(d.bin_of(5000.0).unwrap_or(0)) > 0.99);
        d.set_car(3667, 800.0, 8000.0);
        assert_eq!(d.filled(), 1, "the same car keeps its curve");
        d.set_car(1234, 800.0, 8000.0);
        assert_eq!(d.filled(), 0);
        assert_eq!(d.torque_norm(d.bin_of(5000.0).unwrap_or(0)), 0.0);
        assert_eq!(d.peak_bin(), None);
    }

    #[test]
    fn a_spike_never_crowns_a_false_peak() {
        let mut d = car(800.0, 8000.0);
        let mut rpm = 1000.0;
        while rpm < 7000.0 {
            d.sample(rpm, 250_000.0, 1.0, true);
            rpm += 100.0;
        }
        let peak = d.peak_bin();
        d.sample(7100.0, 2_000_000.0, 1.0, true);
        assert_eq!(d.peak_bin(), peak);
    }

    #[test]
    fn an_airborne_flare_keeps_the_bin() {
        let mut d = car(800.0, 8000.0);
        d.sample(6000.0, 300_000.0, 1.0, true);
        let k = d.bin_of(6000.0).unwrap_or(0);
        d.sample(6000.0, 50_000.0, 1.0, true);
        assert!((d.power_norm(k) - 1.0).abs() < 1e-6);
        assert!((d.norm(150_000.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn hostile_input_stays_finite() {
        let mut d = car(f32::NAN, f32::INFINITY);
        d.sample(f32::NAN, f32::INFINITY, 1.0, true);
        assert!(!d.enabled());
        let mut d = car(800.0, 8000.0);
        d.sample(1e9, 1e9, 1.0, true);
        assert!(d.power_norm(BINS - 1).is_finite());
    }
}
