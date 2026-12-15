//! Weather a dash can draw, such as rain on its glass, which the driver sets for every dash at
//! once from the OSD (TJS, 2026-11-28: rain "that I can turn on").
//!
//! The choice is the global config key `Weather` (`"Auto"`, `"Clear"` or `"Rain"`, Auto by
//! default), read with [`AppConfig::weather`]. A dash that draws weather:
//!
//! 1. adds itself to [`supported`], one match arm; the OSD shows its "Weather" row only for the
//!    dashes listed there;
//! 2. reads [`rain`] in its `update` (`weather::rain(input.config, ClusterTheme::Mine, wet)`), so
//!    a change applies on the next frame. `wet` is the dash's own reading of the game for Auto,
//!    for example wheels in puddles held for a while (`FH6TelemetryData::wheels_in_puddle`); the game
//!    sends no weather field, so Auto is the dash's call.
//!
//! [`rain`] reads one config field and allocates nothing, cheap enough for every frame.

use fh6_core::config::AppConfig;
use fh6_core::theme::ClusterTheme;
pub use fh6_core::WeatherMode;

/// True when `theme` draws weather (the OSD shows its Weather row).
#[must_use]
pub const fn supported(theme: ClusterTheme) -> bool {
    matches!(theme, ClusterTheme::AmgMbuxSuperscreen)
}

/// The weather `theme` shows under `cfg`: the driver's choice, or `None` for a dash that draws
/// no weather.
#[must_use]
pub fn mode(cfg: &AppConfig, theme: ClusterTheme) -> Option<WeatherMode> {
    supported(theme).then(|| cfg.weather())
}

/// Whether `theme` draws rain under `cfg`: Rain always, Clear never, Auto when `auto_rain` (the
/// dash's own reading of the game). Always false for a dash that draws no weather.
#[must_use]
pub fn rain(cfg: &AppConfig, theme: ClusterTheme, auto_rain: bool) -> bool {
    mode(cfg, theme).is_some_and(|m| m.rain(auto_rain))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_superscreen_draws_weather_and_follows_the_choice() {
        let mut cfg = AppConfig::default();
        let t = ClusterTheme::AmgMbuxSuperscreen;
        assert!(supported(t));
        assert_eq!(mode(&cfg, t), Some(WeatherMode::Auto));
        assert!(rain(&cfg, t, true) && !rain(&cfg, t, false), "Auto follows the dash");
        cfg.weather = WeatherMode::Rain;
        assert!(rain(&cfg, t, false), "Rain turns it on");
        cfg.weather = WeatherMode::Clear;
        assert!(!rain(&cfg, t, true), "Clear turns it off");
    }

    #[test]
    fn a_dash_without_weather_never_rains() {
        let cfg = AppConfig {
            weather: WeatherMode::Rain,
            ..AppConfig::default()
        };
        for t in [ClusterTheme::BoschDdu, ClusterTheme::AmgMbuxClassic] {
            assert!(!supported(t));
            assert_eq!(mode(&cfg, t), None);
            assert!(!rain(&cfg, t, true), "{t:?}");
        }
    }
}
