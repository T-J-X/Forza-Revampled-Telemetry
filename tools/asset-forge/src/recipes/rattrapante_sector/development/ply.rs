//! The dash's bespoke ComfyUI texture: thin-ply carbon as on the case of Richard Mille's RM 50-03
//! split-seconds chronograph, whose plies of about 30 microns, each turned 45 degrees on the one
//! below, are milled through so that they surface as broad wavy bands in two dark greys. The bands are
//! those of this dash's own main plate: they ring its screws.
//!
//! The plies are computed first ([`luma`], the layout), SDXL then draws them as a scan of a real
//! composite over that layout, and Blender lights the result like any other surface: a second map
//! gives the lie of the fibres, so the bands trade places as the light swings. The master covers the
//! view's envelope in one piece, with no seam to repaint; it is the picture itself, enlarged to
//! `SIDE` without a machine's guess at more detail.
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
/// How far SDXL may leave the layout, and how closely it holds on to the borders of its plies.
const DENOISE: f32 = 0.35;
const BORDERS: f32 = 0.5;
const SEED: u64 = 50_031;
const PROMPT: &str = "flat scan of matte black layered carbon fibre composite, broad smooth overlapping layers in two \
    dark grey tones, soft edges between the layers, very fine even fibre grain inside each layer, flat top-down, even \
    diffuse light, monochrome material scan, highly detailed";
const REJECT: &str =
    "wood, wood grain, slate, stone, marble, engraving, carved relief, embossed, bevelled, drop shadow, \
    shadows, highlights, thin lines, streaks, scratches, outlines, cracks, torn edges, colour, brown, woven twill, \
    glossy, liquid";

/// The fibre angles of four plies in turn (degrees, y down). Each lies 45 degrees off the next, so that
/// a border runs from one to the other and never through none.
const FIBRE: [f32; 4] = [-45.0, 0.0, 45.0, 0.0];
/// How bright the plies lie, in turn, and how much one differs from the next of its kind.
const TONE: [f32; 2] = [0.75, 0.06];
const VARY: f32 = 0.14;
/// How wide the border between two plies is (px).
const SOFT: f32 = 2.4;

/// How much of the picture's contrast the map keeps. The shared carbon material raises a bump from its
/// picture, and this carbon is milled flat: its bands differ in tone and in the lie of their fibres, not
/// in height. So the map is all but even, and [`PlyMap::greys`] spreads its greys again.
const RELIEF: f32 = 0.1;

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
            colour: dir.join(format!("ply_{}_even.png", v.tag)),
            direction: dir.join(format!("ply_{}_direction.png", v.tag)),
            corner: [x, y],
            tile: w,
            stamp,
        }
    }

    /// The reflectances a material has to give the map's black and white so that the picture's own lie
    /// at `dark` and `light`.
    pub fn greys(dark: f32, light: f32) -> [f32; 2] {
        let (mid, half) = (0.5 * (dark + light), 0.5 * (light - dark) / RELIEF);
        [mid - half, mid + half]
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
fn depth(x: f32, y: f32) -> f32 {
    let d = 20.0
        + 0.075 * y
        + 0.020 * x
        + 1.6 * noise(x / 170.0, y / 80.0, 33)
        + 0.5 * noise(x / 60.0, y / 36.0, 34)
        + 0.08 * noise(x / 9.0, y / 7.0, 35);
    // The cutter dips round each screw and pivot, so the plies ring it.
    let [cx, cy, _] = mech::COLUMN;
    let [[lx, ly], [sx, sy]] = mech::ARMS;
    [[cx, cy, 46.0], [lx, ly, 26.0], [sx, sy, 28.0]]
        .iter()
        .fold(d, |d, &[px, py, reach]| {
            let q = ((x - px).hypot(y - py) - 0.55 * reach).max(0.0) / (0.7 * reach);
            d - 1.6 * (-q * q).exp()
        })
}

/// How many plies the surface cuts through in a px at a point: a ply is 1 over this wide there.
fn climb(x: f32, y: f32) -> f32 {
    const STEP: f32 = 0.5;
    let across = depth(x + STEP, y) - depth(x - STEP, y);
    let down = depth(x, y + STEP) - depth(x, y - STEP);
    across.hypot(down).max(1e-4)
}

/// The surface at a point.
struct Ply {
    /// How bright it is (0 to 1).
    tone: f32,
    /// The lie of its fibres (radians).
    lie: f32,
}

fn ply(x: f32, y: f32) -> Ply {
    let d = depth(x, y);
    let own = |k: f32| {
        let k = k as i32;
        let turn = k.rem_euclid(4) as usize;
        [TONE[turn % 2] + VARY * (hash(k, 77, 0) - 0.5), FIBRE[turn]]
    };
    let (n, f) = (d.floor(), d - d.floor());
    // Over the border, half of it on each side, a ply runs into the next one.
    let half = (0.5 * SOFT * climb(x, y)).min(0.5);
    let (next, k) = if f < half {
        (n - 1.0, 0.5 - 0.5 * f / half)
    } else if 1.0 - f < half {
        (n + 1.0, 0.5 - 0.5 * (1.0 - f) / half)
    } else {
        (n, 0.0)
    };
    let (a, b, k) = (own(n), own(next), ease(0.0, 1.0, k));
    let [tone, lie] = [0, 1].map(|i| a[i] + (b[i] - a[i]) * k);
    Ply {
        tone,
        lie: lie.to_radians(),
    }
}

/// How bright the layout is at a point (0 to 1): its ply, and the fine grain of the fibres in it.
fn luma(x: f32, y: f32) -> f32 {
    let p = ply(x, y);
    let (s, c) = p.lie.sin_cos();
    let (along, across) = (x * c + y * s, y * c - x * s);
    let grain = 0.05 * noise(x / 0.9, y / 0.9, 91) + 0.22 * noise(along / 7.0, across / 0.8, 93);
    (p.tone * (1.0 + grain)).clamp(0.01, 1.0)
}

/// The computed plies at the view's own size: what SDXL draws over.
fn layout(v: &View) -> Img {
    const N: usize = 3;
    let [x0, y0, w, h] = v.anchor.envelope;
    Img::from_fn(w as usize, h as usize, 3, |i, j| {
        let mut sum = 0.0;
        for k in 0..N * N {
            let [a, b] = [k % N, k / N].map(|q| (q as f32 + 0.5) / N as f32);
            sum += luma(x0 + i as f32 + a, y0 + j as f32 + b);
        }
        let l = sum / (N * N) as f32;
        [l, l, l, 1.0]
    })
}

/// The lie of the fibres on the square map: red the cosine, green the sine (y down), both halved
/// about 0.5.
fn directions(v: &View) -> Img {
    let [x0, y0, w, h] = v.anchor.envelope;
    let k = w / SIDE as f32;
    let rows = (h / k).ceil() as usize;
    Img::from_fn(SIDE, SIDE, 3, |i, j| {
        if j >= rows {
            return [0.5, 0.5, 0.5, 1.0];
        }
        let (s, c) = ply(x0 + (i as f32 + 0.5) * k, y0 + (j as f32 + 0.5) * k).lie.sin_cos();
        [0.5 + 0.5 * c, 0.5 + 0.5 * s, 0.5, 1.0]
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

/// `picture` with its greys drawn together about the middle ([`RELIEF`]).
fn evened(picture: &Img) -> Img {
    Img::from_fn(picture.w, picture.h, 3, |i, j| {
        let l = 0.5 + RELIEF * (picture.get(i, j, 0) - 0.5);
        [l, l, l, 1.0]
    })
}

/// Makes the carbon of `v` in `dir`, or finds it there: the layout, SDXL's picture of it, the master
/// and the two maps.
pub fn make(paths: &Paths, v: &View, dir: &Path) -> Result<PlyMap> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let source = img::encode_png(&layout(v), false, true)?;
    let name = format!("rattrapante_ply_{}.png", v.tag);
    let [_, _, w, h] = v.anchor.envelope;
    let mut job = Job::new(PROMPT, &format!("{NEGATIVE}, {REJECT}"), SEED);
    job.size = (w as u32, h as u32);
    job.init = Some((name.clone(), DENOISE));
    job.prefix = format!("rattrapante_ply_{}", v.tag);
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let stamp = crate::ledger::fingerprint(&[graph.as_bytes(), &source, &RELIEF.to_le_bytes()]);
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
        strength: BORDERS,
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
    let master = squared(v, &img::load(&raw)?);
    img::save_png(&master, &dir.join(format!("ply_{}.png", v.tag)), false, true)?;
    img::save_png(&evened(&master), &map.colour, true, false)?;
    img::save_png(&directions(v), &map.direction, false, false)?;
    img::write_file(&mark, map.stamp.as_bytes())?;
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::super::{parts, COCKPIT};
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
    fn the_plates_bands_are_broad_and_of_two_greys() {
        let (mut width, mut tone) = (Vec::new(), [0u32; 2]);
        for (i, j) in (0..250).flat_map(|i| (0..52).map(move |j| (i, j))) {
            let (x, y) = (-374.0 + 3.0 * i as f32, 86.0 + 3.0 * j as f32);
            if parts::plate_field(x, y) > 0.0 {
                width.push(1.0 / climb(x, y));
                tone[usize::from(ply(x, y).tone < 0.5 * (TONE[0] + TONE[1]))] += 1;
            }
        }
        width.sort_by(f32::total_cmp);
        let at = |share: f32| width[(share * width.len() as f32) as usize];
        // Ten to twenty px, as wide as the case's bands stand beside its screws.
        assert!((9.0..20.0).contains(&at(0.5)), "{}", at(0.5));
        assert!(at(0.1) > 7.0 && at(0.9) < 26.0, "{} to {}", at(0.1), at(0.9));
        let share = tone[0] as f32 / (tone[0] + tone[1]) as f32;
        assert!((0.35..0.65).contains(&share), "{share}");
    }

    #[test]
    fn the_plies_are_those_of_the_chosen_look_test() {
        // Tone, lie and grain of variant 5 of 2026-12-22 (`boards/v4/proto/ply2.mjs`).
        for ([x, y], want) in [
            ([0.00, 100.00], [0.8105, -std::f32::consts::FRAC_PI_4, 0.6659]),
            ([-300.00, 150.00], [0.1158, 0.0000, 0.1163]),
            ([212.50, 131.25], [0.2856, 0.2065, 0.2416]),
            ([-120.50, 118.50], [0.0233, 0.0000, 0.0247]),
            ([330.00, 201.00], [0.0344, 0.0000, 0.0289]),
        ] {
            let p = ply(x, y);
            for (got, want) in [p.tone, p.lie, luma(x, y)].into_iter().zip(want) {
                assert!((got - want).abs() < 2e-3, "{x} {y}: {got}, not {want}");
            }
        }
    }

    #[test]
    fn the_even_map_gives_the_pictures_greys_back() {
        let [dark, light] = PlyMap::greys(0.006, 0.16);
        for l in [0.0f32, 0.06, 0.5, 0.75, 1.0] {
            let even = evened(&Img::from_fn(1, 1, 3, |_, _| [l, l, l, 1.0])).get(0, 0, 0);
            assert!((even - 0.5).abs() <= 0.5 * RELIEF + 1e-6);
            let shown = dark + (light - dark) * even;
            assert!((shown - (0.006 + 0.154 * l)).abs() < 1e-5, "{l}: {shown}");
        }
    }

    #[test]
    fn a_border_is_soft_and_its_fibres_turn_across_it() {
        // Down one column of the plate: no step of tone between two px is a hard edge, and the lie of
        // the fibres never jumps.
        for x in [-300.0f32, -120.0, 40.0, 260.0] {
            for k in 0..2000 {
                let [a, b] = [0.0, 0.1].map(|q| ply(x, 60.0 + 0.1 * k as f32 + q));
                assert!((a.tone - b.tone).abs() < 0.09, "{x} {k}: {} {}", a.tone, b.tone);
                assert!((a.lie - b.lie).abs() < 0.12, "{x} {k}: {} {}", a.lie, b.lie);
            }
        }
    }

    #[test]
    fn the_layout_has_the_views_size_and_keeps_its_greys() {
        let im = layout(&COCKPIT);
        assert_eq!((im.w, im.h, im.c), (1440, 560, 3));
        let n = (im.w * im.h) as f32;
        let mean = im.data.iter().step_by(3).sum::<f32>() / n;
        assert!((0.25..0.70).contains(&mean), "{mean}");
    }

    #[test]
    fn the_map_covers_the_envelope() {
        let m = PlyMap::at(&COCKPIT, Path::new("x"), String::new());
        let [x, y, w, h] = COCKPIT.anchor.envelope;
        assert_eq!(m.corner, [x, y]);
        assert!(m.tile >= w && m.tile >= h);
    }
}
