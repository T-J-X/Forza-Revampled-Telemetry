//! Scan-line coordinates relative to the horizon of the R4f tube.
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
    pub half_width: f32,
    pub tip: f32,
}

/// Index zero is the first slat above the horizon. Take the chord at the
/// lower edge, including at the top where the limiter interrupts that chord.
pub fn slat(k: usize, hood: bool, held: bool) -> Slat {
    debug_assert!(k < SLATS);
    let scans = if hood {
        (k + 1) * 2 + (k + 1).min(4)
    } else {
        (k + 1) * 3
    };
    let top = -PITCH * scans as f32;
    let bottom = top + if hood || k < 7 { PITCH } else { 2. * PITCH };
    let radius = if hood { 128. } else { 168. };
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
        half_width,
        tip,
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
                let pitch = if hood && k >= 4 { 8. } else { 12. };
                assert_eq!(lower - bar.top, pitch);
                assert_eq!(bar.top, snap(bar.top));
                assert_eq!(bar.bottom, snap(bar.bottom));
                assert_eq!(bar.bottom - bar.top, if hood || k < 7 { 4. } else { 8. });
                assert!(lower - bar.bottom >= PITCH);
                assert!(bar.half_width <= last_chord);
                assert!(hold.tip > 0. && hold.tip <= bar.tip);
                assert_eq!(hold.top, bar.top);
                assert_eq!(hold.bottom, bar.bottom);
                assert_eq!(hold.half_width, bar.half_width);
                if k == SLATS - 1 {
                    // Neither red tip may ever be in the 38 px flash.
                    assert!(bar.half_width - bar.tip > 19.);
                }
                lower = bar.top;
                last_chord = bar.half_width;
            }
            assert_eq!(lower, if hood { -128. } else { -168. });
        }
    }
}
