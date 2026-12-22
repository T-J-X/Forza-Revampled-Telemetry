//! The ground the lamps light: the road's surface and the verge beside it.
//!
//! The pictures of asphalt and gravel come from ComfyUI. They are lit in here and not in
//! Blender, because the light that paints this road travels exactly along it: a shadow is then
//! a one-dimensional horizon test per row, exact and testable.

use crate::img::{luma, smoothstep, Img};

/// Metres of ground before it repeats.
pub const PERIOD: f32 = 80.0;
/// Half widths the three road sheets are drawn for, metres.
pub const CLASS: [f32; 3] = [2.63, 3.77, 5.40];
/// Rows of each road sheet at the finest density across, about 16 a metre.
pub const ROWS: [usize; 3] = [88, 120, 176];
/// Texel densities along the road, a metre.
pub const ALONG: [f32; 5] = [24.0, 12.0, 6.0, 3.0, 1.5];
/// The densities the lens can ask for: (along, halvings across). It never sees both ways large.
pub const USED: [(usize, usize); 17] = [
    (0, 1),
    (0, 2),
    (0, 3),
    (1, 0),
    (1, 1),
    (1, 2),
    (1, 3),
    (2, 0),
    (2, 1),
    (2, 2),
    (2, 3),
    (3, 0),
    (3, 1),
    (3, 2),
    (3, 3),
    (4, 1),
    (4, 2),
];
/// The share of the light the asphalt keeps on average: a painted line may reach 1 / this of it.
pub const MEAN: f32 = 0.50;
/// The painted edge line's middle, metres in from the edge, and its width. It fills one row of
/// the cell with 8 rows a metre, and narrower roads squeeze it to the real 12 to 15 cm.
pub const LINE_IN: f32 = 0.3125;
const LINE_WIDE: f32 = 0.17;
/// Metres of verge beside the road.
pub const VERGE_WIDE: f32 = 5.0;
/// The share of the light the verge returns beside the road, and the metres to 1 / e of it.
const VERGE_LIT: [f32; 2] = [0.376, 0.96];
/// Texel densities of the verge.
pub const VERGE: [f32; 3] = [12.0, 6.0, 3.0];
/// Lamp heights over distance, degrees, and how much each adds: the car comes closer.
const LAMPS: [(f32, f32); 3] = [(9.4, 1.15), (4.2, 0.95), (2.4, 0.62)];

/// A number from 0 to 1 that depends on `k` alone.
fn noise(k: u32) -> f32 {
    let mut x = k.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

/// A curve through random values, one a step, from −1 to 1. `turns` is how many steps repeat.
fn wander(x: f32, turns: i32, seed: u32) -> f32 {
    let i = x.floor();
    let v = |k: f32| 2.0 * noise((k as i32).rem_euclid(turns) as u32 ^ seed.wrapping_mul(7919)) - 1.0;
    let t = smoothstep(0.0, 1.0, x - i);
    v(i) * (1.0 - t) + v(i + 1.0) * t
}

/// Light from low lamps along a repeating row of heights, 1 on flat ground: what faces the lamps
/// is brighter, and what stands up throws its shadow ahead. Heights and `dx` in metres.
fn rake(height: &[f32], dx: f32, elevation: f32) -> Vec<f32> {
    let n = height.len();
    let mut lit = vec![0.0; n];
    if n < 2 {
        return lit;
    }
    // The lamp is about two degrees tall, so a shadow has a soft end.
    for part in [-0.22, 0.0, 0.22] {
        let (sin, cos) = (elevation * (1.0 + part)).to_radians().sin_cos();
        let (fall, reach) = (sin / cos * dx, cos / sin);
        // Two rounds: the first only brings the shadows that come from before the start.
        let mut shade = f32::NEG_INFINITY;
        for i in 0..2 * n {
            let (at, before) = (i % n, (i + n - 1) % n);
            shade = shade.max(height[before]) - fall;
            if i >= n {
                let slope = (height[(at + 1) % n] - height[before]) / (2.0 * dx);
                let seen = smoothstep(-0.5 * fall, 0.5 * fall, height[at] - shade);
                lit[at] += ((slope * reach + 1.0) / slope.hypot(1.0)).max(0.0) * seen / 3.0;
            }
        }
    }
    lit
}

/// A picture as a material: brightness only, its slow changes evened out over `reach` texels,
/// mean 1 and the given spread.
pub fn flatten(picture: &Img, reach: usize, spread: f32) -> Img {
    let (w, h, last) = (picture.w, picture.h, picture.c - 1);
    let grey = |x: usize, y: usize| {
        let p = |ch: usize| picture.get(x, y, ch.min(last));
        luma(p(0), p(1), p(2))
    };
    // The mirrored picture has no joints, so the edges are evened out as well as the middle.
    let (mw, mh) = (2 * w, 2 * h);
    let mut slow: Vec<f32> = (0..mw * mh)
        .map(|i| {
            let (x, y) = (i % mw, i / mw);
            grey(x.min(mw - 1 - x), y.min(mh - 1 - y))
        })
        .collect();
    for _ in 0..2 {
        slow = crate::img::box_blur_wrap(&slow, mw, mh, reach);
    }
    let mut out = Img::from_fn(w, h, 1, |x, y| [grey(x, y) / slow[y * mw + x].max(1e-4), 0.0, 0.0, 1.0]);
    let n = out.data.len() as f32;
    let mean = out.data.iter().sum::<f32>() / n;
    let var = out.data.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
    let k = spread / var.sqrt().max(1e-6);
    for v in &mut out.data {
        *v = 1.0 + (*v - mean) * k;
    }
    out
}

/// Covers the ground with a few pictures: every patch is shifted and mirrored its own way and
/// fades into the next, so nothing seems to repeat.
pub struct Quilt<'a> {
    /// The pictures, mean 1.
    pub pics: &'a [Img],
    /// Metres one picture shows.
    pub metres: f32,
    /// Size of a patch, along and across. Patch and fade together fit in a picture.
    pub cell: [f32; 2],
    /// Metres over which two patches meet.
    pub fade: [f32; 2],
    /// Which patches come out.
    pub seed: u32,
}

/// The patch `x` lies in and the one it fades into, with their shares.
fn patches(x: f32, cell: f32, fade: f32) -> [(i32, f32); 2] {
    let i = (x / cell).floor();
    let (from, half) = (x - i * cell, fade / 2.0);
    let i = i as i32;
    if from < half {
        let s = smoothstep(-half, half, from);
        [(i, s), (i - 1, 1.0 - s)]
    } else if from > cell - half {
        let s = smoothstep(-half, half, from - cell);
        [(i, 1.0 - s), (i + 1, s)]
    } else {
        [(i, 1.0), (i, 0.0)]
    }
}

impl Quilt<'_> {
    /// The material at `u` metres along and `v` across, mean 1.
    pub fn at(&self, u: f32, v: f32) -> f32 {
        let turns = (PERIOD / self.cell[0]).round().max(1.0);
        let along = PERIOD / turns;
        let (mut sum, mut power) = (0.0, 0.0);
        for (i, a) in patches(u, along, self.fade[0]) {
            for (j, b) in patches(v, self.cell[1], self.fade[1]) {
                let share = a * b;
                if share <= 0.0 {
                    continue;
                }
                let k = (i.rem_euclid(turns as i32) as u32)
                    .wrapping_mul(97)
                    .wrapping_add((j as u32).wrapping_mul(1013))
                    .wrapping_add(self.seed.wrapping_mul(65_537));
                let pic = &self.pics[(noise(k) * self.pics.len() as f32) as usize % self.pics.len()];
                let place = |x: f32, i: i32, cell: f32, fade: f32, k: u32| {
                    let x = x - i as f32 * cell + fade / 2.0 + noise(k) * (self.metres - cell - fade).max(0.0);
                    if noise(k ^ 0xABCD) > 0.5 {
                        self.metres - x
                    } else {
                        x
                    }
                };
                let px = pic.w as f32 / self.metres;
                let x = place(u, i, along, self.fade[0], k ^ 0x11);
                let y = place(v, j, self.cell[1], self.fade[1], k ^ 0x2200);
                sum += share * (pic.sample(x * px, y * px, 0, true) - 1.0);
                power += share * share;
            }
        }
        // Two unlike pictures mixed half and half would look flat: their contrast is kept.
        1.0 + sum / power.sqrt().max(1e-6)
    }
}

/// A thin dark crack: it lowers the surface and takes its brightness.
struct Cracks {
    /// Across the road: metres along, side it starts from, share of the width, seed.
    across: Vec<(f32, f32, f32, u32)>,
}

impl Cracks {
    fn new(class: usize) -> Self {
        let (mut across, mut u, mut k) = (Vec::new(), 2.5, 400 + 100 * class as u32);
        while u < PERIOD - 3.0 {
            let side = if noise(k) > 0.4 { -1.0 } else { 1.0 };
            across.push((u, side, 0.35 + 0.65 * noise(k + 1), k));
            u += 4.5 + 7.5 * noise(k + 2);
            k += 3;
        }
        Self { across }
    }

    /// How deep in a crack this place lies, 0 to 1; `half` is the road's half width.
    fn at(&self, u: f32, m: f32, half: f32) -> f32 {
        let mut deep: f32 = 0.0;
        for &(u0, side, share, seed) in &self.across {
            // Metres from the edge it starts at.
            let v = m * -side + half;
            let run = share * 2.0 * half;
            if (u - u0).abs() > 0.8 || v > run {
                continue;
            }
            let path = u0
                + 0.22 * wander(v * 0.8, 64, seed)
                + 0.07 * wander(v * 3.1, 256, seed + 1)
                + 0.02 * wander(v * 11.0, 1024, seed + 2);
            let wide = 0.011 * smoothstep(run, run * 0.6, v) * (0.75 + 0.25 * wander(v * 2.3, 128, seed + 3));
            deep = deep.max(1.0 - smoothstep(0.35 * wide, wide + 0.006, (u - path).abs()));
        }
        // The joint between the two lanes the paver laid, open in places.
        let joint = 0.12 + 0.03 * wander(u * 0.6, 48, 77) + 0.008 * wander(u * 5.0, 400, 78);
        let open = smoothstep(-0.25, 0.25, wander(u * 0.25, 20, 79));
        deep.max(0.8 * open * (1.0 - smoothstep(0.004, 0.013, (m - joint).abs())))
    }
}

/// The road of one class as the share of the light it keeps, from 0 to 1. `large` brings what
/// changes over metres, `small` the grain. `texels`: how many a metre along, and how many rows
/// for one row of the finest cell.
pub fn road(class: usize, large: &Quilt, small: &Quilt, texels: [usize; 2]) -> Img {
    let half = CLASS[class];
    let (w, h) = (PERIOD as usize * texels[0], ROWS[class] * texels[1]);
    let (dx, dy) = (PERIOD / w as f32, 2.0 * half / h as f32);
    let cracks = Cracks::new(class);
    let mut out = Img::new(w, h, 1);
    let (mut height, mut keeps) = (vec![0.0; w], vec![0.0; w]);
    let weight: f32 = LAMPS.iter().map(|l| l.1).sum();
    for y in 0..h {
        let m = (y as f32 + 0.5) * dy - half;
        let track = (-((m.abs() - 0.85) / 0.30).powi(2)).exp();
        let edge = half - m.abs();
        for x in 0..w {
            let u = (x as f32 + 0.5) * dx;
            let (l, s) = (large.at(u, m + half + 0.6), small.at(u, m + half + 20.0));
            let crack = cracks.at(u, m, half);
            // Tyres polish the grain down in two tracks and leave them a little brighter.
            let grain = (s - 1.0) * (1.0 - 0.55 * track);
            let swell = 0.0016 * wander(u * 0.55 + 0.35 * m, 44, 31) + 0.0008 * wander(u * 1.7 - 0.5 * m, 136, 32);
            let dirt = smoothstep(0.0, 0.30, edge + 0.10 * (l - 1.0));
            let paint = smoothstep(LINE_WIDE / 2.0 + 0.012, LINE_WIDE / 2.0 - 0.012, (edge - LINE_IN).abs())
                * smoothstep(-0.55, 0.15, 0.9 + 1.3 * (l - 1.0) + 0.6 * grain - 0.4)
                * (1.0 - crack);
            let stone = (1.0 + 0.85 * (l - 1.0) + 0.30 * grain + 0.10 * track).max(0.12) * (0.6 + 0.4 * dirt);
            keeps[x] = (stone * (1.0 - paint) + 2.3 * paint) * (1.0 - 0.72 * crack);
            height[x] = swell + 0.0011 * (l - 1.0) + 0.0007 * grain - 0.006 * crack + 0.0004 * paint;
        }
        let mut light = vec![0.12; w];
        for (elevation, share) in LAMPS {
            for (sum, v) in light.iter_mut().zip(rake(&height, dx, elevation)) {
                *sum += 0.88 * share / weight * v;
            }
        }
        for x in 0..w {
            out.set(x, y, 0, keeps[x] * light[x]);
        }
    }
    // The dash counts on the mean between the two lines.
    let (mut sum, mut n) = (0.0f64, 0.0f64);
    for y in h / 4..3 * h / 4 {
        for x in 0..w {
            sum += f64::from(out.get(x, y, 0));
            n += 1.0;
        }
    }
    let mut k = MEAN / (sum / n) as f32;
    for v in &mut out.data {
        *v = (*v * k).clamp(0.0, 1.0);
    }
    // What was clipped is made up for once.
    let clipped: f64 = (h / 4..3 * h / 4)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| f64::from(out.get(x, y, 0)))
        .sum();
    k = MEAN / (clipped / n) as f32;
    for v in &mut out.data {
        *v = (*v * k).min(1.0);
    }
    out
}

/// Averages `kx` by `ky` texels into one.
fn shrink(src: &Img, kx: usize, ky: usize) -> Img {
    let n = 1.0 / (kx * ky) as f32;
    Img::from_fn(src.w / kx, src.h / ky, src.c, |x, y| {
        let mut sum = [0.0; 4];
        for j in 0..ky {
            for i in 0..kx {
                for (ch, s) in sum.iter_mut().enumerate().take(src.c) {
                    *s += src.get(x * kx + i, y * ky + j, ch) * n;
                }
            }
        }
        sum
    })
}

/// A road sheet as a cell of the atlas: see-through black that takes away what the road does.
pub fn road_cell(sheet: &Img, class: usize, along: usize, halvings: usize) -> Img {
    let kx = (sheet.w as f32 / (PERIOD * ALONG[along])).round().max(1.0) as usize;
    let ky = (sheet.h / (ROWS[class] >> halvings)).max(1);
    let keeps = shrink(sheet, kx, ky);
    Img::from_fn(keeps.w, keeps.h, 4, |x, y| [0.0, 0.0, 0.0, 1.0 - keeps.get(x, y, 0)])
}

/// The verge, `density` texels a metre, row 0 at the road: stones in raking light that fade
/// into the night, premultiplied with their cover.
pub fn verge(rubble: &Quilt, density: usize) -> Img {
    let (w, h) = (PERIOD as usize * density, VERGE_WIDE as usize * density);
    let dx = 1.0 / density as f32;
    let mut out = Img::new(w, h, 4);
    let mut height = vec![0.0; w];
    for y in 0..h {
        let v = (y as f32 + 0.5) * dx;
        for (x, z) in height.iter_mut().enumerate() {
            *z = 0.018 * (rubble.at((x as f32 + 0.5) * dx, v) - 1.0);
        }
        let (steep, low) = (rake(&height, dx, 11.0), rake(&height, dx, 6.0));
        let row: Vec<f32> = (0..w)
            .map(|x| (1.0 + 0.5 * height[x] / 0.018).max(0.1) * (0.12 + 0.44 * steep[x] + 0.44 * low[x]))
            .collect();
        // However rough the picture is, the row returns the light it should.
        let level = VERGE_LIT[0] * w as f32 / row.iter().sum::<f32>().max(1e-6);
        let end = smoothstep(VERGE_WIDE, VERGE_WIDE - 1.5, v);
        let fall = (-v / VERGE_LIT[1]).exp() * end;
        let cover = (0.9 * (-v / 1.6).exp()).min(1.0) * end;
        for (x, light) in row.iter().enumerate() {
            let c = (level * light * fall).min(cover);
            for (ch, value) in [c, c, c, cover].into_iter().enumerate() {
                out.set(x, y, ch, value);
            }
        }
    }
    out
}

/// The verge at one of its densities.
pub fn verge_cell(sheet: &Img, level: usize) -> Img {
    let k = (sheet.w as f32 / (PERIOD * VERGE[level])).round().max(1.0) as usize;
    shrink(sheet, k, k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A smooth random picture with mean 1, `n` texels square.
    fn cloth(n: usize, seed: u32) -> Img {
        let r = |k: u32| noise(k.wrapping_mul(31).wrapping_add(seed));
        Img::from_fn(n, n, 1, |x, y| {
            let mut s = 0.0;
            for k in 0..24 {
                let (a, b) = (3.0 + 14.0 * r(3 * k), -8.0 + 16.0 * r(3 * k + 1));
                let t = (a * x as f32 + b * y as f32) / n as f32 + r(3 * k + 2);
                s += (std::f32::consts::TAU * t).cos();
            }
            [1.0 + 0.05 * s, 0.0, 0.0, 1.0]
        })
    }

    fn spread(v: &[f32]) -> f32 {
        let m = v.iter().sum::<f32>() / v.len() as f32;
        (v.iter().map(|q| (q - m) * (q - m)).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn flat_ground_is_lit_evenly() {
        let lit = rake(&[0.0; 64], 0.01, 4.2);
        assert!(lit.iter().all(|v| (v - 1.0).abs() < 1e-5), "{lit:?}");
    }

    #[test]
    fn a_bump_is_bright_towards_the_lamps_and_throws_its_shadow_ahead() {
        // A 1 cm ridge with 10 cm flanks, crest at texel 40; at 4.2 degrees it shades 13.6 cm,
        // the soft end of the shadow from 11 to 17 cm.
        let h: Vec<f32> = (0..160)
            .map(|i| 0.01 * (1.0 - (i as f32 - 40.0).abs() / 10.0).max(0.0))
            .collect();
        let lit = rake(&h, 0.01, 4.2);
        assert!(lit[35] > 2.0, "the flank towards the lamps: {}", lit[35]);
        assert!((44..51).all(|i| lit[i] < 0.05), "the shadow: {:?}", &lit[40..60]);
        assert!((lit[60] - 1.0).abs() < 0.05 && (lit[25] - 1.0).abs() < 0.05);
    }

    #[test]
    fn a_shadow_runs_on_past_the_end_of_the_sheet() {
        let mut h = vec![0.0; 100];
        h[98] = 0.01;
        let lit = rake(&h, 0.01, 4.2);
        assert!((0..8).all(|i| lit[i] < 0.05), "{:?}", &lit[..12]);
    }

    #[test]
    fn a_picture_is_evened_out_but_keeps_its_cracks() {
        // Twice as bright on the right as on the left, with one dark crack.
        let pic = Img::from_fn(256, 256, 3, |x, _| {
            let v = if x == 128 { 0.1 } else { 0.3 + 0.2 * x as f32 / 256.0 };
            [v, v, v, 1.0]
        });
        let even = flatten(&pic, 24, 0.2);
        let mean = |x0: usize| (x0..x0 + 40).map(|x| even.get(x, 100, 0)).sum::<f32>() / 40.0;
        assert!((mean(20) - mean(200)).abs() < 0.05, "{} {}", mean(20), mean(200));
        assert!(even.get(128, 100, 0) < even.get(120, 100, 0) - 0.5);
        assert!((spread(&even.data) - 0.2).abs() < 0.02, "{}", spread(&even.data));
    }

    #[test]
    fn the_quilt_repeats_after_the_period_and_shows_no_joint() {
        let pics = [cloth(128, 1), cloth(128, 2)];
        let q = Quilt {
            pics: &pics,
            metres: 12.0,
            cell: [10.0, 30.0],
            fade: [1.5, 0.0],
            seed: 7,
        };
        assert!((q.at(0.0, 3.0) - q.at(PERIOD, 3.0)).abs() < 1e-3);
        let largest = |f: &dyn Fn(f32) -> f32, n: usize| {
            let row: Vec<f32> = (0..n).map(|i| f(i as f32 * 0.01)).collect();
            row.windows(2).map(|p| (p[1] - p[0]).abs()).fold(0.0, f32::max)
        };
        // The steepest a picture itself gets, over all its rows.
        let own = (0..256)
            .map(|k| largest(&|u| pics[k % 2].sample(u * 128.0 / 12.0, (k / 2) as f32, 0, true), 1200))
            .fold(0.0, f32::max);
        let quilt = largest(&|u| q.at(u, 3.0), 8000);
        assert!(
            quilt < 1.25 * own,
            "largest step in a centimetre: {quilt}, in a picture {own}"
        );
    }

    #[test]
    fn the_quilt_keeps_its_contrast_where_two_pictures_meet() {
        let pics = [cloth(128, 1), cloth(128, 2)];
        let q = Quilt {
            pics: &pics,
            metres: 12.0,
            cell: [10.0, 30.0],
            fade: [1.5, 0.0],
            seed: 7,
        };
        let near = |d: f32| {
            let v: Vec<f32> = (0..8)
                .flat_map(|i| (0..100).map(move |k| (i as f32 * 10.0 + d, k as f32 * 0.1)))
                .map(|(u, v)| q.at(u, v))
                .collect();
            spread(&v)
        };
        let (joint, middle) = (near(0.0), near(5.0));
        assert!((joint / middle - 1.0).abs() < 0.2, "{joint} against {middle}");
    }

    fn sheet(class: usize) -> Img {
        // The dash's finest cells and no finer: the recipe takes four times as many along.
        let (large, small) = ([cloth(256, 3)], [cloth(256, 4)]);
        let large = Quilt {
            pics: &large,
            metres: 12.0,
            cell: [10.0, 30.0],
            fade: [1.5, 0.0],
            seed: 5,
        };
        let small = Quilt {
            pics: &small,
            metres: 5.0,
            cell: [4.0, 4.0],
            fade: [0.6, 0.6],
            seed: 6,
        };
        road(class, &large, &small, [24, 1])
    }

    #[test]
    fn the_road_keeps_the_mean_the_dash_counts_on() {
        for (class, rows) in ROWS.into_iter().enumerate() {
            let s = sheet(class);
            assert_eq!((s.w, s.h), (1920, rows));
            assert!(s.data.iter().all(|v| (0.0..=1.0).contains(v)));
            // Between the edge lines.
            let rows = (s.h / 4)..(3 * s.h / 4);
            let n = rows.len() * s.w;
            let mean = rows
                .flat_map(|y| (0..s.w).map(move |x| (x, y)))
                .map(|(x, y)| s.get(x, y, 0))
                .sum::<f32>()
                / n as f32;
            assert!((mean - MEAN).abs() < 0.02, "class {class}: {mean}");
        }
    }

    #[test]
    fn a_painted_line_runs_along_both_edges_and_the_margin_is_dirty() {
        let s = sheet(1);
        let row = |m: f32| {
            let y = ((m + CLASS[1]) / (2.0 * CLASS[1]) * s.h as f32) as usize;
            (0..s.w).map(|x| s.get(x, y.min(s.h - 1), 0)).sum::<f32>() / s.w as f32
        };
        for side in [-1.0, 1.0] {
            let line = row(side * (CLASS[1] - LINE_IN));
            assert!(line > 1.7 * MEAN, "line {line}");
            let margin = row(side * (CLASS[1] - 0.04));
            assert!((0.55 * MEAN..0.8 * MEAN).contains(&margin), "margin {margin}");
        }
    }

    #[test]
    fn the_road_is_cut_into_every_density_the_dash_asks_for() {
        let s = sheet(0);
        for (a, v) in USED {
            let c = road_cell(&s, 0, a, v);
            assert_eq!((c.w, c.h, c.c), ((PERIOD * ALONG[a]) as usize, ROWS[0] >> v, 4));
            // See-through black: it only takes light away.
            assert!(c
                .data
                .chunks_exact(4)
                .all(|p| p[..3] == [0.0; 3] && (0.0..=1.0).contains(&p[3])));
        }
        let c = road_cell(&s, 0, 3, 2);
        let mean = |i: &Img, ch: usize| i.data.iter().skip(ch).step_by(i.c).sum::<f32>() / (i.w * i.h) as f32;
        assert!((mean(&c, 3) - (1.0 - mean(&s, 0))).abs() < 1e-3);
    }

    #[test]
    fn the_verge_fades_from_the_road_into_the_night() {
        let pics = [cloth(256, 8)];
        let gravel = Quilt {
            pics: &pics,
            metres: 5.0,
            cell: [4.0, 30.0],
            fade: [0.6, 0.0],
            seed: 9,
        };
        let s = verge(&gravel, 24);
        assert_eq!((s.w, s.h, s.c), (1920, 120, 4));
        let mean = |y: usize, ch: usize| (0..s.w).map(|x| s.get(x, y, ch)).sum::<f32>() / s.w as f32;
        // On the board it returns 0.37 of the light beside the road and 1 / e of it every 0.96 m.
        assert!((mean(0, 1) - 0.37).abs() < 0.03, "beside the road: {}", mean(0, 1));
        let fall = mean(12, 1) / mean(36, 1);
        assert!((fall / 2.834 - 1.0).abs() < 0.08, "over a metre: {fall}");
        assert!(mean(4, 3) > 0.7 && mean(118, 3) < 0.01);
        assert!(s.data.chunks_exact(4).all(|p| p[..3].iter().all(|c| *c <= p[3] + 1e-6)));
        let c = verge_cell(&s, 1);
        assert_eq!((c.w, c.h), (480, 30));
    }
}
