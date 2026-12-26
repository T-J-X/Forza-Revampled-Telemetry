//! The rendered parts (`assets/clusters/t50_floodlit/`, made by `tools/asset-forge`, recipe
//! `t50_floodlit`): the housing, what one hidden lamp lights on the face, the wall, the blocks and
//! the gear cap, and the needle, the lens at 12 o'clock and the tyre lamp.
//!
//! The dial has no light of its own. Its metal was rendered grey under one white lamp with every
//! other light off, so a picture here is light, not paint: the dash multiplies it with the live
//! colour and level of each of the six lamps and adds it to the black dial. The face keeps one
//! cell for each lamp, because every lamp has streaks of its own; the wall and the cap are round,
//! so one picture turned to six places gives all six. Six passes are only drawn while the lamps
//! differ in colour, in the build-up to the shift; the rest of the time one picture of them all
//! does. The two thin lines on the wall's lip are drawn live, so that they stay crisp at every size.
//!
//! Every coordinate counts from the dial's centre, in local px, y down.

use super::dial::{shade, Lamps};
use super::hardware::{seat_colour, side_light, wall_light, REACH, SEATS};
use super::motion::Flood;
use fh6_kit::cluster::Setup;
use fh6_kit::{deg, vec2, BlendMode, Color, Glow, Gradient, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// The housing's picture: its corner and its size. The dial is cut out of it.
const HOUSING: Rect = Rect {
    min: Vec2::new(-744.0, -294.0),
    max: Vec2::new(744.0, 314.0),
};
/// The lights the housing was rendered under: at rest, and swung either way by lateral G
/// (degrees, as `VirtualLight` counts them).
const KEYS: [f32; 3] = [-135.0, -160.0, -110.0];
/// Black behind the housing's slits, over the lower pad and beside the switches: the left side, the
/// right one is its mirror. Where the car's own dials are only dimmed behind the dash, their light
/// would shine through (TJX, 2026-12-22).
const BACKS: [Rect; 2] = [
    Rect {
        min: Vec2::new(-642.0, 250.0),
        max: Vec2::new(-219.0, 274.0),
    },
    Rect {
        min: Vec2::new(-684.0, -84.0),
        max: Vec2::new(-629.0, 229.0),
    },
];
/// The pod's outer edge, for the compact layout, which shows nothing else of the housing.
const POD: f32 = 264.4;
/// The hole in the housing, and a little more, so that no seam shows.
const HOLE: f32 = 236.0;
/// The face ends and the wall begins here.
const FACE: f32 = 207.0;
/// The side of one of the face's six cells, three in a row.
const FACE_CELL: f32 = 416.0;
/// The side of the wall's picture.
const WALL_CELL: f32 = 472.0;
/// The side of the cap's picture round its radius, full and compact.
const CAP_CELL: [f32; 2] = [164.0, 216.0];
/// A raised block: its inner and outer radius and its width, with rounded corners.
const BLOCK: [f32; 4] = [190.0, 217.0, 9.8, 1.2];
/// Its steel in the cockpit's own light (linear), and how much of the lamps' light comes back from its
/// level top: together 0.03, a dark blue, as on photo 01.
const STEEL: [f32; 3] = [0.0035, 0.0048, 0.0065];
/// See [`STEEL`].
const TOP: f32 = 0.062;
/// Its edges catch the light as thin lines, each side its own: how far from the middle, how wide, how
/// bright, and how far they pale.
const GLINT: [f32; 4] = [4.45, 0.9, 0.72, 0.35];
/// A block's two cells side by side, lit from its left and from its right, and where they stand.
const BLOCK_CELL: Vec2 = Vec2::new(16.0, 34.0);
/// See [`BLOCK_CELL`].
const BLOCK_MID: f32 = 203.5;
/// Its inner end is a short facet that leans down to the dial. Where it meets the level top runs a thin
/// bright edge: how far out it is, and its light against that of the two long edges.
const RIDGE: [f32; 2] = [194.6, 0.5];
/// The colour and level of the day's light on the gear cap's top: with the lamps' light on it the metal
/// reads 0.02, a cool dark steel, as on the board.
const CAP_DAY: [f32; 3] = [0.45, 0.56, 0.68];
/// The needle's picture, upright: its width, and how far it reaches from the centre.
const NEEDLE: [f32; 3] = [16.0, 76.0, 184.0];
/// The compact dial's needle is this much wider.
const COMPACT_WIDE: f32 = 1.7;
/// The lens at 12 o'clock, lit: corner and size.
const STROBE: Rect = Rect {
    min: Vec2::new(-20.0, -255.0),
    max: Vec2::new(20.0, -238.0),
};
/// The tyre lamp's cells, unlit and lit.
const TYRE: Rect = Rect {
    min: Vec2::new(-16.0, -151.0),
    max: Vec2::new(16.0, -119.0),
};
/// The lines that run round the lip of the lit wall, measured on the car: the bright edge itself and,
/// past a dark gap, a thinner one. Radius, width, and how much brighter than the wall under the lip.
const LINES: [[f32; 3]; 2] = [[230.7, 2.0, 1.52], [234.8, 1.4, 0.76]];
/// Where the light on the lines is worked out (degrees clockwise from 12): from the last place back to
/// the first it runs on. So placed, straight ramps between them keep within 9% of the six lamps' light,
/// which nobody sees on a line of 2 px.
const STOPS: [f32; 7] = [14.0, 71.0, 135.0, 187.0, 245.0, 257.0, 315.0];
/// A line pales towards white by this share, as on the photo.
const PALE: f32 = 0.2;
/// Right under the lip the wall bends and mirrors the lamp behind it: on photo 01 a pale band swells
/// there beside the lamp and thins out to nothing. It is paler than the wall and hardly brighter. The
/// line it glows from, how soft it is, how bright it is and how far it pales.
const GLEAM: [f32; 4] = [229.6, 2.0, 0.5, 0.6];
/// How far from a lamp the band is seen (px along the wall).
const GLEAM_REACH: f32 = 75.0;
/// Where its light is worked out, as [`STOPS`] are for the lines; ramps between them keep within 0.17 of
/// the band's own peak.
const GLEAM_STOPS: [f32; 7] = [21.0, 67.0, 121.0, 190.0, 255.0, 322.0, 348.0];
/// The pictures of all six lamps hold this many times the light of one lamp's at the same value.
const WHOLE: f32 = 1.6;
/// How strong each picture is drawn, so that the light on the dial is the board's.
const LEVEL: Levels = Levels {
    face: 1.07,
    wall: 0.66,
    cap: 1.42,
    block: 1.26,
};
/// The pictures hold the green of full light: strong blue light turns to cyan on the car, and there
/// its green is 0.65 of its blue. The lamps' own colour says 0.42, so green is drawn this much stronger.
const FULL_GREEN: f32 = 0.65 / 0.42;
/// The ground between the streaks in the drive's light, which is weak and so a deeper blue. It goes
/// out lamp by lamp as they turn amber: at the shift the ground is black metal.
const GROUND: f32 = 0.048;

struct Levels {
    face: f32,
    wall: f32,
    cap: f32,
    block: f32,
}

/// A part's light: from one lamp at a time, and from all six.
#[derive(Debug, Clone, Copy)]
struct Lit {
    one: ImageId,
    all: ImageId,
}

/// The pictures. Either all of them are there or the dash draws its plain stand-ins.
#[derive(Debug, Clone)]
pub(super) struct Plates {
    housing: [ImageId; 3],
    face: Lit,
    wall: Lit,
    /// The grain of the wall's metal.
    grain: ImageId,
    /// The full layout's and the compact layout's.
    cap: [Lit; 2],
    /// The same caps in the housing's light, a cell for each of [`KEYS`].
    cap_day: [ImageId; 2],
    block: ImageId,
    needle: ImageId,
    strobe: ImageId,
    tyre_lamp: ImageId,
}

/// Cell `(column, row)` of a picture that holds `columns` by `rows` of them.
fn cell(column: usize, row: usize, columns: usize, rows: usize) -> Rect {
    let (w, h) = (1.0 / columns as f32, 1.0 / rows as f32);
    Rect::from_xywh(column as f32 * w, row as f32 * h, w, h)
}

/// `left` on the other side of the dial.
fn mirrored(left: Rect) -> Rect {
    Rect {
        min: vec2(-left.max.x, left.min.y),
        max: vec2(-left.min.x, left.max.y),
    }
}

/// The other key the housing's light leans to at `angle` (degrees), and how far.
fn lean(angle: f32) -> (usize, f32) {
    let other = if angle < KEYS[0] { 1 } else { 2 };
    let t = (angle - KEYS[0]) / (KEYS[other] - KEYS[0]);
    (other, t.clamp(0.0, 1.0))
}

/// A lamp's colour as it looks at full light.
fn full([r, g, b]: [f32; 3]) -> [f32; 3] {
    [r, g * FULL_GREEN, b]
}

/// `light` at `level` with a share `pale` of the way to white, as a bright edge of metal shows it.
fn glint(light: [f32; 3], pale: f32, level: f32) -> Color {
    let light = full(light);
    let most = light.into_iter().fold(0.0, f32::max);
    let [r, g, b] = light.map(|c| (c + (most - c) * pale) * level);
    Color::linear(r, g, b, 1.0)
}

/// `light` at `level`, as the tint of a picture of light, which is added. It may pass 1: the kit
/// draws in linear light and only the last pass cuts it off.
fn tint(light: [f32; 3], level: f32) -> Color {
    let [r, g, b] = full(light).map(|c| c * level);
    Color::linear(r, g, b, 1.0)
}

fn square(side: f32) -> Rect {
    Rect::from_center_size(Vec2::ZERO, Vec2::splat(side))
}

impl Plates {
    /// Loads the pictures; `None` when the folder or one of them is missing.
    pub(super) fn load(setup: &mut Setup<'_>) -> Option<Self> {
        let folder = setup.assets?.join("clusters/t50_floodlit");
        let mut load = |name: &str| {
            let path = folder.join(name);
            if !path.is_file() {
                return None;
            }
            setup
                .images
                .load_file(setup.device, setup.queue, &path, None)
                .map_err(|e| tracing::warn!("T50Floodlit: {name} not loaded: {e}"))
                .ok()
        };
        let mut lit = |name: &str| {
            Some(Lit {
                one: load(&format!("{name}.png"))?,
                all: load(&format!("{name}_all.png"))?,
            })
        };
        let (face, wall, cap) = (lit("face")?, lit("wall")?, [lit("cap")?, lit("cap_compact")?]);
        Some(Self {
            housing: [
                load("housing_k0.png")?,
                load("housing_k1.png")?,
                load("housing_k2.png")?,
            ],
            face,
            wall,
            grain: load("wall_grain.png")?,
            cap,
            cap_day: [load("cap_day.png")?, load("cap_compact_day.png")?],
            block: load("block.png")?,
            needle: load("needle.png")?,
            strobe: load("strobe.png")?,
            tyre_lamp: load("tyre_lamp.png")?,
        })
    }

    /// What the driver can turn off. `angle` is where the housing's light comes from (degrees).
    pub(super) fn housing(&self, p: &mut Painter<'_>, angle: f32, compact: bool) {
        let shape = if compact {
            Shape::circle(Vec2::ZERO, POD)
        } else {
            Shape::rect(HOUSING)
        };
        if !compact {
            for back in BACKS.into_iter().flat_map(|left| [left, mirrored(left)]) {
                p.fill(&Shape::rect(back), Color::BLACK);
            }
        }
        let (other, t) = lean(angle);
        p.fill(&shape, ImagePaint::new(self.housing[0], HOUSING));
        if t > 1e-3 {
            let paint = ImagePaint::new(self.housing[other], HOUSING);
            p.fill(&shape, paint.tint(Color::WHITE.fade(t)));
        }
    }

    /// The black dial, and the lamps' light on its face and on the wall round it.
    pub(super) fn light(&self, p: &mut Painter<'_>, flood: &Flood, lamps: &Lamps) {
        p.fill(&Shape::circle(Vec2::ZERO, HOLE), Color::BLACK);
        let blue = flood.amber.iter().map(|a| 1.0 - a).sum::<f32>() / SEATS.len() as f32;
        let [r, g, b] = lamps.drive.map(|c| c * GROUND * flood.level * blue);
        p.fill(&Shape::circle(Vec2::ZERO, FACE), Color::linear(r, 0.7 * g, b, 1.0));
        let glow = flood.level * flood.exposure();
        let (on_face, on_wall) = (glow * LEVEL.face, glow * flood.rim() * LEVEL.wall);
        let disc = Shape::circle(Vec2::ZERO, FACE);
        let ring = Shape::ring(Vec2::ZERO, (FACE + HOLE) * 0.5, HOLE - FACE);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            if flood.one_colour() {
                let colour = tint(seat_colour(0, flood, lamps, 0.0), on_face * WHOLE);
                p.fill(&disc, ImagePaint::new(self.face.all, square(FACE_CELL)).tint(colour));
                let colour = tint(seat_colour(0, flood, lamps, flood.red), on_wall * WHOLE);
                p.fill(&ring, ImagePaint::new(self.wall.all, square(WALL_CELL)).tint(colour));
                return;
            }
            for (i, (seat, weight)) in SEATS.into_iter().enumerate() {
                // The face's cells carry each lamp's own strength already.
                let paint = ImagePaint {
                    uv: cell(i % 3, i / 3, 3, 2),
                    ..ImagePaint::new(self.face.one, square(FACE_CELL))
                };
                p.fill(&disc, paint.tint(tint(seat_colour(i, flood, lamps, 0.0), on_face)));
                let wall = tint(seat_colour(i, flood, lamps, flood.red), on_wall * weight);
                p.scoped(|p| {
                    p.rotate_about(deg(seat), Vec2::ZERO);
                    p.fill(&ring, ImagePaint::new(self.wall.one, square(WALL_CELL)).tint(wall));
                });
            }
        });
        // Where the face meets the wall the car has a dark seam.
        p.fill(&Shape::ring(Vec2::ZERO, FACE + 0.2, 1.6), shade(0.75));
        Self::lines(p, flood, lamps);
    }

    /// The grain of the blasted wall, over its light and over the red step on it.
    pub(super) fn grain(&self, p: &mut Painter<'_>) {
        let ring = Shape::ring(Vec2::ZERO, (FACE + HOLE) * 0.5, HOLE - FACE);
        p.fill(&ring, ImagePaint::new(self.grain, square(WALL_CELL)));
    }

    /// The gleam under the wall's lip and the lines round it, each lit by the lamps near it.
    fn lines(p: &mut Painter<'_>, flood: &Flood, lamps: &Lamps) {
        let level = flood.exposure() * flood.rim() * LEVEL.wall;
        let round = |stops: [f32; 7], reach: f32, pale: f32, share: f32| {
            let mut round = Gradient::conic(Vec2::ZERO, deg(stops[0] - 90.0));
            for at in stops.into_iter().chain([stops[0] + 360.0]) {
                let light = glint(wall_light(at, reach, flood, lamps), pale, level * share);
                round = round.stop((at - stops[0]) / 360.0, light);
            }
            round
        };
        let [radius, sigma, share, pale] = GLEAM;
        p.scoped(|p| {
            // It ends at the lip.
            p.clip(square(2.0 * LINES[0][0]), LINES[0][0]);
            p.set_blend(BlendMode::Add);
            let band = Glow {
                fill_inside: true,
                ..Glow::new(sigma, 1.0)
            };
            p.glow(
                &Shape::ring(Vec2::ZERO, radius, 1.0),
                round(GLEAM_STOPS, GLEAM_REACH, pale, share),
                band,
            );
        });
        for [radius, width, share] in LINES {
            p.fill(
                &Shape::ring(Vec2::ZERO, radius, width),
                round(STOPS, REACH, PALE, share),
            );
        }
    }

    /// The raised block at `angle`: its steel, the light on its two sides and its end, and the thin glints
    /// along its edges.
    pub(super) fn block(&self, p: &mut Painter<'_>, angle: f32, flood: &Flood, lamps: &Lamps) {
        let rect = Rect::from_center_size(vec2(0.0, -BLOCK_MID), BLOCK_CELL);
        let sides = side_light(angle, flood, lamps);
        let [inner, outer, wide, corner] = BLOCK;
        let glow = flood.level * flood.exposure() * TOP;
        let mut top = seat_colour(1, flood, lamps, flood.red).map(|c| c * glow);
        for (top, steel) in top.iter_mut().zip(STEEL) {
            *top += steel;
        }
        p.scoped(|p| {
            p.rotate_about(deg(angle), Vec2::ZERO);
            let steel = Rect::from_points(vec2(-0.5 * wide, -outer), vec2(0.5 * wide, -inner));
            let [r, g, b] = top;
            p.fill(&Shape::round_rect(steel, corner), Color::linear(r, g, b, 1.0));
            p.set_blend(BlendMode::Add);
            for (side, light) in sides.into_iter().enumerate() {
                let paint = ImagePaint {
                    uv: cell(side, 0, 2, 1),
                    ..ImagePaint::new(self.block, rect)
                };
                let level = flood.exposure() * LEVEL.block;
                p.fill(&Shape::rect(rect), paint.tint(tint(light, level)));
            }
            let [out, thin, level, pale] = GLINT;
            let ([ridge, less], level) = (RIDGE, level * flood.exposure());
            let long = outer - corner - ridge;
            for (side, light) in [-out, out].into_iter().zip(sides) {
                let edge = Rect::from_center_size(vec2(side, -ridge - 0.5 * long), vec2(thin, long));
                p.fill(&Shape::rect(edge), glint(light, pale, level));
            }
            // The ridge mirrors the lit wall across the dial.
            let across = wall_light(angle + 180.0, REACH, flood, lamps);
            let edge = Rect::from_center_size(vec2(0.0, -ridge), vec2(2.0 * out - thin, thin));
            p.fill(&Shape::rect(edge), glint(across, pale, level * less));
        });
    }

    /// The needle's shaft at `angle` degrees clockwise from 12. It keeps its own white, as on the car;
    /// its flanks and its red tip are drawn over it (`hardware.rs`).
    pub(super) fn needle(&self, p: &mut Painter<'_>, angle: f32, compact: bool) {
        let [width, from, to] = NEEDLE;
        let half = width * 0.5 * if compact { COMPACT_WIDE } else { 1.0 };
        let rect = Rect::from_points(vec2(-half, -to), vec2(half, -from));
        p.scoped(|p| {
            p.rotate_about(deg(angle), Vec2::ZERO);
            p.image(rect, self.needle);
        });
    }

    /// The gear cap of radius `cap`, its turned top in the housing's light, which comes from `angle`
    /// (degrees).
    pub(super) fn cap(&self, p: &mut Painter<'_>, angle: f32, cap: f32, compact: bool) {
        let size = usize::from(compact);
        let disc = Shape::circle(Vec2::ZERO, cap + 0.5);
        p.fill(&disc, Color::BLACK);
        let (other, t) = lean(angle);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for (key, share) in [(0, 1.0 - t), (other, t)] {
                if share > 1e-3 {
                    let paint = ImagePaint {
                        uv: cell(key, 0, KEYS.len(), 1),
                        ..ImagePaint::new(self.cap_day[size], square(CAP_CELL[size]))
                    };
                    let [r, g, b] = CAP_DAY.map(|c| c * share);
                    p.fill(&disc, paint.tint(Color::linear(r, g, b, 1.0)));
                }
            }
        });
    }

    /// The light of all six lamps on the cap's turned side.
    pub(super) fn cap_light(&self, p: &mut Painter<'_>, cap: f32, compact: bool, flood: &Flood, lamps: &Lamps) {
        let size = usize::from(compact);
        let (rect, disc) = (square(CAP_CELL[size]), Shape::circle(Vec2::ZERO, cap + 1.0));
        let glow = flood.level * flood.exposure() * LEVEL.cap;
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            if flood.one_colour() {
                let colour = tint(seat_colour(0, flood, lamps, flood.red), glow * WHOLE);
                p.fill(&disc, ImagePaint::new(self.cap[size].all, rect).tint(colour));
                return;
            }
            for (i, (seat, weight)) in SEATS.into_iter().enumerate() {
                let colour = tint(seat_colour(i, flood, lamps, flood.red), glow * weight);
                p.scoped(|p| {
                    p.rotate_about(deg(seat), Vec2::ZERO);
                    p.fill(&disc, ImagePaint::new(self.cap[size].one, rect).tint(colour));
                });
            }
        });
    }

    /// The lens at 12 o'clock, the only part that ever flashes: `lit` from 0, dark, to 1.
    pub(super) fn window(&self, p: &mut Painter<'_>, lit: f32) {
        if lit <= 0.0 {
            return;
        }
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let hot = Color::linear(lit, 0.96 * lit, 0.90 * lit, 1.0);
            p.fill(&Shape::rect(STROBE), ImagePaint::new(self.strobe, STROBE).tint(hot));
        });
    }

    /// The tyre lamp over the cap: lit while the tyres are cold.
    pub(super) fn tyre_lamp(&self, p: &mut Painter<'_>, lit: bool) {
        let paint = ImagePaint {
            uv: cell(usize::from(lit), 0, 2, 1),
            ..ImagePaint::new(self.tyre_lamp, TYRE)
        };
        p.fill(&Shape::rect(TYRE), paint);
    }
}

#[cfg(test)]
mod tests {
    use super::super::CENTRE;
    use super::*;
    use crate::binnacle;
    use fh6_core::config::AppConfig;
    use fh6_core::theme::ClusterTheme;
    use fh6_kit::images::decode_png;
    use fh6_kit::scrim::Stand;
    use fh6_kit::shape::polygon_distance;

    #[test]
    fn the_cut_out_in_the_carbon_follows_the_housing() {
        let stand = binnacle::row(ClusterTheme::T50Floodlit, &AppConfig::default()).map(|row| row.stand);
        let Some(Stand::Case(Shape::Polygon { points })) = stand else {
            panic!("the housing is not the dash's own case: {stand:?}");
        };
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/clusters/t50_floodlit");
        for key in 0..KEYS.len() {
            let bytes = std::fs::read(format!("{folder}/housing_k{key}.png")).expect("the housing's picture");
            let (w, h, rgba) = decode_png(&bytes).expect("it decodes");
            let (w, h) = (w as usize, h as usize);
            // Past the picture's last pixel `wrapping_sub` gives a place far outside it.
            let solid = |x: usize, y: usize| x < w && y < h && rgba[4 * (y * w + x) + 3] >= 128;
            let mut edge = Vec::new();
            for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                let inside =
                    solid(x.wrapping_sub(1), y) && solid(x + 1, y) && solid(x, y.wrapping_sub(1)) && solid(x, y + 1);
                if solid(x, y) && !inside {
                    edge.push(vec2(x as f32 + 0.5, y as f32 + 0.5) + HOUSING.min + CENTRE);
                }
            }
            for at in &edge {
                let past = polygon_distance(points, *at);
                assert!(
                    past < 2.9,
                    "key {key}: the housing reaches {past} px past its cut-out at {at:?}"
                );
            }
            for corner in points {
                let beside = edge.iter().map(|at| (*at - *corner).length()).fold(f32::MAX, f32::min);
                assert!(
                    beside < 3.2,
                    "key {key}: the cut-out's corner {corner:?} stands {beside} px from the housing"
                );
            }
        }
    }

    #[test]
    fn a_dimmed_dial_behind_the_dash_does_not_shine_through_its_housing() {
        let stand = binnacle::row(ClusterTheme::T50Floodlit, &AppConfig::default()).map(|row| row.stand);
        let Some(Stand::Case(Shape::Polygon { points })) = stand else {
            panic!("the housing is not the dash's own case: {stand:?}");
        };
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/clusters/t50_floodlit");
        let backs = BACKS.map(|left| [left, mirrored(left)]);
        for key in 0..KEYS.len() {
            let bytes = std::fs::read(format!("{folder}/housing_k{key}.png")).expect("the housing's picture");
            let (w, h, rgba) = decode_png(&bytes).expect("it decodes");
            let (mut slits, mut open) = (0, 0);
            for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                let at = vec2(x as f32 + 0.5, y as f32 + 0.5) + HOUSING.min;
                let see_through = rgba[4 * (y * w + x) as usize + 3] < 250 && at.length() > HOLE + 2.0;
                if see_through && polygon_distance(points, at + CENTRE) < -1.5 {
                    slits += 1;
                    open += u32::from(!backs.iter().flatten().any(|back| back.contains(at)));
                }
            }
            // What is left are crevices of a few pixels between the knobs, at the very edge.
            assert!(slits > 4000, "key {key}: only {slits} px of slits, so the backs can go");
            assert!(open < 400, "key {key}: light comes through {open} px of the housing");
        }
    }

    #[test]
    fn the_housings_light_leans_to_the_side_the_car_does() {
        assert_eq!(lean(KEYS[0]).1, 0.0);
        assert_eq!(lean(KEYS[1]), (1, 1.0));
        assert_eq!(lean(KEYS[2]), (2, 1.0));
        let (other, t) = lean(-147.5);
        assert!(other == 1 && (t - 0.5).abs() < 1e-4);
        assert_eq!(lean(-300.0), (1, 1.0), "never past a key");
    }

    #[test]
    fn eight_stops_follow_the_six_lamps_round_the_lip() {
        let mut flood = Flood::default();
        flood.level = 1.0;
        for (stops, reach, share_of_itself) in [(STOPS, REACH, true), (GLEAM_STOPS, GLEAM_REACH, false)] {
            let blue = |at: f32| wall_light(at, reach, &flood, &Lamps::OWN)[2];
            let peak = (0_u16..360).map(|at| blue(f32::from(at))).fold(0.0, f32::max);
            for at in 0_u16..360 {
                let at = stops[0] + f32::from(at);
                let after = stops.iter().position(|&s| s > at).unwrap_or(stops.len());
                let (a, b) = (stops[after - 1], *stops.get(after).unwrap_or(&(stops[0] + 360.0)));
                let ramp = blue(a) + (blue(b) - blue(a)) * (at - a) / (b - a);
                let off = (ramp - blue(at)).abs();
                let fits = if share_of_itself {
                    off < 0.095 * blue(at)
                } else {
                    off < 0.17 * peak
                };
                assert!(fits, "{at}: {ramp} for {}", blue(at));
            }
        }
    }

    #[test]
    fn a_cell_is_its_share_of_the_picture() {
        let c = cell(2, 1, 3, 2);
        assert!((c.min.x - 2.0 / 3.0).abs() < 1e-6 && (c.min.y - 0.5).abs() < 1e-6);
        assert!((c.max.x - 1.0).abs() < 1e-6 && (c.max.y - 1.0).abs() < 1e-6);
    }
}
