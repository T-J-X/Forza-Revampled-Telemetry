//! Textures that repeat: rolling, masking and padding a picture across its wrap, and the tests a
//! tile has to pass before a build files it ([`vet`], [`drift`]).
use crate::img::{self, Img};
use std::fmt;

/// Which ways a texture repeats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrap {
    /// Both ways: a surface.
    Tile,
    /// Left to right only: a 360 degree environment.
    Panorama,
}

impl Wrap {
    /// `v` for a texture that repeats up and down too, else 0.
    fn down(self, v: usize) -> usize {
        match self {
            Wrap::Tile => v,
            Wrap::Panorama => 0,
        }
    }
}

/// `w` x `h` px of the endlessly repeated `src`, from (x0, y0).
fn window(src: &Img, x0: isize, y0: isize, w: usize, h: usize) -> Img {
    Img::from_fn(w, h, src.c, |x, y| {
        let mut px = [0.0_f32; 4];
        for (ch, v) in px.iter_mut().enumerate().take(src.c) {
            *v = src.get_wrap(x0 + x as isize, y0 + y as isize, ch);
        }
        px
    })
}

/// Rolls an image by half its size the ways it repeats: its wrap moves to the centre, and what
/// were neighbours in its middle meet at the borders.
#[must_use]
pub fn roll(src: &Img, wrap: Wrap) -> Img {
    let (dx, dy) = (src.w / 2, wrap.down(src.h / 2));
    window(src, dx as isize, dy as isize, src.w, src.h)
}

/// Rolls a tile by `quarters` of its size both ways.
#[must_use]
pub fn turn(src: &Img, quarters: isize) -> Img {
    let by = |n: usize| -quarters * (n / 4) as isize;
    window(src, by(src.w), by(src.h), src.w, src.h)
}

/// `src` with `by` px of its far side added on every side it repeats.
#[must_use]
pub fn pad(src: &Img, by: usize, wrap: Wrap) -> Img {
    let (px, py) = (by, wrap.down(by));
    window(src, -(px as isize), -(py as isize), src.w + 2 * px, src.h + 2 * py)
}

/// Cuts the padding of [`pad`] off again after an upscale by `scale`. `None` when `big` is not
/// the padded `w` x `h` picture at that scale.
#[must_use]
pub fn unpad(big: &Img, (w, h): (usize, usize), by: usize, scale: usize, wrap: Wrap) -> Option<Img> {
    let (px, py) = (by, wrap.down(by));
    let fits = big.w == (w + 2 * px) * scale && big.h == (h + 2 * py) * scale;
    fits.then(|| big.crop(px * scale, py * scale, w * scale, h * scale))
}

/// The repaint mask for the seam pass over a rolled image: white in a soft band round the lines
/// where its wrap now runs (a cross for a tile, a column for a panorama), black elsewhere. `band`
/// is the half-width of the band as a share of the size.
#[must_use]
pub fn seam_mask(w: usize, h: usize, band: f32, wrap: Wrap) -> Img {
    Img::from_fn(w, h, 3, |x, y| {
        let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() / (w as f32 * band);
        let dy = (y as f32 + 0.5 - h as f32 * 0.5).abs() / (h as f32 * band);
        let d = match wrap {
            Wrap::Tile => dx.min(dy),
            Wrap::Panorama => dx,
        };
        let v = 1.0 - img::smoothstep(0.6, 1.0, d);
        [v, v, v, 1.0]
    })
}

/// A [`roll`]ed picture whose sides meet in tone along its old borders, for the repaint: SDXL keeps
/// an edge that it is shown between two unlike sides, as the corner of a wall or a row of flat
/// stones. Nothing changes outside the band of [`seam_mask`].
#[must_use]
pub fn level(rolled: &Img, band: f32, wrap: Wrap) -> Img {
    let column = level_line(rolled, band, wrap, false);
    match wrap {
        Wrap::Tile => level_line(&column, band, wrap, true),
        Wrap::Panorama => column,
    }
}

/// [`level`] along the line from top to bottom, or `down` the picture across the one from left to
/// right.
fn level_line(i: &Img, band: f32, wrap: Wrap, down: bool) -> Img {
    let (n, along) = if down { (i.h, i.w) } else { (i.w, i.h) };
    let place = |p: usize, q: usize| if down { (q, p) } else { (p, q) };
    let (middle, reach) = (n / 2, n as f32 * band);
    let mut out = i.clone();
    for ch in 0..i.c {
        let get = |p: usize, q: usize| {
            let (x, y) = place(p, q);
            i.get(x, y, ch)
        };
        // Half the step between the two sides, from the 4 px next to the line on each, and smooth
        // along it, so that no single row shows.
        let half: Vec<f32> = (0..along)
            .map(|q| (0..4).map(|d| get(middle + d, q) - get(middle - 1 - d, q)).sum::<f32>() / 8.0)
            .collect();
        let half = blur(&half, (1, along), 6, wrap);
        for (q, half) in half.iter().enumerate() {
            for p in middle.saturating_sub(reach as usize)..n.min(middle + reach as usize) {
                let from = p as f32 + 0.5 - middle as f32;
                let less = from.signum() * half * (1.0 - img::smoothstep(0.0, reach, from.abs()));
                let (x, y) = place(p, q);
                out.set(x, y, ch, get(p, q) - less);
            }
        }
    }
    out
}

/// The repaint mask for the ends of a tile's cross, for the tile turned by one quarter
/// ([`turn`]): white in a soft disc round each of the two places where an arm of [`seam_mask`]'s
/// cross meets itself across the wrap. SDXL paints both ends of an arm without knowing that they
/// are neighbours, and where the picture has large shapes that is a cut (clouds; see
/// [`ends_meet`]).
#[must_use]
pub fn ends_mask(w: usize, h: usize, band: f32) -> Img {
    // The solid part of the disc, 0.6 of its radius, spans the arm.
    let radius = band / 0.6;
    let from = |v: usize, n: usize, at: f32| (v as f32 + 0.5) / n as f32 - at;
    Img::from_fn(w, h, 3, |x, y| {
        let d = [(0.25, 0.75), (0.75, 0.25)].map(|(cx, cy)| from(x, w, cx).hypot(from(y, h, cy)) / radius);
        let v = 1.0 - img::smoothstep(0.6, 1.0, d[0].min(d[1]));
        [v, v, v, 1.0]
    })
}

/// Whether the arms of a tile's repainted cross, `band` wide to each side, meet across the wrap.
#[must_use]
pub fn ends_meet(t: &Img, band: f32) -> bool {
    [false, true].into_iter().all(|down| {
        let (n, across) = if down { (t.h, t.w) } else { (t.w, t.h) };
        let (middle, reach) = (across / 2, (across as f32 * band) as usize);
        let arm = &lines(t, down)[(middle - reach) * n..(middle + reach) * n];
        wrap_step(arm, n) <= MAX_STEP
    })
}

/// The repainted part put into the picture: `painted`, with the picture's own grain and tone,
/// where `mask` is white, and nothing but `base` where it is black.
#[must_use]
pub fn join(base: &Img, painted: &Img, mask: &Img, wrap: Wrap) -> Img {
    let grained = match_grain(base, painted, mask, wrap);
    keep_outside(base, &match_tone(base, &grained, mask, wrap), mask)
}

/// `painted` where `mask` is white, `base` where it is black. SDXL's trip through the latent
/// space changes every pixel, not only those under its mask, so without this the borders that
/// [`roll`] joined come apart again.
fn keep_outside(base: &Img, painted: &Img, mask: &Img) -> Img {
    Img::from_fn(base.w, base.h, base.c, |x, y| {
        let k = mask.get(x, y, 0);
        let mut px = [0.0_f32; 4];
        for (ch, v) in px.iter_mut().enumerate().take(base.c) {
            *v = base.get(x, y, ch) * (1.0 - k) + painted.get(x, y, ch) * k;
        }
        px
    })
}

/// One channel of a picture, row by row.
fn plane(i: &Img, ch: usize) -> Vec<f32> {
    (0..i.w * i.h).map(|k| i.get(k % i.w, k / i.w, ch)).collect()
}

/// [`img::box_blur_wrap`], but a panorama's top and bottom rows are not neighbours: each goes on
/// outwards as it is.
fn blur(src: &[f32], (w, h): (usize, usize), r: usize, wrap: Wrap) -> Vec<f32> {
    let more = r - wrap.down(r);
    let mut tall = Vec::with_capacity(w * (h + 2 * more));
    for y in 0..h + 2 * more {
        let y = y.saturating_sub(more).min(h - 1);
        tall.extend_from_slice(&src[y * w..(y + 1) * w]);
    }
    img::box_blur_wrap(&tall, w, h + 2 * more, r)[more * w..(more + h) * w].to_vec()
}

/// `painted` with the fine detail that the trip through SDXL took from it, or it gave too much of.
/// Where `mask` is black, `base` and `painted` are one picture before and after that trip, so the
/// ratio of their detail there is what the repainted part lost too. On a fine, even grain that
/// part showed as a smooth cross (`bugatti_tourbillon_sub_grain`: a quarter of its detail gone).
fn match_grain(base: &Img, painted: &Img, mask: &Img, wrap: Wrap) -> Img {
    let size = (base.w, base.h);
    let outside: Vec<usize> = plane(mask, 0)
        .iter()
        .enumerate()
        .filter_map(|(k, v)| (*v < 0.01).then_some(k))
        .collect();
    let mut out = painted.clone();
    for ch in 0..painted.c {
        let (mut b, mut p) = (plane(base, ch), plane(painted, ch));
        // Three sizes of detail, each what a wider blur takes away.
        for r in [1, 2, 4] {
            let (b_low, p_low) = (blur(&b, size, r, wrap), blur(&p, size, r, wrap));
            let energy =
                |v: &[f32], low: &[f32]| -> f64 { outside.iter().map(|&k| f64::from(v[k] - low[k]).powi(2)).sum() };
            let (want, have) = (energy(&b, &b_low), energy(&p, &p_low));
            if want > 0.0 && have > 0.0 {
                let more = (want / have).sqrt().clamp(0.5, 2.0) as f32 - 1.0;
                for (k, (v, low)) in p.iter().zip(&p_low).enumerate() {
                    let (x, y) = (k % size.0, k / size.0);
                    out.set(x, y, ch, out.get(x, y, ch) + more * (v - low));
                }
            }
            (b, p) = (b_low, p_low);
        }
    }
    out
}

/// Cells across the small pictures that [`match_tone`] compares: 8 px each at 1024 px.
const TONE_CELLS: usize = 128;

/// `painted` with its tone under `mask` held to the ups and downs that the picture has elsewhere.
/// SDXL paints the cross a little lighter or darker than what it joins, and on an even material
/// that shows as straight edges (`alcantara_black`: three times its own changes). Clouds keep
/// what was painted: their own changes are as large.
fn match_tone(base: &Img, painted: &Img, mask: &Img, wrap: Wrap) -> Img {
    let cell = base.w.max(base.h).div_ceil(TONE_CELLS);
    let size = (base.w.div_ceil(cell), base.h.div_ceil(cell));
    let round = wrap == Wrap::Tile;
    let small = |i: &Img| i.resize(size.0, size.1, round);
    let (b, p, m) = (small(base), small(painted), plane(&small(mask), 0));
    let under: Vec<bool> = m.iter().map(|k| *k > 0.0).collect();
    // The same cross a quarter of the picture away, where nothing was repainted.
    let away = window(
        &b,
        (size.0 / 4) as isize,
        wrap.down(size.1 / 4) as isize,
        size.0,
        size.1,
    );
    let mut fix = Img::new(size.0, size.1, painted.c);
    for ch in 0..painted.c {
        let tone = |i: &Img| blur(&plane(i, ch), size, 2, wrap);
        // How far the tone under the mask is from the one that the picture round it leads to.
        let off = |i: &Img, round_it: &Img| -> Vec<f32> {
            let led = bridge(&tone(round_it), &under, size, wrap);
            tone(i).iter().zip(led).map(|(t, l)| t - l).collect()
        };
        let energy = |v: &[f32]| -> f64 {
            let full = v.iter().zip(&m).filter(|(_, k)| **k > 0.99);
            full.map(|(v, _)| f64::from(*v).powi(2)).sum()
        };
        let new = off(&p, &b);
        let (has, may) = (energy(&new), energy(&off(&away, &away)));
        if has > may {
            let less = (may / has).sqrt() as f32 - 1.0;
            for (k, v) in new.iter().enumerate().filter(|(k, _)| under[*k]) {
                fix.set(k % size.0, k / size.0, ch, less * v);
            }
        }
    }
    let fix = fix.resize(painted.w, painted.h, round);
    let mut out = painted.clone();
    for (v, f) in out.data.iter_mut().zip(&fix.data) {
        *v += f;
    }
    out
}

/// `low` with the part `under` the mask replaced by the smooth surface that joins what is round it
/// (Laplace's equation, by over-relaxation).
fn bridge(low: &[f32], under: &[bool], (w, h): (usize, usize), wrap: Wrap) -> Vec<f32> {
    let (sum, n) = low
        .iter()
        .zip(under)
        .filter(|(_, u)| !**u)
        .fold((0.0_f32, 0.0_f32), |(s, n), (v, _)| (s + v, n + 1.0));
    let mut f = low.to_vec();
    let cells: Vec<usize> = (0..w * h).filter(|k| under[*k]).collect();
    for &k in &cells {
        f[k] = sum / n.max(1.0);
    }
    for _ in 0..60 {
        for &k in &cells {
            let (x, y) = (k % w, k / w);
            // A panorama ends at its top and bottom rows.
            let (above, below) = match wrap {
                Wrap::Tile => ((y + h - 1) % h, (y + 1) % h),
                Wrap::Panorama => (y.saturating_sub(1), (y + 1).min(h - 1)),
            };
            let round = f[above * w + x] + f[below * w + x] + f[y * w + (x + w - 1) % w] + f[y * w + (x + 1) % w];
            f[k] += 1.7 * (0.25 * round - f[k]);
        }
    }
    f
}

/// The texture laid 2x2 (a panorama 2x1) at up to 1024 px a copy: the sheet that shows a wrap or
/// a repeat to the eye.
#[must_use]
pub fn sheet(t: &Img, wrap: Wrap) -> Img {
    let k = (t.w / 1024).max(1);
    let small = t.resize(t.w / k, t.h / k, false);
    window(&small, 0, 0, small.w * 2, small.h + wrap.down(small.h))
}

/// The limits of [`vet`], set on tiles Tools · Asset check had already judged (2026-12-22): sound
/// ones have a step of 1.07 at most, a copy of 0.76 and a repeat of 0.41 at least; faulty ones
/// have a step of 2.0 at least, a copy of 0.00 and a repeat of 0.09. The step in the middle has the
/// same limit: four tiles without a line there read 1.38 at most, two panoramas with one 3.8 and 7.7.
const MAX_STEP: f32 = 1.5;
/// See [`MAX_STEP`].
const MIN_COPY: f32 = 0.1;
/// See [`MAX_STEP`].
const MIN_REPEAT: f32 = 0.25;

/// What [`vet`] measured along one axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    /// The step across the wrap over the 99th percentile of the steps between neighbours inside.
    pub step: f32,
    /// How far the borders are from the centre, over how far any two places half a texture apart
    /// are. 0 when the centre was pasted over the borders.
    pub copy: f32,
    /// How far the texture is from itself at the shift that matches best, over the mean of all
    /// shifts. 0 for one stamp repeated.
    pub repeat: f32,
    /// That shift in px.
    pub every: usize,
    /// The step in the middle, where the picture's own two borders met before the repaint, measured
    /// as `step` is.
    pub middle: f32,
}

/// What [`vet`] measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    /// Left to right.
    pub x: Axis,
    /// Top to bottom; `None` for a panorama.
    pub y: Option<Axis>,
    /// What [`drift`] measured; `None` without SDXL's picture.
    pub drift: Option<f32>,
}

impl Report {
    /// What is wrong, in words. Empty for a sound texture.
    #[must_use]
    pub fn faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (edges, axis) in [("left and right", Some(self.x)), ("top and bottom", self.y)] {
            let Some(a) = axis else { continue };
            if a.step > MAX_STEP {
                out.push(format!(
                    "the {edges} edges do not meet (step {:.2}, limit {MAX_STEP})",
                    a.step
                ));
            }
            if a.copy < MIN_COPY {
                out.push(format!(
                    "the {edges} edges are a copy of the centre ({:.2}, limit {MIN_COPY})",
                    a.copy
                ));
            }
            if a.middle > MAX_STEP {
                out.push(format!(
                    "the {edges} edges of SDXL's picture still meet in a line through the middle \
                     (step {:.2}, limit {MAX_STEP})",
                    a.middle
                ));
            }
            // A panorama may be symmetric (two equal softboxes); a surface may not be a stamp.
            if self.y.is_some() && a.repeat < MIN_REPEAT {
                out.push(format!(
                    "one stamp repeats every {} px between the {edges} edges ({:.2}, limit {MIN_REPEAT})",
                    a.every, a.repeat
                ));
            }
        }
        if let Some(far) = self.drift.filter(|far| *far > MAX_DRIFT) {
            out.push(format!(
                "this is not the picture SDXL drew: noise or other content away from the repainted seam \
                 ({far:.2}, limit {MAX_DRIFT})"
            ));
        }
        out
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (name, axis) in [("x", Some(self.x)), ("; y", self.y)] {
            let Some(a) = axis else { continue };
            write!(
                f,
                "{name}: wrap step {:.2}, middle step {:.2}, border copy {:.2}, repeat {:.2} at {} px",
                a.step, a.middle, a.copy, a.repeat, a.every
            )?;
        }
        if let Some(far) = self.drift {
            write!(f, "; {far:.2} from SDXL's picture")?;
        }
        Ok(())
    }
}

/// Measures the three faults that sent tiles back from Tools · Asset check: borders that do not
/// meet, borders that are a copy of the centre, and one stamp repeated inside the tile. And a
/// fourth: a straight line through the middle, where SDXL's own borders met before the repaint.
#[must_use]
pub fn vet(t: &Img, wrap: Wrap) -> Report {
    Report {
        x: axis(&lines(t, false), t.w),
        y: (wrap == Wrap::Tile).then(|| axis(&lines(t, true), t.h)),
        drift: None,
    }
}

/// The limit of [`drift`].
const MAX_DRIFT: f32 = 0.07;
/// The cells that [`drift`] compares, in px of SDXL's picture: one of its latent picture's.
const DRIFT_CELL: usize = 8;
/// Ups and downs that [`drift`] adds to a picture's own, 8 of 255 levels: on an even surface the
/// upscaler's own small changes would count for too much.
const EVEN: f64 = 8.0 / 255.0;

/// How far a finished texture is from `base`, the picture SDXL drew (not rolled), over that
/// picture's own ups and downs. The places that were painted again ([`seam_mask`], [`ends_mask`])
/// do not count.
///
/// Compared as cells of [`DRIFT_CELL`] px: the 4x upscaler draws finer detail its own way, so there a
/// sound texture can be as far off as a damaged one, but it keeps every broader tone. The seam pass
/// of 2026-11-27 to 2026-12-22 left noise of that size in every tile, and no other test here saw it.
#[must_use]
pub fn drift(base: &Img, t: &Img, band: f32, wrap: Wrap) -> f32 {
    let size = (base.w.div_ceil(DRIFT_CELL), base.h.div_ceil(DRIFT_CELL));
    let tone = |i: &Img| lines(&i.resize(size.0, size.1, wrap == Wrap::Tile), false);
    let mut again = plane(&seam_mask(size.0, size.1, band, wrap), 0);
    if wrap == Wrap::Tile {
        let ends = turn(&ends_mask(size.0, size.1, band), -1);
        again.iter_mut().zip(plane(&ends, 0)).for_each(|(a, e)| *a = a.max(e));
    }
    let again = blur(&again, size, 1, wrap);
    let ups_and_downs = |v: &[f32]| -> f64 {
        let low = blur(v, size, 1, wrap);
        let kept = v.iter().zip(&low).zip(&again).filter(|(_, a)| **a < 1e-3);
        let (sum, n) = kept.fold((0.0, 0.0), |(sum, n), ((v, low), _)| {
            (sum + f64::from(v - low).powi(2), n + 1.0)
        });
        (sum / f64::max(n, 1.0)).sqrt()
    };
    let (drawn, made) = (tone(&roll(base, wrap)), tone(t));
    let off: Vec<f32> = made.iter().zip(&drawn).map(|(m, d)| m - d).collect();
    (ups_and_downs(&off) / (ups_and_downs(&drawn) + EVEN)) as f32
}

/// A picture's brightness row by row, or `down` its columns. As stored: the eye sees a seam in the
/// encoded picture.
fn lines(t: &Img, down: bool) -> Vec<f32> {
    let grey = |x: usize, y: usize| match t.c {
        0..=2 => t.get(x, y, 0),
        _ => 0.2126 * t.get(x, y, 0) + 0.7152 * t.get(x, y, 1) + 0.0722 * t.get(x, y, 2),
    };
    let n = if down { t.h } else { t.w };
    (0..t.w * t.h)
        .map(|i| if down { grey(i / n, i % n) } else { grey(i % n, i / n) })
        .collect()
}

/// The value that `share` of `values` are at or below.
fn quantile(values: &[f64], share: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[((sorted.len() - 1) as f64 * share) as usize]
}

/// The sum over `lines` lines of a difference that 8 bits cannot tell from none, so a flat texture
/// is sound and not a division by zero.
fn equal(lines: usize) -> f64 {
    lines as f64 * 1e-4
}

/// The step across the wrap of lines of `n` px, over the 99th percentile of the steps between
/// neighbours inside.
fn wrap_step(px: &[f32], n: usize) -> f32 {
    steps(px, n)[0]
}

/// The steps between neighbours in lines of `n` px, over the 99th percentile of those inside.
/// Position 0 is the step across the wrap.
fn steps(px: &[f32], n: usize) -> Vec<f32> {
    // Per position: the summed difference to the neighbour before it.
    let mut step = vec![0.0_f64; n];
    for line in px.chunks_exact(n) {
        let mut before = line[n - 1];
        for (s, &v) in step.iter_mut().zip(line) {
            *s += f64::from((v - before).abs());
            before = v;
        }
    }
    let usual = quantile(&step[1..], 0.99).max(equal(px.len() / n));
    step.iter().map(|s| (s / usual) as f32).collect()
}

/// [`vet`] along lines of `n` px.
fn axis(px: &[f32], n: usize) -> Axis {
    let half = n / 2;
    if half < 8 {
        return Axis {
            step: 0.0,
            copy: 1.0,
            repeat: 1.0,
            every: 0,
            middle: 0.0,
        };
    }
    // Per position: the summed difference to the place half a texture on.
    let mut far = vec![0.0_f64; half];
    for line in px.chunks_exact(n) {
        for (d, (a, b)) in far.iter_mut().zip(line.iter().zip(&line[half..])) {
            *d += f64::from((a - b).abs());
        }
    }
    let lines = px.len() / n;
    let strip = (n / 512).max(1);
    let border = (far[..strip].iter().sum::<f64>() + far[half - strip..].iter().sum::<f64>()) / (2 * strip) as f64;
    let middle = quantile(&far, 0.5);

    // The texture against itself at every shift up to half of it, on a grid of samples.
    let (skip, stride) = ((lines / 64).max(1), (n / 256).max(1));
    let mut shift = vec![0.0_f64; half + 1];
    let mut samples = 0.0;
    for line in px.chunks_exact(n).step_by(skip) {
        for i in (0..n).step_by(stride) {
            samples += 1.0;
            for (s, d) in shift.iter_mut().enumerate() {
                let j = if i + s < n { i + s } else { i + s - n };
                *d += f64::from((line[i] - line[j]).abs());
            }
        }
    }
    let tail = &shift[half / 4..];
    let mean = tail.iter().sum::<f64>() / tail.len() as f64;
    // Every texture matches itself at a small shift: a repeat counts from where it first does not.
    let from = shift.iter().position(|&d| d > 0.8 * mean).unwrap_or(half);
    let every = (from..=half)
        .min_by(|&a, &b| shift[a].total_cmp(&shift[b]))
        .unwrap_or(half);
    let step = steps(px, n);
    Axis {
        middle: step[half - strip..=half + strip].iter().copied().fold(0.0, f32::max),
        step: step[0],
        copy: if middle > equal(lines) {
            (border / middle) as f32
        } else {
            1.0
        },
        repeat: if mean > samples * 1e-4 {
            (shift[every] / mean) as f32
        } else {
            1.0
        },
        every,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A repeatable value in 0..1 for a grid point.
    fn hash(x: usize, y: usize, seed: u32) -> f32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed;
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        (h ^ (h >> 15)) as f32 / u32::MAX as f32
    }

    /// Smooth random blobs of `cell` px with a little grain, and no wrap: what SDXL returns.
    fn picture(n: usize, cell: usize, seed: u32) -> Img {
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t * t * (3.0 - 2.0 * t);
        Img::from_fn(n, n, 3, |x, y| {
            let (cx, cy) = (x / cell, y / cell);
            let (tx, ty) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
            let top = mix(hash(cx, cy, seed), hash(cx + 1, cy, seed), tx);
            let low = mix(hash(cx, cy + 1, seed), hash(cx + 1, cy + 1, seed), tx);
            let v = 0.2 + 0.5 * mix(top, low, ty) + 0.05 * hash(x, y, seed ^ 7);
            [v, v * 0.9, v * 0.8, 1.0]
        })
    }

    /// What SDXL hands back for a rolled picture: the cross repainted, and every other pixel moved
    /// as well, smoothly inside but not across the wrap.
    fn repainted(rolled: &Img, mask: &Img) -> Img {
        let (other, drift) = (picture(rolled.w, 16, 99), picture(rolled.w, 8, 5));
        Img::from_fn(rolled.w, rolled.h, 3, |x, y| {
            let k = mask.get(x, y, 0);
            let moved = drift.get(x, y, 0) - 0.475;
            let v = |ch: usize| (rolled.get(x, y, ch) + moved) * (1.0 - k) + other.get(x, y, ch) * k;
            [v(0), v(1), v(2), 1.0]
        })
    }

    #[test]
    fn a_picture_that_was_never_joined_is_refused_for_its_edges() {
        let faults = vet(&picture(256, 16, 1), Wrap::Tile).faults();
        assert_eq!(faults.len(), 2, "{faults:?}");
        assert!(faults.iter().all(|f| f.contains("do not meet")), "{faults:?}");
    }

    #[test]
    fn the_new_join_passes_where_the_old_one_is_refused() {
        let rolled = roll(&picture(256, 16, 1), Wrap::Tile);
        let mask = seam_mask(256, 256, 0.08, Wrap::Tile);
        let painted = repainted(&rolled, &mask);

        // The old way: the repainted picture as it came, then its edges covered with its centre.
        let faults = vet(&painted, Wrap::Tile).faults();
        assert_eq!(faults.len(), 2, "{faults:?}");
        assert!(faults.iter().all(|f| f.contains("do not meet")), "{faults:?}");
        let faults = vet(&img::make_seamless(&painted, 0.04), Wrap::Tile).faults();
        assert_eq!(faults.len(), 2, "{faults:?}");
        assert!(faults.iter().all(|f| f.contains("copy of the centre")), "{faults:?}");

        // The new way: the picture's own pixels everywhere but in the cross.
        let joined = keep_outside(&rolled, &painted, &mask);
        assert_eq!(vet(&joined, Wrap::Tile).faults(), Vec::<String>::new());
        for (x, y) in [(0, 0), (255, 40), (60, 255), (60, 60)] {
            assert_eq!(joined.get(x, y, 0), rolled.get(x, y, 0), "({x}, {y})");
        }
        assert_eq!(
            joined.get(128, 60, 0),
            painted.get(128, 60, 0),
            "the cross is repainted"
        );
    }

    /// `v` for every pixel, in grey.
    fn grey(n: usize, mut v: impl FnMut(usize, usize) -> f32) -> Img {
        Img::from_fn(n, n, 3, |x, y| {
            let v = v(x, y);
            [v, v, v, 1.0]
        })
    }

    /// The trip through SDXL as half a blur: the same picture, softer.
    fn softer(src: &Img) -> Img {
        let low = img::box_blur_wrap(&plane(src, 0), src.w, src.h, 1);
        grey(src.w, |x, y| 0.5 * (low[y * src.w + x] + src.get(x, y, 0)))
    }

    #[test]
    fn the_repainted_cross_gets_its_grain_back() {
        let base = picture(256, 16, 1);
        let mask = seam_mask(256, 256, 0.08, Wrap::Tile);
        let soft = softer(&base);
        // What SDXL painted into the cross is three times as rough as the picture.
        let painted = grey(256, |x, y| {
            soft.get(x, y, 0) + 2.0 * mask.get(x, y, 0) * (soft.get(x, y, 0) - 0.45)
        });
        // The fine detail down a column where the big shapes are level: the steps between neighbours.
        let grain = |i: &Img, x: usize| -> f32 { (0..256).map(|y| (i.get(x, y, 0) - i.get(x + 1, y, 0)).abs()).sum() };
        let back = match_grain(&base, &painted, &mask, Wrap::Tile);
        let lost = grain(&base, 48) / grain(&painted, 48);
        let (beside, inside) = (
            grain(&back, 48) / grain(&painted, 48),
            grain(&back, 128) / grain(&painted, 128),
        );
        assert!(lost > 1.3, "the blur took {lost}");
        assert!(
            (beside / lost - 1.0).abs() < 0.25,
            "beside the cross {beside} of {lost}"
        );
        assert!(
            (inside / beside - 1.0).abs() < 0.1,
            "in the cross {inside}, beside it {beside}"
        );
    }

    #[test]
    fn an_even_surface_shows_no_cross_and_clouds_keep_what_was_painted() {
        let mask = seam_mask(256, 256, 0.08, Wrap::Tile);
        let core: Vec<(usize, usize)> = (0..256 * 256)
            .map(|k| (k % 256, k / 256))
            .filter(|&(x, y)| mask.get(x, y, 0) > 0.99)
            .collect();
        let mean = |i: &Img| core.iter().map(|&(x, y)| i.get(x, y, 0)).sum::<f32>() / core.len() as f32;
        let apart = |a: &Img, b: &Img| -> f32 {
            let sum: f32 = core
                .iter()
                .map(|&(x, y)| (a.get(x, y, 0) - b.get(x, y, 0)).powi(2))
                .sum();
            (sum / core.len() as f32).sqrt()
        };
        // SDXL painted the cross a quarter darker than the surface it joins, which is even but for
        // a slow change from side to side.
        let even = grey(256, |x, y| {
            0.4 + 0.1 * (x as f32 * std::f32::consts::TAU / 256.0).sin() + 0.05 * hash(x, y, 3)
        });
        let darker = grey(256, |x, y| even.get(x, y, 0) - 0.1 * mask.get(x, y, 0));
        let joined = join(&even, &darker, &mask, Wrap::Tile);
        let left = apart(&joined, &even);
        assert!(left < 0.02, "the cross is still {left} off");
        // Clouds painted into clouds go up and down as much as the rest, and stay.
        let sky = picture(256, 32, 1);
        let level = mean(&sky);
        let flat = grey(256, |_, _| level);
        let (moved, own) = (apart(&join(&sky, &sky, &mask, Wrap::Tile), &sky), apart(&sky, &flat));
        assert!(moved < 0.3 * own, "moved by {moved}, its own changes are {own}");
    }

    #[test]
    fn a_panoramas_sky_takes_nothing_from_its_ground() {
        // The same picture before and after SDXL, which took half its grain.
        let view = |grain: f32| grey(256, |x, y| 0.1 + 0.6 * y as f32 / 256.0 + grain * (hash(x, y, 5) - 0.5));
        let (base, painted) = (view(0.06), view(0.03));
        let mask = seam_mask(256, 256, 0.08, Wrap::Panorama);
        let joined = join(&base, &painted, &mask, Wrap::Panorama);
        let row = |i: &Img, y: usize| (118..138).map(|x| i.get(x, y, 0)).sum::<f32>() / 20.0;
        for y in [0, 255] {
            let (new, old) = (row(&joined, y), row(&base, y));
            assert!((new - old).abs() < 0.02, "row {y}: {new} for {old}");
        }
    }

    #[test]
    fn an_arm_that_does_not_meet_itself_is_repainted_inside_a_turned_tile() {
        let (n, band) = (256, 0.08);
        // `into` with other content where `mask` is white, as SDXL leaves it.
        let paint = |into: &Img, mask: &Img, seed: u32| {
            let other = picture(n, 64, seed);
            Img::from_fn(n, n, 3, |x, y| {
                let k = mask.get(x, y, 0);
                let v = |ch: usize| into.get(x, y, ch) * (1.0 - k) + other.get(x, y, ch) * k;
                [v(0), v(1), v(2), 1.0]
            })
        };
        let rolled = roll(&picture(n, 64, 1), Wrap::Tile);
        let crossed = paint(&rolled, &seam_mask(n, n, band, Wrap::Tile), 9);
        assert!(!ends_meet(&crossed, band), "both ends of each arm were painted alone");
        let turned = turn(&crossed, 1);
        let done = turn(&paint(&turned, &ends_mask(n, n, band), 5), -1);
        assert!(ends_meet(&done, band));
        assert!(vet(&done, Wrap::Tile).faults().is_empty(), "{}", vet(&done, Wrap::Tile));
        // Away from the two ends nothing moved.
        assert_eq!(turn(&turned, -1), crossed);
        assert_eq!(done.get(64, 64, 0), crossed.get(64, 64, 0));
    }

    #[test]
    fn a_line_left_in_the_middle_is_refused() {
        // Rolled and not repainted: the borders meet, and the old ones cross in the middle.
        let rolled = roll(&picture(256, 16, 1), Wrap::Tile);
        let faults = vet(&rolled, Wrap::Tile).faults();
        assert!(
            faults.len() == 2 && faults.iter().all(|f| f.contains("line through the middle")),
            "{faults:?}"
        );
    }

    #[test]
    fn two_unlike_sides_meet_in_tone_before_the_repaint() {
        let rough = picture(256, 4, 3);
        for wrap in [Wrap::Tile, Wrap::Panorama] {
            // A pale wall beside a dark one, and in a tile a pale one above a dark one too.
            let walls = Img::from_fn(256, 256, 3, |x, y| {
                let pale = f32::from(x < 128) * 0.3 + f32::from(y < 128 && wrap == Wrap::Tile) * 0.2;
                [0, 1, 2, 2].map(|ch| 0.5 * rough.get(x, y, ch) + pale)
            });
            let made = level(&walls, 0.08, wrap);
            let (before, after) = (vet(&walls, wrap), vet(&made, wrap));
            let middles = |r: &Report| {
                [Some(r.x), r.y]
                    .into_iter()
                    .flatten()
                    .map(|a| a.middle)
                    .collect::<Vec<_>>()
            };
            assert!(middles(&before).iter().all(|m| *m > 2.0), "{before}");
            assert!(middles(&after).iter().all(|m| *m < 1.1), "{after}");
            // Whatever the repaint leaves alone is as it was.
            let mask = seam_mask(256, 256, 0.08, wrap);
            let same = |x: usize, y: usize| (0..3).all(|ch| (made.get(x, y, ch) - walls.get(x, y, ch)).abs() < 1e-6);
            assert!((0..256 * 256).all(|k| mask.get(k % 256, k / 256, 0) > 0.0 || same(k % 256, k / 256)));
        }
    }

    #[test]
    fn noise_outside_the_cross_is_refused_and_a_sharper_upscale_is_not() {
        let band = 0.08;
        let base = picture(256, 16, 1);
        let rolled = roll(&base, Wrap::Tile);
        let mask = seam_mask(256, 256, band, Wrap::Tile);
        let ends = turn(&ends_mask(256, 256, band), -1);
        let (other, noise) = (turn(&picture(256, 16, 99), 1), roll(&picture(256, 16, 5), Wrap::Tile));
        // Twice the size, with the cross and its ends painted anew, and `grain` and `left` over: finer
        // detail that the upscaler invents, and the noise that the old seam pass left in.
        let made = |grain: f32, left: f32| {
            Img::from_fn(512, 512, 3, |x, y| {
                let (u, v) = (x / 2, y / 2);
                let k = mask.get(u, v, 0).max(ends.get(u, v, 0));
                let more = grain * (hash(x, y, 8) - 0.5) + left * (noise.get(u, v, 0) - 0.475);
                [0, 1, 2, 2].map(|ch| (rolled.get(u, v, ch) + more) * (1.0 - k) + other.get(u, v, ch) * k)
            })
        };
        let far = |t: &Img| drift(&base, t, band, Wrap::Tile);
        let (sound, noisy) = (made(0.1, 0.0), made(0.0, 0.2));
        // The cross and its ends, both painted with another picture, do not count.
        assert!(far(&made(0.0, 0.0)) < 0.1 * MAX_DRIFT, "{}", far(&made(0.0, 0.0)));
        assert!(far(&sound) < 0.5 * MAX_DRIFT, "sound: {}", far(&sound));
        assert!(far(&noisy) > 1.5 * MAX_DRIFT, "noisy: {}", far(&noisy));
        // No other test of a tile sees that noise.
        let mut report = vet(&noisy, Wrap::Tile);
        assert_eq!(report.faults(), Vec::<String>::new());
        report.drift = Some(far(&noisy));
        let faults = report.faults();
        assert!(
            faults.len() == 1 && faults[0].contains("not the picture SDXL drew"),
            "{faults:?}"
        );
        // Nor is it the same picture when nobody rolled it.
        assert!(far(&base) > 1.5 * MAX_DRIFT, "not rolled: {}", far(&base));
    }

    #[test]
    fn a_panorama_is_compared_away_from_its_column_only() {
        let base = picture(256, 16, 1).crop(0, 0, 256, 128);
        let rolled = roll(&base, Wrap::Panorama);
        let mask = seam_mask(256, 128, 0.08, Wrap::Panorama);
        let other = picture(256, 16, 99);
        // The column painted anew; `rows` px of other content at the top.
        let made = |rows: usize| {
            Img::from_fn(256, 128, 3, |x, y| {
                let k = if y < rows { 1.0 } else { mask.get(x, y, 0) };
                [0, 1, 2, 2].map(|ch| rolled.get(x, y, ch) * (1.0 - k) + other.get(x, y, ch) * k)
            })
        };
        let far = |t: &Img| drift(&base, t, 0.08, Wrap::Panorama);
        assert!(far(&made(0)) < 0.1 * MAX_DRIFT, "{}", far(&made(0)));
        assert!(far(&made(16)) > MAX_DRIFT, "{}", far(&made(16)));
    }

    #[test]
    fn a_stamp_is_refused_and_a_weave_that_varies_is_not() {
        let unit = picture(32, 8, 3);
        let stamped = Img::from_fn(256, 256, 3, |x, y| {
            let v = unit.get(x % 32, y % 32, 0);
            [v, v, v, 1.0]
        });
        let report = vet(&stamped, Wrap::Tile);
        assert!(report.x.repeat < 0.01 && report.x.every.is_multiple_of(32), "{report}");
        assert!(
            report.faults().iter().any(|f| f.contains("one stamp repeats")),
            "{report}"
        );
        // The same grid of tows, each with its own tone.
        let woven = Img::from_fn(256, 256, 3, |x, y| {
            let v = 0.5 * unit.get(x % 32, y % 32, 0) + 0.4 * hash(x / 32, y / 32, 11);
            [v, v, v, 1.0]
        });
        let report = vet(&woven, Wrap::Tile);
        assert!(
            !report.faults().iter().any(|f| f.contains("one stamp repeats")),
            "{report}"
        );
    }

    #[test]
    fn a_flat_tile_and_a_tiny_one_are_sound() {
        let flat = Img::from_fn(64, 64, 3, |_, _| [0.3, 0.3, 0.3, 1.0]);
        assert_eq!(vet(&flat, Wrap::Tile).faults(), Vec::<String>::new());
        assert_eq!(vet(&Img::new(8, 8, 1), Wrap::Tile).faults(), Vec::<String>::new());
    }

    #[test]
    fn a_panorama_wraps_left_to_right_only() {
        // Dark ground, light sky: top and bottom never meet, and need not.
        let sky = picture(256, 16, 21);
        let base = Img::from_fn(256, 128, 3, |x, y| {
            let v = 0.4 * sky.get(x, y, 0) + 0.5 * y as f32 / 128.0;
            [v, v, v, 1.0]
        });
        let rolled = roll(&base, Wrap::Panorama);
        assert_eq!(rolled.get(0, 5, 0), base.get(128, 5, 0));
        let mask = seam_mask(256, 128, 0.08, Wrap::Panorama);
        assert!(mask.get(128, 3, 0) > 0.99 && mask.get(20, 64, 0) < 0.01);
        let report = vet(&level(&rolled, 0.08, Wrap::Panorama), Wrap::Panorama);
        assert!(report.y.is_none());
        assert_eq!(report.faults(), Vec::<String>::new());
        assert_eq!(
            vet(&base, Wrap::Panorama).faults().len(),
            1,
            "unrolled, its sides do not meet"
        );
        assert!(
            !vet(&rolled, Wrap::Tile).faults().is_empty(),
            "as a surface it would fail"
        );
        let two = sheet(&rolled, Wrap::Panorama);
        assert_eq!((two.w, two.h), (512, 128));
    }

    #[test]
    fn padding_shows_the_far_side_and_comes_off_after_the_upscale() {
        // An upscale that repeats each pixel: the cut has to bring the texture back whole.
        let twice = |i: &Img| {
            Img::from_fn(i.w * 2, i.h * 2, 3, |x, y| {
                [0, 1, 2, 2].map(|ch| i.get(x / 2, y / 2, ch))
            })
        };
        let t = picture(64, 8, 4);
        let padded = pad(&t, 4, Wrap::Tile);
        assert_eq!((padded.w, padded.h), (72, 72));
        assert_eq!(padded.get(0, 0, 0), t.get(60, 60, 0));
        assert_eq!(padded.get(71, 10, 1), t.get(3, 6, 1));
        assert_eq!(unpad(&twice(&padded), (64, 64), 4, 2, Wrap::Tile), Some(twice(&t)));
        assert_eq!(unpad(&padded, (64, 64), 4, 2, Wrap::Tile), None, "not upscaled");
        let wide = pad(&t, 4, Wrap::Panorama);
        assert_eq!((wide.w, wide.h), (72, 64));
        assert_eq!(unpad(&twice(&wide), (64, 64), 4, 2, Wrap::Panorama), Some(twice(&t)));
    }
}
