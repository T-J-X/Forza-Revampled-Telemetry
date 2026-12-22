//! Where the sand comes to rest. The bending modes of a thin free circular plate shake the
//! grains (Kirchhoff-Love, Poisson's ratio 0.30): where the plate beats a grain harder than
//! gravity holds it (Γ|W| > 1) the grain hops, the further the harder (I. Grabec, Phys. Lett. A
//! 381, 59-64, 2017), and where it does not the grain lies still. So the grains end on the nodal
//! lines; nothing in here draws a line (SKILLS.md, "How a figure settles").
//!
//! The recipe settles the sand once and writes it to files, so the cluster loads a figure instead
//! of computing it, and gets the same picture every time it is built.
use super::{PlateView, CAP, CAP_COLLAR, GUIDE_FOOT, GUIDE_T, GUIDE_TOP, LIP_DR, LIP_T, NUT, WASHER};
use crate::img::Img;
use std::f64::consts::{PI, TAU};

/// One bending mode of the free plate, W = [J_m(λr) + C·I_m(λr)]·cos mθ on the unit disc, and how
/// its figure forms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    /// Nodal diameters.
    pub m: u32,
    /// Nodal circles.
    pub n: u32,
    /// The frequency parameter λ (λ² goes with the frequency).
    pub lambda: f64,
    /// The share of the modified Bessel function I_m.
    pub c: f64,
    /// The plate's peak acceleration over gravity, Γ, as the figure starts to form. It doubles
    /// from there ([`RISE`]). For spokes alone it leaves a bar 0.010 R wide at the rim, as on the
    /// Toronto plate (0.011 R at 0.94 R); for the others a still strip 0.014 R wide on average.
    pub drive: f64,
    /// Grains sown.
    pub grains: usize,
}

const fn mode(m: u32, n: u32, lambda: f64, c: f64, drive: f64, grains: usize) -> Mode {
    Mode {
        m,
        n,
        lambda,
        c,
        drive,
        grains,
    }
}

/// The figures: the nine modes the rpm tunes (the cluster's `plate::MODES`, in its order), then
/// (2,2), which only the limiter shows. λ and C solve the free-edge conditions with the Bessel
/// functions' own derivatives (2026-12-22); the tests check each again.
pub const MODES: [Mode; 10] = [
    mode(2, 0, 2.314_806_641_579_36, 0.213_424_380_570_016, 50.0, 20_000),
    mode(0, 1, 3.000_522_846_154_57, -0.085_674_807_906_376_6, 31.0, 20_000),
    mode(3, 0, 3.526_894_975_103_19, 0.091_141_734_527_119_1, 34.0, 20_000),
    mode(1, 1, 4.524_881_226_500_66, -0.019_217_263_223_161_2, 73.0, 20_000),
    mode(4, 0, 4.672_811_006_682_1, 0.042_800_848_493_306_2, 25.0, 20_000),
    mode(5, 0, 5.787_480_590_680_92, 0.021_070_850_017_767_3, 20.0, 20_000),
    mode(2, 1, 5.938_022_256_220_78, -0.005_578_786_307_971_25, 36.0, 20_000),
    mode(0, 2, 6.200_257_917_599_26, 0.003_150_789_764_362_51, 26.0, 20_000),
    mode(6, 0, 6.883_169_843_509_54, 0.010_681_516_634_551_3, 17.0, 20_000),
    mode(2, 2, 9.185_105_556_069_46, 0.000_190_513_551_456_306, 46.0, 34_000),
];

/// Hop length at one g over the threshold (share of the radius), and the hops a grain may make.
const HOP: f64 = 0.05;
const STEPS: usize = 400;
/// The drive rises by this share while the figure forms, as a demonstrator turns it up: the still
/// strip closes in and the grains at its edges are thrown once more, so a bar is densest in its
/// middle.
const RISE: f64 = 1.0;
/// Grains stay this far on the plate: they bounce off the lip.
const RIM: f64 = 0.985;
/// Half the widest bar of the Toronto plate. A grain that stops outside its bar ([`Shape::reach`])
/// is sown again, at most so many times.
const OFF_LINE: f64 = 0.014;
const ROUNDS: usize = 16;
/// Radial steps of the table of a mode's shape.
const TABLE: usize = 2048;
/// Grains of each figure that fly when a gear change throws the sand: [`SECTORS`] sectors of
/// equal count, each sorted from the centre outwards, so grain i of one figure lies near grain i of
/// any other.
pub const POOL: usize = 2_400;
const SECTORS: usize = 48;

/// Bessel series: J_m(x) for `sign` -1, I_m(x) for `sign` +1, exact to f64 for the λ in use.
fn bessel(m: u32, x: f64, sign: f64) -> f64 {
    let half = 0.5 * x;
    let mut term = (1..=m).fold(1.0, |t, k| t * half / f64::from(k));
    let q = sign * half * half;
    let mut sum = term;
    for k in 1..80u32 {
        term *= q / (f64::from(k) * f64::from(k + m));
        sum += term;
        if term.abs() < 1e-18 * sum.abs().max(1e-300) {
            break;
        }
    }
    sum
}

/// SplitMix64: small and deterministic, so every run settles the same sand.
struct Rng(u64);

impl Rng {
    /// The stream of grain `grain` of figure `figure`: a grain lands on the same spot however
    /// many others are sown.
    fn of(figure: usize, grain: usize) -> Self {
        let mut r = Self((figure as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03) ^ (grain as u64) << 20);
        r.0 = r.next();
        r
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// A mode's shape with a peak of 1, its radial part tabulated.
struct Shape {
    mode: Mode,
    radial: Vec<f64>,
    /// The nodal circles.
    circles: Vec<f64>,
    /// Inside this radius the plate never throws a grain.
    still: f64,
    /// Where the plate first swings most, counted from the centre.
    crest: f64,
}

impl Shape {
    fn new(mode: Mode) -> Self {
        let raw = |r: f64| bessel(mode.m, mode.lambda * r, -1.0) + mode.c * bessel(mode.m, mode.lambda * r, 1.0);
        let at = |i: usize| i as f64 / TABLE as f64;
        let mut radial: Vec<f64> = (0..=TABLE).map(|i| raw(at(i))).collect();
        let peak = radial.iter().fold(1e-300, |a: f64, v| a.max(v.abs()));
        for v in &mut radial {
            *v /= peak;
        }
        let circles = (1..TABLE)
            .filter(|&i| radial[i] * radial[i + 1] < 0.0)
            .map(|i| at(i) + (radial[i] / (radial[i] - radial[i + 1])) / TABLE as f64)
            .collect();
        let still = (0..=TABLE)
            .find(|&i| mode.drive * radial[i].abs() > 1.0)
            .map_or(0.0, at);
        let crest = (1..TABLE)
            .find(|&i| radial[i].abs() > radial[i + 1].abs() && radial[i].abs() >= radial[i - 1].abs())
            .map_or(1.0, at);
        Self {
            mode,
            radial,
            circles,
            still,
            crest,
        }
    }

    /// The radial part of W.
    fn swing(&self, r: f64) -> f64 {
        let t = (r * TABLE as f64).clamp(0.0, TABLE as f64 - 1e-9);
        let i = t as usize;
        self.radial[i] + (self.radial[i + 1] - self.radial[i]) * (t - i as f64)
    }

    /// How far from its line a bar reaches at radius `r`. Towards the centre the plate shakes less
    /// and less, so the still strip along a spoke opens like a fan and the sand gets too thin to
    /// make a bar. On the Toronto plate (14 spokes) the bar is widest where the strip has grown to
    /// 0.028 R and has run out where it is half as wide again.
    fn reach(&self, r: f64) -> f64 {
        if self.mode.m == 0 || r >= self.crest {
            return OFF_LINE;
        }
        let beat = self.mode.drive * (1.0 + RISE) * f64::from(self.mode.m) * self.swing(r).abs();
        let strip = r.max(1e-3) / beat.max(1e-9) / OFF_LINE;
        OFF_LINE * (3.0 - 2.0 * strip).clamp(0.0, 1.0)
    }

    /// True where a grain belongs to a bar.
    fn holds(&self, p: [f64; 2]) -> bool {
        self.off_line(p) <= self.reach(p[0].hypot(p[1]))
    }

    /// W at a spot of the unit disc, x to the right and y towards the driver.
    fn w(&self, p: [f64; 2]) -> f64 {
        self.swing(p[0].hypot(p[1])) * (f64::from(self.mode.m) * p[1].atan2(p[0])).cos()
    }

    /// How far a spot lies from the nearest nodal line.
    fn off_line(&self, p: [f64; 2]) -> f64 {
        let r = p[0].hypot(p[1]);
        let ring = self.circles.iter().map(|c| (c - r).abs()).fold(f64::MAX, f64::min);
        if self.mode.m == 0 {
            return ring;
        }
        let turns = f64::from(self.mode.m) * p[1].atan2(p[0]) / PI - 0.5;
        let angle = (turns - turns.round()).abs() * PI / f64::from(self.mode.m);
        ring.min(r * angle.sin())
    }

    /// Sows one grain where the plate throws and follows it until it lies still.
    fn settle(&self, rng: &mut Rng) -> [f64; 2] {
        let mut p = [0.0; 2];
        for _ in 0..=ROUNDS {
            let (inner, outer) = (self.still * self.still, RIM * RIM);
            let r = (inner + (outer - inner) * rng.unit()).sqrt();
            let a = rng.unit() * TAU;
            p = [r * a.cos(), r * a.sin()];
            for step in 0..STEPS {
                let beat = self.mode.drive * self.w(p).abs();
                if beat * (1.0 + RISE) <= 1.0 {
                    break;
                }
                let beat = beat * (1.0 + RISE * step as f64 / (STEPS - 1) as f64);
                if beat <= 1.0 {
                    continue;
                }
                let hop = HOP * (beat - 1.0).sqrt();
                let to = rng.unit() * TAU;
                p = [p[0] + hop * to.cos(), p[1] + hop * to.sin()];
                let r = p[0].hypot(p[1]);
                if r > RIM {
                    let back = (2.0 * RIM - r).max(0.0) / r;
                    p = [p[0] * back, p[1] * back];
                }
            }
            if self.holds(p) {
                break;
            }
        }
        p
    }
}

/// Where every grain of figure `k` ([`MODES`]) lies on the unit disc.
pub fn figure(k: usize) -> Vec<[f32; 2]> {
    let Some(&mode) = MODES.get(k) else {
        return Vec::new();
    };
    let shape = Shape::new(mode);
    (0..mode.grains)
        .map(|i| shape.settle(&mut Rng::of(k, i)).map(|v| v as f32))
        .collect()
}

/// The grains of a figure that fly, in an order all figures share (see [`POOL`]).
pub fn pool(grains: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut picked: Vec<[f32; 2]> = grains.iter().take(POOL).copied().collect();
    picked.sort_by(|a, b| a[1].atan2(a[0]).total_cmp(&b[1].atan2(b[0])));
    for sector in picked.chunks_mut(POOL / SECTORS) {
        sector.sort_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
    }
    picked
}

/// The first bytes of the grains file, then the number of figures and of grains in each (u16).
pub const MAGIC: [u8; 4] = *b"CRF1";

/// The flying grains of every figure as the cluster reads them: [`MAGIC`], the two counts, then x
/// and y of each grain as little-endian i16, 32767 being the plate's radius.
pub fn grains_file(figures: &[Vec<[f32; 2]>]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend((figures.len() as u16).to_le_bytes());
    out.extend((POOL as u16).to_le_bytes());
    for grains in figures {
        for p in pool(grains) {
            for v in p {
                out.extend(((v * 32_767.0).round() as i16).to_le_bytes());
            }
        }
    }
    out
}

/// A grain's diameter in 4K px: 0.4 mm on a plate 24 cm across, medium sand.
const GRAIN: f32 = 2.0;
/// The steps a falling grain may roll off the heap, and their length in px.
const ROLL: usize = 60;
const STEP: f32 = 0.3;
/// The lamps of the plate that the sand sees, as azimuth (clockwise from 3 o'clock on the screen),
/// elevation and strength: the key behind the plate on the left, the strip across from it in
/// front, the one on the right, and a soft box over the driver; then the sky. The black plate
/// mirrors the soft box away from the driver, so only the sand shows it: without it a ridge that
/// runs from left to right turns its dark side to the driver.
const LAMPS: [([f32; 2], f32); 4] = [
    ([-135.0, 38.0], 1.0),
    ([45.0, 14.0], 0.5),
    ([-40.0, 18.0], 0.3),
    ([90.0, 40.0], 1.0),
];
const SKY: f32 = 0.6;
/// A lamp is a soft box this many degrees from its middle to its edge.
const SOFT: f32 = 12.0;
/// Quartz grains are broken, not round: the share of a grain's own facet in where it faces, and
/// how much their brightness differs, 95th over 5th percentile.
const FACET: f32 = 0.25;
const SPREAD: f32 = 1.5;
/// Keeps the 95th percentile of the lit px under 0.667 (0.20 of the cluster's 0.30); above
/// `KNEE` the light rolls off towards 1, the brightest glint.
const LIGHT: f32 = 0.425;
const KNEE: f32 = 0.7;
/// Sub-pixels to a px, each way.
const FINE: usize = 4;

/// What a picture of the sand is lit by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// The plate's lamps ([`LAMPS`]).
    Studio,
    /// The lit cells of the lip alone, all round.
    Ring,
}

/// The directions the ring's light is summed over, and what dry quartz gives back of the light
/// that falls on it.
const WAYS: usize = 24;
const QUARTZ: f32 = 0.55;
/// The light of a grain, as a share of the cells' own, that the ring's picture holds as 1. A real
/// lamp is many times brighter than the sand it lights; the screen shows both within its range, so
/// the sand gets more of the light than its share.
const RING_FULL: f32 = 0.10;

/// The angles a figure is drawn at, in degrees from rest. The cluster takes the one nearest to
/// what the lateral force asks for and mirrors it for the other side. A figure of rings alone
/// looks the same at every angle, so it has one picture.
pub const LEANS: [f32; 3] = [0.0, 10.0, 20.0];
/// Pictures side by side on a view's sheet.
const COLUMNS: usize = 3;

/// The pictures of a sheet in their order, three to a row: figure and angle.
fn cells() -> impl Iterator<Item = (usize, f32)> {
    MODES.iter().enumerate().flat_map(|(k, md)| {
        let angles = if md.m == 0 { 1 } else { LEANS.len() };
        LEANS.iter().take(angles).map(move |&lean| (k, lean))
    })
}

/// The pictures of the sheet that the ring lights: the figure of the shift and the limiter's. All
/// its cells are lit in those two states only.
fn flooded() -> impl Iterator<Item = (usize, f32)> {
    cells().filter(|(k, _)| *k >= MODES.len() - 2)
}

/// A view's figures at 1:1, as the cluster draws them: white, with the light in the alpha.
pub fn sheet(v: &PlateView, figures: &[Vec<[f32; 2]>], glass: f32, by: By) -> Img {
    let [w, h] = frame(v);
    let cells: Vec<(usize, f32)> = match by {
        By::Studio => cells().collect(),
        By::Ring => flooded().collect(),
    };
    let rows = cells.len().div_ceil(COLUMNS);
    let mut out = Img::from_fn(w * COLUMNS, h * rows, 4, |_, _| [1.0, 1.0, 1.0, 0.0]);
    for (i, (k, lean)) in cells.into_iter().enumerate() {
        let Some(grains) = figures.get(k) else {
            continue;
        };
        let im = picture(v, k, grains, lean, glass, by);
        for y in 0..h {
            for x in 0..w {
                out.set(i % COLUMNS * w + x, i / COLUMNS * h + y, 3, im.get(x, y, 0));
            }
        }
    }
    out
}

/// The sand of a figure lying on a view's plate: each grain's middle in px round the plate's
/// centre, the third number being its height.
struct Heap {
    half: f32,
    side: usize,
    cells: Vec<Vec<u32>>,
    grains: Vec<[f32; 3]>,
}

impl Heap {
    /// Drops the grains one by one where [`figure`] laid them. Each rolls off those before it until
    /// it lies in a hollow or would leave its bar: so a bar is a ridge, not a stripe.
    fn new(v: &PlateView, k: usize, grains: &[[f32; 2]]) -> Self {
        let half = v.r + 2.0 * GRAIN;
        let side = (2.0 * half / GRAIN).ceil() as usize + 1;
        let mut heap = Self {
            half,
            side,
            cells: vec![Vec::new(); side * side],
            grains: Vec::with_capacity(grains.len()),
        };
        let shape = MODES.get(k).map(|md| Shape::new(*md));
        let holds = |at: [f32; 2]| {
            shape
                .as_ref()
                .is_some_and(|s| s.holds(at.map(|x| f64::from(x / v.r))) && at[0].hypot(at[1]) < RIM as f32 * v.r)
        };
        for p in grains {
            let mut at = p.map(|x| x * v.r);
            let (mut z, mut on) = heap.rest(at);
            for _ in 0..ROLL {
                let Some(under) = on else {
                    break;
                };
                let away = (at[1] - under[1]).atan2(at[0] - under[0]);
                let lowest = [0.0, 1.0, -1.0]
                    .into_iter()
                    .map(|side: f32| {
                        let (sin, cos) = (away + side).sin_cos();
                        let to = [at[0] + STEP * cos, at[1] + STEP * sin];
                        (to, heap.rest(to))
                    })
                    .filter(|(to, _)| holds(*to))
                    .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0));
                match lowest {
                    Some((to, (lower, next))) if lower < z - 0.02 => (at, z, on) = (to, lower, next),
                    _ => break,
                }
            }
            let cell = heap.cell(at[1]) * side + heap.cell(at[0]);
            heap.cells[cell].push(heap.grains.len() as u32);
            heap.grains.push([at[0], at[1], z]);
        }
        heap
    }

    fn cell(&self, x: f32) -> usize {
        (((x + self.half) / GRAIN).max(0.0) as usize).min(self.side - 1)
    }

    /// How high a grain would lie at a spot, and the grain it would lean on.
    fn rest(&self, at: [f32; 2]) -> (f32, Option<[f32; 2]>) {
        let (cx, cy) = (self.cell(at[0]), self.cell(at[1]));
        let (mut z, mut on) = (0.5 * GRAIN, None);
        for y in cy.saturating_sub(1)..=(cy + 1).min(self.side - 1) {
            for x in cx.saturating_sub(1)..=(cx + 1).min(self.side - 1) {
                for &j in &self.cells[y * self.side + x] {
                    let q = self.grains[j as usize];
                    let gap = GRAIN * GRAIN - (q[0] - at[0]).powi(2) - (q[1] - at[1]).powi(2);
                    if gap > 0.0 && q[2] + gap.sqrt() > z {
                        (z, on) = (q[2] + gap.sqrt(), Some([q[0], q[1]]));
                    }
                }
            }
        }
        (z, on)
    }

    /// The highest sand over each px of the plate.
    fn tops(&self) -> Vec<f32> {
        let side = self.side * GRAIN as usize;
        let mut tops = vec![0.0_f32; side * side];
        for g in &self.grains {
            let (x, y) = ((g[0] + self.half) as usize, (g[1] + self.half) as usize);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                if let Some(t) = tops.get_mut((y + dy).min(side - 1) * side + (x + dx).min(side - 1)) {
                    *t = t.max(g[2] + 0.5 * GRAIN);
                }
            }
        }
        tops
    }

    /// The angle in degrees up to which other sand hides the room from a grain towards `az`.
    fn horizon(&self, tops: &[f32], g: [f32; 3], az: f32) -> f32 {
        let side = self.side * GRAIN as usize;
        let (sin, cos) = az.sin_cos();
        let steepest = (2..16).fold(0.0_f32, |up, s| {
            let s = s as f32;
            let x = ((g[0] + s * cos + self.half).max(0.0) as usize).min(side - 1);
            let y = ((g[1] + s * sin + self.half).max(0.0) as usize).min(side - 1);
            up.max((tops[y * side + x] - g[2]) / s)
        });
        steepest.atan().to_degrees()
    }

    /// The light of the lip's cells on a grain: from every side, as high as the light guides stand
    /// there over the grain and over the sand before it. Direction (on the heap's own axes) and
    /// strength, the cells' light being 1.
    fn ring(&self, v: &PlateView, tops: &[f32], g: [f32; 3]) -> Vec<([f32; 3], f32)> {
        let r = v.r + LIP_DR - 0.5 * GUIDE_T;
        let step = std::f32::consts::TAU / WAYS as f32;
        (0..WAYS)
            .map(|i| {
                let az = i as f32 * step;
                let along = g[0] * az.cos() + g[1] * az.sin();
                let far = (along * along + r * r - g[0] * g[0] - g[1] * g[1]).max(0.0).sqrt() - along;
                let up = |z: f32| ((z - g[2]) / far.max(1.0)).atan();
                let foot = up(GUIDE_FOOT).max(self.horizon(tops, g, az).to_radians());
                let top = up(v.lip_height() - GUIDE_TOP);
                let el = 0.5 * (foot + top);
                (
                    [az.cos() * el.cos(), az.sin() * el.cos(), el.sin()],
                    (top - foot).max(0.0) * step * QUARTZ * std::f32::consts::FRAC_1_PI,
                )
            })
            .collect()
    }
}

/// One figure as the driver sees it, turned by `lean` degrees on the plate: linear light over
/// black, 1 being the brightest glint. The sand lies in ridges ([`Heap`]) under the plate's lamps;
/// every grain is a ball with a facet of its own, seen at the view's tilt. `glass` is what the
/// front of the lip lets through.
pub fn picture(v: &PlateView, k: usize, grains: &[[f32; 2]], lean: f32, glass: f32, by: By) -> Img {
    let (sin_t, cos_t) = v.tilt_deg.to_radians().sin_cos();
    let [w, h] = frame(v);
    let turn = lean.to_radians();
    let (sin, cos) = turn.sin_cos();
    let heap = Heap::new(v, k, grains);
    let tops = heap.tops();
    let (fw, fh) = (w * FINE, h * FINE);
    let mut light = vec![0.0_f32; fw * fh];
    let mut near = vec![f32::MIN; fw * fh];
    for (i, g) in heap.grains.iter().enumerate() {
        let at = [g[0] * cos - g[1] * sin, g[0] * sin + g[1] * cos];
        let seen = [at[0], at[1] * cos_t - g[2] * sin_t];
        let Some(through) = before(v, at, seen[1], glass) else {
            continue;
        };
        let mut rng = Rng::of(100 + k, i);
        let normal = (-2.0 * (1.0 - rng.unit()).ln()).sqrt() * (TAU * rng.unit()).cos();
        let full = match by {
            By::Studio => LIGHT,
            By::Ring => 1.0 / RING_FULL,
        };
        let own = (SPREAD.ln() / 3.29 * normal as f32).exp() * through * full;
        let facet = {
            let (z, a) = (2.0 * rng.unit() as f32 - 1.0, rng.unit() as f32 * std::f32::consts::TAU);
            let flat = (1.0 - z * z).max(0.0).sqrt();
            [flat * a.cos(), flat * a.sin(), z]
        };
        let (lamps, sky) = match by {
            By::Studio => {
                let lamps = LAMPS.map(|([az, el], power)| {
                    let (az, el) = (az.to_radians(), el.to_radians());
                    let hidden = heap.horizon(&tops, *g, az - turn);
                    let open = ((el.to_degrees() + SOFT - hidden) / (2.0 * SOFT)).clamp(0.0, 1.0);
                    ([az.cos() * el.cos(), az.sin() * el.cos(), el.sin()], power * open)
                });
                let open: f32 = (0..8)
                    .map(|a| a as f32 * std::f32::consts::FRAC_PI_4)
                    .map(|az| 1.0 - heap.horizon(&tops, *g, az).to_radians().sin())
                    .sum();
                (lamps.to_vec(), SKY / 8.0 * open)
            }
            By::Ring => {
                let turned = |([x, y, z], power): ([f32; 3], f32)| ([x * cos - y * sin, x * sin + y * cos, z], power);
                (heap.ring(v, &tops, *g).into_iter().map(turned).collect(), 0.0)
            }
        };
        let r = 0.5 * GRAIN * (0.8 + 0.4 * rng.unit() as f32) * FINE as f32;
        let (cx, cy) = (
            (seen[0] + w as f32 * 0.5) * FINE as f32,
            (seen[1] + h as f32 * 0.5) * FINE as f32,
        );
        let depth = (at[1] * sin_t + g[2] * cos_t) * FINE as f32;
        for y in (cy - r).max(0.0) as usize..((cy + r).max(0.0) as usize + 1).min(fh) {
            for x in (cx - r).max(0.0) as usize..((cx + r).max(0.0) as usize + 1).min(fw) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
                let up = 1.0 - dx * dx - dy * dy;
                if up <= 0.0 || depth + up.sqrt() * r <= near[y * fw + x] {
                    continue;
                }
                near[y * fw + x] = depth + up.sqrt() * r;
                // The ball's normal on the plate's axes, bent towards the grain's own facet.
                let ball = [dx, dy * cos_t + up.sqrt() * sin_t, up.sqrt() * cos_t - dy * sin_t];
                let n: [f32; 3] = std::array::from_fn(|c| ball[c] * (1.0 - FACET) + facet[c] * FACET);
                let len = n.iter().map(|c| c * c).sum::<f32>().sqrt().max(1e-3);
                let lit: f32 = lamps
                    .iter()
                    .map(|(to, power)| power * (n.iter().zip(to).map(|(a, b)| a * b).sum::<f32>() / len).max(0.0))
                    .sum();
                light[y * fw + x] = own * (lit + sky * (0.5 + 0.5 * n[2] / len));
            }
        }
    }
    let share = 1.0 / (FINE * FINE) as f32;
    Img::from_fn(w, h, 1, |x, y| {
        let sum: f32 = (0..FINE * FINE)
            .map(|i| light[(y * FINE + i / FINE) * fw + x * FINE + i % FINE])
            .sum();
        let l = sum * share;
        let over = (l - KNEE).max(0.0) / (1.0 - KNEE);
        [l.min(KNEE) + (1.0 - KNEE) * (1.0 - (-over).exp()), 0.0, 0.0, 0.0]
    })
}

/// How much of a grain's light reaches the driver: `at` is its spot on the plate in px round the
/// centre, `y` its height on the screen. None where the nut stands on it or before it, `glass`
/// through the front of the lip, all of it elsewhere.
fn before(v: &PlateView, at: [f32; 2], y: f32, glass: f32) -> Option<f32> {
    let (sin, cos) = v.tilt_deg.to_radians().sin_cos();
    let x = at[0];
    if x.hypot(at[1]) <= WASHER[1] + 1.5 {
        return None;
    }
    // Behind the nut: its body and its cap, each up to the far edge of its top.
    let body = WASHER[2] + NUT[1];
    for (r, top) in [(NUT[0], body), (CAP[0], body + CAP[1] + CAP_COLLAR)] {
        if at[1] < 0.0 && x.abs() < r && -y <= top * sin + (r * r - x * x).sqrt() * cos {
            return None;
        }
    }
    let lip = v.r + LIP_DR + LIP_T * 0.5;
    let front = (lip * lip - x * x).max(0.0).sqrt() * cos - v.lip_h;
    Some(if at[1] > 0.0 && y >= front { glass } else { 1.0 })
}

/// The size of a figure's picture at 1:1, centred on the plate: the plate and 4 px round it.
pub fn frame(v: &PlateView) -> [usize; 2] {
    let cos = v.tilt_deg.to_radians().cos();
    [v.r, v.r * cos].map(|half| 2 * (half + 4.0).ceil() as usize)
}

#[cfg(test)]
mod tests {
    use super::super::VIEWS;
    use super::*;

    /// The free-edge moment and shear of a mode at the rim, over the size of their terms.
    fn edge(m: u32, lambda: f64, c: f64) -> [f64; 2] {
        const NU: f64 = 0.30;
        let m2 = f64::from(m * m);
        let mut sums = [0.0; 2];
        let mut size = [0.0_f64; 2];
        for (sign, share) in [(-1.0, 1.0), (1.0, c)] {
            let f = share * bessel(m, lambda, sign);
            let below = if m == 0 {
                sign * bessel(1, lambda, sign)
            } else {
                0.5 * (bessel(m - 1, lambda, sign) + sign * bessel(m + 1, lambda, sign))
            };
            let slope = share * lambda * below;
            let laplace = sign * lambda * lambda * f;
            let laplace_slope = sign * lambda * lambda * slope;
            for (i, term) in [
                laplace - (1.0 - NU) * (slope - m2 * f),
                laplace_slope - (1.0 - NU) * m2 * (slope - f),
            ]
            .into_iter()
            .enumerate()
            {
                sums[i] += term;
                size[i] += term.abs();
            }
        }
        [sums[0].abs() / size[0], sums[1].abs() / size[1]]
    }

    #[test]
    fn every_figure_is_a_mode_of_the_free_plate() {
        for md in MODES {
            let [moment, shear] = edge(md.m, md.lambda, md.c);
            assert!(moment < 1e-9 && shear < 1e-9, "{md:?}: {moment:e} {shear:e}");
            assert_eq!(Shape::new(md).circles.len(), md.n as usize, "{md:?}");
        }
        // The limiter's figure: λ² 84.366, circles at 0.560 and 0.888 R.
        let two_two = Shape::new(MODES[9]);
        assert!((MODES[9].lambda * MODES[9].lambda - 84.366).abs() < 1e-3);
        for (c, r) in two_two.circles.iter().zip([0.560_363, 0.887_525]) {
            assert!((c - r).abs() < 1e-5, "{c}");
        }
        assert!(!MODES[..9].iter().any(|md| (md.m, md.n) == (2, 2)));
    }

    #[test]
    fn a_figure_is_single_bars_with_nothing_beside_them() {
        for (k, md) in MODES.iter().enumerate() {
            let shape = Shape::new(*md);
            let grains = figure(k);
            assert_eq!(grains.len(), md.grains);
            let spots: Vec<[f64; 2]> = grains.iter().map(|p| p.map(f64::from)).collect();
            let off: Vec<f64> = spots.iter().map(|p| shape.off_line(*p)).collect();
            let far = spots.iter().filter(|p| !shape.holds(**p)).count() as f64 / off.len() as f64;
            assert!(far <= 0.03, "{md:?}: {far} of the grains lie outside the bars");
            // Densest on the line itself, not along its two edges.
            let share = |lo: f64, hi: f64| {
                off.iter().filter(|d| (lo..hi).contains(*d)).count() as f64 / off.len() as f64 / (hi - lo)
            };
            let (middle, edge) = (share(0.0, 0.004), share(0.008, 0.012));
            // How wide the bars are at a radius: the middle grain's distance from its line.
            let radius = |p: &[f64; 2]| p[0].hypot(p[1]);
            let within = |lo: f64, hi: f64| {
                let mut d: Vec<f64> = spots
                    .iter()
                    .zip(&off)
                    .filter(|(p, _)| (lo..hi).contains(&radius(p)))
                    .map(|(_, d)| *d)
                    .collect();
                d.sort_by(f64::total_cmp);
                (d.len(), d.get(d.len() / 2).copied().unwrap_or(0.0))
            };
            let profile: Vec<(usize, f64)> = (6..20)
                .map(|i| within(i as f64 * 0.05, (i + 1) as f64 * 0.05))
                .collect();
            println!(
                "({},{}) far {far:.4} density at the line {middle:.1}, at the edge {edge:.1}; grains and half width from 0.30 R: {}",
                md.m,
                md.n,
                profile.iter().map(|(n, d)| format!("{n}/{d:.4}")).collect::<Vec<_>>().join(" ")
            );
            assert!(middle > 1.4 * edge, "{md:?}: {middle} on the line, {edge} at its edge");
            assert!(grains.iter().all(|p| f64::from(p[0].hypot(p[1])) <= RIM + 1e-6));
            // No pile against the lip.
            let (last, before) = (within(RIM - 0.01, RIM + 1e-6).0, within(RIM - 0.04, RIM - 0.01).0);
            assert!(
                last as f64 <= 0.55 * before.max(20) as f64,
                "{md:?}: {last} at the lip, {before} before it"
            );
            if md.n == 0 {
                // A spindle: narrow at the rim, widest further in, and bare towards the centre.
                let widest = profile.iter().map(|(_, d)| *d).fold(0.0, f64::max);
                assert!(within(0.95, 1.0).1 < 0.6 * widest, "{md:?}: {profile:?}");
                let bare = (0..100)
                    .map(|i| i as f64 * 0.01)
                    .take_while(|r| shape.reach(*r) == 0.0)
                    .count();
                println!("  bare to 0.{bare:02} R");
                assert!(
                    within(0.0, bare as f64 * 0.01).0 as f64 <= 0.01 * off.len() as f64,
                    "{md:?} at {bare}"
                );
            }
        }
    }

    #[test]
    fn a_bar_is_a_ridge_of_sand() {
        for v in &VIEWS {
            for k in [0, 1, 8, 9] {
                let heap = Heap::new(v, k, &figure(k));
                let mut high: Vec<f32> = heap.grains.iter().map(|g| g[2] / GRAIN + 0.5).collect();
                high.sort_by(f32::total_cmp);
                let (half, most) = (high[high.len() / 2], high[high.len() - 1]);
                println!(
                    "{} figure {k}: {half:.1} grains high in the middle, {most:.1} at most",
                    v.name
                );
                assert!(
                    half > 1.0 && (2.0..9.0).contains(&most),
                    "{} {k}: {half} {most}",
                    v.name
                );
            }
        }
    }

    #[test]
    fn the_light_of_the_sand_is_the_same_in_every_figure() {
        for v in &VIEWS {
            for k in 0..MODES.len() {
                let im = picture(v, k, &figure(k), 0.0, 1.0, By::Studio);
                let mut lit: Vec<f32> = im.data.iter().copied().filter(|l| *l > 0.05).collect();
                lit.sort_by(f32::total_cmp);
                let at = |q: f32| lit[(q * (lit.len() - 1) as f32) as usize];
                println!(
                    "{} figure {k}: p5 {:.3} p50 {:.3} p95 {:.3} max {:.3}, {} px",
                    v.name,
                    at(0.05),
                    at(0.5),
                    at(0.95),
                    at(1.0),
                    lit.len()
                );
                assert!((0.5..0.667).contains(&at(0.95)), "{} {k}: {}", v.name, at(0.95));
                assert!(at(1.0) <= 1.0);
            }
        }
    }

    #[test]
    fn a_grain_is_as_high_as_it_is_wide_and_stays_off_the_nut() {
        for v in &VIEWS {
            let [w, h] = frame(v);
            let im = picture(v, 0, &[[0.5, -0.3]], 0.0, 0.44, By::Studio);
            let lit: Vec<(usize, usize)> = (0..w * h)
                .map(|i| (i % w, i / w))
                .filter(|&(x, y)| im.get(x, y, 0) > 0.05)
                .collect();
            let span = |of: fn(&(usize, usize)) -> usize| {
                let (lo, hi) = (lit.iter().map(of).min(), lit.iter().map(of).max());
                hi.unwrap_or(0) - lo.unwrap_or(0) + 1
            };
            assert!(span(|p| p.0).abs_diff(span(|p| p.1)) <= 1, "{}: {lit:?}", v.name);
            // On the washer and behind the nut there is no sand; before the rim the glass takes its share.
            let on = |y: f32| before(v, [0.0, y], y * v.tilt_deg.to_radians().cos(), 0.44);
            assert_eq!((on(0.0), on(-50.0)), (None, None));
            assert_eq!((on(0.97 * v.r), on(-0.97 * v.r)), (Some(0.44), Some(1.0)));
        }
    }

    #[test]
    fn the_ring_lights_the_outer_ends_of_the_bars() {
        for v in &VIEWS {
            let [w, h] = frame(v);
            let cos = v.tilt_deg.to_radians().cos();
            for k in [8, 9] {
                let im = picture(v, k, &figure(k), 0.0, 1.0, By::Ring);
                let mut rings = [(0.0_f32, 0usize); 3];
                for y in 0..h {
                    for x in 0..w {
                        let l = im.get(x, y, 0);
                        let at = [x as f32 - w as f32 * 0.5, (y as f32 - h as f32 * 0.5) / cos].map(|c| c / v.r);
                        let r = at[0].hypot(at[1]);
                        // Left and right of the plate only, where a ridge's height hardly moves it.
                        if l > 0.004 && at[0].abs() > 0.6 * r {
                            let zone = [0.7, 0.9].iter().filter(|e| r > **e).count();
                            rings[zone] = (rings[zone].0 + l, rings[zone].1 + 1);
                        }
                    }
                }
                let mean = rings.map(|(sum, n)| sum / n.max(1) as f32);
                let max = im.data.iter().copied().fold(0.0, f32::max);
                println!("{} figure {k}: {mean:.3?}, max {max:.3}", v.name);
                assert!(mean[2] > mean[1] && mean[1] > mean[0], "{} {k}: {mean:?}", v.name);
                assert!(mean[2] > 2.5 * mean[0], "{} {k}: {mean:?}", v.name);
                assert!((0.7..=1.0).contains(&max), "{} {k}: {max}", v.name);
            }
        }
    }

    /// The ten figures of both views at 1:1, for the eye: `CRF_SHEET=<folder> cargo test ... sheet`.
    #[test]
    fn a_sheet_of_every_figure_on_request() {
        let Some(dir) = std::env::var_os("CRF_SHEET").map(std::path::PathBuf::from) else {
            return;
        };
        for v in &VIEWS {
            let [w, h] = frame(v);
            let mut sheet = Img::from_fn(w * 2 + 16, (h + 16) * 5, 1, |_, _| [0.0; 4]);
            for k in 0..MODES.len() {
                let im = picture(v, k, &figure(k), 0.0, 0.44, By::Studio);
                sheet.paste(&im, (k % 2) * (w + 16), (k / 2) * (h + 16));
            }
            // The cluster shows a grain's 1 at 0.30 linear.
            for v in &mut sheet.data {
                *v = crate::img::srgb_encode(*v * 0.30);
            }
            crate::img::save_png(&sheet, &dir.join(format!("sand_{}.png", v.name)), false, true).unwrap();
        }
    }

    #[test]
    fn a_sheet_holds_every_figure_at_every_angle_once() {
        let all: Vec<(usize, f32)> = cells().collect();
        // Eight figures with spokes at three angles, two of rings alone.
        assert_eq!(all.len(), 8 * 3 + 2);
        assert_eq!((all[0], all[3], all[4]), ((0, 0.0), (1, 0.0), (2, 0.0)));
        let lit: Vec<(usize, f32)> = flooded().collect();
        assert_eq!(lit, [(8, 0.0), (8, 10.0), (8, 20.0), (9, 0.0), (9, 10.0), (9, 20.0)]);
        for v in &VIEWS {
            let [w, h] = frame(v);
            assert!(
                w * COLUMNS <= 8192 && h * all.len().div_ceil(COLUMNS) <= 8192,
                "{}",
                v.name
            );
        }
        // Mirrored, a figure leaning one way is the figure leaning the other way.
        let shape = Shape::new(MODES[2]);
        let at = |x: f64, y: f64, lean: f64| {
            let (sin, cos) = lean.to_radians().sin_cos();
            shape.w([x * cos + y * sin, y * cos - x * sin]).abs()
        };
        assert!((at(0.6, 0.3, 20.0) - at(-0.6, 0.3, -20.0)).abs() < 1e-9);
    }

    #[test]
    fn a_grain_lands_on_the_same_spot_every_time_and_the_file_holds_it() {
        let figures: Vec<Vec<[f32; 2]>> = [4, 8].iter().map(|&k| figure(k)).collect();
        assert_eq!(figures[0], figure(4));
        let bytes = grains_file(&figures);
        assert_eq!(bytes.len(), 8 + 2 * POOL * 4);
        assert_eq!(&bytes[..4], &MAGIC);
        // The pools share one order: grain i of a figure lies on the same side of the plate as
        // grain i of another, so a thrown grain never crosses the whole plate.
        let (a, b) = (pool(&figures[0]), pool(&figures[1]));
        let mut way: Vec<f32> = a
            .iter()
            .zip(&b)
            .map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]))
            .collect();
        way.sort_by(f32::total_cmp);
        let (half, most) = (way[POOL / 2], way[POOL * 9 / 10]);
        println!("a thrown grain's way: {half:.2} R in the middle, {most:.2} R at the 90th percentile");
        assert!(half < 0.25 && most < 0.5, "{half} {most}");
    }
}
