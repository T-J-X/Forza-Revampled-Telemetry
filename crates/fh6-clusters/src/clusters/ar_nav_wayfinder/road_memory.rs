//! The road memory: every road this car has driven this session, and what lies ahead on it.
//!
//! The game sends no map and no route, so the road ahead can only be one the driver has already
//! driven. [`RoadMemory::step`] takes one [`Fix`] per telemetry packet and does four things:
//!
//! 1. **Writes** a sample every [`STEP`] metres into a ring of [`CAPACITY`] samples, indexed by
//!    a spatial hash.
//! 2. **Localises** the car on an earlier pass of the same road: near it, at the same height and
//!    in the same direction. A crossing road, a bridge and the other lane never match. Of
//!    several passes it follows the one that was fastest over the next stretch.
//! 3. **Remembers corners** as brake gates: where the brakes went on, and the gear and speed of
//!    the best pass. A gate is solid once two passes braked within [`AGREE`] metres.
//! 4. **Undoes** what the driver undoes: after a rewind the road, the corners and the time are cut
//!    back to where the car drives on, so a rewound corner never leaves a gate. Reversing or
//!    bouncing off a wall cuts back only the road, because that time was really lost.
//!
//! Everything is allocated once in [`RoadMemory::new`]; `step` never allocates and every search
//! in it is bounded.

use fh6_kit::cluster::Gear;

/// Samples kept: 131 km of road at one every [`STEP`] metres.
pub const CAPACITY: usize = 65_536;
/// Distance between two samples of a pass (m).
pub const STEP: f32 = 2.0;
/// Two passes that braked within this distance make a gate solid (m).
pub const AGREE: f32 = 4.0;

/// Side of a hash cell (m).
const CELL: f32 = 32.0;
/// Hash buckets, a power of two.
const BUCKETS: usize = 1 << BUCKET_BITS;
/// Bits of a bucket number.
const BUCKET_BITS: u32 = 14;
/// Most samples looked at in one hash bucket: about 32 passes over the same cell.
const CHAIN_MAX: usize = 512;
/// A pass counts as this road when the car is at most this far to its side (m).
const NEAR: f32 = 8.0;
/// Once matched, the car may drift this far to the side before the match is dropped (m).
const KEEP: f32 = 12.0;
/// Largest height difference on one road (m): a bridge is higher than this.
const LEVEL: f32 = 3.0;
/// Cosine of the largest heading difference on one road (30°).
const SAME_WAY: f32 = 0.866_025_4;
/// The newest samples are the car's own wake, not an earlier pass (120 m).
const WAKE: u32 = 60;
/// Half the window searched round the last match (samples, 128 m).
const WINDOW: u32 = 64;
/// Samples after which a followed pass is compared with the others again (64 m).
const REPICK: u32 = 32;
/// Another pass must be this much faster to be followed instead.
const FASTER: f32 = 0.97;
/// Samples of road ahead over which passes are compared (500 m).
const PACE_SPAN: u32 = 250;
/// A pass with less road ahead than this is only followed when no pass has more (100 m).
const LONG_ENOUGH: u32 = 50;
/// Passes compared at one place.
const PASSES: usize = 8;

/// A move of more than this between two packets is a jump, not driving (m): a rewind, fast travel
/// or a hole in the stream. Driving covers about 2 m.
const JUMP: f32 = 25.0;
/// A packet gap longer than this is a pause: the driving clock stands still (ms).
const PAUSE_MS: u32 = 1000;
/// Within this distance of its own wake the car is on it (m).
const ON_WAKE: f32 = 3.0;
/// Longest rewind recognised when the car jumps back (samples, 1 km).
const REWIND_MAX: u32 = 500;
/// Going back less than this is a bounce off a wall, not a rewind (samples, 16 m).
const REWIND_MIN: u32 = 8;
/// A jump this close to the start of a pass is a restart, which undoes nothing (samples).
const RESTART: u32 = 5;
/// Movement after which the direction of travel is taken anew (m).
const TURN: f32 = 0.5;

/// Points of road ahead handed out: 400 m, a stop from 320 km/h.
pub const AHEAD: usize = 200;
/// Gates handed out.
pub const GATES_AHEAD: usize = 6;
/// Gates kept.
const GATES: usize = 512;
/// Passes kept per gate.
const GATE_PASSES: usize = 4;
/// Brake onsets this close along the road belong to the same corner (m).
const SAME_CORNER: f32 = 40.0;
/// Below this the brake is off.
const BRAKE_OFF: f32 = 0.05;
/// From this the brakes are on.
const BRAKE_ON: f32 = 0.2;
/// The brakes must have been off this long before an onset counts (ms).
const BRAKE_FREE_MS: u32 = 1000;
/// Slowest speed at which braking marks a corner (m/s).
const GATE_SPEED: f32 = 12.0;
/// Least speed a corner takes off (m/s); less is a dab.
const GATE_DROP: f32 = 4.0;
/// Throttle that ends a corner once the brake is off.
const PICK_UP: f32 = 0.3;
/// Longest time from the brakes to the throttle (ms); after this it was a stop, not a corner.
const CORNER_MS: u32 = 15_000;
/// Half the stretch over which the road's own slope is taken (samples, 20 m).
const SLOPE_SPAN: u32 = 10;
/// Distance after which passing the start of a timed stretch again starts a new one (m).
const LAP_MIN: f32 = 300.0;

/// Bit of [`Sample::flags`]: the first sample of a pass, not joined to the one before.
const START: u8 = 1;

/// What the memory reads from one telemetry packet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fix {
    /// The game's clock (ms, wraps).
    pub time_ms: u32,
    /// World position (m): x right, y up, z forward at yaw 0.
    pub position: [f32; 3],
    /// Speed (m/s).
    pub speed: f32,
    /// Brake, 0 to 1.
    pub brake: f32,
    /// Throttle, 0 to 1.
    pub throttle: f32,
    /// Selected gear.
    pub gear: Gear,
    /// The car's ordinal.
    pub car: i32,
}

/// A point of the remembered road, seen from the car: x to the right, y up, z ahead along the
/// direction of travel (m).
///
/// Heights leave out the slope the car is on: a steady climb is level, and only a road that gets
/// steeper or falls away ahead shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RoadPoint {
    /// Metres to the right of the car.
    pub x: f32,
    /// Metres above the slope under the car.
    pub y: f32,
    /// Metres ahead of the car.
    pub z: f32,
    /// Brake there on the followed pass, 0 to 1.
    pub brake: f32,
    /// Throttle there on the followed pass, 0 to 1.
    pub throttle: f32,
}

/// A brake gate on the road ahead.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GateAhead {
    /// The same for one gate from packet to packet, until a rewind.
    pub id: usize,
    /// Where it stands on the followed pass, seen from the car.
    pub at: RoadPoint,
    /// The road's direction there against the car's, positive to the right (radians).
    pub turn: f32,
    /// Distance along the road (m).
    pub distance: f32,
    /// Two passes braked here within [`AGREE`] metres.
    pub solid: bool,
    /// Lowest gear of this car's best pass through the corner.
    pub gear: Option<u8>,
    /// Lowest speed of the best pass (m/s).
    pub apex_speed: f32,
}

/// One remembered place, 24 bytes.
#[derive(Debug, Clone, Copy)]
struct Sample {
    x: f32,
    y: f32,
    z: f32,
    /// Driving clock (ms).
    clock_ms: u32,
    /// The next older sample in the same hash bucket (0 = none).
    older: u32,
    brake: u8,
    throttle: u8,
    flags: u8,
}

impl Sample {
    const EMPTY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        clock_ms: 0,
        older: 0,
        brake: 0,
        throttle: 0,
        flags: START,
    };
}

/// A place on an earlier pass: between sample `id` and the next one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    id: u32,
    /// How far on toward the next sample, 0 to 1.
    part: f32,
}

/// An earlier pass at the car's place, while passes are compared.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    id: u32,
    distance_sq: f32,
}

/// How the car is moving along its own wake.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Travel {
    /// Driving on: samples are written.
    On,
    /// Going back over its own wake, now nearest to sample `to`. `reversed` once the driver did
    /// it in reverse gear, so it is not the game's rewind.
    Back { to: u32, reversed: bool },
    /// Off its wake in reverse gear: a new pass starts when it drives on.
    Off,
}

/// A corner being driven.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Corner {
    /// Nothing to remember until the brakes are off again.
    Busy,
    /// The brakes have been off since this time.
    Free { since_ms: u32 },
    /// Past the brake onset, before the throttle.
    In(Pass),
}

/// One pass through a corner.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pass {
    at: [f32; 3],
    way: [f32; 2],
    entry_speed: f32,
    apex_speed: f32,
    /// Lowest forward gear.
    gear: Option<u8>,
    car: i32,
    /// Driving clock at the brakes, and once remembered at the throttle (ms).
    clock_ms: u32,
}

impl Pass {
    const EMPTY: Self = Self {
        at: [0.0; 3],
        way: [0.0, 1.0],
        entry_speed: 0.0,
        apex_speed: 0.0,
        gear: None,
        car: 0,
        clock_ms: 0,
    };

    /// Distance of `point` along this pass's direction, and to its side (m).
    fn along(&self, point: [f32; 3]) -> (f32, f32) {
        let d = [point[0] - self.at[0], point[2] - self.at[2]];
        (dot(d, self.way), d[0] * self.way[1] - d[1] * self.way[0])
    }
}

/// A remembered brake point: the last passes through one corner.
#[derive(Debug, Clone, Copy)]
struct Gate {
    passes: [Pass; GATE_PASSES],
    count: usize,
}

impl Gate {
    const EMPTY: Self = Self {
        passes: [Pass::EMPTY; GATE_PASSES],
        count: 0,
    };

    fn passes(&self) -> &[Pass] {
        &self.passes[..self.count.min(GATE_PASSES)]
    }

    /// The fastest pass, the newest of equals.
    fn best(&self) -> Option<&Pass> {
        self.passes().iter().max_by(|a, b| {
            (a.apex_speed, a.clock_ms)
                .partial_cmp(&(b.apex_speed, b.clock_ms))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// The fastest pass of one car.
    fn best_of(&self, car: i32) -> Option<&Pass> {
        self.passes()
            .iter()
            .filter(|p| p.car == car)
            .max_by(|a, b| a.apex_speed.total_cmp(&b.apex_speed))
    }

    /// Whether another pass braked where the best one did.
    fn solid(&self) -> bool {
        self.best().is_some_and(|best| {
            let agree = self.passes().iter().filter(|p| best.along(p.at).0.abs() <= AGREE);
            agree.count() >= 2
        })
    }

    /// Adds a pass; when full, the oldest pass that is not the best makes room.
    fn add(&mut self, pass: Pass) {
        if self.count < GATE_PASSES {
            self.passes[self.count] = pass;
            self.count += 1;
            return;
        }
        let best = self.best().map_or(0, |b| b.clock_ms);
        let oldest = self
            .passes
            .iter_mut()
            .filter(|p| p.clock_ms != best)
            .min_by_key(|p| p.clock_ms);
        if let Some(slot) = oldest {
            *slot = pass;
        }
    }

    /// Forgets the passes driven after `clock_ms`.
    fn undo(&mut self, clock_ms: u32) {
        let mut kept = 0;
        for i in 0..self.count.min(GATE_PASSES) {
            if self.passes[i].clock_ms <= clock_ms {
                self.passes[kept] = self.passes[i];
                kept += 1;
            }
        }
        self.count = kept;
    }
}

/// The time gained or lost against the followed passes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Timing {
    /// Where the timed stretch began, and the direction there.
    origin: [f32; 3],
    way: [f32; 2],
    /// Metres driven since.
    driven: f32,
    /// Driving clock and the followed pass's clock at the last change of pass (ms).
    clock_ms: u32,
    pass_ms: f32,
    /// Gained or lost before that (ms).
    carried_ms: f32,
}

/// The road memory. See the module documentation.
#[derive(Debug, Clone)]
pub struct RoadMemory {
    samples: Box<[Sample]>,
    /// Newest sample in each hash bucket (0 = none).
    buckets: Box<[u32]>,
    /// The newest sample; samples are numbered from 1.
    newest: u32,
    /// The oldest sample still in the ring.
    oldest: u32,
    /// Driving time: stands still in a pause, wound back by a rewind (ms).
    clock_ms: u32,
    last: Option<Fix>,
    travel: Travel,
    /// Unit direction of travel in the ground plane (x, z), once the car has moved.
    way: Option<[f32; 2]>,
    /// Where `way` was last taken.
    turned_at: [f32; 2],
    corner: Corner,
    gates: Box<[Gate]>,
    gate_count: usize,
    place: Option<Place>,
    /// Newest sample when the passes here were last compared.
    picked_at: u32,
    timing: Option<Timing>,
    ahead: Box<[RoadPoint]>,
    ahead_count: usize,
    gates_ahead: [GateAhead; GATES_AHEAD],
    gates_ahead_count: usize,
}

impl Default for RoadMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl RoadMemory {
    /// An empty memory, with everything it will ever need allocated (1.7 MiB).
    #[must_use]
    pub fn new() -> Self {
        Self {
            samples: vec![Sample::EMPTY; CAPACITY].into_boxed_slice(),
            buckets: vec![0; BUCKETS].into_boxed_slice(),
            newest: 0,
            oldest: 1,
            clock_ms: 0,
            last: None,
            travel: Travel::On,
            way: None,
            turned_at: [0.0; 2],
            corner: Corner::Busy,
            gates: vec![Gate::EMPTY; GATES].into_boxed_slice(),
            gate_count: 0,
            place: None,
            picked_at: 0,
            timing: None,
            ahead: vec![RoadPoint::default(); AHEAD].into_boxed_slice(),
            ahead_count: 0,
            gates_ahead: [GateAhead::default(); GATES_AHEAD],
            gates_ahead_count: 0,
        }
    }

    /// Whether the car is on a road it has driven before, in the same direction.
    #[must_use]
    pub fn charted(&self) -> bool {
        self.place.is_some()
    }

    /// The followed pass ahead of the car, nearest first, one point every [`STEP`] metres.
    /// Empty on uncharted road.
    #[must_use]
    pub fn ahead(&self) -> &[RoadPoint] {
        self.ahead.get(..self.ahead_count).unwrap_or_default()
    }

    /// The brake gates on the road ahead, nearest first.
    #[must_use]
    pub fn gates(&self) -> &[GateAhead] {
        self.gates_ahead.get(..self.gates_ahead_count).unwrap_or_default()
    }

    /// Seconds lost (+) or gained (−) against the followed passes since the charted stretch or
    /// the lap began. `None` on uncharted road and while the car goes back.
    #[must_use]
    pub fn delta_s(&self) -> Option<f32> {
        let (timing, place) = (self.timing?, self.place?);
        (self.travel == Travel::On).then(|| self.delta_ms(&timing, place) * 1e-3)
    }

    /// Takes one packet.
    pub fn step(&mut self, fix: &Fix) {
        let Some(last) = self.last.replace(*fix) else {
            self.start_pass(fix);
            return;
        };
        let dt = fix.time_ms.wrapping_sub(last.time_ms);
        if dt <= PAUSE_MS {
            self.clock_ms = self.clock_ms.saturating_add(dt);
        }
        let moved = distance(last.position, fix.position);
        if fix.car != last.car {
            self.start_pass(fix);
        } else if moved > JUMP {
            self.jump(fix);
        } else {
            match self.travel {
                Travel::On => self.drive_on(fix),
                Travel::Back { to, reversed } => {
                    self.go_back(fix, to, reversed || fix.gear == Gear::Reverse);
                }
                Travel::Off if fix.gear == Gear::Reverse => {}
                Travel::Off => self.start_pass(fix),
            }
        }
        self.drive_corner(fix);
        self.follow(fix, moved);
        self.look_ahead(fix);
    }

    // ------------------------------------------------------------ samples

    fn valid(&self, id: u32) -> bool {
        id >= self.oldest && id <= self.newest
    }

    fn sample(&self, id: u32) -> Option<&Sample> {
        if self.valid(id) {
            self.samples.get(slot(id))
        } else {
            None
        }
    }

    /// The sample after `id` on the same pass.
    fn next(&self, id: u32) -> Option<&Sample> {
        self.sample(id.wrapping_add(1)).filter(|s| s.flags & START == 0)
    }

    /// The sample before `id` on the same pass.
    fn previous(&self, id: u32) -> Option<&Sample> {
        self.sample(id)
            .filter(|s| s.flags & START == 0)
            .and_then(|_| self.sample(id.wrapping_sub(1)))
    }

    /// Unit direction of the pass at `id`.
    fn way_at(&self, id: u32) -> Option<[f32; 2]> {
        let here = self.sample(id)?;
        let from = self.previous(id).unwrap_or(here);
        let to = self.next(id).unwrap_or(here);
        unit([to.x - from.x, to.z - from.z])
    }

    fn push(&mut self, mut sample: Sample) {
        let id = self.newest.saturating_add(1);
        if let Some(head) = self.buckets.get_mut(bucket(sample.x, sample.z)) {
            sample.older = *head;
            *head = id;
        }
        if let Some(cell) = self.samples.get_mut(slot(id)) {
            *cell = sample;
        }
        self.newest = id;
        self.oldest = self.oldest.max(id.saturating_sub(CAPACITY as u32 - 1));
    }

    /// Forgets every sample after `id`, newest first, and unhooks each from its bucket.
    fn cut_back_to(&mut self, id: u32) {
        while self.newest > id && self.newest >= self.oldest {
            if let Some(s) = self.samples.get(slot(self.newest)).copied() {
                if let Some(head) = self.buckets.get_mut(bucket(s.x, s.z)) {
                    *head = s.older;
                }
            }
            self.newest -= 1;
        }
        self.picked_at = self.picked_at.min(self.newest);
    }

    // ------------------------------------------------------------ writing

    /// Starts a pass at the car, joined to nothing.
    fn start_pass(&mut self, fix: &Fix) {
        self.travel = Travel::On;
        self.way = None;
        self.turned_at = ground(fix.position);
        self.corner = Corner::Busy;
        self.leave_road();
        self.push(sample_at(fix, fix.position, self.clock_ms, START));
    }

    /// Writes the road driven since the last sample, until the car turns back on it.
    fn drive_on(&mut self, fix: &Fix) {
        let Some(tail) = self.sample(self.newest).copied() else {
            self.start_pass(fix);
            return;
        };
        let here = ground(fix.position);
        let reversed = fix.gear == Gear::Reverse;
        if let Some(way) = unit_beyond(sub(here, self.turned_at), TURN) {
            let back = self.way_at(self.newest).is_some_and(|run| dot(run, way) < -0.5);
            if back {
                self.travel = Travel::Back {
                    to: self.newest,
                    reversed,
                };
                return;
            }
            if reversed {
                self.travel = Travel::Off;
                return;
            }
            self.way = Some(way);
            self.turned_at = here;
        }
        if reversed {
            return;
        }
        let d = sub(here, [tail.x, tail.z]);
        let length = dot(d, d).sqrt();
        let steps = (length / STEP) as u32;
        let waited = self.clock_ms.saturating_sub(tail.clock_ms) as f32;
        for i in 1..=steps {
            let k = i as f32 * STEP / length;
            let at = [
                tail.x + d[0] * k,
                tail.y + (fix.position[1] - tail.y) * k,
                tail.z + d[1] * k,
            ];
            let clock = tail.clock_ms.saturating_add((waited * k) as u32);
            self.push(sample_at(fix, at, clock, 0));
        }
    }

    /// The car goes back over its own wake: nothing is written until it drives on past the
    /// place it went back to. Off its wake it starts a new pass, and nothing is undone.
    fn go_back(&mut self, fix: &Fix, from: u32, reversed: bool) {
        let here = ground(fix.position);
        if let (Some(at), Some(run)) = (self.sample(from).copied(), self.way_at(from)) {
            self.way = Some(run);
            let on = unit_beyond(sub(here, [at.x, at.z]), STEP).is_some_and(|way| dot(run, way) > 0.5);
            if on && fix.gear != Gear::Reverse {
                if !reversed && self.newest - from >= REWIND_MIN {
                    self.rewind_to(from);
                } else {
                    self.cut_back_to(from);
                }
                self.travel = Travel::On;
                self.turned_at = here;
                return;
            }
        }
        match self.on_wake(from, WINDOW, here) {
            Some(to) => self.travel = Travel::Back { to, reversed },
            None if fix.gear == Gear::Reverse => self.travel = Travel::Off,
            None => self.start_pass(fix),
        }
    }

    /// The car is not where driving took it. Back on its own wake it was rewound; anywhere else,
    /// and at the start of the pass, it starts a new one.
    fn jump(&mut self, fix: &Fix) {
        let here = ground(fix.position);
        let restarted = |to: u32| (0..RESTART).any(|i| self.previous(to.saturating_sub(i)).is_none());
        match self.on_wake(self.newest, REWIND_MAX, here).filter(|&to| !restarted(to)) {
            Some(to) => {
                let back = self.newest - to;
                self.rewind_to(to);
                self.travel = Travel::On;
                self.way = self.way_at(to);
                self.turned_at = here;
                // The followed pass has a sample every STEP metres too.
                if let Some(place) = &mut self.place {
                    place.id = place.id.saturating_sub(back);
                }
            }
            None => self.start_pass(fix),
        }
    }

    /// The sample of the current pass nearest to `here`, among `from` and the `back` samples
    /// before it, if the car is on its wake there.
    fn on_wake(&self, from: u32, back: u32, here: [f32; 2]) -> Option<u32> {
        let mut best: Option<(u32, f32)> = None;
        for id in (from.saturating_sub(back)..=from).rev() {
            let Some(s) = self.sample(id) else { break };
            let d = sub([s.x, s.z], here);
            let d = dot(d, d);
            if d <= ON_WAKE * ON_WAKE && best.is_none_or(|(_, b)| d < b) {
                best = Some((id, d));
            }
            if s.flags & START != 0 {
                break;
            }
        }
        best.map(|(id, _)| id)
    }

    /// Takes back everything after sample `id`: the road, the corners and the time.
    fn rewind_to(&mut self, id: u32) {
        let clock_ms = self.sample(id).map_or(self.clock_ms, |s| s.clock_ms);
        self.cut_back_to(id);
        self.clock_ms = clock_ms;
        self.corner = Corner::Busy;
        self.forget_corners_after(clock_ms);
        self.timing = self.timing.filter(|t| t.clock_ms <= clock_ms);
    }

    // ------------------------------------------------------------ corners

    /// Watches the brakes: an onset after [`BRAKE_FREE_MS`] without them opens a corner, the
    /// throttle closes it.
    fn drive_corner(&mut self, fix: &Fix) {
        let (Travel::On, Some(way)) = (self.travel, self.way) else {
            self.corner = Corner::Busy;
            return;
        };
        let gear = match fix.gear {
            Gear::Forward(n) => Some(n),
            Gear::Reverse | Gear::Neutral => None,
        };
        self.corner = match self.corner {
            Corner::Busy if fix.brake < BRAKE_OFF => Corner::Free {
                since_ms: self.clock_ms,
            },
            Corner::Busy => Corner::Busy,
            Corner::Free { since_ms } if fix.brake >= BRAKE_ON => {
                let rested = self.clock_ms.saturating_sub(since_ms) >= BRAKE_FREE_MS;
                if rested && fix.speed >= GATE_SPEED {
                    Corner::In(Pass {
                        at: fix.position,
                        way,
                        entry_speed: fix.speed,
                        apex_speed: fix.speed,
                        gear,
                        car: fix.car,
                        clock_ms: self.clock_ms,
                    })
                } else {
                    Corner::Busy
                }
            }
            Corner::Free { since_ms } => Corner::Free { since_ms },
            Corner::In(mut pass) => {
                pass.apex_speed = pass.apex_speed.min(fix.speed);
                // Neutral passes by in every gear change and is not the corner's gear.
                pass.gear = pass.gear.into_iter().chain(gear).min();
                if fix.brake < BRAKE_OFF && fix.throttle >= PICK_UP {
                    if pass.entry_speed - pass.apex_speed >= GATE_DROP {
                        pass.clock_ms = self.clock_ms;
                        self.remember(pass);
                    }
                    Corner::Free {
                        since_ms: self.clock_ms,
                    }
                } else if self.clock_ms.saturating_sub(pass.clock_ms) > CORNER_MS {
                    Corner::Busy
                } else {
                    Corner::In(pass)
                }
            }
        };
    }

    /// Adds a pass to the gate it belongs to, or makes a gate for it.
    fn remember(&mut self, pass: Pass) {
        let mut nearest: Option<(usize, f32)> = None;
        for (i, gate) in self.gates.iter().take(self.gate_count).enumerate() {
            let Some(best) = gate.best() else { continue };
            let (along, side) = best.along(pass.at);
            let here = side.abs() <= NEAR
                && along.abs() <= SAME_CORNER
                && (best.at[1] - pass.at[1]).abs() <= LEVEL
                && dot(best.way, pass.way) >= SAME_WAY;
            if here && nearest.is_none_or(|(_, d)| along.abs() < d) {
                nearest = Some((i, along.abs()));
            }
        }
        if let Some(gate) = nearest.and_then(|(i, _)| self.gates.get_mut(i)) {
            gate.add(pass);
            return;
        }
        let mut gate = Gate::EMPTY;
        gate.add(pass);
        let i = if self.gate_count < GATES {
            self.gate_count += 1;
            self.gate_count - 1
        } else {
            // Full: the gate nobody has driven for longest makes room.
            let age = |g: &Gate| g.passes().iter().map(|p| p.clock_ms).max().unwrap_or(0);
            let oldest = self.gates.iter().enumerate().min_by_key(|(_, g)| age(g));
            oldest.map_or(0, |(i, _)| i)
        };
        if let Some(cell) = self.gates.get_mut(i) {
            *cell = gate;
        }
    }

    /// Forgets the corners driven after `clock_ms`.
    fn forget_corners_after(&mut self, clock_ms: u32) {
        let mut kept = 0;
        for i in 0..self.gate_count {
            self.gates[i].undo(clock_ms);
            if self.gates[i].count > 0 {
                self.gates.swap(kept, i);
                kept += 1;
            }
        }
        self.gate_count = kept;
    }

    // ------------------------------------------------------------ localising

    /// Off the remembered road.
    fn leave_road(&mut self) {
        self.place = None;
        self.timing = None;
        self.ahead_count = 0;
        self.gates_ahead_count = 0;
        // Look for the road again at the next sample, not in this packet.
        self.picked_at = self.newest;
    }

    /// Follows the matched pass, and compares the passes here again now and then.
    fn follow(&mut self, fix: &Fix, moved: f32) {
        let Some(way) = self.way else {
            self.leave_road();
            return;
        };
        if let (Travel::On, Some(timing)) = (self.travel, &mut self.timing) {
            timing.driven += if moved <= JUMP { moved } else { 0.0 };
        }
        let followed = self.place.and_then(|p| self.nearest_round(p.id, fix.position, way));
        let due = match followed {
            Some(_) => self.newest.saturating_sub(self.picked_at) >= REPICK,
            None => self.newest != self.picked_at,
        };
        let mut place = followed;
        if due {
            self.picked_at = self.newest;
            if let Some(best) = self.best_pass(fix.position, way) {
                let faster = followed.is_none_or(|f| {
                    let (now, new) = (self.pace(f.id), self.pace(best));
                    best.abs_diff(f.id) > WAKE / 2 && (now.0 < LONG_ENOUGH || new.1 < now.1 * FASTER)
                });
                if faster {
                    place = self.nearest_round(best, fix.position, way).or(followed);
                }
            }
        }
        let Some(place) = place else {
            if self.place.is_some() {
                self.leave_road();
            }
            return;
        };
        self.time(place, followed, fix.position, way);
        self.place = Some(place);
    }

    /// The nearest place within [`WINDOW`] samples of `id` that is this road: close, level and
    /// the same way.
    fn nearest_round(&self, id: u32, position: [f32; 3], way: [f32; 2]) -> Option<Place> {
        let last = self.newest.saturating_sub(WAKE).min(id.saturating_add(WINDOW));
        let first = self.oldest.max(id.saturating_sub(WINDOW));
        let mut best: Option<(u32, f32)> = None;
        for i in first..=last {
            let Some(s) = self.sample(i) else { continue };
            let d = ground_sq(s, position);
            if d <= KEEP * KEEP && best.is_none_or(|(_, b)| d < b) && self.same_road(i, s, position, way) {
                best = Some((i, d));
            }
        }
        best.and_then(|(i, _)| self.place_on(i, position))
    }

    fn same_road(&self, id: u32, s: &Sample, position: [f32; 3], way: [f32; 2]) -> bool {
        (s.y - position[1]).abs() <= LEVEL && self.way_at(id).is_some_and(|w| dot(w, way) >= SAME_WAY)
    }

    /// Projects the car onto the pass next to sample `id`: `None` before its first sample and
    /// past its last, where the pass says nothing about the road or the time.
    fn place_on(&self, id: u32, position: [f32; 3]) -> Option<Place> {
        let here = self.sample(id)?;
        let part = |from: &Sample, to: &Sample| {
            let d = [to.x - from.x, to.z - from.z];
            dot([position[0] - from.x, position[2] - from.z], d) / dot(d, d).max(1e-6)
        };
        let next = self.next(id);
        if let Some(t) = next.map(|next| part(here, next)).filter(|t| *t >= 0.0) {
            return Some(Place { id, part: t.min(1.0) });
        }
        let t = part(self.previous(id)?, here);
        (next.is_some() || t <= 1.0).then(|| Place {
            id: id - 1,
            part: t.clamp(0.0, 1.0),
        })
    }

    /// The pass at the car's place that was fastest over the road ahead: its nearest sample.
    fn best_pass(&self, position: [f32; 3], way: [f32; 2]) -> Option<u32> {
        let mut found = [Candidate {
            id: 0,
            distance_sq: f32::MAX,
        }; PASSES];
        let mut count = 0;
        let cell = |v: f32| (v / CELL).floor() as i32;
        for cx in cell(position[0] - NEAR)..=cell(position[0] + NEAR) {
            for cz in cell(position[2] - NEAR)..=cell(position[2] + NEAR) {
                let mut id = self.buckets.get(bucket_of(cx, cz)).copied().unwrap_or(0);
                for _ in 0..CHAIN_MAX {
                    let Some(s) = self.sample(id) else { break };
                    let d = ground_sq(s, position);
                    let earlier = id <= self.newest.saturating_sub(WAKE);
                    if earlier && d <= NEAR * NEAR && self.same_road(id, s, position, way) {
                        count = keep_nearest(&mut found, count, id, d);
                    }
                    id = s.older;
                }
            }
        }
        let mut best: Option<(u32, u32, f32)> = None;
        for c in found.iter().take(count) {
            let (length, pace) = self.pace(c.id);
            let better = best.is_none_or(|(_, l, p)| match (length >= LONG_ENOUGH, l >= LONG_ENOUGH) {
                (true, true) => pace < p,
                (false, false) => length > l,
                (long, _) => long,
            });
            if better {
                best = Some((c.id, length, pace));
            }
        }
        best.filter(|&(_, length, _)| length > 0).map(|(id, ..)| id)
    }

    /// Road ahead of `id` on its pass (samples, at most [`PACE_SPAN`]) and the time it took per
    /// sample (ms).
    fn pace(&self, id: u32) -> (u32, f32) {
        let Some(from) = self.sample(id) else {
            return (0, f32::MAX);
        };
        let mut length = 0;
        let mut to = from;
        while length < PACE_SPAN {
            let Some(next) = self.next(id + length) else { break };
            to = next;
            length += 1;
        }
        let took = to.clock_ms.saturating_sub(from.clock_ms) as f32;
        (length, if length == 0 { f32::MAX } else { took / length as f32 })
    }

    // ------------------------------------------------------------ timing

    /// The followed pass's clock at a place (ms).
    fn pass_ms(&self, place: Place) -> f32 {
        let Some(here) = self.sample(place.id) else {
            return 0.0;
        };
        let span = self
            .next(place.id)
            .map_or(0, |n| n.clock_ms.saturating_sub(here.clock_ms));
        here.clock_ms as f32 + span as f32 * place.part
    }

    fn delta_ms(&self, timing: &Timing, place: Place) -> f32 {
        let mine = self.clock_ms.saturating_sub(timing.clock_ms) as f32;
        timing.carried_ms + mine - (self.pass_ms(place) - timing.pass_ms)
    }

    /// Keeps the delta running: from zero where the charted stretch or a new lap begins, and
    /// without a step when another pass is followed.
    fn time(&mut self, place: Place, followed: Option<Place>, position: [f32; 3], way: [f32; 2]) {
        let fresh = Timing {
            origin: position,
            way,
            driven: 0.0,
            clock_ms: self.clock_ms,
            pass_ms: self.pass_ms(place),
            carried_ms: 0.0,
        };
        self.timing = Some(match (self.timing, followed) {
            (Some(t), _)
                if t.driven > LAP_MIN && distance(t.origin, position) <= NEAR && dot(t.way, way) >= SAME_WAY =>
            {
                fresh
            }
            (Some(t), Some(f)) if f != place => Timing {
                origin: t.origin,
                way: t.way,
                driven: t.driven,
                carried_ms: self.delta_ms(&t, f),
                ..fresh
            },
            (Some(t), Some(_)) => t,
            _ => fresh,
        });
    }

    // ------------------------------------------------------------ the road ahead

    /// Lays the followed pass and its gates out as seen from the car.
    fn look_ahead(&mut self, fix: &Fix) {
        self.ahead_count = 0;
        self.gates_ahead_count = 0;
        let (Some(place), Some(way)) = (self.place, self.way) else {
            return;
        };
        let (level, slope) = self.slope_at(place);
        let seen = |[x, y, z]: [f32; 3], driven: f32| {
            let d = [x - fix.position[0], z - fix.position[2]];
            RoadPoint {
                x: d[0] * way[1] - d[1] * way[0],
                y: y - level - slope * driven,
                z: dot(d, way),
                ..RoadPoint::default()
            }
        };
        let mut count = 0;
        while count < AHEAD {
            let Some(s) = self.next(place.id + count as u32) else {
                break;
            };
            let point = RoadPoint {
                brake: f32::from(s.brake) / 255.0,
                throttle: f32::from(s.throttle) / 255.0,
                ..seen([s.x, s.y, s.z], (count as f32 + 1.0 - place.part) * STEP)
            };
            if let Some(cell) = self.ahead.get_mut(count) {
                *cell = point;
            }
            count += 1;
        }
        self.ahead_count = count;

        let reach = AHEAD as f32 * STEP;
        for (id, gate) in self.gates.iter().take(self.gate_count).enumerate() {
            let Some(best) = gate.best() else { continue };
            if distance(best.at, fix.position) > reach + NEAR {
                continue;
            }
            let Some(on) = self.on_road(place.id, count as u32, best) else {
                continue;
            };
            let distance = (on.id.wrapping_sub(place.id) as i32 as f32 + on.part - place.part) * STEP;
            if distance <= 0.0 {
                continue;
            }
            let there = self.way_at(on.id).unwrap_or(way);
            let gate = GateAhead {
                id,
                at: seen(self.position_at(on), distance),
                turn: (there[0] * way[1] - there[1] * way[0]).atan2(dot(there, way)),
                distance,
                solid: gate.solid(),
                gear: gate.best_of(fix.car).and_then(|p| p.gear),
                apex_speed: best.apex_speed,
            };
            self.gates_ahead_count = insert_nearest(&mut self.gates_ahead, self.gates_ahead_count, gate);
        }
    }

    /// The place's position on its pass.
    fn position_at(&self, place: Place) -> [f32; 3] {
        let Some(from) = self.sample(place.id) else {
            return [0.0; 3];
        };
        let to = self.next(place.id).unwrap_or(from);
        let at = |a: f32, b: f32| a + (b - a) * place.part;
        [at(from.x, to.x), at(from.y, to.y), at(from.z, to.z)]
    }

    /// The road's height at a place and its slope there (metres up per metre driven).
    fn slope_at(&self, place: Place) -> (f32, f32) {
        let height = self.position_at(place)[1];
        let (mut low, mut back) = (height, 0);
        while back < SLOPE_SPAN {
            let Some(s) = self.previous(place.id - back) else { break };
            (low, back) = (s.y, back + 1);
        }
        let (mut high, mut on) = (height, 0);
        while on < SLOPE_SPAN {
            let Some(s) = self.next(place.id + on) else { break };
            (high, on) = (s.y, on + 1);
        }
        let run = (back + on) as f32 * STEP;
        (height, if run > 0.0 { (high - low) / run } else { 0.0 })
    }

    /// Where the followed pass comes to a gate, at most `count` samples after `id`.
    fn on_road(&self, id: u32, count: u32, gate: &Pass) -> Option<Place> {
        let mut best: Option<(u32, f32)> = None;
        for i in id..=id.saturating_add(count) {
            let Some(s) = self.sample(i) else { break };
            let d = ground_sq(s, gate.at);
            if d <= NEAR * NEAR && best.is_none_or(|(_, b)| d < b) && self.same_road(i, s, gate.at, gate.way) {
                best = Some((i, d));
            }
        }
        best.and_then(|(i, _)| self.place_on(i, gate.at))
    }
}

/// Puts a sample into the list of passes: the nearest sample stands for its pass.
fn keep_nearest(found: &mut [Candidate; PASSES], count: usize, id: u32, distance_sq: f32) -> usize {
    if let Some(same) = found.iter_mut().take(count).find(|c| c.id.abs_diff(id) <= WAKE / 2) {
        if distance_sq < same.distance_sq {
            *same = Candidate { id, distance_sq };
        }
        return count;
    }
    match found.get_mut(count) {
        Some(cell) => {
            *cell = Candidate { id, distance_sq };
            count + 1
        }
        None => count,
    }
}

/// Inserts a gate in order of distance; the farthest falls off a full list.
fn insert_nearest(list: &mut [GateAhead; GATES_AHEAD], count: usize, gate: GateAhead) -> usize {
    let at = list
        .iter()
        .take(count)
        .position(|g| g.distance > gate.distance)
        .unwrap_or(count);
    if at >= GATES_AHEAD {
        return count;
    }
    let count = (count + 1).min(GATES_AHEAD);
    list[at..count].rotate_right(1);
    list[at] = gate;
    count
}

fn sample_at(fix: &Fix, position: [f32; 3], clock_ms: u32, flags: u8) -> Sample {
    Sample {
        x: position[0],
        y: position[1],
        z: position[2],
        clock_ms,
        older: 0,
        brake: to_byte(fix.brake),
        throttle: to_byte(fix.throttle),
        flags,
    }
}

fn slot(id: u32) -> usize {
    id as usize % CAPACITY
}

fn bucket(x: f32, z: f32) -> usize {
    bucket_of((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

fn bucket_of(cx: i32, cz: i32) -> usize {
    let h = (cx as u32).wrapping_mul(0x9E37_79B1) ^ (cz as u32).wrapping_mul(0x85EB_CA77);
    (h.wrapping_mul(0xC2B2_AE3D) >> (32 - BUCKET_BITS)) as usize
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

/// A position seen from above: x and z.
fn ground(p: [f32; 3]) -> [f32; 2] {
    [p[0], p[2]]
}

fn unit(v: [f32; 2]) -> Option<[f32; 2]> {
    unit_beyond(v, 1e-3)
}

/// The unit vector of `v`, or `None` when it is shorter than `least`.
fn unit_beyond(v: [f32; 2], least: f32) -> Option<[f32; 2]> {
    let length = dot(v, v).sqrt();
    (length >= least && length.is_finite()).then(|| [v[0] / length, v[1] / length])
}

/// Distance in the ground plane (m).
fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[2] - b[2]];
    dot(d, d).sqrt()
}

fn ground_sq(s: &Sample, p: [f32; 3]) -> f32 {
    let d = [s.x - p[0], s.z - p[2]];
    dot(d, d)
}

fn to_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests;
