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
//! [`FixedRevs`] keeps one car in memory (previews and tests); [`LiveRevs`] is the overlay's:
//! it reads the car-aware revs of `fh6_core::shift_learn` (the car's profile, what was learned,
//! the Every car shift point) and writes through a [`RevsStore`].
use crate::model::{Line, SliderSpec};
use fh6_core::shift_learn::{CarRevs, LearnedRevs, RevOverrides, LIMITER_ONLY_PCT, MAX_GEARS};
use fh6_core::CarProfile;
use fh6_kit::{auto_shift_cap, effective_shift_rpm, LIMITER_IN_PCT, MIN_LIMITER_RPM};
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
    /// The driver had its learned revs forgotten in this menu, and Left still brings them back.
    pub forgotten: bool,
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
    /// Bring back what [`RevsEdit::Relearn`] forgot, until the menu closes.
    BringBack,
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

    /// What the host knows of the current car this frame (the overlay's render loop). A
    /// backend that keeps its own car ignores it.
    fn sync(&mut self, _now: &RevsNow<'_>) {}

    /// The menu has closed: what Left could still bring back is final.
    fn settle(&mut self) {}

    /// The current car's revs as the dash should use them now, edits not yet saved included,
    /// for the live dyno's frames. `None`: the host resolves them itself.
    fn car_revs(&self) -> Option<CarRevs> {
        None
    }

    /// The current car's idle and the redline the dash uses now (rpm), for the live dyno.
    fn engine(&self) -> Option<(f32, f32)> {
        self.view().car().map(|c| (c.idle_rpm, c.redline_rpm))
    }
}

/// What the host knows of the current car, once a frame ([`RevsBackend::sync`]).
#[derive(Debug, Clone, Copy)]
pub struct RevsNow<'a> {
    /// The car last raced (0: none yet).
    pub car_ordinal: i32,
    /// Its name from the car list, empty when the list does not know it.
    pub car_name: &'a str,
    /// Its `EngineMaxRpm` (the game's redline) as last raced.
    pub engine_max_rpm: f32,
    /// Its `EngineIdleRpm` as last raced.
    pub engine_idle_rpm: f32,
    /// What the receive thread has learned of it (another car's table is ignored).
    pub learned: &'a LearnedRevs,
    /// Its profile in `car_profiles.json`, if it has one.
    pub profile: Option<&'a CarProfile>,
    /// `PerCarProfileEnabled`: the rows write the car's profile, so they show only while
    /// profiles apply.
    pub profiles_enabled: bool,
    /// The Every car shift point (`ShiftPointPct`), `None` at Auto.
    pub every_car_pct: Option<f32>,
}

/// Where [`LiveRevs`] saves: off the render thread, without blocking it.
pub trait RevsStore: Send {
    /// Writes `revs` as the rev fields of car `ordinal`'s profile (`LimiterRpm`, `ShiftRpm`,
    /// `ShiftPointPct`, `ShiftRpmByGear`, `GearCount`, `NoShiftCue`), keeping its other fields.
    fn save(&self, ordinal: i32, revs: RevOverrides);

    /// Forgets everything learned of car `ordinal`; it learns again.
    fn relearn(&self, ordinal: i32);
}

/// The overlay's revs backend: the car the host last synced, read through the car-aware revs
/// chain exactly as the dash uses it (profile, Every car %, learned, limiter only, default), and
/// edits saved to the car's profile through `S`. An edit shows at once and stays shown until the
/// reloaded profile carries it. No allocation.
#[derive(Debug)]
pub struct LiveRevs<S> {
    store: S,
    ordinal: i32,
    name: Line,
    engine_max_rpm: f32,
    engine_idle_rpm: f32,
    learned: LearnedRevs,
    profile: RevOverrides,
    /// An edit not yet back from the profiles file.
    local: Option<RevOverrides>,
    /// The driver had the car's learned revs forgotten in the menu. Nothing is lost while Left can
    /// bring them back: the learner is asked once the menu closes ([`RevsBackend::settle`]).
    forgetting: bool,
    /// A relearn asked for, until the learned table's revision moves past this one.
    relearn_from: Option<u32>,
    every_car_pct: Option<f32>,
    enabled: bool,
}

impl<S: RevsStore> LiveRevs<S> {
    /// A backend saving through `store`, with no car yet.
    #[must_use]
    pub fn new(store: S) -> Self {
        Self {
            store,
            ordinal: 0,
            name: Line::new(),
            engine_max_rpm: 0.0,
            engine_idle_rpm: 0.0,
            learned: LearnedRevs::default(),
            profile: RevOverrides::default(),
            local: None,
            forgetting: false,
            relearn_from: None,
            every_car_pct: None,
            enabled: true,
        }
    }

    /// The store (tests).
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }

    /// The overrides in effect: an unsaved edit, else the profile's.
    fn overrides(&self) -> RevOverrides {
        self.local.unwrap_or(self.profile)
    }

    /// This car's learned table; empty once it is forgotten in the menu, and while a relearn is on
    /// its way to the learner.
    fn learned(&self) -> LearnedRevs {
        if self.learned.car_ordinal != self.ordinal || self.ordinal <= 0 {
            return LearnedRevs::default();
        }
        if self.forgetting || self.relearn_from.is_some() {
            return LearnedRevs {
                car_ordinal: self.learned.car_ordinal,
                build: self.learned.build,
                ..LearnedRevs::default()
            };
        }
        self.learned
    }

    fn revs(&self) -> CarRevs {
        CarRevs {
            car_ordinal: self.ordinal,
            overrides: self.overrides(),
            learned: self.learned(),
        }
    }

    fn has_car(&self) -> bool {
        self.ordinal > 0 && self.engine_max_rpm.is_finite() && self.engine_max_rpm >= MIN_LIMITER_RPM
    }

    fn edit(&mut self, revs: RevOverrides) {
        if revs != self.overrides() {
            self.local = Some(revs);
            self.store.save(self.ordinal, revs);
        }
    }
}

/// The median of a gear table's points (0 = none), or `None` when it has none.
fn median_point(points: &[f32; MAX_GEARS], below_gear: u8) -> Option<f32> {
    let mut set = [0.0f32; MAX_GEARS];
    let mut n = 0;
    for (i, p) in points.iter().enumerate() {
        let gear = i + 1;
        if p.is_finite() && *p > 0.0 && (below_gear == 0 || gear < usize::from(below_gear)) {
            if let Some(slot) = set.get_mut(n) {
                *slot = *p;
                n += 1;
            }
        }
    }
    let used = set.get_mut(..n)?;
    if used.is_empty() {
        return None;
    }
    used.sort_unstable_by(f32::total_cmp);
    used.get(n / 2).copied()
}

/// The learned shift point the rows show: the middle of the gears' points below the top gear,
/// else 99% of the learned cut; held one steady window under the limiter's entry, as in the
/// dash (`fh6_kit::auto_shift_cap`).
fn learned_shift(learned: &LearnedRevs) -> Option<f32> {
    let cap = learned.cut().map_or(f32::MAX, auto_shift_cap);
    median_point(&learned.shift_rpm, learned.top_gear)
        .or_else(|| median_point(&learned.shift_rpm, 0))
        .or_else(|| learned.cut().map(|c| LIMITER_ONLY_PCT * c))
        .map(|s| s.min(cap))
}

/// The revs `revs` give a car whose game redline is `game`, in one figure per row: the same
/// chain the dash runs per gear (`fh6_kit`'s rev thresholds), with a per-gear table shown by
/// its middle point.
fn car_view(revs: &CarRevs, game: f32, every_car_pct: Option<f32>) -> (f32, RedlineFrom, f32, ShiftFrom) {
    let o = &revs.overrides;
    let learned = &revs.learned;
    let (redline, redline_from) = match (o.limiter_rpm, learned.cut()) {
        (Some(l), _) => (l, RedlineFrom::Yours),
        (None, Some(c)) => (c, RedlineFrom::Learned),
        (None, None) => (game, RedlineFrom::Game),
    };
    let known = revs.known_limiter();
    let pct_base = known.unwrap_or(game.max(1.0));
    let (shift, shift_from) = if let Some(s) = median_point(&o.shift_rpm_by_gear, 0).or(o.shift_rpm) {
        (s, ShiftFrom::Yours)
    } else if let Some(p) = o.shift_point_pct {
        (effective_shift_rpm(pct_base, p), ShiftFrom::Yours)
    } else if let Some(p) = every_car_pct {
        (effective_shift_rpm(pct_base, p), ShiftFrom::EveryCar)
    } else if let Some(s) = median_point(&learned.shift_rpm, learned.top_gear).or(median_point(&learned.shift_rpm, 0)) {
        (s.min(auto_shift_cap(redline)), ShiftFrom::Learned)
    } else if let Some(l) = known {
        let from = if o.limiter_rpm.is_some() {
            ShiftFrom::Yours
        } else {
            ShiftFrom::Learned
        };
        ((LIMITER_ONLY_PCT * l).min(auto_shift_cap(redline)), from)
    } else {
        (
            effective_shift_rpm(game.max(1.0), DEFAULT_SHIFT_SHARE),
            ShiftFrom::Default,
        )
    };
    let shift = if redline >= MIN_LIMITER_RPM {
        shift.min(LIMITER_IN_PCT * redline)
    } else {
        shift
    };
    (redline, redline_from, shift, shift_from)
}

impl<S: RevsStore> RevsBackend for LiveRevs<S> {
    fn view(&self) -> RevsView {
        if !self.enabled {
            return RevsView::Hidden;
        }
        if !self.has_car() {
            return RevsView::NoCar;
        }
        let revs = self.revs();
        let o = &revs.overrides;
        let learned = &revs.learned;
        let (redline_rpm, redline_from, shift_rpm, shift_from) =
            car_view(&revs, self.engine_max_rpm, self.every_car_pct);
        let manual = o.limiter_rpm.is_some()
            || o.shift_rpm.is_some()
            || o.shift_point_pct.is_some()
            || o.shift_rpm_by_gear.iter().any(|s| *s > 0.0);
        RevsView::Car(CarRevsView {
            name: self.name,
            mode: if manual { RevsMode::Manual } else { RevsMode::Auto },
            idle_rpm: if self.engine_idle_rpm.is_finite() {
                self.engine_idle_rpm.max(0.0)
            } else {
                0.0
            },
            game_redline_rpm: self.engine_max_rpm,
            redline_rpm,
            redline_from,
            shift_rpm,
            shift_from,
            learned_redline_rpm: learned.cut(),
            learned_shift_rpm: learned_shift(learned),
            shift_lights: !o.no_shift_cue,
            // One forward gear: the profile's GearCount, or learned on this car (an EV).
            ev: o.gear_count == Some(1) || learned.top_gear == 1,
            forgotten: self.forgetting,
        })
    }

    fn apply(&mut self, edit: RevsEdit) {
        let RevsView::Car(car) = self.view() else {
            return;
        };
        let mut o = self.overrides();
        match edit {
            RevsEdit::Mode(RevsMode::Manual) if car.mode == RevsMode::Auto => {
                // From the values the car uses now (to the sliders' 50 rpm steps), so nothing jumps.
                let red = redline_spec(&car).snap(car.redline_rpm);
                let moved = CarRevsView {
                    redline_rpm: red,
                    ..car
                };
                o.limiter_rpm = Some(red);
                o.shift_rpm = Some(shift_spec(&moved).snap(car.shift_rpm));
            }
            RevsEdit::Mode(RevsMode::Auto) => {
                o.limiter_rpm = None;
                o.shift_rpm = None;
                o.shift_point_pct = None;
                o.shift_rpm_by_gear = [0.0; MAX_GEARS];
            }
            RevsEdit::Redline(v) if car.mode == RevsMode::Manual => {
                let red = redline_spec(&car).snap(v);
                o.limiter_rpm = Some(red);
                if let Some(shift) = o.shift_rpm {
                    let moved = CarRevsView {
                        redline_rpm: red,
                        ..car
                    };
                    o.shift_rpm = Some(shift_spec(&moved).snap(shift));
                }
            }
            RevsEdit::Shift(v) if car.mode == RevsMode::Manual => {
                // One point for every gear: it replaces a percentage or a per-gear list.
                o.shift_rpm = Some(shift_spec(&car).snap(v));
                o.shift_point_pct = None;
                o.shift_rpm_by_gear = [0.0; MAX_GEARS];
            }
            // An EV has no shift lights to turn on.
            RevsEdit::ShiftLights(on) if !car.ev => o.no_shift_cue = !on,
            RevsEdit::Relearn | RevsEdit::BringBack => {
                self.forgetting = edit == RevsEdit::Relearn;
                return;
            }
            RevsEdit::Mode(_) | RevsEdit::Redline(_) | RevsEdit::Shift(_) | RevsEdit::ShiftLights(_) => return,
        }
        self.edit(o);
    }

    fn settle(&mut self) {
        if std::mem::take(&mut self.forgetting) {
            self.store.relearn(self.ordinal);
            self.relearn_from = Some(self.learned.revision);
        }
    }

    fn sync(&mut self, now: &RevsNow<'_>) {
        if now.car_ordinal != self.ordinal {
            self.settle();
            self.ordinal = now.car_ordinal;
            self.local = None;
            self.relearn_from = None;
            self.engine_max_rpm = 0.0;
            self.engine_idle_rpm = 0.0;
            self.name.clear();
            if now.car_name.trim().is_empty() {
                let _ = write!(self.name, "Car {}", now.car_ordinal);
            } else {
                let _ = self.name.write_str(now.car_name.trim());
            }
        }
        if now.engine_max_rpm.is_finite() && now.engine_max_rpm >= MIN_LIMITER_RPM {
            self.engine_max_rpm = now.engine_max_rpm;
            self.engine_idle_rpm = now.engine_idle_rpm;
        }
        if self.relearn_from.is_some_and(|r| now.learned.revision != r) {
            self.relearn_from = None;
        }
        self.learned = *now.learned;
        self.profile = now.profile.map(RevOverrides::from_profile).unwrap_or_default();
        if self.local == Some(self.profile) {
            self.local = None;
        }
        self.every_car_pct = now.every_car_pct;
        self.enabled = now.profiles_enabled;
    }

    fn car_revs(&self) -> Option<CarRevs> {
        (self.enabled && self.ordinal > 0).then(|| self.revs())
    }

    fn engine(&self) -> Option<(f32, f32)> {
        // With the profiles off the rows are hidden, and the dash still uses the learned cut.
        let mut revs = self.revs();
        if !self.enabled {
            revs.overrides = RevOverrides::default();
        }
        let redline = revs.known_limiter().unwrap_or(self.engine_max_rpm);
        self.has_car().then_some((self.engine_idle_rpm, redline))
    }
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
    /// The learned redline and shift point, and the Auto values with them, that
    /// [`RevsEdit::Relearn`] took away: Left gives them back until the menu closes.
    kept: Option<Kept>,
}

/// What a forgotten car had learned.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kept {
    redline_rpm: Option<f32>,
    shift_rpm: Option<f32>,
    auto: (f32, RedlineFrom, f32, ShiftFrom),
}

impl FixedRevs {
    /// No car yet.
    #[must_use]
    pub fn no_car() -> Self {
        Self {
            view: RevsView::NoCar,
            auto: (0.0, RedlineFrom::Game, 0.0, ShiftFrom::Default),
            kept: None,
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
                forgotten: false,
            }),
            auto,
            kept: None,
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
            RevsEdit::Mode(RevsMode::Auto) => car.mode = RevsMode::Auto,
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
                self.kept = Some(Kept {
                    redline_rpm: car.learned_redline_rpm.take(),
                    shift_rpm: car.learned_shift_rpm.take(),
                    auto: self.auto,
                });
                car.forgotten = true;
                self.auto = game_auto(car.game_redline_rpm);
            }
            RevsEdit::BringBack => {
                let Some(kept) = self.kept.take() else { return };
                car.learned_redline_rpm = kept.redline_rpm;
                car.learned_shift_rpm = kept.shift_rpm;
                car.forgotten = false;
                self.auto = kept.auto;
            }
            RevsEdit::Redline(_) | RevsEdit::Shift(_) => {}
        }
        if car.mode == RevsMode::Auto {
            (car.redline_rpm, car.redline_from, car.shift_rpm, car.shift_from) = self.auto;
        }
    }

    fn settle(&mut self) {
        self.kept = None;
        if let RevsView::Car(car) = &mut self.view {
            car.forgotten = false;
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
    use std::sync::{Arc, Mutex};

    /// One store call: a save (with its revs) or a relearn (`None`).
    type Call = (i32, Option<RevOverrides>);

    /// Records what [`LiveRevs`] saves.
    #[derive(Debug, Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<Call>>>);

    impl RevsStore for Recorder {
        fn save(&self, ordinal: i32, revs: RevOverrides) {
            if let Ok(mut v) = self.0.lock() {
                v.push((ordinal, Some(revs)));
            }
        }

        fn relearn(&self, ordinal: i32) {
            if let Ok(mut v) = self.0.lock() {
                v.push((ordinal, None));
            }
        }
    }

    impl Recorder {
        fn last(&self) -> Option<Call> {
            self.0.lock().ok().and_then(|v| v.last().copied())
        }
    }

    const GT3: i32 = 3667;

    fn learned_gt3() -> LearnedRevs {
        let mut shift_rpm = [0.0; MAX_GEARS];
        for (i, s) in [8650.0, 8700.0, 8700.0, 8740.0, 8700.0, 0.0, 0.0].iter().enumerate() {
            shift_rpm[i] = *s;
        }
        LearnedRevs {
            car_ordinal: GT3,
            cut_rpm: 9000.0,
            shift_rpm,
            max_gear_seen: 7,
            top_gear: 7,
            revision: 4,
            ..LearnedRevs::default()
        }
    }

    fn now<'a>(learned: &'a LearnedRevs, profile: Option<&'a CarProfile>, every_car: Option<f32>) -> RevsNow<'a> {
        RevsNow {
            car_ordinal: GT3,
            car_name: "2021 Porsche 911 GT3",
            engine_max_rpm: 9000.0,
            engine_idle_rpm: 950.0,
            learned,
            profile,
            profiles_enabled: true,
            every_car_pct: every_car,
        }
    }

    fn live_car(live: &LiveRevs<Recorder>) -> CarRevsView {
        match live.view() {
            RevsView::Car(c) => c,
            other => panic!("no car: {other:?}"),
        }
    }

    #[test]
    fn live_revs_follow_the_chain_the_dash_runs() {
        let mut live = LiveRevs::new(Recorder::default());
        assert_eq!(live.view(), RevsView::NoCar, "before a car");
        // Not learned yet: the game's redline and the default 97%.
        let none = LearnedRevs::default();
        live.sync(&now(&none, None, None));
        let c = live_car(&live);
        assert_eq!(c.name.as_str(), "2021 Porsche 911 GT3");
        assert_eq!(
            (c.mode, c.redline_rpm, c.redline_from),
            (RevsMode::Auto, 9000.0, RedlineFrom::Game)
        );
        assert_eq!((c.shift_rpm, c.shift_from), (8730.0, ShiftFrom::Default));
        assert!(c.shift_lights && !c.ev && c.learned_redline_rpm.is_none());
        // Learned: the cut, and the middle of the gears' points below the top gear.
        let learned = learned_gt3();
        live.sync(&now(&learned, None, None));
        let c = live_car(&live);
        assert_eq!((c.redline_rpm, c.redline_from), (9000.0, RedlineFrom::Learned));
        assert_eq!((c.shift_rpm, c.shift_from), (8700.0, ShiftFrom::Learned));
        assert_eq!(
            (c.learned_redline_rpm, c.learned_shift_rpm),
            (Some(9000.0), Some(8700.0))
        );
        // A learned cut with no point of its own: 99% of it, held one steady window (120 rpm)
        // under the limiter's entry, as in the dash (fh6_kit::auto_shift_cap).
        let cut_only = LearnedRevs {
            shift_rpm: [0.0; MAX_GEARS],
            ..learned_gt3()
        };
        live.sync(&now(&cut_only, None, None));
        let c = live_car(&live);
        assert_eq!(
            (c.shift_rpm, c.learned_shift_rpm),
            (0.985 * 9000.0 - 120.0, Some(0.985 * 9000.0 - 120.0))
        );
        live.sync(&now(&learned, None, None));
        // The Every car % beats what was learned (Manual in the dash's chain).
        live.sync(&now(&learned, None, Some(0.90)));
        let c = live_car(&live);
        assert_eq!((c.shift_rpm, c.shift_from), (8100.0, ShiftFrom::EveryCar));
        // A profile's own numbers beat both.
        let profile = CarProfile {
            car_ordinal: GT3,
            limiter_rpm: Some(8800.0),
            shift_rpm: Some(8600.0),
            ..CarProfile::default()
        };
        live.sync(&now(&learned, Some(&profile), Some(0.90)));
        let c = live_car(&live);
        assert_eq!(c.mode, RevsMode::Manual);
        assert_eq!((c.redline_rpm, c.redline_from), (8800.0, RedlineFrom::Yours));
        assert_eq!((c.shift_rpm, c.shift_from), (8600.0, ShiftFrom::Yours));
        // A shift point never above 98.5% of the redline, as in the dash.
        let high = CarProfile {
            shift_rpm: Some(9500.0),
            ..profile.clone()
        };
        live.sync(&now(&learned, Some(&high), None));
        assert_eq!(live_car(&live).shift_rpm, 0.985 * 8800.0);
        // The profile's NoShiftCue is Shift lights Off; one learned gear is an EV.
        let quiet = CarProfile {
            car_ordinal: GT3,
            no_shift_cue: Some(true),
            ..CarProfile::default()
        };
        live.sync(&now(&learned, Some(&quiet), None));
        let c = live_car(&live);
        assert!(!c.shift_lights && c.no_shift_cue() && !c.ev && c.mode == RevsMode::Auto);
        let ev = LearnedRevs {
            top_gear: 1,
            max_gear_seen: 1,
            ..learned_gt3()
        };
        live.sync(&now(&ev, None, None));
        assert!(live_car(&live).ev);
        // Another car's table is not this car's.
        let other = LearnedRevs {
            car_ordinal: GT3 + 1,
            ..learned_gt3()
        };
        live.sync(&now(&other, None, None));
        assert_eq!(live_car(&live).redline_from, RedlineFrom::Game);
        // Profiles off: the rows write the profile, so they are not shown.
        let mut off = now(&learned, None, None);
        off.profiles_enabled = false;
        live.sync(&off);
        assert_eq!(live.view(), RevsView::Hidden);
        assert!(live.car_revs().is_none());
    }

    #[test]
    fn with_the_profiles_off_the_dyno_runs_on_the_redline_the_dash_uses() {
        // The rows are hidden then and the profile does not count, but the learned cut does.
        let learned = LearnedRevs {
            cut_rpm: 8900.0,
            ..learned_gt3()
        };
        let profile = CarProfile {
            car_ordinal: GT3,
            limiter_rpm: Some(8000.0),
            ..CarProfile::default()
        };
        let mut host = crate::OsdHost::new(&fh6_kit::Tokens::default(), Box::new(crate::ConfigOnlyFit));
        host.set_revs(Box::new(LiveRevs::new(Recorder::default())));
        for (profiles_enabled, redline) in [(true, 8000.0), (false, 8900.0)] {
            let now = RevsNow {
                profiles_enabled,
                ..now(&learned, Some(&profile), None)
            };
            host.sync_revs(&now);
            assert_eq!(host.revs() == RevsView::Hidden, !profiles_enabled);
            let dash = CarRevs::resolve(now.profile.filter(|_| profiles_enabled), &learned, GT3);
            assert_eq!(dash.known_limiter(), Some(redline), "what the dash uses");
            assert_eq!(
                host.dyno_engine(),
                Some((950.0, redline)),
                "profiles {profiles_enabled}"
            );
        }
    }

    #[test]
    fn live_revs_edits_show_at_once_and_save_to_the_profile() {
        let store = Recorder::default();
        let mut live = LiveRevs::new(store.clone());
        let learned = learned_gt3();
        live.sync(&now(&learned, None, None));
        // Manual starts from what the car uses now.
        live.apply(RevsEdit::Mode(RevsMode::Manual));
        let c = live_car(&live);
        assert_eq!(c.mode, RevsMode::Manual);
        assert_eq!((c.redline_rpm, c.shift_rpm), (9000.0, 8700.0), "nothing jumps");
        let saved = store.last().and_then(|(o, r)| r.map(|r| (o, r)));
        assert_eq!(
            saved.map(|(o, r)| (o, r.limiter_rpm, r.shift_rpm)),
            Some((GT3, Some(9000.0), Some(8700.0)))
        );
        // Still shown while the file has not reloaded...
        live.sync(&now(&learned, None, None));
        assert_eq!(live_car(&live).mode, RevsMode::Manual);
        // ...and the edit is dropped once the reloaded profile carries it.
        let profile = CarProfile {
            car_ordinal: GT3,
            limiter_rpm: Some(9000.0),
            shift_rpm: Some(8700.0),
            ..CarProfile::default()
        };
        live.sync(&now(&learned, Some(&profile), None));
        assert!(live.local.is_none());
        // A redline below the shift point pulls the shift point under it.
        live.apply(RevsEdit::Redline(8000.0));
        let c = live_car(&live);
        assert_eq!(c.redline_rpm, 8000.0);
        assert!(c.shift_rpm <= 0.985 * 8000.0, "{}", c.shift_rpm);
        live.apply(RevsEdit::Shift(7650.0));
        assert_eq!(live_car(&live).shift_rpm, 7650.0);
        // The dyno's revs carry the unsaved edit.
        let revs = live.car_revs().expect("a car");
        assert_eq!(
            (revs.overrides.limiter_rpm, revs.overrides.shift_rpm),
            (Some(8000.0), Some(7650.0))
        );
        assert_eq!(revs.learned.cut(), Some(9000.0));
        // Auto drops the driver's numbers; the learned ones return.
        live.apply(RevsEdit::Mode(RevsMode::Auto));
        let c = live_car(&live);
        assert_eq!(
            (c.mode, c.redline_from, c.shift_from),
            (RevsMode::Auto, RedlineFrom::Learned, ShiftFrom::Learned)
        );
        // Shift lights Off is the profile's NoShiftCue.
        live.apply(RevsEdit::ShiftLights(false));
        assert!(store.last().and_then(|(_, r)| r).is_some_and(|r| r.no_shift_cue));
        assert!(!live_car(&live).shift_lights);
        // Edits in Auto that need Manual save nothing.
        let before = store.0.lock().map(|v| v.len()).unwrap_or(0);
        live.apply(RevsEdit::Redline(7000.0));
        live.apply(RevsEdit::Shift(7000.0));
        assert_eq!(store.0.lock().map(|v| v.len()).unwrap_or(0), before);
    }

    #[test]
    fn live_revs_relearn_empties_the_table_until_the_learner_starts_again() {
        let store = Recorder::default();
        let mut live = LiveRevs::new(store.clone());
        let learned = learned_gt3();
        live.sync(&now(&learned, None, None));
        live.apply(RevsEdit::Relearn);
        assert_eq!(live_car(&live).redline_from, RedlineFrom::Game);
        live.settle();
        assert_eq!(store.last(), Some((GT3, None)), "asked the learner and the file");
        let c = live_car(&live);
        assert_eq!((c.redline_from, c.shift_from), (RedlineFrom::Game, ShiftFrom::Default));
        // The learner has not seen the request yet: the old table is still not shown.
        live.sync(&now(&learned, None, None));
        assert_eq!(live_car(&live).redline_from, RedlineFrom::Game);
        // It has: its new (empty, then growing) table is shown.
        let fresh = LearnedRevs {
            car_ordinal: GT3,
            revision: 5,
            ..LearnedRevs::default()
        };
        live.sync(&now(&fresh, None, None));
        assert!(live.relearn_from.is_none());
        assert_eq!(live_car(&live).learned_redline_rpm, None);
    }

    #[test]
    fn left_brings_a_cars_revs_back_until_the_menu_closes() {
        // Board Fewer presses r1, 5: one press must not lose what the car took laps to learn.
        let store = Recorder::default();
        let mut live = LiveRevs::new(store.clone());
        let learned = learned_gt3();
        live.sync(&now(&learned, None, None));
        let before = live_car(&live);
        assert!(!before.forgotten);
        live.apply(RevsEdit::Relearn);
        let c = live_car(&live);
        assert_eq!(
            (c.forgotten, c.learned(), c.redline_from),
            (true, false, RedlineFrom::Game)
        );
        assert_eq!(
            live.car_revs().map(|r| r.learned.cut()),
            Some(None),
            "the dash forgets too"
        );
        assert_eq!(store.last(), None, "nothing is lost yet");
        // The learner goes on underneath: another gear learned changes nothing on screen.
        let more = LearnedRevs { revision: 5, ..learned };
        live.sync(&now(&more, None, None));
        assert!(live_car(&live).forgotten);
        live.apply(RevsEdit::BringBack);
        assert_eq!(live_car(&live), before);
        live.settle();
        assert_eq!(store.last(), None, "brought back, so the close forgets nothing");

        // Forgotten and closed: final, and asked for once.
        live.apply(RevsEdit::Relearn);
        live.settle();
        live.settle();
        assert_eq!(store.0.lock().map(|v| v.len()).unwrap_or(0), 1);
        assert_eq!(store.last(), Some((GT3, None)));
        let c = live_car(&live);
        assert_eq!((c.forgotten, c.learned()), (false, false));
        live.apply(RevsEdit::BringBack);
        assert!(!live_car(&live).learned(), "Left has nothing to bring back now");
    }

    #[test]
    fn a_car_forgotten_in_the_menu_stays_forgotten_when_the_next_one_comes() {
        let store = Recorder::default();
        let mut live = LiveRevs::new(store.clone());
        let learned = learned_gt3();
        live.sync(&now(&learned, None, None));
        live.apply(RevsEdit::Relearn);
        let next = RevsNow {
            car_ordinal: GT3 + 1,
            ..now(&learned, None, None)
        };
        live.sync(&next);
        assert_eq!(store.last(), Some((GT3, None)), "the car it was asked for");
        assert!(!live_car(&live).forgotten);
        live.settle();
        assert_eq!(store.0.lock().map(|v| v.len()).unwrap_or(0), 1);
    }

    #[test]
    fn an_unknown_car_is_named_by_its_ordinal_and_a_menu_packet_keeps_its_engine() {
        let mut live = LiveRevs::new(Recorder::default());
        let none = LearnedRevs::default();
        let mut n = now(&none, None, None);
        n.car_name = "";
        live.sync(&n);
        assert_eq!(live_car(&live).name.as_str(), "Car 3667");
        n.engine_max_rpm = 0.0;
        live.sync(&n);
        assert_eq!(
            live_car(&live).game_redline_rpm,
            9000.0,
            "a menu's zeros keep the car's figures"
        );
    }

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

    #[test]
    fn a_preview_car_gets_its_learned_revs_back_too() {
        let mut revs = FixedRevs::car("2025 BMW M4 CS", 800.0, 7600.0, Some((7500.0, 7400.0)));
        let before = revs;
        revs.apply(RevsEdit::Relearn);
        assert!(car(&revs).forgotten);
        revs.apply(RevsEdit::BringBack);
        assert_eq!(revs.view(), before.view());
        revs.apply(RevsEdit::Relearn);
        revs.settle();
        revs.apply(RevsEdit::BringBack);
        assert!(!car(&revs).learned() && !car(&revs).forgotten);
    }
}
