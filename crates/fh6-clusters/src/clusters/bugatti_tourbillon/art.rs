//! The rendered hardware: the Blender plate and sprites from `assets/clusters/bugatti_tourbillon/`
//! (recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`), each rendered at the rest key
//! and the two G-swing keys and cross-faded by the virtual light. Every sprite is a square frame
//! with its pivot at the centre; the hands point up from it. A missing file draws nothing here,
//! and the caller draws its procedural fallback.
use fh6_kit::cluster::Setup;
use fh6_kit::{Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// Key renders per part: rest, then the light's −25° and +25° swing.
pub const KEYS: usize = 3;
/// The rest azimuth of the light and its swing (degrees).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

/// The plate's frame: the cockpit envelope at 1:1 (local px round the anchor).
pub const PLATE: Rect = Rect {
    min: Vec2 { x: -720.0, y: -320.0 },
    max: Vec2 { x: 720.0, y: 240.0 },
};

/// A part rendered at the three keys.
pub type Set = [Option<ImageId>; KEYS];

/// One sprite: its key renders and its square frame's side (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub set: Set,
    pub side: f32,
}

impl Sprite {
    /// True when every key loaded.
    #[must_use]
    pub fn ready(&self) -> bool {
        self.set.iter().all(Option::is_some)
    }
}

/// A wheel of the train: at rest, the same wheel in a blur, and its teeth's tips (px from its centre).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wheel {
    pub still: Sprite,
    pub spun: Option<ImageId>,
    pub tip: f32,
}

/// Every part this cluster loads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Art {
    pub plate: Set,
    /// The 30-tooth wheel under the rubies at 12 and 6 o'clock.
    pub wheel: Wheel,
    /// The 32-tooth wheel on each centre hand's arbor.
    pub wheel_hub: Wheel,
    /// The 52-tooth wheel under each of the right dial's rubies.
    pub wheel_right: Wheel,
    /// The two long arms with their racks, each in a frame round what it turns about.
    pub arm_left: Sprite,
    pub arm_right: Sprite,
    /// The metal over the centre dial's arms and wheels: the cross, the brackets of its rubies, the rev ring and
    /// the small levers round it.
    pub bridge: Sprite,
    /// The right dial's: its cross with the four cocks.
    pub bridge_right: Sprite,
    /// The turned collar over the hands of every dial.
    pub hub_cap: Sprite,
    pub hand_rpm: Sprite,
    pub hand_speed: Sprite,
    pub hand_power: Sprite,
    pub hand_torque: Sprite,
    /// The hand of the left dial's three small dials.
    pub hand_sub: Sprite,
}

/// Loads one file under `assets/clusters/bugatti_tourbillon/`, when the assets folder is known
/// and holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let mut path = setup.assets?.to_path_buf();
    path.push("clusters");
    path.push("bugatti_tourbillon");
    path.push(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every part has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a BugattiTourbillon asset did not load");
            None
        }
    }
}

fn set(setup: &mut Setup<'_>, stem: &str) -> Set {
    let mut out = [None; KEYS];
    for (k, slot) in out.iter_mut().enumerate() {
        *slot = load(setup, &format!("{stem}_k{k}.png"));
    }
    out
}

/// A sprite of `side` local px (its files are 2 px to one).
fn sprite(setup: &mut Setup<'_>, stem: &str, side: f32) -> Sprite {
    Sprite {
        set: set(setup, stem),
        side,
    }
}

fn wheel(setup: &mut Setup<'_>, stem: &str, side: f32, tip: f32) -> Wheel {
    Wheel {
        still: sprite(setup, stem, side),
        spun: load(setup, &format!("{stem}_spun.png")),
        tip,
    }
}

impl Art {
    /// Loads every part once (in `new`, never per frame).
    pub fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            wheel: wheel(setup, "wheel_centre", 64.0, 30.0),
            wheel_hub: wheel(setup, "wheel_hub", 72.0, 32.0),
            wheel_right: wheel(setup, "wheel_right", 54.0, 24.7),
            arm_left: sprite(setup, "arm_left", 296.0),
            arm_right: sprite(setup, "arm_right", 296.0),
            bridge: sprite(setup, "bridge", 300.0),
            bridge_right: sprite(setup, "bridge_right", 140.0),
            hub_cap: sprite(setup, "hub_cap", 34.0),
            hand_rpm: sprite(setup, "hand_rpm", 254.0),
            hand_speed: sprite(setup, "hand_speed", 366.0),
            hand_power: sprite(setup, "hand_power", 262.0),
            hand_torque: sprite(setup, "hand_torque", 180.0),
            hand_sub: sprite(setup, "hand_sub", 98.0),
            plate: set(setup, "plate_cockpit"),
        }
    }

    /// True when every key of the plate loaded.
    #[must_use]
    pub fn has_plate(&self) -> bool {
        self.plate.iter().all(Option::is_some)
    }
}

/// Weights of the three keys for the virtual light at `angle` (radians): the rest render always
/// at 1, a swing render on top in proportion to the swing.
#[must_use]
pub fn light_weights(angle: f32) -> [f32; KEYS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// Draws `set` over `rect` (rest key at full strength, the swing keys on top at their weights),
/// tinted. False when the rest key is missing.
pub fn blend(p: &mut Painter<'_>, set: &Set, rect: Rect, tint: Color, w: [f32; KEYS]) -> bool {
    blend_in(p, set, &Shape::rect(rect), rect, tint, w)
}

/// As [`blend`], but only the part of the picture that lies in `shape`.
pub fn blend_in(p: &mut Painter<'_>, set: &Set, shape: &Shape<'_>, rect: Rect, tint: Color, w: [f32; KEYS]) -> bool {
    let Some(base) = set[0] else {
        return false;
    };
    p.fill(shape, ImagePaint::new(base, rect).tint(tint));
    for (image, weight) in set.iter().zip(w).skip(1) {
        if let Some(image) = image {
            if weight > 0.003 {
                p.scoped(|p| {
                    p.set_opacity(weight.min(1.0));
                    p.fill(shape, ImagePaint::new(*image, rect).tint(tint));
                });
            }
        }
    }
    true
}

/// Draws `sprite` centred on `pivot`, turned `turn` radians clockwise from its rest (a hand from
/// pointing up), tinted. False when a key is missing.
pub fn turned(p: &mut Painter<'_>, sprite: &Sprite, pivot: Vec2, turn: f32, tint: Color, w: [f32; KEYS]) -> bool {
    if !sprite.ready() {
        return false;
    }
    let rect = Rect::from_center_size(pivot, Vec2::splat(sprite.side));
    p.scoped(|p| {
        p.rotate_about(turn, pivot);
        blend(p, &sprite.set, rect, tint, w);
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_key_is_always_full_and_the_swing_adds_one_side() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let left = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((left[1] - 1.0).abs() < 1e-4 && left[2] == 0.0);
        let right = light_weights((REST_DEG + SWING_DEG * 0.5).to_radians());
        assert!(right[1] == 0.0 && (right[2] - 0.5).abs() < 1e-4);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn the_plate_frame_is_the_cockpit_envelope() {
        assert_eq!(PLATE.width(), 1440.0);
        assert_eq!(PLATE.height(), 560.0);
    }
}
