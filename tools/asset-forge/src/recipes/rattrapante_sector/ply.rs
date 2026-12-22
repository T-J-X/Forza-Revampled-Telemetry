//! The dash's bespoke ComfyUI texture: thin-ply carbon (Richard Mille's RM 50-03 split-seconds
//! chronograph), whose plies of about 30 microns, each turned 45 degrees on the one below, are
//! milled through so that they surface as wavy bands. The bands are those of this dash's own
//! parts: along the chapter track they run with the scale, on the main plate they ring the
//! screws.
//!
//! The plies are computed first ([`luma`], the layout), SDXL then draws them as photographed
//! composite over that layout, 4x upscaled to a 4096 px master, and Blender lights the result
//! like any other surface: a second map gives the lie of the fibres, so the bands trade places
//! as the light swings.
use super::parts::mech;
use super::shape::ease;
use super::View;
use crate::comfy::Comfy;
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl::{self, Control, Job};
use crate::hero::texture::{Models, NEGATIVE};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The master's side (texels). It covers the width of the view's envelope.
const SIDE: usize = 4096;
/// How far SDXL may leave the layout.
const DENOISE: f32 = 0.5;
const SEED: u64 = 50_031;
const PROMPT: &str = "macro photograph of machined thin-ply carbon fibre composite, satin surface, flowing damascus \
    wood-grain pattern of stacked unidirectional carbon plies, silver grey, graphite and black layers, fine straight \
    carbon filaments running through each layer, crisp torn layer edges, flat top-down, even diffuse light, \
    monochrome material scan, highly detailed";
const REJECT: &str = "colour, brown, wood knots, marble, stone, water, liquid, metal, woven twill, smooth gradient, \
    glossy";

/// The fibre angles of four plies in turn (degrees, y down), and how bright each lies.
const FIBRE: [f32; 4] = [-45.0, 0.0, 45.0, 90.0];
const TONE: [f32; 4] = [0.86, 0.50, 0.16, 0.36];

/// One view's carbon, as the materials read it.
#[derive(Debug, Clone)]
pub struct PlyMap {
    /// The ply picture and the direction of its fibres, both square.
    pub colour: PathBuf,
    pub direction: PathBuf,
    /// The anchor-relative px of the map's top left corner, and the side it covers.
    pub corner: [f32; 2],
    pub tile: f32,
    /// The pictures' fingerprint: a scene lit with other ones is another scene.
    pub stamp: String,
}

impl PlyMap {
    /// A map at `dir` for `v`; it need not exist (tests, and the fallback of the material).
    pub fn at(v: &View, dir: &Path, stamp: String) -> Self {
        let [x, y, w, _] = v.anchor.envelope;
        Self {
            colour: dir.join(format!("ply_{}.png", v.tag)),
            direction: dir.join(format!("ply_{}_direction.png", v.tag)),
            corner: [x, y],
            tile: w,
            stamp,
        }
    }
}

/// A repeatable random number for a lattice point (0 to 1).
fn hash(i: i32, j: i32, seed: i32) -> f32 {
    let mut h =
        i.wrapping_mul(374_761_393) ^ j.wrapping_mul(668_265_263) ^ seed.wrapping_mul(0x7FFF_FFFF ^ 0x5BD1_E995);
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    let h = h as u32;
    ((f64::from(h ^ (h >> 16))) / 4_294_967_296.0) as f32
}

/// Smooth value noise, −1 to 1.
fn noise(x: f32, y: f32, seed: i32) -> f32 {
    let quintic = |f: f32| f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (quintic(x - i), quintic(y - j));
    let (i, j) = (i as i32, j as i32);
    let [a, b, c, d] = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(p, q)| hash(i + p, j + q, seed));
    2.0 * (a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v) - 1.0
}

/// How deep in the stack the surface lies at a point (anchor-relative), in plies: the integer part
/// is the ply on show.
fn depth(v: &View, x: f32, y: f32) -> f32 {
    let dy = y - v.piv;
    let r = x.hypot(dy);
    let [ri, ro] = v.track;
    if r > ri - 6.0 && r < ro + 6.0 {
        let along = x.atan2(-dy) * 0.5 * (ri + ro);
        let (p, q) = (along / 170.0, r / 70.0);
        let slow = noise(p, q, 3) + 0.5 * noise(2.03 * p + 7.1, 2.03 * q - 3.7, 4);
        return 40.0 + 4.2 * (r - ri) / (ro - ri) + 2.6 * slow + 0.45 * noise(along / 44.0, r / 18.0, 9);
    }
    let d = 10.0
        + 0.137 * y
        + 0.047 * x
        + 3.9 * noise(x / 130.0, y / 84.0, 21)
        + 1.5 * noise(x / 58.0, y / 40.0, 22)
        + 0.35 * noise(x / 33.0, y / 24.0, 31);
    if !v.mech {
        return d;
    }
    // The cutter dips round each screw and pivot, so the plies ring it.
    let [cx, cy, _] = mech::COLUMN;
    let [[lx, ly], [sx, sy]] = mech::LEVERS;
    [[cx, cy, 46.0], [lx, ly, 26.0], [sx, sy, 28.0]]
        .iter()
        .fold(d, |d, &[px, py, reach]| {
            let q = ((x - px).hypot(y - py) - 0.55 * reach).max(0.0) / (0.5 * reach);
            d - 4.4 * (-q * q).exp()
        })
}

/// The ply on show at a point.
struct Ply {
    /// Which of the four directions its fibres have.
    lie: usize,
    /// How far the next ply is (0 to 0.5 plies).
    edge: f32,
    /// The fibres' grain (−1 to 1), and the ply's own tone (0 to 1).
    grain: f32,
    tone: f32,
}

fn ply(v: &View, x: f32, y: f32) -> Ply {
    let along = |k: usize| {
        let (s, c) = FIBRE[k].to_radians().sin_cos();
        (x * c + y * s, y * c - x * s)
    };
    let lie = |d: f32| (d.floor() as i32).rem_euclid(4) as usize;
    let mut d = depth(v, x, y);
    // A border frays along the fibres.
    let (u, w) = along(lie(d));
    d += 0.10 * noise(u / 7.0, w / 1.3, 41) + 0.05 * noise(u / 3.0, w / 0.8, 43);
    let k = lie(d);
    let (u, w) = along(k);
    let f = d - d.floor();
    let seed = k as i32;
    Ply {
        lie: k,
        edge: f.min(1.0 - f),
        grain: 0.65 * noise(u / 26.0, w / 1.05, 51 + seed) + 0.35 * noise(u / 9.0, w / 0.6, 61 + seed),
        tone: hash(d.floor() as i32, 5, 77),
    }
}

/// How bright the layout is at a point (0 to 1).
fn luma(v: &View, x: f32, y: f32) -> f32 {
    let p = ply(v, x, y);
    let tone = TONE[p.lie] + 0.16 * (p.tone - 0.5);
    (tone * (1.0 + 0.34 * p.grain) - 0.10 * (1.0 - ease(0.0, 0.05, p.edge))).clamp(0.02, 1.0)
}

/// The computed plies at the view's own size: what SDXL draws over.
fn layout(v: &View) -> Img {
    const N: usize = 3;
    let [x0, y0, w, h] = v.anchor.envelope;
    Img::from_fn(w as usize, h as usize, 3, |i, j| {
        let mut sum = 0.0;
        for k in 0..N * N {
            let [a, b] = [k % N, k / N].map(|q| (q as f32 + 0.5) / N as f32);
            sum += luma(v, x0 + i as f32 + a, y0 + j as f32 + b);
        }
        let l = sum / (N * N) as f32;
        [l, l, l, 1.0]
    })
}

/// The lie of the fibres on the square map: red the cosine, green the sine (y down), both halved
/// about 0.5. It is averaged over each texel, so where two plies meet it shortens towards resin.
fn directions(v: &View) -> Img {
    let [x0, y0, w, h] = v.anchor.envelope;
    let k = w / SIDE as f32;
    let rows = (h / k).ceil() as usize;
    let unit = FIBRE.map(|a| a.to_radians().sin_cos());
    Img::from_fn(SIDE, SIDE, 3, |i, j| {
        let mut d = [0.0_f32; 2];
        if j < rows {
            for (a, b) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let (s, c) = unit[ply(v, x0 + (i as f32 + a) * k, y0 + (j as f32 + b) * k).lie];
                d[0] += 0.125 * c;
                d[1] += 0.125 * s;
            }
        }
        [0.5 + d[0], 0.5 + d[1], 0.5, 1.0]
    })
}

/// `picture`, which covers the envelope, grey and in the top rows of the square map.
fn squared(v: &View, picture: &Img) -> Img {
    let [_, _, w, h] = v.anchor.envelope;
    let rows = (h / w * SIDE as f32).round() as usize;
    let grey = Img::from_fn(picture.w, picture.h, 3, |i, j| {
        let l = (0..3).map(|c| picture.get(i, j, c)).sum::<f32>() / 3.0;
        [l, l, l, 1.0]
    });
    let fit = grey.resize(SIDE, rows, false);
    let mut out = Img::new(SIDE, SIDE, 3);
    out.paste(&fit, 0, 0);
    out
}

/// Makes the carbon of `v` in `dir`, or finds it there: the layout, SDXL's picture of it and the
/// two maps.
pub fn make(paths: &Paths, v: &View, dir: &Path) -> Result<PlyMap> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let source = img::encode_png(&layout(v), false, true)?;
    let name = format!("rattrapante_ply_{}.png", v.tag);
    let [_, _, w, h] = v.anchor.envelope;
    let mut job = Job::new(PROMPT, &format!("{NEGATIVE}, {REJECT}"), SEED);
    job.size = (w as u32, h as u32);
    job.init = Some((name.clone(), DENOISE));
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = format!("rattrapante_ply_{}", v.tag);
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let stamp = crate::ledger::fingerprint(&[graph.as_bytes(), &source]);
    let map = PlyMap::at(v, dir, stamp);
    let mark = dir.join(format!("ply_{}.fp", v.tag));
    let fresh = map.colour.is_file()
        && map.direction.is_file()
        && std::fs::read_to_string(&mark).is_ok_and(|s| s.trim() == map.stamp);
    if fresh {
        return Ok(map);
    }
    let comfy = Comfy::connect(paths)?;
    let models = Models::probe(&comfy);
    let uploaded = comfy.upload_image(&name, &source)?;
    job.init = Some((uploaded.clone(), DENOISE));
    job.refiner = models.refiner.map(|m| (m, 0.8));
    job.control = models.canny.map(|model| Control {
        model,
        image: uploaded,
        canny: true,
        strength: 0.55,
        end: 0.8,
    });
    println!(
        "  comfyui thin-ply carbon {}: seed {SEED}, denoise {DENOISE}, refiner {}, canny {}",
        v.tag,
        job.refiner.is_some(),
        job.control.is_some()
    );
    let pictures = comfy.run_retry(&sdxl::build(&job), Duration::from_secs(900));
    comfy.free();
    let picture = pictures?
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", format!("{name}: no image")))?;
    let raw = dir.join(format!("ply_{}_sdxl.png", v.tag));
    img::write_file(&raw, &picture)?;
    img::write_file(&dir.join(format!("ply_{}_layout.png", v.tag)), &source)?;
    img::save_png(&squared(v, &img::load(&raw)?), &map.colour, false, true)?;
    img::save_png(&directions(v), &map.direction, false, false)?;
    img::write_file(&mark, map.stamp.as_bytes())?;
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::super::{COCKPIT, HOOD};
    use super::*;

    #[test]
    fn the_noise_repeats_and_stays_in_range() {
        for k in 0..400 {
            let (x, y) = (k as f32 * 0.37 - 60.0, k as f32 * -0.61 + 40.0);
            let n = noise(x, y, 3);
            assert!((-1.0..=1.0).contains(&n), "{n}");
            assert_eq!(n, noise(x, y, 3));
        }
        // The lattice of the look tests (`boards/v4/proto/ply.mjs`), so their picture is this one.
        for ((i, j, seed), want) in [
            ((3, 5, 77), 0.427_667_6),
            ((-7, 12, 3), 0.783_052_7),
            ((41, -9, 21), 0.142_834_2),
        ] {
            assert!((hash(i, j, seed) - want).abs() < 1e-6);
        }
    }

    #[test]
    fn every_ply_shows_on_the_track_and_the_plate() {
        for v in [COCKPIT, HOOD] {
            let mut seen = [0u32; 4];
            let mid = 0.5 * (v.track[0] + v.track[1]);
            for k in -540..=540 {
                let a = (k as f32 * 0.1).to_radians();
                seen[ply(&v, mid * a.sin(), v.piv - mid * a.cos()).lie] += 1;
            }
            assert!(seen.iter().all(|&n| n > 40), "{} {seen:?}", v.tag);
        }
    }

    #[test]
    fn the_layout_has_the_views_size_and_keeps_its_greys() {
        let im = layout(&HOOD);
        assert_eq!((im.w, im.h, im.c), (1760, 400, 3));
        let n = (im.w * im.h) as f32;
        let mean = im.data.iter().step_by(3).sum::<f32>() / n;
        assert!((0.25..0.70).contains(&mean), "{mean}");
    }

    #[test]
    fn the_map_covers_the_envelope() {
        for v in [COCKPIT, HOOD] {
            let m = PlyMap::at(&v, Path::new("x"), String::new());
            let [x, y, w, h] = v.anchor.envelope;
            assert_eq!(m.corner, [x, y]);
            assert!(m.tile >= w && m.tile >= h);
        }
    }
}
