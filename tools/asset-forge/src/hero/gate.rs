//! The plate gate: reads a runtime plate or sprite the way Tools · Asset check reads line A10,
//! and refuses the ones that would come back. [`crate::hero::ship`] runs it on every export, and
//! `asset-forge gate <png>...` runs it on files that already exist.
//!
//! Every light key is read on its own (a glint that moves between the keys hides from a minimum
//! taken over all of them), in linear light, over the pixels with alpha of a half or more. The caps
//! are held against what the OLED shows, the colour times its alpha: a soft edge is dimmer on the
//! panel than its colour alone.
//!
//! The limits and the shares were set on the files Asset check has judged (2026-12-22): they
//! refuse the BugattiTourbillon chaton, AmgMbuxClassic v2, RattrapanteSector v1.4, RetroCyber v2,
//! NeuralCyberSynapse r2, the Bosch housing v3 and PaganiHorologerie v6.1, and they accept the
//! versions that passed. An "ok" here is not Asset check's PASS: the material, the shape and the
//! real photo (A2, A4, A11) still need eyes.
use crate::error::{ForgeError, Result};
use crate::img::{self, Img};
use std::path::{Path, PathBuf};

/// The brightest a static pixel may be (linear luminance), and the highest 95th percentile.
const STATIC_MAX: f32 = 0.35;
const STATIC_P95: f32 = 0.20;
/// The brightest static print may be: numerals and marks measured off the real car.
const PRINT_MAX: f32 = 0.75;
/// A highlight is piled up when more than this share of the part sits within 5 % of its brightest
/// pixel: a knee that is too low, so the crest reads as pewter. Refused plates 4.8 to 9.1 %,
/// passed ones up to 3.1 %.
const PILE_SHARE: f32 = 0.04;
const PILE_BAND: f32 = 0.95;
/// A lit area is an even card when more than this share of the part is brighter than
/// [`FLAT_LUMA`], its 5x5 neighbours all lie within [`FLAT_SPREAD`] of each other, and so does
/// more than [`FLAT_MOST`] of the smooth area it belongs to. Refused plates 0.3 to 5.2 %, passed
/// ones up to 0.12 %.
const FLAT_SHARE: f32 = 0.0025;
const FLAT_LUMA: f32 = 0.10;
const FLAT_SPREAD: f32 = 0.08;
/// Light that runs slowly over a turned disc is even over 5 px too, but only 7 to 22 % of the disc
/// share one tone (PaganiHorologerie v7.10). On the refused plates it is 34 to 96 % of an area (one
/// has 19 %). The limit is a disc whose light runs about 1.5 to 1.
const FLAT_MOST: f32 = 0.3;
/// A smooth area ends at an edge, a step of more than [`FLAT_SPREAD`] to the next pixel, and where
/// it gets darker than this.
const FLAT_DARK: f32 = 0.02;
/// Both shares need this many pixels before they count, and so does a smooth area: on a 20 px
/// sprite 5 % is a handful.
const SHARE_PX: usize = 100;
/// A smooth area is stored as contour rings when its 20 px blocks span one to four 8-bit steps
/// with few changes from pixel to pixel. Refused plates 64 to 72 % of the blocks, passed 36 %.
const BAND_SHARE: f32 = 0.45;
const BAND_BLOCKS: usize = 40;
const BLOCK: usize = 20;
/// The film bar (`D:\\FH6\\orchestrators\\reviewers\\film-bar`): what is brighter than this counts as lit.
const LIT: f32 = 0.002;
/// A body is even when its light does not travel. The plate is read in cells of this many px; cells
/// whose medians differ by at most [`FACE_JOIN`] belong to one face, and a face at least [`FACE_LONG`]
/// cells long whose brightest cells are under [`FACE_TRAVEL`] times its darkest is even. The film has
/// 2 % of its lit part in such faces, T50Floodlit 2 %, KoenigseggGyro and CarplayIsland none (all four
/// passed beside the film); FaradayMandala's pods and bars 22 % (refused: "they read as drawn").
const CELL: usize = 8;
const FACE_JOIN: f32 = 1.12;
const FACE_LONG: usize = 20;
const FACE_TRAVEL: f32 = 1.2;
const FACE_SHARE: f32 = 0.08;
/// Inside a cell of a face the light is as good as even; print, edges and teeth are not.
const FACE_GRAIN: f32 = 1.6;
/// Faces darker than this share of the plate's lit median are floors and gaps, and what is darker than
/// [`FACE_LEAST`] is black to the eye: both may be even.
const FACE_DARK: f32 = 0.6;
const FACE_LEAST: f32 = 0.008;
/// The rim test: this many sectors of a lip, and the ratio the brightest and the darkest should reach.
const SECTORS: usize = 36;
const RIM_LEAST: f32 = 4.0;
/// A channel this high (sRGB) is clipped.
const CLIP: f32 = 0.98;
/// A moving part may clip this much of itself before the report says so.
const LIVE_CLIP: f32 = 0.10;

/// The brightness limits a plate is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Level {
    /// A part that stays put on the OLED: every pixel at or under 0.35, 95 % of them under 0.20.
    #[default]
    Normal,
    /// Static print measured off the real car (numerals, marks), at or under 0.75. Only with Lead ·
    /// Design's yes in the dash's `FINDINGS.md`, and never for metal: the brighter terms for metal
    /// made plates light grey, and ended on 2026-12-22 (TJX on the live Bugatti).
    Print,
    /// A part that moves (needle, hand, lit lamp), so it cannot burn in. Measured, not capped.
    Live,
}

impl Level {
    /// Parses the name typed after `--level`.
    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "normal" => Ok(Self::Normal),
            "print" => Ok(Self::Print),
            "recreation" => Err(ForgeError::Usage(
                "--level recreation ended on 2026-12-22: metal, glass and leather are held to normal on every dash, and only print may go up to 0.75 (--level print)".into(),
            )),
            "live" => Ok(Self::Live),
            other => Err(ForgeError::Usage(format!(
                "--level must be normal, print or live, not {other}"
            ))),
        }
    }

    /// Its name on the command line and in the ledger.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Print => "print",
            Self::Live => "live",
        }
    }

    /// The brightest a pixel may be, or `None` for a part that moves.
    #[must_use]
    pub fn max(self) -> Option<f32> {
        match self {
            Self::Normal => Some(STATIC_MAX),
            Self::Print => Some(PRINT_MAX),
            Self::Live => None,
        }
    }
}

/// What one light key of a plate measures. Luminances are linear, shares are 0..1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    /// The limits it was held to.
    pub level: Level,
    /// Width and height.
    pub size: (usize, usize),
    /// Pixels with alpha of a half or more.
    pub covered: usize,
    /// Median luminance of those, as shown over black.
    pub median: f32,
    /// Their 95th percentile, as shown.
    pub p95: f32,
    /// The brightest pixel, as shown.
    pub max: f32,
    /// Pixels brighter than the level allows.
    pub over: usize,
    /// Share within 5 % of the brightest covered pixel.
    pub pile: f32,
    /// Share in a lit area of one even value.
    pub flat: f32,
    /// Share with a clipped channel.
    pub clipped: f32,
    /// Whole 20 px blocks that are covered and not black.
    pub blocks: usize,
    /// Those stored as contour rings.
    pub banded: usize,
    /// Those of one even tone above black.
    pub even: usize,
    /// Median of the lit part. The film has .034, at 1.5 stops more light than the normal caps allow.
    pub lit: f32,
    /// Share of the lit part brighter than .20. The film has 7 %.
    pub bright: f32,
    /// Share of the lit part in long faces whose light does not travel.
    pub still: f32,
}

impl Report {
    /// Stops of light the part can still take before 95 % of it reaches 0.19.
    #[must_use]
    pub fn room(&self) -> f32 {
        (0.95 * STATIC_P95 / self.p95.max(1e-4)).log2()
    }

    /// Why Asset check would send the plate back; empty when it would not.
    #[must_use]
    pub fn faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.covered == 0 {
            out.push("blank: no pixel has alpha of a half or more".to_owned());
            return out;
        }
        if self.max < 0.01 {
            out.push("black: no light reached the part".to_owned());
            return out;
        }
        let Some(cap) = self.level.max() else {
            return out;
        };
        if self.over > 0 {
            out.push(format!(
                "{} px above {cap} (max {:.3}): roll them off with img::cap_highlights",
                self.over, self.max
            ));
        }
        if self.level == Level::Normal && self.p95 > STATIC_P95 {
            out.push(format!(
                "95th percentile {:.3} above {STATIC_P95}: too much of the part is bright, so darken the metal or the key",
                self.p95
            ));
        }
        // Print is one even tone by nature; metal, glass and leather never are.
        let print = self.level == Level::Print;
        if !print && self.counts(self.pile) && self.pile > PILE_SHARE {
            out.push(format!(
                "{:.1} % of the part is piled up under its brightest value {:.3}: the knee is too low, so the crest is a flat band (knee 0.20, cap 0.34)",
                self.pile * 100.0,
                self.max
            ));
        }
        if !print && self.counts(self.flat) && self.flat > FLAT_SHARE {
            out.push(format!(
                "{:.2} % of the part is one even lit tone: it reads as grey card, so give it a graded or strip light (grain does not mend it)",
                self.flat * 100.0
            ));
        }
        if !print && self.still > FACE_SHARE {
            out.push(format!(
                "{:.0} % of the lit part is long faces of one even tone (under {FACE_TRAVEL} to 1 from end to end): light has to travel over metal, so crown the face or light it with Rig::film",
                self.still * 100.0
            ));
        }
        if self.banded >= BAND_BLOCKS && self.banded as f32 > BAND_SHARE * self.blocks as f32 {
            out.push(format!(
                "{} of {} blocks store as contour rings: img::dither_8bit before the 8-bit file",
                self.banded, self.blocks
            ));
        }
        out
    }

    /// What is worth a look, though nothing is refused for it.
    #[must_use]
    pub fn notes(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.level == Level::Live && self.clipped > LIVE_CLIP {
            out.push(format!(
                "{:.0} % of the part is clipped, so it carries no shading there",
                self.clipped * 100.0
            ));
        }
        if self.even * 4 > self.blocks && self.even >= BAND_BLOCKS {
            out.push(format!(
                "{} of {} blocks are one even tone: make sure no face reads as grey card",
                self.even, self.blocks
            ));
        }
        out
    }

    /// Whether a share of the covered pixels is more than a handful of them.
    fn counts(&self, share: f32) -> bool {
        share * self.covered as f32 >= SHARE_PX as f32
    }
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}x{}, {}: median {:.3}, p95 {:.3}, max {:.3}, at the top {:.1} %, even {:.2} %, rings {}/{}; lit part: median {:.3}, over .20 {:.1} %, even faces {:.0} %",
            self.size.0,
            self.size.1,
            self.level.name(),
            self.median,
            self.p95,
            self.max,
            self.pile * 100.0,
            self.flat * 100.0,
            self.banded,
            self.blocks,
            self.lit,
            self.bright * 100.0,
            self.still * 100.0
        )
    }
}

/// How many times brighter the brightest 10 degrees of a round lip are than its darkest: each sector's
/// 95th percentile between the radii `r`, round `at`, in px of `key`. The film's main rim has 13, and 6
/// once its brightest line is under the cap of 0.35; under 4 a rim reads as a drawn line. `None` when the ring is too small or not wholly in the picture.
#[must_use]
pub fn rim(key: &Img, at: [f32; 2], r: [f32; 2]) -> Option<f32> {
    let mut parts: Vec<Vec<f32>> = vec![Vec::new(); SECTORS];
    let (x0, y0) = (at[0] - r[1], at[1] - r[1]);
    let (x1, y1) = (at[0] + r[1], at[1] + r[1]);
    if r[0] < 1.0 || r[1] <= r[0] || x0 < 0.0 || y0 < 0.0 || x1 >= key.w as f32 || y1 >= key.h as f32 {
        return None;
    }
    for y in y0 as usize..=y1 as usize {
        for x in x0 as usize..=x1 as usize {
            let (dx, dy) = (x as f32 + 0.5 - at[0], y as f32 + 0.5 - at[1]);
            if (r[0]..=r[1]).contains(&dx.hypot(dy)) {
                let turn = dy.atan2(dx) / std::f32::consts::TAU + 0.5;
                parts[((turn * SECTORS as f32) as usize).min(SECTORS - 1)].push(shown(key, x, y));
            }
        }
    }
    let mut most = 0.0_f32;
    let mut least = f32::INFINITY;
    for p in &mut parts {
        if p.len() < 4 {
            return None;
        }
        p.sort_by(f32::total_cmp);
        let q = quantile(p, 0.95);
        most = most.max(q);
        least = least.min(q);
    }
    Some(most / least.max(1e-4))
}

/// What a pixel shows over black: its luminance times its alpha.
fn shown(key: &Img, x: usize, y: usize) -> f32 {
    let at = |c: usize| key.get(x, y, c);
    match key.c {
        1 => img::srgb_decode(at(0)),
        2 => img::srgb_decode(at(0)) * at(1),
        3 => img::luma(at(0), at(1), at(2)),
        _ => img::luma(at(0), at(1), at(2)) * at(3),
    }
}

/// The line about one rim, for the log.
#[must_use]
pub fn rim_line(name: &str, times: f32) -> String {
    let hint = if times < RIM_LEAST {
        ": a real edge has at least 4, so give it a lip and Rig::film"
    } else {
        ""
    };
    format!("rim {name}: brightest 10 degrees {times:.1} times the darkest (the film under our cap: 6){hint}")
}

/// Measures one light key: a straight-alpha, sRGB-encoded image as [`img::load`] returns it.
#[must_use]
pub fn check(key: &Img, level: Level) -> Report {
    let (w, h) = (key.w, key.h);
    let ch = |i: usize, c: usize| key.data[i * key.c + c.min(key.c.saturating_sub(1))];
    // One- and two-channel images are grey, and grey plus alpha.
    let colour = if key.c >= 3 { 3 } else { 1 };
    let alpha = |i: usize| match key.c {
        2 => ch(i, 1),
        4 => ch(i, 3),
        _ => 1.0,
    };
    let luma: Vec<f32> = (0..w * h)
        .map(|i| {
            if colour == 3 {
                img::luma(ch(i, 0), ch(i, 1), ch(i, 2))
            } else {
                img::srgb_decode(ch(i, 0))
            }
        })
        .collect();
    // What the panel shows of each pixel over black.
    let shown: Vec<f32> = luma.iter().enumerate().map(|(i, l)| l * alpha(i)).collect();
    let covered: Vec<bool> = (0..w * h).map(|i| alpha(i) >= 0.5).collect();

    let sorted = |of: &[f32]| {
        let mut v: Vec<f32> = of.iter().zip(&covered).filter(|(_, c)| **c).map(|(l, _)| *l).collect();
        v.sort_by(f32::total_cmp);
        v
    };
    let (lit, on_screen) = (sorted(&luma), sorted(&shown));
    let n = lit.len();
    let top = lit.last().copied().unwrap_or(0.0);
    let share = |count: usize| count as f32 / n.max(1) as f32;
    let cap = level.max().unwrap_or(f32::INFINITY);
    let clipped = (0..w * h)
        .filter(|&i| covered[i] && (0..colour).any(|c| ch(i, c) >= CLIP))
        .count();
    let (blocks, banded, even) = read_blocks(key, &covered, colour);
    let mut glowing: Vec<f32> = shown.iter().copied().filter(|l| *l > LIT).collect();
    glowing.sort_by(f32::total_cmp);
    let glow = quantile(&glowing, 0.5);
    let bright = glowing.len() - glowing.partition_point(|l| *l <= STATIC_P95);
    Report {
        level,
        size: (w, h),
        covered: n,
        median: quantile(&on_screen, 0.5),
        p95: quantile(&on_screen, 0.95),
        max: shown.iter().copied().fold(0.0, f32::max),
        over: shown.iter().filter(|l| **l > cap).count(),
        pile: share(n - lit.partition_point(|l| *l < PILE_BAND * top)),
        flat: share(even_lit(&luma, &covered, w, h)),
        clipped: share(clipped),
        blocks,
        banded,
        even,
        lit: glow,
        bright: bright as f32 / glowing.len().max(1) as f32,
        still: still_faces(&shown, w, h, glow),
    }
}

/// Share of the lit cells that lie in long faces of one even tone.
fn still_faces(shown: &[f32], w: usize, h: usize, lit: f32) -> f32 {
    let (nx, ny) = (w / CELL, h / CELL);
    let dark = (0.5 * lit).max(FACE_LEAST);
    let mut tone = vec![0.0_f32; nx * ny];
    let mut smooth = vec![false; nx * ny];
    let mut px = Vec::with_capacity(CELL * CELL);
    for (i, (tone, smooth)) in tone.iter_mut().zip(&mut smooth).enumerate() {
        let (x0, y0) = (i % nx * CELL, i / nx * CELL);
        px.clear();
        for y in y0..y0 + CELL {
            px.extend_from_slice(&shown[y * w + x0..y * w + x0 + CELL]);
        }
        px.sort_by(f32::total_cmp);
        *tone = quantile(&px, 0.5);
        *smooth = *tone > dark && quantile(&px, 0.9) < FACE_GRAIN * quantile(&px, 0.1);
    }
    let cells = tone.iter().filter(|t| **t > dark).count();
    let mut still = 0;
    for start in 0..nx * ny {
        if !smooth[start] {
            continue;
        }
        // The face `start` belongs to: `smooth` is cleared on the way, so no cell counts twice.
        smooth[start] = false;
        let mut face = vec![start];
        let mut at = 0;
        while let Some(&i) = face.get(at) {
            at += 1;
            let beside = [
                (i % nx > 0).then(|| i - 1),
                (i % nx + 1 < nx).then_some(i + 1),
                i.checked_sub(nx),
                (i + nx < nx * ny).then_some(i + nx),
            ];
            for j in beside.into_iter().flatten() {
                if smooth[j] && tone[i].max(tone[j]) <= FACE_JOIN * tone[i].min(tone[j]) {
                    smooth[j] = false;
                    face.push(j);
                }
            }
        }
        let span = |of: fn(usize, usize) -> usize| {
            let (lo, hi) = face
                .iter()
                .map(|&i| of(i, nx))
                .fold((usize::MAX, 0), |(lo, hi), v| (lo.min(v), hi.max(v)));
            hi - lo + 1
        };
        if span(|i, nx| i % nx).max(span(|i, nx| i / nx)) < FACE_LONG {
            continue;
        }
        let mut tones: Vec<f32> = face.iter().map(|&i| tone[i]).collect();
        tones.sort_by(f32::total_cmp);
        let even = quantile(&tones, 0.95) < FACE_TRAVEL * quantile(&tones, 0.05);
        if even && quantile(&tones, 0.5) > FACE_DARK * lit {
            still += face.len();
        }
    }
    still as f32 / cells.max(1) as f32
}

/// The `q` quantile of a sorted list (0 when empty).
fn quantile(sorted: &[f32], q: f32) -> f32 {
    let last = sorted.len().saturating_sub(1);
    sorted.get((last as f32 * q).round() as usize).copied().unwrap_or(0.0)
}

/// Counts the lit pixels that belong to a card: their own neighbourhood holds one even value
/// ([`even_places`]), and so does most of the smooth area round them. Metal, glass and grain always
/// change over 5 px, and light that turns with a face changes from one side of it to the other; a
/// mirror that sees one even softbox does neither.
fn even_lit(luma: &[f32], covered: &[bool], w: usize, h: usize) -> usize {
    let even = even_places(luma, covered, w, h);
    let mut seen = vec![false; w * h];
    let mut count = 0;
    for start in 0..w * h {
        if !even[start] || seen[start] {
            continue;
        }
        let area = smooth_area(start, luma, covered, w, &mut seen);
        let mut tones: Vec<f32> = area.iter().map(|&i| luma[i]).collect();
        tones.sort_by(f32::total_cmp);
        if tones.len() >= SHARE_PX && most_alike(&tones) as f32 > FLAT_MOST * tones.len() as f32 {
            count += area.iter().filter(|&&i| even[i]).count();
        }
    }
    count
}

/// Marks the lit pixels whose 5x5 neighbourhood is covered and holds one even value.
fn even_places(luma: &[f32], covered: &[bool], w: usize, h: usize) -> Vec<bool> {
    const R: usize = 2;
    let mut even = vec![false; w * h];
    if w <= 2 * R || h <= 2 * R {
        return even;
    }
    for y in R..h - R {
        for x in R..w - R {
            if !covered[y * w + x] || luma[y * w + x] < FLAT_LUMA {
                continue;
            }
            let (mut lo, mut hi, mut whole) = (f32::INFINITY, 0.0_f32, true);
            for yy in y - R..=y + R {
                let row = yy * w + x - R..yy * w + x + R + 1;
                whole &= covered[row.clone()].iter().all(|c| *c);
                for l in &luma[row] {
                    lo = lo.min(*l);
                    hi = hi.max(*l);
                }
            }
            even[y * w + x] = whole && hi - lo <= FLAT_SPREAD * lo;
        }
    }
    even
}

/// The covered pixels that can be reached from `start` without crossing an edge; each is marked as
/// `seen`.
fn smooth_area(start: usize, luma: &[f32], covered: &[bool], w: usize, seen: &mut [bool]) -> Vec<usize> {
    seen[start] = true;
    let mut area = vec![start];
    let mut at = 0;
    while let Some(&i) = area.get(at) {
        at += 1;
        let beside = [
            (i % w > 0).then(|| i - 1),
            (i % w + 1 < w).then_some(i + 1),
            i.checked_sub(w),
            Some(i + w),
        ];
        for j in beside.into_iter().flatten() {
            if j >= luma.len() || seen[j] || !covered[j] || luma[j] < FLAT_DARK {
                continue;
            }
            if (luma[i] - luma[j]).abs() <= FLAT_SPREAD * luma[i].min(luma[j]) {
                seen[j] = true;
                area.push(j);
            }
        }
    }
    area
}

/// The most values of a sorted list that lie within [`FLAT_SPREAD`] of each other.
fn most_alike(sorted: &[f32]) -> usize {
    let mut from = 0;
    let mut most = 0;
    for (to, high) in sorted.iter().enumerate() {
        while high - sorted[from] > FLAT_SPREAD * sorted[from] {
            from += 1;
        }
        most = most.max(to + 1 - from);
    }
    most
}

/// Reads the image as the 8-bit file stores it, in whole 20 px blocks that are covered: how many
/// are not black, how many of those hold contour rings, and how many are one even tone.
fn read_blocks(key: &Img, covered: &[bool], colour: usize) -> (usize, usize, usize) {
    /// The 8-bit level under which a block is black to the eye.
    const BLACK: i32 = 6;
    /// The 8-bit level from which an even tone shows as a card on the OLED.
    const CARD: i32 = 24;
    /// The most steps a smooth block spans, and the share of neighbours that differ in dither.
    const STEPS: i32 = 4;
    const DITHERED: f32 = 0.20;
    let (w, h) = (key.w, key.h);
    let level = |x: usize, y: usize, c: usize| (key.data[(y * w + x) * key.c + c] * 255.0).round() as i32;
    let (mut total, mut banded, mut even) = (0, 0, 0);
    for by in 0..h / BLOCK {
        for bx in 0..w / BLOCK {
            let (x0, y0) = (bx * BLOCK, by * BLOCK);
            if !(y0..y0 + BLOCK).all(|y| covered[y * w + x0..y * w + x0 + BLOCK].iter().all(|c| *c)) {
                continue;
            }
            // The span of the widest channel, and the brightest channel's level.
            let (mut span, mut bright) = (0, 0);
            for c in 0..colour {
                let (mut lo, mut hi) = (i32::MAX, 0);
                for y in y0..y0 + BLOCK {
                    for x in x0..x0 + BLOCK {
                        let v = level(x, y, c);
                        lo = lo.min(v);
                        hi = hi.max(v);
                    }
                }
                span = span.max(hi - lo);
                bright = bright.max(hi);
            }
            if bright < BLACK {
                continue;
            }
            total += 1;
            if span == 0 {
                even += usize::from(bright >= CARD);
                continue;
            }
            if span > STEPS {
                continue;
            }
            let differ =
                |a: (usize, usize), b: (usize, usize)| (0..colour).any(|c| level(a.0, a.1, c) != level(b.0, b.1, c));
            let mut changes = 0;
            for y in y0..y0 + BLOCK {
                for x in x0..x0 + BLOCK {
                    changes += usize::from(x + 1 < x0 + BLOCK && differ((x, y), (x + 1, y)));
                    changes += usize::from(y + 1 < y0 + BLOCK && differ((x, y), (x, y + 1)));
                }
            }
            let pairs = 2 * BLOCK * (BLOCK - 1);
            banded += usize::from((changes as f32) < DITHERED * pairs as f32);
        }
    }
    (total, banded, even)
}

/// `asset-forge gate <png or folder>... [--level normal|print|live] [--rim cx,cy,inner,outer]...`:
/// measures each file, and each round rim named in px of the file, and fails when Asset check would
/// send one back.
pub fn cli(args: &[String]) -> Result<()> {
    let mut level = Level::Normal;
    let mut rims: Vec<[f32; 4]> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--level" => level = Level::parse(it.next().map_or("", String::as_str))?,
            "--rim" => {
                let text = it.next().map_or("", String::as_str);
                let v: Vec<f32> = text.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                let ring = <[f32; 4]>::try_from(v)
                    .map_err(|_| ForgeError::Usage(format!("--rim wants cx,cy,inner,outer in px, not {text}")))?;
                rims.push(ring);
            }
            flag if flag.starts_with("--") => return Err(ForgeError::Usage(format!("unknown gate flag {flag}"))),
            path => files.extend(pngs(Path::new(path))?),
        }
    }
    if files.is_empty() {
        return Err(ForgeError::Usage(
            "asset-forge gate <png or folder>... [--level normal|print|live] [--rim cx,cy,inner,outer]... (live for parts that move; print for static numerals and marks, only with Lead · Design's yes in FINDINGS.md)".into(),
        ));
    }
    let mut refused = 0;
    for f in &files {
        let key = img::load(f)?;
        let report = check(&key, level);
        let faults = report.faults();
        refused += usize::from(!faults.is_empty());
        println!(
            "{} {}  {report}",
            if faults.is_empty() { "ok" } else { "NO" },
            f.display()
        );
        for line in faults {
            println!("     no: {line}");
        }
        for line in report.notes() {
            println!("     look: {line}");
        }
        for [x, y, from, to] in &rims {
            let name = format!("at {x},{y}");
            match rim(&key, [*x, *y], [*from, *to]) {
                Some(times) => println!("     {}", rim_line(&name, times)),
                None => println!("     rim {name}: too small, or not wholly in the picture"),
            }
        }
    }
    if refused > 0 {
        return Err(crate::error::tool_err(
            "gate",
            format!("{refused} of {} files would come back from Asset check", files.len()),
        ));
    }
    println!(
        "gate: {} files are inside the {} limits. Asset check still judges material, shape and photo.",
        files.len(),
        level.name()
    );
    Ok(())
}

/// `path` itself, or every PNG in the folder `path`, sorted.
fn pngs(path: &Path) -> Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(path).map_err(|e| crate::error::io_err(path, e))? {
        let p = entry.map_err(|e| crate::error::io_err(path, e))?.path();
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
            out.push(p);
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A turned bar lit from above, 400x100: a dark body, and a crest whose linear luminance falls
    /// off from `peak` as a bell of width `sigma` px, with a little grain. The light dies away to a half
    /// along the bar, as it does on a real one.
    fn bar(peak: f32, sigma: f32) -> Img {
        Img::from_fn(400, 100, 4, |x, y| {
            let d = (y as f32 - 50.0) / sigma;
            let grain = 1.0 + 0.12 * (img::hash_unit(x as u32, y as u32, 0, 3) - 0.5);
            let along = 1.0 - 0.5 * x as f32 / 400.0;
            let v = img::srgb_encode((0.01 + peak * (-0.5 * d * d).exp()) * grain * along);
            [v, v, v, 1.0]
        })
    }

    fn faults(img: &Img, level: Level) -> Vec<String> {
        check(img, level).faults()
    }

    #[test]
    fn a_graded_crest_under_the_cap_is_accepted() {
        let r = check(&bar(0.30, 2.0), Level::Normal);
        assert_eq!(r.faults(), Vec::<String>::new(), "{r}");
        assert!(r.max < 0.35 && r.p95 < 0.20 && r.median < 0.02, "{r}");
        assert_eq!(r.covered, 40_000);
    }

    #[test]
    fn a_clipped_glint_is_refused_and_the_roll_off_repairs_it() {
        let mut im = bar(1.0, 3.0);
        assert!(faults(&im, Level::Normal)[0].contains("above 0.35"));
        img::cap_highlights(&mut im, 0.20, 0.34);
        let r = check(&im, Level::Normal);
        assert!(!r.faults().iter().any(|f| f.contains("above 0.35")), "{r}");
    }

    #[test]
    fn a_knee_that_is_too_low_piles_the_crest_up_and_is_refused() {
        // RattrapanteSector v1.4: knee 0.10 and ceiling 0.20 under a crest of 0.5.
        let mut low = bar(0.5, 6.0);
        img::cap_highlights(&mut low, 0.10, 0.195);
        let r = check(&low, Level::Normal);
        assert!(r.max < 0.20, "{r}");
        assert!(r.faults().iter().any(|f| f.contains("piled up")), "{r}");
    }

    #[test]
    fn a_lit_area_of_one_even_tone_is_refused() {
        // PaganiHorologerie v6.1: a mirror centre that sees one even softbox.
        let im = Img::from_fn(200, 200, 4, |x, y| {
            let disc = (x as f32 - 100.0).hypot(y as f32 - 100.0) < 14.0;
            let v = img::srgb_encode(if disc { 0.165 } else { 0.01 + 0.0004 * (x % 7) as f32 });
            [v, v, v, 1.0]
        });
        assert!(faults(&im, Level::Normal)
            .iter()
            .any(|f| f.contains("one even lit tone")));
    }

    #[test]
    fn a_turned_disc_is_no_card_unless_its_light_hardly_changes() {
        // A smooth silver centre on a dark plate, its light running from `low` to `high` round it.
        let disc = |low: f32, high: f32| {
            Img::from_fn(300, 300, 4, |x, y| {
                let (dx, dy) = (x as f32 - 150.0, y as f32 - 150.0);
                let turn = dy.atan2(dx).cos().powi(2);
                let l = if dx.hypot(dy) < 75.0 {
                    low + (high - low) * turn
                } else {
                    0.004
                };
                let v = img::srgb_encode(l);
                [v, v, v, 1.0]
            })
        };
        let card_fault = |r: &Report| r.faults().iter().any(|f| f.contains("one even lit tone"));
        // PaganiHorologerie v7.10: 4 to 1.
        let turned = check(&disc(0.10, 0.40), Level::Normal);
        assert_eq!((turned.flat, card_fault(&turned)), (0.0, false), "{turned}");
        // One tone, as on v6.1, and light that hardly changes.
        for card in [disc(0.15, 0.15), disc(0.25, 0.30)] {
            let card = check(&card, Level::Normal);
            assert!(card.flat > 0.05 && card_fault(&card), "{card}");
        }
    }

    #[test]
    fn a_long_face_whose_light_does_not_travel_is_refused() {
        // A pod 300 px long as on FaradayMandala: .040 to .042 from end to end, and the same pod in a
        // light that runs over it 2.6 to 1, as on the film.
        let pod = |far: f32| {
            Img::from_fn(400, 160, 4, |x, y| {
                let on = (50..350).contains(&x) && (50..110).contains(&y);
                let t = (x as f32 - 50.0) / 300.0;
                let grain = 1.0 + 0.1 * (img::hash_unit(x as u32, y as u32, 0, 3) - 0.5);
                let v = img::srgb_encode((0.040 + (far - 0.040) * t) * grain);
                [v, v, v, f32::from(u8::from(on))]
            })
        };
        let still = |r: &Report| r.faults().iter().any(|f| f.contains("light has to travel"));
        let (drawn, real) = (check(&pod(0.042), Level::Normal), check(&pod(0.104), Level::Normal));
        assert!(drawn.still > 0.6 && still(&drawn), "{drawn}");
        assert!(real.still < 0.01 && !still(&real), "{real}");
        // Print is one tone by nature.
        assert!(!still(&check(&pod(0.042), Level::Print)));
        assert!((drawn.lit - 0.041).abs() < 0.002 && drawn.bright == 0.0, "{drawn}");
    }

    #[test]
    fn a_rims_ratio_is_the_brightest_ten_degrees_over_the_darkest() {
        let ring = |low: f32, high: f32| {
            Img::from_fn(240, 240, 4, |x, y| {
                let (dx, dy) = (x as f32 + 0.5 - 120.0, y as f32 + 0.5 - 120.0);
                let turn = (0.5 - 0.5 * dy.atan2(dx).cos()).powi(4);
                let v = img::srgb_encode(low + (high - low) * turn);
                [v, v, v, 1.0]
            })
        };
        let times = |im: &Img| rim(im, [120.0, 120.0], [90.0, 95.0]).unwrap();
        let (real, flat) = (times(&ring(0.02, 0.24)), times(&ring(0.10, 0.11)));
        assert!((real - 12.0).abs() < 0.8 && (flat - 1.1).abs() < 0.05, "{real} {flat}");
        assert!(rim_line("dial", flat).contains("at least 4") && !rim_line("dial", real).contains("at least 4"));
        assert_eq!(
            rim(&ring(0.1, 0.2), [200.0, 120.0], [90.0, 95.0]),
            None,
            "it runs out of the picture"
        );
    }

    #[test]
    fn alike_values_are_counted_in_a_sorted_list() {
        assert_eq!(most_alike(&[]), 0);
        assert_eq!(most_alike(&[0.1, 0.2, 0.21, 0.215, 0.3]), 3);
        assert_eq!(most_alike(&[0.0, 0.0, 0.5]), 2);
    }

    #[test]
    fn a_dark_gradient_is_refused_until_it_is_dithered() {
        // AmgMbuxClassic v2: the navy face stored one-level contour rings.
        let mut im = Img::from_fn(400, 400, 4, |x, y| {
            let r = (x as f32 - 200.0).hypot(y as f32 - 200.0) / 283.0;
            [0.04 + 0.03 * r, 0.05 + 0.04 * r, 0.10 + 0.06 * r, 1.0]
        });
        im.set(0, 0, 0, 0.5);
        assert!(faults(&im, Level::Normal).iter().any(|f| f.contains("contour rings")));
        img::dither_8bit(&mut im, 1);
        assert!(!faults(&im, Level::Normal).iter().any(|f| f.contains("contour rings")));
    }

    #[test]
    fn each_level_has_its_own_limits() {
        // White numerals on the real car: one even tone at 0.70, which no metal may have.
        let numeral = Img::from_fn(100, 100, 4, |x, _| {
            let v = img::srgb_encode(0.70);
            [v, v, v, f32::from(u8::from(x > 50))]
        });
        assert!(!faults(&numeral, Level::Normal).is_empty());
        assert_eq!(faults(&numeral, Level::Print), Vec::<String>::new());
        let over = Img::from_fn(100, 100, 4, |_, _| [0.95, 0.95, 0.95, 1.0]);
        assert!(!faults(&over, Level::Print).is_empty());
        assert!(Level::parse("recreation").is_err_and(|e| e.to_string().contains("ended")));
        // A hand that clips: refused as a static part, only mentioned as a moving one.
        let hand = Img::from_fn(100, 20, 4, |_, y| if y < 8 { [1.0; 4] } else { [0.3, 0.3, 0.3, 1.0] });
        assert!(!faults(&hand, Level::Normal).is_empty());
        let live = check(&hand, Level::Live);
        assert_eq!(live.faults(), Vec::<String>::new());
        assert!(
            live.notes()[0].contains("40 % of the part is clipped"),
            "{:?}",
            live.notes()
        );
        // Any level refuses a blank and a black plate.
        assert!(faults(&Img::new(30, 30, 4), Level::Live)[0].starts_with("blank"));
        let black = Img::from_fn(30, 30, 4, |_, _| [0.0, 0.0, 0.0, 1.0]);
        assert!(faults(&black, Level::Live)[0].starts_with("black"));
    }

    #[test]
    fn a_soft_edge_is_judged_by_what_the_panel_shows() {
        // The SimPitWall pixel of 2026-12-22: 0.362 in its own colour, 0.341 through its alpha.
        let edge = |alpha: f32| {
            let mut plate = bar(0.30, 2.0);
            let v = img::srgb_encode(0.362);
            for (ch, px) in [v, v, v, alpha].into_iter().enumerate() {
                plate.set(200, 5, ch, px);
            }
            check(&plate, Level::Normal)
        };
        let soft = edge(240.0 / 255.0);
        assert_eq!((soft.over, soft.faults()), (0, Vec::new()));
        assert!((soft.max - 0.341).abs() < 0.002, "{soft}");
        assert_eq!(edge(1.0).over, 1);
    }

    #[test]
    fn only_the_covered_part_is_measured() {
        // A white fringe of 40 %: too thin for the median, yet the panel shows it at 0.40.
        let im = Img::from_fn(60, 60, 4, |x, _| {
            if x < 30 {
                [0.2, 0.2, 0.2, 1.0]
            } else {
                [1.0, 1.0, 1.0, 0.4]
            }
        });
        let r = check(&im, Level::Normal);
        assert_eq!(r.covered, 1800);
        assert!((r.median - img::srgb_decode(0.2)).abs() < 1e-4);
        assert_eq!(r.over, 1800);
    }
}
