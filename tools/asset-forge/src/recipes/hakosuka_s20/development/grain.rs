//! The grain of the hoods' vinyl: a height map that repeats, worked out instead of photographed or
//! painted, so that a pebble has the size it has on the car (`ref_21`: about 3 px at the dash's size).
//!
//! Soft cushions of uneven size between creases that open and close: some run on for a few pebbles, some
//! fade out, as on a pressed PVC skin.
use crate::img::{smoothstep, Img};
use crate::procedural::{fbm, Rng};

/// Local px that one tile covers.
pub const TILE: f32 = 384.0;
/// Pebbles along one side of the tile.
const CELLS: usize = 120;

/// The grain, `size` px square: 1 on top of a cushion, 0 at the bottom of the deepest crease.
pub fn vinyl(size: usize, seed: u64) -> Img {
    let mut rng = Rng::new(seed);
    let points: Vec<[f32; 2]> = (0..CELLS * CELLS)
        .map(|_| [rng.between([0.08, 0.92]), rng.between([0.08, 0.92])])
        .collect();
    let point = |i: i64, j: i64| {
        let n = CELLS as i64;
        let [px, py] = points[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize];
        [i as f32 + px, j as f32 + py]
    };
    Img::from_fn(size, size, 1, |x, y| {
        let (u, v) = ((x as f32 + 0.5) / size as f32, (y as f32 + 0.5) / size as f32);
        // The skin is stretched a little here and there, so no row of cells shows.
        let bend = |k: u64| 0.55 * fbm(u, v, 30, 2, 0.5, seed.wrapping_add(k));
        let (cx, cy) = (u * CELLS as f32 + bend(11), v * CELLS as f32 + bend(23));
        let (i0, j0) = (cx.floor() as i64, cy.floor() as i64);
        let (mut near, mut next) = (f32::MAX, f32::MAX);
        for j in j0 - 1..=j0 + 1 {
            for i in i0 - 1..=i0 + 1 {
                let [px, py] = point(i, j);
                let d = (px - cx).hypot(py - cy);
                if d < near {
                    (near, next) = (d, near);
                } else {
                    next = next.min(d);
                }
            }
        }
        let cushion = smoothstep(0.0, 0.62, next - near);
        // How deep the crease is here.
        let deep = 0.30 + 0.70 * smoothstep(-0.25, 0.30, fbm(u, v, 44, 2, 0.5, seed.wrapping_add(37)));
        let swell = 0.10 * fbm(u, v, 60, 2, 0.5, seed.wrapping_add(51));
        let h = (1.0 - deep * (1.0 - cushion) + swell - 0.05).clamp(0.0, 1.0);
        [h; 4]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::tile::{vet, Wrap};

    #[test]
    fn the_vinyl_repeats_without_a_seam_and_has_no_even_patches() {
        let g = vinyl(1024, 4812);
        assert_eq!(vet(&g, Wrap::Tile).faults(), Vec::<String>::new());
        let mean = g.data.iter().sum::<f32>() / g.data.len() as f32;
        let deep = g.data.iter().filter(|v| **v < 0.35).count() as f32 / g.data.len() as f32;
        assert!((0.55..0.90).contains(&mean), "{mean}");
        assert!((0.01..0.25).contains(&deep), "{deep}");
    }
}
