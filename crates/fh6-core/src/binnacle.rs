//! How a dash goes into the car's own binnacle: what it asks for ([`DashFace`]) and, when the
//! opening is large enough for its figures, where it sits at which size ([`DashFace::set_into`]).
//! `docs/design/SCRIM_FIT.md` §2c.
//!
//! Lengths are 4K reference px on the screen, or the dash's local units, which are the same at
//! scale 1.
use crate::config::AppConfig;
use crate::fit::{opening, SCREEN_CENTRE};

/// Black glass past a dash's outermost mark (4K px on the screen, at any scale).
pub const GLASS_CLEAR_PX: f32 = 12.0;
/// The least carbon shown round the glass or the own case of a dash in the binnacle (4K px).
pub const CARBON_PX: f32 = 20.0;
/// The carbon a plate that grows round a dash shows past its glass or case (4K px): enough for a
/// fastener in each corner.
pub const CARBON_ROUND_PX: f32 = 24.0;
/// A scale this close to the least one still counts: 1% is under the glance gate's own spread.
const NEAR_ENOUGH: f32 = 0.99;

/// What a dash asks of the binnacle in the cockpit view, in its local units around the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashFace {
    /// Everything it lights, its logo and driver name included: `(x0, y0, x1, y1)`.
    pub marks: (f32, f32, f32, f32),
    /// The smallest scale at which its gear and every live figure pass the glance gate (the
    /// tokens' `accessibility.blurGate`), measured on its review renders.
    pub least_scale: f32,
    /// It draws its own case, so it sits straight on the carbon with no glass round it.
    pub own_case: bool,
}

/// Whether `cfg` hides the factory dials in full, under a plate of carbon or black: only then is the
/// dash set into the plate. Over a display that is only dimmed it keeps its own place.
#[must_use]
pub fn dials_covered(cfg: &AppConfig) -> bool {
    cfg.oem_dash_style.is_plate() && cfg.oem_dash_opaque_pct >= 100
}

/// How dark a dimmed display is at the least while a dash stands over it: black, but for a rest that
/// 8 bits round away. At 70% black the car's speed still stands between ours, and at 95% the
/// Subaru's numerals stood at 5 of 255 levels between a Porsche's bezels. With the screen in HDR
/// mode Windows blends in linear light, where 95% black leaves 63 of 255 of white and 99% still 25
/// (change panel, 2026-12-23).
pub const DIM_LEAST: f32 = 0.999;

/// The black over the car's display under a dash, for a cover of `strength` (0 to 1): from
/// [`DIM_LEAST`] just above 0 to all of it at 1. 0 stays 0: no cover.
#[must_use]
pub fn dimmed(strength: f32) -> f32 {
    if strength > 0.0 {
        DIM_LEAST + (1.0 - DIM_LEAST) * strength.min(1.0)
    } else {
        0.0
    }
}

/// Where a dash sits in a binnacle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inset {
    /// Its anchor on the 4K reference screen.
    pub anchor: (f32, f32),
    /// Its scale.
    pub scale: f32,
}

impl DashFace {
    /// The black glass between its marks and the carbon (4K px): none round its own case.
    #[must_use]
    pub fn clear_px(&self) -> f32 {
        if self.own_case {
            0.0
        } else {
            GLASS_CLEAR_PX
        }
    }

    /// The dash set into `opening`, the body of the car's plate (`(x0, y0, x1, y1)`, 4K px): as
    /// large as its width allows, at most its own size, with [`CARBON_PX`] of carbon round it, on
    /// the screen's centre line as far as the opening reaches. A taller plate holds it in the
    /// middle of its height; a shorter one grows down to it (`ScrimFit::holding`), as far as
    /// `lowest`, which none of the dash's marks passes (the glass and the carbon under them may).
    /// `None` when that would make a live figure too small to read.
    #[must_use]
    pub fn set_into(&self, opening: (f32, f32, f32, f32), lowest: f32) -> Option<Inset> {
        let (mx0, my0, mx1, my1) = self.marks;
        let (ox0, oy0, ox1, oy1) = opening;
        let (w, h) = (mx1 - mx0, my1 - my0);
        // `min` and `max` below would drop a NaN without a word.
        let finite = [ox0, oy0, ox1, oy1, w, h, lowest, self.least_scale]
            .iter()
            .all(|v| v.is_finite());
        if !finite || w < 1.0 || h < 1.0 {
            return None;
        }
        let edge = self.clear_px() + CARBON_PX;
        let scale = ((ox1 - ox0 - 2.0 * edge) / w).min((lowest - oy0 - edge) / h).min(1.0);
        if scale <= 0.0 || scale < NEAR_ENOUGH * self.least_scale {
            return None;
        }
        // The scale is positive and fits the width, so the bounds below are in order; `max` and
        // `min` instead of `clamp` keep a rounding error from panicking.
        let reach = edge + 0.5 * w * scale;
        let cx = SCREEN_CENTRE.0.min(ox1 - reach).max(ox0 + reach);
        let foot = oy1.max(oy0 + h * scale + 2.0 * edge).min(lowest + edge);
        let cy = 0.5 * (oy0 + foot);
        Some(Inset {
            anchor: (cx - 0.5 * (mx0 + mx1) * scale, cy - 0.5 * (my0 + my1) * scale),
            scale,
        })
    }

    /// The dash set into the binnacle of the car `cfg` describes. `None` when the car has no fit,
    /// when no plate covers its dials (they would show round the dash), or when the opening is
    /// too small: the dash then keeps its own placement. `lowest` is as in
    /// [`DashFace::set_into`].
    #[must_use]
    pub fn in_binnacle(&self, cfg: &AppConfig, lowest: f32) -> Option<Inset> {
        if !dials_covered(cfg) {
            return None;
        }
        self.set_into(opening(cfg)?, lowest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ScrimStyle;
    use crate::stencil::{GaugeShape, Stencil};

    /// Liquid Glass's bounds, a wide dash.
    const FACE: DashFace = DashFace {
        marks: (-696.0, -364.0, 697.0, 226.0),
        least_scale: 0.52,
        own_case: false,
    };
    /// The bottom of the default safe zone on a 4K screen.
    const LOWEST: f32 = 2120.0;

    #[test]
    fn a_dimmed_display_is_never_lighter_than_nothing_can_be_read_on() {
        assert_eq!((dimmed(0.0), dimmed(-1.0), dimmed(f32::NAN)), (0.0, 0.0, 0.0));
        assert_eq!((dimmed(1.0), dimmed(7.0)), (1.0, 1.0));
        // White under it stays below 4 of 255, blended in linear light too.
        assert!((1.0 - dimmed(0.01)) * 12.92 * 255.0 < 4.0);
        let steps = (1..=100).map(|pct| dimmed(pct as f32 / 100.0));
        let mut before = DIM_LEAST;
        for black in steps {
            assert!(black > before && black <= 1.0, "{black} after {before}");
            before = black;
        }
    }

    /// The dash's glass (or case) on the screen.
    fn glass(face: &DashFace, at: Inset) -> (f32, f32, f32, f32) {
        let (x0, y0, x1, y1) = face.marks;
        let clear = face.clear_px();
        let on = |v: f32, a: f32| a + v * at.scale;
        (
            on(x0, at.anchor.0) - clear,
            on(y0, at.anchor.1) - clear,
            on(x1, at.anchor.0) + clear,
            on(y1, at.anchor.1) + clear,
        )
    }

    #[test]
    fn the_dash_is_as_large_as_the_opening_allows_with_carbon_all_round() {
        for opening in [
            // A Subaru Legacy's, an Alpine's, a Skyline's (its foot is under the screen), one off
            // to the left and one off to the right.
            (1306.0, 1538.0, 2534.0, 1947.0),
            (1339.0, 1700.0, 2501.0, 2091.0),
            (1078.0, 1645.0, 2762.0, 2206.0),
            (900.0, 1500.0, 1900.0, 2100.0),
            (2000.0, 1500.0, 3000.0, 2100.0),
        ] {
            for face in [FACE, DashFace { own_case: true, ..FACE }] {
                let at = face.set_into(opening, LOWEST).expect("a roomy binnacle");
                let g = glass(&face, at);
                let (left, top, right) = (g.0 - opening.0, g.1 - opening.1, opening.2 - g.2);
                assert!(left.min(top).min(right) >= CARBON_PX - 0.01, "{opening:?}: {g:?}");
                let deepest = LOWEST + face.clear_px();
                assert!(g.3 <= deepest + 0.01, "{opening:?}: {g:?}");
                let fills = left.min(right) < CARBON_PX + 0.01 || deepest - g.3 < 0.01;
                assert!(
                    fills || at.scale == 1.0,
                    "{opening:?}: smaller than it could be, {at:?}"
                );
                // Level in the plate, which reaches down as far as it needs to.
                let foot = opening.3.max(g.3 + CARBON_PX).min(deepest + CARBON_PX);
                assert!(
                    (top - (foot - g.3)).abs() < 0.01,
                    "{opening:?}: {g:?} on a plate to {foot}"
                );
            }
        }
    }

    #[test]
    fn it_sits_on_the_screens_centre_line_where_the_opening_allows() {
        let centre = |at: Inset| at.anchor.0 + 0.5 * (FACE.marks.0 + FACE.marks.2) * at.scale;
        let wide = FACE.set_into((1078.0, 1645.0, 2762.0, 2206.0), LOWEST).unwrap();
        assert!((centre(wide) - SCREEN_CENTRE.0).abs() < 0.01, "{wide:?}");
        let left = FACE.set_into((900.0, 1500.0, 1900.0, 2100.0), LOWEST).unwrap();
        assert!(centre(left) < SCREEN_CENTRE.0, "{left:?}");
    }

    #[test]
    fn a_figure_too_small_to_read_keeps_the_dash_where_it_was() {
        let of_scale = |k: f32| {
            let half = 0.5 * 1393.0 * k + GLASS_CLEAR_PX + CARBON_PX;
            (1920.0 - half, 1500.0, 1920.0 + half, 1800.0)
        };
        assert!(FACE.set_into(of_scale(0.53), LOWEST).is_some());
        assert_eq!(FACE.set_into(of_scale(0.50), LOWEST), None);
        // A wide opening low on the screen has no height for it.
        assert_eq!(FACE.set_into((1000.0, 1850.0, 2840.0, 2100.0), LOWEST), None);
    }

    #[test]
    fn it_never_grows_past_its_own_size() {
        let at = FACE.set_into((200.0, 200.0, 3640.0, 2100.0), LOWEST).unwrap();
        assert_eq!(at.scale, 1.0);
    }

    #[test]
    fn broken_numbers_never_place_a_dash() {
        let nan = f32::NAN;
        let good = (880.0, 1500.0, 2940.0, 2132.0);
        assert!(FACE.set_into(good, LOWEST).is_some());
        assert_eq!(FACE.set_into(good, nan), None);
        assert_eq!(FACE.set_into((nan, 1500.0, 2500.0, 2100.0), LOWEST), None);
        assert_eq!(
            FACE.set_into((2500.0, 2100.0, 1300.0, 1600.0), LOWEST),
            None,
            "inside out"
        );
        for face in [
            DashFace {
                marks: (0.0, 0.0, 0.0, 0.0),
                ..FACE
            },
            DashFace {
                marks: (nan, nan, nan, nan),
                ..FACE
            },
            DashFace {
                least_scale: nan,
                ..FACE
            },
        ] {
            assert_eq!(face.set_into(good, LOWEST), None, "{face:?}");
        }
        let any = DashFace {
            least_scale: 0.0,
            ..FACE
        };
        assert_eq!(any.set_into((1920.0, 1500.0, 1930.0, 1600.0), LOWEST), None);
    }

    #[test]
    fn only_a_fitted_car_under_an_opaque_plate_takes_the_dash_in() {
        let body = GaugeShape::round_rect(1290.0, 1577.0, 2555.0, 1965.0, 4.0);
        let fitted = AppConfig {
            oem_gauge_shapes: Stencil::from_shapes(&[body]),
            ..AppConfig::default()
        };
        let at = FACE.in_binnacle(&fitted, LOWEST).expect("a fitted car");
        assert_eq!(Some(at), FACE.set_into((1290.0, 1577.0, 2555.0, 1965.0), LOWEST));
        assert_eq!(FACE.in_binnacle(&AppConfig::default(), LOWEST), None, "no fit");
        // The same place whatever the plate is made of, so the dash stays put as the driver steps
        // through the styles.
        for style in ScrimStyle::ALL.into_iter().filter(|s| s.is_plate()) {
            let cfg = AppConfig {
                oem_dash_style: style,
                ..fitted.clone()
            };
            assert_eq!(FACE.in_binnacle(&cfg, LOWEST), Some(at), "{style}");
        }
        for off in [
            AppConfig {
                oem_dash_style: ScrimStyle::Off,
                ..fitted.clone()
            },
            AppConfig {
                oem_dash_style: ScrimStyle::Dome,
                ..fitted.clone()
            },
            AppConfig {
                oem_dash_opaque_pct: 70,
                ..fitted.clone()
            },
        ] {
            assert_eq!(FACE.in_binnacle(&off, LOWEST), None, "{:?}", off.oem_dash_style);
        }
    }
}
