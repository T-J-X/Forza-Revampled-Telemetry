//! Draws the instrument itself: the pod with its lip and wall, the light the six lamps throw into
//! it, the raised blocks, the needle, the gear cap, and the hoods and glass of the two screens.
//! These are plain shapes that stand in for the rendered parts (`tools/asset-forge`, recipe
//! `t50_floodlit`) when a player has no `assets/`; the light on them tells the same story.
//!
//! Every coordinate counts from the dial's centre, in local px, y down.

use super::dial::{exposed, shade, Lamps};
use super::motion::{Flood, LAMPS};
use super::panels::Pen;
use super::plates::Plates;
use super::scale::ray;
use fh6_kit::cluster::Setup;
use fh6_kit::{deg, vec2, Cap, Color, Gradient, Painter, Rect, Shadow, Shape, Stroke, Vec2};

/// The pod's outer edge.
const POD: f32 = 264.0;
/// The lip's inner edge, the wall's top edge and the face's edge.
const LIP: f32 = 234.0;
/// See [`LIP`].
const WALL: f32 = 230.4;
/// See [`LIP`].
const FACE: f32 = 207.0;
/// A block at a thousand, standing from the wall over the rail: its inner and outer radius.
const BLOCK: [f32; 2] = [190.0, 217.0];
/// The needle: where its red tip starts and where it ends, short of the blocks as on the car.
const TIP: [f32; 2] = [171.0, 179.0];
/// Half the needle's width at the cap and at the tip, nearly the same: its dark edge, its bright
/// flanks, the dark ridge between them and the red tip.
const EDGE: [f32; 2] = [3.6, 3.2];
/// See [`EDGE`].
const FLANKS: [f32; 2] = [3.0, 2.7];
/// See [`EDGE`].
const RIDGE: [f32; 2] = [0.55, 0.5];
/// See [`EDGE`].
const RED_TIP: [f32; 2] = [2.7, 2.6];
/// Half the width of the needle's shadow, from its soft edge in to its core.
const SHADOW: [f32; 3] = [4.7, 3.4, 2.1];
/// A shadow takes away its lamp's share of the light there, and at least this much of it.
const SHADOW_LEAST: f32 = 0.25;
/// Where the lamps sit (degrees clockwise from 12) and how strong each is, in the order of
/// [`Flood::amber`].
pub(super) const SEATS: [(f32, f32); LAMPS] = [
    (326.0, 0.85),
    (62.0, 1.0),
    (96.0, 0.5),
    (178.0, 0.55),
    (208.0, 0.4),
    (292.0, 0.45),
];
/// A lamp's radius and its height over the face, and the needle's height, for its shadows.
const LAMP: [f32; 2] = [222.0, 50.0];
/// The upright edge of a raised block mirrors the lit wall this many degrees to its own side, and
/// this far (px) from its lamp the wall still glows there.
const MIRRORS: f32 = 27.0;
/// See [`MIRRORS`].
const GLOW: f32 = 125.0;
/// The wall itself is lit far more evenly than its glow: a lamp reaches this far (px) along it.
const REACH: f32 = 200.0;
/// See [`LAMP`].
const NEEDLE_H: f32 = 8.0;

/// One side's hood and glass, right of the dial as drawn on the board.
#[derive(Debug, Clone)]
struct Wing {
    hood: Vec<Vec2>,
    glass: Vec<Vec2>,
}

impl Wing {
    /// `side` is 1 for the right and -1 for the left.
    fn new(side: f32) -> Self {
        let hood = Pen::at(Vec2::ZERO, 186.0, -208.0)
            .curve([212.0, -234.0], [236.0, -243.0], [268.0, -242.0])
            .curve([420.0, -238.0], [556.6, -224.0], [643.3, -200.0])
            .curve([703.7, -182.0], [737.6, -146.0], [741.4, -100.0])
            .line(742.4, -82.0)
            .curve([741.4, -58.0], [731.0, -47.0], [714.1, -47.0])
            .line(671.6, -47.0)
            .curve([650.9, -47.0], [641.5, -58.0], [635.8, -78.0])
            .curve([618.8, -134.0], [573.6, -166.0], [509.4, -179.0])
            .curve([426.0, -193.0], [330.0, -199.0], [250.0, -200.0])
            .line(186.0, -200.0);
        // The glass follows the pod on its inner side and is cut off at the foot by the strut.
        let mut glass = Pen::at(Vec2::ZERO, 608.0, -34.0)
            .bend([622.0, -34.0], [622.0, -20.0])
            .line(622.0, 234.0)
            .bend([622.0, 248.0], [608.0, 248.0])
            .line(243.0, 248.0)
            .line(199.2, 191.8);
        for i in 0..=8_u8 {
            let y = 172.0 - f32::from(i) * 25.75;
            glass = glass.line((271.0_f32 * 271.0 - y * y).sqrt(), y);
        }
        let mirrored = |pen: &Pen| -> Vec<Vec2> { pen.points().iter().map(|p| vec2(p.x * side, p.y)).collect() };
        Self {
            hood: mirrored(&hood),
            glass: mirrored(&glass),
        }
    }
}

/// The instrument's metal: the rendered parts, or plain stand-ins without them.
#[derive(Debug, Clone)]
pub(super) struct Hardware {
    wings: [Wing; 2],
    plates: Option<Plates>,
}

/// The needle's corners from `from` to `to` px out along `dir`, `half` its width at both ends.
fn blade(dir: Vec2, [from, to]: [f32; 2], [a, b]: [f32; 2]) -> [Vec2; 4] {
    let side = dir.perp();
    [
        dir * from + side * a,
        dir * to + side * b,
        dir * to - side * b,
        dir * from - side * a,
    ]
}

/// Where a point at the needle's height throws its shadow on the face, seen from `lamp`.
fn shadow_of(point: Vec2, lamp: Vec2) -> Vec2 {
    lamp + (point - lamp) * (LAMP[1] / (LAMP[1] - NEEDLE_H))
}

/// How much of the light at `at` on the face comes from lamp `i`. A lamp's light falls off with
/// the square of its distance and with the angle at which it meets the face.
fn share(i: usize, at: Vec2) -> f32 {
    let light = |(seat, weight): (f32, f32)| {
        let off = at - ray(seat) * LAMP[0];
        weight / (off.dot(off) + LAMP[1] * LAMP[1]).powf(1.5)
    };
    light(SEATS[i]) / SEATS.into_iter().map(light).sum::<f32>()
}

/// Which light lamp `i` shines in: the drive's, the shift's, or red on the limiter.
pub(super) fn seat_colour(i: usize, light: &Flood, lamps: &Lamps, red: f32) -> [f32; 3] {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * t);
    mix(mix(lamps.drive, lamps.shift, light.amber[i]), lamps.limiter, red)
}

/// The same at the strength lamp `i` has.
fn seat_light(i: usize, light: &Flood, lamps: &Lamps, red: f32) -> [f32; 3] {
    let weight = SEATS[i].1 * light.level;
    seat_colour(i, light, lamps, red).map(|c| c * weight)
}

/// How much of a lamp's light arrives at a place on the wall `off` degrees away from it, when the
/// lamp reaches `reach` px along the wall.
fn along(off: f32, reach: f32) -> f32 {
    let way = 2.0 * LAMP[0] * (deg(off) * 0.5).sin();
    (reach / way.hypot(reach)).powi(3)
}

/// The light on the wall at `angle` degrees, right under the lip.
pub(super) fn wall_light(angle: f32, light: &Flood, lamps: &Lamps) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for (i, (seat, _)) in SEATS.into_iter().enumerate() {
        let near = along(angle - seat, REACH);
        for (sum, c) in sum.iter_mut().zip(seat_light(i, light, lamps, light.red)) {
            *sum += c * near;
        }
    }
    sum
}

/// The light on the two edges of the block at `angle` degrees, the left one first. An edge mirrors
/// the lit wall [`MIRRORS`] degrees to its own side; a lamp right there gives it all it has.
pub(super) fn side_light(angle: f32, light: &Flood, lamps: &Lamps) -> [[f32; 3]; 2] {
    [-MIRRORS, MIRRORS].map(|side| {
        let mut sum = [0.0; 3];
        for (i, (seat, _)) in SEATS.into_iter().enumerate() {
            let near = along(seat - angle - side, GLOW);
            for (sum, c) in sum.iter_mut().zip(seat_light(i, light, lamps, light.red)) {
                *sum += c * near;
            }
        }
        sum
    })
}

/// The shadow lamp `i` throws of the needle's stretch `reach` along `dir`: as deep as that lamp's
/// share of the light, so it is plain where the lamp shines and nothing on the dark ground.
fn needle_shadow(p: &mut Painter<'_>, i: usize, dir: Vec2, reach: [f32; 2], wide: f32) {
    const STOPS: u8 = 4;
    let lamp = ray(SEATS[i].0) * LAMP[0];
    let [from, to] = reach.map(|r| shadow_of(dir * r, lamp));
    let mut depth = Gradient::linear(from, to);
    for k in 0..=STOPS {
        let t = f32::from(k) / f32::from(STOPS);
        let whole = share(i, from + (to - from) * t).clamp(SHADOW_LEAST, 1.0);
        // Three layers together make the whole depth in the core.
        let layer = 1.0 - (1.0 - whole).powf(1.0 / SHADOW.len() as f32);
        depth = depth.stop(t, Color::BLACK.with_alpha(layer));
    }
    for half in SHADOW {
        let points = blade(dir, reach, [half * wide; 2]).map(|c| shadow_of(c, lamp));
        p.fill(&Shape::Polygon { points: &points }, depth);
    }
}

impl Hardware {
    pub(super) fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            wings: [Wing::new(-1.0), Wing::new(1.0)],
            plates: Plates::load(setup),
        }
    }

    /// The rendered parts, when they are there.
    pub(super) fn plates(&self) -> Option<&Plates> {
        self.plates.as_ref()
    }

    /// What the driver can turn off: the pod's shell and, in the full layout, the hoods and the
    /// screens' glass. `angle` is where its light comes from (degrees).
    pub(super) fn housing(&self, p: &mut Painter<'_>, angle: f32, compact: bool) {
        if let Some(plates) = &self.plates {
            plates.housing(p, angle, compact);
            return;
        }
        if !compact {
            for wing in &self.wings {
                let glass = Shape::Polygon { points: &wing.glass };
                p.fill(&glass, Color::rgb_u32(0x04_0506));
                p.stroke(&glass, Color::rgb_u32(0x2E_353D), Stroke::new(1.6));
                p.fill(
                    &Shape::Polygon { points: &wing.hood },
                    Gradient::linear(vec2(0.0, -243.0), vec2(0.0, -47.0))
                        .stop(0.0, Color::rgb_u32(0x26_3142))
                        .stop(0.3, Color::rgb_u32(0x10_1722))
                        .stop(1.0, Color::rgb_u32(0x04_0609)),
                );
            }
        }
        p.fill(
            &Shape::circle(Vec2::ZERO, POD),
            Gradient::linear(vec2(-POD, -POD), vec2(POD, POD))
                .stop(0.15, Color::rgb_u32(0x2B_333B))
                .stop(0.5, Color::rgb_u32(0x12_161A))
                .stop(0.85, Color::rgb_u32(0x07_090B)),
        );
        p.fill(
            &Shape::ring(Vec2::ZERO, (POD + LIP) * 0.5 - 4.0, POD - LIP - 14.0),
            Gradient::linear(vec2(-POD, -POD), vec2(POD, POD))
                .stop(0.15, Color::rgb_u32(0x3E_4851))
                .stop(0.5, Color::rgb_u32(0x1A_1F24))
                .stop(0.85, Color::rgb_u32(0x2A_3138)),
        );
    }

    /// The black face, the wall round it and the lamps' light on both.
    pub(super) fn face(&self, p: &mut Painter<'_>, light: &Flood, lamps: &Lamps) {
        if let Some(plates) = &self.plates {
            plates.light(p, light, lamps);
            return;
        }
        p.fill(&Shape::circle(Vec2::ZERO, LIP), Color::rgb_u32(0x02_0304));
        p.fill(&Shape::circle(Vec2::ZERO, FACE), Color::rgb_u32(0x05_070A));
        let r = (WALL + FACE) * 0.5;
        for (i, (at, _)) in SEATS.into_iter().enumerate() {
            let glow = exposed(seat_light(i, light, lamps, light.red), 0.8);
            for (sweep, width, sigma, share) in [(64.0, 14.0, 7.0, 0.55), (34.0, 8.0, 3.5, 0.8)] {
                let arc = Shape::arc(
                    Vec2::ZERO,
                    r,
                    width,
                    deg(at - sweep * 0.5 - 90.0),
                    deg(sweep),
                    Cap::Round,
                );
                p.shadow(&arc, Shadow::new(Vec2::ZERO, sigma, glow.with_alpha(share)));
            }
        }
    }

    /// One raised block at each of `angles`, its near edge lit by the wall.
    pub(super) fn blocks(&self, p: &mut Painter<'_>, angles: impl Iterator<Item = f32>, light: &Flood, lamps: &Lamps) {
        let lit = exposed(seat_light(1, light, lamps, light.red), 0.7);
        for angle in angles {
            let dir = ray(angle);
            let part = |from: f32, to: f32, width: f32| Shape::Line {
                a: dir * from,
                b: dir * to,
                width_a: width,
                width_b: width,
                cap: Cap::Butt,
            };
            p.shadow(
                &part(BLOCK[0] - 1.0, BLOCK[1], 13.0),
                Shadow::new(Vec2::ZERO, 2.0, shade(0.75)),
            );
            p.fill(&part(BLOCK[0], BLOCK[1], 9.8), Color::rgb_u32(0x05_070A));
            if let Some(plates) = &self.plates {
                plates.block(p, angle, light, lamps);
                continue;
            }
            p.fill(&part(BLOCK[0] + 3.8, BLOCK[1], 6.4), Color::rgb_u32(0x27_313B));
            p.fill(&part(BLOCK[0] + 0.2, BLOCK[0] + 3.8, 6.4), lit);
        }
    }

    /// The needle at `angle` degrees clockwise from 12, leaving a cap of radius `cap`, and the
    /// shadows the two strongest lamps throw of it.
    pub(super) fn needle(
        &self,
        p: &mut Painter<'_>,
        angle: f32,
        cap: f32,
        compact: bool,
        light: &Flood,
        lamps: &Lamps,
    ) {
        let dir = ray(angle);
        let wide = if compact { 1.7 } else { 1.0 };
        p.scoped(|p| {
            p.clip(Rect::from_center_size(Vec2::ZERO, Vec2::splat(2.0 * FACE)), FACE);
            for lamp in 0..2 {
                needle_shadow(p, lamp, dir, [cap - 6.0, TIP[1]], wide);
            }
        });
        if let Some(plates) = &self.plates {
            plates.needle(p, angle, compact);
            return;
        }
        let mut part = |reach: [f32; 2], half: [f32; 2], ink: Color| {
            let points = blade(dir, reach, half.map(|h| h * wide));
            p.fill(&Shape::Polygon { points: &points }, ink);
        };
        let shaft = [cap - 8.0, TIP[0]];
        // Both flanks are lit alike, as on the car: there are lamps on either side.
        let lit = exposed(seat_light(1, light, lamps, 0.0), 2.0);
        part([cap - 8.0, TIP[1]], EDGE, Color::rgb_u32(0x10_161D));
        part(shaft, FLANKS, Color::rgb_u32(0xE9_EDF0).lerp(lit, 0.12));
        part(shaft, RIDGE, Color::rgb_u32(0x7C_858E));
        part(TIP, RED_TIP, Color::rgb_u32(0xEE_281C));
    }

    /// The gear cap: turned metal with a lit chamfer.
    pub(super) fn cap(&self, p: &mut Painter<'_>, cap: f32, compact: bool, light: &Flood, lamps: &Lamps) {
        p.shadow(
            &Shape::circle(Vec2::ZERO, cap + 3.0),
            Shadow::new(vec2(3.0, 7.0), 5.0, shade(0.8)),
        );
        if let Some(plates) = &self.plates {
            plates.cap(p, cap, compact, light, lamps);
            return;
        }
        let [left, right] = [0, 1].map(|i| exposed(seat_light(i, light, lamps, 0.0), 0.8));
        let edge = Color::rgb_u32(0x16_1A1F);
        p.fill(
            &Shape::circle(Vec2::ZERO, cap),
            Gradient::linear(ray(300.0) * cap, ray(62.0) * cap)
                .stop(0.0, left)
                .stop(0.35, edge)
                .stop(0.6, edge)
                .stop(1.0, right),
        );
        p.fill(
            &Shape::circle(Vec2::ZERO, cap - 7.0),
            Gradient::linear(vec2(0.0, -cap), vec2(0.0, cap))
                .stop(0.0, Color::rgb_u32(0x20_262C))
                .stop(1.0, Color::rgb_u32(0x0B_0E11)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_is_lit_as_evenly_as_on_the_car() {
        let mut light = Flood::default();
        light.level = 1.0;
        let round = (0_u16..360).map(|a| wall_light(f32::from(a), &light, &Lamps::OWN)[2]);
        let (least, most) = round.fold((f32::MAX, 0.0_f32), |(a, b), v| (a.min(v), b.max(v)));
        assert!((1.5..2.5).contains(&(most / least)), "{least} to {most}");
    }

    #[test]
    fn a_shadow_falls_away_from_its_lamp() {
        let lamp = ray(62.0) * LAMP[0];
        let tip = ray(200.0) * TIP[1];
        let shadow = shadow_of(tip, lamp);
        // On the line from the lamp through the point, H / (H - h) as far.
        let (to_tip, to_shadow) = (tip - lamp, shadow - lamp);
        assert!(to_tip.cross(to_shadow).abs() < 1e-2);
        assert!((to_shadow.length() / to_tip.length() - 50.0 / 42.0).abs() < 1e-4);
        // Pointing at the lamp, the shadow falls back toward the hub.
        let tip = ray(62.0) * TIP[1];
        assert!(shadow_of(tip, lamp).length() < tip.length());
    }

    #[test]
    fn a_shadow_is_as_deep_as_its_lamps_share_of_the_light() {
        for at in [Vec2::ZERO, ray(40.0) * 150.0, ray(200.0) * 180.0] {
            let all: f32 = (0..LAMPS).map(|i| share(i, at)).sum();
            assert!((all - 1.0).abs() < 1e-4, "{at:?}: {all}");
        }
        // Right under a lamp nearly all the light is its own; at the centre each has its weight.
        assert!(share(1, ray(62.0) * 180.0) > 0.7);
        let weights: f32 = SEATS.iter().map(|(_, w)| w).sum();
        assert!((share(0, Vec2::ZERO) - SEATS[0].1 / weights).abs() < 1e-4);
    }

    #[test]
    fn the_needle_stops_short_of_the_blocks() {
        const { assert!(TIP[1] + 8.0 < BLOCK[0]) };
        // Its red never moves apart from the needle, so it keeps the house level (RL18).
        assert!(Color::rgb_u32(0xEE_281C).luminance() < 0.2);
    }

    #[test]
    fn the_two_wings_mirror_each_other() {
        let [left, right] = &[Wing::new(-1.0), Wing::new(1.0)];
        for (l, r) in [(&left.hood, &right.hood), (&left.glass, &right.glass)] {
            assert_eq!(l.len(), r.len());
            assert!(l.iter().zip(r).all(|(l, r)| (l.x + r.x).abs() < 1e-3 && l.y == r.y));
        }
    }

    #[test]
    fn the_glass_keeps_clear_of_the_pod() {
        for p in &Wing::new(1.0).glass {
            assert!(p.length() > POD + 5.0, "{p:?}");
        }
    }

    #[test]
    fn the_lamps_turn_red_only_on_the_limiter() {
        let mut light = Flood::default();
        light.level = 1.0;
        light.amber = [1.0; LAMPS];
        for (red, wanted) in [(0.0, Lamps::OWN.shift), (1.0, Lamps::OWN.limiter)] {
            let lit = seat_light(1, &light, &Lamps::OWN, red);
            let near = lit.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-5);
            assert!(near, "{lit:?} instead of {wanted:?}");
        }
    }
}
