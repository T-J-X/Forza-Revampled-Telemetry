//! The rendered parts: the Blender plates of `assets/clusters/carplay_island/` (recipe
//! `tools/asset-forge/src/recipes/carplay_island.rs`) and what is drawn when one is missing.
//!
//! Dials, pane and light bar stand under one virtual light. Each of their pictures holds it at −25°,
//! 0 and +25° in red, green and blue, and the dash mixes the three by where the light stands. The car
//! has a picture for each.
//!
//! - **Body of a dial:** its metal, over the light the dash draws in the scale. Its coverage is what
//!   the channel keeps back of that light, so walls, edges and lips catch it as the render says.
//! - **Cover of a dial:** what the crystal mirrors, and the shadow the rim throws on the print. It
//!   goes over the figures, so they stand behind glass.
//! - **Pane and light bar:** what the thick glass mirrors, in its face and in its rolled edge. It is
//!   added to what stands behind the glass.
//! - **Light of the bar:** one end of a light guide as that glass shows it, and an even piece to draw
//!   out.
use super::geom::{CarView, Dial, Pane};
use super::light::Rod;
use super::tiles::{half_ring, TILE_REACH};
use crate::common::bezel::lit_rim;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Affine, BlendMode, Color, Gradient, ImageId, ImagePaint, Painter, Palette, Rect, Relight, Shape, Stroke, Vec2,
};

/// The light's rest azimuth and its swing (degrees, clockwise from 3 o'clock).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A layer fainter than this is left out.
const FAINT: f32 = 0.003;
/// How far beyond a crystal the light of a scale reaches: from there on the body lets none through.
pub(super) const LIGHT_REACH: f32 = 6.0;
/// The hue of the dials' metal at luminance 1: on the side of the key, and on the other side, where
/// it mirrors the cooler kick. The ledger names both.
const METAL: [f32; 3] = [0.963, 1.005, 1.066];
const METAL_KICK: [f32; 3] = [0.941, 1.007, 1.100];
/// The hue of what the glass mirrors at luminance 1: on the crystals, the pane and the bar.
const CRYSTAL: [f32; 3] = [0.98, 1.00, 1.05];
const GLASS: [f32; 3] = [0.95, 1.01, 1.08];
/// The crystal sits this far under the lip that holds it.
const SEAT: f32 = 1.4;
/// How far the pictures of the pane and the bar reach beyond their glass (px of the full layout).
const PANE_ROUND: f32 = 10.0;
const BAR_ROUND: f32 = 12.0;
/// The rendered bar, and how much of each end keeps its shape when the bar opens.
const BAR: Vec2 = vec2(184.0, 40.0);
const BAR_END: f32 = 44.0;
/// The picture of the light in the bar: how much of it lies beyond the light's end, how much holds
/// the end, how much is there to be drawn out, how high each of its two halves is, and how thick the
/// light in it is.
const LIGHT_OUT: f32 = 28.0;
const LIGHT_END: f32 = 16.0;
const LIGHT_MIDDLE: f32 = 40.0;
const LIGHT_ROW: f32 = 64.0;
const LIGHT_THICK: f32 = 12.0;

/// A part under the three key lights (`None` where a file is missing): rest, then the swing to
/// each side.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Part([Option<ImageId>; 3]);

/// The two pictures of a dial: its body, and what lies over its figures.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct DialPlates {
    pub body: Option<ImageId>,
    pub cover: Option<ImageId>,
}

/// The two dials at the size of one layout.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Dials {
    pub speed: DialPlates,
    pub rev: DialPlates,
}

/// Every picture of the dash.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Plates {
    pub full: Dials,
    pub compact: Dials,
    pub car: Part,
    /// The car's brake lamps and what they light, alone.
    pub brake: Option<ImageId>,
    /// What the glass of the pane and of the bar mirrors, and the light in the bar.
    pub pane: Option<ImageId>,
    pub bar: Option<ImageId>,
    pub bar_light: Option<ImageId>,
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
}

/// How much of each picture shows with the light at `weights`. The shares sum to 1, and a missing
/// swing picture leaves its share to the rest picture.
fn shares(present: [bool; 3], weights: [f32; 3]) -> [f32; 3] {
    let swing = [1, 2].map(|i| if present[i] { weights[i] } else { 0.0 });
    [1.0 - swing[0] - swing[1], swing[0], swing[1]]
}

/// Adds `level` of a picture's light to what is there: light alone, which covers nothing.
fn add_picture(p: &mut Painter<'_>, rect: Rect, image: ImageId, level: f32) {
    if level > FAINT {
        let light = ImagePaint::new(image, rect).tint(Color {
            r: level,
            g: level,
            b: level,
            a: 0.0,
        });
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(&Shape::rect(rect), light);
        });
    }
}

impl Plates {
    /// Loads the pictures of both layouts.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut dial = |body: &str, cover: &str| DialPlates {
            body: load(setup, body),
            cover: load(setup, cover),
        };
        let full = Dials {
            speed: dial("dial_speed.png", "cover_speed.png"),
            rev: dial("dial_rev.png", "cover_rev.png"),
        };
        let compact = Dials {
            speed: dial("dial_compact_speed.png", "cover_compact_speed.png"),
            rev: dial("dial_compact_rev.png", "cover_compact_rev.png"),
        };
        Self {
            full,
            compact,
            car: Part::load(setup, ["car_0.png", "car_1.png", "car_2.png"]),
            brake: load(setup, "car_brake.png"),
            pane: load(setup, "pane.png"),
            bar: load(setup, "bar.png"),
            bar_light: load(setup, "bar_light.png"),
        }
    }
}

/// Where the virtual light at `angle` (radians) stands in its swing: 0 at rest, −1 and 1 at its ends.
fn swing(angle: f32) -> f32 {
    let swing = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if swing.is_finite() {
        swing.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Weights of a part's pictures (rest, −25°, +25°) for the virtual light at `angle` (radians).
/// The first entry marks the rest picture; it takes what the swings leave.
fn light_weights(angle: f32) -> [f32; 3] {
    let swing = swing(angle);
    [1.0, (-swing).max(0.0), swing.max(0.0)]
}

/// A picture that holds three places of the virtual light, mixed at `swing` (−1 to 1) and spread over
/// `rect`. With `covers` it covers what its own coverage says; without, it is light alone.
fn mixed(image: ImageId, rect: Rect, swing: f32, tint: Color, covers: bool) -> ImagePaint {
    let key = Relight {
        swing,
        center: rect.center(),
        half: rect.size() * 0.5,
        ambient: 1.0,
        pool: 0.0,
        veil: 0.0,
    };
    let a = if covers { 1.0 } else { 0.0 };
    ImagePaint::new(image, rect).relight(key).tint(Color { a, ..tint })
}

/// A hue at luminance 1, `shown` of it.
fn hue([r, g, b]: [f32; 3], shown: f32) -> Color {
    Color::linear(r * shown, g * shown, b * shown, 1.0)
}

/// The rendered body of the dial round `c`, over the light in its scale: its metal under the
/// virtual light, and as much of the light under it as the channel lets through.
pub(super) fn dial_body(p: &mut Painter<'_>, picture: ImageId, c: Vec2, dial: &Dial, light: f32, shown: f32) {
    let rect = Rect::from_center_size(c, Vec2::splat(2.0 * dial.picture));
    p.fill(
        &Shape::circle(c, dial.body),
        mixed(picture, rect, swing(light), hue(METAL, shown), true),
    );
    // The picture is grey. The half ring away from the key takes the hue of the kick; both of its
    // ends lie where the metal is dark.
    let [r, g, b] = [0, 1, 2].map(|i| METAL_KICK[i] / METAL[i]);
    let start = SWING_DEG * swing(light);
    p.scoped(|p| {
        p.set_blend(BlendMode::Multiply);
        for piece in half_ring(c, (dial.crystal, dial.body), start) {
            p.fill(&piece, Color { r, g, b, a: 1.0 });
        }
    });
}

/// The crystal of the dial round `c`, over its print and figures: the light it mirrors, and the shadow
/// its rim throws.
pub(super) fn dial_cover(p: &mut Painter<'_>, picture: ImageId, c: Vec2, dial: &Dial, light: f32, shown: f32) {
    let rect = Rect::from_center_size(c, Vec2::splat(2.0 * dial.picture));
    p.fill(
        &Shape::circle(c, dial.crystal + SEAT),
        mixed(picture, rect, swing(light), hue(CRYSTAL, dial.gleam * shown), true),
    );
}

/// The glass of the pane over what stands behind it.
pub(super) fn pane_glass(p: &mut Painter<'_>, picture: ImageId, pane: &Pane, light: f32, shown: f32) {
    let rect = pane.rect.inset(-PANE_ROUND);
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        p.fill(
            &Shape::rect(rect),
            mixed(picture, rect, swing(light), hue(GLASS, shown), false),
        );
    });
}

/// The glass of the light bar over its light, as long as `outline`: the two rendered ends, and the
/// piece between them drawn out.
pub(super) fn bar_glass(p: &mut Painter<'_>, picture: ImageId, outline: Rect, light: f32, shown: f32) {
    let k = outline.height() / BAR.y;
    let (c, half) = (outline.center(), 0.5 * outline.width());
    let (out, end, own) = (BAR_ROUND * k, BAR_END * k, 0.5 * BAR.x * k);
    let size = (BAR + Vec2::splat(2.0 * BAR_ROUND)) * k;
    let tint = hue(GLASS, shown);
    // From `x0` to `x1` the picture with its middle at `at`, `stretch` times as wide.
    let mut piece = |x0: f32, x1: f32, at: f32, stretch: f32| {
        let part = Rect::from_points(vec2(c.x + x0, c.y - 0.5 * size.y), vec2(c.x + x1, c.y + 0.5 * size.y));
        let rect = Rect::from_center_size(c + vec2(at, 0.0), vec2(size.x * stretch, size.y));
        p.fill(&Shape::rect(part), mixed(picture, rect, swing(light), tint, false));
    };
    piece(-half - out, -half + end, own - half, 1.0);
    piece(-half + end, half - end, 0.0, (half - end) / (own - end));
    piece(half - end, half + out, half - own, 1.0);
}

/// The light in the bar from `x0` to `x1` at the height `y`, `thick` px high. It is `front` all the
/// way, or `front` at its two ends and `middle` halfway between them.
pub(super) fn rod(
    p: &mut Painter<'_>,
    picture: ImageId,
    y: f32,
    (x0, x1): (f32, f32),
    thick: f32,
    front: Rod,
    middle: Option<Rod>,
) {
    let k = thick / LIGHT_THICK;
    let half = 0.5 * (x1 - x0);
    let end = (LIGHT_END * k).min(half);
    let width = (LIGHT_OUT + LIGHT_END + LIGHT_MIDDLE) * k;
    let row = LIGHT_ROW * k;
    let lights = |rod: Rod| [(0.0, rod.all), (1.0, rod.line)];
    for side in [-1.0, 1.0] {
        p.scoped(|p| {
            // The picture holds the left end; the right one is its mirror image.
            p.translate(vec2(0.5 * (x0 + x1), y));
            p.transform(&Affine::scale_xy(-side, 1.0));
            // From `a` to `b` the picture with its left edge at `left`, `stretch` times as wide.
            let mut piece = |(a, b): (f32, f32), left: f32, stretch: f32, mix: f32, rod: Rod| {
                for (n, ink) in lights(rod) {
                    let part = Rect::from_points(vec2(a, -0.5 * row), vec2(b, 0.5 * row));
                    let top = -(0.5 + n) * row;
                    let rect = Rect::from_points(vec2(left, top), vec2(left + width * stretch, top + 2.0 * row));
                    p.fill(&Shape::rect(part), mixed(picture, rect, mix, ink, false));
                }
            };
            let left = -half - LIGHT_OUT * k;
            piece((left, end - half), left, 1.0, 0.0, front);
            if half > end {
                let stretch = (half - end) / (LIGHT_MIDDLE * k);
                let left = end - half - (LIGHT_OUT + LIGHT_END) * k * stretch;
                match middle {
                    Some(middle) => {
                        piece((end - half, 0.0), left, stretch, 1.0, front);
                        piece((end - half, 0.0), left, stretch, -1.0, middle);
                    }
                    None => piece((end - half, 0.0), left, stretch, 0.0, front),
                }
            }
        });
    }
}

/// The stand-in for the glass of the pane or the bar: its lit edge.
pub(super) fn drawn_edge(p: &mut Painter<'_>, outline: Rect, radius: f32, pal: &Palette, light: f32, shown: f32) {
    let ink = |y: f32| pal.roles.ink.intensity(y * shown);
    p.stroke(
        &Shape::round_rect(outline, radius),
        lit_rim(outline.center(), light, ink(0.10), ink(0.02)),
        Stroke::inner(2.0),
    );
}

/// The stand-in for the light in the bar.
pub(super) fn drawn_rod(
    p: &mut Painter<'_>,
    y: f32,
    (x0, x1): (f32, f32),
    thick: f32,
    front: Rod,
    middle: Option<Rod>,
) {
    let middle = middle.unwrap_or(front);
    for (high, end, mid) in [(1.0, front.all, middle.all), (0.4, front.line, middle.line)] {
        let bar = Rect::from_points(vec2(x0, y - 0.5 * high * thick), vec2(x1, y + 0.5 * high * thick));
        let across = Gradient::linear(vec2(x0, y), vec2(x1, y))
            .stop(0.0, end)
            .stop(0.5, mid)
            .stop(1.0, end);
        p.fill(&Shape::round_rect(bar, 0.5 * high * thick), across);
    }
}

/// The stand-in for the body's metal: drawn rings on the black.
pub(super) fn drawn_metal(p: &mut Painter<'_>, c: Vec2, dial: &Dial, pal: &Palette, light: f32, shown: f32) {
    let ink = |y: f32| pal.roles.ink.intensity(y * shown);
    // The light in the scale is drawn in tiles, and their corners stand out into the core.
    let core = (TILE_REACH * dial.floor.0, dial.floor.0);
    p.fill(
        &Shape::ring(c, 0.5 * (core.0 + core.1), core.1 - core.0),
        Color::BLACK.fade(shown),
    );
    let lip = dial.crystal + 1.6;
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
    if let Some(rest) = plates.car.0[0] {
        // The picture under the light at rest covers what is under the car, however little of its own
        // light it still shows. The others only add theirs.
        let shares = shares(plates.car.0.map(|i| i.is_some()), light_weights(light));
        let own = Color::WHITE.intensity(shares[0] * shown);
        p.fill(&Shape::rect(rect), ImagePaint::new(rest, rect).tint(own));
        for (image, share) in plates.car.0.iter().zip(shares).skip(1) {
            if let Some(image) = image {
                add_picture(p, rect, *image, share * shown);
            }
        }
        if let Some(lamps) = plates.brake {
            add_picture(p, rect, lamps, brake);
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
