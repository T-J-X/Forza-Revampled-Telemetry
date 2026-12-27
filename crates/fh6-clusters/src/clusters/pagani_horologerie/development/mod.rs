//! Pagani Horologerie (`ClusterTheme::PaganiHorologerie`), catalog row 8.
//! Hypercar category, Classic Analog family, cockpit. A recreation of the Pagani Utopia cluster
//! (`RESEARCH.md`): a light aluminium binnacle with two dials (rev counter left, speedometer right),
//! each with a satin-black printed ring, a spun silver centre and a porthole at 6 o'clock whose wheel
//! turns with its hand, and between them the screen: the gear on its drum, the speed in figures, four
//! rows and two bars, in the car's own type and colours (board v4.5; plate v8, in the light of TJX's
//! film render). The binnacle is the dash's housing ([`crate::housing`]): with it off, both dials
//! stand cut out at their collars and the screen has a rolled edge of its own.
//!
//! The rev indication lives in two parts the car has (TJX's golden rule): the band on the rev
//! counter's printed ring, which fills from `stage2` × the live shift rpm, and the two bowed light lines
//! round the gear, warm and steady at the shift and red on the limiter; the hub lamp warms with them.
//! Only the band's tip strobes, and only on the limiter ([`stages`]). The rev scale ends one step above
//! the limiter; its red end is print from the live shift rpm up, lit from the shift on ([`scale`]).
//!
//! Modules: [`geom`] (the zone table), [`hardware`] (the plate and sprites), [`scale`], [`numerals`],
//! [`stages`], [`needles`], [`drum`], [`porthole`], [`readout`] and `draw`.
pub(crate) mod draw;
pub(crate) mod drum;
pub(crate) mod geom;
pub(crate) mod hardware;
pub(crate) mod needles;
pub(crate) mod numerals;
pub(crate) mod porthole;
pub(crate) mod readout;
pub(crate) mod scale;
pub(crate) mod stages;

use crate::common::{face_light, VirtualLight};
use crate::housing;
use draw::{Faces, Still};
use drum::Drum;
use fh6_core::theme::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Cluster, FontId, FontRole, FrameInput, Layout, Logo, Painter, Signals};
use needles::{Needle, Rest, RevHand, Sweep};
use porthole::Spin;
use readout::Readouts;
use scale::Scale;
use stages::RevState;

/// A frame gap after which the dash snaps instead of animating (a resume from pause).
const RESUME_DT: f32 = 0.09;
/// A move of the speed hand under this (km/h or mph) cannot be seen: 0.02 is a twentieth of a pixel
/// at the tip.
const SPEED_STILL: f32 = 0.02;

/// Whether a frame of `dt` seconds carries the motion of the one before on: not after a gap, and not while
/// the dash waits for its pictures, when its time stands still ([`FrameInput::held`]).
fn runs_on(dt: f32) -> bool {
    dt > 0.0 && dt < RESUME_DT
}

/// Pagani Horologerie.
#[derive(Debug, Clone)]
pub struct PaganiHorologerie {
    faces: Faces,
    own: Faces,
    role_display: FontId,
    seen_display: FontId,
    sprites: hardware::Sprites,
    sig: Signals,
    stages: RevStages,
    rev: RevState,
    rev_scale: Scale,
    tach: RevHand,
    speed: Needle,
    sweep: Sweep,
    /// The hands' angles (kit radians) and their portholes' wheels (radians from rest).
    tach_angle: f32,
    speed_angle: f32,
    tach_wheel: f32,
    speed_wheel: f32,
    /// Each wheel's smoothed spin, which sets its blur.
    tach_spin: Spin,
    speed_spin: Spin,
    drum: Drum,
    readouts: Readouts,
    light: VirtualLight,
    /// How bright the driver wants the parts that never change (the Face light setting).
    still: Still,
    /// Whether the binnacle stands round the instruments (the Housing setting).
    housed: bool,
    logo: Logo,
    fresh: bool,
}

impl PaganiHorologerie {
    /// Builds the cluster: faces, springs and the rendered hardware (procedural without it).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let sprites = hardware::Sprites::load(setup);
        let t = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            bold: setup.fonts.find("Outfit", 600, false).unwrap_or(display),
            figure: setup.fonts.find("Outfit", 500, false).unwrap_or(display),
            label: setup.fonts.find("Outfit", 500, false).unwrap_or(text),
            cut: setup.fonts.find("STIX Two Text", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
        };
        let rev_scale = Scale::rev(0.0);
        Self {
            faces,
            own: faces,
            role_display: display,
            seen_display: display,
            sprites,
            sig: Signals::default(),
            stages: t.rev_stages,
            rev: RevState::new(),
            rev_scale,
            tach: RevHand::new(t.springs.needle),
            speed: Needle::new(t.springs.needle, SPEED_STILL),
            sweep: Sweep::new(),
            tach_angle: scale::ZERO,
            speed_angle: scale::ZERO,
            tach_wheel: 0.0,
            speed_wheel: 0.0,
            tach_spin: Spin::new(),
            speed_spin: Spin::new(),
            drum: Drum::new(drum::ROLL_SPRING),
            readouts: Readouts::new(),
            light: VirtualLight::new(t),
            still: Still::REAL,
            housed: true,
            logo: Logo::default(),
            fresh: true,
        }
    }

    /// The font the driver picked replaces the figures' faces; the dash's own come back with the
    /// default choice.
    fn choose_faces(&mut self, display: FontId) {
        if display == self.seen_display {
            return;
        }
        self.seen_display = display;
        self.faces = if display == self.role_display {
            self.own
        } else {
            Faces {
                bold: display,
                figure: display,
                ..self.own
            }
        };
    }
}

impl Cluster for PaganiHorologerie {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.choose_faces(input.fonts.display);
        self.still = Still::of(face_light::chosen(input.config, ClusterTheme::PaganiHorologerie));
        self.housed = housing::shown(input.config, ClusterTheme::PaganiHorologerie);
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        let (rev_scale, speed_scale) = (Scale::rev(sig.limiter_rpm), Scale::speed(sig.unit));
        // Everything that moves jumps to its value on the first frame and on every frame before the dash
        // shows, when a race starts or stops, after a gap, and when a dial's scale changes under its hand.
        let snap = self.fresh
            || !runs_on(dt)
            || sig.race_on != self.sig.race_on
            || sig.unit != self.sig.unit
            || rev_scale != self.rev_scale;
        let shifted = !snap && sig.gear != self.sig.gear;
        (self.sig, self.rev_scale, self.fresh) = (sig, rev_scale, false);

        self.rev.update(&sig, &self.stages, input.limiter_style, dt);
        let was_sweeping = self.sweep.animating();
        self.sweep
            .update(sig.race_on, input.reduced_flash, input.telemetry.speed_ms, dt);
        let sweeping = self.sweep.animating();
        let rpm = self.sweep.apply(sig.rpm.max(0.0), rev_scale.full);
        let speed = self.sweep.apply(sig.speed.max(0.0), speed_scale.full);
        // Keep the measured sweep linear. On departure, clear all spring history
        // from the sweep before displaying the first live sample.
        let stopped = was_sweeping && !sweeping;
        if snap || sweeping || stopped {
            self.tach.snap(rpm);
            self.speed.snap(speed);
        } else {
            let rest = Rest::of(&sig, self.rev.top(), input.telemetry.throttle_pct());
            self.tach.update(rpm, sig.rpm_rate, rest, shifted, dt);
            self.speed.update(speed, 0.0, dt);
        }
        if snap {
            self.drum.snap(sig.gear);
        } else {
            self.drum.update(sig.gear, dt);
        }
        self.tach_angle = rev_scale.angle(self.tach.value());
        self.speed_angle = speed_scale.angle(self.speed.value());
        for (angle, ratio, wheel, spin) in [
            (
                self.tach_angle,
                porthole::TACH_RATIO,
                &mut self.tach_wheel,
                &mut self.tach_spin,
            ),
            (
                self.speed_angle,
                porthole::SPEED_RATIO,
                &mut self.speed_wheel,
                &mut self.speed_spin,
            ),
        ] {
            let turned = porthole::wheel_angle(angle - scale::ZERO, ratio);
            if snap || stopped {
                spin.reset();
            } else if dt > 0.0 {
                spin.update((turned - *wheel).to_degrees() / dt, dt);
            }
            *wheel = turned;
        }
        self.readouts.update(input.telemetry, &sig, snap, dt);
        self.light.update(sig.g_lat, dt);
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        self.draw_all(p, layout.envelope);
    }

    fn animating(&self) -> bool {
        self.rev.animating()
            || self.tach.animating()
            || self.speed.animating()
            || self.sweep.animating()
            || self.drum.animating()
            || self.tach_spin.blurred()
            || self.speed_spin.blurred()
            || self.readouts.animating()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(PaganiHorologerie::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// While its pictures load, every frame arrives with a `dt` of 0: the hands must stand at the engine's
    /// value of the frame in which the dash shows, not at that of the first one it waited through.
    #[test]
    fn a_dash_that_waits_or_comes_back_from_a_gap_jumps_to_its_values() {
        assert!(runs_on(1.0 / 60.0) && runs_on(1.0 / 144.0) && runs_on(1.0 / 30.0));
        assert!(!runs_on(0.0) && !runs_on(RESUME_DT) && !runs_on(0.25));
    }
}
