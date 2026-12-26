//! The OSD's rows: tabs, what each row edits in `AppConfig`, how it is shown and adjusted.
//!
//! Every edit writes straight into the working config (live-applied); the host wraps it in a
//! new `Arc` and queues the save. Row lists are fixed arrays and values format into a stack
//! [`Line`], so nothing here allocates per frame.
use crate::fit::{CameraApply, CockpitFit};
use crate::palette_edit::{ColourTarget, Hsv, PRESETS};
use crate::revs::{self, CarRevsView, RevsBackend, RevsEdit, RevsMode, RevsView};
use fh6_clusters::binnacle;
use fh6_clusters::catalog::{self, Category, CAROUSEL_CATEGORIES};
use fh6_clusters::common::charm::{self, CharmDecl, CharmFit, CharmLane};
use fh6_core::config::FOV_RANGE;
use fh6_core::{
    AppConfig, CharmId, ClusterTheme, ColorMode, FaceLight, LimiterStyle, LogoZone, PowerUnit, ScrimStyle, SpeedUnit,
};
use fh6_kit::View;
use std::fmt::{self, Write as _};

/// The share of the redline the shift point sits at when `ShiftPointPct` is absent and a car's
/// revs are not known (tokens `revStages.shiftPct`).
pub const DEFAULT_SHIFT_PCT: f32 = 0.97;
/// The Every car shift point slider's stop below 80%: Auto (`ShiftPointPct` absent, each car's
/// own shift point).
pub const SHIFT_AUTO: f32 = 79.0;

// ----- a stack string ----------------------------------------------------------------------

/// A fixed-capacity UTF-8 line (values, labels): formatting never allocates. Text past the
/// capacity is dropped at a character boundary.
#[derive(Clone, Copy)]
pub struct Line {
    buf: [u8; 96],
    len: u8,
}

impl Line {
    /// An empty line.
    #[must_use]
    pub const fn new() -> Self {
        Self { buf: [0; 96], len: 0 }
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..usize::from(self.len)]).unwrap_or("")
    }

    /// Empties the line.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Keeps the first `chars` characters.
    pub fn truncate_chars(&mut self, chars: usize) {
        if let Some((at, _)) = self.as_str().char_indices().nth(chars) {
            self.len = at as u8;
        }
    }

    /// The number of characters.
    #[must_use]
    pub fn char_count(&self) -> usize {
        self.as_str().chars().count()
    }
}

impl Default for Line {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for Line {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl fmt::Debug for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Write for Line {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for ch in s.chars() {
            let mut tmp = [0u8; 4];
            let enc = ch.encode_utf8(&mut tmp).as_bytes();
            let start = usize::from(self.len);
            if start + enc.len() > self.buf.len() {
                break;
            }
            self.buf[start..start + enc.len()].copy_from_slice(enc);
            self.len += enc.len() as u8;
        }
        Ok(())
    }
}

// ----- tabs and rows -----------------------------------------------------------------------

/// The six tabs (LB / RB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// Cluster per view, the current car's revs, the limiter light.
    #[default]
    Cluster,
    /// Cluster height and scale, and the cover over the factory dash. All of it acts at once.
    Fit,
    /// Factory, custom or random palette.
    Colour,
    /// Font, logo, custom name.
    Type,
    /// FOV, seat, wheel: the game reads them at its next start.
    Camera,
    /// OSD button, hold time, auto-pause, stats, units.
    Controls,
}

impl Tab {
    /// Tabs in order.
    pub const ALL: [Tab; 6] = [
        Tab::Cluster,
        Tab::Fit,
        Tab::Colour,
        Tab::Type,
        Tab::Camera,
        Tab::Controls,
    ];

    /// The tab label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Tab::Cluster => "Cluster",
            Tab::Fit => "Fit",
            Tab::Colour => "Colour",
            Tab::Type => "Type & logo",
            Tab::Camera => "Camera",
            Tab::Controls => "Controls",
        }
    }

    /// Position in [`Tab::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// The tab `steps` along, wrapping.
    #[must_use]
    pub fn step(self, steps: i32) -> Tab {
        Tab::ALL[(self.index() as i32 + steps).rem_euclid(Tab::ALL.len() as i32) as usize]
    }
}

/// One row of a tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowId {
    /// Which view the Cluster rows edit (cockpit, hood, chase).
    EditView,
    /// The edited view's dash's category: steps through the categories that have a shipped
    /// dash and selects each one's first.
    Category,
    /// The cluster carousel for the edited view.
    Cluster,
    /// The edited view's dash draws its housing (shown only for a dash that has one).
    Housing,
    /// The edited view's dash hangs its charm pendant (shown only for a dash that offers one in
    /// that view: a fit-list "yes" with a declared lane).
    Charm,
    /// Which of the dash's charms hangs (shown while its charm is on).
    CharmStyle,
    /// Full, Calm or Still, for every charm (shown while the dash's charm is on).
    CharmSwing,
    /// Auto, Clear or Rain, for every dash that draws weather (shown only for such a dash).
    Weather,
    /// Real, Dim or Dark, for every dash that copies a car's lit dial (shown only for such a dash).
    FaceLight,
    /// mph / km/h.
    SpeedUnit,
    /// kW / hp.
    PowerUnit,
    /// The current car's revs: Auto (learned) or Manual (shown with a car-aware revs backend).
    Revs,
    /// The current car's redline: information in Auto, a slider in Manual.
    Redline,
    /// The current car's shift point: information in Auto, a slider in Manual.
    CarShift,
    /// The current car's shift lights.
    ShiftLights,
    /// Forget what was learned on the current car (shown in Auto once learned), or bring it back
    /// until the menu closes.
    Relearn,
    /// The Every car shift point: Auto, or a share of each car's redline.
    ShiftPoint,
    /// Every dash's limiter light: 10 Hz strobe or 2 Hz breath (Steady only from a file today).
    LimiterStyle,
    /// Factory, custom, random.
    ColourMode,
    /// The factory palette's four colours (info).
    FactorySwatches,
    /// Which custom colour the HSV rows edit.
    ColourRole,
    /// Hue of the edited colour.
    Hue,
    /// Saturation of the edited colour.
    Saturation,
    /// Brightness of the edited colour.
    Brightness,
    /// A curated custom palette.
    Preset,
    /// New random palette.
    Reroll,
    /// Keep the random palette on every car.
    PaletteLock,
    /// World refraction behind glass.
    GlassRefraction,
    /// Display font.
    Font,
    /// Logo zone.
    ShowLogo,
    /// What the logo zone shows: brand, custom name, or both (shown while the logo is on).
    LogoZone,
    /// Custom name (opens the keyboard).
    CustomName,
    /// Cockpit FOV.
    FovCockpit,
    /// Hood FOV.
    FovHood,
    /// Chase FOV.
    FovChase,
    /// Driver seat height.
    SeatHeight,
    /// Steering wheel offset.
    WheelOffset,
    /// Write the camera values to the game's camera files (`CameraPatchAuto`).
    CameraPatch,
    /// Cluster height offset for the edited view (`CockpitHeightOffsetPx` and siblings).
    ClusterHeight,
    /// Cluster scale.
    ClusterScale,
    /// What hides the factory dash: off, the dome, each cluster's own cover, or one for all of them
    /// (`OemDashStyle`).
    BlockerStyle,
    /// A slider of the cover (scrim), from the cockpit-fit backend: shown while the chosen cover
    /// follows it.
    Scrim(u8),
    /// Learn the car's own dials for the plates (when the backend offers it).
    LearnGauges,
    /// Re-align the camera ring (when the backend offers it).
    Resync,
    /// The OSD toggle button (remapper).
    OsdButton,
    /// OSD hold time.
    HoldTime,
    /// Pause the game when the OSD opens mid-race.
    AutoPause,
    /// The stats overlay.
    Stats,
    /// What the face buttons do in the car (info): A, B, X and Y belong to the manual gearbox, so
    /// the row only pictures them; nothing in the OSD reads, binds or requires them.
    FaceButtons,
}

/// A slider's range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderSpec {
    /// Smallest value.
    pub min: f32,
    /// Largest value.
    pub max: f32,
    /// One D-pad step.
    pub step: f32,
    /// Decimals shown.
    pub decimals: u8,
    /// Suffix (`"°"`, `" mm"`).
    pub unit: &'static str,
}

impl SliderSpec {
    pub(crate) const fn new(min: f32, max: f32, step: f32, decimals: u8, unit: &'static str) -> Self {
        Self {
            min,
            max,
            step,
            decimals,
            unit,
        }
    }

    /// Steps from one end to the other, at least one.
    #[must_use]
    pub fn steps(&self) -> f32 {
        ((self.max - self.min) / self.step.max(1e-6)).max(1.0)
    }

    /// `v` as a 0..1 position along the track.
    #[must_use]
    pub fn fraction(&self, v: f32) -> f32 {
        ((v - self.min) / (self.max - self.min).max(1e-6)).clamp(0.0, 1.0)
    }

    /// `v` clamped and snapped to the step grid.
    #[must_use]
    pub fn snap(&self, v: f32) -> f32 {
        let v = if v.is_finite() { v } else { self.min };
        let steps = ((v - self.min) / self.step.max(1e-6)).round();
        (self.min + steps * self.step).clamp(self.min, self.max)
    }
}

/// How a row behaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RowKind {
    /// Left / right cycles the options (fires on press only).
    Choice,
    /// A choice shown as live thumbnails.
    Carousel,
    /// Left / right moves along a range; held, at a speed that follows the range.
    Slider(SliderSpec),
    /// Left / right flips it.
    Toggle,
    /// Right runs it.
    Action,
    /// Shows information; not adjustable.
    Info,
}

const FOV: SliderSpec = SliderSpec::new(FOV_RANGE.0, FOV_RANGE.1, 1.0, 0, "°");
const SHIFT: SliderSpec = SliderSpec::new(SHIFT_AUTO, 100.0, 1.0, 0, "%");
const HUE: SliderSpec = SliderSpec::new(0.0, 358.0, 2.0, 0, "°");
const SAT: SliderSpec = SliderSpec::new(0.0, 100.0, 2.0, 0, "%");
const VAL: SliderSpec = SliderSpec::new(10.0, 100.0, 2.0, 0, "%");
pub(crate) const SEAT: SliderSpec = SliderSpec::new(-100.0, 50.0, 1.0, 0, " mm");
pub(crate) const WHEEL: SliderSpec = SliderSpec::new(-80.0, 20.0, 1.0, 0, " mm");
const HEIGHT: SliderSpec = SliderSpec::new(-240.0, 240.0, 4.0, 0, " px");
const SCALE: SliderSpec = SliderSpec::new(70.0, 140.0, 1.0, 0, "%");
const HOLD: SliderSpec = SliderSpec::new(200.0, 1000.0, 50.0, 0, " ms");

/// Most rows a tab can have.
pub const MAX_ROWS: usize = 24;

/// A tab's rows (fixed capacity).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowList {
    ids: [RowId; MAX_ROWS],
    len: usize,
}

impl RowList {
    fn new() -> Self {
        Self {
            ids: [RowId::EditView; MAX_ROWS],
            len: 0,
        }
    }

    fn push(&mut self, id: RowId) {
        if self.len < MAX_ROWS {
            self.ids[self.len] = id;
            self.len += 1;
        }
    }

    /// The rows.
    #[must_use]
    pub fn as_slice(&self) -> &[RowId] {
        &self.ids[..self.len]
    }

    /// Number of rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when the tab has no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The row at `i`.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<RowId> {
        self.as_slice().get(i).copied()
    }
}

/// The colour modes the OSD offers, in row order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColourMode {
    /// The car's brand palette ([`ColorMode::AutoBrand`]; a config in [`ColorMode::Brand`] shows
    /// as Factory too).
    Factory,
    /// The four hex colours.
    Custom,
    /// A seeded random palette.
    Random,
}

impl ColourMode {
    /// The mode `cfg` is in.
    #[must_use]
    pub fn of(cfg: &AppConfig) -> Self {
        match cfg.color_mode {
            ColorMode::Custom => ColourMode::Custom,
            ColorMode::Random => ColourMode::Random,
            ColorMode::AutoBrand | ColorMode::Brand => ColourMode::Factory,
        }
    }

    fn label(self) -> &'static str {
        match self {
            ColourMode::Factory => "Factory",
            ColourMode::Custom => "Custom",
            ColourMode::Random => "Random",
        }
    }

    fn value(self) -> ColorMode {
        match self {
            ColourMode::Factory => ColorMode::AutoBrand,
            ColourMode::Custom => ColorMode::Custom,
            ColourMode::Random => ColorMode::Random,
        }
    }

    fn step(self, d: i32) -> Self {
        const ALL: [ColourMode; 3] = [ColourMode::Factory, ColourMode::Custom, ColourMode::Random];
        let i = ALL.iter().position(|m| *m == self).unwrap_or(0) as i32;
        ALL[(i + d).rem_euclid(3) as usize]
    }
}

/// Edit state that lives with the OSD, not in the config.
#[derive(Debug, Clone, PartialEq)]
pub struct EditState {
    /// The view the Cluster rows edit (and the live view shows).
    pub view: View,
    /// The custom colour the HSV rows edit.
    pub colour_target: ColourTarget,
    /// HSV of the four custom colours (kept so a grey keeps its hue while editing).
    pub hsv: [Hsv; 4],
    /// Last applied preset.
    pub preset: usize,
    /// Font families on offer (the host fills this from the loaded faces).
    pub fonts: Vec<String>,
    /// The last camera change's outcome.
    pub camera: CameraApply,
    /// The current car's profile (`car_profiles.json`) overrides the focused row: the live view
    /// shows the profile's value, the row the global one (the host sets this every frame).
    pub profile_override: bool,
    /// The anchor height the live view really uses for the edited view (a car profile may move
    /// it); `None` = the config's own anchor.
    pub live_anchor_y: Option<f32>,
    /// The dash the live view really shows for the edited view (a car profile can have its own);
    /// `None` = the config's own.
    pub live_dash: Option<ClusterTheme>,
    /// A charm declaration that replaces one dash's own ([`charm::declaration`]) for previews and
    /// tests only (`preview-export`'s charm review states): the overlay never sets it.
    pub charm_override: Option<(ClusterTheme, CharmDecl)>,
    /// The current car's revs (the host reads its [`RevsBackend`] every frame).
    pub revs: RevsView,
    /// The config's `palette_seed` before the last re-roll, which Left brings back until the menu
    /// opens again.
    pub palette_before: Option<Option<u64>>,
}

impl Default for EditState {
    fn default() -> Self {
        Self {
            view: View::Cockpit,
            colour_target: ColourTarget::Primary,
            hsv: [Hsv::default(); 4],
            preset: 0,
            fonts: Vec::new(),
            camera: CameraApply::NextLaunch,
            profile_override: false,
            live_anchor_y: None,
            live_dash: None,
            charm_override: None,
            revs: RevsView::Hidden,
            palette_before: None,
        }
    }
}

fn hex_field(cfg: &AppConfig, t: ColourTarget) -> &str {
    match t {
        ColourTarget::Primary => &cfg.primary_hex,
        ColourTarget::Secondary => &cfg.secondary_hex,
        ColourTarget::Accent => &cfg.accent_hex,
        ColourTarget::Shift => &cfg.shift_flash_hex,
    }
}

fn hex_field_mut(cfg: &mut AppConfig, t: ColourTarget) -> &mut String {
    match t {
        ColourTarget::Primary => &mut cfg.primary_hex,
        ColourTarget::Secondary => &mut cfg.secondary_hex,
        ColourTarget::Accent => &mut cfg.accent_hex,
        ColourTarget::Shift => &mut cfg.shift_flash_hex,
    }
}

impl EditState {
    /// Loads the HSV cache from the config's hex colours (Sapphire for any invalid one).
    pub fn load_colours(&mut self, cfg: &AppConfig) {
        for (i, t) in ColourTarget::ALL.into_iter().enumerate() {
            self.hsv[i] = Hsv::from_hex(hex_field(cfg, t))
                .or_else(|| Hsv::from_hex(PRESETS[0].hex[i]))
                .unwrap_or_default();
        }
    }

    fn target_index(&self) -> usize {
        ColourTarget::ALL
            .iter()
            .position(|t| *t == self.colour_target)
            .unwrap_or(0)
    }
}

/// The charm declaration of `theme` as the OSD sees it: the preview override when it names
/// `theme`, else the dash's own.
#[must_use]
pub fn charm_declaration(edit: &EditState, theme: ClusterTheme) -> CharmDecl {
    match edit.charm_override {
        Some((t, decl)) if t == theme => decl,
        _ => charm::declaration(theme),
    }
}

/// The lane and the charms the edited view's dash offers, when it offers a charm: a fit-list
/// "yes" that declares a lane for the view. `None` hides the Charm rows.
#[must_use]
pub fn charm_offer(cfg: &AppConfig, edit: &EditState) -> Option<(CharmLane, &'static CharmFit)> {
    let theme = theme_for_view(cfg, edit.view);
    charm::offered(theme, edit.view, &charm_declaration(edit, theme))
}

/// Everything a row reads.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    /// The working config.
    pub cfg: &'a AppConfig,
    /// OSD edit state.
    pub edit: &'a EditState,
    /// The cockpit-fit backend.
    pub fit: &'a dyn CockpitFit,
}

/// The rows of `tab` for the current config.
#[must_use]
pub fn rows(tab: Tab, ctx: Ctx<'_>) -> RowList {
    let mut r = RowList::new();
    match tab {
        Tab::Cluster => {
            r.push(RowId::EditView);
            r.push(RowId::Category);
            r.push(RowId::Cluster);
            let theme = theme_for_view(ctx.cfg, ctx.edit.view);
            if fh6_clusters::housing::has_housing(theme) {
                r.push(RowId::Housing);
            }
            if charm_offer(ctx.cfg, ctx.edit).is_some() {
                r.push(RowId::Charm);
                if ctx.cfg.charm(theme) {
                    r.push(RowId::CharmStyle);
                    r.push(RowId::CharmSwing);
                }
            }
            if fh6_clusters::weather::supported(theme) {
                r.push(RowId::Weather);
            }
            if fh6_clusters::common::face_light::supported(theme) {
                r.push(RowId::FaceLight);
            }
            if ctx.edit.revs.shown() {
                for id in [RowId::Revs, RowId::Redline, RowId::CarShift, RowId::ShiftLights] {
                    r.push(id);
                }
                // Forgotten, the row stays: Left brings the car's revs back.
                let offers = |c: &CarRevsView| c.mode == RevsMode::Auto && (c.learned() || c.forgotten);
                if ctx.edit.revs.car().is_some_and(offers) {
                    r.push(RowId::Relearn);
                }
            }
            r.push(RowId::LimiterStyle);
            r.push(RowId::ShiftPoint);
        }
        Tab::Fit => {
            r.push(RowId::ClusterHeight);
            r.push(RowId::ClusterScale);
            r.push(RowId::BlockerStyle);
            // The rows that act on the chosen cover, and no others. The calibration writes the car's
            // profile, so it is offered only while profiles apply.
            if ctx.cfg.oem_dash_style.is_plate() && ctx.cfg.per_car_profile_enabled && ctx.fit.can_learn() {
                r.push(RowId::LearnGauges);
            }
            for (i, slider) in ctx.fit.scrim_rows().iter().enumerate() {
                if slider.acts.on(ctx.cfg) {
                    r.push(RowId::Scrim(i as u8));
                }
            }
        }
        Tab::Colour => {
            r.push(RowId::ColourMode);
            match ColourMode::of(ctx.cfg) {
                ColourMode::Factory => r.push(RowId::FactorySwatches),
                ColourMode::Custom => {
                    for id in [
                        RowId::ColourRole,
                        RowId::Hue,
                        RowId::Saturation,
                        RowId::Brightness,
                        RowId::Preset,
                    ] {
                        r.push(id);
                    }
                }
                ColourMode::Random => {
                    r.push(RowId::Reroll);
                    r.push(RowId::PaletteLock);
                }
            }
            r.push(RowId::GlassRefraction);
        }
        Tab::Type => {
            r.push(RowId::Font);
            r.push(RowId::ShowLogo);
            if ctx.cfg.show_logo {
                r.push(RowId::LogoZone);
            }
            r.push(RowId::CustomName);
        }
        Tab::Camera => {
            for id in [
                RowId::FovCockpit,
                RowId::FovHood,
                RowId::FovChase,
                RowId::SeatHeight,
                RowId::WheelOffset,
                RowId::CameraPatch,
            ] {
                r.push(id);
            }
            if ctx.fit.can_resync() {
                r.push(RowId::Resync);
            }
        }
        Tab::Controls => {
            for id in [
                RowId::OsdButton,
                RowId::HoldTime,
                RowId::AutoPause,
                RowId::Stats,
                RowId::FaceButtons,
                RowId::SpeedUnit,
                RowId::PowerUnit,
            ] {
                r.push(id);
            }
        }
    }
    r
}

/// How `row` behaves. The current car's Redline and Shift point are sliders only in Manual
/// (their range follows the car); in Auto, and before a car, they are information.
#[must_use]
pub fn kind(row: RowId, ctx: Ctx<'_>) -> RowKind {
    let fit = ctx.fit;
    let car = ctx.edit.revs.car();
    match row {
        RowId::Revs => match car {
            Some(_) => RowKind::Choice,
            None => RowKind::Info,
        },
        RowId::Redline => match car {
            Some(c) if c.mode == RevsMode::Manual => RowKind::Slider(revs::redline_spec(c)),
            _ => RowKind::Info,
        },
        // With no shift cue (lights off, or an EV) there is no shift point to set (RL17).
        RowId::CarShift => match car {
            Some(c) if c.mode == RevsMode::Manual && !c.no_shift_cue() => RowKind::Slider(revs::shift_spec(c)),
            _ => RowKind::Info,
        },
        RowId::ShiftLights => match car {
            Some(c) if !c.ev => RowKind::Toggle,
            _ => RowKind::Info,
        },
        RowId::Relearn => RowKind::Action,
        RowId::EditView
        | RowId::Category
        | RowId::Weather
        | RowId::FaceLight
        | RowId::SpeedUnit
        | RowId::PowerUnit
        | RowId::LimiterStyle
        | RowId::ColourMode
        | RowId::ColourRole
        | RowId::Preset
        | RowId::Font
        | RowId::LogoZone
        | RowId::BlockerStyle
        | RowId::CharmStyle
        | RowId::CharmSwing => RowKind::Choice,
        RowId::Cluster => RowKind::Carousel,
        RowId::ShiftPoint => RowKind::Slider(SHIFT),
        RowId::Hue => RowKind::Slider(HUE),
        RowId::Saturation => RowKind::Slider(SAT),
        RowId::Brightness => RowKind::Slider(VAL),
        RowId::FovCockpit | RowId::FovHood | RowId::FovChase => RowKind::Slider(FOV),
        RowId::SeatHeight => RowKind::Slider(SEAT),
        RowId::WheelOffset => RowKind::Slider(WHEEL),
        RowId::ClusterHeight => RowKind::Slider(HEIGHT),
        RowId::ClusterScale => RowKind::Slider(SCALE),
        RowId::HoldTime => RowKind::Slider(HOLD),
        RowId::Scrim(i) => match fit.scrim_rows().get(usize::from(i)) {
            Some(f) => RowKind::Slider(SliderSpec::new(f.min, f.max, f.step, f.decimals, f.unit)),
            None => RowKind::Info,
        },
        RowId::PaletteLock
        | RowId::GlassRefraction
        | RowId::ShowLogo
        | RowId::Housing
        | RowId::Charm
        | RowId::CameraPatch
        | RowId::AutoPause
        | RowId::Stats => RowKind::Toggle,
        RowId::Reroll | RowId::CustomName | RowId::Resync | RowId::LearnGauges | RowId::OsdButton => RowKind::Action,
        RowId::FactorySwatches | RowId::FaceButtons => RowKind::Info,
    }
}

/// Which of the arrows beside its value a row shows, left and right: what a press does there. A
/// slider's knob and a switch's pill say it themselves.
#[must_use]
pub fn arrows(row: RowId, ctx: Ctx<'_>) -> (bool, bool) {
    match kind(row, ctx) {
        RowKind::Choice | RowKind::Carousel => (true, true),
        RowKind::Action if row == RowId::Relearn => {
            let forgotten = ctx.edit.revs.car().is_some_and(|c| c.forgotten);
            (forgotten, !forgotten)
        }
        RowKind::Action => (row == RowId::Reroll && ctx.edit.palette_before.is_some(), true),
        // At Auto it has no knob, and Right starts its scale.
        RowKind::Slider(_) => (false, row == RowId::ShiftPoint && ctx.cfg.shift_point_pct.is_none()),
        RowKind::Toggle | RowKind::Info => (false, false),
    }
}

/// The row label (sentence case).
#[must_use]
pub fn label(row: RowId, fit: &dyn CockpitFit) -> &'static str {
    match row {
        RowId::EditView => "Edit view",
        RowId::Category => "Category",
        RowId::Cluster => "Cluster",
        // TJX's words for it (2026-12-22): "It doesn't always need a frame btw".
        RowId::Housing => "Outside frame",
        RowId::Charm => "Charm",
        RowId::CharmStyle => "Charm style",
        RowId::CharmSwing => "Charm swing",
        RowId::Weather => "Weather",
        RowId::FaceLight => "Face light",
        RowId::SpeedUnit => "Speed units",
        RowId::PowerUnit => "Power units",
        RowId::Revs => "Revs",
        RowId::Redline => "Redline",
        RowId::CarShift => "Shift point",
        RowId::ShiftPoint => "Shift point, every car",
        RowId::ShiftLights => "Shift lights",
        RowId::Relearn => "Relearn this car",
        RowId::LimiterStyle => "Limiter light",
        RowId::ColourMode => "Colour mode",
        RowId::FactorySwatches => "Brand colours",
        RowId::ColourRole => "Colour",
        RowId::Hue => "Hue",
        RowId::Saturation => "Saturation",
        RowId::Brightness => "Brightness",
        RowId::Preset => "Preset",
        RowId::Reroll => "Re-roll palette",
        RowId::PaletteLock => "Same palette on every car",
        RowId::GlassRefraction => "Glass refraction",
        RowId::Font => "Font",
        RowId::ShowLogo => "Logo",
        RowId::LogoZone => "Logo shows",
        RowId::CustomName => "Custom name",
        RowId::FovCockpit => "Cockpit FOV",
        RowId::FovHood => "Hood FOV",
        RowId::FovChase => "Chase FOV",
        RowId::SeatHeight => "Seat height",
        RowId::WheelOffset => "Wheel offset",
        RowId::CameraPatch => "Camera patch",
        RowId::ClusterHeight => "Cluster height",
        RowId::ClusterScale => "Cluster scale",
        RowId::BlockerStyle => "Blocker style",
        RowId::Scrim(i) => fit
            .scrim_rows()
            .get(usize::from(i))
            .map_or("Blocker strength", |f| f.label),
        RowId::Resync => "Resync camera",
        RowId::LearnGauges => "Fit factory dash",
        RowId::OsdButton => "OSD button",
        RowId::HoldTime => "Hold time",
        RowId::AutoPause => "Pause game when open",
        RowId::Stats => "Stats overlay",
        RowId::FaceButtons => "Face buttons",
    }
}

/// The section heading a row starts, if any (drawn above it, in sentence case as shown). The
/// current car's rows start "This car", which [`section_text`] completes with the car's name.
#[must_use]
pub fn section(row: RowId) -> Option<&'static str> {
    Some(match row {
        RowId::Revs => "This car",
        RowId::LimiterStyle => "Every car",
        RowId::ColourMode => "Palette",
        RowId::GlassRefraction => "Material",
        RowId::Font => "Type",
        RowId::FovCockpit => "Field of view",
        RowId::SeatHeight => "Driving position",
        RowId::BlockerStyle => "Factory dash blocker",
        RowId::OsdButton => "OSD",
        RowId::Stats => "Overlay",
        RowId::FaceButtons => "Gearbox",
        RowId::SpeedUnit => "Units",
        _ => return None,
    })
}

/// Writes the section heading `row` starts into `out` (empty when it starts none): "This car ·
/// 2023 Porsche 911 GT3 RS" for the current car's rows, "This car · none yet" before a car.
pub fn section_text(row: RowId, edit: &EditState, out: &mut Line) {
    out.clear();
    let Some(sec) = section(row) else {
        return;
    };
    let _ = out.write_str(sec);
    if row == RowId::Revs {
        let _ = match edit.revs.car() {
            Some(c) => write!(out, " \u{b7} {}", c.name.as_str()),
            None => out.write_str(" \u{b7} none yet"),
        };
    }
}

/// True for the current car's revs rows (the live view's echo shows the car's rev map).
#[must_use]
pub fn is_revs_row(row: RowId) -> bool {
    matches!(
        row,
        RowId::Revs | RowId::Redline | RowId::CarShift | RowId::ShiftLights | RowId::Relearn
    )
}

/// True for rows that change the game's camera files.
#[must_use]
pub fn is_camera_row(row: RowId) -> bool {
    matches!(
        row,
        RowId::FovCockpit | RowId::FovHood | RowId::FovChase | RowId::SeatHeight | RowId::WheelOffset
    )
}

/// Shown under a row whose value the current car's profile overrides.
pub const PROFILE_OVERRIDE_NOTE: &str = "This car's profile overrides this setting";

/// A one-line explanation shown under the focused row.
#[must_use]
pub fn help(row: RowId, edit: &EditState) -> Option<&'static str> {
    // The face buttons' row says what each button does on its own second line, and no car
    // profile overrides it.
    if row == RowId::FaceButtons {
        return None;
    }
    if edit.profile_override {
        return Some(PROFILE_OVERRIDE_NOTE);
    }
    if is_camera_row(row) {
        return Some(edit.camera.notice());
    }
    Some(match row {
        RowId::EditView => "The live view follows the view you edit",
        RowId::Category => "Left and right pick a category",
        RowId::Cluster => "Left and right browse every cluster",
        RowId::Housing => "Off: the cluster floats on black",
        RowId::Charm => "A pendant that swings with the car, for this cluster",
        RowId::CharmStyle => "Left and right pick this cluster's charm",
        RowId::CharmSwing => "One choice for every charm; Still parks it",
        RowId::Weather => "Auto follows the game; one choice for all clusters",
        RowId::ShiftPoint => "Auto: each car's own \u{b7} or a % of redline",
        RowId::FactorySwatches => "From the car's brand colours",
        RowId::Reroll if edit.palette_before.is_some() => "New palette \u{b7} Left brings the last one back",
        RowId::Reroll => "Right rolls a new palette and keeps it",
        RowId::PaletteLock => "Off: a new palette for every car",
        RowId::GlassRefraction => "Lets the game show through glass clusters",
        RowId::LogoZone => "The car's brand, your name, both, or TJX's own logo",
        RowId::CustomName => "Right opens the keyboard",
        RowId::CameraPatch => "Writes FOV and seat to the game's camera files",
        RowId::ClusterHeight => "Applies now, to the view you edit",
        RowId::ClusterScale => "Applies now",
        RowId::OsdButton => "Right, then hold the new button for 1 second",
        RowId::HoldTime => "How long to hold the OSD button to open the menu",
        RowId::AutoPause => "Sends Esc when the OSD opens mid-race",
        _ => return None,
    })
}

/// The dash in the live view: the car's own from its profile, or the one of the view's row.
pub fn shown_dash(ctx: Ctx<'_>) -> ClusterTheme {
    ctx.edit
        .live_dash
        .unwrap_or_else(|| theme_for_view(ctx.cfg, ctx.edit.view))
}

/// What the Limiter light row's help line says of a dash with a light that flashes on the limiter
/// (`CatalogEntry::limiter_light`), or without one: it has to be true on the dash on screen.
#[must_use]
pub fn limiter_help(flashes: bool, style: LimiterStyle) -> &'static str {
    match style {
        _ if !flashes => "For your other clusters; this one stays lit on the limiter",
        LimiterStyle::Strobe => "Flashes ten times a second on the limiter",
        LimiterStyle::Breath => "Swells twice a second on the limiter, never dark",
        LimiterStyle::Steady => "Stays fully lit on the limiter; nothing flashes",
    }
}

/// Writes the help line under the focused `row` into `out`; false when it has none. The
/// current car's rows say where their values come from and how to change them.
pub fn help_line(row: RowId, ctx: Ctx<'_>, out: &mut Line) -> bool {
    out.clear();
    if row == RowId::BlockerStyle && !ctx.edit.profile_override {
        let says = match ctx.cfg.oem_dash_style {
            // Only the cockpit has a cover.
            ScrimStyle::ClusterOwn if ctx.edit.view != View::Cockpit => {
                out.write_str("In the cockpit each cluster brings its own")
            }
            ScrimStyle::ClusterOwn => {
                write!(
                    out,
                    "This cluster's own: {}",
                    binnacle::own_cover(shown_dash(ctx), ctx.cfg).label()
                )
            }
            _ => out.write_str("One choice for all clusters"),
        };
        return says.is_ok();
    }
    if row == RowId::LimiterStyle && !ctx.edit.profile_override {
        // What the chosen light does on the dash in the live view, which is on its limiter now.
        let flashes = catalog::entry(shown_dash(ctx)).is_none_or(|d| d.limiter_light);
        return out.write_str(limiter_help(flashes, ctx.cfg.limiter_style)).is_ok();
    }
    if row == RowId::FaceLight && !ctx.edit.profile_override {
        let light = match ctx.cfg.face_light {
            FaceLight::Real => "Dial and metal as bright as on the real car",
            FaceLight::Dim => "Dial and metal half as bright; live figures stay bright",
            FaceLight::Dark => "Dial and metal low for the night; live figures stay bright",
        };
        return out.write_str(light).is_ok();
    }
    if row == RowId::LearnGauges {
        return out.write_str(ctx.fit.learn_status().help()).is_ok();
    }
    if let (RowId::Scrim(i), false) = (row, ctx.edit.profile_override) {
        let slider = ctx.fit.scrim_rows().get(usize::from(i));
        let says = slider.and_then(|slider| (slider.help)(ctx.cfg));
        return says.is_some_and(|h| out.write_str(h).is_ok());
    }
    if !is_revs_row(row) {
        return help(row, ctx.edit).is_some_and(|h| out.write_str(h).is_ok());
    }
    let Some(car) = ctx.edit.revs.car() else {
        return row == RowId::Revs && out.write_str("Drive a car and its revs show here").is_ok();
    };
    let manual = car.mode == RevsMode::Manual;
    let _ = match row {
        // An EV has one gear: no shift cue, whatever is set (RL17); the limiter still shows.
        RowId::CarShift | RowId::ShiftLights if car.ev => {
            out.write_str("One gear: no shift lights; the limiter still shows")
        }
        RowId::CarShift if !car.shift_lights => {
            out.write_str("Shift lights are off on this car \u{b7} turn them on to set it")
        }
        RowId::Revs if manual => out.write_str("Your numbers for this car \u{b7} Auto learns them"),
        RowId::Revs => match car.learned_redline_rpm {
            Some(r) => {
                let _ = out.write_str("Learned on this car: redline ");
                revs::write_rpm(r, out);
                out.write_str(" rpm")
            }
            None => out.write_str("Learning: full throttle to the redline in two gears"),
        },
        RowId::Redline if manual => {
            let _ = out.write_str("Where the limiter light starts");
            match car.learned_redline_rpm {
                Some(r) => {
                    let _ = out.write_str(" \u{b7} learned ");
                    revs::write_rpm(r, out);
                    Ok(())
                }
                None => {
                    let _ = out.write_str(" \u{b7} game ");
                    revs::write_rpm(car.game_redline_rpm, out);
                    Ok(())
                }
            }
        }
        RowId::CarShift if manual => {
            let _ = out.write_str("Where the shift lights reach the last stage");
            if let Some(s) = car.learned_shift_rpm {
                let _ = out.write_str(" \u{b7} learned ");
                revs::write_rpm(s, out);
            }
            Ok(())
        }
        RowId::Redline => out.write_str(match car.redline_from {
            // The tag already says Learned (board OSD revs round 1c).
            revs::RedlineFrom::Learned => "Set Revs to Manual to change it",
            _ => "The game's figure until learned \u{b7} Manual changes it",
        }),
        RowId::CarShift => out.write_str(match car.shift_from {
            revs::ShiftFrom::Learned => "Set Revs to Manual to change it",
            revs::ShiftFrom::EveryCar => "The Every car shift point \u{b7} Manual changes it",
            _ => "Default: 97% of the redline until this car is learned",
        }),
        RowId::ShiftLights => out.write_str("Off: no shift lights on this car; the limiter still shows"),
        RowId::Relearn if car.forgotten => out.write_str("Left brings this car's revs back"),
        RowId::Relearn => out.write_str("Right forgets this car's revs; it learns them again"),
        _ => Ok(()),
    };
    !out.as_str().is_empty()
}

/// The source tag shown left of a value (the current car's Redline and Shift point).
#[must_use]
pub fn tag(row: RowId, ctx: Ctx<'_>) -> Option<&'static str> {
    let car = ctx.edit.revs.car()?;
    match row {
        RowId::Redline => Some(car.redline_from.tag()),
        RowId::CarShift if !car.no_shift_cue() => Some(car.shift_from.tag()),
        _ => None,
    }
}

// ----- clusters per view ---------------------------------------------------------------------

/// The theme `cfg` selects for `view`: `CockpitHudStyle`, `BonnetHudStyle`, or for the chase
/// cameras `ChaseHudStyle` when set, else the cockpit cluster ([`AppConfig::theme`]).
#[must_use]
pub fn theme_for_view(cfg: &AppConfig, view: View) -> ClusterTheme {
    cfg.theme(view.fit_view())
}

/// Writes `theme` as the cluster for `view`.
pub fn set_theme_for_view(cfg: &mut AppConfig, view: View, theme: ClusterTheme) {
    cfg.set_theme(view.fit_view(), theme);
}

/// The theme `steps` along the shipped dashes ([`fh6_clusters::catalog::shipped`], in carousel
/// order), wrapping: the carousel offers only dashes that have merged (TJX, 2026-12-09). A saved
/// dash that has not shipped stays where it is at 0 steps, and a step from it lands on the
/// first (or, backwards, the last) shipped dash. With nothing shipped the theme stays. The
/// Cluster card's side cards are the dashes one step either way.
#[must_use]
pub fn theme_step(theme: ClusterTheme, steps: i32) -> ClusterTheme {
    let shipped = catalog::shipped();
    let n = shipped.len() as i32;
    if n == 0 {
        return theme;
    }
    let at = match shipped.iter().position(|e| e.theme == theme) {
        Some(i) => i as i32 + steps,
        None if steps == 0 => return theme,
        None if steps > 0 => steps - 1,
        None => n + steps,
    };
    shipped[at.rem_euclid(n) as usize].theme
}

/// The category `theme` is listed in (every catalog dash has one).
#[must_use]
pub fn theme_category(theme: ClusterTheme) -> Option<Category> {
    catalog::entry(theme).map(|e| e.category)
}

/// The first shipped dash of `category` (by shelf), if one has shipped.
#[must_use]
pub fn first_shipped_in(category: Category) -> Option<ClusterTheme> {
    catalog::shipped()
        .iter()
        .find(|e| e.category == category)
        .map(|e| e.theme)
}

/// The dash the Category row selects `steps` categories along from `theme`'s: each step moves to
/// the next category (in [`CAROUSEL_CATEGORIES`] order, wrapping) that has a shipped dash, and
/// lands on that category's first shipped dash. A saved dash that has not shipped steps from
/// its own category the same way. With nothing shipped, or at 0 steps, the theme stays.
#[must_use]
pub fn category_step(theme: ClusterTheme, steps: i32) -> ClusterTheme {
    let Some(start) = theme_category(theme) else {
        return theme;
    };
    let Some(mut at) = CAROUSEL_CATEGORIES.iter().position(|c| *c == start) else {
        return theme;
    };
    if steps == 0 {
        return theme;
    }
    let n = CAROUSEL_CATEGORIES.len() as i32;
    let dir = steps.signum();
    for _ in 0..steps.unsigned_abs() {
        let next = (1..=n)
            .map(|k| (at as i32 + dir * k).rem_euclid(n) as usize)
            .find(|i| first_shipped_in(CAROUSEL_CATEGORIES[*i]).is_some());
        let Some(next) = next else {
            return theme;
        };
        at = next;
    }
    first_shipped_in(CAROUSEL_CATEGORIES[at]).unwrap_or(theme)
}

/// Where `theme` sits in its category: its place (1-based) among the category's shipped dashes,
/// if it has shipped, and how many of the category's dashes have.
#[must_use]
pub fn category_place(theme: ClusterTheme) -> (Option<usize>, usize) {
    let Some(category) = theme_category(theme) else {
        return (None, 0);
    };
    let mut place = None;
    let mut n = 0;
    for e in catalog::shipped().iter().filter(|e| e.category == category) {
        n += 1;
        if e.theme == theme {
            place = Some(n);
        }
    }
    (place, n)
}

/// Writes `theme`'s place in its category into `out` (appended): "2 of 3", or "– of 3" for a dash
/// that has not shipped.
pub fn write_place(theme: ClusterTheme, out: &mut Line) {
    let _ = match category_place(theme) {
        (Some(i), n) => write!(out, "{i} of {n}"),
        (None, n) => write!(out, "\u{2013} of {n}"),
    };
}

/// The display name of a cluster: its catalog row's (`fh6_clusters::catalog`, the only copy).
#[must_use]
pub fn theme_label(theme: ClusterTheme) -> &'static str {
    fh6_clusters::catalog::display_name(theme)
}

/// The label of a view.
#[must_use]
pub fn view_label(view: View) -> &'static str {
    match view {
        View::Cockpit => "Cockpit",
        View::Hood => "Hood",
        View::Chase => "Chase",
    }
}

fn view_step(view: View, d: i32) -> View {
    const ALL: [View; 3] = [View::Cockpit, View::Hood, View::Chase];
    let i = ALL.iter().position(|v| *v == view).unwrap_or(0) as i32;
    ALL[(i + d).rem_euclid(3) as usize]
}

// ----- values ----------------------------------------------------------------------------------

/// The numeric value of a slider row.
#[must_use]
pub fn slider_value(row: RowId, ctx: Ctx<'_>) -> f32 {
    let cfg = ctx.cfg;
    let hsv = ctx.edit.hsv[ctx.edit.target_index()];
    match row {
        RowId::ShiftPoint => cfg.shift_point_pct.map_or(SHIFT_AUTO, |p| p * 100.0),
        RowId::Redline => ctx.edit.revs.car().map_or(0.0, |c| c.redline_rpm),
        RowId::CarShift => ctx.edit.revs.car().map_or(0.0, |c| c.shift_rpm),
        RowId::Hue => hsv.h,
        RowId::Saturation => hsv.s * 100.0,
        RowId::Brightness => hsv.v * 100.0,
        RowId::FovCockpit => cfg.wheel_less_cockpit_fov,
        RowId::FovHood => cfg.bonnet_fov,
        RowId::FovChase => cfg.chase_near_fov,
        RowId::SeatHeight => cfg.driver_seat_height_m * 1000.0,
        RowId::WheelOffset => cfg.steering_wheel_offset_y_m * 1000.0,
        RowId::ClusterHeight => match ctx.edit.view {
            View::Cockpit => cfg.cockpit_height_offset_px,
            View::Hood => cfg.bonnet_height_offset_px,
            View::Chase => cfg.chase_height_offset_px,
        },
        RowId::ClusterScale => cfg.cluster_scale * 100.0,
        RowId::HoldTime => cfg.osd_hold_ms as f32,
        RowId::Scrim(i) => ctx.fit.scrim_rows().get(usize::from(i)).map_or(0.0, |f| (f.get)(cfg)),
        _ => 0.0,
    }
}

/// The values a slider row starts from in a fresh config, where its track marks the default
/// (the menu has no reset button: A, B, X and Y stay with the gearbox).
fn defaults() -> &'static AppConfig {
    static DEFAULTS: std::sync::OnceLock<AppConfig> = std::sync::OnceLock::new();
    DEFAULTS.get_or_init(AppConfig::default)
}

/// Where a slider's track marks its default and a held one rests: the fresh config's value, or for
/// the current car's Redline and Shift point what Auto would use (learned, else the game's
/// figure); none for the colour rows.
#[must_use]
pub fn slider_default(row: RowId, ctx: Ctx<'_>) -> Option<f32> {
    match (row, ctx.edit.revs.car()) {
        // Auto is the Every car shift point's default, and it is no place on the scale.
        (RowId::Hue | RowId::Saturation | RowId::Brightness | RowId::ShiftPoint, _) => None,
        (RowId::Redline, Some(c)) => Some(c.learned_redline_rpm.unwrap_or(c.game_redline_rpm)),
        (RowId::CarShift, Some(c)) => Some(c.learned_shift_rpm.unwrap_or(c.redline_rpm * revs::DEFAULT_SHIFT_SHARE)),
        _ => Some(slider_value(row, Ctx { cfg: defaults(), ..ctx })),
    }
}

/// Writes the value of a slider row (already snapped).
fn set_slider(row: RowId, v: f32, cfg: &mut AppConfig, edit: &mut EditState, fit: &dyn CockpitFit) {
    let ti = edit.target_index();
    match row {
        RowId::ShiftPoint => {
            cfg.shift_point_pct = (v >= SHIFT_AUTO + 0.5).then(|| (v / 100.0 * 1000.0).round() / 1000.0);
        }
        RowId::Hue | RowId::Saturation | RowId::Brightness => {
            let hsv = &mut edit.hsv[ti];
            match row {
                RowId::Hue => hsv.h = v,
                RowId::Saturation => hsv.s = v / 100.0,
                _ => hsv.v = v / 100.0,
            }
            *hex_field_mut(cfg, edit.colour_target) = hsv.to_hex();
        }
        RowId::FovCockpit => {
            cfg.standard_cockpit_fov = v;
            cfg.wheel_less_cockpit_fov = v;
        }
        RowId::FovHood => cfg.bonnet_fov = v,
        RowId::FovChase => {
            let delta = cfg.chase_far_fov - cfg.chase_near_fov;
            cfg.chase_near_fov = v;
            // The patcher clamps every FOV to 40–110 when it writes the camera file.
            cfg.chase_far_fov = (v + delta).clamp(40.0, 110.0);
        }
        RowId::SeatHeight => cfg.driver_seat_height_m = v / 1000.0,
        RowId::WheelOffset => cfg.steering_wheel_offset_y_m = v / 1000.0,
        RowId::ClusterHeight => {
            let v = v.round();
            match edit.view {
                View::Cockpit => cfg.cockpit_height_offset_px = v,
                View::Hood => cfg.bonnet_height_offset_px = v,
                View::Chase => cfg.chase_height_offset_px = v,
            }
        }
        RowId::ClusterScale => cfg.cluster_scale = (v / 100.0 * 100.0).round() / 100.0,
        RowId::HoldTime => cfg.osd_hold_ms = (v.round() as u32).clamp(200, 1000),
        RowId::Scrim(i) => {
            if let Some(f) = fit.scrim_rows().get(usize::from(i)) {
                (f.set)(cfg, v);
            }
        }
        _ => {}
    }
}

/// Formats `row`'s value into `out`.
pub fn format_value(row: RowId, ctx: Ctx<'_>, out: &mut Line) {
    out.clear();
    let cfg = ctx.cfg;
    let edit = ctx.edit;
    if row == RowId::ShiftPoint && cfg.shift_point_pct.is_none() {
        let _ = out.write_str("Auto");
        return;
    }
    if is_revs_row(row) {
        revs_value(row, edit, out, true);
        return;
    }
    let _ = match kind(row, ctx) {
        RowKind::Slider(spec) => {
            let v = slider_value(row, ctx);
            let signed = matches!(row, RowId::SeatHeight | RowId::WheelOffset | RowId::ClusterHeight) && v > 0.0;
            write!(
                out,
                "{}{:.*}{}",
                if signed { "+" } else { "" },
                usize::from(spec.decimals),
                v,
                spec.unit
            )
        }
        RowKind::Toggle => out.write_str(if toggle_on(row, ctx) { "On" } else { "Off" }),
        _ => match row {
            RowId::EditView => out.write_str(view_label(edit.view)),
            RowId::Weather => out.write_str(cfg.weather().name()),
            RowId::BlockerStyle => out.write_str(cfg.oem_dash_style.label()),
            RowId::FaceLight => out.write_str(cfg.face_light.name()),
            RowId::CharmStyle => {
                let theme = theme_for_view(cfg, edit.view);
                let charm = charm_offer(cfg, edit).and_then(|(_, f)| charm::chosen(cfg, theme, f));
                out.write_str(charm.map_or("None", CharmId::label))
            }
            RowId::CharmSwing => out.write_str(cfg.charm_swing().name()),
            RowId::Category => {
                out.write_str(theme_category(theme_for_view(cfg, edit.view)).map_or("", Category::label))
            }
            RowId::Cluster => {
                // The unfocused row's one line; the focused row draws its card instead.
                let theme = theme_for_view(cfg, edit.view);
                let r = write!(out, "{} \u{b7} ", theme_label(theme));
                write_place(theme, out);
                r
            }
            RowId::SpeedUnit => out.write_str(match cfg.speed_unit {
                SpeedUnit::Mph => "mph",
                SpeedUnit::Kmh => "km/h",
            }),
            RowId::PowerUnit => out.write_str(match cfg.power_unit {
                PowerUnit::Hp => "hp",
                PowerUnit::Kw => "kW",
            }),
            // The set (board OSD revs round 1d, Lead · Design C1): 10 Hz strobe (RL13) or the 2 Hz
            // breath (RL14); never off. The host carries Steady too (`LimiterStyle`), and a file
            // that holds it shows it; the row offers it once its board passes (orch-osd).
            RowId::LimiterStyle => out.write_str(cfg.limiter_style.label()),
            RowId::ColourMode => out.write_str(ColourMode::of(cfg).label()),
            RowId::ColourRole => out.write_str(edit.colour_target.label()),
            RowId::Preset => out.write_str(PRESETS[edit.preset % PRESETS.len()].name),
            RowId::Font => out.write_str(cfg.cluster_font.as_deref().unwrap_or("Pack default")),
            RowId::LogoZone => out.write_str(logo_zone_label(cfg.logo_zone)),
            RowId::CustomName => {
                let n = cfg.custom_driver_name.trim();
                out.write_str(if n.is_empty() { "None" } else { n })
            }
            RowId::Reroll => out.write_str("Roll"),
            RowId::Resync => out.write_str("Run"),
            RowId::LearnGauges => out.write_str(ctx.fit.learn_status().value()),
            RowId::OsdButton => {
                crate::remap::mask_label(cfg.osd_toggle_mask, out);
                Ok(())
            }
            RowId::FactorySwatches => out.write_str("Auto"),
            RowId::FaceButtons => out.write_str("Never used by the overlay"),
            _ => Ok(()),
        },
    };
}

/// A share of the redline as a percentage, with one decimal when it is not whole ("96.7%",
/// "97%"): 8,700 and 8,750 rpm on a 9,000 redline must not both read 97% (board OSD revs 1c).
pub fn write_share(share: f32, out: &mut Line) {
    let tenths = (share * 1000.0).round();
    let _ = if tenths % 10.0 == 0.0 {
        write!(out, "{:.0}%", tenths / 10.0)
    } else {
        write!(out, "{:.1}%", tenths / 10.0)
    };
}

/// Writes the current car's revs row value into `out`: "Auto", "9,000 rpm", "8,900 rpm · 98.9% of
/// redline" (`share` false drops the share, for the echo), "On", "Forgotten" while Left can still
/// bring the car's revs back, or "No car" before a car.
pub fn revs_value(row: RowId, edit: &EditState, out: &mut Line, share: bool) {
    out.clear();
    let car = edit.revs.car();
    let _ = match (row, car) {
        (RowId::Revs, Some(c)) => out.write_str(c.mode.label()),
        (RowId::Revs, None) => out.write_str(RevsMode::Auto.label()),
        (RowId::Redline, Some(c)) => {
            revs::write_rpm(c.redline_rpm, out);
            out.write_str(" rpm")
        }
        // The echo drops the "(EV)": the help line under the row says why.
        (RowId::CarShift, Some(c)) if c.ev => out.write_str(if share { "No shift cue (EV)" } else { "No shift cue" }),
        (RowId::CarShift, Some(c)) if !c.shift_lights => out.write_str("No shift cue"),
        (RowId::ShiftLights, Some(c)) if c.ev => out.write_str("Off (EV)"),
        (RowId::CarShift, Some(c)) => {
            revs::write_rpm(c.shift_rpm, out);
            let _ = out.write_str(" rpm");
            if share {
                let _ = out.write_str(" \u{b7} ");
                write_share(c.shift_share(), out);
                let _ = out.write_str(" of redline");
            }
            Ok(())
        }
        (RowId::ShiftLights, Some(c)) => out.write_str(if c.shift_lights { "On" } else { "Off" }),
        (RowId::Relearn, Some(c)) if c.forgotten => out.write_str("Forgotten"),
        (RowId::ShiftLights, None) => out.write_str("No car"),
        // Words, not a dash: a thin "–" in the quiet ink blurs away at the glance gate (3.5:1).
        (RowId::Redline | RowId::CarShift, None) => out.write_str("No car"),
        _ => Ok(()),
    };
}

/// The on/off state of a toggle row, the current car's shift lights included.
#[must_use]
pub fn toggle_on(row: RowId, ctx: Ctx<'_>) -> bool {
    match row {
        RowId::ShiftLights => ctx.edit.revs.car().is_none_or(|c| c.shift_lights),
        _ => toggle_value(row, ctx.cfg, ctx.edit.view),
    }
}

/// The label of a logo zone option (the Logo shows row).
#[must_use]
pub fn logo_zone_label(zone: LogoZone) -> &'static str {
    match zone {
        LogoZone::Brand => "Brand",
        LogoZone::Name => "Name",
        LogoZone::Both => "Brand + name",
        LogoZone::Tjx => "TJX logo",
    }
}

/// The on/off state of a toggle row; `view` is the view the Cluster rows edit.
#[must_use]
pub fn toggle_value(row: RowId, cfg: &AppConfig, view: View) -> bool {
    match row {
        RowId::Housing => fh6_clusters::housing::shown(cfg, theme_for_view(cfg, view)),
        RowId::Charm => cfg.charm(theme_for_view(cfg, view)),
        RowId::PaletteLock => cfg.palette_seed.is_some(),
        RowId::GlassRefraction => cfg.glass_refraction,
        RowId::ShowLogo => cfg.show_logo,
        RowId::CameraPatch => cfg.camera_patch_auto,
        RowId::AutoPause => cfg.osd_auto_pause_game,
        RowId::Stats => cfg.show_stats,
        _ => false,
    }
}

// ----- adjusting --------------------------------------------------------------------------------

/// What an adjustment did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Effect {
    /// The config changed (save it, rebuild what depends on it).
    pub changed: bool,
    /// A camera value changed (the backend was told).
    pub camera: bool,
    /// Open the keyboard.
    pub keyboard: bool,
    /// Start the remapper.
    pub remap: bool,
    /// The tab's row list may have changed.
    pub rows: bool,
    /// The current car's revs changed (the backend saves them).
    pub revs: bool,
}

impl Effect {
    const CHANGED: Effect = Effect {
        changed: true,
        camera: false,
        keyboard: false,
        remap: false,
        rows: false,
        revs: false,
    };
}

fn new_seed(old: u64) -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    // splitmix64
    let mut z = old ^ nanos.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) & 0x001F_FFFF_FFFF_FFFF
}

/// Adjusts `row` by `dir` (−1 left, +1 right) times `mult` steps (sliders only), with no
/// car-aware revs backend (the current car's rows do nothing).
pub fn adjust(
    row: RowId,
    dir: i32,
    mult: i32,
    cfg: &mut AppConfig,
    edit: &mut EditState,
    fit: &mut dyn CockpitFit,
) -> Effect {
    adjust_with(row, dir, mult, cfg, edit, fit, &mut revs::NoRevs)
}

/// Adjusts `row` by `dir` (−1 left, +1 right) times `mult` steps (sliders only). The current
/// car's rows go to `revs`, and `edit.revs` is read back from it at once.
pub fn adjust_with(
    row: RowId,
    dir: i32,
    mult: i32,
    cfg: &mut AppConfig,
    edit: &mut EditState,
    fit: &mut dyn CockpitFit,
    revs: &mut dyn RevsBackend,
) -> Effect {
    if dir == 0 {
        return Effect::default();
    }
    let d = dir.signum();
    if is_revs_row(row) {
        return adjust_revs(row, d, mult, Ctx { cfg, edit, fit }, revs).map_or(Effect::default(), |e| {
            edit.revs = revs.view();
            e
        });
    }
    match kind(row, Ctx { cfg, edit, fit }) {
        RowKind::Slider(spec) => {
            let before = slider_value(row, Ctx { cfg, edit, fit });
            let after = spec.snap(before + spec.step * (d * mult.max(1)) as f32);
            if (after - before).abs() < 1e-4 {
                return Effect::default();
            }
            set_slider(row, after, cfg, edit, fit);
            let mut e = Effect::CHANGED;
            if is_camera_row(row) {
                edit.camera = fit.camera_changed(cfg);
                e.camera = true;
            }
            e
        }
        RowKind::Toggle => {
            let on = !toggle_value(row, cfg, edit.view);
            match row {
                RowId::Housing => fh6_clusters::housing::set(cfg, theme_for_view(cfg, edit.view), on),
                RowId::Charm => cfg.set_charm(theme_for_view(cfg, edit.view), on),
                RowId::PaletteLock => {
                    cfg.palette_seed = on.then(|| new_seed(0));
                    // A palette of its own: there is no last one to go back to.
                    edit.palette_before = None;
                }
                RowId::GlassRefraction => cfg.glass_refraction = on,
                RowId::ShowLogo => cfg.show_logo = on,
                RowId::CameraPatch => {
                    cfg.camera_patch_auto = on;
                    // The camera rows' notice follows the patch state.
                    edit.camera = fit.camera_changed(cfg);
                }
                RowId::AutoPause => cfg.osd_auto_pause_game = on,
                RowId::Stats => cfg.show_stats = on,
                _ => return Effect::default(),
            }
            Effect {
                // The Logo shows row comes and goes with the logo, the charm's style and swing
                // rows with the charm.
                rows: matches!(row, RowId::ShowLogo | RowId::Charm),
                ..Effect::CHANGED
            }
        }
        RowKind::Action => match row {
            RowId::Reroll if d < 0 => match edit.palette_before.take() {
                Some(seed) => {
                    cfg.palette_seed = seed;
                    Effect::CHANGED
                }
                None => Effect::default(),
            },
            _ if d < 0 => Effect::default(),
            RowId::CustomName => Effect {
                keyboard: true,
                ..Effect::default()
            },
            RowId::OsdButton => Effect {
                remap: true,
                ..Effect::default()
            },
            RowId::Reroll => {
                edit.palette_before = Some(cfg.palette_seed);
                cfg.palette_seed = Some(new_seed(cfg.palette_seed.unwrap_or(1)));
                Effect::CHANGED
            }
            RowId::Resync => {
                fit.resync(cfg);
                Effect::default()
            }
            RowId::LearnGauges => {
                fit.learn_gauges(cfg);
                Effect::default()
            }
            _ => Effect::default(),
        },
        RowKind::Choice | RowKind::Carousel => adjust_choice(row, d, cfg, edit),
        RowKind::Info => Effect::default(),
    }
}

/// The current car's rows: what `row` asks `revs` to change, and the effect. `None` when
/// nothing changes (Auto's information rows, a slider at its end, no car).
fn adjust_revs(row: RowId, d: i32, mult: i32, ctx: Ctx<'_>, revs: &mut dyn RevsBackend) -> Option<Effect> {
    let car = ctx.edit.revs.car()?;
    let edit = match (row, kind(row, ctx)) {
        (RowId::Revs, _) => RevsEdit::Mode(match car.mode {
            RevsMode::Auto => RevsMode::Manual,
            RevsMode::Manual => RevsMode::Auto,
        }),
        (RowId::Redline | RowId::CarShift, RowKind::Slider(spec)) => {
            let before = slider_value(row, ctx);
            let after = spec.snap(before + spec.step * (d * mult.max(1)) as f32);
            if (after - before).abs() < 0.5 {
                return None;
            }
            if row == RowId::Redline {
                RevsEdit::Redline(after)
            } else {
                RevsEdit::Shift(after)
            }
        }
        (RowId::ShiftLights, _) => RevsEdit::ShiftLights(!car.shift_lights),
        (RowId::Relearn, _) if d > 0 && !car.forgotten => RevsEdit::Relearn,
        (RowId::Relearn, _) if d < 0 && car.forgotten => RevsEdit::BringBack,
        _ => return None,
    };
    revs.apply(edit);
    // Auto and Manual swap information rows for sliders, and Relearn comes and goes.
    Some(Effect {
        rows: matches!(edit, RevsEdit::Mode(_) | RevsEdit::Relearn | RevsEdit::BringBack),
        revs: true,
        ..Effect::default()
    })
}

fn adjust_choice(row: RowId, d: i32, cfg: &mut AppConfig, edit: &mut EditState) -> Effect {
    match row {
        RowId::EditView => {
            edit.view = view_step(edit.view, d);
            // Not a config change, but the live view follows it.
            Effect {
                rows: true,
                ..Effect::default()
            }
        }
        RowId::Category => {
            let next = category_step(theme_for_view(cfg, edit.view), d);
            select_theme(cfg, edit, next)
        }
        RowId::Cluster => {
            let next = theme_step(theme_for_view(cfg, edit.view), d);
            select_theme(cfg, edit, next)
        }
        RowId::BlockerStyle => {
            cfg.oem_dash_style = cfg.oem_dash_style.step(d);
            // Each cover shows the sliders that act on it.
            Effect {
                rows: true,
                ..Effect::CHANGED
            }
        }
        RowId::Weather => {
            cfg.weather = cfg.weather().step(d);
            Effect::CHANGED
        }
        RowId::FaceLight => {
            cfg.face_light = cfg.face_light.step(d);
            Effect::CHANGED
        }
        RowId::CharmStyle => {
            let theme = theme_for_view(cfg, edit.view);
            let Some((_, fit)) = charm_offer(cfg, edit) else {
                return Effect::default();
            };
            let next = charm::chosen(cfg, theme, fit).and_then(|c| charm::step_charm(fit.charms, c, d));
            match next {
                Some(c) if cfg.charm_style(theme) != Some(c) => {
                    cfg.set_charm_style(theme, c);
                    Effect::CHANGED
                }
                _ => Effect::default(),
            }
        }
        RowId::CharmSwing => {
            cfg.charm_swing = cfg.charm_swing().step(d);
            Effect::CHANGED
        }
        RowId::SpeedUnit => {
            cfg.speed_unit = match cfg.speed_unit {
                SpeedUnit::Mph => SpeedUnit::Kmh,
                SpeedUnit::Kmh => SpeedUnit::Mph,
            };
            Effect::CHANGED
        }
        RowId::PowerUnit => {
            cfg.power_unit = match cfg.power_unit {
                PowerUnit::Hp => PowerUnit::Kw,
                PowerUnit::Kw => PowerUnit::Hp,
            };
            Effect::CHANGED
        }
        RowId::LimiterStyle => {
            // The two the row offers today: the strobe and the breath (Steady steps to the strobe).
            cfg.limiter_style = match cfg.limiter_style {
                LimiterStyle::Strobe => LimiterStyle::Breath,
                LimiterStyle::Breath | LimiterStyle::Steady => LimiterStyle::Strobe,
            };
            Effect::CHANGED
        }
        RowId::LogoZone => {
            cfg.logo_zone = cfg.logo_zone.step(d);
            Effect::CHANGED
        }
        RowId::ColourMode => {
            let next = ColourMode::of(cfg).step(d);
            cfg.color_mode = next.value();
            if next == ColourMode::Custom {
                // Make the four hex values coherent with what the editor shows.
                for (i, t) in ColourTarget::ALL.into_iter().enumerate() {
                    *hex_field_mut(cfg, t) = edit.hsv[i].to_hex();
                }
            }
            Effect {
                changed: true,
                rows: true,
                ..Effect::default()
            }
        }
        RowId::ColourRole => {
            edit.colour_target = edit.colour_target.step(d);
            Effect::default()
        }
        RowId::Preset => {
            edit.preset = (edit.preset as i32 + d).rem_euclid(PRESETS.len() as i32) as usize;
            let preset = PRESETS[edit.preset];
            for (i, t) in ColourTarget::ALL.into_iter().enumerate() {
                *hex_field_mut(cfg, t) = preset.hex[i].to_string();
                if let Some(hsv) = Hsv::from_hex(preset.hex[i]) {
                    edit.hsv[i] = hsv;
                }
            }
            Effect::CHANGED
        }
        RowId::Font => {
            let n = edit.fonts.len() as i32 + 1;
            let cur = cfg
                .cluster_font
                .as_deref()
                .and_then(|f| edit.fonts.iter().position(|x| x.eq_ignore_ascii_case(f)))
                .map_or(0, |i| i as i32 + 1);
            let next = (cur + d).rem_euclid(n);
            if next == 0 {
                cfg.cluster_font = None;
            } else if let Some(name) = edit.fonts.get((next - 1) as usize) {
                cfg.cluster_font = Some(name.clone());
            }
            Effect::CHANGED
        }
        _ => Effect::default(),
    }
}

/// Makes `next` the edited view's dash (the Category and Cluster rows).
fn select_theme(cfg: &mut AppConfig, edit: &EditState, next: ClusterTheme) -> Effect {
    let before = theme_for_view(cfg, edit.view);
    let offered_before = charm_offer(cfg, edit).is_some();
    let charm_before = offered_before && cfg.charm(before);
    set_theme_for_view(cfg, edit.view, next);
    let offered_next = charm_offer(cfg, edit).is_some();
    let charm_next = offered_next && cfg.charm(next);
    Effect {
        changed: true,
        // The Housing, Charm, Weather and Face light rows come and go with the dash.
        rows: fh6_clusters::housing::has_housing(before) != fh6_clusters::housing::has_housing(next)
            || fh6_clusters::weather::supported(before) != fh6_clusters::weather::supported(next)
            || fh6_clusters::common::face_light::supported(before) != fh6_clusters::common::face_light::supported(next)
            || offered_before != offered_next
            || charm_before != charm_next,
        ..Effect::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::{ConfigOnlyFit, EveryRowFit};
    use fh6_core::WeatherMode;

    fn ctx<'a>(cfg: &'a AppConfig, edit: &'a EditState) -> Ctx<'a> {
        Ctx {
            cfg,
            edit,
            fit: &ConfigOnlyFit,
        }
    }

    #[test]
    fn every_tab_has_rows_and_labels() {
        let cfg = AppConfig::default();
        let edit = EditState::default();
        for tab in Tab::ALL {
            let r = rows(tab, ctx(&cfg, &edit));
            assert!(!r.is_empty(), "{tab:?}");
            for row in r.as_slice() {
                assert!(!label(*row, &ConfigOnlyFit).is_empty());
                let mut line = Line::new();
                format_value(*row, ctx(&cfg, &edit), &mut line);
            }
        }
        assert_eq!(Tab::Cluster.step(-1), Tab::Controls);
    }

    /// The labels of the tab called `name`, with everything the overlay's backend offers.
    fn labels(name: &str, cfg: &AppConfig, edit: &EditState) -> Vec<&'static str> {
        let tab = Tab::ALL.into_iter().find(|t| t.label() == name);
        let tab = tab.unwrap_or_else(|| panic!("no tab is called {name}"));
        let fit = &EveryRowFit;
        let rows = rows(tab, Ctx { cfg, edit, fit });
        rows.as_slice().iter().map(|r| label(*r, fit)).collect()
    }

    #[test]
    fn what_acts_at_once_stands_beside_cluster_and_the_camera_has_its_own_tab() {
        // Board Fewer presses r1: Fit acts now, Camera is read by the game at its next start.
        let names: Vec<&str> = Tab::ALL.into_iter().map(Tab::label).collect();
        assert_eq!(names, ["Cluster", "Fit", "Colour", "Type & logo", "Camera", "Controls"]);
        let (cfg, edit) = (AppConfig::default(), EditState::default());
        assert_eq!(
            labels("Camera", &cfg, &edit),
            [
                "Cockpit FOV",
                "Hood FOV",
                "Chase FOV",
                "Seat height",
                "Wheel offset",
                "Camera patch",
                "Resync camera"
            ]
        );
        assert_eq!(section(RowId::FovCockpit), Some("Field of view"));
        assert_eq!(section(RowId::SeatHeight), Some("Driving position"));
    }

    #[test]
    fn a_cover_shows_only_the_sliders_that_act_on_it() {
        // Which act was read in the covers' code and confirmed by orch-scrim, 2026-12-22.
        let (mut cfg, edit) = (AppConfig::default(), EditState::default());
        let box_of = ["Blocker strength", "Blocker width", "Blocker height"];
        let place = ["Blocker left / right", "Blocker up / down"];
        let strengths = [100, 95];
        for (cover, strength) in ScrimStyle::ALL.into_iter().flat_map(|c| strengths.map(|s| (c, s))) {
            cfg.oem_dash_style = cover;
            cfg.oem_dash_opaque_pct = strength;
            let mut want = vec!["Cluster height", "Cluster scale", "Blocker style"];
            match cover {
                ScrimStyle::Off => {}
                ScrimStyle::Dome => {
                    want.extend(box_of);
                    want.extend(["Crown arch", "Corner softness"]);
                    want.extend(place);
                    want.extend(["Edge feather", "Steering column gap"]);
                }
                _ => {
                    want.push("Fit factory dash");
                    want.extend(box_of);
                    want.extend(place);
                    want.push("Plate margin");
                    // At full strength the dash stands on the plate, which needs no shadow.
                    if strength < 100 {
                        want.push("Shadow behind cluster");
                    }
                }
            }
            assert_eq!(labels("Fit", &cfg, &edit), want, "{cover:?} at {strength}%");
        }
        assert_eq!(section(RowId::BlockerStyle), Some("Factory dash blocker"));
        // The tab starts with the row itself, as on the board: its label says "Cluster" already.
        assert_eq!(section(RowId::ClusterHeight), None);
        // The rows change with the cover, at once.
        let (mut edit, mut fit) = (edit, EveryRowFit);
        assert!(adjust(RowId::BlockerStyle, 1, 1, &mut cfg, &mut edit, &mut fit).rows);
    }

    #[test]
    fn the_shadow_slider_shows_where_the_overlay_draws_a_shadow() {
        use fh6_clusters::placement;
        use fh6_kit::scrim;
        let (edit, tokens) = (EditState::default(), fh6_kit::Tokens::default());
        let head_up = catalog::CATALOG.iter().find(|dash| dash.views.raised_hud);
        let dashes = [
            theme_for_view(&AppConfig::default(), View::Cockpit),
            head_up.expect("a head-up dash").theme,
        ];
        let strengths = [100, 99, 50];
        for (cover, strength) in ScrimStyle::ALL.into_iter().flat_map(|c| strengths.map(|s| (c, s))) {
            for theme in dashes {
                let mut cfg = AppConfig {
                    oem_dash_style: cover,
                    oem_dash_opaque_pct: strength,
                    ..AppConfig::default()
                };
                set_theme_for_view(&mut cfg, View::Cockpit, theme);
                let own = placement::layout(theme, &cfg, &tokens, View::Cockpit, (3840, 2160));
                let placed = fh6_clusters::binnacle::place(theme, &cfg, own);
                let fit = placed.scrim(placement::scrim(theme, &cfg, &tokens, View::Cockpit, (3840, 2160)));
                let shadow = scrim::void_pool(&fit, &placed.layout, placed.void_cap(theme));
                let row = labels("Fit", &cfg, &edit).contains(&"Shadow behind cluster");
                assert_eq!(row, shadow.is_some(), "{cover:?} at {strength}%, {theme:?}");
            }
        }
    }

    #[test]
    fn fit_factory_dash_is_offered_only_where_its_result_is_used() {
        // It writes the car's profile, and with the profiles off the overlay uses none.
        let (mut cfg, edit) = (AppConfig::default(), EditState::default());
        assert!(labels("Fit", &cfg, &edit).contains(&"Fit factory dash"));
        cfg.per_car_profile_enabled = false;
        assert!(!labels("Fit", &cfg, &edit).contains(&"Fit factory dash"));
    }

    #[test]
    fn the_units_have_a_heading_of_their_own_on_controls() {
        // Lead · Design's term to the board: the rows above them are about buttons.
        let (cfg, edit) = (AppConfig::default(), EditState::default());
        let controls = labels("Controls", &cfg, &edit);
        assert_eq!(controls[controls.len() - 2..], ["Speed units", "Power units"]);
        assert_eq!(section(RowId::SpeedUnit), Some("Units"));
        assert_eq!(section(RowId::PowerUnit), None);
        assert!(!labels("Cluster", &cfg, &edit).contains(&"Speed units"));
    }

    #[test]
    fn the_blocker_row_says_which_cover_the_cluster_on_screen_brings() {
        let mut line = Line::new();
        let mut says = |theme, cover, view| {
            let cfg = AppConfig {
                cockpit_hud_style: theme,
                oem_dash_style: cover,
                ..AppConfig::default()
            };
            let edit = EditState {
                view,
                ..EditState::default()
            };
            assert!(help_line(RowId::BlockerStyle, ctx(&cfg, &edit), &mut line));
            line.as_str().to_string()
        };
        let (amg, bosch) = (ClusterTheme::AmgMbuxSupersport, ClusterTheme::BoschDdu);
        let own = ScrimStyle::ClusterOwn;
        assert_eq!(says(amg, own, View::Cockpit), "This cluster's own: Black OLED");
        assert_eq!(
            says(bosch, own, View::Cockpit),
            "This cluster's own: Carbon plate frosted"
        );
        // The other views have no cover of their own to name.
        for view in [View::Hood, View::Chase] {
            assert_eq!(says(amg, own, view), "In the cockpit each cluster brings its own");
        }
        for cover in ScrimStyle::ALL.into_iter().filter(|cover| *cover != own) {
            assert_eq!(says(amg, cover, View::Cockpit), "One choice for all clusters");
        }
    }

    #[test]
    fn the_strength_row_says_what_it_does_at_its_value() {
        let mut line = Line::new();
        let edit = EditState::default();
        let mut says = |theme, cover, pct| {
            let cfg = AppConfig {
                cockpit_hud_style: theme,
                oem_dash_style: cover,
                oem_dash_opaque_pct: pct,
                ..AppConfig::default()
            };
            let c = ctx(&cfg, &edit);
            let row = rows(Tab::Fit, c)
                .as_slice()
                .iter()
                .copied()
                .find(|row| label(*row, c.fit) == "Blocker strength");
            assert!(help_line(row.expect("the row"), c, &mut line));
            line.as_str().to_string()
        };
        let (glass, head_up) = (ClusterTheme::LiquidGlass, ClusterTheme::WindshieldHud);
        for (dash, carbon) in [
            (ClusterTheme::BoschDdu, ScrimStyle::ClusterOwn),
            (glass, ScrimStyle::CarbonGloss),
        ] {
            assert_eq!(
                says(dash, carbon, 100),
                "Below 100% the factory dash goes black, without the plate"
            );
            for pct in [5, 95] {
                assert_eq!(
                    says(dash, carbon, pct),
                    "The factory dash goes black, without the plate; 0% is off"
                );
            }
        }
        // These are black already, the glass dash's own cover too.
        for cover in [
            ScrimStyle::ClusterOwn,
            ScrimStyle::BlackOled,
            ScrimStyle::Dome,
            ScrimStyle::SoftShadow,
        ] {
            for pct in [5, 100] {
                assert_eq!(
                    says(glass, cover, pct),
                    "The factory dash goes black at any strength; 0% is off"
                );
            }
        }
        // Under a head-up dash the strength is the driver's own.
        for pct in [5, 100] {
            assert_eq!(
                says(head_up, ScrimStyle::ClusterOwn, pct),
                "How dark the factory dash gets; 0% is off"
            );
        }
        for theme in [glass, head_up] {
            assert_eq!(says(theme, ScrimStyle::ClusterOwn, 0), "Off: the factory dash shows");
        }
    }

    #[test]
    fn cluster_is_ours_and_the_factory_dash_is_the_cars() {
        // Board Fewer presses r1, 4f: one word for each of the two.
        let mut line = Line::new();
        let check = |words: &str, row: RowId| {
            let ours = words.to_lowercase().replace("factory dash", "");
            assert!(!ours.contains("dash"), "{row:?} says \"{words}\"");
        };
        let gt3 = revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)));
        for entry in &fh6_clusters::catalog::CATALOG {
            for cover in ScrimStyle::ALL {
                let cfg = AppConfig {
                    cockpit_hud_style: entry.theme,
                    oem_dash_style: cover,
                    ..AppConfig::default()
                };
                for edit in [EditState::default(), revs_edit(&gt3)] {
                    let fit = &EveryRowFit;
                    let c = Ctx {
                        cfg: &cfg,
                        edit: &edit,
                        fit,
                    };
                    for tab in Tab::ALL {
                        for row in rows(tab, c).as_slice() {
                            check(label(*row, fit), *row);
                            section_text(*row, &edit, &mut line);
                            check(line.as_str(), *row);
                            help_line(*row, c, &mut line);
                            check(line.as_str(), *row);
                        }
                    }
                }
            }
        }
        // The charm rows show on no dash yet.
        for row in [RowId::Charm, RowId::CharmStyle, RowId::CharmSwing] {
            check(help(row, &EditState::default()).unwrap_or(""), row);
        }
    }

    #[test]
    fn left_brings_the_last_palette_back() {
        // Board Fewer presses r1, 5.
        const FRESH: &str = "Right rolls a new palette and keeps it";
        let mut cfg = AppConfig {
            color_mode: ColorMode::Random,
            ..AppConfig::default()
        };
        let (mut edit, mut fit) = (EditState::default(), ConfigOnlyFit);
        let says = |edit: &EditState| help(RowId::Reroll, edit).unwrap_or("").to_string();
        // A palette kept on every car, and a new one for every car: both come back as they were.
        for kept in [Some(7), None] {
            cfg.palette_seed = kept;
            assert_eq!(says(&edit), FRESH);
            assert_eq!(arrows(RowId::Reroll, ctx(&cfg, &edit)), (false, true));
            assert!(!adjust(RowId::Reroll, -1, 1, &mut cfg, &mut edit, &mut fit).changed);
            assert!(adjust(RowId::Reroll, 1, 1, &mut cfg, &mut edit, &mut fit).changed);
            assert_ne!(cfg.palette_seed, kept);
            assert_eq!(says(&edit), "New palette \u{b7} Left brings the last one back");
            assert_eq!(arrows(RowId::Reroll, ctx(&cfg, &edit)), (true, true));
            assert!(adjust(RowId::Reroll, -1, 1, &mut cfg, &mut edit, &mut fit).changed);
            assert_eq!(cfg.palette_seed, kept);
        }
        assert_eq!(says(&edit), FRESH);
        // The switch under it makes a palette of its own: nothing to go back to.
        adjust(RowId::Reroll, 1, 1, &mut cfg, &mut edit, &mut fit);
        adjust(RowId::PaletteLock, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(says(&edit), FRESH);
    }

    #[test]
    fn the_arrows_beside_a_value_say_what_a_press_does() {
        let mut cfg = AppConfig::default();
        let gt3 = revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)));
        let edit = revs_edit(&gt3);
        assert_eq!(arrows(RowId::BlockerStyle, ctx(&cfg, &edit)), (true, true));
        assert_eq!(arrows(RowId::Relearn, ctx(&cfg, &edit)), (false, true));
        assert_eq!(arrows(RowId::Redline, ctx(&cfg, &edit)), (false, false));
        assert_eq!(
            arrows(RowId::ClusterScale, ctx(&cfg, &edit)),
            (false, false),
            "its knob says it"
        );
        // At Auto the Every car shift point has no knob, and Right starts its scale.
        assert_eq!(arrows(RowId::ShiftPoint, ctx(&cfg, &edit)), (false, true));
        cfg.shift_point_pct = Some(0.9);
        assert_eq!(arrows(RowId::ShiftPoint, ctx(&cfg, &edit)), (false, false));
    }

    #[test]
    fn no_two_rows_of_a_tab_share_a_name() {
        // The list scrolls, so a label says what it is without the heading of its section.
        let cfg = AppConfig::default();
        let gt3 = revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)));
        for edit in [EditState::default(), revs_edit(&gt3)] {
            for tab in Tab::ALL {
                let rows = rows(tab, ctx(&cfg, &edit));
                let names: Vec<&str> = rows.as_slice().iter().map(|r| label(*r, &ConfigOnlyFit)).collect();
                for (i, name) in names.iter().enumerate() {
                    assert!(!names[..i].contains(name), "{tab:?}: two rows are called \"{name}\"");
                }
            }
        }
        assert_eq!(label(RowId::ShiftPoint, &ConfigOnlyFit), "Shift point, every car");
    }

    #[test]
    fn sliders_clamp_and_step() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        cfg.wheel_less_cockpit_fov = 109.0;
        let e = adjust(RowId::FovCockpit, 1, 10, &mut cfg, &mut edit, &mut fit);
        assert!(e.changed && e.camera);
        assert_eq!(cfg.standard_cockpit_fov, 110.0);
        assert_eq!(cfg.wheel_less_cockpit_fov, 110.0);
        let e = adjust(RowId::FovCockpit, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(!e.changed, "already at max");
        adjust(RowId::ClusterHeight, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.cockpit_height_offset_px, -4.0, "edits the edited view (cockpit)");
        assert_eq!(cfg.bonnet_height_offset_px, 0.0);
        let mut line = Line::new();
        format_value(RowId::ClusterHeight, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "-4 px");
    }

    #[test]
    fn weather_row_shows_for_a_dash_with_weather_and_steps_the_global_choice() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        let has_row = |cfg: &AppConfig, edit: &EditState| {
            rows(
                Tab::Cluster,
                Ctx {
                    cfg,
                    edit,
                    fit: &ConfigOnlyFit,
                },
            )
            .as_slice()
            .contains(&RowId::Weather)
        };
        cfg.cockpit_hud_style = ClusterTheme::BoschDdu;
        assert!(!has_row(&cfg, &edit), "no weather, no row");

        // The carousel steps among the shipped dashes: step into AmgMbuxSuperscreen (the one dash
        // with weather) from its neighbour.
        cfg.cockpit_hud_style = theme_step(ClusterTheme::AmgMbuxSuperscreen, -1);
        let e = adjust(RowId::Cluster, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.cockpit_hud_style, ClusterTheme::AmgMbuxSuperscreen);
        assert!(e.rows, "the row list changes with the dash");
        assert!(has_row(&cfg, &edit));
        let order = rows(Tab::Cluster, ctx(&cfg, &edit));
        let at = |id| order.as_slice().iter().position(|r| *r == id);
        assert_eq!(at(RowId::Weather), at(RowId::Housing).map(|i| i + 1), "after Housing");

        let mut line = Line::new();
        format_value(RowId::Weather, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Auto");
        let e = adjust(RowId::Weather, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(e.changed && !e.rows);
        assert_eq!(cfg.weather(), WeatherMode::Clear);
        adjust(RowId::Weather, 1, 1, &mut cfg, &mut edit, &mut fit);
        format_value(RowId::Weather, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Rain");
        adjust(RowId::Weather, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.weather(), WeatherMode::Auto, "wraps");
        adjust(RowId::Weather, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.weather(), WeatherMode::Rain, "left steps back");
        assert_eq!(label(RowId::Weather, &fit), "Weather");
        assert_eq!(
            kind(RowId::Weather, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Choice
        );
        assert!(help(RowId::Weather, &edit).is_some());
    }

    #[test]
    fn weather_row_hides_when_cluster_or_view_lacks_weather_while_choice_persists() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        let has_row = |cfg: &AppConfig, edit: &EditState| {
            rows(
                Tab::Cluster,
                Ctx {
                    cfg,
                    edit,
                    fit: &ConfigOnlyFit,
                },
            )
            .as_slice()
            .contains(&RowId::Weather)
        };

        cfg.cockpit_hud_style = ClusterTheme::AmgMbuxSuperscreen;
        cfg.weather = WeatherMode::Rain;
        assert!(has_row(&cfg, &edit));

        let e = adjust(RowId::Cluster, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_ne!(cfg.cockpit_hud_style, ClusterTheme::AmgMbuxSuperscreen);
        assert!(e.rows, "stepping away from Superscreen removes the Weather row");
        assert!(!has_row(&cfg, &edit));
        assert_eq!(cfg.weather(), WeatherMode::Rain, "global choice is unchanged");

        cfg.cockpit_hud_style = ClusterTheme::AmgMbuxSuperscreen;
        assert!(has_row(&cfg, &edit));

        let e = adjust(RowId::EditView, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(edit.view, View::Hood);
        assert!(e.rows, "switching to Hood view updates rows");
        assert!(!has_row(&cfg, &edit), "Hood dash lacks weather, row hidden");
        assert_eq!(cfg.weather(), WeatherMode::Rain, "global choice remains unchanged");
    }

    #[test]
    fn the_face_light_row_shows_for_exactly_the_dashes_that_have_one() {
        let mut shown = 0;
        for view in [View::Cockpit, View::Hood, View::Chase] {
            for e in &catalog::CATALOG {
                let mut cfg = AppConfig::default();
                set_theme_for_view(&mut cfg, view, e.theme);
                let edit = EditState {
                    view,
                    ..EditState::default()
                };
                let list = rows(Tab::Cluster, ctx(&cfg, &edit));
                let at = |id| list.as_slice().iter().position(|r| *r == id);
                let row = at(RowId::FaceLight);
                let has_one = fh6_clusters::common::face_light::supported(e.theme);
                assert_eq!(row.is_some(), has_one, "{} {view:?}", e.display);
                if row.is_some() {
                    shown += 1;
                    // The last of the dash's own rows, over the ones that every dash has.
                    assert_eq!(row.map(|i| i + 1), at(RowId::LimiterStyle), "{} {view:?}", e.display);
                }
            }
        }
        assert!(shown > 0, "no dash has a Face light");
    }

    #[test]
    fn the_face_light_row_steps_its_three_choices_and_says_what_each_does() {
        const REAL: (&str, &str) = ("Real", "Dial and metal as bright as on the real car");
        const DIM: (&str, &str) = ("Dim", "Dial and metal half as bright; live figures stay bright");
        const DARK: (&str, &str) = ("Dark", "Dial and metal low for the night; live figures stay bright");
        let mut cfg = AppConfig {
            cockpit_hud_style: ClusterTheme::T50Floodlit,
            ..AppConfig::default()
        };
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        assert_eq!(label(RowId::FaceLight, &fit), "Face light");
        assert_eq!(kind(RowId::FaceLight, ctx(&cfg, &edit)), RowKind::Choice);

        let mut line = Line::new();
        let mut reads = |cfg: &AppConfig, edit: &EditState, (value, help): (&str, &str)| {
            format_value(RowId::FaceLight, ctx(cfg, edit), &mut line);
            assert_eq!(line.as_str(), value);
            assert!(
                help_line(RowId::FaceLight, ctx(cfg, edit), &mut line),
                "{value}: no help"
            );
            assert_eq!(line.as_str(), help);
        };
        reads(&cfg, &edit, REAL);
        for (dir, light, words) in [
            (1, FaceLight::Dim, DIM),
            (1, FaceLight::Dark, DARK),
            (1, FaceLight::Real, REAL),
            (-1, FaceLight::Dark, DARK),
        ] {
            let e = adjust(RowId::FaceLight, dir, 1, &mut cfg, &mut edit, &mut fit);
            assert_eq!(e, Effect::CHANGED);
            assert_eq!(cfg.face_light, light);
            reads(&cfg, &edit, words);
        }
        edit.profile_override = true;
        reads(&cfg, &edit, ("Dark", PROFILE_OVERRIDE_NOTE));
    }

    #[test]
    fn the_face_light_row_comes_and_goes_with_the_dash() {
        // LFA and Bosch have no housing, charm or weather: their Face light row differs.
        // Koenigsegg and T50 both add the same housing row.
        let edit = EditState::default();
        let mut cfg = AppConfig {
            cockpit_hud_style: ClusterTheme::LfaV10Nurburgring,
            ..AppConfig::default()
        };
        let mut to = |theme| {
            let e = select_theme(&mut cfg, &edit, theme);
            assert!(e.changed, "{theme}");
            e.rows
        };
        assert!(to(ClusterTheme::BoschDdu), "the row goes");
        assert!(to(ClusterTheme::LfaV10Nurburgring), "the face light row comes");
        assert!(to(ClusterTheme::KoenigseggGyro), "the housing row comes");
        assert!(!to(ClusterTheme::T50Floodlit), "both rows stay");
        assert!(to(ClusterTheme::LfaV10Nurburgring), "only the housing row goes");
    }

    #[test]
    fn the_every_car_shift_point_says_what_its_percentage_is_of() {
        // `fh6_kit::cluster` takes it of the car's limiter. "Of redline" would explain the point by
        // itself: on our dashes the red zone begins at the shift point (Lead · Design, 2026-12-22).
        assert_eq!(
            help(RowId::ShiftPoint, &EditState::default()),
            Some("Auto: each car's own \u{b7} or a % of redline")
        );
    }

    #[test]
    fn charm_rows_show_for_no_dash_today() {
        let cfg = AppConfig::default();
        for view in [View::Cockpit, View::Hood, View::Chase] {
            for e in &fh6_clusters::catalog::CATALOG {
                let mut cfg = cfg.clone();
                set_theme_for_view(&mut cfg, view, e.theme);
                cfg.set_charm(e.theme, true);
                let edit = EditState {
                    view,
                    ..EditState::default()
                };
                let list = rows(Tab::Cluster, ctx(&cfg, &edit));
                for row in [RowId::Charm, RowId::CharmStyle, RowId::CharmSwing] {
                    assert!(!list.as_slice().contains(&row), "{} {view:?}: {row:?}", e.display);
                }
            }
        }
    }

    #[test]
    fn charm_rows_follow_a_declared_lane_and_pick_only_the_dash_charms() {
        use fh6_clusters::common::charm::{CharmDecl, CharmLane};
        let mut cfg = AppConfig::default();
        let mut fit = ConfigOnlyFit;
        let theme = ClusterTheme::AmgMbuxSuperscreen;
        cfg.cockpit_hud_style = theme;
        let mut edit = EditState {
            charm_override: Some((
                theme,
                CharmDecl {
                    cockpit: Some(CharmLane::CockpitLeft),
                    ..CharmDecl::NONE
                },
            )),
            ..EditState::default()
        };
        let list = |cfg: &AppConfig, edit: &EditState| rows(Tab::Cluster, ctx(cfg, edit));
        let at = |cfg: &AppConfig, edit: &EditState, row| list(cfg, edit).as_slice().iter().position(|r| *r == row);
        assert_eq!(
            at(&cfg, &edit, RowId::Charm),
            at(&cfg, &edit, RowId::Housing).map(|i| i + 1)
        );
        assert_eq!(at(&cfg, &edit, RowId::CharmStyle), None, "style shows only while on");
        assert!(!toggle_value(RowId::Charm, &cfg, edit.view), "off by default");

        let e = adjust(RowId::Charm, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(e.changed && e.rows);
        assert!(cfg.charm(theme));
        assert_eq!(
            at(&cfg, &edit, RowId::CharmStyle),
            at(&cfg, &edit, RowId::Charm).map(|i| i + 1)
        );
        assert_eq!(
            at(&cfg, &edit, RowId::CharmSwing),
            at(&cfg, &edit, RowId::Charm).map(|i| i + 2)
        );
        assert_eq!(
            at(&cfg, &edit, RowId::Weather),
            at(&cfg, &edit, RowId::Charm).map(|i| i + 3)
        );

        // The picker steps through this dash's two charms only (brand fob, sapphire drop).
        let mut line = Line::new();
        format_value(RowId::CharmStyle, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Brand fob");
        adjust(RowId::CharmStyle, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.charm_style(theme), Some(CharmId::SapphireDrop));
        adjust(RowId::CharmStyle, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.charm_style(theme), Some(CharmId::BrandFob));
        adjust(RowId::CharmStyle, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.charm_style(theme), Some(CharmId::SapphireDrop));

        format_value(RowId::CharmSwing, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Calm");
        adjust(RowId::CharmSwing, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.charm_swing(), fh6_core::CharmSwing::Still);
        adjust(RowId::CharmSwing, -1, 1, &mut cfg, &mut edit, &mut fit);
        adjust(RowId::CharmSwing, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.charm_swing(), fh6_core::CharmSwing::Full);

        // The hood view: a 3D dash shows no charm there, even with a hood lane.
        edit.view = View::Hood;
        cfg.bonnet_hud_style = theme;
        assert_eq!(at(&cfg, &edit, RowId::Charm), None);
        for row in [RowId::Charm, RowId::CharmStyle, RowId::CharmSwing] {
            assert!(!label(row, &fit).is_empty());
            assert!(help(row, &edit).is_some());
        }
        assert_eq!(
            kind(RowId::Charm, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Toggle
        );
        assert_eq!(
            kind(RowId::CharmStyle, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Choice
        );
        assert_eq!(
            kind(RowId::CharmSwing, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Choice
        );
    }

    #[test]
    fn housing_row_follows_the_edited_dash_and_toggles_its_choice() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        let has_row = |cfg: &AppConfig, edit: &EditState| {
            rows(
                Tab::Cluster,
                Ctx {
                    cfg,
                    edit,
                    fit: &ConfigOnlyFit,
                },
            )
            .as_slice()
            .contains(&RowId::Housing)
        };
        cfg.cockpit_hud_style = ClusterTheme::BoschDdu;
        assert!(!has_row(&cfg, &edit), "no housing, no row");

        // A step from a shipped neighbour with no housing to AmgMbuxSuperscreen: the row appears.
        let (from, dir) = [
            (theme_step(ClusterTheme::AmgMbuxSuperscreen, -1), 1),
            (theme_step(ClusterTheme::AmgMbuxSuperscreen, 1), -1),
        ]
        .into_iter()
        .find(|(t, _)| !fh6_clusters::housing::has_housing(*t))
        .expect("a neighbour of AmgMbuxSuperscreen in the carousel has no housing");
        cfg.cockpit_hud_style = from;
        let e = adjust(RowId::Cluster, dir, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.cockpit_hud_style, ClusterTheme::AmgMbuxSuperscreen);
        assert!(e.changed && e.rows, "the row list changes with the dash");
        assert!(has_row(&cfg, &edit));
        assert!(!toggle_value(RowId::Housing, &cfg, edit.view), "MBUX: off by default");
        let mut line = Line::new();
        format_value(RowId::Housing, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Off");

        let e = adjust(RowId::Housing, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(e.changed);
        assert_eq!(cfg.housing(ClusterTheme::AmgMbuxSuperscreen), Some(true));
        assert!(toggle_value(RowId::Housing, &cfg, edit.view));

        // The hood view edits its own dash.
        edit.view = View::Hood;
        cfg.bonnet_hud_style = ClusterTheme::ValkyrieLmp1;
        assert!(
            toggle_value(RowId::Housing, &cfg, edit.view),
            "ValkyrieLmp1: on by default"
        );
        adjust(RowId::Housing, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.housing(ClusterTheme::ValkyrieLmp1), Some(false));
        assert_eq!(cfg.housing(ClusterTheme::AmgMbuxSuperscreen), Some(true), "per dash");
        assert_eq!(label(RowId::Housing, &fit), "Outside frame", "TJX's own words for it");
        assert_eq!(
            kind(RowId::Housing, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Toggle
        );
    }

    #[test]
    fn cluster_carousel_writes_the_edited_view() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        cfg.cockpit_hud_style = ClusterTheme::LiquidGlass;
        let next = theme_step(ClusterTheme::LiquidGlass, 1);
        assert_ne!(next, ClusterTheme::LiquidGlass, "more than one dash has shipped");
        adjust(RowId::Cluster, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.cockpit_hud_style, next);
        edit.view = View::Chase;
        assert_eq!(theme_for_view(&cfg, View::Chase), next, "chase follows cockpit");
        adjust(RowId::Cluster, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(theme_for_view(&cfg, View::Chase), ClusterTheme::LiquidGlass);
        assert_eq!(theme_for_view(&cfg, View::Cockpit), next);
        // Every theme can be set and read back.
        for t in ClusterTheme::all() {
            set_theme_for_view(&mut cfg, View::Hood, *t);
            assert_eq!(theme_for_view(&cfg, View::Hood), *t);
        }
    }

    #[test]
    fn the_carousel_steps_through_the_shipped_dashes_only() {
        let shipped = fh6_clusters::catalog::shipped();
        assert!(shipped.len() >= 10, "the ten of 2026-12-09");
        // A full lap forwards visits every shipped dash once, in carousel order, and comes back.
        let first = shipped[0].theme;
        let last = shipped[shipped.len() - 1].theme;
        let mut t = first;
        for e in shipped {
            assert_eq!(t, e.theme);
            t = theme_step(t, 1);
        }
        assert_eq!(t, first, "wraps");
        // The side cards' neighbours wrap at both ends of the shipped list.
        assert_eq!(theme_step(first, -1), last);
        assert_eq!(theme_step(last, 1), first);
        // A saved dash that has not shipped still loads: it stays at 0 steps and has no place,
        // and a step from it lands on the first or the last shipped dash.
        if let Some(unshipped) = ClusterTheme::all()
            .iter()
            .copied()
            .find(|t| !fh6_clusters::catalog::is_shipped(*t))
        {
            assert_eq!(theme_step(unshipped, 0), unshipped);
            assert_eq!(category_place(unshipped).0, None);
            assert_eq!(theme_step(unshipped, 1), first);
            assert_eq!(theme_step(unshipped, 2), theme_step(first, 1));
            assert_eq!(theme_step(unshipped, -1), last);
        }
    }

    /// The categories with a shipped dash, in carousel order.
    fn shipped_categories() -> Vec<Category> {
        CAROUSEL_CATEGORIES
            .into_iter()
            .filter(|c| fh6_clusters::catalog::shipped().iter().any(|e| e.category == *c))
            .collect()
    }

    #[test]
    fn the_count_is_the_place_within_the_category_shipped_dashes() {
        let shipped = fh6_clusters::catalog::shipped();
        for c in shipped_categories() {
            let in_cat: Vec<_> = shipped.iter().filter(|e| e.category == c).collect();
            for (i, e) in in_cat.iter().enumerate() {
                assert_eq!(category_place(e.theme), (Some(i + 1), in_cat.len()), "{}", e.display);
                let mut line = Line::new();
                write_place(e.theme, &mut line);
                assert_eq!(line.as_str(), format!("{} of {}", i + 1, in_cat.len()));
            }
        }
        // A dash that has not shipped has no place, out of its category's shipped dashes.
        for e in fh6_clusters::catalog::CATALOG
            .iter()
            .filter(|e| !fh6_clusters::catalog::is_shipped(e.theme))
        {
            let n = shipped.iter().filter(|s| s.category == e.category).count();
            assert_eq!(category_place(e.theme), (None, n), "{}", e.display);
            let mut line = Line::new();
            write_place(e.theme, &mut line);
            assert_eq!(line.as_str(), format!("\u{2013} of {n}"));
        }
    }

    #[test]
    fn the_category_row_steps_only_through_categories_with_a_shipped_dash() {
        let shipped = fh6_clusters::catalog::shipped();
        let cats = shipped_categories();
        assert!(!cats.is_empty());
        // From any shipped dash, right lands on the next category with a shipped dash (wrapping)
        // and on its first shipped dash, by shelf; left on the one before.
        for e in shipped {
            let at = cats
                .iter()
                .position(|c| *c == e.category)
                .expect("its category has shipped");
            let next = cats[(at + 1) % cats.len()];
            let prev = cats[(at + cats.len() - 1) % cats.len()];
            let right = category_step(e.theme, 1);
            let left = category_step(e.theme, -1);
            assert_eq!(theme_category(right), Some(next), "{}", e.display);
            assert_eq!(theme_category(left), Some(prev), "{}", e.display);
            assert_eq!(Some(right), first_shipped_in(next));
            assert_eq!(Some(left), first_shipped_in(prev));
            let first_of_next = shipped.iter().find(|s| s.category == next).map(|s| s.theme);
            assert_eq!(Some(right), first_of_next, "the first shipped dash by shelf");
            assert_eq!(category_place(right).0, Some(1));
            assert_eq!(category_step(e.theme, 0), e.theme);
        }
        // A full lap visits every category with a shipped dash once, in order, and comes back.
        let start = shipped[0].theme;
        let mut t = start;
        for c in &cats {
            assert_eq!(theme_category(t), Some(*c));
            t = category_step(t, 1);
        }
        assert_eq!(t, start, "wraps");
        assert_eq!(category_step(start, cats.len() as i32), start);
        // No category without a shipped dash is ever offered.
        for c in CAROUSEL_CATEGORIES.into_iter().filter(|c| !cats.contains(c)) {
            assert_eq!(first_shipped_in(c), None);
        }
        // A saved dash that has not shipped steps from its own category to the next one (or the
        // one before) that has a shipped dash.
        for e in fh6_clusters::catalog::CATALOG
            .iter()
            .filter(|e| !fh6_clusters::catalog::is_shipped(e.theme))
        {
            let at = CAROUSEL_CATEGORIES
                .iter()
                .position(|c| *c == e.category)
                .expect("listed");
            let n = CAROUSEL_CATEGORIES.len();
            let after = (1..=n)
                .map(|k| CAROUSEL_CATEGORIES[(at + k) % n])
                .find(|c| cats.contains(c));
            let before = (1..=n)
                .map(|k| CAROUSEL_CATEGORIES[(at + n * 2 - k) % n])
                .find(|c| cats.contains(c));
            assert_eq!(theme_category(category_step(e.theme, 1)), after, "{}", e.display);
            assert_eq!(theme_category(category_step(e.theme, -1)), before, "{}", e.display);
            assert_eq!(category_step(e.theme, 0), e.theme);
        }
    }

    #[test]
    fn the_category_row_shows_the_dash_category_and_selects_its_first_dash() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        let list = rows(Tab::Cluster, ctx(&cfg, &edit));
        assert_eq!(
            &list.as_slice()[..3],
            [RowId::EditView, RowId::Category, RowId::Cluster]
        );
        assert_eq!(
            kind(RowId::Category, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Choice
        );
        assert_eq!(label(RowId::Category, &fit), "Category");
        assert_eq!(help(RowId::Category, &edit), Some("Left and right pick a category"));

        let shipped = fh6_clusters::catalog::shipped();
        cfg.cockpit_hud_style = shipped[shipped.len() - 1].theme;
        let mut line = Line::new();
        format_value(RowId::Category, ctx(&cfg, &edit), &mut line);
        let cat = theme_category(cfg.cockpit_hud_style).expect("a category");
        assert_eq!(line.as_str(), cat.label());
        // The unfocused Cluster row: the name and the place within the category.
        format_value(RowId::Cluster, ctx(&cfg, &edit), &mut line);
        let mut place = Line::new();
        write_place(cfg.cockpit_hud_style, &mut place);
        assert_eq!(
            line.as_str(),
            format!("{} \u{b7} {}", theme_label(cfg.cockpit_hud_style), place.as_str())
        );

        // Right from the last shipped dash wraps to the first category's first dash.
        let e = adjust(RowId::Category, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(e.changed);
        assert_eq!(
            cfg.cockpit_hud_style,
            category_step(shipped[shipped.len() - 1].theme, 1)
        );
        // It edits the edited view only.
        edit.view = View::Hood;
        cfg.bonnet_hud_style = shipped[0].theme;
        let cockpit = cfg.cockpit_hud_style;
        adjust(RowId::Category, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.bonnet_hud_style, category_step(shipped[0].theme, -1));
        assert_eq!(cfg.cockpit_hud_style, cockpit);
    }

    /// A backend that offers the resync action and records the camera it was asked for.
    struct ResyncFit(Option<i32>);

    impl CockpitFit for ResyncFit {
        fn camera_changed(&mut self, cfg: &AppConfig) -> CameraApply {
            if cfg.camera_patch_auto {
                CameraApply::NextLaunch
            } else {
                CameraApply::PatchOff
            }
        }
        fn can_resync(&self) -> bool {
            true
        }
        fn resync(&mut self, cfg: &AppConfig) {
            self.0 = Some(cfg.resync_camera_index);
        }
    }

    #[test]
    fn fit_tab_binds_the_cockpit_fit_keys() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ResyncFit(None);

        // Cluster height is per view: it edits the view being edited and leaves the others.
        edit.view = View::Hood;
        adjust(RowId::ClusterHeight, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.bonnet_height_offset_px, 4.0);
        assert_eq!(cfg.cockpit_height_offset_px, 0.0);
        edit.view = View::Chase;
        adjust(RowId::ClusterHeight, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.chase_height_offset_px, -4.0);

        // The chase cluster goes to the typed key the render loop reads, and survives a save.
        set_theme_for_view(&mut cfg, View::Chase, ClusterTheme::RetroCyber);
        assert_eq!(cfg.chase_hud_style, Some(ClusterTheme::RetroCyber));
        assert_eq!(saved_and_loaded(&cfg), cfg);

        // The camera patch switch drives the notice under the camera rows.
        assert!(!toggle_value(RowId::CameraPatch, &cfg, View::Cockpit), "off by default");
        adjust(RowId::FovCockpit, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(help(RowId::FovCockpit, &edit), Some(CameraApply::PatchOff.notice()));
        assert!(adjust(RowId::CameraPatch, 1, 1, &mut cfg, &mut edit, &mut fit).changed);
        assert!(cfg.camera_patch_auto);
        assert_eq!(help(RowId::SeatHeight, &edit), Some(CameraApply::NextLaunch.notice()));

        cfg.resync_camera_index = 4;
        adjust(RowId::Resync, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(fit.0, Some(4));
        adjust(RowId::Resync, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(fit.0, Some(4), "left does nothing on an action row");

        // A blocker row writes its Phase 8 key inside its range.
        cfg.oem_dash_feather_px = 240.0;
        let feather = crate::fit::SCRIM_ROWS
            .iter()
            .position(|f| f.label == "Edge feather")
            .map(|i| RowId::Scrim(i as u8));
        let feather = feather.expect("feather row");
        assert!(
            !adjust(feather, 1, 10, &mut cfg, &mut edit, &mut fit).changed,
            "already at max"
        );
        adjust(feather, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.oem_dash_feather_px, 236.0);
    }

    #[test]
    fn colour_modes_and_custom_edits() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        edit.load_colours(&cfg);
        cfg.color_mode = ColorMode::AutoBrand;
        adjust(RowId::ColourMode, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.color_mode, ColorMode::Custom);
        assert!(rows(Tab::Colour, ctx(&cfg, &edit)).as_slice().contains(&RowId::Hue));
        adjust(RowId::Preset, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.primary_hex, PRESETS[1].hex[0]);
        adjust(RowId::Hue, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_ne!(cfg.primary_hex, PRESETS[1].hex[0]);
        adjust(RowId::ColourMode, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.color_mode, ColorMode::Random);
        adjust(RowId::Reroll, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(toggle_value(RowId::PaletteLock, &cfg, View::Cockpit));
        adjust(RowId::PaletteLock, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.palette_seed, None);
        // A config in Brand mode shows as Factory, and stepping from it leaves Brand.
        cfg.color_mode = ColorMode::Brand;
        assert_eq!(ColourMode::of(&cfg), ColourMode::Factory);
        adjust(RowId::ColourMode, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.color_mode, ColorMode::Custom);
    }

    #[test]
    fn toggles_and_actions() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        assert!(cfg.show_logo);
        adjust(RowId::ShowLogo, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(!cfg.show_logo);
        assert!(adjust(RowId::CustomName, 1, 1, &mut cfg, &mut edit, &mut fit).keyboard);
        assert!(!adjust(RowId::CustomName, -1, 1, &mut cfg, &mut edit, &mut fit).keyboard);
        assert!(adjust(RowId::OsdButton, 1, 1, &mut cfg, &mut edit, &mut fit).remap);
        edit.fonts = vec!["Saira Condensed".into(), "Michroma".into()];
        adjust(RowId::Font, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.cluster_font.as_deref(), Some("Saira Condensed"));
        adjust(RowId::Font, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.cluster_font, None);
    }

    #[test]
    fn the_logo_shows_row_steps_brand_name_both_tjx_and_goes_with_the_logo() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        let mut line = Line::new();
        let type_rows = |cfg: &AppConfig, edit: &EditState| rows(Tab::Type, ctx(cfg, edit)).as_slice().to_vec();
        assert_eq!(
            type_rows(&cfg, &edit),
            [RowId::Font, RowId::ShowLogo, RowId::LogoZone, RowId::CustomName],
            "next to Custom name, under the Logo switch"
        );
        assert_eq!(
            kind(RowId::LogoZone, ctx(&AppConfig::default(), &EditState::default())),
            RowKind::Choice
        );
        assert_eq!(label(RowId::LogoZone, &fit), "Logo shows");
        assert_eq!(
            help(RowId::LogoZone, &edit),
            Some("The car's brand, your name, both, or TJX's own logo")
        );
        for (dir, zone, shown) in [
            (1, LogoZone::Name, "Name"),
            (1, LogoZone::Both, "Brand + name"),
            // Not "TJX": that would read like the custom name in the row under it.
            (1, LogoZone::Tjx, "TJX logo"),
            (1, LogoZone::Brand, "Brand"),
            (-1, LogoZone::Tjx, "TJX logo"),
        ] {
            let e = adjust(RowId::LogoZone, dir, 1, &mut cfg, &mut edit, &mut fit);
            assert!(
                e.changed && !e.rows && !e.keyboard,
                "a config change the live view follows"
            );
            assert_eq!(cfg.logo_zone, zone);
            format_value(RowId::LogoZone, ctx(&cfg, &edit), &mut line);
            assert_eq!(line.as_str(), shown);
        }
        // Switching the logo off takes the row away (and back).
        let e = adjust(RowId::ShowLogo, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert!(e.changed && e.rows);
        assert_eq!(
            type_rows(&cfg, &edit),
            [RowId::Font, RowId::ShowLogo, RowId::CustomName]
        );
        assert_eq!(cfg.logo_zone, LogoZone::Tjx, "the choice is kept");
        assert!(adjust(RowId::ShowLogo, 1, 1, &mut cfg, &mut edit, &mut fit).rows);
        assert!(type_rows(&cfg, &edit).contains(&RowId::LogoZone));
    }

    #[test]
    fn units_shift_point_and_limiter_rows_edit_typed_fields() {
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        let mut fit = ConfigOnlyFit;
        let mut line = Line::new();
        adjust(RowId::SpeedUnit, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.speed_unit, SpeedUnit::Kmh);
        format_value(RowId::SpeedUnit, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "km/h");
        assert_eq!(cfg.power_unit, PowerUnit::Hp, "the power unit is its own setting");
        adjust(RowId::PowerUnit, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.power_unit, PowerUnit::Kw);
        adjust(RowId::LimiterStyle, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.limiter_style, LimiterStyle::Breath);

        // The Every car shift point starts at Auto (each car's own), its stop below 80%.
        assert_eq!(cfg.shift_point_pct, None);
        format_value(RowId::ShiftPoint, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Auto");
        assert_eq!(slider_value(RowId::ShiftPoint, ctx(&cfg, &edit)), SHIFT_AUTO);
        assert!(!adjust(RowId::ShiftPoint, -1, 1, &mut cfg, &mut edit, &mut fit).changed);
        adjust(RowId::ShiftPoint, 1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.shift_point_pct, Some(0.80), "one step up from Auto");
        format_value(RowId::ShiftPoint, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "80%");
        adjust(RowId::ShiftPoint, -1, 1, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.shift_point_pct, None, "back to Auto");
        adjust(RowId::ShiftPoint, 1, 18, &mut cfg, &mut edit, &mut fit);
        assert_eq!(cfg.shift_point_pct, Some(0.97));
        assert!(
            cfg.extra.is_empty(),
            "nothing lands in the untyped keys: {:?}",
            cfg.extra
        );
        // What the rows wrote is what a save and a load give back.
        assert_eq!(saved_and_loaded(&cfg), cfg);
    }

    /// `cfg` written as the saver writes it and loaded again.
    fn saved_and_loaded(cfg: &AppConfig) -> AppConfig {
        let text = serde_json::to_string_pretty(cfg).expect("serialises");
        AppConfig::from_json_str(&text).expect("loads")
    }

    #[test]
    fn line_truncates_at_a_char_boundary() {
        let mut line = Line::new();
        for _ in 0..40 {
            let _ = line.write_str("死");
        }
        assert_eq!(line.as_str().chars().count(), 32);
    }

    fn car_rows(edit: &EditState) -> Vec<RowId> {
        rows(Tab::Cluster, ctx(&AppConfig::default(), edit)).as_slice().to_vec()
    }

    fn revs_edit(revs: &dyn RevsBackend) -> EditState {
        EditState {
            revs: revs.view(),
            ..EditState::default()
        }
    }

    #[test]
    fn without_a_revs_backend_the_cluster_tab_keeps_its_rows() {
        let rows = car_rows(&EditState::default());
        assert_eq!(rows[rows.len() - 2..], [RowId::LimiterStyle, RowId::ShiftPoint]);
        assert_eq!(section(RowId::LimiterStyle), Some("Every car"));
    }

    #[test]
    fn the_current_cars_rows_follow_auto_and_manual() {
        let base = AppConfig::default();
        let gt3 = revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)));
        let edit = revs_edit(&gt3);
        let rows = car_rows(&edit);
        let tail = &rows[rows.len() - 7..];
        assert_eq!(
            tail,
            [
                RowId::Revs,
                RowId::Redline,
                RowId::CarShift,
                RowId::ShiftLights,
                RowId::Relearn,
                RowId::LimiterStyle,
                RowId::ShiftPoint
            ]
        );
        let mut line = Line::new();
        section_text(RowId::Revs, &edit, &mut line);
        assert_eq!(line.as_str(), "This car \u{b7} 2021 Porsche 911 GT3");
        assert_eq!(section(RowId::LimiterStyle), Some("Every car"));
        let c = ctx(&base, &edit);
        assert_eq!(kind(RowId::Redline, c), RowKind::Info, "Auto: information");
        assert_eq!(tag(RowId::Redline, c), Some("Learned"));
        format_value(RowId::CarShift, c, &mut line);
        assert_eq!(line.as_str(), "8,900 rpm \u{b7} 98.9% of redline");
        for row in [
            RowId::Revs,
            RowId::Redline,
            RowId::CarShift,
            RowId::ShiftLights,
            RowId::Relearn,
        ] {
            assert!(help_line(row, c, &mut line), "{row:?} has help");
        }

        let mut no_car = revs::FixedRevs::no_car();
        let edit = revs_edit(&no_car);
        let c = ctx(&base, &edit);
        section_text(RowId::Revs, &edit, &mut line);
        assert_eq!(line.as_str(), "This car \u{b7} none yet");
        assert!(!car_rows(&edit).contains(&RowId::Relearn));
        assert_eq!(kind(RowId::Revs, c), RowKind::Info, "nothing to switch before a car");
        format_value(RowId::Redline, c, &mut line);
        assert_eq!(line.as_str(), "No car");
        assert!(help_line(RowId::Revs, c, &mut line));
        let (mut cfg, mut e, mut fit) = (AppConfig::default(), edit.clone(), ConfigOnlyFit);
        assert_eq!(
            adjust_with(RowId::Revs, 1, 1, &mut cfg, &mut e, &mut fit, &mut no_car),
            Effect::default()
        );
    }

    #[test]
    fn shares_show_a_decimal_only_when_not_whole() {
        let mut line = Line::new();
        for (share, text) in [
            (8700.0 / 9000.0, "96.7%"),
            (8750.0 / 9000.0, "97.2%"),
            (0.97, "97%"),
            (1.0, "100%"),
        ] {
            line.clear();
            write_share(share, &mut line);
            assert_eq!(line.as_str(), text);
        }
    }

    #[test]
    fn a_car_with_no_shift_cue_says_so_and_has_no_shift_point_to_set() {
        // Board OSD revs round 1d (Lead · Design C2, C3; rev-limiter spec RL17).
        let base = AppConfig::default();
        let mut line = Line::new();
        let ev = revs::FixedRevs::car("2020 Porsche Taycan Turbo S", 0.0, 16000.0, None).ev();
        let mut edit = revs_edit(&ev);
        let c = ctx(&base, &edit);
        format_value(RowId::CarShift, c, &mut line);
        assert_eq!(line.as_str(), "No shift cue (EV)");
        revs_value(RowId::CarShift, &edit, &mut line, false);
        assert_eq!(line.as_str(), "No shift cue", "the echo drops the (EV)");
        format_value(RowId::ShiftLights, c, &mut line);
        assert_eq!(line.as_str(), "Off (EV)");
        assert_eq!(
            kind(RowId::ShiftLights, c),
            RowKind::Info,
            "an EV's lights cannot be turned on"
        );
        assert_eq!(tag(RowId::CarShift, c), None);
        assert!(help_line(RowId::CarShift, c, &mut line));
        assert!(line.as_str().contains("the limiter still shows"), "{}", line.as_str());
        edit.revs = {
            let mut m = ev;
            m.apply(RevsEdit::Mode(RevsMode::Manual));
            m.apply(RevsEdit::ShiftLights(true));
            m.view()
        };
        let c = ctx(&base, &edit);
        assert_eq!(
            kind(RowId::CarShift, c),
            RowKind::Info,
            "Manual: still no shift point on an EV"
        );
        assert!(edit.revs.car().is_some_and(|c| c.no_shift_cue()), "the lights stay off");

        let mut gt3 = revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)));
        gt3.apply(RevsEdit::ShiftLights(false));
        let edit = revs_edit(&gt3);
        let c = ctx(&base, &edit);
        format_value(RowId::CarShift, c, &mut line);
        assert_eq!(line.as_str(), "No shift cue");
        format_value(RowId::ShiftLights, c, &mut line);
        assert_eq!(line.as_str(), "Off");
        assert!(help_line(RowId::ShiftLights, c, &mut line));
        assert!(line.as_str().contains("the limiter still shows"), "{}", line.as_str());
        assert_eq!(
            kind(RowId::ShiftLights, c),
            RowKind::Toggle,
            "and can be turned on again"
        );
    }

    #[test]
    fn the_limiter_light_set_is_named_and_says_what_each_choice_looks_like() {
        // Lead · Design C1: 10 Hz strobe (RL13) or the 2 Hz breath (RL14); Steady only from a
        // file today. The help lines are board Limiter light r1b.
        let mut cfg = AppConfig::default();
        let mut edit = EditState::default();
        for (style, value, help) in [
            (
                LimiterStyle::Strobe,
                "10 Hz strobe",
                "Flashes ten times a second on the limiter",
            ),
            (
                LimiterStyle::Breath,
                "2 Hz breath",
                "Swells twice a second on the limiter, never dark",
            ),
            (
                LimiterStyle::Steady,
                "Steady",
                "Stays fully lit on the limiter; nothing flashes",
            ),
        ] {
            cfg.limiter_style = style;
            let mut line = Line::new();
            format_value(RowId::LimiterStyle, ctx(&cfg, &edit), &mut line);
            assert_eq!(line.as_str(), value);
            assert!(help_line(RowId::LimiterStyle, ctx(&cfg, &edit), &mut line));
            assert_eq!(line.as_str(), help);
        }
        edit.profile_override = true;
        let mut line = Line::new();
        assert!(help_line(RowId::LimiterStyle, ctx(&cfg, &edit), &mut line));
        assert_eq!(line.as_str(), PROFILE_OVERRIDE_NOTE, "the car's profile still says so");
    }

    #[test]
    fn the_limiter_light_help_line_is_true_on_the_dash_on_screen() {
        // Lead · Design, 2026-12-22: a help line must be true on the dash that is on screen. The
        // catalogue says of each dash whether a light of it flashes (`dash_gates` holds it to
        // that), and each view has its own dash.
        const NONE: &str = "For your other clusters; this one stays lit on the limiter";
        let mut edit = EditState::default();
        let mut line = Line::new();
        for style in LimiterStyle::ALL {
            assert_eq!(limiter_help(false, style), NONE);
            assert_ne!(limiter_help(true, style), NONE);
            for e in &catalog::CATALOG {
                let cfg = AppConfig {
                    cockpit_hud_style: e.theme,
                    limiter_style: style,
                    ..AppConfig::default()
                };
                edit.view = View::Cockpit;
                assert_eq!(shown_dash(ctx(&cfg, &edit)), e.theme);
                assert!(help_line(RowId::LimiterStyle, ctx(&cfg, &edit), &mut line));
                assert_eq!(line.as_str(), limiter_help(e.limiter_light, style), "{}", e.theme);
                edit.view = View::Hood;
                assert_eq!(shown_dash(ctx(&cfg, &edit)), theme_for_view(&cfg, View::Hood));
            }
        }
    }

    #[test]
    fn the_current_cars_rows_edit_through_the_backend() {
        let mut gt3 = revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, Some((9000.0, 8900.0)));
        let mut edit = revs_edit(&gt3);
        let mut cfg = AppConfig::default();
        let mut fit = ConfigOnlyFit;
        let before = cfg.clone();
        // Auto: the information rows take no change.
        assert_eq!(
            adjust_with(RowId::Redline, 1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3),
            Effect::default()
        );
        let e = adjust_with(RowId::Revs, 1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3);
        assert!(e.revs && e.rows && !e.changed, "{e:?}");
        assert_eq!(edit.revs.car().map(|c| c.mode), Some(RevsMode::Manual));
        let c = ctx(&cfg, &edit);
        assert!(matches!(kind(RowId::Redline, c), RowKind::Slider(_)));
        assert!(!car_rows(&edit).contains(&RowId::Relearn), "Relearn shows in Auto only");
        adjust_with(RowId::Redline, -1, 4, &mut cfg, &mut edit, &mut fit, &mut gt3);
        assert_eq!(
            edit.revs.car().map(|c| c.redline_rpm),
            Some(8800.0),
            "4 steps of 50 rpm"
        );
        adjust_with(RowId::CarShift, -1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3);
        assert_eq!(
            edit.revs.car().map(|c| c.shift_rpm),
            Some(8600.0),
            "the lower redline pulled it to 8,650, then one step down"
        );
        let mut line = Line::new();
        assert!(help_line(RowId::CarShift, ctx(&cfg, &edit), &mut line));
        assert!(line.as_str().ends_with("learned 8,900"), "{}", line.as_str());
        adjust_with(RowId::ShiftLights, 1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3);
        assert!(!toggle_on(RowId::ShiftLights, ctx(&cfg, &edit)));
        adjust_with(RowId::Revs, -1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3);
        assert_eq!(
            edit.revs.car().map(|c| (c.redline_rpm, c.shift_rpm)),
            Some((9000.0, 8900.0))
        );
        assert!(!adjust_with(RowId::Relearn, -1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3).revs);
        adjust_with(RowId::Relearn, 1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3);
        assert_eq!(edit.revs.car().map(|c| c.learned()), Some(false));
        // The row stays, and Left brings the car's revs back (board Fewer presses r1, 5).
        assert!(car_rows(&edit).contains(&RowId::Relearn));
        format_value(RowId::Relearn, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "Forgotten");
        assert!(help_line(RowId::Relearn, ctx(&cfg, &edit), &mut line));
        assert_eq!(line.as_str(), "Left brings this car's revs back");
        assert_eq!(arrows(RowId::Relearn, ctx(&cfg, &edit)), (true, false));
        assert!(!adjust_with(RowId::Relearn, 1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3).revs);
        assert!(adjust_with(RowId::Relearn, -1, 1, &mut cfg, &mut edit, &mut fit, &mut gt3).revs);
        assert_eq!(edit.revs.car().map(|c| c.learned()), Some(true));
        format_value(RowId::Relearn, ctx(&cfg, &edit), &mut line);
        assert_eq!(line.as_str(), "");
        assert_eq!(cfg, before, "the car's revs never land in config.json");
    }
}
