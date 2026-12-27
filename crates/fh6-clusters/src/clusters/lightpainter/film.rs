//! What of the driven road the film shows, and what the caption says about it.
use super::trail::STEP;
use fh6_core::SpeedUnit;
use fh6_kit::math::{finite_or, smoothstep};
use fh6_kit::Vec2;

/// The wheelbase the slide is drawn with (m).
const WHEELBASE: f32 = 2.7;
/// The slide is drawn this many times its real width, or it would be a hair on a road seen from
/// 50 m.
const EXAGGERATION: f32 = 6.0;
/// Slip (degrees) from where to where the axles part: a normal bend shows none.
const SLIDE: (f32, f32) = (4.0, 10.0);
/// The same for the speed (m/s): the slip angle means nothing at walking pace.
const ROLLING: (f32, f32) = (5.0, 8.0);

/// The widest the axles part (m), at forty degrees: past it a car spins, and the trails would
/// leave the road that is drawn for them.
const WIDEST: f32 = 10.4;

/// Metres between the lamps of the front and of the rear axle across the road, on the drawing:
/// `6 x L x sin(slip)`, signed as `slip` (rad).
#[must_use]
pub fn axle_split(slip: f32, speed: f32) -> f32 {
    let (slip, speed) = (finite_or(slip, 0.0), finite_or(speed, 0.0));
    let slides = smoothstep(SLIDE.0, SLIDE.1, slip.abs().to_degrees());
    let rolls = smoothstep(ROLLING.0, ROLLING.1, speed);
    (EXAGGERATION * WHEELBASE * slip.sin()).clamp(-WIDEST, WIDEST) * slides * rolls
}

/// Half the road's width (m): a pass at walking pace, a motorway at 46 m/s, and in a slide both
/// axles' lamps stay 2 m clear of its edges. `split` is [`axle_split`].
#[must_use]
pub fn half_width(speed: f32, split: f32) -> f32 {
    let wide = (0.28 * finite_or(speed, 0.0)).clamp(4.4, 13.0);
    (0.5 * wide).max(0.5 * finite_or(split, 0.0).abs() + 2.0)
}

/// The frame's soft edges (local px): each pair is where the road is gone and where it is whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The left edge.
    pub left: (f32, f32),
    /// Under the rail and its numbers.
    pub top: (f32, f32),
    /// Before the gear and the speed.
    pub right: (f32, f32),
    /// The bottom edge.
    pub bottom: (f32, f32),
}

/// The road across one node, on the film.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// The top left corner of the road and its stones there (local px).
    pub lo: Vec2,
    /// Their bottom right corner.
    pub hi: Vec2,
    /// Metres before the lens.
    pub depth: f32,
    /// Metres of road behind the car.
    pub behind: f32,
}

/// The newest road (m) may stand beside the figures: up to the first it does, from the second on
/// it fades before them.
const NEWEST: (f32, f32) = (30.0, 55.0);
/// Road nearer to the lens than the first share of its distance to the car is not shown, from the
/// second on it is whole.
const UNDER: (f32, f32) = (0.50, 0.72);

impl Frame {
    /// How much of a node shows (0..=1), with the lens `distance` metres from the car.
    #[must_use]
    pub fn shows(&self, node: &Seen, distance: f32) -> f32 {
        let edges = smoothstep(self.left.0, self.left.1, node.lo.x)
            * smoothstep(self.top.0, self.top.1, node.lo.y)
            * smoothstep(-self.bottom.0, -self.bottom.1, -node.hi.y);
        let figures = smoothstep(-self.right.0, -self.right.1, -node.hi.x);
        let old = ((node.behind - NEWEST.0) / (NEWEST.1 - NEWEST.0)).clamp(0.0, 1.0);
        edges * (figures * old + 1.0 - old) * smoothstep(UNDER.0 * distance, UNDER.1 * distance, node.depth)
    }
}

/// Hides every piece of road that does not reach the car (index 0) and is under 60 m long, or
/// nowhere comes out of the frame's soft edge: a stray scrap says nothing.
pub fn drop_scraps(shows: &mut [f32]) {
    /// Less than this is nothing.
    const GONE: f32 = 0.02;
    /// The shortest piece (nodes).
    const LEAST: usize = (60.0 / STEP) as usize;
    /// Some of it shows at least this much.
    const OUT: f32 = 0.6;
    /// A piece that starts this close behind the car (nodes) is the car's own.
    const OWN: usize = (5.0 / STEP) as usize;
    let mut from = 0;
    while from < shows.len() {
        let shown = shows[from] > GONE;
        let run = shows[from..]
            .iter()
            .take_while(|k| (**k > GONE) == shown)
            .count()
            .max(1);
        let piece = &mut shows[from..from + run];
        if shown && from > OWN && (run < LEAST || piece.iter().all(|k| *k < OUT)) {
            piece.fill(0.0);
        }
        from += run;
    }
}

/// The caption: minutes and seconds the shutter was open, and tenths of the driver's own unit of
/// road (miles with mph, kilometres with km/h).
#[must_use]
pub fn caption(seconds: f32, metres: f32, unit: SpeedUnit) -> (u32, u32, u32) {
    let seconds = finite_or(seconds, 0.0).clamp(0.0, 5999.0) as u32;
    let tenth = match unit {
        SpeedUnit::Mph => 160.9344,
        SpeedUnit::Kmh => 100.0,
    };
    let tenths = (finite_or(metres, 0.0).clamp(0.0, 1.0e6) / tenth).round() as u32;
    (seconds / 60, seconds % 60, tenths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::vec2;

    #[test]
    fn a_slide_parts_the_axles_by_six_times_the_wheelbase_times_its_sine() {
        // 2.7 m of wheelbase: the real offsets are 0.469, 0.923 and 1.350 m.
        for (deg, metres) in [(10.0f32, 0.469), (20.0, 0.923), (30.0, 1.350)] {
            let split = axle_split(deg.to_radians(), 20.0);
            assert!(
                (split - 6.0 * metres).abs() < 0.006,
                "{deg} degrees part them by {split} m"
            );
            assert!((axle_split(-deg.to_radians(), 20.0) + split).abs() < 1e-6);
        }
    }

    #[test]
    fn no_slide_shows_at_walking_pace_or_in_a_normal_bend() {
        // Past some forty degrees the picture says no more: the trails stay on the drawn road.
        let most = axle_split(1.5, 20.0);
        assert!((10.0..=10.5).contains(&most), "{most}");
        assert!(half_width(20.0, most) + 0.5 * most <= 12.9);
        assert_eq!(axle_split(-1.5, 20.0), -most);
        assert_eq!(axle_split(0.6, 4.9), 0.0);
        assert_eq!(axle_split(3.0f32.to_radians(), 30.0), 0.0);
        assert_eq!(axle_split(f32::NAN, 30.0), 0.0);
        // It grows from nothing: no jump where it starts.
        let steps: Vec<f32> = (0..=400)
            .map(|k| axle_split((k as f32 * 0.1).to_radians(), 20.0))
            .collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.12), "it jumps");
    }

    const FRAME: Frame = Frame {
        left: (0.0, 70.0),
        top: (104.0, 134.0),
        right: (1120.0, 1064.0),
        bottom: (552.0, 478.0),
    };

    /// A road as thin as a hair at one place.
    fn seen(x: f32, y: f32) -> Seen {
        Seen {
            lo: vec2(x, y),
            hi: vec2(x, y),
            depth: 90.0,
            behind: 300.0,
        }
    }

    #[test]
    fn the_road_is_as_wide_as_the_car_is_fast_and_a_slide_needs_room() {
        for (speed, wide) in [
            (0.0, 4.4),
            (15.0, 4.4),
            (30.0, 8.4),
            (40.0, 11.2),
            (90.0, 13.0),
            (f32::NAN, 4.4),
        ] {
            assert!((2.0 * half_width(speed, 0.0) - wide).abs() < 1e-3, "{speed} m/s");
        }
        // Both axles' lamps stand on the road, 2 m from its edge.
        assert!((half_width(20.0, 8.0) - 6.0).abs() < 1e-4 && (half_width(20.0, -8.0) - 6.0).abs() < 1e-4);
    }

    #[test]
    fn the_road_is_whole_inside_the_frame_and_gone_at_its_edges() {
        assert_eq!(FRAME.shows(&seen(500.0, 300.0), 56.0), 1.0);
        for (x, y) in [
            (0.0, 300.0),
            (500.0, 104.0),
            (1125.0, 300.0),
            (500.0, 552.0),
            (-900.0, 300.0),
            (500.0, 9000.0),
        ] {
            assert_eq!(FRAME.shows(&seen(x, y), 56.0), 0.0, "at {x}, {y}");
        }
        let mut last = 0.0;
        for x in 0..120 {
            let k = FRAME.shows(&seen(x as f32, 300.0), 56.0);
            assert!(k >= last && k - last < 0.05, "the left edge is not soft at {x}");
            last = k;
        }
    }

    #[test]
    fn a_wide_road_fades_where_its_own_edge_leaves_the_frame() {
        let road = |x: (f32, f32), y: (f32, f32)| {
            FRAME.shows(
                &Seen {
                    lo: vec2(x.0, y.0),
                    hi: vec2(x.1, y.1),
                    ..seen(0.0, 0.0)
                },
                56.0,
            )
        };
        assert_eq!(road((70.0, 1064.0), (134.0, 478.0)), 1.0, "it fills the frame");
        for (name, x, y) in [
            ("left", (35.0, 500.0), (200.0, 400.0)),
            ("top", (200.0, 500.0), (119.0, 400.0)),
            ("right", (200.0, 1092.0), (200.0, 400.0)),
            ("bottom", (200.0, 500.0), (200.0, 515.0)),
        ] {
            assert!(
                (road(x, y) - 0.5).abs() < 1e-3,
                "half over the {name} edge: {}",
                road(x, y)
            );
        }
    }

    #[test]
    fn road_right_under_the_lens_is_not_shown() {
        for (depth, want) in [(-5.0, 0.0), (28.0, 0.0), (41.0, 1.0), (56.0, 1.0)] {
            assert_eq!(
                FRAME.shows(
                    &Seen {
                        depth,
                        ..seen(500.0, 300.0)
                    },
                    56.0
                ),
                want,
                "{depth} m"
            );
        }
    }

    #[test]
    fn the_newest_metres_may_stand_beside_the_figures() {
        let at = |behind| {
            FRAME.shows(
                &Seen {
                    behind,
                    ..seen(1110.0, 300.0)
                },
                56.0,
            )
        };
        let old = at(80.0);
        assert!(at(5.0) == 1.0 && old < 0.2, "{old}");
        assert!(
            (at(42.5) - 0.5 * (1.0 + old)).abs() < 1e-3,
            "it fades evenly with the metres"
        );
    }

    #[test]
    fn a_stray_scrap_goes_and_the_road_at_the_car_stays() {
        let mut k = [0.0f32; 200];
        k[..8].fill(1.0);
        k[20..50].fill(1.0);
        k[60..89].fill(1.0);
        k[100..150].fill(0.55);
        k[160..200].fill(0.65);
        drop_scraps(&mut k);
        assert!(k[..8].iter().all(|v| *v == 1.0), "the road at the car went");
        assert!(k[20..50].iter().all(|v| *v == 1.0), "60 m are a road");
        assert!(k[60..89].iter().all(|v| *v == 0.0), "58 m are a scrap");
        assert!(
            k[100..150].iter().all(|v| *v == 0.0),
            "a road that never comes out is one too"
        );
        assert!(k[160..].iter().all(|v| *v == 0.65), "the oldest road went");
        // The car's own piece may start a node or two behind it.
        let mut k = [0.0f32; 60];
        k[2..9].fill(0.4);
        drop_scraps(&mut k);
        assert!(k[2..9].iter().all(|v| *v == 0.4));
    }

    #[test]
    fn the_caption_counts_minutes_seconds_and_tenths_of_the_drivers_unit() {
        assert_eq!(caption(72.4, 2046.0, SpeedUnit::Mph), (1, 12, 13));
        assert_eq!(caption(72.4, 2046.0, SpeedUnit::Kmh), (1, 12, 20));
        assert_eq!(caption(0.0, 0.0, SpeedUnit::Mph), (0, 0, 0));
        assert_eq!(caption(59.99, 804.7, SpeedUnit::Mph), (0, 59, 5));
        assert_eq!(caption(f32::NAN, f32::NAN, SpeedUnit::Mph), (0, 0, 0));
        assert_eq!(caption(1.0e9, 500.0, SpeedUnit::Kmh), (99, 59, 5));
    }
}
