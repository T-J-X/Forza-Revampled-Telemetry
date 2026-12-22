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
/// The recreation terms: metal measured off the real car stays at or under the first (read as the
/// part's median), its highlights at or under the second.
const REAL_METAL: f32 = 0.30;
const REAL_MAX: f32 = 0.75;
/// A highlight is piled up when more than this share of the part sits within 5 % of its brightest
/// pixel: a knee that is too low, so the crest reads as pewter. Refused plates 4.8 to 9.1 %,
/// passed ones up to 3.1 %.
const PILE_SHARE: f32 = 0.04;
const PILE_BAND: f32 = 0.95;
/// A lit area is an even card when more than this share of the part is brighter than
/// [`FLAT_LUMA`] and its 5x5 neighbours all lie within [`FLAT_SPREAD`] of each other. Refused
/// plates 0.3 to 5.2 %, passed ones up to 0.13 %.
const FLAT_SHARE: f32 = 0.0025;
const FLAT_LUMA: f32 = 0.10;
const FLAT_SPREAD: f32 = 0.08;
/// Both shares need this many pixels before they count: on a 20 px sprite 5 % is a handful.
const SHARE_PX: usize = 100;
/// A smooth area is stored as contour rings when its 20 px blocks span one to four 8-bit steps
/// with few changes from pixel to pixel. Refused plates 64 to 72 % of the blocks, passed 36 %.
const BAND_SHARE: f32 = 0.45;
const BAND_BLOCKS: usize = 40;
const BLOCK: usize = 20;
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
    /// A static part measured off the real car: metal at or under 0.30, highlights at or under
    /// 0.75. Only with Lead · Design's yes in the dash's `FINDINGS.md`.
    Recreation,
    /// A part that moves (needle, hand, lit lamp), so it cannot burn in. Measured, not capped.
    Live,
}

impl Level {
    /// Parses the name typed after `--level`.
    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "normal" => Ok(Self::Normal),
            "recreation" => Ok(Self::Recreation),
            "live" => Ok(Self::Live),
            other => Err(ForgeError::Usage(format!(
                "--level must be normal, recreation or live, not {other}"
            ))),
        }
    }

    /// Its name on the command line and in the ledger.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Recreation => "recreation",
            Self::Live => "live",
        }
    }

    /// The brightest a pixel may be, or `None` for a part that moves.
    #[must_use]
    pub fn max(self) -> Option<f32> {
        match self {
            Self::Normal => Some(STATIC_MAX),
            Self::Recreation => Some(REAL_MAX),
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
}

impl Report {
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
        if self.level == Level::Recreation && self.median > REAL_METAL {
            out.push(format!("metal at {:.3} (median), above {REAL_METAL}", self.median));
        }
        if self.counts(self.pile) && self.pile > PILE_SHARE {
            out.push(format!(
                "{:.1} % of the part is piled up under its brightest value {:.3}: the knee is too low, so the crest is a flat band (knee 0.20, cap 0.34)",
                self.pile * 100.0,
                self.max
            ));
        }
        if self.counts(self.flat) && self.flat > FLAT_SHARE {
            out.push(format!(
                "{:.2} % of the part is one even lit tone: it reads as grey card, so give it a graded or strip light",
                self.flat * 100.0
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
            "{}x{}, {}: median {:.3}, p95 {:.3}, max {:.3}, at the top {:.1} %, even {:.2} %, rings {}/{}",
            self.size.0,
            self.size.1,
            self.level.name(),
            self.median,
            self.p95,
            self.max,
            self.pile * 100.0,
            self.flat * 100.0,
            self.banded,
            self.blocks
        )
    }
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
    }
}

/// The `q` quantile of a sorted list (0 when empty).
fn quantile(sorted: &[f32], q: f32) -> f32 {
    let last = sorted.len().saturating_sub(1);
    sorted.get((last as f32 * q).round() as usize).copied().unwrap_or(0.0)
}

/// Counts the lit pixels whose 5x5 neighbourhood is covered and holds one even value. Metal, glass
/// and grain always change over 5 px; a mirror that sees one even softbox does not.
fn even_lit(luma: &[f32], covered: &[bool], w: usize, h: usize) -> usize {
    const R: usize = 2;
    if w <= 2 * R || h <= 2 * R {
        return 0;
    }
    let mut count = 0;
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
            if whole && hi - lo <= FLAT_SPREAD * lo {
                count += 1;
            }
        }
    }
    count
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

/// `asset-forge gate <png or folder>... [--level normal|recreation|live]`: measures each file and
/// fails when Asset check would send one back.
pub fn cli(args: &[String]) -> Result<()> {
    let mut level = Level::Normal;
    let mut files: Vec<PathBuf> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--level" => level = Level::parse(it.next().map_or("", String::as_str))?,
            flag if flag.starts_with("--") => return Err(ForgeError::Usage(format!("unknown gate flag {flag}"))),
            path => files.extend(pngs(Path::new(path))?),
        }
    }
    if files.is_empty() {
        return Err(ForgeError::Usage(
            "asset-forge gate <png or folder>... [--level normal|recreation|live] (live for parts that move; recreation only with Lead · Design's yes in FINDINGS.md)".into(),
        ));
    }
    let mut refused = 0;
    for f in &files {
        let report = check(&img::load(f)?, level);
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
    /// off from `peak` as a bell of width `sigma` px, with a little grain.
    fn bar(peak: f32, sigma: f32) -> Img {
        Img::from_fn(400, 100, 4, |x, y| {
            let d = (y as f32 - 50.0) / sigma;
            let grain = 1.0 + 0.12 * (img::hash_unit(x as u32, y as u32, 0, 3) - 0.5);
            let v = img::srgb_encode((0.01 + peak * (-0.5 * d * d).exp()) * grain);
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
        // A real aluminium face: metal at 0.25, highlights at 0.7.
        let metal = Img::from_fn(100, 100, 4, |x, y| {
            let g = 0.8 + 0.4 * img::hash_unit(x as u32, y as u32, 0, 5);
            let v = img::srgb_encode(if y == 50 { 0.7 } else { 0.25 } * g.min(1.0));
            [v, v, v, 1.0]
        });
        assert!(!faults(&metal, Level::Normal).is_empty());
        assert_eq!(faults(&metal, Level::Recreation), Vec::<String>::new());
        // A hand that clips: refused as a static part, only mentioned as a moving one.
        let hand = Img::from_fn(100, 20, 4, |_, y| if y < 8 { [1.0; 4] } else { [0.3, 0.3, 0.3, 1.0] });
        assert!(!faults(&hand, Level::Recreation).is_empty());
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
