//! T.50 Floodlit (`ClusterTheme::T50Floodlit`), catalog row 63: Hypercar category, Classic Analog
//! family, cockpit only, target `inspired` by the Gordon Murray T.50's central rev counter and the
//! two screens beside it. Drawn from board v5 (R0 PASS, 2026-12-22;
//! `D:\FH6\dashes\t50_floodlit\boards\v5\gen5.mjs`).
//!
//! The dial makes no light of its own. Six lamps hidden under the lip flood its turned black
//! face, as on the car. They are the shift light: blue while driving, they turn amber one after
//! another from the top down over the last tenth before the shift point, while a ring closes round
//! the gear. At the shift point all six jump to a bright gold in one frame. On the limiter the wall
//! under the lip is red and steady, and one lamp window at 12 o'clock flashes white. Nothing else
//! flashes.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`motion`] | the rev stages, the lamps' levels, the needle, figures that rest on a peak |
//! | [`scale`] | which figures the scale prints and where, for any car |
//! | [`screens`] | what the two screens show |
//! | [`dial`] | draws the scale, the red zone, the gear and its ring, the lamp window |
//! | [`panels`] | draws the screens |
//! | [`hardware`] | draws the pod, the light in it, the needle and the gear cap |
//! | [`plates`] | the rendered parts of all that |
//!
//! Zones, in local 4K px from the dial's centre, which stands 50 px above the cockpit anchor
//! (1920, 1835):
//!
//! | Rank | Element | Place |
//! |---|---|---|
//! | 1 | gear | on the cap, r 80: cap height 106, gear 10 a little smaller |
//! | 1 | shift light | the wall, r 207 to 230, and the ring round the cap, r 85 |
//! | 1 | limiter light | the window at 12 o'clock, r 242 to 251, 36 px wide |
//! | 2 | speed | left screen, centre (-332, 50), cap height 42 |
//! | 3 | needle, scale | tip at r 179; rail r 196 to 205; figures inside r 182; 0 at 137 degrees clockwise from 12, then 271 degrees |
//! | 4 | tyres, fuel, heat, brake | left screen, x -616 to -300 |
//! | 4 | G, power, throttle | right screen, x 294 to 616 |
//! | 5 | logo zone | right screen, x 442 to 606, y -20 to 20 |
//!
//! The compact layout, for cars whose dials are hidden by a small case, is a face of its own: the
//! same pod round the anchor with larger figures, the speed on its left and the power on its
//! right.
mod dial;
mod hardware;
mod motion;
mod panels;
mod plates;
mod scale;
mod screens;

use crate::common::face_light;
use crate::common::hero_gear::HeroGear;
use crate::common::VirtualLight;
use dial::{Dial, Lamps};
use fh6_core::theme::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::images::OWN_COLOUR_MOST;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    Cluster, Color, FontId, FontRole, FrameInput, Layout, Logo, Painter, Palette, PaletteSource, Signals, Vec2,
};
use hardware::Hardware;
use motion::{Flood, Needle, RevLatch, Stage};
use panels::Panels;
use scale::Scale;
use screens::Screens;

/// The dial's centre from the cockpit anchor, in the full layout.
const CENTRE: Vec2 = Vec2::new(0.0, -50.0);
/// The tokens' family key of this dash's own colours.
const PALETTE_KEY: &str = "t50Floodlit";
/// A longer gap between frames than this (s) means that the dash was hidden: everything goes to
/// its value at once.
const RESUME_DT: f32 = 0.09;
/// The gear takes this much of the lamps' gold at the shift point, as on the board.
const GEAR_TINT: f32 = 0.30;

/// T.50 Floodlit.
#[derive(Debug, Clone)]
pub struct T50Floodlit {
    /// The gear's own face: the full layout's and the compact layout's.
    gear_faces: [FontId; 2],
    /// The face the driver chose for every numeral, if any.
    picked: Option<FontId>,
    /// The pack's display face, so that a choice of the driver can be told from it.
    pack_display: FontId,
    logo_face: FontId,
    own_palette: Palette,
    palette: Palette,
    lamps: Lamps,
    /// The full layout's and the compact layout's.
    dials: [Dial; 2],
    /// See [`Self::dials`].
    scales: [Scale; 2],
    panels: Panels,
    hardware: Hardware,
    /// Where the light on the housing comes from: lateral G swings it.
    light: VirtualLight,
    light_moves: bool,
    sig: Signals,
    latch: RevLatch,
    stage: Stage,
    flood: Flood,
    needle: Needle,
    gear: HeroGear,
    screens: Screens,
    logo: Logo,
    /// The most light a logo in its own colour has: TJX's pearl goes down with the Face light.
    logo_light: f32,
    /// The pod's shell, the hoods and the glass: the driver can turn them off.
    housing: bool,
    /// The compact layout is up.
    compact: bool,
    fresh: bool,
}

/// The live limiter (rpm), or the most the engine turns when the game sends no limiter.
fn limiter(sig: &Signals) -> f32 {
    if sig.limiter_rpm > 1.0 {
        sig.limiter_rpm
    } else {
        sig.max_rpm
    }
}

/// The red zone: from the live shift point to the live limiter, printed in every gear.
fn red_zone(sig: &Signals) -> Option<[f32; 2]> {
    let limiter = limiter(sig);
    (sig.shift_rpm > 1.0 && limiter > sig.shift_rpm).then_some([sig.shift_rpm, limiter])
}

impl T50Floodlit {
    /// Builds the cluster.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let hardware = Hardware::new(setup);
        let role = |role| setup.fonts.role(role);
        let find = |family: &str, weight: u16, or: FontRole| {
            setup.fonts.find(family, weight, false).unwrap_or_else(|| role(or))
        };
        // At its normal width it stands on the full cap; the compact cap has room for a narrow one only.
        let gear_faces =
            [("Saira", 700), ("Saira Condensed", 800)].map(|(family, weight)| find(family, weight, FontRole::Display));
        let print = find("Michroma", 400, FontRole::Wide);
        let own_palette = Palette::family(setup.tokens, PALETTE_KEY);
        Self {
            gear_faces,
            picked: None,
            pack_display: role(FontRole::Display),
            logo_face: role(FontRole::Wide),
            own_palette,
            palette: own_palette,
            lamps: Lamps::OWN,
            dials: [false, true].map(|compact| Dial::new(print, compact)),
            scales: [false, true].map(|compact| Scale::new(0.0, compact)),
            panels: Panels::new([600, 800].map(|weight| find("Jost", weight, FontRole::Text))),
            hardware,
            light: VirtualLight::new(setup.tokens),
            light_moves: false,
            sig: Signals::default(),
            latch: RevLatch::default(),
            stage: Stage::Rest,
            flood: Flood::default(),
            needle: Needle::new(setup.tokens),
            gear: HeroGear::new(setup.tokens),
            screens: Screens::new(),
            logo: Logo::default(),
            logo_light: OWN_COLOUR_MOST,
            housing: true,
            compact: false,
            fresh: true,
        }
    }

    /// The colours the driver chose, or the dash's own: a car's brand colours never replace the
    /// lamps, or a red brand would look like the limiter.
    fn take_colours(&mut self, input: &FrameInput<'_>) {
        self.palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        self.lamps = Lamps::of(&self.palette);
        let light = face_light::chosen(input.config, ClusterTheme::T50Floodlit);
        for dial in &mut self.dials {
            dial.set_light(light);
        }
        self.logo_light = face_light::print(light, OWN_COLOUR_MOST);
    }

    /// The driver's display face replaces every numeral: the gear, the live figures and the
    /// scale. The printed words keep the car's lettering.
    fn take_faces(&mut self, display: FontId) {
        let picked = (display != self.pack_display).then_some(display);
        self.picked = picked;
        self.panels.set_face(picked);
        for dial in &mut self.dials {
            dial.set_face(picked);
        }
    }

    fn take_logo(&mut self, logo: &Logo) {
        let same = self.logo.zone == logo.zone
            && self.logo.image == logo.image
            && self.logo.loading == logo.loading
            && self.logo.brand_name == logo.brand_name
            && self.logo.custom_name == logo.custom_name;
        if !same {
            self.logo.clone_from(logo);
        }
    }

    fn draw_logo(&self, p: &mut Painter<'_>) {
        // It never moves, so it keeps under the house level for still light.
        let ink = Color::rgb_u32(0x72_7B85);
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            own_light: self.logo_light,
            ..LogoStyle::new(self.logo_face)
        };
        let zone = if self.compact {
            panels::LOGO_COMPACT
        } else {
            panels::LOGO
        };
        logo::draw(p, zone, &self.logo, &style);
    }
}

impl Cluster for T50Floodlit {
    fn update(&mut self, input: &FrameInput<'_>) {
        let (sig, dt) = (*input.signals, input.dt.max(0.0));
        let snap = self.fresh || sig.race_on != self.sig.race_on || dt >= RESUME_DT;
        self.fresh = false;
        self.sig = sig;
        self.take_colours(input);
        self.take_logo(input.logo);
        self.take_faces(input.fonts.display);
        self.logo_face = input.fonts.wide;
        self.housing = crate::housing::shown(input.config, ClusterTheme::T50Floodlit);

        for scale in &mut self.scales {
            scale.fit(limiter(&sig));
        }
        self.stage = self.latch.update(&sig, input.tokens.rev_stages.hysteresis_rpm);
        self.flood.update(self.stage, &sig, dt, input.limiter_style, snap);
        self.needle.update(&sig, dt, snap);
        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moves = (self.light.angle() - before).abs() > 1e-5;
        // A new gear stands whole and in its place on its first frame: the light round it answers the
        // change, the figure is only read.
        self.gear.snap(sig.gear);
        self.screens.update(&sig, input.telemetry, dt, snap);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let compact = self.compact;
        let size = usize::from(compact);
        let (dial, scale) = (&self.dials[size], &self.scales[size]);
        let (flood, lamps, hardware) = (&self.flood, &self.lamps, &self.hardware);
        p.scoped(|p| {
            if !compact {
                p.translate(CENTRE);
            }
            let light = self.light.angle().to_degrees();
            if self.housing {
                hardware.housing(p, light, compact);
            }
            hardware.face(p, flood, lamps);
            dial.print(p, scale, red_zone(&self.sig), flood);
            hardware.grain(p);
            hardware.blocks(p, scale.blocks(), flood, lamps);
            let cold = self.screens.tyres.lens();
            match hardware.plates() {
                Some(plates) if !compact => plates.tyre_lamp(p, cold),
                _ => dial.tyre_lamp(p, cold),
            }
            let angle = scale.angle(self.needle.rpm());
            hardware.needle(p, angle, dial.cap(), compact, flood, lamps);
            hardware.cap(p, light, dial.cap(), compact, flood, lamps);
            dial.ring(p, flood, lamps);
            let ink = self.gear.color(&self.palette);
            let ink = if self.stage == Stage::Shift {
                let [r, g, b] = lamps.gold;
                ink.lerp(Color::linear(r, g, b, 1.0), GEAR_TINT)
            } else {
                ink
            };
            let (face, own) = self.picked.map_or((self.gear_faces[size], true), |face| (face, false));
            dial.gear(p, &self.gear, face, own, ink);
            match hardware.plates() {
                // The window itself is part of the housing's picture.
                Some(plates) if self.housing => plates.window(p, flood.beacon),
                _ => dial.window(p, flood.beacon),
            }
            if compact {
                self.panels.compact(p, &self.screens, &self.sig);
            } else {
                self.panels.left(p, &self.screens, &self.sig, &self.palette);
                self.panels.right(p, &self.screens, &self.sig);
            }
            self.draw_logo(p);
        });
    }

    fn animating(&self) -> bool {
        self.light_moves || self.flood.animating() || self.needle.animating() || self.screens.animating()
    }
}

/// The registry's constructor.
#[must_use]
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(T50Floodlit::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Rect;

    fn sig(shift: f32, limiter: f32, max: f32) -> Signals {
        Signals {
            shift_rpm: shift,
            limiter_rpm: limiter,
            max_rpm: max,
            ..Signals::default()
        }
    }

    #[test]
    fn the_red_zone_runs_from_the_live_shift_point_to_the_live_limiter() {
        // RL15 at the spec's limiters; RL17: the print stays in top gear too.
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 21_500.0,
        ] {
            let shift = limiter * 0.92;
            let mut s = sig(shift, limiter, limiter);
            for top_gear in [false, true] {
                s.no_shift_cue = top_gear;
                assert_eq!(red_zone(&s), Some([shift, limiter]));
            }
            for compact in [false, true] {
                let scale = Scale::new(limiter, compact);
                let [from, to] = [shift, limiter].map(|rpm| scale.angle(rpm));
                assert!(
                    from < to && to <= scale::START + scale::SWEEP,
                    "{limiter}: {from} to {to}"
                );
            }
        }
    }

    #[test]
    fn a_car_without_those_numbers_has_no_red_zone() {
        assert_eq!(red_zone(&sig(0.0, 8_000.0, 8_000.0)), None);
        assert_eq!(red_zone(&sig(8_000.0, 0.0, 0.0)), None);
        assert_eq!(red_zone(&Signals::default()), None);
        // No limiter in the packet: the most the engine turns stands in.
        assert_eq!(red_zone(&sig(8_000.0, 0.0, 8_700.0)), Some([8_000.0, 8_700.0]));
    }

    #[test]
    fn both_layouts_keep_inside_their_boxes() {
        // The envelope with the 24 px a side the goldens show, and the compact box.
        let full = Rect::from_xywh(-744.0, -344.0, 1488.0, 608.0);
        let compact = Rect::from_xywh(-600.0, -270.0, 1200.0, 540.0);
        let pod = |at: Vec2| Rect::from_center_size(at, Vec2::splat(2.0 * 264.0));
        for (outer, inner) in [
            (full, pod(CENTRE)),
            (
                full,
                Rect {
                    min: panels::LOGO.min + CENTRE,
                    max: panels::LOGO.max + CENTRE,
                },
            ),
            (compact, pod(Vec2::ZERO)),
            (compact, panels::LOGO_COMPACT),
        ] {
            assert!(outer.contains(inner.min) && outer.contains(inner.max), "{inner:?}");
        }
    }
}
