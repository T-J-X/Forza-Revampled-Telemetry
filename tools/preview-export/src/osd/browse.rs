//! Opt-in menu checks for the dashboards this build actually offers.
//! Each selection starts on a neighbour, so setting a config key alone cannot pass.
use super::{press, OsdState, Result, STATES};
use fh6_clusters::{catalog, housing};
use fh6_core::AppConfig;
use fh6_kit::View;
use fh6_osd::model::{self, RowId, Tab};
use fh6_osd::nav::{LEFT, RIGHT};
use fh6_osd::OsdHost;
use std::time::Duration;

pub(super) enum Request {
    State(&'static OsdState),
    Browse(&'static catalog::CatalogEntry),
}

/// Preserve the standard page, ordering and substring filters. Only an explicit
/// `browse:` request runs the catalogue check or writes a dashboard-named image.
pub(super) fn requests(only: Option<&str>) -> Result<Vec<Request>> {
    let Some(name) = only.and_then(|s| s.strip_prefix("browse:")) else {
        return Ok(STATES
            .iter()
            .filter(|s| only.is_none_or(|o| s.name.contains(o)))
            .map(Request::State)
            .collect());
    };
    let menu = catalog::shipped();
    if menu.len() < 2 {
        return Err("carousel navigation needs at least two selectable dashboards".into());
    }
    if name.eq_ignore_ascii_case("all") {
        return Ok(menu.iter().copied().map(Request::Browse).collect());
    }
    let entry = catalog::find(name).ok_or_else(|| format!("unknown dashboard {name:?}"))?;
    if !catalog::is_shipped(entry.theme) {
        return Err(format!("{} is absent from this build's carousel", entry.display).into());
    }
    Ok(vec![Request::Browse(entry)])
}

fn focus(host: &mut OsdHost, cfg: &AppConfig, row: RowId) -> Result<()> {
    if !Tab::ALL.into_iter().any(|tab| host.focus_row(tab, row, cfg)) {
        return Err(format!("no menu tab offers {row:?} for {:?}", cfg.cockpit_hud_style).into());
    }
    Ok(())
}

fn tap(host: &mut OsdHost, cfg: &mut AppConfig, t: u64, button: u16) {
    press(host, cfg, t, button, button);
    press(host, cfg, t + 30, 0, 0);
}

/// Check both navigation directions and, where offered, the outside-frame switch.
/// Leave the requested card focused and the original housing setting visible.
pub(super) fn select(host: &mut OsdHost, cfg: &mut AppConfig, entry: &catalog::CatalogEntry) -> Result<Duration> {
    let menu = catalog::shipped();
    let count = menu.len();
    let key = entry.theme;
    let index = menu
        .iter()
        .position(|e| e.theme == key)
        .ok_or("absent carousel entry")?;
    let previous = menu[(index + count - 1) % count].theme;
    let next = menu[(index + 1) % count].theme;
    cfg.cockpit_hud_style = previous;
    host.open(cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
    focus(host, cfg, RowId::Cluster)?;
    for (t, button, expected) in [(100, RIGHT, key), (450, RIGHT, next), (800, LEFT, key)] {
        tap(host, cfg, t, button);
        let selected = model::theme_for_view(cfg, host.edit_view());
        if selected != expected || cfg.cockpit_hud_style != expected {
            return Err(format!("carousel for {key:?} expected {expected:?}, selected {selected:?}").into());
        }
    }
    if let Some(default) = housing::default_for(key) {
        focus(host, cfg, RowId::Housing)?;
        for (t, expected) in [(0, default), (1150, !default), (1500, default)] {
            if t != 0 {
                tap(host, cfg, t, RIGHT);
            }
            if model::toggle_value(RowId::Housing, cfg, View::Cockpit) != expected
                || housing::shown(cfg, key) != expected
                || cfg.cockpit_hud_style != key
            {
                return Err(format!("outside frame for {key:?} expected {expected} at {t} ms").into());
            }
        }
        focus(host, cfg, RowId::Cluster)?;
        println!("OSD {key:?} outside frame {default} -> {} -> {default}", !default);
    }
    println!("OSD carousel {previous:?} -> {key:?} -> {next:?} -> {key:?} ({count} choices)");
    Ok(Duration::from_millis(2000))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osd::{review_config, review_host};
    use fh6_kit::Tokens;

    #[test]
    fn every_selectable_dash_can_be_reached_and_reselected_including_wraparound() {
        let cases = requests(Some("browse:all")).unwrap();
        assert_eq!(cases.len(), catalog::shipped().len());
        for case in cases {
            let Request::Browse(entry) = case else {
                panic!("expected a catalogue entry")
            };
            let mut cfg = review_config();
            let mut host = review_host(&Tokens::default());
            select(&mut host, &mut cfg, entry).unwrap();
            assert_eq!(cfg.cockpit_hud_style, entry.theme);
            assert_eq!(
                housing::shown(&cfg, entry.theme),
                housing::default_for(entry.theme).unwrap_or(false)
            );
            for name in [entry.theme.name(), entry.snake, entry.display] {
                let single = requests(Some(&format!("browse:{name}"))).unwrap();
                assert!(matches!(single.as_slice(), [Request::Browse(e)] if e.theme == entry.theme));
            }
        }
    }

    #[test]
    fn browsing_is_opt_in_and_rejects_unknown_or_unavailable_choices() {
        assert_eq!(requests(None).unwrap().len(), STATES.len());
        let filtered = requests(Some("01_cluster_carousel")).unwrap();
        assert!(matches!(filtered.as_slice(), [Request::State(s)] if s.name == "01_cluster_carousel"));
        assert!(requests(Some("browse:")).is_err());
        assert!(requests(Some("browse:../unknown")).is_err());
        for entry in catalog::CATALOG.iter().filter(|e| !catalog::is_shipped(e.theme)) {
            assert!(requests(Some(&format!("browse:{}", entry.snake))).is_err());
        }
    }
}
