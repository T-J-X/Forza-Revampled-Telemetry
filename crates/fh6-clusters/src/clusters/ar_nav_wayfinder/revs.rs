//! The rev limiter of this dash as numbers: how far the lamps along both kerbs are lit, and what
//! shows at the gear. One instrument with one set of thresholds, all of them the shared
//! [`Signals`] values (rev-limiter law RL1 to RL22).
//!
//! | Stage | From | Kerb lamps | Sill under the gear | Beads at the gear ends |
//! |---|---|---|---|---|
//! | Rest | any rpm | lit up to the rpm, dim | off | off |
//! | Build | first rev stage × shift rpm | lit up to the rpm, brightening | off | off |
//! | Shift | shift rpm, until 120 rpm below it | lit to the gear in the shift colour, steady | on, steady | off |
//! | Limiter | the limiter latch | as at the shift | on, steady | strobe at 10 Hz |
//!
//! Lamps have no inertia, so nothing here eases the rpm. A lamp is full on its first frame and
//! goes out by decay, as an LED under a diffuser does. With no gear to shift to
//! ([`Signals::no_shift_cue`]) the lamps still show the rpm, and only the limiter's beads light.

use fh6_kit::cluster::MIN_LIMITER_RPM;
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, Signals, Strobe, StrobeClock};

/// Lamps along each kerb whose light on the road is followed one by one.
pub const LAMPS: usize = 10;

/// Time constant of a lamp going out (s): tokens `shiftLights`, 7% left after four frames.
const RELEASE_S: f32 = 0.025;
/// Light the beads keep in the strobe's dark half, so a still picture of it is not idle.
const DARK_HALF: f32 = 0.2;
/// A drop smaller than this near the limiter is a bounce off it (rpm).
const BOUNCE_RPM: f32 = 200.0;
/// How long a bounce holds the peak (s).
const BOUNCE_S: f32 = 0.1;
/// How fast a held peak then sinks to the rpm (rpm/s).
const SINK_RPM_S: f32 = 400.0;

/// What the revs ask of the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    /// Nothing.
    #[default]
    Rest,
    /// The shift point is coming.
    Build,
    /// Shift now.
    Shift,
    /// On the limiter.
    Limiter,
}

/// The token values the stages read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevSteps {
    /// First rev stage, as a fraction of the shift rpm.
    pub build: f32,
    /// The shift state goes off this far below the shift rpm.
    pub release_rpm: f32,
}

/// The rev limiter this frame. A new one ([`Revs::default`]) shows the live state on its first
/// [`Revs::update`] with nothing left over from before.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Revs {
    stage: Stage,
    /// The shift state, with its release.
    shift: bool,
    fill: f32,
    mark: Option<f32>,
    heat: f32,
    lamps: [f32; LAMPS],
    clock: StrobeClock,
    bead: f32,
    peak: Peak,
    fading: bool,
}

impl Revs {
    /// Advances with this frame's signals.
    pub fn update(&mut self, sig: &Signals, steps: RevSteps, dt: f32, reduced_flash: bool) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        let limiter = finite_or(sig.limiter_rpm, 0.0);
        let shift = finite_or(sig.shift_rpm, 0.0);
        let dt = finite_or(dt, 0.0).max(0.0);
        let known = limiter >= MIN_LIMITER_RPM;
        let cue = known && shift >= 1.0 && !sig.no_shift_cue;

        let held = self.shift && rpm >= shift - steps.release_rpm;
        self.shift = cue && (sig.on_limiter || rpm >= shift || held);
        let build = finite_or(steps.build, 0.75).clamp(0.0, 0.99);
        self.heat = match (cue, self.shift) {
            (false, _) => 0.0,
            (true, true) => 1.0,
            (true, false) => ((rpm / shift - build) / (1.0 - build)).clamp(0.0, 1.0),
        };
        self.stage = if sig.on_limiter {
            Stage::Limiter
        } else if self.shift {
            Stage::Shift
        } else if self.heat > 0.0 {
            Stage::Build
        } else {
            Stage::Rest
        };

        let shown = self.peak.follow(rpm, limiter, sig.gear, dt);
        self.fill = match (known, self.shift) {
            (false, _) => 0.0,
            (true, true) => 1.0,
            (true, false) => (shown / limiter).clamp(0.0, 1.0),
        };
        self.mark = cue.then(|| (shift / limiter).clamp(0.0, 1.0));

        self.fading = false;
        for (i, lamp) in self.lamps.iter_mut().enumerate() {
            let target = (self.fill * LAMPS as f32 - i as f32).clamp(0.0, 1.0);
            *lamp = release(*lamp, target, dt);
            self.fading |= *lamp > target;
        }

        self.clock.update(sig.on_limiter, dt);
        self.bead = if !sig.on_limiter {
            release(self.bead, 0.0, dt)
        } else if reduced_flash {
            Strobe::breath(self.clock.t())
        } else if Strobe::LIMITER.lit(&self.clock) {
            1.0
        } else {
            DARK_HALF
        };
    }

    /// What the revs ask of the driver.
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// True from the shift point on: the kerbs take the shift colour and the sill lights. Steady,
    /// also on the limiter.
    #[must_use]
    pub fn shift(&self) -> bool {
        self.shift
    }

    /// The lit part of each kerb: 0 at the near end, 1 at the gear, which is the limiter.
    #[must_use]
    pub fn fill(&self) -> f32 {
        self.fill
    }

    /// Where along the kerb the shift point lies; `None` when there is no shift to show.
    #[must_use]
    pub fn mark(&self) -> Option<f32> {
        self.mark
    }

    /// How close the shift is: 0 up to the first rev stage, 1 at the shift point.
    #[must_use]
    pub fn heat(&self) -> f32 {
        self.heat
    }

    /// The light each stretch of kerb throws on the road, from the near end, 0 to 1.
    #[must_use]
    pub fn lamps(&self) -> &[f32; LAMPS] {
        &self.lamps
    }

    /// The light of the two limiter beads, 0 to 1.
    #[must_use]
    pub fn bead(&self) -> f32 {
        self.bead
    }

    /// True while the picture changes without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.fading || self.bead > 0.0
    }
}

/// A lamp on its way to `target`: up at once, down by decay.
fn release(level: f32, target: f32, dt: f32) -> f32 {
    let left = (level - target) * (-dt / RELEASE_S).exp();
    if left > 1e-3 {
        target + left
    } else {
        target
    }
}

/// The highest rpm of a bounce off the limiter, so the lamps rest on it instead of buzzing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Peak {
    rpm: f32,
    /// Time since the rpm was last there (s).
    age: f32,
    gear: Gear,
}

impl Peak {
    /// The rpm to show: the peak during a bounce, else the rpm itself.
    fn follow(&mut self, rpm: f32, limiter: f32, gear: Gear, dt: f32) -> f32 {
        let drop = self.rpm - rpm;
        let near = limiter >= MIN_LIMITER_RPM && rpm >= limiter - BOUNCE_RPM;
        if near && gear == self.gear && drop > 0.0 && drop < BOUNCE_RPM {
            self.age += dt;
            if self.age > BOUNCE_S {
                self.rpm = (self.rpm - SINK_RPM_S * dt).max(rpm);
            }
        } else {
            self.rpm = rpm;
            self.age = 0.0;
        }
        self.gear = gear;
        self.rpm
    }
}

#[cfg(test)]
mod tests;
