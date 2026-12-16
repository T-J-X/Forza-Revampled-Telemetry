//! The rendered hardware: plate v5.1 from `assets/clusters/pagani_horologerie/` (recipe
//! `tools/asset-forge/src/recipes/pagani_horologerie.rs`, Tools · Asset check PASS 2026-12-16,
//! Check 4), loaded once at startup. Each part has three keys: `_k0` at the virtual light's rest
//! azimuth (−135°) and `_k1` / `_k2` at its swing (−160°, −110°), cross-faded by
//! [`light_weights`]. The plate covers the cockpit envelope at 1:1 (1440 × 560 from
//! [`geom::ORIGIN`]); each sprite is a square frame with its pivot at the centre. Every part has a
//! procedural fallback, so the dash draws without `assets/`.

use super::geom::{self, b, br};
use fh6_kit::cluster::Setup;
use fh6_kit::{Rect, Vec2};

/// Keys of each sprite: rest, then the light's swing to each side.
pub const KEYS: usize = 3;
/// The light's rest azimuth and its swing (degrees, screen convention; ASSETS.md key azimuths).
pub const REST_DEG: f32 = -135.0;
/// The swing: `_k1` at −160°, `_k2` at −110°.
pub const SWING_DEG: f32 = 25.0;

/// The folder under `assets/clusters/`.
const DIR: &str = "pagani_horologerie";
/// File stems; the key's digit and `.png` follow.
const PLATE: &str = "plate_cockpit_k";
const NEEDLE: &str = "needle_k";
const HUB: &str = "hub_k";
/// The hub sprite's side (px): plate v6, the dome 0.17 of the dial's outer ring (Lead · Design R3).
pub const HUB_SIDE: f32 = 80.0;
const CROWN: &str = "crown_wheel_k";
const BRIDGE: &str = "port_bridge_k";

/// One part's three keys (`None` where a file is missing).
pub type Keys = [Option<fh6_kit::ImageId>; KEYS];

/// The loaded sprites.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sprites {
    /// The binnacle plate: crescent, screen recess, logo plaque, both dials' collars, rims,
    /// faces, cones and portholes.
    pub plate: Keys,
    /// The needle's blade and counterweight (to 0.92 R), pivot at the centre; turned.
    pub needle: Keys,
    /// The needle's hub dome, drawn unturned over the blade so its highlight stays with the
    /// key light (R1 gate, OOP3: baked into the needle, it turned with the needle).
    pub hub: Keys,
    /// The porthole's 30-tooth crown wheel, the part that turns.
    pub crown: Keys,
    /// The porthole bridge (screws and jewel), drawn above the wheel.
    pub bridge: Keys,
}

/// Loads `assets/clusters/pagani_horologerie/<stem><k>.png` when the assets folder holds it.
fn load(setup: &mut Setup<'_>, stem: &str, k: usize) -> Option<fh6_kit::ImageId> {
    let path = setup.assets?.join("clusters").join(DIR).join(format!("{stem}{k}.png"));
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every part has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a PaganiHorologerie asset did not load");
            None
        }
    }
}

impl Sprites {
    /// Loads every key of every part, once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut s = Self::default();
        for k in 0..KEYS {
            s.plate[k] = load(setup, PLATE, k);
            s.needle[k] = load(setup, NEEDLE, k);
            s.hub[k] = load(setup, HUB, k);
            s.crown[k] = load(setup, CROWN, k);
            s.bridge[k] = load(setup, BRIDGE, k);
        }
        s
    }
}

/// Where the plate goes: the whole envelope, 1:1.
#[must_use]
pub fn plate_rect() -> Rect {
    br(geom::BOARD)
}

/// A square sprite frame of `side` px centred on the board point `c`.
#[must_use]
pub fn frame(c: [f32; 2], side: f32) -> Rect {
    let h = side / 2.0;
    let centre: Vec2 = b(c);
    Rect::from_xywh(centre.x - h, centre.y - h, side, side)
}

/// The needle frames: the tach's, then the speedometer's.
#[must_use]
pub fn needle_frames() -> [Rect; 2] {
    [
        frame(geom::TACH_C, geom::NEEDLE_SIDE),
        frame(geom::SPEED_C, geom::NEEDLE_SIDE),
    ]
}

/// The hub frames, on the needles' pivots: the tach's, then the speedometer's.
#[must_use]
pub fn hub_frames() -> [Rect; 2] {
    [frame(geom::TACH_C, HUB_SIDE), frame(geom::SPEED_C, HUB_SIDE)]
}

/// The porthole frames (wheel and bridge share them): the tach's, then the speedometer's.
#[must_use]
pub fn port_frames() -> [Rect; 2] {
    [
        frame(geom::port(geom::TACH_C), geom::PORT_SIDE),
        frame(geom::port(geom::SPEED_C), geom::PORT_SIDE),
    ]
}

/// Weights of the keys (rest, −25°, +25°) for the virtual light's `angle` (radians). The rest
/// entry is always 1 and only marks the slot; the compositor draws the rest key at 1 minus the
/// swing, so the weights add to one coverage.
#[must_use]
pub fn light_weights(angle: f32) -> [f32; KEYS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_key_carries_the_light_at_rest_and_the_swings_add_up() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let w = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((w[1] - 1.0).abs() < 1e-4 && w[2] == 0.0);
        let w = light_weights((REST_DEG + 2.0 * SWING_DEG).to_radians());
        assert!(w[1] == 0.0 && (w[2] - 1.0).abs() < 1e-4);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn the_frames_match_the_ledger_sizes_and_stay_in_the_envelope() {
        let env = plate_rect();
        assert_eq!(
            (env.width(), env.height()),
            (1440.0, 560.0),
            "plate_cockpit_k*.png is 1440x560"
        );
        for r in needle_frames().into_iter().chain(port_frames()) {
            assert!(r.min.x >= env.min.x && r.max.x <= env.max.x, "{r:?}");
            assert!(r.min.y >= env.min.y && r.max.y <= env.max.y, "{r:?}");
        }
        assert_eq!(needle_frames()[0].width(), 325.0, "needle_k*.png is 325x325");
        assert_eq!(
            port_frames()[1].width(),
            110.0,
            "crown_wheel_k*.png and port_bridge_k*.png are 110x110"
        );
    }

    #[test]
    fn every_ledger_file_exists_at_its_size() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/clusters")
            .join(DIR);
        for (stem, w, h) in [
            (PLATE, 1440, 560),
            (NEEDLE, 325, 325),
            (HUB, 80, 80),
            (CROWN, 110, 110),
            (BRIDGE, 110, 110),
        ] {
            for k in 0..KEYS {
                let path = dir.join(format!("{stem}{k}.png"));
                let bytes = std::fs::read(&path).unwrap_or_default();
                assert!(bytes.len() > 24, "{} missing", path.display());
                // PNG IHDR: width and height, big-endian, at bytes 16..24.
                let size = |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
                assert_eq!((size(16), size(20)), (w, h), "{}", path.display());
            }
        }
    }
}
