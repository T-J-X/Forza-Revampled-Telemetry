//! Where a dash is drawn, and where its cover goes.
//!
//! Every host builds its layout here: the overlay, the OSD's live view, the preview and bench
//! tools and the test harness. Most dashes sit at the view's own anchor
//! ([`Layout::from_config`]). A raised head-up display ([`Views::raised_hud`]) sits higher, on the
//! sightline, and only the catalog knows which dash that is. `tests/placement_gate.rs` fails when
//! a host builds a layout or a cover any other way.
//!
//! [`Views::raised_hud`]: crate::catalog::Views::raised_hud
use crate::catalog;
use fh6_core::{AppConfig, ClusterTheme, ScrimFit};
use fh6_kit::tokens::LayoutTokens;
use fh6_kit::{Layout, Tokens, Vec2, View};

/// How far `theme` sits from the driver's own anchor for `view` (px at 4K, y down): the way from
/// the cockpit anchor up to the raised one for a raised head-up display in the cockpit, nothing
/// for every other dash and view.
///
/// It is a move, not a place, so a driver's own anchor, height and scale count as they do for
/// every other dash.
#[must_use]
pub fn offset(theme: ClusterTheme, tokens: &LayoutTokens, view: View) -> Vec2 {
    if view == View::Cockpit && catalog::entry(theme).is_some_and(|e| e.views.raised_hud) {
        tokens.raised_anchor - tokens.cockpit_anchor
    } else {
        Vec2::ZERO
    }
}

/// The layout `theme` is drawn with in `view`: the driver's anchor, height and scale from
/// `config`, the dash's own [`offset`] on top, and the envelope kept on the screen.
#[must_use]
pub fn layout(theme: ClusterTheme, config: &AppConfig, tokens: &Tokens, view: View, target: (u32, u32)) -> Layout {
    Layout::from_config_offset(config, tokens, view, target, offset(theme, &tokens.layout, view))
}

/// The scrim to draw with [`layout`]'s layout. It covers the same part of the screen whichever
/// dash is shown, because the factory dials it hides stay where they are: a raised dash moves up
/// and its scrim does not.
///
/// A host then holds a plate on the dials with [`fh6_kit::scrim::pinned`] and gives it room for the
/// dash with [`Placed::scrim`](crate::binnacle::Placed::scrim), in that order: `pinned` sets where
/// the plate goes, and what comes before it moves the dome.
#[must_use]
pub fn scrim(theme: ClusterTheme, config: &AppConfig, tokens: &Tokens, view: View, target: (u32, u32)) -> ScrimFit {
    let fit = ScrimFit::from_config(config, view.fit_view());
    let drawn = layout(theme, config, tokens, view, target);
    // The two anchors as they ended up on the screen: near its edge a dash is raised by less.
    let back = (Layout::from_config(config, tokens, view, target).anchor - drawn.anchor) * drawn.scale.recip();
    fit.shifted(back.x, back.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binnacle;
    use crate::catalog::CATALOG;
    use fh6_core::FitView;
    use fh6_kit::scrim::{bounds, pinned};
    use fh6_kit::vec2;

    const VIEWS: [View; 3] = [View::Cockpit, View::Hood, View::Chase];
    const TARGETS: [(u32, u32); 3] = [(3840, 2160), (1920, 1080), (5120, 1440)];

    /// Configs a driver can have: the default, a moved and shrunk dash, and the two ends of the
    /// height and scale rows.
    fn configs() -> [AppConfig; 4] {
        let base = AppConfig::default();
        [
            base.clone(),
            AppConfig {
                cockpit_anchor_x: 1980,
                cockpit_anchor_y: 1790,
                cockpit_height_offset_px: 55.0,
                cluster_scale: 0.85,
                ..base.clone()
            },
            AppConfig {
                cockpit_height_offset_px: 240.0,
                cluster_scale: 1.4,
                ..base.clone()
            },
            AppConfig {
                cockpit_height_offset_px: -240.0,
                cluster_scale: 1.4,
                ..base
            },
        ]
    }

    #[test]
    fn only_a_raised_head_up_display_moves_and_only_in_the_cockpit() {
        let tokens = Tokens::default();
        let mut raised = 0;
        for row in &CATALOG {
            for view in VIEWS {
                let up = offset(row.theme, &tokens.layout, view);
                let moves = row.views.raised_hud && view == View::Cockpit;
                raised += u32::from(moves);
                assert_eq!(
                    up,
                    if moves { vec2(0.0, -240.0) } else { Vec2::ZERO },
                    "{} in {view:?}",
                    row.display
                );
                if !moves {
                    for (cfg, target) in configs().iter().zip(TARGETS.iter().cycle()) {
                        assert_eq!(
                            layout(row.theme, cfg, &tokens, view, *target),
                            Layout::from_config(cfg, &tokens, view, *target)
                        );
                        assert_eq!(
                            scrim(row.theme, cfg, &tokens, view, *target),
                            ScrimFit::from_config(cfg, view.fit_view())
                        );
                    }
                }
            }
        }
        assert_eq!(raised, 1, "WindshieldHud is the catalog's one raised dash");
    }

    #[test]
    fn the_raised_dash_sits_240_px_above_the_drivers_own_place() {
        let tokens = Tokens::default();
        let default = layout(
            ClusterTheme::WindshieldHud,
            &AppConfig::default(),
            &tokens,
            View::Cockpit,
            (3840, 2160),
        );
        assert_eq!(default.anchor, tokens.layout.raised_anchor);
        // The driver's anchor, height and scale all count, at every resolution.
        let [_, moved, ..] = configs();
        for target in TARGETS {
            let k = target.1 as f32 / 2160.0;
            let own = Layout::from_config(&moved, &tokens, View::Cockpit, target);
            let up = layout(ClusterTheme::WindshieldHud, &moved, &tokens, View::Cockpit, target);
            assert!((own.anchor.y - up.anchor.y - 240.0 * k).abs() < 1e-3, "at {target:?}");
            assert_eq!(
                (up.anchor.x, up.scale, up.height_offset),
                (own.anchor.x, own.scale, own.height_offset),
                "at {target:?}"
            );
        }
    }

    #[test]
    fn the_raised_dash_stays_on_the_screen() {
        let tokens = Tokens::default();
        for cfg in &configs() {
            for target in TARGETS {
                let l = layout(ClusterTheme::WindshieldHud, cfg, &tokens, View::Cockpit, target);
                let (top, bottom) = (l.to_target(l.envelope.min), l.to_target(l.envelope.max));
                assert!(top.y >= l.safe.min.y - 0.01, "{target:?}: {top:?}");
                assert!(bottom.y <= l.safe.max.y + 0.01, "{target:?}: {bottom:?}");
            }
        }
        // Lowered as far as it goes and at the largest scale, every dash rests on the bottom of the
        // safe zone, a raised one too: the raise is counted before the anchor is clamped.
        let [.., lowest] = configs();
        for theme in [ClusterTheme::BoschDdu, ClusterTheme::WindshieldHud] {
            let l = layout(theme, &lowest, &tokens, View::Cockpit, (3840, 2160));
            assert_eq!(l.anchor.y, 1448.0, "{theme}");
            assert!((l.to_target(l.envelope.max).y - l.safe.max.y).abs() < 0.01, "{theme}");
        }
    }

    #[test]
    fn the_cover_stays_on_the_factory_dials_when_the_dash_is_raised() {
        let tokens = Tokens::default();
        for cfg in &configs() {
            for target in TARGETS {
                let at = |theme| {
                    let l = layout(theme, cfg, &tokens, View::Cockpit, target);
                    let s = pinned(scrim(theme, cfg, &tokens, View::Cockpit, target), &l);
                    let centre = l.to_target(vec2(s.center.0, s.center.1));
                    let void = l.to_target(vec2(s.center.0, s.void_top));
                    (centre, void, s.semi_axes.0 * l.scale, s.opacity)
                };
                let (own, raised) = (at(ClusterTheme::BoschDdu), at(ClusterTheme::WindshieldHud));
                assert!((own.0 - raised.0).length() < 0.01, "{target:?}: {own:?} {raised:?}");
                assert!((own.1 - raised.1).length() < 0.01, "{target:?}: {own:?} {raised:?}");
                assert_eq!((own.2, own.3), (raised.2, raised.3), "{target:?}");
            }
        }
    }

    #[test]
    fn the_plate_stays_on_the_factory_dials_when_the_dash_is_raised() {
        let tokens = Tokens::default();
        for cfg in &configs() {
            for target in TARGETS {
                // Where the plate's corners and its soft black land on the screen.
                let at = |theme, hold: bool| {
                    let own = layout(theme, cfg, &tokens, View::Cockpit, target);
                    let placed = binnacle::place(theme, cfg, own);
                    assert_eq!(placed.layout, own, "{theme} floats above the binnacle");
                    let fit = scrim(theme, cfg, &tokens, View::Cockpit, target);
                    let fit = placed.scrim(if hold { pinned(fit, &own) } else { fit });
                    let plate = bounds(&fit);
                    (own.to_target(plate.min), own.to_target(plate.max))
                };
                // Pinned, it lies on the same dials as with the dash at the driver's own place. A
                // host that forgets to pin it still gets the plate that dash would have had.
                let own = Layout::from_config(cfg, &tokens, View::Cockpit, target);
                let fit = ScrimFit::from_config(cfg, FitView::Cockpit);
                for (hold, fit) in [(true, pinned(fit, &own)), (false, fit)] {
                    let plate = bounds(&fit);
                    let want = (own.to_target(plate.min), own.to_target(plate.max));
                    let got = at(ClusterTheme::WindshieldHud, hold);
                    assert!((got.0 - want.0).length() < 0.02, "{target:?} {hold}: {got:?} {want:?}");
                    assert!((got.1 - want.1).length() < 0.02, "{target:?} {hold}: {got:?} {want:?}");
                }
            }
        }
    }
}
