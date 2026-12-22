//! The sail film of Star Sail Origami, without files or Blender: the fold steps in the dash's own
//! px, the light the film mirrors, and the grade that turns the Cycles renders into the runtime
//! sheet.
//!
//! Screen axes throughout: x right, y down, z toward the viewer; angles in degrees where the name
//! says so. The geometry repeats `star_sail_origami::{COCKPIT, FILM_*}` and `miura::dims` of
//! `fh6-clusters`.
use crate::img::{self, Img};
use crate::procedural::pnoise;

/// Panels per wing, the facet side across the sheet, and the wing's root and span (cockpit px).
pub const PANELS: usize = 12;
pub const SIDE: f64 = 70.0;
pub const ROOT: f64 = 40.0;
pub const SPAN: f64 = 640.0;
/// The sector angle of the Miura fold.
const GAMMA: f64 = std::f64::consts::FRAC_PI_3;
/// Fold steps, in equal steps of the fold angle from [`FOLDED_DEG`] (step 0) to flat.
pub const STEPS: usize = 32;
pub const FOLDED_DEG: f64 = 80.0;
/// Folded past these angles (deg) the panels press the film's wrinkles down, to this share of their
/// height when packed.
const PACKED_DEG: [f64; 2] = [46.0, 74.0];
const PACKED: f64 = 0.55;
/// Below this fold angle the film pulls taut, down to this share of its wrinkles' height when flat.
const TAUT_FROM_DEG: f64 = 32.0;
const TAUT_FLAT: f64 = 0.62;
/// One wing at one step: the cell's size in px, and the cells in a row of the sheet.
pub const CELL: [usize; 2] = [664, 184];
pub const COLS: usize = 6;
/// Samples per px of a render.
pub const SS: usize = 3;

/// A facet's tone by the design (board R2): the fill and the share of the rest light (azimuth -135
/// deg, elevation 40 deg).
const FILL: [f64; 2] = [0.02, 0.12];
const LIGHT: [f64; 3] = [-0.541_675, -0.541_675, 0.642_788];

/// How far a facet's gain may go to reach its tone, and the share of the tone laid under its
/// reflections, so that no crease falls to pure black.
const GAIN: [f64; 2] = [0.2, 12.0];
const LIFT: f32 = 0.04;
/// Highlights roll off from the knee to the peak. The dash relights the film by up to 1.15, which
/// keeps it under 0.35.
const KNEE: f32 = 0.12;
pub const PEAK: f32 = 0.30;
/// At most this much of the light may pass the 95th percentile of a step.
pub const P95: f32 = 0.195;

type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(v: V3) -> V3 {
    let n = dot(v, v).sqrt().max(1e-12);
    [v[0] / n, v[1] / n, v[2] / n]
}

/// The design's tone for a surface facing `n`.
fn tone(n: V3) -> f64 {
    FILL[0] + FILL[1] * dot(n, LIGHT).max(0.0)
}

/// The sail at one fold angle: the angle (radians) and half the Miura unit cell (px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fold {
    pub theta: f64,
    h: f64,
    s: f64,
    l: f64,
    v: f64,
}

impl Fold {
    /// Film step `k`.
    pub fn at(k: usize) -> Self {
        let share = k.min(STEPS - 1) as f64 / (STEPS - 1) as f64;
        let theta = FOLDED_DEG.to_radians() * (1.0 - share);
        let b = SPAN / PANELS as f64 / GAMMA.sin();
        let (st, c, t) = (theta.sin(), theta.cos(), GAMMA.tan());
        let d = (1.0 + c * c * t * t).sqrt();
        Self {
            theta,
            h: SIDE * st * GAMMA.sin(),
            s: b * c * t / d,
            l: SIDE * (1.0 - (st * GAMMA.sin()).powi(2)).max(0.0).sqrt(),
            v: b / d,
        }
    }

    /// 1 while the sail is folded, falling to 0 as it is pulled flat (below [`TAUT_FROM_DEG`]).
    fn folded(&self) -> f64 {
        ease(self.theta.to_degrees() / TAUT_FROM_DEG)
    }

    /// How far the film's wrinkles stand up: all the way half folded, less while the packed panels
    /// press on them and once the sail is pulled flat (the limiter's lock).
    pub fn taut(&self) -> f64 {
        let [from, to] = PACKED_DEG;
        let packed = ease((self.theta.to_degrees() - from) / (to - from));
        (TAUT_FLAT + (1.0 - TAUT_FLAT) * self.folded()) * (1.0 - (1.0 - PACKED) * packed)
    }

    /// Height of a wing on screen (px).
    pub fn tall(&self) -> f64 {
        2.0 * self.l + self.v
    }

    /// The facet family under a point of a wing (`x` px outward from the centre line, `y` px down
    /// from it): `2 * (odd panel) + (lower row)`, or `None` beside the film.
    fn family(&self, x: f64, y: f64) -> Option<usize> {
        let u = (x - ROOT) / self.s;
        if !(0.0..PANELS as f64).contains(&u) {
            return None;
        }
        let odd = u as usize % 2;
        let along = u.fract();
        let rise = self.v * if odd == 0 { along } else { 1.0 - along };
        let row = (y + self.l + 0.5 * self.v - rise) / self.l;
        (0.0..2.0).contains(&row).then_some(2 * odd + row as usize)
    }

    /// How far above (upper row) or below (lower row) the viewer's axis the facets' mirrors look, in
    /// degrees: 0 when flat, almost 180 when folded.
    fn swing(&self) -> f64 {
        let n = self.normal(1.0, 0);
        (-2.0 * n[2] * n[1]).atan2(2.0 * n[2] * n[2] - 1.0).to_degrees()
    }

    /// The unit normal of a facet family on the left (`side` -1) or right (1) wing.
    fn normal(&self, side: f64, family: usize) -> V3 {
        let across = if family < 2 { side } else { -side };
        let up = if family.is_multiple_of(2) { 1.0 } else { -1.0 };
        unit([across * up * self.v * self.h, -up * self.s * self.h, self.s * self.l])
    }
}

/// Places in the panorama that the film mirrors: rows of the cloud deck (shares of its height).
pub type Deck = [f32; 2];

/// The light round the sail: broad bright and dark bands of a room, with the cloud bands of the
/// orbit panorama over them, at the design's tone for the surface that mirrors them.
///
/// The folds of the film run along the wing, so they swing the reflection up and down, and the
/// broad bands vary with that angle: a triangle wave in log light, mirrored above and below. Its
/// dark troughs are wide and its peaks come to a point, so the film is dark with bright, broken
/// creases. The lights follow the panels at [`Sky::FOLLOW`] of their swing: every panel keeps
/// that look at every fold angle, and its highlights still glide as the sail opens.
pub struct Sky {
    /// Cloud light over (swing, side), mean 1.
    clouds: Img,
}

impl Sky {
    /// The broad light that the panels look into: whole up to the first swing (deg) from its middle,
    /// gone from the second, and its level. Film that tilts further mirrors the dark round it.
    const PANE: [f64; 3] = [18.0, 31.0, 0.85];
    /// The dark round it.
    const DARK: f64 = 0.025;
    /// The key light and the sun in the pane, which light the flakes and the sharpest creases: middle
    /// and half width (deg), and light.
    const LIGHTS: [[f64; 3]; 2] = [[9.0, 5.0, 0.80], [20.0, 0.9, 2.6]];
    /// The next panes, this far apart (deg).
    const APART: f64 = 100.0;
    /// The share of the panels' swing that the lights follow.
    const FOLLOW: f64 = 0.92;
    /// The bands' lean (deg of swing per deg to the side), how far they wander (deg), and the seed.
    const LEAN: f64 = 0.12;
    const WANDER_DEG: f64 = 9.0;
    const SEED: u64 = 700_208;
    /// The clouds' contrast (gamma) and limits before it.
    const CLOUD_GAMMA: f32 = 0.75;
    const CLOUD_RANGE: [f32; 2] = [0.2, 2.4];
    /// Colour of the light above (sunlit cloud tops) and below (blue earthshine).
    const ABOVE: V3 = [1.012, 1.0, 0.98];
    const BELOW: V3 = [0.951, 1.0, 1.060];
    /// The coating's colour from one edge of a pane to the other: cyan to violet.
    const COAT: [V3; 2] = [[0.91, 1.02, 1.08], [1.05, 0.965, 1.10]];

    /// The sky with the clouds of `plate` (an sRGB panorama), read from the rows `deck`.
    pub fn new(plate: &Img, deck: Deck) -> Self {
        const W: usize = 1440;
        const H: usize = 720;
        let last = plate.c.min(3) - 1;
        let small = plate.resize(plate.w.min(2048), plate.h.min(1024), true);
        let mut clouds = Img::from_fn(W, H, 1, |x, y| {
            // Swing 0..180 deg reads down the deck, above and below from opposite sides of the globe.
            let swing = (x as f32 + 0.5) / W as f32 * 2.0 - 1.0;
            let row = deck[0] + (deck[1] - deck[0]) * swing.abs();
            let turn = if swing < 0.0 { 0.0 } else { 0.5 };
            let col = turn + (y as f32 + 0.5) / H as f32 * 0.5;
            let at = |ch: usize| small.sample(col * small.w as f32, row * small.h as f32, ch.min(last), true);
            [img::luma(at(0), at(1), at(2)), 0.0, 0.0, 0.0]
        });
        let mean = (clouds.data.iter().sum::<f32>() / clouds.data.len() as f32).max(1e-6);
        for v in &mut clouds.data {
            *v = (*v / mean)
                .clamp(Self::CLOUD_RANGE[0], Self::CLOUD_RANGE[1])
                .powf(Self::CLOUD_GAMMA);
        }
        Self { clouds }
    }

    /// The light at `swing` degrees from the middle of the nearest pane.
    fn pane(swing: f64) -> f64 {
        let d = (swing / Self::APART + 0.5).rem_euclid(1.0) * Self::APART - 0.5 * Self::APART;
        let [whole, gone, level] = Self::PANE;
        let lights: f64 = Self::LIGHTS
            .iter()
            .map(|[middle, half, light]| light * (1.0 - ease(((d - middle).abs() / half - 0.3) / 1.4)))
            .sum();
        Self::DARK + level * (1.0 - ease((d.abs() - whole) / (gone - whole))) + lights
    }

    /// The light that arrives from the unit direction `d` while the panels' mirrors look `swing`
    /// degrees up and down ([`Fold::swing`]).
    fn light(&self, d: V3, panels: f64) -> [f32; 3] {
        let swing = (-d[1]).atan2(d[2]).to_degrees();
        let side = d[0].clamp(-1.0, 1.0).asin().to_degrees();
        let wander = pnoise((swing / 90.0) as f32, (side / 56.0) as f32, 4, Self::SEED);
        let off = swing.abs() - Self::FOLLOW * panels - Self::LEAN * side + Self::WANDER_DEG * f64::from(wander);
        let level = Self::pane(off);
        let (x, y) = (
            (swing / 360.0 + 0.5) * self.clouds.w as f64,
            (side / 180.0 + 0.5) * self.clouds.h as f64,
        );
        let cloud = f64::from(self.clouds.sample(x as f32, y as f32, 0, true));
        // A mirror that shows `d` to the viewer faces half way between the two.
        let level = tone(unit([d[0], d[1], d[2] + 1.0])) * level * cloud;
        // Above to below: across the horizon, and evenly mixed straight behind the sail.
        let mut above = 1.0 / (1.0 + (-swing / 6.0).exp());
        if swing.abs() > 150.0 {
            above = 0.5 + (above - 0.5) * (180.0 - swing.abs()) / 30.0;
        }
        // One side of a wrinkle leans to cyan, the other to violet, as on the coated film.
        let coat = 0.5 + 0.5 * (off / Self::PANE[0]).clamp(-1.0, 1.0);
        std::array::from_fn(|c| {
            let tint = above * Self::ABOVE[c] + (1.0 - above) * Self::BELOW[c];
            let coat = Self::COAT[0][c] + (Self::COAT[1][c] - Self::COAT[0][c]) * coat;
            (level * tint * coat) as f32
        })
    }

    /// The whole sphere round the sail at `fold`: `h` rows of `2 * h` RGB texels in the layout of
    /// Blender's environment texture (rows from the bottom, the camera looking down -z, +y up).
    pub fn equirect(&self, fold: &Fold, h: usize) -> Vec<f32> {
        let panels = fold.swing();
        let mut out = Vec::with_capacity(6 * h * h);
        for y in 0..h {
            let (sin_e, cos_e) = (std::f64::consts::PI * ((y as f64 + 0.5) / h as f64 - 0.5)).sin_cos();
            for x in 0..2 * h {
                let (sin_a, cos_a) = (std::f64::consts::PI * (1.0 - (x as f64 + 0.5) / h as f64)).sin_cos();
                out.extend(self.light([cos_e * cos_a, -cos_e * sin_a, sin_e], panels));
            }
        }
        out
    }
}

/// The smooth step from 0 (at `q` 0) to 1 (at 1).
fn ease(q: f64) -> f64 {
    let q = q.clamp(0.0, 1.0);
    q * q * (3.0 - 2.0 * q)
}

/// Rec. 709 luminance of linear RGB.
fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The roll-off: straight up to [`KNEE`], then toward [`PEAK`] and never over it.
fn knee(y: f32) -> f32 {
    if y <= KNEE {
        y
    } else {
        KNEE + (PEAK - KNEE) * (1.0 - (-(y - KNEE) / (PEAK - KNEE)).exp())
    }
}

/// The light that [`knee`] brings to `v` (between the knee and the peak).
fn before_knee(v: f32) -> f32 {
    KNEE - (PEAK - KNEE) * (1.0 - (v - KNEE) / (PEAK - KNEE)).ln()
}

/// What the grade needs to know about one render: the gain that brings each facet family to its
/// tone, the tones, and the exposure that keeps the step under [`P95`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grade {
    gain: [f32; 4],
    tone: [f32; 4],
    pub exposure: f32,
}

/// One render (`side` -1 left, 1 right) with the fold it shows.
pub struct Shot<'a> {
    pub render: &'a Img,
    pub fold: Fold,
    pub side: f64,
}

impl Shot<'_> {
    /// The linear light of a render texel and its facet family. A texel beside the film (the bleed)
    /// takes the family of the nearest facet toward the wing's middle.
    fn texel(&self, x: usize, y: usize) -> Option<([f32; 3], usize, bool)> {
        let r = self.render;
        if r.get(x, y, 3) < 0.5 {
            return None;
        }
        let c = std::array::from_fn(|ch| img::srgb_decode(r.get(x, y, ch)));
        let (px, py) = (
            self.side * ((x as f64 + 0.5) / SS as f64 - 0.5 * CELL[0] as f64) + ROOT + 0.5 * SPAN,
            (y as f64 + 0.5) / SS as f64 - 0.5 * CELL[1] as f64,
        );
        if let Some(f) = self.fold.family(px, py) {
            return Some((c, f, true));
        }
        let end = ROOT + PANELS as f64 * self.fold.s;
        let inside = px.clamp(ROOT + 0.01, end - 0.01);
        let near = (0..=16).find_map(|i| self.fold.family(inside, py - py.signum() * f64::from(i)));
        near.map(|f| (c, f, false))
    }

    /// Measures the render.
    pub fn grade(&self) -> Grade {
        let tone: [f32; 4] = std::array::from_fn(|f| tone(self.fold.normal(self.side, f)) as f32);
        let texels = || {
            (0..self.render.h)
                .flat_map(|y| (0..self.render.w).map(move |x| (x, y)))
                .filter_map(|(x, y)| self.texel(x, y))
                .filter(|(_, _, inside)| *inside)
        };
        let (mut sum, mut n) = ([0.0_f64; 4], [0_u32; 4]);
        for (c, f, _) in texels() {
            sum[f] += f64::from(luminance(c));
            n[f] += 1;
        }
        // Folded, each facet family gets the gain that brings it to its own tone. Flat, they all face
        // one way, so they share one gain and no facet shows in the locked sail.
        let gain_of = |tone: f64, light: f64| (tone / light.max(1e-6)).clamp(GAIN[0], GAIN[1]);
        let count = |f: usize| f64::from(n[f].max(1));
        let wanted: f64 = (0..4).map(|f| f64::from(tone[f]) * count(f)).sum();
        let shared = gain_of(wanted, sum.iter().sum()).ln();
        let own = self.fold.folded();
        let gain = std::array::from_fn(|f| {
            let alone = gain_of(f64::from(tone[f]), sum[f] / count(f)).ln();
            (shared + (alone - shared) * own).exp() as f32
        });
        let mut grade = Grade {
            gain,
            tone,
            exposure: 1.0,
        };
        let mut light: Vec<f32> = texels().map(|(c, f, _)| luminance(grade.level(c, f))).collect();
        if !light.is_empty() {
            let at = ((light.len() - 1) as f32 * 0.95) as usize;
            let (_, p95, _) = light.select_nth_unstable_by(at, f32::total_cmp);
            grade.exposure = (before_knee(P95) / p95.max(1e-6)).min(1.0);
        }
        grade
    }

    /// The graded cell at one texel per px, sRGB, black where there is no film.
    pub fn develop(&self, grade: &Grade) -> Img {
        let full = Img::from_fn(self.render.w, self.render.h, 4, |x, y| {
            let Some((c, f, _)) = self.texel(x, y) else {
                return [0.0; 4];
            };
            let lit = grade.level(c, f).map(|v| v * grade.exposure);
            let y = luminance(lit);
            let k = knee(y) / y.max(1e-6);
            [
                img::srgb_encode(lit[0] * k),
                img::srgb_encode(lit[1] * k),
                img::srgb_encode(lit[2] * k),
                1.0,
            ]
        });
        img::box_down(&full, SS).to_channels(3)
    }
}

impl Grade {
    /// A texel of family `f` at its facet's tone, before the exposure.
    fn level(&self, c: [f32; 3], f: usize) -> [f32; 3] {
        c.map(|v| v * self.gain[f] * (1.0 - LIFT) + LIFT * self.tone[f])
    }
}

/// Exposures that change smoothly from step to step and never exceed the ones asked for: the
/// lowest of the steps within `reach`, then their mean.
pub fn smooth_down(asked: &[f32], reach: usize) -> Vec<f32> {
    let near = |v: &[f32], k: usize| v[k.saturating_sub(reach)..(k + reach + 1).min(v.len())].to_vec();
    let low: Vec<f32> = (0..asked.len())
        .map(|k| near(asked, k).into_iter().fold(f32::INFINITY, f32::min))
        .collect();
    (0..low.len())
        .map(|k| {
            let v = near(&low, k);
            v.iter().sum::<f32>() / v.len() as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in panorama: dark above, streaky clouds below.
    fn plate() -> Img {
        Img::from_fn(256, 128, 3, |x, y| {
            let v = if y < 70 {
                0.02
            } else {
                0.35 + 0.3 * pnoise(x as f32 / 32.0, y as f32 / 4.0, 8, 5)
            };
            [v, v, v, 1.0]
        })
    }

    /// A stand-in render of step `k`: film with noisy light on its facets and a bleed round them.
    fn render(k: usize, side: f64) -> Img {
        let fold = Fold::at(k);
        Img::from_fn(CELL[0] * SS, CELL[1] * SS, 4, |x, y| {
            let px = side * ((x as f64 + 0.5) / SS as f64 - 332.0) + 360.0;
            let py = (y as f64 + 0.5) / SS as f64 - 92.0;
            let on = [-3.0, 0.0, 3.0].iter().any(|d| fold.family(px, py + d).is_some());
            let n = pnoise(x as f32 / 7.0, y as f32 / 3.0, 97, 3);
            let v = img::srgb_encode(0.04 * (4.0 * n).exp());
            [v, v, v, if on { 1.0 } else { 0.0 }]
        })
    }

    #[test]
    fn the_steps_run_from_the_folded_stack_to_the_flat_sail() {
        assert!((Fold::at(0).theta.to_degrees() - FOLDED_DEG).abs() < 1e-9);
        let flat = Fold::at(STEPS - 1);
        assert!(flat.theta.abs() < 1e-12 && flat.h.abs() < 1e-9);
        assert!((flat.s * PANELS as f64 - SPAN).abs() < 1e-9 && (flat.l - SIDE).abs() < 1e-9);
        for k in 1..STEPS {
            assert!(Fold::at(k).s > Fold::at(k - 1).s, "step {k}");
        }
        // The full sail and its bleed fit the cell.
        assert!(SPAN + 2.0 * 6.0 <= CELL[0] as f64 && 2.0 * flat.l + flat.v + 2.0 * 6.0 <= CELL[1] as f64);
    }

    #[test]
    fn the_facet_normals_are_those_of_the_folded_facets() {
        for k in [0, 9, 22, STEPS - 1] {
            let f = Fold::at(k);
            for side in [-1.0, 1.0] {
                for family in 0..4_usize {
                    // From the facet's own corners: along the panel, then down the row.
                    let slope = if family < 2 { f.v } else { -f.v };
                    let climb = if family.is_multiple_of(2) { f.h } else { -f.h };
                    let (a, b) = ([side * f.s, slope, 0.0], [0.0, f.l, climb]);
                    let c = [
                        a[1] * b[2] - a[2] * b[1],
                        a[2] * b[0] - a[0] * b[2],
                        a[0] * b[1] - a[1] * b[0],
                    ];
                    let c = unit(c.map(|v| v * c[2].signum()));
                    let n = f.normal(side, family);
                    assert!(
                        dot(c, n) > 1.0 - 1e-9,
                        "step {k} side {side} family {family}: {n:?} {c:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_families_share_the_wing_equally() {
        let f = Fold::at(12);
        let mut n = [0; 4];
        for y in -92..92 {
            for x in 0..700 {
                if let Some(i) = f.family(f64::from(x) + 0.5, f64::from(y) + 0.5) {
                    n[i] += 1;
                }
            }
        }
        let area = PANELS as f64 * f.s * 2.0 * f.l / 4.0;
        for i in n {
            assert!((f64::from(i) - area).abs() < 0.03 * area, "{n:?} vs {area}");
        }
        assert_eq!(f.family(ROOT - 1.0, 0.0), None);
        assert_eq!(f.family(ROOT + 5.0, 0.6 * (2.0 * f.l + f.v)), None);
    }

    #[test]
    fn every_panel_looks_into_its_light_with_the_dark_beside_it() {
        let sky = Sky::new(&plate(), [0.6, 0.95]);
        for k in 0..STEPS {
            let panels = Fold::at(k).swing();
            for (row, side) in [(1.0, -30.0), (1.0, 30.0), (-1.0, -30.0), (-1.0, 30.0)] {
                let at = |swing: f64| {
                    let (e, s) = (swing.to_radians(), f64::to_radians(side));
                    luminance(sky.light([s.sin(), -s.cos() * e.sin(), s.cos() * e.cos()], panels))
                };
                // The folds swing the reflection by up to 60 deg to both sides of the panel's own.
                let seen: Vec<f32> = (-60..=60).map(|i| at(row * panels + f64::from(i))).collect();
                let (lo, hi) = seen
                    .iter()
                    .fold((f32::MAX, 0.0_f32), |(l, h), v| (l.min(*v), h.max(*v)));
                assert!(lo > 0.0 && hi < 1.6, "step {k}: {lo} {hi}");
                assert!(hi / lo > 15.0, "step {k}: {lo} {hi}");
                let own = seen[50..=70].iter().sum::<f32>() / 21.0;
                assert!(own > 4.0 * lo, "step {k}: the panel itself is dark ({own} over {lo})");
            }
        }
        // Warmer above than below.
        let (up, down) = (sky.light([0.0, -0.8, 0.6], 0.0), sky.light([0.0, 0.8, 0.6], 0.0));
        assert!(up[0] / up[2] > down[0] / down[2], "{up:?} {down:?}");
    }

    #[test]
    fn the_wrinkles_lie_down_in_the_packed_and_in_the_flat_sail() {
        let taut: Vec<f64> = (0..STEPS).map(|k| Fold::at(k).taut()).collect();
        assert!((taut[0] - PACKED).abs() < 1e-9 && (taut[STEPS - 1] - TAUT_FLAT).abs() < 1e-9);
        assert!((taut[STEPS / 2] - 1.0).abs() < 1e-9, "half folded they stand up whole");
        assert!(
            taut.windows(2).all(|w| (w[1] - w[0]).abs() < 0.08),
            "no jump between two steps: {taut:?}"
        );
    }

    #[test]
    fn the_mirrors_swing_from_behind_the_sail_to_the_viewer() {
        assert!(Fold::at(0).swing() > 170.0 && Fold::at(STEPS - 1).swing().abs() < 1e-9);
        for k in 1..STEPS {
            assert!(Fold::at(k).swing() < Fold::at(k - 1).swing(), "step {k}");
        }
    }

    #[test]
    fn the_equirect_puts_the_viewer_on_top() {
        let (sky, flat) = (Sky::new(&plate(), [0.6, 0.95]), Fold::at(STEPS - 1));
        let map = sky.equirect(&flat, 64);
        assert_eq!(map.len(), 64 * 128 * 3);
        assert!(map.iter().all(|v| v.is_finite() && *v >= 0.0));
        // The last row looks almost straight at the viewer.
        let top = &map[(63 * 128 + 5) * 3..][..3];
        let viewer = sky.light([0.0, 0.0, 1.0], 0.0);
        assert!((top[1] / viewer[1] - 1.0).abs() < 0.35, "{top:?} {viewer:?}");
    }

    #[test]
    fn a_developed_step_holds_the_tones_and_the_caps() {
        for (k, side) in [(6, 1.0), (20, -1.0), (STEPS - 1, 1.0)] {
            let image = render(k, side);
            let shot = Shot {
                render: &image,
                fold: Fold::at(k),
                side,
            };
            let grade = shot.grade();
            assert!(grade.exposure > 0.2 && grade.exposure <= 1.0, "{grade:?}");
            let cell = shot.develop(&grade);
            assert_eq!([cell.w, cell.h, cell.c], [CELL[0], CELL[1], 3]);
            let mut light: Vec<f32> = (0..cell.w * cell.h)
                .map(|i| img::luma(cell.data[3 * i], cell.data[3 * i + 1], cell.data[3 * i + 2]))
                .filter(|v| *v > 0.0)
                .collect();
            light.sort_by(f32::total_cmp);
            let at = |q: f32| light[((light.len() - 1) as f32 * q) as usize];
            assert!(at(1.0) <= PEAK + 1e-3, "peak {}", at(1.0));
            assert!(at(0.95) <= P95 + 0.005, "p95 {}", at(0.95));
            assert!(at(0.01) > 0.0005, "floor {}", at(0.01));
        }
    }

    #[test]
    fn smoothed_exposures_never_exceed_the_ones_asked_for() {
        let asked = [1.0, 0.9, 1.0, 0.5, 1.0, 1.0, 0.8, 1.0];
        let out = smooth_down(&asked, 2);
        assert_eq!(out.len(), asked.len());
        for (o, a) in out.iter().zip(&asked) {
            assert!(*o <= a + 1e-6 && *o > 0.0, "{out:?}");
        }
        assert!(out.windows(2).all(|w| (w[0] - w[1]).abs() < 0.2), "{out:?}");
    }

    #[test]
    fn the_knee_undoes_itself() {
        for v in [0.13, 0.195, 0.28] {
            assert!((knee(before_knee(v)) - v).abs() < 1e-5);
        }
        assert!(knee(50.0) <= PEAK);
    }
}
