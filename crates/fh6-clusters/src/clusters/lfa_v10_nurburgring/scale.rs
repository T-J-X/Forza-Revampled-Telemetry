//! The two scale laws of the real meter (`RESEARCH.md` sections 4.1 and 11), as plain maths.
//!
//! - **AUTO:** linear, 0 at 6 o'clock, 300 degrees to the scale's end.
//! - **SPORT:** the peak-power thousand stands at 12 o'clock. Below half of it (the knee) the
//!   scale is compressed into 60 degrees; above it, 120 degrees lead up to 12 o'clock and the
//!   scale runs on at the same pace to its end.
//!
//! Angles are degrees clockwise from 12 o'clock, from -180 (6 o'clock) up.
use super::revs::usable_limiter;

/// Where both scales begin: 6 o'clock.
pub const START_DEG: f32 = -180.0;
/// SPORT's knee, at half the top.
pub const KNEE_DEG: f32 = -120.0;
/// The AUTO scale's end.
pub const AUTO_END_DEG: f32 = 120.0;
/// Nothing on a scale stands past this angle: the lower right quarter stays empty.
pub const LAST_DEG: f32 = 120.0;
/// The scale before any limiter is known (menus, a dropped first packet).
const FALLBACK_LIMITER: f32 = 9000.0;
/// Neighbouring numerals of the working part stand at least this far apart (degrees): 62 px at
/// their radius.
const MIN_STEP_DEG: f32 = 20.0;
/// SPORT needs this many rpm between its knee and its top; a slower engine gets the AUTO scale.
const MIN_SPORT_SPAN: f32 = 1000.0;
/// Under the knee a numeral this close to the next one (degrees) is left out.
const MIN_GAP_DEG: f32 = 17.0;

/// Which face is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Face {
    /// The white SPORT face.
    #[default]
    Sport,
    /// The dark, linear AUTO face.
    Auto,
}

/// One face's rev scale for one car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    face: Face,
    /// The last rpm on the scale (a whole thousand).
    end: f32,
    /// SPORT: the rpm at 12 o'clock.
    top: f32,
    /// Rpm between two numerals above the knee.
    step: f32,
}

impl Default for Scale {
    fn default() -> Self {
        Self::new(Face::Sport, 0.0, None)
    }
}

/// `rpm` rounded down to a whole thousand, never under 1,000.
fn thousand_below(rpm: f32) -> f32 {
    ((rpm / 1000.0).floor() * 1000.0).max(1000.0)
}

impl Scale {
    /// The scale of `face` for a car with `limiter` rpm. `peak_power` is the rpm of the car's
    /// peak power once it is known; until then SPORT puts 0.89 of the limiter at the top. An
    /// engine too slow for SPORT's knee gets the AUTO scale; [`Self::face`] says which it is.
    #[must_use]
    pub fn new(face: Face, limiter: f32, peak_power: Option<f32>) -> Self {
        let limiter = usable_limiter(limiter).unwrap_or(FALLBACK_LIMITER);
        let end = ((1.1 * limiter / 1000.0).ceil() * 1000.0).max(2000.0);
        let peak = peak_power
            .filter(|p| p.is_finite() && *p >= 0.6 * limiter && *p <= limiter)
            .unwrap_or(0.89 * limiter);
        let top = thousand_below(peak);
        let face = if 0.5 * top > MIN_SPORT_SPAN { face } else { Face::Auto };
        let mut s = Self {
            face,
            end,
            top,
            step: 1000.0,
        };
        // Fewer numerals on a tall scale: 1, 2, 5, 10 thousand apart.
        for step in [1000.0, 2000.0, 5000.0, 10_000.0] {
            s.step = step;
            if s.degrees_per_rpm_high() * step >= MIN_STEP_DEG {
                break;
            }
        }
        s
    }

    /// The face this scale belongs to.
    #[must_use]
    pub fn face(&self) -> Face {
        self.face
    }

    /// The last rpm on the scale.
    #[must_use]
    pub fn end_rpm(&self) -> f32 {
        self.end
    }

    /// Rpm between two numerals (above the knee in SPORT).
    #[must_use]
    pub fn step_rpm(&self) -> f32 {
        self.step
    }

    /// SPORT's knee: under it, one numeral in two and half the pace.
    #[must_use]
    pub fn knee_rpm(&self) -> f32 {
        match self.face {
            Face::Sport => 0.5 * self.top,
            Face::Auto => 0.0,
        }
    }

    /// Degrees per rpm in the working part of the scale.
    fn degrees_per_rpm_high(&self) -> f32 {
        match self.face {
            Face::Sport => -KNEE_DEG / (0.5 * self.top),
            Face::Auto => (AUTO_END_DEG - START_DEG) / self.end,
        }
    }

    /// The angle of `rpm`, held to the scale (0 up to [`LAST_DEG`]).
    #[must_use]
    pub fn angle(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm.max(0.0) } else { 0.0 };
        let knee = self.knee_rpm();
        let a = if rpm <= knee {
            START_DEG + rpm * (KNEE_DEG - START_DEG) / knee.max(1.0)
        } else {
            let from = match self.face {
                Face::Sport => KNEE_DEG,
                Face::Auto => START_DEG,
            };
            from + (rpm - knee) * self.degrees_per_rpm_high()
        };
        a.min(LAST_DEG)
    }

    /// The angle where the scale stops: its end, or [`LAST_DEG`] when that comes first.
    #[must_use]
    pub fn end_angle(&self) -> f32 {
        self.angle(self.end)
    }

    /// The numerals (thousands) and their angles, from 0 up. Under SPORT's knee only every
    /// second one is printed, as on the real face (0, 2, 4, 5, 6 and so on), and none that
    /// would crowd the first one above it.
    pub fn numerals(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        let step = self.step;
        let count = (self.end / step + 0.5) as u32;
        let working = (self.knee_rpm() / step - 1e-3).ceil().max(0.0) * step;
        (0..=count).filter_map(move |i| {
            let rpm = i as f32 * step;
            let clear = self.angle(working) - self.angle(rpm) >= MIN_GAP_DEG;
            let printed = rpm >= working - 0.5 || (i.is_multiple_of(2) && clear);
            let inside = rpm <= self.end + 0.5 && self.raw_angle(rpm) <= LAST_DEG + 0.01;
            (printed && inside).then(|| ((rpm / 1000.0 + 0.5) as u32, self.angle(rpm)))
        })
    }

    /// The angle without the stop at [`LAST_DEG`].
    fn raw_angle(&self, rpm: f32) -> f32 {
        let knee = self.knee_rpm();
        if rpm <= knee || self.face == Face::Auto {
            self.angle(rpm)
        } else {
            KNEE_DEG + (rpm - knee) * self.degrees_per_rpm_high()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limiters the rev-limiter spec names (RL15).
    const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 20_500.0];

    #[test]
    fn sport_puts_the_real_numerals_where_the_photo_has_them() {
        let s = Scale::new(Face::Sport, 8700.0, Some(8200.0));
        let marks: Vec<(u32, f32)> = s.numerals().collect();
        let want = [
            (0, -180.0),
            (2, -150.0),
            (4, -120.0),
            (5, -90.0),
            (6, -60.0),
            (7, -30.0),
            (8, 0.0),
            (9, 30.0),
            (10, 60.0),
        ];
        assert_eq!(marks.len(), want.len(), "{marks:?}");
        for (m, w) in marks.iter().zip(want) {
            assert_eq!(m.0, w.0);
            assert!((m.1 - w.1).abs() < 0.01, "{m:?} should stand at {}", w.1);
        }
    }

    #[test]
    fn auto_is_linear_with_six_at_the_top() {
        let s = Scale::new(Face::Auto, 8700.0, None);
        assert!((s.end_rpm() - 10_000.0).abs() < 0.5);
        for (n, a) in s.numerals() {
            assert!((a - (START_DEG + 30.0 * n as f32)).abs() < 0.01, "{n} at {a}");
        }
    }

    #[test]
    fn every_limiter_fits_and_the_angle_only_rises() {
        for limiter in LIMITERS {
            for face in [Face::Sport, Face::Auto] {
                let s = Scale::new(face, limiter, None);
                assert!(s.end_rpm() > limiter, "{face:?} {limiter}");
                assert!(
                    s.angle(limiter) < LAST_DEG,
                    "{face:?} {limiter}: the limiter needs its own mark"
                );
                let mut last = START_DEG - 1.0;
                for i in 0..=100 {
                    let a = s.angle(limiter * i as f32 / 100.0);
                    assert!(a > last, "{face:?} {limiter} at {i} %");
                    last = a;
                }
            }
        }
    }

    #[test]
    fn numerals_never_crowd() {
        for limiter in LIMITERS {
            for face in [Face::Sport, Face::Auto] {
                let s = Scale::new(face, limiter, None);
                let a: Vec<f32> = s.numerals().map(|m| m.1).collect();
                assert!(a.len() >= 4, "{face:?} {limiter}: {a:?}");
                for w in a.windows(2) {
                    assert!(w[1] - w[0] >= MIN_GAP_DEG, "{face:?} {limiter}: {a:?}");
                }
            }
        }
    }

    #[test]
    fn an_engine_too_slow_for_the_sport_scale_gets_the_linear_one() {
        for (limiter, want) in [
            (2000.0, Face::Auto),
            (3300.0, Face::Auto),
            (3400.0, Face::Sport),
            (4500.0, Face::Sport),
        ] {
            let s = Scale::new(Face::Sport, limiter, None);
            assert_eq!(s.face(), want, "{limiter}");
            assert!(s.angle(limiter) < LAST_DEG, "{limiter}");
        }
    }

    #[test]
    fn a_bad_limiter_or_peak_keeps_a_whole_scale() {
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let s = Scale::new(Face::Sport, bad, Some(bad));
            assert!(s.end_rpm().is_finite() && s.angle(bad).is_finite());
            assert!(s.numerals().count() >= 4);
        }
        // A learned peak that cannot belong to this limiter is not used.
        let s = Scale::new(Face::Sport, 8700.0, Some(2000.0));
        assert!((s.angle(7000.0)).abs() < 0.01);
    }
}
