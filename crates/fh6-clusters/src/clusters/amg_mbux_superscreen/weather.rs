//! Rain for the sky tunnel (board v5). The maths is in `RESEARCH.md`, "Round v5". TJS,
//! 2026-11-28 09:07: "The animated clouds should match the ingame weather so also rain would be
//! cool as fuck or that I can turn on".
//!
//! FH6 sends no weather. Its only clue is `WheelInPuddle` (a 0 or 1 flag per wheel), so Auto keeps
//! a wetness level. Each separate puddle adds to it, time spent in water barely counts, so one long
//! ford doesn't turn rain on. The level decays slowly, has hysteresis, and freezes while packets
//! stop. Clear and Rain override it.
//!
//! The rest is geometry of the tunnel's virtual camera (focal length [`FOCAL`] in local 4K px):
//! - where the rain seems to come from, at atan(fall speed / car speed) above the horizon and
//!   sideways by the car's slip angle;
//! - how much a water film on the road reflects (Fresnel, n 1.333);
//! - how flat the painted road logo looks.

use fh6_kit::{vec2, Vec2};

/// The tunnel's virtual focal length (local 4K px): the 180 px sky window spans about 30°.
pub(super) const FOCAL: f32 = 312.0;
/// Fall speed of steady rain, 2 mm drops (m/s; Foote and du Toit's fit to Gunn and Kinzer).
pub(super) const FALL_SPEED: f32 = 6.5;
/// Below this speed (m/s) the rain falls straight down: there is no forward source.
const PARKED: f32 = 0.5;
/// The rain source never goes higher than this above the horizon (local px). Above it the streaks
/// are as good as vertical, and the cap keeps the maths away from the division at v = 0.
pub(super) const SOURCE_MAX: f32 = 1200.0;
/// Each new puddle (a rising edge on any wheel) adds this much wetness.
const PUDDLE_HIT: f32 = 0.15;
/// Time in water adds `dt / CONTACT_S`, so a 6 s ford counts as about one more puddle.
const CONTACT_S: f32 = 60.0;
/// Wetness decays with this time constant (s): rain outlasts the gaps between puddles.
const DECAY_S: f32 = 90.0;
/// Rain shows above [`RAIN_ON`] and clears below [`RAIN_OFF`] (hysteresis).
const RAIN_ON: f32 = 0.35;
const RAIN_OFF: f32 = 0.15;
/// The rain layer fades in and out over this many seconds.
const FADE_S: f32 = 4.0;
/// Water's refractive index (visible light).
const WATER_N: f32 = 1.333;

/// How the dash decides whether it is raining. It becomes the global `Weather` setting when the
/// OSD key lands. Until then the dash runs [`WeatherMode::Auto`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum WeatherMode {
    /// From the puddle flags.
    #[default]
    Auto,
    /// Never rain.
    Clear,
    /// Always rain.
    Rain,
}

/// The Auto weather state: the wetness level, whether rain is on, and the rain layer's fade.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Wetness {
    /// 0 (dry) to 1 (soaked), fed by puddles.
    level: f32,
    /// Whether rain is on (with hysteresis).
    raining: bool,
    /// The rain layer's opacity, 0 to 1, easing towards `raining` over [`FADE_S`].
    shown: f32,
    /// Whether any wheel was in a puddle last packet (for the rising edge).
    in_puddle: bool,
    /// The last packet's timestamp, to tell a live game from a pause or a menu.
    last_ts: Option<u32>,
}

impl Wetness {
    /// Steps the weather by `dt` seconds and returns the rain layer's opacity (0 to 1).
    /// `wheels` is how many wheels are in a puddle (0 to 4) and `timestamp_ms` the packet's
    /// clock. While the clock stands still (pause, menu, rewind, no packets), Auto freezes:
    /// nothing decays and nothing is added.
    pub(super) fn step(&mut self, dt: f32, wheels: u8, timestamp_ms: u32, mode: WeatherMode) -> f32 {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let live = self.last_ts.is_some_and(|t| t != timestamp_ms);
        self.last_ts = Some(timestamp_ms);
        if live {
            let wet = wheels > 0;
            if wet && !self.in_puddle {
                self.level += PUDDLE_HIT;
            }
            if wet {
                self.level += dt / CONTACT_S;
            }
            self.in_puddle = wet;
            self.level = (self.level * (-dt / DECAY_S).exp()).clamp(0.0, 1.0);
            if !self.raining && self.level > RAIN_ON {
                self.raining = true;
            } else if self.raining && self.level < RAIN_OFF {
                self.raining = false;
            }
        }
        let target = match mode {
            WeatherMode::Auto => self.raining,
            WeatherMode::Clear => false,
            WeatherMode::Rain => true,
        };
        let step = dt / FADE_S;
        self.shown = if target {
            (self.shown + step).min(1.0)
        } else {
            (self.shown - step).max(0.0)
        };
        self.shown
    }

    /// The wetness level (0 to 1).
    #[cfg(test)]
    pub(super) fn level(&self) -> f32 {
        self.level
    }
}

/// Where the rain seems to come from, as an offset from the horizon's centre (local px, y down so
/// negative is up): atan(fall speed / forward speed) above the horizon, and sideways by the slip
/// angle (`vel_x`, `vel_z` in the car's frame, m/s). Reverse counts as slow forward travel, so the
/// source never goes behind the camera. Parked, it sits at [`SOURCE_MAX`] straight up.
pub(super) fn rain_source(vel_x: f32, vel_z: f32) -> Vec2 {
    let vx = if vel_x.is_finite() { vel_x } else { 0.0 };
    let vz = if vel_z.is_finite() { vel_z.abs() } else { 0.0 };
    let speed = vx.hypot(vz);
    if speed < PARKED {
        return vec2(0.0, -SOURCE_MAX);
    }
    let up = (FOCAL * FALL_SPEED / vz.max(PARKED)).min(SOURCE_MAX);
    let side = (FOCAL * vx / vz.max(PARKED)).clamp(-SOURCE_MAX, SOURCE_MAX);
    vec2(side, -up)
}

/// The water film's reflectance `below` px under the horizon (unpolarised Fresnel, n 1.333): about
/// 0.9 just under it, 0.12 at 120 px and 0.05 at the road's foot.
pub(super) fn wet_reflectance(below: f32) -> f32 {
    let below = if below.is_finite() { below.max(0.0) } else { 0.0 };
    let incidence = std::f32::consts::FRAC_PI_2 - (below / FOCAL).atan();
    let ci = incidence.cos();
    let st = incidence.sin() / WATER_N;
    let ct = (1.0 - st * st).max(0.0).sqrt();
    let rs = ((ci - WATER_N * ct) / (ci + WATER_N * ct)).powi(2);
    let rp = ((ct - WATER_N * ci) / (ct + WATER_N * ci)).powi(2);
    ((rs + rp) * 0.5).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Runs `seconds` of packets with `wheels` in puddles; the clock advances each frame.
    fn run(w: &mut Wetness, clock: &mut u32, seconds: f32, wheels: u8, mode: WeatherMode) -> f32 {
        let mut shown = 0.0;
        for _ in 0..(seconds / DT).round() as u32 {
            *clock += 16;
            shown = w.step(DT, wheels, *clock, mode);
        }
        shown
    }

    #[test]
    fn one_long_ford_on_a_dry_day_never_turns_rain_on() {
        let (mut w, mut clock) = (Wetness::default(), 0);
        run(&mut w, &mut clock, 60.0, 0, WeatherMode::Auto);
        run(&mut w, &mut clock, 6.0, 4, WeatherMode::Auto);
        assert!(w.level() < RAIN_ON, "a 6 s ford is about one puddle: {}", w.level());
        assert_eq!(run(&mut w, &mut clock, 60.0, 0, WeatherMode::Auto), 0.0);
    }

    #[test]
    fn steady_puddles_turn_rain_on_and_it_clears_minutes_after_they_stop() {
        let (mut w, mut clock) = (Wetness::default(), 0);
        for _ in 0..12 {
            run(&mut w, &mut clock, 0.4, 2, WeatherMode::Auto);
            run(&mut w, &mut clock, 9.6, 0, WeatherMode::Auto);
        }
        assert_eq!(run(&mut w, &mut clock, 4.0, 0, WeatherMode::Auto), 1.0, "rain shown");
        let still = run(&mut w, &mut clock, 60.0, 0, WeatherMode::Auto);
        assert_eq!(still, 1.0, "a minute without puddles is not the end of the rain");
        let later = run(&mut w, &mut clock, 300.0, 0, WeatherMode::Auto);
        assert_eq!(later, 0.0, "five more minutes dry and it has cleared");
    }

    #[test]
    fn wetness_freezes_while_packets_stop() {
        let (mut w, mut clock) = (Wetness::default(), 0);
        for _ in 0..6 {
            run(&mut w, &mut clock, 0.3, 1, WeatherMode::Auto);
            run(&mut w, &mut clock, 3.0, 0, WeatherMode::Auto);
        }
        let before = w.level();
        for _ in 0..(120.0 / DT) as u32 {
            w.step(DT, 0, clock, WeatherMode::Auto); // a paused game repeats its last packet
        }
        assert_eq!(w.level(), before, "a two-minute pause neither dries nor wets the road");
    }

    #[test]
    fn hysteresis_holds_rain_between_the_thresholds() {
        let (mut w, mut clock) = (Wetness::default(), 0);
        for _ in 0..4 {
            run(&mut w, &mut clock, 0.2, 1, WeatherMode::Auto);
            run(&mut w, &mut clock, 1.0, 0, WeatherMode::Auto);
        }
        assert!(w.raining);
        // Decay into the band between off and on: still raining.
        while w.level() > (RAIN_ON + RAIN_OFF) * 0.5 {
            run(&mut w, &mut clock, 1.0, 0, WeatherMode::Auto);
        }
        assert!(w.raining, "inside the band the rain stays on");
    }

    #[test]
    fn the_setting_overrides_auto_and_fades() {
        let (mut w, mut clock) = (Wetness::default(), 0);
        assert!(
            run(&mut w, &mut clock, 2.0, 0, WeatherMode::Rain) > 0.45,
            "Rain fades in"
        );
        assert_eq!(run(&mut w, &mut clock, 3.0, 0, WeatherMode::Rain), 1.0);
        assert_eq!(
            run(&mut w, &mut clock, 4.2, 4, WeatherMode::Clear),
            0.0,
            "Clear wins over puddles"
        );
    }

    #[test]
    fn bad_input_never_poisons_the_state() {
        let mut w = Wetness::default();
        for t in 0..10 {
            let shown = w.step(f32::NAN, 4, t, WeatherMode::Auto);
            assert!(shown.is_finite());
        }
        assert!(w.level().is_finite());
    }

    #[test]
    fn the_rain_source_sinks_to_the_horizon_as_speed_rises() {
        assert_eq!(rain_source(0.0, 0.0), vec2(0.0, -SOURCE_MAX), "parked: straight down");
        let at = |mph: f32| -rain_source(0.0, mph / 2.236_94).y;
        assert!((at(40.0) - 113.4).abs() < 1.0, "40 mph: {}", at(40.0));
        assert!((at(96.0) - 47.3).abs() < 1.0, "96 mph: {}", at(96.0));
        assert!(at(20.0) > at(60.0) && at(60.0) > at(130.0));
        assert!(at(5.0) <= SOURCE_MAX);
    }

    #[test]
    fn reverse_never_puts_the_source_behind_the_camera_and_drift_slides_it() {
        assert!(rain_source(0.0, -10.0).y < 0.0, "reverse: still above the horizon");
        let left = rain_source(-6.0, 26.0);
        let right = rain_source(6.0, 26.0);
        assert!(
            left.x < 0.0 && right.x > 0.0,
            "the source sits on the side the car travels to"
        );
        assert!((right.x + left.x).abs() < 1e-3, "mirrored");
        assert!(rain_source(f32::NAN, f32::INFINITY).is_finite());
    }

    #[test]
    fn the_wet_road_reflects_most_near_the_horizon() {
        let r = |px: f32| wet_reflectance(px);
        assert!((r(5.0) - 0.90).abs() < 0.02, "{}", r(5.0));
        assert!((r(120.0) - 0.12).abs() < 0.01, "{}", r(120.0));
        assert!((r(208.0) - 0.047).abs() < 0.005, "{}", r(208.0));
        let mut last = 1.0;
        for px in 0..260 {
            let v = r(px as f32);
            assert!(v <= last + 1e-6, "falls monotonically");
            last = v;
        }
        assert!(r(f32::NAN).is_finite());
    }
}
