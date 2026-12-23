//! From lamp groups to plates, on the CPU. Blender renders the plate once for every group of
//! lamps, with its lapped face and with the face black. Light adds up, so any balance of the lamps
//! is a sum of those pictures and costs no render.
//!
//! The nut takes the lamps in full. The rim (chamfer, wall and lip) stands in even [`Band`]s of
//! light too, and takes of each group what its [`Flag`] lets through: bright at the driver's upper
//! left, dark at the lower right. The light the face itself gives back is weighted by the distance
//! from the nut, as a grid in front of a softbox does it: a sheen round the nut, and the sand's
//! ring as black as the lab's plate, the same on every key.
use crate::img::{self, Img};

/// The sand's ring on the face and the centre inside it (shares of the plate's radius).
const SAND: [f32; 2] = [0.60, 0.97];
const CENTRE: f32 = 0.55;
/// Where the face's light starts to fall, and where it has fallen.
const FALL: [f32; 2] = [0.15, 0.60];
/// The weights the balance may choose from.
const WEIGHTS: [f32; 2] = [1e-5, 4.0];
/// From this share of the plate's radius on, its rim begins: the chamfer, the wall, the lip.
const RIM: f32 = 0.985;
/// How far a still lamp's edge is spread over the face (px on the plate), and from which share of
/// the radius on: nearer to the nut its fan stays crisp.
const SPREAD: f32 = 70.0;
const SPREAD_FROM: [f32; 2] = [0.15, 0.40];
/// Every third pixel each way is enough to read a zone.
const STRIDE: usize = 3;

/// The face's linear luminance: the median and the 95th percentile of the sand's ring, and the
/// 95th percentile of the centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    /// Median of the sand's ring.
    pub sand_median: f32,
    /// 95th percentile of the sand's ring.
    pub sand_p95: f32,
    /// 95th percentile inside the ring.
    pub centre_p95: f32,
}

/// The dash's limits: over them the sand no longer reads 3:1 at a glance.
pub const LIMIT: Reading = Reading {
    sand_median: 0.004,
    sand_p95: 0.013,
    centre_p95: 0.05,
};
/// What the balance aims at with a key lit, a little under the limits.
const AIM: Reading = Reading {
    sand_median: 0.0036,
    sand_p95: 0.012,
    centre_p95: 0.045,
};
/// What the lamps that stand still may take of it. Their median keeps the ring black metal and
/// not a hole (film-grade line FG3 asks for more than 0.002).
const STILL_AIM: Reading = Reading {
    sand_median: 0.0025,
    sand_p95: 0.008,
    centre_p95: 0.02,
};

impl Reading {
    /// Whether every number is at or under `limit`.
    #[must_use]
    pub fn within(&self, limit: &Reading) -> bool {
        self.sand_median <= limit.sand_median && self.sand_p95 <= limit.sand_p95 && self.centre_p95 <= limit.centre_p95
    }
}

impl std::fmt::Display for Reading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "sand's ring median {:.4}, p95 {:.4}; centre p95 {:.4}",
            self.sand_median, self.sand_p95, self.centre_p95
        )
    }
}

/// A flag round the rim: what each angle of it gets of the lamps' light, as (degrees, share) in
/// rising order. 0 is the driver's right, 90 the front, -90 the back. On a set it is a grey card
/// between a lamp and the glass.
pub type Flag = [(f32, f32)];

/// What `flag` lets through at `degrees`, eased from one entry to the next and closed at +-180.
#[must_use]
pub fn through(flag: &Flag, degrees: f32) -> f32 {
    let (Some(first), Some(last)) = (flag.first(), flag.last()) else {
        return 1.0;
    };
    let next = flag.iter().position(|(d, _)| *d > degrees);
    let (from, to) = match next {
        Some(0) => ((last.0 - 360.0, last.1), *first),
        Some(i) => (flag[i - 1], flag[i]),
        None => (*last, (first.0 + 360.0, first.1)),
    };
    from.1 + (to.1 - from.1) * img::smoothstep(from.0, to.0.max(from.0 + 1e-3), degrees)
}

/// The plate as the camera sees it: local px round its centre, y down the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    /// The plate's radius.
    pub r: f32,
    /// Cosine and sine of the tilt.
    pub cos: f32,
    /// See `cos`.
    pub sin: f32,
    /// The lip's inner radius and its height over the face.
    pub lip: [f32; 2],
    /// The nut's radius (its washer's) and height over the face.
    pub nut: [f32; 2],
    /// The frame's width and height.
    pub size: [f32; 2],
}

/// Which part of the face a spot belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// Inside the sand's ring.
    Centre,
    /// The ring the sand lies on.
    Sand,
}

impl Sight {
    /// The local px of the middle of pixel (x, y) of a `w` x `h` picture of the frame.
    #[must_use]
    pub fn spot(&self, w: usize, h: usize, x: usize, y: usize) -> [f32; 2] {
        [
            ((x as f32 + 0.5) / w.max(1) as f32 - 0.5) * self.size[0],
            ((y as f32 + 0.5) / h.max(1) as f32 - 0.5) * self.size[1],
        ]
    }

    /// How far from the plate's centre the face lies under a screen spot (1 = the rim).
    #[must_use]
    pub fn share(&self, p: [f32; 2]) -> f32 {
        p[0].hypot(p[1] / self.cos.max(1e-3)) / self.r.max(1.0)
    }

    /// Whether the nut stands at a screen spot, or `edge` px from it.
    fn on_nut(&self, [x, y]: [f32; 2], edge: f32) -> bool {
        let half = self.nut[0] * self.cos + edge;
        x.abs() <= self.nut[0] + edge && y <= half && y >= -half - self.nut[1] * self.sin
    }

    /// How far a screen spot lies under the upper edge of the lip's front (px).
    fn under_front(&self, [x, y]: [f32; 2]) -> f32 {
        y - (self.lip[0] * self.lip[0] - x * x).max(0.0).sqrt() * self.cos + self.lip[1] * self.sin
    }

    /// How far a screen spot lies under the face's far edge (px).
    fn under_back(&self, [x, y]: [f32; 2]) -> f32 {
        y + (self.r * self.r - x * x).max(0.0).sqrt() * self.cos
    }

    /// The angle in degrees of the rim part that shows at a screen spot, as in a [`Flag`]: none
    /// where the face or the nut shows.
    #[must_use]
    pub fn rim(&self, p: [f32; 2]) -> Option<f32> {
        let across = (p[0] / (self.lip[0] + 2.0).max(1.0)).clamp(-1.0, 1.0);
        let deep = (1.0 - across * across).sqrt();
        if p[1] > 0.0 && self.under_front(p) >= 0.0 {
            Some(deep.atan2(across).to_degrees())
        } else if self.share(p) >= RIM {
            Some((-deep).atan2(across).to_degrees())
        } else {
            None
        }
    }

    /// The zone of the face that shows at a screen spot: none where the nut or the front of the
    /// lip stands before it, between the zones, and off the plate.
    #[must_use]
    pub fn zone(&self, p: [f32; 2]) -> Option<Zone> {
        const EDGE: f32 = 3.0;
        if self.on_nut(p, EDGE) || (p[1] > 0.0 && self.under_front(p) + EDGE >= 0.0) {
            return None;
        }
        let s = self.share(p);
        if s <= CENTRE {
            Some(Zone::Centre)
        } else if (SAND[0]..=SAND[1]).contains(&s) {
            Some(Zone::Sand)
        } else {
            None
        }
    }
}

/// How far the face's light has fallen at a share of the radius: 0 at the nut, 1 on the ring.
fn fallen(share: f32) -> f32 {
    img::smoothstep(FALL[0], FALL[1], share)
}

/// The weight of a light on the face: at the nut and on the sand's ring, and even steps for the
/// eye (a constant ratio) between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fall {
    /// Weight at the nut.
    pub centre: f32,
    /// Weight on the sand's ring.
    pub sand: f32,
}

impl Fall {
    /// The weight where the light has fallen by `s` (0..=1).
    #[must_use]
    pub fn at(&self, s: f32) -> f32 {
        let ln = |v: f32| v.max(WEIGHTS[0]).ln();
        (ln(self.centre) * (1.0 - s) + ln(self.sand) * s).exp()
    }
}

/// A picture as linear light over black.
#[derive(Debug, Clone, PartialEq)]
pub struct Linear {
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
    /// Red, green and blue of each pixel.
    pub rgb: Vec<[f32; 3]>,
}

impl Linear {
    /// No light.
    #[must_use]
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            rgb: vec![[0.0; 3]; w * h],
        }
    }

    /// Adds `gain` times a render (straight alpha, sRGB-encoded).
    pub fn add(&mut self, render: &Img, gain: f32) {
        let c = render.c.max(1);
        for (sum, px) in self.rgb.iter_mut().zip(render.data.chunks_exact(c)) {
            let a = if c > 3 { px[3] } else { 1.0 };
            for (ch, v) in sum.iter_mut().enumerate() {
                *v += img::srgb_decode(px[ch.min(c - 1)]) * a * gain;
            }
        }
    }

    /// What this picture has over `other`, never under 0 (two renders differ by their noise).
    #[must_use]
    pub fn over(mut self, other: &Linear) -> Self {
        for (a, b) in self.rgb.iter_mut().zip(&other.rgb) {
            for (v, o) in a.iter_mut().zip(b) {
                *v = (*v - o).max(0.0);
            }
        }
        self
    }

    /// Relative luminance of pixel `i`.
    #[must_use]
    pub fn luminance(&self, i: usize) -> f32 {
        self.rgb.get(i).map_or(0.0, |p| luminance(*p))
    }
}

/// Relative luminance of a linear colour.
fn luminance(p: [f32; 3]) -> f32 {
    0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
}

/// One light, parted into what the hardware gives back and what the face does.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    /// Chamfer, wall, lip and nut.
    pub hard: Linear,
    /// The face, and its image in the parts that mirror it.
    pub face: Linear,
}

impl Pair {
    /// No light.
    #[must_use]
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            hard: Linear::new(w, h),
            face: Linear::new(w, h),
        }
    }

    /// Adds a lamp group: its render, the same with a black face (or none, when the group does not
    /// reach the face), the gain that takes the render's exposure out, and the hardware's share.
    pub fn add(&mut self, full: &Img, black: Option<&Img>, gain: f32, hard: f32) {
        let Some(black) = black else {
            self.hard.add(full, gain * hard);
            return;
        };
        self.hard.add(black, gain * hard);
        let (mut a, mut b) = (Linear::new(full.w, full.h), Linear::new(full.w, full.h));
        a.add(full, gain);
        b.add(black, gain);
        for (sum, px) in self.face.rgb.iter_mut().zip(a.over(&b).rgb) {
            for (v, o) in sum.iter_mut().zip(px) {
                *v += o;
            }
        }
    }
}

/// A band of even light all round the plate, rendered with the face black. Alone it would draw the
/// rim as one even line; its flag gives the line its light side and its dark one.
#[derive(Debug, Clone, PartialEq)]
pub struct Band {
    /// The render.
    pub light: Linear,
    /// What the rim takes of it.
    pub flag: &'static Flag,
    /// What the nut takes of it.
    pub nut: f32,
}

/// A view's light: the lamps that stand still, each key alone, and the bands round the plate.
#[derive(Debug, Clone, PartialEq)]
pub struct Groups {
    /// Coverage of each pixel.
    pub alpha: Vec<f32>,
    /// The lamps that stand still.
    pub still: Pair,
    /// The keys, the rest key first.
    pub keys: Vec<Pair>,
    /// What the rim takes of the lamps that stand still and of the keys.
    pub flag: &'static Flag,
    /// The even light round the plate.
    pub bands: Vec<Band>,
}

/// The weights of a view's lights on the face.
#[derive(Debug, Clone, PartialEq)]
pub struct Balance {
    /// The lamps that stand still, the same under every key.
    pub still: Fall,
    /// Each key.
    pub keys: Vec<Fall>,
}

impl Groups {
    /// Spreads the lamps that stand still over the face. The lapped metal mirrors a softbox with
    /// its edges, which read as a grey card lying on the plate; a larger, softer lamp has none.
    pub fn soften(&mut self, sight: &Sight) {
        let light = &mut self.still.face;
        let (w, h) = (light.w, light.h);
        let scale = w as f32 / sight.size[0].max(1.0);
        let reach = [SPREAD * scale, SPREAD * scale * sight.cos].map(|r| (r / 2.0).round().max(1.0) as usize);
        let spots: Vec<[f32; 2]> = (0..w * h).map(|i| sight.spot(w, h, i % w, i / w)).collect();
        let on_face: Vec<f32> = spots
            .iter()
            .map(|p| f32::from(u8::from(sight.rim(*p).is_none() && !sight.on_nut(*p, 1.0))))
            .collect();
        let cover = spread(&on_face, w, h, reach);
        for c in 0..3 {
            let lit: Vec<f32> = light.rgb.iter().zip(&on_face).map(|(px, on)| px[c] * on).collect();
            let soft = spread(&lit, w, h, reach);
            for (i, px) in light.rgb.iter_mut().enumerate().filter(|(i, _)| on_face[*i] > 0.0) {
                let k = img::smoothstep(SPREAD_FROM[0], SPREAD_FROM[1], sight.share(spots[i]));
                px[c] += (soft[i] / cover[i].max(1e-4) - px[c]) * k;
            }
        }
    }

    /// Chooses the weights on the face: the lamps that stand still first, then the most of each
    /// key that keeps the face under its limits. So all the keys read as one black plate.
    #[must_use]
    pub fn balance(&self, sight: &Sight) -> Balance {
        let (w, h) = (self.still.face.w, self.still.face.h);
        let mut centre: Vec<(usize, f32)> = Vec::new();
        let mut sand: Vec<usize> = Vec::new();
        for y in (0..h).step_by(STRIDE) {
            for x in (0..w).step_by(STRIDE) {
                let p = sight.spot(w, h, x, y);
                match sight.zone(p) {
                    Some(Zone::Centre) => centre.push((y * w + x, fallen(sight.share(p)))),
                    Some(Zone::Sand) => sand.push(y * w + x),
                    None => {}
                }
            }
        }
        let solve = |base: Option<&Fall>, light: &Linear, aim: &Reading| -> Fall {
            let under = |i: usize, s: f32| base.map_or(0.0, |b| self.still.face.luminance(i) * b.at(s));
            let on_sand = most(|weight| {
                let lit = sorted(sand.iter().map(|&i| under(i, 1.0) + light.luminance(i) * weight));
                quantile(&lit, 0.5) <= aim.sand_median && quantile(&lit, 0.95) <= aim.sand_p95
            });
            let at_nut = most(|weight| {
                let fall = Fall {
                    centre: weight,
                    sand: on_sand,
                };
                let lit = sorted(
                    centre
                        .iter()
                        .map(|&(i, s)| under(i, s) + light.luminance(i) * fall.at(s)),
                );
                quantile(&lit, 0.95) <= aim.centre_p95
            });
            Fall {
                centre: at_nut,
                sand: on_sand,
            }
        };
        let still = solve(None, &self.still.face, &STILL_AIM);
        let keys = self.keys.iter().map(|k| solve(Some(&still), &k.face, &AIM)).collect();
        Balance { still, keys }
    }

    /// The plate under key `k`: straight alpha, sRGB-encoded, at the renders' own size.
    #[must_use]
    pub fn plate(&self, sight: &Sight, balance: &Balance, k: usize) -> Img {
        let (w, h) = (self.still.hard.w, self.still.hard.h);
        let key = self.keys.get(k).zip(balance.keys.get(k));
        Img::from_fn(w, h, 4, |x, y| {
            let i = y * w + x;
            let p = sight.spot(w, h, x, y);
            let s = fallen(sight.share(p));
            let rim = sight.rim(p);
            let share = |flag: &Flag, nut: f32| rim.map_or(nut, |degrees| through(flag, degrees));
            // The black pass contains direct reflections. Light returned by the
            // face can also reach the camera through this same piece of glass.
            // Both paths see the flag here. On the open face its weight is one.
            let lamp = share(self.flag, 1.0);
            let mut out = [0.0_f32; 3];
            let mut take = |light: &Linear, weight: f32| {
                if let Some(px) = light.rgb.get(i) {
                    for (v, l) in out.iter_mut().zip(px) {
                        *v += l * weight;
                    }
                }
            };
            take(&self.still.hard, lamp);
            take(&self.still.face, lamp * balance.still.at(s));
            if let Some((pair, fall)) = key {
                take(&pair.hard, lamp);
                take(&pair.face, lamp * fall.at(s));
            }
            for band in &self.bands {
                take(&band.light, share(band.flag, band.nut));
            }
            straight(out, self.alpha.get(i).copied().unwrap_or(0.0))
        })
    }
}

/// `v` averaged three times over `reach` px each way: near enough to a bell curve. Outside the
/// picture there is no light.
fn spread(v: &[f32], w: usize, h: usize, reach: [usize; 2]) -> Vec<f32> {
    let mut v = v.to_vec();
    let mut sums = Vec::new();
    for _ in 0..3 {
        for (count, length, step, stride, r) in [(h, w, w, 1, reach[0]), (w, h, 1, w, reach[1])] {
            for line in 0..count {
                sums.clear();
                sums.push(0.0_f64);
                let mut sum = 0.0;
                for i in 0..length {
                    sum += f64::from(v[line * step + i * stride]);
                    sums.push(sum);
                }
                for i in 0..length {
                    let (a, b) = (i.saturating_sub(r), (i + r + 1).min(length));
                    v[line * step + i * stride] = ((sums[b] - sums[a]) / (2 * r + 1) as f64) as f32;
                }
            }
        }
    }
    v
}

/// Light over black as a straight-alpha, sRGB-encoded pixel. A glint on clear glass is brighter
/// than its coverage allows, so the coverage rises with it.
fn straight(rgb: [f32; 3], alpha: f32) -> [f32; 4] {
    let a = rgb.iter().copied().fold(alpha, f32::max).min(1.0);
    if a <= 0.0 {
        return [0.0; 4];
    }
    let e = |v: f32| img::srgb_encode((v / a).min(1.0));
    [e(rgb[0]), e(rgb[1]), e(rgb[2]), a]
}

/// The largest weight that `ok` accepts; `ok` accepts every weight under one it accepts.
fn most(ok: impl Fn(f32) -> bool) -> f32 {
    let [mut lo, mut hi] = WEIGHTS;
    if ok(hi) {
        return hi;
    }
    for _ in 0..24 {
        let mid = (lo * hi).sqrt();
        if ok(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The values, smallest first.
fn sorted(values: impl Iterator<Item = f32>) -> Vec<f32> {
    let mut v: Vec<f32> = values.collect();
    v.sort_by(f32::total_cmp);
    v
}

/// The `q` quantile of a sorted list (0 when it is empty).
fn quantile(sorted: &[f32], q: f32) -> f32 {
    let last = sorted.len().saturating_sub(1);
    sorted.get((last as f32 * q).round() as usize).copied().unwrap_or(0.0)
}

/// Reads the face of a finished plate, at any size: what it shows over black.
#[must_use]
pub fn read(plate: &Img, sight: &Sight) -> Reading {
    let (mut centre, mut sand) = (Vec::new(), Vec::new());
    for y in 0..plate.h {
        for x in 0..plate.w {
            let list = match sight.zone(sight.spot(plate.w, plate.h, x, y)) {
                Some(Zone::Centre) => &mut centre,
                Some(Zone::Sand) => &mut sand,
                None => continue,
            };
            let a = if plate.c > 3 { plate.get(x, y, 3) } else { 1.0 };
            let ch = |c: usize| img::srgb_decode(plate.get(x, y, c.min(plate.c - 1)));
            list.push(luminance([ch(0), ch(1), ch(2)]) * a);
        }
    }
    let (centre, sand) = (sorted(centre.into_iter()), sorted(sand.into_iter()));
    Reading {
        sand_median: quantile(&sand, 0.5),
        sand_p95: quantile(&sand, 0.95),
        centre_p95: quantile(&centre, 0.95),
    }
}

/// A master brought to its runtime file: 1:1, highlights rolled off under the cap of a static
/// part, dithered and rounded to the 8-bit steps the file holds.
#[must_use]
pub fn finish(master: &Img, factor: usize, roll_off: [f32; 2], seed: u32) -> Img {
    let mut im = img::box_down(master, factor);
    img::cap_highlights(&mut im, roll_off[0], roll_off[1]);
    img::dither_8bit(&mut im, seed);
    to_steps(im)
}

/// The master of a light brought to its runtime file: 1:1 and dithered where there is light. It
/// changes with the state, so no cap holds it.
#[must_use]
pub fn settle(master: &Img, factor: usize) -> Img {
    let small = img::box_down(master, factor);
    let mut im = small.clone();
    img::dither_8bit(&mut im, 0);
    for (v, was) in im.data.iter_mut().zip(&small.data) {
        if *was <= 0.0 {
            *v = 0.0;
        }
    }
    to_steps(im)
}

/// Rounds to the 8-bit steps a file holds, so a reading is what the kit will load.
fn to_steps(mut im: Img) -> Img {
    for v in &mut im.data {
        *v = (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
    }
    im
}

/// The light of lit cells as a picture to add over the plate, its brightest cells at 1. The cells
/// show in the face too; where sand lies that image stays at or under `on_sand` (95th percentile),
/// so the sand keeps its contrast. The rim's own band keeps it in full. With a `reach` the image in
/// the face ends that many px under the rim, fading over the second half.
#[must_use]
pub fn lit(light: &Pair, sight: &Sight, on_sand: f32, reach: Option<f32>) -> Linear {
    let (w, h) = (light.hard.w, light.hard.h);
    let peak = (0..w * h).map(|i| light.hard.luminance(i)).fold(0.0_f32, f32::max);
    let cells = sorted((0..w * h).map(|i| light.hard.luminance(i)).filter(|l| *l > 0.2 * peak));
    let gain = 1.0 / quantile(&cells, 0.99).max(1e-6);
    let mut sand = Vec::new();
    for y in (0..h).step_by(STRIDE) {
        for x in (0..w).step_by(STRIDE) {
            if sight.zone(sight.spot(w, h, x, y)) == Some(Zone::Sand) {
                sand.push(light.face.luminance(y * w + x) * gain);
            }
        }
    }
    let under = quantile(&sorted(sand.into_iter()), 0.95);
    let keep = if under > on_sand { on_sand / under } else { 1.0 };
    let mut out = Linear::new(w, h);
    for (i, px) in out.rgb.iter_mut().enumerate() {
        let p = sight.spot(w, h, i % w.max(1), i / w.max(1));
        let near = img::smoothstep(SAND[1], 1.0, sight.share(p));
        let shown = reach.map_or(1.0, |px| 1.0 - img::smoothstep(px * 0.5, px, sight.under_back(p)));
        let weight = (keep + (1.0 - keep) * near) * shown;
        for (c, v) in px.iter_mut().enumerate() {
            *v = (light.hard.rgb[i][c] + light.face.rgb[i][c] * weight) * gain;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small plate: radius 200 px, tilted to a quarter of its height, 2 px per local px.
    const SIGHT: Sight = Sight {
        r: 200.0,
        cos: 0.25,
        sin: 0.968,
        lip: [206.0, 12.0],
        nut: [14.0, 10.0],
        size: [460.0, 150.0],
    };
    const FLAG: &Flag = &[(-150.0, 1.5), (-90.0, 0.5), (45.0, 0.1), (135.0, 0.8)];
    const W: usize = 460;
    const H: usize = 150;

    /// A render of a face with lapped rings at about `level`, 1.5 times as bright on its left.
    fn face(level: f32) -> Img {
        Img::from_fn(W, H, 4, |x, y| {
            let p = SIGHT.spot(W, H, x, y);
            let s = SIGHT.share(p);
            if s > 1.0 {
                return [0.0; 4];
            }
            let ring = 1.0 + 0.3 * (s * 160.0).sin();
            let side = if p[0] < 0.0 { 1.5 } else { 1.0 };
            let v = img::srgb_encode(level * ring * side);
            [v, v, v, 1.0]
        })
    }

    /// The same render with the face black: a bright rim is all that is left.
    fn black() -> Img {
        Img::from_fn(W, H, 4, |x, y| {
            let s = SIGHT.share(SIGHT.spot(W, H, x, y));
            if s > 1.0 {
                [0.0; 4]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            }
        })
    }

    fn groups(levels: &[f32]) -> Groups {
        let pair = |level: f32| {
            let mut p = Pair::new(W, H);
            p.add(&face(level), Some(&black()), 1.0, 1.0);
            p
        };
        Groups {
            alpha: black().data.chunks_exact(4).map(|p| p[3]).collect(),
            still: pair(0.02),
            keys: levels.iter().map(|l| pair(*l)).collect(),
            flag: FLAG,
            bands: Vec::new(),
        }
    }

    #[test]
    fn the_moving_key_seen_through_the_glass_takes_the_same_flag_as_the_lip() {
        // Reflections of the lapped face in the front glass survive the
        // subtraction of the black pass. Check both paths independently.
        let mut g = groups(&[0.42]);
        let b = g.balance(&SIGHT);
        g.flag = &[(0.0, 1.0), (180.0, 1.0)];
        let clear = g.plate(&SIGHT, &b, 0);
        g.flag = &[(0.0, 0.2), (180.0, 0.2)];
        let dim = g.plate(&SIGHT, &b, 0);
        for (x, y, ratio) in [(100, 109, 0.2), (100, 90, 1.0)] {
            let point = SIGHT.spot(W, H, x, y);
            assert_eq!(SIGHT.rim(point).is_some(), ratio < 1.0);
            let light = |plate: &Img| img::srgb_decode(plate.data[(y * W + x) * 4]);
            assert!(light(&clear) > 0.0);
            assert!((light(&dim) / light(&clear) - ratio).abs() < 0.0001);
        }
    }

    #[test]
    fn a_silver_key_and_a_dark_one_come_out_as_the_same_black_plate() {
        // The three keys of 2026-12-16 gave the ring 0.05, 0.72 and 0.60.
        let g = groups(&[0.04, 0.6, 0.45]);
        let b = g.balance(&SIGHT);
        let readings: Vec<Reading> = (0..3).map(|k| read(&g.plate(&SIGHT, &b, k), &SIGHT)).collect();
        for r in &readings {
            assert!(r.within(&LIMIT), "{r}");
            // Black metal, not a hole, and a sheen that is there.
            assert!(r.sand_median > 0.002, "{r}");
            assert!(r.centre_p95 > 0.03, "{r}");
        }
        for r in &readings[1..] {
            assert!((r.centre_p95 - readings[0].centre_p95).abs() < 0.01, "{r}");
        }
        // The lamps that stand still have one weight under every key.
        assert_eq!(b.keys.len(), 3);
        assert!(b.keys[1].sand < b.keys[0].sand);
    }

    #[test]
    fn the_runtime_file_reads_like_its_master() {
        let g = groups(&[0.3]);
        let b = g.balance(&SIGHT);
        let master = g.plate(&SIGHT, &b, 0);
        let small = finish(&master, 2, [0.20, 0.34], 0);
        assert_eq!((small.w, small.h, small.c), (W / 2, H / 2, 4));
        let (a, b) = (read(&master, &SIGHT), read(&small, &SIGHT));
        assert!(b.within(&LIMIT), "{b}");
        assert!((a.centre_p95 - b.centre_p95).abs() < 0.006, "{a} / {b}");
    }

    #[test]
    fn the_light_falls_from_the_nut_to_the_sand_without_a_step() {
        let f = Fall {
            centre: 0.9,
            sand: 0.02,
        };
        let mut last = f32::MAX;
        for i in 0..=200 {
            let w = f.at(fallen(i as f32 / 200.0));
            assert!(w <= last + 1e-6, "rises at {i}");
            assert!(i == 0 || last / w < 1.10, "a step at {i}: {last} to {w}");
            last = w;
        }
        assert!((f.at(0.0) - 0.9).abs() < 1e-5 && (f.at(1.0) - 0.02).abs() < 1e-5);
    }

    #[test]
    fn the_zones_leave_out_the_nut_and_the_glass_before_the_plate() {
        assert_eq!(SIGHT.zone([0.0, 0.0]), None, "the nut");
        assert_eq!(SIGHT.zone([60.0, 0.0]), Some(Zone::Centre));
        assert_eq!(SIGHT.zone([-150.0, 0.0]), Some(Zone::Sand));
        assert_eq!(SIGHT.zone([0.0, -40.0]), Some(Zone::Sand), "the far side is open");
        // The lip's front stands 11.6 px high before the rim: from y = 39.9 on it covers the face.
        assert_eq!(SIGHT.zone([0.0, 41.0]), None, "seen through the lip");
        assert_eq!(SIGHT.zone([0.0, 33.0]), Some(Zone::Sand));
        assert_eq!(SIGHT.zone([220.0, 0.0]), None, "off the plate");
        assert_eq!(SIGHT.zone([115.0, 0.0]), None, "between the zones");
    }

    #[test]
    fn a_flag_runs_round_the_rim_without_a_step() {
        assert!((through(FLAG, -150.0) - 1.5).abs() < 1e-5);
        assert!((through(FLAG, 45.0) - 0.1).abs() < 1e-5);
        // From 135 over 180 to -150 it closes.
        assert!((through(FLAG, 180.0) - through(FLAG, -180.0)).abs() < 1e-5);
        assert!((through(FLAG, 172.5) - 1.15).abs() < 1e-3);
        for i in 0..720 {
            let at = |i: i32| through(FLAG, i as f32 * 0.5 - 180.0);
            assert!((at(i) - at(i + 1)).abs() < 0.02, "a step at {i}");
        }
        assert!((through(&[], 10.0) - 1.0).abs() < 1e-6, "no flag, all the light");
    }

    #[test]
    fn the_rim_has_an_angle_and_the_face_has_none() {
        let near = |p: [f32; 2], degrees: f32| {
            let at = SIGHT.rim(p).unwrap_or(f32::NAN);
            assert!((at - degrees).abs() < 1.0, "{p:?}: {at}, not {degrees}");
        };
        near([0.0, 45.0], 90.0);
        near([0.0, -54.0], -90.0);
        near([-207.9, -6.0], -178.0);
        near([147.0, -42.0], -45.0);
        for p in [[0.0, 0.0], [100.0, 20.0], [-190.0, 0.0], [0.0, -45.0]] {
            assert_eq!(SIGHT.rim(p), None, "{p:?}");
        }
    }

    #[test]
    fn a_softbox_leaves_no_edge_on_the_face() {
        // A lamp's image with hard edges on the back of the face, as the render of 2026-12-22 had it.
        let mut g = groups(&[]);
        for (i, px) in g.still.face.rgb.iter_mut().enumerate() {
            let [x, y] = SIGHT.spot(W, H, i % W, i / W);
            let card = (-120.0..-60.0).contains(&x) && y < -10.0 && SIGHT.share([x, y]) < 1.0;
            *px = [if card {
                0.03
            } else if SIGHT.share([x, y]) < 1.0 {
                0.01
            } else {
                0.0
            }; 3];
        }
        let before = g.still.face.clone();
        g.soften(&SIGHT);
        let mean = |l: &Linear| (0..W * H).map(|i| l.luminance(i)).sum::<f32>();
        assert!(
            (mean(&g.still.face) / mean(&before) - 1.0).abs() < 0.05,
            "the light stays"
        );
        for i in (0..W * H).filter(|i| i % W + 1 < W) {
            let on = |i: usize| SIGHT.zone(SIGHT.spot(W, H, i % W, i / W)).is_some();
            if on(i) && on(i + 1) {
                let step = (g.still.face.luminance(i) - g.still.face.luminance(i + 1)).abs();
                // The card's edge was a step of 0.02.
                assert!(
                    step < 0.02 / 15.0,
                    "a step of {step} at {:?}",
                    SIGHT.spot(W, H, i % W, i / W)
                );
            }
        }
    }

    #[test]
    fn a_glint_on_clear_glass_keeps_its_light() {
        let px = straight([0.5, 0.4, 0.3], 0.1);
        assert!((px[3] - 0.5).abs() < 1e-6);
        assert!((img::srgb_decode(px[1]) * px[3] - 0.4).abs() < 1e-3);
        assert_eq!(straight([0.0; 3], 0.0), [0.0; 4]);
    }

    #[test]
    fn hardware_takes_every_group_in_full_and_a_group_can_skip_the_face() {
        let (mut p, one) = (Pair::new(2, 1), Img::from_fn(2, 1, 4, |_, _| [1.0; 4]));
        // Rendered three stops under, taken back by the gain.
        let dim = Img::from_fn(2, 1, 4, |_, _| {
            let v = img::srgb_encode(0.125);
            [v, v, v, 1.0]
        });
        p.add(&dim, None, 8.0, 0.5);
        assert!((p.hard.rgb[0][0] - 0.5).abs() < 1e-3);
        assert_eq!(p.face, Linear::new(2, 1));
        // The face's part is what the lapped render has over the black one, never under 0.
        p.add(&dim, Some(&one), 1.0, 0.0);
        assert_eq!(p.face, Linear::new(2, 1));
    }

    #[test]
    fn lit_cells_peak_at_one_and_stay_faint_on_the_sand() {
        let mut p = Pair::new(W, H);
        for y in 0..H {
            for x in 0..W {
                let q = SIGHT.spot(W, H, x, y);
                let (s, i) = (SIGHT.share(q), y * W + x);
                if (1.01..1.08).contains(&s) && q[1] < 0.0 {
                    p.hard.rgb[i] = [0.6; 3];
                }
                if s < 1.0 && q[1] < 0.0 {
                    p.face.rgb[i] = [0.15 * s; 3];
                }
            }
        }
        let out = lit(&p, &SIGHT, 0.03, None);
        let peak = (0..W * H).map(|i| out.luminance(i)).fold(0.0_f32, f32::max);
        assert!((0.95..1.05).contains(&peak), "{peak}");
        let mut sand = Vec::new();
        for y in 0..H {
            for x in 0..W {
                if SIGHT.zone(SIGHT.spot(W, H, x, y)) == Some(Zone::Sand) {
                    sand.push(out.luminance(y * W + x));
                }
            }
        }
        let p95 = quantile(&sorted(sand.into_iter()), 0.95);
        assert!(p95 <= 0.031 && p95 > 0.02, "{p95}");

        // With a reach the image in the face ends there; the cells themselves stay.
        let short = lit(&p, &SIGHT, 0.03, Some(20.0));
        let at = |l: &Linear, y: f32| l.luminance(((y + 75.0) as usize) * W + W / 2);
        assert!(
            (at(&short, -45.5) - at(&out, -45.5)).abs() < 1e-6,
            "near the rim it is whole"
        );
        assert!(
            at(&short, -28.0) == 0.0 && at(&out, -28.0) > 0.0,
            "past 20 px it is gone"
        );
        assert!((at(&short, -52.0) - at(&out, -52.0)).abs() < 1e-6, "the cell itself");
    }

    #[test]
    fn the_rim_takes_of_a_band_what_its_flag_lets_through_and_the_nut_its_own_share() {
        let mut g = groups(&[0.3]);
        let mut light = Linear::new(W, H);
        light.rgb.fill([0.2; 3]);
        g.bands.push(Band {
            light,
            flag: FLAG,
            nut: 0.25,
        });
        g.alpha.fill(1.0);
        g.still = Pair::new(W, H);
        g.keys = vec![Pair::new(W, H)];
        let balance = g.balance(&SIGHT);
        let plate = g.plate(&SIGHT, &balance, 0);
        let at = |x: f32, y: f32| img::srgb_decode(plate.get((x + 230.0) as usize, (y + 75.0) as usize, 1));
        assert!((at(0.0, 0.0) - 0.05).abs() < 0.003, "the nut: {}", at(0.0, 0.0));
        // The upper left at one and a half times, the lower right at a tenth.
        assert!((at(-178.4, -28.0) - 0.3).abs() < 0.02, "{}", at(-178.4, -28.0));
        assert!(at(145.0, 30.0) < 0.03, "{}", at(145.0, 30.0));
    }
}
