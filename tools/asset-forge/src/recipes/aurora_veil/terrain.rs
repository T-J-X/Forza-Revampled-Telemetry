//! The land under the aurora: a frozen fjord between two layered massifs, grown instead of drawn.
//!
//! The model follows how such land forms. Two massifs rise, rivers cut them by the stream-power
//! law (`E = K A^m S` with the flow shared between all lower neighbours), slopes creep, and ground
//! steeper than the angle of repose slides. It runs from coarse to fine, so the large shapes settle
//! before the small ones. Flat lava beds then turn the steep ground into cliff bands with benches
//! between them, and old snow covers everything but the cliffs, the wind-scoured crest and a few
//! outcrops. The reference is the Icelandic massif in `ref_02` ("Aurora shapes", 2014): about
//! four fifths snow, short dark bands of rock along the crest and the beds.
//!
//! One unit is one local 4K px. `x` runs across the dash from -800 to 800, `y` from the near shore
//! (0) to the head of the fjord (640), and heights are above the ice. Everything is deterministic
//! for a seed.

/// Width of the grown land (units).
pub const WIDTH: f32 = 1600.0;
/// Depth of the grown land (units).
pub const DEPTH: f32 = 640.0;
/// Height the summit is scaled to (units).
pub const SUMMIT: f32 = 122.0;

/// One rising block of a massif.
#[derive(Debug, Clone, Copy)]
pub struct Block {
    /// Centre across the dash.
    pub x: f32,
    /// Centre along the fjord.
    pub y: f32,
    /// Half width across the dash.
    pub half_x: f32,
    /// Half width along the fjord.
    pub half_y: f32,
    /// How fast it rises, relative to the others.
    pub rise: f32,
}

/// What to grow.
#[derive(Debug, Clone, Copy)]
pub struct Spec {
    /// Seed of every noise field.
    pub seed: u32,
    /// The rising blocks.
    pub blocks: &'static [Block],
    /// Slope (rise over run) above which loose ground slides.
    pub repose: f32,
    /// Slope above which snow no longer holds.
    pub snow_slope: f32,
    /// Strength of the cliff bands, 0..1.
    pub beds: f32,
}

/// The grown land on a square grid.
#[derive(Debug, Clone)]
pub struct Land {
    /// Columns (across the dash).
    pub nx: usize,
    /// Rows (along the fjord).
    pub ny: usize,
    /// Grid step (units).
    pub step: f32,
    /// Height of the surface, snow included; 0 on the ice.
    pub height: Vec<f32>,
    /// Snow cover, 0..1; 0 on the ice.
    pub snow: Vec<f32>,
}

impl Land {
    /// Share of the steep land that shows rock, for the recipe's log and its test.
    #[must_use]
    pub fn rock_share(&self) -> f32 {
        let land = self.height.iter().zip(&self.snow).filter(|(h, _)| **h > 3.0);
        let (mut all, mut rock) = (0.0_f32, 0.0_f32);
        for (_, s) in land {
            all += 1.0;
            rock += f32::from(*s < 0.5);
        }
        rock / all.max(1.0)
    }
}

/// The left half of one land and the right half of another on the same grid, blended across the
/// bay between them, so each massif can come from its own seed.
#[must_use]
pub fn join(mut left: Land, right: &Land) -> Land {
    let nx = left.nx;
    let step = left.step;
    let mix = |a: &mut Vec<f32>, b: &[f32]| {
        for (k, (a, b)) in a.iter_mut().zip(b).enumerate() {
            let x = ((k % nx) as f32 + 0.5) * step - WIDTH * 0.5;
            *a += (b - *a) * smooth((x + 160.0) / 320.0);
        }
    };
    mix(&mut left.height, &right.height);
    mix(&mut left.snow, &right.snow);
    left
}

/// One pass of the coarse-to-fine run.
struct Level {
    /// Grid step (units).
    step: f32,
    /// Rounds of erosion.
    rounds: usize,
    /// River incision, `K`.
    incision: f32,
    /// Hillslope creep.
    creep: f32,
}

/// Coarse to fine. The incision falls and the creep rises towards the fine grids: broad faces
/// with few gullies, as on the reference.
const LEVELS: [Level; 5] = [
    Level {
        step: 8.0,
        rounds: 360,
        incision: 0.150,
        creep: 0.05,
    },
    Level {
        step: 4.0,
        rounds: 200,
        incision: 0.115,
        creep: 0.08,
    },
    Level {
        step: 2.0,
        rounds: 70,
        incision: 0.080,
        creep: 0.12,
    },
    Level {
        step: 1.0,
        rounds: 16,
        incision: 0.055,
        creep: 0.14,
    },
    Level {
        step: 0.5,
        rounds: 5,
        incision: 0.035,
        creep: 0.14,
    },
];

/// Area exponent of the stream-power law.
const AREA_POWER: f32 = 0.40;

/// Cubic smooth step of a value already scaled to 0..1.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A lattice point's value, 0..1.
fn lattice(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = ix.cast_unsigned().wrapping_mul(0x9E37_79B1)
        ^ iy.cast_unsigned().wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// Value noise in 0..1.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (u, v) = (fade(x - fx), fade(y - fy));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let near = mix(lattice(ix, iy, seed), lattice(ix + 1, iy, seed), u);
    let far = mix(lattice(ix, iy + 1, seed), lattice(ix + 1, iy + 1, seed), u);
    mix(near, far, v)
}

/// Layers of [`noise`] in 0..1. Each layer is about twice as fine and turned by 37 degrees, so
/// the lattice never lines up with itself.
fn fbm(mut x: f32, mut y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut weight, mut amp) = (0.0, 0.0, 1.0);
    for i in 0..octaves {
        sum += amp * noise(x, y, seed.wrapping_add(i * 7));
        weight += amp;
        amp *= 0.5;
        (x, y) = (x * 1.624 - y * 1.218 + 11.3, x * 1.218 + y * 1.624 + 5.7);
    }
    sum / weight
}

/// A height field.
#[derive(Clone)]
struct Field {
    nx: usize,
    ny: usize,
    step: f32,
    v: Vec<f32>,
}

impl Field {
    /// A field filled from each cell's centre.
    fn from_fn(step: f32, f: impl Fn(f32, f32) -> f32) -> Self {
        let (nx, ny) = ((WIDTH / step) as usize, (DEPTH / step) as usize);
        let mut out = Self {
            nx,
            ny,
            step,
            v: vec![0.0; nx * ny],
        };
        for k in 0..out.v.len() {
            let (x, y) = out.place(k);
            out.v[k] = f(x, y);
        }
        out
    }

    /// Where the centre of cell `k` lies (units).
    fn place(&self, k: usize) -> (f32, f32) {
        let (i, j) = (k % self.nx, k / self.nx);
        ((i as f32 + 0.5) * self.step - WIDTH * 0.5, (j as f32 + 0.5) * self.step)
    }

    /// The same field on a grid twice as fine (bilinear).
    fn doubled(&self) -> Self {
        let (nx, ny) = (self.nx * 2, self.ny * 2);
        let mut v = Vec::with_capacity(nx * ny);
        for j in 0..ny {
            for i in 0..nx {
                v.push(self.at((i as f32 + 0.5) * 0.5 - 0.5, (j as f32 + 0.5) * 0.5 - 0.5));
            }
        }
        Self {
            nx,
            ny,
            step: self.step * 0.5,
            v,
        }
    }

    /// Bilinear sample in cell coordinates, clamped at the border.
    fn at(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (
            x.clamp(0.0, self.nx as f32 - 1.001),
            y.clamp(0.0, self.ny as f32 - 1.001),
        );
        let (i, j) = (x as usize, y as usize);
        let (u, w) = (x - i as f32, y - j as f32);
        let row = |j: usize| self.v[j * self.nx + i] * (1.0 - u) + self.v[j * self.nx + i + 1] * u;
        row(j) * (1.0 - w) + row(j + 1) * w
    }

    /// Three box blurs of radius `r` units, close to a Gaussian.
    fn blurred(&self, r: f32) -> Self {
        let cells = (r / self.step).round().max(1.0) as usize;
        let mut out = self.clone();
        for _ in 0..3 {
            out = out.box_rows(cells).transposed().box_rows(cells).transposed();
        }
        out
    }

    /// One box blur along the rows, clamped at the ends.
    fn box_rows(&self, r: usize) -> Self {
        let mut v = Vec::with_capacity(self.v.len());
        let span = (2 * r + 1) as f32;
        for row in self.v.chunks_exact(self.nx) {
            let get = |i: isize| row[i.clamp(0, self.nx as isize - 1) as usize];
            let r = r as isize;
            let mut sum: f32 = (-r..=r).map(get).sum();
            for i in 0..self.nx as isize {
                v.push(sum / span);
                sum += get(i + r + 1) - get(i - r);
            }
        }
        Self { v, ..*self }
    }

    /// Rows and columns swapped.
    fn transposed(&self) -> Self {
        let mut v = Vec::with_capacity(self.v.len());
        for i in 0..self.nx {
            v.extend((0..self.ny).map(|j| self.v[j * self.nx + i]));
        }
        Self {
            nx: self.ny,
            ny: self.nx,
            step: self.step,
            v,
        }
    }

    /// Slope across and along the fjord at cell `k` (central differences).
    fn gradient(&self, k: usize) -> (f32, f32) {
        let (i, j) = (k % self.nx, k / self.nx);
        let (l, r) = (i.saturating_sub(1), (i + 1).min(self.nx - 1));
        let (d, u) = (j.saturating_sub(1), (j + 1).min(self.ny - 1));
        (
            (self.v[j * self.nx + r] - self.v[j * self.nx + l]) / ((r - l) as f32 * self.step),
            (self.v[u * self.nx + i] - self.v[d * self.nx + i]) / ((u - d) as f32 * self.step),
        )
    }

    /// Steepness at cell `k`.
    fn slope(&self, k: usize) -> f32 {
        let (x, y) = self.gradient(k);
        x.hypot(y)
    }
}

/// How far the land has left the ice at a point: 0 on the ice, 1 inland.
fn shore(spec: &Spec, x: f32, y: f32) -> f32 {
    let bay = 400.0 * smooth((420.0 - (x - 8.0).abs()) / 150.0);
    let edge = 62.0 + 70.0 * (fbm(x / 64.0, 2.0, 4, spec.seed + 79) - 0.5) + bay;
    smooth((y - edge + (fbm(x / 55.0, y / 55.0, 4, spec.seed + 77) - 0.5) * 70.0) / 42.0)
}

/// How fast the ground rises at a point.
fn uplift(spec: &Spec, x: f32, y: f32) -> f32 {
    let s = spec.seed;
    let wx = x + (fbm(x / 150.0 + 3.0, y / 150.0 + 9.0, 3, s + 11) - 0.5) * 110.0;
    let wy = y + (fbm(x / 150.0 + 31.0, y / 150.0 + 4.0, 3, s + 23) - 0.5) * 100.0;
    let blocks: f32 = spec
        .blocks
        .iter()
        .map(|b| b.rise * (-(((wx - b.x) / b.half_x).powi(2) + ((wy - b.y) / b.half_y).powi(2))).exp())
        .sum();
    // The far range at the head of the fjord stays low: it ends below the feet of the digits.
    let head = (-((wy - 545.0) / 40.0).powi(2)).exp() * (0.05 + 0.44 * fbm(x / 58.0, y / 90.0, 4, s + 51).powf(1.7));
    (blocks + head) * (0.72 + 0.56 * fbm(x / 45.0, y / 45.0, 3, s + 61))
}

/// Neighbour offsets and distances.
const NEIGHBOURS: [(isize, isize, f32); 8] = [
    (0, -1, 1.0),
    (0, 1, 1.0),
    (-1, 0, 1.0),
    (1, 0, 1.0),
    (-1, -1, std::f32::consts::SQRT_2),
    (1, -1, std::f32::consts::SQRT_2),
    (-1, 1, std::f32::consts::SQRT_2),
    (1, 1, std::f32::consts::SQRT_2),
];

/// Runs one level of rise, rivers, creep and slides on `h`.
fn erode(h: &mut Field, rise: &Field, land: &Field, level: &Level, repose: f32) {
    let (nx, ny, step) = (h.nx, h.ny, level.step);
    let n = nx * ny;
    let mut water = vec![1.0_f32; n];
    let (mut flow, mut slid, mut steep) = (vec![0.0_f32; n], vec![0.0_f32; n], vec![0.0_f32; n]);
    for round in 0..level.rounds {
        flow.fill(1.0);
        slid.fill(0.0);
        for j in 0..ny {
            for i in 0..nx {
                let k = j * nx + i;
                let here = h.v[k];
                let (mut weights, mut total, mut max) = ([0.0_f32; 8], 0.0_f32, 0.0_f32);
                for (w, (dx, dy, dist)) in weights.iter_mut().zip(NEIGHBOURS) {
                    let (a, b) = (i as isize + dx, j as isize + dy);
                    if a < 0 || b < 0 || a >= nx as isize || b >= ny as isize {
                        continue;
                    }
                    let to = b as usize * nx + a as usize;
                    let s = ((here - h.v[to]) / (dist * step)).max(0.0);
                    if s > repose {
                        let moved = (s - repose) * dist * step * 0.09;
                        slid[to] += moved;
                        slid[k] -= moved;
                    }
                    max = max.max(s);
                    *w = s * s.sqrt();
                    total += *w;
                }
                steep[k] = max;
                if total > 0.0 {
                    let share = water[k] / total;
                    for (w, (dx, dy, _)) in weights.iter().zip(NEIGHBOURS) {
                        if *w > 0.0 {
                            let to = (j as isize + dy) as usize * nx + (i as isize + dx) as usize;
                            flow[to] += share * w;
                        }
                    }
                }
            }
        }
        std::mem::swap(&mut water, &mut flow);
        let lift = 0.75 * (1.0 - 0.5 * round as f32 / level.rounds as f32);
        let old = h.v.clone();
        for j in 0..ny {
            for i in 0..nx {
                let k = j * nx + i;
                if land.v[k] <= 0.0 {
                    h.v[k] = 0.0;
                    continue;
                }
                let around = old[j * nx + i.saturating_sub(1)]
                    + old[j * nx + (i + 1).min(nx - 1)]
                    + old[j.saturating_sub(1) * nx + i]
                    + old[(j + 1).min(ny - 1) * nx + i]
                    - 4.0 * old[k];
                let cut =
                    (level.incision * (water[k] * step * step).powf(AREA_POWER) * steep[k]).min(steep[k] * step * 0.5);
                h.v[k] = (old[k] + lift * rise.v[k] - cut + level.creep * around + slid[k]).max(0.0);
            }
        }
    }
}

/// The lava bed a height lies in: its lower edge, its thickness and how hard it is (0..1).
fn bed(seed: u32, height: f32) -> (f32, f32, f32) {
    let mut floor = -40.0;
    for i in 0..40 {
        let thick = 9.0 + 17.0 * lattice(i, 1, seed + 301);
        if height < floor + thick {
            return (floor, thick, lattice(i, 2, seed + 302));
        }
        floor += thick;
    }
    (floor, 26.0, 0.0)
}

/// A height measured along the beds: they dip a little and wander, so no band runs level.
fn along_beds(seed: u32, x: f32, y: f32, height: f32) -> f32 {
    height + 0.09 * x + 16.0 * (fbm(x / 80.0, y / 80.0, 3, seed + 303) - 0.5)
}

/// Turns steep ground into cliff bands with benches between them, where the beds are hard.
fn lay_beds(h: &mut Field, spec: &Spec) {
    let soft = h.blurred(4.0);
    let old = h.clone();
    for k in 0..old.v.len() {
        let (x, y) = old.place(k);
        let steep = smooth((soft.slope(k) - 0.35) / 0.35) * smooth((old.v[k] - 22.0) / 34.0);
        if steep <= 0.0 {
            continue;
        }
        let level = along_beds(spec.seed, x, y, old.v[k]);
        let (floor, thick, hard) = bed(spec.seed, level);
        let u = (level - floor) / thick;
        // A hard bed takes its whole rise in its upper part: that part is the cliff.
        let cliff = smooth((u - 0.50) / 0.34);
        let whole = smooth((fbm(x / 34.0, y / 34.0, 4, spec.seed + 311) - 0.40) / 0.16);
        h.v[k] += (cliff - u) * thick * spec.beds * smooth((hard - 0.30) / 0.35) * steep * whole;
    }
}

/// Grows the land of `spec` down to a grid step of `finest` units (8, 4, 2, 1 or 0.5).
#[must_use]
pub fn grow(spec: &Spec, finest: f32) -> Land {
    let mut h: Option<Field> = None;
    for (n, level) in LEVELS.iter().enumerate().take_while(|(_, l)| l.step >= finest) {
        let land = Field::from_fn(level.step, |x, y| shore(spec, x, y));
        let mut rise = Field::from_fn(level.step, |x, y| uplift(spec, x, y));
        for (r, l) in rise.v.iter_mut().zip(&land.v) {
            *r *= l;
        }
        let mut ground = h.map_or_else(
            || Field {
                v: rise.v.iter().map(|r| r * 26.0).collect(),
                ..rise
            },
            |coarse| coarse.doubled(),
        );
        let salt = spec.seed + 90 + n as u32;
        let grain = Field::from_fn(level.step, |x, y| {
            fbm(x / (level.step * 4.0), y / (level.step * 4.0), 3, salt) - 0.5
        });
        for ((g, s), l) in ground.v.iter_mut().zip(&grain.v).zip(&land.v) {
            *g += s * level.step * 1.3 * l;
        }
        erode(&mut ground, &rise, &land, level, spec.repose);
        h = Some(ground);
    }
    let mut ground = h.unwrap_or_else(|| Field::from_fn(8.0, |_, _| 0.0));
    let top = ground.v.iter().copied().fold(1.0, f32::max);
    for v in &mut ground.v {
        *v *= SUMMIT / top;
    }
    lay_beds(&mut ground, spec);
    snow(&ground, spec)
}

/// Breaks the bare rock and lays old snow over it.
fn snow(ground: &Field, spec: &Spec) -> Land {
    let s = spec.seed;
    let (near, mid, wide) = (ground.blurred(1.0), ground.blurred(4.0), ground.blurred(12.0));
    let mut rock = ground.clone();
    let mut cover = ground.clone();
    for k in 0..rock.v.len() {
        let (x, y) = ground.place(k);
        let h = ground.v[k];
        let slope = near.slope(k);
        let proud = h - wide.v[k];
        let high = smooth((h - 26.0) / 30.0);
        // Rock: broken faces with grain down to a couple of units, and towers along the crests.
        let steep = smooth((slope - 0.55) / 0.45);
        let blocks = (fbm(x / 7.0, y / 9.0 + h / 6.0, 4, s + 321) - 0.5) * 4.6;
        let grain = (fbm(x / 2.4, y / 2.8 + h / 2.2, 4, s + 331) - 0.5) * 2.2;
        let ridged = 1.0 - (2.0 * fbm(x / 7.5, y / 7.5, 4, s + 341) - 1.0).abs() * 2.6;
        let towers = ridged.clamp(-0.4, 1.0) * 5.0 * smooth((proud - 2.0) / 7.0) * high;
        rock.v[k] += steep * (blocks + grain) + towers;
        // Snow holds on what is not too steep, in hollows and on the lee side.
        let hollow = ((mid.v[k] - h) / 2.4).clamp(-1.0, 1.0);
        let crest = smooth((proud - 5.0) / 6.0) * high;
        let (gx, gy) = mid.gradient(k);
        let lee = (gx * 0.8 - gy * 0.2).clamp(-1.0, 1.0);
        // Thin ledges run along the beds, chutes run down the face between them.
        let level = along_beds(s, x, y, h);
        let ledge = fbm(x / 13.0, level / 2.3, 4, s + 401) - 0.5;
        let chute = fbm((x + 0.4 * y) / 5.5, h / 36.0, 3, s + 411) - 0.5;
        // The heath by the water is blown nearly bare, with snow left in streaks.
        let heath = smooth((13.0 - h) / 10.0) * (1.9 + (fbm(x / 26.0, y / 5.0, 5, s + 421) - 0.5) * 6.0);
        let hold = (spec.snow_slope - slope) / 0.30 + hollow * 0.8 + lee * 0.4 + ledge * 3.4 + chute * 2.4
            - crest * 0.8
            - heath;
        // Even a bare face keeps a dusting on its finest ledges.
        let dust = 0.75 * smooth((fbm(x / 6.0, level / 1.1, 3, s + 431) - 0.55) / 0.10) * smooth((2.6 - slope) / 1.0);
        cover.v[k] = smooth(hold * 0.42 + 0.5).max(dust * smooth((h - 12.0) / 8.0));
    }
    // The snow's own surface is smooth: it fills the grain it lies on.
    let bedded = Field {
        v: rock
            .v
            .iter()
            .zip(&ground.v)
            .zip(&cover.v)
            .map(|((r, g), c)| r.max(*g) * c + r * (1.0 - c))
            .collect(),
        ..*ground
    }
    .blurred(1.5);
    let mut land = Land {
        nx: ground.nx,
        ny: ground.ny,
        step: ground.step,
        height: vec![0.0; ground.v.len()],
        snow: vec![0.0; ground.v.len()],
    };
    for k in 0..ground.v.len() {
        let (x, y) = ground.place(k);
        if shore(spec, x, y) <= 0.02 {
            continue;
        }
        let (r, c) = (rock.v[k], cover.v[k]);
        let top = r.max(bedded.v[k] + 1.5 * c - 0.45) * c + r * (1.0 - c);
        let deep = (((top - r) / 0.5).clamp(0.0, 1.0) * 1.2 - 0.1).clamp(0.0, 1.0) * (c * 1.7 - 0.25).clamp(0.0, 1.0);
        // Low wind ripples across the slope.
        let ripple = (fbm(x / 10.0 + y / 30.0, y / 4.0, 3, s + 451) - 0.5) * 0.9;
        land.height[k] = (top + deep * ripple).max(0.05);
        land.snow[k] = deep;
    }
    land
}
