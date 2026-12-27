//! Rack Focus (`ClusterTheme::RackFocus`), catalog row 38: a monolith of struck obsidian under
//! the barrel of a cine lens, which pulls focus.
//!
//! Three focal planes and no frame. Under load (g or the brake) the iris opens: the barrel's shift
//! lights, the gear and the speed stay razor sharp, and the rest goes soft and dims behind them,
//! as a Cooke S4/i 50 mm at T2 would show it. The iris ring turns to the stop the blur comes from.
//!
//! | Rank | What | Where | Under load |
//! |---|---|---|---|
//! | 1 | gear, shift lights, strobe jewel | plane 0: over the stone, and the barrel | sharp |
//! | 2 | speed | plane 0 | sharp |
//! | 3 | rev bar; lap or power, total g, pedals and tyre temperatures as figures | plane 1: the stone | 2.2 px soft, full light |
//! | 4 | G dish, pedal slots, unlit telltales, labels | plane 2: sunk in the stone | 8 px soft, 70% light; a lit telltale stays sharp |
//!
//! Derived, not sent by the game: SPIN and LOCK (from the wheels' slip), the gap to the best lap
//! (by distance), and each car's grip, which sets the g that opens the iris.
//!
//! [`rack`], [`barrel`], [`revs`] and [`tiles`] hold everything that moves and draw nothing;
//! [`geom`] is the layout, [`art`] the hardware, [`face`] what is printed and lit on it.
mod art;
mod barrel;
mod face;
mod geom;
mod rack;
mod revs;
mod tiles;

use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use art::Art;
use barrel::Rings;
use fh6_kit::cluster::{Logo, Setup};
use fh6_kit::{Cluster, FontId, FontRole, FrameInput, Gear, Layout, Painter, Palette, SpeedUnit, View};
use geom::Geom;
use rack::{Load, Rack, Settings};
use revs::Revs;
use tiles::Tiles;

/// The faces: the gear, the figures, the iris ring's engraving, the labels and the wordmark.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    figures: FontId,
    engraved: FontId,
    label: FontId,
    wide: FontId,
    /// The display face these stand for; a driver's own font replaces the numerals.
    display: FontId,
}

/// Rack Focus.
#[derive(Debug)]
pub struct RackFocus {
    art: Art,
    faces: Faces,
    own_faces: Faces,
    palette: Palette,
    logo: Logo,
    rack: Rack,
    rings: Rings,
    revs: Revs,
    tiles: Tiles,
    gear: HeroGear,
    /// The gear before this one: it goes out of focus as it leaves.
    left: Gear,
    speed: TabularSpeed,
    unit: SpeedUnit,
    light: VirtualLight,
    light_moves: bool,
    reduced: bool,
    race_on: bool,
    fresh: bool,
}

impl RackFocus {
    /// Builds the cluster and loads its pictures.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let label = setup.fonts.role(FontRole::Text);
        let saira = |weight| setup.fonts.find("Saira Condensed", weight, false).unwrap_or(display);
        let faces = Faces {
            gear: saira(800),
            figures: saira(600),
            engraved: saira(700),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(label),
            wide: setup.fonts.role(FontRole::Wide),
            display,
        };
        let rack = Rack::new();
        Self {
            art: Art::load(setup),
            faces,
            own_faces: faces,
            palette: Palette::family(t, "raceDash"),
            logo: Logo::default(),
            rings: Rings::new(rack.amount()),
            rack,
            revs: Revs::new(t),
            tiles: Tiles::new(t),
            gear: HeroGear::new(t),
            left: Gear::Neutral,
            speed: TabularSpeed::new(),
            unit: SpeedUnit::default(),
            light: VirtualLight::new(t),
            light_moves: false,
            reduced: false,
            race_on: false,
            fresh: true,
        }
    }
}

impl Cluster for RackFocus {
    fn update(&mut self, input: &FrameInput<'_>) {
        let (sig, dt) = (input.signals, input.dt.max(0.0));
        // A new build, a menu or a stalled stream: nothing below plays a change it did not see.
        let jump = self.fresh || sig.race_on != self.race_on || input.dt >= rack::STALL_S;
        self.fresh = false;
        self.race_on = sig.race_on;
        self.palette = *input.palette;
        self.reduced = input.reduced_flash;
        self.unit = sig.unit;
        if input.fonts.display != self.faces.display {
            self.faces = self.own_faces;
            if input.fonts.display != self.own_faces.display {
                self.faces.gear = input.fonts.display;
                self.faces.figures = input.fonts.display;
                self.faces.engraved = input.fonts.display;
                self.faces.display = input.fonts.display;
            }
        }
        self.faces.wide = input.fonts.wide;
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        let azimuth = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moves = (self.light.angle() - azimuth).abs() > 1e-5;

        self.rack.update(
            &Load {
                g: [sig.g_lat, sig.g_long],
                brake: sig.brake,
                speed_ms: sig.speed_ms,
                car: sig.car_ordinal,
                live: sig.race_on,
                hood: input.view == View::Hood,
                settings: Settings::read(input.config),
            },
            input.reduced_flash,
            dt,
        );
        self.rings.update(self.rack.amount(), jump, dt);
        self.revs.update(sig, input.palette, input.t, dt, input.limiter_style);
        self.tiles.update(input.telemetry, sig, dt);
        self.speed.update(sig.speed);
        if jump {
            self.gear.snap(sig.gear);
        } else {
            if sig.gear != self.gear.gear() {
                self.left = self.gear.gear();
            }
            self.gear
                .update_on_limiter_styled(sig.gear, sig.limiter_held, input.limiter_style, dt);
        }
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let g = Geom::of(layout);
        p.scoped(|p| {
            p.translate(fh6_kit::vec2(0.0, g.drop));
            self.paint(p, g);
        });
    }

    fn animating(&self) -> bool {
        self.rack.animating()
            || self.rings.animating()
            || self.revs.animating()
            || self.tiles.animating()
            || self.gear.animating()
            || self.gear.since_change() < face::LEAVES_S
            || self.light_moves
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(RackFocus::new(setup))
}
