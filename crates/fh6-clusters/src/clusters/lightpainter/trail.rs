//! The exposure: the road the car has just driven, as evenly spaced nodes that stay where they
//! were written.

/// Metres between two nodes.
pub const STEP: f32 = 2.0;
/// Nodes kept: 2,048 m of road.
pub const CAP: usize = 1024;
/// A step longer than this (m) is a fast travel or a respawn: a new exposure starts.
pub const JUMP: f32 = 100.0;

/// What the lamps did over one node of road.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Node {
    /// World position (m).
    pub pos: [f32; 3],
    /// Speed (m/s).
    pub speed: f32,
    /// Throttle, 0..=1.
    pub throttle: f32,
    /// Brake, 0..=1.
    pub brake: f32,
    /// Body slip angle (radians, signed).
    pub slip: f32,
    /// Seconds of driving since the node before.
    pub time: f32,
    /// An upshift landed on this node.
    pub upshift: bool,
}

/// The driven road, newest first. A node never moves once it is written, so a parked car's
/// picture is perfectly still. Driving back over the newest road (reversing, or the game's
/// rewind) undraws it.
#[derive(Debug, Clone, PartialEq)]
pub struct Trail {
    /// Ring of [`CAP`] nodes, allocated once.
    nodes: Box<[Node]>,
    newest: usize,
    len: usize,
    number: u32,
    head: Node,
    /// Seconds of driving since the newest node.
    since: f32,
    /// Seconds between the oldest and the newest node.
    seconds: f64,
    /// An upshift that waits for its node.
    upshift: bool,
}

impl Default for Trail {
    fn default() -> Self {
        Self::new()
    }
}

pub(super) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

impl Trail {
    /// Movement under this (m) is a parked car.
    const STILL: f32 = 1e-3;
    /// Reversing within this distance (m) of the newest road undraws it.
    const NEAR: f32 = 1.5 * STEP;

    /// An empty exposure.
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: vec![Node::default(); CAP].into_boxed_slice(),
            newest: 0,
            len: 0,
            number: 0,
            head: Node::default(),
            since: 0.0,
            seconds: 0.0,
            upshift: false,
        }
    }

    /// Moves the car to `now.pos`, `dt` seconds after the last call. `now.time` is ignored.
    pub fn update(&mut self, now: &Node, dt: f32) {
        if !now.pos.iter().all(|v| v.is_finite()) {
            return;
        }
        let step = distance(now.pos, self.head.pos);
        if self.len == 0 || step > JUMP {
            self.clear();
            self.head = Node {
                time: 0.0,
                upshift: false,
                ..*now
            };
            self.push(self.head);
            return;
        }
        self.upshift |= now.upshift;
        if step < Self::STILL {
            return;
        }
        self.since += dt.max(0.0);
        self.head = Node {
            time: 0.0,
            upshift: false,
            ..*now
        };
        self.undraw();
        self.draw();
    }

    /// Takes back the nodes the car has driven back over.
    fn undraw(&mut self) {
        while let (Some(&a), Some(&b)) = (self.node(0), self.node(1)) {
            let past = sub(self.head.pos, a.pos);
            if dot(past, sub(a.pos, b.pos)) >= 0.0 || distance(self.head.pos, a.pos) > Self::NEAR.max(self.head.speed) {
                return;
            }
            self.newest = (self.newest + CAP - 1) % CAP;
            self.len -= 1;
            self.number = self.number.saturating_sub(1);
            self.seconds -= f64::from(a.time);
            self.since = a.time * (distance(self.head.pos, b.pos) / STEP).min(1.0);
        }
    }

    /// Writes the nodes between the newest one and the car.
    fn draw(&mut self) {
        while let Some(&last) = self.node(0) {
            let ahead = distance(self.head.pos, last.pos);
            if ahead < STEP {
                return;
            }
            let k = STEP / ahead;
            let d = sub(self.head.pos, last.pos);
            let time = self.since * k;
            self.since -= time;
            let upshift = std::mem::take(&mut self.upshift);
            self.push(Node {
                pos: [last.pos[0] + d[0] * k, last.pos[1] + d[1] * k, last.pos[2] + d[2] * k],
                time,
                upshift,
                ..self.head
            });
        }
    }

    fn push(&mut self, node: Node) {
        if self.len == CAP {
            // The oldest node goes, and with it the road between it and the next one.
            let next = self.node(CAP - 2).map_or(0.0, |n| n.time);
            self.seconds -= f64::from(next);
        } else {
            self.len += 1;
        }
        self.newest = (self.newest + 1) % CAP;
        self.nodes[self.newest] = node;
        self.number = self.number.wrapping_add(1);
        self.seconds += f64::from(node.time);
    }

    /// Starts a new exposure.
    pub fn clear(&mut self) {
        self.len = 0;
        self.number = 0;
        self.since = 0.0;
        self.seconds = 0.0;
        self.upshift = false;
    }

    /// Nodes kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// True before the first position.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Node `i` back from the newest.
    #[must_use]
    pub fn node(&self, i: usize) -> Option<&Node> {
        (i < self.len).then(|| &self.nodes[(self.newest + CAP - i) % CAP])
    }

    /// The car itself: the trail's live end.
    #[must_use]
    pub fn head(&self) -> Option<&Node> {
        (!self.is_empty()).then_some(&self.head)
    }

    /// Number of the newest node since the exposure started: the phase of everything that repeats
    /// along the road.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.number
    }

    /// Metres from the newest node to the car.
    #[must_use]
    pub fn lead(&self) -> f32 {
        self.node(0).map_or(0.0, |n| distance(self.head.pos, n.pos))
    }

    /// The place `metres` behind the car along its own road, `None` off its ends.
    #[must_use]
    pub fn back(&self, metres: f32) -> Option<[f32; 3]> {
        if metres.is_nan() || metres < 0.0 {
            return None;
        }
        let lead = self.lead();
        let (a, b, k) = if metres < lead {
            (self.head()?.pos, self.node(0)?.pos, metres / lead)
        } else {
            let at = (metres - lead) / STEP;
            let (i, k) = (at as usize, at.fract());
            let a = self.node(i)?.pos;
            (a, if k > 0.0 { self.node(i + 1)?.pos } else { a }, k)
        };
        Some(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k))
    }

    /// Metres of road on film.
    #[must_use]
    pub fn metres(&self) -> f32 {
        self.len.saturating_sub(1) as f32 * STEP + self.lead()
    }

    /// Seconds of driving on film: the shutter time.
    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.seconds as f32 + self.since
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32, z: f32, speed: f32) -> Node {
        Node {
            pos: [x, y, z],
            speed,
            ..Node::default()
        }
    }

    /// Drives straight along +z from `z0` for `metres` at `speed`, `hz` frames a second.
    fn straight(t: &mut Trail, z0: f32, metres: f32, speed: f32, hz: f32) -> f32 {
        let n = (metres / speed * hz).round() as u32;
        for k in 1..=n {
            t.update(&at(0.0, 0.0, z0 + speed / hz * k as f32, speed), 1.0 / hz);
        }
        z0 + speed / hz * n as f32
    }

    fn gap(t: &Trail, i: usize) -> f32 {
        let (a, b) = (t.node(i).unwrap().pos, t.node(i + 1).unwrap().pos);
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    fn a_slow_drive_leaves_a_node_every_two_metres() {
        let mut t = Trail::new();
        t.update(&at(0.0, 0.0, 0.0, 30.0), 1.0 / 60.0);
        straight(&mut t, 0.0, 100.0, 30.0, 60.0);
        assert!((50..=51).contains(&t.len()), "{} nodes over 100 m", t.len());
        assert!((0..t.len() - 1).all(|i| (gap(&t, i) - STEP).abs() < 2e-3));
        assert!((t.metres() - 100.0).abs() < 0.02, "{} m", t.metres());
    }

    #[test]
    fn a_car_faster_than_a_node_per_frame_still_leaves_even_nodes() {
        let mut t = Trail::new();
        t.update(&at(0.0, 0.0, 0.0, 90.0), 0.05);
        straight(&mut t, 0.0, 450.0, 90.0, 20.0);
        assert!((0..t.len() - 1).all(|i| (gap(&t, i) - STEP).abs() < 2e-3));
        assert!((t.metres() - 450.0).abs() < 0.05, "{} m", t.metres());
    }

    #[test]
    fn any_place_on_the_road_can_be_asked_for_by_its_metres_behind_the_car() {
        let mut t = Trail::new();
        assert_eq!(t.back(0.0), None);
        // 10.75 m along +z: the newest node stands 0.75 m behind the car.
        t.update(&at(0.0, 0.0, 0.0, 15.0), 1.0 / 60.0);
        for k in 1..=43 {
            t.update(&at(0.0, 0.0, k as f32 * 0.25, 15.0), 1.0 / 60.0);
        }
        for m in [0.0, 0.4, 0.75, 1.75, 2.75, 7.3, 10.75] {
            let z = t.back(m).map(|p| p[2]);
            assert!(z.is_some_and(|z| (z - (10.75 - m)).abs() < 1e-3), "{m} m behind: {z:?}");
        }
        assert_eq!(t.back(10.8), None, "before the road starts");
        assert_eq!(t.back(-1.0), None);
        assert_eq!(t.back(f32::NAN), None);
    }

    #[test]
    fn a_long_drive_keeps_the_newest_two_kilometres() {
        let mut t = Trail::new();
        let end = straight(&mut t, 0.0, 3000.0, 40.0, 60.0);
        assert_eq!(t.len(), CAP);
        let oldest = t.node(CAP - 1).unwrap().pos[2];
        assert!(
            (end - oldest - (CAP - 1) as f32 * STEP - t.lead()).abs() < 0.2,
            "oldest at {oldest}"
        );
        assert!(t.number() >= 1499);
    }

    #[test]
    fn a_parked_car_changes_nothing() {
        let mut t = Trail::new();
        let end = straight(&mut t, 0.0, 300.0, 25.0, 60.0);
        t.update(&at(0.0, 0.0, end, 0.0), 1.0 / 60.0);
        let before = t.clone();
        assert!(before.len() > 140);
        for _ in 0..1000 {
            t.update(&at(0.0, 0.0, end, 0.0), 1.0 / 60.0);
        }
        assert_eq!(t, before);
    }

    #[test]
    fn a_jump_starts_a_new_exposure() {
        let mut t = Trail::new();
        straight(&mut t, 0.0, 300.0, 25.0, 60.0);
        t.update(&at(2000.0, 10.0, -900.0, 25.0), 1.0 / 60.0);
        assert_eq!(t.len(), 1);
        assert_eq!(t.node(0).unwrap().pos, [2000.0, 10.0, -900.0]);
        assert_eq!((t.metres(), t.seconds()), (0.0, 0.0));
    }

    #[test]
    fn going_back_over_the_newest_road_undraws_it() {
        let mut t = Trail::new();
        let end = straight(&mut t, 0.0, 200.0, 20.0, 60.0);
        let full = t.len();
        for k in 1..=100 {
            t.update(&at(0.0, 0.0, end - k as f32, 20.0), 1.0 / 60.0);
        }
        assert!((full - 51..=full - 49).contains(&t.len()), "{} of {full} left", t.len());
        assert!((t.metres() - 100.0).abs() < 2.1, "{} m left", t.metres());
        straight(&mut t, end - 100.0, 100.0, 20.0, 60.0);
        assert!((t.metres() - 200.0).abs() < 2.1, "{} m after driving on", t.metres());
        assert!((0..t.len() - 1).all(|i| (gap(&t, i) - STEP).abs() < 0.1));
    }

    #[test]
    fn a_donut_and_a_u_turn_keep_drawing() {
        let mut t = Trail::new();
        for k in 0..=1800 {
            let a = k as f32 * 0.02;
            t.update(&at(5.0 * a.cos(), 0.0, 5.0 * a.sin(), 6.0), 1.0 / 60.0);
        }
        assert!((t.metres() - 180.0).abs() < 2.0, "donut: {} m", t.metres());
        t.clear();
        let z = straight(&mut t, 0.0, 100.0, 10.0, 60.0);
        for k in 0..=157 {
            let a = k as f32 * 0.02;
            t.update(&at(6.0 - 6.0 * a.cos(), 0.0, z + 6.0 * a.sin(), 10.0), 1.0 / 60.0);
        }
        for k in 1..=200 {
            t.update(&at(12.0, 0.0, z - k as f32 * 0.3, 18.0), 1.0 / 60.0);
        }
        assert!((t.metres() - 178.8).abs() < 2.5, "u-turn: {} m", t.metres());
    }

    #[test]
    fn reversing_away_from_the_road_draws_the_new_way() {
        let mut t = Trail::new();
        let z = straight(&mut t, 0.0, 60.0, 8.0, 60.0);
        for k in 1..=200 {
            let a = k as f32 * 0.00785;
            t.update(&at(8.0 - 8.0 * a.cos(), 0.0, z - 8.0 * a.sin(), 4.0), 1.0 / 60.0);
            assert!(t.lead() <= Trail::NEAR + 0.1, "the car lost its road: {} m", t.lead());
        }
        let last = t.node(0).unwrap().pos;
        assert!(last[0] > 5.0, "the reversed bend is not drawn: {last:?}");
        // 60 m forward and a bend of 12.6 m back: some of the first is undrawn, all else is kept.
        assert!((50.0..=70.0).contains(&t.metres()), "{} m", t.metres());
    }

    #[test]
    fn the_shutter_time_is_the_time_the_road_on_film_took() {
        let mut t = Trail::new();
        straight(&mut t, 0.0, 6000.0, 20.0, 60.0);
        assert!((t.seconds() - 2046.0 / 20.0).abs() < 0.3, "{} s", t.seconds());
    }

    #[test]
    fn a_node_holds_what_the_car_did_there_and_an_upshift_marks_one_node() {
        let mut t = Trail::new();
        for k in 0..=600 {
            let z = k as f32 * 0.5;
            let mut n = at(0.0, 0.0, z, 30.0);
            n.brake = if (100.0..140.0).contains(&z) { 0.8 } else { 0.0 };
            n.throttle = 1.0 - n.brake;
            n.upshift = k == 401;
            t.update(&n, 1.0 / 60.0);
        }
        let braked = (0..t.len()).filter(|&i| t.node(i).unwrap().brake > 0.5).count();
        assert!((19..=21).contains(&braked), "{braked} braked nodes over 40 m");
        let marks: Vec<f32> = (0..t.len())
            .filter(|&i| t.node(i).unwrap().upshift)
            .map(|i| t.node(i).unwrap().pos[2])
            .collect();
        assert_eq!(marks.len(), 1);
        assert!((marks[0] - 200.5).abs() <= STEP, "marked at {} m", marks[0]);
    }

    #[test]
    fn broken_positions_are_ignored() {
        let mut t = Trail::new();
        straight(&mut t, 0.0, 100.0, 20.0, 60.0);
        let before = t.clone();
        assert!(before.len() > 45);
        t.update(&at(f32::NAN, 0.0, 0.0, 20.0), 1.0 / 60.0);
        t.update(&at(0.0, f32::INFINITY, 0.0, 20.0), 1.0 / 60.0);
        assert_eq!(t, before);
    }
}
