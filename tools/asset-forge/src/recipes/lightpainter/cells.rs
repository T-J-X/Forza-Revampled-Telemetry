//! The road's light, one small cell per effect: how a lamp pool, a stop lamp or a lamp line
//! looks at each exposure. The dash lays them live under and over the surface textures, so
//! nothing here is baked into the asphalt.
//!
//! Along a cell runs the exposure (stops) or the strength; across it runs the road (metres) or
//! the line's own width. Colours are linear and premultiplied. Stop light, tail light and the
//! slip hatch add their light to the road and hardly cover it; the lamp lines cover nothing at
//! all, so the halves of a joint always sum to one.
use super::ground::MEAN;
use crate::img::{smoothstep, Img};

/// Lamp light as the benchmark photo's white balance records it.
pub const WARM: [f32; 3] = [1.0, 0.49, 0.165];
/// A position lamp: dim amber.
pub const EMBER: [f32; 3] = [1.0, 0.36, 0.060];
/// A stop lamp.
pub const STOP: [f32; 3] = [1.0, 0.080, 0.030];
/// The slip hatch: the light it adds to the road.
pub const AMBER: [f32; 3] = [0.300, 0.150, 0.022];
/// How fast the stop lamps' light on the road fills each channel of the film. Red fills first,
/// so more of it goes orange, as in the photo.
const STOP_FILM: [f32; 3] = [1.7, 0.150, 0.045];
/// Cover of the stop light and of the hatch. This little takes the place of the film's own
/// limit: light on a lit road adds less than light on a dark one.
const SCREEN: [f32; 2] = [0.18, 0.15];
/// Relative luminance of the brightest lit road (at the car); the dash scales the cells from it.
pub const FRESH: f32 = 0.80;
/// The lamp pool a passing car leaves: metres ahead of the car, half width, weight.
pub const BEAM: [[f32; 3]; 5] = [
    [4.0, 0.95, 1.00],
    [9.0, 1.70, 1.00],
    [16.0, 2.80, 0.75],
    [26.0, 4.60, 0.50],
    [42.0, 7.00, 0.34],
];
/// Share of the lamps' light the asphalt returns.
const ROAD: f32 = 0.70;
/// The tail lamps' light beside the stop lamps' own.
const TAIL: f32 = 0.40;
/// The benchmark photo's own colour response on its lit road, the unbraked legs: luminance,
/// green and blue to red.
const PHOTO: [[f32; 3]; 11] = [
    [0.0, 0.43, 0.11],
    [0.06, 0.44, 0.10],
    [0.135, 0.43, 0.09],
    [0.20, 0.44, 0.12],
    [0.29, 0.49, 0.16],
    [0.40, 0.51, 0.18],
    [0.52, 0.56, 0.22],
    [0.68, 0.67, 0.29],
    [0.82, 0.81, 0.43],
    [0.935, 0.95, 0.76],
    [1.0, 1.0, 0.96],
];

/// A cell's long axis: `n` texels, `px` of them per unit, from `low`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    /// The value at the left edge.
    pub low: f32,
    /// Texels per unit.
    pub px: f32,
    /// Texels.
    pub n: usize,
}

impl Axis {
    /// The value at the middle of texel `x`.
    pub fn at(self, x: usize) -> f32 {
        self.low + (x as f32 + 0.5) / self.px
    }
}

/// The road light's exposure axis, −9 to +2 stops: from out to burnt.
pub const EXPOSURE: Axis = Axis {
    low: -9.0,
    px: 8.0,
    n: 88,
};
/// The lamp lines' exposure axis, −9 to +1.5 stops: from out to burnt.
pub const LAMP_EXPOSURE: Axis = Axis {
    low: -9.0,
    px: 6.0,
    n: 63,
};
/// Road light cells reach this many metres to each side, at so many texels per metre.
pub const LIGHT: [f32; 2] = [6.6, 5.0];
/// The two trails of a slide reach further.
pub const SLIDE: [f32; 2] = [13.0, 3.0];
/// The strength of the stop lamps' light: the pedal times the exposure, 0 to 3.
pub const STRENGTH: Axis = Axis {
    low: 0.0,
    px: 12.0,
    n: 36,
};
/// Metres between the two trails the tail light is drawn for: six car lengths of 2.7 m at 31
/// degrees of slip.
pub const SPLIT: f32 = 8.344;
/// Bends the lamp pool is drawn for, straight to the tightest; the other hand is mirrored.
pub const BENDS: usize = 17;
/// The slip hatch: a sheet this long and wide (metres), at so many texels per metre.
pub const HATCH: [f32; 3] = [20.0, 9.0, 16.0];
/// Pitch, stripe width (metres) and lean of the hatch.
pub const STRIPE: [f32; 3] = [3.2, 1.15, 0.9];
/// A lamp line's cell reaches this many glow widths to each side.
pub const LAMP_REACH: f32 = 2.6;
/// Texels across a lamp line, large to small.
pub const LAMP_SIZES: [usize; 3] = [48, 24, 12];

/// What a lamp line shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lamp {
    /// Head lamps, seen as they come: a white core in a warm glow.
    White,
    /// The core at the shift: white-hot, no colour of its own.
    Hot,
    /// Position lamps, seen from behind.
    Ember,
    /// Stop lamps.
    Stop,
    /// The glow the shift colour tints.
    Glow,
}

/// Every lamp line, with its name.
pub const LAMPS: [(Lamp, &str); 5] = [
    (Lamp::White, "white"),
    (Lamp::Hot, "hot"),
    (Lamp::Ember, "ember"),
    (Lamp::Stop, "stop"),
    (Lamp::Glow, "glow"),
];

/// Rec. 709 luminance of a linear colour.
pub fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The colour of lamp light at display luminance `y`, scaled to luminance 1.
pub fn chroma(y: f32) -> [f32; 3] {
    let y = y.clamp(0.0, 1.0);
    let i = PHOTO.iter().rposition(|p| p[0] <= y).unwrap_or(0).min(PHOTO.len() - 2);
    let (lo, hi) = (PHOTO[i], PHOTO[i + 1]);
    let t = (y - lo[0]) / (hi[0] - lo[0]);
    let (g, b) = (lo[1] + (hi[1] - lo[1]) * t, lo[2] + (hi[2] - lo[2]) * t);
    let k = 1.0 / luminance([1.0, g, b]);
    [k, g * k, b * k]
}

/// The bend (1/m) of light cell `i`.
pub fn bend(i: usize) -> f32 {
    (i as f32 / (BENDS - 1) as f32).powf(1.6) / 11.5
}

/// Light a passing car leaves `m` metres from the middle of its path on a bend of `kap` 1/m.
pub fn pool(m: f32, kap: f32) -> f32 {
    BEAM.iter()
        .map(|&[ahead, half, weight]| weight * bell(m + kap * ahead * ahead / 2.0, half))
        .sum::<f32>()
        + 0.15
}

/// A bell of half width `half` round 0.
fn bell(x: f32, half: f32) -> f32 {
    (-(x / half).powi(2)).exp()
}

/// Metres from the middle of the road at row `y` of a cell that reaches `reach[0]` metres to
/// each side at `reach[1]` texels per metre.
fn metres(y: usize, reach: [f32; 2]) -> f32 {
    (y as f32 + 0.5) / reach[1] - reach[0]
}

fn rows(reach: [f32; 2]) -> usize {
    (2.0 * reach[0] * reach[1]).round() as usize
}

/// How far `arrives` of light fills the film: 0 to 1, one shoulder.
fn filled(arrives: f32) -> f32 {
    1.0 - (-(arrives * 1.7).powf(1.3)).exp()
}

/// The lit road's colour under `arrives` of light: one shoulder on the luminance, the hue from
/// the photo.
fn shown(arrives: f32) -> [f32; 3] {
    let y = FRESH * filled(arrives);
    chroma(y).map(|v| (v * y).min(1.0))
}

/// The light that `share` of the lamps leaves on the road at texel `x` of the exposure axis.
fn arriving(share: f32, x: usize) -> f32 {
    share * EXPOSURE.at(x).exp2() * ROAD * luminance(WARM)
}

/// Where the light has gone the cover goes too.
fn cover(x: usize) -> f32 {
    smoothstep(-8.5, -5.5, EXPOSURE.at(x))
}

/// A smooth road under `share(m)` of lamp light, along the exposure axis.
fn lit(reach: [f32; 2], warm: bool, share: impl Fn(f32) -> f32) -> Img {
    Img::from_fn(EXPOSURE.n, rows(reach), 4, |x, y| {
        let light = arriving(share(metres(y, reach)), x);
        let c = if warm { shown(light) } else { [filled(light); 3] };
        let a = cover(x);
        [c[0] * a, c[1] * a, c[2] * a, a]
    })
}

/// The same road where the light is so strong that the film has no room left for the grain:
/// laid over the grain, it takes it away. The cover is what the film's shoulder loses of the
/// grain's contrast.
fn burnt(reach: [f32; 2], warm: bool, share: impl Fn(f32) -> f32) -> Img {
    Img::from_fn(EXPOSURE.n, rows(reach), 4, |x, y| {
        let light = arriving(share(metres(y, reach)), x);
        let fill = (light * 1.7).powf(1.3);
        let left = 1.3 * fill * (-fill).exp() / (1.0 - (-fill).exp()).max(1e-9);
        let a = (1.0 - (left / 1.12).clamp(0.0, 1.0)) * cover(x);
        let c = if warm { shown(light) } else { [filled(light); 3] };
        [c[0] * a, c[1] * a, c[2] * a, a]
    })
}

/// The lit road on bend `i`: in the lamps' own colour, or neutral for the shift colour.
pub fn light(i: usize, warm: bool) -> Img {
    let kap = bend(i);
    lit(LIGHT, warm, |m| pool(m, kap))
}

/// The burnt-out part of the lit road on bend `i`, as [`light`].
pub fn burn(i: usize, warm: bool) -> Img {
    let kap = bend(i);
    burnt(LIGHT, warm, |m| pool(m, kap))
}

/// The head lamps' pool beside the front axle's trail in a slide.
fn front_pool(m: f32) -> f32 {
    1.5 * (0.80 * bell(m, 0.95) + 0.48 * bell(m, 2.6) + 0.42 * bell(m, 7.0) + 0.04)
}

/// The tail and stop lamps' pool beside the rear axle's trail.
fn rear_pool(m: f32) -> f32 {
    0.75 * bell(m, 0.95) + 0.35 * bell(m, 2.2)
}

/// The trail of the front axle in a slide.
pub fn front(warm: bool) -> Img {
    lit(SLIDE, warm, front_pool)
}

/// The burnt-out part of the front axle's trail.
pub fn front_burn(warm: bool) -> Img {
    burnt(SLIDE, warm, front_pool)
}

/// Stop light of `share(m)` at strength 1, along the strength axis.
fn stopped(reach: [f32; 2], share: impl Fn(f32) -> f32) -> Img {
    Img::from_fn(STRENGTH.n, rows(reach), 4, |x, y| {
        let lies = share(metres(y, reach)) * ROAD * STRENGTH.at(x);
        let [r, g, b] = STOP_FILM.map(|fast| 1.0 - (-fast * lies).exp());
        [r, g, b, SCREEN[0] * r]
    })
}

/// The stop lamps' light on the road behind them.
pub fn red() -> Img {
    stopped(LIGHT, |m| 1.9 * bell(m, 1.25) + 0.5 * bell(m, 2.9))
}

/// The stop lamps' light on the trail of the rear axle in a slide.
pub fn rear() -> Img {
    stopped(SLIDE, |m| 1.6 * rear_pool(m))
}

/// What the tail lamps add to the rear axle's trail while nobody brakes, beside the head lamps'
/// pool `SPLIT` metres away.
pub fn tail() -> Img {
    let own = TAIL * luminance(EMBER) / luminance(WARM);
    Img::from_fn(EXPOSURE.n, rows(SLIDE), 4, |x, y| {
        let m = metres(y, SLIDE);
        let head = front_pool(m - SPLIT);
        let alone = shown(arriving(head, x));
        let both = shown(arriving(head + own * rear_pool(m), x));
        let [r, g, b] = [0, 1, 2].map(|i| (both[i] - alone[i]).max(0.0));
        [r, g, b, 0.0]
    })
}

/// The sheet of slip hatch between the two trails.
pub fn hatch() -> Img {
    const FINE: usize = 4;
    let [long, wide, px] = HATCH;
    let [pitch, stripe, lean] = STRIPE;
    let fine = px * FINE as f32;
    Img::from_fn((long * px) as usize, (wide * px) as usize, 4, |x, y| {
        let mut on = 0.0;
        for j in 0..FINE {
            for i in 0..FINE {
                let u = ((x * FINE + i) as f32 + 0.5) / fine;
                let v = ((y * FINE + j) as f32 + 0.5) / fine - wide / 2.0;
                let at = (u - lean * v).rem_euclid(pitch);
                on += (at.min(stripe - at) * 24.0 + 0.5).clamp(0.0, 1.0);
            }
        }
        let on = on / (FINE * FINE) as f32;
        // The surface's grain lies over it and takes its share.
        let [r, g, b] = AMBER.map(|v| v / MEAN * on);
        [r, g, b, SCREEN[1] * on]
    })
}

/// The line an upshift paints across the road.
pub fn mark() -> Img {
    Img::from_fn(8, 24, 4, |_, y| {
        let r = (y as f32 + 0.5) / 12.0 - 1.0;
        [0.95 * (-(r / 0.42).powi(4)).exp(); 4]
    })
}

/// A lamp line `texels` across. The core is drawn a little wider in the small sizes, so that it
/// survives them.
pub fn lamp(kind: Lamp, texels: usize) -> Img {
    const FINE: usize = 8;
    let core = match texels {
        0..=12 => 0.42,
        13..=24 => 0.30,
        _ => 0.227,
    };
    // A glow that has quite died out where the cell ends.
    let glow = |r: f32, half: f32| bell(r, half) - bell(LAMP_REACH, half);
    let light = |r: f32| -> [f32; 3] {
        let of = |c: [f32; 3], e: f32| c.map(|v| v * e);
        match kind {
            Lamp::White => of(WARM, 13.0 * bell(r, core) + 0.55 * glow(r, 1.0)),
            Lamp::Hot => [13.0 * bell(r, core * 1.25); 3],
            Lamp::Ember => of(EMBER, 0.95 * bell(r, core * 0.72) + 0.10 * glow(r, 0.7)),
            Lamp::Stop => of(STOP, 16.0 * bell(r, core) + 0.85 * glow(r, 1.0)),
            Lamp::Glow => [1.5 * glow(r, 1.15); 3],
        }
    };
    Img::from_fn(LAMP_EXPOSURE.n, texels, 4, |x, y| {
        let open = LAMP_EXPOSURE.at(x).exp2();
        let mut sum = [0.0_f32; 4];
        for j in 0..FINE {
            let r = (((y * FINE + j) as f32 + 0.5) / (texels * FINE) as f32 * 2.0 - 1.0) * LAMP_REACH;
            // One film response: every channel clips on its own, so warm light goes gold, then white.
            for (s, v) in sum.iter_mut().zip(light(r)) {
                *s += 0.85 * (1.0 - (-v * open).exp()) / FINE as f32;
            }
        }
        sum
    })
}

/// Every cell with its name.
pub fn all() -> Vec<(String, Img)> {
    let mut out: Vec<(String, Img)> = Vec::new();
    for (tone, warm) in [(1, true), (0, false)] {
        out.extend((0..BENDS).map(|i| (format!("light{tone}_{i}"), light(i, warm))));
        out.extend((0..BENDS).map(|i| (format!("burn{tone}_{i}"), burn(i, warm))));
    }
    for (name, cell) in [
        ("front1", front(true)),
        ("front0", front(false)),
        ("front_burn1", front_burn(true)),
        ("front_burn0", front_burn(false)),
        ("red", red()),
        ("rear", rear()),
        ("tail", tail()),
        ("hatch", hatch()),
        ("mark", mark()),
    ] {
        out.push((name.to_owned(), cell));
    }
    for (kind, name) in LAMPS {
        out.extend(
            LAMP_SIZES
                .iter()
                .enumerate()
                .map(|(i, &n)| (format!("{name}{i}"), lamp(kind, n))),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn y(im: &Img, x: usize, row: usize) -> f32 {
        luminance([im.get(x, row, 0), im.get(x, row, 1), im.get(x, row, 2)])
    }

    /// The texel of exposure `ev` on `axis`.
    fn texel(axis: Axis, ev: f32) -> usize {
        ((ev - axis.low) * axis.px) as usize
    }

    #[test]
    fn lamp_light_has_the_photos_colour_at_every_brightness() {
        for (lum, g, b) in [
            (0.06, 0.44, 0.10),
            (0.52, 0.56, 0.22),
            (0.625, 0.6322, 0.2659),
            (1.0, 1.0, 0.96),
        ] {
            let c = chroma(lum);
            assert!((luminance(c) - 1.0).abs() < 1e-4, "{c:?}");
            assert!(
                (c[1] / c[0] - g).abs() < 1e-3 && (c[2] / c[0] - b).abs() < 1e-3,
                "{lum}: {c:?}"
            );
        }
    }

    #[test]
    fn the_road_brightens_with_the_exposure_and_stops_at_its_peak() {
        let c = light(0, true);
        assert_eq!((c.w, c.h, c.c), (88, 66, 4));
        let mid: Vec<f32> = (0..c.w).map(|x| y(&c, x, 33)).collect();
        assert!(mid.windows(2).skip(5).all(|p| p[1] > p[0]));
        // Pool 3.7243 at 0.1 m, +0.0625 stops: 0.80 × (1 − exp(−(1.7 × 1.5653)^1.3)).
        assert!(
            (mid[texel(EXPOSURE, 0.05)] - 0.7775).abs() < 1e-3,
            "{}",
            mid[texel(EXPOSURE, 0.05)]
        );
        assert!(mid[87] <= FRESH && mid[87] > 0.99 * FRESH && mid[0] < 1e-4);
        // Solid wherever light shows, because the pieces overlap; where it has gone, so has the cover.
        assert!((texel(EXPOSURE, -5.4)..88).all(|x| c.get(x, 5, 3) == 1.0));
        assert!(c.get(0, 33, 3) < 1e-3 && (1..88).all(|x| c.get(x, 33, 3) >= c.get(x - 1, 33, 3)));
    }

    #[test]
    fn the_neutral_light_carries_the_same_brightness_as_the_warm_one() {
        let (warm, cold) = (light(3, true), light(3, false));
        for (x, row) in [(30, 33), (64, 33), (64, 20), (80, 50)] {
            assert!((y(&warm, x, row) / FRESH - y(&cold, x, row)).abs() < 1e-4);
            assert!((cold.get(x, row, 0) - cold.get(x, row, 2)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_bend_moves_the_pool_to_one_side() {
        assert_eq!(bend(0), 0.0);
        assert!((bend(BENDS - 1) - 1.0 / 11.5).abs() < 1e-6);
        assert!((1..BENDS).all(|i| bend(i) > bend(i - 1)));
        assert!((pool(0.7, 0.0) - pool(-0.7, 0.0)).abs() < 1e-6);
        let peak = |kap: f32| {
            (-60..=60)
                .map(|k| k as f32 / 10.0)
                .max_by(|a, b| pool(*a, kap).total_cmp(&pool(*b, kap)))
                .unwrap_or(0.0)
        };
        assert!(peak(bend(BENDS - 1)) < -0.4, "{}", peak(bend(BENDS - 1)));
        let c = light(BENDS - 1, true);
        assert!(
            y(&c, 64, 33 - 10) > 1.5 * y(&c, 64, 33 + 10),
            "the pool lies on the low side"
        );
    }

    #[test]
    fn a_road_that_is_burnt_out_has_no_grain_left() {
        for warm in [true, false] {
            let (c, road) = (burn(0, warm), light(0, warm));
            assert_eq!((c.w, c.h, c.c), (road.w, road.h, 4));
            let cover = |ev: f32| c.get(texel(EXPOSURE, ev), 33, 3);
            assert!((cover(0.05) - 0.8799).abs() < 1e-3, "{}", cover(0.05));
            assert!(cover(-2.95) == 0.0 && cover(1.9) > 0.999);
            // At the road's side the same exposure leaves the grain alone.
            assert_eq!(c.get(texel(EXPOSURE, 0.05), 0, 3), 0.0);
            // What it lays over the grain is the road's own light.
            for x in [66, 72, 80] {
                for ch in 0..3 {
                    let own = road.get(x, 33, ch) * c.get(x, 33, 3);
                    assert!((c.get(x, 33, ch) - own).abs() < 1e-5, "{warm} {x} {ch}");
                }
            }
            let (c, road) = (front_burn(warm), front(warm));
            assert_eq!((c.w, c.h), (road.w, road.h));
        }
    }

    #[test]
    fn the_stop_lamps_add_red_light_that_grows_with_the_pedal() {
        for (c, rows) in [(red(), 66), (rear(), 78)] {
            assert_eq!((c.w, c.h), (STRENGTH.n, rows));
            let mid = c.h / 2;
            assert!((1..c.w).all(|x| c.get(x, mid, 0) > c.get(x - 1, mid, 0)));
            // It adds: the road under it keeps at least 82 % of its own light.
            assert!(c.data.chunks_exact(4).all(|p| p[3] <= 0.18 && p[3] <= p[0]));
            assert!(c.get(0, mid, 0) < 0.12, "a touch of the pedal is a touch of light");
            assert!(c.get(c.w - 1, 0, 0) < 0.05, "it dies out to the side");
            // Red to orange as the film fills, as in the photo: green at most 0.56 of red, blue
            // near half of green or below.
            for x in 0..c.w {
                let [r, g, b] = [0, 1, 2].map(|ch| c.get(x, mid, ch));
                assert!((0.08..=0.56).contains(&(g / r)) && b < 0.5 * g, "{r} {g} {b}");
            }
        }
        // Full pedal in the brightest spot: 4.944 of light through 1 − exp(−(1.7, 0.15, 0.045) r).
        let (c, x) = (red(), STRENGTH.n - 1);
        assert!((c.get(x, 33, 1) - 0.524).abs() < 2e-3 && (c.get(x, 33, 2) - 0.1995).abs() < 1e-3);
    }

    #[test]
    fn the_tail_lamps_add_a_little_amber_light() {
        let (c, head) = (tail(), front(true));
        assert_eq!((c.w, c.h), (head.w, head.h));
        assert!(
            c.data.chunks_exact(4).all(|p| p[3] == 0.0),
            "light, nothing that covers"
        );
        let x = texel(EXPOSURE, 0.05);
        for (ch, want) in [0.2683, 0.1218, 0.0378].into_iter().enumerate() {
            assert!((c.get(x, 39, ch) - want).abs() < 1e-3, "{}", c.get(x, 39, ch));
        }
        assert!(
            3.0 * y(&c, x, 39) < y(&head, x, 39),
            "a third of the head lamps' light at most"
        );
        assert!(y(&c, x, 0) < 1e-4 && y(&c, x, 77) < 1e-4);
    }

    #[test]
    fn the_front_trail_is_brightest_under_the_car_and_reaches_far() {
        let c = front(true);
        assert_eq!((c.w, c.h), (88, 78));
        let x = texel(EXPOSURE, 0.0);
        assert!((y(&c, x, 39) - 0.7117).abs() < 2e-3 && y(&c, x, 39 + 9) < 0.5 * y(&c, x, 39));
        assert!(y(&c, x, 1) > 0.01, "a little light lies on the whole road");
    }

    #[test]
    fn the_hatch_leans_and_covers_a_third_of_the_road() {
        let c = hatch();
        assert_eq!((c.w, c.h), (320, 144));
        let on = |x: usize, row: usize| c.get(x, row, 3) > 0.075;
        let share = (0..256).filter(|&x| on(x, 72)).count() as f32 / 256.0;
        assert!((share - 1.15 / 3.2).abs() < 0.02, "{share}");
        // Two metres to the side the stripes stand 1.8 m further on: 29 texels.
        let same = (0..250).filter(|&x| on(x, 72) == on(x + 29, 72 + 32)).count();
        assert!(same > 235, "{same}");
        // The surface's grain lies over it, so it starts brighter by what the grain takes.
        let full = c
            .data
            .chunks_exact(4)
            .fold([0.0_f32; 4], |m, p| [0, 1, 2, 3].map(|i| m[i].max(p[i])));
        for (got, want) in full.into_iter().zip([0.300 / 0.5, 0.150 / 0.5, 0.022 / 0.5, 0.15]) {
            assert!((got - want).abs() < 1e-4, "{full:?}");
        }
    }

    #[test]
    fn the_upshift_mark_is_a_soft_edged_white_line() {
        let c = mark();
        let across: Vec<f32> = (0..c.h).map(|r| c.get(c.w / 2, r, 3)).collect();
        assert!((across[c.h / 2] - 0.95).abs() < 0.01 && across[0] < 0.01 && across[c.h - 1] < 0.01);
        assert_eq!(c.get(3, c.h / 2, 0), c.get(3, c.h / 2, 3));
    }

    #[test]
    fn a_lamp_line_is_pure_light_that_burns_to_white_and_dies_out() {
        for (size, &n) in LAMP_SIZES.iter().enumerate() {
            for (kind, name) in LAMPS {
                let c = lamp(kind, n);
                assert_eq!((c.w, c.h), (63, n), "{name}{size}");
                assert!(
                    c.data.chunks_exact(4).all(|p| p[3] == 0.0),
                    "{name}{size} covers something"
                );
                let (hot, mid) = (c.w - 1, n / 2);
                // A position lamp never burns out: it stays the dim one of the pairs.
                let least = if kind == Lamp::Ember { 0.5 } else { 0.7 };
                assert!((least..=0.85).contains(&c.get(hot, mid, 0)), "{name}{size}");
                assert!(c.get(0, mid, 0) < 0.03, "{name}{size} never goes out");
                assert!(
                    c.get(hot, 0, 0) < 0.04 && c.get(hot, n - 1, 0) < 0.04,
                    "{name}{size} has a hard edge"
                );
                assert!(
                    (1..c.w).all(|x| c.get(x, mid, 0) >= c.get(x - 1, mid, 0)),
                    "{name}{size}"
                );
            }
            let mid = n / 2;
            let ratio = |k: Lamp, x: usize| lamp(k, n).get(x, mid, 2) / lamp(k, n).get(x, mid, 0);
            assert!(
                ratio(Lamp::White, 29) < 0.35 && ratio(Lamp::White, 62) > 0.8,
                "white {n}"
            );
            assert!(ratio(Lamp::Stop, 29) < 0.15 && ratio(Lamp::Ember, 62) < 0.25, "red {n}");
            assert!((ratio(Lamp::Hot, 29) - 1.0).abs() < 1e-4 && (ratio(Lamp::Glow, 62) - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn a_cell_covers_what_it_shows_or_adds_light() {
        for (name, c) in all() {
            let adds = c.data.chunks_exact(4).all(|p| p[3] <= 0.18);
            let covers = c.data.chunks_exact(4).all(|p| p[..3].iter().all(|v| *v <= p[3] + 1e-6));
            assert!(adds || covers, "{name}");
        }
    }

    #[test]
    fn every_cell_has_a_name_of_its_own() {
        let cells = all();
        assert_eq!(cells.len(), 4 * BENDS + 4 + 5 + 3 * 5);
        let mut names: Vec<&str> = cells.iter().map(|(n, _)| n.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), cells.len());
        for want in [
            "light1_0",
            "light0_16",
            "burn1_3",
            "burn0_16",
            "front1",
            "front_burn1",
            "front_burn0",
            "tail",
            "red",
            "rear",
            "hatch",
            "mark",
            "white0",
            "glow2",
        ] {
            assert!(names.contains(&want), "{want}");
        }
        assert!(cells
            .iter()
            .all(|(_, c)| c.c == 4 && c.data.iter().all(|v| (0.0..=1.0).contains(v))));
    }
}
