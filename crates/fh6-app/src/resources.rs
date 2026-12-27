//! Files the render kit needs at startup: design tokens, the car/brand palette database, the
//! brand logo index, the `assets/` folder (Phase 6 fonts and textures) and the user's `fonts/`
//! folder beside the exe.
use fh6_core::{AppConfig, CarDatabase};
use fh6_kit::logo::{CarBrand, LogoIndex};
use fh6_kit::Tokens;
use std::path::{Path, PathBuf};

/// Tokens file name (in `data/` in the repo, beside `config.json` when deployed).
const TOKENS_FILE: &str = "design_tokens.json";
/// Marker file that identifies an `assets/` folder.
const BRANDS_FILE: &str = "car_brands/car_brands.json";

/// Startup resources for the kit.
#[derive(Debug, Clone)]
pub struct KitResources {
    /// Bound design tokens (defaults when the file is missing or invalid).
    pub tokens: Tokens,
    /// Brand palettes by car ordinal.
    pub cars: CarDatabase,
    /// Which brand logo each car shows (empty when `assets/logos/logos.json` is missing).
    pub logos: LogoIndex,
    /// The `assets/` folder, when found.
    pub assets: Option<PathBuf>,
    /// The user's `fonts/` folder beside the exe, when it exists.
    pub user_fonts: Option<PathBuf>,
}

impl KitResources {
    /// What the logo zone shows for car `ordinal` under `cfg` ([`LogoIndex::zone_brand`]);
    /// `None` when the logo is switched off (`ShowLogo: false`).
    #[must_use]
    pub fn zone_brand(&self, cfg: &AppConfig, ordinal: i32) -> Option<CarBrand> {
        cfg.show_logo
            .then(|| self.logos.zone_brand(&self.cars, ordinal, cfg.logo_zone))
    }

    /// Resolves everything relative to the config file, the exe folder and the working folder.
    #[must_use]
    pub fn resolve(config_path: &Path) -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        let cwd = std::env::current_dir().ok();
        let starts: Vec<PathBuf> = [config_path.parent().map(Path::to_path_buf), exe_dir.clone(), cwd]
            .into_iter()
            .flatten()
            .collect();
        let tokens_path = find_upwards(&starts, |d| {
            [d.join(TOKENS_FILE), d.join("data").join(TOKENS_FILE)]
                .into_iter()
                .find(|p| p.is_file())
        });
        let tokens = match tokens_path.as_deref().map(Tokens::load) {
            Some(Ok(t)) => {
                tracing::info!(version = %t.version, "design tokens loaded");
                t
            }
            Some(Err(err)) => {
                tracing::warn!(error = %err, "design tokens unreadable; using built-in defaults");
                Tokens::default()
            }
            None => {
                tracing::warn!("design_tokens.json not found; using built-in defaults");
                Tokens::default()
            }
        };
        let assets = find_upwards(&starts, |d| {
            let a = d.join("assets");
            a.join(BRANDS_FILE).is_file().then_some(a)
        });
        if assets.is_none() {
            tracing::warn!(
                "assets folder not found (no assets/{BRANDS_FILE} beside the app or above it); every car gets its dash's own palette and the logo zone shows the custom name"
            );
        }
        let cars = match assets.as_ref().map(|a| CarDatabase::load(a.join(BRANDS_FILE))) {
            Some(Ok(cars)) => {
                tracing::info!(cars = cars.len(), brands = cars.brand_count(), "car database loaded");
                cars
            }
            Some(Err(err)) => {
                let cause = std::error::Error::source(&err)
                    .map(ToString::to_string)
                    .unwrap_or_default();
                tracing::warn!(error = %err, %cause, "car database unreadable; every car gets its dash's own palette and no brand logo or name");
                CarDatabase::default()
            }
            None => CarDatabase::default(),
        };
        let logos = match assets.as_deref().map(LogoIndex::load) {
            Some(Ok(index)) => {
                if index.is_empty() {
                    tracing::warn!("brand logo index lists no brands; the logo zone shows the car's brand name, or the custom name");
                } else {
                    tracing::info!(brands = index.len(), "brand logo index loaded");
                }
                index
            }
            Some(Err(err)) => {
                tracing::warn!(
                    error = %err,
                    "brand logo index unreadable; the logo zone shows the car's brand name, or the custom name"
                );
                LogoIndex::default()
            }
            None => LogoIndex::default(),
        };
        let user_fonts = exe_dir.map(|d| d.join("fonts")).filter(|d| d.is_dir());
        Self {
            tokens,
            cars,
            logos,
            assets,
            user_fonts,
        }
    }
}

fn find_upwards(starts: &[PathBuf], probe: impl Fn(&Path) -> Option<PathBuf>) -> Option<PathBuf> {
    starts.iter().flat_map(|s| s.ancestors()).find_map(probe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::LogoZone;

    #[test]
    fn the_logo_zone_shows_the_cars_brand_or_tjx_s_own_logo_as_the_config_asks() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let r = KitResources::resolve(&repo.join("data/config.json"));
        let key = |cfg: &AppConfig, car: i32| {
            r.zone_brand(cfg, car)
                .map(|brand| brand.logo.and_then(|id| r.logos.key(id).map(str::to_owned)))
        };
        let mut cfg = AppConfig::default();
        assert_eq!(key(&cfg, 3667), Some(Some("PORSCHE".into())), "the car that is driven");
        assert_eq!(key(&cfg, 0), Some(None), "no car, no brand");
        cfg.logo_zone = LogoZone::Tjx;
        assert_eq!(key(&cfg, 3667), Some(Some("TJX".into())), "whatever car is driven");
        assert_eq!(key(&cfg, 0), Some(Some("TJX".into())), "and before one is");
        cfg.show_logo = false;
        assert_eq!(key(&cfg, 3667), None, "the logo is switched off");
    }

    #[test]
    fn repo_resources_resolve_from_the_data_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let r = KitResources::resolve(&repo.join("data/config.json"));
        assert!(r.assets.is_some(), "assets/ found from data/config.json");
        assert!(r.cars.brand_count() > 0);
        assert!(!r.logos.is_empty(), "assets/logos/logos.json loads");
        assert!(!r.tokens.family_defaults.is_empty());
    }
}
