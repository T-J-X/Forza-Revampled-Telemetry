//! What is settled on the finished pictures after stage 4 (Lead · Design and Asset check, 2026-12-22),
//! each from the car's own photos: the lit wall round the dial (photo 01), the shade of the hood on
//! the vanes in the vents, the dark foot of the rim and the grain of the blasted metal (photo 08), and
//! the leather's blue (photos 02 and 08).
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
/// that edge and at their brightest place. The hood shades them, and the left ones catch the window.
const VANES: [[f32; 4]; 6] = [
    [-521.0, -130.0, 0.18, 1.45],
    [-420.0, -147.0, 0.35, 2.15],
    [-319.0, -154.0, 0.50, 2.75],
    [319.0, -154.0, 0.45, 0.85],
    [420.0, -147.0, 0.45, 0.95],
    [521.0, -130.0, 0.28, 1.10],
];
/// How far down a vane is brightest, and what is left of that light at its foot.
const BRIGHTEST: [f32; 2] = [0.67, 0.6];
/// The vanes end here, a little above the bar, whose light starts at the second height.
const FOOT: [f32; 2] = [-70.0, -64.9];
/// Half a vane's width, to the end of its soft edge.
const VANE: f32 = 2.6;

/// The brows: everything above this height, and their ends, which hang down beside the vents.
const BROW: f32 = -90.0;
/// See [`BROW`]: from this far out, and down to there.
const BROW_END: [f32; 2] = [636.0, -44.0];
/// The share of its blue that the leather's green gains: from hue 224 to 210 degrees.
const TURN: f32 = 0.233;

/// The grain of the blasted metal, one deviation of its light, and the seed. Photo 08's bar has 0.072,
/// of which 0.044 is the photo's own noise.
const BLAST: f32 = 0.055;
/// See [`BLAST`].
const BLAST_SEED: u32 = 77;
/// Metal is grey: from the first to the second of these saturations the grain goes out.
const GREY: [f32; 2] = [0.11, 0.17];
/// In the dark it goes out as well, from the second to the first of these levels of light.
const LIT: [f32; 2] = [0.004, 0.010];
/// The polished ring between the rim's crest and its foot has no grain (radii, px).
const POLISHED: [f32; 2] = [247.0, 257.6];

/// The rim's outer edge low on the pod is dark on the car: radii, the height where that starts and
/// where it is reached, and the most light that is left there.
const EDGE: [f32; 2] = [261.8, 266.8];
/// See [`EDGE`].
const EDGE_LOW: [f32; 2] = [90.0, 160.0];
/// See [`EDGE`].
const EDGE_LEFT: f32 = 0.006;

/// The knobs' matt faces are dark on the car from every side, so that the symbol stands out: the
/// radius of a face (px), and the most light its paint keeps.
const KNOB: [f32; 2] = [20.6, 0.028];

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

/// The light of a pixel, linear.
fn lit(im: &Img, x: usize, y: usize) -> [f32; 3] {
    [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)))
}

/// How bright linear light looks.
fn level([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Lays the hood's shade on the vanes: dark at the top, brightest two thirds of the way down, and gone
/// a little above the bar. The dial's centre is at `centre` in the picture.
pub(super) fn shade_vanes(im: &mut Img, centre: [f32; 2]) {
    for [at, top, dark, bright] in VANES {
        let middle = (centre[0] + at) as usize;
        for y in 0..im.h {
            let v = y as f32 + 0.5 - centre[1];
            if v < top || v > FOOT[1] {
                continue;
            }
            // The vent behind the vane, as it is beside it.
            let beside = [middle - 6, middle + 5].map(|x| lit(im, x, y));
            let down = (v - top) / (FOOT[0] - top);
            let gain = if down < BRIGHTEST[0] {
                lerp(dark, bright, ease(down / BRIGHTEST[0]))
            } else {
                bright * lerp(1.0, BRIGHTEST[1], ease((down - BRIGHTEST[0]) / (1.0 - BRIGHTEST[0])))
            };
            for x in middle - 5..middle + 5 {
                let off = x as f32 + 0.5 - centre[0] - at;
                if v < FOOT[0] {
                    // In the topmost row the vent's own edge is right beside the vane.
                    let wide = if v < top + 1.0 { 1.0 } else { VANE };
                    let on = (wide + 0.5 - off.abs()).clamp(0.0, 1.0);
                    dim(im, x, y, [lerp(1.0, gain, on); 3]);
                } else {
                    let on = (VANE + 1.0 - off.abs()).clamp(0.0, 1.0);
                    for (ch, own) in lit(im, x, y).into_iter().enumerate() {
                        let vent = lerp(beside[0][ch], beside[1][ch], (off + 5.0) / 10.0);
                        im.set(x, y, ch, img::srgb_encode(lerp(own, vent, on)));
                    }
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

/// A grain of one deviation 1, hardly wider than a pixel, the same in every picture.
fn speck(x: usize, y: usize) -> f32 {
    const ACROSS: [f32; 3] = [0.12, 0.76, 0.12];
    let mut sum = 0.0;
    for (j, v) in ACROSS.into_iter().enumerate() {
        for (i, u) in ACROSS.into_iter().enumerate() {
            sum += u * v * (img::hash_unit((x + i) as u32, (y + j) as u32, 0, BLAST_SEED) - 0.5);
        }
    }
    // An even spread of 1 deviates by 0.289, and this blur leaves 0.606 of it.
    sum / (0.2887 * 0.606)
}

/// Gives the grey metal the fine grain of a blasted surface, and none to leather, suede or polish.
pub(super) fn blast(im: &mut Img, centre: [f32; 2]) {
    for y in 0..im.h {
        for x in 0..im.w {
            let r = (x as f32 + 0.5 - centre[0]).hypot(y as f32 + 0.5 - centre[1]);
            if (POLISHED[0]..POLISHED[1]).contains(&r) {
                continue;
            }
            let rgb = [0, 1, 2].map(|ch| im.get(x, y, ch));
            let (most, least) = (rgb.into_iter().fold(0.0, f32::max), rgb.into_iter().fold(1.0, f32::min));
            let colour = (most - least) / most.max(1e-4);
            let shown = ease((level(lit(im, x, y)) - LIT[0]) / (LIT[1] - LIT[0]));
            let metal = shown * (1.0 - ease((colour - GREY[0]) / (GREY[1] - GREY[0])));
            if metal > 0.0 {
                dim(im, x, y, [(1.0 + BLAST * metal * speck(x, y)).max(0.0); 3]);
            }
        }
    }
}

/// Takes the light off the rim's outer edge low on the pod, where the car's is dark.
pub(super) fn dark_foot(im: &mut Img, centre: [f32; 2]) {
    for y in 0..im.h {
        let v = y as f32 + 0.5 - centre[1];
        let low = ease((v - EDGE_LOW[0]) / (EDGE_LOW[1] - EDGE_LOW[0]));
        if low <= 0.0 {
            continue;
        }
        for x in 0..im.w {
            let r = (x as f32 + 0.5 - centre[0]).hypot(v);
            let on = low * (r - EDGE[0]).clamp(0.0, 1.0) * (EDGE[1] - r).clamp(0.0, 1.0);
            let now = level(lit(im, x, y));
            if on > 0.0 && now > EDGE_LEFT {
                dim(im, x, y, [lerp(1.0, EDGE_LEFT / now, on); 3]);
            }
        }
    }
}

/// Holds the knobs' faces down where a key shines on them. The symbols are printed on afterwards.
pub(super) fn dark_knobs(im: &mut Img, centre: [f32; 2]) {
    let [radius, most] = KNOB;
    for [out, down] in plate::CAPS {
        for side in [-1.0, 1.0] {
            let at = [centre[0] + side * out, centre[1] + down];
            let (left, top) = ((at[0] - radius) as usize, (at[1] - radius) as usize);
            let reach = 2 * radius as usize + 2;
            let face: Vec<(usize, usize, f32)> = (top..(top + reach).min(im.h))
                .flat_map(|y| (left..(left + reach).min(im.w)).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let off = (x as f32 + 0.5 - at[0]).hypot(y as f32 + 0.5 - at[1]);
                    (x, y, (radius + 0.5 - off).clamp(0.0, 1.0))
                })
                .filter(|&(_, _, on)| on > 0.0)
                .collect();
            let mut found: Vec<f32> = face.iter().map(|&(x, y, _)| level(lit(im, x, y))).collect();
            found.sort_by(f32::total_cmp);
            let middle = found.get(found.len() / 2).copied().unwrap_or(0.0);
            if middle > most {
                for (x, y, on) in face {
                    dim(im, x, y, [lerp(1.0, most / middle, on); 3]);
                }
            }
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
        assert!(at(-319.0, -150.0) < 0.4 && at(-319.0, -97.0) > 0.75);
        assert!(at(-319.0, -72.0) < at(-319.0, -97.0), "darker again at the foot");
        assert!(
            (at(-319.0, -66.0) - 0.5).abs() < 0.01,
            "ends above the bar: the vent shows"
        );
        assert!(at(420.0, -140.0) < 0.4 && at(420.0, -95.0) < 0.5);
        for x in [-330.0, -310.0, 0.0, 412.0] {
            assert!((at(x, -100.0) - 0.5).abs() < 1e-6, "{x}");
        }
        assert!((at(-319.0, -160.0) - 0.5).abs() < 1e-6, "not above the vent");
    }

    #[test]
    fn blasted_metal_has_a_fine_grain_and_leather_none() {
        let deviation = |rgb: [f32; 3]| {
            let mut im = Img::from_fn(200, 120, 4, |_, _| [rgb[0], rgb[1], rgb[2], 1.0]);
            blast(&mut im, [-900.0, 0.0]);
            // In f64: 24,000 equal values summed in f32 already miss their mean by more than the test allows.
            let lit: Vec<f64> = im
                .data
                .chunks_exact(4)
                .map(|p| f64::from(img::srgb_decode(p[1])))
                .collect();
            let mean = lit.iter().sum::<f64>() / lit.len() as f64;
            let spread = lit.iter().map(|v| (v / mean - 1.0).powi(2)).sum::<f64>() / lit.len() as f64;
            (mean / f64::from(img::srgb_decode(rgb[1])), spread.sqrt())
        };
        let (light, grain) = deviation([0.28, 0.285, 0.29]);
        assert!(
            (light - 1.0).abs() < 0.01 && (0.045..0.065).contains(&grain),
            "{light} {grain}"
        );
        assert!(deviation([0.10, 0.14, 0.18]).1 < 1e-4, "the leather keeps its own skin");
    }

    #[test]
    fn a_knobs_face_stays_dark_under_every_key() {
        let shone = |v: f32| {
            let mut im = Img::from_fn(1488, 608, 4, |_, _| [v, v, v, 1.0]);
            dark_knobs(&mut im, [744.0, 294.0]);
            let at = |x: f32, y: f32| img::srgb_decode(im.get((x + 744.0) as usize, (y + 294.0) as usize, 0));
            [at(-691.0, 25.0), at(698.0, 205.0), at(-691.0, 60.0)]
        };
        let [left, right, beside] = shone(0.35);
        assert!(
            (left - KNOB[1]).abs() < 1e-3 && (right - KNOB[1]).abs() < 1e-3,
            "{left} {right}"
        );
        assert!(
            (beside - img::srgb_decode(0.35)).abs() < 1e-5,
            "the plate keeps its light"
        );
        let [left, _, beside] = shone(0.10);
        assert!((left - beside).abs() < 1e-6, "a dark face is left alone");
    }

    #[test]
    fn the_rims_outer_edge_goes_dark_only_low_on_the_pod() {
        let mut im = Img::from_fn(1488, 608, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
        dark_foot(&mut im, [744.0, 294.0]);
        let at = |x: f32, y: f32| im.get((x + 744.0) as usize, (y + 294.0) as usize, 0);
        assert!(at(0.0, 264.4) < 0.3);
        assert!((at(0.0, -264.4) - 0.5).abs() < 1e-6 && (at(0.0, 256.0) - 0.5).abs() < 1e-6);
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
