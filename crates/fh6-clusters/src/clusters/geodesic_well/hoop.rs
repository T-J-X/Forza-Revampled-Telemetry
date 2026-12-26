//! Moves the rendered ring onto the live one.
//!
//! Blender has the ring at a few leans for each view (`asset-forge`, `geodesic_well/scene.rs`), in
//! its place with no load. Each frame takes the two nearest leans, moves both onto the rim as it
//! stands now, each by one affine map, and cross-fades them. The map is the least-squares fit of the
//! middle of the ring's glass tube, so the picture keeps to the line that the figures and the light
//! are drawn on.
//!
//! The steel clips of the scale are a picture of their own, one every ten degrees round the ring
//! alone. A car's scale puts its marks anywhere, so each mark takes the nearest clip, at most five
//! degrees away, and moves it to its place on the live ring ([`Hoop::clip`]).
//!
//! The light in the glass is a picture too. Of it the cluster shows the stretch from the near point up
//! both arms to the engine's speed, as strokes that carry the picture ([`Hoop::lit`]). It ends in half
//! a ball on the tube's axis, as light in a glass tube does.
//!
//! Pure maths: no painter, no clock, and no allocation once a [`Hoop`] is built.
use super::field::{Floor, Ring};
use fh6_kit::math::vec3;
use fh6_kit::{vec2, Affine, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Points of the ring that the map is fitted to.
const POINTS: usize = 48;
/// The middle of what is seen of the tube stands this many tube radii over the ring's plane.
const TUBE_MIDDLE: f32 = 0.7;
/// The leans that are rendered for the cockpit and the compact layout (degrees away from the
/// driver). They are `VIEWS[..].leans` of the recipe.
pub const LEANS: [f32; 4] = [-3.0, 0.0, 3.5, 7.0];
/// The leans that are rendered for the hood, whose ring leans less.
pub const LEANS_HOOD: [f32; 3] = [-2.4, 0.0, 1.2];

/// Clips on their picture: one every ten degrees, the first five degrees from the far point
/// (`CLIPS` of the recipe).
const CLIPS: usize = 36;
/// The arch of a clip, in radii of the tube: the height of its centre (the tube's own), how far its
/// outer face stands from there and half its length along the ring (`clip_mesh` of the recipe).
const ARCH_CENTRE: f32 = 1.15;
const ARCH_REACH: f32 = 1.0 + 1.5 / 7.4;
const ARCH_HALF: f32 = 1.9 / 7.4;
/// Points on each side of a clip that its map is fitted to, spread over what the eye sees of it.
const ARCH_POINTS: usize = 5;

/// Points on the middle line of the lit stretch, and on the last piece of each arm.
const BODY_POINTS: usize = 37;
/// See [`BODY_POINTS`].
const TIP_POINTS: usize = 5;
/// Half the width of the strokes that carry the light, in radii of the tube: at the tip the glass with
/// its soft edge, behind it more, because the stroke is straight from point to point and the picture
/// itself ends at the glass.
const TIP_REACH: f32 = 1.12;
/// See [`TIP_REACH`].
const BODY_REACH: f32 = 1.4;
/// The step (rad) in which the end of the body is looked for behind the tip.
const BACK_STEP: f32 = PI / 180.0;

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

/// The lit stretch of the glass on one of the pictures, in the picture's own px. Its strokes carry the
/// picture of the lit glass and lie over each other: added light would double where they meet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lit {
    /// The middle of the glass from the left arm to the right one through the near point. Not there
    /// while the light is so short that the tips are all of it.
    pub body: Option<[Vec2; BODY_POINTS]>,
    /// The body's width (px).
    pub body_width: f32,
    /// The last piece of the right arm's light and of the left one's, each with a round end.
    pub tips: [[Vec2; TIP_POINTS]; 2],
    /// The tips' width (px).
    pub tip_width: f32,
}

/// One clip of the picture, moved onto its mark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clip<'a> {
    /// The middle of the clip's steel in the picture (local px). Drawn as a line of `width` with the
    /// picture for its paint, it shows this clip and nothing of its neighbours.
    pub line: &'a [Vec2; ARCH_POINTS],
    /// See `line` (px).
    pub width: f32,
    /// Takes the picture's local px to the live ring's.
    pub map: Affine,
}

/// The points of a picture that the affine fit starts from, worked out once.
#[derive(Debug, Clone, PartialEq)]
struct Fit<const N: usize> {
    /// The points' mean.
    middle: Vec2,
    /// Each point from the mean, times the inverse of the points' scatter.
    weights: [Vec2; N],
}

/// One rendered lean.
#[derive(Debug, Clone, PartialEq)]
struct Pose {
    lean: f32,
    fit: Fit<POINTS>,
}

/// One rendered clip.
#[derive(Debug, Clone, PartialEq)]
struct Cell {
    span: [f32; 2],
    line: [Vec2; ARCH_POINTS],
    width: f32,
    fit: Fit<{ 2 * ARCH_POINTS }>,
}

/// The rendered ring of one view.
#[derive(Debug, Clone, PartialEq)]
pub struct Hoop {
    floor: Floor,
    /// The tube's radius.
    tube: f32,
    poses: Vec<Pose>,
    cells: Vec<Cell>,
}

/// The ring's point at `theta`, `out` of its circle and `above` its plane, on the screen.
fn seen(floor: &Floor, ring: &Ring, theta: f32, out: f32, above: f32) -> Vec2 {
    let p = ring.beside(theta, out, above);
    floor.project(vec2(p.x, p.z), p.y)
}

/// The tube's middle on the screen, all the way round.
fn round(floor: &Floor, ring: &Ring, tube: f32) -> [Vec2; POINTS] {
    std::array::from_fn(|i| seen(floor, ring, TAU * i as f32 / POINTS as f32, 0.0, TUBE_MIDDLE * tube))
}

/// What the eye sees of the arch of a clip at `theta`: from 0, the foot outside the ring, over the top
/// to `PI`, the foot inside it. The tube hides the rest.
fn arch_span(floor: &Floor, ring: &Ring, tube: f32, theta: f32) -> [f32; 2] {
    let foot = ring.beside(theta, 0.0, 0.0);
    let (out, up) = (ring.beside(theta, 1.0, 0.0) - foot, ring.beside(theta, 0.0, 1.0) - foot);
    let to_eye = vec3(0.0, floor.eye, 0.0) - ring.beside(theta, 0.0, ARCH_CENTRE * tube);
    let middle = to_eye.dot(up).atan2(to_eye.dot(out));
    [middle - FRAC_PI_2, middle + FRAC_PI_2].map(|end| end.clamp(0.0, PI))
}

/// The arch of a clip at `theta` on the screen, `reach` tube radii from the tube's centre and
/// `along` tube radii further round the ring, over its `span` ([`arch_span`]).
fn arch(
    floor: &Floor,
    ring: &Ring,
    tube: f32,
    theta: f32,
    reach: f32,
    along: f32,
    span: [f32; 2],
) -> [Vec2; ARCH_POINTS] {
    std::array::from_fn(|i| {
        let (sin, cos) = (span[0] + (span[1] - span[0]) * i as f32 / (ARCH_POINTS - 1) as f32).sin_cos();
        let theta = theta + along * tube / floor.sigma;
        seen(
            floor,
            ring,
            theta,
            reach * cos * tube,
            (ARCH_CENTRE + reach * sin) * tube,
        )
    })
}

/// Both outer edges of the clip at `theta` on the screen, over its `span`.
fn edges(floor: &Floor, ring: &Ring, tube: f32, theta: f32, span: [f32; 2]) -> [Vec2; 2 * ARCH_POINTS] {
    let [near, far] = [-ARCH_HALF, ARCH_HALF].map(|along| arch(floor, ring, tube, theta, ARCH_REACH, along, span));
    std::array::from_fn(|i| if i < ARCH_POINTS { near[i] } else { far[i - ARCH_POINTS] })
}

/// Where the clip `cell` of the picture stands.
fn cell_angle(cell: usize) -> f32 {
    TAU * (cell as f32 + 0.5) / CLIPS as f32 - PI
}

fn mean(points: &[Vec2]) -> Vec2 {
    points.iter().fold(Vec2::ZERO, |sum, p| sum + *p) * (1.0 / points.len().max(1) as f32)
}

impl<const N: usize> Fit<N> {
    fn new(points: &[Vec2; N]) -> Self {
        let middle = mean(points);
        let from = points.map(|p| p - middle);
        let (xx, yy, xy) = from.iter().fold((0.0, 0.0, 0.0), |(xx, yy, xy), p| {
            (xx + p.x * p.x, yy + p.y * p.y, xy + p.x * p.y)
        });
        // The ring is an ellipse and a clip has a length, so the points never lie on one line.
        let whole = (xx * yy - xy * xy).max(1.0);
        Self {
            middle,
            weights: from.map(|p| vec2(yy * p.x - xy * p.y, xx * p.y - xy * p.x) * (1.0 / whole)),
        }
    }

    /// The affine map that brings the picture's points nearest to `live`.
    fn onto(&self, live: &[Vec2; N]) -> Affine {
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

impl Hoop {
    /// The rendered ring of the view `floor` with a glass tube of `tube` units and the pictures at
    /// `leans` (degrees away from the driver, growing).
    #[must_use]
    pub fn new(floor: Floor, tube: f32, leans: &[f32]) -> Self {
        let poses = leans
            .iter()
            .map(|&lean| Pose {
                lean,
                fit: Fit::new(&round(&floor, &Ring::resting(&floor, lean), tube)),
            })
            .collect();
        let level = Ring::resting(&floor, 0.0);
        let cells = (0..CLIPS)
            .map(|cell| {
                let theta = cell_angle(cell);
                // The steel is as thick as the arch stands out from the tube, and as long as the clip.
                let steel = tube * ((ARCH_REACH - 1.0) + 2.0 * ARCH_HALF);
                let z = level.beside(theta, 0.0, 0.0).z;
                let span = arch_span(&floor, &level, tube, theta);
                Cell {
                    span,
                    line: arch(&floor, &level, tube, theta, 0.5 * (1.0 + ARCH_REACH), 0.0, span),
                    width: steel * floor.px_per_unit(z) + 2.0,
                    fit: Fit::new(&edges(&floor, &level, tube, theta, span)),
                }
            })
            .collect();
        Self {
            floor,
            tube,
            poses,
            cells,
        }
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
        let live = round(&self.floor, ring, self.tube);
        [(under, 1.0 - share), (over, share)].map(|(pose, share)| Placed {
            pose,
            share,
            map: self.poses.get(pose).map_or(Affine::IDENTITY, |p| p.fit.onto(&live)),
        })
    }

    /// The glass on the picture `pose`, lit from the near point up both arms to `end` (0 to `PI`, the
    /// far point). `None` when nothing is lit.
    #[must_use]
    pub fn lit(&self, pose: usize, end: f32) -> Option<Lit> {
        let ring = Ring::resting(&self.floor, self.poses.get(pose)?.lean);
        if end.is_nan() || end <= 0.0 {
            return None;
        }
        let axis = |theta: f32| seen(&self.floor, &ring, theta, 0.0, ARCH_CENTRE * self.tube);
        let size = |theta: f32| self.tube * self.floor.px_per_unit(ring.beside(theta, 0.0, 0.0).z);
        // The tip is a ball that touches the reading with its front.
        let tip = (end.min(PI) - TIP_REACH * self.tube / self.floor.sigma).max(0.0);
        let half = BODY_REACH * size(0.0);
        // The body's own round end is wider than the tip: it has to stay behind the tip's middle.
        let to = axis(tip);
        let mut back = tip;
        while back > 0.0 && (axis(back) - to).length() < half {
            back -= BACK_STEP;
        }
        let from = back.max(0.0);
        let arm = |side: f32| {
            std::array::from_fn(|i| axis(side * (from + (tip - from) * i as f32 / (TIP_POINTS - 1) as f32)))
        };
        Some(Lit {
            body: (back > 0.0)
                .then(|| std::array::from_fn(|i| axis(from * (2.0 * i as f32 / (BODY_POINTS - 1) as f32 - 1.0)))),
            body_width: 2.0 * half,
            tips: [arm(1.0), arm(-1.0)],
            tip_width: 2.0 * TIP_REACH * size(tip),
        })
    }

    /// The clip for the mark at `theta` (-`PI` to `PI`, 0 nearest the driver), on the live ring.
    #[must_use]
    pub fn clip(&self, ring: &Ring, theta: f32) -> Option<Clip<'_>> {
        let round = (theta + PI).rem_euclid(TAU) / TAU;
        let cell = self.cells.get((round * CLIPS as f32) as usize % CLIPS)?;
        Some(Clip {
            line: &cell.line,
            width: cell.width,
            map: cell.fit.onto(&edges(&self.floor, ring, self.tube, theta, cell.span)),
        })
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
    fn off_the_line(floor: &Floor, ring: &Ring, tube: f32, theta: f32, q: Vec2) -> f32 {
        let at = |i: i32| seen(floor, ring, theta + i as f32 * 0.004, 0.0, TUBE_MIDDLE * tube);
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
                let live = round(&floor, &ring, tube);
                for placed in hoop.place(&ring).iter().filter(|p| p.share > 0.0) {
                    let still = round(&floor, &Ring::resting(&floor, leans[placed.pose]), tube);
                    for (i, (from, to)) in still.iter().zip(&live).enumerate() {
                        let theta = std::f32::consts::TAU * i as f32 / POINTS as f32;
                        let q = placed.map.apply(*from);
                        line = line.max(off_the_line(&floor, &ring, tube, theta, q));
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

    #[test]
    fn every_mark_has_a_clip_that_fits_the_live_tube() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            let level = Ring::resting(&floor, 0.0);
            let mut worst = (0.0_f32, 0.0_f32);
            for load in loads() {
                let ring = Well::under(&floor, load).rim();
                // Marks 3 degrees apart on both arms, up to 8 degrees from the lens.
                for mark in -57..=57 {
                    let theta = (3.0 * mark as f32).to_radians();
                    let clip = hoop
                        .clip(&ring, theta)
                        .unwrap_or_else(|| panic!("{name}: no clip at {theta}"));
                    let cell = hoop.cells.iter().position(|c| std::ptr::eq(&c.line, clip.line));
                    let cell = cell.unwrap_or_else(|| panic!("{name}: a clip of no cell"));
                    let (from, span) = (cell_angle(cell), hoop.cells[cell].span);
                    assert!(
                        (from - theta).abs() < 5.01_f32.to_radians(),
                        "{name}: {from} for {theta}"
                    );
                    let still = edges(&floor, &level, tube, from, span);
                    let live = edges(&floor, &ring, tube, theta, span);
                    for (p, q) in still.iter().zip(&live) {
                        let off = (clip.map.apply(*p) - *q).length();
                        if off > worst.0 {
                            worst = (off, theta);
                        }
                    }
                }
            }
            // The corners of a clip, up to 3 g: a pixel on a ring that moves is not seen.
            assert!(worst.0 < 1.0, "{name}: a clip is {} px off at {} rad", worst.0, worst.1);
        }
    }

    #[test]
    fn at_its_own_place_a_clip_stands_untouched() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            let ring = Ring::resting(&floor, 0.0);
            for cell in 0..CLIPS {
                let clip = hoop
                    .clip(&ring, cell_angle(cell))
                    .unwrap_or_else(|| panic!("{name}: no clip {cell}"));
                for p in clip.line {
                    let q = clip.map.apply(*p);
                    assert!(
                        (q - *p).length() < 0.02,
                        "{name}: clip {cell} moves from {p:?} to {q:?}"
                    );
                }
            }
        }
    }

    /// How far `q` is from the line through `points` (px).
    fn off(points: &[Vec2], q: Vec2) -> f32 {
        points
            .windows(2)
            .map(|w| {
                let (way, to) = (w[1] - w[0], q - w[0]);
                let along = (to.dot(way) / way.dot(way).max(1e-9)).clamp(0.0, 1.0);
                (to - way * along).length()
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// How far `q` is outside the light (px; negative: inside).
    fn outside(lit: &Lit, q: Vec2) -> f32 {
        let tips = lit.tips.iter().map(|t| off(t, q) - 0.5 * lit.tip_width);
        let body = lit.body.iter().map(|b| off(b, q) - 0.5 * lit.body_width);
        tips.chain(body).fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn the_light_fills_the_glass_up_to_the_reading_and_ends_in_a_round_tip() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            for (pose, lean) in leans.iter().enumerate() {
                let ring = Ring::resting(&floor, *lean);
                let axis = |theta: f32| seen(&floor, &ring, theta, 0.0, ARCH_CENTRE * tube);
                for end in (1..=72).map(|i| (2.5 * i as f32).to_radians()) {
                    let lit = hoop.lit(pose, end).unwrap_or_else(|| panic!("{name}: dark at {end}"));
                    let tip = (end - TIP_REACH * tube / floor.sigma).max(0.0);
                    for side in [1.0, -1.0] {
                        for degree in 0..=180 {
                            let theta = (degree as f32).to_radians();
                            let (p, next) = (axis(side * theta), axis(side * (theta + 0.002)));
                            let way = (next - p) * (1.0 / (next - p).length());
                            let glass =
                                vec2(-way.y, way.x) * (tube * floor.px_per_unit(ring.beside(theta, 0.0, 0.0).z));
                            if theta <= tip {
                                let gap = [-1.0, 0.0, 1.0].map(|k| outside(&lit, p + glass * k));
                                let gap = gap.into_iter().fold(f32::MIN, f32::max);
                                assert!(gap < 0.0, "{name} {lean}: dark glass at {degree} of {end}: {gap} px");
                            } else if outside(&lit, p) < -0.3 {
                                // Past the tip only its own round front is lit.
                                let front = (p - axis(side * tip)).length();
                                assert!(
                                    front < 0.5 * lit.tip_width,
                                    "{name} {lean}: light at {degree}, {front} px past {end}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn both_arms_are_lit_alike_and_a_dark_ring_has_no_light() {
        for (name, floor, tube, leans) in views() {
            let hoop = Hoop::new(floor, tube, leans);
            for pose in 0..leans.len() {
                for end in [0.05, 0.6, 1.57, 2.4, PI] {
                    let lit = hoop.lit(pose, end).unwrap_or_else(|| panic!("{name}: dark at {end}"));
                    for (right, left) in lit.tips[0].iter().zip(&lit.tips[1]) {
                        assert!(
                            (right.x + left.x).abs() < 0.01 && (right.y - left.y).abs() < 0.01,
                            "{name}"
                        );
                    }
                }
                for end in [0.0, -1.0, f32::NAN] {
                    assert_eq!(hoop.lit(pose, end), None, "{name}: {end}");
                }
            }
            assert_eq!(hoop.lit(leans.len(), 1.0), None, "{name}: a picture that is not there");
        }
    }
}
