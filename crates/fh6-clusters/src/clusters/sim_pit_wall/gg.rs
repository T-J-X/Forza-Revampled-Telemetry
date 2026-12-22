//! The g-g recorder: where the car's acceleration has been, and how far it has gone.
//!
//! - [`Trace`]: the pen's last four seconds in 1/64 s bins, each with its speed band. The newest
//!   half second is the trail.
//! - [`Envelope`]: the furthest the car has held in each of 24 directions.
//! - [`Maxima`]: the largest G held to the left, to the right, under braking and on power.
//! - [`Push`]: which edges have just moved out, and by how much.
//!
//! All G is the car's own acceleration in g, seen from above: x to the right, y forwards. It is
//! not the force the driver feels, which points the other way.
//!
//! What grows a held value: three samples in a row, on their own packets, that all reach it, and
//! never further than the pen is drawn. A kerb strike or a crash holds growth off for half a
//! second, because an edge never shrinks again until the car changes.
use fh6_kit::{vec2, SpeedUnit, Vec2};
use std::f32::consts::TAU;

/// Directions in the envelope, 15 degrees each, clockwise from straight ahead.
pub(super) const SECTORS: usize = 24;
/// One bin of the recording (s).
const BIN_S: f32 = 1.0 / 64.0;
/// Dots in the recording: four seconds.
pub(super) const TRACE: usize = 256;
/// The newest dots that make the trail: half a second.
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
        let dt = finite(dt).clamp(0.0, TRACE as f32 * BIN_S);
        let open = self.open;
        let closed = if dt > 0.0 { ((open + dt) / BIN_S).floor() } else { 0.0 };
        self.open = (open + dt - closed * BIN_S).clamp(0.0, BIN_S);
        (1..=closed as u32).map(move |i| ((i as f32 * BIN_S - open) / dt).clamp(0.0, 1.0))
    }
}

/// One dot of the trace.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Dot {
    /// The pen's place.
    pub g: Vec2,
    /// The speed band, 0 to 4.
    pub band: u8,
}

/// The pen's last four seconds, one dot per bin.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Trace {
    dots: [Dot; TRACE],
    next: usize,
    len: usize,
    last: Vec2,
}

impl Default for Trace {
    fn default() -> Self {
        Self {
            dots: [Dot::default(); TRACE],
            next: 0,
            len: 0,
            last: Vec2::ZERO,
        }
    }
}

impl Trace {
    /// Dots recorded so far, at most [`TRACE`].
    pub fn len(&self) -> usize {
        self.len
    }

    /// The dots from the newest to the oldest.
    pub fn newest_first(&self) -> impl Iterator<Item = &Dot> {
        (1..=self.len).map(|back| &self.dots[(self.next + TRACE - back) % TRACE])
    }

    fn push(&mut self, dot: Dot) {
        self.dots[self.next] = dot;
        self.next = (self.next + 1) % TRACE;
        self.len = (self.len + 1).min(TRACE);
    }

    /// Empties the trace; the pen stands at `g`.
    fn restart(&mut self, g: Vec2) {
        self.next = 0;
        self.len = 0;
        self.last = g;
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

/// The recorder: the trace and the growth of the held values.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Recorder {
    clock: BinClock,
    trace: Trace,
    gate: Gate,
    push: Push,
    /// Time since the pen last moved (s): the trace stands still once this passes its length.
    still: f32,
}

impl Recorder {
    /// The trace.
    pub fn trace(&self) -> &Trace {
        &self.trace
    }

    /// The edges that have moved out lately.
    pub fn push(&self) -> &Push {
        &self.push
    }

    /// Starts again with the pen at `g`: a new car, or the first frame after a gap.
    pub fn restart(&mut self, g: Vec2) {
        *self = Self::default();
        self.trace.restart(finite_g(g));
    }

    /// Records one frame, and grows `envelope` and `maxima` where the car held more than before.
    /// Returns true when the frame counted as a new sample, which is at most 64 times a second.
    pub fn update(&mut self, sample: Sample, envelope: &mut Envelope, maxima: &mut Maxima, dt: f32) -> bool {
        let dt = finite(dt).max(0.0);
        let (pen, raw) = (finite_g(sample.pen), finite_g(sample.raw));
        let from = self.trace.last;
        self.still = if (pen - from).length() > 1e-3 {
            0.0
        } else {
            self.still + dt
        };
        self.push.age(dt);
        self.gate.quiet = (self.gate.quiet - dt).max(0.0);

        let mut closed = false;
        for at in self.clock.advance(dt) {
            closed = true;
            self.trace.push(Dot {
                g: from.lerp(pen, at),
                band: sample.band,
            });
        }
        self.trace.last = pen;
        // At most one raw sample a frame, and at most one a bin. A packet lasts about one bin,
        // so no single packet can fill the gate: not on a fast screen that draws it three
        // times, and not in a long frame that spans three bins.
        if closed && self.gate.sample(raw) && sample.counts {
            self.grow(pen, envelope, maxima);
        }
        closed
    }

    fn grow(&mut self, pen: Vec2, envelope: &mut Envelope, maxima: &mut Maxima) {
        let sector = sector(pen);
        let radius = self.gate.held(Vec2::length).min(pen.length());
        let edge = &mut envelope.edge[sector];
        if radius > *edge {
            self.push.moved(sector, *edge, radius);
            *edge = radius;
        }
        for side in Side::ALL {
            let held = self.gate.held(|g| side.part(g)).min(side.part(pen));
            let max = &mut maxima.held[side as usize];
            *max = max.max(held);
        }
    }

    /// True while the trace, a lit edge or the tag still changes with no new G.
    pub fn animating(&self) -> bool {
        let settled = self.still > (TRACE + 1) as f32 * BIN_S;
        !settled || self.push.tag().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A recorder with everything it grows.
    #[derive(Default)]
    struct Rig {
        rec: Recorder,
        env: Envelope,
        max: Maxima,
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
            self.rec.update(sample, &mut self.env, &mut self.max, dt);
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
        for (s, &edge) in rig.env.edges().iter().enumerate() {
            if s == 9 {
                assert!((edge - 1.131_371).abs() < 1e-5, "{edge}");
            } else {
                assert_eq!(edge, 0.0, "sector {s}");
            }
        }
        assert!((rig.max.of(Side::Right) - 0.8).abs() < 1e-6);
        assert!((rig.max.of(Side::Braking) - 0.8).abs() < 1e-6);
        assert_eq!(rig.max.of(Side::Left), 0.0);
        assert_eq!(rig.max.of(Side::Power), 0.0);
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
                let (env, max) = (rig.env, rig.max);
                // The pen has followed the spike, the worst case: only the gate is left.
                for _ in 0..shown {
                    rig.feed(spike, dt);
                }
                for _ in 0..hz as usize {
                    rig.feed(vec2(0.5, 0.0), dt);
                }
                assert_eq!(rig.env, env, "{hz} Hz, {spike:?}");
                assert_eq!(rig.max, max, "{hz} Hz, {spike:?}");
            }
        }
    }

    #[test]
    fn a_long_frame_cannot_fill_the_gate_with_one_packet() {
        let mut rig = Rig::default();
        rig.feed(vec2(0.4, 0.0), DT);
        // 80 ms is five bins, but it is still one packet.
        rig.feed(vec2(1.2, 0.0), 0.08);
        assert_eq!(rig.env, Envelope::default());
    }

    #[test]
    fn a_crash_holds_growth_off_for_half_a_second() {
        let mut rig = Rig::default();
        for _ in 0..10 {
            rig.feed(vec2(0.3, 0.0), DT);
        }
        let before = rig.env;
        // A wall: 2.6 g for five packets, under the plausible limit but no tyre steps like that.
        for _ in 0..5 {
            rig.feed(vec2(2.6, 0.0), DT);
        }
        assert_eq!(rig.env, before, "the impact counted as grip");
        for i in 0..24 {
            rig.feed(vec2(1.2, 0.0), DT);
            assert_eq!(rig.env, before, "grew {i} frames after the impact");
        }
        for _ in 0..20 {
            rig.feed(vec2(1.2, 0.0), DT);
        }
        assert!((rig.env.edges()[6] - 1.2).abs() < 1e-6, "real grip counts again");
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
            assert!(rig.env.edges()[6] <= furthest + 1e-6, "frame {i}");
            assert!(rig.max.of(Side::Right) <= furthest + 1e-6, "frame {i}");
        }
        assert!(rig.env.edges()[6] > 1.25, "{}", rig.env.edges()[6]);
    }

    #[test]
    fn nothing_grows_where_g_says_nothing_about_grip() {
        let mut rig = Rig::default();
        for _ in 0..60 {
            let sample = Sample {
                pen: vec2(0.0, 0.6),
                raw: vec2(0.0, 0.6),
                band: 0,
                counts: false,
            };
            rig.rec.update(sample, &mut rig.env, &mut rig.max, DT);
        }
        assert_eq!(rig.env, Envelope::default());
        assert_eq!(rig.max, Maxima::default());
        assert_eq!(rig.rec.trace().len(), 64, "the trace still records");
    }

    #[test]
    fn the_trace_is_the_same_at_every_frame_rate() {
        let record = |hz: f32| {
            let mut rig = Rig::default();
            let frames = (3.0 * hz) as u32;
            for i in 1..=frames {
                let t = i as f32 / hz;
                rig.feed(vec2((t * TAU).sin(), (t * TAU * 0.5).sin() * 0.6), 1.0 / hz);
            }
            rig.rec.trace().clone()
        };
        let (slow, mid, fast) = (record(60.0), record(120.0), record(144.0));
        assert_eq!(slow.len(), 192, "three seconds of 64 Hz bins");
        for other in [&mid, &fast] {
            // The last bin can fall on either side of the last frame.
            assert!(other.len().abs_diff(slow.len()) <= 1);
            let oldest = |t: &Trace| t.newest_first().map(|d| d.g).collect::<Vec<_>>();
            let (a, b) = (oldest(&slow), oldest(other));
            for (i, (p, q)) in a.iter().rev().zip(b.iter().rev()).enumerate() {
                assert!((*p - *q).length() < 0.012, "bin {i}: {p:?} against {q:?}");
            }
        }
    }

    #[test]
    fn the_trace_keeps_four_seconds_newest_first() {
        let mut rig = Rig::default();
        for i in 0..600 {
            rig.feed(vec2(i as f32 * 1e-3, 0.0), DT);
        }
        let trace = rig.rec.trace();
        assert_eq!(trace.len(), TRACE);
        let xs: Vec<f32> = trace.newest_first().map(|d| d.g.x).collect();
        assert!(xs.windows(2).all(|w| w[0] >= w[1]), "not newest first");
        assert!((xs[0] - 0.599).abs() < 0.002, "{}", xs[0]);
        assert!(
            (xs[0] - xs[TRACE - 1] - 0.239).abs() < 0.003,
            "four seconds: {}",
            xs[TRACE - 1]
        );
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
        assert_eq!(rig.rec.push().light(6, &rig.env), 1.0, "its edge is lit");
        assert_eq!(rig.rec.push().light(18, &rig.env), 0.0, "the other side is not");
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
            lights.push(rig.rec.push().light(18, &rig.env));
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
        assert_eq!(rig.rec.push().light(6, &rig.env), 0.0);
    }

    #[test]
    fn the_scale_steps_once_for_a_car_with_downforce() {
        let mut rig = Rig::default();
        rig.corner(vec2(1.85, 0.0), DT);
        assert_eq!(rig.env.full_scale(), 2.0);
        rig.corner(vec2(2.4, 0.0), DT);
        assert_eq!(rig.env.full_scale(), 3.0);
        rig.rest(5.0);
        assert_eq!(rig.env.full_scale(), 3.0, "it does not step back");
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
        rig.rest(2.0);
        assert!(rig.rec.animating(), "the last corner is still in the trace");
        rig.rest(3.0);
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
        assert!(rig.rec.trace().newest_first().all(|d| d.g.length().is_finite()));
        assert!(rig.env.edges().iter().all(|r| r.is_finite()));
    }
}
