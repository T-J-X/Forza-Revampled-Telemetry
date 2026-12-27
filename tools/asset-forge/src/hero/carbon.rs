//! Forged carbon, computed: flakes of chopped carbon tow pressed into black resin, each with its own
//! fibre direction, so that a light makes some flash silver and leaves the rest black.
//!
//! SDXL cannot draw it: its versions came out as coal, liquid metal and brush strokes. The tile that
//! passed Tools · Asset check (A4, A11) on 2026-12-09, the scrim plate's v3b and v3c, was drawn by a
//! script outside this repo, and the dashes that used it all read that one tile off the FH6 drive.
//! This is its generator, so each dash lays its own flakes with its own seed.
//!
//! [`forged`] gives the two maps for [`super::mat::forged`]: the rig's key then picks the flakes that
//! flash. [`lit`] bakes a key in, for a board or for a dash that draws the tile as it is.
use crate::error::Result;
use crate::img::{self, Img};
use crate::procedural::{self, Rng};
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};

/// Its name for `asset-forge texture`.
pub const NAME: &str = "carbon_forged";
/// The seed when a dash names none.
pub const SEED: u32 = 93_001;
/// Lengths below are px of a tile this wide; on a smaller tile everything shrinks with it.
const MASTER: f32 = 4096.0;
/// Flakes on a tile: they cover it more than twice, so resin shows only in slivers.
const FLAKES: usize = 60_000;
/// A flake's length: the median, how far its logarithm spreads, the shortest and the longest. A
/// longer one is a landmark that shows the tile repeating.
const LENGTH: [f32; 4] = [70.0, 0.5, 14.0, 210.0];
/// Its width, as a share of the length.
const WIDTH: [f32; 2] = [0.18, 0.42];
/// How far a broken edge strays from its straight line (one standard deviation).
const RAGGED: f32 = 0.9;
/// Cells across a tile of the noise that does it: the edge turns back every 14 to 37 px.
const RAGGED_CELLS: i64 = 408;
/// The standard deviation of [`procedural::pnoise`].
const NOISE_STD: f32 = 0.305;
/// The grey of the resin, and of the darkest and the brightest flake (linear, unlit).
const RESIN: f32 = 0.046;
/// See [`RESIN`].
const TONE: [f32; 2] = [0.27, 0.42];
/// The turn of the fibres from one end of a flake to the other (one standard deviation, radians):
/// the flakes are bent, so the light fades along them.
const BEND: f32 = 0.45;
/// Where the key of [`lit`] stands (degrees, y down).
const KEY: f32 = 30.0;

/// The two maps that [`super::mat::forged`] reads. Both repeat without a seam.
#[derive(Debug, Clone, PartialEq)]
pub struct Forged {
    /// Each flake's own grey over the resin, with no light on it (linear, one channel).
    pub layout: Img,
    /// The way each flake's fibres run (R = cos·0.5 + 0.5, G = sin·0.5 + 0.5, y down); the resin has
    /// none (0.5, 0.5).
    pub direction: Img,
}

/// One flake. Its own axes: `u` along the fibres and `v` across them, px from its middle.
struct Flake {
    middle: [f32; 2],
    angle: f32,
    length: f32,
    /// Nothing of it lies farther out than this, along and across.
    half: [f32; 2],
    /// The straight sides of its outline: each one's outward normal and distance from the middle.
    sides: Vec<[f32; 3]>,
    /// The width of the bundles of fibre that stop short of each other at its ends, and their seed.
    bundle: f32,
    ends: u64,
    tone: f32,
    /// How the tone rises along it.
    slope: f32,
    /// Lines along its fibres: strength, waves per px across, phase, and phase per px along.
    lines: Vec<[f32; 4]>,
    bend: f32,
}

impl Flake {
    /// A flake for a tile of `n` px.
    fn new(rng: &mut Rng, n: usize) -> Self {
        let px = n as f32 / MASTER;
        let [median, spread, shortest, longest] = LENGTH;
        let length = (median * (spread * rng.normal()).exp()).clamp(shortest, longest) * px;
        let width = length * rng.between(WIDTH);
        // Five to seven corners, unevenly round an oval: a broken piece, never a plank.
        let mut round: Vec<f32> = (0..5 + rng.next_u64() % 3).map(|_| rng.f32() * TAU).collect();
        round.sort_by(f32::total_cmp);
        let corners: Vec<[f32; 2]> = round
            .iter()
            .map(|t| {
                let out = 0.5 * rng.between([0.7, 1.15]);
                [length * out * t.cos(), width * out * t.sin()]
            })
            .collect();
        let sides = (0..corners.len())
            .map(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
                let (du, dv) = (b[0] - a[0], b[1] - a[1]);
                let long = du.hypot(dv) + 1e-6;
                let (nu, nv) = (dv / long, -du / long);
                [nu, nv, a[0] * nu + a[1] * nv]
            })
            .collect();
        // A third have no lines, and no two the same: one spacing everywhere reads as a print.
        let mut lines = Vec::new();
        if rng.f32() > 0.33 {
            for _ in 0..1 + rng.next_u64() % 2 {
                let pitch = 1.5 * 8.0_f32.powf(rng.f32());
                // A line needs a few px to itself: finer ones turn into a pattern of their own.
                let waves = 1.0 / (pitch * px).max(2.5);
                lines.push([rng.normal(), waves, rng.f32() * TAU, rng.normal() * 0.03 / px]);
            }
            let all: f32 = lines.iter().map(|l| l[0].abs()).sum();
            let strength = rng.between([0.03, 0.12]) / (all + 1e-6);
            lines.iter_mut().for_each(|l| l[0] *= strength);
        }
        Self {
            middle: [rng.f32() * n as f32, rng.f32() * n as f32],
            angle: rng.f32() * PI,
            length,
            half: [0.56 * length + 1.0, 0.575 * width + 4.0 * RAGGED * px + 1.0],
            sides,
            bundle: rng.between([2.5, 5.0]) * px,
            ends: rng.next_u64(),
            tone: rng.between(TONE),
            slope: rng.normal() * 2.0,
            lines,
            bend: rng.normal() * BEND,
        }
    }

    /// How far (u, v) lies outside the flake, in px (negative inside), with its edge `stray` px in.
    fn outside(&self, u: f32, v: f32, stray: f32) -> f32 {
        let edge = self
            .sides
            .iter()
            .map(|[nu, nv, d]| u * nu + v * nv - d)
            .fold(f32::MIN, f32::max);
        let bundle = (v / self.bundle).floor() as i64;
        let short = Rng::new(self.ends ^ bundle as u64).f32();
        (edge + stray).max(u.abs() - 0.5 * self.length * (1.12 - 0.10 * short))
    }

    /// Its grey at (u, v).
    fn grey(&self, u: f32, v: f32) -> f32 {
        let lines: f32 = self
            .lines
            .iter()
            .map(|[k, waves, at, lean]| k * (v * waves * TAU + at + lean * u).sin())
            .sum();
        self.tone * (1.0 + lines) * (1.0 + 0.08 * (u / self.length * self.slope).tanh())
    }

    /// The way its fibres run at `u`, as the direction map stores it.
    fn fibre(&self, u: f32) -> [f32; 2] {
        let (sin, cos) = (self.angle + self.bend * (u / self.length).clamp(-0.6, 0.6)).sin_cos();
        [cos * 0.5 + 0.5, sin * 0.5 + 0.5]
    }

    /// Lays it over what is there, on the band of the tile's rows that starts at row `from`: its grey
    /// on `greys`, its fibres on `ways`. Past an edge of the tile it goes on at the other side.
    fn lay(&self, greys: &mut [f32], ways: &mut [f32], from: usize, stray: &Img) {
        let n = stray.w;
        let band = from..from + greys.len() / n;
        let (sin, cos) = self.angle.sin_cos();
        let reach = self.half[0].hypot(self.half[1]).ceil() as isize;
        let [mx, my] = self.middle;
        for y in my as isize - reach..=my as isize + reach {
            let ty = y.rem_euclid(n as isize) as usize;
            if !band.contains(&ty) {
                continue;
            }
            for x in mx as isize - reach..=mx as isize + reach {
                let (dx, dy) = (x as f32 + 0.5 - mx, y as f32 + 0.5 - my);
                let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
                if u.abs() > self.half[0] || v.abs() > self.half[1] {
                    continue;
                }
                let tx = x.rem_euclid(n as isize) as usize;
                let cover = (0.5 - self.outside(u, v, stray.get(tx, ty, 0))).clamp(0.0, 1.0);
                let i = (ty - from) * n + tx;
                greys[i] += (self.grey(u, v) - greys[i]) * cover;
                if cover > 0.5 {
                    ways[i * 3..i * 3 + 2].copy_from_slice(&self.fibre(u));
                }
            }
        }
    }
}

/// Forged carbon on a tile of `n` px (4096 for a master), its flakes laid by `seed`.
#[must_use]
pub fn forged(n: usize, seed: u32) -> Forged {
    let mut rng = Rng::new(u64::from(seed));
    let px = n as f32 / MASTER;
    let cell = |i: usize| (i as f32 + 0.5) / n as f32 * RAGGED_CELLS as f32;
    let stray = Img::from_fn(n, n, 1, |x, y| {
        let noise = procedural::pnoise(cell(x), cell(y), RAGGED_CELLS, u64::from(seed) + 1);
        [noise / NOISE_STD * RAGGED * px, 0.0, 0.0, 0.0]
    });
    let flakes: Vec<Flake> = (0..FLAKES).map(|_| Flake::new(&mut rng, n)).collect();
    let mut layout = Img::from_fn(n, n, 1, |_, _| [RESIN, 0.0, 0.0, 0.0]);
    let mut direction = Img::from_fn(n, n, 3, |_, _| [0.5, 0.5, 0.5, 0.0]);
    // Every core lays all the flakes, in order, on its own band of rows.
    let rows = n.div_ceil(std::thread::available_parallelism().map_or(4, usize::from));
    std::thread::scope(|s| {
        let bands = layout
            .data
            .chunks_mut(rows * n)
            .zip(direction.data.chunks_mut(rows * n * 3));
        for (i, (greys, ways)) in bands.enumerate() {
            let (flakes, stray) = (&flakes, &stray);
            s.spawn(move || flakes.iter().for_each(|f| f.lay(greys, ways, i * rows, stray)));
        }
    });
    Forged { layout, direction }
}

/// The coat over the flakes, for [`lit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// A polished coat: flakes flash silver or stay black.
    Gloss,
    /// A satin coat: the same flakes, softer.
    Frosted,
}

/// `f` under one key light, for a board or for a dash that draws the tile as it is (linear).
#[must_use]
pub fn lit(f: &Forged, finish: Finish) -> Img {
    let n = f.layout.w;
    let px = n as f32 / MASTER;
    let (ks, kc) = KEY.to_radians().sin_cos();
    // A fibre shines only when it lies along the key, so a flake is silver or black.
    let flash = Img::from_fn(n, n, 1, |x, y| {
        let [c, s] = [0, 1].map(|ch| f.direction.get(x, y, ch) * 2.0 - 1.0);
        [(c * kc + s * ks).powi(14), 0.0, 0.0, 0.0]
    });
    let flash = procedural::blur(&flash, 0.7 * px, true);
    let under = |flash: &Img, [rest, shine]: [f32; 2], power: f32| {
        Img::from_fn(n, n, 1, |x, y| {
            let v = f.layout.get(x, y, 0) * (rest + shine * flash.get(x, y, 0).powf(power));
            [v.min(1.0), 0.0, 0.0, 0.0]
        })
    };
    match finish {
        Finish::Gloss => procedural::blur(&under(&flash, [0.021, 1.30], 1.0), 0.5 * px, true),
        Finish::Frosted => under(&procedural::blur(&flash, 1.8 * px, true), [0.036, 0.73], 1.2),
    }
}

/// Where [`file`] put the two maps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filed {
    /// [`Forged::layout`], 16-bit sRGB.
    pub layout: PathBuf,
    /// [`Forged::direction`], 8-bit linear.
    pub direction: PathBuf,
}

/// The tile of `seed` in `dir`, `size` px wide, drawn once. Its numbers are in the files' names:
/// Blender's kept renders know a texture by its name only.
pub fn file(dir: &Path, size: usize, seed: u32) -> Result<Filed> {
    let named = |map: &str| dir.join(format!("{NAME}_{seed}_{size}{map}.png"));
    let filed = Filed {
        layout: named(""),
        direction: named("_direction"),
    };
    if !(whole(&filed.layout) && whole(&filed.direction)) {
        let f = forged(size, seed);
        img::save_png(&encoded(f.layout), &filed.layout, true, true)?;
        img::save_png(&f.direction, &filed.direction, false, false)?;
    }
    Ok(filed)
}

/// Whether `path` is a PNG down to its last bytes: a run that was stopped leaves half of one.
fn whole(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|png| png.ends_with(b"IEND\xaeB`\x82"))
}

/// `file`'s two maps, and the tile under a key in both finishes as `…_gloss.png` and `…_frosted.png`:
/// what `asset-forge texture carbon_forged` leaves in `dir`.
pub fn sheet(dir: &Path, size: usize, seed: u32) -> Result<Vec<PathBuf>> {
    let filed = file(dir, size, seed)?;
    let f = forged(size, seed);
    let mut made = vec![filed.layout, filed.direction];
    for (finish, name) in [(Finish::Gloss, "gloss"), (Finish::Frosted, "frosted")] {
        let path = dir.join(format!("{NAME}_{seed}_{size}_{name}.png"));
        img::save_png(&encoded(lit(&f, finish)), &path, false, true)?;
        made.push(path);
    }
    Ok(made)
}

/// A linear picture as sRGB.
fn encoded(mut t: Img) -> Img {
    t.data.iter_mut().for_each(|v| *v = img::srgb_encode(*v));
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::tile::{self, Wrap};
    use std::sync::OnceLock;

    /// One tile for every test: drawing it is the slow part.
    fn sample() -> &'static Forged {
        static TILE: OnceLock<Forged> = OnceLock::new();
        TILE.get_or_init(|| forged(512, SEED))
    }

    /// The angle of the fibre at a pixel, 0 to π; `None` on resin.
    fn fibre(f: &Forged, x: isize, y: isize) -> Option<f32> {
        let [c, s] = [0, 1].map(|ch| f.direction.get_wrap(x, y, ch) * 2.0 - 1.0);
        (c.hypot(s) > 0.5).then(|| s.atan2(c).rem_euclid(PI))
    }

    /// Whether two pixels show the same flake: its fibres turn only a little.
    fn same(a: Option<f32>, b: Option<f32>) -> bool {
        matches!((a, b), (Some(a), Some(b)) if (a - b).sin().abs() < 0.2)
    }

    /// The share of `t` that `keep` picks.
    fn share(t: &Img, keep: impl Fn(f32) -> bool) -> f32 {
        t.data.iter().filter(|v| keep(**v)).count() as f32 / t.data.len() as f32
    }

    /// The share of `t` at or above half of its own 99th percentile: Asset check's measure of how
    /// much of a forged part flashes.
    fn bright(t: &Img) -> f32 {
        let mut sorted = t.data.clone();
        sorted.sort_by(f32::total_cmp);
        let half = sorted[sorted.len() * 99 / 100] / 2.0;
        share(t, |v| v >= half)
    }

    #[test]
    fn every_map_repeats_without_a_seam_or_a_stamp() {
        let f = sample();
        for (name, t) in [
            ("layout", encoded(f.layout.clone())),
            ("direction", f.direction.clone()),
            ("gloss", encoded(lit(f, Finish::Gloss))),
            ("frosted", encoded(lit(f, Finish::Frosted))),
        ] {
            let report = tile::vet(&t, Wrap::Tile);
            assert!(report.faults().is_empty(), "{name}: {report}");
        }
    }

    /// Not where the tile repeats, and not where two cores' bands of rows meet. From one line of
    /// pixels to the next, 38 to 50 % stay on their flake; between two unrelated lines, 17 % at most.
    #[test]
    fn no_row_and_no_column_cuts_the_flakes() {
        let f = sample();
        let n = f.layout.w as isize;
        for line in 0..n {
            let down = (0..n)
                .filter(|i| same(fibre(f, *i, line), fibre(f, *i, line + 1)))
                .count();
            let right = (0..n)
                .filter(|i| same(fibre(f, line, *i), fibre(f, line + 1, *i)))
                .count();
            let least = down.min(right) as f32 / n as f32;
            assert!(least > 0.27, "{least} of the flakes go on past row or column {line}");
        }
    }

    /// Lamborghini's cover, measured by Tools · Asset check on 2026-12-09: 15 % of the glossy half
    /// and 15 to 21 % of the matte half are that bright. The tile it passed has 13 to 15 %.
    #[test]
    fn as_much_flashes_as_on_the_real_cover() {
        let [gloss, frosted] = [Finish::Gloss, Finish::Frosted].map(|finish| lit(sample(), finish));
        assert!((0.12..=0.18).contains(&bright(&gloss)), "gloss {}", bright(&gloss));
        assert!(
            (0.11..=0.21).contains(&bright(&frosted)),
            "frosted {}",
            bright(&frosted)
        );
        let black = share(&gloss, |v| v <= 0.01);
        assert!(black >= 0.25, "only {black} of the gloss tile is black");
    }

    /// Flakes swept one way, or laid along a flow, went back twice.
    #[test]
    fn flakes_lie_every_way() {
        let f = sample();
        let mut ways = [0.0_f32; 12];
        for i in 0..f.layout.data.len() {
            if let Some(a) = fibre(f, (i % f.layout.w) as isize, (i / f.layout.w) as isize) {
                ways[((a / PI * 12.0) as usize).min(11)] += 1.0;
            }
        }
        let mean = ways.iter().sum::<f32>() / 12.0;
        assert!(ways.iter().all(|w| (w / mean - 1.0).abs() < 0.2), "{ways:?}");
    }

    /// A flake is longer along its fibres than across them. With the map's angle turned the wrong way
    /// round it would be so only for flakes that lie level or upright.
    #[test]
    fn fibres_run_the_length_of_their_flakes() {
        let f = sample();
        let still_there = |turn: f32| {
            let (mut same_flake, mut all) = (0.0_f32, 0.0_f32);
            for i in (0..f.layout.data.len()).step_by(7) {
                let (x, y) = ((i % f.layout.w) as isize, (i / f.layout.w) as isize);
                let Some(a) = fibre(f, x, y).filter(|a| (a.sin() * a.cos()).abs() > 0.35) else {
                    continue;
                };
                let (sin, cos) = (a + turn).sin_cos();
                let there = fibre(f, x + (4.0 * cos).round() as isize, y + (4.0 * sin).round() as isize);
                all += 1.0;
                same_flake += f32::from(same(Some(a), there));
            }
            same_flake / f32::max(all, 1.0)
        };
        let (along, across) = (still_there(0.0), still_there(PI / 2.0));
        assert!(along > 1.5 * across, "along {along}, across {across}");
    }

    #[test]
    fn resin_shows_only_in_slivers() {
        let f = sample();
        let resin = (0..f.layout.data.len())
            .filter(|i| fibre(f, (i % f.layout.w) as isize, (i / f.layout.w) as isize).is_none())
            .count() as f32
            / f.layout.data.len() as f32;
        assert!((0.05..=0.14).contains(&resin), "{resin}");
    }

    #[test]
    fn a_seed_always_makes_its_own_tile() {
        let (one, other) = (forged(64, 1), forged(64, 2));
        assert!(one == forged(64, 1));
        let moved = one
            .layout
            .data
            .iter()
            .zip(&other.layout.data)
            .filter(|(a, b)| (**a - **b).abs() > 0.01);
        assert!(
            moved.count() > 64 * 64 / 2,
            "the flakes lie where the other seed laid them"
        );
    }

    #[test]
    fn a_seed_is_filed_once_under_its_own_name() {
        let dir = std::env::temp_dir().join(format!("forge_carbon_{}", std::process::id()));
        let filed = file(&dir, 64, 7).unwrap();
        let drawn = forged(64, 7);
        let (layout, direction) = (img::load(&filed.layout).unwrap(), img::load(&filed.direction).unwrap());
        for (x, y) in [(0, 0), (31, 40), (63, 5)] {
            assert!((layout.get(x, y, 0) - img::srgb_encode(drawn.layout.get(x, y, 0))).abs() < 0.003);
            assert!((direction.get(x, y, 1) - drawn.direction.get(x, y, 1)).abs() < 0.003);
        }
        // Drawn and packed once: a finished pair is left alone, whatever its pictures show.
        std::fs::copy(&filed.direction, &filed.layout).unwrap();
        assert_eq!(file(&dir, 64, 7).unwrap(), filed);
        assert!(std::fs::read(&filed.layout).unwrap() == std::fs::read(&filed.direction).unwrap());
        // Blender keeps its renders by the texture's name, so other flakes need another name.
        assert_ne!(file(&dir, 64, 8).unwrap().layout, filed.layout);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `gpu-lock` stops a run at its time limit, in the middle of a file too.
    #[test]
    fn a_map_left_half_written_is_drawn_again() {
        let dir = std::env::temp_dir().join(format!("forge_carbon_half_{}", std::process::id()));
        let filed = file(&dir, 64, 7).unwrap();
        for map in [&filed.layout, &filed.direction] {
            let whole = std::fs::read(map).unwrap();
            std::fs::write(map, &whole[..whole.len() / 2]).unwrap();
            assert_eq!(file(&dir, 64, 7).unwrap(), filed);
            assert!(
                std::fs::read(map).unwrap() == whole,
                "{} is still cut off",
                map.display()
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
