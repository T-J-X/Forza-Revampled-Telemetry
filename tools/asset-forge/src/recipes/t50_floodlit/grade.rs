//! What is settled on the finished pictures after Lead · Design's stage 4 look (2026-12-22), each from
//! the car's own photos: the lit wall round the dial (photo 01), the shade of the hood on the vanes in
//! the vents (photo 08) and the leather's blue (photos 02 and 08).
use super::plate;
use super::sculpt::{ease, lerp};
use crate::img::{self, Img};
use crate::prebuild::fx::noise3;

/// The lit wall: where it starts and where its lip is (px from the dial's centre).
const WALL: [f32; 2] = [206.4, 229.6];
/// How bright its foot is against its lip, and how soon it comes up to it.
const RISE: [f32; 2] = [0.45, 2.2];
/// How far along the wall a lamp reaches (px), and where the lamps sit (px from the centre). On the
/// photo the wall is almost evenly lit; six lamps that reach this far leave the darkest place half as
/// bright as the brightest. The dash lights the lines on the lip by the same law (`hardware.rs`).
const REACH: f32 = 200.0;
/// See [`REACH`].
const SEAT: f32 = 222.0;
/// The fine unevenness of the painted wall, and the picture's full scale, which leaves room for it.
const GRAIN: f32 = 0.05;
/// See [`GRAIN`].
const FULL: f32 = 1.05;
/// How bright the dash draws the lip in cruise (its blue, linear): the measure for the light's green.
const DRAWN: f32 = 0.45;

/// The vanes: x, the vent's upper edge there, and how many times brighter than rendered they are at
/// that edge and at the foot. The hood shades them, and the left ones catch the window.
const VANES: [[f32; 4]; 6] = [
    [-521.0, -128.5, 0.16, 1.45],
    [-420.0, -145.5, 0.30, 2.05],
    [-319.0, -153.0, 0.45, 2.55],
    [319.0, -153.0, 0.45, 0.85],
    [420.0, -145.5, 0.45, 0.90],
    [521.0, -128.5, 0.25, 1.05],
];
/// Where the vanes end, behind the bar.
const FOOT: f32 = -64.0;
/// Half a vane's width, to the end of its soft edge.
const VANE: f32 = 2.6;

/// The brows: everything above this height, and their ends, which hang down beside the vents.
const BROW: f32 = -90.0;
/// See [`BROW`]: from this far out, and down to there.
const BROW_END: [f32; 2] = [636.0, -44.0];
/// The share of its blue that the leather's green gains: from hue 224 to 210 degrees.
const TURN: f32 = 0.233;

/// The light of the lamp at twelve on the wall at `r` px and `off` degrees from it, without grain: 1
/// is the lip right under the lamp. Also the same without the fall along the wall.
fn wall_at(r: f32, off: f32) -> [f32; 2] {
    let up = ((r - WALL[0]) / (WALL[1] - WALL[0])).clamp(0.0, 1.0);
    let rise = lerp(1.0, RISE[0], (1.0 - up).powf(RISE[1]));
    let way = 2.0 * SEAT * (off.to_radians() * 0.5).sin();
    [rise * (REACH / way.hypot(REACH)).powi(3), rise]
}

/// One lamp's light on the wall in a square of `side` px round the dial, the lamp at twelve. `deep` is
/// the green of light at a level.
pub(super) fn wall(side: usize, deep: impl Fn(f32) -> f32) -> Img {
    let half = side as f32 * 0.5;
    Img::from_fn(side, side, 3, |px, py| {
        let (x, y) = (px as f32 + 0.5 - half, py as f32 + 0.5 - half);
        let r = x.hypot(y);
        let edge = ease(r - WALL[0] + 0.5) * ease(WALL[1] + 0.5 - r);
        let [light, rise] = wall_at(r, x.atan2(-y).to_degrees());
        let grain = 1.0 + GRAIN * noise3(x / 1.7, y / 1.7, 0.5, [1024, 1024, 4], 41);
        let v = (light * grain * edge / FULL).clamp(0.0, 1.0);
        let (full, green) = (img::srgb_encode(v), img::srgb_encode(v * deep(rise * DRAWN)));
        [full, green, full, 1.0]
    })
}

/// Multiplies the light of pixel `(x, y)`.
fn dim(im: &mut Img, x: usize, y: usize, gain: [f32; 3]) {
    for (ch, gain) in gain.into_iter().enumerate() {
        let v = img::srgb_decode(im.get(x, y, ch)) * gain;
        im.set(x, y, ch, img::srgb_encode(v.min(1.0)));
    }
}

/// Lays the hood's shade on the vanes: dark at the top, lit at the foot. The dial's centre is at
/// `centre` in the picture.
pub(super) fn shade_vanes(im: &mut Img, centre: [f32; 2]) {
    for [at, top, dark, lit] in VANES {
        for y in 0..im.h {
            let v = y as f32 + 0.5 - centre[1];
            if v < top || v > FOOT + 0.5 {
                continue;
            }
            let gain = lerp(dark, lit, ((v - top) / (FOOT - top)).clamp(0.0, 1.0).powf(1.3));
            for x in 0..im.w {
                let off = (x as f32 + 0.5 - centre[0] - at).abs();
                let on = (VANE - off).clamp(0.0, 1.0) * (v - top).min(1.0);
                if on > 0.0 {
                    dim(im, x, y, [lerp(1.0, gain, on); 3]);
                }
            }
        }
    }
}

/// Turns the leather of the brows from violet to the car's navy and keeps its light.
pub(super) fn navy(im: &mut Img, centre: [f32; 2]) {
    for y in 0..im.h {
        let v = y as f32 + 0.5 - centre[1];
        for x in 0..im.w {
            let u = x as f32 + 0.5 - centre[0];
            let brow = v < BROW || (u.abs() > BROW_END[0] && v < BROW_END[1]);
            if !brow || u.hypot(v) < plate::RIM + 2.6 {
                continue;
            }
            let [r, g, b] = [0, 1, 2].map(|ch| im.get(x, y, ch));
            let green = (g + TURN * (b - r).max(0.0)).min(1.0);
            let kept = img::luma(r, g, b) / img::luma(r, green, b).max(1e-6);
            im.set(x, y, 1, green);
            dim(im, x, y, [kept; 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_is_lit_from_foot_to_lip_as_on_photo_01() {
        let [foot, lip] = [WALL[0], WALL[1]].map(|r| wall_at(r, 0.0)[0]);
        assert!((foot / lip - RISE[0]).abs() < 1e-3 && (lip - 1.0).abs() < 1e-3);
        // Two thirds of the lip's light a sixth of the way up, nine tenths half way.
        let at = |t: f32| wall_at(WALL[0] + t * (WALL[1] - WALL[0]), 0.0)[0];
        assert!((0.6..0.72).contains(&at(0.17)) && (0.84..0.92).contains(&at(0.5)));
        assert!(wall_at(WALL[1], 180.0)[0] < 0.1, "a lamp lights its own side");
    }

    #[test]
    fn the_wall_picture_keeps_to_its_ring() {
        let im = wall(472, |_| 1.0);
        let at = |r: f32| im.get(236, (236.0 - r) as usize, 0);
        assert!(at(200.0) < 1e-6 && at(233.0) < 1e-6);
        assert!(at(228.0) > 0.9 && at(210.0) > 0.6);
    }

    #[test]
    fn the_hood_shades_the_vanes_and_nothing_beside_them() {
        let grey = |_, _| [0.5, 0.5, 0.5, 1.0];
        let mut im = Img::from_fn(1488, 608, 4, grey);
        shade_vanes(&mut im, [744.0, 294.0]);
        let at = |x: f32, y: f32| im.get((x + 744.0) as usize, (y + 294.0) as usize, 0);
        assert!(at(-319.0, -150.0) < 0.4 && at(-319.0, -66.0) > 0.7);
        assert!(at(420.0, -140.0) < 0.4 && at(420.0, -66.0) < 0.5);
        for x in [-330.0, -310.0, 0.0, 412.0] {
            assert!((at(x, -100.0) - 0.5).abs() < 1e-6, "{x}");
        }
        assert!((at(-319.0, -160.0) - 0.5).abs() < 1e-6, "not above the vent");
    }

    #[test]
    fn the_leather_turns_navy_and_keeps_its_light() {
        // The leather's middle tone: hue 224 degrees.
        let mut im = Img::from_fn(1488, 608, 4, |_, _| [0.100, 0.122, 0.182, 1.0]);
        let light = |im: &Img, x: usize, y: usize| img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2));
        let before = light(&im, 200, 100);
        navy(&mut im, [744.0, 294.0]);
        assert!((light(&im, 200, 100) / before - 1.0).abs() < 0.02);
        let hue = |x: usize, y: usize| {
            let [r, g, b] = [0, 1, 2].map(|ch| im.get(x, y, ch));
            240.0 - 60.0 * (g - r) / (b - r)
        };
        assert!((206.0..213.0).contains(&hue(200, 100)), "{}", hue(200, 100));
        assert!(
            (hue(200, 400) - hue(700, 300)).abs() < 1e-3,
            "the screens keep their colour"
        );
    }
}
