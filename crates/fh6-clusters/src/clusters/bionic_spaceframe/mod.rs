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
//! 3. The tyres: temperature, and light in the socket's groove: two arcs beside the figure for a hot
//!    tyre and for one near the grip limit, a closed ring past it. The right module's three tiles:
//!    lap, last and best in an event; power, boost and trip in free roam.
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
//! | Z1 | gear | double hexagon r 150 and 142 round (0, 0), cap 232 (R and N 212, two digits 168) |
//! | Z2 | speed | cap middle (−390, −4), cap 88; unit cap 16 at y 64 |
//! | Z3 | tiles | x 390, labels at y −76, −10 and 56, cap 15; values 28 under them, cap 27 |
//! | Z3 | tyres | sockets at (±240.8, ±99.7), figures cap 22; two arcs or a ring at r 33.2 |
//! | Z4 | lamps | 84 x 30 at x ±78 and ±285, y 201 |
//! | Z5 | plates | 160 x 46 at (±470, 196): the line cap 17, the logo in 144 x 36 |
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
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontChoice, FontId, FontRole, Fonts, FrameInput, Gear, Glow,
    Gradient, Layout, Logo, LogoZone, Painter, Palette, Rect, Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign,
    Vec2, View,
};

/// The hood view's scale, and the shift (px) that keeps the beam inside its envelope.
const HOOD_SCALE: f32 = 0.7;
const HOOD_DROP: f32 = 8.0;
/// A gap this long (s) means the dash was hidden: everything shows where it is now.
const RESUME_DT: f32 = 0.09;
/// The light counts as moving from here (radians a frame).
const LIGHT_STILL: f32 = 1e-4;
/// The labels' weight and letter spacing (em). Print may not be brighter than 0.20, so it reads at
/// a glance by its weight; the tokens' 0.16 em is for light labels and would thin it out again.
const LABEL_WEIGHT: u16 = 900;
const LABEL_TRACKING: f32 = 0.06;

/// Printed and structural inks, all under 0.20 linear luminance: they never change.
const PRINT: [u8; 3] = [118, 123, 131];
const HEX_RIM: [[u8; 3]; 2] = [[116, 121, 128], [74, 79, 87]];
const TILE_RULE: [u8; 3] = [42, 46, 53];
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

/// Cap height of the gear: R, N and a two-digit gear are set smaller, so that they stay clear of
/// the hexagon's slanted sides, and so is any gear in a wider face of the driver's own.
fn gear_cap(fonts: &Fonts, font: FontId, gear: Gear) -> f32 {
    let label = gear.label();
    let (cap, room) = match gear {
        _ if label.len() > 1 => g::GEAR_TWO,
        Gear::Forward(_) => g::GEAR_DIGIT,
        _ => g::GEAR_LETTER,
    };
    let width = fonts.measure(label, &TextStyle::new(font, cap)).width;
    cap * (room / width.max(1.0)).min(1.0)
}

/// Figures as this dash sets them: each digit in the middle of a cell as wide as the face's widest
/// one, so that they hold still as they change, and everything else at its own width. The kit's
/// tabular cell is 0.60 em, which leaves gaps in a condensed face.
#[derive(Debug, Clone, Copy)]
struct Figures {
    style: TextStyle,
    cell: f32,
}

impl Figures {
    fn new(fonts: &Fonts, font: FontId, cap: f32, ink: Color) -> Self {
        let style = TextStyle::new(font, cap)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle);
        let cell = "0123456789"
            .split_inclusive(|_| true)
            .map(|digit| fonts.measure(digit, &style).width)
            .fold(0.0, f32::max);
        Self { style, cell }
    }

    /// Set smaller if `text` would outgrow `room`: a face of the driver's own may be wider.
    fn within(mut self, fonts: &Fonts, text: &str, room: f32) -> Self {
        let scale = (room / self.width(fonts, text).max(1.0)).min(1.0);
        self.style.cap *= scale;
        self.cell *= scale;
        self
    }

    fn advance(&self, fonts: &Fonts, ch: &str) -> f32 {
        if ch.starts_with(|c: char| c.is_ascii_digit()) {
            self.cell
        } else {
            fonts.measure(ch, &self.style).width
        }
    }

    fn width(&self, fonts: &Fonts, text: &str) -> f32 {
        text.split_inclusive(|_| true).map(|ch| self.advance(fonts, ch)).sum()
    }

    /// Draws `text` centred on `at`, its cap middle.
    fn draw(&self, p: &mut Painter<'_>, at: Vec2, text: &str) {
        let mut x = at.x - 0.5 * self.width(p.fonts(), text);
        for ch in text.split_inclusive(|_| true) {
            let advance = self.advance(p.fonts(), ch);
            p.text(vec2(x + 0.5 * advance, at.y), ch, &self.style);
            x += advance;
        }
    }
}

/// The faces in use.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    /// The gear and the tyres' figures.
    gear: FontId,
    /// The speed and the tiles' values.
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
        let label = find("Saira SemiCondensed", LABEL_WEIGHT).or_else(|| find("Saira Semi Condensed", LABEL_WEIGHT));
        Self {
            gear: find("Saira Condensed", 800).unwrap_or(display),
            digits: find("Saira Condensed", 700).unwrap_or(display),
            label: label.unwrap_or(setup.fonts.role(FontRole::Text)),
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
        // A driver who picked a calmer limiter gets no moving light either.
        let calm = input.limiter_style.reduced_flash();
        let started = self.boot.update(sig.race_on, calm, dt);
        self.rev.update(sig, input.palette, input.t, dt, input.limiter_style);
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(sig.speed);

        let shift = self.shifts.update(sig.gear, dt);
        let cause = if started { Some(Flow::ToHub) } else { shift };
        self.glint
            .update(cause.filter(|_| !calm), self.rev.limiter(), dt, self.paths[0].length());

        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - before).abs() > LIGHT_STILL;
        self.sway.update(sig.g_lat, dt);

        self.tyres.update(packet, sig.unit, dt);
        self.lamps.update(packet, sig, self.rev.limiter(), dt);
        self.tiles.update(packet, sig);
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
    /// A printed label, centred on its cap middle.
    fn label(&self, cap: f32) -> TextStyle {
        TextStyle::new(self.faces.label, cap)
            .paint(c8(PRINT))
            .tracking(LABEL_TRACKING)
            .align(Align::Center, VAlign::CapMiddle)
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

    /// On the limiter: the hub ring's steady reflection, held through a bounce, and the one lens
    /// that strobes.
    fn draw_hub(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.rev.limiter() {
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

    /// The light in the sockets' grooves. Two arcs stand beside the figure, heavier near the grip
    /// limit than for heat, and past the limit they close: the shape tells them apart without the
    /// colour.
    fn draw_tyre_rings(&self, p: &mut Painter<'_>, pal: &Palette) {
        for (w, c) in g::TYRES.into_iter().enumerate() {
            let (color, width) = match self.tyres.ring(w) {
                Ring::Quiet => continue,
                Ring::Hot => (pal.primary.text_safe(), 2.0),
                Ring::Near => (pal.roles.ink, 3.0),
                Ring::Past => {
                    p.stroke(&Shape::circle(c, g::TYRE_R), pal.roles.warning, Stroke::new(3.0));
                    continue;
                }
            };
            for side in [0.0, 180.0] {
                let (start, sweep) = (deg(side - g::TYRE_ARC), deg(2.0 * g::TYRE_ARC));
                p.fill(&Shape::arc(c, g::TYRE_R, width, start, sweep, Cap::Round), color);
            }
        }
    }

    fn draw_lamps(&self, p: &mut Painter<'_>, pal: &Palette) {
        const NAMES: [&str; 4] = ["SPIN", "FUEL", "LIM", "LOCK"];
        let (style, model) = (self.label(g::LAMP_CAP), self.label(g::MODEL_CAP));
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
            p.text(c, name, &style.paint(c8(PRINT).lerp(pal.roles.oled_black, level)));
            if matches!(i, readouts::SPIN | readouts::LOCK) {
                p.text(c + vec2(0.0, g::MODEL_DY), "MODEL", &model);
            }
        }
    }

    fn draw_plates(&self, p: &mut Painter<'_>, pal: &Palette) {
        let zone = |p: &mut Painter<'_>, i: usize, logo: &Logo| {
            logo_zone(p, g::plate_logo(i), logo, self.faces.wide, LogoVariant::Full, pal);
        };
        match &self.plates.name {
            Some(name) => zone(p, 0, name),
            None => {
                let line = self.label(g::PLATE_CAP).tracking(0.0);
                p.text(g::PADS[0], self.plates.line.as_str(), &line);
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
        let cap = gear_cap(p.fonts(), self.faces.gear, self.gear.gear());
        self.gear.draw(p, g::GEAR, self.faces.gear, cap, pal);
    }

    /// The speed, centred by the digits it has: the module frames it on both sides. One size for
    /// every speed, the one three digits fit in.
    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let room = g::module_room(g::SPEED.y, g::SPEED_CAP);
        let figures =
            Figures::new(p.fonts(), self.faces.digits, g::SPEED_CAP, pal.roles.ink).within(p.fonts(), "888", room);
        let mut text = StackStr::<8>::new();
        // At most three digits: it always fits.
        let _ = write!(text, "{}", self.speed.value().clamp(0, 999));
        figures.draw(p, g::SPEED, text.as_str());
        p.text(g::UNIT, self.unit.label(), &self.label(g::UNIT_CAP));
    }

    fn draw_tiles(&self, p: &mut Painter<'_>, pal: &Palette) {
        let label = self.label(g::TILE_LABEL_CAP);
        let figures = Figures::new(p.fonts(), self.faces.digits, g::TILE_VALUE_CAP, pal.roles.ink);
        for (k, tile) in self.tiles.rows.iter().enumerate() {
            let at = vec2(g::TIL.x, g::TILE_Y + g::TILE_PITCH * k as f32);
            p.text(at, tile.label.as_str(), &label);
            let (at_value, value) = (at + vec2(0.0, g::TILE_VALUE_DY), tile.value.as_str());
            let room = g::module_room(at_value.y, g::TILE_VALUE_CAP);
            figures.within(p.fonts(), value, room).draw(p, at_value, value);
            if k > 0 {
                let mid = at + vec2(0.0, g::TILE_RULE_DY);
                let half = vec2(g::TILE_RULE_HALF, 0.0);
                p.fill(&Shape::line(mid - half, mid + half, 1.5), c8(TILE_RULE));
            }
        }
    }

    fn draw_tyre_figures(&self, p: &mut Painter<'_>, pal: &Palette) {
        let figures =
            Figures::new(p.fonts(), self.faces.gear, g::TYRE_CAP, pal.roles.ink).within(p.fonts(), "888", g::TYRE_ROOM);
        for (w, c) in g::TYRES.into_iter().enumerate() {
            if let Some(figure) = self.tyres.figure(w) {
                let mut text = StackStr::<8>::new();
                // At most three digits and a sign: it always fits.
                let _ = write!(text, "{figure}");
                figures.draw(p, c, text.as_str());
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
        p.fill(&arc, c8(PRINT));
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(BionicSpaceframe::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{RevsPhase, REVS_BOUNCE_PHASES};
    use fh6_kit::{Fonts, LimiterStyle, Tokens};

    const THEME: fh6_core::ClusterTheme = fh6_core::ClusterTheme::BionicSpaceframe;

    fn fonts() -> Fonts {
        let mut fonts = Fonts::new().expect("embedded font");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        fonts.load_dir(&dir).expect("assets/fonts");
        fonts
    }

    #[test]
    fn printed_and_structural_inks_stay_under_a_fifth_of_white() {
        for ink in [PRINT, HEX_RIM[0], HEX_RIM[1], TILE_RULE] {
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
    fn the_strobe_lens_follows_the_drivers_limiter_style() {
        let lens = |dash: &BionicSpaceframe, pal: &Palette| {
            let on = dash.rev.strobe(pal);
            vec![(on > 0.0).then(|| c8(STROBE_HOT).fade(on))]
        };
        crate::no_gpu::assert_follows_the_limiter_style(THEME, BionicSpaceframe::new, lens);
    }

    #[test]
    fn a_bounce_off_the_limiter_moves_nothing_but_the_lens() {
        // Revs that drop by 3, 5 and 8 % eight times a second, and by 5 % in the top gear (RL13).
        let lights = |dash: &BionicSpaceframe, pal: &Palette| {
            let on = dash.rev.strobe(pal);
            let lamp = |lit: bool| lit.then(|| pal.shift_lamp());
            vec![
                (on > 0.0).then(|| c8(STROBE_HOT).fade(on)),
                lamp((0..g::WINDOWS).all(|i| dash.rev.lit(i, pal))),
                lamp(dash.rev.lamp()),
                lamp(dash.rev.limiter()),
            ]
        };
        crate::no_gpu::assert_holds_through_a_bounce(THEME, BionicSpaceframe::new, lights);
        // In Strobe the hub ring and LIM, which are dark at the shift point, hold as well.
        let mut gaps = 0;
        crate::no_gpu::drive_bounce(THEME, BionicSpaceframe::new, LimiterStyle::Strobe, |i, dash, pal| {
            let bouncing = |p: &RevsPhase| p.name.contains("bounce") && (p.start..p.end).contains(&i);
            if REVS_BOUNCE_PHASES.iter().any(bouncing) {
                let steady = &lights(dash, pal)[1..];
                assert!(steady.iter().all(Option::is_some), "frame {i}: {steady:?}");
                gaps += u32::from(dash.rev.state() != RevState::Limiter);
            }
        });
        assert!(gaps > 20, "the bounce leaves the limiter state ({gaps} frames)");
    }

    #[test]
    fn the_one_strobing_part_keeps_under_the_flash_limit() {
        // RL13: at most 42 px on its longest side, its light included.
        const { assert!(2.0 * g::STROBE_GLOW_R <= 42.0) };
    }

    /// A face with its glyphs made.
    fn face(fonts: &mut Fonts, family: &str, weight: u16) -> FontId {
        let id = fonts.find(family, weight, false).expect("a face in assets/fonts");
        fonts.ensure_preloaded(id);
        id
    }

    const GEARS: [Gear; 12] = [
        Gear::Reverse,
        Gear::Neutral,
        Gear::Forward(1),
        Gear::Forward(2),
        Gear::Forward(3),
        Gear::Forward(4),
        Gear::Forward(5),
        Gear::Forward(6),
        Gear::Forward(7),
        Gear::Forward(8),
        Gear::Forward(9),
        Gear::Forward(10),
    ];

    #[test]
    fn every_gear_stays_clear_of_its_hexagon() {
        let mut fonts = fonts();
        let (own, wide) = (
            face(&mut fonts, "Saira Condensed", 800),
            face(&mut fonts, "Michroma", 400),
        );
        let clear = 3.0_f32.sqrt() * g::HEX_INNER;
        for gear in GEARS {
            let label = gear.label();
            let width = |font: FontId, cap: f32| fonts.measure(label, &TextStyle::new(font, cap)).width;
            let (cap, room) = match gear {
                Gear::Forward(10) => g::GEAR_TWO,
                Gear::Forward(_) => g::GEAR_DIGIT,
                _ => g::GEAR_LETTER,
            };
            assert_eq!(
                gear_cap(&fonts, own, gear),
                cap,
                "{label}: our own face has its full size"
            );
            let theirs = gear_cap(&fonts, wide, gear);
            assert!(width(wide, theirs) <= room + 0.1, "{label} in a wide face");
            // R and N reach into the corners of their box, so the box itself must be clear: a
            // corner against the slanted side √3 x + y = √3 r.
            if !matches!(gear, Gear::Forward(_)) {
                let corner = 3.0_f32.sqrt() * 0.5 * width(own, cap) + 0.5 * cap;
                assert!(corner < clear, "{label}: {corner} of {clear}");
            }
        }
    }

    #[test]
    fn the_widest_figures_fit_their_places() {
        let mut fonts = fonts();
        let (digits, tyre, wide) = (
            face(&mut fonts, "Saira Condensed", 700),
            face(&mut fonts, "Saira Condensed", 800),
            face(&mut fonts, "Michroma", 400),
        );
        let row = |k: usize| g::TILE_Y + g::TILE_PITCH * k as f32 + g::TILE_VALUE_DY;
        let mut places = vec![
            (digits, "888", g::SPEED_CAP, g::module_room(g::SPEED.y, g::SPEED_CAP)),
            (tyre, "888", g::TYRE_CAP, g::TYRE_ROOM),
            (tyre, "-88", g::TYRE_CAP, g::TYRE_ROOM),
        ];
        // The tiles' last row is the narrowest: a best lap, the trip, or power or boost for a
        // lap that is not there yet.
        for text in [
            "88:88.8", "8888 hp", "8888 kW", "88.8 psi", "88.8 mi", "88.8 km", "8888 mi", "8888 km",
        ] {
            for k in 0..3 {
                let room = g::module_room(row(k), g::TILE_VALUE_CAP);
                places.push((digits, text, g::TILE_VALUE_CAP, room));
            }
        }
        for (own, text, cap, room) in places {
            let set = |font: FontId| Figures::new(&fonts, font, cap, Color::WHITE).within(&fonts, text, room);
            assert_eq!(
                set(own).style.cap,
                cap,
                "{text}: our own face has its full size in {room}"
            );
            let theirs = set(wide);
            assert!(theirs.width(&fonts, text) <= room + 0.1, "{text} in a wide face");
        }
        // A digit's cell is the widest digit's own width: figures hold still, and none overlap.
        let set = Figures::new(&fonts, digits, 100.0, Color::WHITE);
        assert_eq!(set.width(&fonts, "111"), set.width(&fonts, "888"));
        assert_eq!(set.width(&fonts, "8"), fonts.measure("8", &set.style).width);
        // Three digits keep their corners off the socket's wall, and its light stays in the groove.
        let half = 0.5 * Figures::new(&fonts, tyre, g::TYRE_CAP, Color::WHITE).width(&fonts, "888");
        assert!(half.hypot(0.5 * g::TYRE_CAP) < g::SOCKET_WELL_R - 4.0, "{half}");
        const { assert!(g::TYRE_R - 1.5 > g::SOCKET_WELL_R && g::TYRE_R + 1.5 < g::SOCKET_R) };
    }

    #[test]
    fn the_labels_fit_their_places() {
        let mut fonts = fonts();
        let label = face(&mut fonts, "Saira Semi Condensed", LABEL_WEIGHT);
        let width = |text: &str, cap: f32, tracking: f32| {
            fonts
                .measure(text, &TextStyle::new(label, cap).tracking(tracking))
                .width
        };
        let room = g::module_room(g::UNIT.y, g::UNIT_CAP);
        assert!(width("KM/H", g::UNIT_CAP, LABEL_TRACKING) < room);
        for k in 0..3 {
            let room = g::module_room(g::TILE_Y + g::TILE_PITCH * k as f32, g::TILE_LABEL_CAP);
            assert!(width("LAP 888", g::TILE_LABEL_CAP, LABEL_TRACKING) < room);
        }
        let plate = width("PI 888 \u{b7} AWD", g::PLATE_CAP, 0.0);
        assert!(plate < g::plate(0).width() - 16.0, "{plate}");
        for name in ["SPIN", "FUEL", "LIM", "LOCK"] {
            // The straight part of the lamp's stadium.
            let w = width(name, g::LAMP_CAP, LABEL_TRACKING);
            assert!(w < g::LAMP.x - g::LAMP.y, "{name}: {w}");
        }
        assert!(width("MODEL", g::MODEL_CAP, LABEL_TRACKING) < g::LAMP.x);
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
