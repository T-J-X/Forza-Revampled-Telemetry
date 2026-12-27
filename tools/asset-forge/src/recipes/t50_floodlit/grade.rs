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
/// How far along the wall a lamp reaches (px), and where the lamps sit (px from the centre). Six lamps
/// that reach this far leave the darkest place at 0.4 of the brightest (photo 01: 0.3), so the light
/// travels round the wall. The dash lights the lines on the lip by the same law (`hardware.rs`).
const REACH: f32 = 165.0;
/// See [`REACH`].
const SEAT: f32 = 222.0;
/// The blasted wall's grain, laid over its light as black: how much light it takes on the whole, and one
/// deviation of its specks and of the wider clouds among them. On photo 01 the wall deviates by 0.045 at
/// this size.
const GRAIN: [f32; 3] = [0.10, 0.036, 0.022];
/// How wide a cloud is (px).
const CLOUD: f32 = 7.0;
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

/// The rim's light, every 15 degrees from twelve o'clock on, measured across the car's own rim (photo 08
/// unrolled): the line on its inner lip, the roll, the notched band and the outer edge. The light travels:
/// on the left it lies on the lip and the roll, towards twelve it crosses to the band, at half past one
/// it goes back, at half past four only a thin line on the lip is left, and the metal between is dark.
const GLEAM: [[f32; 4]; 24] = [
    [0.050, 0.018, 0.200, 0.080],
    [0.035, 0.020, 0.300, 0.095],
    [0.030, 0.045, 0.540, 0.240],
    [0.030, 0.105, 0.540, 0.300],
    [0.022, 0.210, 0.200, 0.035],
    [0.014, 0.034, 0.036, 0.012],
    [0.016, 0.013, 0.012, 0.008],
    [0.060, 0.012, 0.007, 0.006],
    [0.250, 0.013, 0.006, 0.005],
    [0.500, 0.016, 0.006, 0.005],
    [0.330, 0.013, 0.006, 0.005],
    [0.130, 0.010, 0.006, 0.004],
    [0.048, 0.009, 0.006, 0.004],
    [0.036, 0.008, 0.006, 0.004],
    [0.030, 0.008, 0.006, 0.004],
    [0.028, 0.008, 0.006, 0.004],
    [0.022, 0.009, 0.006, 0.005],
    [0.020, 0.011, 0.007, 0.008],
    [0.045, 0.020, 0.009, 0.020],
    [0.190, 0.065, 0.016, 0.070],
    [0.480, 0.310, 0.032, 0.360],
    [0.510, 0.370, 0.190, 0.540],
    [0.250, 0.100, 0.330, 0.310],
    [0.085, 0.022, 0.270, 0.140],
];
/// The metal between them.
const RIM_DARK: f32 = 0.006;
/// Where the lines lie and how far each spreads (radii and one deviation, px): lip, roll, outer edge.
const RIM_LINES: [[f32; 2]; 3] = [[249.9, 1.25], [254.6, 2.1], [263.3, 0.85]];
/// The notched band between them: from here to there it is lit evenly.
const BAND: [f32; 2] = [257.9, 262.2];
/// The rim as a whole (radii, px).
const RIM: [f32; 2] = [247.5, 264.4];
/// Lip and outer edge show the warm cabin, the roll and the band the sky. Half as warm as on the photo,
/// which was taken by day: beside the blue dial the full warmth reads as bronze.
const RIM_HUES: [[f32; 3]; 4] = [
    [1.02, 1.0, 0.94],
    [0.94, 1.0, 1.06],
    [0.86, 1.0, 1.12],
    [1.01, 1.0, 0.96],
];
/// A place on the band under the first of these shares of the band's own light is a notch, one over the
/// second is metal.
const NOTCH: [f32; 2] = [0.12, 0.74];
/// How much of the render's fine grain stays on the rim.
const RIM_GRAIN: f32 = 0.05;
/// Two parts stand on the rim at twelve and keep their own light, the key block over the band and the
/// lamp's box over the lip; the roll runs on between them, and so do the lines beside them. Half the
/// block's width and how high its foot is over the dial's centre (px).
const KEY_BLOCK: [f32; 2] = [31.0, 256.0];
/// The same for the box and its top.
const LAMP_BOX: [f32; 2] = [21.0, 253.0];
/// How far the block shades the roll under it, and the box the lip's line beside it (px).
const SHADED: [f32; 2] = [2.5, 4.5];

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

/// The light of the lamp at twelve on the wall at `r` px and `off` degrees from it: 1 is the lip right
/// under the lamp. Also the same without the fall along the wall.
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
        let [light, rise] = wall_at(r, x.atan2(-y).to_degrees());
        let v = light * on_wall(r);
        let (full, green) = (img::srgb_encode(v), img::srgb_encode(v * deep(rise * DRAWN)));
        [full, green, full, 1.0]
    })
}

/// 1 on the wall, 0 beside it, with a soft edge of a pixel.
fn on_wall(r: f32) -> f32 {
    ease(r - WALL[0] + 0.5) * ease(WALL[1] + 0.5 - r)
}

/// The grain of the blasted wall, in a square of `side` px round the dial: black that takes a little of
/// the light away. The lamps' pictures turn to their places and the grain must not, so it is a picture of
/// its own that lies still over all of them.
pub(super) fn wall_grain(side: usize) -> Img {
    let half = side as f32 * 0.5;
    let [least, speckle, cloud] = GRAIN;
    Img::from_fn(side, side, 4, |px, py| {
        let (x, y) = (px as f32 + 0.5 - half, py as f32 + 0.5 - half);
        // The noise swings by about 0.3 of its full range.
        let wide = noise3(x / CLOUD, y / CLOUD, 0.5, [1024, 1024, 4], 41) / 0.3;
        let taken = least + speckle * speck(px, py) + cloud * wide;
        [0.0, 0.0, 0.0, taken.clamp(0.0, 0.5) * on_wall(x.hypot(y))]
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

/// Light along the two bars on photo 08. The lower rail rolls into shadow over its last
/// seven pixels. The same roll follows the strut around the inside of the bend.
fn bar_light(u: f32, v: f32) -> f32 {
    if u.hypot(v) < 267.0 {
        return 1.0;
    }
    if (-65.0..-36.0).contains(&v) && u < 642.0 {
        let along = ease((u - 274.0) / 362.0);
        let soft = ease((v + 65.0) / 3.0) * ease((-36.0 - v) / 2.0);
        return lerp(1.0, lerp(1.0, 0.44, along), soft);
    }
    if !(170.0..266.0).contains(&v) || u > 640.0 {
        return 1.0;
    }
    let [lit, side, bottom] = plate::rail_edges(u, v);
    if lit < 0.0 || side < 0.0 {
        return 1.0;
    }
    let inside = -plate::round_max(-side, -bottom, 40.0);
    let roll = lerp(0.15, 1.0, ease(inside / 7.5));
    let middle = 0.80 + 0.12 * ease((u - 264.0) / 150.0);
    let along = middle - 0.28 * ease((u - 475.0) / 165.0);
    roll * lerp(1.0, along, ease((u - 223.0) / 50.0))
}

/// Only the metal around the screens. Preserve the darkest tones and do not shade lit metal below 0.002.
pub(super) fn screen_bars(im: &mut Img, centre: [f32; 2]) {
    for y in 0..im.h {
        let v = y as f32 + 0.5 - centre[1];
        if !(-65.0..-36.0).contains(&v) && !(170.0..266.0).contains(&v) {
            continue;
        }
        for x in 0..im.w {
            let gain = bar_light((x as f32 + 0.5 - centre[0]).abs(), v);
            if gain < 1.0 {
                let now = level(lit(im, x, y));
                if now > 0.002 {
                    dim(im, x, y, [gain.max(0.002 / now); 3]);
                }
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

/// A value for every 5 degrees round the dial, from 2.5 degrees on.
type Round = [f32; 72];

/// `round` at `at` degrees.
fn round_at(round: &Round, at: f32) -> f32 {
    let place = (at / 5.0 - 0.5).rem_euclid(72.0);
    let i = place as usize % 72;
    lerp(round[i], round[(i + 1) % 72], place.fract())
}

/// `round` with each value blended with its neighbours.
fn blended(round: &Round) -> Round {
    std::array::from_fn(|i| 0.25 * round[(i + 71) % 72] + 0.5 * round[i] + 0.25 * round[(i + 1) % 72])
}

/// The light of [`GLEAM`] on the rim at `r` px from the centre and `at` degrees from twelve. `lip` is the
/// share of the lip's line that arrives.
fn rim_light(r: f32, at: f32, lip: f32) -> [f32; 3] {
    let place = (at / 15.0).rem_euclid(24.0);
    let k = place as usize % 24;
    let line = |i: usize| (-0.5 * ((r - RIM_LINES[i][0]) / RIM_LINES[i][1]).powi(2)).exp();
    let on = [lip * line(0), line(1), on_band(r), line(2)];
    let mut light = [RIM_DARK; 3];
    for (zone, on) in on.into_iter().enumerate() {
        let level = on * lerp(GLEAM[k][zone], GLEAM[(k + 1) % 24][zone], place.fract());
        for (light, hue) in light.iter_mut().zip(RIM_HUES[zone]) {
            *light += level * hue;
        }
    }
    light
}

/// 1 on the notched band, 0 beside it.
fn on_band(r: f32) -> f32 {
    (r - BAND[0] + 0.5).clamp(0.0, 1.0) * (BAND[1] + 0.5 - r).clamp(0.0, 1.0)
}

/// What the parts at twelve leave of the rim's light, `u` px beside the dial's centre and `up` px over
/// it: 0 on the parts themselves and 1 beside them, then the share of all light and that of the lip's
/// line that arrives there.
fn at_twelve(u: f32, up: f32) -> [f32; 3] {
    if up < 0.0 {
        return [1.0; 3];
    }
    let beside = |half: f32| (u.abs() - half + 0.5).clamp(0.0, 1.0);
    let [block, foot] = KEY_BLOCK;
    let [lamp, top] = LAMP_BOX;
    let free = beside(block).max((foot - up + 0.5).clamp(0.0, 1.0));
    let free = free * beside(lamp).max((up - top + 0.5).clamp(0.0, 1.0));
    let under = ease((foot + 1.0 - up) / SHADED[0]);
    let lip = ease((u.abs() - lamp + 1.0) / SHADED[1]);
    [free, lerp(under, 1.0, beside(block)), lip]
}

/// Lays the light of [`GLEAM`] on the rim. Its shape stays the render's: the notches, the parts at
/// twelve and the metal's grain. `turn` is how far the lights have swung (degrees), and the gleam with
/// them.
pub(super) fn gleam(im: &mut Img, centre: [f32; 2], turn: f32) {
    let place = |x: usize, y: usize| (x as f32 + 0.5 - centre[0], centre[1] - y as f32 - 0.5);
    let before = im.clone();
    let rim: Vec<_> = (1..im.h - 1)
        .flat_map(|y| (1..im.w - 1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (u, up) = place(x, y);
            (RIM[0] - 0.5..RIM[1] + 0.5).contains(&u.hypot(up))
        })
        .collect();
    let polar = |x: usize, y: usize| {
        let (u, up) = place(x, y);
        (u.hypot(up), u.atan2(up).to_degrees().rem_euclid(360.0))
    };
    // How bright the band is on the whole at each place round the dial: far under it lies a notch.
    let (mut light, mut count) = ([0.0; 72], [0.0; 72]);
    for &(x, y) in &rim {
        let (r, at) = polar(x, y);
        if (BAND[0]..BAND[1]).contains(&r) {
            let i = (at / 5.0) as usize % 72;
            light[i] += level(lit(&before, x, y));
            count[i] += 1.0;
        }
    }
    let (light, count) = (blended(&light), blended(&count));
    let band: Round = std::array::from_fn(|i| light[i] / count[i].max(1.0));
    for (x, y) in rim {
        let (r, at) = polar(x, y);
        let (u, up) = place(x, y);
        let [free, all, lip] = at_twelve(u, up);
        let own = lit(&before, x, y);
        let around = (0..9)
            .map(|i| level(lit(&before, x + i % 3 - 1, y + i / 3 - 1)))
            .sum::<f32>()
            / 9.0;
        let grain = (level(own) / around.max(1e-4)).clamp(1.0 - RIM_GRAIN, 1.0 + RIM_GRAIN);
        let share = level(own) / round_at(&band, at).max(1e-4);
        let metal = ((share - NOTCH[0]) / (NOTCH[1] - NOTCH[0])).clamp(0.0, 1.0);
        let keep = all * grain * lerp(1.0, metal, on_band(r));
        let on = free * (r - RIM[0] + 0.5).clamp(0.0, 1.0) * (RIM[1] + 0.5 - r).clamp(0.0, 1.0);
        for (ch, light) in rim_light(r, at - turn, lip).into_iter().enumerate() {
            im.set(x, y, ch, img::srgb_encode(lerp(own[ch], light * keep, on).min(1.0)));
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
    fn the_wall_is_blasted_as_on_photo_01() {
        let im = wall_grain(472);
        let mut left = Vec::new();
        for (x, y) in (0..472).flat_map(|y| (0..472).map(move |x| (x, y))) {
            let r = (x as f32 - 235.5).hypot(y as f32 - 235.5);
            if (208.0..228.0).contains(&r) {
                left.push(f64::from(1.0 - im.get(x, y, 3)));
            } else if !(205.0..231.0).contains(&r) {
                assert_eq!(im.get(x, y, 3), 0.0, "grain beside the wall at {x}, {y}");
            }
        }
        let mean = left.iter().sum::<f64>() / left.len() as f64;
        let grain = (left.iter().map(|v| (v / mean - 1.0).powi(2)).sum::<f64>() / left.len() as f64).sqrt();
        assert!((mean - 0.90).abs() < 0.01, "it leaves {mean} of the light");
        assert!((0.038..0.055).contains(&grain), "one deviation is {grain}");
    }

    #[test]
    fn the_rims_light_travels_as_on_the_car() {
        // A rim of one even grey with a notch at half past one.
        let shone = |turn: f32| {
            let mut im = Img::from_fn(600, 600, 4, |x, y| {
                let (u, v) = (x as f32 + 0.5 - 300.0, y as f32 + 0.5 - 300.0);
                let notch = (258.5..261.5).contains(&u.hypot(v)) && (u.atan2(-v).to_degrees() - 45.0).abs() < 0.4;
                let v = if notch { 0.0 } else { 0.35 };
                [v, v, v, 1.0]
            });
            gleam(&mut im, [300.0, 300.0], turn);
            im
        };
        // The mean light over 6 degrees between two radii.
        let mean = |im: &Img, at: f32, radii: [i32; 2]| {
            let (mut sum, mut n) = (0.0, 0.0);
            for (r, off) in (radii[0]..radii[1]).flat_map(|r| (-3..=3).map(move |off| (r as f32, off as f32))) {
                let (sin, cos) = (at + off).to_radians().sin_cos();
                sum += level(lit(im, (300.0 + r * sin) as usize, (300.0 - r * cos) as usize));
                n += 1.0;
            }
            sum / n
        };
        let [whole, lip, band] = [[248, 264], [249, 252], [258, 262]];
        let rest = shone(0.0);
        // Asked for: the brightest place at least 7 times the darkest (Project Lead, 2026-12-22).
        assert!(mean(&rest, 315.0, whole) > 7.0 * mean(&rest, 230.0, whole));
        // On the lip at half past nine and half past four, on the band between eleven and half past one.
        for (at, bright, dark) in [
            (292.0, lip, band),
            (135.0, lip, band),
            (345.0, band, lip),
            (35.0, band, lip),
        ] {
            assert!(mean(&rest, at, bright) > 2.0 * mean(&rest, at, dark), "at {at}");
        }
        // The notch stays dark, and the light swings with the lights.
        let (sin, cos) = 45f32.to_radians().sin_cos();
        let notch = level(lit(
            &rest,
            (300.0 + 260.0 * sin) as usize,
            (300.0 - 260.0 * cos) as usize,
        ));
        assert!(notch < 0.05, "the notch has {notch}");
        let swung = shone(25.0);
        assert!((mean(&swung, 340.0, whole) / mean(&rest, 315.0, whole) - 1.0).abs() < 0.1);
        // At six nothing stands on the rim: it is as dark as beside it.
        for x in [300, 290, 330] {
            assert!(level(lit(&rest, x, 300 + 255)) < 0.03, "at six, {x}");
        }
        // Beside the rim, on the key block and on the lamp's box nothing changes.
        for (x, y) in [
            (300, 300 - 240),
            (300 + 275, 300),
            (300, 300 - 257),
            (300 + 30, 300 - 262),
            (300 - 20, 300 - 250),
        ] {
            assert!((rest.get(x, y, 1) - 0.35).abs() < 1e-4, "at {x}, {y}");
        }
    }

    /// Photo 08: at twelve the light runs on up to the block and the lamp's box, and between them.
    #[test]
    fn the_rims_light_runs_on_to_the_parts_at_twelve() {
        for turn in [0.0, 25.0, -25.0] {
            let mut im = Img::from_fn(600, 600, 4, |_, _| [0.35, 0.35, 0.35, 1.0]);
            gleam(&mut im, [300.0, 300.0], turn);
            // The brightest light across a line at each half degree.
            let across = |radii: [i32; 2], half: i32| {
                let mut line = [0.0; 121];
                line.iter_mut().zip(-half..=half).for_each(|(line, i)| {
                    let (sin, cos) = (0.5 * i as f32).to_radians().sin_cos();
                    *line = (2 * radii[0]..=2 * radii[1])
                        .map(|r| 0.5 * r as f32)
                        .map(|r| level(lit(&im, (300.0 + r * sin) as usize, (300.0 - r * cos) as usize)))
                        .fold(0.0, f32::max);
                });
                line
            };
            let apart = |line: &[f32], from: usize| {
                let pairs = line.iter().zip(&line[from..]);
                pairs.map(|(a, b)| (a / b).max(b / a)).fold(1.0, f32::max)
            };
            // The lip's line from 6 degrees on, where the box's own shade ends.
            let lip = across([249, 251], 60);
            assert!(apart(&lip[..49], 8) < 2.0 && apart(&lip[72..], 8) < 2.0, "lip, {turn}");
            let roll = across([254, 255], 40);
            assert!(apart(&roll[..81], 8) < 2.0, "roll, {turn}");
        }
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
    fn the_light_follows_the_bars_without_touching_the_screens_or_the_pod() {
        for (u, v) in [
            (0.0, 0.0),
            (264.0, -25.0),
            (440.0, -73.0),
            (442.0, 250.0),
            (410.0, 267.0),
            (600.0, 270.0),
            (645.0, -50.0),
            (500.0, 0.0),
        ] {
            assert_eq!(bar_light(u, v), 1.0);
        }
        assert!(bar_light(430.0, 253.0) > bar_light(270.0, 253.0));
        assert!(bar_light(430.0, 253.0) > bar_light(628.0, 253.0));
        assert!(bar_light(290.0, -55.0) > bar_light(575.0, -55.0));
        for u in [300.0, 420.0, 600.0] {
            let mut prior = bar_light(u, 258.0);
            for y in 259..266 {
                let here = bar_light(u, y as f32);
                assert!(here < prior && here > 0.0);
                prior = here;
            }
            assert!(prior < 0.2);
        }
    }

    #[test]
    fn the_strut_rolls_into_the_rail_without_a_dark_line() {
        assert!(bar_light(183.0, 225.0) < bar_light(198.0, 225.0));
        for y in 242..264 {
            let v = y as f32 + 0.5;
            for u in 210..260 {
                let x = u as f32 + 0.5;
                let [lit, side, _] = plate::rail_edges(x, v);
                if lit > 1.5 && side > 1.5 {
                    let a = bar_light(x, v);
                    let b = bar_light(x + 1.0, v);
                    assert!((a - b).abs() < 0.19, "{x} {v}: {a} to {b}");
                }
            }
        }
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
