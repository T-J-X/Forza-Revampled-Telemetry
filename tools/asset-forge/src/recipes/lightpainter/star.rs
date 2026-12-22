//! The diffraction star of the viewfinder's lens: a nine-bladed iris draws eighteen rays round
//! every light it cannot hold. Computed as the Fraunhofer pattern of the opening, |FFT|².
use crate::img::{self, Img};
use std::f64::consts::PI;

/// Blades of the iris. An odd number doubles the rays.
pub const BLADES: usize = 9;
/// The opening's inscribed radius as a share of the grid: thin rays and a small core.
const APERTURE: f64 = 1.0 / 8.0;
/// How the star is shown: |FFT|² alone is far too peaked to read.
pub const GAMMA: f64 = 0.3;
/// The spectrum is averaged over this many wavelengths, spread evenly over ± [`BAND`] of the
/// middle one. One wavelength gives Airy rings that read as a target; white light washes them
/// out and leaves the rays.
pub const WAVES: usize = 16;
/// Half the width of the band, as a share of the middle wavelength.
pub const BAND: f64 = 0.3;

/// In-place radix-2 FFT of `re`/`im` (length a power of two).
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = nr;
            }
        }
        len <<= 1;
    }
}

/// Whether (x, y) lies inside a regular polygon of `n` sides with inscribed radius `r` (one
/// edge at the bottom).
fn in_polygon(x: f64, y: f64, n: usize, r: f64) -> bool {
    (0..n).all(|k| {
        let a = PI / 2.0 + 2.0 * PI * k as f64 / n as f64;
        x * a.cos() + y * a.sin() <= r
    })
}

/// The diffraction star of a nine-sided aperture on an `n`² grid: |FFT|², centred, averaged
/// over [`WAVES`] wavelengths, shown at intensity^[`GAMMA`], normalised to a peak
/// of 1 and faded to 0 before the edge. Luminance and alpha carry the same value (linear).
pub fn star(n: usize) -> Img {
    let mut re = vec![0.0_f64; n * n];
    let mut im = vec![0.0_f64; n * n];
    let c = n as f64 / 2.0;
    let aperture = n as f64 * APERTURE;
    // 4x4 supersampled aperture, so its edges are not stair-stepped (which would add spikes).
    for y in 0..n {
        for x in 0..n {
            let mut cov = 0.0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let px = x as f64 + (sx as f64 + 0.5) / 4.0 - c;
                    let py = y as f64 + (sy as f64 + 0.5) / 4.0 - c;
                    if in_polygon(px, py, BLADES, aperture) {
                        cov += 1.0 / 16.0;
                    }
                }
            }
            re[y * n + x] = cov;
        }
    }
    let mut row_re = vec![0.0; n];
    let mut row_im = vec![0.0; n];
    for y in 0..n {
        row_re.copy_from_slice(&re[y * n..(y + 1) * n]);
        row_im.copy_from_slice(&im[y * n..(y + 1) * n]);
        fft(&mut row_re, &mut row_im);
        re[y * n..(y + 1) * n].copy_from_slice(&row_re);
        im[y * n..(y + 1) * n].copy_from_slice(&row_im);
    }
    for x in 0..n {
        for y in 0..n {
            row_re[y] = re[y * n + x];
            row_im[y] = im[y * n + x];
        }
        fft(&mut row_re, &mut row_im);
        for y in 0..n {
            re[y * n + x] = row_re[y];
            im[y * n + x] = row_im[y];
        }
    }
    // fftshift: the zero frequency to the centre.
    let half = n / 2;
    let mut power = vec![0.0_f64; n * n];
    for y in 0..n {
        for x in 0..n {
            let (sx, sy) = ((x + half) % n, (y + half) % n);
            let (a, b) = (re[sy * n + sx], im[sy * n + sx]);
            power[y * n + x] = a * a + b * b;
        }
    }
    // Bilinear read of the centred spectrum, 0 outside it.
    let at = |fx: f64, fy: f64| -> f64 {
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let px = |x: f64, y: f64| -> f64 {
            if x < 0.0 || y < 0.0 || x >= n as f64 || y >= n as f64 {
                0.0
            } else {
                power[y as usize * n + x as usize]
            }
        };
        px(x0, y0) * (1.0 - tx) * (1.0 - ty)
            + px(x0 + 1.0, y0) * tx * (1.0 - ty)
            + px(x0, y0 + 1.0) * (1.0 - tx) * ty
            + px(x0 + 1.0, y0 + 1.0) * tx * ty
    };
    let mut white = vec![0.0_f64; n * n];
    for w in 0..WAVES {
        let s = 1.0 - BAND + 2.0 * BAND * w as f64 / (WAVES - 1) as f64;
        for y in 0..n {
            for x in 0..n {
                let fx = c + (x as f64 - c) * s;
                let fy = c + (y as f64 - c) * s;
                white[y * n + x] += at(fx, fy) / WAVES as f64;
            }
        }
    }
    let peak = white.iter().cloned().fold(0.0_f64, f64::max).max(1e-12);
    Img::from_fn(n, n, 1, |x, y| {
        let v = (white[y * n + x] / peak).powf(GAMMA);
        let r = ((x as f64 - c + 0.5).hypot(y as f64 - c + 0.5)) / c;
        let fade = (1.0 - img::smoothstep(0.62, 0.96, r as f32)) as f64;
        let v = (v * fade).clamp(0.0, 1.0) as f32;
        [v, v, v, v]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nine_sided_aperture_gives_eighteen_rays() {
        // The angular profile over a band outside the core: its 18th harmonic (18 rays round
        // the circle) towers over every other one up to 35.
        let s = star(256);
        let c = 128.0_f32;
        let n = 720;
        let mut profile = vec![0.0_f64; n];
        for (i, p) in profile.iter_mut().enumerate() {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            for r in (24..90).step_by(2) {
                let r = r as f32;
                *p += s.sample(c + r * a.cos(), c + r * a.sin(), 0, false) as f64;
            }
        }
        let harmonic = |k: usize| {
            let (mut re, mut im) = (0.0_f64, 0.0_f64);
            for (i, p) in profile.iter().enumerate() {
                let t = std::f64::consts::TAU * (k * i) as f64 / n as f64;
                re += p * t.cos();
                im -= p * t.sin();
            }
            re.hypot(im)
        };
        let rays = harmonic(18);
        let other = (1..36).filter(|&k| k != 18).map(harmonic).fold(0.0_f64, f64::max);
        assert!(rays > 5.0 * other, "18th harmonic {rays} against {other}");
    }

    #[test]
    fn the_star_peaks_at_the_centre_and_fades_to_nothing_at_the_edge() {
        let s = star(256);
        assert!(s.get(128, 128, 0) > 0.95);
        assert!(s.get(0, 0, 0) < 1e-3 && s.get(255, 128, 0) < 1e-3);
    }
}
