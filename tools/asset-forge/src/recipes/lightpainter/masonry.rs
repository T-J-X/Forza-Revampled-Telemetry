//! The skins of the guard stones: each is cut together from strips of a few ComfyUI pictures of
//! rubble masonry, and every cut follows the dark joints between the stones, so no blend and no
//! seam shows. (A picture shows two and a half metres of wall; a guard stone is over eight long.)
use crate::img::{luma, smoothstep, Img};

/// Strips tried for every place, of which the one that fits best is taken.
const TRIES: u32 = 64;

/// A random number from its three keys.
fn dice(seed: u32, step: u32, k: u32) -> u32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ step.wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35);
    x = (x ^ (x >> 16)).wrapping_mul(0x7FEB_352D);
    x = (x ^ (x >> 15)).wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// A strip of a picture: where it starts, and whether it is mirrored along and across.
#[derive(Debug, Clone, Copy)]
struct Strip {
    picture: usize,
    from: usize,
    along: bool,
    across: bool,
}

impl Strip {
    fn at(&self, pictures: &[Img], wide: usize, x: usize, y: usize, ch: usize) -> f32 {
        let p = &pictures[self.picture];
        let x = self.from + if self.along { wide - 1 - x } else { x };
        p.get(x, if self.across { p.h - 1 - y } else { y }, ch)
    }
}

/// A skin `long` texels long and as high as the pictures, which all have one size.
pub fn course(pictures: &[Img], long: usize, seed: u32) -> Img {
    let (w, h, c) = (pictures[0].w, pictures[0].h, pictures[0].c);
    let wide = (w * 9 / 20).max(8);
    let lap = wide / 3;
    let pick = |step: u32, k: u32| {
        let d = dice(seed, step, k);
        Strip {
            picture: (d >> 3) as usize % pictures.len(),
            from: (d >> 8) as usize % (w - wide + 1),
            along: d & 1 == 1,
            across: d & 2 == 2,
        }
    };
    let mut out = Img::new(long, h, c);
    let put = |out: &mut Img, x: usize, y: usize, s: &Strip, sx: usize| {
        if x < long {
            for ch in 0..c {
                out.set(x, y, ch, s.at(pictures, wide, sx, y, ch));
            }
        }
    };
    let first = pick(0, 0);
    for y in 0..h {
        for x in 0..wide {
            put(&mut out, x, y, &first, x);
        }
    }
    let (mut end, mut step) = (wide, 1);
    while end < long {
        let start = end - lap;
        // How badly a strip fits at a texel of the lap.
        let miss = |s: &Strip, x: usize, y: usize| {
            (0..c)
                .map(|ch| (out.get(start + x, y, ch) - s.at(pictures, wide, x, y, ch)).powi(2))
                .sum::<f32>()
        };
        // The best cut through the lap from top to bottom, and what it costs.
        let cut = |s: &Strip| {
            let mut cost = vec![0.0f32; lap * h];
            for y in 0..h {
                for x in 0..lap {
                    let above = if y == 0 {
                        0.0
                    } else {
                        (x.saturating_sub(1)..=(x + 1).min(lap - 1))
                            .map(|q| cost[(y - 1) * lap + q])
                            .fold(f32::MAX, f32::min)
                    };
                    cost[y * lap + x] = above + miss(s, x, y);
                }
            }
            let cheapest = |y: usize, from: usize, to: usize| {
                (from..=to).fold(from, |a, b| if cost[y * lap + b] < cost[y * lap + a] { b } else { a })
            };
            let mut path = vec![0; h];
            path[h - 1] = cheapest(h - 1, 0, lap - 1);
            for y in (0..h - 1).rev() {
                let x = path[y + 1];
                path[y] = cheapest(y, x.saturating_sub(1), (x + 1).min(lap - 1));
            }
            (cost[(h - 1) * lap + path[h - 1]], path)
        };
        let mut best: Option<(f32, Vec<usize>, Strip)> = None;
        for k in 0..TRIES {
            let s = pick(step, k);
            let (cost, path) = cut(&s);
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, path, s));
            }
        }
        if let Some((_, path, s)) = best {
            for (y, from) in path.iter().enumerate() {
                for x in *from..wide {
                    put(&mut out, start + x, y, &s, x);
                }
            }
        }
        end = start + wide;
        step += 1;
    }
    out
}

/// How far each place stands out of the mortar, 0 to 1. The mortar is darker than the stones
/// round it, whatever their own grey; `reach` is about the size of a stone in texels.
pub fn stands(skin: &Img, reach: usize) -> Img {
    let (w, h, last) = (skin.w, skin.h, skin.c - 1);
    let grey: Vec<f32> = (0..w * h)
        .map(|i| {
            let p = |ch: usize| skin.get(i % w, i / w, ch.min(last));
            luma(p(0), p(1), p(2))
        })
        .collect();
    // The brightest grey near a place, eased: a stone is measured against itself.
    let widest = |src: &[f32], along: bool, r: usize| -> Vec<f32> {
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let (at, n) = if along { (x, w) } else { (y, h) };
                (at.saturating_sub(r)..=(at + r).min(n - 1))
                    .map(|q| if along { src[y * w + q] } else { src[q * w + x] })
                    .fold(0.0, f32::max)
            })
            .collect()
    };
    let r = (reach / 3).max(1);
    let near = widest(&widest(&grey, true, r), false, r);
    let mut out = Img::from_fn(w, h, 1, |x, y| {
        let i = y * w + x;
        [smoothstep(0.25, 0.85, grey[i] / near[i].max(1e-4)), 0.0, 0.0, 1.0]
    });
    // The arris of a stone is round.
    let soft = crate::img::box_blur_wrap(&out.data, w, h, (reach / 14).max(1));
    out.data = soft;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random(k: u32) -> f32 {
        let x = k.wrapping_mul(0x9E37_79B9) ^ (k >> 7);
        (x.wrapping_mul(0x85EB_CA6B) >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Courses of blocks, each of its own grey, in dark joints four texels wide.
    fn wall(seed: u32) -> Img {
        let (w, h, course) = (256, 128, 32);
        let mut img = Img::new(w, h, 1);
        for row in 0..h / course {
            let (mut x, mut k) = (0usize, seed + 100 * row as u32);
            while x < w {
                let long = 24 + (40.0 * random(k)) as usize;
                let grey = 0.35 + 0.5 * random(k + 50);
                for y in row * course..(row + 1) * course {
                    for q in x..(x + long).min(w) {
                        let joint = y % course < 4 || q - x < 4;
                        img.set(q, y, 0, if joint { 0.05 } else { grey });
                    }
                }
                (x, k) = (x + long, k + 1);
            }
        }
        img
    }

    #[test]
    fn a_skin_is_cut_from_the_picture_and_never_blended() {
        let picture = Img::from_fn(200, 60, 1, |x, y| [(y * 200 + x) as f32, 0.0, 0.0, 1.0]);
        let skin = course(&[picture], 700, 3);
        assert_eq!((skin.w, skin.h, skin.c), (700, 60, 1));
        for y in 0..60 {
            for x in 0..700 {
                let from = skin.get(x, y, 0);
                assert_eq!(from.fract(), 0.0);
                let row = from as usize / 200;
                assert!(row == y || row == 59 - y, "row {y} shows row {row}");
            }
        }
    }

    #[test]
    fn the_cuts_follow_the_joints() {
        // In the wall two greys never touch: a joint lies between them. In a skin they touch only
        // where a cut runs through a stone.
        let touching = |img: &Img| {
            let mut n = 0;
            for y in 0..img.h {
                for x in 1..img.w {
                    let (a, b) = (img.get(x - 1, y, 0), img.get(x, y, 0));
                    n += usize::from(a > 0.1 && b > 0.1 && (a - b).abs() > 0.02);
                }
            }
            n
        };
        let picture = wall(1);
        assert_eq!(touching(&picture), 0);
        let skin = course(&[picture, wall(2)], 1500, 5);
        let cuts = 1500 / (256 * 3 / 10);
        // A straight cut through random stones touches in about four rows of five.
        assert!(
            touching(&skin) < cuts * 128 / 4,
            "{} of {}",
            touching(&skin),
            cuts * 128
        );
    }

    #[test]
    fn every_stone_gets_a_skin_of_its_own() {
        let pictures = [wall(1), wall(2)];
        let a = course(&pictures, 600, 1);
        assert_eq!(a.data, course(&pictures, 600, 1).data);
        let b = course(&pictures, 600, 2);
        let same = a.data.iter().zip(&b.data).filter(|(p, q)| p == q).count();
        assert!(same < a.data.len() / 2, "{same} of {}", a.data.len());
    }

    #[test]
    fn dark_and_bright_stones_stand_out_of_the_mortar_alike() {
        let grey = |x: usize| match x % 40 {
            0..=5 => 0.04,
            _ if (x / 40).is_multiple_of(2) => 0.22,
            _ => 0.6,
        };
        let skin = Img::from_fn(400, 80, 1, |x, _| [grey(x), 0.0, 0.0, 1.0]);
        let h = stands(&skin, 25);
        for stone in 2..8 {
            let middle = h.get(stone * 40 + 23, 40, 0);
            let joint = h.get(stone * 40 + 2, 40, 0);
            assert!(middle > 0.8, "stone {stone}: {middle}");
            assert!(joint < 0.2, "joint {stone}: {joint}");
        }
    }
}
