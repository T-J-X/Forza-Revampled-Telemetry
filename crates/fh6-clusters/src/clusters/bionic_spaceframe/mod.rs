//! Bionic Spaceframe (`ClusterTheme::BionicSpaceframe`), catalog row 39: Hypercar category, Race
//! Dash family, cockpit, target `inspired` (the Czinger 21C's 3D-printed node chassis).
//!
//! The whole dash is one printed casting (board v3, R0 PASS 2026-12-16): Michell torque-wheel
//! members on two families of log spirals run into webbed nodes, under a Warren-truss beam and
//! round a hub ring. Two hexagon modules hold the speed and the tiles, four turned sockets the
//! tyres, two column pads the printed plates. [`geom`] has the layout and its maths, [`hardware`]
//! the render, [`motion`] what moves and [`readouts`] the figures; this file draws them.
//!
//! The revs live in the casting (the rev-limiter law): the beam's ten smoked window lenses are the
//! only rev scale. They light outside-in in `primary`; at the shift point all ten and the gear's
//! double hexagon take the steady shift lamp; on the limiter they hold it, the hub ring reflects
//! it, LIM lights, and one part strobes: a turned lens in the hub's top boss, 32 px across, white
//! hot against dark. The strobe stands beside the gear, so the gear itself never pulses (RL20).
//!
//! Glance ranks:
//! 1. The gear in its double hexagon, and the beam windows.
//! 2. The speed in the left module, its unit under it.
//! 3. The tyres: temperature, and a ring for a hot tyre, near the grip limit and past it. The right
//!    module's three tiles: lap, last and best in an event; power, boost and trip in free roam.
//! 4. The lamps: SPIN and LOCK (worked out from the slip, so labelled MODEL), FUEL, LIM.
//! 5. The plates: the performance index and the driven wheels on the left, the car's logo or the
//!    driver's name on the right.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); envelope x −720..720,
//! y −320..240):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z1 | beam windows | ten trapezoids, 112 px and 52 px wide, 38 px tall, centres x −468 + 104 i, y −282 |
//! | Z1 | strobe lens | r 12 (light r 16) at (0, −176) |
//! | Z1 | gear | double hexagon r 150 and 142 round (0, 0), cap 232 (a two-digit gear 168) |
//! | Z2 | speed | cap middle (−390, −16), cap 104; unit cap 15 at y 67.5 |
//! | Z3 | tiles | x 390, labels at y −68.5, −2.5 and 63.5, cap 13; values 27 under them, cap 27 |
//! | Z3 | tyres | ring r 27 at (±240.8, ±99.7), figures cap 19 |
//! | Z4 | lamps | 84 x 30 at x ±78 and ±285, y 205 |
//! | Z5 | plates | 140 x 36 at (±470, 196) |
//! | Z5 | casting | the whole envelope |
//!
//! Hood: the cockpit layout at [`HOOD_SCALE`] in the hood envelope (a cockpit dash).
mod geom;
mod hardware;
mod motion;
mod readouts;

use self::geom as g;
use self::hardware::Casting;
use self::motion::{Boot, Flow, Glint, Rev, RevState, ShiftWatch, Sway};
use self::readouts::{plate_line, Lamps, Ring, Tiles, Tyres};
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use core::fmt::Write as _;
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontChoice, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    Layout, Logo, LogoZone, Painter, Palette, Rect, Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign, Vec2, View,
};

/// The hood view's scale, and the shift (px) that keeps the beam inside its envelope.
const HOOD_SCALE: f32 = 0.7;
const HOOD_DROP: f32 = 8.0;
/// A gap this long (s) means the dash was hidden: everything shows where it is now.
const RESUME_DT: f32 = 0.09;
/// The light counts as moving from here (radians a frame).
const LIGHT_STILL: f32 = 1e-4;

/// Printed and structural inks, all under 0.20 linear luminance: they never change.
const HEX_RIM: [[u8; 3]; 2] = [[116, 121, 128], [74, 79, 87]];
const END_ARC: [u8; 3] = [118, 123, 131];
const PLATE_INK: [u8; 3] = [118, 123, 131];
const TILE_RULE: [u8; 3] = [42, 46, 53];
const LAMP_OFF_INK: [u8; 3] = [110, 115, 122];
const MODEL_INK: [u8; 3] = [118, 123, 131];
/// The strobe lens lit: white hot, no saturated red (R0).
const STROBE_HOT: [u8; 3] = [255, 232, 236];
const STROBE_CORE: [u8; 3] = [255, 246, 247];

/// How a smoked window is lit from behind: the light through the glass at its middle and at its
/// upper and lower edges, the hot core over it (share and radius), and the spill on the milled
/// edge round it.
const LENS_BODY: [f32; 2] = [0.66, 0.46];
const LENS_CORE: f32 = 0.40;
const LENS_CORE_R: f32 = 58.0;
/// How far the core leans to white.
const LENS_CORE_WHITE: f32 = 0.25;
const LENS_SPILL: Glow = Glow {
    sigma: 5.0,
    intensity: 0.10,
    fill_inside: false,
};
/// The build-up stays at most this bright against the shift lamp, whatever the palette (RL11).
const BUILD_UP_MAX: f32 = 0.85;
/// The hub ring's reflection of the shift lamp on the limiter.
const HUB_REFLECTION: f32 = 0.16;
/// The glint on a member: its width and its share of white, for the body and for the crest.
/// Together they peak at 0.6 (the brief).
const GLINT: [(f32, f32); 2] = [(14.0, 0.25), (5.0, 0.467)];
/// The radius the glint's gradient spans: more than the tail's end ever reaches.
const GLINT_SPAN: f32 = 1200.0;

/// An opaque sRGB colour.
fn c8([r, g, b]: [u8; 3]) -> Color {
    Color::srgb8(r, g, b, 255)
}

/// The windows' colour while the revs build: the palette's primary, never as bright as the shift
/// lamp that follows it (RL11).
fn build_up(pal: &Palette) -> Color {
    let primary = pal.primary.text_safe();
    let most = BUILD_UP_MAX * pal.shift_lamp().luminance();
    primary.intensity((most / primary.luminance().max(1e-3)).min(1.0))
}

/// Cap height of the gear: a two-digit gear is set smaller, so that it stays clear of the
/// hexagon's slanted sides.
fn gear_cap(gear: Gear) -> f32 {
    if gear.label().len() > 1 {
        g::GEAR_CAP_WIDE
    } else {
        g::GEAR_CAP
    }
}

/// The faces in use.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    digits: FontId,
    label: FontId,
    wide: FontId,
    /// The display role that goes with them.
    display: FontId,
}

impl Faces {
    fn load(setup: &Setup<'_>) -> Self {
        let display = setup.fonts.role(FontRole::Display);
        let find = |family: &str, weight: u16| setup.fonts.find(family, weight, false);
        Self {
            gear: find("Saira Condensed", 800).unwrap_or(display),
            digits: find("Saira Condensed", 700).unwrap_or(display),
            label: find("Saira SemiCondensed", 600)
                .or_else(|| find("Saira Semi Condensed", 600))
                .unwrap_or(setup.fonts.role(FontRole::Text)),
            wide: setup.fonts.role(FontRole::Wide),
            display,
        }
    }

    /// With the user's choice: another display face takes over the gear and the figures.
    fn chosen(self, fonts: FontChoice) -> Self {
        let own = fonts.display == self.display;
        Self {
            gear: if own { self.gear } else { fonts.display },
            digits: if own { self.digits } else { fonts.display },
            wide: fonts.wide,
            ..self
        }
    }
}

/// What the two pads print.
#[derive(Debug, Clone, Default)]
struct Plates {
    /// The host's logo as last seen.
    seen: Logo,
    right: Logo,
    /// The driver's name, when the brand has the right pad and both are asked for.
    name: Option<Logo>,
    line: StackStr<24>,
    /// The performance index and the drivetrain on the line.
    car: Option<(i32, i32)>,
}

impl Plates {
    fn update(&mut self, logo: &Logo, index: i32, drivetrain: i32) {
        if self.car != Some((index, drivetrain)) {
            self.car = Some((index, drivetrain));
            self.line = plate_line(index, drivetrain);
        }
        if self.seen == *logo {
            return;
        }
        self.seen = logo.clone();
        let named = !logo.custom_name.trim().is_empty();
        let branded = logo.image.is_some() || logo.loading || !logo.brand_name.trim().is_empty();
        let both = logo.zone == LogoZone::Both && named && branded;
        self.name = both.then(|| logo.clone().with_zone(LogoZone::Name));
        self.right = logo.clone();
        if both {
            self.right.zone = LogoZone::Brand;
        }
    }
}

/// The Bionic Spaceframe cluster.
#[derive(Debug, Clone)]
pub struct BionicSpaceframe {
    own_faces: Faces,
    faces: Faces,
    label_tracking: f32,
    palette: Palette,
    view: View,
    unit: SpeedUnit,
    casting: Casting,
    envelope: Rect,
    windows: [g::WindowPts; g::WINDOWS],
    paths: [g::LoadPath; 2],
    /// `None` until the first frame.
    race_on: Option<bool>,
    light: VirtualLight,
    light_moving: bool,
    boot: Boot,
    sway: Sway,
    rev: Rev,
    shifts: ShiftWatch,
    glint: Glint,
    gear: HeroGear,
    speed: TabularSpeed,
    tyres: Tyres,
    lamps: Lamps,
    tiles: Tiles,
    plates: Plates,
}

impl BionicSpaceframe {
    /// Builds the cluster: its faces and, when the files are there, the rendered casting.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let tokens = setup.tokens;
        let faces = Faces::load(setup);
        Self {
            own_faces: faces,
            faces,
            label_tracking: tokens.type_scale.label_tracking,
            palette: Palette::family(tokens, "raceDash"),
            view: View::Cockpit,
            unit: SpeedUnit::Mph,
            casting: Casting::load(setup),
            envelope: tokens.layout.cockpit_envelope,
            windows: core::array::from_fn(g::window_outline),
            paths: g::LoadPath::both(),
            race_on: None,
            light: VirtualLight::new(tokens),
            light_moving: false,
            boot: Boot::default(),
            sway: Sway::new(),
            rev: Rev::new(),
            shifts: ShiftWatch::default(),
            glint: Glint::default(),
            gear: HeroGear::new(tokens),
            speed: TabularSpeed::new(),
            tyres: Tyres::new(),
            lamps: Lamps::default(),
            tiles: Tiles::new(),
            plates: Plates::default(),
        }
    }

    /// Puts every mover where `gear` and `g_lat` have it now, at rest.
    fn snap(&mut self, gear: Gear, g_lat: f32) {
        self.rev = Rev::new();
        self.shifts = ShiftWatch::default();
        self.glint = Glint::default();
        self.gear.snap(gear);
        self.sway.snap(g_lat);
        // The light has no snap of its own: a second is several times its spring.
        for _ in 0..4 {
            self.light.update(g_lat, 0.25);
        }
        self.tyres = Tyres::new();
        self.lamps.rest();
    }
}

impl Cluster for BionicSpaceframe {
    fn update(&mut self, input: &FrameInput<'_>) {
        let (sig, packet) = (input.signals, input.telemetry);
        let dt = finite_or(input.dt, 0.0).max(0.0);
        self.palette = *input.palette;
        self.view = input.view;
        self.unit = sig.unit;
        self.faces = self.own_faces.chosen(input.fonts);
        self.plates
            .update(input.logo, packet.car_performance_index, packet.drivetrain_type);

        if self.race_on != Some(sig.race_on) || dt >= RESUME_DT {
            self.snap(sig.gear, sig.g_lat);
        }
        self.race_on = Some(sig.race_on);
        let started = self.boot.update(sig.race_on, input.reduced_flash, dt);
        self.rev.update(sig, input.palette, input.t, dt, input.reduced_flash);
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(sig.speed);

        let shift = self.shifts.update(sig.gear, dt);
        let cause = if started { Some(Flow::ToHub) } else { shift };
        self.glint.update(
            cause.filter(|_| !input.reduced_flash),
            self.rev.state() == RevState::Limiter,
            dt,
            self.paths[0].length(),
        );

        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - before).abs() > LIGHT_STILL;
        self.sway.update(sig.g_lat, dt);

        self.tyres.update(packet, sig.unit, dt);
        self.lamps
            .update(packet, sig, self.rev.state() == RevState::Limiter, dt);
        self.tiles.update(packet, sig, dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = &self.palette;
        p.scoped(|p| {
            if self.view == View::Hood {
                p.translate(vec2(0.0, HOOD_DROP));
                p.scale(HOOD_SCALE);
            }
            // The casting and all that is fixed to it lean out of a corner as one; the figures
            // stand still.
            p.scoped(|p| {
                p.translate(vec2(self.sway.px(), 0.0));
                let light = self.light.angle() + self.boot.swing();
                self.casting.draw(p, self.envelope, light, &self.windows);
                self.draw_windows(p, pal);
                self.draw_hub(p, pal);
                self.draw_glint(p, pal);
                self.draw_tyre_rings(p, pal);
                self.draw_lamps(p, pal);
                self.draw_plates(p, pal);
                draw_beam_ends(p);
            });
            self.draw_gear(p, pal);
            self.draw_speed(p, pal);
            self.draw_tiles(p, pal);
            self.draw_tyre_figures(p, pal);
        });
    }

    fn animating(&self) -> bool {
        self.rev.animating()
            || self.gear.animating()
            || self.glint.running()
            || self.boot.running()
            || self.light_moving
            || self.sway.animating()
            || self.tyres.animating()
            || self.lamps.animating()
    }
}

impl BionicSpaceframe {
    /// A label in the dash's label face, letter-spaced and centred on its cap middle.
    fn label(&self, cap: f32, ink: Color) -> TextStyle {
        TextStyle::new(self.faces.label, cap)
            .paint(ink)
            .tracking(self.label_tracking * 1.6)
            .align(Align::Center, VAlign::CapMiddle)
    }

    /// Figures in tabular cells, centred on their cap middle.
    fn figures(&self, cap: f32, ink: Color) -> TextStyle {
        TextStyle::new(self.faces.digits, cap)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular()
    }

    /// The beam windows in the rev display's one state.
    fn draw_windows(&self, p: &mut Painter<'_>, pal: &Palette) {
        let color = match self.rev.state() {
            RevState::Rest => return,
            RevState::BuildUp => build_up(pal),
            RevState::Shift | RevState::Limiter => pal.shift_lamp(),
        };
        for (i, outline) in self.windows.iter().enumerate() {
            if self.rev.lit(i, pal) {
                light_window(p, outline, g::window_center(i), color);
            }
        }
    }

    /// On the limiter: the hub ring's steady reflection and the one lens that strobes.
    fn draw_hub(&self, p: &mut Painter<'_>, pal: &Palette) {
        if self.rev.state() != RevState::Limiter {
            return;
        }
        let lamp = pal.shift_lamp();
        let (inner, outer) = (g::HUB_R - 0.5 * g::HUB_W, g::HUB_R + 0.5 * g::HUB_W);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(
                &Shape::ring(g::GEAR, g::HUB_R, g::HUB_W),
                Gradient::radial(g::GEAR, outer)
                    .stop(inner / outer, lamp.with_alpha(0.0))
                    .stop((g::HUB_R - 5.0) / outer, lamp.with_alpha(HUB_REFLECTION))
                    .stop(1.0, lamp.with_alpha(0.0)),
            );
        });
        let on = self.rev.strobe(pal);
        if on > 0.0 {
            let hot = c8(STROBE_HOT);
            p.fill(
                &Shape::circle(g::STROBE, g::STROBE_GLOW_R),
                Gradient::radial(g::STROBE, g::STROBE_GLOW_R)
                    .stop(0.0, Color::WHITE.fade(on))
                    .stop(0.45, hot.fade(on))
                    .stop(1.0, hot.with_alpha(0.0)),
            );
            p.fill(&Shape::circle(g::STROBE, 0.75 * g::STROBE_R), c8(STROBE_CORE).fade(on));
        }
    }

    /// The glint on the two load paths. Along a path the distance from the hub only grows, so one
    /// radial gradient lights both of its members without a joint.
    fn draw_glint(&self, p: &mut Painter<'_>, pal: &Palette) {
        for path in &self.paths {
            let Some(trace) = self.glint.trace(path.length()) else {
                return;
            };
            for (width, share) in GLINT {
                let light = trace
                    .into_iter()
                    .fold(Gradient::radial(g::GEAR, GLINT_SPAN), |light, (s, on)| {
                        light.stop(path.radius_at(s) / GLINT_SPAN, pal.roles.ink.with_alpha(share * on))
                    });
                for points in path.members() {
                    let member = Shape::Polyline {
                        points,
                        width,
                        closed: false,
                    };
                    p.fill(&member, light);
                }
            }
        }
    }

    fn draw_tyre_rings(&self, p: &mut Painter<'_>, pal: &Palette) {
        for (w, c) in g::TYRES.into_iter().enumerate() {
            let (color, width) = match self.tyres.ring(w) {
                Ring::Quiet => continue,
                Ring::Hot => (pal.primary.text_safe(), 2.0),
                Ring::Near => (pal.roles.ink, 3.0),
                Ring::Past => (pal.roles.warning, 3.0),
            };
            p.stroke(&Shape::circle(c, g::TYRE_R), color, Stroke::new(width));
        }
    }

    fn draw_lamps(&self, p: &mut Painter<'_>, pal: &Palette) {
        const NAMES: [&str; 4] = ["SPIN", "FUEL", "LIM", "LOCK"];
        let model = self.label(g::MODEL_CAP, c8(MODEL_INK));
        for (i, (c, name)) in g::LAMPS.into_iter().zip(NAMES).enumerate() {
            let level = self.lamps.level(i);
            if level > 0.0 {
                let color = match i {
                    readouts::FUEL => pal.roles.warning,
                    readouts::LIM => pal.shift_lamp(),
                    _ => pal.primary.text_safe(),
                };
                let lens = Shape::round_rect(Rect::from_center_size(c, g::LAMP), 0.5 * g::LAMP.y);
                let light = Gradient::radial(c, 0.6 * g::LAMP.x)
                    .stop(0.0, color)
                    .stop(0.45, color)
                    .stop(1.0, color.intensity(0.6));
                p.scoped(|p| {
                    p.set_opacity(level);
                    p.fill(&lens, light);
                });
            }
            let ink = c8(LAMP_OFF_INK).lerp(pal.roles.oled_black, level);
            p.text(c, name, &self.label(g::LAMP_CAP, ink));
            if matches!(i, readouts::SPIN | readouts::LOCK) {
                p.text(c + vec2(0.0, g::MODEL_DY), "MODEL", &model);
            }
        }
    }

    fn draw_plates(&self, p: &mut Painter<'_>, pal: &Palette) {
        let zone = |p: &mut Painter<'_>, i: usize, logo: &Logo| {
            logo_zone(p, g::plate(i), logo, self.faces.wide, LogoVariant::Full, pal);
        };
        match &self.plates.name {
            Some(name) => zone(p, 0, name),
            None => {
                let ink = self.label(g::PLATE_CAP, c8(PLATE_INK));
                p.text(g::PADS[0], self.plates.line.as_str(), &ink);
            }
        }
        zone(p, 1, &self.plates.right);
    }

    /// The gear in its double hexagon, which takes the shift lamp with the windows.
    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let rims = if self.rev.lamp() {
            [(pal.shift_lamp(), 4.0), (pal.shift_lamp(), 1.5)]
        } else {
            [(c8(HEX_RIM[0]), 2.0), (c8(HEX_RIM[1]), 1.5)]
        };
        for (r, (color, width)) in [g::HEX_OUTER, g::HEX_INNER].into_iter().zip(rims) {
            let points = g::hexagon(g::GEAR, r);
            p.stroke(&Shape::Polygon { points: &points }, color, Stroke::new(width));
        }
        self.gear
            .draw(p, g::GEAR, self.faces.gear, gear_cap(self.gear.gear()), pal);
    }

    /// The speed, centred by the digits it has: the module frames it on both sides.
    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let value = self.speed.value().max(0);
        let cells = match value {
            0..=9 => 1,
            10..=99 => 2,
            _ => 3,
        };
        let style = self.figures(g::SPEED_CAP, pal.roles.ink);
        p.number(g::SPEED, value, cells, &style, None);
        let unit = self.label(g::UNIT_CAP, pal.roles.ink_label);
        p.text(g::UNIT, self.unit.label(), &unit);
    }

    fn draw_tiles(&self, p: &mut Painter<'_>, pal: &Palette) {
        let label = self.label(g::TILE_LABEL_CAP, pal.roles.ink_label);
        let figures = self.figures(g::TILE_VALUE_CAP, pal.roles.ink);
        for (k, tile) in self.tiles.rows.iter().enumerate() {
            let at = vec2(g::TIL.x, g::TILE_Y + g::TILE_PITCH * k as f32);
            p.text(at, tile.label.as_str(), &label);
            p.text(at + vec2(0.0, g::TILE_VALUE_DY), tile.value.as_str(), &figures);
            if k > 0 {
                let mid = at + vec2(0.0, g::TILE_RULE_DY);
                let half = vec2(g::TILE_RULE_HALF, 0.0);
                p.fill(&Shape::line(mid - half, mid + half, 1.5), c8(TILE_RULE));
            }
        }
    }

    fn draw_tyre_figures(&self, p: &mut Painter<'_>, pal: &Palette) {
        let style = self.figures(g::TYRE_CAP, pal.roles.ink);
        for (w, c) in g::TYRES.into_iter().enumerate() {
            if let Some(figure) = self.tyres.figure(w) {
                let mut text = StackStr::<8>::new();
                // At most three digits and a sign: it always fits.
                let _ = write!(text, "{figure}");
                p.text(c, text.as_str(), &style);
            }
        }
    }
}

/// Lights the smoked window `outline` round `c` from behind. The light adds to what the glass
/// reflects, so the lens keeps its shape, and falls off to its edges (RL3).
fn light_window(p: &mut Painter<'_>, outline: &g::WindowPts, c: Vec2, color: Color) {
    let lens = Shape::Polygon { points: outline };
    let half = vec2(0.0, g::WINDOW_HALF_H);
    let [middle, edge] = LENS_BODY.map(|k| color.intensity(k));
    let core = color.lerp(Color::WHITE, LENS_CORE_WHITE).intensity(LENS_CORE);
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        p.glow(&lens, color, LENS_SPILL);
        p.fill(
            &lens,
            Gradient::linear(c - half, c + half)
                .stop(0.0, edge)
                .stop(0.5, middle)
                .stop(1.0, edge),
        );
        p.fill(
            &lens,
            Gradient::radial(c, LENS_CORE_R)
                .stop(0.0, core)
                .stop(0.5, core.intensity(0.42))
                .stop(1.0, core.intensity(0.0)),
        );
    });
}

/// The arcs that close the beam at each end, the 21C display's lens ends.
fn draw_beam_ends(p: &mut Painter<'_>) {
    let [top, bottom] = g::END_Y;
    let r = 0.5 * (bottom - top);
    for (side, start) in [(-1.0, 90.0), (1.0, -90.0)] {
        let c = vec2(side * g::END_X, top + r);
        let arc = Shape::arc(c, r, 2.0, deg(start), deg(180.0), Cap::Round);
        p.fill(&arc, c8(END_ARC));
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(BionicSpaceframe::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{Fonts, Tokens};

    fn fonts() -> Fonts {
        let mut fonts = Fonts::new().expect("embedded font");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        fonts.load_dir(&dir).expect("assets/fonts");
        fonts
    }

    #[test]
    fn printed_and_structural_inks_stay_under_a_fifth_of_white() {
        for ink in [
            HEX_RIM[0],
            HEX_RIM[1],
            END_ARC,
            PLATE_INK,
            TILE_RULE,
            LAMP_OFF_INK,
            MODEL_INK,
        ] {
            assert!(c8(ink).luminance() < 0.20, "{ink:?}: {}", c8(ink).luminance());
        }
    }

    #[test]
    fn the_shift_lamp_outshines_the_build_up_on_every_family_palette() {
        let tokens = Tokens::default();
        for family in &tokens.family_defaults {
            let pal = Palette::family(&tokens, &family.family);
            let (up, lamp) = (build_up(&pal).luminance(), pal.shift_lamp().luminance());
            assert!(
                up <= BUILD_UP_MAX * lamp + 1e-3,
                "{}: {up} against {lamp}",
                family.family
            );
            assert!(up > 0.2, "{}: a lit window still reads ({up})", family.family);
        }
    }

    #[test]
    fn the_one_strobing_part_keeps_under_the_flash_limit() {
        // RL13: at most 42 px on its longest side, its light included.
        const { assert!(2.0 * g::STROBE_GLOW_R <= 42.0) };
    }

    #[test]
    fn every_gear_stays_clear_of_its_hexagon() {
        let mut fonts = fonts();
        let face = fonts.find("Saira Condensed", 800, false).expect("gear face");
        fonts.ensure_preloaded(face);
        let clear = 3.0_f32.sqrt() * g::HEX_INNER;
        for gear in [Gear::Reverse, Gear::Neutral]
            .into_iter()
            .chain((1..=10).map(Gear::Forward))
        {
            let cap = gear_cap(gear);
            let w = fonts.measure(gear.label(), &TextStyle::new(face, cap)).width;
            // The corner of the glyph's box against the slanted side √3 x + y = √3 r.
            let corner = 3.0_f32.sqrt() * 0.5 * w + 0.5 * cap;
            assert!(corner < clear, "{}: {corner} of {clear}", gear.label());
        }
    }

    #[test]
    fn the_widest_texts_fit_their_places() {
        let mut fonts = fonts();
        let label = fonts.find("Saira Semi Condensed", 600, false).expect("label face");
        let digits = fonts.find("Saira Condensed", 700, false).expect("digit face");
        fonts.ensure_preloaded(label);
        fonts.ensure_preloaded(digits);
        let tracking = Tokens::default().type_scale.label_tracking * 1.6;
        let label_w = |text: &str, cap: f32| {
            fonts
                .measure(text, &TextStyle::new(label, cap).tracking(tracking))
                .width
        };
        let digits_w = |text: &str, cap: f32| fonts.measure(text, &TextStyle::new(digits, cap).tabular()).width;
        // The hexagon modules are open to r 125: at y the opening reaches 125 − |y| / √3 each way.
        let open = |y: f32| 2.0 * (125.0 - y.abs() / 3.0_f32.sqrt());
        assert!(digits_w("888", g::SPEED_CAP) < open(g::SPEED.y.abs() + 0.5 * g::SPEED_CAP));
        assert!(label_w("KM/H", g::UNIT_CAP) < open(g::UNIT.y + 0.5 * g::UNIT_CAP));
        for k in 0..3 {
            let y = g::TILE_Y + g::TILE_PITCH * k as f32;
            for (text, at, cap, w) in [
                ("LAP 999", y, g::TILE_LABEL_CAP, label_w("LAP 999", g::TILE_LABEL_CAP)),
                (
                    "9999.9 mi",
                    y + g::TILE_VALUE_DY,
                    g::TILE_VALUE_CAP,
                    digits_w("9999.9 mi", g::TILE_VALUE_CAP),
                ),
            ] {
                let room = open(at.abs() + 0.5 * cap);
                assert!(w < room, "{text} in row {k}: {w} of {room}");
            }
        }
        // Inside the lit ring.
        assert!(digits_w("888", g::TYRE_CAP) < 2.0 * (g::TYRE_R - 4.0));
        assert!(label_w("PI 999 \u{b7} AWD", g::PLATE_CAP) < g::plate(0).width() - 8.0);
        for name in ["SPIN", "FUEL", "LIM", "LOCK"] {
            assert!(label_w(name, g::LAMP_CAP) < g::LAMP.x - g::LAMP.y, "{name}");
        }
    }

    #[test]
    fn both_prints_the_brand_on_the_right_and_the_name_on_the_left() {
        let host = |zone: LogoZone, brand: &str, name: &str| {
            Logo {
                brand_name: brand.into(),
                custom_name: name.into(),
                ..Logo::default()
            }
            .with_zone(zone)
        };
        let mut plates = Plates::default();
        plates.update(&host(LogoZone::Both, "Porsche", "TJX"), 900, 2);
        assert_eq!(plates.right.zone, LogoZone::Brand);
        assert_eq!(plates.right.brand_name, "Porsche");
        let name = plates.name.as_ref().expect("the name has the left pad");
        assert_eq!((name.zone, name.brand_name.as_str()), (LogoZone::Name, ""));
        assert_eq!(name.custom_name, "TJX");
        // One of the two is missing: the right pad has whatever there is, the left its line.
        for host in [
            host(LogoZone::Both, "", "TJX"),
            host(LogoZone::Both, "Porsche", " "),
            host(LogoZone::Brand, "Porsche", "TJX"),
            host(LogoZone::Name, "Porsche", "TJX"),
        ] {
            plates.update(&host, 900, 2);
            assert!(plates.name.is_none());
            assert_eq!(plates.right, host);
            assert_eq!(plates.line.as_str(), "PI 900 \u{b7} AWD");
        }
    }
}
