//! The driver's inputs over time, as the trace window shows them: one bin every 1/64 s on a clock
//! of its own, and the marks read off the bins (gear changes, the gap between the pedals,
//! coasting, time on the limiter, breaks in the stream).
//!
//! Nothing here draws. [`Trace::update`] takes one frame's inputs; the window reads the past back
//! by age, in seconds before its right edge.
//!
//! - **Bins, not frames.** A bin holds the inputs at a whole multiple of 1/64 s, interpolated
//!   between the two frames around it, so the same drive gives the same trace at 60, 120 and
//!   144 Hz.
//! - **Breaks.** The app updates no dash through a pause, a menu, a rewind or a camera that has
//!   none, and it caps its time step. A step of [`BREAK_S`] or more leaves an empty stretch, and no
//!   line is joined across it. It is as long as the packets' clock says when the car drove on
//!   meanwhile, and short after a pause, when no driving is missing.
//! - **Standing still.** After a second at rest with no input the clock stops, so an idle dash does
//!   not move. The next input starts it again, after a break.
use fh6_kit::math::finite_or;
use fh6_kit::Gear;

/// Seconds between two bins. 1/64 is exact in binary, so bin times never drift.
const BIN_S: f64 = 1.0 / 64.0;
/// Bins kept: 16 s, a third more than the longest window (12 s) shows.
const BINS: usize = 1024;
/// A pedal counts as pressed above this: 5 of 255, a trigger's play at rest.
pub(super) const PRESSED: f32 = 5.0 / 255.0;
/// Trail braking is the brake on with the steering past this share of its travel.
const TRAIL_STEER: f32 = 0.08;
/// A car slower than this (m/s) is not coasting, it is stopping.
const COAST_SPEED: f32 = 5.0;
/// A time step this long is a stall or a pause, never a frame: the app caps its step at 0.1 s.
const BREAK_S: f32 = 0.09;
/// Bins from the last one before a break to the first one after it, at least (94 ms).
const BREAK_BINS: u64 = 6;
/// A car this far (m) from where the last packet left it drove on through the break.
const DROVE_ON: f32 = 1.0;
/// The clock stops after this long at rest (s).
const REST_AFTER_S: f32 = 1.0;
/// Below this speed (m/s) the car stands.
const REST_SPEED: f32 = 0.5;
/// Steering that moves less than this is at rest.
const REST_STEER: f32 = 0.02;
/// From the throttle to the brake in this many bins (0.5 s) or fewer is a gap with a time on it;
/// anything longer is coasting.
const GAP_BINS: u64 = 32;
/// Both pedals pressed for this many bins (62 ms) is an overlap; less is a clean hand-over.
const OVERLAP_BINS: u64 = 4;
/// A finished coast shorter than this (s) is drawn without its label.
const COAST_LABEL_S: f64 = 0.15;
/// Marks of one kind kept. The window never holds more that can be read.
const KEPT: usize = 32;

/// One frame's inputs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Inputs {
    /// Throttle, 0 to 1.
    pub throttle: f32,
    /// Brake, 0 to 1.
    pub brake: f32,
    /// Steering, -1 (full left) to 1 (full right).
    pub steer: f32,
    /// Speed (m/s).
    pub speed_ms: f32,
    /// The gear engaged.
    pub gear: Gear,
    /// [`fh6_kit::Signals::on_limiter`].
    pub on_limiter: bool,
    /// [`fh6_kit::Signals::limiter_held`].
    pub limiter_held: bool,
    /// The game's race flag. The OSD's preview drives the dash with it off.
    pub race_on: bool,
    /// The packet's own clock (ms), which wraps.
    pub clock_ms: u32,
    /// Where the car is (m).
    pub place: [f32; 3],
}

impl Inputs {
    /// The inputs with every number finite and in range.
    fn checked(self) -> Self {
        Self {
            throttle: finite_or(self.throttle, 0.0).clamp(0.0, 1.0),
            brake: finite_or(self.brake, 0.0).clamp(0.0, 1.0),
            steer: finite_or(self.steer, 0.0).clamp(-1.0, 1.0),
            speed_ms: finite_or(self.speed_ms, 0.0).max(0.0),
            ..self
        }
    }

    /// Bins from these inputs to the next ones, `next`, on the far side of a break.
    fn bins_to(&self, next: &Self) -> u64 {
        let far = (self.place.iter().zip(&next.place)).any(|(a, b)| (a - b).abs() >= DROVE_ON);
        let ms = next.clock_ms.wrapping_sub(self.clock_ms);
        // Half the clock's range or more is a clock that went back, as in a rewind.
        if far && ms <= u32::MAX / 2 {
            let bins = f64::from(ms) / (1000.0 * BIN_S);
            (bins.round() as u64).max(BREAK_BINS)
        } else {
            BREAK_BINS
        }
    }
}

/// The inputs at one instant of the trace.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Bin {
    /// Throttle, 0 to 1.
    pub throttle: f32,
    /// Brake, 0 to 1.
    pub brake: f32,
    /// Steering, -1 to 1.
    pub steer: f32,
    /// Braking with the steering on.
    pub trail: bool,
    /// False inside a break and before the first packet, where there is nothing to draw.
    pub live: bool,
}

impl Bin {
    fn new(throttle: f32, brake: f32, steer: f32) -> Self {
        Self {
            throttle,
            brake,
            steer,
            trail: brake > PRESSED && steer.abs() > TRAIL_STEER,
            live: true,
        }
    }

    fn of(i: &Inputs) -> Self {
        Self::new(i.throttle, i.brake, i.steer)
    }

    /// The inputs `u` of the way from one frame to the next.
    fn between(a: &Inputs, b: &Inputs, u: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * u;
        Self::new(
            mix(a.throttle, b.throttle),
            mix(a.brake, b.brake),
            mix(a.steer, b.steer),
        )
    }

    fn throttle_on(&self) -> bool {
        self.throttle > PRESSED
    }

    fn brake_on(&self) -> bool {
        self.brake > PRESSED
    }
}

/// One point of the traces: the inputs, and how long before the right edge they were (s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Point {
    /// Seconds before now.
    pub age: f32,
    /// The inputs there.
    pub bin: Bin,
}

/// A stretch of time on the trace's clock (s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Span {
    /// Where it starts.
    pub from: f64,
    /// Where it ends; `None` while it goes on.
    pub to: Option<f64>,
}

impl Span {
    /// Its length in whole steps of 10 ms, as the gap's label reads.
    pub fn millis(&self, now: f64) -> u32 {
        let seconds = (self.to.unwrap_or(now) - self.from).max(0.0);
        (seconds * 100.0).round() as u32 * 10
    }
}

/// A stretch with neither pedal pressed and the car moving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Coast {
    /// Where it runs.
    pub span: Span,
    /// It began as the throttle was let go, so a brake soon after it makes it a gap.
    after_throttle: bool,
}

impl Coast {
    /// True once its label may show: long enough to carry one, and no longer able to turn into a
    /// gap, which shows a time instead.
    pub fn labelled(&self, now: f64) -> bool {
        match self.span.to {
            Some(to) => to - self.span.from >= COAST_LABEL_S,
            None => {
                let wait = if self.after_throttle {
                    GAP_BINS as f64 * BIN_S
                } else {
                    COAST_LABEL_S
                };
                now - self.span.from >= wait
            }
        }
    }
}

/// A gear change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shift {
    /// When, on the trace's clock (s).
    pub at: f64,
    /// The gear it went to.
    pub gear: Gear,
    /// True for an upshift.
    pub up: bool,
}

/// The last [`KEPT`] marks of one kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Recent<T> {
    items: [Option<T>; KEPT],
    next: usize,
}

impl<T: Copy> Recent<T> {
    const fn new() -> Self {
        Self {
            items: [None; KEPT],
            next: 0,
        }
    }

    fn push(&mut self, item: T) {
        self.items[self.next] = Some(item);
        self.next = (self.next + 1) % KEPT;
    }

    fn newest(&mut self) -> Option<&mut T> {
        self.items[(self.next + KEPT - 1) % KEPT].as_mut()
    }

    /// Takes the newest mark away again.
    fn drop_newest(&mut self) {
        self.next = (self.next + KEPT - 1) % KEPT;
        self.items[self.next] = None;
    }

    /// The marks, newest first.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (1..=KEPT).filter_map(|back| self.items[(self.next + KEPT - back) % KEPT].as_ref())
    }
}

/// Tells a car standing with no input from one that is being driven.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Rest {
    seconds: f32,
    steer: f32,
}

impl Rest {
    fn resting(&self) -> bool {
        self.seconds >= REST_AFTER_S
    }

    fn update(&mut self, last: &Inputs, now: &Inputs, dt: f32) {
        let quiet = now.speed_ms < REST_SPEED
            && now.throttle <= PRESSED
            && now.brake <= PRESSED
            && now.gear == last.gear
            && (now.steer - self.steer).abs() <= REST_STEER;
        *self = if quiet {
            Self {
                seconds: (self.seconds + dt).min(REST_AFTER_S),
                ..*self
            }
        } else {
            Self {
                seconds: 0.0,
                steer: now.steer,
            }
        };
    }
}

/// The trace: the last 16 s of inputs and the marks on them.
#[derive(Debug, Clone)]
pub(super) struct Trace {
    bins: Box<[Bin]>,
    /// The clock (s).
    now: f64,
    /// The newest bin at or before the clock.
    head: u64,
    /// The inputs at the clock; `None` before the first packet.
    last: Option<Inputs>,
    rest: Rest,
    /// The last gear that drove the car. Neutral on the way from one gear to the next is no change
    /// of its own.
    driven: Gear,
    /// The last bin with the throttle pressed, until a brake is measured from it.
    lift: Option<u64>,
    /// The bin the brake came on in with the throttle still pressed, while both are.
    both: Option<u64>,
    /// When the engine left its limiter, while it is off it.
    off_limiter: Option<f64>,
    shifts: Recent<Shift>,
    gaps: Recent<Span>,
    overlaps: Recent<Span>,
    coasts: Recent<Coast>,
    limiter: Recent<Span>,
    breaks: Recent<Span>,
}

impl Default for Trace {
    fn default() -> Self {
        Self::new()
    }
}

impl Trace {
    /// An empty trace.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bins: vec![Bin::default(); BINS].into_boxed_slice(),
            now: 0.0,
            head: 0,
            last: None,
            rest: Rest::default(),
            driven: Gear::Neutral,
            lift: None,
            both: None,
            off_limiter: None,
            shifts: Recent::new(),
            gaps: Recent::new(),
            overlaps: Recent::new(),
            coasts: Recent::new(),
            limiter: Recent::new(),
            breaks: Recent::new(),
        }
    }

    /// Takes one frame's inputs, `dt` seconds after the last ones.
    pub fn update(&mut self, inputs: Inputs, dt: f32) {
        let inputs = inputs.checked();
        let dt = finite_or(dt, 0.0).max(0.0);
        let Some(last) = self.last.filter(|last| last.race_on == inputs.race_on) else {
            // The first frame, or the step between the race and the OSD's preview: the inputs
            // drawn so far belong to another drive.
            self.restart(inputs);
            return;
        };
        let rested = self.rest.resting();
        self.rest.update(&last, &inputs, dt);
        if self.rest.resting() {
            return;
        }
        if rested || dt >= BREAK_S {
            self.break_off(&inputs, if rested { BREAK_BINS } else { last.bins_to(&inputs) });
        } else {
            self.run(&last, &inputs, f64::from(dt));
        }
        self.mark_shift(inputs.gear);
        self.mark_limiter(&inputs);
        self.last = Some(inputs);
    }

    /// Forgets everything and starts at `inputs`.
    fn restart(&mut self, inputs: Inputs) {
        let mut bins = std::mem::take(&mut self.bins);
        bins.fill(Bin::default());
        *self = Self {
            bins,
            now: 0.0,
            head: 0,
            last: Some(inputs),
            rest: Rest {
                seconds: 0.0,
                steer: inputs.steer,
            },
            driven: inputs.gear,
            lift: None,
            both: None,
            off_limiter: None,
            shifts: Recent::new(),
            gaps: Recent::new(),
            overlaps: Recent::new(),
            coasts: Recent::new(),
            limiter: Recent::new(),
            breaks: Recent::new(),
        };
        self.store(0, Bin::of(&inputs));
        self.mark_limiter(&inputs);
    }

    /// Runs the clock on by `dt` and fills the bins it passes.
    fn run(&mut self, last: &Inputs, inputs: &Inputs, dt: f64) {
        let from = self.now;
        self.now += dt;
        // At most six turns: `dt` is under BREAK_S here.
        while time_of(self.head + 1) <= self.now {
            self.head += 1;
            let u = ((time_of(self.head) - from) / dt) as f32;
            self.store(self.head, Bin::between(last, inputs, u));
            self.read_pedals(inputs.speed_ms > COAST_SPEED);
        }
    }

    /// Ends every line here and starts again `bins` later, after an empty stretch.
    fn break_off(&mut self, inputs: &Inputs, bins: u64) {
        let from = self.now;
        close(self.overlaps.newest(), from);
        close(self.limiter.newest(), self.off_limiter.unwrap_or(from));
        close(self.coasts.newest().map(|c| &mut c.span), from);
        self.lift = None;
        self.both = None;
        for k in 1..=bins.min(BINS as u64) {
            self.store(self.head + k, Bin::default());
        }
        self.head += bins;
        self.store(self.head, Bin::of(inputs));
        self.now = time_of(self.head);
        self.breaks.push(Span {
            from,
            to: Some(self.now),
        });
    }

    /// Reads the marks that begin or end in the newest bin.
    fn read_pedals(&mut self, moving: bool) {
        let at = time_of(self.head);
        let bin = self.bin(self.head);
        let before = self.bin(self.head.saturating_sub(1));
        let braked = bin.brake_on() && before.live && !before.brake_on();

        if braked && bin.throttle_on() {
            self.both = Some(self.head);
        }
        if let Some(start) = self.both {
            if !(bin.brake_on() && bin.throttle_on()) {
                self.both = None;
                close(self.overlaps.newest(), at);
            } else if self.head - start == OVERLAP_BINS {
                self.overlaps.push(Span {
                    from: time_of(start),
                    to: None,
                });
            }
        }

        let coasting = self.coasts.newest().copied().filter(|c| c.span.to.is_none());
        if bin.throttle_on() || bin.brake_on() || !moving {
            close(self.coasts.newest().map(|c| &mut c.span), at);
        } else if coasting.is_none() {
            self.coasts.push(Coast {
                span: Span { from: at, to: None },
                after_throttle: before.throttle_on(),
            });
        }

        if braked {
            // One lift is measured once: the brake pumped again is no second gap.
            let lift = self.lift.take().filter(|_| !bin.throttle_on());
            if let Some(lift) = lift.filter(|lift| self.head - lift <= GAP_BINS) {
                if coasting.is_some_and(|c| c.after_throttle) {
                    self.coasts.drop_newest();
                }
                self.gaps.push(Span {
                    from: time_of(lift),
                    to: Some(at),
                });
            }
        }
        if bin.throttle_on() {
            self.lift = Some(self.head);
        }
    }

    fn mark_shift(&mut self, gear: Gear) {
        if gear == Gear::Neutral || gear == self.driven {
            return;
        }
        self.shifts.push(Shift {
            at: self.now,
            gear,
            up: rank(gear) > rank(self.driven),
        });
        self.driven = gear;
    }

    /// Time on the limiter. A stretch stays open for as long as the rule shows the limiter, so an
    /// engine that bounces off it draws one stretch, not many. Then it ends where the engine left.
    fn mark_limiter(&mut self, inputs: &Inputs) {
        let now = self.now;
        self.off_limiter = if inputs.on_limiter {
            None
        } else {
            self.off_limiter.or(Some(now))
        };
        let open = self.limiter.newest().is_some_and(|span| span.to.is_none());
        if open && !inputs.limiter_held {
            close(self.limiter.newest(), self.off_limiter.unwrap_or(now));
        } else if !open && inputs.on_limiter {
            self.limiter.push(Span { from: now, to: None });
        }
    }

    fn store(&mut self, k: u64, bin: Bin) {
        self.bins[slot(k)] = bin;
    }

    fn bin(&self, k: u64) -> Bin {
        self.bins[slot(k)]
    }

    /// The clock (s), for [`Span::millis`] and [`Coast::labelled`].
    #[must_use]
    pub fn now(&self) -> f64 {
        self.now
    }

    /// How long before the right edge a time on the clock is (s).
    #[must_use]
    pub fn age(&self, at: f64) -> f32 {
        (self.now - at) as f32
    }

    /// True while the clock stands, because the car does.
    #[must_use]
    pub fn resting(&self) -> bool {
        self.rest.resting()
    }

    /// The traces' points over the last `seconds`, oldest first, ending with the newest inputs at
    /// age 0. One bin older than the window comes too, so a line runs to its left edge.
    pub fn points(&self, seconds: f32) -> impl Iterator<Item = Point> + '_ {
        let bins = (finite_or(seconds, 0.0).max(0.0) / BIN_S as f32) as u64 + 2;
        let first = self.head.saturating_sub(bins.min(BINS as u64 - 1));
        let live = self.last.map(|i| Point {
            age: 0.0,
            bin: Bin::of(&i),
        });
        (first..=self.head)
            .map(|k| Point {
                age: self.age(time_of(k)),
                bin: self.bin(k),
            })
            .chain(live)
    }

    /// Gear changes, newest first.
    pub fn shifts(&self) -> impl Iterator<Item = &Shift> + '_ {
        self.shifts.iter()
    }

    /// Gaps from the throttle to the brake, newest first.
    pub fn gaps(&self) -> impl Iterator<Item = &Span> + '_ {
        self.gaps.iter()
    }

    /// Stretches with both pedals pressed since the brake came on, newest first.
    pub fn overlaps(&self) -> impl Iterator<Item = &Span> + '_ {
        self.overlaps.iter()
    }

    /// Stretches with neither pedal pressed, newest first.
    pub fn coasts(&self) -> impl Iterator<Item = &Coast> + '_ {
        self.coasts.iter()
    }

    /// Stretches on the limiter, newest first.
    pub fn limiter(&self) -> impl Iterator<Item = &Span> + '_ {
        self.limiter.iter()
    }

    /// Breaks in the stream, newest first.
    pub fn breaks(&self) -> impl Iterator<Item = &Span> + '_ {
        self.breaks.iter()
    }
}

/// Ends `span` at `at`, unless it has ended already.
fn close(span: Option<&mut Span>, at: f64) {
    if let Some(span) = span {
        span.to.get_or_insert(at);
    }
}

fn slot(k: u64) -> usize {
    (k % BINS as u64) as usize
}

fn time_of(k: u64) -> f64 {
    k as f64 * BIN_S
}

fn rank(gear: Gear) -> i32 {
    match gear {
        Gear::Reverse => -1,
        Gear::Neutral => 0,
        Gear::Forward(n) => i32::from(n),
    }
}

#[cfg(test)]
mod tests {
    use super::super::geom::{COCKPIT, HOOD};
    use super::super::shade::trail_braking;
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A car at 40 m/s in third with nothing pressed.
    fn rolling() -> Inputs {
        Inputs {
            speed_ms: 40.0,
            gear: Gear::Forward(3),
            race_on: true,
            ..Inputs::default()
        }
    }

    fn pedals(throttle: f32, brake: f32) -> Inputs {
        Inputs {
            throttle,
            brake,
            ..rolling()
        }
    }

    /// Feeds `inputs` in steps of exactly one bin.
    fn feed(trace: &mut Trace, inputs: Inputs, bins: u32) {
        for _ in 0..bins {
            trace.update(inputs, BIN_S as f32);
        }
    }

    /// The bin nearest `at` seconds on the trace's clock.
    fn value_at(trace: &Trace, at: f64) -> Bin {
        trace.bin((at / BIN_S).round() as u64)
    }

    #[test]
    fn eight_seconds_are_512_bins() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(0.5, 0.0), 700);
        let ages: Vec<f32> = trace.points(8.0).map(|p| p.age).collect();
        // The window's 512 steps, two bins beyond its left edge, and this frame's inputs.
        assert_eq!(ages.len(), 512 + 2 + 1 + 1);
        assert_eq!(ages[2], 8.0);
        assert_eq!(ages.last(), Some(&0.0));
        assert!(ages.windows(2).all(|w| w[0] >= w[1]), "oldest first");
        // 125 px a second: a bin is 1.953125 px wide.
        assert_eq!((ages[2] - ages[3]) * 125.0, 1.953_125);
    }

    #[test]
    fn a_bin_holds_the_inputs_at_its_own_time() {
        let mut trace = Trace::new();
        // A throttle that rises in proportion to time, sampled off the bins' grid.
        for i in 0..60 {
            trace.update(pedals(i as f32 * DT, 0.0), DT);
        }
        for k in 1..trace.head {
            let want = time_of(k) as f32;
            assert!((trace.bin(k).throttle - want).abs() < 1e-4, "bin {k}");
        }
    }

    #[test]
    fn the_same_drive_gives_the_same_trace_at_60_120_and_144_hz() {
        let drive = |t: f64| Inputs {
            throttle: (0.5 + 0.5 * (t * 2.1).sin()) as f32,
            brake: (0.5 - 0.6 * (t * 1.7).cos()).clamp(0.0, 1.0) as f32,
            steer: (0.8 * (t * 0.9).sin()) as f32,
            ..rolling()
        };
        let run = |hz: u32| {
            let mut trace = Trace::new();
            for i in 0..=hz * 6 {
                trace.update(drive(f64::from(i) / f64::from(hz)), 1.0 / hz as f32);
            }
            trace
        };
        let (a, b, c) = (run(60), run(120), run(144));
        for at in [1.0, 2.5, 3.75, 5.0, 5.9] {
            let want = value_at(&a, at);
            for other in [&b, &c] {
                let got = value_at(other, at);
                assert!((got.throttle - want.throttle).abs() < 0.002, "throttle at {at}");
                assert!((got.brake - want.brake).abs() < 0.002, "brake at {at}");
                assert!((got.steer - want.steer).abs() < 0.002, "steer at {at}");
            }
        }
    }

    #[test]
    fn a_twelve_bin_gap_reads_190_ms() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(1.0, 0.0), 20);
        feed(&mut trace, pedals(0.0, 0.0), 11);
        feed(&mut trace, pedals(0.0, 0.8), 4);
        let gaps: Vec<Span> = trace.gaps().copied().collect();
        assert_eq!(gaps.len(), 1);
        let span = gaps[0];
        assert_eq!(span.to.map(|to| to - span.from), Some(12.0 * BIN_S), "187.5 ms");
        assert_eq!(span.millis(trace.now()), 190);
        assert_eq!(trace.coasts().count(), 0, "a gap is not also a coast");
        // Held or pumped, the brake gives no second gap.
        feed(&mut trace, pedals(0.0, 0.8), 30);
        feed(&mut trace, pedals(0.0, 0.0), 4);
        feed(&mut trace, pedals(0.0, 0.8), 4);
        assert_eq!(trace.gaps().count(), 1);
    }

    #[test]
    fn past_half_a_second_the_gap_is_coasting() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(1.0, 0.0), 20);
        feed(&mut trace, pedals(0.0, 0.0), 30);
        let coast = trace.coasts().next().copied().expect("both pedals are up");
        assert!(!coast.labelled(trace.now()), "a brake could still make it a gap");
        feed(&mut trace, pedals(0.0, 0.0), 10);
        let coast = trace.coasts().next().copied().expect("still coasting");
        assert!(coast.span.to.is_none() && coast.labelled(trace.now()));
        feed(&mut trace, pedals(0.0, 0.8), 4);
        assert_eq!(trace.gaps().count(), 0);
        let coast = trace.coasts().next().copied().expect("the coast stays");
        assert!(coast.span.to.is_some() && coast.labelled(trace.now()));
    }

    #[test]
    fn a_short_coast_out_of_the_brake_is_labelled_from_150_ms() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(0.0, 0.8), 20);
        feed(&mut trace, pedals(0.0, 0.0), 8);
        feed(&mut trace, pedals(0.6, 0.0), 2);
        let short = trace.coasts().next().copied().expect("a coast");
        assert!(!short.labelled(trace.now()), "125 ms carries no label");
        feed(&mut trace, pedals(0.0, 0.8), 20);
        feed(&mut trace, pedals(0.0, 0.0), 11);
        let long = trace.coasts().next().copied().expect("a coast");
        assert!(long.labelled(trace.now()));
    }

    #[test]
    fn a_slow_car_does_not_coast() {
        let mut trace = Trace::new();
        let crawl = Inputs {
            speed_ms: 4.0,
            ..rolling()
        };
        feed(&mut trace, crawl, 100);
        assert_eq!(trace.coasts().count(), 0);
    }

    #[test]
    fn both_pedals_are_an_overlap_only_from_the_brake_and_only_past_60_ms() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(1.0, 0.0), 20);
        feed(&mut trace, pedals(0.6, 0.4), 3);
        feed(&mut trace, pedals(0.0, 0.8), 20);
        assert_eq!(trace.overlaps().count(), 0, "a clean hand-over");
        assert_eq!(trace.gaps().count(), 0, "there was no gap");
        // A blip on a downshift comes while the brake is held: no overlap.
        feed(&mut trace, pedals(0.7, 0.8), 10);
        assert_eq!(trace.overlaps().count(), 0);
        // Left-foot braking on the throttle.
        feed(&mut trace, pedals(1.0, 0.0), 20);
        feed(&mut trace, pedals(1.0, 0.5), 12);
        let open = trace.overlaps().next().copied().expect("both are pressed");
        assert!(open.to.is_none(), "it goes on while both are pressed");
        feed(&mut trace, pedals(0.0, 0.5), 4);
        let done = trace.overlaps().next().copied().expect("kept");
        assert_eq!(done.to.map(|to| to - done.from), Some(12.0 * BIN_S));
    }

    #[test]
    fn trail_braking_needs_the_brake_and_the_steering() {
        let mut trace = Trace::new();
        let steer = |brake: f32, steer: f32| Inputs {
            steer,
            ..pedals(0.0, brake)
        };
        feed(&mut trace, steer(0.5, 0.05), 8);
        assert!(!trace.bin(trace.head).trail);
        feed(&mut trace, steer(0.5, -0.3), 8);
        assert!(trace.bin(trace.head).trail);
        feed(&mut trace, steer(0.0, -0.3), 8);
        assert!(!trace.bin(trace.head).trail);
    }

    #[test]
    fn a_shift_is_marked_in_the_frame_the_gear_changes() {
        let mut trace = Trace::new();
        let gear = |gear: Gear| Inputs {
            gear,
            ..pedals(1.0, 0.0)
        };
        trace.update(gear(Gear::Forward(3)), DT);
        assert_eq!(trace.shifts().count(), 0, "the gear it starts in is no change");
        for _ in 0..30 {
            trace.update(gear(Gear::Forward(3)), DT);
        }
        trace.update(gear(Gear::Forward(4)), DT);
        let up = trace.shifts().next().copied().expect("marked at once");
        assert_eq!((up.gear, up.up), (Gear::Forward(4), true));
        assert_eq!(trace.age(up.at), 0.0, "at the right edge");
        // Through neutral: one mark, when the next gear is in.
        trace.update(gear(Gear::Neutral), DT);
        assert_eq!(trace.shifts().count(), 1);
        trace.update(gear(Gear::Forward(3)), DT);
        let down = trace.shifts().next().copied().expect("marked");
        assert_eq!((down.gear, down.up), (Gear::Forward(3), false));
        // Out of gear and back into the same one is no change.
        trace.update(gear(Gear::Neutral), DT);
        trace.update(gear(Gear::Forward(3)), DT);
        assert_eq!(trace.shifts().count(), 2);
        trace.update(gear(Gear::Reverse), DT);
        let back = trace.shifts().next().copied().expect("marked");
        assert_eq!((back.gear, back.up), (Gear::Reverse, false));
    }

    /// Flat out, with the limiter's state and its look as the kit gives them.
    fn limiter(on_limiter: bool, limiter_held: bool) -> Inputs {
        Inputs {
            on_limiter,
            limiter_held,
            ..pedals(1.0, 0.0)
        }
    }

    #[test]
    fn time_on_the_limiter_runs_from_its_first_frame_to_the_one_the_engine_leaves_it_in() {
        let mut trace = Trace::new();
        feed(&mut trace, limiter(false, false), 10);
        feed(&mut trace, limiter(true, true), 16);
        let open = trace.limiter().next().copied().expect("on the limiter");
        assert_eq!((open.to, trace.now() - open.from), (None, 15.0 * BIN_S));
        // The look outlasts the state, and the stretch stays open with it.
        feed(&mut trace, limiter(false, true), 31);
        assert_eq!(trace.limiter().next().map(|s| s.to), Some(None));
        // Then it ends where the engine left the limiter, not where the look ended.
        feed(&mut trace, limiter(false, false), 10);
        let done = trace.limiter().next().copied().expect("kept");
        assert_eq!(done.to.map(|to| to - done.from), Some(16.0 * BIN_S));
        assert_eq!(trace.limiter().count(), 1);
        // An upshift ends it in its own frame.
        feed(&mut trace, limiter(true, true), 8);
        let fourth = Inputs {
            gear: Gear::Forward(4),
            ..limiter(false, false)
        };
        trace.update(fourth, DT);
        let done = trace.limiter().next().copied().expect("kept");
        let shift = trace.shifts().next().copied().expect("marked");
        assert_eq!(done.to, Some(shift.at));
    }

    #[test]
    fn an_engine_bouncing_off_its_limiter_is_on_it_all_the_while() {
        let mut trace = Trace::new();
        feed(&mut trace, limiter(false, false), 10);
        // Eight times a second for the whole 12 s window: more bounces than marks are kept.
        for _ in 0..96 {
            feed(&mut trace, limiter(true, true), 4);
            feed(&mut trace, limiter(false, true), 4);
            assert_eq!(trace.limiter().next().map(|s| s.to), Some(None), "it never ends");
        }
        assert_eq!(trace.limiter().count(), 1);
        // Away from it, the next touch is a stretch of its own.
        feed(&mut trace, limiter(false, false), 1);
        feed(&mut trace, limiter(true, true), 1);
        assert_eq!(trace.limiter().count(), 2);
        // So is one after a break.
        trace.update(limiter(true, true), 0.1);
        assert_eq!(trace.limiter().count(), 3);
        // A break in the hold ends the stretch where the engine left the limiter.
        feed(&mut trace, limiter(false, true), 4);
        let left = trace.now() - 3.0 * BIN_S;
        trace.update(limiter(false, true), 0.1);
        assert_eq!(trace.limiter().next().and_then(|s| s.to), Some(left));
        assert_eq!(trace.limiter().count(), 3, "and the hold alone starts none");
    }

    /// `trace` after the dash was away for `ms` on the packets' clock, `metres` further on.
    fn back_after(trace: &mut Trace, ms: u32, metres: f32) -> Vec<Point> {
        let away = Inputs {
            clock_ms: 5_000_u32.wrapping_add(ms),
            place: [100.0 + metres, 3.0, 7.0],
            ..pedals(0.25, 0.0)
        };
        let before = Inputs {
            clock_ms: 5_000,
            place: [100.0, 3.0, 7.0],
            ..pedals(1.0, 0.0)
        };
        feed(trace, before, 64 * 20);
        trace.update(away, 0.1);
        trace.points(12.0).collect()
    }

    #[test]
    fn a_view_without_the_dash_leaves_a_gap_of_its_true_length() {
        let mut trace = Trace::new();
        let points = back_after(&mut trace, 3_000, 120.0);
        let gap = trace.breaks().next().copied().expect("a break");
        assert_eq!(gap.to, Some(gap.from + 3.0));
        assert_eq!(points.iter().filter(|p| !p.bin.live).count(), 191);
        assert!(
            points[0].bin.live && points[0].bin.throttle == 1.0,
            "the drive before it stays"
        );
    }

    #[test]
    fn a_pause_or_a_rewind_leaves_a_short_gap() {
        for (ms, metres) in [(60_000, 0.0), (0, 0.0), (u32::MAX - 4_000, 80.0)] {
            let mut trace = Trace::new();
            back_after(&mut trace, ms, metres);
            let gap = trace.breaks().next().copied().expect("a break");
            let bins = gap.to.map(|to| (to - gap.from) / BIN_S);
            assert_eq!(bins, Some(BREAK_BINS as f64), "{ms} ms, {metres} m");
        }
    }

    #[test]
    fn after_a_long_time_away_the_window_is_empty() {
        for ms in [15_900, 16_000, 16_100, 3_600_000] {
            let mut trace = Trace::new();
            let points = back_after(&mut trace, ms, 900.0);
            let live: Vec<_> = points.iter().filter(|p| p.bin.live).collect();
            assert!(live.iter().all(|p| p.age == 0.0 && p.bin.throttle == 0.25), "{ms} ms");
            assert_eq!(live.len(), 2, "{ms} ms: the newest bin and the frame itself");
        }
    }

    #[test]
    fn a_stall_breaks_the_lines_and_nothing_is_measured_across_it() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(1.0, 0.0), 64);
        let stopped = trace.now();
        trace.update(pedals(0.0, 0.9), 0.1);
        let gap = trace.breaks().next().copied().expect("a break");
        assert_eq!(gap.from, stopped);
        assert_eq!(gap.to, Some(trace.now()));
        assert_eq!(trace.now() - stopped, BREAK_BINS as f64 * BIN_S);
        let empty = trace.points(1.0).filter(|p| !p.bin.live).count();
        assert_eq!(empty as u64, BREAK_BINS - 1);
        assert_eq!(trace.gaps().count(), 0, "the brake came on inside the break");
        assert_eq!(trace.bin(trace.head).brake, 0.9, "the first bin after it is real");
        feed(&mut trace, pedals(0.0, 0.9), 10);
        assert_eq!(trace.gaps().count(), 0);
    }

    #[test]
    fn the_clock_stops_a_second_after_the_car_stands_with_no_input() {
        let mut trace = Trace::new();
        let still = Inputs {
            speed_ms: 0.0,
            ..rolling()
        };
        for _ in 0..59 {
            trace.update(still, DT);
        }
        assert!(!trace.resting());
        for _ in 0..5 {
            trace.update(still, DT);
        }
        assert!(trace.resting());
        let stopped = trace.now();
        for _ in 0..600 {
            trace.update(still, DT);
        }
        assert_eq!(trace.now(), stopped, "an idle dash does not scroll");
        // A pause while standing changes nothing.
        trace.update(still, 0.1);
        assert_eq!((trace.now(), trace.breaks().count()), (stopped, 0));
        // The next input starts it again, after a break.
        trace.update(Inputs { throttle: 0.4, ..still }, DT);
        assert!(!trace.resting() && trace.now() > stopped);
        assert_eq!(trace.breaks().count(), 1);
    }

    #[test]
    fn a_held_brake_a_turned_wheel_and_a_gear_change_are_inputs() {
        let still = Inputs {
            speed_ms: 0.0,
            ..rolling()
        };
        let mut held = Trace::new();
        let mut wheel = Trace::new();
        let mut gears = Trace::new();
        for i in 0..200u8 {
            held.update(Inputs { brake: 1.0, ..still }, DT);
            wheel.update(
                Inputs {
                    steer: (f32::from(i) * 0.05).sin(),
                    ..still
                },
                DT,
            );
            gears.update(
                Inputs {
                    gear: Gear::Forward(1 + (i / 30) % 2),
                    ..still
                },
                DT,
            );
        }
        assert!(!held.resting() && !wheel.resting() && !gears.resting());
    }

    #[test]
    fn the_osd_preview_and_the_race_do_not_share_a_trace() {
        let mut trace = Trace::new();
        feed(&mut trace, pedals(1.0, 0.0), 64);
        let preview = Inputs {
            race_on: false,
            ..pedals(0.3, 0.0)
        };
        trace.update(preview, DT);
        assert_eq!(trace.points(8.0).filter(|p| p.bin.live).count(), 2);
        feed(&mut trace, preview, 64);
        assert!(trace.points(8.0).all(|p| !p.bin.live || p.bin.throttle < 0.31));
        trace.update(pedals(1.0, 0.0), DT);
        assert!(trace.points(8.0).all(|p| !p.bin.live || p.bin.throttle == 1.0));
    }

    #[test]
    fn two_shifts_eight_seconds_apart_stand_1000_px_apart_at_any_frame_rate() {
        for fps in [60, 120, 144] {
            let mut trace = Trace::new();
            for frame in 0..=10 * fps {
                let gear = Gear::Forward(3 + u8::from(frame >= fps) + u8::from(frame >= 9 * fps));
                trace.update(Inputs { gear, ..rolling() }, 1.0 / fps as f32);
            }
            let x: Vec<_> = trace.shifts().map(|s| HOOD.window.x(trace.age(s.at))).collect();
            assert_eq!(x.len(), 2, "{fps}");
            assert!((x[0] - x[1] - 1000.0).abs() < 0.01, "{fps}: {x:?}");
        }
    }

    #[test]
    fn everything_on_the_paper_moves_by_the_same_distance_in_a_frame() {
        // A stretch on the limiter, an upshift, a lift, a gap, a braking with the steering on from
        // half way, both pedals at once and a coast: 6 s, then 1.5 s in which all of it scrolls on.
        let drive = |t: f32| {
            let within = |from: f32, to: f32| (from..to).contains(&t);
            Inputs {
                throttle: f32::from(u8::from(within(0.0, 1.5) || within(3.0, 3.4) || t >= 5.0)),
                brake: if within(1.7, 3.2) { 0.7 } else { 0.0 },
                steer: if within(2.4, 3.0) { -0.4 } else { 0.0 },
                on_limiter: within(0.5, 0.9),
                limiter_held: within(0.5, 0.9),
                gear: Gear::Forward(3 + u8::from(t >= 1.0)),
                ..rolling()
            }
        };
        let w = COCKPIT.window;
        // Where each mark stands, and where the traces' own points do.
        let marks = |trace: &Trace| {
            let mut at: Vec<f64> = trace.shifts().map(|s| s.at).collect();
            let coasts = trace.coasts().map(|c| &c.span);
            for span in (trace.gaps().chain(trace.overlaps()).chain(trace.limiter())).chain(coasts) {
                at.extend([Some(span.from), span.to].into_iter().flatten());
            }
            let mut x: Vec<_> = at.iter().map(|&at| w.x(trace.age(at))).collect();
            trail_braking(trace.points(w.seconds()), &w, |r| x.extend([r.min.x, r.max.x]));
            let pressed = trace.points(w.seconds()).find(|p| p.bin.brake_on());
            x.extend(pressed.map(|p| w.x(p.age)));
            x
        };
        for fps in [60u16, 120, 144] {
            let mut trace = Trace::new();
            let dt = 1.0 / f32::from(fps);
            let mut before: Option<Vec<f32>> = None;
            for frame in 0..=(7.5 * f32::from(fps)) as u16 {
                let t = f32::from(frame) * dt;
                trace.update(drive(t), dt);
                if t < 6.0 {
                    continue;
                }
                let now = marks(&trace);
                if let Some(before) = before.replace(now.clone()) {
                    assert_eq!(before.len(), now.len(), "{fps}");
                    // An upshift, a gap, an overlap, two coasts, the limiter, 13 lines, the brake.
                    assert!(now.len() > 30, "{fps}: {}", now.len());
                    for (a, b) in before.iter().zip(&now) {
                        assert!((a - b - 125.0 * dt).abs() < 0.01, "{fps}: {a} to {b}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_long_drive_keeps_the_last_sixteen_seconds() {
        let mut trace = Trace::new();
        for i in 0..64 * 60 {
            let throttle = if i < 64 * 40 { 1.0 } else { 0.25 };
            trace.update(pedals(throttle, 0.0), BIN_S as f32);
        }
        assert!(trace.points(12.0).all(|p| p.bin.live && p.bin.throttle == 0.25));
        assert_eq!(trace.points(100.0).count(), BINS + 1);
    }

    #[test]
    fn bad_numbers_never_reach_the_window() {
        let mut trace = Trace::new();
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30, -1e30, 0.5];
        for i in 0..2000usize {
            let pick = |k: usize| bad[(i / (k + 1) + k) % bad.len()];
            trace.update(
                Inputs {
                    throttle: pick(0),
                    brake: pick(1),
                    steer: pick(2),
                    speed_ms: pick(3),
                    gear: Gear::from_raw((i % 256) as u8),
                    on_limiter: i % 3 == 0,
                    limiter_held: i % 5 != 0,
                    race_on: i % 97 != 0,
                    clock_ms: (i as u32).wrapping_mul(0x9E37_79B9),
                    place: [pick(5), pick(6), pick(7)],
                },
                pick(4),
            );
            assert!(trace.now().is_finite());
        }
        for p in trace.points(12.0) {
            assert!((0.0..=1.0).contains(&p.bin.throttle) && (0.0..=1.0).contains(&p.bin.brake));
            assert!((-1.0..=1.0).contains(&p.bin.steer) && p.age.is_finite() && p.age >= 0.0);
        }
    }
}
