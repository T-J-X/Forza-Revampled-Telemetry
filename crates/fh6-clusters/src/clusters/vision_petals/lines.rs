//! The 1000 rpm rings as they are seen through the petals, worked out on the CPU.
//!
//! A glass layer bends what lies under it by adding, for every piece, the light that piece shows
//! less the light already there (`docs/specs/optics.md` §8). Where pieces of one layer overlap,
//! that is right for light that changes slowly, such as the pool. A line two pixels wide is
//! taken away once per petal and given back a few pixels off, so it turns black. The rings are
//! therefore left out of the layer's backdrop: they are bent here and drawn as light.
//!
//! Each ring is bent once, by the petal on top ([`above`]), and dimmed by every petal over it.
//! Content at the distance `s` from a petal's middle shows at the distance `ρ(s)`, the inverse of
//! `s = ρ − |Δ(ρ)|` with `Δ` the offset of [`view_through`]. Near the rim `s` stops growing, so
//! what lies further out does not show: a ring breaks at the edge of every petal that bends it.
use super::MAX_PETALS;
use fh6_kit::optics::{normal_reflectance, transmittance, view_through, Profile};
use fh6_kit::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

/// Steps of a lens's table, and the steps across a petal it is made from.
const STEPS: usize = 96;
const TRACES: usize = 256;
/// Where a petal's view ends under its rim: there the content still moves this much per pixel on
/// the screen. Further out it is stretched without limit, then mirrored.
const MIN_RATE: f32 = 0.3;
/// Most of a bent ring drawn as one circular arc (radians round the ring's centre).
const ARC: f32 = 0.2;
/// Largest radius of such an arc (px): a flatter piece is within 0.1 px of it.
const FLAT_RADIUS: f32 = 3000.0;
/// The most a petal widens a ring's line: the board's lines keep an even width.
const MAX_WIDEN: f32 = 1.5;
/// Over how many pixels round a lower petal's outline its dimming comes in.
const DIM_SOFT: f32 = 24.0;

/// Where a petal shows content that lies at one distance from its middle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Place {
    /// The distance from the middle at which it shows (px).
    seen: f32,
    /// How many times further apart it shows things there, going outwards.
    stretch: f32,
    /// The light that passes: both faces of the petal and the glass between them.
    pass: f32,
}

/// One petal as a lens over the plane below it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Lens {
    /// Radius of the outline.
    radius: f32,
    /// Distance from the middle of the furthest content it shows.
    reach: f32,
    profile: Profile,
    eta: f32,
    sigma: f32,
    /// By the content's distance from the middle, from 0 to `reach`.
    table: [Place; STEPS + 1],
}

impl Lens {
    /// The lens of a round petal of `radius` with this cross-section, index and absorption (per px).
    pub(super) fn new(radius: f32, profile: Profile, eta: f32, sigma: f32) -> Self {
        let radius = radius.max(1.0);
        let step = radius / TRACES as f32;
        let underside = 1.0 - normal_reflectance(eta);
        // The sight lines from the middle to the rim: where each lands, and the light it brings.
        let trace = |i: usize| {
            let seen = i as f32 * step;
            let sight = view_through(&profile, radius - seen, vec2(1.0, 0.0), eta);
            let pass = underside * (1.0 - sight.reflectance) * transmittance(sigma, sight.path);
            (seen + sight.offset.x, pass)
        };
        let mut lands = [(0.0_f32, 0.0_f32); TRACES + 1];
        let mut last = 0;
        for i in 0..=TRACES {
            lands[i] = trace(i);
            if i > 0 {
                if lands[i].0 - lands[i - 1].0 < MIN_RATE * step {
                    break;
                }
                last = i;
            }
        }
        let reach = lands[last].0.max(1e-3);
        // The same the other way round, in even steps of the content's distance.
        let mut table = [Place::default(); STEPS + 1];
        let mut i = 0;
        for (k, place) in table.iter_mut().enumerate() {
            let at = reach * k as f32 / STEPS as f32;
            while i + 2 <= last && lands[i + 1].0 < at {
                i += 1;
            }
            let ((a, pass_a), (b, pass_b)) = (lands[i], lands[i + 1]);
            let rate = (b - a).max(MIN_RATE * step);
            let t = ((at - a) / rate).clamp(0.0, 1.0);
            *place = Place {
                seen: (i as f32 + t) * step,
                stretch: step / rate,
                pass: pass_a + (pass_b - pass_a) * t,
            };
        }
        Self {
            radius,
            reach,
            profile,
            eta,
            sigma,
            table,
        }
    }

    /// Takes a new cross-section or glass; does nothing when they are the ones it has.
    pub(super) fn follow(&mut self, profile: Profile, eta: f32, sigma: f32) {
        if self.profile != profile || self.eta != eta || self.sigma != sigma {
            *self = Self::new(self.radius, profile, eta, sigma);
        }
    }

    /// Where content at `distance` from the middle shows. Past `reach` it goes on evenly, so
    /// that an end may be sought there.
    fn show(&self, distance: f32) -> Place {
        let at = (distance / self.reach).clamp(0.0, 1.0) * STEPS as f32;
        let i = (at as usize).min(STEPS - 1);
        let (a, b, t) = (self.table[i], self.table[i + 1], at - i as f32);
        Place {
            seen: a.seen + (b.seen - a.seen) * t + (distance - self.reach).max(0.0),
            stretch: a.stretch + (b.stretch - a.stretch) * t,
            pass: a.pass + (b.pass - a.pass) * t,
        }
    }
}

/// True if petal `i` lies above petal `j`: even petals lie nearer than odd ones (they shear less
/// under lateral G), and of two at one depth the lower number is on top. A petal that unfolds
/// from petal 0 therefore starts hidden under it.
pub(super) fn above(i: usize, j: usize) -> bool {
    (i % 2, i) < (j % 2, j)
}

/// One piece of a ring as it is seen: a circular arc, to be drawn as light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stretch {
    pub center: Vec2,
    pub radius: f32,
    /// First end and length (radians, clockwise on the screen).
    pub start: f32,
    pub sweep: f32,
    /// How much wider the petal shows the line here.
    pub widen: f32,
    /// The share of its light that passes the petals over it.
    pub pass: f32,
}

/// One petal over a ring.
#[derive(Debug, Clone, Copy, Default)]
struct Petal {
    /// Its middle, from the ring's centre.
    at: Vec2,
    /// The direction of its middle.
    angle: f32,
    /// Half the angle of the ring that lies under its outline.
    over: f32,
    /// Half the angle of the ring that it shows.
    shows: f32,
}

/// Half the angle, seen from the centre of a circle of radius `a`, of its part within `r` of a
/// point `d` away from that centre.
fn half_angle(a: f32, d: f32, r: f32) -> f32 {
    let cos = (a * a + d * d - r * r) / (2.0 * a * d.max(1e-3));
    cos.clamp(-1.0, 1.0).acos()
}

/// Calls `f` with every part of `from..to` that none of `taken` covers.
fn free(from: f32, to: f32, taken: &mut [(f32, f32)], mut f: impl FnMut(f32, f32)) {
    taken.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut at = from;
    for &(left, right) in taken.iter() {
        if left.min(to) > at {
            f(at, left.min(to));
        }
        at = at.max(right);
    }
    if to > at {
        f(at, to);
    }
}

/// A ring round `center` under a flower.
struct Ring<'a> {
    lens: &'a Lens,
    center: Vec2,
    radius: f32,
    petals: &'a [Petal],
}

impl Ring<'_> {
    /// Where petal `j` shows the ring's point in direction `angle`, from the ring's centre.
    fn through(&self, j: usize, angle: f32) -> (Vec2, Place) {
        let from_middle = Vec2::from_angle(angle) * self.radius - self.petals[j].at;
        let distance = from_middle.length().max(1e-3);
        let place = self.lens.show(distance);
        let seen = self.petals[j].at + from_middle * (place.seen / distance);
        (
            seen,
            Place {
                stretch: place.stretch * place.seen / distance,
                ..place
            },
        )
    }

    /// The direction at which the ring, seen through petal `j`, meets the outline of petal `i`,
    /// near `guess`: `side` is −1 where it goes in and 1 where it comes out.
    fn meets(&self, j: usize, i: usize, guess: f32, side: f32) -> f32 {
        let p = &self.petals[i];
        let slope = (p.at.length() * p.over.sin() / self.lens.radius).max(0.3) * self.radius;
        (0..3).fold(guess, |angle, _| {
            let out = (self.through(j, angle).0 - p.at).length() - self.lens.radius;
            angle - side * out / slope
        })
    }

    /// The share of light the petals under petal `j` pass at `p`, each coming in softly round
    /// its outline.
    fn dimmed_below(&self, j: usize, p: Vec2) -> f32 {
        let middle = self.lens.table[0].pass;
        self.petals.iter().enumerate().fold(1.0, |pass, (i, petal)| {
            if i == j || above(i, j) {
                return pass;
            }
            let inside = (self.lens.radius - (p - petal.at).length()) / DIM_SOFT + 0.5;
            pass * (1.0 + (middle - 1.0) * inside.clamp(0.0, 1.0))
        })
    }

    /// Draws the part of the ring from `from` to `to` as petal `j` shows it: arcs, each through
    /// three points of the curve.
    fn draw_through(&self, j: usize, from: f32, to: f32, draw: &mut impl FnMut(Stretch)) {
        let count = ((to - from) / ARC).ceil().clamp(1.0, 32.0);
        let step = (to - from) / count;
        let mut a = self.through(j, from).0;
        for k in 0..count as usize {
            let start = from + step * k as f32;
            let (mid, place) = self.through(j, start + 0.5 * step);
            let b = self.through(j, start + step).0;
            let (middle, radius, first, sweep) = arc_through(a, mid, b);
            // The petal stretches the ring's surroundings by `stretch` in area; what the line
            // does not take up in length it takes up in width.
            let widen = place.stretch * self.radius * step / (radius * sweep).max(1e-3);
            draw(Stretch {
                center: self.center + middle,
                radius,
                start: first,
                sweep,
                widen: widen.clamp(1.0, MAX_WIDEN),
                pass: place.pass * self.dimmed_below(j, mid),
            });
            a = b;
        }
    }
}

/// The arc from `a` through `b` to `c`: its centre, radius, first end and sweep (clockwise on the
/// screen, whichever way the points run). Nearly straight points give a flat arc.
fn arc_through(a: Vec2, b: Vec2, c: Vec2) -> (Vec2, f32, f32, f32) {
    let chord = c - a;
    let length = chord.length().max(1e-4);
    let normal = chord.perp() * (1.0 / length);
    // The middle point: along the chord, and its height over it. On the circle
    // x (length − x) = h (h + 2 k), with the centre k beyond the chord.
    let (x, h) = ((b - a).dot(chord) / length, (b - a).dot(normal));
    let k = if h.abs() < 1e-5 {
        FLAT_RADIUS
    } else {
        ((x * (length - x) - h * h) / (2.0 * h.abs())).clamp(-FLAT_RADIUS, FLAT_RADIUS)
    };
    let center = a + chord * 0.5 - normal * if h < 0.0 { -k } else { k };
    let (from, to) = (a - center, c - center);
    // The short way round is the arc's way: no piece reaches half a turn.
    let sweep = from.cross(to).atan2(from.dot(to));
    let start = if sweep < 0.0 { to } else { from };
    (center, from.length(), start.angle(), sweep.abs())
}

/// Draws a ring of `radius` round `center`, outside the closed flower, as it is seen past and
/// through the petals at `petals`: where no petal covers it the ring itself, elsewhere bent by
/// the petal on top. Calls `draw` for each piece; the pieces never overlap.
pub(super) fn ring_through(lens: &Lens, petals: &[Vec2], center: Vec2, radius: f32, mut draw: impl FnMut(Stretch)) {
    if !radius.is_finite() || radius <= lens.radius {
        return;
    }
    let center = center.sanitized();
    let mut over = [Petal::default(); MAX_PETALS];
    let n = petals.len().min(MAX_PETALS);
    for (petal, c) in over.iter_mut().zip(petals) {
        let at = c.sanitized() - center;
        let d = at.length();
        *petal = Petal {
            at,
            angle: at.angle(),
            over: half_angle(radius, d, lens.radius),
            shows: half_angle(radius, d, lens.reach),
        };
    }
    let ring = Ring {
        lens,
        center,
        radius,
        petals: &over[..n],
    };
    let mut plain = |start: f32, sweep: f32| {
        draw(Stretch {
            center,
            radius,
            start,
            sweep,
            widen: 1.0,
            pass: 1.0,
        });
    };
    // Past the petals: the ring itself, from the end of one petal's part once round to its start.
    let Some(first) = ring.petals.iter().find(|p| p.over > 0.0) else {
        plain(0.0, TAU);
        return;
    };
    let mut taken = [(0.0_f32, 0.0_f32); 2 * MAX_PETALS];
    for (k, p) in ring.petals.iter().enumerate() {
        let angle = first.angle + (p.angle - first.angle).rem_euclid(TAU);
        taken[2 * k] = (angle - p.over, angle + p.over);
        taken[2 * k + 1] = (angle - p.over - TAU, angle + p.over - TAU);
    }
    free(
        first.angle + first.over,
        first.angle - first.over + TAU,
        &mut taken[..2 * n],
        |from, to| plain(from, to - from),
    );
    // Through each petal: what it shows of the ring, less what the petals above it cover.
    for (j, p) in ring.petals.iter().enumerate() {
        if p.shows <= 0.0 {
            continue;
        }
        let mut count = 0;
        for (i, q) in ring.petals.iter().enumerate() {
            let way = (q.angle - p.angle + PI).rem_euclid(TAU) - PI;
            if above(i, j) && way.abs() < p.shows + q.over + ARC {
                let angle = p.angle + way;
                taken[count] = (
                    ring.meets(j, i, angle - q.over, -1.0),
                    ring.meets(j, i, angle + q.over, 1.0),
                );
                count += 1;
            }
        }
        free(p.angle - p.shows, p.angle + p.shows, &mut taken[..count], |from, to| {
            ring.draw_through(j, from, to, &mut draw);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::optics::Dispersion;

    const R: f32 = 110.0;
    const CENTER: Vec2 = vec2(0.0, -10.0);
    /// The rings of a car that shifts at 8,439 rpm: one per 1000 rpm.
    const RINGS: [f32; 8] = [112.9, 127.3, 141.7, 156.1, 170.5, 184.9, 199.3, 213.7];

    fn profile(grown: f32) -> Profile {
        Profile {
            thickness: 28.0 * grown,
            bevel: R,
            base: 10.0 * grown,
            exponent: 2.0,
        }
    }

    fn lens(grown: f32) -> Lens {
        Lens::new(R, profile(grown), Dispersion::SAPPHIRE.primaries()[1], 0.0005)
    }

    /// `n` petals open by the share `f` of R, the far ones sheared by `shear` px.
    fn flower(n: usize, f: f32, shear: f32) -> Vec<Vec2> {
        let pitch = TAU / n as f32;
        (0..n)
            .map(|i| {
                let angle = -PI * 0.5 - pitch * (i as f32 + f);
                let far = if i % 2 == 0 { 0.5 } else { 1.0 };
                Vec2::polar(CENTER, R * f, angle) + vec2(shear * far, 0.0)
            })
            .collect()
    }

    fn pieces(lens: &Lens, petals: &[Vec2], radius: f32) -> Vec<Stretch> {
        let mut out = Vec::new();
        ring_through(lens, petals, CENTER, radius, |s| out.push(s));
        out
    }

    /// The petal on top at `p`, if any covers it.
    fn on_top(petals: &[Vec2], p: Vec2) -> Option<usize> {
        (0..petals.len())
            .filter(|&i| (p - petals[i]).length() < R)
            .reduce(|top, i| if above(i, top) { i } else { top })
    }

    /// Every flower the tests look at: petals, opening and shear.
    fn cases() -> impl Iterator<Item = (usize, f32, f32)> {
        [1, 2, 3, 4, 5, 6, 8, 10]
            .into_iter()
            .flat_map(|n| [0.0, 0.07, 0.3, 0.55, 0.8, 1.0].map(move |f| (n, f)))
            .flat_map(|(n, f)| [0.0, -5.0].map(move |shear| (n, f, shear)))
    }

    #[test]
    fn every_piece_lies_where_the_top_petal_shows_the_ring() {
        let lens = lens(1.0);
        for (n, f, shear) in cases() {
            let petals = flower(n, f, shear);
            for ring in RINGS {
                for s in pieces(&lens, &petals, ring) {
                    for t in [0.02, 0.25, 0.5, 0.75, 0.98] {
                        let seen = Vec2::polar(s.center, s.radius, s.start + s.sweep * t);
                        // The sight line of the glass itself, not the lens's table.
                        let source = on_top(&petals, seen).map_or(seen, |top| {
                            let from_middle = seen - petals[top];
                            let d = from_middle.length().max(1e-3);
                            let sight = view_through(&lens.profile, R - d, from_middle * (1.0 / d), lens.eta);
                            seen + sight.offset
                        });
                        let off = (source - CENTER).length() - ring;
                        assert!(
                            off.abs() < 0.6,
                            "n {n} f {f} shear {shear} ring {ring}: {off} px at {seen:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_ring_no_petal_covers_is_one_plain_circle() {
        let all = pieces(&lens(1.0), &flower(5, 0.3, 0.0), 184.9);
        let whole = Stretch {
            center: CENTER,
            radius: 184.9,
            start: 0.0,
            sweep: TAU,
            widen: 1.0,
            pass: 1.0,
        };
        assert_eq!(all, [whole]);
        // The closed flower, and a ring inside a petal's own size.
        assert_eq!(pieces(&lens(1.0), &flower(4, 0.0, 0.0), 112.9).len(), 1);
        assert!(pieces(&lens(1.0), &flower(4, 0.0, 0.0), R).is_empty());
    }

    #[test]
    fn a_ring_breaks_only_at_the_petals_edges_and_never_doubles() {
        let lens = lens(1.0);
        for (n, f, shear) in cases() {
            let petals = flower(n, f, shear);
            for ring in RINGS {
                // The directions the pieces cover, from the ring's centre.
                let mut spans: Vec<(f32, f32)> = pieces(&lens, &petals, ring)
                    .iter()
                    .map(|s| {
                        let way = |a: f32| (Vec2::polar(s.center, s.radius, a) - CENTER).angle();
                        let [a, mid, b] = [0.0, 0.5, 1.0].map(|t| way(s.start + s.sweep * t));
                        // A hollow piece runs the other way round, about a centre outside the ring.
                        let (from, to) = if (mid - a).rem_euclid(TAU) <= PI {
                            (a, b)
                        } else {
                            (b, a)
                        };
                        (from, (mid - from).rem_euclid(TAU) + (to - mid).rem_euclid(TAU))
                    })
                    .collect();
                spans.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (k, (from, sweep)) in spans.iter().enumerate() {
                    let next = if k + 1 < spans.len() {
                        spans[k + 1].0
                    } else {
                        spans[0].0 + TAU
                    };
                    let gap = (next - from - sweep) * ring;
                    assert!(gap > -1.5, "n {n} f {f} ring {ring}: {gap} px drawn twice");
                    if gap > 3.0 {
                        let middle = Vec2::polar(CENTER, ring, from + sweep + 0.5 * gap / ring);
                        let edge = petals
                            .iter()
                            .map(|c| ((middle - *c).length() - R).abs())
                            .fold(f32::MAX, f32::min);
                        assert!(
                            edge < 12.0,
                            "n {n} f {f} ring {ring}: a gap of {gap} px, {edge} px from a rim"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn deeper_glass_passes_less_of_a_ring() {
        let lens = lens(1.0);
        let one = lens.table[0].pass;
        assert!((0.80..0.90).contains(&one), "one petal passes {one}");
        // Ten petals at a third of the opening: the inner ring lies under many of them.
        let deep = pieces(&lens, &flower(10, 0.33, 0.0), 112.9)
            .iter()
            .map(|s| s.pass)
            .fold(1.0, f32::min);
        assert!(deep < one.powi(3), "{deep}");
        assert!(deep > one.powi(10));
    }

    #[test]
    fn a_petal_that_has_not_grown_in_bends_nothing() {
        let flat = lens(0.0);
        assert!((flat.reach - R).abs() < 1e-2, "{}", flat.reach);
        for s in pieces(&flat, &flower(5, 1.0, 0.0), 170.5) {
            let p = Vec2::polar(s.center, s.radius, s.start + 0.5 * s.sweep);
            assert!(((p - CENTER).length() - 170.5).abs() < 0.1, "{p:?}");
        }
        let mut follows = flat.clone();
        follows.follow(profile(1.0), flat.eta, flat.sigma);
        assert_eq!(follows, lens(1.0));
        assert!(follows.reach < 105.0, "a grown petal hides what lies under its rim");
    }

    #[test]
    fn hostile_values_give_no_nan() {
        let bad = [
            vec2(f32::NAN, 0.0),
            vec2(f32::INFINITY, 3.0),
            CENTER,
            vec2(1e30, -1e30),
            vec2(60.0, 40.0),
        ];
        for ring in [f32::NAN, f32::INFINITY, -5.0, 0.0, 112.9, 213.7] {
            for center in [CENTER, vec2(f32::NAN, f32::NEG_INFINITY)] {
                ring_through(&lens(1.0), &bad, center, ring, |s| {
                    let all = [s.center.x, s.center.y, s.radius, s.start, s.sweep, s.widen, s.pass];
                    assert!(all.iter().all(|v| v.is_finite()), "{s:?}");
                });
            }
        }
        let odd = Lens::new(f32::NAN, profile(1.0), f32::NAN, f32::NAN);
        ring_through(&odd, &flower(3, 0.5, 0.0), CENTER, 170.5, |_| {});
    }
}
