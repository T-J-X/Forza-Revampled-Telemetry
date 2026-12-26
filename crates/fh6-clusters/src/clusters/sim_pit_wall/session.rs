//! One session at the pit wall: what the dash has learned about the car, and everything that
//! moves, advanced once a frame from the telemetry. Nothing here draws.
//!
//! What was learned belongs to one car and is dropped when another one is driven. The host
//! builds the dash anew on every camera change, so [`Learned`] also waits in [`KEPT`] for the
//! same drive to come back: the same car, with the game's clock running on.
//!
//! The OSD's live view and the demo run the dash on made-up telemetry with `IsRaceOn` 0. That
//! preview learns too, so the curve draws itself there, but on its own sheet: the driver's own
//! sheet returns with the race.
use super::channels::{Live, Peak, Reading, RecordGate, Records, Row, Table, ROWS};
use super::curve::{self, learn_power, Engine, Landing, NewInk, PowerCurve, Pull, Ratios, Shifts};
use super::gg::{speed_band, Envelope, Paper, Recorder, Sample};
use super::motion::{GPen, PowerPen};
use super::revs::{Revs, StageRule};
use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use fh6_core::FH6TelemetryData;
use fh6_kit::{vec2, Gear, Signals, Smoothed, Tokens, Vec2};
use std::cell::Cell;

/// A frame this long ends a gap (s): the state is taken as it is. The host caps `dt` at 0.1 s.
const GAP_S: f32 = 0.09;
/// The longest step one frame may advance (s).
const MAX_STEP_S: f32 = 0.25;
/// Below this the car is parked or being pushed, and its G is no grip (m/s).
const ROLLING_MS: f32 = 3.0;
/// The full scale of the power axis: the smallest of 40 kW and its steps of a fifth that leaves
/// this much room over the peak, so the line always fills between 80 and 96% of the plot.
const POWER_SCALE_FROM_W: f32 = 40_000.0;
const POWER_SCALE_STEP: f32 = 1.2;
const POWER_HEADROOM: f32 = 1.04;
/// How quickly a scale that has stepped gets to its new place (s).
const RESCALE_TAU: f32 = 0.08;
/// A sheet that has been away for longer than this is not taken up again (ms of the game's clock).
const KEEP_MS: u32 = 45 * 60 * 1000;

/// What the dash has learned about one car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Learned {
    car: i32,
    max_rpm: f32,
    /// The g-g recorder's.
    pub gg: Paper,
    pub records: Records,
    pub curve: PowerCurve,
    ratios: Ratios,
}

/// A sheet that waits for its car.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kept {
    sheet: Learned,
    /// The game's clock when the sheet was last written on (ms).
    at_ms: u32,
}

thread_local! {
    /// The sheet of the last car that was raced. The host draws every dash on one thread.
    static KEPT: Cell<Option<Kept>> = const { Cell::new(None) };
}

impl Learned {
    /// An empty sheet for the car in `sig`.
    fn blank(sig: &Signals) -> Self {
        Self {
            car: sig.car_ordinal,
            max_rpm: sig.max_rpm,
            gg: Paper::default(),
            records: Records::default(),
            curve: PowerCurve::new(sig.max_rpm),
            ratios: Ratios::default(),
        }
    }

    /// True while `sig` comes from the same car with the same engine.
    fn is_of(&self, sig: &Signals) -> bool {
        self.car == sig.car_ordinal && (self.max_rpm - sig.max_rpm).abs() < 1.0
    }

    /// Puts the sheet away at `now_ms` of the game's clock, for the next time the dash is built.
    /// A packet that names no car (ordinal 0) has nothing to be found by.
    fn keep(self, now_ms: u32) {
        if self.car != 0 {
            KEPT.set(Some(Kept {
                sheet: self,
                at_ms: now_ms,
            }));
        }
    }

    /// The kept sheet of the car in `sig` when this packet comes after it, or a blank one. The
    /// game's clock wraps, so a packet from before the sheet is one from far after it.
    fn recall(sig: &Signals, now_ms: u32) -> Self {
        KEPT.get()
            .filter(|kept| sig.car_ordinal != 0 && now_ms.wrapping_sub(kept.at_ms) <= KEEP_MS)
            .map(|kept| kept.sheet)
            .filter(|sheet| sheet.is_of(sig))
            .unwrap_or_else(|| Self::blank(sig))
    }
}

/// The full scale of the power axis for a car whose best so far is `peak_w` (W).
fn power_scale(peak_w: f32) -> f32 {
    let steps = (peak_w * POWER_HEADROOM / POWER_SCALE_FROM_W)
        .max(1.0)
        .log(POWER_SCALE_STEP);
    // The small step back keeps an exact scale from rounding up to the next one.
    POWER_SCALE_FROM_W * POWER_SCALE_STEP.powf((steps - 1.0e-3).ceil().max(0.0))
}

/// The state of the whole dash.
#[derive(Debug, Clone)]
pub(super) struct Session {
    learned: Option<Learned>,
    preview: bool,
    fresh: bool,
    sig: Signals,
    recorder: Recorder,
    record_gate: RecordGate,
    pull: Pull,
    shifts: Shifts,
    table: Table,
    pub new_ink: NewInk,
    pub revs: Revs,
    pub power: PowerPen,
    pub pen: GPen,
    pub gear: HeroGear,
    pub speed: TabularSpeed,
    g_scale: Smoothed<f32>,
    w_scale: Smoothed<f32>,
}

impl Session {
    /// A session that has seen nothing.
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            learned: None,
            preview: false,
            fresh: true,
            sig: Signals::default(),
            recorder: Recorder::default(),
            record_gate: RecordGate::default(),
            pull: Pull::default(),
            shifts: Shifts::default(),
            table: Table::default(),
            new_ink: NewInk::default(),
            revs: Revs::default(),
            power: PowerPen::default(),
            pen: GPen::default(),
            gear: HeroGear::new(tokens),
            speed: TabularSpeed::new(),
            g_scale: Smoothed::new(Envelope::default().full_scale(), RESCALE_TAU),
            w_scale: Smoothed::new(power_scale(0.0), RESCALE_TAU),
        }
    }

    /// What is known about the car, `None` before the first frame.
    pub fn learned(&self) -> Option<&Learned> {
        self.learned.as_ref()
    }

    /// True when the last frame took the state as it is, with nothing on its way to it: the
    /// first frame, another car, or the end of a gap.
    pub fn fresh(&self) -> bool {
        self.fresh
    }

    /// The signals of the last frame.
    pub fn signals(&self) -> &Signals {
        &self.sig
    }

    /// The g-g recorder: the pen's trail, and the edges that have just moved out.
    pub fn recorder(&self) -> &Recorder {
        &self.recorder
    }

    /// The landing marker and how brightly it shows.
    pub fn landing(&self) -> Option<(Landing, f32)> {
        self.shifts.landing()
    }

    /// The pen's place while a pull takes the curve past its end: the ink reaches the pen, two
    /// packets before the curve takes them in. `None` while the pen is still on its way there.
    pub fn writing_to(&self) -> Option<curve::Reading> {
        let pen = curve::Reading {
            rpm: self.revs.fill(),
            watts: self.power.watts(),
        };
        let there = self.pull.writing() && !self.power.animating();
        (there && self.learned.as_ref()?.curve.leads_to(pen)).then_some(pen)
    }

    /// The share of its best power that the engine has at `rpm`, once the curve knows it.
    pub fn power_share(&self, rpm: f32) -> Option<f32> {
        let curve = &self.learned.as_ref()?.curve;
        let peak = curve.peak()?.watts;
        curve.shown().then(|| curve.at(rpm))?.map(|w| w / peak)
    }

    /// The full scale of the g-g diagram (g).
    pub fn g_scale(&self) -> f32 {
        self.g_scale.value()
    }

    /// The full scale of the power axis (W).
    pub fn w_scale(&self) -> f32 {
        self.w_scale.value()
    }

    /// The rows of the channel report.
    pub fn rows(&self) -> [Option<Row>; ROWS] {
        let Some(learned) = &self.learned else {
            return [None; ROWS];
        };
        self.table.rows(&learned.records, self.speed.value())
    }

    /// The largest power so far and the revs it came at: the report's POWER MAX.
    pub fn peak(&self) -> Option<Peak> {
        self.table.peak()
    }

    /// Advances one frame.
    pub fn update(&mut self, sig: &Signals, raw: &FH6TelemetryData, rule: StageRule, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_STEP_S) } else { 0.0 };
        let g = vec2(sig.g_lat, sig.g_long);
        let boost_psi = raw.boost_psi;

        let preview = !sig.race_on;
        let same = preview == self.preview && self.learned.is_some_and(|l| l.is_of(sig));
        let mut learned = match self.learned {
            Some(learned) if same => learned,
            _ if preview => Learned::blank(sig),
            _ => Learned::recall(sig, raw.timestamp_ms),
        };
        self.preview = preview;
        // The state is taken as it is on the first frame, for another car, and after a gap.
        let snap = !same || dt >= GAP_S;
        self.fresh = snap;
        if snap {
            self.restart(sig, raw, g, &learned);
        }
        self.sig = *sig;

        self.revs.update(sig, rule, dt, snap);
        // What the limiter calms stays calm between two bounces off it.
        let bouncing = self.revs.limiter_look();
        let full_w = self.w_scale.value();
        self.power.update(raw.power_watts, sig.throttle, bouncing, full_w, dt);
        let pen = self.pen.update(g, bouncing, dt);
        // The gear itself never pulses: on the limiter a steady sign stands beside it.
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(sig.speed);

        let engine = Engine {
            gear: sig.gear,
            rpm: sig.rpm,
            watts: raw.power_watts,
            speed_ms: sig.speed_ms,
            throttle: sig.throttle,
            brake: sig.brake,
            clutch: sig.clutch,
            idle_rpm: sig.idle_rpm,
        };
        self.shifts.update(engine, &mut learned.ratios, dt);
        let written = learn_power(&mut self.pull, &mut learned.curve, &self.shifts, engine);
        self.new_ink.update(written, dt);
        let sample = Sample {
            pen,
            raw: vec2(raw.lateral_g(), raw.longitudinal_g()),
            band: speed_band(sig.speed, sig.unit),
            counts: matches!(sig.gear, Gear::Forward(_)) && sig.speed_ms > ROLLING_MS,
        };
        if self.recorder.update(sample, &mut learned.gg, dt) {
            let reading = Reading {
                speed_ms: sig.speed_ms,
                watts: raw.power_watts,
                rpm: sig.rpm,
                boost_psi,
            };
            self.record_gate.sample(reading, &mut learned.records);
        }
        let live = Live {
            pen,
            watts: self.power.reading(),
            boost_psi,
            speed_unit: sig.unit,
            power_unit: sig.power_unit,
        };
        self.table.update(live, &learned.gg.maxima, &learned.records, dt, snap);

        let (g_scale, w_scale) = Self::scales(&learned);
        self.g_scale.update(g_scale, dt);
        self.w_scale.update(w_scale, dt);
        if !preview {
            learned.keep(raw.timestamp_ms);
        }
        self.learned = Some(learned);
    }

    fn scales(learned: &Learned) -> (f32, f32) {
        let peak = learned.curve.peak().map_or(0.0, |p| p.watts);
        (
            learned.gg.envelope.full_scale(),
            power_scale(peak.max(learned.records.watts)),
        )
    }

    /// Takes the car's state as it is, with nothing on its way and nothing recorded.
    fn restart(&mut self, sig: &Signals, raw: &FH6TelemetryData, g: Vec2, learned: &Learned) {
        self.recorder.restart(g);
        self.record_gate.restart();
        self.pull.end();
        self.shifts = Shifts::default();
        self.new_ink = NewInk::default();
        self.power.snap(raw.power_watts);
        self.pen.snap(g);
        self.gear.snap(sig.gear);
        self.speed = TabularSpeed::new();
        let (g_scale, w_scale) = Self::scales(learned);
        self.g_scale.reset(g_scale);
        self.w_scale.reset(w_scale);
    }

    /// True while something on the dash changes with no new packet.
    pub fn animating(&self) -> bool {
        let Some(learned) = &self.learned else { return false };
        let (g_scale, w_scale) = Self::scales(learned);
        self.revs.animating()
            || self.power.animating()
            || self.new_ink.animating()
            || self.gear.animating()
            || self.recorder.animating()
            || self.shifts.animating()
            || (self.g_scale.value() - g_scale).abs() > 1.0e-3
            || (self.w_scale.value() - w_scale).abs() > w_scale * 1.0e-3
    }
}

#[cfg(test)]
mod tests {
    use super::super::gg::{Side, DOTS};
    use super::super::revs::Stage;
    use super::super::stint;
    use super::*;
    use crate::review;
    use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
    use fh6_core::AppConfig;
    use fh6_kit::{LimiterStyle, SignalSmoother};

    const DT: f32 = 1.0 / 60.0;

    /// The dash as the host runs it: shared signals in, one session per camera change.
    struct Host {
        config: AppConfig,
        tokens: Tokens,
        smoother: SignalSmoother,
        session: Session,
    }

    impl Host {
        fn new() -> Self {
            let tokens = Tokens::default();
            KEPT.set(None);
            Self {
                config: AppConfig::default(),
                smoother: SignalSmoother::new(),
                session: Session::new(&tokens),
                tokens,
            }
        }

        fn feed(&mut self, data: &FH6TelemetryData, dt: f32) {
            let sig = self.smoother.update(data, &self.config, &self.tokens, dt);
            let stages = &self.tokens.rev_stages;
            let rule = StageRule {
                starts: [stages.stage1, stages.stage2, stages.stage3],
                release_rpm: stages.hysteresis_rpm,
                limiter: LimiterStyle::Strobe,
            };
            self.session.update(&sig, data, rule, dt);
        }

        /// What a press of RB does: the dash is built again, the signals carry on.
        fn camera_change(&mut self) {
            self.session = Session::new(&self.tokens);
        }

        fn drive(&mut self, car: SimCar, script: SimScript, seconds: f32) -> FH6TelemetryData {
            let mut drive = SimDrive::new(car, script);
            let mut last = FH6TelemetryData::default();
            for _ in 0..(seconds / DT) as u32 {
                let Some(data) = drive.step(DT) else { break };
                self.feed(&data, DT);
                last = data;
            }
            last
        }

        fn learned(&self) -> &Learned {
            self.session.learned().expect("a frame has been fed")
        }
    }

    #[test]
    fn a_drive_teaches_the_curve_and_a_camera_change_does_not_forget_it() {
        let mut host = Host::new();
        let last = host.drive(SimCar::NA_SCREAMER, SimScript::Pull, 20.0);
        let before = *host.learned();
        assert!(before.curve.shown());
        assert!(before.records.watts > 300_000.0);
        assert!(before.gg.maxima.of(Side::Power) > 0.3);
        host.camera_change();
        assert_eq!(host.session.learned(), None);
        host.feed(&last, DT);
        assert_eq!(host.learned().curve, before.curve);
        assert_eq!(host.learned().gg.envelope, before.gg.envelope);
        assert_eq!(host.learned().gg.maxima, before.gg.maxima);
        let dots = |l: &Learned| l.gg.trace.newest_first().count();
        assert!(dots(&before) > 0 && dots(host.learned()) >= dots(&before));
        assert!(!host.session.gear.animating(), "the camera change is no gear change");
        assert_eq!(host.session.revs.fill(), last.current_engine_rpm);
        assert!(!host.session.new_ink.animating(), "what was known is not new");
    }

    #[test]
    fn a_practice_lap_fills_the_sheet_for_every_review_picture() {
        for (i, state) in review::STATES.iter().enumerate() {
            let (mut host, name) = (Host::new(), state.name);
            let drive = stint::tests::packets(state, review::LIMITER_RPM);
            // The state itself is the last 31 packets, and only it may reach the limiter: its
            // strobe is to start on its first frame.
            let under_way = drive.len() - 31;
            for (n, data) in drive.iter().enumerate() {
                host.feed(data, DT);
                assert!(
                    n >= under_way || !host.session.revs.limiter_look(),
                    "{name}, packet {n}"
                );
            }
            let (paper, curve) = (&host.learned().gg, &host.learned().curve);
            let points: Vec<_> = curve.points().collect();
            assert!(points.windows(2).all(|p| curve.joined(p[0], p[1])), "{name}: a gap");
            assert!(
                points[0].rpm < 2700.0 && points[points.len() - 1].rpm > 8500.0,
                "{name}"
            );
            let edges = paper.envelope.edges();
            assert!(edges.iter().all(|r| (0.45..1.35).contains(r)), "{name}: {edges:?}");
            // The whole lap is on the paper, its first corner too.
            let dots = paper.trace.newest_first().count();
            assert!((160..DOTS).contains(&dots), "{name}: {dots} dots");
            let first = vec2(0.92, -0.52);
            let kept = paper.trace.newest_first().any(|d| (d.g - first).length() < 0.12);
            assert!(kept, "{name}: the first corner is gone");
            assert_eq!(host.session.landing(), None, "{name}");
            // Only the drift finds more grip than the lap did.
            let gain = host.session.recorder().push().tag();
            assert_eq!(gain.is_some(), i == 3, "{name}: {gain:?}");
        }
    }

    #[test]
    fn a_kept_sheet_waits_for_its_own_drive_only() {
        // Three quarters of an hour later it is still there, and no longer.
        for (away_ms, there) in [(0, true), (16, true), (KEEP_MS, true), (KEEP_MS + 1, false)] {
            let mut host = Host::new();
            let mut last = host.drive(SimCar::NA_SCREAMER, SimScript::Pull, 12.0);
            assert!(host.learned().curve.shown());
            host.camera_change();
            last.timestamp_ms = last.timestamp_ms.wrapping_add(away_ms);
            host.feed(&last, DT);
            assert_eq!(host.learned().curve.shown(), there, "{away_ms} ms later");
        }
        // The same drive from its start again is a new one: the clock has gone back.
        let mut host = Host::new();
        host.drive(SimCar::NA_SCREAMER, SimScript::Pull, 12.0);
        host.camera_change();
        host.drive(SimCar::NA_SCREAMER, SimScript::Pull, DT);
        assert!(!host.learned().curve.shown());
    }

    #[test]
    fn another_car_starts_on_a_blank_sheet() {
        let mut host = Host::new();
        host.drive(SimCar::TURBO_PLATEAU, SimScript::Pull, 12.0);
        assert!(host.learned().curve.shown());
        host.drive(SimCar::NA_SCREAMER, SimScript::Cruise, 0.1);
        assert!(!host.learned().curve.shown());
        assert_eq!(host.learned().curve.peak(), None);
        assert_eq!(host.learned().gg.maxima.of(Side::Power), 0.0);
        // The same car with another engine in it is another car.
        host.drive(SimCar::NA_SCREAMER, SimScript::Pull, 12.0);
        assert!(host.learned().curve.shown());
        host.drive(SimCar::NA_SCREAMER.retuned(700.0), SimScript::Cruise, 0.1);
        assert!(!host.learned().curve.shown());
    }

    #[test]
    fn the_preview_learns_on_its_own_sheet() {
        let mut host = Host::new();
        let last = host.drive(SimCar::NA_SCREAMER, SimScript::Pull, 12.0);
        let raced = *host.learned();
        // The OSD opens: the dyno names the same car and sends its own power.
        let mut dyno = SimDrive::new(SimCar::TURBO_PLATEAU, SimScript::Pull).race_off();
        for _ in 0..300 {
            let mut data = dyno.step(DT).expect("the drive goes on");
            data.car_ordinal = last.car_ordinal;
            host.feed(&data, DT);
        }
        assert!(host.learned().curve.shown(), "the preview draws a curve too");
        assert_ne!(host.learned().curve, raced.curve);
        // The OSD closes and the race goes on with what the driver had.
        host.feed(&last, DT);
        assert_eq!(host.learned().curve, raced.curve);
        assert_eq!(host.learned().gg.maxima, raced.gg.maxima);
    }

    #[test]
    fn a_packet_that_names_no_car_is_never_kept() {
        let mut host = Host::new();
        let state = &review::STATES[2];
        for _ in 0..60 {
            host.feed(&state.telemetry(), DT);
        }
        assert_eq!(host.learned().car, 0);
        assert_eq!(KEPT.get(), None);
    }

    #[test]
    fn the_same_drive_teaches_the_same_at_every_frame_rate() {
        let teach = |hz: f32| {
            let mut host = Host::new();
            let mut drive = SimDrive::new(SimCar::NA_SCREAMER, SimScript::Pull);
            // The game sends 60 packets a second whatever the screen does.
            let per_packet = (hz / 60.0).round() as u32;
            for _ in 0..(12.0 * 60.0) as u32 {
                let Some(data) = drive.step(DT) else { break };
                for _ in 0..per_packet {
                    host.feed(&data, 1.0 / hz);
                }
            }
            *host.learned()
        };
        let (slow, fast) = (teach(60.0), teach(120.0));
        for (a, b) in slow.curve.points().zip(fast.curve.points()) {
            assert!((a.watts - b.watts).abs() <= a.watts * 1.0e-3, "{a:?} {b:?}");
        }
        assert_eq!(slow.curve.points().count(), fast.curve.points().count());
        let (a, b) = (slow.gg.maxima.of(Side::Power), fast.gg.maxima.of(Side::Power));
        assert!((a - b).abs() < 0.02, "{a} g and {b} g");
    }

    #[test]
    fn the_first_frame_and_the_end_of_a_gap_are_at_rest() {
        let mut host = Host::new();
        let state = &review::STATES[1];
        host.feed(&state.telemetry(), DT);
        let session = &host.session;
        assert_eq!(session.revs.fill(), 5200.0);
        assert!((session.power.watts() - state.telemetry().power_watts).abs() < 1.0);
        assert!(!session.gear.animating() && !session.power.animating());
        assert_eq!(session.landing(), None);
        // Back from a pause two gears higher: no gear motion, no landing marker.
        let mut later = state.telemetry();
        later.gear += 2;
        later.current_engine_rpm = 3100.0;
        host.feed(&later, 0.1);
        assert_eq!(host.session.revs.fill(), 3100.0);
        assert!(!host.session.gear.animating());
        assert_eq!(host.session.landing(), None);
    }

    #[test]
    fn the_shift_shows_its_landing_with_the_power_it_finds() {
        let mut host = Host::new();
        let car = SimCar::TURBO_PLATEAU;
        host.drive(car, SimScript::Pull, 20.0);
        // Again from rest, now that the car is known.
        let mut drive = SimDrive::new(car, SimScript::Pull);
        let mut seen = 0;
        for _ in 0..1200 {
            let Some(data) = drive.step(DT) else { break };
            let before = host.session.signals().gear;
            host.feed(&data, DT);
            let after = host.session.signals().gear;
            if let (Gear::Forward(a), Gear::Forward(b)) = (before, after) {
                if b == a + 1 {
                    let (landing, light) = host.session.landing().expect("at once");
                    assert_eq!((landing.from, landing.to, light), (a, b, 1.0));
                    let share = host.session.power_share(landing.rpm).expect("a known curve");
                    let watts = |rpm: f32| car.torque(rpm) * rpm;
                    let best = (0..720).map(|i| watts(i as f32 * 10.0)).fold(0.0, f32::max);
                    let want = watts(landing.rpm) / best;
                    assert!((share - want).abs() < 0.02, "{a} to {b}: {share} for {want}");
                    let left = host.session.power_share(landing.left_rpm).expect("where it shifted");
                    let want = watts(landing.left_rpm) / best;
                    assert!((left - want).abs() < 0.02, "{a} to {b}: {left} for {want}");
                    assert!(host.session.revs.stage() <= Stage::Ready);
                    seen += 1;
                }
            }
        }
        assert!(seen >= 3, "{seen} upshifts");
    }

    #[test]
    fn the_power_line_always_fills_the_plot() {
        for kw in [5.0_f32, 40.0, 74.0, 150.0, 314.0, 640.0, 1500.0, 2600.0] {
            let scale = power_scale(kw * 1000.0);
            let fill = kw * 1000.0 / scale;
            assert!(fill <= 0.97, "{kw} kW fills {fill}");
            assert!(kw < 40.0 || fill >= 0.79, "{kw} kW fills {fill}");
        }
        // It holds still while the peak creeps up inside a step.
        assert_eq!(power_scale(300_000.0), power_scale(310_000.0));
        assert!(power_scale(0.0).is_finite());
    }

    #[test]
    fn a_still_dash_asks_for_no_frames() {
        let mut host = Host::new();
        let state = &review::STATES[0];
        for _ in 0..600 {
            host.feed(&state.telemetry(), DT);
        }
        assert!(!host.session.animating());
    }

    #[test]
    fn hostile_packets_leave_the_sheet_finite() {
        let mut host = Host::new();
        for i in 0..400_u32 {
            let mut data = review::STATES[(i % 4) as usize].telemetry();
            let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1.0e9, -1.0e9][(i % 5) as usize];
            match i % 7 {
                0 => data.current_engine_rpm = bad,
                1 => data.engine_max_rpm = bad,
                2 => data.power_watts = bad,
                3 => data.acceleration_x = bad,
                4 => data.speed_ms = bad,
                5 => data.boost_psi = bad,
                _ => data.gear = 250,
            }
            host.feed(&data, if i % 11 == 0 { bad } else { DT });
            let s = &host.session;
            assert!(s.revs.fill().is_finite() && s.power.watts().is_finite());
            assert!(s.pen.at().length().is_finite());
            assert!(s.g_scale().is_finite() && s.w_scale().is_finite() && s.w_scale() > 0.0);
            assert!(host
                .learned()
                .curve
                .points()
                .all(|p| p.watts.is_finite() && p.rpm.is_finite()));
        }
    }
}
