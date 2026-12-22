//! Gauge Stencil calibration (Scrim v3, `docs/design/SCRIM_FIT.md` §2): finds a car's own
//! factory dials in a short capture of the screen and fits them with one to four
//! [`GaugeShape`]s, in 4K reference screen pixels.
//!
//! While the car sits parked and the player blips the throttle for about 3 s, a worker captures
//! a search window around the dial cavity for about 90 frames, with the telemetry RPM of each
//! frame. [`learn`] is the CPU analysis that turns that plain data into a [`Stencil`]; capture
//! and threading live elsewhere. It runs once per car on a worker thread, so it allocates freely,
//! but it reads the frames as a stream of running sums (never a copy per frame): 90 frames of
//! 425 x 275 samples took 65 ms in release on the test laptop with three builds running (the
//! ignored timing test).
//!
//! # Method
//! Per sample of the window, over all frames:
//! - (a) emission: the mean luminance minus the cowl, the median luminance of the window's outer
//!   ring ([`LearnParams::ring_samples`] wide) averaged over the frames, clamped at 0;
//! - (b) saturation is left out: the capture is luminance only;
//! - (c) the temporal standard deviation of luminance;
//! - (d) |Pearson r| of the sample's luminance series with the RPM series (0, never NaN, when
//!   either is constant), less the level pure noise reaches (3/√frames) and rescaled to 0..1, so
//!   a dim static sample never passes on a chance correlation.
//!
//! `score = w1 * a_norm + w3 * max(c_norm, d)`. `a` and `c` are each divided by a robust maximum
//! (their p99 over the window, never below a floor: [`LearnParams::emissive_floor`] for `a`, and
//! [`LearnParams::noise_mult`] times the outer ring's median of `c`, the capture's own noise, for
//! `c`) and clamped to 0..1.
//!
//! **Threshold:** a fixed fraction of the maximum, `score >= max(threshold_frac * max(score),
//! threshold_min)`. With the default weights (0.5 and 0.5) and fraction (0.25) a sample passes
//! on strong emission alone or on strong activity alone, so a dial's lit bezel and its needle's
//! sweep both join the mask; a static logo passes too and is dropped later as a component.
//! The mask is closed with a square of about 8 px (4K, converted by `px_per_sample`), its holes
//! are filled (the dark face inside a lit bezel), and it is split into 8-connected components.
//! Components under 1500 px² (4K) are dropped.
//!
//! **RPM link:** a component must move with the engine. Its link is the share of its luminance
//! variance that the RPM explains: the correlation ratio η² of the luminance over
//! [`LearnParams::rpm_bins`] RPM bins, summed over the component's samples, less what pure noise
//! gives (`(bins - 1) / (frames - 1)`) and rescaled to 0..1. Components under
//! [`LearnParams::min_rpm_link`] are dropped: a static logo, a clock, or an edge that only
//! shimmers with the camera. The kept components are fitted largest first, at most
//! [`MAX_LEARNED`].
//!
//! **Fit:** the bounds of a component skip end rows and columns that hold under 5% of its
//! busiest row or column (a stray sample the close joined on). A component becomes a
//! [`GaugeShape::Circle`] when the aspect of its bounds is within [`LearnParams::circle_aspect`]
//! and its fill against the circle of the bounds' centre and mean radius, measured as
//! intersection over union, is at least [`LearnParams::circle_fill_min`] (a plain area ratio would
//! also pass a square, which covers its inscribed circle). Otherwise it becomes a
//! [`GaugeShape::RoundRect`] of its bounds, with the corner radius from the fill deficit of its
//! corners: with `c` half the shorter side and `q` the share of the four `c x c` corner boxes of
//! the bounds that the component leaves empty, `r = c * min(1, sqrt(q / (1 - π/4)))`. A rounded
//! rectangle of radius `r` leaves `q = (1 - π/4) * (r/c)²`, so a full rectangle gives 0 and a pill
//! gives half the shorter side; a ragged edge along a side does not round the corners. No margin
//! is added: the caller grows the shapes ([`Stencil::grown`]) by [`Learned::margin_px`].
//!
//! **Recess:** a binnacle can be much higher than its dials: the Alpine A110's stand in a black
//! recess with a ring of trim, and a plate cut to the dials leaves both in sight. [`recess_over`]
//! walks up from the tallest round dial over the mean of the frames: rows of black that end at a
//! row [`RECESS_STEP`] times brighter, the cowl, are a recess, and its height goes into the plate
//! ([`Stencil::binnacle_fill`]). A ring of trim that slants through the rows is not the end: each
//! row counts by its median. Of the five measured cars only the Alpine has one, in any light
//! from a twentieth to four times that of its frame. Rows that never end (a cabin at night) or end
//! at once (the shade under a hood) are none.
//!
//! **Jitter:** per kept component, the luminance-weighted centroid of each frame (luminance above
//! that frame's cowl, over the component and the free samples around it). A needle or a bar also
//! moves the centroid, but as a function of the RPM, so the jitter is the spread of the centroid
//! about a local quadratic fit against the RPM (the 10 frames nearest in RPM, leaving the frame
//! itself out; a line or a mean where the RPMs repeat): `sigma² = mean(e² / (1 + h))`, `e` the
//! residual and `h` the fit's leverage at that RPM, the larger of x and y, in 4K px. The
//! suggested margin is `12 px + 2 * sigma` of the shakiest kept component.
//!
//! **Confidence** (0..1) is the product of factors for the RPM range covered, the frame count,
//! the score contrast between the kept components and the rest, the RPM link, camera shake, a
//! shape touching the window's edge and more candidates than [`MAX_LEARNED`]; below
//! [`LearnParams::low_confidence`] the weakest factor is named in [`Learned::reason`].
//! Invalid input is a [`LearnError`]: fewer than 30 frames, under 1500 rpm of range, mismatched
//! lengths, no gauge found.

use crate::stencil::{GaugeShape, Stencil, MARGIN_MAX};
use std::f32::consts::PI;
use std::fmt;

/// Most dials one calibration keeps, largest first (a tach, a speedo, a screen and one more). A
/// [`Stencil`] holds more, for the binnacle's own outline.
pub const MAX_LEARNED: usize = 4;

/// Most components, largest first, that pass the area test and get the second pass.
const MAX_CANDIDATES: usize = 12;
/// Frames nearest in RPM that the jitter's local fit uses.
const JITTER_NEIGHBOURS: usize = 10;
/// End rows and columns of a component under this share of its busiest one are not its bounds.
const TRIM_FRAC: f32 = 0.05;
/// A variance below this counts as constant.
const VAR_EPS: f64 = 1e-12;
/// Luminance is clamped to 0..=this, the input's range.
const LUMA_MAX: f32 = 1.0;
/// Largest RPM accepted as telemetry.
const RPM_MAX: f32 = 100_000.0;
/// The brightest a row of a recess may be (linear luminance).
const RECESS_DARK: f32 = 0.012;
/// How many times brighter than the recess the row that ends it is: the cowl over it.
pub const RECESS_STEP: f32 = 8.0;
/// The least light a capture of 8 bits a channel tells from black.
const RECESS_FLOOR: f32 = 3.0e-4;
/// The least height of a recess, in heights of the dial under it.
const RECESS_LEAST: f32 = 0.15;
/// The greatest height of a recess, in the same heights.
pub const RECESS_MOST: f32 = 0.60;
/// What is skipped over the dial's top (4K px): the edge of its bezel.
const RECESS_SKIP_PX: f32 = 10.0;

/// The captured frames, as plain data.
#[derive(Debug, Clone, Copy)]
pub struct Frames<'a> {
    /// Samples per row of the search window.
    pub w: usize,
    /// Rows of the search window.
    pub h: usize,
    /// Linear luminance (0..1), frame after frame, each frame row-major: `rpm.len() * w * h`
    /// values. A non-finite value counts as 0; the rest is clamped to 0..=1.
    pub luma: &'a [f32],
    /// The telemetry RPM of each frame.
    pub rpm: &'a [f32],
    /// Top-left of the search window in 4K reference screen px.
    pub origin: (f32, f32),
    /// 4K px per sample (2.0 for a capture downscaled by 2).
    pub px_per_sample: f32,
}

/// The tuning of [`learn`]. Every value has a sensible [`Default`]; a non-finite or
/// out-of-range value falls back to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LearnParams {
    /// Fewest frames accepted (at least 3).
    pub min_frames: usize,
    /// Smallest RPM range (max - min over the frames) accepted.
    pub min_rpm_range: f32,
    /// Width of the window's outer ring, in samples, that samples the cowl (1..=64).
    pub ring_samples: usize,
    /// `w1`: weight of the normalised emission.
    pub emissive_weight: f32,
    /// `w3`: weight of the activity, `max(c_norm, d)`.
    pub activity_weight: f32,
    /// Least luminance that normalises the emission, so a window with nothing lit stays dark.
    pub emissive_floor: f32,
    /// The temporal deviation is normalised by at least this many times the ring's median
    /// deviation (the capture noise), so pure noise never reaches a full score.
    pub noise_mult: f32,
    /// Threshold as a fraction of the window's highest score.
    pub threshold_frac: f32,
    /// Threshold never below this score.
    pub threshold_min: f32,
    /// Size of the morphological close, in 4K px.
    pub close_px: f32,
    /// Smallest component kept, in 4K px².
    pub min_area_px2: f32,
    /// RPM bins of the RPM link (2..=64, and at most a third of the frames).
    pub rpm_bins: usize,
    /// Least RPM link (0..1) a component needs to count as a gauge.
    pub min_rpm_link: f32,
    /// Aspect range (width / height of the bounds) of a circle.
    pub circle_aspect: (f32, f32),
    /// Least intersection over union with the bounds' circle for a circle.
    pub circle_fill_min: f32,
    /// Margin with no camera jitter, in 4K px.
    pub margin_base_px: f32,
    /// Margin added per 4K px of jitter sigma.
    pub margin_sigma_mult: f32,
    /// Below this confidence the result names its weakest factor.
    pub low_confidence: f32,
}

impl Default for LearnParams {
    fn default() -> Self {
        Self {
            min_frames: 30,
            min_rpm_range: 1500.0,
            ring_samples: 4,
            emissive_weight: 0.5,
            activity_weight: 0.5,
            emissive_floor: 0.02,
            noise_mult: 4.0,
            threshold_frac: 0.25,
            threshold_min: 0.12,
            close_px: 8.0,
            min_area_px2: 1500.0,
            rpm_bins: 10,
            min_rpm_link: 0.1,
            circle_aspect: (0.8, 1.25),
            circle_fill_min: 0.85,
            margin_base_px: 12.0,
            margin_sigma_mult: 2.0,
            low_confidence: 0.6,
        }
    }
}

impl LearnParams {
    /// A copy with every non-finite or out-of-range value replaced by its default.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let d = Self::default();
        let pos = |v: f32, f: f32| if v.is_finite() && v > 0.0 { v } else { f };
        let non_neg = |v: f32, f: f32| if v.is_finite() && v >= 0.0 { v } else { f };
        let unit = |v: f32, f: f32| {
            if v.is_finite() && (0.0..=1.0).contains(&v) {
                v
            } else {
                f
            }
        };
        let (mut w1, mut w3) = (
            non_neg(self.emissive_weight, d.emissive_weight),
            non_neg(self.activity_weight, d.activity_weight),
        );
        if w1 + w3 <= 0.0 {
            (w1, w3) = (d.emissive_weight, d.activity_weight);
        }
        let (lo, hi) = (
            pos(self.circle_aspect.0, d.circle_aspect.0),
            pos(self.circle_aspect.1, d.circle_aspect.1),
        );
        Self {
            min_frames: self.min_frames.max(3),
            min_rpm_range: pos(self.min_rpm_range, d.min_rpm_range),
            ring_samples: self.ring_samples.clamp(1, 64),
            emissive_weight: w1,
            activity_weight: w3,
            emissive_floor: pos(self.emissive_floor, d.emissive_floor),
            noise_mult: non_neg(self.noise_mult, d.noise_mult),
            threshold_frac: unit(self.threshold_frac, d.threshold_frac),
            threshold_min: non_neg(self.threshold_min, d.threshold_min),
            close_px: non_neg(self.close_px, d.close_px),
            min_area_px2: non_neg(self.min_area_px2, d.min_area_px2),
            rpm_bins: self.rpm_bins.clamp(2, 64),
            min_rpm_link: unit(self.min_rpm_link, d.min_rpm_link),
            circle_aspect: (lo.min(hi), lo.max(hi)),
            circle_fill_min: unit(self.circle_fill_min, d.circle_fill_min),
            margin_base_px: non_neg(self.margin_base_px, d.margin_base_px),
            margin_sigma_mult: non_neg(self.margin_sigma_mult, d.margin_sigma_mult),
            low_confidence: unit(self.low_confidence, d.low_confidence),
        }
    }
}

/// Why a valid capture gave a weak result: the lowest of the confidence's factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weakness {
    /// The RPM range covered is under twice the minimum: blip higher.
    NarrowRpmRange,
    /// Fewer than twice the minimum frames: capture longer.
    FewFrames,
    /// The gauges barely stand out from the rest of the window.
    WeakContrast,
    /// The gauges barely move with the RPM.
    WeakRpmLink,
    /// The camera shook by more than 4 px (sigma) between frames.
    CameraShake,
    /// A gauge touches the window's edge: the search window cuts it.
    TouchesWindowEdge,
    /// More gauge candidates than a stencil holds; the smallest were left out.
    TooManyCandidates,
}

impl fmt::Display for Weakness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NarrowRpmRange => "the RPM range covered is narrow; blip the throttle higher",
            Self::FewFrames => "few frames were captured; capture for longer",
            Self::WeakContrast => "the gauges barely stand out from their surroundings",
            Self::WeakRpmLink => "the gauges barely move with the engine speed",
            Self::CameraShake => "the camera shook between frames",
            Self::TouchesWindowEdge => "a gauge touches the edge of the search window",
            Self::TooManyCandidates => "more gauges were found than a stencil holds",
        })
    }
}

/// What [`learn`] found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Learned {
    /// One to [`MAX_LEARNED`] shapes as fitted, without the margin, in 4K px.
    pub stencil: Stencil,
    /// Suggested margin to grow the shapes by: `margin_base_px + margin_sigma_mult * jitter_px`,
    /// at most [`MARGIN_MAX`].
    pub margin_px: f32,
    /// 0..1; see [`Learned::reason`] when it is low.
    pub confidence: f32,
    /// The weakest factor when `confidence` is under [`LearnParams::low_confidence`].
    pub reason: Option<Weakness>,
    /// The cowl's luminance (median of the window's outer ring, averaged over frames), linear;
    /// the plate's tone is matched to it.
    pub cowl_luma: f32,
    /// Camera jitter: the largest per-axis standard deviation of a kept component's centroid
    /// about its RPM-driven motion, in 4K px.
    pub jitter_px: f32,
    /// How far the dark recess round the dials reaches over the tallest round one, up to the cowl,
    /// in 4K px ([`recess_over`]); 0 for a binnacle that ends at its dials.
    pub recess_px: f32,
}

/// Input [`learn`] cannot use.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum LearnError {
    /// The window is empty or too small for its outer ring.
    #[error("the search window {w} x {h} is too small for a cowl ring of {ring} samples")]
    WindowTooSmall {
        /// Samples per row.
        w: usize,
        /// Rows.
        h: usize,
        /// Ring width in samples.
        ring: usize,
    },
    /// `luma` does not hold `rpm.len() * w * h` values.
    #[error("{luma} luminance values for {frames} frames of {w} x {h}")]
    LengthMismatch {
        /// Luminance values given.
        luma: usize,
        /// Frames (RPM values) given.
        frames: usize,
        /// Samples per row.
        w: usize,
        /// Rows.
        h: usize,
    },
    /// Too few frames.
    #[error("{frames} frames captured, at least {min} needed")]
    TooFewFrames {
        /// Frames given.
        frames: usize,
        /// Frames needed.
        min: usize,
    },
    /// The origin is not finite or the scale is not a positive finite number.
    #[error("the window origin or scale is not a finite position and positive scale")]
    BadGeometry,
    /// An RPM value is not finite or out of range.
    #[error("the RPM of frame {frame} is not a finite value in 0..=100000")]
    BadRpm {
        /// The frame.
        frame: usize,
    },
    /// The throttle blip covered too little of the RPM range.
    #[error("the RPM covered only {range:.0} rpm, at least {min:.0} needed")]
    RpmRangeTooSmall {
        /// RPM range covered.
        range: f32,
        /// RPM range needed.
        min: f32,
    },
    /// Nothing in the window is lit and moves with the engine.
    #[error("no gauge found in the search window")]
    NoGauge,
}

/// Learns a car's Gauge Stencil from a throttle-blip capture. See the module docs for the method.
///
/// # Errors
/// [`LearnError`] for input it cannot use: mismatched lengths, too few frames, a window too small
/// for its ring, a bad origin or scale, a bad RPM value, too narrow an RPM range, or no gauge.
pub fn learn(frames: &Frames<'_>, params: &LearnParams) -> Result<Learned, LearnError> {
    let p = params.sanitized();
    let g = validate(frames, &p)?;
    let (w, h, n, wh, pps) = (g.w, g.h, g.n, g.wh, g.pps);

    // Pass 1: running sums per sample and the cowl per frame.
    let ring_idx = ring_indices(w, h, g.ring);
    let sums = accumulate(frames, wh, &ring_idx);
    let cowl = finite_f32(sums.ring_med.iter().map(|&v| f64::from(v)).sum::<f64>() / n as f64);
    let nf = n as f64;
    let d_null = (3.0 / nf.sqrt()).min(0.9);
    let mut emis = Vec::with_capacity(wh);
    let mut dev = Vec::with_capacity(wh);
    let mut corr = Vec::with_capacity(wh);
    for ((&s1, &s2), &sxr) in sums.s1.iter().zip(&sums.s2).zip(&sums.sxr) {
        let mean = s1 / nf;
        let var = (s2 / nf - mean * mean).max(0.0);
        emis.push(finite_f32((mean - f64::from(cowl)).max(0.0)));
        dev.push(finite_f32(var.sqrt()));
        let r = if var > VAR_EPS && sums.rpm_var > VAR_EPS {
            (sxr / nf / (var * sums.rpm_var).sqrt()).abs().min(1.0)
        } else {
            0.0
        };
        corr.push(finite_f32(((r - d_null) / (1.0 - d_null)).max(0.0)));
    }

    // Score, threshold, close, fill, label.
    let a_den = percentile(&emis, 0.99).max(p.emissive_floor);
    let mut ring_dev: Vec<f32> = ring_idx.iter().map(|&i| dev[i]).collect();
    let c_den = percentile(&dev, 0.99)
        .max(p.noise_mult * median(&mut ring_dev))
        .max(1e-4);
    let score: Vec<f32> = emis
        .iter()
        .zip(&dev)
        .zip(&corr)
        .map(|((&a, &c), &d)| {
            let a_n = (a / a_den).clamp(0.0, 1.0);
            let c_n = (c / c_den).clamp(0.0, 1.0);
            finite_or(p.emissive_weight * a_n + p.activity_weight * c_n.max(d), 0.0)
        })
        .collect();
    let max_score = score.iter().copied().fold(0.0f32, f32::max);
    if max_score <= 1e-6 {
        return Err(LearnError::NoGauge);
    }
    let threshold = (p.threshold_frac * max_score).max(p.threshold_min);
    let mut mask: Vec<bool> = score.iter().map(|&s| s >= threshold).collect();
    let r_close = (finite_or((p.close_px / pps).round(), 0.0).max(0.0) as usize).min(w.min(h) / 4);
    if r_close > 0 {
        mask = close(&mask, w, h, r_close);
    }
    fill_holes(&mut mask, w, h);
    let (labels, comps) = components(&mask, w, h);
    let n_labels = comps.len();

    let px_area = pps * pps;
    let mut cands: Vec<Component> = comps
        .into_iter()
        .filter(|c| c.pixels.len() as f32 * px_area >= p.min_area_px2)
        .collect();
    cands.sort_by_key(|c| std::cmp::Reverse(c.pixels.len()));
    cands.truncate(MAX_CANDIDATES);
    if cands.is_empty() {
        return Err(LearnError::NoGauge);
    }

    // Pass 2: per candidate, RPM-binned sums (the RPM link) and the centroid of every frame.
    let bins = p.rpm_bins.min((n / 3).max(2));
    let bin_of: Vec<usize> = frames
        .rpm
        .iter()
        .map(|&r| {
            let t = ((r - g.rpm_min) / g.rpm_range * bins as f32).floor();
            if t.is_finite() && t > 0.0 {
                (t as usize).min(bins - 1)
            } else {
                0
            }
        })
        .collect();
    let mut bin_n = vec![0usize; bins];
    for &b in &bin_of {
        bin_n[b] += 1;
    }
    let grow = r_close.max(2);
    let mut tracks: Vec<Track> = cands
        .iter()
        .map(|c| Track::new(c, &labels, w, h, grow, bins, n))
        .collect();
    for (((frame, &b), &base), &rpm) in frames
        .luma
        .chunks_exact(wh)
        .zip(&bin_of)
        .zip(&sums.ring_med)
        .zip(frames.rpm)
    {
        for (c, t) in cands.iter().zip(tracks.iter_mut()) {
            t.add_frame(c, frame, b, base, rpm);
        }
    }
    let links: Vec<f32> = cands
        .iter()
        .zip(&tracks)
        .map(|(c, t)| rpm_link(c, t, &sums.s1, &sums.s2, &bin_n, n))
        .collect();

    // Keep the components that move with the engine, largest first.
    let mut kept: Vec<usize> = (0..cands.len()).filter(|&k| links[k] >= p.min_rpm_link).collect();
    if kept.is_empty() {
        return Err(LearnError::NoGauge);
    }
    let kept_total = kept.len();
    kept.truncate(MAX_LEARNED);

    let mut stencil = Stencil::EMPTY;
    let mut jitter = 0.0f32;
    let mut touches = false;
    let mut kept_label = vec![false; n_labels + 1];
    let (mut link_sum, mut link_area) = (0.0f64, 0.0f64);
    for &k in &kept {
        let c = &cands[k];
        stencil.push(fit(c, w, frames.origin, pps, &p));
        jitter = jitter.max(tracks[k].jitter() * pps);
        touches |= c.x0 < g.ring || c.y0 < g.ring || c.x1 + g.ring >= w || c.y1 + g.ring >= h;
        if let Some(slot) = kept_label.get_mut(c.label as usize) {
            *slot = true;
        }
        let area = c.pixels.len() as f64;
        link_sum += f64::from(links[k]) * area;
        link_area += area;
    }
    if stencil.is_empty() {
        return Err(LearnError::NoGauge);
    }
    let jitter = finite_or(jitter, 0.0);
    let margin = finite_or(p.margin_base_px + p.margin_sigma_mult * jitter, p.margin_base_px).min(MARGIN_MAX);

    // Confidence.
    let (mut s_in, mut n_in, mut s_out, mut n_out) = (0.0f64, 0usize, 0.0f64, 0usize);
    for (&l, &s) in labels.iter().zip(&score) {
        if kept_label.get(l as usize).copied().unwrap_or(false) {
            s_in += f64::from(s);
            n_in += 1;
        } else {
            s_out += f64::from(s);
            n_out += 1;
        }
    }
    let mean_in = if n_in > 0 { s_in / n_in as f64 } else { 0.0 };
    let mean_out = if n_out > 0 { s_out / n_out as f64 } else { 0.0 };
    let contrast = if mean_in > 1e-9 {
        finite_f32((mean_in - mean_out) / mean_in)
    } else {
        0.0
    };
    let link_mean = if link_area > 0.0 {
        finite_f32(link_sum / link_area)
    } else {
        0.0
    };
    let factors = [
        (Weakness::NarrowRpmRange, g.rpm_range / (2.0 * p.min_rpm_range)),
        (
            Weakness::FewFrames,
            (n as f32 / (2.0 * p.min_frames as f32)).min(1.0).sqrt(),
        ),
        (Weakness::WeakContrast, contrast),
        (Weakness::WeakRpmLink, link_mean / (2.0 * p.min_rpm_link).max(1e-3)),
        (Weakness::CameraShake, 1.0 - (jitter - 4.0) / 12.0),
        (Weakness::TouchesWindowEdge, if touches { 0.6 } else { 1.0 }),
        (
            Weakness::TooManyCandidates,
            if kept_total > MAX_LEARNED { 0.8 } else { 1.0 },
        ),
    ]
    .map(|(why, v)| (why, finite_or(v, 0.0).clamp(0.0, 1.0)));
    let confidence = factors.iter().map(|&(_, v)| v).product::<f32>().clamp(0.0, 1.0);
    let reason = if confidence < p.low_confidence {
        factors.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|&(why, _)| why)
    } else {
        None
    };

    let mean: Vec<f32> = sums.s1.iter().map(|&sum| finite_f32(sum / nf)).collect();
    let recess = stencil
        .tallest_dial()
        .map_or(0.0, |dial| recess_over(dial, &mean, w, frames.origin, pps));

    Ok(Learned {
        stencil,
        margin_px: margin,
        confidence,
        reason,
        cowl_luma: cowl,
        jitter_px: jitter,
        recess_px: recess,
    })
}

/// How far the dark recess round `dial` (its bounds, 4K px) reaches over it, up to the brighter cowl,
/// in 4K px, or 0 where there is none (module docs, "Recess"). `mean` holds the mean luminance
/// (linear) of the search window, `w` samples a row from `origin`, `pps` px each.
#[must_use]
pub fn recess_over(dial: (f32, f32, f32, f32), mean: &[f32], w: usize, origin: (f32, f32), pps: f32) -> f32 {
    let (x0, y0, x1, y1) = dial;
    let h = y1 - y0;
    let finite = [x0, y0, x1, y1, origin.0, origin.1, pps].iter().all(|v| v.is_finite());
    if !finite || h <= 0.0 || pps <= 0.0 || w == 0 {
        return 0.0;
    }
    // The middle half of the dial's height, so the slant of a round recess stays out.
    let column = |x: f32| (((x - origin.0) / pps).max(0.0) as usize).min(w);
    let cx = 0.5 * (x0 + x1);
    let (c0, c1) = (column(cx - 0.25 * h), column(cx + 0.25 * h));
    let start = (y0 - RECESS_SKIP_PX - origin.1) / pps;
    if start < 0.0 || c1 <= c0 {
        return 0.0;
    }
    let mut dark: Vec<f32> = Vec::new();
    for r in (0..=start as usize).rev() {
        let over = y0 - (origin.1 + (r + 1) as f32 * pps);
        if over > RECESS_MOST * h {
            break;
        }
        let Some(row) = mean.get(r * w + c0..r * w + c1) else {
            return 0.0;
        };
        let level = median(&mut row.to_vec());
        if !dark.is_empty() && level >= RECESS_STEP * median(&mut dark.clone()).max(RECESS_FLOOR) {
            return if over >= RECESS_LEAST * h { over } else { 0.0 };
        }
        if level > RECESS_DARK {
            return 0.0;
        }
        dark.push(level);
    }
    0.0
}

/// The checked shape of the input.
struct Geometry {
    w: usize,
    h: usize,
    n: usize,
    wh: usize,
    ring: usize,
    pps: f32,
    rpm_min: f32,
    rpm_range: f32,
}

fn validate(frames: &Frames<'_>, p: &LearnParams) -> Result<Geometry, LearnError> {
    let (w, h, n) = (frames.w, frames.h, frames.rpm.len());
    let ring = p.ring_samples;
    let wh = w.checked_mul(h).unwrap_or(0);
    if wh == 0 || w <= 2 * ring + 2 || h <= 2 * ring + 2 {
        return Err(LearnError::WindowTooSmall { w, h, ring });
    }
    if wh.checked_mul(n) != Some(frames.luma.len()) {
        return Err(LearnError::LengthMismatch {
            luma: frames.luma.len(),
            frames: n,
            w,
            h,
        });
    }
    if n < p.min_frames {
        return Err(LearnError::TooFewFrames {
            frames: n,
            min: p.min_frames,
        });
    }
    let pps = frames.px_per_sample;
    if !(pps.is_finite() && pps > 0.0 && frames.origin.0.is_finite() && frames.origin.1.is_finite()) {
        return Err(LearnError::BadGeometry);
    }
    if let Some(frame) = frames
        .rpm
        .iter()
        .position(|r| !(r.is_finite() && (0.0..=RPM_MAX).contains(r)))
    {
        return Err(LearnError::BadRpm { frame });
    }
    let rpm_min = frames.rpm.iter().copied().fold(f32::INFINITY, f32::min);
    let rpm_max = frames.rpm.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let rpm_range = rpm_max - rpm_min;
    if !(rpm_range.is_finite() && rpm_range >= p.min_rpm_range) {
        return Err(LearnError::RpmRangeTooSmall {
            range: finite_or(rpm_range, 0.0),
            min: p.min_rpm_range,
        });
    }
    Ok(Geometry {
        w,
        h,
        n,
        wh,
        ring,
        pps,
        rpm_min,
        rpm_range,
    })
}

/// Running sums of pass 1.
struct Sums {
    /// Σx per sample.
    s1: Vec<f64>,
    /// Σx² per sample.
    s2: Vec<f64>,
    /// Σx·(rpm − mean rpm) per sample.
    sxr: Vec<f64>,
    /// Variance of the RPM.
    rpm_var: f64,
    /// Median of the outer ring, per frame.
    ring_med: Vec<f32>,
}

fn accumulate(frames: &Frames<'_>, wh: usize, ring_idx: &[usize]) -> Sums {
    let n = frames.rpm.len().max(1) as f64;
    let rpm_mean = frames.rpm.iter().map(|&r| f64::from(r)).sum::<f64>() / n;
    let rpm_var = frames
        .rpm
        .iter()
        .map(|&r| (f64::from(r) - rpm_mean).powi(2))
        .sum::<f64>()
        / n;
    let mut s1 = vec![0.0f64; wh];
    let mut s2 = vec![0.0f64; wh];
    let mut sxr = vec![0.0f64; wh];
    let mut ring_buf = Vec::with_capacity(ring_idx.len());
    let mut ring_med = Vec::with_capacity(frames.rpm.len());
    for (frame, &rpm) in frames.luma.chunks_exact(wh).zip(frames.rpm) {
        let rc = f64::from(rpm) - rpm_mean;
        for (((a, b), c), &x) in s1.iter_mut().zip(s2.iter_mut()).zip(sxr.iter_mut()).zip(frame) {
            let x = f64::from(clean(x));
            *a += x;
            *b += x * x;
            *c += x * rc;
        }
        ring_buf.clear();
        ring_buf.extend(ring_idx.iter().map(|&i| clean(frame[i])));
        ring_med.push(median(&mut ring_buf));
    }
    Sums {
        s1,
        s2,
        sxr,
        rpm_var: if rpm_var.is_finite() { rpm_var } else { 0.0 },
        ring_med,
    }
}

/// Indices of the window's outer ring, `ring` samples wide.
fn ring_indices(w: usize, h: usize, ring: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(2 * ring * (w + h));
    for y in 0..h {
        if y < ring || y + ring >= h {
            out.extend(y * w..(y + 1) * w);
        } else {
            out.extend(y * w..y * w + ring);
            out.extend((y + 1) * w - ring..(y + 1) * w);
        }
    }
    out
}

/// One 8-connected component of the mask, in samples (bounds inclusive).
struct Component {
    label: u32,
    pixels: Vec<usize>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

/// Pass-2 data of one candidate.
struct Track {
    /// RPM bins.
    bins: usize,
    /// Samples the centroid uses, with their x and y: the component and the unlabelled samples
    /// near it.
    region: Vec<(usize, f32, f32)>,
    /// Per component sample, the luminance sum of each RPM bin (`pixels.len() * bins`).
    bin_sums: Vec<f64>,
    /// Per lit frame: RPM and centroid (samples).
    path: Vec<(f32, f32, f32)>,
}

impl Track {
    fn new(c: &Component, labels: &[u32], w: usize, h: usize, grow: usize, bins: usize, n: usize) -> Self {
        let (x0, y0) = (c.x0.saturating_sub(grow), c.y0.saturating_sub(grow));
        let (x1, y1) = ((c.x1 + grow).min(w - 1), (c.y1 + grow).min(h - 1));
        let mut region = Vec::new();
        for y in y0..=y1 {
            let row = y * w;
            for (dx, &l) in labels[row + x0..=row + x1].iter().enumerate() {
                if l == 0 || l == c.label {
                    region.push((row + x0 + dx, (x0 + dx) as f32, y as f32));
                }
            }
        }
        Self {
            bins,
            region,
            bin_sums: vec![0.0; c.pixels.len() * bins],
            path: Vec::with_capacity(n),
        }
    }

    /// Adds one frame: its RPM bin, its cowl level and its RPM.
    fn add_frame(&mut self, c: &Component, frame: &[f32], bin: usize, base: f32, rpm: f32) {
        let bins = self.bins;
        for (k, &i) in c.pixels.iter().enumerate() {
            self.bin_sums[k * bins + bin] += f64::from(clean(frame[i]));
        }
        let (mut sw, mut sx, mut sy) = (0.0f64, 0.0f64, 0.0f64);
        for &(i, x, y) in &self.region {
            let v = clean(frame[i]) - base;
            if v > 0.0 {
                let v = f64::from(v);
                sw += v;
                sx += v * f64::from(x);
                sy += v * f64::from(y);
            }
        }
        if sw > 1e-9 {
            let (cx, cy) = (finite_f32(sx / sw), finite_f32(sy / sw));
            self.path.push((rpm, cx, cy));
        }
    }

    /// Jitter sigma in samples: the larger axis.
    fn jitter(&self) -> f32 {
        let mut xs: Vec<(f32, f32)> = self.path.iter().map(|&(r, x, _)| (r, x)).collect();
        let mut ys: Vec<(f32, f32)> = self.path.iter().map(|&(r, _, y)| (r, y)).collect();
        axis_sigma(&mut xs).max(axis_sigma(&mut ys))
    }
}

/// The spread of `v` about a local fit against `rpm`, leaving each point out of its own fit and
/// dividing out the fit's own noise (its leverage). 0 for fewer than 4 points.
fn axis_sigma(pts: &mut [(f32, f32)]) -> f32 {
    let n = pts.len();
    if n < 4 {
        return 0.0;
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let k = JITTER_NEIGHBOURS.min(n - 1);
    let pts = &*pts;
    let (mut sum, mut used) = (0.0f64, 0usize);
    for (i, &(ri, vi)) in pts.iter().enumerate() {
        let start = i.saturating_sub(k / 2).min(n - 1 - k);
        let (mut s, mut t) = ([0.0f64; 5], [0.0f64; 3]);
        for (j, &(r, v)) in pts.iter().enumerate().skip(start).take(k + 1) {
            if j == i {
                continue;
            }
            // In thousands of RPM, so the moments stay well scaled.
            let x = (f64::from(r) - f64::from(ri)) / 1000.0;
            let mut xp = 1.0;
            for (m, sm) in s.iter_mut().enumerate() {
                *sm += xp;
                if let Some(tm) = t.get_mut(m) {
                    *tm += xp * f64::from(v);
                }
                xp *= x;
            }
        }
        if let Some((predicted, leverage)) = local_fit(&s, &t) {
            let e = f64::from(vi) - predicted;
            sum += e * e / (1.0 + leverage.max(0.0));
            used += 1;
        }
    }
    if used == 0 {
        return 0.0;
    }
    finite_f32((sum / used as f64).sqrt())
}

/// The least-squares fit at `x = 0` of a quadratic, else a line, else a constant, from the moments
/// `s[k] = Σ x^k` and `t[k] = Σ x^k · v`: the prediction and its leverage (its variance over the
/// noise's). `None` without points.
fn local_fit(s: &[f64; 5], t: &[f64; 3]) -> Option<(f64, f64)> {
    if s[0] < 1.0 {
        return None;
    }
    // Quadratic, by Cramer's rule on [[s0, s1, s2], [s1, s2, s3], [s2, s3, s4]].
    let c00 = s[2] * s[4] - s[3] * s[3];
    let det3 = s[0] * c00 - s[1] * (s[1] * s[4] - s[3] * s[2]) + s[2] * (s[1] * s[3] - s[2] * s[2]);
    let scale3 = s[0] * s[2] * s[4];
    if s[0] >= 3.0 && scale3 > 0.0 && det3 > 1e-6 * scale3 {
        let num = t[0] * c00 - s[1] * (t[1] * s[4] - s[3] * t[2]) + s[2] * (t[1] * s[3] - s[2] * t[2]);
        return Some((num / det3, c00 / det3));
    }
    let det2 = s[0] * s[2] - s[1] * s[1];
    let scale2 = s[0] * s[2];
    if s[0] >= 2.0 && scale2 > 0.0 && det2 > 1e-6 * scale2 {
        return Some(((s[2] * t[0] - s[1] * t[1]) / det2, s[2] / det2));
    }
    Some((t[0] / s[0], 1.0 / s[0]))
}

/// The RPM link of a component: η² over the RPM bins, less the noise level, rescaled to 0..1.
fn rpm_link(c: &Component, t: &Track, s1: &[f64], s2: &[f64], bin_n: &[usize], n: usize) -> f32 {
    let nf = n as f64;
    let bins = bin_n.len();
    let (mut num, mut den) = (0.0f64, 0.0f64);
    for (k, &i) in c.pixels.iter().enumerate() {
        let s = s1[i];
        let total = s * s / nf;
        den += (s2[i] - total).max(0.0);
        let mut between = 0.0f64;
        for (b, &nb) in bin_n.iter().enumerate() {
            if nb > 0 {
                let sb = t.bin_sums[k * bins + b];
                between += sb * sb / nb as f64;
            }
        }
        num += (between - total).max(0.0);
    }
    let eta2 = if den > VAR_EPS {
        (num / den).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let used = bin_n.iter().filter(|&&nb| nb > 0).count();
    let null = used.saturating_sub(1) as f64 / n.saturating_sub(1).max(1) as f64;
    if null >= 1.0 {
        return 0.0;
    }
    finite_f32(((eta2 - null) / (1.0 - null)).clamp(0.0, 1.0))
}

/// Fits one component (see the module docs), in 4K px.
fn fit(c: &Component, w: usize, origin: (f32, f32), pps: f32, p: &LearnParams) -> GaugeShape {
    let (bx0, by0, bx1, by1) = trimmed_bounds(c, w);
    let (bw, bh) = ((bx1 + 1 - bx0) as f32, (by1 + 1 - by0) as f32);
    let (cx, cy) = (bx0 as f32 + 0.5 * bw, by0 as f32 + 0.5 * bh);
    let r = 0.25 * (bw + bh);
    let corner = (0.5 * bw.min(bh)).floor().max(1.0);
    let (mut area, mut in_disc, mut in_corners) = (0usize, 0usize, 0usize);
    for &i in &c.pixels {
        let (x, y) = (i % w, i / w);
        if !((bx0..=bx1).contains(&x) && (by0..=by1).contains(&y)) {
            continue;
        }
        area += 1;
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        if (fx - cx).powi(2) + (fy - cy).powi(2) <= r * r {
            in_disc += 1;
        }
        let dx = (fx - bx0 as f32).min(bx1 as f32 + 1.0 - fx);
        let dy = (fy - by0 as f32).min(by1 as f32 + 1.0 - fy);
        if dx < corner && dy < corner {
            in_corners += 1;
        }
    }
    let (area, in_disc, in_corners) = (area as f32, in_disc as f32, in_corners as f32);
    let iou = finite_or(in_disc / (area + PI * r * r - in_disc), 0.0);
    let (ox, oy) = origin;
    let (lo, hi) = p.circle_aspect;
    if (lo..=hi).contains(&(bw / bh)) && iou >= p.circle_fill_min {
        return GaugeShape::Circle {
            cx: ox + cx * pps,
            cy: oy + cy * pps,
            r: r * pps,
        };
    }
    let (x0, y0) = (ox + bx0 as f32 * pps, oy + by0 as f32 * pps);
    let (ww, hh) = (bw * pps, bh * pps);
    let empty = finite_or(1.0 - in_corners / (4.0 * corner * corner), 0.0).clamp(0.0, 1.0);
    let radius = 0.5 * ww.min(hh) * finite_or((empty / (1.0 - 0.25 * PI)).sqrt(), 0.0).min(1.0);
    GaugeShape::round_rect(x0, y0, x0 + ww, y0 + hh, radius)
}

/// A component's bounds in samples (inclusive), without end rows and columns that hold under
/// [`TRIM_FRAC`] of its busiest row or column.
fn trimmed_bounds(c: &Component, w: usize) -> (usize, usize, usize, usize) {
    let mut cols = vec![0u32; c.x1 + 1 - c.x0];
    let mut rows = vec![0u32; c.y1 + 1 - c.y0];
    for &i in &c.pixels {
        if let Some(n) = cols.get_mut((i % w).saturating_sub(c.x0)) {
            *n += 1;
        }
        if let Some(n) = rows.get_mut((i / w).saturating_sub(c.y0)) {
            *n += 1;
        }
    }
    let (x0, x1) = trim(&cols);
    let (y0, y1) = trim(&rows);
    (c.x0 + x0, c.y0 + y0, c.x0 + x1, c.y0 + y1)
}

/// First and last index whose count reaches [`TRIM_FRAC`] of the largest.
fn trim(counts: &[u32]) -> (usize, usize) {
    let max = counts.iter().copied().max().unwrap_or(0) as f32;
    let keep = |&n: &u32| n > 0 && n as f32 >= TRIM_FRAC * max;
    let lo = counts.iter().position(keep).unwrap_or(0);
    let hi = counts.iter().rposition(keep).unwrap_or(lo);
    (lo, hi.max(lo))
}

/// Morphological close with a `(2r + 1)²` square; out-of-window samples never erode.
fn close(mask: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    let d = box_pass(&box_pass(mask, w, h, r, true, false), w, h, r, false, false);
    box_pass(&box_pass(&d, w, h, r, true, true), w, h, r, false, true)
}

/// One separable pass of a square dilation (`erode` false) or erosion along rows or columns.
fn box_pass(src: &[bool], w: usize, h: usize, r: usize, rows: bool, erode: bool) -> Vec<bool> {
    let (lines, len, step, line_step) = if rows { (h, w, 1, w) } else { (w, h, w, 1) };
    let mut out = vec![false; src.len()];
    let mut prefix = vec![0u32; len + 1];
    for line in 0..lines {
        let base = line * line_step;
        let mut acc = 0u32;
        for (i, slot) in prefix.iter_mut().skip(1).enumerate() {
            acc += u32::from(src[base + i * step]);
            *slot = acc;
        }
        for i in 0..len {
            let (lo, hi) = (i.saturating_sub(r), (i + r).min(len - 1));
            let count = prefix[hi + 1] - prefix[lo];
            out[base + i * step] = if erode {
                count as usize == hi + 1 - lo
            } else {
                count > 0
            };
        }
    }
    out
}

/// Fills every background region the window's border cannot reach (4-connected).
fn fill_holes(mask: &mut [bool], w: usize, h: usize) {
    let mut outside = vec![false; mask.len()];
    let mut stack = Vec::new();
    let seed = |i: usize, outside: &mut [bool], stack: &mut Vec<usize>| {
        if !mask[i] && !outside[i] {
            outside[i] = true;
            stack.push(i);
        }
    };
    for x in 0..w {
        seed(x, &mut outside, &mut stack);
        seed((h - 1) * w + x, &mut outside, &mut stack);
    }
    for y in 0..h {
        seed(y * w, &mut outside, &mut stack);
        seed(y * w + w - 1, &mut outside, &mut stack);
    }
    while let Some(i) = stack.pop() {
        let (x, y) = (i % w, i / w);
        let mut visit = |j: usize| {
            if !mask[j] && !outside[j] {
                outside[j] = true;
                stack.push(j);
            }
        };
        if x > 0 {
            visit(i - 1);
        }
        if x + 1 < w {
            visit(i + 1);
        }
        if y > 0 {
            visit(i - w);
        }
        if y + 1 < h {
            visit(i + w);
        }
    }
    for (m, &o) in mask.iter_mut().zip(&outside) {
        if !o {
            *m = true;
        }
    }
}

/// 8-connected components of the mask: the label of every sample (0 for none) and the components.
fn components(mask: &[bool], w: usize, h: usize) -> (Vec<u32>, Vec<Component>) {
    let mut labels = vec![0u32; mask.len()];
    let mut comps = Vec::new();
    let mut stack = Vec::new();
    for (start, &on) in mask.iter().enumerate() {
        if !on || labels[start] != 0 {
            continue;
        }
        let label = comps.len() as u32 + 1;
        let mut c = Component {
            label,
            pixels: Vec::new(),
            x0: usize::MAX,
            y0: usize::MAX,
            x1: 0,
            y1: 0,
        };
        labels[start] = label;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            c.pixels.push(i);
            c.x0 = c.x0.min(x);
            c.y0 = c.y0.min(y);
            c.x1 = c.x1.max(x);
            c.y1 = c.y1.max(y);
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let j = ny * w + nx;
                    if mask[j] && labels[j] == 0 {
                        labels[j] = label;
                        stack.push(j);
                    }
                }
            }
        }
        comps.push(c);
    }
    (labels, comps)
}

/// The value at quantile `q` (nearest rank); 0 for none.
fn percentile(vals: &[f32], q: f32) -> f32 {
    if vals.is_empty() {
        return 0.0;
    }
    let mut v = vals.to_vec();
    let k = ((((v.len() - 1) as f32) * q.clamp(0.0, 1.0)).round() as usize).min(v.len() - 1);
    let (_, x, _) = v.select_nth_unstable_by(k, f32::total_cmp);
    finite_or(*x, 0.0)
}

/// The median (upper of the two middle values), reordering `buf`; 0 for none.
fn median(buf: &mut [f32]) -> f32 {
    if buf.is_empty() {
        return 0.0;
    }
    let mid = buf.len() / 2;
    let (_, x, _) = buf.select_nth_unstable_by(mid, f32::total_cmp);
    finite_or(*x, 0.0)
}

/// A captured luminance made safe: non-finite is 0, the rest clamped to `0..=LUMA_MAX`.
fn clean(x: f32) -> f32 {
    if x.is_finite() {
        x.clamp(0.0, LUMA_MAX)
    } else {
        0.0
    }
}

fn finite_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

fn finite_f32(v: f64) -> f32 {
    finite_or(v as f32, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4K px per sample of every test capture.
    const PPS: f32 = 2.0;
    /// Top-left of the test window in 4K px.
    const ORIGIN: (f32, f32) = (1600.0, 1380.0);
    /// Test window in samples (800 x 440 4K px).
    const W: usize = 400;
    const H: usize = 220;
    /// The two dials of the reference scene: centre and radius in 4K px, and full-scale RPM.
    const DIAL_A: (f32, f32, f32) = (1820.0, 1590.0, 120.0);
    const DIAL_B: (f32, f32, f32) = (2120.0, 1590.0, 120.0);

    /// xorshift64: deterministic noise with no dependency.
    struct Rng(u64);

    impl Rng {
        fn unit(&mut self) -> f32 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            (x >> 40) as f32 / (1u64 << 24) as f32
        }

        fn signed(&mut self) -> f32 {
            self.unit() * 2.0 - 1.0
        }
    }

    /// Box-filtered coverage of a signed distance (4K px) at one sample.
    fn cov(d: f32) -> f32 {
        (0.5 - d / PPS).clamp(0.0, 1.0)
    }

    fn rect_sdf(x: f32, y: f32, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> f32 {
        (x0 - x).max(x - x1).max(y0 - y).max(y - y1)
    }

    #[derive(Clone, Copy)]
    enum Item {
        /// A round dial: lit bezel, a 270° scale arc, hub, and a needle that sweeps with the RPM.
        Dial { cx: f32, cy: f32, r: f32, full: f32 },
        /// A static lit badge.
        Logo((f32, f32, f32, f32)),
        /// A TFT bar graph: a dim panel whose bar lights from the left with the RPM.
        Bar((f32, f32, f32, f32)),
    }

    impl Item {
        fn dial((cx, cy, r): (f32, f32, f32), full: f32) -> Self {
            Self::Dial { cx, cy, r, full }
        }

        fn luma(&self, x: f32, y: f32, rpm: f32) -> f32 {
            match *self {
                Self::Dial { cx, cy, r, full } => {
                    let (dx, dy) = (x - cx, y - cy);
                    let rho = dx.hypot(dy);
                    if rho > r + 2.0 * PPS {
                        return 0.0;
                    }
                    let mut l = 0.55 * cov((rho - 0.965 * r).abs() - 0.035 * r);
                    let ang = dy.atan2(dx).to_degrees().rem_euclid(360.0);
                    if !(45.0..135.0).contains(&ang) {
                        l = l.max(0.5 * cov((rho - 0.84 * r).abs() - 0.04 * r));
                    }
                    l = l.max(0.7 * cov(rho - 0.1 * r));
                    let phi = (135.0 + 270.0 * (rpm / full).clamp(0.0, 1.0)).to_radians();
                    let (ux, uy) = (phi.cos(), phi.sin());
                    let t = (dx * ux + dy * uy).clamp(0.0, 0.9 * r);
                    l.max(0.95 * cov((dx - t * ux).hypot(dy - t * uy) - 3.0))
                }
                Self::Logo(rect) => 0.9 * cov(rect_sdf(x, y, rect)),
                Self::Bar((x0, y0, x1, y1)) => {
                    let panel = 0.22 * cov(rect_sdf(x, y, (x0, y0, x1, y1)));
                    let (ix0, ix1) = (x0 + 4.0, x1 - 4.0);
                    let lit = ix0 + (ix1 - ix0) * (rpm / 7000.0).clamp(0.0, 1.0);
                    panel.max(0.9 * cov(rect_sdf(x, y, (ix0, y0 + 4.0, lit, y1 - 4.0))))
                }
            }
        }
    }

    /// A throttle blip: idle up to `hi` and back over `n` frames.
    fn blip(n: usize, lo: f32, hi: f32) -> Vec<f32> {
        (0..n)
            .map(|f| lo + (hi - lo) * (PI * f as f32 / (n - 1) as f32).sin())
            .collect()
    }

    /// Renders the frames: a dim background, a brighter static cowl band 24 px wide around the
    /// window's edge, the items, ±0.01 noise, and the whole view shifted by up to `jitter` px per
    /// axis per frame.
    fn render(w: usize, h: usize, items: &[Item], rpm: &[f32], jitter: f32, seed: u64) -> Vec<f32> {
        let mut rng = Rng(seed);
        let (ox, oy) = ORIGIN;
        let (ww, hh) = (w as f32 * PPS, h as f32 * PPS);
        let mut out = Vec::with_capacity(rpm.len() * w * h);
        for &r in rpm {
            let (jx, jy) = (rng.signed() * jitter, rng.signed() * jitter);
            for y in 0..h {
                for x in 0..w {
                    let px = ox + (x as f32 + 0.5) * PPS - jx;
                    let py = oy + (y as f32 + 0.5) * PPS - jy;
                    let edge = (px - ox).min(ox + ww - px).min(py - oy).min(oy + hh - py);
                    let mut l = 0.03 + 0.09 * cov(edge - 24.0);
                    for it in items {
                        l = l.max(it.luma(px, py, r));
                    }
                    out.push((l + 0.01 * rng.signed()).max(0.0));
                }
            }
        }
        out
    }

    fn run(w: usize, h: usize, luma: &[f32], rpm: &[f32]) -> Result<Learned, LearnError> {
        let frames = Frames {
            w,
            h,
            luma,
            rpm,
            origin: ORIGIN,
            px_per_sample: PPS,
        };
        learn(&frames, &LearnParams::default())
    }

    fn two_dials() -> Vec<Item> {
        vec![Item::dial(DIAL_A, 8000.0), Item::dial(DIAL_B, 9000.0)]
    }

    fn circles(l: &Learned) -> Vec<(f32, f32, f32)> {
        l.stencil
            .shapes()
            .iter()
            .filter_map(|s| match *s {
                GaugeShape::Circle { cx, cy, r } => Some((cx, cy, r)),
                _ => None,
            })
            .collect()
    }

    /// Both dials found as circles within 10% of their radius in centre and radius.
    fn assert_two_dials(l: &Learned) {
        assert_eq!(l.stencil.shapes().len(), 2, "{l:?}");
        let found = circles(l);
        assert_eq!(found.len(), 2, "{l:?}");
        for (tx, ty, tr) in [DIAL_A, DIAL_B] {
            let near = found.iter().find(|&&(cx, cy, _)| (cx - tx).hypot(cy - ty) < 0.1 * tr);
            let Some(&(_, _, r)) = near else {
                panic!("no circle near ({tx}, {ty}): {l:?}");
            };
            assert!((r - tr).abs() < 0.1 * tr, "radius {r} vs {tr}");
        }
    }

    fn assert_finite(l: &Learned) {
        for v in [l.margin_px, l.confidence, l.cowl_luma, l.jitter_px, l.recess_px] {
            assert!(v.is_finite(), "{l:?}");
        }
        assert!(l.stencil.shapes().iter().all(GaugeShape::is_valid), "{l:?}");
    }

    #[test]
    fn two_round_dials_become_two_circles() {
        let rpm = blip(90, 800.0, 7000.0);
        let luma = render(W, H, &two_dials(), &rpm, 0.0, 0x9E37_79B9_7F4A_7C15);
        let l = run(W, H, &luma, &rpm).unwrap();
        assert_two_dials(&l);
        assert_finite(&l);
        assert!((l.cowl_luma - 0.12).abs() < 0.01, "cowl {}", l.cowl_luma);
        assert!(l.confidence >= 0.6 && l.reason.is_none(), "{l:?}");
        // The needles move the centroids, but with the RPM: that is not camera jitter.
        assert!(l.jitter_px < 0.5, "jitter {}", l.jitter_px);
        assert!(l.margin_px >= 12.0 && l.margin_px < 13.0, "margin {}", l.margin_px);
    }

    #[test]
    fn a_tft_bar_graph_becomes_one_round_rect() {
        let rpm = blip(90, 800.0, 7000.0);
        let bar = (1660.0, 1540.0, 2340.0, 1640.0);
        let luma = render(W, H, &[Item::Bar(bar)], &rpm, 0.0, 0x2545_F491_4F6C_DD1D);
        let l = run(W, H, &luma, &rpm).unwrap();
        assert_finite(&l);
        assert_eq!(l.stencil.shapes().len(), 1, "{l:?}");
        let GaugeShape::RoundRect { x0, y0, x1, y1, r } = l.stencil.shapes()[0] else {
            panic!("not a round rect: {l:?}");
        };
        // The lit bar is inset 4 px in the panel and its last few percent light only at the peak.
        let tol = 20.0;
        assert!(
            (x0 - (bar.0 + 4.0)).abs() < tol && (x1 - (bar.2 - 4.0)).abs() < tol,
            "x {x0}..{x1}"
        );
        assert!(
            (y0 - (bar.1 + 4.0)).abs() < tol && (y1 - (bar.3 - 4.0)).abs() < tol,
            "y {y0}..{y1}"
        );
        assert!(r < 0.25 * (y1 - y0), "corner {r}");
        assert!(l.confidence >= 0.6, "{l:?}");
    }

    #[test]
    fn constant_or_narrow_rpm_is_refused_or_weak() {
        let rpm = vec![2000.0; 90];
        let luma = render(W, H, &two_dials(), &rpm, 0.0, 7);
        assert!(matches!(
            run(W, H, &luma, &rpm),
            Err(LearnError::RpmRangeTooSmall { .. })
        ));

        let rpm = blip(90, 800.0, 2400.0);
        let luma = render(W, H, &two_dials(), &rpm, 0.0, 8);
        let l = run(W, H, &luma, &rpm).unwrap();
        assert_finite(&l);
        assert!(l.confidence < 0.6, "{l:?}");
        assert_eq!(l.reason, Some(Weakness::NarrowRpmRange));
    }

    #[test]
    fn a_static_logo_is_not_a_gauge() {
        let rpm = blip(90, 800.0, 7000.0);
        let logo = (1930.0, 1740.0, 2010.0, 1780.0);
        let mut items = two_dials();
        items.push(Item::Logo(logo));
        let luma = render(W, H, &items, &rpm, 0.0, 0xDEAD_BEEF_CAFE_F00D);
        let l = run(W, H, &luma, &rpm).unwrap();
        assert_two_dials(&l);
        let (lx, ly) = (0.5 * (logo.0 + logo.2), 0.5 * (logo.1 + logo.3));
        assert!(l.stencil.distance(lx, ly) > 0.0, "the logo is covered: {l:?}");
    }

    #[test]
    fn camera_jitter_shows_in_the_margin() {
        let rpm = blip(90, 800.0, 7000.0);
        // ±2 px uniform per axis: sigma 4 / sqrt(12) = 1.15 px.
        let luma = render(W, H, &two_dials(), &rpm, 2.0, 0x0123_4567_89AB_CDEF);
        let l = run(W, H, &luma, &rpm).unwrap();
        assert_two_dials(&l);
        assert_finite(&l);
        assert!((0.7..1.8).contains(&l.jitter_px), "jitter {}", l.jitter_px);
        assert!(
            (l.margin_px - (12.0 + 2.0 * l.jitter_px)).abs() < 1e-4,
            "margin {}",
            l.margin_px
        );
        assert!(l.margin_px > 13.4, "margin {}", l.margin_px);
    }

    #[test]
    fn bad_input_is_an_error() {
        let (w, h) = (40, 30);
        let rpm = blip(29, 800.0, 7000.0);
        let luma = vec![0.1; 29 * w * h];
        assert_eq!(
            run(w, h, &luma, &rpm),
            Err(LearnError::TooFewFrames { frames: 29, min: 30 })
        );

        let rpm = blip(40, 800.0, 7000.0);
        let luma = vec![0.1; 40 * w * h - 1];
        assert!(matches!(run(w, h, &luma, &rpm), Err(LearnError::LengthMismatch { .. })));
        let luma = vec![0.1; 41 * w * h];
        assert!(matches!(run(w, h, &luma, &rpm), Err(LearnError::LengthMismatch { .. })));

        assert!(matches!(run(0, h, &[], &rpm), Err(LearnError::WindowTooSmall { .. })));

        let luma = vec![0.1; 40 * w * h];
        let mut bad_rpm = rpm.clone();
        bad_rpm[5] = f32::NAN;
        assert_eq!(run(w, h, &luma, &bad_rpm), Err(LearnError::BadRpm { frame: 5 }));

        let frames = Frames {
            w,
            h,
            luma: &luma,
            rpm: &rpm,
            origin: ORIGIN,
            px_per_sample: f32::NAN,
        };
        assert_eq!(learn(&frames, &LearnParams::default()), Err(LearnError::BadGeometry));

        // Valid, but nothing in it: a flat grey window.
        assert_eq!(run(w, h, &luma, &rpm), Err(LearnError::NoGauge));
    }

    /// The mean of a search window over a dial (100 px in radius, its top at y 300), whose rows above
    /// it have the luminance `row(y)`: 3 px samples, with the detail of a cowl in them.
    fn window(row: impl Fn(f32) -> f32) -> (Vec<f32>, usize, (f32, f32, f32, f32)) {
        let (w, h) = (200, 180);
        let mean = (0..w * h)
            .map(|i| {
                let level = row((i / w) as f32 * 3.0 + 1.5);
                if i % 3 == 0 {
                    0.6 * level
                } else {
                    level
                }
            })
            .collect();
        (mean, w, (200.0, 300.0, 400.0, 500.0))
    }

    #[test]
    fn a_dark_recess_over_the_dials_ends_at_its_cowl() {
        // As over the Alpine A110's rev counter: 80 px of black, then the cowl, and a bright line of
        // trim that slants through the black.
        let recess = |y: f32| if y >= 220.0 { 0.0009 } else { 0.05 };
        for light in [4.0, 2.0, 1.0, 0.5, 0.2, 0.1, 0.05] {
            let (mut mean, w, dial) = window(|y| light * recess(y));
            for r in 75..95 {
                let at = r * w + 85 + r - 75;
                mean[at..at + 4].fill(0.3 * light);
            }
            let found = recess_over(dial, &mean, w, (0.0, 0.0), 3.0);
            assert!((found - 80.0).abs() <= 3.0, "{found} px at {light} times the light");
        }
        for (what, row) in [
            (
                "the shade under a hood",
                (|y| 0.8 * (1.0 - y / 300.0).max(0.02)) as fn(f32) -> f32,
            ),
            ("a gap over the dial", |y| if y >= 280.0 { 0.0009 } else { 0.05 }),
            ("a cabin at night", |_| 0.0002),
            ("a dim cowl", |y| if y >= 220.0 { 0.009 } else { 0.05 }),
            ("a recess higher than any", |y| if y >= 150.0 { 0.0009 } else { 0.05 }),
        ] {
            let (mean, w, dial) = window(row);
            assert_eq!(recess_over(dial, &mean, w, (0.0, 0.0), 3.0), 0.0, "{what}");
        }
        // Nothing a caller passes makes it fail.
        let (mean, w, dial) = window(recess);
        for (dial, mean, w, origin, pps) in [
            ((f32::NAN, 300.0, 400.0, 500.0), &mean[..], w, (0.0, 0.0), 3.0),
            ((200.0, 500.0, 400.0, 300.0), &mean[..], w, (0.0, 0.0), 3.0),
            ((9e8, 300.0, 9.1e8, 500.0), &mean[..], w, (0.0, 0.0), 3.0),
            (dial, &mean[..], w, (0.0, f32::INFINITY), 3.0),
            (dial, &mean[..], w, (0.0, 400.0), 3.0),
            (dial, &mean[..], w, (0.0, 0.0), 0.0),
            (dial, &mean[..], 0, (0.0, 0.0), 3.0),
            (dial, &mean[..500], w, (0.0, 0.0), 3.0),
            (dial, &[], w, (0.0, 0.0), 3.0),
        ] {
            assert_eq!(
                recess_over(dial, mean, w, origin, pps),
                0.0,
                "{dial:?} {origin:?} {pps}"
            );
        }
    }

    #[test]
    fn a_learn_measures_the_recess_over_the_tallest_dial() {
        let rpm = blip(60, 800.0, 7000.0);
        let mut luma = render(W, H, &two_dials(), &rpm, 0.0, 21);
        assert_eq!(
            run(W, H, &luma, &rpm).unwrap().recess_px,
            0.0,
            "a cowl down to the dials"
        );
        // The window over both dials black, from 60 px above their tops (y 1470).
        let row = |y: f32| ((y - ORIGIN.1) / PPS) as usize;
        for frame in luma.chunks_exact_mut(W * H) {
            for v in &mut frame[row(1410.0) * W..row(1466.0) * W] {
                *v = 0.001;
            }
        }
        let learned = run(W, H, &luma, &rpm).unwrap();
        assert_two_dials(&learned);
        assert!((learned.recess_px - 60.0).abs() < 10.0, "{learned:?}");
    }

    #[test]
    fn hostile_values_stay_finite() {
        let rpm = blip(60, 800.0, 7000.0);
        let mut luma = render(W, H, &two_dials(), &rpm, 0.0, 99);
        for (i, v) in luma.iter_mut().enumerate() {
            match i % 9973 {
                0 => *v = f32::NAN,
                1 => *v = f32::INFINITY,
                2 => *v = -1e30,
                3 => *v = 1e30,
                _ => {}
            }
        }
        let l = run(W, H, &luma, &rpm).unwrap();
        assert_finite(&l);
        assert_two_dials(&l);

        let silly = LearnParams {
            min_rpm_range: f32::NAN,
            emissive_weight: -1.0,
            activity_weight: f32::INFINITY,
            threshold_frac: 7.0,
            close_px: f32::NAN,
            circle_aspect: (f32::NAN, -2.0),
            min_rpm_link: f32::NAN,
            ..LearnParams::default()
        };
        assert_eq!(silly.sanitized(), LearnParams::default());
    }

    #[test]
    #[ignore = "timing: run with --release"]
    fn ninety_frames_of_a_downscaled_window_are_fast() {
        let (w, h) = (425, 275);
        let rpm = blip(90, 800.0, 7000.0);
        let luma = render(w, h, &two_dials(), &rpm, 1.0, 5);
        let t = std::time::Instant::now();
        let l = run(w, h, &luma, &rpm).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        println!("learn: {ms:.1} ms, {l:?}");
        assert_two_dials(&l);
        assert!(ms < 100.0, "{ms:.1} ms");
    }
}
