//! fh6-osd: the controller-first Liquid Glass OSD.
//!
//! A full-screen settings menu drawn with the render kit: the live cluster (the real selected
//! cluster, driven by the live dyno while the game is paused) beside a glass control panel
//! with six tabs. Every change is applied to the live view at once and saved to
//! `config.json` in the background. Navigation uses only the D-pad, LB/RB, View and Menu:
//! A, B, X and Y belong to the manual gearbox and are stripped before any input is read.
//!
//! - [`model`]: tabs, rows and how each one edits `AppConfig`.
//! - [`nav`]: the input state machine (browse, keyboard, remap); [`hold`]: how a held direction
//!   repeats.
//! - [`draw`] and [`host`]: kit drawing and the render-loop glue; [`drive`]: the rendered
//!   driving position beside the camera rows.
//! - [`pause`]: auto-pause (ESC on open mid-race) behind a [`pause::KeyboardInjector`].
//! - [`saver`]: debounced background saves.
//! - [`fit`]: the seam to the cockpit-fit backend (camera files, scrim rows).
//! - [`revs`]: the seam to the car-aware revs backend (the current car's redline and shift
//!   point, learned or the driver's own).
#![forbid(unsafe_code)]

pub mod anim;
pub mod draw;
pub mod drive;
pub mod dyno;
pub mod fit;
pub mod hold;
pub mod host;
pub mod keyboard;
pub mod model;
pub mod nav;
pub mod palette_edit;
pub mod pause;
pub mod remap;
pub mod revs;
pub mod saver;

pub use draw::{Frame, LiveStatus};
pub use dyno::{DynoShow, LiveDynoGenerator};
pub use fit::{Acts, CameraApply, CockpitFit, ConfigOnlyFit, FitRow, LearnFailure, LearnStatus, SCRIM_ROWS};
pub use host::OsdHost;
pub use model::{theme_for_view, Tab};
pub use nav::{Mode, NavInput, NavOutput, OsdController};
pub use pause::{AutoPause, KeyboardInjector, MockInjector, NullInjector, PauseInputs, VK_ESCAPE};
pub use revs::{
    CarRevsView, FixedRevs, LiveRevs, NoRevs, RevsBackend, RevsEdit, RevsMode, RevsNow, RevsStore, RevsView,
};
pub use saver::ConfigSaver;
