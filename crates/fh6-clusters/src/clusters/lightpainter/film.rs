//! What of the driven road the film shows, and what the caption says about it.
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

/// Metres between the lamps of the front and of the rear axle across the road, on the drawing:
/// `6 x L x sin(slip)`, signed as `slip` (rad).
#[must_use]
pub fn axle_split(slip: f32, speed: f32) -> f32 {
    let (slip, speed) = (finite_or(slip, 0.0), finite_or(speed, 0.0));
    let slides = smoothstep(SLIDE.0, SLIDE.1, slip.abs().to_degrees());
    let rolls = smoothstep(ROLLING.0, ROLLING.1, speed);
    EXAGGERATION * WHEELBASE * slip.sin() * slides * rolls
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

/// One node on the film.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// Its place (local px).
    pub at: Vec2,
    /// Metres before the lens.
    pub depth: f32,
    /// Half the road's width there (px).
    pub half: f32,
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
        let (x, y, half) = (node.at.x, node.at.y, node.half);
        // The top and bottom see the road foreshortened: its near wall stands up, its verge lies flat.
        let edges = smoothstep(self.left.0, self.left.1, x - 0.5 * half)
            * smoothstep(self.top.0, self.top.1, y - 0.4 * half)
            * smoothstep(-self.bottom.0, -self.bottom.1, -y - 0.125 * half);
        let figures = smoothstep(-self.right.0, -self.right.1, -x);
        let old = smoothstep(NEWEST.0, NEWEST.1, node.behind);
        edges * (figures * old + 1.0 - old) * smoothstep(UNDER.0 * distance, UNDER.1 * distance, node.depth)
    }
}

/// Hides runs of fewer than `least` nodes that do not reach the car (index 0): a stray scrap of
/// road at the frame's edge says nothing.
pub fn drop_scraps(shows: &mut [f32], least: usize) {
    /// Less than this is nothing.
    const GONE: f32 = 0.02;
    let mut from = 0;
    while from < shows.len() {
        let shown = shows[from] > GONE;
        let run = shows[from..].iter().take_while(|k| (**k > GONE) == shown).count();
        if shown && from > 0 && run < least {
            shows[from..from + run].fill(0.0);
        }
        from += run.max(1);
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
        // 2.7 m of wheelbase: the real offsets are 0.469, 0.923, 1.350, 1.909 and 2.700 m.
        for (deg, metres) in [
            (10.0f32, 0.469),
            (20.0, 0.923),
            (30.0, 1.350),
            (45.0, 1.909),
            (90.0, 2.700),
        ] {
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

    fn seen(x: f32, y: f32) -> Seen {
        Seen {
            at: vec2(x, y),
            depth: 90.0,
            half: 10.0,
            behind: 300.0,
        }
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
    fn a_wide_road_starts_to_fade_earlier() {
        let wide = Seen {
            half: 80.0,
            ..seen(500.0, 145.0)
        };
        assert!(FRAME.shows(&wide, 56.0) < 0.5 * FRAME.shows(&seen(500.0, 145.0), 56.0));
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
        let car = Seen {
            behind: 5.0,
            ..seen(1110.0, 300.0)
        };
        assert_eq!(FRAME.shows(&car, 56.0), 1.0);
        assert!(FRAME.shows(&Seen { behind: 80.0, ..car }, 56.0) < 0.2);
    }

    #[test]
    fn a_stray_scrap_goes_and_the_road_at_the_car_stays() {
        let mut k = [1.0f32; 100];
        k[8..20].fill(0.0);
        k[45..60].fill(0.0);
        k[70..].fill(0.0);
        drop_scraps(&mut k, 24);
        assert!(k[..8].iter().all(|v| *v == 1.0), "the road at the car went");
        assert!(k[20..45].iter().all(|v| *v == 1.0), "25 nodes are a road");
        assert!(k[60..].iter().all(|v| *v == 0.0), "10 nodes are a scrap");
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
