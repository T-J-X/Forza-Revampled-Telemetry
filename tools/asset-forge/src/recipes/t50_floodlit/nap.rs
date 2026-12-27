//! The suede's start picture: a flat, repeating piece of brushed suede, computed. From words alone SDXL
//! draws draped cloth with folds (look test 4), so it only restyles this one, and every stroke stays
//! where it is put here. The strokes carry the contrast of the car's own dash at every size, measured on
//! photo 02.
use crate::img::{self, Img};
use crate::prebuild::fx::noise3;
use std::iter::successors;

/// The strokes, coarse to fine: how many lie in one repeat along the brush and across it, and their
/// contrast.
const STROKES: [(i32, i32, f32); 5] = [
    (4, 16, 1.35),
    (9, 38, 1.25),
    (21, 86, 1.0),
    (50, 190, 0.72),
    (130, 405, 0.68),
];
/// The fibres between them, alike in every direction.
const FIBRES: (i32, f32) = (560, 0.64);
/// The picture's seed.
pub const SEED: u32 = 50_140;
/// How far (in contrast) the lightest and darkest strokes go.
const REACH: f32 = 1.1;

/// How the pile lies at `(u, v)`, in repeats: above zero it stands towards the light. The brush ran
/// from the upper left to the lower right.
fn pile(u: f32, v: f32) -> f32 {
    let bend = |cells: i32, seed: u32| {
        let k = cells as f32;
        noise3(u * k, v * k, 0.0, [cells, cells, 1], SEED + seed)
    };
    let along = u + v + 0.020 * bend(5, 900);
    let across = u - v + 0.030 * bend(7, 901);
    let seeds = successors(Some(SEED), |s| Some(s + 101));
    let strokes: f32 = STROKES
        .iter()
        .zip(seeds)
        .map(|(&(a, b, k), seed)| k * noise3(along * a as f32, across * b as f32, 0.0, [a, b, 1], seed))
        .sum();
    strokes + FIBRES.1 * bend(FIBRES.0, 77)
}

/// The start picture, `side` px square, in dark grey.
pub fn start(side: usize) -> Img {
    let step = 1.0 / side as f32;
    let lie: Vec<f32> = (0..side * side)
        .map(|i| pile(((i % side) as f32 + 0.5) * step, ((i / side) as f32 + 0.5) * step))
        .collect();
    let mean = lie.iter().sum::<f32>() / lie.len().max(1) as f32;
    Img::from_fn(side, side, 3, |x, y| {
        let k = REACH * ((lie[y * side + x] - mean) / REACH).tanh();
        let v = img::srgb_encode(0.16 * k.exp());
        [v, v, v, 1.0]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strokes_go_on_across_every_edge() {
        for k in 0..64_u8 {
            let (t, s) = (f32::from(k) / 64.0 + 0.003, f32::from(k) / 37.0);
            assert!((pile(1.0, t) - pile(0.0, t)).abs() < 0.02, "left and right at {t}");
            assert!(
                (pile(s.fract(), 1.0) - pile(s.fract(), 0.0)).abs() < 0.02,
                "top and bottom at {s}"
            );
        }
    }

    #[test]
    fn it_has_the_contrast_of_the_cars_suede() {
        let im = start(256);
        let mut light: Vec<f32> = im.data.iter().step_by(3).map(|&v| img::srgb_decode(v)).collect();
        light.sort_by(f32::total_cmp);
        let at = |share: f32| light[(share * (light.len() - 1) as f32) as usize];
        let mid = at(0.5);
        assert!((0.40..0.65).contains(&(at(0.05) / mid)), "{}", at(0.05) / mid);
        assert!((1.6..2.3).contains(&(at(0.95) / mid)), "{}", at(0.95) / mid);
    }
}
