//! The rev lights: which stage the revs are in, and how bright each lamp is in it
//! (REV-LIMITER-SPEC §4 and RL4 to RL17).
//!
//! 1. A stage is read from [`Signals`] alone and comes on at the crossing frame: no spring and no
//!    ramp decides it.
//! 2. On the limiter one small piece flashes, the double baton's inlay ([`Lights::inlay`]), on the
//!    engine's own limiter frames (`on_limiter`). Everything else (the red sector, the sunk shift
//!    lamps) keys on the held look (`limiter_held`), so an engine that bounces deep off its cut
//!    cannot make a large area flicker.
//! 3. In the calm styles, Breath and Steady, the inlay keys on the held look too, and the breath
//!    runs on from the first limiter frame.

use super::motion::Lamp;
use fh6_kit::{LimiterStyle, Signals, Strobe, StrobeClock};

/// The build-up stage starts at this fraction of the shift point (REV-LIMITER-SPEC §4).
pub const BUILD_FROM: f32 = 0.9;
/// What the shift lamps keep once the red sector is lit, so that the shift stays the brightest
/// state (RL11).
pub const SHIFT_ON_LIMITER: f32 = 0.4;
/// What the strobe keeps of its light in its dark half, so that a still never looks unlit.
const STROBE_FLOOR: f32 = 0.2;

/// The rev stage (REV-LIMITER-SPEC §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    /// Under the build-up.
    #[default]
    Rest,
    /// From [`BUILD_FROM`] of the shift point.
    Build,
    /// At the shift point: steady.
    Shift,
    /// On the limiter, and for the kit's hold after it.
    Limiter,
}

/// The rev stage of this frame. The shift state lets go only once the rpm is `hysteresis` rpm under
/// the shift point (tokens `revStages.hysteresisRpm`, RL10), so an engine that hovers there never
/// flickers. With no gear to shift to only the limiter shows (RL17).
fn stage_of(s: &Signals, was: Stage, hysteresis: f32) -> Stage {
    let held = matches!(was, Stage::Shift | Stage::Limiter);
    if s.limiter_held {
        Stage::Limiter
    } else if s.no_shift_cue || !s.rpm.is_finite() || s.shift_rpm < 1.0 {
        Stage::Rest
    } else if s.rpm >= s.shift_rpm || (held && s.rpm >= s.shift_rpm - hysteresis) {
        Stage::Shift
    } else if s.rpm >= BUILD_FROM * s.shift_rpm {
        Stage::Build
    } else {
        Stage::Rest
    }
}

/// The rev lights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lights {
    stage: Stage,
    /// Release hysteresis of the shift state (rpm).
    hysteresis: f32,
    style: LimiterStyle,
    strobe: StrobeClock,
    /// The shift light (the fill, the setting, the lume) and the red sector.
    shift: Lamp,
    red: Lamp,
}

impl Lights {
    /// All dark; `hysteresis` is the tokens' `revStages.hysteresisRpm`.
    #[must_use]
    pub fn new(hysteresis: f32) -> Self {
        Self {
            stage: Stage::Rest,
            hysteresis,
            style: LimiterStyle::default(),
            strobe: StrobeClock::default(),
            shift: Lamp::default(),
            red: Lamp::default(),
        }
    }

    /// Advances one frame, with the driver's limiter `style`.
    pub fn update(&mut self, s: &Signals, style: LimiterStyle, dt: f32) {
        self.stage = stage_of(s, self.stage, self.hysteresis);
        self.style = style;
        self.strobe.update(s.limiter_light_on(style), dt);
        self.shift.update(self.shifting() && !s.no_shift_cue, dt);
        self.red.update(self.stage == Stage::Limiter, dt);
    }

    /// Takes the frame as it is, with nothing left of the one before: another car, a dash that was
    /// hidden.
    pub fn snap(&mut self, s: &Signals, style: LimiterStyle) {
        *self = Self::new(self.hysteresis);
        self.update(s, style, 0.0);
    }

    /// The stage of this frame.
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    fn shifting(&self) -> bool {
        matches!(self.stage, Stage::Shift | Stage::Limiter)
    }

    /// How bright the shift lamps are: whole at the shift point, sunk while the red sector is lit, and
    /// dark for good with no gear to shift to (RL17).
    #[must_use]
    pub fn shift(&self) -> f32 {
        self.shift.level() * (1.0 - (1.0 - SHIFT_ON_LIMITER) * self.red.level())
    }

    /// How bright the red sector is.
    #[must_use]
    pub fn red(&self) -> f32 {
        self.red.level()
    }

    /// How bright the double baton's inlay is: dark until the limiter, then the dash's one flash in
    /// the driver's style.
    #[must_use]
    pub fn inlay(&self) -> f32 {
        if self.stage != Stage::Limiter {
            return 0.0;
        }
        Strobe::LIMITER
            .limiter_light(&self.strobe, self.strobe.t(), self.style)
            .max(STROBE_FLOOR)
    }

    /// True while a light changes without a new packet.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.stage == Stage::Limiter || self.shift.animating() || self.red.animating()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{Gear, SignalSmoother, Tokens, LIMITER_HOLD_S};

    /// Tokens `revStages.hysteresisRpm`.
    const HYST: f32 = 120.0;

    fn sig(rpm: f32) -> Signals {
        Signals {
            rpm,
            idle_rpm: 900.0,
            shift_rpm: 7760.0,
            max_rpm: 8000.0,
            limiter_rpm: 8000.0,
            gear: Gear::Forward(4),
            ..Signals::default()
        }
    }

    fn on_limiter(rpm: f32) -> Signals {
        Signals {
            on_limiter: true,
            limiter_held: true,
            ..sig(rpm)
        }
    }

    #[test]
    fn stages_follow_the_rev_limiter_spec() {
        let from_rest = |s: &Signals| stage_of(s, Stage::Rest, HYST);
        assert_eq!(from_rest(&sig(4600.0)), Stage::Rest);
        assert_eq!(from_rest(&sig(7350.0)), Stage::Build);
        assert_eq!(from_rest(&sig(7760.0)), Stage::Shift, "on the crossing frame (RL9)");
        let mut s = on_limiter(8000.0);
        assert_eq!(from_rest(&s), Stage::Limiter);
        // RL17: no shift cue, but the limiter still shows.
        s.no_shift_cue = true;
        assert_eq!(from_rest(&s), Stage::Limiter);
        let mut s = sig(7800.0);
        s.no_shift_cue = true;
        assert_eq!(from_rest(&s), Stage::Rest);
        assert_eq!(from_rest(&sig(f32::NAN)), Stage::Rest);
    }

    #[test]
    fn the_limiter_never_shows_before_the_shift_at_any_shift_point_of_the_driver() {
        // RL6, on a steady climb of 3,700 rpm in a second.
        let climb: Vec<f32> = (0..=120).map(|i| 5000.0 + 3700.0 * i as f32 / 120.0).collect();
        for pct in [0.80, 0.97, 1.00] {
            let config = AppConfig {
                shift_point_pct: Some(pct),
                ..AppConfig::default()
            };
            let mut lights = styled(LimiterStyle::Steady);
            let frames = drive_with(&config, &mut SignalSmoother::new(), &mut lights, 4, &climb, 120.0);
            let first = |stages: &[Stage]| {
                frames
                    .iter()
                    .position(|l| stages.contains(&l.stage()))
                    .expect("the climb gets there")
            };
            let limiter = first(&[Stage::Limiter]);
            assert!(first(&[Stage::Shift, Stage::Limiter]) <= limiter, "at {pct}");
            for l in &frames[limiter..] {
                assert!(l.stage() == Stage::Limiter && l.shift() > 0.0, "at {pct}");
            }
        }
    }

    #[test]
    fn with_no_gear_to_shift_to_the_limiter_lights_no_shift_lamp() {
        // RL17: top gear and electric cars. The red sector and the flash show, the amber does not.
        let mut s = on_limiter(8000.0);
        s.no_shift_cue = true;
        let mut lights = Lights::new(HYST);
        for _ in 0..30 {
            lights.update(&s, LimiterStyle::Steady, 1.0 / 60.0);
            assert_eq!([lights.shift(), lights.red(), lights.inlay()], [0.0, 1.0, 1.0]);
        }
    }

    #[test]
    fn the_shift_state_releases_120_rpm_under_the_shift_point() {
        // RL10: an engine that hovers round the shift point keeps the shift state ...
        for rpm in [7759.0, 7700.0, 7640.0] {
            assert_eq!(stage_of(&sig(rpm), Stage::Shift, HYST), Stage::Shift, "{rpm}");
            assert_eq!(
                stage_of(&sig(rpm), Stage::Limiter, HYST),
                Stage::Shift,
                "{rpm} off the limiter"
            );
            assert_eq!(
                stage_of(&sig(rpm), Stage::Build, HYST),
                Stage::Build,
                "{rpm} on the way up"
            );
        }
        // ... and the first frame under the band lets go of it, an upshift included.
        assert_eq!(stage_of(&sig(7639.0), Stage::Shift, HYST), Stage::Build);
        assert_eq!(stage_of(&sig(5600.0), Stage::Limiter, HYST), Stage::Rest);
    }

    #[test]
    fn holding_past_the_shift_point_never_becomes_the_limiter() {
        // RL7: two seconds between the shift point and the limiter stay the steady shift state.
        let mut lights = Lights::new(HYST);
        for _ in 0..240 {
            lights.update(&sig(7850.0), LimiterStyle::Strobe, 1.0 / 120.0);
            assert_eq!(lights.stage(), Stage::Shift);
            assert_eq!([lights.shift(), lights.red(), lights.inlay()], [1.0, 0.0, 0.0]);
        }
    }

    /// The lights of each frame of `rpms` in `gear`, through the kit's own smoother.
    fn drive(smoother: &mut SignalSmoother, lights: &mut Lights, gear: u8, rpms: &[f32], hz: f32) -> Vec<Lights> {
        drive_with(&AppConfig::default(), smoother, lights, gear, rpms, hz)
    }

    fn drive_with(
        config: &AppConfig,
        smoother: &mut SignalSmoother,
        lights: &mut Lights,
        gear: u8,
        rpms: &[f32],
        hz: f32,
    ) -> Vec<Lights> {
        let tokens = Tokens::default();
        rpms.iter()
            .map(|&rpm| {
                let packet = FH6TelemetryData {
                    is_race_on: 1,
                    engine_max_rpm: 8700.0,
                    engine_idle_rpm: 900.0,
                    current_engine_rpm: rpm,
                    gear,
                    ..FH6TelemetryData::default()
                };
                let s = smoother.update(&packet, config, &tokens, 1.0 / hz);
                lights.update(&s, lights.style, 1.0 / hz);
                *lights
            })
            .collect()
    }

    fn styled(style: LimiterStyle) -> Lights {
        Lights {
            style,
            ..Lights::new(HYST)
        }
    }

    /// Two seconds on a cut that drops the revs by `drop`, eight times a second.
    fn bounce(drop: f32, hz: f32) -> Vec<f32> {
        (0..(2.0 * hz) as usize)
            .map(|i| {
                let cut = (i as f32 / hz * 8.0).fract() >= 0.4;
                8690.0 * if cut { 1.0 - drop } else { 1.0 }
            })
            .collect()
    }

    #[test]
    fn a_deep_bounce_off_the_limiter_flashes_nothing_but_the_inlay() {
        for hz in [60.0, 120.0, 144.0] {
            for drop in [0.03, 0.05, 0.08] {
                let rpms = bounce(drop, hz);
                for style in LimiterStyle::ALL {
                    let what = format!("{style}, {drop} at {hz} Hz");
                    let frames = drive(&mut SignalSmoother::new(), &mut styled(style), 4, &rpms, hz);
                    for l in &frames {
                        assert_eq!(l.stage(), Stage::Limiter, "{what}");
                        assert_eq!([l.shift(), l.red()], [frames[0].shift(), 1.0], "{what}");
                    }
                    assert!((frames[0].shift() - SHIFT_ON_LIMITER).abs() < 1e-6, "{what}");
                    let inlay: Vec<f32> = frames.iter().map(Lights::inlay).collect();
                    assert!(inlay[0] >= 0.6, "{what}: lit on its first frame");
                    match style {
                        LimiterStyle::Strobe => {
                            assert!(inlay.iter().all(|v| *v == 1.0 || *v == STROBE_FLOOR), "{what}");
                            assert!(inlay.contains(&STROBE_FLOOR), "{what}: it flashes");
                        }
                        // 2 Hz at 40% depth: at most 0.2 x TAU x 2 a second.
                        LimiterStyle::Breath => {
                            let most = 0.4 * std::f32::consts::TAU / hz * 1.01;
                            assert!(inlay.windows(2).all(|w| (w[1] - w[0]).abs() <= most), "{what}");
                            assert!(inlay.iter().all(|v| *v >= 0.6 - 1e-3), "{what}");
                        }
                        LimiterStyle::Steady => assert!(inlay.iter().all(|v| *v == 1.0), "{what}"),
                    }
                }
            }
        }
    }

    #[test]
    fn the_limiter_look_ends_with_the_upshift_or_half_a_second_after_the_cut() {
        for style in LimiterStyle::ALL {
            let hz = 60.0;
            let (mut smoother, mut lights) = (SignalSmoother::new(), styled(style));
            drive(&mut smoother, &mut lights, 4, &[8690.0; 30], hz);
            let up = drive(&mut smoother, &mut lights, 5, &[6900.0; 30], hz);
            assert_eq!(up[0].stage(), Stage::Rest, "{style}: on the shift's own frame");
            assert_eq!(up[0].inlay(), 0.0);
            assert!(up[19].red() == 0.0 && !up[19].animating(), "{style}: gone and still");
            // A lift that stays over the shift stage's release: the limiter look, then the shift.
            let (mut smoother, mut lights) = (SignalSmoother::new(), styled(style));
            drive(&mut smoother, &mut lights, 4, &[8690.0; 30], hz);
            let lift = drive(&mut smoother, &mut lights, 4, &[8400.0; 60], hz);
            let held = lift.iter().take_while(|l| l.stage() == Stage::Limiter).count() as f32 / hz;
            assert!((held - LIMITER_HOLD_S).abs() <= 2.0 / hz, "{style}: {held} s");
            assert_eq!(lift[59].stage(), Stage::Shift, "{style}");
            assert_eq!([lift[59].shift(), lift[59].red(), lift[59].inlay()], [1.0, 0.0, 0.0]);
        }
    }

    #[test]
    fn another_car_leaves_nothing_of_the_last_ones_lights() {
        let mut lights = Lights::new(HYST);
        lights.update(&on_limiter(8000.0), LimiterStyle::Strobe, 0.016);
        // 60 rpm under the next car's shift point: its build-up, not the last one's held shift.
        lights.snap(&sig(7700.0), LimiterStyle::Strobe);
        assert_eq!(lights.stage(), Stage::Build);
        assert_eq!([lights.shift(), lights.red(), lights.inlay()], [0.0; 3]);
        lights.snap(&on_limiter(8000.0), LimiterStyle::Steady);
        assert_eq!([lights.red(), lights.inlay()], [1.0; 2], "and whole at once");
    }
}
