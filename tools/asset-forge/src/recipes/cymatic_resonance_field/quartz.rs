//! What a grain's faces look like: every grain of the settled sand takes one grain of ComfyUI's
//! sand macro, turned its own way. The recipe says where a grain lies and which lamps reach it
//! (`sand.rs`), the macro how broken quartz catches them. Each grain picks its own, so nothing
//! repeats as a tile would.
use crate::img::{srgb_decode, Img};
use std::f32::consts::TAU;

/// A grain's radius in the macro (px); its grains lie 12.8 px apart.
const REACH: f32 = 5.5;
/// How far each way (px) the macro's own light is evened out: its top half is 7 % brighter.
const WIDE: usize = 64;
/// How far each way (px) a grain's facets are smoothed, so that its middle is its lightest spot.
const CLOSE: usize = 2;
/// The macro lies in even light, which leaves its grains 1.34 to 1 apart from the lightest
/// twentieth to the darkest; this power gives them the 1.5 to 1 of quartz under lamps.
const CONTRAST: f32 = 1.4;

/// The grains of a sand macro.
pub struct Quartz {
    side: usize,
    /// The tone of each px; 1 is the mean of a grain.
    tone: Vec<f32>,
    /// The middle of each grain.
    middles: Vec<[f32; 2]>,
}

/// One grain of the macro, turned.
pub struct Face<'a> {
    quartz: &'a Quartz,
    middle: [f32; 2],
    turn: (f32, f32),
}

impl Quartz {
    /// Reads a square picture of sand, filling its frame; None when it is not one.
    pub fn read(im: &Img) -> Option<Self> {
        let side = im.w;
        if side != im.h || side <= 2 * WIDE || im.c == 0 {
            return None;
        }
        let light = |i: usize| {
            let of = |c: usize| srgb_decode(im.get(i % side, i / side, c.min(im.c - 1)));
            0.2126 * of(0) + 0.7152 * of(1) + 0.0722 * of(2)
        };
        let light: Vec<f32> = (0..side * side).map(light).collect();
        let wide = twice(&light, side, WIDE);
        let mut tone: Vec<f32> = light.iter().zip(&wide).map(|(l, w)| l / w.max(1e-3)).collect();
        let close = twice(&tone, side, CLOSE);
        let middles: Vec<[f32; 2]> = (0..side * side)
            .filter(|&i| lightest(&close, side, i))
            .map(|i| [(i % side) as f32 + 0.5, (i / side) as f32 + 0.5])
            .collect();
        if middles.len() < 100 {
            return None;
        }
        for t in &mut tone {
            *t = t.powf(CONTRAST);
        }
        let mut quartz = Self { side, tone, middles };
        let mean = quartz.mean();
        for t in &mut quartz.tone {
            *t /= mean;
        }
        Some(quartz)
    }

    /// The grain for two numbers from 0 to 1: which one, and how far it is turned.
    pub fn grain(&self, pick: f32, turn: f32) -> Face<'_> {
        let i = (pick * self.middles.len() as f32) as usize;
        Face {
            quartz: self,
            middle: self.middles[i.min(self.middles.len() - 1)],
            turn: (turn * TAU).sin_cos(),
        }
    }

    /// The mean tone of all grains, over the whole of each.
    fn mean(&self) -> f32 {
        let steps = (-4..=4).map(|i| i as f32 / 4.5);
        let spots: Vec<[f32; 2]> = steps
            .clone()
            .flat_map(|y| steps.clone().map(move |x| [x, y]))
            .filter(|[x, y]| x * x + y * y <= 1.0)
            .collect();
        let all = self.middles.len();
        let sum: f64 = (0..all)
            .map(|i| self.grain((i as f32 + 0.5) / all as f32, 0.0))
            .map(|f| f64::from(spots.iter().map(|&[x, y]| f.at(x, y)).sum::<f32>()))
            .sum();
        (sum / (spots.len() * all) as f64) as f32
    }
}

impl Face<'_> {
    /// The tone at (dx, dy) of the grain's radius.
    pub fn at(&self, dx: f32, dy: f32) -> f32 {
        let (sin, cos) = self.turn;
        let side = self.quartz.side;
        let on = |middle: f32, off: f32| (middle + REACH * off).floor().rem_euclid(side as f32) as usize;
        let x = on(self.middle[0], dx * cos - dy * sin);
        let y = on(self.middle[1], dx * sin + dy * cos);
        self.quartz.tone[y.min(side - 1) * side + x.min(side - 1)]
    }
}

/// Each px as the mean of its square, `reach` px each way round it, twice over; the picture wraps.
fn twice(from: &[f32], side: usize, reach: usize) -> Vec<f32> {
    let along = |from: &[f32], step: usize, line: usize| -> Vec<f32> {
        let mut to = vec![0.0; from.len()];
        for l in 0..side {
            let at = |i: usize| l * line + i % side * step;
            // In f64, or the running sum drifts over a line.
            let mut sum: f64 = (0..=2 * reach).map(|i| f64::from(from[at(i + side - reach)])).sum();
            for i in 0..side {
                to[at(i)] = (sum / (2 * reach + 1) as f64) as f32;
                sum += f64::from(from[at(i + reach + 1)]) - f64::from(from[at(i + side - reach)]);
            }
        }
        to
    };
    let square = |from: &[f32]| along(&along(from, 1, side), side, 1);
    square(&square(from))
}

/// Whether no neighbour of px `i` is lighter; the picture wraps.
fn lightest(of: &[f32], side: usize, i: usize) -> bool {
    let (x, y) = (i % side, i / side);
    let round = [side - 1, 0, 1];
    let around = |dx: usize, dy: usize| of[(y + dy) % side * side + (x + dx) % side];
    round
        .iter()
        .all(|&dy| round.iter().all(|&dx| (dx, dy) == (0, 0) || around(dx, dy) < of[i]))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A stand-in for the macro, which is not in git: domes 12 px apart, two tones in turn, under
    /// a light that comes and goes from top to bottom.
    pub fn stand_in() -> Img {
        Img::from_fn(384, 384, 3, |x, y| {
            let (gx, gy) = (x / 12, y / 12);
            let [dx, dy] = [x, y].map(|v| (v % 12) as f32 - 5.0);
            let dome = (1.0 - (dx * dx + dy * dy) / 90.0).max(0.5);
            let own = if (gx + gy) % 2 == 0 { 0.42 } else { 0.36 };
            let v = crate::img::srgb_encode(own * dome * (1.0 + 0.1 * (TAU * y as f32 / 384.0).cos()));
            [v, v, v, 1.0]
        })
    }

    #[test]
    fn a_macro_gives_whole_grains_of_even_light() {
        let q = Quartz::read(&stand_in()).unwrap();
        assert_eq!(q.middles.len(), 32 * 32);
        assert!((q.mean() - 1.0).abs() < 1e-3, "{}", q.mean());
        let mut tones: Vec<f32> = (0..1024)
            .map(|i| q.grain((i as f32 + 0.5) / 1024.0, 0.3).at(0.0, 0.0))
            .collect();
        tones.sort_by(f32::total_cmp);
        // The macro's own light is gone: grains of one tone are alike all over it.
        let (dark, light) = tones.split_at(512);
        for own in [dark, light] {
            assert!(own[511] / own[0] < 1.12, "{} {}", own[0], own[511]);
        }
        let apart = light[256] / dark[256];
        assert!((1.2..1.3).contains(&apart), "{apart}");
        // A grain's rim is darker than its middle, whichever way it is turned.
        for turn in [0.0, 0.2, 0.7] {
            let f = q.grain(0.4, turn);
            assert!(f.at(0.9, 0.0) < 0.8 * f.at(0.0, 0.0));
        }
    }

    #[test]
    fn a_picture_without_grains_is_refused() {
        let grey = Img::from_fn(384, 384, 3, |_, _| [0.5, 0.5, 0.5, 1.0]);
        assert!(Quartz::read(&grey).is_none());
        assert!(Quartz::read(&Img::from_fn(384, 200, 3, |_, _| [0.5; 4])).is_none());
    }
}
