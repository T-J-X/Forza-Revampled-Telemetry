//! The four wheel records: what each wheel felt over the last 128 m of road.
//!
//! Every wheel has a pen on its own strip of smoked paper, and the paper runs at road speed. It is
//! kept as [`BINS`] bins of [`BIN_M`] each. A bin holds the largest swing its pen reached and
//! where, so a kerb strike of a single packet survives; bins the car crosses between two packets
//! (above 108 km/h at 60 packets a second) are filled from both. `RESEARCH.md` sections 4 to 6;
//! board R2.1 for what is drawn.
use super::quarter_car::Fallback;
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;

/// Bins in a record.
pub const BINS: usize = 256;
/// Road in a bin (m).
pub const BIN_M: f32 = 0.5;
/// Road in a record (m).
pub const SPAN_M: f32 = BINS as f32 * BIN_M;
/// Distance between the notches cut in the paper's edge, in bins (10 m).
pub const NOTCH_BINS: u32 = 20;

/// Wheels, in the packet's order: front left, front right, rear left, rear right.
pub const WHEELS: usize = 4;

/// Travel away from the wheel's own average that takes its pen to the stop (share of the stroke).
const FULL_SWING: f32 = 0.25;
/// Time constant of that average (s): body motion and wheel hop pass, load and sag do not.
const AVERAGE_S: f32 = 3.0;
/// Slower than this the car stands still, and so does the paper (m/s).
const STILL_MS: f32 = 0.3;
/// Longest frame that still counts as driving (s); after a longer one the dash was hidden.
const RESUME_S: f32 = 0.25;
/// The tyre has let go beyond this normalised slip (the game's own definition).
const GRIP: f32 = 1.0;
/// Slip ratio beyond [`GRIP`] that smears the widest band.
const WIDEST_SPIN: f32 = 2.0;
/// Pedal travel that counts as pressed.
const PEDAL: f32 = 0.1;
/// All four wheels hang at full stretch below this travel: the car is in the air.
const AIRBORNE: f32 = 0.02;
/// Teeth a rough surface adds, at the game's full rumble (share of the pen's swing).
const ROUGH: f32 = 0.35;
/// Teeth a kerb always shows, and what the rumble adds to them.
const KERB: (f32, f32) = (0.55, 0.45);
/// Speed above which silent suspension fields are suspicious (m/s).
const MOVING_MS: f32 = 5.0;
/// Silence that calls the model in (s): before the fields have ever moved, and after.
const SILENT_S: (f32, f32) = (2.0, 8.0);

/// What a pen did over a bin, the one that matters most last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Mark {
    /// An ordinary line.
    #[default]
    Ink,
    /// On a rumble strip.
    Kerb,
    /// The wheel spins under power: the pen smears a band.
    Spin,
    /// The wheel is locked: the pen skips.
    Lock,
    /// In the air: no ink.
    Air,
    /// Pen lifted for a gear change, as Wiechert's was for his minute marks: no ink.
    Lift,
}

impl Mark {
    /// True when the pen is off the paper.
    #[must_use]
    pub fn blank(self) -> bool {
        matches!(self, Mark::Air | Mark::Lift)
    }
}

/// One bin of a record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bin {
    /// The pen's swing, -1 to 1 from stop to stop; compression is positive.
    pub swing: f32,
    /// Where in the bin it was written (m from its start).
    pub at: f32,
    /// How far the wheel spins beyond its grip, 0 to 1.
    pub spin: f32,
    /// Normalised slip angle, -1 to 1 at 1.5 times the grip limit.
    pub slide: f32,
    /// What the pen did.
    pub mark: Mark,
    /// The wheel was in water.
    pub wet: bool,
    written: bool,
}

impl Bin {
    const CLEAN: Bin = Bin {
        swing: 0.0,
        at: 0.0,
        spin: 0.0,
        slide: 0.0,
        mark: Mark::Ink,
        wet: false,
        written: false,
    };

    fn hold(&mut self, s: &Sample, at: f32, tooth: f32) {
        let swing = (s.swing + tooth * s.teeth).clamp(-1.0, 1.0);
        if !self.written || swing.abs() >= self.swing.abs() {
            self.swing = swing;
            self.at = at;
        }
        self.spin = self.spin.max(s.spin);
        if s.slide.abs() > self.slide.abs() {
            self.slide = s.slide;
        }
        self.mark = self.mark.max(s.mark);
        self.wet |= s.wet;
        self.written = true;
    }
}

/// One wheel as a packet describes it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wheel {
    /// Suspension travel: 0 at full stretch, 1 at full compression.
    pub travel: f32,
    /// Surface rumble, a force-feedback level.
    pub rumble: f32,
    /// On a rumble strip.
    pub kerb: bool,
    /// In a puddle.
    pub wet: bool,
    /// Normalised slip ratio: beyond 1 the tyre has let go.
    pub slip: f32,
    /// Normalised slip angle, likewise.
    pub slide: f32,
}

impl Wheel {
    /// The four wheels of a packet.
    #[must_use]
    pub fn read(t: &FH6TelemetryData) -> [Wheel; WHEELS] {
        let wheel = |travel, rumble, kerb: i32, puddle: i32, slip, slide| Wheel {
            travel: finite_or(travel, 0.0).clamp(0.0, 1.0),
            rumble: finite_or(rumble, 0.0).abs().min(1.0),
            kerb: kerb != 0,
            wet: puddle != 0,
            slip: finite_or(slip, 0.0),
            slide: finite_or(slide, 0.0),
        };
        [
            wheel(
                t.normalized_suspension_travel_fl,
                t.surface_rumble_fl,
                t.wheel_on_rumble_strip_fl,
                t.wheel_in_puddle_fl,
                t.tire_slip_ratio_fl,
                t.tire_slip_angle_fl,
            ),
            wheel(
                t.normalized_suspension_travel_fr,
                t.surface_rumble_fr,
                t.wheel_on_rumble_strip_fr,
                t.wheel_in_puddle_fr,
                t.tire_slip_ratio_fr,
                t.tire_slip_angle_fr,
            ),
            wheel(
                t.normalized_suspension_travel_rl,
                t.surface_rumble_rl,
                t.wheel_on_rumble_strip_rl,
                t.wheel_in_puddle_rl,
                t.tire_slip_ratio_rl,
                t.tire_slip_angle_rl,
            ),
            wheel(
                t.normalized_suspension_travel_rr,
                t.surface_rumble_rr,
                t.wheel_on_rumble_strip_rr,
                t.wheel_in_puddle_rr,
                t.tire_slip_ratio_rr,
                t.tire_slip_angle_rr,
            ),
        ]
    }
}

/// One frame of driving, as the records need it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Drive {
    /// Frame time (s).
    pub dt: f32,
    /// Road speed (m/s).
    pub speed: f32,
    /// In reverse: a drum never turns back, so the paper waits.
    pub reverse: bool,
    /// Pedals and handbrake, 0 to 1.
    pub throttle: f32,
    pub brake: f32,
    pub handbrake: f32,
    /// The pens are lifted for a gear change.
    pub lifted: bool,
    /// The body's upward acceleration (m/s²), for the model.
    pub accel_up: f32,
    /// The wheels, in the packet's order.
    pub wheels: [Wheel; WHEELS],
}

/// What a pen writes at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Sample {
    swing: f32,
    teeth: f32,
    spin: f32,
    slide: f32,
    mark: Mark,
    wet: bool,
}

impl Sample {
    /// Between two packets: levels run straight from one to the other, states wait for the second.
    fn between(a: &Sample, b: &Sample, t: f32) -> Sample {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Sample {
            swing: mix(a.swing, b.swing),
            teeth: mix(a.teeth, b.teeth),
            spin: mix(a.spin, b.spin),
            slide: mix(a.slide, b.slide),
            mark: a.mark,
            wet: a.wet,
        }
    }
}

/// Where the travel comes from: the packet, or the model while the packet's fields are silent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Source {
    last: [f32; WHEELS],
    silent_s: f32,
    /// The fields have moved at least once.
    alive: bool,
    modelled: bool,
    model: Fallback,
}

impl Source {
    /// This frame's travel; true beside it when the source has just changed.
    fn read(&mut self, d: &Drive, dt: f32) -> ([f32; WHEELS], bool) {
        let now = d.wheels.map(|w| finite_or(w.travel, 0.0).clamp(0.0, 1.0));
        let moved = now.iter().zip(&self.last).any(|(a, b)| (a - b).abs() > 1e-5);
        let was = self.modelled;
        self.last = now;
        if moved {
            self.alive = true;
            self.modelled = false;
            self.silent_s = 0.0;
        } else if d.speed > MOVING_MS {
            let limit = if self.alive { SILENT_S.1 } else { SILENT_S.0 };
            self.silent_s = (self.silent_s + dt).min(limit);
            self.modelled = self.silent_s >= limit;
        }
        let model = self.model.update(d.accel_up, dt);
        let travel = if self.modelled { [model; WHEELS] } else { now };
        (travel, was != self.modelled)
    }
}

/// The four records.
#[derive(Debug, Clone)]
pub struct Record {
    bins: [[Bin; BINS]; WHEELS],
    /// The bin the pens stand on, and the road already written in it (m).
    open: usize,
    phase: f32,
    /// Bins opened on this sheet, for the notches and the teeth.
    opened: u32,
    /// Bins with ink in them, up to [`BINS`].
    filled: usize,
    average: [f32; WHEELS],
    last: [Sample; WHEELS],
    source: Source,
    started: bool,
}

impl Default for Record {
    fn default() -> Self {
        Self::new()
    }
}

impl Record {
    /// A clean sheet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bins: [[Bin::CLEAN; BINS]; WHEELS],
            open: 0,
            phase: 0.0,
            opened: 0,
            filled: 1,
            average: [0.0; WHEELS],
            last: [Sample::default(); WHEELS],
            source: Source::default(),
            started: false,
        }
    }

    /// Runs the paper on by one frame and writes what the wheels felt.
    pub fn advance(&mut self, d: &Drive) {
        let dt = finite_or(d.dt, 0.0).max(0.0);
        let dt = if dt > RESUME_S { 0.0 } else { dt };
        let speed = finite_or(d.speed, 0.0).max(0.0);
        let road = if d.reverse || speed < STILL_MS {
            0.0
        } else {
            (speed * dt).min(SPAN_M)
        };
        let now = self.sense(d, dt, road > 0.0);
        if !self.started {
            self.started = true;
            self.last = now;
        }
        let mut run = 0.0;
        while road - run >= BIN_M - self.phase {
            run += BIN_M - self.phase;
            self.next_bin();
            // Bins the car also leaves before this packet get what lies between the two.
            if road - run >= BIN_M {
                let t = (run + 0.5 * BIN_M) / road;
                let tooth = self.tooth();
                for ((bins, a), b) in self.bins.iter_mut().zip(&self.last).zip(&now) {
                    bins[self.open].hold(&Sample::between(a, b, t), 0.5 * BIN_M, tooth);
                }
            }
        }
        self.phase += road - run;
        let tooth = self.tooth();
        for (bins, s) in self.bins.iter_mut().zip(&now) {
            bins[self.open].hold(s, self.phase, tooth);
        }
        self.last = now;
    }

    /// This frame's samples.
    fn sense(&mut self, d: &Drive, dt: f32, rolling: bool) -> [Sample; WHEELS] {
        let (travel, switched) = self.source.read(d, dt);
        if switched || !self.started {
            self.average = travel;
        }
        let hanging = self.source.alive && !self.source.modelled;
        let air = hanging && travel.iter().all(|t| *t < AIRBORNE);
        if rolling && !air {
            let k = 1.0 - (-dt / AVERAGE_S).exp();
            for (a, t) in self.average.iter_mut().zip(&travel) {
                *a += (t - *a) * k;
            }
        }
        core::array::from_fn(|i| {
            let w = &d.wheels[i];
            let (slip, slide) = (finite_or(w.slip, 0.0).abs(), finite_or(w.slide, 0.0));
            let rear = i >= 2;
            let braked = d.brake > PEDAL && d.brake >= d.throttle || rear && d.handbrake > PEDAL;
            let spins = slip > GRIP && !braked && d.throttle > PEDAL;
            let rumble = finite_or(w.rumble, 0.0).clamp(0.0, 1.0);
            Sample {
                swing: ((travel[i] - self.average[i]) / FULL_SWING).clamp(-1.0, 1.0),
                teeth: if air {
                    0.0
                } else if w.kerb {
                    KERB.0 + KERB.1 * rumble
                } else {
                    ROUGH * rumble
                },
                spin: if spins {
                    ((slip - GRIP) / WIDEST_SPIN).min(1.0)
                } else {
                    0.0
                },
                slide: (slide / (1.5 * GRIP)).clamp(-1.0, 1.0),
                mark: if d.lifted {
                    Mark::Lift
                } else if air {
                    Mark::Air
                } else if slip > GRIP && braked {
                    Mark::Lock
                } else if spins {
                    Mark::Spin
                } else if w.kerb {
                    Mark::Kerb
                } else {
                    Mark::Ink
                },
                wet: w.wet && !air,
            }
        })
    }

    fn next_bin(&mut self) {
        self.open = (self.open + 1) % BINS;
        self.phase = 0.0;
        self.opened = self.opened.wrapping_add(1);
        self.filled = (self.filled + 1).min(BINS);
        for bins in &mut self.bins {
            bins[self.open] = Bin::CLEAN;
        }
    }

    /// Teeth swing to one side in even bins and to the other in odd ones, so they stand still on
    /// the paper. The pitch is the chart's, not the kerb's: the game sends no pitch.
    fn tooth(&self) -> f32 {
        if self.even(0) {
            1.0
        } else {
            -1.0
        }
    }

    /// Bin `age` of wheel `w`, 0 being the one its pen stands on, and how far behind the pen its
    /// ink lies (m); `None` where the paper is still clean.
    #[must_use]
    pub fn bin(&self, w: usize, age: usize) -> Option<(f32, &Bin)> {
        if age >= self.filled {
            return None;
        }
        let b = self.bins.get(w)?.get((self.open + BINS - age) % BINS)?;
        b.written.then_some((self.phase + age as f32 * BIN_M - b.at, b))
    }

    /// The road bin `age` covers, its near end first (m behind the pens).
    #[must_use]
    pub fn road(&self, age: usize) -> (f32, f32) {
        let far = self.phase + age as f32 * BIN_M;
        ((far - BIN_M).max(0.0), far)
    }

    /// The bin that covers the road `d` metres behind the pens.
    #[must_use]
    pub fn age_at(&self, d: f32) -> usize {
        ((d - self.phase) / BIN_M).ceil().clamp(0.0, BINS as f32) as usize
    }

    /// True for every other bin of the sheet; a bin keeps its answer for as long as it lasts.
    #[must_use]
    pub fn even(&self, age: usize) -> bool {
        self.opened.wrapping_sub(age as u32).is_multiple_of(2)
    }

    /// Where wheel `w`'s pen stands without the teeth, and the teeth it shakes with (both a share
    /// of its swing).
    #[must_use]
    pub fn pen(&self, w: usize) -> (f32, f32) {
        self.last.get(w).map_or((0.0, 0.0), |s| (s.swing, s.teeth))
    }

    /// What wheel `w`'s pen is doing now.
    #[must_use]
    pub fn mark(&self, w: usize) -> Mark {
        self.last.get(w).map_or(Mark::Ink, |s| s.mark)
    }

    /// Road since the last notch in the paper's edge (m).
    #[must_use]
    pub fn since_notch(&self) -> f32 {
        (self.opened % NOTCH_BINS) as f32 * BIN_M + self.phase
    }

    /// The records come from the model, not from the game (the dash prints `MODEL`).
    #[must_use]
    pub fn modelled(&self) -> bool {
        self.source.modelled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FPS: f32 = 60.0;

    /// Cruising at `speed` with every wheel at `travel`.
    fn cruise(speed: f32, travel: f32) -> Drive {
        Drive {
            dt: 1.0 / FPS,
            speed,
            wheels: [Wheel {
                travel,
                ..Wheel::default()
            }; WHEELS],
            ..Drive::default()
        }
    }

    /// Drives `metres` as `d`.
    fn drive(r: &mut Record, d: &Drive, metres: f32) {
        for _ in 0..(metres / (d.speed * d.dt)).round() as u32 {
            r.advance(d);
        }
    }

    /// The distance behind the pen and the bin of wheel `w`'s largest swing.
    fn peak(r: &Record, w: usize) -> (f32, Bin) {
        (0..BINS)
            .filter_map(|a| r.bin(w, a))
            .map(|(d, b)| (d, *b))
            .fold(
                (0.0, Bin::CLEAN),
                |m, x| if x.1.swing.abs() > m.1.swing.abs() { x } else { m },
            )
    }

    #[test]
    fn a_record_is_128_metres_in_half_metre_bins() {
        assert_eq!(SPAN_M, 128.0);
        let mut r = Record::new();
        drive(&mut r, &cruise(30.0, 0.5), 200.0);
        let (d, _) = r.bin(0, BINS - 1).expect("a full record");
        assert!((SPAN_M - BIN_M..=SPAN_M).contains(&d), "{d}");
        assert!(r.bin(0, BINS).is_none() && r.bin(WHEELS, 0).is_none());
    }

    #[test]
    fn a_strike_of_one_packet_survives_and_travels_at_road_speed() {
        for kmh in [10.0, 50.0, 108.0, 300.0, 400.0] {
            let speed = kmh / 3.6;
            let mut r = Record::new();
            let d = cruise(speed, 0.5);
            drive(&mut r, &d, 40.0);
            let mut hit = d;
            hit.wheels[1].travel = 0.7;
            r.advance(&hit);
            let after = (60.0 / (speed * d.dt)).round();
            for _ in 0..after as u32 {
                r.advance(&d);
            }
            let (dist, bin) = peak(&r, 1);
            let road = after * speed * d.dt;
            assert!((bin.swing - 0.2 / FULL_SWING).abs() < 0.02, "{kmh} km/h: {}", bin.swing);
            assert!((dist - road).abs() < 0.01 * road, "{kmh} km/h: {dist} m, not {road}");
            for w in [0, 2, 3] {
                assert!(peak(&r, w).1.swing.abs() < 0.02, "{kmh} km/h: only the touched wheel");
            }
        }
    }

    #[test]
    fn bins_between_sparse_packets_are_filled_from_both() {
        // 400 km/h at 60 packets a second: 1.85 m a packet, so most bins never see one.
        let mut r = Record::new();
        let d = cruise(400.0 / 3.6, 0.5);
        drive(&mut r, &d, 60.0);
        let mut hit = d;
        hit.wheels[0].travel = 0.75;
        hit.wheels[0].kerb = true;
        r.advance(&hit);
        r.advance(&d);
        let bins: Vec<Bin> = (0..60).map(|a| *r.bin(0, a).expect("no gap").1).collect();
        assert!(bins.iter().all(|b| !b.mark.blank()));
        let kerbs = bins.iter().filter(|b| b.mark == Mark::Kerb).count();
        assert!((1..=5).contains(&kerbs), "{kerbs} bins on the kerb");
        // Each distance follows the one before: no bin is drawn out of order.
        let at: Vec<f32> = (0..60).filter_map(|a| r.bin(0, a)).map(|x| x.0).collect();
        assert!(at.windows(2).all(|w| w[1] >= w[0]), "{at:?}");
    }

    #[test]
    fn the_ink_lies_on_the_road_it_was_written_over_at_any_frame_rate() {
        let road = |x: f32| 0.5 + 0.12 * (x * 0.9).sin() + 0.05 * (x * 2.3).sin();
        for fps in [60.0, 120.0, 144.0] {
            let mut r = Record::new();
            let mut d = cruise(25.0, 0.5);
            d.dt = 1.0 / fps;
            r.advance(&Drive { dt: 0.0, ..d });
            let mut x = 0.0;
            for _ in 0..(6.0 * fps) as u32 {
                x += d.speed * d.dt;
                d.wheels = d.wheels.map(|w| Wheel { travel: road(x), ..w });
                r.advance(&d);
            }
            for (dist, b) in (0..BINS).filter_map(|a| r.bin(0, a)) {
                let felt = 0.5 + b.swing * FULL_SWING;
                assert!((felt - road(x - dist)).abs() < 0.02, "{fps} fps, {dist} m: {felt}");
            }
        }
    }

    #[test]
    fn the_paper_waits_while_the_car_stands_or_backs_up() {
        let mut r = Record::new();
        let d = cruise(20.0, 0.5);
        drive(&mut r, &d, 30.0);
        let before = (r.bin(0, 7).map(|x| x.0), r.since_notch());
        for still in [
            Drive { speed: 0.0, ..d },
            Drive { speed: 0.2, ..d },
            Drive { reverse: true, ..d },
            Drive { dt: 0.4, ..d },
            Drive { dt: 0.0, ..d },
        ] {
            for _ in 0..120 {
                r.advance(&still);
            }
            assert_eq!(before, (r.bin(0, 7).map(|x| x.0), r.since_notch()), "{still:?}");
        }
    }

    #[test]
    fn load_and_sag_fade_but_body_motion_and_wheel_hop_stay() {
        let mut r = Record::new();
        let d = cruise(30.0, 0.5);
        drive(&mut r, &d, 60.0);
        // More fuel aboard: the car sits lower from here on.
        let low = cruise(30.0, 0.6);
        r.advance(&low);
        assert!((r.pen(0).0 - 0.4).abs() < 0.01);
        drive(&mut r, &low, 30.0 * 12.0);
        assert!(r.pen(0).0.abs() < 0.02, "{}", r.pen(0).0);
        for hz in [1.369_f32, 11.947] {
            let mut top = 0.0_f32;
            for i in 0..600 {
                let mut x = low;
                let s = (std::f32::consts::TAU * hz * i as f32 / FPS).sin();
                x.wheels = x.wheels.map(|w| Wheel {
                    travel: 0.6 + 0.1 * s,
                    ..w
                });
                r.advance(&x);
                top = if i > 300 { top.max(r.pen(0).0.abs()) } else { top };
            }
            assert!(top > 0.94 * 0.1 / FULL_SWING, "{hz} Hz passes at {top}");
        }
    }

    #[test]
    fn a_jump_leaves_a_gap_and_the_landing_a_clipped_spike() {
        let mut r = Record::new();
        let d = cruise(30.0, 0.5);
        drive(&mut r, &d, 60.0);
        let air = cruise(30.0, 0.0);
        drive(&mut r, &air, 45.0);
        assert_eq!(r.mark(0), Mark::Air);
        drive(&mut r, &cruise(30.0, 0.95), 1.0);
        drive(&mut r, &d, 10.0);
        let gap = (0..BINS).filter_map(|a| r.bin(0, a)).filter(|x| x.1.mark == Mark::Air);
        let (near, far) = gap.fold((f32::MAX, 0.0_f32), |m, x| (m.0.min(x.0), m.1.max(x.0)));
        assert!(
            (near - 11.0).abs() < 1.1 && (far - 56.0).abs() < 1.1,
            "{near} to {far} m"
        );
        assert_eq!(peak(&r, 0).1.swing, 1.0, "the landing hits the stop");
        // The average held still in the air: back on the road the pen is home.
        assert!(r.pen(0).0.abs() < 0.12, "{}", r.pen(0).0);
        // Three wheels off the ground are not a jump.
        let mut three = air;
        three.wheels[3].travel = 0.4;
        r.advance(&three);
        assert_ne!(r.mark(0), Mark::Air);
    }

    #[test]
    fn silent_suspension_calls_the_model_in_and_a_live_one_sends_it_away() {
        let mut r = Record::new();
        let mut d = cruise(20.0, 0.0);
        let frames = |r: &mut Record, d: &Drive, s: f32| (0..(s * FPS) as u32).for_each(|_| r.advance(d));
        frames(&mut r, &Drive { speed: 3.0, ..d }, 5.0);
        assert!(!r.modelled(), "too slow to tell");
        frames(&mut r, &d, 1.9);
        assert!(!r.modelled() && !r.mark(0).blank(), "silence is not a jump");
        frames(&mut r, &d, 0.2);
        assert!(r.modelled());
        assert!(r.pen(0).0.abs() < 1e-3, "no jolt when the model takes over");
        d.accel_up = 3.0;
        frames(&mut r, &d, 0.3);
        assert!(
            r.pen(0).0 > 0.3,
            "the body thrown up presses the spring: {}",
            r.pen(0).0
        );
        r.advance(&cruise(20.0, 0.45));
        assert!(!r.modelled() && r.pen(0).0.abs() < 1e-3);
        // Three seconds in the air with live fields are a jump, not silence.
        frames(&mut r, &cruise(20.0, 0.0), 3.0);
        assert!(!r.modelled() && r.mark(2) == Mark::Air);
    }

    #[test]
    fn pedals_tell_spin_from_lock() {
        let mark = |slip: f32, throttle: f32, brake: f32, handbrake: f32| {
            let mut r = Record::new();
            let mut d = cruise(20.0, 0.5);
            (d.throttle, d.brake, d.handbrake) = (throttle, brake, handbrake);
            d.wheels = d.wheels.map(|w| Wheel { slip, ..w });
            r.advance(&d);
            (r.mark(0), r.mark(2))
        };
        assert_eq!(mark(1.4, 1.0, 0.0, 0.0), (Mark::Spin, Mark::Spin));
        assert_eq!(mark(-1.4, 1.0, 0.0, 0.0), (Mark::Spin, Mark::Spin), "whatever its sign");
        assert_eq!(mark(1.4, 0.0, 0.8, 0.0), (Mark::Lock, Mark::Lock));
        assert_eq!(mark(1.4, 0.3, 0.8, 0.0), (Mark::Lock, Mark::Lock));
        assert_eq!(
            mark(1.4, 0.9, 0.0, 1.0),
            (Mark::Spin, Mark::Lock),
            "the handbrake holds the rear"
        );
        assert_eq!(mark(1.4, 0.0, 0.0, 0.0), (Mark::Ink, Mark::Ink), "coasting");
        assert_eq!(mark(0.9, 1.0, 1.0, 1.0), (Mark::Ink, Mark::Ink), "within its grip");
    }

    #[test]
    fn a_kerb_bites_one_tooth_a_bin_and_only_under_its_wheels() {
        let mut r = Record::new();
        let d = cruise(27.0, 0.5);
        drive(&mut r, &d, 50.0);
        let mut kerb = d;
        for w in [0, 2] {
            kerb.wheels[w].kerb = true;
            kerb.wheels[w].rumble = 0.8;
        }
        drive(&mut r, &kerb, 9.0);
        drive(&mut r, &d, 20.0);
        let teeth: Vec<f32> = (0..BINS)
            .filter_map(|a| r.bin(0, a))
            .filter(|x| x.1.mark == Mark::Kerb)
            .map(|x| x.1.swing)
            .collect();
        assert!((17..=20).contains(&teeth.len()), "{} teeth over 9 m", teeth.len());
        assert!(teeth.windows(2).all(|t| t[0] * t[1] < 0.0), "side to side: {teeth:?}");
        assert!(teeth.iter().all(|t| t.abs() > 0.85), "{teeth:?}");
        assert!(peak(&r, 1).1.swing.abs() < 0.02 && peak(&r, 3).1.swing.abs() < 0.02);
    }

    #[test]
    fn a_gear_change_lifts_every_pen_and_water_keeps_its_length() {
        let mut r = Record::new();
        let d = cruise(30.0, 0.5);
        drive(&mut r, &d, 50.0);
        drive(&mut r, &Drive { lifted: true, ..d }, 2.5);
        let mut wet = d;
        wet.wheels[3].wet = true;
        drive(&mut r, &wet, 6.0);
        drive(&mut r, &d, 12.0);
        for w in 0..WHEELS {
            let gap = (0..BINS)
                .filter_map(|a| r.bin(w, a))
                .filter(|x| x.1.mark == Mark::Lift)
                .count();
            assert!((5..=7).contains(&gap), "wheel {w}: {gap} bins");
        }
        let water = |w| (0..BINS).filter_map(|a| r.bin(w, a)).filter(|x| x.1.wet).count();
        assert!((12..=14).contains(&water(3)) && water(0) == 0, "{}", water(3));
    }

    #[test]
    fn notches_come_every_ten_metres() {
        let mut r = Record::new();
        let d = cruise(12.0, 0.5);
        let (mut notches, mut last) = (0, 0.0);
        for _ in 0..(105.0 / 0.2) as u32 {
            r.advance(&d);
            notches += u32::from(r.since_notch() < last);
            last = r.since_notch();
            assert!((0.0..=10.0).contains(&last));
        }
        assert_eq!(notches, 10);
    }

    #[test]
    fn hostile_packets_leave_a_finite_record() {
        let mut r = Record::new();
        let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1.0e30, -1.0e30, 0.0, 1.0];
        for i in 0..4000_usize {
            let v = |k: usize| odd[(i * 7 + k * 3 + i / 5) % odd.len()];
            let mut t = FH6TelemetryData {
                normalized_suspension_travel_fl: v(0),
                normalized_suspension_travel_rr: v(1),
                surface_rumble_fr: v(2),
                tire_slip_ratio_rl: v(3),
                tire_slip_angle_fl: v(4),
                ..Default::default()
            };
            t.wheel_on_rumble_strip_fl = i32::MIN;
            r.advance(&Drive {
                dt: [1.0 / 60.0, f32::NAN, -1.0, 0.2][i % 4],
                speed: v(5),
                throttle: v(6),
                brake: v(7),
                handbrake: v(8),
                accel_up: v(9),
                wheels: Wheel::read(&t),
                ..Drive::default()
            });
            for w in 0..WHEELS {
                let (swing, teeth) = r.pen(w);
                assert!(swing.abs() <= 1.0 && (0.0..=1.0).contains(&teeth));
                for (d, b) in (0..BINS).filter_map(|a| r.bin(w, a)) {
                    assert!((-0.01..=SPAN_M + BIN_M).contains(&d), "{d}");
                    assert!(b.swing.abs() <= 1.0 && (0.0..=1.0).contains(&b.spin) && b.slide.abs() <= 1.0);
                }
            }
        }
    }
}
