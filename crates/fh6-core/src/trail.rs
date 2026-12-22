pub const MAX_NODES: usize = 120;

/// A car has to stop before it can go back the way it came, so its steps shrink to nothing first.
/// Two steps in a row of at least this length (metres between updates: 9 m/s at 60 a second) that
/// point more than 120 degrees apart were not driven: the game rewound.
const REWIND_STEP: f32 = 0.15;
/// A step no car takes between two updates (metres: 600 m/s at 60 a second). When it leads back
/// against the end of the path, the game rewound a car that was standing still.
const REWIND_JUMP: f32 = 10.0;
/// The cosine of 120 degrees.
const TURNED_BACK: f32 = -0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub z: f32,
}

#[derive(Debug, Clone)]
pub struct WorldMapTrailBuffer {
    nodes: [Point; MAX_NODES],
    head: usize,
    count: usize,
    last_x: f32,
    last_z: f32,
    has_last: bool,
    /// The brake on the way to each node, and since the newest one (0 to 255).
    brakes: [u8; MAX_NODES],
    brake_since: u8,
    /// Where the last update was, and the last step that was not zero.
    at: Point,
    step: Point,
}

const ORIGIN: Point = Point { x: 0.0, z: 0.0 };

impl WorldMapTrailBuffer {
    pub fn new() -> Self {
        Self {
            nodes: [Point { x: 0.0, z: 0.0 }; MAX_NODES],
            head: 0,
            count: 0,
            last_x: 0.0,
            last_z: 0.0,
            has_last: false,
            brakes: [0; MAX_NODES],
            brake_since: 0,
            at: ORIGIN,
            step: ORIGIN,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn reset(&mut self) {
        self.head = 0;
        self.count = 0;
        self.has_last = false;
        self.brake_since = 0;
        self.step = ORIGIN;
    }

    pub fn update(&mut self, pos_x: f32, pos_z: f32) {
        self.update_with_brake(pos_x, pos_z, 0.0);
    }

    /// [`Self::update`] with the brake pedal (0 to 1), which [`Self::brake`] gives back node by
    /// node. The path starts afresh when the game rewinds: the way back was never driven.
    pub fn update_with_brake(&mut self, pos_x: f32, pos_z: f32, brake: f32) {
        if !pos_x.is_finite() || !pos_z.is_finite() {
            return;
        }
        let step = Point {
            x: pos_x - self.at.x,
            z: pos_z - self.at.z,
        };
        if self.has_last && self.rewound(step) {
            self.reset();
        }
        // The same packet read twice is not a step.
        if self.has_last && step != ORIGIN {
            self.step = step;
        }
        self.at = Point { x: pos_x, z: pos_z };
        self.brake_since = self.brake_since.max((brake.clamp(0.0, 1.0) * 255.0).round() as u8);

        if !self.has_last {
            self.last_x = pos_x;
            self.last_z = pos_z;
            self.has_last = true;
            self.nodes[self.head] = Point { x: pos_x, z: pos_z };
            self.brakes[self.head] = std::mem::take(&mut self.brake_since);
            self.head = (self.head + 1) % MAX_NODES;
            self.count = 1;
            return;
        }

        let dx = pos_x - self.last_x;
        let dz = pos_z - self.last_z;
        let dist_sq = dx * dx + dz * dz;

        if dist_sq > 10000.0 {
            self.reset();
            self.last_x = pos_x;
            self.last_z = pos_z;
            self.has_last = true;
            self.nodes[self.head] = Point { x: pos_x, z: pos_z };
            self.brakes[self.head] = std::mem::take(&mut self.brake_since);
            self.head = (self.head + 1) % MAX_NODES;
            self.count = 1;
            return;
        }

        if dist_sq >= 4.0 {
            self.last_x = pos_x;
            self.last_z = pos_z;
            self.nodes[self.head] = Point { x: pos_x, z: pos_z };
            self.brakes[self.head] = std::mem::take(&mut self.brake_since);
            self.head = (self.head + 1) % MAX_NODES;
            if self.count < MAX_NODES {
                self.count += 1;
            }
        }
    }

    /// The `i`-th node from the oldest (0) to the newest (`count() - 1`), without allocating:
    /// for render paths, which may not build the `Vec` of [`Self::get_history_nodes`].
    pub fn node(&self, i: usize) -> Option<Point> {
        if i >= self.count {
            return None;
        }
        let start = if self.count < MAX_NODES { 0 } else { self.head };
        Some(self.nodes[(start + i) % MAX_NODES])
    }

    pub fn get_history_nodes(&self) -> Vec<Point> {
        let mut out = Vec::with_capacity(self.count);
        let start = if self.count < MAX_NODES { 0 } else { self.head };
        for i in 0..self.count {
            let idx = (start + i) % MAX_NODES;
            out.push(self.nodes[idx]);
        }
        out
    }

    /// The hardest braking (0 to 1) on the way to node `i`, counted as in [`Self::node`].
    pub fn brake(&self, i: usize) -> Option<f32> {
        if i >= self.count {
            return None;
        }
        let start = if self.count < MAX_NODES { 0 } else { self.head };
        Some(f32::from(self.brakes[(start + i) % MAX_NODES]) / 255.0)
    }

    /// True when `step`, the way from the last update to this one, leads back at a speed at which
    /// no car can turn round. A donut and a U-turn bend a little at every step, and a car that
    /// reverses has stood still first, so none of them counts.
    fn rewound(&self, step: Point) -> bool {
        let long = |v: Point, least: f32| v.x * v.x + v.z * v.z >= least * least;
        if long(step, REWIND_STEP) && long(self.step, REWIND_STEP) && turned_back(self.step, step) {
            return true;
        }
        if !long(step, REWIND_JUMP) {
            return false;
        }
        let from_end = |back: usize| self.count.checked_sub(back).and_then(|i| self.node(i));
        match (from_end(2), from_end(1)) {
            (Some(a), Some(b)) => turned_back(
                Point {
                    x: b.x - a.x,
                    z: b.z - a.z,
                },
                step,
            ),
            _ => false,
        }
    }

    pub fn populate_procedural_touge(&mut self, time_sec: f64, speed_ms: f32, yaw_curv: f32) {
        self.reset();
        self.has_last = true;
        let dt: f32 = 0.05;
        let dt_f64 = dt as f64;
        let mut sim_x: f32 = 0.0;
        let mut sim_z: f32 = 0.0;
        let mut heading: f32 = 0.0;
        for i in 0..MAX_NODES {
            let t = time_sec - (MAX_NODES as f64) * dt_f64 + (i as f64) * dt_f64;
            let curv = yaw_curv * (t * 1.4).sin() as f32;
            heading += curv * speed_ms * dt;
            sim_x += heading.sin() * speed_ms * dt;
            sim_z += heading.cos() * speed_ms * dt;
            self.nodes[self.head] = Point { x: sim_x, z: sim_z };
            self.brakes[self.head] = 0;
            self.head = (self.head + 1) % MAX_NODES;
            self.count += 1;
        }
        self.last_x = sim_x;
        self.last_z = sim_z;
        self.at = Point { x: sim_x, z: sim_z };
    }
}

/// True when `b` points more than 120 degrees away from `a`.
fn turned_back(a: Point, b: Point) -> bool {
    let lengths = ((a.x * a.x + a.z * a.z) * (b.x * b.x + b.z * b.z)).sqrt();
    a.x * b.x + a.z * b.z < TURNED_BACK * lengths
}

impl Default for WorldMapTrailBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_update_sets_one_node() {
        let mut b = WorldMapTrailBuffer::new();
        b.update(1.0, 2.0);
        assert_eq!(b.count(), 1);
        let h = b.get_history_nodes();
        assert_eq!(h[0], Point { x: 1.0, z: 2.0 });
    }

    #[test]
    fn node_reads_oldest_first_and_wraps() {
        let mut b = WorldMapTrailBuffer::new();
        for k in 0..(MAX_NODES + 5) {
            b.update(3.0 * k as f32, 0.0);
        }
        let all = b.get_history_nodes();
        assert_eq!(all.len(), MAX_NODES);
        for (i, p) in all.iter().enumerate() {
            assert_eq!(b.node(i), Some(*p));
        }
        assert_eq!(b.node(MAX_NODES), None);
    }

    #[test]
    fn distance_threshold() {
        let mut b = WorldMapTrailBuffer::new();
        b.update(0.0, 0.0);
        b.update(1.0, 0.0); // dist 1 <2 -> no add
        assert_eq!(b.count(), 1);
        b.update(2.1, 0.0); // dist 2.1 >2 -> add
        assert_eq!(b.count(), 2);
    }

    #[test]
    fn teleport_resets() {
        let mut b = WorldMapTrailBuffer::new();
        b.update(0.0, 0.0);
        b.update(10.0, 0.0);
        b.update(200.0, 0.0); // dist >100 -> reset
        assert_eq!(b.count(), 1);
        let h = b.get_history_nodes();
        assert_eq!(h[0].x, 200.0);
    }

    #[test]
    fn ring_wraps() {
        let mut b = WorldMapTrailBuffer::new();
        for i in 0..130 {
            b.update(i as f32 * 3.0, 0.0);
        }
        assert_eq!(b.count(), MAX_NODES);
        let h = b.get_history_nodes();
        assert_eq!(h[0].x, (130 - MAX_NODES) as f32 * 3.0);
    }

    #[test]
    fn procedural_populates_120() {
        let mut b = WorldMapTrailBuffer::new();
        b.populate_procedural_touge(10.0, 30.0, 0.5);
        assert_eq!(b.count(), MAX_NODES);
        let h = b.get_history_nodes();
        assert_eq!(h.len(), MAX_NODES);
    }

    /// A car that drives by speed and yaw rate, sending `hz` positions a second.
    struct Car {
        trail: WorldMapTrailBuffer,
        x: f32,
        z: f32,
        heading: f32,
        hz: f32,
    }

    impl Car {
        fn new(hz: f32) -> Self {
            Self {
                trail: WorldMapTrailBuffer::new(),
                x: 0.0,
                z: 0.0,
                heading: 0.0,
                hz,
            }
        }

        /// Drives for `seconds` from `from` to `to` m/s at `yaw` rad/s. Returns true if the path
        /// lost nodes on the way.
        fn drive(&mut self, seconds: f32, from: f32, to: f32, yaw: f32) -> bool {
            let mut lost = false;
            let steps = (seconds * self.hz) as usize;
            for i in 0..steps {
                let v = from + (to - from) * i as f32 / steps as f32;
                self.heading += yaw / self.hz;
                self.x += v * self.heading.sin() / self.hz;
                self.z += v * self.heading.cos() / self.hz;
                let before = self.trail.count();
                self.trail.update(self.x, self.z);
                lost |= self.trail.count() < before;
            }
            lost
        }
    }

    const RATES: [f32; 4] = [20.0, 60.0, 120.0, 240.0];

    #[test]
    fn a_donut_keeps_the_path() {
        for hz in RATES {
            let mut car = Car::new(hz);
            assert!(!car.drive(2.0, 0.0, 9.0, 0.0), "{hz} Hz, the run up");
            // A 3 m circle at 9 m/s, five times round, and a 1.5 m one at 6 m/s.
            assert!(!car.drive(10.5, 9.0, 9.0, 3.0), "{hz} Hz");
            assert!(!car.drive(8.0, 6.0, 6.0, -4.0), "{hz} Hz, the other way");
            assert!(car.trail.count() > 50);
        }
    }

    #[test]
    fn a_u_turn_keeps_the_path() {
        for hz in RATES {
            let mut car = Car::new(hz);
            car.drive(3.0, 25.0, 12.0, 0.0);
            // Half a circle of 5.5 m, then back beside the way it came.
            let yaw = 12.0 / 5.5;
            assert!(!car.drive(std::f32::consts::PI / yaw, 12.0, 12.0, yaw), "{hz} Hz");
            assert!(!car.drive(3.0, 12.0, 30.0, 0.0), "{hz} Hz, on the way back");
        }
    }

    #[test]
    fn reversing_keeps_the_path() {
        for hz in RATES {
            let mut car = Car::new(hz);
            car.drive(3.0, 30.0, 30.0, 0.0);
            // Hard on the brakes (2 g), straight into reverse at 1 g and back out of it.
            assert!(!car.drive(1.5, 30.0, 0.0, 0.0), "{hz} Hz, braking");
            assert!(!car.drive(1.5, 0.0, -15.0, 0.0), "{hz} Hz, reversing");
            assert!(!car.drive(1.0, -15.0, 0.0, 0.0), "{hz} Hz, stopping");
            assert!(!car.drive(3.0, 0.0, 30.0, 0.0), "{hz} Hz, forward again");
        }
    }

    #[test]
    fn a_rewind_starts_a_new_path() {
        // Played back at the speed it was driven: the way back is not part of the path.
        let mut b = WorldMapTrailBuffer::new();
        let at = |i: usize| i as f32 * 0.6;
        for i in 0..300 {
            b.update(0.0, at(i));
        }
        assert_eq!(b.count(), 75, "one node every fourth step");
        b.update(0.0, at(298));
        assert_eq!(b.count(), 1, "the first step back");
        for i in (100..298).rev() {
            b.update(0.0, at(i));
        }
        b.update(0.0, at(101));
        assert_eq!(b.count(), 1, "the first step forward again");
        assert_eq!(b.node(0), Some(Point { x: 0.0, z: at(101) }));
    }

    #[test]
    fn a_rewind_after_a_crash_starts_a_new_path() {
        // The car stands still, then is 45 m back in one step.
        let mut b = WorldMapTrailBuffer::new();
        for i in 0..200 {
            b.update(0.0, i as f32 * 0.6);
        }
        for i in 0..60 {
            b.update(0.0, 199.0 * 0.6 + 0.0001 * i as f32);
        }
        b.update(0.3, 199.0 * 0.6 - 45.0);
        assert_eq!(b.count(), 1);
    }

    #[test]
    fn a_packet_read_twice_hides_no_rewind() {
        let mut b = WorldMapTrailBuffer::new();
        for i in 0..200 {
            b.update(0.0, i as f32 * 0.6);
            b.update(0.0, i as f32 * 0.6);
        }
        b.update(0.0, 198.0 * 0.6);
        assert_eq!(b.count(), 1);
    }

    #[test]
    fn a_gap_in_the_packets_keeps_the_path() {
        // Half a second lost at 60 m/s.
        let mut b = WorldMapTrailBuffer::new();
        for i in 0..100 {
            b.update(0.0, i as f32);
        }
        let before = b.count();
        b.update(0.0, 129.0);
        assert_eq!(b.count(), before + 1);
    }

    #[test]
    fn each_node_knows_the_hardest_braking_on_the_way_to_it() {
        let mut b = WorldMapTrailBuffer::new();
        b.update_with_brake(0.0, 0.0, 0.0);
        // A stab between two nodes is not lost, and the next stretch starts clean.
        b.update_with_brake(0.0, 0.7, 1.0);
        b.update_with_brake(0.0, 1.4, 0.2);
        b.update_with_brake(0.0, 2.1, 0.0);
        b.update_with_brake(0.0, 4.2, 0.4);
        b.update(0.0, 6.3);
        assert_eq!(b.brake(0), Some(0.0));
        assert_eq!(b.brake(1), Some(1.0));
        assert!((b.brake(2).expect("a node") - 0.4).abs() < 0.5 / 255.0);
        assert_eq!(b.brake(3), Some(0.0));
        assert_eq!(b.brake(4), None);
        // Oldest first past the wrap, like the nodes.
        for i in 0..MAX_NODES {
            b.update_with_brake(0.0, 8.4 + 2.1 * i as f32, if i == 0 { 1.0 } else { 0.0 });
        }
        assert_eq!((b.brake(0), b.brake(1)), (Some(1.0), Some(0.0)));
        // Nothing a broken packet can send leaves 0 to 1.
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -3.0, 7.0] {
            let mut b = WorldMapTrailBuffer::new();
            b.update_with_brake(0.0, 0.0, bad);
            let brake = b.brake(0).expect("a node");
            assert!((0.0..=1.0).contains(&brake), "{bad} gave {brake}");
        }
    }
}
