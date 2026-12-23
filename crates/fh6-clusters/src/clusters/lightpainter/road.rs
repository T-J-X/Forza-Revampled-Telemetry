//! The driven road in the picture of this frame: where each place of it stands, and in which light.
//!
//! Places are nodes of the [`Trail`], so nothing crawls along the road as the car drives on. Where
//! the road runs straight in even light one place in eight is enough; in a bend every node counts.
use super::film::drop_scraps;
use super::lens::View;
use super::light::{Fall, Look, Place};
use super::shots::{Film, Shot};
use super::trail::{Trail, CAP, STEP};
use fh6_kit::Vec2;

/// One place of the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Metres of road since the exposure started, within one [`Spot::PERIOD`].
    pub along: f32,
    /// Metres behind the car.
    pub back: f32,
    /// What the film keeps of it.
    pub shot: Shot,
    /// Its light in this frame.
    pub place: Place,
    /// Local px of a metre there.
    pub scale: f32,
    /// The gearbox went up a gear here.
    pub upshift: bool,
    /// The road goes on to the next older spot.
    pub goes_on: bool,
    /// The centre line, a metre to the driver's left and a metre ahead, in the lens' own space.
    centre: [f32; 3],
    left: [f32; 3],
    ahead: [f32; 3],
}

impl Spot {
    const NONE: Self = Self {
        along: 0.0,
        back: 0.0,
        shot: Shot {
            stops: 0.0,
            half: 0.0,
            bend: 0.0,
            brake: 0.0,
            glow: 0.0,
            split: 0.0,
        },
        place: Place::NONE,
        scale: 0.0,
        upshift: false,
        goes_on: false,
        centre: [0.0; 3],
        left: [0.0; 3],
        ahead: [0.0; 3],
    };

    /// Metres of road after which its textures repeat.
    pub const PERIOD: f32 = 80.0;

    /// Local px and depth (m) of the point `across` metres to the driver's left of the centre line
    /// and `above` metres over the road.
    #[must_use]
    pub fn at(&self, view: &View, across: f32, above: f32) -> (Vec2, f32) {
        let up = view.turn([0.0, above, 0.0]);
        view.picture(std::array::from_fn(|i| self.centre[i] + self.left[i] * across + up[i]))
    }

    /// How far the lens stands to the driver's left of the centre line here, and how far ahead (m).
    #[must_use]
    pub fn lens(&self) -> (f32, f32) {
        let to = |way: [f32; 3]| -(0..3).map(|i| self.centre[i] * way[i]).sum::<f32>();
        (to(self.left), to(self.ahead))
    }

    /// How tightly the road turns to the left from the place `older` to this one (1/m).
    #[must_use]
    pub fn turn(&self, older: &Self) -> f32 {
        let off = |a: [f32; 3], b: [f32; 3]| -> [f32; 3] { std::array::from_fn(|i| a[i] - b[i]) };
        let (way, left) = (off(self.centre, older.centre), off(self.left, older.left));
        let dot = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f32>();
        -dot(left, way) / dot(way, way).max(1e-6)
    }

    /// The road between this place and `other`, with the light of this one.
    #[must_use]
    pub fn towards(&self, other: &Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        let mix3 = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|i| mix(a[i], b[i]));
        Self {
            shot: Shot {
                half: mix(self.shot.half, other.shot.half),
                ..self.shot
            },
            scale: mix(self.scale, other.scale),
            centre: mix3(self.centre, other.centre),
            left: mix3(self.left, other.left),
            ahead: mix3(self.ahead, other.ahead),
            ..*self
        }
    }
}

/// The road's places, the car first.
#[derive(Debug, Clone, PartialEq)]
pub struct Road {
    spots: [Spot; Self::MOST],
    len: usize,
}

impl Road {
    /// Most places in one picture. The oldest road is left out when there are more.
    pub const MOST: usize = 384;

    /// Under this much of a place in the frame there is nothing to draw.
    const HIDDEN: f32 = 0.004;

    /// The road that `view` shows.
    #[must_use]
    pub fn lay(trail: &Trail, film: &Film, fall: &Fall, view: &View, look: &Look) -> Self {
        let mut road = Self {
            spots: [Spot::NONE; Self::MOST],
            len: 0,
        };
        let Some(nodes) = Nodes::new(trail, film, view) else {
            return road;
        };
        let mut from = 0;
        while let Some(to) = nodes.next(from) {
            if nodes.shows[from..=to].iter().any(|s| *s >= Self::HIDDEN) {
                let goes_on = road.len > 0 && road.spots[road.len - 1].back == nodes.back(from);
                if road.len + 2 > Self::MOST {
                    break;
                }
                if !goes_on {
                    road.push(nodes.spot(from, fall, view, look));
                }
                road.spots[road.len - 1].goes_on = true;
                road.push(nodes.spot(to, fall, view, look));
            }
            from = to;
        }
        road
    }

    fn push(&mut self, spot: Spot) {
        self.spots[self.len] = spot;
        self.len += 1;
    }

    /// The places, the car first.
    #[must_use]
    pub fn spots(&self) -> &[Spot] {
        &self.spots[..self.len]
    }
}

/// The road as the lens sees it, node by node. Index 0 is the car, `k` is node `k - 1` of the
/// trail.
struct Nodes<'a> {
    trail: &'a Trail,
    film: &'a Film,
    count: usize,
    lead: f32,
    eye: [f32; 3],
    /// How much of each the frame shows, and local px of a metre there.
    shows: [f32; CAP + 1],
    scale: [f32; CAP + 1],
}

impl<'a> Nodes<'a> {
    /// A node this close to the car (m) has no piece of road of its own yet.
    const CLOSE: f32 = 0.1;
    /// Nodes in the longest piece. Pieces begin at every eighth, fourth or second node of the road
    /// and not of the picture, so nothing crawls.
    const LONGEST: usize = 8;
    /// The light sets in along the newest metres: every node counts there.
    const NEWEST: f32 = 17.0;

    fn new(trail: &'a Trail, film: &'a Film, view: &View) -> Option<Self> {
        let mut nodes = Self {
            trail,
            film,
            count: trail.len() + 1,
            lead: trail.lead(),
            eye: view.eye(),
            shows: [0.0; CAP + 1],
            scale: [0.0; CAP + 1],
        };
        if trail.is_empty() || nodes.count == 2 && nodes.lead < Self::CLOSE {
            return None;
        }
        for k in 0..nodes.count {
            let (shows, depth) = view.shows(nodes.pos(k), nodes.shot(k).half, nodes.back(k));
            (nodes.shows[k], nodes.scale[k]) = (shows, view.scale(depth));
        }
        drop_scraps(&mut nodes.shows[..nodes.count]);
        Some(nodes)
    }

    fn pos(&self, k: usize) -> [f32; 3] {
        let node = k.checked_sub(1).map_or(self.trail.head(), |i| self.trail.node(i));
        node.map_or([0.0; 3], |n| n.pos)
    }

    fn back(&self, k: usize) -> f32 {
        k.checked_sub(1).map_or(0.0, |i| self.lead + i as f32 * STEP)
    }

    fn shot(&self, k: usize) -> Shot {
        k.checked_sub(1)
            .map_or(self.film.head(), |i| self.film.shot(self.trail, i))
    }

    fn upshift(&self, k: usize) -> bool {
        let node = k.checked_sub(1).and_then(|i| self.trail.node(i));
        node.is_some_and(|n| n.upshift)
    }

    /// The way the car drove through `k`, level and of length 1: `[x, z]`.
    fn way(&self, k: usize) -> [f32; 2] {
        // Near the car the way comes from two metres at least, or it would jitter with each node.
        let (newer, older) = if k < 2 { (0, 2) } else { (k - 1, k + 1) };
        let (a, b) = (self.pos(newer), self.pos(older.min(self.count - 1)));
        let (x, z) = (a[0] - b[0], a[2] - b[2]);
        let long = x.hypot(z).max(1e-6);
        [x / long, z / long]
    }

    /// The cosine between the way of the car and the way to the lens, on the map.
    fn facing(&self, k: usize) -> f32 {
        let (p, way) = (self.pos(k), self.way(k));
        let (x, z) = (self.eye[0] - p[0], self.eye[2] - p[2]);
        (x * way[0] + z * way[1]) / x.hypot(z).max(1e-6)
    }

    /// The older end of the piece of road that begins at `from`.
    fn next(&self, from: usize) -> Option<usize> {
        let left = (self.count - 1).checked_sub(from).filter(|n| *n > 0)?;
        if from == 0 {
            return Some(if self.lead < Self::CLOSE && left > 1 { 2 } else { 1 });
        }
        if self.back(from) < Self::NEWEST {
            return Some(from + 1);
        }
        let number = self.trail.number() as usize - (from - 1);
        let mut long = Self::LONGEST;
        while long > 1 && (!number.is_multiple_of(long) || long > left || !self.even(from, from + long)) {
            long /= 2;
        }
        Some(from + long)
    }

    /// Whether the nodes between two places lie on the straight line between them, in place and in
    /// light, or nothing of it shows.
    fn even(&self, from: usize, to: usize) -> bool {
        /// Local px off the line.
        const OFF: f32 = 0.30;
        /// Stops, and shares of the stop lamps and of the frame's edge.
        const LIGHT: f32 = 0.10;
        /// Cosine of the way to the lens.
        const TURN: f32 = 0.03;
        if self.shows[from..=to].iter().all(|s| *s < Road::HIDDEN) {
            return true;
        }
        let (a, b, s, q) = (self.pos(from), self.pos(to), self.shot(from), self.shot(to));
        let faces = [self.facing(from), self.facing(to)];
        let scale = self.scale[from].max(self.scale[to]);
        (from + 1..to).all(|k| {
            let at = (k - from) as f32 / (to - from) as f32;
            let off = |a: f32, b: f32, v: f32| (v - a - (b - a) * at).abs();
            let (p, m) = (self.pos(k), self.shot(k));
            let place = (0..3).map(|i| off(a[i], b[i], p[i]).powi(2)).sum::<f32>().sqrt();
            let sides = off(s.half, q.half, m.half).max(off(s.split, q.split, m.split));
            !self.upshift(k)
                && place.max(0.5 * sides) * scale < OFF
                && off(s.stops, q.stops, m.stops) < LIGHT
                && off(s.glow, q.glow, m.glow).max(off(s.brake, q.brake, m.brake)) < LIGHT
                && off(self.shows[from], self.shows[to], self.shows[k]) < LIGHT
                && off(faces[0], faces[1], self.facing(k)) < TURN
        })
    }

    fn spot(&self, k: usize, fall: &Fall, view: &View, look: &Look) -> Spot {
        let (back, shot, [x, z]) = (self.back(k), self.shot(k), self.way(k));
        // The newest node carries the trail's number, and the car is `lead` past it.
        let node = self.trail.number() as usize - k.saturating_sub(1);
        let lead = if k == 0 { self.lead } else { 0.0 };
        let period = (Spot::PERIOD / STEP) as usize;
        Spot {
            along: (node % period) as f32 * STEP + lead,
            back,
            shot,
            place: Place::new(&shot, &fall.at(back), self.facing(k), self.shows[k], look),
            scale: self.scale[k],
            upshift: self.upshift(k),
            goes_on: false,
            centre: view.space(self.pos(k)),
            left: view.turn([-z, 0.0, x]),
            ahead: view.turn([x, 0.0, z]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::drive::{Drive, CRUISE, PASS, VIEWS};
    use super::super::lens::{Lens, Spec};
    use super::*;

    #[test]
    fn the_car_comes_first_at_its_place_in_the_frame() {
        for spec in VIEWS {
            let d = Drive::new().drive(&PASS[..4], &spec);
            let (road, view) = (d.road(&spec, &CRUISE), d.view(&spec));
            let car = road.spots()[0];
            let (p, depth) = car.at(&view, 0.0, 0.0);
            assert!((p - spec.head).length() < 0.02, "{p:?}");
            assert!((depth - d.lens.distance()).abs() < 1e-3 && car.back == 0.0);
            assert!((car.scale - spec.focal / depth).abs() < 1e-3);
            let backs: Vec<f32> = road.spots().iter().map(|s| s.back).collect();
            assert!(backs.windows(2).all(|w| w[1] > w[0]), "older and older: {backs:?}");
        }
    }

    #[test]
    fn a_spot_stands_where_the_car_was() {
        let spec = Spec::COCKPIT;
        let d = Drive::new().drive(&PASS[..5], &spec);
        let (road, view) = (d.road(&spec, &CRUISE), d.view(&spec));
        assert!(road.spots().len() > 40, "{}", road.spots().len());
        for s in road.spots() {
            let here = d.trail.back(s.back).unwrap();
            let (p, depth) = s.at(&view, 0.0, 0.0);
            let (want, far) = view.project(here);
            assert!((p - want).length() < 0.05 && (depth - far).abs() < 0.01, "{} m", s.back);
            // A metre up in the world is a metre up in the picture.
            let (top, _) = s.at(&view, 0.0, 1.0);
            let (want, _) = view.project([here[0], here[1] + 1.0, here[2]]);
            assert!((top - want).length() < 0.05);
        }
    }

    #[test]
    fn left_is_the_drivers_left() {
        // Straight ahead along +z the driver's left is -x.
        let spec = Spec::COCKPIT;
        let mut d = Drive::new();
        d.way = std::f32::consts::FRAC_PI_2;
        let d = d.drive(&[(200.0, 0.0, 25.0, 0.0)], &spec);
        let (road, view) = (d.road(&spec, &CRUISE), d.view(&spec));
        for s in &road.spots()[..road.spots().len() - 1] {
            let here = d.trail.back(s.back).unwrap();
            let (p, _) = s.at(&view, 3.0, 0.0);
            let (want, _) = view.project([here[0] - 3.0, here[1], here[2]]);
            assert!((p - want).length() < 0.1, "{} m: {p:?} and {want:?}", s.back);
        }
    }

    #[test]
    fn the_places_draw_the_road_to_a_third_of_a_pixel() {
        for spec in VIEWS {
            let d = Drive::new().drive(&PASS, &spec);
            let (road, view) = (d.road(&spec, &CRUISE), d.view(&spec));
            assert!(road.spots().len() > 60);
            let mut worst = 0.0_f32;
            for w in road.spots().windows(2).filter(|w| w[0].goes_on) {
                let (a, b) = (w[0].at(&view, 0.0, 0.0).0, w[1].at(&view, 0.0, 0.0).0);
                let mut back = w[0].back;
                while back < w[1].back {
                    let (p, _) = view.project(d.trail.back(back).unwrap());
                    let (ab, ap) = (b - a, p - a);
                    let k = (ab.dot(ap) / ab.dot(ab).max(1e-9)).clamp(0.0, 1.0);
                    worst = worst.max((ap - ab * k).length());
                    back += 0.5;
                }
            }
            assert!(worst < 0.36, "{worst} px");
        }
    }

    #[test]
    fn two_kilometres_of_a_pass_fit() {
        for spec in VIEWS {
            for legs in [6, 11, 15, PASS.len()] {
                let d = Drive::new().drive(&PASS[..legs], &spec);
                let n = d.road(&spec, &CRUISE).spots().len();
                assert!((30..Road::MOST * 3 / 4).contains(&n), "{legs} legs: {n}");
            }
        }
    }

    #[test]
    fn places_are_nodes_and_stay_where_they_are() {
        let spec = Spec::COCKPIT;
        let d = Drive::new().drive(&PASS[..8], &spec);
        let road = d.road(&spec, &CRUISE);
        let lead = d.trail.lead();
        for s in &road.spots()[1..] {
            let nodes = (s.back - lead) / STEP;
            assert!((nodes - nodes.round()).abs() < 1e-3, "{} m", s.back);
            let number = d.trail.number() - nodes.round() as u32;
            let along = (number as f32 * STEP) % Spot::PERIOD;
            assert!((s.along - along).abs() < 1e-3, "{} and {along}", s.along);
        }
        // Pieces longer than a node begin and end at every second, fourth or eighth of them.
        for w in road.spots()[1..].windows(2).filter(|w| w[0].goes_on) {
            let long = ((w[1].back - w[0].back) / STEP).round();
            assert!([1.0, 2.0, 4.0, 8.0].contains(&long), "{long}");
            assert!((w[1].along / STEP) % long < 1e-3, "{} of {long}", w[1].along);
        }
    }

    #[test]
    fn a_long_straight_in_even_light_needs_few_places() {
        let spec = Spec::COCKPIT;
        let d = Drive::new().drive(&[(900.0, 0.0, 30.0, 0.0)], &spec);
        let n = d.road(&spec, &CRUISE).spots().len();
        assert!((40..90).contains(&n), "{n}");
    }

    #[test]
    fn the_light_between_two_places_is_even() {
        let spec = Spec::COCKPIT;
        let d = Drive::new().drive(&PASS, &spec);
        let road = d.road(&spec, &CRUISE);
        assert!(road.spots().len() > 60);
        for w in road.spots().windows(2).filter(|w| w[0].goes_on) {
            let (a, b) = (w[0], w[1]);
            let i = |back: f32| ((back - d.trail.lead()) / STEP).round() as usize;
            for k in i(a.back.max(d.trail.lead()))..=i(b.back) {
                let s = d.film.shot(&d.trail, k);
                let at = ((k as f32 * STEP + d.trail.lead() - a.back) / (b.back - a.back)).clamp(0.0, 1.0);
                let mix = |f: fn(&Shot) -> f32| (f(&s) - f(&a.shot) - (f(&b.shot) - f(&a.shot)) * at).abs();
                assert!(
                    mix(|s| s.stops) < 0.11 && mix(|s| s.glow) < 0.11,
                    "{} to {} m",
                    a.back,
                    b.back
                );
            }
        }
    }

    #[test]
    fn what_the_frame_does_not_show_is_left_out() {
        let spec = Spec::COCKPIT;
        let d = Drive::new().drive(&PASS, &spec);
        let (road, view) = (d.road(&spec, &CRUISE), d.view(&spec));
        let shown = road
            .spots()
            .iter()
            .filter(|s| s.place.seen > 0.0 || s.back < 1.0)
            .count();
        assert!(shown * 10 > road.spots().len() * 8, "{shown} of {}", road.spots().len());
        for s in road.spots().iter().filter(|s| s.place.seen > 0.05) {
            let (p, depth) = s.at(&view, 0.0, 0.0);
            assert!(
                p.x > -10.0 && p.x < 1130.0 && p.y > 90.0 && p.y < 560.0 && depth > 1.0,
                "{p:?}"
            );
        }
        // The last one of each piece does not lead anywhere.
        assert!(!road.spots()[road.spots().len() - 1].goes_on);
    }

    #[test]
    fn the_leg_towards_the_lens_is_the_bright_one() {
        let spec = Spec::COCKPIT;
        let d = Drive::new().drive(&PASS, &spec);
        let (road, view) = (d.road(&spec, &CRUISE), d.view(&spec));
        let spots = road.spots();
        let (mut to, mut from) = (0, 0);
        for w in spots.windows(2).filter(|w| w[0].goes_on) {
            // Towards the lens the older place is the farther one.
            let closer = w[1].at(&view, 0.0, 0.0).1 - w[0].at(&view, 0.0, 0.0).1;
            let k = closer / (w[1].back - w[0].back);
            if k > 0.8 {
                assert!(w[0].place.toward > 0.95, "{} m: {k} {}", w[0].back, w[0].place.toward);
                to += 1;
            } else if k < -0.8 {
                assert!(w[0].place.toward < 0.05, "{} m: {k} {}", w[0].back, w[0].place.toward);
                from += 1;
            }
        }
        assert!(to > 5 && from > 5, "{to} {from}");
    }

    #[test]
    fn nothing_driven_is_nothing_to_draw() {
        let (trail, film) = (Trail::new(), Film::new());
        let view = Lens::waiting(0.0).view(&Spec::COCKPIT, [0.0; 3]);
        let road = Road::lay(&trail, &film, &Fall::new(), &view, &CRUISE);
        assert!(road.spots().is_empty());
    }
}
