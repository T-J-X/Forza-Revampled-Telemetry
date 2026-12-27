//! The light DriftGlass's car throws on the road: its underglow (the dash's rev light), its
//! headlamp beams and the red pool behind its brake lamps.
//!
//! Each is a plate of irradiance on flat ground, worked out from the lamps' places and not
//! painted. The cluster turns the plates with the car, tints and adds them, and multiplies the sum
//! by the asphalt, so the road's grain shows in the light. Units are the car's px, as in
//! [`super::car`]. Everything here is plain arithmetic, so it needs no GPU and can be tested.

/// The underglow plate's frame: x, y, width, height.
pub const GLOW_FRAME: [f64; 4] = [-192.0, -288.0, 384.0, 576.0];
/// The beams' frame, from behind the lamps to past the beams' end.
pub const BEAM_FRAME: [f64; 4] = [-240.0, -400.0, 480.0, 260.0];
/// The brake pool's frame.
pub const BRAKE_FRAME: [f64; 4] = [-192.0, 120.0, 384.0, 256.0];
/// The underglow's stages, nose to tail. The last closes the ring at the exhaust.
pub const STAGES: usize = 7;
/// The light is soft, so the plates hold one texel for every two px.
pub const DOWN: f64 = 2.0;

/// The tube under the sills, right side, from the nose's centre to the tail's. It follows the
/// skirts and not the waist above them.
const TUBE: [[f64; 2]; 15] = [
    [0.0, -184.0],
    [38.0, -179.5],
    [65.0, -164.0],
    [75.5, -138.0],
    [78.0, -104.0],
    [77.5, -50.0],
    [77.5, 0.0],
    [77.5, 40.0],
    [78.5, 80.0],
    [79.0, 112.0],
    [76.5, 138.0],
    [68.0, 157.0],
    [52.0, 169.5],
    [28.0, 175.0],
    [0.0, 176.0],
];
/// How far the tube hangs above the road (px): 14 cm, which sets how wide its light spreads.
const TUBE_HEIGHT: f64 = 11.0;
/// From the tube, the underglow is whole up to the first distance and gone at the second (px),
/// inside the frame on every side: the light ends as a halo round the car, never as a box.
const HALO: [f64; 2] = [34.0, 84.0];
/// Where the tube bends its light gathers, to 1.11 times what it throws along a straight. The
/// plate keeps room for that, so nothing clips when it is saved.
const HEADROOM: f64 = 1.12;
/// Where the headlamps and the brake lamps are (right side), and how high.
const HEADLAMP: [f64; 2] = [53.0, -156.0];
const BRAKE_LAMP: [f64; 2] = [62.0, 152.0];

/// A plate of light: linear irradiance, 1 at its brightest visible place, row by row.
#[derive(Debug, Clone)]
pub struct Light {
    /// Width in texels.
    pub w: usize,
    /// Height in texels.
    pub h: usize,
    /// The irradiance.
    pub v: Vec<f32>,
}

impl Light {
    /// Evaluates `f` at the centre of every texel of `frame`.
    fn over(frame: [f64; 4], f: impl Fn(f64, f64) -> f64) -> Self {
        let (w, h) = ((frame[2] / DOWN) as usize, (frame[3] / DOWN) as usize);
        let v = (0..w * h)
            .map(|i| {
                let x = frame[0] + ((i % w) as f64 + 0.5) * DOWN;
                let y = frame[1] + ((i / w) as f64 + 0.5) * DOWN;
                (f(x, y) * border(frame, x, y)) as f32
            })
            .collect();
        Self { w, h, v }
    }
}

/// 1 inside, falling to 0 over the last 24 px before the frame's edge, so no plate shows a side.
fn border([x0, y0, w, h]: [f64; 4], x: f64, y: f64) -> f64 {
    let d = (x - x0).min(x0 + w - x).min(y - y0).min(y0 + h - y);
    ease(0.0, 24.0, d)
}

fn ease(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The tube as points about 2 px apart, right side only, nose to tail: x, y and the share of its
/// length ahead of each.
fn tube() -> Vec<[f64; 3]> {
    let mut out: Vec<[f64; 3]> = Vec::new();
    let mut run = 0.0;
    // A Catmull-Rom curve through the knots; its ends lean on their mirror images.
    let at = |i: isize| -> [f64; 2] {
        let n = TUBE.len() as isize;
        match i {
            i if i < 0 => [-TUBE[(-i) as usize][0], TUBE[(-i) as usize][1]],
            i if i >= n => {
                let m = (2 * n - 2 - i) as usize;
                [-TUBE[m][0], TUBE[m][1]]
            }
            i => TUBE[i as usize],
        }
    };
    for i in 0..TUBE.len() as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let steps = ((p2[0] - p1[0]).hypot(p2[1] - p1[1]) / 2.0).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f64 / steps as f64;
            let c = |a: usize| {
                0.5 * (2.0 * p1[a]
                    + (p2[a] - p0[a]) * t
                    + (2.0 * p0[a] - 5.0 * p1[a] + 4.0 * p2[a] - p3[a]) * t * t
                    + (3.0 * p1[a] - p0[a] - 3.0 * p2[a] + p3[a]) * t * t * t)
            };
            let p = [c(0), c(1)];
            if let Some(q) = out.last() {
                run += (p[0] - q[0]).hypot(p[1] - q[1]);
            }
            out.push([p[0], p[1], run]);
        }
    }
    for p in &mut out {
        p[2] /= run.max(1.0);
    }
    out
}

/// A closed band of road round the car, `near` to `far` px outside the tube: its inner and outer
/// border, point by point, clockwise from the nose.
#[must_use]
pub fn band(near: f64, far: f64) -> Vec<[[f64; 2]; 2]> {
    let right = tube();
    let left = right.iter().skip(1).rev().map(|p| [-p[0], p[1]]);
    let ring: Vec<[f64; 2]> = right.iter().map(|p| [p[0], p[1]]).chain(left).collect();
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, p, b) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
            let l = tx.hypot(ty).max(1e-9);
            [near, far].map(|d| [p[0] + ty / l * d, p[1] - tx / l * d])
        })
        .collect()
}

/// The underglow with the stages `from..to` lit (0 = the nose, [`STAGES`] = the closed ring).
#[must_use]
pub fn underglow(from: usize, to: usize) -> Light {
    let (a, b) = (from as f64 / STAGES as f64, to as f64 / STAGES as f64);
    let ring = tube();
    let halo = |x: f64, y: f64| -> f64 {
        let near = |[tx, ty, _]: &[f64; 3]| (x.abs() - tx).hypot(y - ty);
        1.0 - ease(HALO[0], HALO[1], ring.iter().map(near).fold(f64::MAX, f64::min))
    };
    let tube: Vec<[f64; 3]> = ring.iter().copied().filter(|p| p[2] >= a && p[2] <= b).collect();
    // Each point sends light down on the road: its share falls with the cube of the distance.
    let falls = |x: f64, y: f64| -> f64 {
        let h2 = TUBE_HEIGHT * TUBE_HEIGHT;
        tube.iter()
            .flat_map(|p| [[p[0], p[1]], [-p[0], p[1]]])
            .map(|[tx, ty]| {
                let r2 = (x - tx).powi(2) + (y - ty).powi(2) + h2;
                TUBE_HEIGHT / (r2 * r2.sqrt())
            })
            .sum()
    };
    // Straight below a long tube of points `s` apart the sum is 2 / (h · s).
    let full = HEADROOM * 2.0 / (TUBE_HEIGHT * 2.0);
    Light::over(GLOW_FRAME, |x, y| halo(x, y) * falls(x, y) / full)
}

/// Both headlamps on the road ahead: a fan with a bright, flat core and a soft spill, evenly lit
/// from the bumper on as a dipped beam is, and fading to nothing by 2.7 m from the lamp, the same
/// at every angle: whichever way the car points, its beams end in the dark and never at a line.
#[must_use]
pub fn beams() -> Light {
    let fan = |x: f64, y: f64, lamp: [f64; 2], toe: f64| {
        let (dx, dy) = (x - lamp[0], lamp[1] - y);
        if dy <= 0.0 {
            return 0.0;
        }
        let (r, off) = (dx.hypot(dy), dx.atan2(dy).to_degrees() - toe);
        let core = (-(off / 13.5).powi(4)).exp();
        let spill = (-0.5 * (off / 27.0).powi(2)).exp();
        (0.68 * core + 0.32 * spill) * ease(0.0, 46.0, r) * (1.0 - ease(70.0, 215.0, r))
    };
    let [x0, y0] = HEADLAMP;
    normal(Light::over(BEAM_FRAME, |x, y| {
        fan(x, y, [x0, y0], 4.0) + fan(x, y, [-x0, y0], -4.0)
    }))
}

/// Both brake lamps on the road behind: a low, wide glow that dies within a metre and a half.
#[must_use]
pub fn brake() -> Light {
    let glow = |x: f64, y: f64, lamp: [f64; 2]| {
        let (dx, dy) = (x - lamp[0], y - lamp[1]);
        ease(-6.0, 26.0, dy) / (1.0 + (dx * dx + dy * dy) / 1500.0).powf(2.0)
    };
    let [x0, y0] = BRAKE_LAMP;
    normal(Light::over(BRAKE_FRAME, |x, y| {
        glow(x, y, [x0, y0]) + glow(x, y, [-x0, y0]) + 0.5 * glow(x, y, [0.0, y0 + 12.0])
    }))
}

/// Scales a plate so that its brightest texel is 1.
fn normal(mut l: Light) -> Light {
    let top = l.v.iter().copied().fold(0.0_f32, f32::max).max(1e-6);
    l.v.iter_mut().for_each(|v| *v /= top);
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_band_lies_outside_the_tube_all_round() {
        let ring = tube();
        let off = |p: [f64; 2]| {
            ring.iter()
                .map(|t| (p[0].abs() - t[0]).hypot(p[1] - t[1]))
                .fold(f64::MAX, f64::min)
        };
        let band = band(4.0, 12.0);
        for [near, far] in &band {
            assert!((off(*near) - 4.0).abs() < 1.0, "{near:?}");
            assert!((off(*far) - 12.0).abs() < 1.5, "{far:?}");
            assert!(
                far[0].hypot(far[1]) > near[0].hypot(near[1]),
                "{near:?} is outside {far:?}"
            );
        }
    }

    fn at(l: &Light, frame: [f64; 4], x: f64, y: f64) -> f32 {
        let (i, j) = (((x - frame[0]) / DOWN) as usize, ((y - frame[1]) / DOWN) as usize);
        l.v[j * l.w + i]
    }

    #[test]
    fn the_ring_hugs_the_car_and_dies_before_the_frame() {
        let l = underglow(0, STAGES);
        assert_eq!((l.w, l.h), (192, 288));
        assert!(at(&l, GLOW_FRAME, 82.0, 0.0) > 0.7);
        assert!(at(&l, GLOW_FRAME, 120.0, 0.0) < 0.2);
        assert!((0..l.h).all(|j| l.v[j * l.w] < 1e-3 && l.v[j * l.w + l.w - 1] < 1e-3));
        // It ends as a halo round the car: nothing is left where the frame's fade begins.
        for (x, y) in [
            (168.0, 0.0),
            (168.0, -120.0),
            (120.0, -262.0),
            (0.0, -264.0),
            (0.0, 262.0),
        ] {
            assert!(
                at(&l, GLOW_FRAME, x, y) < 0.004,
                "{x} {y}: {}",
                at(&l, GLOW_FRAME, x, y)
            );
        }
        // The same on both sides.
        assert!((at(&l, GLOW_FRAME, 91.0, 41.0) - at(&l, GLOW_FRAME, -91.0, 41.0)).abs() < 1e-4);
    }

    #[test]
    fn the_stages_run_from_the_nose_and_add_up_to_the_ring() {
        let whole = underglow(0, STAGES);
        let sum: Vec<f32> = (0..STAGES)
            .map(|k| underglow(k, k + 1))
            .fold(vec![0.0; whole.v.len()], |mut s, l| {
                s.iter_mut().zip(&l.v).for_each(|(s, v)| *s += v);
                s
            });
        let worst = sum.iter().zip(&whole.v).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(worst < 0.05, "{worst}");
        let (first, last) = (underglow(0, 1), underglow(STAGES - 1, STAGES));
        assert!(at(&first, GLOW_FRAME, 20.0, -192.0) > 0.4 && at(&first, GLOW_FRAME, 20.0, 186.0) < 0.01);
        assert!(at(&last, GLOW_FRAME, 20.0, 186.0) > 0.4 && at(&last, GLOW_FRAME, 20.0, -192.0) < 0.01);
    }

    #[test]
    fn lamps_light_only_the_road_they_face() {
        let (b, r) = (beams(), brake());
        assert!(at(&b, BEAM_FRAME, 53.0, -300.0) > 0.4);
        assert!(at(&b, BEAM_FRAME, 53.0, -150.0) < 0.05);
        assert!(at(&r, BRAKE_FRAME, 62.0, 176.0) > 0.6);
        assert!(at(&r, BRAKE_FRAME, 62.0, 142.0) < 0.01);
    }
}
