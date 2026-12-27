//! What the multi-function display shows, with no painter: GT7's pages rebuilt from what FH6
//! sends, and which page is up. The pages: TRAIL (GT7's Track Map: where the car has been), G-G
//! (its Radar's rings), SLIP (its TCS arc), POWER (its Torque Distribution arc), BRAKE (its
//! Brake Balance, observed) and LAP (its Session Best table).
use super::lamps::{axle_lock, driven_slip};
use crate::common::lap::RaceFields;
use fh6_core::{AppConfig, FH6TelemetryData};
use fh6_kit::{vec2, Hysteresis, PowerUnit, Signals, Smoothed, Spring, Tokens, Vec2};

/// The config key that picks the page: `TRAIL`, `G-G` (default), `SLIP`, `POWER`, `BRAKE`, `LAP`.
pub(super) const PAGE_KEY: &str = "Gt7ModularTripodPage";

/// A page of the display, in the order of its dots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Trail,
    Gg,
    Slip,
    Power,
    Brake,
    Lap,
}

impl Page {
    pub const ALL: [Page; 6] = [Page::Trail, Page::Gg, Page::Slip, Page::Power, Page::Brake, Page::Lap];

    /// The page's title.
    pub fn title(self) -> &'static str {
        match self {
            Page::Trail => "TRAIL",
            Page::Gg => "G-G",
            Page::Slip => "SLIP",
            Page::Power => "POWER",
            Page::Brake => "BRAKE",
            Page::Lap => "LAP",
        }
    }

    /// Its dot.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The page the driver picked. G-G needs no history, so it is alive in every car from the
    /// first metre, and stands in for a value that names no page.
    pub fn from_config(cfg: &AppConfig) -> Page {
        cfg.extra
            .get(PAGE_KEY)
            .and_then(|v| v.as_str())
            .and_then(|v| Page::ALL.into_iter().find(|p| p.title().eq_ignore_ascii_case(v.trim())))
            .unwrap_or(Page::Gg)
    }
}

/// Heavy braking that locks the front turns to the BRAKE page: this much pedal, at most once in
/// [`JUMP_EVERY_S`], back [`JUMP_STAY_S`] after the brake is let go.
const JUMP_PEDAL: f32 = 0.6;
const JUMP_EVERY_S: f32 = 5.0;
const JUMP_STAY_S: f32 = 2.0;

/// Which page is up. The title and the dots change on the frame, and the content slides one
/// window across on the tokens' `default` spring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pager {
    page: Page,
    from: Page,
    /// 1 at the change, 0 when the page has arrived.
    slide: Spring,
    /// Seconds the BRAKE page still stays, and until the next jump may come.
    stay: f32,
    wait: f32,
}

impl Pager {
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            page: Page::Gg,
            from: Page::Gg,
            slide: Spring::new(tokens.springs.default, 0.0),
            stay: 0.0,
            wait: 0.0,
        }
    }

    /// Advances one frame. `picked` is the driver's page, `racing` lets LAP show, `locked` is
    /// the LOCK lamp's condition, and `quiet` holds the page still (on the limiter).
    pub fn update(&mut self, picked: Page, racing: bool, brake: f32, locked: bool, quiet: bool, dt: f32, fresh: bool) {
        self.wait = (self.wait - dt).max(0.0);
        self.stay = (self.stay - dt).max(0.0);
        if locked && brake >= JUMP_PEDAL && (self.stay > 0.0 || self.wait <= 0.0) {
            if self.stay <= 0.0 {
                self.wait = JUMP_EVERY_S;
            }
            self.stay = JUMP_STAY_S;
        } else if self.stay > 0.0 && brake >= JUMP_PEDAL {
            self.stay = JUMP_STAY_S;
        }
        let base = if picked == Page::Lap && !racing {
            Page::Gg
        } else {
            picked
        };
        let next = if self.stay > 0.0 { Page::Brake } else { base };
        if fresh {
            self.page = base;
            self.from = base;
            self.stay = 0.0;
            self.slide.reset(0.0);
            return;
        }
        if next != self.page && !quiet {
            self.from = self.page;
            self.page = next;
            self.slide.reset(1.0);
        }
        self.slide.update(0.0, dt);
    }

    pub fn page(&self) -> Page {
        self.page
    }

    /// The page leaving, the way it goes (−1 left) and how far the new one still is from its
    /// place (window widths), while a change runs.
    pub fn turning(&self) -> Option<(Page, f32, f32)> {
        if self.slide.settled(0.0, 2e-3) || self.from == self.page {
            return None;
        }
        let way = if self.page.index() > self.from.index() {
            -1.0
        } else {
            1.0
        };
        Some((self.from, way, self.slide.value().clamp(0.0, 1.0)))
    }

    pub fn animating(&self) -> bool {
        self.turning().is_some()
    }
}

/// The felt force's tail: this many dots, one every [`TAIL_STEP`] seconds.
pub(super) const TAIL: usize = 6;
const TAIL_STEP: f32 = 0.08;

/// The last half second of the G-G dot, newest first.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Tail {
    dots: [Vec2; TAIL],
    since: f32,
}

impl Tail {
    pub fn update(&mut self, ball: Vec2, dt: f32, fresh: bool) {
        if fresh {
            self.dots = [ball; TAIL];
            self.since = 0.0;
            return;
        }
        self.since += dt;
        if self.since >= TAIL_STEP {
            self.since = (self.since - TAIL_STEP).min(TAIL_STEP);
            self.dots.rotate_right(1);
            self.dots[0] = ball;
        }
    }

    pub fn dots(&self) -> &[Vec2; TAIL] {
        &self.dots
    }

    pub fn animating(&self, ball: Vec2) -> bool {
        self.dots.iter().any(|d| (*d - ball).length() > 2e-3)
    }
}

/// The slip figure's window: the peak of the last two seconds, kept in tenth-of-a-second bins.
const BINS: usize = 20;
const BIN_S: f32 = 0.1;
/// The arc's full scale and the figure's largest value (grip units).
pub(super) const SLIP_FULL: f32 = 2.0;
const SLIP_MAX: f32 = 9.9;

/// The driven axle's slip ratio: the arc is live, the figure is the peak of the last 2 s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SlipMeter {
    now: f32,
    bins: [f32; BINS],
    since: f32,
    figure: Hysteresis,
    tenths: i64,
}

impl Default for SlipMeter {
    fn default() -> Self {
        Self {
            now: 0.0,
            bins: [0.0; BINS],
            since: 0.0,
            figure: Hysteresis::new(0.0, 0.6),
            tenths: 0,
        }
    }
}

impl SlipMeter {
    pub fn update(&mut self, t: &FH6TelemetryData, dt: f32, fresh: bool) {
        let slip = driven_slip(t).min(SLIP_MAX);
        if fresh {
            *self = Self::default();
        }
        self.now = slip;
        self.since += dt;
        while self.since >= BIN_S {
            self.since -= BIN_S;
            self.bins.rotate_right(1);
            self.bins[0] = 0.0;
        }
        self.bins[0] = self.bins[0].max(slip);
        let peak = self.bins.iter().copied().fold(0.0, f32::max);
        self.tenths = self.figure.update(peak * 10.0);
    }

    pub fn now(&self) -> f32 {
        self.now
    }

    /// The figure in tenths.
    pub fn tenths(&self) -> i64 {
        self.tenths
    }

    pub fn animating(&self) -> bool {
        self.bins.iter().any(|b| *b > 0.02)
    }
}

/// The power figure waits for a change of 3 units and the torque figure for 3 N·m.
const FIGURE_HOLD: f32 = 3.0;
/// A car's peak is at least this (W), so a crawl does not fill the arc.
const PEAK_FLOOR: f32 = 75_000.0;
/// The arc's smoothing (s): the figures are raw through their hysteresis.
const POWER_TAU: f32 = 0.10;

/// Engine power and the torque it means, with the car's session peak.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PowerMeter {
    ordinal: i32,
    unit: PowerUnit,
    share: Smoothed<f32>,
    target: f32,
    peak: f32,
    power: Hysteresis,
    torque: Hysteresis,
    shown: [i64; 2],
}

impl Default for PowerMeter {
    fn default() -> Self {
        Self {
            ordinal: 0,
            unit: PowerUnit::default(),
            share: Smoothed::new(0.0, POWER_TAU),
            target: 0.0,
            peak: PEAK_FLOOR,
            power: Hysteresis::new(0.0, FIGURE_HOLD),
            torque: Hysteresis::new(0.0, FIGURE_HOLD),
            shown: [0; 2],
        }
    }
}

/// Torque (N·m) from power and rpm, both verified fields: P · 60 / (2π · rpm).
pub(super) fn torque_nm(watts: f32, rpm: f32) -> f32 {
    if rpm < 1.0 {
        return 0.0;
    }
    watts * 60.0 / (core::f32::consts::TAU * rpm)
}

impl PowerMeter {
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, dt: f32, fresh: bool) {
        if t.car_ordinal != self.ordinal {
            self.ordinal = t.car_ordinal;
            self.peak = PEAK_FLOOR;
        }
        let watts = t.power_watts.max(0.0);
        self.peak = self.peak.max(watts);
        self.target = (watts / self.peak).clamp(0.0, 1.0);
        let power = watts / super::gauges::watts_per(sig.power_unit);
        let torque = torque_nm(watts, sig.rpm);
        if fresh || sig.power_unit != self.unit {
            self.unit = sig.power_unit;
            self.share.reset(self.target);
            self.power = Hysteresis::new(power, FIGURE_HOLD);
            self.torque = Hysteresis::new(torque, FIGURE_HOLD);
        } else {
            self.share.update(self.target, dt);
        }
        self.shown = [
            self.power.update(power).clamp(0, 9999),
            self.torque.update(torque).clamp(0, 9999),
        ];
    }

    /// Power now as a share of the car's session peak.
    pub fn share(&self) -> f32 {
        self.share.value().clamp(0.0, 1.0)
    }

    /// The power figure in the driver's unit, and the torque figure.
    pub fn figures(&self) -> [i64; 2] {
        self.shown
    }

    pub fn animating(&self) -> bool {
        (self.share.value() - self.target).abs() > 2e-3
    }
}

/// The lock bias settles over this time constant (s) while the brake is on.
const BIAS_TAU: f32 = 0.25;
/// Slip under this (grip units, both axles together) says nothing about the balance.
const BIAS_MIN: f32 = 0.10;
const BIAS_PEDAL: f32 = 0.20;

/// MODEL. Which axle works nearer its lock under braking, as a share of both: 60 means the
/// fronts carry 60% of the slip. Observed, never the car's brake setting, which FH6 does not
/// send.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LockBias {
    share: Smoothed<f32>,
    target: f32,
    seen: bool,
    figure: Hysteresis,
    shown: i64,
}

impl Default for LockBias {
    fn default() -> Self {
        Self {
            share: Smoothed::new(0.5, BIAS_TAU),
            target: 0.5,
            seen: false,
            figure: Hysteresis::new(50.0, 1.0),
            shown: 50,
        }
    }
}

impl LockBias {
    pub fn update(&mut self, t: &FH6TelemetryData, brake: f32, dt: f32) {
        let (front, rear) = axle_lock(t);
        let both = front + rear;
        if brake >= BIAS_PEDAL && both >= BIAS_MIN {
            self.target = front / both;
            if self.seen {
                self.share.update(self.target, dt);
            } else {
                self.share.reset(self.target);
                self.seen = true;
            }
        } else {
            // Off the brake the last reading stands.
            self.target = self.share.value();
        }
        self.shown = self.figure.update(self.share.value() * 100.0).clamp(0, 100);
    }

    /// The fronts' share and its figure in per cent, once the car has braked.
    pub fn front(&self) -> Option<(f32, i64)> {
        self.seen.then(|| (self.share.value().clamp(0.0, 1.0), self.shown))
    }

    pub fn animating(&self) -> bool {
        (self.share.value() - self.target).abs() > 2e-3
    }
}

/// The trail: this many points, one every [`TRAIL_STEP`] seconds, the last minute.
pub(super) const TRAIL: usize = 240;
const TRAIL_STEP: f32 = 0.25;
/// Metres to a px of the display, and a jump no car makes in a frame.
pub(super) const TRAIL_SCALE: f32 = 3.0;
const TELEPORT_M: f32 = 60.0;
/// MODEL. A car has to stop before it can go back the way it came. A step that leads back more
/// than 120° at over this speed (m/s) was not driven: the game has rewound.
const REWIND_MS: f32 = 9.0;
const TURNED_BACK: f32 = -0.5;
/// The car has to move this far (m) for its course to turn the picture, and the turn eases over
/// this time constant (s).
const COURSE_M: f32 = 0.5;
const COURSE_TAU: f32 = 0.20;
/// The pedal that marks a stretch as braking.
pub(super) const TRAIL_BRAKE: f32 = 0.10;

/// A point of the trail: the position (east, north, m) and whether the car was braking there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Mark {
    pub at: Vec2,
    pub braking: bool,
}

/// Where the car has been for the last minute, from its world position.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Trail {
    marks: [Mark; TRAIL],
    /// The newest mark and how many hold.
    head: usize,
    len: usize,
    since: f32,
    now: Vec2,
    /// Where the course was last read, and the seconds since.
    last: Vec2,
    leg: f32,
    /// The course (unit vector, east and north) the picture is turned to, and whether the car
    /// has moved since the trail began.
    course: Vec2,
    known: bool,
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            marks: [Mark::default(); TRAIL],
            head: 0,
            len: 0,
            since: 0.0,
            now: Vec2::ZERO,
            last: Vec2::ZERO,
            leg: 0.0,
            course: vec2(0.0, 1.0),
            known: false,
        }
    }
}

impl Trail {
    pub fn update(&mut self, t: &FH6TelemetryData, brake: f32, dt: f32, fresh: bool) {
        let now = vec2(t.position_x, t.position_z);
        let braking = brake >= TRAIL_BRAKE;
        if fresh || self.len == 0 || (now - self.now).length() > TELEPORT_M {
            self.restart(now, braking);
            return;
        }
        self.now = now;
        self.leg += dt;
        let step = now - self.last;
        if step.length() > COURSE_M {
            let to = step.normalize_or_zero();
            let fast = step.length() > REWIND_MS * self.leg;
            if self.known && fast && to.dot(self.course) < TURNED_BACK {
                self.restart(now, braking);
                return;
            }
            self.last = now;
            self.leg = 0.0;
            // The first step gives the course; from then on it eases.
            let k = if self.known {
                1.0 - (-dt.max(1.0 / 240.0) / COURSE_TAU).exp()
            } else {
                1.0
            };
            self.known = true;
            let eased = (self.course + (to - self.course) * k).normalize_or_zero();
            // A half turn averages to nothing: take the new course.
            self.course = if eased == Vec2::ZERO { to } else { eased };
        }
        self.since += dt;
        if self.since >= TRAIL_STEP {
            self.since = (self.since - TRAIL_STEP).min(TRAIL_STEP);
            self.push(now, braking);
        }
    }

    /// A new trail from here: the way to this place was not driven.
    fn restart(&mut self, now: Vec2, braking: bool) {
        self.now = now;
        self.last = now;
        self.leg = 0.0;
        self.known = false;
        self.len = 0;
        self.since = 0.0;
        self.push(now, braking);
    }

    fn push(&mut self, at: Vec2, braking: bool) {
        self.head = (self.head + 1) % TRAIL;
        self.marks[self.head] = Mark { at, braking };
        self.len = (self.len + 1).min(TRAIL);
    }

    /// The marks from the newest back, each relative to the car on a picture whose top is the
    /// car's course: x right, y down, in px.
    pub fn points(&self) -> impl Iterator<Item = (Vec2, bool)> + '_ {
        (0..self.len).map(|i| {
            let m = self.marks[(self.head + TRAIL - i) % TRAIL];
            (self.place(m.at - self.now), m.braking)
        })
    }

    /// A ground offset (east, north) on the picture.
    fn place(&self, d: Vec2) -> Vec2 {
        let ahead = d.dot(self.course);
        let right = d.x * self.course.y - d.y * self.course.x;
        vec2(right, -ahead) * (1.0 / TRAIL_SCALE)
    }

    /// Where north lies on the picture (unit vector, y down).
    pub fn north(&self) -> Vec2 {
        vec2(-self.course.x, -self.course.y)
    }
}

/// GT7's Session Best table: this lap, the last one with its gap to the best, and the best.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct LapTable {
    pub racing: bool,
    pub lap: u32,
    pub position: u8,
    pub current: f32,
    pub last: f32,
    pub best: f32,
}

impl LapTable {
    pub fn update(&mut self, t: &FH6TelemetryData) {
        let f = RaceFields::read(t);
        *self = Self {
            racing: f.in_race(),
            lap: f.lap_shown(),
            position: f.position,
            current: f.current_lap,
            last: f.last_lap,
            best: f.best_lap,
        };
    }

    /// The last lap's gap to the best (s), once both are set.
    pub fn gap(&self) -> Option<f32> {
        (self.last > 0.0 && self.best > 0.0).then_some(self.last - self.best)
    }
}
