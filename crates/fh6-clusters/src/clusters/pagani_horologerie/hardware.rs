//! The rendered hardware: plate v8 and its sprites from `assets/clusters/pagani_horologerie/` (recipe
//! `tools/asset-forge/src/recipes/pagani_horologerie.rs`), loaded once at startup. How a part is lit
//! follows from how it moves:
//!
//! | Part | Files | Keys |
//! |---|---|---|
//! | plate, hub, bearing | `plate_cockpit_k*`, `hub_k*`, `port_bearing_k*` | three: the light at rest (−135°) and at its swing (−160°, −110°), mixed by [`light_weights`] |
//! | needle | `needle_k*` | eight: the light every 45° round it, the two nearest mixed by [`hand_weights`], so its highlight stays on the light's side while it turns |
//! | crown wheel | `crown_wheel_k0` | one, lit evenly from all round, so it can turn freely |
//!
//! The plate covers the cockpit envelope at 1:1; each sprite is a square frame with its pivot at the
//! centre, and the two that turn ship at 2x. The files hold the light the dash shows: metal at the night
//! level, so the Face light setting leaves it alone. Every part has a procedural fallback, so the dash
//! draws without `assets/`.

use super::geom;
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, ImageId, Rect, Vec2};

/// Keys of a part that stands still: rest, then the light's swing to each side.
pub const KEYS: usize = 3;
/// Keys of a hand: the light every 45° round it.
pub const HAND_KEYS: usize = 8;
/// The light's rest azimuth and its swing (degrees, screen convention; ASSETS.md key azimuths).
pub const REST_DEG: f32 = -135.0;
/// The swing: `_k1` at −160°, `_k2` at −110°.
pub const SWING_DEG: f32 = 25.0;

/// The folder under `assets/clusters/`.
const DIR: &str = "pagani_horologerie";
/// File stems; the key's digit and `.png` follow.
const PLATE: &str = "plate_cockpit_k";
const SCREEN: &str = "screen_alone_k";
const NEEDLE: &str = "needle_k";
const HUB: &str = "hub_k";
const WHEEL: &str = "crown_wheel_k";
const BEARING: &str = "port_bearing_k";

/// One part's keys (`None` where a file is missing).
pub type Keys<const N: usize> = [Option<ImageId>; N];

/// The loaded sprites.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sprites {
    /// The binnacle: body, openings, brow, crossbar, buttons, screws and both dials.
    pub plate: Keys<KEYS>,
    /// The screen without the housing: its lip, its crossbar and a rolled edge of its own, black inside.
    pub screen: Keys<KEYS>,
    /// The needle: two bevelled bars joined into a square baton, and its looped counterweight.
    pub needle: Keys<HAND_KEYS>,
    /// The needle's hub, drawn unturned over the blade, so its highlight stays with the light (R1
    /// gate, OOP3: baked into the needle, it turned with the needle).
    pub hub: Keys<KEYS>,
    /// The porthole's wheel, which turns.
    pub wheel: Keys<1>,
    /// What stands over the wheel: its turned collar and the one domed cap on its axis.
    pub bearing: Keys<KEYS>,
}

/// Loads `assets/clusters/pagani_horologerie/<stem><k>.png` for every key, where the assets folder
/// holds it.
fn load<const N: usize>(setup: &mut Setup<'_>, stem: &str) -> Keys<N> {
    let mut keys = [None; N];
    let Some(assets) = setup.assets else { return keys };
    let dir = assets.join("clusters").join(DIR);
    for (k, key) in keys.iter_mut().enumerate() {
        let path = dir.join(format!("{stem}{k}.png"));
        if !path.is_file() {
            continue;
        }
        match setup.images.load_file(setup.device, setup.queue, &path, None) {
            Ok(image) => *key = Some(image),
            // The dash still draws: every part has a procedural fallback.
            Err(error) => {
                tracing::warn!(asset = %path.display(), %error, "a PaganiHorologerie asset did not load");
            }
        }
    }
    keys
}

impl Sprites {
    /// Loads every key of every part, once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            plate: load(setup, PLATE),
            screen: load(setup, SCREEN),
            needle: load(setup, NEEDLE),
            hub: load(setup, HUB),
            wheel: load(setup, WHEEL),
            bearing: load(setup, BEARING),
        }
    }
}

/// Where the plate goes: the whole envelope, 1:1.
#[must_use]
pub fn plate_rect() -> Rect {
    geom::rect(geom::BOARD)
}

/// A square sprite frame of `side` px centred on `c`.
#[must_use]
pub fn frame(c: Vec2, side: f32) -> Rect {
    let half = vec2(side, side) * 0.5;
    Rect::from_points(c - half, c + half)
}

/// The weights of a still part's keys (rest, −25°, +25°) for the virtual light's `angle` (radians).
/// They add up to 1.
#[must_use]
pub fn light_weights(angle: f32) -> [f32; KEYS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0 - d.abs(), (-d).max(0.0), d.max(0.0)]
}

/// The weights of a hand's keys for the light at `angle` and the hand turned by `turn` from 12
/// o'clock (both radians, clockwise): the two renders nearest to the light as the hand meets it. They
/// add up to 1.
#[must_use]
pub fn hand_weights(angle: f32, turn: f32) -> [f32; HAND_KEYS] {
    let mut w = [0.0; HAND_KEYS];
    let place = ((angle - turn).to_degrees() - REST_DEG) / (360.0 / HAND_KEYS as f32);
    if !place.is_finite() {
        w[0] = 1.0;
        return w;
    }
    let place = place.rem_euclid(HAND_KEYS as f32);
    let (lo, share) = (place.floor() as usize % HAND_KEYS, place.fract());
    w[lo] = 1.0 - share;
    w[(lo + 1) % HAND_KEYS] += share;
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::TAU;

    #[test]
    fn a_still_part_mixes_the_rest_key_with_one_swing_key() {
        let near = |w: [f32; KEYS], want: [f32; KEYS]| w.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(near(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]));
        assert!(near(
            light_weights((REST_DEG - SWING_DEG).to_radians()),
            [0.0, 1.0, 0.0]
        ));
        assert!(near(
            light_weights((REST_DEG + 0.5 * SWING_DEG).to_radians()),
            [0.5, 0.0, 0.5]
        ));
        assert!(near(
            light_weights((REST_DEG + 2.0 * SWING_DEG).to_radians()),
            [0.0, 0.0, 1.0]
        ));
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }

    /// IM7: at every turn the two renders nearest to the light, as the hand meets it.
    #[test]
    fn a_hand_mixes_the_two_renders_nearest_to_the_light() {
        let rest = REST_DEG.to_radians();
        let near = |w: [f32; HAND_KEYS], k: usize, want: f32| (w[k] - want).abs() < 1e-3;
        assert!(near(hand_weights(rest, 0.0), 0, 1.0), "upright, the light at rest");
        // A quarter turn to the right: the light, at the upper left, now meets the hand from its lower
        // left (−135° − 90° = 135°), the seventh render.
        assert!(near(hand_weights(rest, 90f32.to_radians()), 6, 1.0));
        assert!(near(hand_weights(rest, 180f32.to_radians()), 4, 1.0));
        let w = hand_weights(rest, 22.5f32.to_radians());
        assert!(
            near(w, 7, 0.5) && near(w, 0, 0.5),
            "between the last render and the first"
        );
        for step in 0..720 {
            let turn = step as f32 / 720.0 * TAU;
            let w = hand_weights(rest, turn);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-4);
            assert!(w.iter().filter(|v| **v > 0.0).count() <= 2);
            let again = hand_weights(rest, turn - TAU);
            assert!(w.iter().zip(again).all(|(a, b)| (a - b).abs() < 1e-3), "a whole turn");
        }
        assert!(near(hand_weights(f32::NAN, 0.0), 0, 1.0));
    }

    #[test]
    fn every_frame_stays_in_the_envelope() {
        let env = plate_rect();
        assert_eq!((env.width(), env.height()), (1440.0, 560.0));
        for c in [geom::TACH_C, geom::SPEED_C] {
            for r in [
                frame(geom::at(c), geom::NEEDLE_SIDE),
                frame(geom::at(c), geom::HUB_SIDE),
                frame(geom::at(geom::port(c)), geom::WHEEL_SIDE),
                frame(geom::at(geom::port(c)), geom::BEARING_SIDE),
            ] {
                assert!(env.contains(r.min) && env.contains(r.max), "{r:?}");
            }
        }
    }

    /// The files the dash loads, at the sizes its frames expect (the turning ones at 2x).
    #[test]
    fn every_ledger_file_exists_at_its_size() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/clusters")
            .join(DIR);
        let px = |v: f32| v as u32;
        for (stem, keys, w, h) in [
            (PLATE, KEYS, px(geom::BOARD[2]), px(geom::BOARD[3])),
            (SCREEN, KEYS, px(geom::SCREEN_ALONE[2]), px(geom::SCREEN_ALONE[3])),
            (
                NEEDLE,
                HAND_KEYS,
                px(2.0 * geom::NEEDLE_SIDE),
                px(2.0 * geom::NEEDLE_SIDE),
            ),
            (HUB, KEYS, px(geom::HUB_SIDE), px(geom::HUB_SIDE)),
            (WHEEL, 1, px(2.0 * geom::WHEEL_SIDE), px(2.0 * geom::WHEEL_SIDE)),
            (BEARING, KEYS, px(geom::BEARING_SIDE), px(geom::BEARING_SIDE)),
        ] {
            for k in 0..keys {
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
