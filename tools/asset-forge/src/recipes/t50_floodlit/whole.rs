//! All six lamps in one picture. The dash draws each lamp's light by itself only while the lamps
//! differ in colour, in the short build-up to the shift. For the rest of the time one picture does the
//! work of six, which halves what the dial costs the card.
use super::sculpt::lerp;
use super::LAMPS;
use crate::img::{self, Img};

/// How strong the dash draws each lamp on the wall and on the cap, in the order of [`LAMPS`]
/// (`hardware.rs`, `SEATS`). The face's cells hold their strength already.
const WEIGHTS: [f32; 6] = [0.85, 1.0, 0.5, 0.55, 0.4, 0.45];
/// The full scale of these pictures against one lamp's: together the lamps reach 1.5 on the wall. The
/// dash draws them this many times as strong (`plates.rs`, `WHOLE`).
const FULL: f32 = 1.6;

/// The light of channel `ch` at `(u, v)` px as the card reads it: between the four pixels round it,
/// each turned to light first.
fn light_at(im: &Img, u: f32, v: f32, ch: usize) -> f32 {
    let (x, y) = (u - 0.5, v - 0.5);
    let (left, top) = (x.floor(), y.floor());
    let at = |dx: f32, dy: f32| -> f32 {
        let (i, j) = (left + dx, top + dy);
        if i < 0.0 || j < 0.0 || i >= im.w as f32 || j >= im.h as f32 {
            return 0.0;
        }
        img::srgb_decode(im.get(i as usize, j as usize, ch))
    };
    let row = |dy: f32| lerp(at(0.0, dy), at(1.0, dy), x - left);
    lerp(row(0.0), row(1.0), y - top)
}

/// Light as a pixel of these pictures.
fn pixel(light: [f32; 3]) -> [f32; 4] {
    let [r, g, b] = light.map(|v| img::srgb_encode((v / FULL).min(1.0)));
    [r, g, b, 1.0]
}

/// All six lamps from `one`, the square picture of the lamp at twelve.
pub(super) fn turned(one: &Img) -> Img {
    let half = one.w as f32 * 0.5;
    let seats = LAMPS.map(|lamp| lamp.deg.to_radians().sin_cos());
    Img::from_fn(one.w, one.h, 3, |px, py| {
        let (x, y) = (px as f32 + 0.5 - half, py as f32 + 0.5 - half);
        let mut sum = [0.0; 3];
        for ((s, c), weight) in seats.into_iter().zip(WEIGHTS) {
            let (u, v) = (x * c + y * s + half, y * c - x * s + half);
            for (ch, sum) in sum.iter_mut().enumerate() {
                *sum += weight * light_at(one, u, v, ch);
            }
        }
        pixel(sum)
    })
}

/// All six lamps from their six cells.
pub(super) fn stacked(cells: &[Img]) -> Img {
    let (w, h) = cells.first().map_or((1, 1), |c| (c.w, c.h));
    Img::from_fn(w, h, 3, |x, y| {
        pixel([0, 1, 2].map(|ch| cells.iter().map(|c| img::srgb_decode(c.get(x, y, ch))).sum()))
    })
}

#[cfg(test)]
mod tests {
    use super::super::{deep, grade, WALL_CELL};
    use super::*;

    #[test]
    fn six_passes_and_one_picture_give_the_same_wall() {
        let one = grade::wall(WALL_CELL, deep);
        let all = turned(&one);
        let half = WALL_CELL as f32 * 0.5;
        for (deg, r) in [
            (20.0_f32, 212.0),
            (62.0, 220.0),
            (140.0, 226.0),
            (255.0, 218.0),
            (326.0, 227.0),
        ] {
            // The middle of the pixel there.
            let [x, y] = [deg.to_radians().sin() * r, -deg.to_radians().cos() * r].map(|v| v.floor() + 0.5);
            for ch in 0..3 {
                let six: f32 = LAMPS
                    .iter()
                    .zip(WEIGHTS)
                    .map(|(lamp, weight)| {
                        let (s, c) = lamp.deg.to_radians().sin_cos();
                        weight * light_at(&one, x * c + y * s + half, y * c - x * s + half, ch)
                    })
                    .sum();
                let got = FULL * img::srgb_decode(all.get((x + half) as usize, (y + half) as usize, ch));
                assert!((six - got).abs() < 1e-3, "{deg} degrees, channel {ch}: {six} and {got}");
                assert!(six < FULL, "{deg} degrees: {six} is over the full scale");
            }
        }
    }

    #[test]
    fn six_cells_add_up() {
        let cell = |v: f32| Img::from_fn(4, 4, 3, |_, _| [img::srgb_encode(v); 4]);
        let cells: Vec<Img> = [0.1, 0.02, 0.3, 0.05, 0.2, 0.13].into_iter().map(cell).collect();
        let sum = FULL * img::srgb_decode(stacked(&cells).get(2, 1, 0));
        assert!((sum - 0.8).abs() < 1e-3, "{sum}");
    }
}
