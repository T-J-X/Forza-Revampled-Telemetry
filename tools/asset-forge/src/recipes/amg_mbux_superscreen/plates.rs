//! The v6 light plates of AmgMbuxSuperscreen (board v6, Penpot boards "v6 · <state>"): computed
//! on the CPU from the same light model as the board's 4K prototype, at 1 image px per local 4K
//! px. Each is a luminance plate (white, the light in alpha) that the cluster tints with the
//! palette, so a custom palette recolours it.
//!
//! - `walls_lit.png`: the tunnel walls fully lit: a 4 px halftone in bands between the ring
//!   ribs, brightest on the flanks and at each band's far lip, fading over the sky; the lit rib
//!   lines with a tight glow. The cluster reveals it far to near with one circle per rpm.
//! - `walls_dim.png`: the same walls unlit (the real display at idle): a dim halftone.
//! - `crescent_body.png`, `crescent_pipe.png`, `crescent_glow.png`: the left crescent (the right
//!   is its mirror): a lune with a lit outer rim, a halftone that dissolves toward the tunnel, the
//!   light pipe on its inner edge, and its soft glow.
//! - `road_glow.png`: the road's light at the limiter: a halftone laid in the road's perspective,
//!   white-hot at the horizon and breaking into dots toward the driver.
//! - `gforce_dish.png`: the G-Force widget's lit dish: dark at the centre, a halftone glow
//!   toward the rim.
use crate::img::{self, Img};

/// The tunnel centre, the far ring (centre y, radius), the near ring's radius and the ease.
const TUN: (f32, f32) = (0.0, -36.0);
const FAR: (f32, f32, f32) = (0.0, -60.0, 64.0);
const NEAR_R: f32 = 202.0;
const RINGS: f32 = 12.0;
const EASE: f32 = 1.7;
/// The near three rings are the shift zone.
const RED_FROM: f32 = 9.0;
/// The horizon and the road (top half width, foot y, foot half width).
const HOR: f32 = -58.0;
const ROAD: (f32, f32, f32) = (44.0, 200.0, 214.0);
/// The crescents: outer radius, width at 9 o'clock, half span (radians, 60°).
const CR: f32 = 300.0;
const CW: f32 = 76.0;
const CH: f32 = std::f32::consts::FRAC_PI_3;
/// The G-Force widget's centre and radius.
const G: (f32, f32, f32) = (-500.0, -52.0, 76.0);

/// Each plate's local rect (min x, min y, width, height), 1 px per local 4K px.
pub(super) const WALLS_RECT: (f32, f32, usize, usize) = (-206.0, -242.0, 412, 412);
pub(super) const CRESCENT_RECT: (f32, f32, usize, usize) = (-304.0, -300.0, 160, 528);
pub(super) const GLOW_RECT: (f32, f32, usize, usize) = (-334.0, -330.0, 220, 588);
pub(super) const ROAD_RECT: (f32, f32, usize, usize) = (-216.0, -60.0, 432, 262);
pub(super) const DISH_RECT: (f32, f32, usize, usize) = (-578.0, -130.0, 156, 156);

/// The light that maps to full alpha in each plate (the cluster multiplies the tint back).
pub(super) const WALLS_LIT_PEAK: f32 = 1.6;
pub(super) const WALLS_DIM_PEAK: f32 = 0.12;
pub(super) const ROAD_PEAK: f32 = 0.33;
pub(super) const DISH_PEAK: f32 = 0.62;

fn aa(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    img::smoothstep(a, b, x)
}

/// A quincunx dot screen locked to the pixel grid (integer pitch, rows offset by an integer half
/// pitch): coverage at the pixel centre (x, y) for dots of `radius`.
fn halftone(x: f32, y: f32, pitch: f32, row_pitch: f32, radius: f32) -> f32 {
    let (xi, yi) = (x - 0.5, y - 0.5);
    let row = (yi / row_pitch).floor();
    let off = if row.rem_euclid(2.0) >= 1.0 {
        (pitch / 2.0).floor()
    } else {
        0.0
    };
    let cx = ((xi - off) / pitch).floor() * pitch + off + (pitch / 2.0).floor() + 0.5;
    let cy = row * row_pitch + (row_pitch / 2.0).floor() + 0.5;
    aa(((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - radius)
}

/// Rows of dots per ring band on the tunnel walls: the dots shrink with depth as the bands do.
const WALL_ROWS: f32 = 3.0;
/// The crescents' dot pitch (px), along their arcs.
const CRESCENT_PITCH: f32 = 5.0;

/// The centre and radius of ring `k` (continuous: the far ring is k = 0).
fn ring_at(k: f32) -> (f32, f32, f32) {
    let e = ((k + 1.0) / RINGS).max(0.0).powf(EASE);
    (
        FAR.0 + (TUN.0 - FAR.0) * e,
        FAR.1 + (TUN.1 - FAR.1) * e,
        FAR.2 + (NEAR_R - FAR.2) * e,
    )
}

/// A dot screen laid along the tunnel's rings: rows at fixed shares of each ring band, columns
/// at the row spacing along the ring, alternate rows offset by half a column. Coverage at (x, y)
/// for dots of `share` of the half spacing.
fn wall_screen(x: f32, y: f32, kk: f32, share: f32) -> f32 {
    let mut best = 0.0f32;
    let row0 = (kk * WALL_ROWS).floor();
    for dr in [-1.0f32, 0.0, 1.0] {
        let row = row0 + dr;
        let kc = (row + 0.5) / WALL_ROWS;
        let (cx, cy, rc) = ring_at(kc);
        let (_, _, r_next) = ring_at(kc + 1.0 / WALL_ROWS);
        let spacing = (r_next - rc).max(1.5);
        let theta = (y - cy).atan2(x - cx);
        let off = if row.rem_euclid(2.0) >= 1.0 { 0.5 } else { 0.0 };
        let step = spacing / rc.max(1.0);
        let col = (theta / step - off).round();
        let tc = (col + off) * step;
        let (px, py) = (cx + rc * tc.cos(), cy + rc * tc.sin());
        let radius = 0.5 * spacing * share;
        best = best.max(aa((x - px).hypot(y - py) - radius));
    }
    best
}

/// A dot screen laid along the crescent's arcs round the tunnel centre (pitch
/// [`CRESCENT_PITCH`]), dots of `radius`.
fn crescent_screen(x: f32, y: f32, radius: f32) -> f32 {
    let p = CRESCENT_PITCH;
    let rr = (x - TUN.0).hypot(y - TUN.1);
    let theta = (y - TUN.1).atan2(x - TUN.0);
    let row0 = ((CR - rr) / p).floor();
    let mut best = 0.0f32;
    for dr in [-1.0f32, 0.0, 1.0] {
        let row = row0 + dr;
        let rc = CR - (row + 0.5) * p;
        if rc <= 1.0 {
            continue;
        }
        let off = if row.rem_euclid(2.0) >= 1.0 { 0.5 } else { 0.0 };
        let step = p / rc;
        let col = (theta / step - off).round();
        let tc = (col + off) * step;
        let (px, py) = (TUN.0 + rc * tc.cos(), TUN.1 + rc * tc.sin());
        best = best.max(aa((x - px).hypot(y - py) - radius));
    }
    best
}

/// The tunnel coordinate at (x, y): the depth share `e` (0 at the far ring, 1 at the near one)
/// and the continuous ring index `kk` (rib k sits at kk = k).
fn tunnel(x: f32, y: f32) -> (f32, f32) {
    let (qx, qy) = (x - FAR.0, y - FAR.1);
    let (dvx, dvy) = (TUN.0 - FAR.0, TUN.1 - FAR.1);
    let dr = NEAR_R - FAR.2;
    let a = dvx * dvx + dvy * dvy - dr * dr;
    let b = -2.0 * (qx * dvx + qy * dvy + FAR.2 * dr);
    let c = qx * qx + qy * qy - FAR.2 * FAR.2;
    let disc = (b * b - 4.0 * a * c).max(0.0).sqrt();
    let e1 = (-b - disc) / (2.0 * a);
    let e = if (-1.0..=1.2).contains(&e1) {
        e1
    } else {
        (-b + disc) / (2.0 * a)
    };
    (e, RINGS * e.max(0.0).powf(1.0 / EASE) - 1.0)
}

fn road_half(y: f32) -> f32 {
    let s = ((y - HOR) / (ROAD.1 - HOR)).clamp(0.0, 1.0);
    ROAD.0 + (ROAD.2 - ROAD.0) * s
}

/// The wall light at (x, y): (lit, dim), before the plate's peak.
fn wall(x: f32, y: f32) -> (f32, f32) {
    let (e, kk) = tunnel(x, y);
    let rn = (x - TUN.0).hypot(y - TUN.1);
    let soft_f = sstep(NEAR_R + 2.0, NEAR_R - 46.0, rn);
    if soft_f <= 0.0 {
        return (0.0, 0.0);
    }
    let ec = e.clamp(0.0, 1.0);
    let cy_e = FAR.1 + (TUN.1 - FAR.1) * ec;
    let rad_e = FAR.2 + (NEAR_R - FAR.2) * ec;
    let el = (-(y - cy_e)).atan2(x.abs() + 1e-3);
    let band = (kk + 1.0).floor();
    let frac = 1.0 - (kk - (band - 1.0)).clamp(0.0, 1.0);
    let valid = kk > -1.0 && (0.0..=RINGS - 1.0).contains(&band);
    let mut lit = 0.0;
    let mut dim = 0.0;
    if valid {
        let u = (band + 1.0) / RINGS;
        let prof = if el < 0.0 {
            ((el + 0.14) / 1.15).clamp(-1.5, 1.5).cos().powi(2)
        } else {
            (1.0 - el / 0.42).clamp(0.0, 1.0).powf(1.6)
        };
        let prof = prof.clamp(0.0, 1.0) * (0.18 + 0.82 * (x.abs() / (rad_e + 1.0)).clamp(0.0, 1.0).powf(0.6));
        let across = 0.35 + 0.65 * (1.0 - frac).powf(1.6);
        let intensity = prof * across * (0.35 + 0.95 * u);
        let mut dots = wall_screen(x, y, kk, 0.35 + 0.6 * intensity.clamp(0.0, 1.0));
        if band >= RED_FROM {
            dots = dots * 0.65 + 0.35;
        }
        lit = intensity * (0.30 + 0.85 * dots) * soft_f * 1.25;
        dim = prof * (0.05 + 0.06 * u) * (0.3 + 0.7 * wall_screen(x, y, kk, 0.55)) * soft_f;
    }
    // The lit rib lines: crisp, a little wider toward the viewer, quiet over the sky, never on
    // the road.
    let k = kk.round();
    if (0.0..=RINGS - 2.0).contains(&k) {
        let h = 0.5;
        let gx = (tunnel(x + h, y).1 - tunnel(x - h, y).1) / (2.0 * h);
        let gy = (tunnel(x, y + h).1 - tunnel(x, y - h).1) / (2.0 * h);
        let spacing = 1.0 / (gx * gx + gy * gy).max(1e-6).sqrt();
        let dep = ((k + 1.0) / RINGS).clamp(0.0, 1.0);
        let width = 0.6 + 1.6 * dep;
        let rib = aa((kk - k).abs() * spacing - width * 0.5);
        let on_road = y > HOR + 1.0 && x.abs() < road_half(y) + 1.0;
        if rib > 0.0 && !on_road {
            let el_r = (-(y - cy_e)).atan2(x.abs() + 1e-3);
            let above = sstep(HOR + 1.5, HOR - 1.5, y);
            let prof = (1.0 - el_r.max(0.0) / 0.70).clamp(0.0, 1.0);
            lit += rib
                * (0.45 + 0.55 * dep)
                * (0.55 + 0.45 * (prof * 2.0).min(1.0))
                * (1.0 - 0.72 * above * sstep(0.05, 0.45, el_r))
                * 1.05
                * sstep(NEAR_R + 4.0, NEAR_R - 22.0, rn)
                // No short stubs standing on the horizon: just above it the lit ribs fade in.
                * (1.0 - above * (1.0 - sstep(HOR - 4.0, HOR - 18.0, y)));
        }
    }
    (lit, dim)
}

/// A luminance plate over `rect` from `f(x, y)` (light), with its light divided by `peak`.
fn plate(rect: (f32, f32, usize, usize), peak: f32, mut f: impl FnMut(f32, f32) -> f32) -> Img {
    let (x0, y0, w, h) = rect;
    Img::from_fn(w, h, 4, |i, j| {
        // Over the overlay's clear pixels coverage shows as screen level (`bezel::over_clear`), so
        // the light is stored sRGB-encoded.
        let a = img::srgb_encode((f(x0 + i as f32 + 0.5, y0 + j as f32 + 0.5) / peak).clamp(0.0, 1.0));
        [1.0, 1.0, 1.0, a]
    })
}

/// Fades a plate's alpha to 0 over the last `px` pixels of each edge, so no soft light ever
/// ends on the plate's straight border.
fn feather_edges(mut img: Img, px: f32) -> Img {
    let (w, h) = (img.w, img.h);
    for j in 0..h {
        for i in 0..w {
            let d = (i.min(w - 1 - i).min(j).min(h - 1 - j)) as f32 + 0.5;
            img.data[(j * w + i) * 4 + 3] *= sstep(0.0, px, d);
        }
    }
    img
}

/// Clears the rendered tunnel hardware (`rect`: min x, min y, max x, max y in local px) outside
/// the tube's near ring, so no opaque pixel of the plate lies under the crescents' glow: over an
/// opaque pixel the overlay blends in linear light and a faint glow shows several times too
/// bright, with the plate's straight edges (`bezel::over_clear`). Alpha becomes the smaller of
/// itself and the tube's mask, so running it again changes nothing.
pub(super) fn trim_to_tube(img: &mut Img, rect: [f32; 4]) {
    let sx = img.w as f32 / (rect[2] - rect[0]);
    let sy = img.h as f32 / (rect[3] - rect[1]);
    let c = img.c;
    if c < 4 || sx <= 0.0 || sy <= 0.0 {
        return;
    }
    for j in 0..img.h {
        for i in 0..img.w {
            let x = rect[0] + (i as f32 + 0.5) / sx;
            let y = rect[1] + (j as f32 + 0.5) / sy;
            let rn = (x - TUN.0).hypot(y - TUN.1);
            let mask = sstep(NEAR_R + 8.0, NEAR_R + 3.0, rn);
            let a = &mut img.data[(j * img.w + i) * c + 3];
            *a = a.min(mask);
        }
    }
}

/// A separable box blur (three passes, about a Gaussian of `sigma`) on the alpha of a plate.
fn blur_alpha(src: &Img, sigma: f32) -> Img {
    let (w, h) = (src.w, src.h);
    let mut a: Vec<f32> = (0..w * h).map(|i| src.data[i * 4 + 3]).collect();
    let r = ((sigma * 0.9).round() as usize).max(1);
    for _ in 0..3 {
        for horizontal in [true, false] {
            let (n, m) = if horizontal { (w, h) } else { (h, w) };
            let mut out = vec![0.0f32; w * h];
            for line in 0..m {
                let at = |t: usize| if horizontal { line * w + t } else { t * w + line };
                let mut acc = 0.0f32;
                let norm = (2 * r + 1) as f32;
                for t in 0..=r.min(n - 1) {
                    acc += a[at(t)];
                }
                for t in 0..n {
                    out[at(t)] = acc / norm;
                    if t + r + 1 < n {
                        acc += a[at(t + r + 1)];
                    }
                    if t >= r {
                        acc -= a[at(t - r)];
                    }
                }
            }
            a = out;
        }
    }
    let mut img = src.clone();
    for (i, v) in a.iter().enumerate() {
        img.data[i * 4 + 3] = *v;
    }
    img
}

/// The lit tunnel walls.
#[must_use]
pub(super) fn walls_lit() -> Img {
    plate(WALLS_RECT, WALLS_LIT_PEAK, |x, y| wall(x, y).0)
}

/// The unlit tunnel walls.
#[must_use]
pub(super) fn walls_dim() -> Img {
    plate(WALLS_RECT, WALLS_DIM_PEAK, |x, y| wall(x, y).1)
}

/// The lune's distances at (x, y) on the left crescent: (coverage, distance in from the outer
/// edge, distance out from the inner edge, along 0..1 from the bottom tip to the top tip).
fn lune(x: f32, y: f32) -> (f32, f32, f32, f32) {
    let d = (CR * CR - (CR - CW).powi(2)) / (2.0 * (CR - CW - CR * CH.cos()));
    let r_in = CR - CW + d;
    let rr = (x - TUN.0).hypot(y - TUN.1);
    let ax = (x - TUN.0).abs();
    let d2 = (ax + d).hypot(y - TUN.1);
    let cm = aa(rr - CR) * aa(r_in - d2);
    let ang = (y - TUN.1).atan2(ax);
    let t = (0.5 + ang / (2.0 * CH)).clamp(0.0, 1.0);
    (cm, (CR - rr).max(0.0), (d2 - r_in).max(0.0), t)
}

/// The crescent's lit body as a glossy volume: a halftone shaded like a rounded red lens lit from
/// the tunnel (dark at the outer edge, full toward the inner side), and a smooth hot core a third
/// of the way in from the inner edge, its specular highlight (round 7: "glossy volumes with a hot
/// inner-edge highlight", like the real W214's).
#[must_use]
pub(super) fn crescent_body() -> Img {
    plate(CRESCENT_RECT, 1.0, |x, y| {
        let (cm, d_out, d_in, t) = lune(x, y);
        if cm <= 0.0 {
            return 0.0;
        }
        let w = (d_out + d_in).max(1e-3);
        // 0 at the outer edge, 1 at the inner edge.
        let u = d_out / w;
        let along = 0.22 + 0.78 * (std::f32::consts::PI * t).sin().max(0.0).powf(0.9);
        // A rounded section, lit from the tunnel's side.
        let dome = (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt();
        let shade = (0.04 + 0.96 * dome * (0.25 + 0.75 * u)).clamp(0.0, 1.0);
        let cov = (shade * along).clamp(0.0, 1.0);
        let p = CRESCENT_PITCH;
        let r = (p * p * (0.12 + 0.88 * cov).clamp(0.0, 1.0) / std::f32::consts::PI).sqrt() * 1.12;
        let dots = crescent_screen(x, y, r);
        // The body reads solid: the gaps between the dots hold 40% of the dots' light.
        let body = (0.10 + 0.62 * shade) * (0.4 + 0.6 * dots);
        // The highlight: a soft gradient about 14 px wide a third in from the inner edge, where
        // the crescent is wide, fading out toward the tips.
        let core = (-((d_in - 0.3 * w) / 8.5).powi(2)).exp() * sstep(8.0, 30.0, w);
        // Peaks under 1 (no clamp, no flat top); the hot rim and the core's peak are their own
        // plate in a lighter tint (`crescent_hot`).
        ((body + core * 0.4) * along * cm).min(1.0)
    })
}

/// The crescent's hot highlights: a 2 px light along the outer edge (the real display's lit rim)
/// and the core's peak, a Gaussian a third in from the inner edge.
#[must_use]
pub(super) fn crescent_hot() -> Img {
    plate(CRESCENT_RECT, 1.0, |x, y| {
        let (cm, d_out, d_in, t) = lune(x, y);
        if cm <= 0.0 {
            return 0.0;
        }
        let w = (d_out + d_in).max(1e-3);
        let along = 0.22 + 0.78 * (std::f32::consts::PI * t).sin().max(0.0).powf(0.9);
        let rim = (-(d_out / 1.3).powi(2)).exp();
        let core = (-((d_in - 0.3 * w) / 5.0).powi(2)).exp() * sstep(8.0, 30.0, w) * 0.18;
        (rim.max(core) * along * cm).min(1.0)
    })
}

/// The crescent's light pipe on its inner edge.
#[must_use]
pub(super) fn crescent_pipe() -> Img {
    plate(CRESCENT_RECT, 1.0, |x, y| {
        let (cm, _, d_in, t) = lune(x, y);
        let along = 0.22 + 0.78 * (std::f32::consts::PI * t).sin().max(0.0).powf(0.9);
        (-(d_in / 1.1).powi(2)).exp() * along * cm
    })
}

/// The crescent's soft glow (its body blurred, on a wider rect).
#[must_use]
pub(super) fn crescent_glow() -> Img {
    let body = plate(GLOW_RECT, 1.0, |x, y| {
        let (cm, d_out, _, t) = lune(x, y);
        let along = 0.22 + 0.78 * (std::f32::consts::PI * t).sin().max(0.0).powf(0.9);
        cm * along * along * (0.6 + 0.4 * sstep(0.0, 9.0, d_out))
    });
    feather_edges(blur_alpha(&body, 9.0), 28.0)
}

/// The road's light at the limiter, through a halftone laid in the road's perspective.
#[must_use]
pub(super) fn road_glow() -> Img {
    plate(ROAD_RECT, ROAD_PEAK, |x, y| {
        let half = road_half(y);
        let rd = (x.abs() - half).max((HOR - y).max(y - ROAD.1));
        let rn = (x - TUN.0).hypot(y - TUN.1);
        let cover = aa(rd) * aa(rn - NEAR_R + 3.0) * sstep(NEAR_R - 24.0, NEAR_R - 84.0, rn);
        if cover <= 0.0 {
            return 0.0;
        }
        let sv = ((y - HOR) / (ROAD.1 - HOR)).clamp(0.0, 1.0);
        let lvl = 0.075 + 0.245 * (-sv / 0.15).exp();
        let cov_r = (lvl / 0.30).clamp(0.0, 1.0).powf(0.8);
        let (n, k) = (36.0f32, 2400.0f32);
        let rz = 1.0 / (y - HOR).max(0.75);
        let row = (k * rz).floor();
        let off = if row.rem_euclid(2.0) >= 1.0 { 0.5 } else { 0.0 };
        let ru = (x / half).clamp(-1.2, 1.2);
        let col = ((ru * 0.5 + 0.5) * n + off).floor();
        let yc = HOR + k / (row + 0.5);
        let xc = ((col + 0.5 - off) / n * 2.0 - 1.0) * road_half(yc);
        let cell = (2.0 * road_half(yc) / n).min((yc - HOR).powi(2) / k);
        let dot = aa((x - xc).hypot(y - yc) - 0.5 * cell * cov_r.sqrt() * 1.25);
        let screen = dot * sstep(2.5, 4.5, cell) + cov_r * sstep(4.5, 2.5, cell);
        lvl * (0.22 + 0.78 * screen) * cover
    })
}

/// The G-Force widget's lit dish.
#[must_use]
pub(super) fn gforce_dish() -> Img {
    plate(DISH_RECT, DISH_PEAK, |x, y| {
        let gd = (x - G.0).hypot(y - G.1);
        let disc = aa(gd - G.2);
        let dish = (gd / G.2).clamp(0.0, 1.0).powf(2.2);
        let ht = 0.45 + 0.55 * halftone(x, y, 4.0, 4.0, 0.6 + dish);
        disc * (0.06 * (0.35 + 0.65 * dish) + 0.55 * dish * ht)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(img: &Img, x: f32, y: f32, rect: (f32, f32, usize, usize)) -> f32 {
        img.get((x - rect.0) as usize, (y - rect.1) as usize, 3)
    }

    #[test]
    fn the_walls_light_the_flanks_and_leave_the_sky_and_the_corners_dark() {
        let lit = walls_lit();
        assert_eq!((lit.w, lit.h), (WALLS_RECT.2, WALLS_RECT.3));
        let flank: f32 = (0..20).map(|i| alpha(&lit, -150.0 - i as f32, -40.0, WALLS_RECT)).sum();
        let top: f32 = (0..20).map(|i| alpha(&lit, -10.0 + i as f32, -228.0, WALLS_RECT)).sum();
        assert!(flank > 2.0 * top, "flank {flank} top {top}");
        assert_eq!(alpha(&lit, -205.0, -241.0, WALLS_RECT), 0.0, "outside the tube");
        assert!(lit.data.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_crescent_is_a_lune_with_pointed_tips() {
        let body = crescent_body();
        // The widest light at 9 o'clock, nothing past the outer circle, nothing at the tip's end.
        let mid: f32 = (0..60)
            .map(|i| alpha(&body, -298.0 + i as f32, -36.0, CRESCENT_RECT))
            .sum();
        assert!(mid > 10.0, "{mid}");
        assert_eq!(alpha(&body, -303.0, -36.0, CRESCENT_RECT), 0.0);
        let near_tip: f32 = (0..60)
            .map(|i| alpha(&body, -200.0 + i as f32, -290.0, CRESCENT_RECT))
            .sum();
        assert!(near_tip < mid * 0.1, "near the tip {near_tip} against the middle {mid}");
    }

    #[test]
    fn the_road_glow_is_hot_at_the_horizon_and_dots_toward_the_driver() {
        let road = road_glow();
        let far = alpha(&road, 0.0, HOR + 3.0, ROAD_RECT);
        let near: f32 = (0..40)
            .map(|i| alpha(&road, -20.0 + i as f32, 150.0, ROAD_RECT))
            .sum::<f32>()
            / 40.0;
        assert!(far > 0.9 && near < 0.8 && near < far, "far {far} near {near}");
        assert_eq!(alpha(&road, -215.0, -59.0, ROAD_RECT), 0.0, "off the road");
    }

    #[test]
    fn the_hardware_is_cleared_outside_the_tube_and_trimming_twice_is_trimming_once() {
        let rect = [-404.0, -280.0, 404.0, 208.0];
        let mut im = Img::from_fn(808, 488, 4, |_, _| [0.3, 0.3, 0.3, 1.0]);
        trim_to_tube(&mut im, rect);
        let at = |im: &Img, x: f32, y: f32| im.get((x - rect[0]) as usize, (y - rect[1]) as usize, 3);
        assert_eq!(at(&im, 0.0, 100.0), 1.0, "inside the tube");
        assert_eq!(at(&im, -180.0, 150.0), 0.0, "beside the road, outside the tube");
        let once = im.data.clone();
        trim_to_tube(&mut im, rect);
        assert_eq!(once, im.data);
    }

    #[test]
    fn the_glow_is_soft_and_wider_than_the_body() {
        let glow = crescent_glow();
        let outside = alpha(&glow, -314.0, -36.0, GLOW_RECT);
        assert!(outside > 0.02 && outside < 0.8, "{outside}");
    }
}
