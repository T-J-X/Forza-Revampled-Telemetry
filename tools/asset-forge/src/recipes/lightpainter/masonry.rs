//! The guard stones' masonry: split stones set in deep mortar, each with a lean and a break of its
//! own. ComfyUI's boulders were too round for it: on the benchmark photo every stone turns one
//! bright and one dark side to the lamps, and these sizes and slopes give the photo's own grain
//! (contrast 0.41, light and dark a stone apart, `lookdev/rubble` on the dash's drive folder).
use crate::img::{smoothstep, Img};

/// How far the stones stand out of the mortar's bed at most (m).
pub const DEEP: f32 = 0.10;
/// Metres from one stone to the next, along the wall and up.
const PITCH: [f32; 2] = [0.38, 0.25];
/// The mortar on each side of a joint (m).
const JOINT: f32 = 0.03;
/// Metres of stone one picture of its grain covers.
const GRAIN: f32 = 1.2;

/// A random number from its three keys.
fn dice(seed: u32, step: u32, k: u32) -> u32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ step.wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35);
    x = (x ^ (x >> 16)).wrapping_mul(0x7FEB_352D);
    x = (x ^ (x >> 15)).wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// The same as a share, 0 to 1.
fn share(seed: u32, step: u32, k: u32) -> f32 {
    (dice(seed, step, k) >> 8) as f32 / (1u32 << 24) as f32
}

/// Soft lumps `size` metres wide, about -1 to 1.
fn lumps(seed: u32, x: f32, y: f32, size: f32) -> f32 {
    let (x, y) = (x / size + 64.0, y / size + 64.0);
    let (i, j) = (x.floor(), y.floor());
    let (a, b) = (smoothstep(0.0, 1.0, x - i), smoothstep(0.0, 1.0, y - j));
    let at = |di: u32, dj: u32| 2.0 * share(seed, i as u32 + di, j as u32 + dj) - 1.0;
    let row = |dj: u32| at(0, dj) + (at(1, dj) - at(0, dj)) * a;
    row(0) + (row(1) - row(0)) * b
}

/// One stone of the wall.
struct Stone {
    at: [f32; 2],
    /// Stretch along the wall, and size.
    long: f32,
    big: f32,
    /// Height of its middle over the bed, and how its face leans.
    high: f32,
    lean: [f32; 2],
    /// The plane it broke along: the way it falls, how steeply, and how far from the middle.
    falls: [f32; 2],
    steep: f32,
    off: f32,
    grey: f32,
    /// Where it was cut out of the picture of the grain.
    from: [usize; 2],
}

impl Stone {
    fn new(seed: u32, i: usize, j: usize) -> Self {
        let r = |k: u32| share(seed ^ 0x51, (j * 4096 + i) as u32, k);
        // About a normal spread: three dice.
        let bell = |k: u32| (r(k) + r(k + 1) + r(k + 2) - 1.5) * 2.0;
        let turn = std::f32::consts::TAU * r(0);
        Self {
            at: [
                (i as f32 - 0.5 + 0.5 * (j % 2) as f32 + 0.7 * (r(1) - 0.5)) * PITCH[0],
                (j as f32 - 0.5 + 0.7 * (r(2) - 0.5)) * PITCH[1],
            ],
            long: 0.8 + 0.45 * r(3),
            big: 0.75 + 0.55 * r(4),
            high: 0.05 + 0.04 * r(5),
            lean: [0.30 * bell(6), 0.30 * bell(9)],
            falls: [turn.cos(), turn.sin()],
            steep: 0.6 + 0.18 * bell(12),
            off: 0.35 * PITCH[0] * r(15),
            grey: 0.95 + 0.11 * (r(16) - 0.5),
            from: [(r(17) * 4096.0) as usize, (r(18) * 4096.0) as usize],
        }
    }

    /// How far a place is from this stone, in stones.
    fn away(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = ((x - self.at[0]) / PITCH[0], (y - self.at[1]) / PITCH[1]);
        (dx * self.long).hypot(dy / self.long) / self.big
    }

    /// The height of its face over the bed (m).
    fn face(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.at[0], y - self.at[1]);
        let face = self.high + self.lean[0] * dx + self.lean[1] * dy;
        let broken = self.high + (self.off - self.falls[0] * dx - self.falls[1] * dy) * self.steep;
        face.min(broken).clamp(0.022, DEEP)
    }
}

/// A wall at `grid` places, `step` metres apart: how far each one stands over the mortar's bed
/// (m), and how bright it is (mean 1). `grain` is a picture of rough stone, mean 1; every stone is
/// cut from a place of its own, so nothing repeats beside itself.
pub fn wall(grain: &Img, grid: [usize; 2], step: f32, seed: u32) -> (Img, Img) {
    let [w, h] = grid;
    let [across, up] = [0, 1].map(|k| (grid[k] as f32 * step / PITCH[k]) as usize + 3);
    let stones: Vec<Stone> = (0..across * up)
        .map(|k| Stone::new(seed, k % across, k / across))
        .collect();
    let fine = grain.w as f32 / GRAIN * step;
    let (mut heights, mut greys) = (Img::new(w, h, 1), Img::new(w, h, 1));
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f32 * step, y as f32 * step);
            // Broken edges are never straight.
            let qx = px + 0.025 * lumps(seed ^ 1, px, py, 0.10);
            let qy = py + 0.025 * lumps(seed ^ 2, px, py, 0.10);
            // The nearest stone and the next one, among the ones around.
            let (i, j) = ((qx / PITCH[0]) as usize, (qy / PITCH[1]) as usize);
            let (mut near, mut next, mut own) = (f32::MAX, f32::MAX, 0);
            for b in j.saturating_sub(2)..(j + 5).min(up) {
                for a in i.saturating_sub(2)..(i + 5).min(across) {
                    let d = stones[b * across + a].away(qx, qy);
                    if d < near {
                        (next, near, own) = (near, d, b * across + a);
                    } else if d < next {
                        next = d;
                    }
                }
            }
            let s = &stones[own];
            let edge = 0.5 * (next - near) * PITCH[1];
            let rim = smoothstep(0.0, JOINT, edge);
            let round = 1.0 - 0.45 * (1.0 - edge / (2.2 * JOINT)).clamp(0.0, 1.0).powi(2);
            let rough = 0.003 * lumps(seed ^ 3, px, py, 0.045) + 0.0015 * lumps(seed ^ 4, px, py, 0.02);
            heights.set(x, y, 0, (s.face(px, py) * round * rim + rough).clamp(0.0, DEEP));
            let speck = |k: usize, at: usize, n: usize| (s.from[k] + (at as f32 * fine) as usize) % n;
            let speck = grain.get(speck(0, x, grain.w), speck(1, y, grain.h), 0);
            let mortar = 0.55 + 0.45 * (edge / JOINT).clamp(0.0, 1.0);
            greys.set(x, y, 0, s.grey * (0.75 + 0.25 * speck) * mortar);
        }
    }
    let mean = greys.data.iter().sum::<f32>() / greys.data.len().max(1) as f32;
    greys.data.iter_mut().for_each(|v| *v /= mean.max(1e-6));
    (heights, greys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(seed: u32) -> (Img, Img) {
        let grain = Img::from_fn(64, 64, 1, |x, y| {
            [0.8 + 0.4 * share(9, x as u32, y as u32), 0.0, 0.0, 1.0]
        });
        wall(&grain, [600, 120], 0.01, seed)
    }

    /// The mean and the spread of a picture.
    fn spread(img: &Img) -> (f32, f32) {
        let n = img.data.len() as f32;
        let mean = img.data.iter().sum::<f32>() / n;
        let v = img.data.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n;
        (mean, v.sqrt())
    }

    #[test]
    fn stones_stand_deep_in_the_mortar() {
        let (heights, greys) = made(1);
        assert_eq!((heights.w, heights.h, greys.w, greys.h), (600, 120, 600, 120));
        assert!(heights.data.iter().all(|h| (0.0..=DEEP).contains(h)));
        let bed = heights.data.iter().filter(|h| **h < 0.01).count() as f32 / heights.data.len() as f32;
        assert!((0.03..0.25).contains(&bed), "{bed} of the wall is mortar");
        let (mean, _) = spread(&heights);
        assert!((0.035..0.075).contains(&mean), "{mean}");
    }

    #[test]
    fn light_and_dark_lie_as_far_apart_as_in_the_photo() {
        // The photo's grain turns round 0.18 m along the wall: that is half a stone.
        let (heights, _) = made(2);
        // The low sun shows the slope along the wall.
        let slope = |x: usize, y: usize| heights.get(x + 2, y, 0) - heights.get(x, y, 0);
        let alike = |far: usize| {
            let (mut a, mut b) = (0.0, 0.0);
            for y in 0..heights.h {
                for x in 0..heights.w - far - 2 {
                    a += slope(x, y) * slope(x + far, y);
                    b += slope(x, y).powi(2);
                }
            }
            a / b
        };
        let least = (4..40).min_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap_or(0);
        assert!((8..=24).contains(&least), "turns round after {least} cm");
        assert!(alike(least) < -0.05, "{}", alike(least));
    }

    #[test]
    fn stones_turn_their_sides_to_the_lamps() {
        // Away from the joints a stone's face leans: a flat boulder would shine evenly.
        let (heights, _) = made(3);
        let (mut steep, mut n) = (0, 0);
        for y in 2..heights.h - 2 {
            for x in 2..heights.w - 2 {
                if heights.get(x, y, 0) > 0.03 {
                    n += 1;
                    let rise = (heights.get(x + 2, y, 0) - heights.get(x - 2, y, 0)) / 0.04;
                    steep += usize::from(rise.abs() > 0.15);
                }
            }
        }
        assert!(steep * 2 > n, "{steep} of {n}");
    }

    #[test]
    fn no_part_of_a_wall_is_the_mirror_image_of_the_part_beside_it() {
        let (heights, greys) = made(4);
        for img in [&heights, &greys] {
            let (_, dev) = spread(img);
            let reach = 30;
            for axis in (reach..img.w - reach).step_by(3) {
                let mut off = 0.0;
                for y in 0..img.h {
                    for k in 1..reach {
                        off += (img.get(axis - k, y, 0) - img.get(axis + k, y, 0)).powi(2);
                    }
                }
                let off = (off / (img.h * (reach - 1)) as f32).sqrt();
                assert!(off > 0.6 * dev, "mirrored at {axis}: {off} of {dev}");
            }
        }
    }

    #[test]
    fn every_wall_is_its_own_and_comes_out_the_same_again() {
        let (a, b, c) = (made(5), made(5), made(6));
        assert!(a.0.data == b.0.data && a.1.data == b.1.data);
        let same = a.0.data.iter().zip(&c.0.data).filter(|(p, q)| p == q).count();
        assert!(same * 4 < a.0.data.len(), "{same}");
        let (mean, dev) = spread(&a.1);
        assert!((mean - 1.0).abs() < 1e-3 && (0.04..0.25).contains(&dev), "{mean} {dev}");
    }
}
