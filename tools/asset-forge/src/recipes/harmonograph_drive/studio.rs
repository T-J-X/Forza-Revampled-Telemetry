//! What HarmonographDrive's polished metal mirrors: an instrument workshop by daylight, as one
//! equirectangular picture for Blender's world.
//!
//! The lights are computed, because the meshes are cut for them: two tall windows above and to the
//! left, whose panes the rail, the clamps and the milled bevels mirror, a cooler one on the right,
//! a skylight for the flat faces, an oil lamp, and a low strip that lights the lower right edges.
//! ComfyUI paints the room between them ([`workshop`]): SDXL repaints the computed lights, seen
//! through a fisheye lens, as a photograph of a workshop. In that view the whole room lies inside
//! one circle, so the picture has no seam to repair.
//!
//! Directions are in degrees: the azimuth clockwise from 3 o'clock on screen, the elevation above
//! the dial.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{tool_err, Result};
use crate::hero::sdxl::{self, Job};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The radiance that white stands for in the panorama.
pub const PEAK: f32 = 6.0;
/// Seed of the workshop picture.
pub const SEED: u64 = 190_901;
/// How far SDXL may move from the computed lights: enough to paint a room, not to move a window.
pub const DENOISE: f32 = 0.68;
/// The workshop picture's prompt.
pub const PROMPT: &str = "circular fisheye photograph looking up inside a dark Victorian scientific \
     instrument workshop at midday, tall multi-pane sash windows with cool bright overcast sky, warm \
     brown oak roof beams and rafters, oak shelves and cabinets in shadow, one small warm oil lamp glowing, \
     deep shadows, very high contrast, photorealistic, sharp";
/// What the prompt rejects.
const NEGATIVE: &str = "people, person, text, letters, numbers, watermark, logo, frame, border, clock, \
     gauge, cartoon, painting, blurry, overexposed walls, bright ceiling, modern room";

/// Radius of the horizon in the fisheye view, as a share of half its width.
const HORIZON: f32 = 0.97;
/// Width of a glazing bar.
const BAR: f32 = 1.6;
/// The most light a wall of the picture may give (linear luminance), so that a window SDXL paints
/// never adds to a computed one.
const WALL_MAX: f32 = 0.15;

/// Colour of the oak that lines the workshop. Its brown is what turns the shaded side of the yellow
/// brass orange, as on the Newton & Co. photo.
const WOOD: [f32; 3] = [1.2, 0.766, 0.414];

/// A window with its glazing bars.
struct Window {
    /// Left and right edge (azimuth).
    az: [f32; 2],
    /// Sill and head (elevation).
    el: [f32; 2],
    /// Panes across and up.
    panes: [u8; 2],
    /// Radiance of the sky at the head; at the sill it is 0.35 of that.
    light: [f32; 3],
}

const WINDOWS: [Window; 3] = [
    Window {
        az: [-128.0, -58.0],
        el: [38.0, 60.0],
        panes: [4, 3],
        light: [3.162, 3.298, 3.4],
    },
    Window {
        az: [-214.0, -152.0],
        el: [38.0, 60.0],
        panes: [4, 3],
        light: [3.162, 3.298, 3.4],
    },
    Window {
        az: [-26.0, 10.0],
        el: [34.0, 50.0],
        panes: [2, 3],
        light: [1.04, 1.17, 1.3],
    },
];

/// Soft round lights: azimuth, elevation, spread, radiance in the middle. The oil lamp, then the
/// skylight.
const GLOWS: [(f32, f32, f32, [f32; 3]); 2] = [
    (62.0, 30.0, 3.2, [5.4, 3.348, 1.62]),
    (-112.0, 72.0, 9.0, [1.51, 1.43, 1.29]),
];

/// The low strip: from and to (azimuth), bottom and top (elevation), radiance.
const STRIP: ([f32; 2], [f32; 2], [f32; 3]) = ([0.0, 95.0], [7.0, 19.0], [0.51, 0.558, 0.6]);

/// 0 to 1 while `x` goes from `-w / 2` to `w / 2`.
fn ramp(x: f32, w: f32) -> f32 {
    (x / w + 0.5).clamp(0.0, 1.0)
}

/// The shortest turn from azimuth `b` to `a`.
fn turn(a: f32, b: f32) -> f32 {
    (a - b + 180.0).rem_euclid(360.0) - 180.0
}

impl Window {
    /// Share of the sky's light that comes through from one direction.
    fn toward(&self, az: f32, el: f32) -> f32 {
        let size = [self.az[1] - self.az[0], self.el[1] - self.el[0]];
        let at = [
            turn(az, (self.az[0] + self.az[1]) * 0.5) + size[0] * 0.5,
            el - self.el[0],
        ];
        let mut through = 0.35 + 0.65 * (at[1] / size[1]).clamp(0.0, 1.0);
        for ((at, size), panes) in at.into_iter().zip(size).zip(self.panes) {
            through *= ramp(at, 0.8) * ramp(size - at, 0.8);
            for i in 1..panes {
                let bar = size * f32::from(i) / f32::from(panes);
                through *= 1.0 - ramp(BAR * 0.5 - (at - bar).abs(), 0.5);
            }
        }
        through
    }
}

fn add(sum: &mut [f32; 3], light: [f32; 3], k: f32) {
    for (s, l) in sum.iter_mut().zip(light) {
        *s += l * k;
    }
}

/// Radiance of the windows, the lamp and the skylight from one direction.
fn lights(az: f32, el: f32) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for w in &WINDOWS {
        add(&mut sum, w.light, w.toward(az, el));
    }
    for (a, e, spread, light) in GLOWS {
        let d = (turn(az, a) * el.to_radians().cos()).hypot(el - e) / spread;
        add(&mut sum, light, (-0.5 * d * d).exp());
    }
    sum
}

/// Radiance of the strip from one direction. It is no part of the room: SDXL never sees it.
fn strip(az: f32, el: f32) -> [f32; 3] {
    let ([from, to], [low, high], light) = STRIP;
    let k = ramp(turn(az, from), 6.0) * ramp(-turn(az, to), 6.0) * ramp(el - low, 3.0) * ramp(high - el, 3.0);
    light.map(|l| l * k)
}

/// Radiance of the bare walls, roof and floor from one direction, before a picture dresses them.
fn walls(az: f32, el: f32) -> [f32; 3] {
    let k = if el > 0.0 {
        let shade = 1.0 - 0.45 * turn(az, 60.0).to_radians().cos().max(0.0);
        0.0168 + 0.0672 * (el / 90.0).powf(1.6) * shade
    } else {
        0.0126 * (el / 20.0).exp()
    };
    WOOD.map(|c| k * c)
}

/// Where the fisheye view shows a direction above the horizon (0 to 1 across and down).
fn fisheye(az: f32, el: f32) -> [f32; 2] {
    let r = 0.5 * HORIZON * (90.0 - el) / 90.0;
    let (s, c) = az.to_radians().sin_cos();
    [0.5 + r * c, 0.5 + r * s]
}

/// The direction the fisheye view shows at `(u, v)`, if it is above the horizon.
fn sky(u: f32, v: f32) -> Option<[f32; 2]> {
    let (x, y) = (u - 0.5, v - 0.5);
    let el = 90.0 - x.hypot(y) / (0.5 * HORIZON) * 90.0;
    (el > 0.0).then(|| [y.atan2(x).to_degrees(), el])
}

/// The computed room through the fisheye lens, for SDXL to repaint (sRGB, black outside the room).
/// The walls are lifted, as a camera set for the room would show them.
fn plan(size: usize) -> Img {
    let at = |i: usize| (i as f32 + 0.5) / size as f32;
    Img::from_fn(size, size, 3, |x, y| {
        let Some([az, el]) = sky(at(x), at(y)) else {
            return [0.0, 0.0, 0.0, 1.0];
        };
        let (w, l) = (walls(az, el), lights(az, el));
        let v = |i: usize| img::srgb_encode((2.0 * w[i] + 0.7 * l[i]).min(1.0));
        [v(0), v(1), v(2), 1.0]
    })
}

/// The workshop picture (ComfyUI: SDXL over [`plan`], then the 4x upscale to 4096 px), made once
/// into `dir` and reused while the prompt, the seed and the lights stay the same.
pub fn workshop(ctx: &Ctx, dir: &Path) -> Result<PathBuf> {
    let out = dir.join("workshop.png");
    let mut job = Job::new(PROMPT, NEGATIVE, SEED);
    job.init = Some(("harmonograph_plan.png".into(), DENOISE));
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = "harmonograph_workshop".into();
    let source = img::encode_png(&plan(1024), false, true)?;
    let print = fingerprint(&[sdxl::build(&job).to_string().as_bytes(), &source]);
    let stamp = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&stamp).is_ok_and(|s| s == print) {
        println!("  = workshop picture (fresh)");
        return Ok(out);
    }
    println!("  comfyui workshop picture (SDXL, seed {SEED})");
    let c = Comfy::connect(&ctx.paths)?;
    job.init = Some((c.upload_image("harmonograph_plan.png", &source)?, DENOISE));
    let png = c
        .run_retry(&sdxl::build(&job), Duration::from_secs(900))?
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", "the workshop job gave no picture"))?;
    c.free();
    img::write_file(&out, &png)?;
    img::write_file(&stamp, print.as_bytes())?;
    Ok(out)
}

/// The picture's light from a direction above the horizon.
fn painted(picture: &Img, az: f32, el: f32) -> [f32; 3] {
    let [u, v] = fisheye(az, el);
    let (x, y) = (u * picture.w as f32, v * picture.h as f32);
    [0, 1, 2].map(|c| img::srgb_decode(picture.sample(x, y, c, false)))
}

/// Luminance of a linear colour (`img::luma` takes an sRGB-encoded one).
pub fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The gain per channel that gives the picture's walls the light and the colour of the computed
/// ones, on average over every direction that has no light in it.
fn exposure(picture: &Img) -> [f32; 3] {
    let (mut want, mut have) = ([0.0; 3], [0.0; 3]);
    for e in 5..85u8 {
        let el = f32::from(e);
        let weight = el.to_radians().cos();
        for a in (-180..180i16).step_by(2) {
            let az = f32::from(a);
            if luma(lights(az, el)) < 0.02 {
                add(&mut want, walls(az, el), weight);
                add(&mut have, painted(picture, az, el), weight);
            }
        }
    }
    [0, 1, 2].map(|i| want[i] / have[i].max(1e-3))
}

/// The room as an equirectangular picture `w` px wide (sRGB; white is [`PEAK`]), with the
/// workshop picture on its walls when there is one.
pub fn panorama(picture: Option<&Img>, w: usize) -> Img {
    let h = w / 2;
    let painting = picture.map(|p| (p, exposure(p)));
    Img::from_fn(w, h, 3, |x, y| {
        let az = ((x as f32 + 0.5) / w as f32 - 0.5) * 360.0;
        let el = 90.0 - (y as f32 + 0.5) / h as f32 * 180.0;
        let mut sum = walls(az, el);
        // The lens is at its worst near the horizon, so the picture fades in above it.
        if let Some((p, gain)) = painting.filter(|_| el > 2.0) {
            let mut c = painted(p, az, el);
            for (v, g) in c.iter_mut().zip(gain) {
                *v *= g;
            }
            let (k, fade) = ((WALL_MAX / luma(c).max(1e-6)).min(1.0), img::smoothstep(2.0, 10.0, el));
            for (s, v) in sum.iter_mut().zip(c) {
                *s += (v * k - *s) * fade;
            }
        }
        add(&mut sum, lights(az, el), 1.0);
        add(&mut sum, strip(az, el), 1.0);
        let v = |i: usize| img::srgb_encode((sum[i] / PEAK).min(1.0));
        [v(0), v(1), v(2), 1.0]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Linear radiance of the panorama in one direction.
    fn seen(p: &Img, az: f32, el: f32) -> [f32; 3] {
        let x = ((az / 360.0 + 0.5) * p.w as f32) as usize % p.w;
        let y = (((90.0 - el) / 180.0) * p.h as f32) as usize;
        [0, 1, 2].map(|c| img::srgb_decode(p.get(x, y.min(p.h - 1), c)) * PEAK)
    }

    #[test]
    fn the_fisheye_view_and_the_directions_agree() {
        for (az, el) in [(0.0, 10.0), (-135.0, 45.0), (62.0, 30.0), (170.0, 80.0)] {
            let [u, v] = fisheye(az, el);
            let [a, e] = sky(u, v).expect("above the horizon");
            assert!(
                turn(a, az).abs() < 0.01 && (e - el).abs() < 0.01,
                "{a} {e} for {az} {el}"
            );
        }
        assert!(sky(0.01, 0.01).is_none());
        // Up on the screen is up in the view: the top window sits in the upper half.
        assert!(fisheye(-93.0, 50.0)[1] < 0.4);
    }

    #[test]
    fn the_windows_light_the_upper_left_and_nothing_clips() {
        let p = panorama(None, 1024);
        // The middle of a top-row pane, a glazing bar, the floor.
        assert!(luma(seen(&p, -84.0, 56.0)) > 2.0);
        assert!(luma(seen(&p, -93.0, 56.0)) < 0.5);
        assert!(luma(seen(&p, -84.0, -40.0)) < 0.03);
        // Half a turn away there is only wall.
        assert!(luma(seen(&p, 100.0, 50.0)) < 0.2);
        let top = p.data.iter().copied().fold(0.0, f32::max);
        assert!(top < 0.999, "clips at {top}");
    }

    #[test]
    fn the_panorama_closes_behind_the_viewer() {
        let p = panorama(None, 1024);
        for y in 0..p.h {
            for c in 0..3 {
                assert!((p.get(0, y, c) - p.get(p.w - 1, y, c)).abs() < 0.03, "row {y}");
            }
        }
    }

    #[test]
    fn a_picture_dresses_the_walls_and_leaves_the_lights() {
        // A bright, flat picture ends up as bright as the bare walls were on average.
        let flat = Img::from_fn(64, 64, 3, |_, _| [0.8, 0.8, 0.8, 1.0]);
        let (bare, dressed) = (panorama(None, 512), panorama(Some(&flat), 512));
        let mean = |p: &Img| {
            let v: Vec<f32> = (100..150i16)
                .flat_map(|a| (15..80u8).map(move |e| (f32::from(a), f32::from(e))))
                .map(|(a, e)| luma(seen(p, a, e)))
                .collect();
            v.iter().sum::<f32>() / v.len() as f32
        };
        let (a, b) = (mean(&bare), mean(&dressed));
        assert!((a - b).abs() < 0.35 * a, "{a} against {b}");
        assert!((luma(seen(&bare, -84.0, 56.0)) - luma(seen(&dressed, -84.0, 56.0))).abs() < 0.2);
        // Its walls are oak, whatever the picture's own colour is.
        let c = seen(&dressed, 120.0, 40.0);
        assert!((c[2] / c[0] - WOOD[2] / WOOD[0]).abs() < 0.08, "{c:?}");
        // A picture's own sun may not outshine the windows.
        let sun = Img::from_fn(
            64,
            64,
            3,
            |x, _| if x < 10 { [1.0; 4] } else { [0.05, 0.05, 0.05, 1.0] },
        );
        let glare = luma(seen(&panorama(Some(&sun), 512), 180.0, 12.0));
        assert!((0.1..0.2).contains(&glare), "{glare}");
    }

    #[test]
    fn the_plan_shows_the_windows_and_hides_the_strip() {
        let p = plan(256);
        let at = |az: f32, el: f32| {
            let [u, v] = fisheye(az, el);
            p.get((u * 256.0) as usize, (v * 256.0) as usize, 1)
        };
        assert!(at(-84.0, 56.0) > 0.95);
        assert!(at(45.0, 13.0) < 0.35);
        assert_eq!(p.get(0, 0, 0), 0.0);
    }
}
