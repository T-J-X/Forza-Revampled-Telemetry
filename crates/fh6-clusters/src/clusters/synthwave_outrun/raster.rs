//! Scan-line coordinates relative to the horizon of the R4 tube.
//! Heights are optical pixels in the 4K composition. A slat owns an
//! integral number of scans even where the hood needs a shorter pitch.

use super::SLATS;
use fh6_kit::math::finite_or;

pub const PITCH: f32 = 4.;

/// Place an edge on the raster. Round halves towards the following line
/// on both sides of zero, like the board's snap function.
pub fn snap(y: f32) -> f32 {
    (finite_or(y, 0.) / PITCH + 0.5).floor() * PITCH
}

/// Two adjacent scans share the original light. The first moment of that
/// pair preserves the position of the road line as well as its brightness.
pub fn scan_pair(y: f32) -> [(f32, f32); 2] {
    let lines = finite_or(y, 0.) / PITCH;
    let low = lines.floor();
    let share = lines - low;
    [(low * PITCH, 1. - share), ((low + 1.) * PITCH, share)]
}

/// The endpoints are the two edges of the lit scans, from the horizon up.
#[derive(Debug, Clone, Copy)]
pub struct Slat {
    pub top: f32,
    pub bottom: f32,
    /// On the large tube the white ends occupy a second scan. The
    /// pink centre keeps its four-pixel stroke underneath both ends.
    pub tip_bottom: f32,
    pub half_width: f32,
    pub tip: f32,
}

/// Index zero is the first slat above the horizon. Take the chord at the
/// lower edge, including the unbroken top slat at the shift.
pub fn slat(k: usize, hood: bool, held: bool) -> Slat {
    debug_assert!(k < SLATS);
    let scans = if hood { (k + 1) * 2 + 1 } else { (k + 1) * 3 };
    let top = -PITCH * scans as f32;
    let bottom = top + if hood || k < 7 { PITCH } else { 2. * PITCH };
    let radius = if hood { 116. } else { 168. };
    let half_width = (radius * radius - bottom * bottom).max(0.).sqrt().round();
    let mut tip = match k {
        0..=6 => 19.,
        7..=9 => 30.,
        13 if hood => 6.,
        13 => 11.,
        _ => (half_width * 0.42).floor().min(40.),
    };
    if held && k >= 10 {
        tip = (tip * 0.68).floor().max(6.);
    }
    Slat {
        top,
        bottom,
        tip_bottom: if !hood && k < 7 { bottom + PITCH } else { bottom },
        half_width,
        tip,
    }
}

/// The warning uses two bright bands, separated by one full scan.
/// Its 24 px envelope spans six scans and sits one scan clear of
/// the last slat. Neither revs nor a reflection take this clock.
pub fn cap(hood: bool) -> [[f32; 4]; 2] {
    let dome = slat(SLATS - 1, hood, false);
    let lower = dome.top - PITCH - 10.;
    [lower - PITCH - 10., lower].map(|y| [-19., y, 38., 10.])
}

/// Phosphor drive for the lit part of the tube. The entire disc is
/// steady during limiter dips. Only the small cap takes the clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    pub count: usize,
    pub shift: bool,
    pub held: bool,
    pub reading_only: bool,
    pub gain: f32,
}

impl Beam {
    pub fn from_rev(rev: &super::RevStaging) -> Self {
        let count = rev.lit_slats();
        let gain = if rev.limiter {
            0.60
        } else if rev.shift {
            1.
        } else if rev.reading_only || count <= 1 {
            0.195
        } else {
            0.55
        };
        Self {
            count,
            shift: rev.shift,
            held: rev.limiter,
            reading_only: rev.reading_only,
            gain,
        }
    }

    /// A steady horizon identifies a held limiter even when the cap
    /// is in its dark phase. Both large faces use the eight-pixel rule.
    pub fn horizon(self, hood: bool) -> Option<[f32; 4]> {
        let radius = if hood { 116. } else { 168. };
        self.held.then_some([-radius, -4., 2. * radius, 8.])
    }

    /// Suppress both the colour and the extra scan of every tip in the
    /// unstaged reading. The top-gear disc inherits the same sunset inks.
    pub fn bar(self, k: usize, hood: bool) -> Slat {
        let mut bar = slat(k, hood, self.held);
        if self.reading_only {
            bar.tip = 0.;
            bar.tip_bottom = bar.bottom;
        }
        bar
    }

    pub fn ink(self, k: usize) -> [fh6_kit::Color; 2] {
        use fh6_kit::Color;
        const SUN: [u32; SLATS] = [
            0xfa318a, 0xfc3d84, 0xff4b83, 0xff5779, 0xff626d, 0xff7066, 0xff7a60, 0xff855a, 0xff8d58, 0xff9852,
            0xffa54f, 0xffad47, 0xffb747, 0xffbd52,
        ];
        let tip = match k {
            0..=6 => 0xf4f1e9,
            7..=9 => 0x5eff97,
            _ => 0xfc533a,
        };
        let mut core = SUN[k];
        if self.held {
            if k == SLATS - 1 {
                core = 0xebe5ba
            }
        } else if self.shift && k >= 11 {
            core = [0xffe9a9, 0xfff8ce, 0xfffcec][k - 11];
        }
        let tip = if self.reading_only { core } else { tip };
        [core, tip].map(|value| {
            let c = Color::rgb_u32(value);
            if k < self.count {
                c.intensity(self.gain)
            } else {
                c.with_alpha(0.12)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_handles_negative_heights_and_line_boundaries() {
        for (offset, expected) in [
            (-10., -8.),
            (-6.5, -8.),
            (-2., 0.),
            (1.75, 0.),
            (2., 4.),
            (6., 8.),
            (f32::NAN, 0.),
            (f32::INFINITY, 0.),
        ] {
            assert_eq!(snap(offset), expected);
            assert_eq!(snap(snap(offset)), expected);
        }
    }

    #[test]
    fn cross_lines_conserve_light_and_position_through_the_seam() {
        for i in -4096..=4096 {
            let y = i as f32 / 16.;
            let [(a, wa), (b, wb)] = scan_pair(y);
            assert_eq!(a % PITCH, 0.);
            assert_eq!(b - a, PITCH);
            assert!((a..=b).contains(&y));
            assert!((0.0..=1.0).contains(&wa));
            assert!((0.0..=1.0).contains(&wb));
            assert_eq!(wa + wb, 1.);
            assert_eq!(a * wa + b * wb, y);
        }
        assert_eq!(scan_pair(f32::NAN), [(0., 1.), (4., 0.)]);
    }

    #[test]
    fn every_slat_and_gap_is_a_whole_scan_in_both_apertures() {
        for hood in [false, true] {
            let mut lower = 0.;
            let mut last_chord = f32::INFINITY;
            for k in 0..SLATS {
                let bar = slat(k, hood, false);
                let hold = slat(k, hood, true);
                let pitch = if hood && k >= 1 { 8. } else { 12. };
                assert_eq!(lower - bar.top, pitch);
                assert_eq!(bar.top, snap(bar.top));
                assert_eq!(bar.bottom, snap(bar.bottom));
                assert_eq!(bar.bottom - bar.top, if hood || k < 7 { 4. } else { 8. });
                assert_eq!(bar.tip_bottom, snap(bar.tip_bottom));
                assert_eq!(bar.tip_bottom - bar.top, if hood { 4. } else { 8. });
                assert!(lower - bar.tip_bottom >= PITCH);
                assert_eq!(hold.tip_bottom, bar.tip_bottom);
                assert!(bar.half_width <= last_chord);
                assert!(hold.tip > 0. && hold.tip <= bar.tip);
                assert_eq!(hold.top, bar.top);
                assert_eq!(hold.bottom, bar.bottom);
                assert_eq!(hold.half_width, bar.half_width);
                if k == SLATS - 1 {
                    // The full chord stays wider than the separate cap.
                    assert!(bar.half_width - bar.tip > 19.);
                }
                lower = bar.top;
                last_chord = bar.half_width;
            }
            assert_eq!(lower, if hood { -116. } else { -168. });
        }
    }

    #[test]
    fn two_light_bands_use_exactly_six_scans_clear_of_the_sun() {
        for hood in [true, false] {
            let last = slat(13, hood, false);
            let [a, b] = cap(hood);
            let top = if hood { -144. } else { -196. };
            assert_eq!(a, [-19., top, 38., 10.]);
            assert_eq!(b, [-19., top + 14., 38., 10.]);
            assert_eq!(b[1] - a[1] - a[3], PITCH);
            assert_eq!(last.top - b[1] - b[3], PITCH);
            assert_eq!(b[1] + b[3] - a[1], 6. * PITCH);
            assert!(last.half_width - last.tip > a[2] * 0.5);
            assert_eq!(a[2] * a[3] + b[2] * b[3], 760.);
        }
    }

    #[test]
    fn a_complete_disc_has_a_clear_step_and_does_not_pulse_with_the_cap() {
        use super::super::RevStaging;
        use fh6_kit::Signals;
        let mut s = Signals {
            race_on: true,
            idle_rpm: 900.,
            shift_rpm: 8200.,
            limiter_rpm: 8600.,
            rpm: 900.,
            ..Signals::default()
        };
        let mut rev = RevStaging::default();
        let mut sample = |sig: &Signals| {
            rev.update(sig, 0.75, 120.);
            Beam::from_rev(&rev)
        };
        let rest = sample(&s);
        assert_eq!(rest.count, 1);
        assert!(rest.ink(0)[1].luminance() <= 0.20);
        s.rpm = 8180.;
        let early = sample(&s);
        assert_eq!(early.count, 13);
        for k in 0..13 {
            assert!(early.ink(k).iter().all(|c| c.luminance() <= 0.50));
        }
        s.rpm = 8200.;
        let shift = sample(&s);
        assert!(shift.shift && !shift.held && shift.count == 14);
        s.rpm = 8600.;
        s.limiter_held = true;
        s.on_limiter = true;
        let cut = sample(&s);
        assert_eq!(cut.gain, 0.60);
        s.rpm = 8000.;
        s.on_limiter = false;
        assert_eq!(cut, sample(&s));
        for hood in [false, true] {
            let r = if hood { 116. } else { 168. };
            assert!(early.horizon(hood).is_none());
            assert!(shift.horizon(hood).is_none());
            assert_eq!(cut.horizon(hood), Some([-r, -4., 2. * r, 8.]));
            let sum = |state: Beam| {
                (0..state.count)
                    .map(|k| {
                        let sl = slat(k, hood, state.held);
                        let [base, tip] = state.ink(k).map(|c| c.luminance());
                        let body = (sl.bottom - sl.top) * (sl.half_width - sl.tip) * base;
                        let ends = (sl.tip_bottom - sl.top) * sl.tip * tip;
                        2. * (body + ends)
                    })
                    .sum::<f32>()
            };
            let ratio = sum(shift) / sum(early);
            assert!((1.80..2.30).contains(&ratio), "ratio {ratio}");
            let cap = 2. * 38. * 10.;
            // Even a pure white cap cannot overtake the shift inside
            // the sun. Measure the horizon and reflections on the frame.
            assert!(sum(shift) > sum(cut) + cap);
        }
    }

    #[test]
    fn top_gear_counts_revs_without_any_tip_or_shift_cue_until_the_real_limiter() {
        use super::super::RevStaging;
        use fh6_kit::{LimiterStyle, Signals};
        for cut in [4500., 7000., 7050., 8700., 9500., 12000., 16000., 18000., 21000.] {
            for pct in [0.80, 0.97, 1.] {
                let mut s = Signals {
                    race_on: true,
                    idle_rpm: 900.,
                    shift_rpm: fh6_kit::effective_shift_rpm(cut, pct),
                    limiter_rpm: cut,
                    max_rpm: cut,
                    rpm: cut,
                    ..Signals::default()
                };
                let mut rev = RevStaging::default();
                // Enter top gear straight from an ordinary shift.
                rev.update(&s, 0.75, 120.);
                assert!(rev.shift && !rev.limiter);
                s.no_shift_cue = true;
                let mut n = 0;
                for i in 0..=160 {
                    s.rpm = 900. + (cut - 900.) * i as f32 / 160.;
                    rev.update(&s, 0.75, 120.);
                    let beam = Beam::from_rev(&rev);
                    assert!(beam.reading_only && !beam.shift && !beam.held);
                    assert_eq!((rev.lit_cells(), rev.build), (0, 0.));
                    assert!(beam.count >= n && beam.count < SLATS);
                    assert_eq!(beam.gain, 0.195);
                    for k in 0..SLATS {
                        let [a, b] = beam.ink(k);
                        assert_eq!(a, b);
                        if k < beam.count {
                            assert!(a.luminance() <= 0.20);
                        }
                        for hood in [false, true] {
                            let bar = beam.bar(k, hood);
                            assert_eq!(bar.tip, 0.);
                            assert_eq!(bar.tip_bottom, bar.bottom);
                            assert_eq!(beam.horizon(hood), None);
                        }
                    }
                    n = beam.count;
                }
                assert_eq!(n, SLATS - 1);
                s.on_limiter = true;
                rev.update(&s, 0.75, 120.);
                let limit = Beam::from_rev(&rev);
                assert_eq!(limit.count, SLATS);
                assert!(limit.held && !limit.reading_only);
                assert!(s.limiter_light_on(LimiterStyle::Strobe));
                s.on_limiter = false;
                s.limiter_held = true;
                s.rpm = cut - 90.;
                rev.update(&s, 0.75, 120.);
                assert_eq!(limit, Beam::from_rev(&rev));
                s.limiter_held = false;
                s.rpm = cut - 121.;
                rev.update(&s, 0.75, 120.);
                let coast = Beam::from_rev(&rev);
                assert!(!coast.held && !coast.shift && coast.reading_only);
                assert_eq!(coast.count, SLATS - 1);
                s.no_shift_cue = false;
                s.rpm = s.shift_rpm;
                rev.update(&s, 0.75, 120.);
                let normal = Beam::from_rev(&rev);
                assert!(normal.shift && !normal.held && !normal.reading_only);
                assert_eq!(normal.gain, 1.);
                assert!(normal.bar(12, false).tip > 0.);
            }
        }
    }
}
