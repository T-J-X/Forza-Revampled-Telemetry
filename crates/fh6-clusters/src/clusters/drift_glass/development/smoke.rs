//! Tyre smoke: a fixed pool of puffs behind the rear tyres, with no drawing in it.
//!
//! A puff is born at a tyre, runs back along the road under the car's wake, drifts the way the
//! spinning tyre throws it, grows and thins out. At road speed the real thing would cross the
//! picture in a tenth of a second and flicker, so the wake drags it along: a puff runs back at
//! [`STREAM_MAX`] at most.
//!
//! The frame is the line of travel: x to its right, y back along it (down the screen), in car px
//! round the roof's centre.
use super::motion::{ease, PX_PER_M};
use fh6_kit::math::finite_or;

/// Puffs in the pool. More are never alive: [`RATE`] times [`LIFE_S`] is 31.
pub(super) const PUFFS: usize = 32;
/// Puffs a second, both tyres together, and how long one lives (s).
const RATE: f32 = 34.0;
const LIFE_S: f32 = 0.9;
/// The fastest a puff runs back (car px a second).
const STREAM_MAX: f32 = 260.0;
/// How fast a tyre throws it along the car's tail (car px a second) at birth; it fades out over
/// the puff's life.
const THROW: f32 = 90.0;
/// A puff's radius (car px) at birth and what it gains.
const RADIUS: [f32; 2] = [15.0, 74.0];
/// How far apart puffs of one age drift (car px): across and along.
const SPREAD: [f32; 2] = [120.0, 46.0];
/// The most one puff covers.
const COVER: f32 = 0.62;
/// Pictures of a puff in the atlas.
const CELLS: u32 = 4;

/// What the smoke reads this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Tyres {
    /// How hard the rear tyres smoke, 0 to 1.
    pub level: f32,
    /// The rear tyres' places, left and right (car px).
    pub places: [[f32; 2]; 2],
    /// The way the car's tail points (unit).
    pub tail: [f32; 2],
    /// Speed (m/s), and the bend of the path (1/m, positive to the right).
    pub speed: f32,
    pub curvature: f32,
}

/// One puff as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Puff {
    pub at: [f32; 2],
    pub radius: f32,
    /// Its own turn (radians) and its picture in the atlas.
    pub turn: f32,
    pub cell: u32,
    /// How much it covers, 0 to 1, and its age, 0 to 1.
    pub cover: f32,
    pub age: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Born {
    at: [f32; 2],
    throw: [f32; 2],
    age: f32,
    level: f32,
    /// Four numbers of its own from 0 to 1: across, along, size, turn.
    own: [f32; 4],
    cell: u32,
}

/// The smoke.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Smoke {
    puffs: [Option<Born>; PUFFS],
    /// The next slot: the oldest puff's.
    next: usize,
    due: f32,
    right: bool,
    seed: u32,
}

impl Smoke {
    /// Clear air.
    #[must_use]
    pub fn new() -> Self {
        Self {
            puffs: [None; PUFFS],
            next: 0,
            due: 0.0,
            right: false,
            seed: 0x9e37_79b9,
        }
    }

    /// Moves the smoke by one frame. `snap` (the first frame, or one after the dash was hidden)
    /// shows it as if the tyres had smoked for a while.
    pub fn update(&mut self, tyres: &Tyres, snap: bool, dt: f32) {
        if snap {
            *self = Self::new();
            if tyres.level > 0.0 {
                const STEPS: usize = 30;
                for _ in 0..STEPS {
                    self.advance(tyres, LIFE_S / STEPS as f32);
                }
            }
        } else {
            self.advance(tyres, finite_or(dt, 0.0).clamp(0.0, LIFE_S));
        }
    }

    fn advance(&mut self, tyres: &Tyres, dt: f32) {
        let speed = finite_or(tyres.speed, 0.0).max(0.0);
        let bend = finite_or(tyres.curvature, 0.0).clamp(-0.5, 0.5);
        let run = (speed * PX_PER_M).min(STREAM_MAX);
        for slot in &mut self.puffs {
            if let Some(p) = slot {
                p.travel(run, bend, dt);
                if p.age >= 1.0 {
                    *slot = None;
                }
            }
        }
        let level = finite_or(tyres.level, 0.0).clamp(0.0, 1.0);
        if level <= 0.0 {
            self.due = 0.0;
            return;
        }
        self.due += RATE * dt;
        while self.due >= 1.0 {
            self.due -= 1.0;
            let at = tyres.places[usize::from(self.right)].map(|v| finite_or(v, 0.0));
            self.right = !self.right;
            let own = [self.chance(), self.chance(), self.chance(), self.chance()];
            let mut puff = Born {
                at,
                throw: tyres.tail.map(|v| finite_or(v, 0.0).clamp(-1.0, 1.0) * THROW),
                age: 0.0,
                level,
                own,
                cell: ((self.chance() * CELLS as f32) as u32).min(CELLS - 1),
            };
            // It was due part of a frame ago.
            puff.travel(run, bend, self.due / RATE);
            self.puffs[self.next] = Some(puff);
            self.next = (self.next + 1) % PUFFS;
        }
    }

    /// A number from 0 to 1 (xorshift; the same every run).
    fn chance(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }

    /// The puffs to draw, the oldest first.
    pub fn puffs(&self) -> impl Iterator<Item = Puff> + '_ {
        (0..PUFFS)
            .filter_map(|i| self.puffs[(self.next + i) % PUFFS].as_ref())
            .map(Born::shown)
    }

    /// True while there is any.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.puffs.iter().any(Option::is_some)
    }
}

impl Born {
    fn travel(&mut self, run: f32, bend: f32, dt: f32) {
        let left = 1.0 - self.age;
        self.at[0] += self.throw[0] * left * dt;
        self.at[1] += self.throw[1] * left * dt + run * dt;
        // The frame turns with the path, so what lies behind bends to the inside.
        let (s, c) = (bend * run * dt / PX_PER_M).sin_cos();
        let [x, y] = self.at;
        self.at = [x * c + y * s, y * c - x * s];
        self.age += dt / LIFE_S;
    }

    fn shown(&self) -> Puff {
        let age = self.age.clamp(0.0, 1.0);
        let [across, along, size, turn] = self.own;
        Puff {
            at: [
                self.at[0] + (across - 0.5) * SPREAD[0] * age.powf(0.8),
                self.at[1] + (along - 0.5) * SPREAD[1] * age,
            ],
            radius: (RADIUS[0] + RADIUS[1] * age.powf(0.62)) * (0.78 + 0.5 * size),
            turn: (turn + (across - 0.5) * 0.3 * age) * core::f32::consts::TAU,
            cell: self.cell,
            cover: COVER * self.level * (1.0 - age).powf(0.85) * ease(0.0, 0.05, age + 0.02),
            age,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    fn slide(level: f32, speed: f32, curvature: f32) -> Tyres {
        Tyres {
            level,
            places: [[-20.0, 100.0], [90.0, 60.0]],
            tail: [0.6, 0.8],
            speed,
            curvature,
        }
    }

    fn run(tyres: &Tyres, seconds: f32, hz: f32) -> Smoke {
        let mut smoke = Smoke::new();
        for _ in 0..(seconds * hz).round() as usize {
            smoke.update(tyres, false, 1.0 / hz);
        }
        smoke
    }

    fn mean(smoke: &Smoke, f: impl Fn(&Puff) -> f32) -> f32 {
        let n = smoke.puffs().count().max(1) as f32;
        smoke.puffs().map(|p| f(&p)).sum::<f32>() / n
    }

    #[test]
    fn no_slip_no_smoke() {
        for hz in RATES {
            let smoke = run(&slide(0.0, 20.0, 0.0), 1.0, hz);
            assert!(!smoke.animating());
            assert_eq!(smoke.puffs().count(), 0);
        }
    }

    /// The same plume at every frame rate, and it clears within its life once the tyres grip.
    #[test]
    fn the_plume_is_the_same_at_every_frame_rate() {
        let plumes: Vec<Smoke> = RATES.iter().map(|hz| run(&slide(1.0, 20.0, 0.0), 3.0, *hz)).collect();
        for (plume, hz) in plumes.iter().zip(RATES) {
            let n = plume.puffs().count();
            assert!((29..=31).contains(&n), "{hz} Hz: {n}");
            assert!((mean(plume, |p| p.at[1]) - mean(&plumes[0], |p| p.at[1])).abs() < 12.0);
            assert!((mean(plume, |p| p.age) - 0.5).abs() < 0.03, "{hz} Hz");
            let mut plume = plume.clone();
            for _ in 0..(LIFE_S * hz).ceil() as usize + 1 {
                plume.update(&slide(0.0, 20.0, 0.0), false, 1.0 / hz);
            }
            assert!(!plume.animating(), "{hz} Hz");
        }
    }

    /// The pool is large enough: a new puff never takes the place of one that still shows, and a
    /// puff comes and goes without a jump.
    #[test]
    fn no_puff_is_cut_off() {
        for hz in RATES {
            let mut smoke = Smoke::new();
            let mut last = 0.0_f32;
            for i in 0..(4.0 * hz) as usize {
                assert!(
                    smoke.puffs[smoke.next].is_none_or(|p| p.age + 1.0 / (hz * LIFE_S) >= 1.0),
                    "{hz} Hz, frame {i}"
                );
                smoke.update(&slide(1.0, 20.0, 0.02), false, 1.0 / hz);
                let cover: f32 = smoke.puffs().map(|p| p.cover).sum();
                assert!((cover - last).abs() < 0.75, "{hz} Hz, frame {i}: {last} to {cover}");
                last = cover;
                for p in smoke.puffs() {
                    assert!((0.0..=COVER).contains(&p.cover) && p.radius < 1.3 * (RADIUS[0] + RADIUS[1]));
                    assert!(p.cell < CELLS);
                }
            }
        }
    }

    /// The plume bends to the inside of the turn, and runs back no faster than the wake lets it.
    #[test]
    fn the_plume_follows_the_path() {
        let across = |bend: f32| mean(&run(&slide(1.0, 20.0, bend), 2.0, 60.0), |p| p.at[0]);
        assert!(across(0.1) > across(0.0) + 8.0);
        assert!(across(-0.1) < across(0.0) - 8.0);
        let back = |speed: f32| mean(&run(&slide(1.0, speed, 0.0), 2.0, 60.0), |p| p.at[1]);
        assert!(back(0.0) < back(2.0) && back(2.0) < back(20.0));
        assert!((back(20.0) - back(80.0)).abs() < 1.0);
    }

    #[test]
    fn a_first_frame_shows_the_whole_plume() {
        let mut smoke = Smoke::new();
        smoke.update(&slide(0.8, 20.0, 0.0), true, 0.0);
        let n = smoke.puffs().count();
        assert!((28..=31).contains(&n), "{n}");
        smoke.update(&slide(0.0, 20.0, 0.0), true, 0.0);
        assert!(!smoke.animating());
    }

    #[test]
    fn hostile_numbers_leave_it_finite() {
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e9, -1e9];
        let mut smoke = Smoke::new();
        for (i, v) in bad.iter().cycle().take(200).enumerate() {
            let tyres = Tyres {
                level: if i % 3 == 0 { *v } else { 1.0 },
                places: [[*v, 100.0], [63.0, 82.0]],
                tail: [*v, 1.0],
                speed: *v,
                curvature: *v,
            };
            smoke.update(&tyres, i % 17 == 0, if i % 5 == 0 { *v } else { 0.016 });
            for p in smoke.puffs() {
                assert!(p.at.iter().all(|v| v.is_finite()) && p.radius.is_finite() && p.cover.is_finite());
            }
        }
    }
}
