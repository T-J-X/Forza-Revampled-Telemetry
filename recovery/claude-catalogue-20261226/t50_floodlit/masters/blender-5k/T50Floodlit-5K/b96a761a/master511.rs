#[allow(dead_code)]
mod hi_grade {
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
            let (full, green) = (
                img::srgb_encode(v),
                img::srgb_encode(v * deep(rise * DRAWN)),
            );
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
            let middle = (4.0 * (centre[0] + at)) as usize;
            for y in 0..im.h {
                let v = (y as f32 + 0.5) / 4.0 - centre[1];
                if v < top || v > FOOT[1] {
                    continue;
                }
                // The vent behind the vane, as it is beside it.
                let beside = [middle - 22, middle + 21].map(|x| lit(im, x, y));
                let down = (v - top) / (FOOT[0] - top);
                let gain = if down < BRIGHTEST[0] {
                    lerp(dark, bright, ease(down / BRIGHTEST[0]))
                } else {
                    bright
                        * lerp(
                            1.0,
                            BRIGHTEST[1],
                            ease((down - BRIGHTEST[0]) / (1.0 - BRIGHTEST[0])),
                        )
                };
                for x in middle - 20..middle + 20 {
                    let off = (x as f32 + 0.5) / 4.0 - centre[0] - at;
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
            let v = (y as f32 + 0.5) / 4.0 - centre[1];
            for x in 0..im.w {
                let u = (x as f32 + 0.5) / 4.0 - centre[0];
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
                sum +=
                    u * v * (img::hash_unit((x + i) as u32, (y + j) as u32, 0, BLAST_SEED) - 0.5);
            }
        }
        // An even spread of 1 deviates by 0.289, and this blur leaves 0.606 of it.
        sum / (0.2887 * 0.606)
    }

    /// Gives the grey metal the fine grain of a blasted surface, and none to leather, suede or polish.
    pub(super) fn blast(im: &mut Img, centre: [f32; 2]) {
        for y in 0..im.h {
            for x in 0..im.w {
                let r =
                    ((x as f32 + 0.5) / 4.0 - centre[0]).hypot((y as f32 + 0.5) / 4.0 - centre[1]);
                if (POLISHED[0]..POLISHED[1]).contains(&r) {
                    continue;
                }
                let rgb = [0, 1, 2].map(|ch| im.get(x, y, ch));
                let (most, least) = (
                    rgb.into_iter().fold(0.0, f32::max),
                    rgb.into_iter().fold(1.0, f32::min),
                );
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
            let v = (y as f32 + 0.5) / 4.0 - centre[1];
            if !(-65.0..-36.0).contains(&v) && !(170.0..266.0).contains(&v) {
                continue;
            }
            for x in 0..im.w {
                let gain = bar_light(((x as f32 + 0.5) / 4.0 - centre[0]).abs(), v);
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
            let v = (y as f32 + 0.5) / 4.0 - centre[1];
            let low = ease((v - EDGE_LOW[0]) / (EDGE_LOW[1] - EDGE_LOW[0]));
            if low <= 0.0 {
                continue;
            }
            for x in 0..im.w {
                let r = ((x as f32 + 0.5) / 4.0 - centre[0]).hypot(v);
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
        std::array::from_fn(|i| {
            0.25 * round[(i + 71) % 72] + 0.5 * round[i] + 0.25 * round[(i + 1) % 72]
        })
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
        let place = |x: usize, y: usize| {
            (
                (x as f32 + 0.5) / 4.0 - centre[0],
                centre[1] - (y as f32 + 0.5) / 4.0,
            )
        };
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
                im.set(
                    x,
                    y,
                    ch,
                    img::srgb_encode(lerp(own[ch], light * keep, on).min(1.0)),
                );
            }
        }
    }

    /// Holds the knobs' faces down where a key shines on them. The symbols are printed on afterwards.
    pub(super) fn dark_knobs(im: &mut Img, centre: [f32; 2]) {
        let [radius, most] = KNOB;
        for [out, down] in plate::CAPS {
            for side in [-1.0, 1.0] {
                let at = [centre[0] + side * out, centre[1] + down];
                let (left, top) = (
                    (4.0 * (at[0] - radius)) as usize,
                    (4.0 * (at[1] - radius)) as usize,
                );
                let reach = (8.0 * radius) as usize + 2;
                let face: Vec<(usize, usize, f32)> = (top..(top + reach).min(im.h))
                    .flat_map(|y| (left..(left + reach).min(im.w)).map(move |x| (x, y)))
                    .map(|(x, y)| {
                        let off =
                            ((x as f32 + 0.5) / 4.0 - at[0]).hypot((y as f32 + 0.5) / 4.0 - at[1]);
                        (x, y, (radius + 0.5 - off).clamp(0.0, 1.0))
                    })
                    .filter(|&(_, _, on)| on > 0.0)
                    .collect();
                let mut found: Vec<f32> =
                    face.iter().map(|&(x, y, _)| level(lit(im, x, y))).collect();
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
}
#[allow(dead_code)]
mod hi_print {
    //! The print on the switches, drawn after the car (`ref_08_interior_ref.jpg`, the driver's eye, and
    //! `ref_09_details_ref.jpg`) and laid over the rendered housing. It is white paint in the housing's
    //! own light and never changes, so its ink stays at a luminance of 0.20 and under.
    use super::plate::{CAPS, LEAN};
    use super::sculpt::{lerp, polar, P2};
    use crate::ctx::Ctx;
    use crate::error::Result;
    use crate::img::{self, Img};
    use crate::svg;
    use std::fmt::Write as _;

    /// The ink on the caps, and on the plate behind them.
    const CAP_INK: &str = "#727C86";
    const PLATE_INK: &str = "#646E78";

    /// The left switches' symbols: the rear fan, the rear fog lamp, the wiper with its washer.
    const FAN: &str =
        r##"<circle r="11" stroke-width="1.4"/><circle r="1.9" fill="#727C86" stroke="none"/>"##;
    const BLADE: &str = "M0 -2.4 Q2.7 -5.4 1.5 -9.4";
    const FOG: &str = r#"<path d="M-1.4 -7.6 A8.4 7.6 0 0 0 -1.4 7.6 Z" stroke-width="1.5"/><path d="M2.2 -5 h8.4 M2.2 0 h8.4 M2.2 5 h8.4 M6.2 -8 q2.4 2.7 0 5.3 q-2.4 2.7 0 5.3 q2.4 2.7 0 5.3" stroke-width="1.3"/>"#;
    const SCREEN: &str =
        r#"<path d="M-10.4 -2.6 Q0 -8.4 10.4 -2.6 L6.7 7.6 Q0 4 -6.7 7.6 Z" stroke-width="1.4"/>"#;
    const WASH: &str = r#"<path d="M0 8.6 L-5 -2.4" stroke-width="1.4"/><path d="M1.2 1.6 V-7 M1.2 -7 Q0.6 -11.6 -3.6 -11.2 M1.2 -7 Q1.8 -11.6 6 -11.2" stroke-width="1.2" stroke-dasharray="2.1 1.7" stroke-linecap="butt"/>"#;
    /// The right ones': the car with its air going round, and the heated screen. `AUTO` is lettering.
    const CAR: &str = r##"<path d="M-17 2.4 C-12 0.6 -7.5 -0.6 -4.5 -2.9 C-2 -4.8 2.5 -5.2 6 -4.4 C10 -3.4 13.5 -2.6 16.4 -2.4 L16.8 3.4 L13.6 4.2 A3 3 0 0 0 7.8 4.2 L-7.6 4.2 A3 3 0 0 0 -13.4 4.2 L-16 4 Z" fill="#727C86" stroke="none"/><path d="M-1.6 0.9 A2.6 1.8 0 1 1 2.6 0.7 M1.3 -0.3 L2.7 0.9 L4 -0.4" stroke="#0B0C0E" stroke-width="0.9"/>"##;
    const HEATED: &str = r#"<path d="M-3.8 3.4 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6 M0 2.8 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6 M3.8 3.4 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6" stroke-width="1.2"/>"#;
    /// On the right plate: the blower, the heat and where the air goes.
    const VANE: &str = r##"<path d="M0 -0.4 C-2.4 -1.6 -2.2 -4.6 0.4 -4.6 C2.4 -4.6 2 -2.2 0 -0.4 Z" fill="#646E78" stroke="none"/>"##;
    const HEAT: &str = r#"<path d="M-1.6 3.4 q-1.4 -1.7 0 -3.4 q1.4 -1.7 0 -3.4 M1.6 3.4 q-1.4 -1.7 0 -3.4 q1.4 -1.7 0 -3.4" stroke-width="1"/>"#;
    const SEAT: &str = r##"<circle cx="-1.6" cy="-3.6" r="1.1" fill="#646E78" stroke="none"/><path d="M-1.9 -1.6 L-0.9 2 H2.4 L3.4 4.4" stroke-width="1.2"/>"##;

    /// `strokes` in `ink` round `at`.
    fn drawn([x, y]: P2, ink: &str, strokes: &str) -> String {
        format!(
            r#"<g transform="translate({x:.2},{y:.2})" fill="none" stroke="{ink}" stroke-linecap="round" stroke-linejoin="round">{strokes}</g>"#
        )
    }

    /// `count` copies of `strokes` round the middle, the first turned by `from` degrees.
    fn round(count: usize, from: f32, strokes: &str) -> String {
        (0..count)
            .map(|k| {
                format!(
                    r#"<g transform="rotate({:.1})">{strokes}</g>"#,
                    from + 360.0 * k as f32 / count as f32
                )
            })
            .collect()
    }

    fn word(text: &str, [x, y]: P2, size: f32, ink: &str) -> String {
        format!(
            r#"<text x="{x:.2}" y="{y:.2}" font-family="Michroma" font-size="{size}" fill="{ink}" stroke="{ink}" stroke-width="0.35" text-anchor="middle">{text}</text>"#
        )
    }

    /// A scale that widens from a point: from `a0` to `a1` degrees round a switch's foot, 27 px out and
    /// up to 7 px wide, with `rungs` across it.
    fn scale(a0: f32, a1: f32, rungs: usize) -> String {
        let at = |u: f32, wide: f32| polar(27.0 + 7.0 * u.sqrt() * wide, lerp(a0, a1, u));
        let mut d = String::new();
        for (i, [x, y]) in (0..=24)
            .map(|k| at(k as f32 / 24.0, 1.0))
            .chain((0..=24).rev().map(|k| at(k as f32 / 24.0, 0.0)))
            .enumerate()
        {
            let _ = write!(d, "{}{x:.2} {y:.2}", if i == 0 { 'M' } else { 'L' });
        }
        d.push('Z');
        for k in 1..=rungs {
            let u = k as f32 / (rungs + 1) as f32;
            let ([x, y], [v, w]) = (at(u, 0.0), at(u, 1.0));
            let _ = write!(d, "M{x:.2} {y:.2}L{v:.2} {w:.2}");
        }
        drawn(
            [0.0, 0.0],
            PLATE_INK,
            &format!(r#"<path d="{d}" stroke-width="0.9"/>"#),
        )
    }

    /// The symbols on the caps, `side` -1 for the left row and 1 for the right one.
    fn on_caps(side: f32) -> [String; 3] {
        let symbol = |strokes: &str| drawn([0.0, 1.8], CAP_INK, strokes);
        if side < 0.0 {
            let blade = format!(r#"<path d="{BLADE}" stroke-width="1.15"/>"#);
            [
                symbol(&format!("{FAN}{}", round(12, 0.0, &blade))),
                symbol(FOG),
                symbol(&format!("{SCREEN}{WASH}")),
            ]
        } else {
            [
                symbol(CAR),
                word("AUTO", [0.0, 4.6], 8.8, CAP_INK),
                symbol(&format!("{SCREEN}{HEATED}")),
            ]
        }
    }

    /// The print round the switches' feet.
    fn on_plates(side: f32) -> [String; 3] {
        let auto = word("AUTO", [-2.0, -28.2], 7.0, PLATE_INK);
        let mark = |r: f32, deg: f32, strokes: &str| drawn(polar(r, deg), PLATE_INK, strokes);
        if side < 0.0 {
            // The fan's 1, 2 and 3 stand on the car's wider plate, past the edge of this one.
            [auto.clone(), auto.clone(), auto]
        } else {
            [
                mark(32.0, 14.0, &round(4, 20.0, VANE)) + &scale(-62.0, -6.0, 3),
                mark(31.5, 6.0, HEAT) + &scale(-150.0, -14.0, 4),
                mark(31.5, -26.0, SEAT) + &mark(31.5, 14.0, SEAT),
            ]
        }
    }

    /// Both rows' `print`, each piece moved to its switch: the caps' tops, or their `feet`.
    fn rows(print: fn(f32) -> [String; 3], feet: bool) -> String {
        let mut s = String::new();
        for side in [-1.0_f32, 1.0] {
            for ([x, y], piece) in CAPS.into_iter().zip(print(side)) {
                let [x, y] = if feet {
                    [x + LEAN[0], y + LEAN[1]]
                } else {
                    [x, y]
                };
                let _ = write!(
                    s,
                    r#"<g transform="translate({},{y})">{piece}</g>"#,
                    x * side
                );
            }
        }
        s
    }

    /// `print` as a picture of `frame` (x, y, width and height round the dial centre) at 1:1.
    fn picture(print: &str, [x, y, w, h]: [f32; 4], opt: &resvg::usvg::Options<'_>) -> Result<Img> {
        let (pw, ph) = (w * 4.0, h * 4.0);
        let text = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{pw}" height="{ph}" viewBox="{x} {y} {w} {h}">{print}</svg>"#
        );
        let tree = svg::parse(text.as_bytes(), opt, "t50 print")?;
        svg::render_into(&tree, pw as u32, ph as u32, 1.0, "t50 print")
    }

    /// Lays the print over `im`, a 1:1 picture of `frame`.
    pub fn lay(ctx: &Ctx, im: &mut Img, frame: [f32; 4]) -> Result<()> {
        let fonts = ctx.abs("assets/fonts/michroma");
        let print = rows(on_plates, true) + &rows(on_caps, false);
        let print = picture(&print, frame, &svg::options(&[&fonts]))?;
        for y in 0..im.h.min(print.h) {
            for x in 0..im.w.min(print.w) {
                let a = print.get(x, y, 3);
                for ch in 0..3 {
                    let (under, ink) = (
                        img::srgb_decode(im.get(x, y, ch)),
                        img::srgb_decode(print.get(x, y, ch)),
                    );
                    im.set(x, y, ch, img::srgb_encode(under + (ink - under) * a));
                }
            }
        }
        Ok(())
    }
}
mod hi_strip {
    use super::sculpt::{lerp, P2};
    use crate::img::{self, Img};
    pub const FRAME: [f32; 4] = [-744.0, 268.0, 1488.0, 46.0];
    const FALL: [f32; 3] = [0.7, 250.0, 230.0];
    const UNDER: [f32; 3] = [270.5, 0.62, 3.2];
    fn height_of(row: usize, fine: usize) -> f32 {
        FRAME[1] + (row as f32 + 0.5) / fine as f32
    }
    fn fall(out: f32, y: f32) -> f32 {
        let [left, start, reach] = FALL;
        let [edge, taken, down] = UNDER;
        let shaded = 1.0 - taken * (-(y - edge).max(0.0) / down).exp();
        shaded * lerp(left, 1.0, (-(out - start).max(0.0) / reach).exp())
    }
    pub(super) fn lay(im: &mut Img, strips: &Img, centre: P2) {
        let (left, top) = (
            ((centre[0] + FRAME[0]) * 4.0) as usize,
            ((centre[1] + FRAME[1]) * 4.0) as usize,
        );
        for y in 0..strips.h.min(im.h.saturating_sub(top)) {
            for x in 0..strips.w.min(im.w.saturating_sub(left)) {
                let kept = fall(((x as f32 + 0.5) / 4.0 + FRAME[0]).abs(), height_of(y, 4));
                for ch in 0..3 {
                    let light = img::srgb_decode(strips.get(x, y, ch)) * kept;
                    im.set(left + x, top + y, ch, img::srgb_encode(light));
                }
                im.set(left + x, top + y, 3, strips.get(x, y, 3));
            }
        }
    }
}
fn cut_high_dial(im: &mut Img, centre: [f32; 2]) {
    for y in 0..im.h {
        for x in 0..im.w {
            let r = ((x as f32 + 0.5) / 4.0 - centre[0]).hypot((y as f32 + 0.5) / 4.0 - centre[1]);
            let keep = ease((r - GLASS + 1.0) / 1.5);
            im.set(x, y, 3, im.get(x, y, 3) * keep);
        }
    }
}
#[test]
fn finish_floodlit_plates_at_5952() -> Result<()> {
    let dest = PathBuf::from(std::env::var_os("FH6_FULL_511").unwrap());
    let ctx = Ctx::new(crate::paths::Paths::discover(), false, None)?;
    let [x, y, _, _] = COCKPIT;
    let dial = [-x, -y];
    let out = dest.join("finished");
    let strips = dest.ancestors().nth(3).unwrap().join("hero_t50_strip");
    for (i, angle) in SWING.iter().enumerate() {
        let name = format!("housing_k{i}.png");
        let mut im = img::load(&dest.join(format!("housing/beauty_{i}.png")))?.to_channels(4);
        assert_eq!((im.w, im.h), (5952, 2432));
        cut_high_dial(&mut im, dial);
        hi_grade::navy(&mut im, dial);
        hi_grade::shade_vanes(&mut im, dial);
        hi_grade::dark_foot(&mut im, dial);
        hi_grade::screen_bars(&mut im, dial);
        hi_grade::gleam(&mut im, dial, angle - SWING[0]);
        hi_grade::dark_knobs(&mut im, dial);
        hi_grade::blast(&mut im, dial);
        let passes = (4 * i..4 * i + 4)
            .map(|n| img::load(&strips.join(format!("beauty_{n}.png"))))
            .collect::<Result<Vec<_>>>()?;
        let mut detail = strip::mixed(&passes, FINE);
        strip::calm(&mut detail, FINE);
        strip::dye(&mut detail, FINE);
        assert_eq!((detail.w, detail.h), (5952, 184));
        hi_strip::lay(&mut im, &detail, dial);
        img::cap_highlights(&mut im, METAL[0], METAL[1]);
        hi_print::lay(&ctx, &mut im, COCKPIT)?;
        let small = img::box_down(&im, 4);
        let reading = checked(&name, &small, Level::Normal)?;
        println!("{name} 5952x2432 {reading}");
        assert!(!out.join(&name).exists());
        img::save_png(&im, &out.join(&name), true, true)?;
        img::save_png(&small, &out.join(format!("one-{name}")), false, true)?;
    }
    Ok(())
}
