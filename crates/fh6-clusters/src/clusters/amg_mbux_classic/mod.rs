//! AMG MBUX Classic (`ClusterTheme::AmgMbuxClassic`), catalog row 61. Supercar category,
//! Modern Digital 2027 family, cockpit.
//!
//! The Classic menu of the second-generation MBUX driver display on AMG cars, laid out after TJX's
//! own twin-gauge picture and built to board v3.5 (`D:\FH6\dashes\amg_mbux_classic\boards\v3_5\`).
//! It is a screen, so everything on it is light or print. Speed stands in the left dial and the gear
//! in the right one. A needle of red light runs over a fan of hairlines in each and leaves the lines
//! behind it glowing. The open bottom of a ring holds a gauge, fuel on the left and the hottest tyre
//! on the right. Between the dials are this car's trip (the menu until it first moves), P R N D and
//! the car's logo.
//!
//! The rev limiter is part of the rev counter's scale (rev-limiter law). The red zone runs from the
//! live shift point to the live limiter. It brightens in three steps, turns into one hot block at
//! the shift point, with a warm bar under the gear, and steps back on the limiter, where a single
//! white block just past it strobes. [`lights`] holds the levels.
//!
//! | File | Holds |
//! |---|---|
//! | `geom.rs` | the layout, and the scales of every car |
//! | `lights.rs` | the rev states and the level of each light |
//! | `hands.rs` | how the needles move |
//! | `page.rs` | the centre page and the trip's figures |
//! | `draw.rs` | the drawing |
//!
//! The rings, the faces and the page's picture are plates. They join when they have passed Lead ·
//! Design's look check; until then a dial has no ring.
//!
//! No housing and AMG red by default (the `amgMbux` palette, while the driver has chosen no other).
mod draw;
mod geom;
mod hands;
mod lights;
mod page;

use crate::common::{face_light, GearGlyph};
use crate::housing;
use draw::Inks;
use fh6_core::{ClusterTheme, FaceLight};
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::{
    Align, Cluster, Color, FontId, FontRole, FrameInput, Hysteresis, Layout, Logo, Painter, Palette, PaletteSource,
    Rect, Shape, Signals, Smoothed, SpeedUnit, Strobe, StrobeClock, TextStyle, VAlign, View,
};
use geom::{fuel_fraction, tyre_fraction, Scale, A0, K, SPEEDO, SWEEP, TACH};
use hands::{Hand, RevHand, Revs};
use lights::{Lamps, Stage};
use page::{Page, TripText};

/// The AMG MBUX dashes' own default palette (tokens `palettes.amgMbux`: AMG red).
const PALETTE_KEY: &str = "amgMbux";
/// After a gap this long between two frames (s; a pause, the OSD) everything starts in place.
const STALE_GAP: f32 = 0.09;
/// The speed's figure changes once the speed is this far from it.
const SPEED_HYSTERESIS: f32 = 0.6;
/// A gauge follows its value with this time constant (s).
const GAUGE_TAU: f32 = 0.25;
/// The housing's setting is read this often (s).
const HOUSING_EVERY: f32 = 0.25;
const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// A typeface as the board sets it: its sizes are font sizes, the kit's are cap heights.
#[derive(Debug, Clone, Copy)]
struct Face {
    id: FontId,
    /// Cap height over font size.
    cap: f32,
    /// The tracking (em) that makes a figure's cell as wide as the face's widest figure.
    fit: f32,
}

impl Face {
    /// `family` at `weight`, or the display face when the pack lacks it.
    fn find(setup: &Setup<'_>, family: &str, weight: u16) -> Self {
        let id = setup
            .fonts
            .find(family, weight, false)
            .unwrap_or_else(|| setup.fonts.role(FontRole::Display));
        let cap = setup.fonts.cap_ratio(id).max(0.1);
        let probe = TextStyle::new(id, 100.0 * cap);
        let widest = DIGITS
            .iter()
            .map(|d| setup.fonts.measure(d, &probe).width / 100.0)
            .fold(0.0, f32::max);
        let fit = if widest > 0.0 {
            widest - fh6_kit::text::TABULAR_CELL_EM
        } else {
            0.0
        };
        Self { id, cap, fit }
    }

    /// Centred text at a font size.
    fn at(self, size: f32, color: Color) -> TextStyle {
        TextStyle::new(self.id, size * self.cap)
            .paint(color)
            .align(Align::Center, VAlign::CapMiddle)
    }

    /// The same for figures that change: each keeps its place.
    fn digits(self, size: f32, color: Color) -> TextStyle {
        self.at(size, color).tabular().tracking(self.fit)
    }
}

/// The board's faces.
#[derive(Debug, Clone, Copy)]
struct Faces {
    /// The speed and the scales' numerals.
    numeral: Face,
    /// The gauges' marks.
    mark: Face,
    gear: Face,
    /// The trip's figures and the units.
    figure: Face,
    /// Labels, and the heavier ones: at Face light Real, and at Dim and Dark.
    print: [Face; 2],
    bold: [Face; 2],
    wide: FontId,
    /// The display role as the pack has it: another one in a frame is the driver's own font.
    role_display: FontId,
}

/// What a gauge shows: the value the game sends, if it sends one, and the fill on its way there.
#[derive(Debug, Clone, Copy)]
struct Gauge {
    value: Option<f32>,
    fill: Smoothed<f32>,
}

impl Gauge {
    fn new() -> Self {
        Self {
            value: None,
            fill: Smoothed::new(0.0, GAUGE_TAU),
        }
    }

    /// Follows `value`. A value that was not there before shows at once, and so does any with `snap`.
    fn update(&mut self, value: Option<f32>, snap: bool, dt: f32) {
        let target = value.unwrap_or(0.0);
        if snap || self.value.is_some() != value.is_some() {
            self.fill.reset(target);
        } else {
            self.fill.update(target, dt);
        }
        self.value = value;
    }

    fn moving(&self) -> bool {
        self.value.is_some_and(|v| (v - self.fill.value()).abs() > 2e-3)
    }
}

/// The AMG MBUX Classic cluster.
#[derive(Debug, Clone)]
pub struct AmgMbuxClassic {
    faces: Faces,
    /// The driver's own font for the figures, when they chose one.
    users_font: Option<FontId>,
    own_palette: Palette,
    face_light: FaceLight,
    inks: Inks,
    sig: Signals,
    /// True until the first frame.
    first: bool,
    speed_scale: Scale,
    /// True from the first time this car goes past the end of the short speed scale.
    long_scale: bool,
    rev_scale: Scale,
    /// The red zone (board angles).
    zone: [f32; 2],
    speed_hand: Hand,
    rev_hand: RevHand,
    stage: Stage,
    lamps: Lamps,
    strobe: StrobeClock,
    /// The light of the limiter's block, which nothing smooths.
    block: f32,
    speed_figure: Hysteresis,
    speed_shown: i64,
    gear: GearGlyph,
    fuel: Gauge,
    tyre: Gauge,
    page: Page,
    trip: TripText,
    logo: Logo,
    housing: bool,
    housing_in: f32,
}

impl AmgMbuxClassic {
    /// Builds the cluster: its faces and its palette.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        let faces = Faces {
            numeral: Face::find(setup, "Saira", 400),
            mark: Face::find(setup, "Saira", 600),
            gear: Face::find(setup, "Saira Condensed", 800),
            figure: Face::find(setup, "Saira Semi Condensed", 600),
            print: [600, 800].map(|w| Face::find(setup, "Saira Condensed", w)),
            bold: [700, 900].map(|w| Face::find(setup, "Saira Condensed", w)),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: setup.fonts.role(FontRole::Display),
        };
        let own_palette = Palette::family(t, PALETTE_KEY);
        Self {
            faces,
            users_font: None,
            own_palette,
            face_light: FaceLight::Real,
            inks: Inks::of(&own_palette, FaceLight::Real),
            sig: Signals::default(),
            first: true,
            speed_scale: Scale::speed(true, false),
            long_scale: false,
            rev_scale: Scale::revs(0.0),
            zone: [A0 + SWEEP; 2],
            speed_hand: Hand::new(t.springs.needle),
            rev_hand: RevHand::new(t.springs.needle),
            stage: Stage::Rest,
            lamps: Lamps::default(),
            strobe: StrobeClock::default(),
            block: 0.0,
            speed_figure: Hysteresis::new(0.0, SPEED_HYSTERESIS),
            speed_shown: 0,
            gear: GearGlyph::new(t),
            fuel: Gauge::new(),
            tyre: Gauge::new(),
            page: Page::default(),
            trip: TripText::default(),
            logo: Logo::default(),
            housing: false,
            housing_in: 0.0,
        }
    }
}

impl Cluster for AmgMbuxClassic {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).max(0.0);
        let s = *input.signals;
        let snap = self.first || dt >= STALE_GAP || s.race_on != self.sig.race_on || s.unit != self.sig.unit;

        let palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => &self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => input.palette,
        };
        self.face_light = face_light::chosen(input.config, ClusterTheme::AmgMbuxClassic);
        self.inks = Inks::of(palette, self.face_light);
        self.users_font = (input.fonts.display != self.faces.role_display).then_some(input.fonts.display);

        // The scales: the driver's unit, and the car's own limiter.
        let mph = s.unit == SpeedUnit::Mph;
        let same_car = s.car_ordinal == self.sig.car_ordinal;
        self.long_scale = (self.long_scale && same_car) || s.speed > Scale::speed(mph, false).end;
        self.speed_scale = Scale::speed(mph, self.long_scale);
        let limiter = if s.limiter_rpm > 0.0 { s.limiter_rpm } else { s.max_rpm };
        self.rev_scale = Scale::revs(limiter);
        self.zone = self.rev_scale.zone(s.shift_rpm, limiter);

        // The needles.
        if snap {
            self.speed_hand.snap(s.speed);
            self.rev_hand.snap(s.rpm);
        } else {
            self.speed_hand.follow(s.speed, 0.0, dt);
            self.rev_hand.update(
                Revs {
                    rpm: s.rpm,
                    rate: s.rpm_rate,
                    limiter,
                    new_gear: s.gear != self.sig.gear,
                },
                dt,
            );
        }

        // The rev lights: one state sets them all, and only the limiter's own block strobes.
        self.stage = self.stage.next(&s, &input.tokens.rev_stages);
        let lights = self.stage.lights(s.no_shift_cue);
        if snap {
            self.lamps.snap(lights);
        } else {
            self.lamps.update(lights, dt);
        }
        self.strobe.update(s.on_limiter, dt);
        self.block = Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), input.limiter_style);

        // The figures.
        let speed = finite_or(s.speed, 0.0).clamp(0.0, 999.0);
        if snap {
            self.speed_figure = Hysteresis::new(speed, SPEED_HYSTERESIS);
            self.gear.snap(s.gear);
        }
        self.speed_shown = self.speed_figure.update(speed);
        self.gear.update(s.gear, dt);
        self.page = Page::of(&s.trip);
        self.trip.update(&s.trip, s.unit, s.power_unit);

        // The gauges, which stay dim and empty when the game sends no value for them.
        let tm = input.telemetry;
        let tyres = [tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr];
        self.tyre.update(tyre_fraction(tyres), snap, dt);
        self.fuel.update(fuel_fraction(tm.fuel), snap, dt);

        if *input.logo != self.logo {
            self.logo.clone_from(input.logo);
        }
        self.housing_in -= dt;
        if self.first || self.housing_in <= 0.0 {
            self.housing = housing::shown(input.config, ClusterTheme::AmgMbuxClassic);
            self.housing_in = HOUSING_EVERY;
        }
        self.sig = s;
        self.first = false;
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        p.scoped(|p| {
            if layout.view == View::Hood {
                // The hood is not a view of this dash: fit the cockpit layout into its envelope.
                let cockpit = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
                let k = (layout.envelope.height() / cockpit.height()).min(layout.envelope.width() / cockpit.width());
                p.translate(layout.envelope.center());
                p.scale(k);
                p.translate(-cockpit.center());
            }
            if self.housing {
                let plate = Rect::from_xywh(-712.0, -312.0, 1424.0, 544.0);
                p.fill(&Shape::round_rect(plate, 36.0), self.inks.housing());
            }
            p.scoped(|p| {
                p.translate(SPEEDO);
                p.scale(K);
                self.draw_speedometer(p);
            });
            p.scoped(|p| {
                p.translate(TACH);
                p.scale(K);
                self.draw_rev_counter(p);
            });
            self.draw_page(p);
            self.draw_strip(p);
        });
    }

    fn animating(&self) -> bool {
        self.sig.on_limiter
            || self.gear.animating()
            || !self.speed_hand.stands_on(self.sig.speed, 0.05)
            || self.rev_hand.moving(self.sig.rpm, 2.0)
            || self.lamps.now() != self.stage.lights(self.sig.no_shift_cue)
            || self.fuel.moving()
            || self.tyre.moving()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgMbuxClassic::new(setup))
}
