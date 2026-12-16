//! The seam between the OSD's per-car revs rows (Cluster tab, "This car") and the car-aware
//! revs backend: the learned redline and shift point and the car's own numbers in
//! `car_profiles.json` (TJX, 2026-12-16: "can we please make revs normal on all cars with the
//! option to customise"; board OSD revs round 1b).
//!
//! The OSD owns the rows, their wording and the rev map beside the live view; a
//! [`RevsBackend`] owns what the values mean: which car is current, what was learned, what the
//! game says, and where a change is saved. The OSD reads one [`RevsView`] per frame
//! ([`RevsBackend::view`]) and hands each change back as a [`RevsEdit`]
//! ([`RevsBackend::apply`]). [`NoRevs`] hides the rows (a host without the backend);
//! [`FixedRevs`] keeps one car in memory (previews and tests).
use crate::model::{Line, SliderSpec};
use std::fmt::Write as _;

/// Whether the car's revs follow what was learned or the driver's own numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RevsMode {
    /// The learned redline and shift point (the game's redline until the car's is learned).
    #[default]
    Auto,
    /// The driver's own redline and shift point for this car.
    Manual,
}

impl RevsMode {
    /// The row's value.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            RevsMode::Auto => "Auto",
            RevsMode::Manual => "Manual",
        }
    }
}

/// Where the car's redline comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RedlineFrom {
    /// The driver's own number (`LimiterRpm` in the car's profile).
    Yours,
    /// Learned on this car (its real cut).
    Learned,
    /// The game's figure (`EngineMaxRpm`), until the car's cut is learned.
    #[default]
    Game,
}

impl RedlineFrom {
    /// The tag shown left of the value.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            RedlineFrom::Yours => "Yours",
            RedlineFrom::Learned => "Learned",
            RedlineFrom::Game => "Game",
        }
    }
}

/// Where the car's shift point comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShiftFrom {
    /// The driver's own number (`ShiftRpm` in the car's profile).
    Yours,
    /// Learned on this car (or 99% of its learned redline).
    Learned,
    /// The Every car shift point (`ShiftPointPct` in `config.json`).
    EveryCar,
    /// The default share of the redline, until the car's revs are learned.
    #[default]
    Default,
}

impl ShiftFrom {
    /// The tag shown left of the value.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            ShiftFrom::Yours => "Yours",
            ShiftFrom::Learned => "Learned",
            ShiftFrom::EveryCar => "Every car",
            ShiftFrom::Default => "Default",
        }
    }
}

/// The current car's revs as the rows show them. `Copy` and allocation-free, so the host can
/// read it every frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarRevsView {
    /// The car's name (from the car database), for the section heading.
    pub name: Line,
    /// Auto or Manual.
    pub mode: RevsMode,
    /// The engine's idle (rpm): the rev map's left end and the live dyno's floor.
    pub idle_rpm: f32,
    /// The game's redline for the car (`EngineMaxRpm`): the Redline slider's range is a share of
    /// it.
    pub game_redline_rpm: f32,
    /// The redline the car uses now.
    pub redline_rpm: f32,
    /// Where it comes from.
    pub redline_from: RedlineFrom,
    /// The shift point the car uses now (rpm).
    pub shift_rpm: f32,
    /// Where it comes from.
    pub shift_from: ShiftFrom,
    /// The learned redline, once the car's cut is learned.
    pub learned_redline_rpm: Option<f32>,
    /// The learned shift point, once learned.
    pub learned_shift_rpm: Option<f32>,
    /// Shift lights on this car (off: the profile's `NoShiftCue`).
    pub shift_lights: bool,
    /// The car has no gears to shift (an EV, once the API verifies it): no shift cue at all,
    /// whatever the driver set (rev-limiter spec RL17).
    pub ev: bool,
}

impl CarRevsView {
    /// True once the car's redline has been learned.
    #[must_use]
    pub fn learned(&self) -> bool {
        self.learned_redline_rpm.is_some()
    }

    /// True when the car shows no shift cue: its shift lights are off, or it is an EV (RL17).
    /// The redline and the limiter still show.
    #[must_use]
    pub fn no_shift_cue(&self) -> bool {
        self.ev || !self.shift_lights
    }

    /// The shift point as a share of the redline the car uses (0..1).
    #[must_use]
    pub fn shift_share(&self) -> f32 {
        if self.redline_rpm > 0.0 {
            (self.shift_rpm / self.redline_rpm).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// What the OSD knows about the current car's revs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum RevsView {
    /// The host has no car-aware revs: the per-car rows are not shown.
    #[default]
    Hidden,
    /// No car has been driven yet this session.
    NoCar,
    /// The current car.
    Car(CarRevsView),
}

impl RevsView {
    /// True when the per-car rows show.
    #[must_use]
    pub fn shown(&self) -> bool {
        !matches!(self, RevsView::Hidden)
    }

    /// The car, when there is one.
    #[must_use]
    pub fn car(&self) -> Option<&CarRevsView> {
        match self {
            RevsView::Car(c) => Some(c),
            _ => None,
        }
    }
}

/// A change to the current car's revs, made in the OSD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RevsEdit {
    /// Auto or Manual. Manual starts from the values the car uses at that moment, so nothing
    /// jumps; Auto removes the driver's numbers and the learned (or the game's) ones return.
    Mode(RevsMode),
    /// The driver's redline (rpm), in Manual.
    Redline(f32),
    /// The driver's shift point (rpm, every gear), in Manual.
    Shift(f32),
    /// Shift lights on or off for this car.
    ShiftLights(bool),
    /// Forget what was learned on this car; it learns again.
    Relearn,
}

/// The car-aware revs backend behind the "This car" rows.
///
/// Both methods are called from the render thread: implementations must not block, allocate
/// per frame or do file I/O there (the host saves on its own thread).
pub trait RevsBackend: Send {
    /// The current car's revs, every frame while the OSD is open.
    fn view(&self) -> RevsView;

    /// Applies a change from the OSD to the current car.
    fn apply(&mut self, edit: RevsEdit);
}

/// A host without car-aware revs: the per-car rows are not shown.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoRevs;

impl RevsBackend for NoRevs {
    fn view(&self) -> RevsView {
        RevsView::Hidden
    }

    fn apply(&mut self, _edit: RevsEdit) {}
}

/// One car's revs kept in memory, with the backend's rules applied to each edit: previews and
/// tests. `auto` is what the car uses in Auto (learned, else the game's redline and the default
/// shift point).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedRevs {
    /// What the OSD reads.
    pub view: RevsView,
    /// The car's Auto values: (redline, its source, shift point, its source).
    pub auto: (f32, RedlineFrom, f32, ShiftFrom),
}

impl FixedRevs {
    /// No car yet.
    #[must_use]
    pub fn no_car() -> Self {
        Self {
            view: RevsView::NoCar,
            auto: (0.0, RedlineFrom::Game, 0.0, ShiftFrom::Default),
        }
    }

    /// A car named `name` with the game's `idle` and `game_redline`, in Auto. With `learned`
    /// (redline, shift point) its revs are learned; without, it uses the game's redline and
    /// [`DEFAULT_SHIFT_SHARE`] of it.
    #[must_use]
    pub fn car(name: &str, idle: f32, game_redline: f32, learned: Option<(f32, f32)>) -> Self {
        let mut line = Line::new();
        let _ = line.write_str(name);
        let auto = match learned {
            Some((r, s)) => (r, RedlineFrom::Learned, s, ShiftFrom::Learned),
            None => game_auto(game_redline),
        };
        Self {
            view: RevsView::Car(CarRevsView {
                name: line,
                mode: RevsMode::Auto,
                idle_rpm: idle,
                game_redline_rpm: game_redline,
                redline_rpm: auto.0,
                redline_from: auto.1,
                shift_rpm: auto.2,
                shift_from: auto.3,
                learned_redline_rpm: learned.map(|l| l.0),
                learned_shift_rpm: learned.map(|l| l.1),
                shift_lights: true,
                ev: false,
            }),
            auto,
        }
    }

    /// The same car flagged as an EV: no shift cue (previews and tests).
    #[must_use]
    pub fn ev(mut self) -> Self {
        if let RevsView::Car(c) = &mut self.view {
            c.ev = true;
        }
        self
    }
}

/// A car's Auto values before its revs are learned: the game's redline and the default share.
fn game_auto(game_redline: f32) -> (f32, RedlineFrom, f32, ShiftFrom) {
    (
        game_redline,
        RedlineFrom::Game,
        round_to_step(game_redline * DEFAULT_SHIFT_SHARE),
        ShiftFrom::Default,
    )
}

impl RevsBackend for FixedRevs {
    fn view(&self) -> RevsView {
        self.view
    }

    fn apply(&mut self, edit: RevsEdit) {
        let RevsView::Car(car) = &mut self.view else {
            return;
        };
        match edit {
            RevsEdit::Mode(RevsMode::Manual) => {
                car.mode = RevsMode::Manual;
                car.redline_from = RedlineFrom::Yours;
                car.shift_from = ShiftFrom::Yours;
            }
            RevsEdit::Mode(RevsMode::Auto) => {
                car.mode = RevsMode::Auto;
                (car.redline_rpm, car.redline_from, car.shift_rpm, car.shift_from) = self.auto;
            }
            RevsEdit::Redline(v) if car.mode == RevsMode::Manual => {
                car.redline_rpm = redline_spec(car).snap(v);
                car.shift_rpm = shift_spec(car).snap(car.shift_rpm);
            }
            RevsEdit::Shift(v) if car.mode == RevsMode::Manual => {
                car.shift_rpm = shift_spec(car).snap(v);
            }
            // An EV has no shift lights to turn on.
            RevsEdit::ShiftLights(on) if !car.ev => car.shift_lights = on,
            RevsEdit::ShiftLights(_) => {}
            RevsEdit::Relearn => {
                car.learned_redline_rpm = None;
                car.learned_shift_rpm = None;
                self.auto = game_auto(car.game_redline_rpm);
                if car.mode == RevsMode::Auto {
                    (car.redline_rpm, car.redline_from, car.shift_rpm, car.shift_from) = self.auto;
                }
            }
            RevsEdit::Redline(_) | RevsEdit::Shift(_) => {}
        }
    }
}

// ----- ranges ----------------------------------------------------------------------------------

/// One step of the Redline and Shift point sliders (rpm).
pub const RPM_STEP: f32 = 50.0;
/// The Redline slider's range as shares of the game's redline.
pub const REDLINE_SHARE: (f32, f32) = (0.60, 1.10);
/// The Shift point slider's range as shares of the car's redline. The top is the backend's own
/// clamp (a shift point is never above 98.5% of the limiter, so the lights always lead it).
pub const SHIFT_SHARE: (f32, f32) = (0.80, 0.985);
/// The shift point a car uses before its revs are learned, as a share of the game's redline
/// (tokens `revStages.shiftPct`).
pub const DEFAULT_SHIFT_SHARE: f32 = 0.97;
/// The shift lights' three stages as shares of the shift point (tokens `revStages`).
pub const LIGHT_STAGES: [f32; 3] = [0.75, 0.85, 0.93];
/// The smallest redline a slider is built around (rpm), when the car's figure is missing.
const MIN_REDLINE: f32 = 1000.0;

fn round_to_step(v: f32) -> f32 {
    (v / RPM_STEP).round() * RPM_STEP
}

fn floor_to_step(v: f32) -> f32 {
    (v / RPM_STEP).floor() * RPM_STEP
}

fn ceil_to_step(v: f32) -> f32 {
    (v / RPM_STEP).ceil() * RPM_STEP
}

fn usable(rpm: f32) -> Option<f32> {
    (rpm.is_finite() && rpm >= MIN_REDLINE).then_some(rpm)
}

/// The Redline slider (Manual): 60% to 110% of the game's redline in 50 rpm steps.
#[must_use]
pub fn redline_spec(car: &CarRevsView) -> SliderSpec {
    let game = usable(car.game_redline_rpm)
        .or(usable(car.redline_rpm))
        .unwrap_or(MIN_REDLINE);
    let min = ceil_to_step(game * REDLINE_SHARE.0);
    SliderSpec::new(min, floor_to_step(game * REDLINE_SHARE.1).max(min), RPM_STEP, 0, " rpm")
}

/// The Shift point slider (Manual): 80% to 98.5% of the car's redline in 50 rpm steps.
#[must_use]
pub fn shift_spec(car: &CarRevsView) -> SliderSpec {
    let red = usable(car.redline_rpm).unwrap_or(MIN_REDLINE);
    let min = ceil_to_step(red * SHIFT_SHARE.0);
    SliderSpec::new(min, floor_to_step(red * SHIFT_SHARE.1).max(min), RPM_STEP, 0, " rpm")
}

/// Appends `rpm` with a thousands separator ("9,000").
pub fn write_rpm(rpm: f32, out: &mut Line) {
    let v = if rpm.is_finite() {
        rpm.round().clamp(0.0, 99_999.0) as u32
    } else {
        0
    };
    let _ = if v >= 1000 {
        write!(out, "{},{:03}", v / 1000, v % 1000)
    } else {
        write!(out, "{v}")
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gt3() -> FixedRevs {
        FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)))
    }

    fn car(revs: &FixedRevs) -> CarRevsView {
        match revs.view {
            RevsView::Car(c) => c,
            other => panic!("no car: {other:?}"),
        }
    }

    #[test]
    fn rpm_is_written_with_a_thousands_separator() {
        for (rpm, s) in [(9000.0, "9,000"), (750.0, "750"), (12_345.4, "12,345"), (f32::NAN, "0")] {
            let mut l = Line::new();
            write_rpm(rpm, &mut l);
            assert_eq!(l.as_str(), s);
        }
    }

    #[test]
    fn ranges_follow_the_car_in_whole_steps() {
        let c = car(&gt3());
        let red = redline_spec(&c);
        assert_eq!((red.min, red.max, red.step), (5400.0, 9900.0, 50.0));
        let shift = shift_spec(&c);
        assert_eq!((shift.min, shift.max), (7200.0, 8850.0));
        assert_eq!(shift.snap(9000.0), 8850.0, "never above 98.5% of the redline");
        let broken = CarRevsView {
            game_redline_rpm: f32::NAN,
            redline_rpm: 0.0,
            ..c
        };
        assert!(redline_spec(&broken).min > 0.0 && shift_spec(&broken).max >= shift_spec(&broken).min);
    }

    #[test]
    fn manual_starts_from_the_live_values_and_auto_brings_back_the_learned_ones() {
        let mut revs = gt3();
        revs.apply(RevsEdit::Redline(8000.0));
        assert_eq!(car(&revs).redline_rpm, 9000.0, "Auto takes no numbers");
        revs.apply(RevsEdit::Mode(RevsMode::Manual));
        let c = car(&revs);
        assert_eq!((c.redline_rpm, c.shift_rpm), (9000.0, 8900.0), "nothing jumps");
        assert_eq!((c.redline_from, c.shift_from), (RedlineFrom::Yours, ShiftFrom::Yours));
        revs.apply(RevsEdit::Redline(8000.0));
        let c = car(&revs);
        assert_eq!(c.redline_rpm, 8000.0);
        assert_eq!(c.shift_rpm, 7850.0, "the shift point follows a lower redline down");
        revs.apply(RevsEdit::Mode(RevsMode::Auto));
        let c = car(&revs);
        assert_eq!((c.redline_rpm, c.shift_rpm), (9000.0, 8900.0));
        assert_eq!(c.redline_from, RedlineFrom::Learned);
    }

    #[test]
    fn relearn_falls_back_to_the_game_until_learned_again() {
        let mut revs = FixedRevs::car("2025 BMW M4 CS", 800.0, 7600.0, Some((7500.0, 7400.0)));
        revs.apply(RevsEdit::Relearn);
        let c = car(&revs);
        assert!(!c.learned());
        assert_eq!((c.redline_rpm, c.redline_from), (7600.0, RedlineFrom::Game));
        assert_eq!((c.shift_rpm, c.shift_from), (7350.0, ShiftFrom::Default));
        assert!(!NoRevs.view().shown());
        assert!(FixedRevs::no_car().view.shown());
    }
}
