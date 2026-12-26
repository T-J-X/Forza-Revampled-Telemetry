//! The rpm rail: a straight scale from 0 to the car's own limiter, where the stylus stands on it and
//! the line it writes above it. Local px at 4K; board R3.
//!
//! The stop stands at `limiter_rpm` and the notch at `shift_rpm` of the car being driven, never at a
//! rounded end or a fixed numeral (rev-limiter spec RL15), and the numerals thin out before two of
//! them could touch (RL16).
use super::motion::{Motion, Stage, LINE_POINTS};
use fh6_kit::math::{finite_or, lerp, vec2, Vec2};

/// Width of a digit of Titillium Web SemiBold (share of its cap height): all ten are alike. Two
/// numerals keep at least this much paper between them.
const DIGIT: f32 = 0.818;
/// Thousands from one numeral to the next, the closest first.
const STEPS: [u32; 4] = [1, 2, 5, 10];
/// Light of the line where it was written at rest, and from the first stage on.
const LIGHT: (f32, f32) = (0.55, 0.9);
/// How the line's light falls with its age, and its width at the very end (px).
const FALL: f32 = 1.4;
const TAIL: f32 = 0.7;

/// One view of the rail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rail {
    /// x of 0 rpm and of the limiter, and y of the line the stylus writes from.
    pub from: f32,
    pub to: f32,
    pub y: f32,
    /// Cap height of the numerals.
    pub cap: f32,
    /// Rpm between two ticks.
    minor: u32,
    /// How far the line runs up in its 1.5 s, and its width at the stylus.
    rise: f32,
    ink: f32,
}

pub const COCKPIT: Rail = Rail {
    from: -612.0,
    to: -96.0,
    y: -206.0,
    cap: 18.0,
    minor: 500,
    rise: 72.0,
    ink: 5.3,
};
pub const HOOD: Rail = Rail {
    from: -760.0,
    to: -78.0,
    y: -164.0,
    cap: 16.0,
    minor: 500,
    rise: 40.0,
    ink: 5.3,
};

/// A tick under the rail, with its numeral (thousands of rpm) if it carries one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tick {
    pub x: f32,
    pub numeral: Option<u32>,
}

/// A tapered piece of the line, from the newer point to the older one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub a: Vec2,
    pub b: Vec2,
    pub width: (f32, f32),
    /// The stage it was written in.
    pub stage: Stage,
    pub light: f32,
}

impl Rail {
    /// Where `rpm` stands for a car with this limiter.
    #[must_use]
    pub fn x(&self, rpm: f32, limiter: f32) -> f32 {
        let share = finite_or(rpm / finite_or(limiter, 0.0).max(1.0), 0.0);
        lerp(self.from, self.to, share.clamp(0.0, 1.0))
    }

    /// Thousands between two numerals: the closest step at which even the widest two neighbours keep
    /// a digit's width between them.
    #[must_use]
    pub fn step(&self, limiter: f32) -> u32 {
        let thousands = finite_or(limiter, 0.0).max(1000.0) / 1000.0;
        let thousand = (self.to - self.from) / thousands;
        let digit = DIGIT * self.cap;
        let wide = |n: u32| if n < 10 { digit } else { 2.0 * digit };
        let clear = |step: &u32| {
            let last = thousands as u32 / step * step;
            let gap = *step as f32 * thousand - 0.5 * (wide(last) + wide(last.saturating_sub(*step)));
            last == 0 || gap >= digit
        };
        STEPS.into_iter().find(clear).unwrap_or(STEPS[STEPS.len() - 1])
    }

    /// The ticks from 0 up to the limiter.
    pub fn ticks(&self, limiter: f32, mut each: impl FnMut(Tick)) {
        let limiter = finite_or(limiter, 0.0).clamp(0.0, 99_999.0);
        let step = 1000 * self.step(limiter);
        for rpm in (0..=limiter as u32).step_by(self.minor as usize) {
            each(Tick {
                x: self.x(rpm as f32, limiter),
                numeral: rpm.is_multiple_of(step).then_some(rpm / 1000),
            });
        }
    }

    /// Which of `places` pictures of the stylus, taken at even steps along the rail, is nearest to
    /// `x`, and how far it has to move (px): each has the parallax of its own place.
    #[must_use]
    pub fn place(&self, x: f32, places: usize) -> (usize, f32) {
        let last = places.saturating_sub(1).max(1) as f32;
        let nearest = ((x - self.from) / (self.to - self.from) * last)
            .round()
            .clamp(0.0, last);
        (nearest as usize, x - lerp(self.from, self.to, nearest / last))
    }

    /// The line of the last 1.5 s, from the rail upwards.
    pub fn line(&self, motion: &Motion, limiter: f32, mut each: impl FnMut(Piece)) {
        let point = |i: usize| {
            motion.line(i).map(|(age, rpm, stage)| {
                let at = vec2(self.x(rpm, limiter), self.y - age * self.rise);
                (at, lerp(self.ink, TAIL, age), stage, 1.0 - age)
            })
        };
        let mut newer = point(0);
        for i in 1..=LINE_POINTS {
            let older = point(i);
            if let (Some(a), Some(b)) = (newer, older) {
                let full = if b.2 == Stage::Rest { LIGHT.0 } else { LIGHT.1 };
                let light = full * b.3.max(0.0).powf(FALL);
                if light > 0.0 && a.0 != b.0 {
                    each(Piece {
                        a: a.0,
                        b: b.0,
                        width: (a.1, b.1),
                        stage: b.2,
                        light,
                    });
                }
            }
            newer = older;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::tokens::RevStages;
    use fh6_kit::Signals;

    const VIEWS: [Rail; 2] = [COCKPIT, HOOD];
    /// The limiters of rev-limiter spec RL15.
    const LIMITERS: [f32; 9] = [
        4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 20_500.0, 22_000.0,
    ];

    fn ticks(rail: &Rail, limiter: f32) -> Vec<Tick> {
        let mut out = Vec::new();
        rail.ticks(limiter, |t| out.push(t));
        out
    }

    #[test]
    fn the_stop_and_the_notch_stand_at_the_cars_own_revs() {
        for rail in &VIEWS {
            for limiter in LIMITERS {
                assert_eq!((rail.x(0.0, limiter), rail.x(limiter, limiter)), (rail.from, rail.to));
                let shift = rail.x(0.97 * limiter, limiter);
                assert!((shift - lerp(rail.from, rail.to, 0.97)).abs() < 1e-2);
                assert_eq!(rail.x(1.2 * limiter, limiter), rail.to, "never past the stop");
            }
            // Nothing sent yet, or nonsense.
            for (rpm, limiter) in [(0.0, 0.0), (f32::NAN, 8000.0), (900.0, f32::NAN), (-5.0, 8000.0)] {
                let x = rail.x(rpm, limiter);
                assert!(x >= rail.from && x <= rail.to, "{rpm} of {limiter}: {x}");
            }
        }
    }

    #[test]
    fn numerals_never_touch_and_always_read() {
        for rail in &VIEWS {
            for limiter in LIMITERS {
                let all = ticks(rail, limiter);
                assert!(all.len() <= 45 && all.iter().all(|t| t.x >= rail.from && t.x <= rail.to));
                let print: Vec<_> = all.iter().filter_map(|t| t.numeral.map(|n| (n, t.x))).collect();
                assert!(print.len() >= 5 && print[0] == (0, rail.from), "{limiter}: {print:?}");
                for pair in print.windows(2) {
                    let half = |n: u32| 0.5 * n.to_string().len() as f32 * DIGIT * rail.cap;
                    let gap = pair[1].1 - half(pair[1].0) - pair[0].1 - half(pair[0].0);
                    assert!(gap >= DIGIT * rail.cap - 1e-3, "{limiter}: {pair:?} are {gap} px apart");
                }
                for (n, x) in print {
                    assert!((x - rail.x(1000.0 * n as f32, limiter)).abs() < 1e-3);
                }
            }
            assert_eq!([4500.0, 8700.0, 9500.0, 18_000.0].map(|l| rail.step(l)), [1, 1, 1, 2]);
        }
        // The rail of the binnacle box: short, with numerals of 42 px.
        let small = Rail {
            from: -556.0,
            to: -128.0,
            cap: 42.0,
            minor: 1000,
            ..COCKPIT
        };
        assert_eq!(
            [4500.0, 8700.0, 12_000.0, 18_000.0].map(|l| small.step(l)),
            [1, 2, 5, 5]
        );
        for odd in [0.0, 300.0, f32::NAN, f32::INFINITY, -8000.0, 1e9] {
            assert!(
                !ticks(&COCKPIT, odd).is_empty() && ticks(&COCKPIT, odd).len() < 201,
                "{odd}"
            );
        }
    }

    #[test]
    fn the_stylus_takes_the_nearest_picture_of_itself() {
        for (rail, places) in [(COCKPIT, 9), (HOOD, 9), (COCKPIT, 1)] {
            let half = 0.5 * (rail.to - rail.from) / (places.max(2) - 1) as f32;
            for i in 0..=400 {
                let x = lerp(rail.from, rail.to, i as f32 / 400.0);
                let (n, dx) = rail.place(x, places);
                assert!(n < places.max(2) && dx.abs() <= half + 1e-3, "{x}: {n} moved by {dx}");
            }
            assert_eq!((rail.place(rail.from, 9), rail.place(rail.to, 9)), ((0, 0.0), (8, 0.0)));
        }
    }

    #[test]
    fn the_line_leaves_the_stylus_and_thins_out_on_the_way_up() {
        let car = |rpm: f32| Signals {
            race_on: true,
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8439.0,
            ..Signals::default()
        };
        for rail in &VIEWS {
            let mut m = Motion::new();
            for i in 0..200 {
                m.update(&car(3000.0 + 20.0 * i as f32), &RevStages::default(), 1.0 / 60.0, false);
            }
            let mut line = Vec::new();
            rail.line(&m, 8700.0, |piece| line.push(piece));
            assert!(line.len() > 40 && line.len() <= LINE_POINTS);
            assert!((line[0].a.y - rail.y).abs() < 1e-3 && line[0].width.0 == rail.ink);
            assert!((line[0].a.x - rail.x(6980.0, 8700.0)).abs() < 0.5);
            for pair in line.windows(2) {
                assert_eq!(pair[0].b, pair[1].a);
                assert!(pair[1].b.y < pair[0].b.y && pair[1].width.1 < pair[0].width.1);
                // It fades with age; a stage's own light may only be brighter than rest's.
                assert!(pair[1].light < pair[0].light, "{pair:?}");
            }
            let end = line[line.len() - 1];
            assert!((rail.y - end.b.y) <= rail.rise + 1e-3 && end.light < 0.02);
            assert!(line[0].stage > Stage::Rest && end.stage == Stage::Rest);
        }
    }
}
