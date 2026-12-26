//! Face light: how bright a recreation dash shows the parts the real car lights all the time.
//!
//! A dash that copies a real display may keep its still print and its metal at the car's own
//! level, above what the house allows for light that never moves on an OLED (TJX, 2026-12-16:
//! "copy the real look over house rules"). Lead · Design's terms for that ask for a way down,
//! which is this setting: the global config key `FaceLight` (`"Real"`, `"Dim"` or `"Dark"`, Real
//! by default). Each choice means the same for every dash (Lead · Design, 2026-12-22):
//!
//! | Choice | Still print | Metal |
//! |---|---|---|
//! | Real | the level its board passed with | as rendered |
//! | Dim | √(Real × Dark) | √(Real × Dark) |
//! | Dark | at most 0.195, and still on | 95th percentile at most 0.195, highlights at most 0.35 |
//!
//! Dim is halfway as the eye sees it: print of 0.75 shows at 0.38 and then 0.195, print of 0.45
//! at 0.30 and then 0.195. A part at 0.195 or less is the same in all three.
//!
//! A dash with a still part over 0.195:
//!
//! 1. is listed in [`supported`], one match arm; the OSD shows its "Face light" row only for the
//!    dashes listed there;
//! 2. reads [`chosen`] in its `update` (`face_light::chosen(input.config, ClusterTheme::Mine)`),
//!    so a change applies on the next frame;
//! 3. draws each still part at [`print`], [`metal`] or [`ground`] of the level its board passed
//!    with, so no dash keeps Dim or Dark numbers of its own.
//!
//! **Live light never changes with it:** the gear, the speed, hands and live figures, the shift
//! and limiter lights, the warning lamps. `tests/dash_gates.rs` holds the list: a dash that is not
//! on it draws the same frame in all three, and one that is on it and has shipped does not.
//!
//! Every level is a relative luminance (0 to 1). Nothing here allocates.

use fh6_core::config::AppConfig;
use fh6_core::theme::ClusterTheme;
pub use fh6_core::FaceLight;

/// The most light a still part has in [`FaceLight::Dark`]: just under the house cap for light
/// that never moves (tokens `motion.idle.staticLumaMaxPct`, 20 %).
pub const STILL_DARK: f32 = 0.195;
/// The most light a highlight on metal has in [`FaceLight::Dark`].
pub const HIGHLIGHT_DARK: f32 = 0.35;

/// True when `theme` has a still part over [`STILL_DARK`], on the recreation terms Lead · Design
/// gave it (the OSD shows its Face light row).
#[must_use]
pub const fn supported(theme: ClusterTheme) -> bool {
    matches!(
        theme,
        ClusterTheme::BugattiTourbillon
            | ClusterTheme::CarplayIsland
            | ClusterTheme::KoenigseggGyro
            | ClusterTheme::LfaV10Nurburgring
            | ClusterTheme::SynthwaveOutrun
            | ClusterTheme::T50Floodlit
    )
}

/// The Face light `theme` shows under `cfg`: the driver's choice, or [`FaceLight::Real`] for a
/// dash that has no such part.
#[must_use]
pub fn chosen(cfg: &AppConfig, theme: ClusterTheme) -> FaceLight {
    if supported(theme) {
        cfg.face_light
    } else {
        FaceLight::Real
    }
}

/// The level of print that never changes and shows at `real` in [`FaceLight::Real`].
#[must_use]
pub fn print(light: FaceLight, real: f32) -> f32 {
    step(light, real, real.min(STILL_DARK))
}

/// What to multiply the light of a rendered metal part by (`Color::WHITE.intensity(..)` as its
/// tint keeps the coverage). `p95` and `peak` are the part's own 95th percentile and brightest
/// highlight as rendered, both measured: one factor for the whole part, so its modelling stays.
#[must_use]
pub fn metal(light: FaceLight, p95: f32, peak: f32) -> f32 {
    let under = |level: f32, cap: f32| if level > cap { cap / level } else { 1.0 };
    step(light, 1.0, under(p95, STILL_DARK).min(under(peak, HIGHLIGHT_DARK)))
}

/// The level of a lit ground that shows at `real` in [`FaceLight::Real`] and goes out to its own
/// `dark` in [`FaceLight::Dark`], where the print on it carries the scale (the LFA's white face).
#[must_use]
pub fn ground(light: FaceLight, real: f32, dark: f32) -> f32 {
    match light {
        FaceLight::Real | FaceLight::Dim => print(light, real),
        FaceLight::Dark => dark.min(real),
    }
}

/// `real`, `dark`, or halfway between them as the eye sees it: their geometric mean.
fn step(light: FaceLight, real: f32, dark: f32) -> f32 {
    match light {
        FaceLight::Real => real,
        FaceLight::Dim => (real * dark).sqrt(),
        FaceLight::Dark => dark,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTED: [ClusterTheme; 6] = [
        ClusterTheme::BugattiTourbillon,
        ClusterTheme::CarplayIsland,
        ClusterTheme::KoenigseggGyro,
        ClusterTheme::LfaV10Nurburgring,
        ClusterTheme::SynthwaveOutrun,
        ClusterTheme::T50Floodlit,
    ];

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.005
    }

    #[test]
    fn print_has_the_levels_lead_design_ruled() {
        for (real, dim) in [(0.75, 0.38), (0.62, 0.35), (0.45, 0.30)] {
            assert_eq!(print(FaceLight::Real, real), real, "bit for bit");
            assert!(close(print(FaceLight::Dim, real), dim), "{real}");
            assert_eq!(print(FaceLight::Dark, real), STILL_DARK);
        }
    }

    #[test]
    fn dim_lies_between_the_two_and_dark_never_switches_print_off() {
        for i in 1..=100 {
            let real = i as f32 / 100.0;
            let [r, dim, dark] = FaceLight::ALL.map(|l| print(l, real));
            assert!(dark > 0.0 && dark <= STILL_DARK, "{real}: {dark}");
            if real > STILL_DARK {
                assert!(r > dim && dim > dark, "{real}: {r} {dim} {dark}");
            } else {
                assert!(close(dim, r) && dark == r, "{real} is under the house level: unchanged");
            }
        }
    }

    #[test]
    fn metal_keeps_its_modelling_and_dark_meets_both_caps() {
        // The recreation terms at their limits: base 0.30, highlights 0.75.
        for (p95, peak) in [(0.30, 0.75), (0.30, 0.36), (0.12, 0.75), (0.28, 0.30)] {
            assert_eq!(metal(FaceLight::Real, p95, peak), 1.0, "as rendered");
            let dark = metal(FaceLight::Dark, p95, peak);
            assert!(dark < 1.0 && dark > 0.0);
            assert!(p95 * dark <= STILL_DARK + 1e-6, "{p95} {peak}");
            assert!(peak * dark <= HIGHLIGHT_DARK + 1e-6, "{p95} {peak}");
            let dim = metal(FaceLight::Dim, p95, peak);
            assert!((dim * dim - dark).abs() < 1e-6, "one step, twice");
        }
        for light in FaceLight::ALL {
            assert_eq!(metal(light, 0.15, 0.30), 1.0, "under both caps: unchanged");
            assert_eq!(metal(light, 0.0, 0.0), 1.0, "a black part");
        }
    }

    #[test]
    fn a_lit_ground_goes_out_in_dark() {
        // The LFA's white face, as its board passed.
        assert_eq!(ground(FaceLight::Real, 0.721, 0.012), 0.721);
        assert!(
            close(ground(FaceLight::Dim, 0.721, 0.012), 0.375),
            "Dim is the print rule"
        );
        assert_eq!(ground(FaceLight::Dark, 0.721, 0.012), 0.012);
        assert_eq!(ground(FaceLight::Dark, 0.01, 0.012), 0.01, "never brighter than Real");
    }

    #[test]
    fn only_a_listed_dash_follows_the_choice() {
        for light in FaceLight::ALL {
            let cfg = AppConfig {
                face_light: light,
                ..AppConfig::default()
            };
            for theme in LISTED {
                assert!(supported(theme));
                assert_eq!(chosen(&cfg, theme), light, "{theme}");
            }
            for theme in [ClusterTheme::LiquidGlass, ClusterTheme::BoschDdu] {
                assert!(!supported(theme));
                assert_eq!(chosen(&cfg, theme), FaceLight::Real, "{theme}");
            }
        }
    }
}
