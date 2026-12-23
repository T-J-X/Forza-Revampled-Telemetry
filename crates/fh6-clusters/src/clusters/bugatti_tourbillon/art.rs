//! The rendered hardware: the layers of the film's own scene, from `assets/clusters/bugatti_tourbillon/` (recipe
//! `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`). The still metal has three pictures, for the light at rest
//! and swung to either side, which the virtual light cross-fades ([`Sprite`]). A part that turns has a strip of pictures
//! ([`Strip`]), each taken under lamps that stood still while it turned, so its light stays where the lamps are and never
//! goes round with it. A missing file draws nothing here, and the caller draws its procedural fallback.
use fh6_kit::cluster::Setup;
use fh6_kit::{Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// Key renders per still part: rest, then the light's −25° and +25° swing.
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
const PLATE_PART: Rect = part([-505.0, -309.0], [505.0, 222.0]);

/// The plate of the dash in its outside frame, and of the dash without it.
const PLATES: [&str; 2] = ["plate_cockpit", "plate_open"];

const fn part([x0, y0]: [f32; 2], [x1, y1]: [f32; 2]) -> Rect {
    Rect {
        min: Vec2 { x: x0, y: y0 },
        max: Vec2 { x: x1, y: y1 },
    }
}

/// Where the virtual light stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    /// The weights of the three keys: the rest one always at 1, a swing one on top in proportion to the swing.
    pub keys: [f32; KEYS],
    /// How far it is swung (degrees, clockwise).
    pub swing_deg: f32,
}

impl Light {
    /// The light at `angle` (radians).
    #[must_use]
    pub fn at(angle: f32) -> Self {
        let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
        let d = if d.is_finite() { d.clamp(-1.0, 1.0) } else { 0.0 };
        Self {
            keys: [1.0, (-d).max(0.0), d.max(0.0)],
            swing_deg: d * SWING_DEG,
        }
    }
}

/// A still part's pictures at the three keys.
pub type Set = [Option<ImageId>; KEYS];

/// A still part: its key renders and its square frame's side (local px), its middle in the frame's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub set: Set,
    pub side: f32,
}

impl Sprite {
    /// The frame round `c`.
    #[must_use]
    pub fn rect(&self, c: Vec2) -> Rect {
        Rect::from_center_size(c, Vec2::splat(self.side))
    }

    /// Draws the part round `c`, tinted. False when its rest key is missing.
    pub fn draw(&self, p: &mut Painter<'_>, c: Vec2, tint: Color, light: Light) -> bool {
        let rect = self.rect(c);
        blend_in(p, &self.set, &Shape::rect(rect), rect, tint, light)
    }
}

/// Pictures side by side in one file. The first `turns` show one part upright, taken evenly over the `period` degrees
/// after which it looks the same again; the `more` after them are pictures of their own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strip {
    pub image: Option<ImageId>,
    pub turns: u32,
    pub more: u32,
    pub period: f32,
    /// One picture's frame: local px round what the part turns about.
    pub frame: Rect,
}

/// One picture of a strip to draw: which one, how strong, and how far it is turned (degrees, clockwise).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub cell: u32,
    pub weight: f32,
    pub turn_deg: f32,
}

impl Strip {
    /// The two pictures that show the part turned by `turn_deg` under a light swung by `swing_deg`: the first in full,
    /// the second over it at its weight. What the part mirrors depends on how it stands to the lamps, so the pictures
    /// are picked by the difference; they are drawn as far round as the part has turned.
    #[must_use]
    pub fn poses(&self, turn_deg: f32, swing_deg: f32) -> [Pose; 2] {
        let finite = |deg: f32| if deg.is_finite() { deg % 36_000.0 } else { 0.0 };
        let (turn, swing) = (finite(turn_deg), finite(swing_deg));
        let count = self.turns.max(1);
        let rounds = ((turn - swing) / self.period).floor();
        let along = ((turn - swing) / self.period - rounds) * count as f32;
        let first = (along.max(0.0) as u32).min(count - 1);
        let back = turn - rounds * self.period;
        // After the last picture the first one comes again, one period further round.
        let (next, next_back) = if first + 1 == count {
            (0, back - self.period)
        } else {
            (first + 1, back)
        };
        [
            Pose {
                cell: first,
                weight: 1.0,
                turn_deg: back,
            },
            Pose {
                cell: next,
                weight: (along - first as f32).clamp(0.0, 1.0),
                turn_deg: next_back,
            },
        ]
    }

    /// Where picture `cell` lies in the file (0 to 1).
    #[must_use]
    pub fn uv(&self, cell: u32) -> Rect {
        let wide = 1.0 / (self.turns + self.more).max(1) as f32;
        Rect::from_xywh(cell as f32 * wide, 0.0, wide, 1.0)
    }

    /// Draws picture `cell` round `pivot`, turned, tinted, at an opacity. False when the file is missing.
    pub fn cell(&self, p: &mut Painter<'_>, cell: u32, (pivot, turn_deg): (Vec2, f32), tint: Color, k: f32) -> bool {
        let Some(image) = self.image else {
            return false;
        };
        if k > 0.003 {
            let rect = self.frame.translate(pivot);
            let mut paint = ImagePaint::new(image, rect).tint(tint);
            paint.uv = self.uv(cell);
            p.scoped(|p| {
                p.set_opacity(k);
                p.rotate_about(turn_deg.to_radians(), pivot);
                p.fill(&Shape::rect(rect), paint);
            });
        }
        true
    }

    /// Draws the part turned about its pivot, tinted, at an opacity. False when its file is missing.
    pub fn turned(&self, p: &mut Painter<'_>, (pivot, deg): (Vec2, f32), tint: Color, k: f32, light: Light) -> bool {
        self.poses(deg, light.swing_deg)
            .iter()
            .all(|pose| self.cell(p, pose.cell, (pivot, pose.turn_deg), tint, k * pose.weight))
    }
}

/// A hand: its pictures, and the two soft shadows of its outline with how far each falls from it (px at rest): the near
/// one, all round where it stands over the dial, and the one its key light throws from the hand's height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    pub metal: Strip,
    pub shade: Strip,
    pub falls: [Vec2; 2],
}

/// Every part this cluster loads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Art {
    /// Every still part under the wheels and hands, for each of [`PLATES`].
    plates: [Set; PLATES.len()],
    /// The 40-tooth wheel on the centre hands' arbor, the four 30-tooth ones round it and the 18-tooth ones of the
    /// right dial. The picture after a wheel's turns is its mean over a whole one: its teeth in a blur.
    pub wheel_hub: Strip,
    pub wheel_side: Strip,
    pub wheel_right: Strip,
    /// The metal over the centre dial's wheels, with its shadow on them: the cross, the rubies' cocks and stones, the
    /// rev ring and its tabs. Then the right dial's.
    pub bridge: Sprite,
    pub bridge_right: Sprite,
    /// The turned cap over the centre hands.
    pub hub_cap: Sprite,
    /// The light of each stone that can shine, on itself and on the metal round it, in the order of [`GLOW`].
    pub glow: Strip,
    pub hand_rpm: Hand,
    pub hand_speed: Hand,
    pub hand_power: Hand,
    pub hand_torque: Hand,
    /// The needle of the left dial's three small dials.
    pub hand_sub: Hand,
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

/// A still part of `side` local px (its files are 2 px to one).
fn sprite(setup: &mut Setup<'_>, stem: &str, side: f32) -> Sprite {
    Sprite {
        set: set(setup, stem),
        side,
    }
}

/// How a strip's file is laid out: its stem, its turns, the pictures after them, its period and one picture's frame.
type Sheet = (&'static str, u32, u32, f32, Rect);

/// The frame of a hand's picture: `wide` px across, from `low` px behind its pivot to `high` px ahead of it.
const fn upright(wide: f32, low: f32, high: f32) -> Rect {
    part([-0.5 * wide, -high], [0.5 * wide, low])
}

const SHEETS: [Sheet; 9] = [
    ("wheel_hub", 8, 1, 90.0, upright(80.0, 40.0, 40.0)),
    ("wheel_side", 16, 1, 180.0, upright(64.0, 32.0, 32.0)),
    ("wheel_right", 16, 1, 180.0, upright(46.0, 23.0, 23.0)),
    ("ruby_glow", 0, 5, 360.0, upright(80.0, 40.0, 40.0)),
    ("hand_rpm", 48, 0, 360.0, upright(36.0, 56.0, 128.0)),
    ("hand_speed", 48, 0, 360.0, upright(32.0, 38.0, 176.0)),
    ("hand_power", 48, 0, 360.0, upright(30.0, 34.0, 116.0)),
    ("hand_torque", 48, 0, 360.0, upright(30.0, 32.0, 84.0)),
    ("hand_sub", 48, 0, 360.0, upright(16.0, 14.0, 52.0)),
];
/// The room a hand's shadows have round its frame (px).
const SHADE_ROOM: f32 = 24.0;

/// The strip in the place `i` of [`SHEETS`].
fn strip(setup: &mut Setup<'_>, i: usize) -> Strip {
    let (stem, turns, more, period, frame) = SHEETS[i];
    Strip {
        image: load(setup, &format!("{stem}.png")),
        turns,
        more,
        period,
        frame,
    }
}

fn hand(setup: &mut Setup<'_>, i: usize, falls: [Vec2; 2]) -> Hand {
    let metal = strip(setup, i);
    let shade = Strip {
        image: load(setup, &format!("{}_shade.png", SHEETS[i].0)),
        turns: 0,
        more: 2,
        period: 360.0,
        frame: metal.frame.inset(-SHADE_ROOM),
    };
    Hand { metal, shade, falls }
}

impl Art {
    /// Loads every part once (in `new`, never per frame).
    pub fn load(setup: &mut Setup<'_>) -> Self {
        // How far each hand's two shadows fall, measured in the film's scene with the hands and without them.
        let v = |x: f32, y: f32| Vec2 { x, y };
        Self {
            plates: PLATES.map(|stem| set(setup, stem)),
            wheel_hub: strip(setup, 0),
            wheel_side: strip(setup, 1),
            wheel_right: strip(setup, 2),
            bridge: sprite(setup, "bridge", 300.0),
            bridge_right: sprite(setup, "bridge_right", 220.0),
            hub_cap: sprite(setup, "hub_cap", 34.0),
            glow: strip(setup, 3),
            hand_rpm: hand(setup, 4, [v(0.0, 2.0), v(16.0, 0.0)]),
            hand_speed: hand(setup, 5, [v(3.0, 2.0), v(22.0, 12.0)]),
            hand_power: hand(setup, 6, [v(0.0, 0.0), v(2.0, 12.0)]),
            hand_torque: hand(setup, 7, [v(3.0, 2.0), v(20.0, -4.0)]),
            hand_sub: hand(setup, 8, [v(3.0, 2.0), v(6.0, 2.0)]),
        }
    }

    /// The plate with the outside frame or without it, once every key of it has loaded.
    #[must_use]
    pub fn plate(&self, framed: bool) -> Option<&Set> {
        self.plates
            .get(usize::from(!framed))
            .filter(|keys| keys.iter().all(Option::is_some))
    }
}

/// Draws the plate, tinted. False when its rest key is missing.
pub fn plate(p: &mut Painter<'_>, set: &Set, tint: Color, light: Light) -> bool {
    blend_in(p, set, &Shape::rect(PLATE_PART), PLATE, tint, light)
}

/// Draws the part of `set`'s picture over `rect` that lies in `shape`, tinted: the rest key in full, a swing key on top
/// at its weight. False when the rest key is missing.
pub fn blend_in(p: &mut Painter<'_>, set: &Set, shape: &Shape<'_>, rect: Rect, tint: Color, light: Light) -> bool {
    let Some(base) = set[0] else {
        return false;
    };
    p.fill(shape, ImagePaint::new(base, rect).tint(tint));
    for (image, weight) in set.iter().zip(light.keys).skip(1) {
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

#[cfg(test)]
mod tests {
    use super::super::{C, L, LR, R, RT, RTR};
    use super::*;
    use fh6_kit::vec2;

    #[test]
    fn the_rest_key_is_always_full_and_the_swing_adds_one_side() {
        let rest = Light::at(REST_DEG.to_radians());
        assert!((rest.keys[0] - 1.0).abs() < 1e-6 && rest.keys[1].abs() + rest.keys[2].abs() < 1e-5);
        let left = Light::at((REST_DEG - SWING_DEG).to_radians());
        assert!((left.keys[1] - 1.0).abs() < 1e-4 && left.keys[2] == 0.0 && (left.swing_deg + 25.0).abs() < 1e-3);
        let right = Light::at((REST_DEG + SWING_DEG * 0.5).to_radians());
        assert!(right.keys[1] == 0.0 && (right.keys[2] - 0.5).abs() < 1e-4 && (right.swing_deg - 12.5).abs() < 1e-3);
        let nan = Light::at(f32::NAN);
        assert_eq!((nan.keys, nan.swing_deg), ([1.0, 0.0, 0.0], 0.0));
    }

    fn sheet(turns: u32, period: f32) -> Strip {
        Strip {
            image: None,
            turns,
            more: 1,
            period,
            frame: PLATE,
        }
    }

    #[test]
    fn a_hand_shows_the_two_pictures_it_stands_between_and_turns_by_its_own_angle() {
        let hand = sheet(48, 360.0);
        for (deg, cell, next, weight) in [
            (0.0, 0, 1, 0.0),
            (10.0, 1, 2, 1.0 / 3.0),
            (-135.0, 30, 31, 0.0),
            (356.25, 47, 0, 0.5),
        ] {
            let [a, b] = hand.poses(deg, 0.0);
            assert_eq!((a.cell, a.weight, b.cell), (cell, 1.0, next), "{deg}");
            assert!((b.weight - weight).abs() < 1e-3, "{deg}: {}", b.weight);
            for pose in [a, b] {
                let off = (pose.turn_deg - deg).rem_euclid(360.0);
                assert!(off < 1e-3 || off > 359.999, "{deg}: drawn at {}", pose.turn_deg);
            }
        }
    }

    #[test]
    fn the_light_picks_the_picture_and_never_turns_the_hand() {
        // The lamps 25 degrees to the left: a hand at 5 degrees stands to them as one at 30 does at rest.
        let [a, b] = sheet(48, 360.0).poses(5.0, -25.0);
        assert_eq!((a.cell, b.cell), (4, 5));
        assert!(b.weight.abs() < 1e-3 && (a.turn_deg - 5.0).abs() < 1e-3);
    }

    #[test]
    fn a_wheel_that_looks_the_same_after_half_a_turn_is_drawn_from_half_a_turn_of_pictures() {
        // 16 pictures over 180 degrees. Past them the first one comes again, half a turn further round: the teeth stand
        // where they do in the picture before it.
        let wheel = sheet(16, 180.0);
        let [a, b] = wheel.poses(174.375, 0.0);
        assert_eq!((a.cell, b.cell), (15, 0));
        assert!((b.weight - 0.5).abs() < 1e-3);
        assert!((a.turn_deg - 174.375).abs() < 1e-3 && (b.turn_deg + 5.625).abs() < 1e-3);
        let [a, _] = wheel.poses(-1000.0, 0.0);
        assert!(
            a.cell < 16 && ((a.turn_deg + 1000.0) / 180.0).fract().abs() < 1e-3,
            "{a:?}"
        );
    }

    #[test]
    fn hostile_angles_give_a_picture_that_exists() {
        for deg in [f32::NAN, f32::INFINITY, -f32::INFINITY, 1.0e30, -1.0e-30, 359.999_97] {
            for pose in sheet(48, 360.0).poses(deg, deg) {
                assert!(
                    pose.cell < 48 && (0.0..=1.0).contains(&pose.weight) && pose.turn_deg.is_finite(),
                    "{deg}: {pose:?}"
                );
            }
        }
    }

    #[test]
    fn the_pictures_of_a_strip_fill_its_file_side_by_side() {
        let s = sheet(3, 360.0);
        assert_eq!(s.uv(0).min.x, 0.0);
        assert!((s.uv(3).max.x - 1.0).abs() < 1e-6 && (s.uv(1).min.x - s.uv(0).max.x).abs() < 1e-6);
    }

    fn picture(name: &str) -> (usize, usize, Vec<u8>) {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/clusters/bugatti_tourbillon");
        let bytes = std::fs::read(folder.join(name)).expect("the picture is in the assets folder");
        let (w, h, rgba) = fh6_kit::images::decode_png(&bytes).expect("the picture decodes");
        (w as usize, h as usize, rgba)
    }

    /// What is drawn of the plate's frame holds all of its picture, with one px of room for the filter: of the dash in its
    /// outside frame and of the dash without it.
    #[test]
    fn nothing_lies_outside_the_drawn_part_of_the_plate() {
        for name in PLATES
            .iter()
            .flat_map(|stem| (0..KEYS).map(move |k| format!("{stem}_k{k}.png")))
        {
            let (w, h, rgba) = picture(&name);
            let (kx, ky) = (PLATE.width() / w as f32, PLATE.height() / h as f32);
            for (i, _) in rgba.chunks_exact(4).enumerate().filter(|(_, c)| c[3] > 0) {
                let (x, y) = (PLATE.min.x + (i % w) as f32 * kx, PLATE.min.y + (i / w) as f32 * ky);
                assert!(
                    x >= PLATE_PART.min.x + 1.0
                        && y >= PLATE_PART.min.y + 1.0
                        && x + kx <= PLATE_PART.max.x - 1.0
                        && y + ky <= PLATE_PART.max.y - 1.0,
                    "{name}: ({x}, {y}) lies outside {PLATE_PART:?}"
                );
            }
        }
    }

    /// Every picture of a strip has the size its layout says, and 4 clear texels at each side: a smaller copy of the file
    /// mixes neighbouring texels, and no hand may show a sliver of the picture beside it.
    #[test]
    fn no_picture_of_a_strip_reaches_into_the_next() {
        for (stem, turns, more, _, frame) in SHEETS {
            let (w, h, rgba) = picture(&format!("{stem}.png"));
            let cells = (turns + more) as usize;
            let (wide, high) = ((frame.width() * 2.0) as usize, (frame.height() * 2.0) as usize);
            assert_eq!((w, h), (cells * wide, high), "{stem}");
            assert_eq!(
                wide % 4,
                0,
                "{stem}: the first two smaller copies keep the pictures apart"
            );
            if stem == "ruby_glow" {
                continue;
            }
            for (i, c) in rgba.chunks_exact(4).enumerate() {
                let (x, y) = ((i % w) % wide, i / w);
                let edge = x.min(wide - 1 - x).min(y).min(h - 1 - y);
                assert!(edge >= 4 || c[3] == 0, "{stem}: something {edge} texels from an edge");
            }
        }
    }

    /// Without the outside frame the car's own dash shows between the dials, and never through one.
    #[test]
    fn the_dials_stand_apart_without_their_frame_and_nothing_shows_through_them() {
        let [framed, open] = PLATES.map(|stem| picture(&format!("{stem}_k0.png")));
        let cover = |(w, _, rgba): &(usize, usize, Vec<u8>), x: f32, y: f32| {
            let at = |v: f32, from: f32| ((v - from) * 2.0) as usize;
            rgba[(at(y, PLATE.min.y) * w + at(x, PLATE.min.x)) * 4 + 3]
        };
        for (c, r) in [(C, R), (L, LR), (RT, RTR)] {
            for deg in (0..360).step_by(3) {
                let (s, k) = (deg as f32).to_radians().sin_cos();
                for r in [0.3 * r, 0.6 * r, 0.9 * r, r + 1.0, r + 5.0] {
                    let (x, y) = (c.x + r * s, c.y - r * k);
                    assert_eq!((cover(&framed, x, y), cover(&open, x, y)), (255, 255), "({x}, {y})");
                }
                let (x, y) = (c.x + (r + 13.0) * s, c.y - (r + 13.0) * k);
                let near = [(C, R), (L, LR), (RT, RTR)]
                    .iter()
                    .any(|(o, r)| (vec2(x, y) - *o).length() < r + 13.0 - 0.1);
                assert!(
                    near || cover(&open, x, y) == 0,
                    "({x}, {y}) is covered without the frame"
                );
            }
        }
    }

    #[test]
    fn the_plate_frame_is_the_cockpit_envelope() {
        assert_eq!(PLATE.width(), 1440.0);
        assert_eq!(PLATE.height(), 560.0);
    }
}
