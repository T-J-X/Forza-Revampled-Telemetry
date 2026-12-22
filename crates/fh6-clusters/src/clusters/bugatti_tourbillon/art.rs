//! The rendered hardware: the Blender plate and sprites from `assets/clusters/bugatti_tourbillon/`
//! (recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`), each rendered at the rest key
//! and the two G-swing keys and cross-faded by the virtual light. Every sprite is a square frame
//! with its pivot at the centre; the hands point up from it. A missing file draws nothing here,
//! and the caller draws its procedural fallback.
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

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

/// The part of the plate's frame that holds the housing: 62% of it, and all that is drawn.
const PLATE_PART: Rect = part([-505.0, -311.0], [505.0, 219.0]);

const fn part([x0, y0]: [f32; 2], [x1, y1]: [f32; 2]) -> Rect {
    Rect {
        min: Vec2 { x: x0, y: y0 },
        max: Vec2 { x: x1, y: y1 },
    }
}

/// A part rendered at the three keys.
pub type Set = [Option<ImageId>; KEYS];

/// One sprite: its key renders, its frame's size (local px) and the part of the frame that holds anything,
/// from the pivot. Only that part is drawn: a hand fills 2 to 4% of its frame, and it is drawn seven times.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub set: Set,
    pub frame: Vec2,
    pub part: Rect,
}

impl Sprite {
    /// True when every key loaded.
    #[must_use]
    pub fn ready(&self) -> bool {
        self.set.iter().all(Option::is_some)
    }

    /// The same sprite `k` times as large.
    #[must_use]
    pub fn scaled(self, k: f32) -> Self {
        let Rect { min, max } = self.part;
        Self {
            frame: self.frame * k,
            part: Rect {
                min: min * k,
                max: max * k,
            },
            ..self
        }
    }

    /// The same hand `k` times as long, at its own width.
    #[must_use]
    pub fn longer(self, k: f32) -> Self {
        let Rect { min, max } = self.part;
        Self {
            frame: vec2(self.frame.x, self.frame.y * k),
            part: Rect {
                min: vec2(min.x, min.y * k),
                max: vec2(max.x, max.y * k),
            },
            ..self
        }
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
        frame: Vec2::splat(side),
        part: part_of(stem, side),
    }
}

/// The part of each long, thin sprite's frame that holds anything, 2 px round it (px from the pivot, as rendered).
const PARTS: [(&str, Rect); 7] = [
    ("arm_left", part([-5.0, -3.0], [144.0, 138.0])),
    ("arm_right", part([-147.0, -98.0], [-7.0, 68.0])),
    ("hand_rpm", part([-9.0, -123.0], [9.0, 40.0])),
    ("hand_speed", part([-8.0, -179.0], [8.0, 12.0])),
    ("hand_power", part([-7.0, -127.0], [7.0, 12.0])),
    ("hand_torque", part([-8.0, -86.0], [8.0, 39.0])),
    ("hand_sub", part([-5.0, -45.0], [5.0, 9.0])),
];

/// The small dials' hands end 47.7 px from their pivot on the car (reference 02, four hands: 47.2 to 48.8). Their
/// sprite was rendered to 42.6 px, at the car's width.
const SUB_HAND_LONG: f32 = 1.12;

/// The part of a sprite's frame to draw: from [`PARTS`], else all of it.
fn part_of(stem: &str, side: f32) -> Rect {
    PARTS.iter().find(|(name, _)| *name == stem).map_or_else(
        || Rect::from_center_size(Vec2::ZERO, Vec2::splat(side)),
        |&(_, part)| part,
    )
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
            hand_sub: sprite(setup, "hand_sub", 98.0).longer(SUB_HAND_LONG),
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

/// Draws the plate, tinted. False when its rest key is missing.
pub fn plate(p: &mut Painter<'_>, set: &Set, tint: Color, w: [f32; KEYS]) -> bool {
    blend_in(p, set, &Shape::rect(PLATE_PART), PLATE, tint, w)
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
    let rect = Rect::from_center_size(pivot, sprite.frame);
    let part = Shape::rect(sprite.part.translate(pivot));
    p.scoped(|p| {
        p.rotate_about(turn, pivot);
        blend_in(p, &sprite.set, &part, rect, tint, w);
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

    /// What is drawn of each frame holds all of its picture: nothing is cut off a hand, an arm or the housing.
    #[test]
    fn nothing_lies_outside_the_drawn_part_of_a_frame() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/clusters/bugatti_tourbillon");
        let sides = [296.0, 296.0, 254.0, 366.0, 262.0, 180.0, 98.0];
        let frames = PARTS
            .iter()
            .zip(sides)
            .map(|(&(stem, part), side)| (stem, part, Rect::from_center_size(Vec2::ZERO, Vec2::splat(side))))
            .chain([("plate_cockpit", PLATE_PART, PLATE)]);
        for (stem, part, frame) in frames {
            for key in 0..KEYS {
                let path = folder.join(format!("{stem}_k{key}.png"));
                let bytes = std::fs::read(&path).expect("the sprite is in the assets folder");
                let (w, h, rgba) = fh6_kit::images::decode_png(&bytes).expect("the sprite decodes");
                let px = vec2(frame.width() / w as f32, frame.height() / h as f32);
                // One px of room, for the filter that reads the picture's neighbours.
                for (i, _) in rgba.chunks_exact(4).enumerate().filter(|(_, c)| c[3] > 0) {
                    let (x, y) = ((i % w as usize) as f32, (i / w as usize) as f32);
                    let (x0, y0) = (frame.min.x + x * px.x, frame.min.y + y * px.y);
                    assert!(
                        x0 >= part.min.x + 1.0
                            && y0 >= part.min.y + 1.0
                            && x0 + px.x <= part.max.x - 1.0
                            && y0 + px.y <= part.max.y - 1.0,
                        "{stem} k{key}: ({x0}, {y0}) lies outside {part:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_plate_frame_is_the_cockpit_envelope() {
        assert_eq!(PLATE.width(), 1440.0);
        assert_eq!(PLATE.height(), 560.0);
    }
}
