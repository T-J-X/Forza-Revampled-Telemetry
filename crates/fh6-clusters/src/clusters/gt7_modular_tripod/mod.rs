//! GT7 Modular Tripod (`ClusterTheme::Gt7ModularTripod`), catalog row 14: Motorsport category,
//! Race Dash family, cockpit and hood.
//!
//! Gran Turismo 7's Normal View meter as TJX asked for it ("build the real GT7 in-car
//! multi-function meter", 2026-11-23): three separate pieces over the scene with no panel
//! behind them, the speedometer left, the rev pod over the multi-function display in the middle
//! and the tachometer right (`RESEARCH.md`; board r5.1, Penpot page `07 · Gt7ModularTripod`). The
//! static parts are one Blender plate per view ([`hardware`]); everything that moves, and the
//! print, is drawn on top.
//!
//! Zone table (local px round the anchor, cockpit; [`geom`] holds both views):
//!
//! | Zone | Element | Place | Rank |
//! |---|---|---|---|
//! | Rev pod | GT7's trapezoid with 100 red ticks on a shallow arch | x −312..312, y −289..−156 | 3 (1 from the shift point) |
//! | Speed · gear | the speed right-aligned to a divider on the centre line, the gear right of it | baseline y −183, caps 46 and 72 | 2 · 1 |
//! | Suggested gear | the red box right of the gear, a dark slot at rest | 66 × 56 beside the gear | 1 |
//! | Speedometer | 276° ring filled to the speed, 0 to the car's own top speed; fuel, logo, odometer | (−490, −24), r 188 | 4 |
//! | Tachometer | 276° ring filled to the revs, red band from the shift point to the limiter; boost, drivetrain | (490, −24), r 188 | 3 |
//! | Display | one of six pages: TRAIL, G-G, SLIP, POWER, BRAKE, LAP | x ±184, y −87..197 | 5 |
//! | Pedals | brake and throttle bars in brackets beside the display | x ±228, y −63..117 | 4 |
//! | Telltales | LOCK, HBK, KERB and SPIN, SLIDE, FUEL as pictograms | y 201 under each dial | 4 |
//! | Logo zone | the car's logo, its brand or the driver's name | 196 × 40 in the speedometer | 5 |
//!
//! Signature moments:
//! - **The rev pod is the shift light** (`REV-LIMITER-SPEC.md`: GT7's own tick strip, done
//!   better). It lights red from the left between GT7's alert rpm (93% of the shift point) and
//!   the shift point, and the tachometer's fill turns red on the same frame. At the shift point
//!   the whole strip is white-hot and steady, and the box names the next gear. On the limiter it
//!   is steady red up to one dark lens, with the last five lenses strobing white at 10 Hz (or
//!   breathing, or steady: the driver's limiter style). The red holds through the bounce.
//! - **Slot hand-off:** taking the shift, the red drains out of the box toward the gear in five
//!   frames while the new figure stands on its first.
//! - **Light:** lateral G swings the key light, and the plate's three renders cross-fade with it.
//!
//! The driver picks the display's page with the `config.json` key [`pages::PAGE_KEY`]; the print
//! follows the shared Face light, as its levels are the recreation's (`RESEARCH.md` §10). What FH6
//! does not send is computed and marked MODEL where it is (`RESEARCH.md` §5).
mod compact;
mod dials;
mod display;
mod gauges;
mod geom;
mod hardware;
mod icons;
mod lamps;
mod look;
mod pages;
mod pod;
mod rev;
#[cfg(test)]
mod tests;

use crate::common::face_light::{self, FaceLight};
use crate::common::gball::GBall;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    Cluster, FontId, FontRole, FrameInput, Hysteresis, Layout, Logo, Painter, Palette, PaletteSource, Signals,
};
use gauges::{Fuel, Inset, Odometer, SpeedScale};
use geom::Geom;
use hardware::Sprites;
use lamps::Telltales;
use look::Look;
use pages::{LapTable, LockBias, Page, Pager, PowerMeter, SlipMeter, Tail, Trail};
use rev::Revs;

/// A gap this long (s) ends in a snapped frame: every reading is taken as it is, so a return
/// from the pause menu replays nothing. The host caps `dt` at 0.1 s.
const RESUME_DT: f32 = 0.09;
/// The G figure waits for this change (hundredths of a g).
const G_HOLD: f32 = 3.0;

/// The faces: Michroma for the wide figures and Orbitron for the gear, GT7's squared digits,
/// and Titillium Web for the print. A display font the driver picks takes over every figure.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    figure: FontId,
    gear: FontId,
    /// Orbitron's zero has a slash that GT7's has not.
    slashed_zero: bool,
    numeral: FontId,
    /// The compact layout's numerals.
    heavy: FontId,
    label: FontId,
    bold: FontId,
    wide: FontId,
}

impl Faces {
    fn load(setup: &Setup<'_>) -> Self {
        let find = |family: &str, weight: u16| setup.fonts.find(family, weight, false);
        let text = setup.fonts.role(FontRole::Text);
        let wide = setup.fonts.role(FontRole::Wide);
        let gear = find("Orbitron", 800);
        let bold = find("Titillium Web", 700).unwrap_or(text);
        Self {
            figure: find("Michroma", 400).unwrap_or(wide),
            gear: gear.unwrap_or_else(|| setup.fonts.role(FontRole::Display)),
            slashed_zero: gear.is_some(),
            numeral: find("Titillium Web", 600).unwrap_or(text),
            heavy: bold,
            label: find("Titillium Web", 600).unwrap_or(text),
            bold,
            wide: find("Michroma", 400).unwrap_or(wide),
        }
    }

    /// These faces with the driver's display font on every figure.
    fn with_display(self, display: FontId) -> Self {
        Self {
            figure: display,
            gear: display,
            numeral: display,
            heavy: display,
            slashed_zero: false,
            ..self
        }
    }
}

/// The GT7 Modular Tripod cluster.
#[derive(Debug, Clone)]
pub struct Gt7ModularTripod {
    own: Faces,
    faces: Faces,
    role_display: FontId,
    sprites: Sprites,
    look: Look,
    light: VirtualLight,
    logo: Logo,
    sig: Signals,
    fresh: bool,
    racing: bool,
    revs: Revs,
    speed: TabularSpeed,
    speeds: SpeedScale,
    odometer: Odometer,
    fuel: Fuel,
    inset: Inset,
    drivetrain: i32,
    lamps: Telltales,
    pager: Pager,
    ball: GBall,
    tail: Tail,
    g_figure: Hysteresis,
    g_shown: i64,
    slip: SlipMeter,
    power: PowerMeter,
    bias: LockBias,
    trail: Trail,
    laps: LapTable,
}

impl Gt7ModularTripod {
    /// Builds the cluster: its faces, springs and the rendered hardware.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let sprites = Sprites::load(setup);
        let faces = Faces::load(setup);
        let t = setup.tokens;
        let look = Look::new(
            t,
            &Palette::new(t, [t.roles.ink; 4], PaletteSource::Family),
            FaceLight::Real,
        );
        Self {
            own: faces,
            faces,
            role_display: setup.fonts.role(FontRole::Display),
            sprites,
            look,
            light: VirtualLight::new(t),
            logo: Logo::default(),
            sig: Signals::default(),
            fresh: true,
            racing: false,
            revs: Revs::new(t),
            speed: TabularSpeed::new(),
            speeds: SpeedScale::new(t),
            odometer: Odometer::default(),
            fuel: Fuel::default(),
            inset: Inset::default(),
            drivetrain: 1,
            lamps: Telltales::default(),
            pager: Pager::new(t),
            ball: GBall::new(t),
            tail: Tail::default(),
            g_figure: Hysteresis::new(0.0, G_HOLD),
            g_shown: 0,
            slip: SlipMeter::default(),
            power: PowerMeter::default(),
            bias: LockBias::default(),
            trail: Trail::default(),
            laps: LapTable::default(),
        }
    }
}

impl Cluster for Gt7ModularTripod {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = fh6_kit::math::finite_or(input.dt, 0.0).clamp(0.0, 0.25);
        let t = input.telemetry;
        let sig = input.signals;
        let fresh = self.fresh || dt >= RESUME_DT || sig.race_on != self.racing;
        self.fresh = false;
        self.racing = sig.race_on;
        self.sig = *sig;
        let face = face_light::chosen(input.config, ClusterTheme::Gt7ModularTripod);
        self.look = Look::new(input.tokens, input.palette, face);
        let display = input.fonts.display;
        self.faces = if display == self.role_display {
            self.own
        } else {
            self.own.with_display(display)
        };
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        self.revs.update(sig, input.limiter_style, dt, fresh);
        self.speed.update(sig.speed);
        self.speeds.update(t, sig, dt, fresh);
        self.odometer.update(sig.speed_ms, dt);
        self.fuel.update(t.fuel);
        self.inset.update(t, sig, dt, fresh);
        self.drivetrain = t.drivetrain_type;
        self.lamps.update(t, sig, self.fuel.level(), dt, fresh);
        self.light.update(sig.g_lat, dt);

        self.ball.update(sig, if fresh { 1.0 } else { dt });
        self.tail.update(self.ball.ball(), dt, fresh);
        let total = self.ball.total_centi_g() as f32;
        if fresh {
            self.g_figure = Hysteresis::new(total, G_HOLD);
        }
        self.g_shown = self.g_figure.update(total);
        self.slip.update(t, dt, fresh);
        self.power.update(t, sig, dt, fresh);
        self.bias.update(t, sig.brake, dt);
        self.trail.update(t, sig.brake, dt, fresh);
        self.laps.update(t);
        self.pager.update(
            Page::from_config(input.config),
            self.laps.racing,
            sig.brake,
            self.lamps.locked(),
            sig.limiter_held,
            dt,
            fresh,
        );
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let g = Geom::of(layout.view);
        let look = &self.look;
        let compact = compact::asked(layout);
        let frame = if compact { compact::FRAME } else { g.frame };
        let (scale, shift) = geom::fit(frame, layout.envelope);
        let w = self.light();
        p.scoped(|p| {
            p.translate(shift);
            p.scale(scale);
            if compact {
                self.draw_compact(p, look, &w);
                return;
            }
            if g.hood {
                hardware::pools(p, g, look);
            }
            self.sprites.plate(p, g, look, &w);
            self.draw_speedometer(p, g, look);
            self.draw_tachometer(p, g, look);
            self.draw_lamps(p, g, look);
            self.draw_display(p, g, look);
            self.draw_pod(p, g, look);
            self.draw_strip(p, &g.pod.strip, look);
            self.draw_readout(p, g, look, &w);
        });
    }

    fn animating(&self) -> bool {
        self.revs.animating()
            || self.speeds.animating()
            || self.inset.animating()
            || self.lamps.animating()
            || self.pager.animating()
            || self.ball.animating()
            || self.on_page()
    }
}

impl Gt7ModularTripod {
    /// True while the page that is up still moves on its own.
    fn on_page(&self) -> bool {
        match self.pager.page() {
            Page::Trail | Page::Lap => false,
            Page::Gg => self.tail.animating(self.ball.ball()),
            Page::Slip => self.slip.animating(),
            Page::Power => self.power.animating(),
            Page::Brake => self.bias.animating(),
        }
    }
}

/// The digit cells a readout of `value` needs (1 to 4).
fn cells(value: i64) -> u8 {
    match value {
        1000.. => 4,
        100.. => 3,
        10.. => 2,
        _ => 1,
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(Gt7ModularTripod::new(setup))
}
