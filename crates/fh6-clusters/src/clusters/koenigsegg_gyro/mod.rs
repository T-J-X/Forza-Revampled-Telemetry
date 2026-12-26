//! Koenigsegg Gyro (`ClusterTheme::KoenigseggGyro`), catalog row 11: Hypercar, Classic Analog,
//! cockpit. The Jesko SmartCluster (`RESEARCH.md`; board v5 final, R0 PASS 2026-12-22): a polished
//! frame that turns with the wheel round a screen whose round core stays level, and the Jesko's
//! pendulum G-meter beside it. Everything behind the glass is drawn live (`screen.rs`), and the frame's
//! shadow and a window's light lie on it (`glass.rs`); the metal is
//! rendered in Blender (`hardware.rs`, assets in `assets/clusters/koenigsegg_gyro/`, recipe
//! `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`). Where a part stands is `geom.rs`; what moves
//! it, and how, is `motion.rs`.
//!
//! Zone table of the full layout (`geom::FULL`: local 4K px round the frame's pivot, which stands
//! 45 px above the cockpit anchor (1920, 1835); y down, angles clockwise from 12):
//!
//! | Zone | Element | Place | Rank |
//! |---|---|---|---|
//! | Gear | level numeral on the tile that closes the ring at 12 | cap 52, middle (0, −156.5) | 1 |
//! | Band | the revs in figures between the two shift arrows | 378 × 47.4 at (0, 0), cap 38.8 | 1 |
//! | Speed | figures and unit on the tile at the foot | cap 43, middle (0, +142) | 2 |
//! | Rev ring | nine cells a side, filling from the band up to the gear | radius 169 to 188 | 3 |
//! | POWER · BOOST | a row of ring cells and a finer one a side, filling from the foot up | 153° up to 96° | 4 |
//! | Trip | distance driven in this car, and since it last stood | cap 24, middles (±49, +97) | 4 |
//! | Corners | throttle, brake, lateral and longitudinal G: one lit cell of six, a pictogram, the scale's ends | radius 234 to 257 | 4 |
//! | G-meter | level housing and pendulum | left of the frame | 4 |
//! | Logo | the car's logo or the driver's name on its panel; a Koenigsegg's is the lettering alone | 206 px long or 37 tall, middle (0, +52) | 5 |
//! | Frame | turns 4° × tanh(steer / 40), and the glass's surround with it | round the glass, 640 × 384 | 5 |
//!
//! Where the host sets the dash into an opening too small for that ([`Layout::compact`]), it draws the
//! same frame in `geom::COMPACT` (1200 × 540): 1.37 times larger, no metal, and only what still reads at
//! that size.
//!
//! The outside frame is the driver's choice (the menu's housing row, on by default). Without it the
//! display stands in its own polished rim, at the same size and place and with the same print: the frame,
//! the airbag's ring and the G-meter on the frame's arm are gone (board v5g).
//!
//! Signature moments: the frame turns while the core holds level (the Jesko's gyroscope); at the
//! shift point both lime arrows stand solid and the chevrons under the gear light; on the limiter
//! only the arrows' heads strobe (10 Hz; lit since the shift, they start dark), the band's rim lights
//! and stands still, and the ring's lit cells calm down, so that the shift stays the brightest moment. The driver's
//! limiter style can turn the strobe into a 2 Hz breath or hold it.
//!
//! Colours: the dash's own tokens (`koenigseggGyro`) while the palette is factory or family; Custom
//! and Random override them, and `screen::Colors` holds each at the board's level. The print and
//! the metal are brighter than the house allows light that never moves (recreation terms, Lead ·
//! Design, 2026-12-22), so the dash follows the driver's Face light.
//!
//! Honesty: tyre temperature, fuel and oil are not in the verified telemetry, so the real screen's
//! coolant, oil and fuel corners carry throttle, brake and the two G axes, and the trip pair is
//! the shared trip computer's distance, which it counts from the verified speed.
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    Cluster, FontId, FontRole, FrameInput, Layout, Logo, LogoZone, Painter, Palette, PaletteSource, Signals, Tokens,
};

use crate::common::face_light::{self, FaceLight};
use crate::common::hero_gear::HeroGear;
use crate::common::VirtualLight;
use crate::housing;

mod geom;
mod glass;
mod hardware;
mod mirrored;
mod motion;
mod screen;

use hardware::Art;
use motion::{Motion, Raw};

/// The token family holding this dash's own colours (`data/design_tokens.json`).
const PALETTE_KEY: &str = "koenigseggGyro";
/// The light stands still when a frame turns it by less than this (radians).
const LIGHT_REST: f32 = 1e-4;

/// The faces, resolved once when the dash is built.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    /// The live figures: Russo One, or the driver's own display face.
    digits: FontId,
    /// The car's print: always Russo One, which its lettering is closest to.
    print: FontId,
    /// A name on the logo's panel.
    wide: FontId,
}

/// The Koenigsegg Gyro cluster.
#[derive(Debug, Clone)]
pub struct KoenigseggGyro {
    faces: Faces,
    own_digits: FontId,
    role_display: FontId,
    art: Art,
    own_palette: Palette,
    palette: Palette,
    face: FaceLight,
    sig: Signals,
    logo: Logo,
    /// The driven car is the maker's own, and its logo for a line that carries the driver's name alone.
    own_car: bool,
    name_only: Logo,
    motion: Motion,
    /// How far under the shift point its cue lets go (rpm; token `revStages`).
    hyst: f32,
    gear: HeroGear,
    light: VirtualLight,
    /// The light is still on its way to where the lateral G puts it.
    light_moves: bool,
    /// The driver shows the outside frame.
    framed: bool,
}

impl KoenigseggGyro {
    /// Builds the dash with its colours, faces and renders.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let art = Art::load(setup);
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let print = setup.fonts.find("Russo One", 400, false).unwrap_or(display);
        let own_palette = Palette::family(t, PALETTE_KEY);
        Self {
            faces: Faces {
                digits: print,
                print,
                wide: setup.fonts.role(FontRole::Wide),
            },
            own_digits: print,
            role_display: display,
            art,
            own_palette,
            palette: own_palette,
            face: FaceLight::default(),
            sig: Signals::default(),
            logo: Logo::default(),
            own_car: false,
            name_only: Logo::default(),
            motion: Motion::default(),
            hyst: t.rev_stages.hysteresis_rpm,
            gear: HeroGear::new(t),
            light: VirtualLight::new(t),
            light_moves: false,
            framed: true,
        }
    }

    /// Takes over the driven car's logo.
    fn show_logo(&mut self, logo: &Logo) {
        self.logo.clone_from(logo);
        self.own_car = logo.brand_name.trim().eq_ignore_ascii_case(geom::MAKER);
        self.name_only = self.logo.clone().with_zone(LogoZone::Name);
    }
}

impl Cluster for KoenigseggGyro {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite(input.dt).clamp(0.0, 0.25);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        self.face = face_light::chosen(input.config, ClusterTheme::KoenigseggGyro);
        self.framed = housing::shown(input.config, ClusterTheme::KoenigseggGyro);
        // The host's display face is the driver's own choice only when it is not the category's.
        let display = input.fonts.display;
        self.faces.digits = if display == self.role_display {
            self.own_digits
        } else {
            display
        };
        if self.logo != *input.logo {
            self.show_logo(input.logo);
        }
        let raw = Raw {
            steer: input.telemetry.steer,
            watts: input.telemetry.power_watts,
            psi: input.telemetry.boost_psi,
        };
        if self.motion.update(&sig, raw, input.limiter_style, self.hyst, input.dt) {
            self.gear.snap(sig.gear);
            self.light = settled_light(input.tokens, sig.g_lat);
        }
        self.gear.update(sig.gear, 0.0, dt);
        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moves = (self.light.angle() - before).abs() > LIGHT_REST;
    }

    /// The full layout: the car's screen in its frame, with the G-meter, or in its own rim alone. The
    /// compact one is the face of the screen, 1200 × 540 px round the anchor.
    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        if layout.compact {
            self.draw_screen(p, &geom::COMPACT);
            return;
        }
        let g = &geom::FULL;
        let (scale, pivot) = g.place(layout);
        p.scoped(|p| {
            p.translate(pivot);
            p.scale(scale);
            if self.framed {
                self.draw_hardware(p, g);
            } else {
                self.draw_rim(p, g);
            }
            self.draw_screen(p, g);
        });
    }

    fn animating(&self) -> bool {
        self.motion.moving() || self.gear.animating() || self.light_moves
    }
}

/// The light at rest on a lateral G. Its spring takes a quarter of a second a step at most, and two
/// seconds are thirteen of its periods.
fn settled_light(tokens: &Tokens, g_lat: f32) -> VirtualLight {
    let mut light = VirtualLight::new(tokens);
    for _ in 0..8 {
        light.update(g_lat, 0.25);
    }
    light
}

/// `v`, or 0 when it is not a number, counted as a repair for the dash gates' G5.
fn finite(v: f32) -> f32 {
    fh6_kit::math::finite_or(v, 0.0)
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(KoenigseggGyro::new(setup))
}

#[cfg(test)]
mod tests;
