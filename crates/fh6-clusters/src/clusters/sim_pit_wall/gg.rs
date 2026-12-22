//! The g-g recorder: where the car's acceleration has been, and how far it has gone.
//!
//! - [`Trace`]: the places the pen has been, one dot each, in the speed band of its last visit.
//!   The paper keeps the last [`DOTS`] of them, which is all of a lap.
//! - [`Trail`]: the pen's last half second.
//! - [`Envelope`]: the furthest the car has held in each of 24 directions.
//! - [`Maxima`]: the largest G held to the left, to the right, under braking and on power.
//! - [`Push`]: which edges have just moved out, and by how much.
//!
//! The trace, the envelope and the maxima are one car's [`Paper`]. The rest is the machine's.
//!
//! All G is the car's own acceleration in g, seen from above: x to the right, y forwards. It is
//! not the force the driver feels, which points the other way.
//!
//! What grows a held value: three samples in a row, on their own packets, that all reach it, and
//! never further than the pen is drawn. A kerb strike or a crash holds growth off for half a
//! second, because an edge never shrinks again until the car changes. The pen is up for as long,
//! so a crash leaves no dots either.
use fh6_kit::{vec2, SpeedUnit, Vec2};
use std::f32::consts::TAU;

/// Directions in the envelope, 15 degrees each, clockwise from straight ahead.
pub(super) const SECTORS: usize = 24;
/// The recorder looks at the pen once in this time (s).
const BIN_S: f32 = 1.0 / 64.0;
/// Dots that the paper keeps.
pub(super) const DOTS: usize = 256;
/// A place has this radius (share of the full scale): 4.6 px on the diagram, for rings 6.4 px
/// wide, so that rings stay rings where the pen moves slowly or goes over its own line.
const DOT_APART: f32 = 0.0325;
/// Points in the trail: half a second.
pub(super) const TRAIL: usize = 32;
/// Samples in a row that must reach a value before it counts as held.
const HELD_SAMPLES: usize = 3;
/// More than this is a crash or a bad packet, not grip (g).
const PLAUSIBLE_G: f32 = 3.5;
/// A step between two samples that no tyre makes: a kerb, a landing or a wall (g).
const HIT_STEP_G: f32 = 1.0;
/// Nothing grows for this long after a hit (s).
const HIT_QUIET_S: f32 = 0.5;
/// An edge this quiet starts a new push when it moves again (s).
const NEW_PUSH_S: f32 = 1.0;
/// An edge under this is still being found, so its growth is no news (g).
const ESTABLISHED_G: f32 = 0.3;
/// The smallest gain worth showing (g).
const GAIN_MIN_G: f32 = 0.02;
/// How long a moved edge stays lit, steady, and then how long it takes to fade (s).
const GAIN_HOLD_S: f32 = 1.5;
const GAIN_FADE_S: f32 = 0.15;
/// The diagram's full scale, and where the envelope makes it step to the wide one (g).
const SCALE_G: f32 = 2.0;
const WIDE_SCALE_G: f32 = 3.0;
const WIDE_FROM_G: f32 = 1.9;
/// Where the trace's speed bands start, in the unit on show.
const MPH_BANDS: [f32; 4] = [35.0, 65.0, 95.0, 125.0];
const KMH_BANDS: [f32; 4] = [60.0, 100.0, 150.0, 200.0];

/// `v`, or 0 when it is not finite.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// A G vector with any broken part at 0.
fn finite_g(g: Vec2) -> Vec2 {
    vec2(finite(g.x), finite(g.y))
}

/// The speeds where the trace's colour bands start, in the unit on show.
pub(super) fn speed_bands(unit: SpeedUnit) -> [f32; 4] {
    match unit {
        SpeedUnit::Mph => MPH_BANDS,
        SpeedUnit::Kmh => KMH_BANDS,
    }
}

/// The colour band (0 to 4) of a speed in the unit on show.
pub(super) fn speed_band(speed: f32, unit: SpeedUnit) -> u8 {
    speed_bands(unit).iter().map(|&from| u8::from(speed >= from)).sum()
}

/// The envelope sector that `g` points into.
pub(super) fn sector(g: Vec2) -> usize {
    let turn = (g.x.atan2(g.y) / TAU).rem_euclid(1.0);
    ((turn * SECTORS as f32) as usize).min(SECTORS - 1)
}

/// The unit vector through the middle of a sector (x to the right, y forwards).
pub(super) fn sector_direction(sector: usize) -> Vec2 {
    let turn = (sector as f32 + 0.5) / SECTORS as f32 * TAU;
    vec2(turn.sin(), turn.cos())
}

/// Cuts frames into bins of 1/64 s, so a recording is the same at 60, 120 and 144 Hz.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct BinClock {
    /// Time already in the open bin (s).
    open: f32,
}

impl BinClock {
    /// Advances by `dt`. Returns where in this frame each finished bin closed, from 0 (the last
    /// frame) to 1 (this one).
    fn advance(&mut self, dt: f32) -> impl Iterator<Item = f32> {
        let dt = finite(dt).clamp(0.0, TRAIL as f32 * BIN_S);
        let open = self.open;
        let closed = if dt > 0.0 { ((open + dt) / BIN_S).floor() } else { 0.0 };
        self.open = (open + dt - closed * BIN_S).clamp(0.0, BIN_S);
        (1..=closed as u32).map(move |i| ((i as f32 * BIN_S - open) / dt).clamp(0.0, 1.0))
    }
}

/// The newest `N` of what is pushed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Newest<T, const N: usize> {
    items: [T; N],
    next: usize,
    len: usize,
}

impl<T: Copy + Default, const N: usize> Default for Newest<T, N> {
    fn default() -> Self {
        Self {
            items: [T::default(); N],
            next: 0,
            len: 0,
        }
    }
}

impl<T: Copy, const N: usize> Newest<T, N> {
    /// Adds `item` as the newest. It takes the place of the oldest once there are `N`.
    pub fn push(&mut self, item: T) {
        self.items[self.next] = item;
        self.next = (self.next + 1) % N;
        self.len = (self.len + 1).min(N);
    }

    /// The index of the item that is `back` steps older than the newest.
    fn index(&self, back: usize) -> usize {
        (self.next + N - 1 - back) % N
    }

    /// Makes the item that is `back` steps older than the newest the newest, and returns it.
    fn renew(&mut self, back: usize) -> &mut T {
        for older in (1..=back).rev() {
            let (from, to) = (self.index(older), self.index(older - 1));
            self.items.swap(from, to);
        }
        let newest = self.index(0);
        &mut self.items[newest]
    }

    /// The items from the newest to the oldest.
    pub fn newest_first(&self) -> impl Iterator<Item = &T> {
        (0..self.len).map(|back| &self.items[self.index(back)])
    }
}

/// The pen's places in the last half second, one for each bin.
pub(super) type Trail = Newest<Vec2, TRAIL>;

/// One dot of the trace.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Dot {
    /// Where the pen stood.
    pub g: Vec2,
    /// The speed band, 0 to 4.
    pub band: u8,
}

/// The places the pen has been, in the order of its last visits.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Trace {
    dots: Newest<Dot, DOTS>,
}

impl Trace {
    /// The dots from the newest to the oldest, at most [`DOTS`].
    pub fn newest_first(&self) -> impl Iterator<Item = &Dot> {
        self.dots.newest_first()
    }

    /// The pen is at `dot`, on a paper that ends at `full` g. A place it has not been before gets
    /// the dot. One that has a dot keeps it, and gives it the new visit's speed. So a rough
    /// straight, whose G wanders over the same few places, does not push the corners off the
    /// paper.
    fn mark(&mut self, dot: Dot, full: f32) {
        let on_paper = dot.g.x.abs().max(dot.g.y.abs()) <= full;
        let here = |d: &Dot| (dot.g - d.g).length() < DOT_APART * full;
        if !on_paper {
            return;
        }
        let place = self.newest_first().position(here);
        match place {
            // Still at the place of the last dot.
            Some(0) => {}
            Some(back) => self.dots.renew(back).band = dot.band,
            None => self.dots.push(dot),
        }
    }
}

/// The furthest the car has held in each direction (g).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Envelope {
    edge: [f32; SECTORS],
}

impl Envelope {
    /// The held radius of each sector (g).
    pub fn edges(&self) -> &[f32; SECTORS] {
        &self.edge
    }

    /// The diagram's full scale (g). It steps once, when the car holds more than the narrow
    /// scale has room for, and stays there until the car changes.
    pub fn full_scale(&self) -> f32 {
        if self.edge.iter().any(|&r| r > WIDE_FROM_G) {
            WIDE_SCALE_G
        } else {
            SCALE_G
        }
    }
}

/// A side of the g-g diagram, in the channel table's row order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
    Braking,
    Power,
}

impl Side {
    /// The table's rows.
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Braking, Self::Power];

    /// How much of `g` is on this side (never negative).
    pub fn part(self, g: Vec2) -> f32 {
        match self {
            Self::Left => -g.x,
            Self::Right => g.x,
            Self::Braking => -g.y,
            Self::Power => g.y,
        }
        .max(0.0)
    }
}

/// The largest G held on each side.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Maxima {
    held: [f32; Side::ALL.len()],
}

impl Maxima {
    /// The largest G held on `side`.
    pub fn of(&self, side: Side) -> f32 {
        self.held[side as usize]
    }
}

/// What the recorder has written down about one car.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Paper {
    pub trace: Trace,
    pub envelope: Envelope,
    pub maxima: Maxima,
}

/// Decides when a raw sample is grip that the car held.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Gate {
    raw: [Vec2; HELD_SAMPLES],
    filled: usize,
    /// Time left without growth after a hit (s).
    quiet: f32,
}

impl Gate {
    /// Takes one raw sample. Returns true when the last three can grow a held value.
    fn sample(&mut self, raw: Vec2) -> bool {
        let step = (raw - self.raw[0]).length();
        if raw.length() > PLAUSIBLE_G || (self.filled > 0 && step > HIT_STEP_G) {
            self.quiet = HIT_QUIET_S;
            self.filled = 0;
        }
        self.raw.rotate_right(1);
        self.raw[0] = raw;
        self.filled = (self.filled + 1).min(HELD_SAMPLES);
        self.filled == HELD_SAMPLES && self.quiet <= 0.0
    }

    /// The smallest of the last three samples, measured by `of`.
    fn held(&self, of: impl Fn(Vec2) -> f32) -> f32 {
        self.raw.iter().map(|&g| of(g)).fold(f32::MAX, f32::min)
    }
}

/// The edges that have moved out lately.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Push {
    /// Where each edge stood when its push began (g), and how long ago it last moved (s).
    from: [f32; SECTORS],
    since: [f32; SECTORS],
    /// The largest gain of the push on show (g), and how long ago an edge last moved (s).
    gain: f32,
    gain_since: f32,
}

impl Default for Push {
    fn default() -> Self {
        Self {
            from: [0.0; SECTORS],
            since: [f32::MAX; SECTORS],
            gain: 0.0,
            gain_since: f32::MAX,
        }
    }
}

/// How brightly something lit `since` seconds ago still shows: steady, then a short fade.
fn afterglow(since: f32) -> f32 {
    (1.0 - (since - GAIN_HOLD_S) / GAIN_FADE_S).clamp(0.0, 1.0)
}

impl Push {
    /// How brightly a sector's moved edge shows (0 to 1).
    pub fn light(&self, sector: usize, envelope: &Envelope) -> f32 {
        let (from, edge) = (self.from[sector], envelope.edge[sector]);
        if from >= ESTABLISHED_G && edge - from >= GAIN_MIN_G {
            afterglow(self.since[sector])
        } else {
            0.0
        }
    }

    /// Where a sector's edge stood before its last push (g).
    pub fn was(&self, sector: usize) -> f32 {
        self.from[sector]
    }

    /// The gain tag: the largest gain of the push (g) and how brightly it shows (0 to 1).
    pub fn tag(&self) -> Option<(f32, f32)> {
        let light = afterglow(self.gain_since);
        (self.gain >= GAIN_MIN_G && light > 0.0).then_some((self.gain, light))
    }

    fn age(&mut self, dt: f32) {
        for since in &mut self.since {
            *since += dt;
        }
        self.gain_since += dt;
        if afterglow(self.gain_since) <= 0.0 {
            self.gain = 0.0;
        }
    }

    /// Notes that `sector` moved out from `old` to `new`.
    fn moved(&mut self, sector: usize, old: f32, new: f32) {
        if self.since[sector] > NEW_PUSH_S {
            self.from[sector] = old;
        }
        self.since[sector] = 0.0;
        let from = self.from[sector];
        if from >= ESTABLISHED_G {
            self.gain = self.gain.max(new - from);
            if self.gain >= GAIN_MIN_G {
                self.gain_since = 0.0;
            }
        }
    }
}

/// One frame of the g-g recorder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sample {
    /// Where the pen is drawn (g).
    pub pen: Vec2,
    /// The packet's own acceleration (g).
    pub raw: Vec2,
    /// The speed band of the trace, 0 to 4.
    pub band: u8,
    /// False where the G says nothing about grip on the road: reversing, neutral, nearly
    /// standing, not racing.
    pub counts: bool,
}

/// The recorder: it writes on the paper, and draws the pen's trail.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Recorder {
    clock: BinClock,
    /// Where the pen stood on the last frame.
    last: Vec2,
    trail: Trail,
    gate: Gate,
    push: Push,
    /// Time since the pen last moved (s): the trail is gone once this passes its length.
    still: f32,
}

impl Recorder {
    /// The pen's last half second.
    pub fn trail(&self) -> &Trail {
        &self.trail
    }

    /// The edges that have moved out lately.
    pub fn push(&self) -> &Push {
        &self.push
    }

    /// Starts again with the pen at `g`: a new car, or the first frame after a gap.
    pub fn restart(&mut self, g: Vec2) {
        *self = Self {
            last: finite_g(g),
            ..Self::default()
        };
    }

    /// Records one frame on `paper`: a dot where the pen has moved on, and more room where the
    /// car held more than before. Returns true when the frame counted as a new sample, which is
    /// at most 64 times a second.
    pub fn update(&mut self, sample: Sample, paper: &mut Paper, dt: f32) -> bool {
        let dt = finite(dt).max(0.0);
        let (pen, raw) = (finite_g(sample.pen), finite_g(sample.raw));
        let from = self.last;
        self.still = if (pen - from).length() > 1e-3 {
            0.0
        } else {
            self.still + dt
        };
        self.push.age(dt);
        self.gate.quiet = (self.gate.quiet - dt).max(0.0);

        let mut bins = self.clock.advance(dt).peekable();
        // At most one raw sample a frame, and at most one a bin. A packet lasts about one bin,
        // so no single packet can fill the gate: not on a fast screen that draws it three
        // times, and not in a long frame that spans three bins.
        let closed = bins.peek().is_some();
        let held = closed && self.gate.sample(raw);
        let full = paper.envelope.full_scale();
        for at in bins {
            let g = from.lerp(pen, at);
            self.trail.push(g);
            if self.gate.quiet <= 0.0 {
                let band = sample.band;
                paper.trace.mark(Dot { g, band }, full);
            }
        }
        self.last = pen;
        if held && sample.counts {
            self.grow(pen, paper);
        }
        closed
    }

    fn grow(&mut self, pen: Vec2, paper: &mut Paper) {
        let sector = sector(pen);
        let radius = self.gate.held(Vec2::length).min(pen.length());
        let edge = &mut paper.envelope.edge[sector];
        if radius > *edge {
            self.push.moved(sector, *edge, radius);
            *edge = radius;
        }
        for side in Side::ALL {
            let held = self.gate.held(|g| side.part(g)).min(side.part(pen));
            let max = &mut paper.maxima.held[side as usize];
            *max = max.max(held);
        }
    }

    /// True while the trail, a lit edge or the tag still changes with no new G.
    pub fn animating(&self) -> bool {
        let settled = self.still > (TRAIL + 1) as f32 * BIN_S;
        !settled || self.push.tag().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A recorder with its paper.
    #[derive(Default)]
    struct Rig {
        rec: Recorder,
        paper: Paper,
    }

    impl Rig {
        /// One frame with the pen on the raw G.
        fn feed(&mut self, g: Vec2, dt: f32) {
            self.feed_split(g, g, dt);
        }

        fn feed_split(&mut self, pen: Vec2, raw: Vec2, dt: f32) {
            let sample = Sample {
                pen,
                raw,
                band: 2,
                counts: true,
            };
            self.rec.update(sample, &mut self.paper, dt);
        }

        fn edges(&self) -> &[f32; SECTORS] {
            self.paper.envelope.edges()
        }

        fn max(&self, side: Side) -> f32 {
            self.paper.maxima.of(side)
        }

        /// How brightly a sector's moved edge shows.
        fn light(&self, sector: usize) -> f32 {
            self.rec.push().light(sector, &self.paper.envelope)
        }

        /// The dots, from the oldest to the newest.
        fn dots(&self) -> Vec<Dot> {
            let mut dots: Vec<Dot> = self.paper.trace.newest_first().copied().collect();
            dots.reverse();
            dots
        }

        /// Eases out to `g` and back over a second, as a corner does.
        fn corner(&mut self, g: Vec2, dt: f32) {
            let frames = (1.0 / dt).round() as u32;
            for i in 0..=frames {
                let t = i as f32 / frames as f32;
                self.feed(g * (t * std::f32::consts::PI).sin(), dt);
            }
        }

        fn rest(&mut self, seconds: f32) {
            for _ in 0..(seconds / DT).round() as u32 {
                self.feed(Vec2::ZERO, DT);
            }
        }
    }

    #[test]
    fn sectors_run_clockwise_from_straight_ahead() {
        // RESEARCH.md section 4: (g, sector).
        let cases = [
            (vec2(0.0, 1.0), 0),
            (vec2(1.2, 0.0), 6),
            (vec2(0.0, -1.1), 12),
            (vec2(-0.9, 0.0), 18),
            (vec2(0.8, -0.8), 9),
            // Either side of the first edge, at 14.9993 and 15.0049 degrees.
            (vec2(0.2588, 0.9659), 0),
            (vec2(0.26, 0.97), 1),
        ];
        for (g, want) in cases {
            assert_eq!(sector(g), want, "{g:?}");
        }
        for s in 0..SECTORS {
            assert_eq!(sector(sector_direction(s)), s);
        }
        assert_eq!(sector(Vec2::ZERO), 0, "no direction still has a sector");
    }

    #[test]
    fn a_sustained_corner_moves_its_own_sector_out_and_no_other() {
        let mut rig = Rig::default();
        for _ in 0..30 {
            rig.feed(vec2(0.8, -0.8), DT);
        }
        for (s, &edge) in rig.edges().iter().enumerate() {
            if s == 9 {
                assert!((edge - 1.131_371).abs() < 1e-5, "{edge}");
            } else {
                assert_eq!(edge, 0.0, "sector {s}");
            }
        }
        assert!((rig.max(Side::Right) - 0.8).abs() < 1e-6);
        assert!((rig.max(Side::Braking) - 0.8).abs() < 1e-6);
        assert_eq!(rig.max(Side::Left), 0.0);
        assert_eq!(rig.max(Side::Power), 0.0);
    }

    #[test]
    fn one_bad_packet_changes_nothing_at_any_frame_rate() {
        for hz in [60.0_f32, 120.0, 144.0, 240.0] {
            let dt = 1.0 / hz;
            let shown = (hz / 60.0).ceil() as usize;
            for spike in [vec2(6.0, 0.0), vec2(1.4, 0.0), vec2(0.0, 0.9)] {
                let mut rig = Rig::default();
                for _ in 0..hz as usize {
                    rig.feed(vec2(0.5, 0.0), dt);
                }
                let (env, max) = (rig.paper.envelope, rig.paper.maxima);
                // The pen has followed the spike, the worst case: only the gate is left.
                for _ in 0..shown {
                    rig.feed(spike, dt);
                }
                for _ in 0..hz as usize {
                    rig.feed(vec2(0.5, 0.0), dt);
                }
                assert_eq!(rig.paper.envelope, env, "{hz} Hz, {spike:?}");
                assert_eq!(rig.paper.maxima, max, "{hz} Hz, {spike:?}");
            }
        }
    }

    #[test]
    fn a_long_frame_cannot_fill_the_gate_with_one_packet() {
        let mut rig = Rig::default();
        rig.feed(vec2(0.4, 0.0), DT);
        // 80 ms is five bins, but it is still one packet.
        rig.feed(vec2(1.2, 0.0), 0.08);
        assert_eq!(rig.paper.envelope, Envelope::default());
    }

    #[test]
    fn a_crash_holds_growth_off_for_half_a_second() {
        let mut rig = Rig::default();
        for _ in 0..10 {
            rig.feed(vec2(0.3, 0.0), DT);
        }
        let before = rig.paper;
        // A wall: 1.9 g for five packets, still on the paper, but no tyre steps like that.
        for _ in 0..5 {
            rig.feed(vec2(1.9, 0.0), DT);
        }
        assert_eq!(rig.paper, before, "the impact counted as grip");
        for i in 0..24 {
            rig.feed(vec2(1.2, 0.0), DT);
            assert_eq!(rig.paper, before, "grew {i} frames after the impact");
        }
        for _ in 0..20 {
            rig.feed(vec2(1.2, 0.0), DT);
        }
        assert!((rig.edges()[6] - 1.2).abs() < 1e-6, "real grip counts again");
        assert!(rig.dots().iter().all(|d| d.g.x < 1.5), "the crash left a dot");
        assert!(rig.dots().iter().any(|d| d.g.x > 1.0), "the pen writes again");
    }

    #[test]
    fn an_edge_is_never_drawn_past_the_pen() {
        // The raw G leads the smoothed pen into a corner: the edge follows the pen, not the raw.
        let mut rig = Rig::default();
        let mut pen = Vec2::ZERO;
        let mut furthest: f32 = 0.0;
        for i in 0..60 {
            let raw = vec2((i as f32 * 0.03).min(1.3), 0.0);
            pen += (raw - pen) * 0.24;
            furthest = furthest.max(pen.length());
            rig.feed_split(pen, raw, DT);
            assert!(rig.edges()[6] <= furthest + 1e-6, "frame {i}");
            assert!(rig.max(Side::Right) <= furthest + 1e-6, "frame {i}");
        }
        assert!(rig.edges()[6] > 1.25, "{}", rig.edges()[6]);
    }

    #[test]
    fn nothing_grows_where_g_says_nothing_about_grip() {
        let mut rig = Rig::default();
        for i in 0..60 {
            let g = vec2(0.0, i as f32 * 0.01);
            let sample = Sample {
                pen: g,
                raw: g,
                band: 0,
                counts: false,
            };
            rig.rec.update(sample, &mut rig.paper, DT);
        }
        assert_eq!(rig.paper.envelope, Envelope::default());
        assert_eq!(rig.paper.maxima, Maxima::default());
        assert!(rig.dots().len() > 7, "the pen still writes");
    }

    #[test]
    fn the_recording_is_the_same_at_every_frame_rate() {
        let record = |hz: f32| {
            let mut rig = Rig::default();
            // Once round the figure.
            for i in 1..=(2.0 * hz) as u32 {
                let t = i as f32 / hz;
                rig.feed(vec2((t * TAU).sin(), (t * TAU * 0.5).sin() * 0.6), 1.0 / hz);
            }
            rig
        };
        let slow = record(60.0);
        let (dots, trail) = (slow.dots(), slow.rec.trail());
        assert_eq!(trail.newest_first().count(), TRAIL);
        for hz in [120.0, 144.0] {
            let other = record(hz);
            // Bin for bin. The last one can close on either side of the last frame.
            let off = |by: usize| {
                let pairs = trail.newest_first().skip(by).zip(other.rec.trail().newest_first());
                pairs.map(|(p, q)| (*p - *q).length()).fold(0.0, f32::max)
            };
            assert!(off(0).min(off(1)) < 0.012, "{hz} Hz: the trail is {} g off", off(0));
            // The dots stand on the same line, about as many of them.
            let others = other.dots();
            assert!(dots.len().abs_diff(others.len()) <= 3, "{hz} Hz");
            for dot in &others {
                let near = dots.iter().map(|d| (d.g - dot.g).length()).fold(f32::MAX, f32::min);
                assert!(near < 0.09, "{hz} Hz: a dot {near} g from all others");
            }
        }
    }

    #[test]
    fn dots_stand_clear_of_each_other_and_a_steady_car_leaves_none() {
        let mut rig = Rig::default();
        // A slow corner: at 64 bins a second its dots would run into one thick line.
        for i in 0..600 {
            rig.feed(vec2(i as f32 * 1.5e-3, 0.0), DT);
        }
        let dots = rig.dots();
        assert!(dots.windows(2).all(|w| w[1].g.x - w[0].g.x >= DOT_APART * SCALE_G));
        assert!((12..=14).contains(&dots.len()), "{} dots over 0.9 g", dots.len());
        let before = rig.paper.trace;
        for i in 0..3600 {
            rig.feed(vec2(0.9 + 0.01 * (i as f32 * 0.7).sin(), 0.0), DT);
        }
        assert_eq!(rig.paper.trace, before, "a minute of steady cornering");
    }

    #[test]
    fn a_place_the_pen_has_been_keeps_its_dot_and_takes_the_new_speed() {
        let mut rig = Rig::default();
        rig.rec.restart(vec2(0.0, 0.9));
        let lap = |rig: &mut Rig, band: u8| {
            for i in 0..180 {
                let turn = i as f32 / 180.0 * TAU;
                let g = vec2(turn.sin(), turn.cos()) * 0.9;
                let sample = Sample {
                    pen: g,
                    raw: g,
                    band,
                    counts: true,
                };
                rig.rec.update(sample, &mut rig.paper, DT);
            }
        };
        lap(&mut rig, 1);
        let once = rig.dots();
        for _ in 0..5 {
            lap(&mut rig, 3);
        }
        let dots = rig.dots();
        assert!(dots.len() < once.len() + 10, "{} dots, then {}", once.len(), dots.len());
        assert!(dots.iter().all(|d| d.band == 3), "a dot kept its old speed");
        let apart = DOT_APART * SCALE_G;
        for (i, a) in dots.iter().enumerate() {
            assert!(
                dots[..i].iter().all(|b| (a.g - b.g).length() >= apart),
                "two dots in one place"
            );
        }
    }

    #[test]
    fn a_rough_straight_does_not_push_a_corner_off_the_paper() {
        let mut rig = Rig::default();
        rig.corner(vec2(1.0, -0.4), DT);
        let corner = rig.dots();
        // Two minutes of bumps, up to 0.09 g each way.
        for i in 0..7200 {
            let t = i as f32 * DT;
            rig.feed(vec2(0.09 * (t * 11.0).sin(), 0.09 * (t * 17.3).cos()), DT);
        }
        let dots = rig.dots();
        for dot in &corner {
            assert!(dots.iter().any(|d| d.g == dot.g), "{:?} is gone", dot.g);
        }
        assert!(dots.len() < corner.len() + 20, "{} dots for the straight", dots.len());
    }

    #[test]
    fn the_paper_keeps_the_last_dots_newest_first() {
        let mut rig = Rig::default();
        // A spiral outwards, 0.075 g a frame and 0.1 g a turn, never the same place twice.
        let at = |i: usize| {
            let turn = (9.43 * i as f32).sqrt();
            vec2(turn.sin(), turn.cos()) * (0.0159 * turn)
        };
        for i in 0..2 * DOTS {
            rig.feed(at(i), DT);
        }
        let dots: Vec<Vec2> = rig.paper.trace.newest_first().map(|d| d.g).collect();
        assert_eq!(dots.len(), DOTS);
        assert!((dots[0] - at(2 * DOTS - 1)).length() < 0.05, "the newest comes first");
        assert!(dots.windows(2).all(|w| (w[0] - w[1]).length() < 0.2), "in order");
    }

    #[test]
    fn a_pen_off_the_paper_leaves_no_dot() {
        let mut rig = Rig::default();
        for i in 0..240 {
            // Out to 2.4 g and back, where no edge grows because nothing counts.
            let g = vec2(2.4 * (i as f32 / 240.0 * std::f32::consts::PI).sin(), 0.0);
            let sample = Sample {
                pen: g,
                raw: g,
                band: 0,
                counts: false,
            };
            rig.rec.update(sample, &mut rig.paper, DT);
        }
        let furthest = rig.dots().iter().map(|d| d.g.x).fold(0.0, f32::max);
        assert!((1.9..=SCALE_G).contains(&furthest), "{furthest}");
    }

    #[test]
    fn a_first_corner_is_no_news_and_a_harder_second_one_is() {
        let mut rig = Rig::default();
        rig.corner(vec2(1.0, 0.0), DT);
        assert_eq!(rig.rec.push().tag(), None, "the first corner finds the edge");
        rig.rest(1.5);
        rig.corner(vec2(1.10, 0.0), DT);
        let (gain, light) = rig.rec.push().tag().expect("the edge moved out");
        assert!((gain - 0.10).abs() < 0.01, "+{gain}");
        assert_eq!(light, 1.0);
        assert_eq!(rig.light(6), 1.0, "its edge is lit");
        assert_eq!(rig.light(18), 0.0, "the other side is not");
    }

    #[test]
    fn a_moved_edge_holds_steady_and_then_fades_quickly() {
        let mut rig = Rig::default();
        rig.corner(vec2(-1.0, 0.0), DT);
        rig.rest(1.5);
        rig.corner(vec2(-1.2, 0.0), DT);
        // The corner's second half has passed since the edge last moved, about half a second.
        let mut lights = Vec::new();
        for _ in 0..90 {
            rig.feed(Vec2::ZERO, DT);
            lights.push(rig.light(18));
        }
        assert!(lights.windows(2).all(|w| w[1] <= w[0]), "the light only goes out");
        let between = lights.iter().filter(|&&l| l > 0.0 && l < 1.0).count();
        assert!((7..=10).contains(&between), "{between} frames of fade");
        assert_eq!(lights.last(), Some(&0.0));
        assert_eq!(rig.rec.push().tag(), None);
    }

    #[test]
    fn a_wobble_smaller_than_the_tag_shows_nothing() {
        let mut rig = Rig::default();
        rig.corner(vec2(1.0, 0.0), DT);
        rig.rest(1.5);
        rig.corner(vec2(1.012, 0.0), DT);
        assert_eq!(rig.rec.push().tag(), None);
        assert_eq!(rig.light(6), 0.0);
    }

    #[test]
    fn the_scale_steps_once_for_a_car_with_downforce() {
        let mut rig = Rig::default();
        rig.corner(vec2(1.85, 0.0), DT);
        assert_eq!(rig.paper.envelope.full_scale(), 2.0);
        rig.corner(vec2(2.4, 0.0), DT);
        assert_eq!(rig.paper.envelope.full_scale(), 3.0);
        rig.rest(5.0);
        assert_eq!(rig.paper.envelope.full_scale(), 3.0, "it does not step back");
    }

    #[test]
    fn speed_bands_follow_the_unit() {
        let mph = [0.0, 34.9, 35.0, 94.0, 95.0, 125.0, 240.0].map(|v| speed_band(v, SpeedUnit::Mph));
        assert_eq!(mph, [0, 0, 1, 2, 3, 4, 4]);
        assert_eq!(speed_band(149.0, SpeedUnit::Kmh), 2);
        assert_eq!(speed_band(200.0, SpeedUnit::Kmh), 4);
        assert_eq!(speed_band(f32::NAN, SpeedUnit::Mph), 0);
    }

    #[test]
    fn a_parked_car_stops_asking_for_frames() {
        let mut rig = Rig::default();
        rig.corner(vec2(0.7, 0.0), DT);
        rig.rest(0.25);
        assert!(rig.rec.animating(), "the last corner is still in the trail");
        rig.rest(0.5);
        assert!(!rig.rec.animating());
    }

    #[test]
    fn broken_numbers_are_dropped() {
        let mut rig = Rig::default();
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for _ in 0..5 {
                rig.feed(vec2(bad, bad), DT);
                rig.feed(vec2(0.2, 0.1), bad);
            }
        }
        assert!(rig.dots().iter().all(|d| d.g.length().is_finite()));
        assert!(rig.rec.trail().newest_first().all(|g| g.length().is_finite()));
        assert!(rig.edges().iter().all(|r| r.is_finite()));
    }
}
