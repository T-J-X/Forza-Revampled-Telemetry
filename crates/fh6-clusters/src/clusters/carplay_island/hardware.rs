//! The rendered parts: the Blender plates of `assets/clusters/carplay_island/` (recipe
//! `tools/asset-forge/src/recipes/carplay_island.rs`) and what is drawn when one is missing.
//!
//! A dial's body and the car are rendered three times, under the virtual light at rest and at its
//! swing of 25° to each side, and cross-faded in linear light. The scale's own light is a picture
//! of its own, white on black: it is multiplied into the light the dash draws, so the walls of the
//! channel and the lips catch it as the render says they do. No plate holds glass.
use super::geom::{CarView, Dial};
use super::tiles::{on_pixels, ring_pieces, ring_tiles};
use crate::common::bezel::lit_rim;
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, BlendMode, Color, ImageId, ImagePaint, Painter, Palette, Rect, Shape, Vec2};

/// The light's rest azimuth and its swing (degrees, clockwise from 3 o'clock).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A layer fainter than this is left out.
const FAINT: f32 = 0.003;
/// How far beyond a crystal the light of a scale reaches: the rendered picture that masks it is black
/// from there on.
pub(super) const LIGHT_REACH: f32 = 6.0;

/// A part under the three key lights (`None` where a file is missing): rest, then the swing to
/// each side.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Part([Option<ImageId>; 3]);

/// The pictures of the two dials at the size of one layout.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Dials {
    pub speed: Part,
    pub rev: Part,
    /// The scale's light on both.
    pub light: Option<ImageId>,
}

/// Every picture of the dash.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Plates {
    pub full: Dials,
    pub compact: Dials,
    pub car: Part,
    /// The car's brake lamps and what they light, alone.
    pub brake: Option<ImageId>,
    /// The studio the glass mirrors.
    pub studio: Option<ImageId>,
}

/// Loads `assets/clusters/carplay_island/<name>` when the assets folder holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("carplay_island").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every part has a drawn stand-in.
            tracing::warn!(asset = %path.display(), %error, "a CarplayIsland asset did not load");
            None
        }
    }
}

impl Part {
    fn load(setup: &mut Setup<'_>, names: [&str; 3]) -> Self {
        Self(names.map(|name| load(setup, name)))
    }

    pub fn is_rendered(&self) -> bool {
        self.0[0].is_some()
    }

    /// Adds the part's light over `shapes` (`rect` is where the whole picture goes).
    fn add<'a>(
        &self,
        p: &mut Painter<'_>,
        shapes: impl Iterator<Item = Shape<'a>> + Clone,
        rect: Rect,
        weights: [f32; 3],
        level: f32,
    ) {
        for (image, share) in self.0.iter().zip(shares(self.0.map(|i| i.is_some()), weights)) {
            if let Some(image) = image {
                add_picture(p, shapes.clone(), rect, *image, share * level);
            }
        }
    }
}

/// How much of each picture shows with the light at `weights`. The shares sum to 1, and a missing
/// swing picture leaves its share to the rest picture.
fn shares(present: [bool; 3], weights: [f32; 3]) -> [f32; 3] {
    let swing = [1, 2].map(|i| if present[i] { weights[i] } else { 0.0 });
    [1.0 - swing[0] - swing[1], swing[0], swing[1]]
}

/// Adds `level` of a picture's light to what is there: light alone, which covers nothing.
fn add_picture<'a>(
    p: &mut Painter<'_>,
    shapes: impl Iterator<Item = Shape<'a>>,
    rect: Rect,
    image: ImageId,
    level: f32,
) {
    if level > FAINT {
        let light = ImagePaint::new(image, rect).tint(Color {
            r: level,
            g: level,
            b: level,
            a: 0.0,
        });
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for shape in shapes {
                p.fill(&shape, light);
            }
        });
    }
}

impl Plates {
    /// Loads the pictures of both layouts. The compact one's dials are alike.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let small = Part::load(
            setup,
            ["dial_compact_0.png", "dial_compact_1.png", "dial_compact_2.png"],
        );
        Self {
            full: Dials {
                speed: Part::load(setup, ["dial_speed_0.png", "dial_speed_1.png", "dial_speed_2.png"]),
                rev: Part::load(setup, ["dial_rev_0.png", "dial_rev_1.png", "dial_rev_2.png"]),
                light: load(setup, "light_speed.png"),
            },
            compact: Dials {
                speed: small,
                rev: small,
                light: load(setup, "light_compact.png"),
            },
            car: Part::load(setup, ["car_0.png", "car_1.png", "car_2.png"]),
            brake: load(setup, "car_brake.png"),
            studio: load(setup, "studio_env.png"),
        }
    }
}

/// Weights of a part's pictures (rest, −25°, +25°) for the virtual light at `angle` (radians).
/// The first entry marks the rest picture; it takes what the swings leave.
pub(super) fn light_weights(angle: f32) -> [f32; 3] {
    let swing = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !swing.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let swing = swing.clamp(-1.0, 1.0);
    [1.0, (-swing).max(0.0), swing.max(0.0)]
}

/// The light of a dial's metal round `c`: the plate, or drawn rings without it.
pub(super) fn dial_metal(
    p: &mut Painter<'_>,
    part: &Part,
    c: Vec2,
    dial: &Dial,
    pal: &Palette,
    light: f32,
    shown: f32,
) {
    if part.is_rendered() {
        // Inside the core the pictures are black, and on the level floor no light moves: the body has
        // its sheen.
        let (from, to) = dial.level_floor();
        let lip = ring_pieces(c, (dial.core - 2.0, from), 8);
        let seat = ring_pieces(c, (to, dial.body), 12);
        let rect = Rect::from_center_size(c, Vec2::splat(2.0 * dial.picture));
        part.add(p, lip.chain(seat), rect, light_weights(light), shown);
        return;
    }
    let ink = |y: f32| pal.roles.ink.intensity(y * shown);
    let lip = dial.crystal.r + 1.6;
    let cone = (lip + 1.8, dial.body - 4.0);
    p.fill(
        &Shape::ring(c, 0.5 * (cone.0 + cone.1), cone.1 - cone.0),
        lit_rim(c, light, ink(0.13), ink(0.022)),
    );
    for (r, width, y) in [
        (lip, 2.8, 0.18),
        (dial.body - 2.6, 2.2, 0.15),
        (dial.floor.1 + 4.3, 1.6, 0.09),
        (dial.floor.0 - 4.5, 1.6, 0.07),
    ] {
        p.fill(&Shape::ring(c, r, width), lit_rim(c, light, ink(y), ink(0.03)));
    }
}

/// Multiplies the scale's rendered light into the light drawn so far on the dial round `c`, which
/// fills the ring from `inner` to `outer`. Nothing but that light may be on the dial yet. Between
/// the tiles there is none, and at the ring's soft edges the picture is black.
pub(super) fn light_the_channel(
    p: &mut Painter<'_>,
    picture: Option<ImageId>,
    c: Vec2,
    dial: &Dial,
    (inner, outer): (f32, f32),
) {
    let Some(picture) = picture else {
        return;
    };
    let rect = Rect::from_center_size(c, Vec2::splat(2.0 * dial.picture));
    p.scoped(|p| {
        p.set_blend(BlendMode::Multiply);
        for tile in ring_tiles(c, inner - 2.0, outer + 2.0) {
            p.fill(&Shape::rect(on_pixels(p, tile)), ImagePaint::new(picture, rect));
        }
    });
}

/// The car from above with its brake lamps at `brake`, over the light under its tyres.
pub(super) fn car(
    p: &mut Painter<'_>,
    plates: &Plates,
    view: &CarView,
    pal: &Palette,
    light: f32,
    brake: f32,
    shown: f32,
) {
    let rect = view.picture();
    let whole = Shape::rect(rect);
    if let Some(rest) = plates.car.0[0] {
        // The picture under the light at rest covers what is under the car, however little of its own
        // light it still shows. The others only add theirs.
        let shares = shares(plates.car.0.map(|i| i.is_some()), light_weights(light));
        let own = Color::WHITE.intensity(shares[0] * shown);
        p.fill(&whole, ImagePaint::new(rest, rect).tint(own));
        for (image, share) in plates.car.0.iter().zip(shares).skip(1) {
            if let Some(image) = image {
                add_picture(p, core::iter::once(whole), rect, *image, share * shown);
            }
        }
        if let Some(lamps) = plates.brake {
            add_picture(p, core::iter::once(whole), rect, lamps, brake);
        }
    } else {
        drawn_car(p, view, pal, brake);
    }
}

/// The stand-in for the car's plates: a dark body, its glass and its lamps.
fn drawn_car(p: &mut Painter<'_>, view: &CarView, pal: &Palette, brake: f32) {
    let at = |x: f32, y: f32| view.center + vec2(x, y) * view.length;
    let ink = |y: f32| pal.roles.ink.intensity(y).with_alpha(1.0);
    let body: [Vec2; 14] = [
        at(-0.110, -0.485),
        at(0.0, -0.500),
        at(0.110, -0.485),
        at(0.180, -0.420),
        at(0.196, -0.300),
        at(0.186, -0.060),
        at(0.205, 0.180),
        at(0.200, 0.400),
        at(0.165, 0.480),
        at(0.0, 0.500),
        at(-0.165, 0.480),
        at(-0.200, 0.400),
        at(-0.205, 0.180),
        at(-0.186, -0.060),
    ];
    p.fill(&Shape::Polygon { points: &body }, ink(0.035));
    let rim = Shape::Polyline {
        points: &body,
        width: 1.8,
        closed: true,
    };
    p.fill(&rim, ink(0.14));
    let screen = [
        at(-0.135, -0.105),
        at(0.0, -0.165),
        at(0.135, -0.105),
        at(0.115, 0.010),
        at(-0.115, 0.010),
    ];
    let rear = [at(-0.105, 0.225), at(0.105, 0.225), at(0.090, 0.330), at(-0.090, 0.330)];
    p.fill(&Shape::Polygon { points: &screen }, ink(0.008));
    p.fill(&Shape::Polygon { points: &rear }, ink(0.008));
    for side in [-1.0, 1.0] {
        let lamp = Rect::from_center_size(at(side * 0.135, 0.462), vec2(0.075, 0.016) * view.length);
        p.fill(
            &Shape::round_rect(lamp, 0.008 * view.length),
            pal.roles.warning.intensity(0.10 + 0.90 * brake),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shares_of_the_three_lights_always_sum_to_one() {
        let (full, half) = ([true; 3], [true, false, true]);
        for step in -30..=30 {
            let w = light_weights((REST_DEG + step as f32).to_radians());
            for present in [full, half] {
                let s = shares(present, w);
                assert!((s.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{s:?}");
                assert!(s.iter().all(|v| (-1e-6..=1.0 + 1e-6).contains(v)), "{s:?}");
            }
            assert_eq!(shares(half, w)[1], 0.0, "a missing picture takes no share");
        }
        assert_eq!(shares(full, light_weights(REST_DEG.to_radians())), [1.0, 0.0, 0.0]);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }
}
