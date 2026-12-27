//! Z Nismo Sport (`ClusterTheme::ZNismoSport`), catalog row 68.
//! Retro category, Modern Digital 2027 family, cockpit.
//!
//! The Nissan Z NISMO's cluster in its Sport mode (`RESEARCH.md`, board R5): a row of nine shift
//! cells, a rev counter turned so that the shift stands at noon, gear and speed beside it, two twin
//! gauges, and three small dials on the dash top.
//!
//! It draws the screen today. The ring of light round the dial, the flare behind the emblem, the
//! housing and the three dials come with their Blender plates (`TASK.md`).
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::text::FontRole;
use fh6_kit::{Cluster, FontId, FrameInput, Gear, Layout, Painter};
use needles::{RevNeedle, Wake};
use readouts::Readouts;
use row::ShiftRow;
use scale::GlidingScale;
use screen::{Lettering, Levels};

/// The board's colours in the kit's light.
mod ink;
/// How the rev needle moves.
mod needles;
/// The screen's figures and the twin gauges' readings.
mod readouts;
/// The shift row.
mod row;
/// The rev counter's uneven scale.
mod scale;
/// The drawing of the screen.
mod screen;

// Written ahead of the plates they stand on (`TASK.md`), so only the tests use them yet.
/// The three faces on the dash top.
#[cfg(test)]
mod faces;
/// How the needles on the dash top move.
#[cfg(test)]
mod pods;
#[cfg(test)]
mod tests;

/// Z Nismo Sport.
#[derive(Debug, Clone)]
pub struct ZNismoSport {
    lettering: Lettering,
    /// The pack's display face: another one in a frame is the driver's own choice.
    role_display: FontId,
    /// How far the revs fall under a lamp's own before it goes out (tokens, rpm).
    hysteresis: f32,
    wake: Wake,
    scale: GlidingScale,
    needle: RevNeedle,
    row: ShiftRow,
    levels: Levels,
    readouts: Readouts,
    gear: Gear,
    limiter_rpm: f32,
}

impl ZNismoSport {
    /// Builds the cluster: its type and its movements, at rest.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let text = setup.fonts.role(FontRole::Text);
        let row = ShiftRow::default();
        Self {
            lettering: Lettering::new(setup.fonts, text),
            role_display: setup.fonts.role(FontRole::Display),
            hysteresis: setup.tokens.rev_stages.hysteresis_rpm,
            wake: Wake::default(),
            scale: GlidingScale::new(0.0, 0.0),
            needle: RevNeedle::new(setup.tokens.springs.needle),
            levels: Levels::new(row.look(), 0.0),
            row,
            readouts: Readouts::default(),
            gear: Gear::default(),
            limiter_rpm: 0.0,
        }
    }
}

impl Cluster for ZNismoSport {
    fn update(&mut self, input: &FrameInput<'_>) {
        let (sig, dt) = (input.signals, input.dt);
        let display = input.fonts.display;
        self.lettering = self
            .lettering
            .with_hero((display != self.role_display).then_some(display));
        let jump = self.wake.jumps(sig.race_on, dt);
        if jump {
            self.scale = GlidingScale::new(sig.limiter_rpm, sig.shift_rpm);
        } else {
            self.scale.update(sig.limiter_rpm, sig.shift_rpm, dt);
        }
        self.needle.update(sig, jump, dt);
        self.row.update(sig, self.hysteresis, input.limiter_style, dt);
        self.readouts.update(sig, input.telemetry, jump, dt);
        self.gear = sig.gear;
        self.limiter_rpm = finite_or(sig.limiter_rpm, 0.0);
        let revs = finite_or(sig.rpm, 0.0) / finite_or(sig.shift_rpm, 0.0).max(1.0);
        self.levels = Levels::new(self.row.look(), revs);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let scale = self.scale.scale();
        let revs = self.needle.rpm();
        screen::shift_row(p, &self.row);
        screen::dial(p, &self.lettering, scale, revs, self.limiter_rpm, &self.levels);
        screen::needle(p, scale.angle(revs), &self.levels);
        screen::figures(p, &self.lettering, self.gear, self.row.look(), &self.readouts);
        screen::twins(p, &self.lettering, &self.readouts);
    }

    fn animating(&self) -> bool {
        self.scale.animating() || self.needle.animating() || self.row.animating() || self.readouts.animating()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(ZNismoSport::new(setup))
}
