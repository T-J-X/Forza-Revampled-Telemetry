//! The seam between the OSD's Fit and Camera tabs and the cockpit-fit backend (Phase 8).
//!
//! The OSD owns the rows and the live editing; the [`CockpitFit`] implementation owns what the
//! values mean outside `config.json`: the game's camera files (written by Phase 8's camera sync
//! service, never while the game runs) and the camera-ring resync. The cover's sliders bind
//! straight to Phase 8's `OemDash*` keys ([`SCRIM_ROWS`]). [`ConfigOnlyFit`] keeps every value in
//! `config.json` (previews and tests); the app passes its patcher-backed implementation.
use fh6_clusters::binnacle::own_cover;
use fh6_clusters::catalog;
use fh6_core::{binnacle, AppConfig, FitView, ScrimStyle};

/// What a camera change (FOV, seat height, wheel offset) will do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CameraApply {
    /// Saved; the camera patch writes it to the game's files, which the game reads on its next
    /// launch (the files are never written while the game runs).
    #[default]
    NextLaunch,
    /// Written to the camera files now (the game is not running).
    Applied,
    /// The game install or its camera files could not be found or written.
    Unavailable,
    /// Saved in `config.json` only: the camera patch (`CameraPatchAuto`) is off.
    PatchOff,
}

impl CameraApply {
    /// The notice shown under camera rows.
    #[must_use]
    pub fn notice(self) -> &'static str {
        match self {
            Self::NextLaunch => "Applies on next launch (camera file)",
            Self::Applied => "Saved to the camera file",
            Self::Unavailable => "Camera file not found: the game keeps its own camera",
            Self::PatchOff => "Camera patch is off: the game keeps its own camera",
        }
    }
}

/// Where the gauge calibration ("Fit factory dash") is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LearnStatus {
    /// Not asked for.
    #[default]
    Idle,
    /// Asked for: it runs once the OSD closes in the cockpit view.
    Armed,
    /// Capturing the factory dials (about 3 s).
    Capturing,
    /// Saved for this car.
    Saved,
    /// It saved nothing.
    Failed(LearnFailure),
}

/// Why the gauge calibration saved nothing. The log has the details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnFailure {
    /// Nothing in the picture moved with the revs.
    NoDials,
    /// It found dials and is not sure of them.
    Unsure,
    /// The car has no round dial: the plate keeps its full width.
    NoRoundDial,
    /// The cockpit view did not come up in time.
    NoCockpit,
    /// The game's picture could not be captured.
    NoPicture,
    /// The car's profile could not be written.
    NotWritten,
}

impl LearnStatus {
    /// Every state, with each failure.
    pub const ALL: [LearnStatus; 10] = [
        Self::Idle,
        Self::Armed,
        Self::Capturing,
        Self::Saved,
        Self::Failed(LearnFailure::NoDials),
        Self::Failed(LearnFailure::Unsure),
        Self::Failed(LearnFailure::NoRoundDial),
        Self::Failed(LearnFailure::NoCockpit),
        Self::Failed(LearnFailure::NoPicture),
        Self::Failed(LearnFailure::NotWritten),
    ];

    /// The row's value, one or two words: the row's name stands beside it.
    #[must_use]
    pub fn value(self) -> &'static str {
        match self {
            Self::Idle => "Run",
            Self::Armed => "Ready",
            Self::Capturing => "Running",
            Self::Saved => "Saved",
            Self::Failed(_) => "Not saved",
        }
    }

    /// The row's help line: what to do next.
    #[must_use]
    pub fn help(self) -> &'static str {
        match self {
            Self::Idle => "Press Right, close the menu, park, blip the throttle for 3 s",
            Self::Armed => "Close the menu, park and blip the throttle for 3 s",
            Self::Capturing => "Close the menu and keep blipping for 3 s",
            Self::Saved => "The plate now fits this car's own dash",
            Self::Failed(why) => match why {
                LearnFailure::NoDials => "No dials seen \u{b7} press Right again, park, blip the throttle",
                LearnFailure::Unsure => "Not sure enough \u{b7} press Right again, park, blip the throttle",
                LearnFailure::NoRoundDial => "No round dial seen \u{b7} the wide plate stays, nothing to do",
                LearnFailure::NoCockpit => "Cockpit view needed \u{b7} press Right again and switch to it",
                LearnFailure::NoPicture => "The game's picture could not be read \u{b7} press Right again",
                LearnFailure::NotWritten => "This car's file could not be written \u{b7} press Right again",
            },
        }
    }
}

/// The covers a slider moves something on: the tab shows it with those and no others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acts {
    /// Every cover: the dome and the plates.
    EveryCover,
    /// The dome alone.
    Dome,
    /// The plates alone ([`ScrimStyle::is_plate`]).
    Plates,
    /// The shadow behind the dash, with a plate. At 100% strength the dash stands on the plate and
    /// has none (`fh6_clusters::binnacle::Placed::void_cap`), but a head-up dash floats.
    Shadow,
}

impl Acts {
    /// Whether the slider moves something on the cover that `cfg` has now.
    #[must_use]
    pub fn on(self, cfg: &AppConfig) -> bool {
        let cover = cfg.oem_dash_style;
        let dome = cover == ScrimStyle::Dome;
        match self {
            Self::EveryCover => dome || cover.is_plate(),
            Self::Dome => dome,
            Self::Plates => cover.is_plate(),
            Self::Shadow => {
                let floats = catalog::entry(cfg.theme(FitView::Cockpit)).is_some_and(|dash| dash.views.raised_hud);
                cover.is_plate() && (floats || !binnacle::dials_covered(cfg))
            }
        }
    }
}

/// One numeric fit setting with its config binding (a scrim parameter, say).
#[derive(Debug, Clone, Copy)]
pub struct FitRow {
    /// Row label (sentence case).
    pub label: &'static str,
    /// The covers it acts on.
    pub acts: Acts,
    /// Unit suffix shown after the value (`"%"`, `" px"`, `"×"`).
    pub unit: &'static str,
    /// Smallest value.
    pub min: f32,
    /// Largest value.
    pub max: f32,
    /// One D-pad step.
    pub step: f32,
    /// Decimals shown.
    pub decimals: u8,
    /// Reads the value from config.
    pub get: fn(&AppConfig) -> f32,
    /// Writes the (clamped, stepped) value to config.
    pub set: fn(&mut AppConfig, f32),
    /// The row's help line at the value it has; `None` when the label says it all.
    pub help: fn(&AppConfig) -> Option<&'static str>,
}

fn no_help(_: &AppConfig) -> Option<&'static str> {
    None
}

/// What Blocker strength does at its value (Lead · Design, 2026-12-23): below 100% the car's own
/// display goes black, without the plate (`binnacle::dimmed`). A head-up dash floats above it, and
/// there the strength is how dark it gets.
#[must_use]
pub fn strength_help(cfg: &AppConfig) -> Option<&'static str> {
    let dash = cfg.theme(FitView::Cockpit);
    let floats = catalog::entry(dash).is_some_and(|dash| dash.views.raised_hud);
    let cover = cfg.oem_dash_style.or_own(own_cover(dash, cfg));
    let plate = cover.is_carbon() || cover == ScrimStyle::BlackOled;
    Some(if cfg.oem_dash_opaque_pct <= 0 {
        "Off: the factory dash shows"
    } else if floats {
        "How dark the factory dash gets; 0% is off"
    } else if !plate {
        "The factory dash goes black at any strength; 0% is off"
    } else if binnacle::dials_covered(cfg) {
        "Below 100% the factory dash goes black, without the plate"
    } else {
        "The factory dash goes black, without the plate; 0% is off"
    })
}

/// The cockpit-fit backend behind the Fit and Camera tabs.
///
/// Every method is called from the render thread: implementations must not block or do file
/// I/O there (the camera sync service does the writing on its own thread).
pub trait CockpitFit: Send {
    /// FOV, seat height, wheel offset or the camera patch switch changed in `cfg` (the OSD
    /// saves it to `config.json`). Says what the change will do.
    fn camera_changed(&mut self, cfg: &AppConfig) -> CameraApply;

    /// The sliders under "Factory dash blocker", each shown for the covers it acts on.
    fn scrim_rows(&self) -> &'static [FitRow] {
        SCRIM_ROWS
    }

    /// Whether a "Resync camera" action is offered (re-aligns the RB camera ring).
    fn can_resync(&self) -> bool {
        false
    }

    /// Runs the resync action with the current config (`ResyncCameraIndex`).
    fn resync(&mut self, _cfg: &AppConfig) {}

    /// Whether "Fit factory dash" (the gauge calibration, Scrim v3) is offered.
    fn can_learn(&self) -> bool {
        false
    }

    /// Arms the gauge calibration: it runs once the OSD closes in the cockpit view.
    fn learn_gauges(&mut self, _cfg: &AppConfig) {}

    /// Where the gauge calibration is, for its row.
    fn learn_status(&self) -> LearnStatus {
        LearnStatus::Idle
    }
}

fn get_opacity(c: &AppConfig) -> f32 {
    c.oem_dash_opaque_pct as f32
}
fn set_opacity(c: &mut AppConfig, v: f32) {
    c.oem_dash_opaque_pct = (v.round() as i32).clamp(0, 100);
}
fn get_width(c: &AppConfig) -> f32 {
    c.oem_dash_width_scale
}
fn set_width(c: &mut AppConfig, v: f32) {
    c.oem_dash_width_scale = v.clamp(0.5, 1.6);
}
fn get_height(c: &AppConfig) -> f32 {
    c.oem_dash_height_scale
}
fn set_height(c: &mut AppConfig, v: f32) {
    c.oem_dash_height_scale = v.clamp(0.5, 1.6);
}
fn get_arch(c: &AppConfig) -> f32 {
    c.oem_dash_top_arch * 100.0
}
fn set_arch(c: &mut AppConfig, v: f32) {
    c.oem_dash_top_arch = (v / 100.0).clamp(0.0, 1.0);
}
fn get_softness(c: &AppConfig) -> f32 {
    c.oem_dash_corner_softness * 100.0
}
fn set_softness(c: &mut AppConfig, v: f32) {
    c.oem_dash_corner_softness = (v / 100.0).clamp(0.0, 1.0);
}
fn get_offset_x(c: &AppConfig) -> f32 {
    c.oem_dash_offset_x as f32
}
fn set_offset_x(c: &mut AppConfig, v: f32) {
    c.oem_dash_offset_x = (v.round() as i32).clamp(-600, 600);
}
fn get_offset_y(c: &AppConfig) -> f32 {
    c.oem_dash_binnacle_offset_y as f32
}
fn set_offset_y(c: &mut AppConfig, v: f32) {
    c.oem_dash_binnacle_offset_y = (v.round() as i32).clamp(-600, 600);
}
fn get_feather(c: &AppConfig) -> f32 {
    c.oem_dash_feather_px
}
fn set_feather(c: &mut AppConfig, v: f32) {
    c.oem_dash_feather_px = v.clamp(8.0, 240.0);
}
fn get_void(c: &AppConfig) -> f32 {
    c.oem_dash_column_void_px
}
fn set_void(c: &mut AppConfig, v: f32) {
    c.oem_dash_column_void_px = v.clamp(0.0, 600.0);
}
fn get_margin(c: &AppConfig) -> f32 {
    c.oem_gauge_margin_px
}
fn set_margin(c: &mut AppConfig, v: f32) {
    c.oem_gauge_margin_px = v.clamp(0.0, fh6_core::stencil::MARGIN_MAX);
}
fn get_pool(c: &AppConfig) -> f32 {
    c.void_pool_pct as f32
}
fn set_pool(c: &mut AppConfig, v: f32) {
    c.void_pool_pct = (v.round() as i32).clamp(0, 100);
}

/// The cover's sliders, bound to Phase 8's `OemDash*` keys with `AppConfig::sanitized`'s ranges.
pub static SCRIM_ROWS: &[FitRow] = &[
    FitRow {
        label: "Blocker strength",
        acts: Acts::EveryCover,
        unit: "%",
        min: 0.0,
        max: 100.0,
        step: 5.0,
        decimals: 0,
        get: get_opacity,
        set: set_opacity,
        help: strength_help,
    },
    FitRow {
        label: "Blocker width",
        acts: Acts::EveryCover,
        unit: "×",
        min: 0.50,
        max: 1.60,
        step: 0.02,
        decimals: 2,
        get: get_width,
        set: set_width,
        help: no_help,
    },
    FitRow {
        label: "Blocker height",
        acts: Acts::EveryCover,
        unit: "×",
        min: 0.50,
        max: 1.60,
        step: 0.02,
        decimals: 2,
        get: get_height,
        set: set_height,
        help: no_help,
    },
    FitRow {
        label: "Crown arch",
        acts: Acts::Dome,
        unit: "%",
        min: 0.0,
        max: 100.0,
        step: 5.0,
        decimals: 0,
        get: get_arch,
        set: set_arch,
        help: no_help,
    },
    FitRow {
        label: "Corner softness",
        acts: Acts::Dome,
        unit: "%",
        min: 0.0,
        max: 100.0,
        step: 5.0,
        decimals: 0,
        get: get_softness,
        set: set_softness,
        help: no_help,
    },
    FitRow {
        label: "Blocker left / right",
        acts: Acts::EveryCover,
        unit: " px",
        min: -600.0,
        max: 600.0,
        step: 8.0,
        decimals: 0,
        get: get_offset_x,
        set: set_offset_x,
        help: no_help,
    },
    FitRow {
        label: "Blocker up / down",
        acts: Acts::EveryCover,
        unit: " px",
        min: -600.0,
        max: 600.0,
        step: 8.0,
        decimals: 0,
        get: get_offset_y,
        set: set_offset_y,
        help: no_help,
    },
    FitRow {
        label: "Edge feather",
        acts: Acts::Dome,
        unit: " px",
        min: 8.0,
        max: 240.0,
        step: 4.0,
        decimals: 0,
        get: get_feather,
        set: set_feather,
        help: no_help,
    },
    FitRow {
        label: "Steering column gap",
        acts: Acts::Dome,
        unit: " px",
        min: 0.0,
        max: 600.0,
        step: 10.0,
        decimals: 0,
        get: get_void,
        set: set_void,
        help: no_help,
    },
    FitRow {
        label: "Plate margin",
        acts: Acts::Plates,
        unit: " px",
        min: 0.0,
        max: 120.0,
        step: 4.0,
        decimals: 0,
        get: get_margin,
        set: set_margin,
        help: no_help,
    },
    FitRow {
        label: "Shadow behind cluster",
        acts: Acts::Shadow,
        unit: "%",
        min: 0.0,
        max: 100.0,
        step: 5.0,
        decimals: 0,
        get: get_pool,
        set: set_pool,
        help: no_help,
    },
];

/// A backend that keeps every value in `config.json` and never touches the game folder
/// (preview renders and tests).
#[derive(Debug, Default, Clone, Copy)]
pub struct ConfigOnlyFit;

impl CockpitFit for ConfigOnlyFit {
    fn camera_changed(&mut self, cfg: &AppConfig) -> CameraApply {
        if cfg.camera_patch_auto {
            CameraApply::NextLaunch
        } else {
            CameraApply::PatchOff
        }
    }
}

/// A backend that offers every row the overlay's own does, and touches no file.
#[cfg(test)]
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct EveryRowFit;

#[cfg(test)]
impl CockpitFit for EveryRowFit {
    fn camera_changed(&mut self, cfg: &AppConfig) -> CameraApply {
        ConfigOnlyFit.camera_changed(cfg)
    }

    fn can_resync(&self) -> bool {
        true
    }

    fn can_learn(&self) -> bool {
        true
    }
}

/// A backend whose gauge calibration is in the given state.
#[cfg(test)]
pub(crate) struct LearnFit(pub LearnStatus);

#[cfg(test)]
impl CockpitFit for LearnFit {
    fn camera_changed(&mut self, cfg: &AppConfig) -> CameraApply {
        ConfigOnlyFit.camera_changed(cfg)
    }

    fn can_learn(&self) -> bool {
        true
    }

    fn learn_status(&self) -> LearnStatus {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_of_the_fit_row_is_a_word_or_two_and_says_what_to_do_next() {
        // Board "The row Fit factory dash" r1, with the three sentences of Lead · Design's review.
        use LearnFailure::{NoCockpit, NoDials, NoPicture, NoRoundDial, NotWritten, Unsure};
        let want = [
            ("Run", "Press Right, close the menu, park, blip the throttle for 3 s"),
            ("Ready", "Close the menu, park and blip the throttle for 3 s"),
            ("Running", "Close the menu and keep blipping for 3 s"),
            ("Saved", "The plate now fits this car's own dash"),
            (
                "Not saved",
                "No dials seen \u{b7} press Right again, park, blip the throttle",
            ),
            (
                "Not saved",
                "Not sure enough \u{b7} press Right again, park, blip the throttle",
            ),
            (
                "Not saved",
                "No round dial seen \u{b7} the wide plate stays, nothing to do",
            ),
            (
                "Not saved",
                "Cockpit view needed \u{b7} press Right again and switch to it",
            ),
            (
                "Not saved",
                "The game's picture could not be read \u{b7} press Right again",
            ),
            (
                "Not saved",
                "This car's file could not be written \u{b7} press Right again",
            ),
        ];
        assert_eq!(LearnStatus::ALL.map(|s| (s.value(), s.help())), want);
        assert_eq!(
            LearnStatus::ALL[4..],
            [NoDials, Unsure, NoRoundDial, NoCockpit, NoPicture, NotWritten].map(LearnStatus::Failed)
        );
    }

    #[test]
    fn scrim_rows_round_trip_within_their_ranges() {
        let mut cfg = AppConfig::default();
        for row in SCRIM_ROWS {
            for v in [row.min, (row.min + row.max) * 0.5, row.max] {
                (row.set)(&mut cfg, v);
                assert!(((row.get)(&cfg) - v).abs() <= row.step, "{} at {v}", row.label);
            }
        }
    }

    #[test]
    fn scrim_rows_start_from_the_phase_8_defaults() {
        let cfg = AppConfig::default();
        for row in SCRIM_ROWS {
            let v = (row.get)(&cfg);
            assert!(
                v >= row.min && v <= row.max,
                "{} default {v} outside its range",
                row.label
            );
        }
    }

    #[test]
    fn every_notice_is_distinct() {
        let all = [
            CameraApply::NextLaunch,
            CameraApply::Applied,
            CameraApply::Unavailable,
            CameraApply::PatchOff,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.notice(), b.notice());
            }
        }
    }
}
