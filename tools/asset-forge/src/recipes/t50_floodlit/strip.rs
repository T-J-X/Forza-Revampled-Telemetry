//! The strip of navy suede under the rail. The car folds it at a double seam (photo 02): the face above the
//! seam looks up into the light, the face below it looks down and stays dark. It has a scene of its own,
//! four times as fine as it is shown, because its thread is thinner than two pixels. Its neighbours stand
//! in that scene for their shade, and in the housing's scene the plain [`super::plate`] strip keeps its
//! place for the same reason.
//!
//! The render gives the suede, the thread and their shades. The lights stay apart in it, so that how far
//! each one reaches round the fold is set afterwards, on photo 02 ([`mixed`]).
use super::plate;
use super::sculpt::{append, bounds, cast, ease, empty, flip, inner, lerp, net, P2};
use crate::hero::geom::Mesh;
use crate::hero::mat::Mat;
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::img::{self, Img};
use serde_json::json;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;

/// The strip's part of the plate: x, y, width, height (px round the dial's centre). Nothing else
/// reaches into it.
pub const FRAME: [f32; 4] = [-744.0, 268.0, 1488.0, 46.0];
/// The neighbours that shade it, by the start of their names.
const NEAR: [&str; 3] = ["rail", "nacelle", "plate"];

/// The fold: where it lies (y) and how high it stands over the dial's plane (px).
const FOLD: [f32; 2] = [291.0, 30.0];
/// The slope of the face above the fold and how fast it grows, per px away from the fold.
const ABOVE: [f32; 2] = [0.45, 0.012];
/// The same for the face below it. Together they turn by about 72 degrees.
const BELOW: [f32; 2] = [1.10, 0.010];
/// How far the strip's outer edges roll away (px).
const EDGE: f32 = 4.0;
/// The seam in the fold: how deep it is and how soon it comes up again (px).
const SEAM: [f32; 2] = [1.5, 1.1];
/// The two rows of stitches beside it: y, and the first and the last place for a stitch (x).
const ROWS: [[f32; 3]; 2] = [[284.4, 246.0, 726.0], [297.6, 254.0, 722.0]];
/// Half the width of the groove the thread draws into the suede.
const GROOVE: f32 = 2.2;
/// One needle hole every so many px, and how long a stitch between two holes is. On the photo a stitch
/// is 12.5 px long and there is one every 17 px.
const PITCH: f32 = 16.0;
/// See [`PITCH`].
const LENGTH: f32 = 12.0;
/// How far the right end of a stitch stands over its left one, per px (photo 08: 5 to 8 degrees, on both
/// sides of the car, because one machine sewed them).
const SLANT: f32 = 0.115;
/// The thread's two plies turn round each other once in so many px.
const LAY: f32 = 3.4;
/// How thick each ply is and how far it stands from the thread's middle, as shares of its radius.
const PLY: [f32; 2] = [0.56, 0.44];
/// How much lighter than rendered the thread of each row is shown. Above the seam the suede takes as
/// much light as the thread on it, below the seam next to none. On the car both rows stand out alike.
const DYE: [f32; 2] = [1.3, 1.15];
/// How much of the nap's relief stays ([`calm`]).
const NAP: f32 = 0.5;
/// How far along the strip the nap's light is averaged for that (px).
const ALONG: usize = 8;
/// How much purer than rendered the blue is: on photo 02 the suede shows no white sheen at all.
const RICH: f32 = 1.2;

/// The light falls from the column outwards: how much of it is left far out, where the fall starts and
/// how far it reaches (px).
const FALL: [f32; 3] = [0.7, 250.0, 230.0];
/// The bar stands over the strip and shades its upper edge: that edge's height (y), how much of the
/// light the bar takes there, and how far down its shade reaches (px).
const UNDER: [f32; 3] = [270.5, 0.62, 3.2];
/// The lights of [`super::film`] by where they stand: the windows, the doors, the sky with the key, and
/// the floor with the seat and the room. The first and the last light of each.
pub const GROUPS: [[usize; 2]; 4] = [[0, 2], [3, 4], [5, 6], [7, 8]];

/// How strongly a group shines on the strip, beside its light on the metal round it.
struct Share {
    above: f32,
    below: f32,
    /// Between these heights (y) its light above the fold goes over into the one below.
    turn: P2,
}

impl Share {
    const fn new(above: f32, below: f32, turn: P2) -> Self {
        Self { above, below, turn }
    }

    fn at(&self, y: f32) -> f32 {
        let [from, to] = self.turn;
        lerp(self.above, self.below, ease((y - from) / (to - from)))
    }
}

/// The share of each of the [`GROUPS`]. The windows light the face above the fold, the floor and the
/// room the one below it, and between the two rows of stitches the one fades into the other.
const SHARE: [Share; 4] = [
    Share::new(2.2, 0.0, [281.0, 292.0]),
    Share::new(0.9, 0.2, [285.0, 303.0]),
    Share::new(1.0, 1.0, [285.0, 303.0]),
    Share::new(2.2, 2.2, [285.0, 303.0]),
];

/// How the suede and its thread look.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// How softly the fold turns (px).
    pub soft: f32,
    /// How deep the thread draws the suede in along a row, and at its needle holes.
    pub drawn: [f32; 2],
    /// The thread's radius (px).
    pub thread: f32,
    /// One repeat of the nap (px).
    pub tile: f32,
    /// How much relief the nap has.
    pub grain: f32,
    /// The suede's roughness and its sheen.
    pub rough: f32,
    /// See `rough`.
    pub sheen: f32,
    /// The suede's colour.
    pub navy: [f32; 3],
}

/// The strip's own look.
pub const LOOK: Look = Look {
    soft: 5.0,
    drawn: [0.7, 0.7],
    thread: 0.74,
    tile: 300.0,
    grain: 1.0,
    rough: 0.92,
    sheen: 0.25,
    navy: [0.0145, 0.0455, 0.0965],
};

/// The film's light in its [`GROUPS`], one after the other, at each key.
pub fn passes(keys: &[Rig]) -> Vec<Rig> {
    let one = |rig: &Rig, k: usize| {
        let [first, last] = GROUPS[k];
        Rig {
            lights: rig.lights.get(first..=last).unwrap_or_default().to_vec(),
            // The room itself shines with the last group.
            hdri: if k + 1 == GROUPS.len() { rig.hdri } else { 0.0 },
            ..rig.clone()
        }
    };
    keys.iter()
        .flat_map(|rig| (0..GROUPS.len()).map(move |k| one(rig, k)))
        .collect()
}

/// The height (y) of a row in a picture of [`FRAME`] with `fine` px for each one on the screen.
fn height_of(row: usize, fine: usize) -> f32 {
    FRAME[1] + (row as f32 + 0.5) / fine as f32
}

/// The strip in all its light, from the pictures of [`passes`] at one key, each with `fine` px for one on
/// the screen.
pub fn mixed(groups: &[Img], fine: usize) -> Img {
    let Some(first) = groups.first() else {
        return Img::new(0, 0, 4);
    };
    Img::from_fn(first.w, first.h, 4, |x, y| {
        let height = height_of(y, fine);
        let light = |ch: usize| -> f32 {
            let lit = |(im, share): (&Img, &Share)| share.at(height) * img::srgb_decode(im.get(x, y, ch));
            groups.iter().zip(&SHARE).map(lit).sum()
        };
        let lit = [light(0), light(1), light(2)];
        let grey = 0.2126 * lit[0] + 0.7152 * lit[1] + 0.0722 * lit[2];
        let [r, g, b] = lit.map(|v| img::srgb_encode(lerp(grey, v, RICH)));
        [r, g, b, first.get(x, y, 3)]
    })
}

/// Takes part of the relief out of the nap ([`NAP`]): the texture's creases are wider than the fibres on
/// photo 02, which are finer than a pixel here. The rows of thread keep all of theirs.
pub fn calm(im: &mut Img, fine: usize) {
    let reach = ALONG * fine;
    let wide = 2 * reach + 1;
    // The running sum of a row: what stands between two of its places is their difference.
    let sums = |im: &Img, y: usize, ch: usize| -> Vec<f64> {
        let mut sum = 0.0;
        let next = |x: usize| {
            let v = im.get(x, y, ch);
            sum += f64::from(if ch < 3 { img::srgb_decode(v) } else { v });
            sum
        };
        std::iter::once(0.0).chain((0..im.w).map(next)).collect()
    };
    for y in 0..im.h {
        let height = height_of(y, fine);
        let off = ROWS.iter().map(|r| (height - r[0]).abs()).fold(f32::MAX, f32::min);
        let by = (1.0 - NAP) * ease((off - 2.6) / 1.6);
        if by <= 0.0 {
            continue;
        }
        let covered = sums(im, y, 3);
        for ch in 0..3 {
            let light = sums(im, y, ch);
            for (first, (l, a)) in light.windows(wide + 1).zip(covered.windows(wide + 1)).enumerate() {
                // Only where the suede fills the whole stretch: its ends keep their own shade.
                if a[wide] - a[0] > 0.999 * wide as f64 {
                    let x = first + reach;
                    let mean = ((l[wide] - l[0]) / wide as f64) as f32;
                    let kept = lerp(img::srgb_decode(im.get(x, y, ch)), mean, by);
                    im.set(x, y, ch, img::srgb_encode(kept));
                }
            }
        }
    }
}

/// Sets the light of each row's thread ([`DYE`]) in a picture of [`FRAME`] with `fine` px for each one on
/// the screen.
pub fn dye(im: &mut Img, fine: usize) {
    let fine = fine as f32;
    let [left, top, ..] = FRAME;
    for (hide, lean) in [(0, 1.0), (1, -1.0)] {
        let strip = Fold::new(&LOOK, hide, lean);
        for s in &strip.stitches {
            let by = DYE[usize::from(s.from[1] > FOLD[0])];
            // The left strip is mirrored, so its stitches run the other way over the picture.
            let ends = [s.from[0], s.from[0] + s.length].map(|x| (lean * x - left) * fine);
            let (first, last) = (ends[0].min(ends[1]) as usize, ends[0].max(ends[1]) as usize);
            for px in first..(last + 1).min(im.w) {
                let x = lean * (left + (px as f32 + 0.5) / fine);
                let u = ((x - s.from[0]) / s.length).clamp(0.0, 1.0);
                let [from, to] = strip.edges(s, u).map(|y| (y - top) * fine);
                for py in from as usize..(to as usize + 1).min(im.h) {
                    // The share of this px between the two edges.
                    let covered = (to.min(py as f32 + 1.0) - from.max(py as f32)).max(0.0);
                    for ch in 0..3 {
                        let light = img::srgb_decode(im.get(px, py, ch)) * lerp(1.0, by, covered);
                        im.set(px, py, ch, img::srgb_encode(light));
                    }
                }
            }
        }
    }
}

/// One stitch: where its left end is, how long it is and how much its right end stands higher.
struct Stitch {
    from: P2,
    length: f32,
    slant: f32,
}

impl Stitch {
    /// The place at `u` (0 to 1) along it.
    fn at(&self, u: f32) -> P2 {
        [
            self.from[0] + self.length * u,
            self.from[1] - self.slant * self.length * u,
        ]
    }
}

/// One side's strip: its form and the stitches in it.
struct Fold {
    look: Look,
    outline: Vec<P2>,
    stitches: Vec<Stitch>,
}

impl Fold {
    /// The right strip. `hide` tells the two strips' stitches apart, `lean` is 1, or -1 for a strip that
    /// is mirrored afterwards.
    fn new(look: &Look, hide: u8, lean: f32) -> Self {
        let mut stitches = Vec::new();
        for (row, [y, first, last]) in ROWS.into_iter().enumerate() {
            let places = ((last - LENGTH - first) / PITCH) as u8;
            stitches.extend((0..=places).map(|k| {
                let seed = f32::from(k) + 97.0 * (row as f32) + 331.0 * f32::from(hide);
                let luck = |salt: f32| plate::chance(seed + salt) - 0.5;
                let length = LENGTH * (1.0 + 0.16 * luck(0.0));
                let slant = lean * (SLANT + 0.07 * luck(41.0));
                let x = first + PITCH * f32::from(k) + luck(83.0);
                Stitch {
                    from: [x, y + 0.5 * slant * length + 0.7 * luck(127.0)],
                    length,
                    slant,
                }
            }));
        }
        Self {
            look: *look,
            outline: plate::strip_outline(1.0),
            stitches,
        }
    }

    /// The height of the suede under the thread, px over the dial's plane, `d` px in from its edge.
    fn drawn(&self, x: f32, y: f32, d: f32) -> f32 {
        let [fold, top] = FOLD;
        let up = fold - y;
        let above = top - ABOVE[0] * up - ABOVE[1] * up * up.abs();
        let below = top + BELOW[0] * up + BELOW[1] * up * up.abs();
        let soft = self.look.soft;
        let k = (0.5 + 0.5 * (below - above) / soft).clamp(0.0, 1.0);
        let turned = lerp(below, above, k) - soft * k * (1.0 - k);
        let rolled = (EDGE * EDGE - (EDGE - d).clamp(0.0, EDGE).powi(2)).sqrt() - EDGE;
        // Seam and rows run out before the strip's ends.
        let on = ease((x - 236.0) / 16.0).min(ease((734.0 - x) / 16.0));
        let [deep, wide] = SEAM;
        let groove = |row: &[f32; 3]| self.look.drawn[0] * (-((y - row[0]) / GROOVE).powi(2)).exp();
        let rows: f32 = ROWS.iter().map(groove).sum();
        turned + rolled - on * (deep * (-up.abs() / wide).exp() + rows)
    }

    /// The same with the needle's holes, and the short folds the thread pulls there.
    fn height(&self, x: f32, y: f32, d: f32) -> f32 {
        let deep = self.look.drawn[1];
        let pulled: f32 = self
            .stitches
            .iter()
            .flat_map(|s| [s.at(0.0), s.at(1.0)])
            .filter(|h| (x - h[0]).abs() < 5.0 && (y - h[1]).abs() < 18.0)
            .map(|h| {
                let (dx, dy) = (x - h[0], y - h[1]);
                let hole = (-(dx * dx + dy * dy) / 1.7).exp();
                let fold = 0.5 * (-((dx - 0.1 * dy) / 1.1).powi(2)).exp() * (-dy.abs() / 4.0).exp();
                deep * (hole + fold)
            })
            .sum();
        self.drawn(x, y, d) - pulled
    }

    fn suede(&self) -> Mesh {
        cast(
            bounds(&self.outline, 2.0),
            0.5,
            0.0,
            |x, y| inner(&self.outline, x, y),
            |x, y, d| self.height(x, y, d),
            |_| 0,
        )
    }

    /// Where the thread's middle lies (y and z), `u` along a stitch: it comes out of one hole, lies on
    /// the suede and goes down into the next.
    fn lies(&self, s: &Stitch, u: f32) -> P2 {
        let [x, y] = s.at(u);
        let high = |y: f32| self.drawn(x, y, inner(&self.outline, x, y));
        let slope = high(y + 0.5) - high(y - 0.5);
        let arch = (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt();
        let lift = (arch - 0.75) / slope.hypot(1.0);
        [y - slope * lift, high(y) + lift]
    }

    /// The thread's radius `u` along a stitch: its ends thin out where the holes grip them.
    fn radius(&self, u: f32) -> f32 {
        self.look.thread * lerp(0.65, 1.0, ease(4.0 * u.min(1.0 - u)))
    }

    /// The upper and the lower edge (y) of the thread `u` along a stitch, as the driver sees it.
    fn edges(&self, s: &Stitch, u: f32) -> P2 {
        let [y, _] = self.lies(s, u);
        let half = self.radius(u) * (PLY[0] + PLY[1] * (TAU * s.length * u / LAY).cos().abs());
        [y - half, y + half]
    }

    /// The thread, each stitch in one of three shades.
    fn thread(&self) -> Mesh {
        const PIECES: u8 = 30;
        const ROUND: u8 = 8;
        let mut all = empty();
        for (n, s) in self.stitches.iter().enumerate() {
            let shade = (3.0 * plate::chance(n as f32 + 211.0)) as u8;
            for ply in [0.0, PI] {
                let rows: Vec<Vec<[f32; 3]>> = (0..=PIECES)
                    .map(|i| {
                        let u = f32::from(i) / f32::from(PIECES);
                        let [y, z] = self.lies(s, u);
                        let r = self.radius(u);
                        let (sin, cos) = (ply + TAU * s.length * u / LAY).sin_cos();
                        let (cy, cz) = (y + PLY[1] * r * cos, z + PLY[1] * r * sin);
                        (0..=ROUND)
                            .map(|j| {
                                let (up, out) = (TAU * f32::from(j) / f32::from(ROUND) - FRAC_PI_2).sin_cos();
                                [s.at(u)[0], cy + PLY[0] * r * out, cz + PLY[0] * r * up]
                            })
                            .collect()
                    })
                    .collect();
                append(&mut all, net(&rows, false, |_| shade.min(2), |_| false));
            }
        }
        all
    }
}

fn suede(name: &str, nap: &Path, look: &Look) -> Mat {
    // The nap is a neutral texture whose mid grey is 0.214 linear.
    let tint = look.navy.map(|v| v / 0.214);
    Mat::new("leather", name)
        .color(look.navy)
        .rough(look.rough)
        .set("texture", nap.to_string_lossy().replace('\\', "/"))
        .set("tile_px", look.tile)
        .set("tint", json!(tint))
        .set("grain", look.grain)
        .set("sheen", look.sheen)
}

/// The car's light blue thread. No two stitches take the light alike, so it has three shades.
fn thread() -> Vec<Mat> {
    let shade = |name: &str, k: f32| {
        Mat::new("dielectric", name)
            .color([0.072, 0.152, 0.260].map(|v| v * k))
            .rough(0.55)
            .set("spec", 0.35)
    };
    vec![
        shade("strip_thread_a", 0.75),
        shade("strip_thread_b", 1.0),
        shade("strip_thread_c", 1.3),
    ]
}

/// Both strips and what stands round them. `looks` are the right one's and the left one's.
pub fn parts(nap: &Path, looks: [&Look; 2]) -> Vec<Part> {
    let mut parts = plate::pod();
    parts.extend(
        plate::wings(nap)
            .into_iter()
            .filter(|p| NEAR.iter().any(|n| p.name.starts_with(n))),
    );
    let (right, left) = (Fold::new(looks[0], 0, 1.0), Fold::new(looks[1], 1, -1.0));
    for (side, strip, look) in [("r", &right, looks[0]), ("l", &left, looks[1])] {
        let turn = |m: Mesh| if side == "l" { flip(m) } else { m };
        let mut skin = turn(strip.suede());
        // A pattern lies in its part's own px: the left strip shows another piece of the nap.
        let own = if side == "l" { 0.37 * look.tile } else { 0.0 };
        for v in &mut skin.verts {
            v[1] -= own;
        }
        let hide = suede(&format!("strip_{side}"), nap, look);
        parts.push(Part::mesh(
            &format!("strip_{side}"),
            [0.0, own],
            0.0,
            skin,
            vec![hide.clone(), hide.clone(), hide],
        ));
        parts.push(Part::mesh(
            &format!("strip_thread_{side}"),
            [0.0, 0.0],
            0.0,
            turn(strip.thread()),
            thread(),
        ));
    }
    parts
}

/// How much of its light the strip keeps `out` px beside the dial's centre, at the height `y`.
fn fall(out: f32, y: f32) -> f32 {
    let [left, start, reach] = FALL;
    let [edge, taken, down] = UNDER;
    let shaded = 1.0 - taken * (-(y - edge).max(0.0) / down).exp();
    shaded * lerp(left, 1.0, (-(out - start).max(0.0) / reach).exp())
}

/// Lays the strips' own picture into the housing's, whose dial stands at `centre`. Their light falls from
/// the column outwards, and the bar shades their upper edge.
pub fn lay(im: &mut Img, strips: &Img, centre: P2) {
    let (left, top) = ((centre[0] + FRAME[0]) as usize, (centre[1] + FRAME[1]) as usize);
    for y in 0..strips.h.min(im.h.saturating_sub(top)) {
        for x in 0..strips.w.min(im.w.saturating_sub(left)) {
            let kept = fall((x as f32 + 0.5 + FRAME[0]).abs(), height_of(y, 1));
            for ch in 0..3 {
                let light = img::srgb_decode(strips.get(x, y, ch)) * kept;
                im.set(left + x, top + y, ch, img::srgb_encode(light));
            }
            im.set(left + x, top + y, 3, strips.get(x, y, 3));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    fn verts(p: &Part) -> Vec<[f32; 3]> {
        match &p.shape {
            Shape::Mesh(m) => m.verts.iter().map(|v| [v[0] + p.at[0], v[1] + p.at[1], v[2]]).collect(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn only_the_strips_stand_in_their_frame() {
        let [x, y, w, h] = FRAME;
        for p in parts(Path::new("suede.png"), [&LOOK; 2]) {
            let own = p.name.starts_with("strip");
            for [px, py, _] in verts(&p) {
                if own {
                    assert!(px > x && px < x + w && py > y && py < y + h, "{} at {px} {py}", p.name);
                } else {
                    assert!(py < y, "{} reaches into the strip at {px} {py}", p.name);
                }
            }
        }
    }

    #[test]
    fn the_strip_folds_at_its_seam() {
        let strip = Fold::new(&LOOK, 0, 1.0);
        let slope = |y: f32| {
            let high = |y: f32| strip.drawn(500.0, y, inner(&strip.outline, 500.0, y));
            high(y + 0.5) - high(y - 0.5)
        };
        // Above the seam the suede looks up the screen, below it down: a face looks where it falls.
        assert!(
            slope(279.0) > 0.4 && slope(303.0) < -1.0,
            "{} {}",
            slope(279.0),
            slope(303.0)
        );
        let [up, down] = [279.0, 303.0].map(|y| slope(y).abs().atan().to_degrees());
        assert!((65.0..90.0).contains(&(up + down)), "{up} {down}");
    }

    #[test]
    fn the_thread_lies_on_the_suede_and_ends_in_it() {
        let strip = Fold::new(&LOOK, 0, 1.0);
        assert!(strip.stitches.len() > 50);
        for s in &strip.stitches {
            let edge = |u: f32| inner(&strip.outline, s.at(u)[0], s.at(u)[1]);
            assert!(edge(0.0) > 3.0 && edge(1.0) > 3.0);
            assert!(s.at(1.0)[1] < s.at(0.0)[1], "the right end is the higher one");
            let over = |u: f32| {
                let [y, z] = strip.lies(s, u);
                z - strip.height(s.at(u)[0], y, edge(u))
            };
            assert!(over(0.5) > 0.0, "its middle lies on the suede: {}", over(0.5));
            assert!(strip.lies(s, 0.0)[1] < strip.drawn(s.at(0.0)[0], s.at(0.0)[1], edge(0.0)) - 0.4);
        }
    }

    #[test]
    fn only_the_thread_is_dyed_and_all_of_it() {
        let fine = 4;
        let grey = img::srgb_encode(0.1);
        let [w, h] = [FRAME[2], FRAME[3]].map(|v| v as usize * fine);
        let mut im = Img::from_fn(w, h, 4, |_, _| [grey, grey, grey, 1.0]);
        dye(&mut im, fine);
        let light = |x: f32, y: f32| {
            let [px, py] = [x - FRAME[0], y - FRAME[1]].map(|v| (v * fine as f32) as usize);
            img::srgb_decode(im.get(px, py, 1)) / 0.1
        };
        for (hide, lean) in [(0, 1.0), (1, -1.0)] {
            let strip = Fold::new(&LOOK, hide, lean);
            for s in &strip.stitches {
                let by = DYE[usize::from(s.from[1] > FOLD[0])];
                let (x, [up, down]) = (lean * s.at(0.5)[0], strip.edges(s, 0.5));
                let middle = light(x, 0.5 * (up + down));
                assert!((middle - by).abs() < 0.01, "{middle} at {x}");
                assert!((light(x, up - 0.6) - 1.0).abs() < 0.01 && (light(x, down + 0.6) - 1.0).abs() < 0.01);
            }
        }
        // The thread's own mesh ends where the dye ends.
        let strip = Fold::new(&LOOK, 0, 1.0);
        let all = strip.thread();
        let first: Vec<_> = all.verts[..(2 * 31 * 9)]
            .iter()
            .filter(|v| (v[0] - strip.stitches[0].at(0.5)[0]).abs() < 0.3)
            .collect();
        let [up, down] = strip.edges(&strip.stitches[0], 0.5);
        let top = first.iter().map(|v| v[1]).fold(f32::MAX, f32::min);
        let foot = first.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        assert!(
            (top - up).abs() < 0.15 && (foot - down).abs() < 0.15,
            "{top} {up} {foot} {down}"
        );
    }

    #[test]
    fn the_groups_hold_every_light_of_the_film_once() {
        let film = crate::recipes::t50_floodlit::film();
        let all = passes(std::slice::from_ref(&film));
        assert_eq!(all.len(), GROUPS.len());
        let names = |r: &Rig| r.lights.iter().map(|l| l.name).collect::<Vec<_>>();
        assert_eq!(all.iter().flat_map(names).collect::<Vec<_>>(), names(&film));
        assert!((all.iter().map(|r| r.hdri).sum::<f32>() - film.hdri).abs() < 1e-6);
    }

    #[test]
    fn both_strips_are_sewn_the_same_way_round() {
        let all = parts(Path::new("suede.png"), [&LOOK; 2]);
        for side in ["strip_thread_r", "strip_thread_l"] {
            let thread = all.iter().find(|p| p.name == side).map(verts).unwrap_or_default();
            // The first stitch's first ply: its right end stands higher on the screen (a smaller y).
            let ply = &thread[..(31 * 9)];
            let end = |right: bool| {
                let key = |v: &&[f32; 3]| if right { v[0] } else { -v[0] };
                ply.iter()
                    .max_by(|a, b| key(a).total_cmp(&key(b)))
                    .map_or(0.0, |v| v[1])
            };
            assert!(end(true) < end(false), "{side}: {} {}", end(true), end(false));
        }
    }

    #[test]
    fn the_light_falls_from_the_column_outwards_and_the_bar_shades_the_edge() {
        let along = |out: f32| fall(out, 300.0);
        assert!((along(230.0) - 1.0).abs() < 1e-3);
        assert!(along(730.0) < 0.75 && along(730.0) > FALL[0]);
        assert!((25..73).all(|k| along(10.0 * k as f32) >= along(10.0 * k as f32 + 10.0)));
        assert!(fall(230.0, 270.5) < 0.4 && fall(230.0, 279.0) > 0.9);
    }

    #[test]
    fn the_face_above_the_fold_takes_five_times_the_light() {
        // The groups as rendered, above the fold and below it: at rest, and where the light swings
        // farthest under the strip.
        for (above, below) in [
            ([0.0140, 0.0204, 0.0014, 0.0011], [0.0, 0.0068, 0.0004, 0.0024]),
            ([0.0154, 0.0215, 0.0017, 0.0014], [0.0009, 0.0128, 0.0012, 0.0018]),
        ] {
            let light = |y: f32, groups: [f32; 4]| -> f32 { SHARE.iter().zip(groups).map(|(s, l)| s.at(y) * l).sum() };
            let (up, down) = (light(278.0, above), light(304.0, below));
            assert!(up > 5.5 * down, "{up} {down}");
            assert!(down * fall(290.0, 304.0) < 0.009 && down * fall(690.0, 304.0) > 0.0045);
        }
    }

    #[test]
    fn the_nap_is_calmed_beside_the_thread_and_nowhere_else() {
        let fine = 2;
        let [w, h] = [300, FRAME[3] as usize * fine];
        // Stripes of light and dark across the strip, which ends at both sides of the picture.
        let light = |x: usize| if x % 6 < 3 { 0.06 } else { 0.04 };
        let mut im = Img::from_fn(w, h, 4, |x, _| {
            let v = img::srgb_encode(light(x));
            [v, v, v, if (20..280).contains(&x) { 1.0 } else { 0.0 }]
        });
        calm(&mut im, fine);
        let step = |x: usize, y: f32| {
            let row = ((y - FRAME[1]) * fine as f32) as usize;
            img::srgb_decode(im.get(x, row, 0)) - img::srgb_decode(im.get(x + 3, row, 0))
        };
        assert!((step(150, 276.0) - 0.02 * NAP).abs() < 1e-3, "{}", step(150, 276.0));
        assert!((step(150, ROWS[0][0]) - 0.02).abs() < 1e-4 && (step(150, ROWS[1][0]) - 0.02).abs() < 1e-4);
        assert!((step(24, 276.0) - 0.02).abs() < 1e-4, "the end keeps its own light");
    }
}
