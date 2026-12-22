//! Depth: the readouts lie at different distances, and the car's own acceleration tells them apart.
//!
//! A head that is pushed aside sees near things slip against far ones, by one part in their
//! distance. The glass itself moves most, the gear and the speed (a plane 3 m out) less, and the
//! rev tape (10 m) least. The road is part of the world and does not move at all, so the slip shows
//! against it. The same push turns the one light that crosses the glass.
use fh6_kit::math::finite_or;
use fh6_kit::{vec2, Signals, Spring, SpringSpec, Tokens, Vec2};
use std::f32::consts::TAU;

/// What slips against the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Plane {
    /// The pane, its edge light and the marks etched in it.
    Glass,
    /// The gear and the speed.
    Near,
    /// The rev tape.
    Far,
}

impl Plane {
    /// How far the plane slips (local px) for one g. The near and the far plane are 3 m and 10 m
    /// away, so they stand as 4 to 1.2.
    const fn px_per_g(self) -> f32 {
        match self {
            Self::Glass => 5.6,
            Self::Near => 4.0,
            Self::Far => 1.2,
        }
    }
}

/// The head on its neck: 12 rad/s, no rebound (tokens `motion.springs.parallax`).
const HEAD: SpringSpec = SpringSpec::critical(TAU / 12.0);
/// The most acceleration that moves anything (g): a crash is not a corner.
const MAX_G: f32 = 2.0;
/// The lateral acceleration (g) that turns the light all the way.
const LIGHT_FULL_G: f32 = 1.5;
/// A frame this long (seconds) was a pause, and nothing sweeps to catch up with it.
const PAUSE_S: f32 = 0.09;
/// Closer than this (g, and the same share of the light's way) a part counts as still: a hundredth
/// of a pixel.
const STILL: f32 = 0.002;

/// The slip of the planes and the light over the glass, this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Depth {
    /// What the head has followed of the lateral and the longitudinal acceleration (g).
    aside: Spring,
    along: Spring,
    light: Spring,
    felt: Vec2,
    race_on: bool,
}

impl Depth {
    /// A head at rest.
    pub(super) fn new(tokens: &Tokens) -> Self {
        Self {
            aside: Spring::new(HEAD, 0.0),
            along: Spring::new(HEAD, 0.0),
            light: Spring::new(tokens.springs.light, 0.0),
            felt: Vec2::ZERO,
            race_on: false,
        }
    }

    /// Advances with this frame's signals.
    pub(super) fn update(&mut self, sig: &Signals, dt: f32) {
        self.felt = vec2(
            finite_or(sig.g_lat, 0.0).clamp(-MAX_G, MAX_G),
            finite_or(sig.g_long, 0.0).clamp(-MAX_G, MAX_G),
        );
        let light = self.light_target();
        let dt = finite_or(dt, 0.0);
        if sig.race_on != self.race_on || dt >= PAUSE_S {
            self.race_on = sig.race_on;
            self.aside.reset(self.felt.x);
            self.along.reset(self.felt.y);
            self.light.reset(light);
        } else {
            self.aside.update(self.felt.x, dt);
            self.along.update(self.felt.y, dt);
            self.light.update(light, dt);
        }
    }

    /// How far `plane` has slipped (local px). A right-hand bend pushes the head left, and what is
    /// near slips to the right; braking pushes it down, and what is near slips up.
    pub(super) fn slip(&self, plane: Plane) -> Vec2 {
        vec2(self.aside.value(), self.along.value()) * plane.px_per_g()
    }

    /// Where the light stands over the glass: -1 (left), 0 (at rest) to 1 (right).
    pub(super) fn light(&self) -> f32 {
        self.light.value().clamp(-1.0, 1.0)
    }

    /// True while a plane or the light is still on its way.
    pub(super) fn animating(&self) -> bool {
        !(self.aside.settled(self.felt.x, STILL)
            && self.along.settled(self.felt.y, STILL)
            && self.light.settled(self.light_target(), STILL))
    }

    fn light_target(&self) -> f32 {
        (self.felt.x / LIGHT_FULL_G).clamp(-1.0, 1.0)
    }
}

/// How much of each baked light the glass shows with the light at `light` (-1..=1): left, at rest,
/// right. They always add up to one.
pub(super) fn light_mix(light: f32) -> [f32; 3] {
    let light = finite_or(light, 0.0).clamp(-1.0, 1.0);
    [(-light).max(0.0), 1.0 - light.abs(), light.max(0.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pushed(g_lat: f32, g_long: f32) -> Signals {
        Signals {
            race_on: true,
            g_lat,
            g_long,
            ..Signals::default()
        }
    }

    /// A head that has been at rest in a race for a frame.
    fn resting() -> Depth {
        let mut d = Depth::new(&Tokens::default());
        d.update(&pushed(0.0, 0.0), 1.0 / 60.0);
        d
    }

    fn after(d: &mut Depth, sig: &Signals, seconds: f32, hz: f32) {
        for _ in 0..(seconds * hz).round() as usize {
            d.update(sig, 1.0 / hz);
        }
    }

    #[test]
    fn near_things_slip_against_far_ones() {
        // RESEARCH.md section 4: 3 m and 10 m stand as 10 to 3.
        let mut d = resting();
        after(&mut d, &pushed(1.0, 0.0), 2.0, 60.0);
        let x = |plane| d.slip(plane).x;
        assert!((x(Plane::Near) - 4.0).abs() < 0.02 && (x(Plane::Far) - 1.2).abs() < 0.02);
        assert!((x(Plane::Near) / x(Plane::Far) - 10.0 / 3.0).abs() < 1.0e-3);
        assert!(x(Plane::Glass) > x(Plane::Near));
        assert_eq!(d.slip(Plane::Near).y.abs(), 0.0, "a bend moves nothing up or down");
        let mut d = resting();
        after(&mut d, &pushed(0.0, -1.0), 2.0, 60.0);
        assert!((d.slip(Plane::Near).y + 4.0).abs() < 0.02, "braking lifts what is near");
    }

    #[test]
    fn it_follows_without_rebound_and_comes_to_rest() {
        for hz in [60.0, 120.0, 144.0] {
            let mut d = resting();
            assert!(!d.animating());
            let mut last = 0.0;
            for frame in 0..hz as usize {
                d.update(&pushed(1.0, 0.0), 1.0 / hz);
                let x = d.slip(Plane::Near).x;
                assert!(x >= last && x <= 4.001, "{hz} Hz, frame {frame}: {x} after {last}");
                assert!(x - last < 0.5, "{hz} Hz, frame {frame}: jumps by {}", x - last);
                last = x;
            }
            after(&mut d, &pushed(1.0, 0.0), 1.0, hz);
            assert!(!d.animating(), "{hz} Hz: still after two seconds");
        }
    }

    #[test]
    fn every_frame_rate_shows_the_same_movement() {
        let at = |hz: f32| {
            let mut d = resting();
            after(&mut d, &pushed(1.2, -0.6), 0.25, hz);
            (d.slip(Plane::Glass), d.light())
        };
        let (slip, light) = at(60.0);
        for hz in [120.0, 144.0] {
            let (s, l) = at(hz);
            assert!((s - slip).length() < 0.02 && (l - light).abs() < 1.0e-3, "{hz} Hz");
        }
    }

    #[test]
    fn a_pause_and_a_new_race_do_not_sweep() {
        let mut d = resting();
        d.update(&pushed(1.5, 0.0), 0.5);
        assert_eq!(
            (d.slip(Plane::Near).x, d.light(), d.animating()),
            (6.0, 1.0, false),
            "a pause"
        );
        let mut d = Depth::new(&Tokens::default());
        d.update(&pushed(1.5, 0.0), 1.0 / 60.0);
        assert_eq!(
            (d.slip(Plane::Near).x, d.light()),
            (6.0, 1.0),
            "a race that starts in a bend"
        );
    }

    #[test]
    fn a_crash_moves_it_no_further_than_two_g() {
        let mut d = resting();
        for g in [40.0, -40.0, f32::NAN, f32::INFINITY, f32::MAX] {
            after(&mut d, &pushed(g, g), 1.0, 60.0);
            let slip = d.slip(Plane::Glass);
            assert!(slip.x.abs() <= 11.3 && slip.y.abs() <= 11.3, "{g}: {slip:?}");
            assert!(d.light().abs() <= 1.0, "{g}");
        }
    }

    #[test]
    fn the_light_turns_with_the_bend_and_never_dims() {
        let mut d = resting();
        assert_eq!(light_mix(d.light()), [0.0, 1.0, 0.0]);
        after(&mut d, &pushed(1.5, 0.0), 1.0, 60.0);
        assert!(light_mix(d.light())[2] > 0.99, "a right-hand bend at 1.5 g");
        after(&mut d, &pushed(-3.0, 0.0), 1.0, 60.0);
        assert!(light_mix(d.light())[0] > 0.99, "a left-hand one");
        for i in -30..=30 {
            let mix = light_mix(i as f32 / 20.0);
            assert!((mix.iter().sum::<f32>() - 1.0).abs() < 1.0e-6 && mix.iter().all(|&m| m >= 0.0));
        }
    }
}
