//! fh6-core: Core data models, telemetry parser, config, and state machines for FH6 WheelDash.
#![forbid(unsafe_code)]

pub mod atomic_file;
pub mod binnacle;
pub mod camera_status;
pub mod capture;
pub mod cars;
pub mod config;
pub mod config_watch;
pub mod fit;
pub mod gauge_learn;
pub mod oled_care;
pub mod profiles;
mod serde_str;
pub mod shift_learn;
pub mod shift_sim;
pub mod stencil;
pub mod telemetry;
pub mod theme;
pub mod trail;
pub mod trip;
pub mod udp;
pub mod visibility;

pub use binnacle::{DashFace, Inset};
pub use camera_status::{CameraPatchHandle, CameraPatchState, CameraPatchStatus, CameraRequest};
pub use capture::{PacketCapture, PacketTap};
pub use cars::{BrandPalette, CarDatabase, CarDatabaseError, CarEntry};
pub use config::{
    AppConfig, CharmId, CharmSwing, ColorMode, FaceLight, LimiterStyle, LogoZone, ParseSettingError, PowerUnit,
    SafeZone, ScrimStyle, SpeedUnit, TelemetryPorts, WeatherMode,
};
pub use config_watch::{ConfigHandle, ConfigWatcher};
pub use fit::{FitView, ScrimFit, ViewPlacement};
pub use profiles::{CarProfile, CarProfilesFile, ProfilesHandle};
pub use shift_learn::{
    BuildSignature, CarRevs, LearnedRevs, RevOverrides, ShiftLearner, ShiftPointsFile, ShiftPointsHandle, ShiftSource,
};
pub use stencil::{GaugeShape, Stencil};
pub use telemetry::FH6TelemetryData;
pub use theme::{ClusterTheme, ParseClusterThemeError};
pub use trail::WorldMapTrailBuffer;
pub use trip::{TripComputer, TripTotals};
pub use udp::{TelemetryEngine, TelemetryFrame, TelemetryReader};
pub use visibility::{HideReason, Visibility, VisibilityController, VisibilityInputs};
