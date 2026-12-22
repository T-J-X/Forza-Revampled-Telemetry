//! `scrim-plate <masters> <direction map> <out>`: cuts the runtime pieces of the forged-carbon
//! blanking plate (the dash blocker's carbon styles) out of the Blender masters of the hero scrim
//! recipe (`plate/v2`: `body_<finish>/beauty_<key>.png`, `corner_<finish>.png`,
//! `edge_<finish>.png`, `screw_ti.png`, `dzus.png`) and the forged texture's fibre-direction map
//! (`forged_carbon_v3b_direction.png`).
//!
//! Every piece comes out at 1:1 in 4K px, box-filtered in linear light with premultiplied alpha:
//! - `<finish>/body.png`: one 2048 px repeat of the plate's face under three positions of the key
//!   light, each a grey render in its own colour channel (red: swung left, green: at rest, blue:
//!   swung right), which the kit mixes and lights (`fh6_kit::Relight`). Each flake gets the fine
//!   lines of its own fibres, its darks go down and its glints stay ([`Tone`]). All of that is
//!   worked out at the masters' 4096 px and box-filtered last;
//! - `<finish>/frame.png`: a 192 px 9-slice of the plate's rim (64 px corners and edges: 16 px
//!   of shadow gap and transparency outside, the machined edge, then about 10 px of plate that
//!   fades out so the tiled face shows through), with the centre empty;
//! - `screw.png`, `dzus.png`: the fasteners, 32 px;
//! - `ASSETS.md`: the set's own ledger.
use crate::error::{image_err, Result};
use crate::hero::scrim::ORIGIN;
use crate::img::{self, Img};
use crate::procedural::Rng;
use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::path::Path;

/// Width of one 9-slice cell of the frame, in 4K px (the masters' 16 px gap + 48 px of plate).
pub const CELL: usize = 64;
/// Where the plate starts inside a cell (the shadow gap), in 4K px.
pub const GAP: f32 = 16.0;
/// Corner radius of the plate, in 4K px.
pub const RADIUS: f32 = 28.0;
/// How far into the plate the frame keeps its own pixels before fading to the tiled face.
const KEEP: (f32, f32) = (8.0, 14.0);

/// Box-filters `src` by `k` in linear light with premultiplied alpha (colour stays sRGB-encoded).
fn box_down(src: &Img, k: usize) -> Img {
    let (w, h) = (src.w / k, src.h / k);
    let mut out = Img::new(w, h, 4);
    let n = (k * k) as f32;
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for sy in 0..k {
                for sx in 0..k {
                    let (px, py) = (x * k + sx, y * k + sy);
                    let a = if src.c == 4 { src.get(px, py, 3) } else { 1.0 };
                    for (ch, slot) in acc.iter_mut().take(3).enumerate() {
                        *slot += img::srgb_decode(src.get(px, py, ch.min(src.c - 1))) * a;
                    }
                    acc[3] += a;
                }
            }
            let a = acc[3] / n;
            for (ch, v) in acc.iter().take(3).enumerate() {
                let lin = if acc[3] > 0.0 { v / acc[3] } else { 0.0 };
                out.set(x, y, ch, img::srgb_encode(lin));
            }
            out.set(x, y, 3, a);
        }
    }
    out
}

/// The brightest linear luminance a plate pixel may reach: the A10 cap for parts that are always
/// on screen (Lead · Design, 2026-12-10: the gloss flakes ran near white and washed out the
/// dash's small labels).
pub const LIGHT_CAP: f32 = 0.20;
/// Below this share of the cap the light is left as it is; above it, it rolls off to the cap.
const KNEE: f32 = 0.5;

/// Rolls the linear luminance of every pixel off smoothly to `cap` (hue and saturation kept).
fn cap_light(img: &mut Img, cap: f32) {
    let knee = cap * KNEE;
    let span = cap - knee;
    for y in 0..img.h {
        for x in 0..img.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(img.get(x, y, ch.min(img.c - 1))));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            if l <= knee {
                continue;
            }
            let target = knee + span * (1.0 - (-(l - knee) / span).exp());
            let k = target / l;
            for (ch, v) in lin.iter().enumerate().take(img.c.min(3)) {
                img.set(x, y, ch, img::srgb_encode(v * k));
            }
        }
    }
}

/// [`box_down`], then [`cap_light`] at [`LIGHT_CAP`].
fn down(src: &Img, k: usize) -> Img {
    let mut out = box_down(src, k);
    cap_light(&mut out, LIGHT_CAP);
    out
}
/// How far a point of a top-left corner cell lies inside the plate (negative in the gap).
fn inside_corner(x: f32, y: f32) -> f32 {
    let c = GAP + RADIUS;
    if x < c && y < c {
        RADIUS - ((c - x).hypot(c - y))
    } else {
        (x - GAP).min(y - GAP)
    }
}

/// Texels of one repeat of the plate's face (the kit's `scrim::PLATE_TILE`).
const TILE: usize = 2048;
/// Working texels to one texel of the face, each way. Lines drawn at the final size step from
/// texel to texel and read as rows of beads.
const FINE: usize = 2;
/// Texels a side that the face is worked out at.
const WORK: usize = TILE * FINE;
/// The key's positions in the masters, in the order of the face's colour channels: the render's
/// number and its azimuth in degrees (swung left, at rest, swung right).
const KEYS: [(usize, f32); 3] = [(1, -160.0), (0, -135.0), (2, -110.0)];
/// Seed of the fibre lines.
const LINES_SEED: u64 = 20_261_222;
/// How far the fibre lines lift and lower the face (per standard deviation of the lines).
const LINES: f32 = 0.38;
/// Steps of the fibre lines each way along the fibre, and the working texels per step.
const LINE_STEPS: (usize, f32) = (32, 1.5);
/// The noise that is drawn out into lines, as its width in texels of the face and its share:
/// single filaments and tow bundles.
const LINE_NOISE: [(f32, f32); 2] = [(0.42, 0.95), (2.2, 0.50)];
/// A line ends where the fibre turns by more than this from one step to the next (cosine).
const LINE_TURN: f32 = 0.93;
/// The light the curve of [`Tone`] turns round: darks below it go down, glints above it stay.
const PIVOT: f32 = 0.30;
/// Glints roll off from the first to the second value (linear): the cap for small static glints
/// (Lead · Design, 2026-12-16: p95 at most 0.20, sparse peaks at most 0.35).
const GLINTS: (f32, f32) = (0.20, 0.35);
/// The least correlation between the face's light and its fibre map that counts as lined up (the
/// passed masters measure 0.77; a map shifted by any amount measures 0.0).
const LINED_UP: f32 = 0.4;

/// How a finish's render becomes the runtime face.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tone {
    /// The finish's folder.
    finish: &'static str,
    /// How hard the darks go down (0 leaves them).
    contrast: f32,
    /// The full light on the face, as a share of the render's.
    full: f32,
}

/// The two finishes. The frosted coat was rendered with soft fibres, so its darks have further to
/// go to reach the same black between the flakes.
const TONES: [Tone; 2] = [
    Tone {
        finish: "gloss",
        contrast: 0.30,
        full: 0.51,
    },
    Tone {
        finish: "frosted",
        contrast: 0.95,
        full: 0.66,
    },
];

impl Tone {
    /// The runtime light of a texel that renders at `light` with a fibre line of `line` standard
    /// deviations over it (all linear).
    fn apply(self, light: f32, line: f32) -> f32 {
        let v = light.max(0.0) * (1.0 + LINES * line).clamp(0.25, 2.0);
        let low = v.min(PIVOT);
        let v = (low * (low / PIVOT).powf(self.contrast) + (v - PIVOT).max(0.0)) * self.full;
        let (from, to) = GLINTS;
        if v <= from {
            v
        } else {
            from + (to - from) * (1.0 - (-(v - from) / (to - from)).exp())
        }
    }
}

/// The fibre directions of one square tile, texel by texel.
struct Fibres {
    /// Texels a side.
    n: usize,
    /// Unit direction along the fibre.
    dir: Vec<[f32; 2]>,
    /// 1 on a flake, 0 on bare resin.
    share: Vec<f32>,
}

impl Fibres {
    /// Reads a direction map (red = cos, green = sin, each x 0.5 + 0.5, mid grey on resin) and
    /// lays it the way the body masters show it: the texture starts at the recipe's [`ORIGIN`]
    /// from the middle of the tile, with Blender's y pointing up.
    fn load(path: &Path) -> Result<Self> {
        let map = img::load(path)?;
        let k = whole_texels(path, &map)?;
        let half = WORK as f32 * 0.5;
        let from = |v: usize, origin: f32| {
            let texel = (v as f32 - half - origin * FINE as f32).rem_euclid(WORK as f32) as usize;
            // The middle texel of each block: a mean would blend two flakes at their edge.
            texel.min(WORK - 1) * k + k / 2
        };
        let mut out = Self {
            n: WORK,
            dir: Vec::with_capacity(WORK * WORK),
            share: Vec::with_capacity(WORK * WORK),
        };
        for y in 0..WORK {
            for x in 0..WORK {
                let (sx, sy) = (from(x, ORIGIN[0]), from(y, -ORIGIN[1]));
                let (c, s) = (map.get(sx, sy, 0) * 2.0 - 1.0, map.get(sx, sy, 1) * 2.0 - 1.0);
                let len = c.hypot(s);
                out.dir.push(if len > 1e-3 { [c / len, s / len] } else { [1.0, 0.0] });
                out.share.push(((len - 0.5) / 0.4).clamp(0.0, 1.0));
            }
        }
        Ok(out)
    }

    /// Fine lines along the fibres, in standard deviations (at most 2.2 either way) and 0 on bare
    /// resin: noise at two widths ([`LINE_NOISE`]), smeared along each flake's own direction until
    /// the flake ends.
    fn lines(&self, seed: u64) -> Vec<f32> {
        let n = self.n;
        let mut rng = Rng::new(seed);
        let mut source = vec![0.0; n * n];
        for (width, part) in LINE_NOISE {
            let white: Vec<f32> = (0..n * n).map(|_| normal(&mut rng)).collect();
            let mut soft = gauss_wrap(&white, n, width * FINE as f32);
            to_unit(&mut soft);
            for (s, v) in source.iter_mut().zip(&soft) {
                *s += part * v;
            }
        }
        let (steps, stride) = LINE_STEPS;
        let mut out = vec![0.0; n * n];
        for y in 0..n {
            for x in 0..n {
                let here = y * n + x;
                let (mut sum, mut count) = (source[here], 1.0_f32);
                for sign in [1.0, -1.0] {
                    let (mut px, mut py) = (x as f32, y as f32);
                    let mut d = self.dir[here].map(|v| v * sign);
                    for _ in 0..steps {
                        px += stride * d[0];
                        py += stride * d[1];
                        let next = self.dir[wrap(py.round(), n) * n + wrap(px.round(), n)];
                        let turn = d[0] * next[0] + d[1] * next[1];
                        if turn.abs() <= LINE_TURN {
                            break;
                        }
                        d = next.map(|v| v * turn.signum());
                        sum += between(&source, n, px, py);
                        count += 1.0;
                    }
                }
                out[here] = sum / count.sqrt();
            }
        }
        to_unit(&mut out);
        for (v, share) in out.iter_mut().zip(&self.share) {
            *v = v.clamp(-2.2, 2.2) * share;
        }
        out
    }

    /// How well a render of the face agrees with this map: the correlation, over the flakes, of
    /// its light with the angle between the fibre and a key at `azimuth` degrees.
    fn agreement(&self, face: &[f32], azimuth: f32) -> f32 {
        let (s, c) = azimuth.to_radians().sin_cos();
        let pairs = (0..self.n).step_by(4 * FINE).flat_map(|y| {
            (0..self.n).step_by(4 * FINE).filter_map(move |x| {
                let i = y * self.n + x;
                let along = self.dir[i][0] * c + self.dir[i][1] * s;
                (self.share[i] > 0.5).then(|| ((face[i].max(0.0) + 0.004).ln(), along * along))
            })
        });
        correlation(pairs)
    }
}

/// A whole texel position on an axis of `n` texels that wraps. `v` lies less than `n` outside it:
/// a line is far shorter than the tile.
fn wrap(v: f32, n: usize) -> usize {
    let (v, n) = (v as i64, n as i64);
    (if v < 0 {
        v + n
    } else if v >= n {
        v - n
    } else {
        v
    }) as usize
}

/// An `n` x `n` field between its texels; it wraps at its edges.
fn between(field: &[f32], n: usize, x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let (fx, fy) = (x - left, y - top);
    let (x0, x1) = (wrap(left, n), wrap(left + 1.0, n));
    let row = |y: usize| field[y * n + x0] * (1.0 - fx) + field[y * n + x1] * fx;
    row(wrap(top, n)) * (1.0 - fy) + row(wrap(top + 1.0, n)) * fy
}

/// How many texels of `src` make one of a [`WORK`] texel square.
fn whole_texels(path: &Path, src: &Img) -> Result<usize> {
    let k = src.w / WORK;
    if k == 0 || src.w != k * WORK || src.h != src.w {
        return Err(image_err(
            path,
            format!(
                "expected a square of {WORK} px or a whole multiple of it, found {} x {}",
                src.w, src.h
            ),
        ));
    }
    Ok(k)
}

/// The luminance of a square master at [`WORK`] texels a side, box-filtered in linear light.
fn grey(path: &Path) -> Result<Vec<f32>> {
    let src = img::load(path)?;
    let k = whole_texels(path, &src)?;
    let share = 1.0 / (k * k) as f32;
    let mut out = vec![0.0; WORK * WORK];
    for (y, row) in out.chunks_exact_mut(WORK).enumerate() {
        for (x, v) in row.iter_mut().enumerate() {
            for sy in y * k..(y + 1) * k {
                for sx in x * k..(x + 1) * k {
                    *v += share * img::luma(src.get(sx, sy, 0), src.get(sx, sy, 1), src.get(sx, sy, 2));
                }
            }
        }
    }
    Ok(out)
}

/// A normally distributed number (Box and Muller).
fn normal(rng: &mut Rng) -> f32 {
    let (u, v) = (1.0 - rng.f32(), rng.f32());
    (-2.0 * u.ln()).sqrt() * (TAU * v).cos()
}

/// A Gaussian blur of an `n` x `n` field that wraps at its edges.
fn gauss_wrap(src: &[f32], n: usize, sigma: f32) -> Vec<f32> {
    let reach = (4.0 * sigma).ceil().max(1.0) as usize;
    let mut kernel: Vec<f32> = (0..=2 * reach)
        .map(|i| (-0.5 * ((i as f32 - reach as f32) / sigma).powi(2)).exp())
        .collect();
    let sum: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= sum);
    // How far on the texel under tap `j` lies, counted forwards round the tile.
    let on = |j: usize| (j + n * (1 + reach / n) - reach) % n;
    // Down the columns: whole rows are added up, so the pass reads memory in order.
    let mut down = vec![0.0_f32; src.len()];
    for (y, to) in down.chunks_exact_mut(n).enumerate() {
        for (j, k) in kernel.iter().enumerate() {
            let from = (y + on(j)) % n * n;
            for (t, v) in to.iter_mut().zip(&src[from..from + n]) {
                *t += k * v;
            }
        }
    }
    let mut out = vec![0.0_f32; src.len()];
    for (to, row) in out.chunks_exact_mut(n).zip(down.chunks_exact(n)) {
        for (j, k) in kernel.iter().enumerate() {
            let (start, rest) = row.split_at(on(j));
            let (before, after) = to.split_at_mut(rest.len());
            for (t, v) in before.iter_mut().zip(rest).chain(after.iter_mut().zip(start)) {
                *t += k * v;
            }
        }
    }
    out
}

/// Scales a field to a mean of 0 and a standard deviation of 1.
fn to_unit(field: &mut [f32]) {
    let n = field.len().max(1) as f64;
    let mean = field.iter().map(|v| f64::from(*v)).sum::<f64>() / n;
    let var = field.iter().map(|v| (f64::from(*v) - mean).powi(2)).sum::<f64>() / n;
    let k = 1.0 / var.sqrt().max(1e-9);
    for v in field {
        *v = ((f64::from(*v) - mean) * k) as f32;
    }
}

/// Pearson's correlation (0 for a constant).
fn correlation(pairs: impl Iterator<Item = (f32, f32)>) -> f32 {
    let (mut n, mut x, mut y, mut xx, mut yy, mut xy) = (0.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0);
    for (a, b) in pairs {
        let (a, b) = (f64::from(a), f64::from(b));
        n += 1.0;
        x += a;
        y += b;
        xx += a * a;
        yy += b * b;
        xy += a * b;
    }
    let spread = ((n * xx - x * x) * (n * yy - y * y)).max(0.0).sqrt();
    if spread > 0.0 {
        ((n * xy - x * y) / spread) as f32
    } else {
        0.0
    }
}

/// One finish's runtime face: three grey renders of it in the colour channels (see [`KEYS`]).
/// Returns it with its light's median, 95th percentile and peak at rest, in linear light.
fn face(masters: &Path, tone: Tone, fibres: &Fibres, lines: &[f32]) -> Result<(Img, [f32; 3])> {
    let mut out = Img::new(TILE, TILE, 3);
    let mut stats = [0.0; 3];
    for (channel, (key, azimuth)) in KEYS.into_iter().enumerate() {
        let path = masters
            .join(format!("body_{}", tone.finish))
            .join(format!("beauty_{key}.png"));
        let render = grey(&path)?;
        let fits = fibres.agreement(&render, azimuth);
        if fits < LINED_UP {
            return Err(image_err(
                &path,
                format!("the fibre map does not line up with this render (correlation {fits:.2}): was it rendered with another texture or origin?"),
            ));
        }
        let mut lit = vec![0.0_f32; TILE * TILE];
        for (y, (light, line)) in render.chunks_exact(WORK).zip(lines.chunks_exact(WORK)).enumerate() {
            let row = &mut lit[y / FINE * TILE..][..TILE];
            for (x, (v, l)) in light.iter().zip(line).enumerate() {
                row[x / FINE] += tone.apply(*v, *l) / (FINE * FINE) as f32;
            }
        }
        for (texel, v) in out.data.chunks_exact_mut(3).zip(&lit) {
            texel[channel] = img::srgb_encode(*v);
        }
        if key == 0 {
            lit.sort_by(f32::total_cmp);
            let at = |q: f64| lit[((lit.len() - 1) as f64 * q) as usize];
            stats = [at(0.50), at(0.95), at(1.0)];
        }
    }
    Ok((out, stats))
}

/// Fades the cell's plate pixels out past [`KEEP`], so only the gap, the machined edge and a
/// thin band of plate stay.
fn keep_rim(cell: &mut Img, inside: impl Fn(f32, f32) -> f32) {
    for y in 0..cell.h {
        for x in 0..cell.w {
            let d = inside(x as f32 + 0.5, y as f32 + 0.5);
            let k = 1.0 - img::smoothstep(KEEP.0, KEEP.1, d);
            let a = cell.get(x, y, 3);
            cell.set(x, y, 3, a * k);
        }
    }
}

fn mirror_x(src: &Img) -> Img {
    Img::from_fn(src.w, src.h, src.c, |x, y| px(src, src.w - 1 - x, y))
}

fn mirror_y(src: &Img) -> Img {
    Img::from_fn(src.w, src.h, src.c, |x, y| px(src, x, src.h - 1 - y))
}

fn transpose(src: &Img) -> Img {
    Img::from_fn(src.h, src.w, src.c, |x, y| px(src, y, x))
}

fn px(src: &Img, x: usize, y: usize) -> [f32; 4] {
    let mut v = [0.0, 0.0, 0.0, 1.0];
    for (ch, slot) in v.iter_mut().enumerate().take(src.c) {
        *slot = src.get(x, y, ch);
    }
    v
}

/// The 9-slice frame from a top-left corner cell and a top edge cell.
fn frame(corner: &Img, edge: &Img) -> Img {
    let mut out = Img::new(CELL * 3, CELL * 3, 4);
    let far = CELL * 2;
    out.paste(corner, 0, 0);
    out.paste(&mirror_x(corner), far, 0);
    out.paste(&mirror_y(corner), 0, far);
    out.paste(&mirror_x(&mirror_y(corner)), far, far);
    out.paste(edge, CELL, 0);
    out.paste(&mirror_y(edge), CELL, far);
    let left = transpose(edge);
    out.paste(&left, 0, CELL);
    out.paste(&mirror_x(&left), far, CELL);
    out
}

/// Writes every runtime piece for both finishes, and the set's ledger. Returns the files written.
///
/// # Errors
/// A master that cannot be read, a fibre map that does not fit the masters, or a file that cannot
/// be written.
pub fn build(masters: &Path, direction: &Path, out: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut written = Vec::new();
    let mut ledger = String::from(LEDGER_HEAD);
    let mut save = |img: &Img, rel: &str, what: &str| -> Result<()> {
        let path = out.join(rel);
        let bytes = img::save_png(img, &path, false, true)?;
        println!("wrote {} ({} x {}, {} KB)", path.display(), img.w, img.h, bytes / 1024);
        let _ = writeln!(
            ledger,
            "| `{rel}` | {what} | {} x {} | {} KB |",
            img.w,
            img.h,
            bytes / 1024
        );
        written.push(path);
        Ok(())
    };
    let fibres = Fibres::load(direction)?;
    let lines = fibres.lines(LINES_SEED);
    for tone in TONES {
        let finish = tone.finish;
        let corner_src = img::load(&masters.join(format!("corner_{finish}.png")))?;
        let mut corner = down(&corner_src, corner_src.w / CELL);
        keep_rim(&mut corner, inside_corner);
        let edge_src = img::load(&masters.join(format!("edge_{finish}.png")))?;
        let edge_full = down(&edge_src, edge_src.h / CELL);
        let mut edge = edge_full.crop(0, 0, CELL, CELL);
        keep_rim(&mut edge, |_, y| y - GAP);
        save(
            &frame(&corner, &edge),
            &format!("{finish}/frame.png"),
            "the plate's machined rim as a 9-slice (for housings; the overlay draws its rim as a line)",
        )?;
        let (body, [p50, p95, max]) = face(masters, tone, &fibres, &lines)?;
        println!("  {finish} face at rest: median {p50:.4}, p95 {p95:.4}, peak {max:.3} (linear)");
        save(
            &body,
            &format!("{finish}/body.png"),
            &format!("one repeat of the {finish} face under three positions of the key, one per colour channel (red -160°, green -135°, blue -110°); at rest median {p50:.4}, p95 {p95:.4}, peak {max:.3} linear"),
        )?;
    }
    for (name, file, what) in [
        ("screw", "screw_ti.png", "titanium screw (for housings)"),
        ("dzus", "dzus.png", "Dzus quarter-turn fastener"),
    ] {
        let src = img::load(&masters.join(file))?;
        save(&down(&src, src.w / 32), &format!("{name}.png"), what)?;
    }
    ledger.push_str(LEDGER_TAIL);
    let path = out.join("ASSETS.md");
    img::write_file(&path, ledger.as_bytes())?;
    println!("wrote {}", path.display());
    written.push(path);
    Ok(written)
}

/// The ledger up to its table's rows.
const LEDGER_HEAD: &str = "# Dash blocker: forged-carbon plate\n\nBuilt by `cargo run --release -p asset-forge -- scrim-plate <masters> <direction map> <out>` (`tools/asset-forge/src/scrim_plate.rs`) from Blender masters made by `asset-forge hero-scrim` (`tools/asset-forge/src/hero/scrim.rs`: Cycles, 256 samples, seed 0, the hero rig at three key positions). Licence: MIT, our own work; the flakes are a procedural texture (seed 93001), no photograph or generated image is in it. Fibre lines: seed 20261222. The overlay draws the plate flat when a file is missing.\n\n| File | What it is | Size | Bytes |\n|---|---|---|---|\n";
/// The ledger after the rows.
const LEDGER_TAIL: &str = "\n## Masters\n\n`D:\\FH6\\orchestrators\\scrim\\plate\\v2\\` (body 4096 px, 16-bit, 2 px per runtime px; corner, edge and fasteners at 8 or 16 px per runtime px) and `D:\\FH6\\orchestrators\\scrim\\forged_carbon\\forged_carbon_v3b_{layout,direction}.png`.\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corner_distance_is_zero_on_the_plate_edge() {
        assert!((inside_corner(GAP, 60.0)).abs() < 1e-4);
        assert!((inside_corner(60.0, GAP)).abs() < 1e-4);
        let c = GAP + RADIUS;
        let d = RADIUS / 2f32.sqrt();
        assert!(inside_corner(c - d, c - d).abs() < 1e-3);
        assert!(inside_corner(4.0, 4.0) < 0.0);
    }

    #[test]
    fn box_down_keeps_coverage_and_colour_of_a_flat_piece() {
        let src = Img::from_fn(8, 8, 4, |x, _| [0.5, 0.5, 0.5, if x < 4 { 1.0 } else { 0.0 }]);
        let out = box_down(&src, 8);
        assert!((out.get(0, 0, 3) - 0.5).abs() < 1e-5);
        assert!(
            (out.get(0, 0, 0) - 0.5).abs() < 1e-3,
            "transparent texels do not darken"
        );
    }

    #[test]
    fn the_light_cap_holds_and_leaves_the_darks_alone() {
        let mut img = Img::from_fn(3, 1, 4, |x, _| match x {
            0 => [1.0, 1.0, 1.0, 1.0],
            1 => [0.2, 0.2, 0.2, 1.0],
            _ => [1.0, 0.0, 0.0, 1.0],
        });
        cap_light(&mut img, LIGHT_CAP);
        for x in 0..3 {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(img.get(x, 0, ch)));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            assert!(l <= LIGHT_CAP + 1e-4, "pixel {x} at {l}");
        }
        assert!((img.get(1, 0, 0) - 0.2).abs() < 1e-6, "a dark pixel is unchanged");
        assert_eq!(img.get(2, 0, 1), 0.0, "the hue is kept");
    }

    #[test]
    fn the_tone_keeps_the_order_and_holds_the_glint_cap() {
        for tone in TONES {
            let mut last = -1.0;
            for i in 0..=100 {
                let v = tone.apply(i as f32 / 100.0, 0.0);
                assert!(v > last && v <= GLINTS.1, "{} at {i}: {v}", tone.finish);
                last = v;
            }
            assert!(tone.apply(1.0, 5.0) <= GLINTS.1);
            assert_eq!(tone.apply(-1.0, 0.0), 0.0);
            // The black between the flakes goes down further than the flakes do.
            let kept = |v: f32| tone.apply(v, 0.0) / v;
            assert!(kept(0.02) < 0.5 * kept(0.30), "{}", tone.finish);
        }
    }

    /// A small tile of two flakes side by side: fibres along x on the left, along y on the right.
    fn two_flakes(n: usize) -> Fibres {
        Fibres {
            n,
            dir: (0..n * n)
                .map(|i| if i % n < n / 2 { [1.0, 0.0] } else { [0.0, 1.0] })
                .collect(),
            share: vec![1.0; n * n],
        }
    }

    #[test]
    fn the_fibre_lines_run_along_each_flakes_own_fibres() {
        let n = 128;
        let lines = two_flakes(n).lines(LINES_SEED);
        assert!(lines.iter().all(|v| v.abs() <= 2.2));
        // Eight texels on, a line is still itself along the fibre and another line across it.
        let step = |x0: usize, x1: usize, dx: usize, dy: usize| {
            let mut sum = 0.0;
            for y in 8..n - 8 {
                for x in x0..x1 {
                    sum += (lines[(y + dy) * n + x + dx] - lines[y * n + x]).abs();
                }
            }
            sum / ((n - 16) * (x1 - x0)) as f32
        };
        assert!(step(8, 48, 8, 0) < 0.5 * step(8, 48, 0, 8), "left flake: lines along x");
        assert!(
            step(72, 112, 0, 8) < 0.5 * step(72, 112, 8, 0),
            "right flake: lines along y"
        );
        // The same seed gives the same lines, and bare resin has none.
        assert_eq!(lines, two_flakes(n).lines(LINES_SEED));
        let mut resin = two_flakes(n);
        resin.share.fill(0.0);
        assert!(resin.lines(LINES_SEED).iter().all(|v| *v == 0.0));
    }

    #[test]
    fn a_slanted_fibre_line_has_no_beads() {
        // One flake with its fibres at a slope of 1 in 3. Along a line the light changes slowly;
        // drawn from whole texels it would jump at every step of the slope.
        let n = 128;
        let (c, s) = (3.0 / 10f32.sqrt(), 1.0 / 10f32.sqrt());
        let flake = Fibres {
            n,
            dir: vec![[c, s]; n * n],
            share: vec![1.0; n * n],
        };
        let lines = flake.lines(LINES_SEED);
        let change = |dx: f32, dy: f32| {
            let mut sum = 0.0;
            for y in 0..n {
                for x in 0..n {
                    let (x, y) = (x as f32, y as f32);
                    sum += (between(&lines, n, x + dx, y + dy) - between(&lines, n, x, y)).abs();
                }
            }
            sum / (n * n) as f32
        };
        assert!(change(3.0, 1.0) < 0.25 * change(-1.0, 3.0));
    }

    #[test]
    fn a_field_reads_smoothly_between_its_texels_and_wraps() {
        let n = 4;
        let field: Vec<f32> = (0..n * n).map(|i| (i % n) as f32).collect();
        assert_eq!(between(&field, n, 1.0, 2.0), 1.0);
        assert_eq!(between(&field, n, 1.25, 2.5), 1.25);
        assert_eq!(between(&field, n, 3.5, 0.0), 1.5, "from the last texel to the first");
        assert_eq!(between(&field, n, -1.0, -1.0), 3.0);
        assert_eq!((wrap(-1.0, n), wrap(0.0, n), wrap(4.0, n)), (3, 0, 0));
    }

    #[test]
    fn a_shifted_fibre_map_is_found_out() {
        let fibres = two_flakes(64);
        // Lit by a key along x: the flake whose fibres lie along x shines.
        let lit: Vec<f32> = fibres.dir.iter().map(|d| 0.01 + 0.2 * d[0] * d[0]).collect();
        assert!(fibres.agreement(&lit, 0.0) > 0.99);
        assert!(fibres.agreement(&lit, 90.0) < -0.99);
        let shifted: Vec<f32> = (0..lit.len()).map(|i| lit[i / 64 * 64 + (i + 16) % 64]).collect();
        assert!(fibres.agreement(&shifted, 0.0) < LINED_UP);
    }

    #[test]
    fn the_blur_wraps_and_keeps_the_mean() {
        let n = 16;
        let mut src = vec![0.0; n * n];
        src[0] = 1.0;
        let out = gauss_wrap(&src, n, 2.2);
        assert!((out.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        assert!((out[1] - out[n - 1]).abs() < 1e-6, "left and right of the corner match");
        assert!((out[n] - out[(n - 1) * n]).abs() < 1e-6, "above and below too");
    }

    #[test]
    fn the_frame_is_three_cells_with_an_empty_centre() {
        let cell = Img::from_fn(CELL, CELL, 4, |_, _| [1.0, 1.0, 1.0, 1.0]);
        let f = frame(&cell, &cell);
        assert_eq!((f.w, f.h), (CELL * 3, CELL * 3));
        assert_eq!(f.get(CELL + 5, CELL + 5, 3), 0.0);
        assert_eq!(f.get(5, 5, 3), 1.0);
    }
}
