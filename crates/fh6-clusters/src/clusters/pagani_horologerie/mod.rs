//! Pagani Horologerie (`ClusterTheme::PaganiHorologerie`), catalog row 8.
//! Hypercar category, Classic Analog family, cockpit. A recreation of the Pagani Utopia cluster
//! (`RESEARCH.md`): two bright-metal dials in a satin crescent (rev counter left, speedometer
//! right), a porthole at 6 o'clock in each whose crown wheel turns with its needle, and the
//! central screen holding the gear drum and six figures (board v3.1, R0 PASS; plate v5.1,
//! Tools · Asset check PASS and Lead · Design's stage-4 look, 2026-12-16).
//!
//! The rev indication is built into the tach's own chapter ring (TJX's golden rule): it fills from
//! `stage2` × the live shift rpm, turns warm and steady at the shift, and red and strobing only on
//! the limiter; the drum lip echoes the shift and the limiter, and the hub lamp warms at the shift
//! and never strobes ([`stages`]). The red zone runs from the live shift rpm to the live limiter
//! and the rev scale ends one step above the limiter ([`scale`]).
//!
//! Modules: [`geom`] (the zone table), [`hardware`] (the plate and sprites), [`scale`],
//! [`stages`], [`needles`], [`drum`], [`porthole`], [`readout`] and `draw`.
pub(crate) mod draw;
pub(crate) mod drum;
pub(crate) mod geom;
pub(crate) mod hardware;
pub(crate) mod needles;
pub(crate) mod porthole;
pub(crate) mod readout;
pub(crate) mod scale;
pub(crate) mod stages;

use crate::common::VirtualLight;
use draw::Faces;
use drum::Drum;
use fh6_kit::cluster::Setup;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Cluster, FontId, FontRole, FrameInput, Layout, Logo, Painter, Signals};
use needles::{Needle, Sweep};
use readout::Readouts;
use scale::Scale;
use stages::RevState;

/// A frame gap after which the dash snaps instead of animating (a resume from pause).
const RESUME_DT: f32 = 0.09;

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
    tach: Needle,
    speed: Needle,
    sweep: Sweep,
    tach_angle: f32,
    speed_angle: f32,
    tach_wheel: f32,
    speed_wheel: f32,
    /// Each crown wheel's smoothed spin, which sets its blur.
    tach_spin: porthole::Spin,
    speed_spin: porthole::Spin,
    drum: Drum,
    readouts: Readouts,
    light: VirtualLight,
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
        let wide = setup.fonts.role(FontRole::Wide);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            numeral: setup.fonts.find("Saira Semi Condensed", 700, false).unwrap_or(display),
            value: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 700, false).unwrap_or(text),
            wide,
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
            tach: Needle::new(t.springs.needle),
            speed: Needle::new(t.springs.needle),
            sweep: Sweep::new(),
            tach_angle: rev_scale.angle(0.0),
            speed_angle: rev_scale.angle(0.0),
            tach_wheel: 0.0,
            speed_wheel: 0.0,
            tach_spin: porthole::Spin::new(),
            speed_spin: porthole::Spin::new(),
            drum: Drum::new(drum::ROLL_SPRING),
            readouts: Readouts::new(),
            light: VirtualLight::new(t),
            logo: Logo::default(),
            fresh: true,
        }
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
        self.sig = sig;
        let display = input.fonts.display;
        if display != self.seen_display {
            self.seen_display = display;
            self.faces = if display == self.role_display {
                self.own
            } else {
                Faces {
                    gear: display,
                    numeral: display,
                    value: display,
                    ..self.own
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        let fresh = self.fresh || dt >= RESUME_DT;

        self.rev.update(&sig, &self.stages, input.reduced_flash, dt);
        self.rev_scale = Scale::rev(sig.limiter_rpm);
        let speed_scale = Scale::speed(sig.unit);

        self.sweep.update(sig.race_on, dt);
        let rpm = self.sweep.apply(sig.rpm.max(0.0), self.rev_scale.full);
        let speed = self.sweep.apply(sig.speed.max(0.0), speed_scale.full);
        self.tach.update(rpm, sig.rpm_rate, dt);
        self.speed.update(speed, 0.0, dt);
        self.tach_angle = self.rev_scale.angle(self.tach.value());
        self.speed_angle = speed_scale.angle(self.speed.value());
        let tach_wheel = porthole::wheel_angle(self.tach_angle - scale::ZERO, porthole::TACH_RATIO);
        let speed_wheel = porthole::wheel_angle(self.speed_angle - scale::ZERO, porthole::SPEED_RATIO);
        if dt > 0.0 && !fresh {
            self.tach_spin
                .update((tach_wheel - self.tach_wheel).to_degrees() / dt, dt);
            self.speed_spin
                .update((speed_wheel - self.speed_wheel).to_degrees() / dt, dt);
        } else if fresh {
            self.tach_spin.reset();
            self.speed_spin.reset();
        }
        self.tach_wheel = tach_wheel;
        self.speed_wheel = speed_wheel;

        if fresh {
            self.drum.snap(sig.gear);
        } else {
            self.drum.update(sig.gear, dt);
        }
        self.readouts.update(input.telemetry, dt);
        self.light.update(sig.g_lat, dt);
        self.fresh = false;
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
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(PaganiHorologerie::new(setup))
}
