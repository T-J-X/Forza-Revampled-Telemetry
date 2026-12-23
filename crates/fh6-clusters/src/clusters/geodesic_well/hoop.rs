//! Moves the rendered ring onto the live one.
//!
//! Blender has the ring at a few leans for each view (`asset-forge`, `geodesic_well/scene.rs`), in
//! its place with no load. Each frame takes the two nearest leans, moves both onto the rim as it
//! stands now, each by one affine map, and cross-fades them. The map is the least-squares fit of the
//! middle of the ring's glass tube, so the picture keeps to the line that the figures and the light
//! are drawn on.
//!
//! Pure maths: no painter, no clock, and no allocation once a [`Hoop`] is built.
use super::field::{Floor, Ring};
use fh6_kit::{vec2, Affine, Vec2};

/// Points of the ring that the map is fitted to.
const POINTS: usize = 48;
/// The middle of what is seen of the tube stands this many tube radii over the ring's plane.
const TUBE_MIDDLE: f32 = 0.7;
/// The leans that are rendered for the cockpit and the compact layout (degrees away from the
/// driver). They are `VIEWS[..].leans` of the recipe.
pub const LEANS: [f32; 4] = [-3.0, 0.0, 3.5, 7.0];
/// The leans that are rendered for the hood, whose ring leans less.
pub const LEANS_HOOD: [f32; 3] = [-2.4, 0.0, 1.2];

/// One of the ring's pictures, moved onto the live ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    /// Which of the view's leans.
    pub pose: usize,
    /// Its share of the cross-fade; the two shares of a frame add up to 1.
    pub share: f32,
    /// Takes the picture's local px to the live ring's.
    pub map: Affine,
}

/// What the fit needs of one rendered lean, worked out once.
#[derive(Debug, Clone, PartialEq)]
struct Pose {
    lean: f32,
    /// The mean of the tube's points in the picture.
    middle: Vec2,
    /// Each point from the mean, times the inverse of the points' scatter.
    weights: [Vec2; POINTS],
}

/// The rendered ring of one view.
#[derive(Debug, Clone, PartialEq)]
pub struct Hoop {
    floor: Floor,
    /// The height of the tube's middle over the ring's plane.
    above: f32,
    poses: Vec<Pose>,
}

/// The tube's middle on the screen, all the way round.
fn round(floor: &Floor, ring: &Ring, above: f32) -> [Vec2; POINTS] {
    std::array::from_fn(|i| {
        let p = ring.beside(std::f32::consts::TAU * i as f32 / POINTS as f32, 0.0, above);
        floor.project(vec2(p.x, p.z), p.y)
    })
}

fn mean(points: &[Vec2; POINTS]) -> Vec2 {
    points.iter().fold(Vec2::ZERO, |sum, p| sum + *p) * (1.0 / POINTS as f32)
}

impl Hoop {
    /// The rendered ring of the view `floor` with a glass tube of `tube` units and the pictures at
    /// `leans` (degrees away from the driver, growing).
    #[must_use]
    pub fn new(floor: Floor, tube: f32, leans: &[f32]) -> Self {
        let above = TUBE_MIDDLE * tube;
        let poses = leans
            .iter()
            .map(|&lean| {
                let points = round(&floor, &Ring::resting(&floor, lean), above);
                let middle = mean(&points);
                let from = points.map(|p| p - middle);
                let (xx, yy, xy) = from.iter().fold((0.0, 0.0, 0.0), |(xx, yy, xy), p| {
                    (xx + p.x * p.x, yy + p.y * p.y, xy + p.x * p.y)
                });
                // A ring seen from above its plane is an ellipse, so the scatter is never flat.
                let whole = (xx * yy - xy * xy).max(1.0);
                Pose {
                    lean,
                    middle,
                    weights: from.map(|p| vec2(yy * p.x - xy * p.y, xx * p.y - xy * p.x) * (1.0 / whole)),
                }
            })
            .collect();
        Self { floor, above, poses }
    }

    /// The two pictures nearest to the lean of `ring`, each on its place. Past the last lean both
    /// places hold the last picture, with nothing of the second.
    #[must_use]
    pub fn place(&self, ring: &Ring) -> [Placed; 2] {
        let lean = ring.lean_ahead();
        let last = self.poses.len().saturating_sub(1);
        let over = self.poses.partition_point(|p| p.lean <= lean).min(last);
        let under = over.saturating_sub(1);
        let share = match (self.poses.get(under), self.poses.get(over)) {
            (Some(a), Some(b)) if b.lean > a.lean => ((lean - a.lean) / (b.lean - a.lean)).clamp(0.0, 1.0),
            _ => 0.0,
        };
        let live = round(&self.floor, ring, self.above);
        [(under, 1.0 - share), (over, share)].map(|(pose, share)| Placed {
            pose,
            share,
            map: self.poses.get(pose).map_or(Affine::IDENTITY, |p| p.onto(&live)),
        })
    }
}

impl Pose {
    /// The affine map that brings the picture's tube nearest to `live`.
    fn onto(&self, live: &[Vec2; POINTS]) -> Affine {
        let to = mean(live);
        let (mut across, mut down) = (Vec2::ZERO, Vec2::ZERO);
        for (q, w) in live.iter().zip(&self.weights) {
            let q = *q - to;
            across += *w * q.x;
            down += *w * q.y;
        }
        Affine {
            m: [
                across.x,
                down.x,
                across.y,
                down.y,
                to.x - across.dot(self.middle),
                to.y - down.dot(self.middle),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::geodesic_well::field::Well;

    /// Every view's floor, tube and leans.
    fn views() -> [(&'static str, Floor, f32, &'static [f32]); 3] {
        [
            ("cockpit", Floor::COCKPIT, 7.4, &LEANS),
            ("hood", Floor::HOOD, 8.8, &LEANS_HOOD),
            ("compact", Floor::COMPACT, 9.0, &LEANS),
        ]
    }

    /// Every load up to 3 g, in 24 directions.
    fn loads() -> impl Iterator<Item = Vec2> {
        (0..=12).flat_map(|g| {
            (0..24).map(move |turn| {
                let (sin, cos) = (std::f32::consts::TAU * turn as f32 / 24.0).sin_cos();
                vec2(sin, cos) * (g as f32 / 4.0)
            })
        })
    }

    #[test]
    fn at_rest_the_level_picture_stands_untouched() {
        for (name, floor, tube, leans) in views() {
            let placed = Hoop::new(floor, tube, leans).place(&Well::under(&floor, Vec2::ZERO).rim());
            let level = placed.iter().find(|p| p.share > 0.99);
            let level = level.unwrap_or_else(|| panic!("{name}: no picture has the whole share: {placed:?}"));
            assert_eq!(leans[level.pose], 0.0, "{name}");
            for (got, want) in level.map.m.iter().zip(Affine::IDENTITY.m) {
                assert!((got - want).abs() < 2e-3, "{name}: {:?}", level.map);
            }
        }
    }

    /// How far `q` is from the live tube's middle line near the angle `theta` (px).
    fn off_the_line(floor: &Floor, ring: &Ring, above: f32, theta: f32, q: Vec2) -> f32 {
        let at = |i: i32| {
            let p = ring.beside(theta + i as f32 * 0.004, 0.0, above);
            floor.project(vec2(p.x, p.z), p.y)
        };
        (-12..12)
            .map(|i| {
                let (a, b) = (at(i), at(i + 1));
                let (way, to) = (b - a, q - a);
                let along = (to.dot(way) / way.dot(way).max(1e-9)).clamp(0.0, 1.0);
                (to - way * along).length()
            })
            .fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn the_picture_keeps_to_the_live_ring_under_every_load() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            let (mut line, mut along) = (0.0_f32, 0.0_f32);
            for load in loads() {
                let ring = Well::under(&floor, load).rim();
                let live = round(&floor, &ring, hoop.above);
                for placed in hoop.place(&ring).iter().filter(|p| p.share > 0.0) {
                    let still = round(&floor, &Ring::resting(&floor, leans[placed.pose]), hoop.above);
                    for (i, (from, to)) in still.iter().zip(&live).enumerate() {
                        let theta = std::f32::consts::TAU * i as f32 / POINTS as f32;
                        let q = placed.map.apply(*from);
                        line = line.max(off_the_line(&floor, &ring, hoop.above, theta, q));
                        along = along.max((q - *to).length());
                    }
                }
            }
            assert!(line < 0.7, "{name}: {line} px off its line");
            // The light and the clips are laid on the picture, so a slide along the ring moves them together.
            assert!(along < 3.0, "{name}: {along} px along the ring");
        }
    }

    #[test]
    fn the_shares_add_up_and_move_without_a_step() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            // From 2 g of power to 3 g of braking in steps of 0.01 g: how much of each picture shows.
            let mut before: Option<Vec<f32>> = None;
            for step in -200..=300 {
                let ring = Well::under(&floor, vec2(0.0, step as f32 / 100.0)).rim();
                let mut now = vec![0.0; leans.len()];
                for placed in hoop.place(&ring) {
                    assert!((0.0..=1.0).contains(&placed.share), "{name}: {placed:?}");
                    now[placed.pose] += placed.share;
                }
                assert!((now.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{name}: {now:?}");
                if let Some(before) = &before {
                    let jump = before.iter().zip(&now).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                    assert!(jump < 0.06, "{name}: a picture's share jumps by {jump} at {step}");
                }
                before = Some(now);
            }
        }
    }

    #[test]
    fn the_tube_keeps_its_height_within_a_sixth() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            // The band from the tube's foot to its top at the ring's near point, in px.
            let band = |ring: &Ring, map: &Affine| {
                let [low, high] = [0.0, 2.0 * tube].map(|above| {
                    let p = ring.beside(0.0, 0.0, above);
                    map.apply(floor.project(vec2(p.x, p.z), p.y)).y
                });
                (high - low).abs()
            };
            for load in loads() {
                let ring = Well::under(&floor, load).rim();
                let live = band(&ring, &Affine::IDENTITY);
                let shown: f32 = hoop
                    .place(&ring)
                    .iter()
                    .map(|p| p.share * band(&Ring::resting(&floor, leans[p.pose]), &p.map))
                    .sum();
                let off = (shown / live - 1.0).abs();
                assert!(
                    off < 1.0 / 6.0,
                    "{name}: the band is {shown} px, not {live}, at {load:?}"
                );
            }
        }
    }
}
