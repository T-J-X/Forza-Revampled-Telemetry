//! CarPlay Island (`ClusterTheme::CarplayIsland`), catalog row 53: Apple Vision category,
//! Liquid Glass family, cockpit.
//!
//! Two round dials whose scales fill with light instead of carrying a needle, after the cluster
//! Apple drew for Aston Martin (CarPlay Ultra, 2025): the speed on the left, the revs on the right
//! with the gear in the middle, and between them a pane of clear glass with the car from above.
//! Over them sits the island, a capsule of glass whose light is the shift light.
//! Board: Penpot page `07 · CarplayIsland`, round R8.2 (ids in `README.md`). Research:
//! `RESEARCH.md`.
//!
//! | Module | Holds |
//! |---|---|
//! | `geom` | where everything sits in the two layouts, and what the scales read |
//! | `motion` | everything that moves, as plain numbers |
//! | `light` | the colours, and how the light runs through a scale |
//! | `hardware` | the rendered metal and the rendered car, and what stands in for them |
//! | `draw` | the drawing, back to front |
//!
//! Zones of the full layout (local 4K px round the anchor = board px − (720, 320)):
//!
//! | Zone | Outline | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | Speed dial | disc | (−472, −30) | r 244, sapphire r 220.6 | rank 2: the speed, cap 80; its scale to 220 mph or 360 km/h, a tick every 2 mph; the fuel, or the trip while the game sends no fuel; the top speed so far |
//! | Rev dial | disc | (472, −30) | r 244, sapphire r 220.6 | rank 1: the gear, cap 124, on the speed's baseline, and which wheels are driven; rank 3: the revs as light, their figure, and the zone from the shift point to the limiter |
//! | Pane | rounded rect, r 58 | (0, −18) | 426 × 396 | rank 4: the car, four tyre temperatures, the G |
//! | Island | pill | (0, −290) | 184 to 800 × 40 | rank 1: the shift light |
//! | Logo | – | (0, 222) | 220 × 36 | rank 5: the car's logo or the custom name |
//!
//! The light in a scale starts in the dark at the scale's end, runs through the foot of the dial and
//! past the 0, and ends in a clean cut at the value: brighter all the way, as measured on Apple's
//! own pictures. Numerals and ticks turn dark exactly where that cut crosses them.
//!
//! What the revs show (rev-limiter spec section 4), all of it on raw rpm and the shared
//! [`Signals`] thresholds, so every part changes on the same frame:
//! - **Rest:** the island is short and dim, the zone on the scale a dark violet.
//! - **Build-up:** the light in the island grows from the middle, brightest at its two ends.
//! - **Shift:** the island is full and at its brightest, and a violet ring closes round the gear.
//!   Steady.
//! - **Limiter:** the island falls to about half that light and one small piece in its middle
//!   strobes at 10 Hz, breathes or stays lit, as the driver's [`LimiterStyle`](fh6_kit::LimiterStyle) says; the gear
//!   takes the tokens' 2 Hz pulse. The piece follows the kit's `limiter_light_on`. The bar, the
//!   ring and the gear keep the look while `limiter_held` does, and the light in the scale and its
//!   figure rest on `light_rpm`, so an engine that bounces off its limiter makes none of them
//!   flicker (RL13, RL14).
//!
//! In the top gear, or in a car without a shift cue, only the piece in the middle speaks, and only
//! on the limiter (RL17). One colour per meaning: the primary colour for speed and revs, `shift`
//! for the shift and the limiter, `caution` for a hot tyre.
//!
//! The lit scales and the white print are as bright as on the photographed display, so they follow
//! the driver's Face light (`common::face_light`). The figures, the rings and the island never do.
//! The shift colour is the family's own and never the car brand's.
mod draw;
mod edge;
mod geom;
mod hardware;
mod light;
mod motion;
mod tiles;

use self::geom::Scale;
use self::hardware::Plates;
use self::light::Inks;
use self::motion::{resumes, BrakeLamps, CalmFigure, Island, RevCue, RevFront, SpeedFront, TopSpeed};
use crate::clusters::liquid_glass::studio_glass;
use crate::common::face_light;
use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_core::{ClusterTheme, FaceLight};
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::optics::absorption_coefficient;
use fh6_kit::{
    deg, vec2, Cluster, FontId, FontRole, FrameInput, Hysteresis, Layout, Logo, OpticalGlass, Painter, Palette,
    RingLight, Signals, SpeedUnit, Spring, Tween, View,
};

/// The family whose palette and shift colour it takes.
const FAMILY: &str = "liquidGlass";
/// G at which the parallax and the light rig stop.
const G_LIMIT: f32 = 1.5;
/// The crystals mirror the studio at this share of its light, over an even light of this level that
/// fills the steps between its soft boxes.
const CRYSTAL_STUDIO: f32 = 0.5;
const CRYSTAL_FILL: f32 = 0.16;
/// The even light, for which `edge` says how much of it stays where: a ring seen by every facet of
/// the cut edge between 5 and 55 degrees of tilt. The pane and the island show nothing else, so
/// they leave the studio only this share of its light.
const RING_AXIS: f32 = 60.0;
const RING_WIDTH: f32 = 100.0;
const RING_ROOM: f32 = 1e-3;
/// What sapphire mirrors straight on.
const SAPPHIRE_MIRRORS: f32 = 0.077;
/// The hue of the light on the edges: the studio's.
const EDGE_LIGHT: [f32; 3] = [0.92, 1.01, 1.10];
/// Hold bands of the figures: a figure changes only once its value has moved this far.
const RPM_HOLD: f32 = 100.0;
const G_HOLD: f32 = 2.0;
const TYRE_HOLD: f32 = 0.6;
/// The rpm figure is rounded to this.
const RPM_STEP: f32 = 50.0;
/// Free roam holds the fuel at 1.0: at or over this level it says nothing, and an arc and a
/// `100%` that never move would burn in. The trip shows instead.
const FUEL_FULL: f32 = 0.995;
/// The longest step a spring takes at once.
const LONG_STEP: f32 = 0.25;
/// Packets this far apart (ms) mean the dash was out of sight, in a camera that shows none, or the
/// driver rewound: it then shows the live values at once.
const PACKET_GAP_MS: u32 = 250;
/// Hood: not in the catalog for this dash. If a user picks it there, the cockpit layout is scaled
/// to the hood envelope's height.
const HOOD_SCALE: f32 = 400.0 / 560.0;

/// The faces this dash sets.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    figure: FontId,
    /// The heavier one: the values in the lit feet of the dials, the G figure, and the speed of
    /// the compact layout.
    value: FontId,
    label: FontId,
    wide: FontId,
    /// The gear is set in the dash's own face.
    own_gear: bool,
    /// The display role these were chosen for: a user's own font replaces the first four.
    role_display: FontId,
}

/// The fuel level, while the game sends one that means something.
fn fuel_level(fuel: f32) -> Option<f32> {
    let fuel = finite_or(fuel, 0.0);
    (fuel > 0.0 && fuel < FUEL_FULL).then_some(fuel)
}

/// Tyre temperatures in °C. The packet's are Fahrenheit, and four zeros mean that it sends none.
fn tyres_celsius(fahrenheit: [f32; 4]) -> Option<[f32; 4]> {
    let known = fahrenheit.iter().any(|t| finite_or(*t, 0.0) != 0.0);
    known.then(|| fahrenheit.map(|t| (finite_or(t, 32.0) - 32.0) / 1.8))
}

/// Which wheels are driven, from the packet's `DrivetrainType`.
fn driven_wheels(kind: i32) -> Option<&'static str> {
    match kind {
        0 => Some("FWD"),
        1 => Some("RWD"),
        2 => Some("AWD"),
        _ => None,
    }
}

/// The CarPlay Island cluster.
#[derive(Debug, Clone)]
pub struct CarplayIsland {
    faces: Faces,
    plates: Plates,
    palette: Palette,
    /// How bright the driver wants the still parts.
    face_light: FaceLight,
    inks: Inks,
    glass: OpticalGlass,
    /// The same sapphire with an even light round it, for the pane and the island.
    side_lit: OpticalGlass,
    logo: Logo,
    view: View,
    sig: Signals,
    /// The virtual light, the lean of the studio under G, and whether either still swings.
    light: VirtualLight,
    lean: [Spring; 2],
    light_moving: bool,
    speed_scale: Scale,
    speed_front: SpeedFront,
    rev_scale: Scale,
    rev_front: RevFront,
    cue: RevCue,
    island: Island,
    brake: BrakeLamps,
    top_speed: TopSpeed,
    gear: HeroGear,
    speed: TabularSpeed,
    /// The figures: rpm, G in hundredths, tyre temperatures in °C (front left, front right, rear
    /// left, rear right; `None` while the packet sends none) and fuel.
    rpm_held: Hysteresis,
    rpm_shown: i64,
    g: CalmFigure,
    tyre_held: [Hysteresis; 4],
    tyres: Option<[i64; 4]>,
    fuel: Option<f32>,
    /// The word under the gear.
    drive: Option<&'static str>,
    show: Tween,
    fresh: bool,
    /// The clock of the last packet (ms).
    stamp: u32,
}

impl CarplayIsland {
    /// The dash with the pictures of both its layouts: [`Layout::compact`] picks the one it draws,
    /// from one frame to the next.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let plates = Plates::load(setup);
        let t = setup.tokens;
        let palette = Palette::family(t, FAMILY);
        let display = setup.fonts.role(FontRole::Display);
        let own = |weight: u16| setup.fonts.find("Inter Tight", weight, false);
        let face = |weight: u16| own(weight).unwrap_or(display);
        let faces = Faces {
            gear: face(700),
            speed: face(600),
            figure: face(600),
            value: face(700),
            label: face(600),
            wide: setup.fonts.role(FontRole::Wide),
            own_gear: own(700).is_some(),
            role_display: display,
        };
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        Self {
            faces,
            plates,
            palette,
            face_light: FaceLight::Real,
            inks: Inks::new(&palette, FaceLight::Real),
            glass: t.optical_glass(&palette),
            side_lit: t.optical_glass(&palette),
            logo: Logo::default(),
            view: View::Cockpit,
            sig: Signals::default(),
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0); 2],
            light_moving: false,
            speed_scale: Scale::speed(SpeedUnit::Mph),
            speed_front: SpeedFront::new(t.springs.ribbon),
            rev_scale: Scale::revs(0.0),
            rev_front: RevFront::new(t.springs.ribbon),
            cue: RevCue::new(),
            island: Island::new(),
            brake: BrakeLamps::default(),
            top_speed: TopSpeed::default(),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            rpm_held: Hysteresis::new(0.0, RPM_HOLD),
            rpm_shown: 0,
            g: CalmFigure::new(G_HOLD),
            tyre_held: [Hysteresis::new(0.0, TYRE_HOLD); 4],
            tyres: None,
            fuel: None,
            drive: None,
            show,
            fresh: true,
            stamp: 0,
        }
    }

    /// How much of the dash has come up since it was shown.
    fn shown(&self) -> f32 {
        let left = 1.0 - self.show.progress();
        1.0 - left * left * left
    }

    /// Everything that moves. `resume` puts all of it on its live value at once.
    fn advance(&mut self, input: &FrameInput<'_>, resume: bool, dt: f32) {
        let sig = self.sig;
        if resume {
            self.cue = RevCue::new();
        }
        let hysteresis = input.tokens.rev_stages.hysteresis_rpm;
        self.cue
            .update(&sig, input.limiter_style, self.palette.stages[0], hysteresis, dt);
        if resume {
            self.rev_front.snap(&sig);
            self.speed_front.snap(&sig);
            self.island.snap(self.cue.light());
            self.brake.snap(sig.brake);
            self.gear.snap(sig.gear);
        } else {
            self.rev_front.update(&sig, dt);
            self.speed_front.update(&sig, dt);
            self.island.update(self.cue.light(), dt);
            self.brake.update(sig.brake, dt);
        }
        let g = 100.0 * finite_or(sig.g_lat, 0.0).hypot(finite_or(sig.g_long, 0.0));
        if resume {
            self.g.snap(g.min(999.0));
        } else {
            self.g.update(g.min(999.0), dt);
        }
        self.gear
            .update_on_limiter_styled(sig.gear, sig.shift_look_holds(), input.limiter_style, dt);
        self.top_speed.update(&sig);
        self.show.update(dt);
    }

    /// The figures, each held until its value has really moved.
    fn read(&mut self, input: &FrameInput<'_>) {
        let sig = &self.sig;
        self.speed.update(sig.speed);
        let rpm = self.rpm_held.update(self.rev_front.target()) as f32;
        self.rpm_shown = ((rpm / RPM_STEP).round() * RPM_STEP).clamp(0.0, 99_950.0) as i64;
        let car = input.telemetry;
        self.tyres = tyres_celsius([car.tire_temp_fl, car.tire_temp_fr, car.tire_temp_rl, car.tire_temp_rr]).map(|t| {
            let mut shown = [0; 4];
            for ((shown, held), t) in shown.iter_mut().zip(&mut self.tyre_held).zip(t) {
                *shown = held.update(t);
            }
            shown
        });
        self.fuel = fuel_level(car.fuel);
        self.drive = driven_wheels(car.drivetrain_type);
    }

    /// Lateral G turns the studio, and G in any direction leans it, so the light slides along the
    /// cut edges of the glass and across them.
    fn light_the_glass(&mut self, input: &FrameInput<'_>, dt: f32) {
        let op = &input.tokens.optics;
        let before = (self.light.angle(), self.lean[0].value(), self.lean[1].value());
        self.light.update(finite_or(self.sig.g_lat, 0.0), dt);
        for (lean, g) in self.lean.iter_mut().zip([self.sig.g_long, self.sig.g_lat]) {
            lean.update(finite_or(g, 0.0).clamp(-G_LIMIT, G_LIMIT) * op.tilt_per_g, dt);
        }
        let now = (self.light.angle(), self.lean[0].value(), self.lean[1].value());
        let moved = |a: f32, b: f32| (a - b).abs() > 1e-4;
        self.light_moving = moved(before.0, now.0) || moved(before.1, now.1) || moved(before.2, now.2);

        let sapphire = input.tokens.optical_glass(&self.palette);
        // Polished glass mirrors its lamps, and the soft boxes of the studio are all there are:
        // a point light on top would haze the flat faces, and the black under them must stay off.
        let mut glass = studio_glass(sapphire, self.plates.studio, self.palette.secondary);
        glass.light = [0.0; 3];
        glass.aim(now.0, op.key_elevation, vec2(now.1, now.2));
        glass.materialize = self.shown();
        // Clear glass over figures: no lean to the palette's hue.
        glass.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];

        glass.env_gain = glass.env_gain.map(|gain| gain * CRYSTAL_STUDIO);
        glass.ring = even_light(CRYSTAL_FILL, glass.env_gain);
        self.glass = glass;

        glass.env_gain = [RING_ROOM; 3];
        glass.ring = even_light(edge::FULL, glass.env_gain);
        self.side_lit = glass;
    }
}

/// The light that a cut edge mirrors at `level` all the way round, for a glass whose room is dimmed
/// by `gain`: the kit dims the ring with it.
fn even_light(level: f32, gain: [f32; 3]) -> RingLight {
    let [r, g, b] = [0, 1, 2].map(|c| EDGE_LIGHT[c] * level / (SAPPHIRE_MIRRORS * gain[c].max(1e-4)));
    RingLight::new(deg(RING_AXIS), deg(RING_WIDTH), [r, g, b])
}

impl Cluster for CarplayIsland {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).clamp(0.0, LONG_STEP);
        let sig = *input.signals;
        let race_edge = sig.race_on != self.sig.race_on;
        let stamp = input.telemetry.timestamp_ms;
        let gap = stamp.wrapping_sub(self.stamp) > PACKET_GAP_MS;
        self.stamp = stamp;
        let resume = resumes(self.fresh || gap, race_edge, dt);
        if race_edge && sig.race_on && !self.show.running() {
            self.show.restart();
        }
        self.fresh = false;
        self.sig = sig;
        self.view = input.view;
        let face_light = face_light::chosen(input.config, ClusterTheme::CarplayIsland);
        let palette = input.palette.with_family_shift(input.tokens, FAMILY);
        if self.palette != palette || self.face_light != face_light {
            self.palette = palette;
            self.face_light = face_light;
            self.inks = Inks::new(&self.palette, face_light);
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        let display = input.fonts.display;
        if display != self.faces.role_display {
            self.faces = Faces {
                gear: display,
                speed: display,
                figure: display,
                value: display,
                own_gear: false,
                role_display: display,
                ..self.faces
            };
        }
        self.speed_scale = Scale::speed(sig.unit);
        self.rev_scale = Scale::revs(sig.limiter_rpm);

        self.advance(input, resume, dt);
        self.read(input);
        self.light_the_glass(input, if resume { LONG_STEP } else { dt });
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        p.scoped(|p| {
            if self.view == View::Hood {
                p.translate(vec2(0.0, -20.0));
                p.scale(HOOD_SCALE);
                p.translate(vec2(0.0, 40.0));
            }
            self.draw_dash(p, layout);
        });
    }

    fn animating(&self) -> bool {
        self.show.running()
            || self.gear.animating()
            || self.cue.moving()
            || self.island.moving()
            || self.rev_front.moving()
            || self.speed_front.moving()
            || self.brake.moving()
            || self.g.moving()
            || self.light_moving
    }

    /// Every view draws from the same pictures, so a change of camera keeps the top speed.
    fn keeps_over_view_change(&self) -> bool {
        true
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(CarplayIsland::new(setup))
}

#[cfg(test)]
mod tests {
    use super::motion::Stage;
    use super::*;
    use crate::no_gpu;
    use fh6_kit::Color;

    /// The lights that speak of the shift and the limiter: the ring round the gear, which closes
    /// at the shift point and stays through a bounce, and the island's piece in the middle, which
    /// is the limiter's own.
    fn lights(dash: &CarplayIsland, _: &Palette) -> Vec<Option<Color>> {
        let ring = (dash.cue.stage() >= Stage::Shift).then_some(dash.inks.ring_shift);
        let piece = dash.cue.lamp().map(|level| Color::WHITE.intensity(level));
        vec![ring, piece]
    }

    #[test]
    fn the_limiter_look_follows_the_drivers_style_and_runs_through_a_bounce() {
        let theme = ClusterTheme::CarplayIsland;
        no_gpu::assert_follows_the_limiter_style(theme, CarplayIsland::new, |d, p| vec![lights(d, p)[1]]);
        no_gpu::assert_holds_through_a_bounce(theme, CarplayIsland::new, lights);
        no_gpu::assert_rev_light_stays_through_a_bounce(theme, CarplayIsland::new, |d| {
            d.rev_front.value() / d.rev_scale.top
        });
    }

    #[test]
    fn the_word_under_the_gear_names_the_driven_wheels() {
        assert_eq!([0, 1, 2].map(driven_wheels), [Some("FWD"), Some("RWD"), Some("AWD")]);
        assert_eq!([-1, 3, i32::MAX].map(driven_wheels), [None; 3]);
    }

    #[test]
    fn fuel_shows_only_while_it_says_something() {
        assert_eq!(fuel_level(0.62), Some(0.62));
        for silent in [0.0, 1.0, 0.999, -1.0, f32::NAN] {
            assert_eq!(fuel_level(silent), None, "{silent}");
        }
    }

    #[test]
    fn tyre_temperatures_come_in_fahrenheit_and_four_zeros_mean_none() {
        assert_eq!(tyres_celsius([0.0; 4]), None);
        assert_eq!(tyres_celsius([f32::NAN; 4]), None);
        let Some([fl, fr, rl, rr]) = tyres_celsius([212.0, 32.0, 185.0, f32::NAN]) else {
            panic!("three tyres are known");
        };
        assert!((fl - 100.0).abs() < 1e-3 && fr.abs() < 1e-3 && (rl - 85.0).abs() < 1e-3);
        assert_eq!(
            rr, 0.0,
            "a broken value reads as freezing, never as a number from nowhere"
        );
    }
}
