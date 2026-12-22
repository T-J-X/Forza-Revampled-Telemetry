//! The engine's power curve, learned while the car is driven, and where an upshift lands on it.
//!
//! - [`PowerCurve`]: the most power seen at full throttle at the middle of each of 48 rpm bands.
//! - [`Pull`]: the full-throttle pull in progress, which teaches the curve.
//! - [`NewInk`]: what a pull has just written, which stays lit for a moment.
//! - [`Ratios`]: the road speed each gear gives per rpm.
//! - [`Shifts`]: the rpm that the last upshift landed on.
//!
//! The curve is read where the revs cross the middle of a band, between two packets, so it does
//! not depend on where in a band a packet happened to fall; past the last of them it goes on to the
//! highest revs a pull has reached, so its end is where the pen has been. The fuel cut at the
//! limiter is not part of it.
use fh6_kit::{Gear, MIN_LIMITER_RPM};

/// Bands in the learned curve.
pub(super) const BANDS: usize = 48;
/// The most points the curve has: every band, and the end it has reached.
pub(super) const POINTS: usize = BANDS + 1;
/// The narrowest band (rpm). An engine that revs past 12,000 gets wider ones.
const BAND_MIN_RPM: f32 = 250.0;
/// Bands that must hold data before the curve shows.
const BANDS_TO_SHOW: usize = 3;
/// A set of bands, one bit each.
pub(super) type Bands = u64;
const _: () = assert!(BANDS <= Bands::BITS as usize);
/// Two known bands this far apart still join up; past it the curve has a gap.
const JOIN_BANDS: usize = 2;
/// Full throttle, as the game sends it.
const FULL_THROTTLE: f32 = 0.95;
/// A car this slow is on its clutch or spinning its wheels (m/s).
const MOVING_MS: f32 = 3.0;
/// Power this far under the pull's last checked reading has been cut, not used up.
const CUT_SHARE: f32 = 0.3;
/// More than this is a bad packet (W).
const PLAUSIBLE_W: f32 = 4.0e6;
/// A band that rises by less than this share has not been written anew: no pull is quite like the
/// one before.
const NEW_SHARE: f32 = 0.01;
/// How long new ink stays lit, steady, and then how long it takes to look like the rest (s).
const NEW_HOLD_S: f32 = 1.5;
const NEW_FADE_S: f32 = 0.15;
/// Nothing is learned for this long after a gear change (s): the packet's gear, revs and power
/// do not change on the same frame. The shared shift learner waits as long.
const SETTLE_S: f32 = 0.15;
/// Gears the game has.
const GEARS: usize = 10;
/// Two samples of a gear's ratio this close are the gear and not a slipping tyre.
const GRIP_SHARE: f32 = 0.004;
/// How fast a known ratio follows its samples (share per second). A spinning tyre only ever makes
/// a gear look shorter than it is, so the ratio rises quickly and falls slowly.
const RATIO_RISE: f32 = 0.5;
const RATIO_FALL: f32 = 0.02;
/// More brake than this may be locking a wheel, and more clutch than this may be slipping.
const BRAKE_FREE: f32 = 0.02;
const CLUTCH_FREE: f32 = 0.1;
/// Samples that make a ratio known.
const RATIO_SAMPLES: u8 = 8;
/// Slower than this, a gear's ratio is not measured (m/s).
const RATIO_FROM_MS: f32 = 5.0;
/// How long the landing marker stays, steady, and then how long it takes to fade (s).
const LANDING_HOLD_S: f32 = 1.5;
const LANDING_FADE_S: f32 = 0.15;
/// How long an upshift into a gear of unknown ratio may take to land (s), and how far the revs
/// must rise from their lowest point, or fall in all, to call it one (rpm).
const LANDING_WAIT_S: f32 = 0.5;
const LANDING_RISE_RPM: f32 = 15.0;
const LANDING_FALL_RPM: f32 = 100.0;
/// Neutral for no longer than this belongs to the gear change (s).
const THROUGH_NEUTRAL_S: f32 = 0.5;

/// `v`, or 0 when it is not finite.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// Engine power at an engine speed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Reading {
    /// Engine speed (rpm).
    pub rpm: f32,
    /// Engine power (W).
    pub watts: f32,
}

/// The most power seen at full throttle, by rpm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PowerCurve {
    /// The rpm one band covers.
    width: f32,
    /// Power at the middle of each band (W), 0 where none has been seen.
    watts: [f32; BANDS],
    peak: Reading,
    /// The highest revs that a pull has reached, and the power there.
    end: Reading,
}

impl PowerCurve {
    /// An empty curve for an engine whose revs end at `max_rpm`.
    pub fn new(max_rpm: f32) -> Self {
        Self {
            width: (finite(max_rpm) / BANDS as f32).max(BAND_MIN_RPM),
            watts: [0.0; BANDS],
            peak: Reading::default(),
            end: Reading::default(),
        }
    }

    /// The band that `rpm` falls in.
    pub fn band(&self, rpm: f32) -> usize {
        ((finite(rpm).max(0.0) / self.width) as usize).min(BANDS - 1)
    }

    /// The middle of a band (rpm).
    pub fn middle(&self, band: usize) -> f32 {
        (band as f32 + 0.5) * self.width
    }

    /// The bands that hold data, by rising rpm.
    fn known(&self) -> impl DoubleEndedIterator<Item = Reading> + '_ {
        (0..BANDS).filter(|&b| self.watts[b] > 0.0).map(|b| Reading {
            rpm: self.middle(b),
            watts: self.watts[b],
        })
    }

    /// The known points, by rising rpm: the middle of each band, and the end past the last one.
    pub fn points(&self) -> impl Iterator<Item = Reading> + '_ {
        let last = self.known().next_back().map_or(f32::MAX, |r| r.rpm);
        self.known().chain((self.end.rpm > last).then_some(self.end))
    }

    /// True once enough of the curve is known to show it.
    pub fn shown(&self) -> bool {
        self.known().nth(BANDS_TO_SHOW - 1).is_some()
    }

    /// True when two neighbouring points of [`PowerCurve::points`] belong to one line.
    pub fn joined(&self, a: Reading, b: Reading) -> bool {
        (b.rpm - a.rpm).abs() < (JOIN_BANDS as f32 + 0.5) * self.width
    }

    /// True when `pen` stands past the end of the line and still belongs to it.
    pub fn leads_to(&self, pen: Reading) -> bool {
        let last = self.points().last();
        last.is_some_and(|end| pen.rpm > end.rpm && self.joined(end, pen))
    }

    /// The most power seen at full throttle, and where.
    pub fn peak(&self) -> Option<Reading> {
        (self.peak.watts > 0.0).then_some(self.peak)
    }

    /// Power on the learned line at `rpm`, or `None` where the line has not been learned. Its end
    /// is up to two packets behind the revs of the pull that wrote it, so it counts for one band
    /// more.
    pub fn at(&self, rpm: f32) -> Option<f32> {
        let rpm = finite(rpm);
        let mut below: Option<Reading> = None;
        for point in self.points() {
            if point.rpm >= rpm {
                return match below {
                    Some(b) if self.joined(b, point) => {
                        let t = (rpm - b.rpm) / (point.rpm - b.rpm);
                        Some(b.watts + (point.watts - b.watts) * t)
                    }
                    _ => (point.rpm - rpm <= 0.5 * self.width).then_some(point.watts),
                };
            }
            below = Some(point);
        }
        below.filter(|b| rpm - b.rpm <= self.width).map(|b| b.watts)
    }

    /// Takes in the stretch of a pull between two readings, and returns the bands it has written:
    /// those that held nothing or have clearly risen, and the one that the end has moved on in.
    fn learn(&mut self, a: Reading, b: Reading) -> Bands {
        let mut written: Bands = 0;
        let (low, high) = if a.rpm <= b.rpm { (a, b) } else { (b, a) };
        let span = high.rpm - low.rpm;
        if span > 0.0 {
            for band in self.band(low.rpm)..=self.band(high.rpm) {
                let middle = self.middle(band);
                if middle > low.rpm && middle <= high.rpm {
                    let t = (middle - low.rpm) / span;
                    let watts = low.watts + (high.watts - low.watts) * t;
                    if watts > self.watts[band] * (1.0 + NEW_SHARE) {
                        written |= 1 << band;
                    }
                    self.watts[band] = self.watts[band].max(watts);
                }
            }
        }
        for reading in [a, b] {
            if reading.watts > self.peak.watts {
                self.peak = reading;
            }
        }
        if high.rpm > self.end.rpm {
            self.end = high;
            written |= 1 << self.band(high.rpm);
        }
        written
    }
}

/// The bands that a pull has just written. They stay lit behind the pen for a moment, on one
/// dash only: they are not part of what is kept for the car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct NewInk {
    /// Time since each band was written (s).
    age: [f32; BANDS],
}

impl Default for NewInk {
    fn default() -> Self {
        Self { age: [f32::MAX; BANDS] }
    }
}

impl NewInk {
    /// Advances one frame, on which the bands in `written` were written.
    pub fn update(&mut self, written: Bands, dt: f32) {
        let dt = finite(dt).max(0.0);
        for (band, age) in self.age.iter_mut().enumerate() {
            *age = if (written >> band) & 1 == 1 { 0.0 } else { *age + dt };
        }
    }

    /// How far `band` still stands out from the rest of the line: 1 for new ink, 0 for old.
    pub fn light(&self, band: usize) -> f32 {
        let age = self.age.get(band).copied().unwrap_or(f32::MAX);
        (1.0 - (age - NEW_HOLD_S) / NEW_FADE_S).clamp(0.0, 1.0)
    }

    /// True while some of it is lit.
    pub fn animating(&self) -> bool {
        (0..BANDS).any(|band| self.light(band) > 0.0)
    }
}

/// A full-throttle pull in progress.
///
/// A reading counts at the middle value of itself and its two neighbours. On a rising or falling
/// line that is its own value; a single bad packet drops out.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Pull {
    last: [Reading; 3],
    filled: usize,
    checked: Option<Reading>,
}

impl Pull {
    /// True while the pull teaches the curve.
    pub fn writing(&self) -> bool {
        self.checked.is_some()
    }

    /// Ends the pull.
    pub fn end(&mut self) {
        *self = Self::default();
    }

    /// Takes one packet of a pull and teaches `curve`. Returns the bands it has written.
    pub fn feed(&mut self, reading: Reading, curve: &mut PowerCurve) -> Bands {
        let sound = reading.rpm.is_finite() && reading.watts > 0.0 && reading.watts <= PLAUSIBLE_W;
        if self.filled > 0 && reading == self.last[0] {
            // The same packet, drawn again on a screen faster than the game sends.
            return 0;
        }
        let cut = self
            .checked
            .is_some_and(|c| reading.watts < c.watts * (1.0 - CUT_SHARE));
        if !sound || cut {
            self.end();
            return 0;
        }
        self.last.rotate_right(1);
        self.last[0] = reading;
        self.filled = (self.filled + 1).min(self.last.len());
        if self.filled < self.last.len() {
            return 0;
        }
        let [c, b, a] = self.last.map(|r| r.watts);
        let checked = Reading {
            rpm: self.last[1].rpm,
            watts: a.min(b).max(a.max(b).min(c)),
        };
        let written = curve.learn(self.checked.unwrap_or(checked), checked);
        self.checked = Some(checked);
        written
    }
}

/// The road speed each gear gives for one rpm (m/s).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Ratios {
    ms_per_rpm: [f32; GEARS],
    samples: [u8; GEARS],
}

impl Ratios {
    /// The engine speed of `gear` at `speed_ms`, once the gear's ratio is known.
    pub fn rpm(&self, gear: u8, speed_ms: f32) -> Option<f32> {
        let i = usize::from(gear).checked_sub(1).filter(|&i| i < GEARS)?;
        (self.samples[i] >= RATIO_SAMPLES).then(|| speed_ms / self.ms_per_rpm[i])
    }

    /// Takes in what `gear` gives now, `dt` after the last frame.
    fn learn(&mut self, gear: u8, ms_per_rpm: f32, dt: f32) {
        let Some(i) = usize::from(gear).checked_sub(1).filter(|&i| i < GEARS) else {
            return;
        };
        let known = &mut self.ms_per_rpm[i];
        if self.samples[i] == 0 {
            *known = ms_per_rpm;
        } else {
            let (rise, fall) = (*known * RATIO_RISE * dt, *known * RATIO_FALL * dt);
            *known += (ms_per_rpm - *known).clamp(-fall, rise);
        }
        self.samples[i] = self.samples[i].saturating_add(1);
    }
}

/// Where an upshift landed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Landing {
    /// The gear before, and the gear after.
    pub from: u8,
    pub to: u8,
    /// The engine speed the shift left, and the one it lands on (rpm).
    pub left_rpm: f32,
    pub rpm: f32,
}

/// An upshift whose landing is still to be seen.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pending {
    from: u8,
    to: u8,
    left_rpm: f32,
    lowest_rpm: f32,
    waited: f32,
}

/// Follows the gear changes, for the learners and for the landing marker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shifts {
    /// The last forward gear, 0 before there is one.
    gear: u8,
    /// Time in that gear (s), and time since the car left it for neutral.
    in_gear: f32,
    out_of_gear: f32,
    /// The revs on the last frame in gear.
    rpm: f32,
    last_ratio: f32,
    /// The clutch has been seen let go, and it slips now.
    clutch_seen: bool,
    slipping: bool,
    pending: Option<Pending>,
    landing: Option<Landing>,
    shown_for: f32,
}

impl Default for Shifts {
    fn default() -> Self {
        Self {
            gear: 0,
            in_gear: 0.0,
            out_of_gear: f32::MAX,
            rpm: 0.0,
            last_ratio: 0.0,
            clutch_seen: false,
            slipping: false,
            pending: None,
            landing: None,
            shown_for: 0.0,
        }
    }
}

/// What the engine and the car do on one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Engine {
    pub gear: Gear,
    pub rpm: f32,
    pub watts: f32,
    pub speed_ms: f32,
    /// 0 to 1.
    pub throttle: f32,
    pub brake: f32,
    pub clutch: f32,
    pub idle_rpm: f32,
}

impl Shifts {
    /// The landing marker and how brightly it shows (0 to 1).
    pub fn landing(&self) -> Option<(Landing, f32)> {
        let landing = self.landing?;
        let light = (1.0 - (self.shown_for - LANDING_HOLD_S) / LANDING_FADE_S).clamp(0.0, 1.0);
        (light > 0.0).then_some((landing, light))
    }

    /// True while the marker is on, or a shift is still landing.
    pub fn animating(&self) -> bool {
        self.pending.is_some() || self.landing().is_some()
    }

    /// Advances one frame: follows the gear, and learns the gear's ratio.
    pub fn update(&mut self, engine: Engine, ratios: &mut Ratios, dt: f32) {
        let dt = finite(dt).max(0.0);
        self.shown_for += dt;
        if self.landing().is_none() {
            self.landing = None;
        }
        // The clutch byte has not been checked against the real game yet (RESEARCH.md, check C).
        // It counts only once it has been seen let go: a car that always sent it pressed would
        // teach nothing.
        let pressed = engine.clutch > CLUTCH_FREE;
        self.clutch_seen |= !pressed;
        self.slipping = self.clutch_seen && pressed;
        let Gear::Forward(gear) = engine.gear else {
            self.out_of_gear = if engine.gear == Gear::Neutral {
                self.out_of_gear + dt
            } else {
                f32::MAX
            };
            self.pending = None;
            return;
        };
        let (rpm, speed) = (finite(engine.rpm), finite(engine.speed_ms));
        if gear != self.gear {
            let followed = self.gear > 0 && self.out_of_gear <= THROUGH_NEUTRAL_S;
            self.changed(gear, followed, speed, ratios);
        } else {
            self.in_gear += dt;
        }
        self.gear = gear;
        self.out_of_gear = 0.0;
        self.rpm = rpm;
        self.settle(rpm, dt);

        let ratio = if rpm > 0.0 { speed / rpm } else { 0.0 };
        let pulling = rpm > (engine.idle_rpm * 1.15).max(MIN_LIMITER_RPM);
        let gripping = (ratio - self.last_ratio).abs() <= ratio * GRIP_SHARE;
        self.last_ratio = ratio;
        let rolling = speed > RATIO_FROM_MS && engine.brake <= BRAKE_FREE;
        if self.settled() && rolling && pulling && gripping {
            ratios.learn(gear, ratio, dt);
        }
    }

    /// True when the gear has been in long enough, on a clutch that does not slip, for its
    /// readings to belong together.
    pub fn settled(&self) -> bool {
        self.in_gear >= SETTLE_S && !self.slipping
    }

    fn changed(&mut self, gear: u8, followed: bool, speed: f32, ratios: &Ratios) {
        self.in_gear = 0.0;
        self.pending = None;
        self.landing = None;
        if !followed || gear <= self.gear {
            return;
        }
        let (from, left_rpm) = (self.gear, self.rpm);
        match ratios.rpm(gear, speed) {
            Some(rpm) if rpm < left_rpm => self.land(Landing {
                from,
                to: gear,
                left_rpm,
                rpm,
            }),
            _ => {
                self.pending = Some(Pending {
                    from,
                    to: gear,
                    left_rpm,
                    lowest_rpm: left_rpm,
                    waited: 0.0,
                });
            }
        }
    }

    fn land(&mut self, landing: Landing) {
        self.landing = Some(landing);
        self.shown_for = 0.0;
    }

    /// Watches the revs fall into a gear of unknown ratio. They have landed where they turn.
    fn settle(&mut self, rpm: f32, dt: f32) {
        let Some(mut shift) = self.pending else { return };
        shift.waited += dt;
        shift.lowest_rpm = shift.lowest_rpm.min(rpm);
        let fell = shift.left_rpm - shift.lowest_rpm >= LANDING_FALL_RPM;
        let turned = fell && rpm >= shift.lowest_rpm + LANDING_RISE_RPM;
        let late = shift.waited >= LANDING_WAIT_S;
        self.pending = (!turned && !late).then_some(shift);
        if fell && (turned || late) {
            self.land(Landing {
                from: shift.from,
                to: shift.to,
                left_rpm: shift.left_rpm,
                rpm: shift.lowest_rpm,
            });
        }
    }
}

/// Teaches `curve` this frame's power, when it is a full-throttle pull in a settled gear. Returns
/// the bands it has written.
pub(super) fn learn_power(pull: &mut Pull, curve: &mut PowerCurve, shifts: &Shifts, engine: Engine) -> Bands {
    let pulling = matches!(engine.gear, Gear::Forward(_))
        && shifts.settled()
        && engine.throttle >= FULL_THROTTLE
        && engine.speed_ms > MOVING_MS;
    if pulling {
        let reading = Reading {
            rpm: engine.rpm,
            watts: engine.watts,
        };
        pull.feed(reading, curve)
    } else {
        pull.end();
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
    use std::f32::consts::TAU;

    const DT: f32 = 1.0 / 60.0;

    /// RESEARCH.md section 4, engine A: 500 N m to 6,000 rpm, then 0.1 N m less for each rpm.
    fn engine_a(rpm: f32) -> f32 {
        let torque = 500.0 - 0.1 * (rpm - 6000.0).max(0.0);
        torque * rpm * TAU / 60.0
    }

    /// One pull through `power` from `from` to `to`, `step` rpm a packet.
    fn pull(curve: &mut PowerCurve, power: impl Fn(f32) -> f32, from: f32, to: f32, step: f32) {
        let mut pull = Pull::default();
        let mut rpm = from;
        while rpm <= to {
            let watts = power(rpm);
            pull.feed(Reading { rpm, watts }, curve);
            rpm += step;
        }
    }

    #[test]
    fn bands_cover_the_engine_at_any_rev_limit() {
        // (engine max, band width, an rpm, its band)
        let cases = [
            (8000.0, 250.0, 6240.0, 24),
            (12_500.0, 260.416_66, 12_499.0, 47),
            (18_000.0, 375.0, 15_000.0, 40),
            (3500.0, 250.0, 3400.0, 13),
            (0.0, 250.0, 999.0, 3),
        ];
        for (max, width, rpm, band) in cases {
            let curve = PowerCurve::new(max);
            assert!((curve.width - width).abs() < 0.01, "{max}: {}", curve.width);
            assert_eq!(curve.band(rpm), band, "{max} at {rpm}");
        }
        let curve = PowerCurve::new(9000.0);
        assert_eq!(curve.band(f32::NAN), 0);
        assert_eq!(curve.band(1.0e9), BANDS - 1);
    }

    #[test]
    fn the_curve_is_the_engine_at_the_middle_of_each_band() {
        // Packets that land in different places in the bands must learn the same curve.
        for (start, step) in [(1500.0, 37.0), (1493.0, 90.0), (1511.0, 166.0)] {
            let mut curve = PowerCurve::new(8000.0);
            pull(&mut curve, engine_a, start, 8000.0, step);
            assert!(curve.shown());
            let mut seen = 0;
            for p in curve.points() {
                // A straight line between two packets cuts the corner at the power peak.
                let near_peak = (p.rpm - 6000.0).abs() < step + 125.0;
                let slack = if near_peak { 0.012 } else { 0.0025 };
                let want = engine_a(p.rpm);
                assert!((p.watts - want).abs() <= want * slack, "{} at {}", p.watts, p.rpm);
                seen += 1;
            }
            assert!(seen >= 24, "{seen} bands");
        }
    }

    #[test]
    fn the_peak_is_the_engines_peak() {
        let mut curve = PowerCurve::new(8000.0);
        assert_eq!(curve.peak(), None);
        pull(&mut curve, engine_a, 1500.0, 8000.0, 50.0);
        let peak = curve.peak().expect("a pull has a peak");
        assert!((peak.watts - 314_159.0).abs() < 1500.0, "{} W", peak.watts);
        assert!((peak.rpm - 6000.0).abs() <= 100.0, "{} rpm", peak.rpm);
        // RESEARCH.md section 4: 306.305 kW at 6,500 and 251.327 kW at 8,000.
        assert!((curve.at(6500.0).expect("learned") - 306_305.0).abs() < 400.0);
        assert!((engine_a(8000.0) - 251_327.0).abs() < 1.0);
    }

    #[test]
    fn the_curve_waits_for_three_bands_and_never_guesses() {
        let mut curve = PowerCurve::new(8000.0);
        pull(&mut curve, engine_a, 3000.0, 3500.0, 40.0);
        assert!(!curve.shown(), "two bands are not a curve");
        pull(&mut curve, engine_a, 3300.0, 3950.0, 40.0);
        assert!(curve.shown());
        assert_eq!(curve.at(2000.0), None);
        assert_eq!(curve.at(6000.0), None);
        assert!(curve.at(3300.0).is_some());
    }

    #[test]
    fn a_gap_between_two_pulls_stays_a_gap() {
        let mut curve = PowerCurve::new(8000.0);
        pull(&mut curve, engine_a, 2000.0, 3200.0, 40.0);
        pull(&mut curve, engine_a, 5000.0, 6400.0, 40.0);
        let points: Vec<Reading> = curve.points().collect();
        let breaks = points.windows(2).filter(|w| !curve.joined(w[0], w[1])).count();
        assert_eq!(breaks, 1);
        assert_eq!(curve.at(4100.0), None, "nothing is known in the gap");
    }

    #[test]
    fn one_bad_packet_does_not_reach_the_curve() {
        let mut clean = PowerCurve::new(8000.0);
        pull(&mut clean, engine_a, 2000.0, 7000.0, 45.0);
        let spiked = |rpm: f32| {
            if (4000.0..4045.0).contains(&rpm) {
                900_000.0
            } else {
                engine_a(rpm)
            }
        };
        let mut curve = PowerCurve::new(8000.0);
        pull(&mut curve, spiked, 2000.0, 7000.0, 45.0);
        assert_eq!(curve.peak(), clean.peak());
        for (a, b) in clean.points().zip(curve.points()) {
            assert!((a.watts - b.watts).abs() <= a.watts * 0.02, "{a:?} {b:?}");
        }
    }

    #[test]
    fn a_packet_drawn_twice_counts_once() {
        let mut once = PowerCurve::new(8000.0);
        let mut twice = PowerCurve::new(8000.0);
        let (mut a, mut b) = (Pull::default(), Pull::default());
        let mut rpm = 2000.0;
        while rpm < 7000.0 {
            // A single spike, which three copies of one packet would let through.
            let watts = if rpm == 4000.0 { 800_000.0 } else { engine_a(rpm) };
            let reading = Reading { rpm, watts };
            a.feed(reading, &mut once);
            for _ in 0..3 {
                b.feed(reading, &mut twice);
            }
            rpm += 50.0;
        }
        assert_eq!(once, twice);
        assert!(once.peak().is_some_and(|p| p.watts < 320_000.0));
    }

    /// Everything the dash runs on the engine, driven by the core's simulated car.
    struct Rig {
        curve: PowerCurve,
        pull: Pull,
        shifts: Shifts,
        ratios: Ratios,
    }

    impl Rig {
        fn new(car: &SimCar) -> Self {
            Self {
                curve: PowerCurve::new(car.engine_max_rpm),
                pull: Pull::default(),
                shifts: Shifts::default(),
                ratios: Ratios::default(),
            }
        }

        fn feed(&mut self, engine: Engine, dt: f32) {
            self.shifts.update(engine, &mut self.ratios, dt);
            learn_power(&mut self.pull, &mut self.curve, &self.shifts, engine);
        }

        /// Runs a whole drive; `each` sees every frame after it has been taken in.
        fn drive(&mut self, car: SimCar, script: SimScript, dt: f32, mut each: impl FnMut(&Self, Engine)) {
            let mut drive = SimDrive::new(car, script);
            while let Some(d) = drive.step(dt) {
                // The simulator's packet has the torque of the step before. A real one carries a
                // single moment, so the power is taken from the car's own torque line.
                let watts = if d.power_watts > 0.0 {
                    car.torque(d.current_engine_rpm) * d.current_engine_rpm * TAU / 60.0
                } else {
                    0.0
                };
                let engine = Engine {
                    gear: Gear::from_raw(d.gear),
                    rpm: d.current_engine_rpm,
                    watts,
                    speed_ms: d.speed_ms,
                    throttle: d.throttle_pct(),
                    brake: d.brake_pct(),
                    clutch: d.clutch_pct(),
                    idle_rpm: d.engine_idle_rpm,
                };
                self.feed(engine, dt);
                each(self, engine);
            }
        }
    }

    #[test]
    fn every_simulated_car_teaches_its_own_curve() {
        for car in SimCar::ALL {
            for hz in [60.0_f32, 144.0] {
                let mut rig = Rig::new(&car);
                // The electric car runs out of road speed before it runs out of revs.
                let mut top: f32 = 0.0;
                rig.drive(car, SimScript::Sweeps { repeats: 1 }, 1.0 / hz, |_, engine| {
                    if engine.watts > 0.0 {
                        top = top.max(engine.rpm);
                    }
                });
                let name = car.name;
                assert!(rig.curve.shown(), "{name}");
                for p in rig.curve.points() {
                    let want = car.torque(p.rpm) * p.rpm * TAU / 60.0;
                    let off = (p.watts - want).abs() / want;
                    assert!(off < 0.005, "{name}, {hz} Hz, {} rpm: {off}", p.rpm);
                }
                // The cut at the limiter must not bend the end of the line down.
                let last = rig.curve.points().last().expect("a curve");
                let short = top - last.rpm;
                assert!(short < 1.1 * rig.curve.width, "{name}: the line ends {short} rpm early");
            }
        }
    }

    #[test]
    fn cruising_teaches_nothing() {
        let car = SimCar::NA_SCREAMER;
        let mut rig = Rig::new(&car);
        rig.drive(car, SimScript::Cruise, DT, |_, _| {});
        assert_eq!(rig.curve, PowerCurve::new(car.engine_max_rpm));
        assert_eq!(rig.curve.peak(), None);
    }

    #[test]
    fn reverse_and_neutral_teach_nothing() {
        let car = SimCar::NA_SCREAMER;
        for gear in [Gear::Reverse, Gear::Neutral] {
            let mut rig = Rig::new(&car);
            for i in 0..200 {
                let rpm = 2000.0 + i as f32 * 30.0;
                let engine = Engine {
                    gear,
                    rpm,
                    watts: engine_a(rpm),
                    speed_ms: 12.0,
                    throttle: 1.0,
                    brake: 0.0,
                    clutch: 0.0,
                    idle_rpm: 900.0,
                };
                rig.feed(engine, DT);
            }
            assert_eq!(rig.curve.peak(), None, "{gear:?}");
            assert_eq!(rig.ratios, Ratios::default(), "{gear:?}");
        }
    }

    #[test]
    fn a_pressed_clutch_teaches_nothing() {
        let drive = |clutch: fn(usize) -> f32| {
            let mut rig = Rig::new(&SimCar::NA_SCREAMER);
            for i in 0..150 {
                let rpm = 2000.0 + i as f32 * 30.0;
                let engine = Engine {
                    gear: Gear::Forward(3),
                    rpm,
                    watts: engine_a(rpm),
                    speed_ms: rpm * 0.005,
                    throttle: 1.0,
                    brake: 0.0,
                    clutch: clutch(i),
                    idle_rpm: 900.0,
                };
                rig.feed(engine, DT);
            }
            rig
        };
        // Let go for one frame, then slipping: neither the power nor the ratio counts.
        let slipping = drive(|i| if i == 0 { 0.0 } else { 0.4 });
        assert_eq!(slipping.curve.peak(), None);
        assert_eq!(slipping.ratios, Ratios::default());
        // Let go again half way up: the curve starts there.
        let half = drive(|i| if (1..60).contains(&i) { 0.4 } else { 0.0 });
        let first = half.curve.points().next().expect("the second half teaches");
        assert!(first.rpm > 3700.0, "{}", first.rpm);
        // A pedal at rest within the game's dead zone, and a byte that is never seen let go (no
        // proof that it is the clutch at all), stop nothing.
        for clutch in [(|_| 0.08) as fn(usize) -> f32, |_| 1.0] {
            let free = drive(clutch);
            assert!(free.curve.shown() && free.ratios != Ratios::default());
        }
    }

    #[test]
    fn only_what_a_pull_writes_is_new_ink() {
        let bands = |written: Bands| (0..BANDS).filter(|b| (written >> b) & 1 == 1).count();
        let mut curve = PowerCurve::new(8000.0);
        let mut again = |share: f32, to: f32| {
            let (mut pull, mut written) = (Pull::default(), 0);
            let mut rpm = 2000.0;
            while rpm <= to {
                let watts = engine_a(rpm) * share;
                written |= pull.feed(Reading { rpm, watts }, &mut curve);
                rpm += 40.0;
            }
            bands(written)
        };
        // The first pull writes everything it passes.
        assert!(again(1.0, 6000.0) >= 15);
        // The same again writes nothing, and neither does one a little better.
        assert_eq!(again(1.0, 6000.0), 0);
        assert_eq!(again(1.008, 6000.0), 0);
        // A clearly better one writes it all anew, and one that goes on writes the rest.
        assert!(again(1.03, 6000.0) >= 15);
        assert!((3..=6).contains(&again(1.03, 7000.0)));
    }

    #[test]
    fn an_upshift_into_a_known_gear_names_its_landing_on_the_same_frame() {
        // RESEARCH.md section 4: 3rd gives 40 m/s at 7,000 rpm, 4th gives 0.00727 m/s per rpm.
        let mut shifts = Shifts::default();
        let mut ratios = Ratios::default();
        let frame = |gear, rpm: f32, speed_ms| Engine {
            gear: Gear::Forward(gear),
            rpm,
            watts: 200_000.0,
            speed_ms,
            throttle: 1.0,
            brake: 0.0,
            clutch: 0.0,
            idle_rpm: 900.0,
        };
        for _ in 0..40 {
            shifts.update(frame(4, 5000.0, 5000.0 * 0.00727), &mut ratios, DT);
        }
        for _ in 0..40 {
            shifts.update(frame(3, 7000.0, 40.0), &mut ratios, DT);
        }
        assert_eq!(shifts.landing(), None, "a downshift has no landing");
        shifts.update(frame(4, 6950.0, 40.0), &mut ratios, DT);
        let (landing, light) = shifts.landing().expect("the landing shows at once");
        assert_eq!((landing.from, landing.to, light), (3, 4, 1.0));
        assert!((landing.rpm - 5502.0).abs() < 2.0, "{}", landing.rpm);
        assert!((landing.rpm / landing.left_rpm - 0.786).abs() < 0.001);
        for i in 0..90 {
            let (still, light) = shifts.landing().expect("it holds for 1.5 s");
            assert_eq!((still, light), (landing, 1.0), "frame {i}");
            shifts.update(frame(4, 5600.0, 40.5), &mut ratios, DT);
        }
        for _ in 0..12 {
            shifts.update(frame(4, 5700.0, 41.0), &mut ratios, DT);
        }
        assert_eq!(shifts.landing(), None);
        assert!(!shifts.animating());
    }

    #[test]
    fn the_landing_is_where_the_simulated_car_really_lands() {
        for car in [SimCar::NA_SCREAMER, SimCar::TURBO_PLATEAU, SimCar::DISPLAY_GAP] {
            let mut rig = Rig::new(&car);
            // The first run through the gears has to watch the revs fall. The second knows.
            for run in 0..2 {
                let mut landings = Vec::new();
                let mut gear = 1;
                rig.shifts = Shifts::default();
                rig.drive(car, SimScript::Pull, DT, |rig, engine| {
                    let Gear::Forward(now) = engine.gear else { return };
                    if now != gear {
                        gear = now;
                        landings.push((now, car.rpm_per_ms(now) * engine.speed_ms, None));
                    }
                    if let (Some((l, _)), Some(last)) = (rig.shifts.landing(), landings.last_mut()) {
                        if last.2.is_none() && l.to == last.0 {
                            last.2 = Some(l.rpm);
                        }
                    }
                });
                assert!(landings.len() >= 4, "{}: {} upshifts", car.name, landings.len());
                for (to, want, got) in landings {
                    let got = got.unwrap_or_else(|| panic!("{} run {run}: no landing in {to}", car.name));
                    assert!(
                        (got - want).abs() < want * 0.03,
                        "{} run {run} into {to}: {got} for {want}",
                        car.name
                    );
                }
            }
        }
    }

    #[test]
    fn a_change_through_neutral_is_still_an_upshift() {
        let mut shifts = Shifts::default();
        let mut ratios = Ratios::default();
        let frame = |gear, rpm: f32| Engine {
            gear,
            rpm,
            watts: 0.0,
            speed_ms: 30.0,
            throttle: 0.0,
            brake: 0.0,
            clutch: 0.0,
            idle_rpm: 900.0,
        };
        for _ in 0..20 {
            shifts.update(frame(Gear::Forward(2), 7000.0), &mut ratios, DT);
        }
        for _ in 0..6 {
            shifts.update(frame(Gear::Neutral, 6500.0), &mut ratios, DT);
        }
        for rpm in [6000.0, 5400.0, 5000.0, 4990.0, 5010.0, 5040.0] {
            shifts.update(frame(Gear::Forward(3), rpm), &mut ratios, DT);
        }
        let (landing, _) = shifts.landing().expect("2 to 3");
        assert_eq!((landing.from, landing.to), (2, 3));
        assert_eq!(landing.rpm, 4990.0);
        // Pulling away from a standstill is no upshift.
        for _ in 0..120 {
            shifts.update(frame(Gear::Neutral, 900.0), &mut ratios, DT);
        }
        shifts.update(frame(Gear::Forward(5), 1500.0), &mut ratios, DT);
        assert_eq!(shifts.landing(), None);
        assert!(!shifts.animating());
    }

    #[test]
    fn a_spinning_wheel_hardly_moves_a_known_ratio() {
        let mut shifts = Shifts::default();
        let mut ratios = Ratios::default();
        let mut frame = |rpm: f32, speed_ms: f32| {
            let engine = Engine {
                gear: Gear::Forward(2),
                rpm,
                watts: 100_000.0,
                speed_ms,
                throttle: 1.0,
                brake: 0.0,
                clutch: 0.0,
                idle_rpm: 900.0,
            };
            shifts.update(engine, &mut ratios, DT);
            ratios
        };
        for i in 0..120 {
            let rpm = 3000.0 + i as f32 * 20.0;
            frame(rpm, rpm * 0.004);
        }
        // Half a second with 25% wheelspin.
        let mut after = Ratios::default();
        for i in 0..30 {
            let rpm = 5400.0 + i as f32 * 20.0;
            after = frame(rpm * 1.25, rpm * 0.004);
        }
        let rpm = after.rpm(2, 20.0).expect("known");
        assert!((rpm - 5000.0).abs() < 100.0, "{rpm}");
        assert_eq!(after.rpm(3, 20.0), None);
        assert_eq!(after.rpm(0, 20.0), None);
        assert_eq!(after.rpm(200, 20.0), None);
    }

    #[test]
    fn a_ratio_first_seen_on_spinning_wheels_corrects_itself() {
        let mut shifts = Shifts::default();
        let mut ratios = Ratios::default();
        for i in 0..150 {
            let rpm = 4000.0 + i as f32 * 10.0;
            // 20% wheelspin for the first second, grip after it.
            let slip = if i < 60 { 1.2 } else { 1.0 };
            let engine = Engine {
                gear: Gear::Forward(1),
                rpm: rpm * slip,
                watts: 100_000.0,
                speed_ms: rpm * 0.002,
                throttle: 1.0,
                brake: 0.0,
                clutch: 0.0,
                idle_rpm: 900.0,
            };
            shifts.update(engine, &mut ratios, DT);
        }
        let rpm = ratios.rpm(1, 10.0).expect("known");
        assert!((rpm - 5000.0).abs() < 25.0, "{rpm}");
    }

    #[test]
    fn broken_numbers_teach_nothing() {
        let car = SimCar::NA_SCREAMER;
        let mut rig = Rig::new(&car);
        for i in 0..200 {
            let bad = [f32::NAN, f32::INFINITY, -1.0e9, 1.0e12][i % 4];
            let engine = Engine {
                gear: Gear::Forward(3),
                rpm: bad,
                watts: bad,
                speed_ms: 1.0e6,
                throttle: 1.0,
                brake: bad,
                clutch: bad,
                idle_rpm: bad,
            };
            rig.feed(engine, if i % 2 == 0 { DT } else { bad });
        }
        assert!(rig.curve.points().all(|p| p.watts.is_finite()));
        assert_eq!(rig.curve.peak(), None);
    }
}
