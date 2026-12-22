//! The sand as the recipe settled it (`tools/asset-forge/src/recipes/cymatic_resonance_field/
//! sand.rs`): one sheet of pictures for each view, a picture for every figure and angle, and the
//! places of the grains that fly at a gear change (`grains.bin`). Every grain lies where the
//! plate's own mode leaves it; the cluster loads the result and computes nothing, so each time
//! it is built it shows the same pictures.
use super::plate::MODES;
use fh6_kit::{vec2, Rect, Vec2};

/// The limiter's figure, (2,2): it comes after the modes the rpm tunes, and no rpm reaches it.
pub const LIMITER: usize = MODES.len();
/// Its micro-label.
const LIMITER_LABEL: &str = "MODE (2,2)";
/// Figures in the files.
const FIGURES: usize = MODES.len() + 1;
/// Grains of each figure that fly.
pub const POOL: usize = 2_400;

/// The micro-label of figure `k`.
pub fn label(k: usize) -> &'static str {
    MODES.get(k).map_or(LIMITER_LABEL, |md| md.label)
}

/// The angle a figure lies at: one of the recipe's three, and to which side. The pictures lean to
/// the right; the other side is their mirror image, which is the same figure leaning the other way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lean {
    step: usize,
    left: bool,
}

/// The recipe's angles (degrees from rest) and the pictures side by side on a sheet.
const LEANS: [f32; 3] = [0.0, 10.0, 20.0];
const COLUMNS: usize = 3;
const ROWS: usize = (LEANS.len() * (FIGURES - 2) + 2).div_ceil(COLUMNS);

impl Lean {
    /// The angle nearest to `degrees`.
    #[must_use]
    pub fn nearest(degrees: f32) -> Self {
        let step = LEANS.iter().rposition(|&a| degrees.abs() >= a - 5.0).unwrap_or(0);
        Self {
            step,
            left: step > 0 && degrees < 0.0,
        }
    }

    /// 1 for a lean to the right, -1 for its mirror image.
    #[must_use]
    pub fn side(self) -> f32 {
        if self.left {
            -1.0
        } else {
            1.0
        }
    }

    /// Where a spot of the figure at rest lies at this lean (unit disc, y towards the driver).
    #[must_use]
    pub fn place(self, p: [f32; 2]) -> Vec2 {
        let (sin, cos) = LEANS[self.step].to_radians().sin_cos();
        vec2((p[0] * cos - p[1] * sin) * self.side(), p[0] * sin + p[1] * cos)
    }
}

/// The part of a sheet that holds figure `k` at `lean`, in 0..1 texture coordinates. A figure of
/// rings alone has one picture, for it looks the same at every angle.
#[must_use]
pub fn uv(k: usize, lean: Lean) -> Rect {
    let rings = |k: usize| MODES.get(k).is_some_and(|md| md.m == 0);
    let first: usize = (0..k.min(LIMITER))
        .map(|i| if rings(i) { 1 } else { LEANS.len() })
        .sum();
    let cell = first + if rings(k) { 0 } else { lean.step };
    let size = vec2(1.0 / COLUMNS as f32, 1.0 / ROWS as f32);
    let min = vec2((cell % COLUMNS) as f32 * size.x, (cell / COLUMNS) as f32 * size.y);
    Rect { min, max: min + size }
}

/// The size of one picture at 1:1 for a plate of radius `r` tilted to `tilt_cos`: the plate and
/// 4 px round it, centred on it.
#[must_use]
pub fn picture_size(r: f32, tilt_cos: f32) -> Vec2 {
    vec2(2.0 * (r + 4.0).ceil(), 2.0 * (r * tilt_cos + 4.0).ceil())
}

/// The flying grains of every figure, on the unit disc.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grains(Vec<[f32; 2]>);

impl Grains {
    /// Reads the recipe's file: `CRF1`, the figures and the grains of each (u16), then x and y of
    /// every grain (i16, 32767 being the plate's radius), all little-endian. `None` when it is
    /// not that file.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let (head, body) = bytes.split_at_checked(8)?;
        let count = |i: usize| usize::from(u16::from_le_bytes([head[i], head[i + 1]]));
        if !head.starts_with(b"CRF1") || (count(4), count(6)) != (FIGURES, POOL) || body.len() != FIGURES * POOL * 4 {
            return None;
        }
        let at = |b: &[u8]| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_767.0;
        Some(Self(body.chunks_exact(4).map(|b| [at(&b[..2]), at(&b[2..])]).collect()))
    }

    /// The grains of figure `k`; grain i of one figure lies near grain i of any other.
    #[must_use]
    pub fn of(&self, k: usize) -> &[[f32; 2]] {
        self.0.get(k * POOL..(k + 1) * POOL).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file in the repository.
    fn grains() -> Grains {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/clusters/cymatic_resonance_field/grains.bin"
        );
        Grains::read(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn the_grains_lie_where_the_plate_stands_still() {
        let grains = grains();
        for (k, md) in MODES.iter().enumerate() {
            let peak = (0..=100)
                .map(|i| md.radial(f64::from(i) / 100.0).abs())
                .fold(0.0, f64::max);
            let mut w: Vec<f64> = grains
                .of(k)
                .iter()
                .map(|p| md.w(f64::from(p[0]), f64::from(p[1])).abs() / peak)
                .collect();
            assert_eq!(w.len(), POOL);
            w.sort_by(f64::total_cmp);
            // Where a grain rests the plate beats less than gravity: 0.12 of its peak at most.
            assert!(w[POOL - 1] < 0.12, "{}: {}", md.label, w[POOL - 1]);
        }
        assert_eq!(grains.of(LIMITER).len(), POOL);
        assert!(grains.of(LIMITER + 1).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_recipes_is_no_sand() {
        assert_eq!(Grains::read(b""), None);
        assert_eq!(Grains::read(b"CRF1\x0a\x00\x58\x02 too short"), None);
        assert_eq!(Grains::read(&[0; 8 + FIGURES * POOL * 4]), None);
    }

    #[test]
    fn a_figure_leans_to_the_nearest_picture_and_mirrors_for_the_left() {
        for (degrees, step, side) in [
            (0.0, 0, 1.0),
            (-4.9, 0, 1.0),
            (5.0, 1, 1.0),
            (-14.0, 1, -1.0),
            (16.0, 2, 1.0),
            (-20.0, 2, -1.0),
            (f32::NAN, 0, 1.0),
        ] {
            let lean = Lean::nearest(degrees);
            assert_eq!((lean.step, lean.side()), (step, side), "{degrees}");
        }
        // The grains of a figure leaning left still lie on its lines, turned the other way.
        let md = MODES[2];
        let left = Lean::nearest(-20.0);
        for p in grains().of(2) {
            let q = left.place(*p);
            let (sin, cos) = 20.0_f32.to_radians().sin_cos();
            let back = [q.x * cos - q.y * sin, q.x * sin + q.y * cos].map(f64::from);
            assert!(md.w(back[0], back[1]).abs() < 0.05, "{p:?}");
        }
    }

    #[test]
    fn every_picture_has_its_own_place_on_the_sheet() {
        let mut seen: Vec<Rect> = Vec::new();
        for k in 0..FIGURES {
            for degrees in [0.0, 10.0, 20.0] {
                let part = uv(k, Lean::nearest(degrees));
                assert!(part.max.x <= 1.0 + 1e-6 && part.max.y <= 1.0 + 1e-6, "{k} {part:?}");
                if !seen.contains(&part) {
                    seen.push(part);
                }
            }
        }
        // Eight figures with spokes at three angles, two of rings alone.
        assert_eq!(seen.len(), 26);
    }
}
